//! Zweck: Reproduzierbare Belichtungsgruppen als Vorbereitung der HDR-Fusion.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.

use crate::imaging::ImageExport;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::Path,
};

const EXPECTED_EXPOSURES: usize = 5;
const MAX_MANIFEST_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct HdrFrame {
    pub filename: String,
    pub exposure_ms: f64,
    pub attributes: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct HdrGroup {
    pub camera_id: u32,
    pub position_index: u32,
    pub frames: Vec<HdrFrame>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct UnassignedFrame {
    pub filename: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct HdrPlan {
    pub source: String,
    pub rgb_verified: bool,
    pub expected_exposures: usize,
    pub groups: Vec<HdrGroup>,
    pub unassigned: Vec<UnassignedFrame>,
}

/// Gruppiert ausschließlich innerhalb eines Standpunkts; Posen bleiben pro Aufnahme erhalten.
/// Die beobachtete Fünferreihe ist ein Diagnosekriterium, keine Freigabe zur Fusion.
pub fn plan_hdr(export: &ImageExport) -> HdrPlan {
    let mut groups = BTreeMap::new();
    let mut unassigned = Vec::new();
    let mut filenames = BTreeMap::new();
    for image in &export.images {
        *filenames.entry(&image.filename).or_insert(0_usize) += 1;
    }
    for image in &export.images {
        if !Path::new(&image.filename)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("img"))
        {
            continue;
        }
        let parsed = (|| -> Result<(u32, u32, f64), String> {
            if filenames[&image.filename] > 1 {
                return Err("Doppelter Dateiname im Manifest".into());
            }
            let field = |key: &str| {
                image
                    .attributes
                    .get(key)
                    .ok_or_else(|| format!("Fehlendes Attribut: {key}"))
            };
            let camera = field("cameraId")?
                .parse()
                .map_err(|_| "Ungültige cameraId")?;
            let position = field("positionIndex")?
                .parse()
                .map_err(|_| "Ungültiger positionIndex")?;
            let exposure: f64 = field("exposureTimeInMilliseconds")?
                .parse()
                .map_err(|_| "Ungültige Belichtungszeit")?;
            if !exposure.is_finite() || exposure <= 0.0 {
                return Err("Belichtungszeit muss endlich und positiv sein".into());
            }
            Ok((camera, position, exposure))
        })();
        let (camera, position, exposure) = match parsed {
            Ok(values) => values,
            Err(reason) => {
                unassigned.push(UnassignedFrame {
                    filename: image.filename.clone(),
                    reason,
                });
                continue;
            }
        };
        let group = groups
            .entry((camera, position))
            .or_insert_with(|| HdrGroup {
                camera_id: camera,
                position_index: position,
                frames: Vec::new(),
                warnings: Vec::new(),
            });
        if let Some(warning) = &image.warning {
            group
                .warnings
                .push(format!("{}: {warning}", image.filename));
        }
        if image
            .attributes
            .get("pose")
            .is_none_or(|pose| pose.trim().is_empty())
        {
            group
                .warnings
                .push(format!("{}: Aufnahmepose fehlt", image.filename));
        }
        group.frames.push(HdrFrame {
            filename: image.filename.clone(),
            exposure_ms: exposure,
            attributes: image.attributes.clone(),
        });
    }
    let mut groups: Vec<HdrGroup> = groups.into_values().collect();
    for group in &mut groups {
        group.frames.sort_by(|a, b| {
            a.exposure_ms
                .total_cmp(&b.exposure_ms)
                .then_with(|| a.filename.cmp(&b.filename))
        });
        if group.frames.len() != EXPECTED_EXPOSURES {
            group.warnings.push(format!(
                "{} Aufnahmen statt der beobachteten {EXPECTED_EXPOSURES}",
                group.frames.len()
            ));
        }
        if group
            .frames
            .windows(2)
            .any(|pair| pair[0].exposure_ms == pair[1].exposure_ms)
        {
            group
                .warnings
                .push("Mehrere Aufnahmen mit identischer Belichtungszeit".into());
        }
        group.warnings.sort();
    }
    unassigned.sort_by(|a, b| {
        a.filename
            .cmp(&b.filename)
            .then_with(|| a.reason.cmp(&b.reason))
    });
    HdrPlan {
        source: export.source.clone(),
        rgb_verified: false,
        expected_exposures: EXPECTED_EXPOSURES,
        groups,
        unassigned,
    }
}

/// Erstellt einen separaten Plan aus einem bestehenden Manifest, ohne Bilddateien zu verändern.
pub fn export_hdr_plan(manifest: &Path, destination: &Path) -> Result<usize, String> {
    let mut bytes = Vec::new();
    fs::File::open(manifest)
        .map_err(|e| e.to_string())?
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err("Bildmanifest überschreitet Größenlimit".into());
    }
    let export: ImageExport = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let plan = plan_hdr(&export);
    let output = serde_json::to_vec_pretty(&plan).map_err(|e| e.to_string())?;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?
        .write_all(&output)
        .map_err(|e| e.to_string())?;
    Ok(plan.groups.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imaging::ImageEntry;

    fn frame(name: &str, camera: &str, position: &str, exposure: &str) -> ImageEntry {
        ImageEntry {
            filename: name.into(),
            bytes: 0,
            attributes: BTreeMap::from([
                ("cameraId".into(), camera.into()),
                ("positionIndex".into(), position.into()),
                ("exposureTimeInMilliseconds".into(), exposure.into()),
                ("pose".into(), format!("pose-{name}")),
            ]),
            extracted: Vec::new(),
            warning: None,
        }
    }

    #[test]
    fn groups_sort_actual_exposures_and_preserve_individual_poses() {
        let mut export = ImageExport {
            source: "setup".into(),
            rgb_verified: false,
            images: vec![
                frame("c.img", "0", "0", "7.25"),
                frame("a.img", "0", "0", "0.372414"),
                frame("b.img", "0", "0", "1.1"),
                frame("d.img", "1", "0", "1"),
                frame("e.img", "0", "1", "1"),
            ],
        };
        let plan = plan_hdr(&export);
        assert_eq!(plan.groups.len(), 3);
        let frames = &plan.groups[0].frames;
        assert_eq!(
            frames
                .iter()
                .map(|f| f.filename.as_str())
                .collect::<Vec<_>>(),
            ["a.img", "b.img", "c.img"]
        );
        assert_eq!(frames[0].exposure_ms, 0.372414);
        assert_eq!(frames[0].attributes["pose"], "pose-a.img");
        assert_eq!(frames[2].attributes["pose"], "pose-c.img");
        export.images.reverse();
        assert_eq!(
            serde_json::to_value(&plan).unwrap(),
            serde_json::to_value(plan_hdr(&export)).unwrap()
        );
    }

    #[test]
    fn invalid_metadata_is_reported_without_losing_other_frames() {
        let mut export = ImageExport {
            source: "setup".into(),
            rgb_verified: true,
            images: vec![],
        };
        for (index, exposure) in ["NaN", "inf", "0", "-1", "bad"].iter().enumerate() {
            export
                .images
                .push(frame(&format!("bad-{index}.img"), "0", "0", exposure));
        }
        export.images.push(frame("bad-camera.img", "x", "0", "1"));
        let mut missing = frame("missing.img", "0", "0", "1");
        missing.attributes.remove("positionIndex");
        export.images.push(missing);
        export.images.push(frame("ok.img", "0", "0", "1"));
        let plan = plan_hdr(&export);
        assert_eq!(plan.unassigned.len(), 7);
        assert_eq!(plan.groups[0].frames.len(), 1);
        assert!(!plan.rgb_verified);
    }

    #[test]
    fn warns_about_duplicates_missing_pose_and_extraction_errors() {
        let mut images: Vec<_> = (0..EXPECTED_EXPOSURES)
            .map(|i| frame(&format!("{i}.img"), "0", "0", "1"))
            .collect();
        images[1].warning = Some("Extraktion fehlgeschlagen".into());
        images[1].attributes.remove("pose");
        images.push(frame("0.img", "0", "0", "1"));
        images.push(frame("preview.png", "0", "0", "1"));
        let plan = plan_hdr(&ImageExport {
            source: "setup".into(),
            rgb_verified: false,
            images,
        });
        assert_eq!(plan.unassigned.len(), 2);
        assert_eq!(plan.groups[0].frames.len(), EXPECTED_EXPOSURES - 1);
        assert_eq!(plan.groups[0].warnings.len(), 4);
    }

    #[test]
    fn complete_bracket_has_no_metadata_warnings() {
        let images = (0..EXPECTED_EXPOSURES)
            .map(|index| frame(&format!("{index}.img"), "0", "0", &(index + 1).to_string()))
            .collect();
        let plan = plan_hdr(&ImageExport {
            source: "setup".into(),
            rgb_verified: false,
            images,
        });
        assert!(plan.groups[0].warnings.is_empty());
        assert!(plan.unassigned.is_empty());
        assert!(!plan.rgb_verified);
    }
}
