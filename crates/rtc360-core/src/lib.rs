//! Zweck: RTC360-Projektinventar ohne Änderung der Rohdaten.
//! Hardware: RTC360-USB-Projektordner. Autor: Codex für Johann Gerner.

mod control_selection;
mod direction_probe;
pub mod hdr;
pub mod imaging;
pub mod packed_rows;
pub mod raster;
pub mod reference;
pub mod reference_grid;
pub mod reference_neighborhood;
pub mod reference_windows;
mod residuals;
pub mod scan_analysis;
pub mod scv6;
pub mod scan_export;

use e57::{E57Reader, E57Writer, Record, RecordDataType, RecordName, RecordValue};
use image::{GenericImageView, ImageReader};
use serde::Serialize;
use std::{
    fs,
    io::Cursor,
    path::{Component, Path, PathBuf},
};

pub const MARKER: &str = "project.rtc360";
pub const TOC: &str = "VGFibGVPZkNvbnRlbnQ=";
const MAX_XML_BYTES: u64 = 32 * 1024 * 1024;
const MATRIX_SIZE: usize = 4;
const POSE_EPSILON: f64 = 1e-5;

#[derive(Debug, Clone, Serialize)]
pub struct Scan {
    pub id: String,
    pub name: String,
    pub job: String,
    pub path: PathBuf,
    pub created: String,
    pub device: String,
    pub scan_files: usize,
    pub image_files: usize,
    pub preview_files: usize,
    pub bytes: u64,
    pub pose: Option<[[f64; MATRIX_SIZE]; MATRIX_SIZE]>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub root: PathBuf,
    pub scans: Vec<Scan>,
    pub warnings: Vec<String>,
}

fn read_xml(path: &Path) -> Result<String, String> {
    let metadata = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if metadata.len() > MAX_XML_BYTES {
        return Err(format!("XML-Datei zu groß: {}", path.display()));
    }
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn directories(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut result = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            result.push(entry.path());
        }
    }
    result.sort();
    Ok(result)
}

fn parse_pose(value: &str) -> Result<[[f64; MATRIX_SIZE]; MATRIX_SIZE], String> {
    let pose: [[f64; MATRIX_SIZE]; MATRIX_SIZE] =
        serde_json::from_str(value).map_err(|e| e.to_string())?;
    if pose.iter().flatten().any(|v| !v.is_finite()) {
        return Err("Nicht endliche Pose".into());
    }
    let expected = [0.0, 0.0, 0.0, 1.0];
    if pose[3]
        .iter()
        .zip(expected)
        .any(|(a, b)| (a - b).abs() > POSE_EPSILON)
    {
        return Err("Unbekannte homogene Matrixkonvention".into());
    }
    // Eine reine Drehung darf weder skalieren noch spiegeln.
    for row in 0..3 {
        for other in 0..3 {
            let product: f64 = (0..3).map(|col| pose[row][col] * pose[other][col]).sum();
            let expected = if row == other { 1.0 } else { 0.0 };
            if (product - expected).abs() > POSE_EPSILON {
                return Err("Rotation ist nicht orthonormal".into());
            }
        }
    }
    let det = pose[0][0] * (pose[1][1] * pose[2][2] - pose[1][2] * pose[2][1])
        - pose[0][1] * (pose[1][0] * pose[2][2] - pose[1][2] * pose[2][0])
        + pose[0][2] * (pose[1][0] * pose[2][1] - pose[1][1] * pose[2][0]);
    if (det - 1.0).abs() > POSE_EPSILON {
        return Err("Gespiegelte Rotation".into());
    }
    Ok(pose)
}

fn inspect_scan(
    path: &Path,
    job: &str,
    positions: Option<&roxmltree::Document<'_>>,
) -> Result<Scan, String> {
    let xml = read_xml(&path.join(TOC))?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if !root.has_tag_name("Setup") {
        return Err("Kein Setup-XML".into());
    }
    let mut scan = Scan {
        id: root.attribute("Id").unwrap_or_default().into(),
        name: root
            .attribute("Name")
            .unwrap_or("Unbenannter Standpunkt")
            .into(),
        job: job.into(),
        path: path.into(),
        created: root.attribute("Creation").unwrap_or_default().into(),
        device: root.attribute("CreatorDevice").unwrap_or_default().into(),
        scan_files: 0,
        image_files: 0,
        preview_files: 0,
        bytes: 0,
        pose: None,
        warnings: Vec::new(),
    };
    if scan.id.is_empty() {
        scan.warnings.push("Standpunkt-ID fehlt".into());
    }
    if root.attribute("Status") != Some("Completed") {
        scan.warnings
            .push("Aufnahmestatus ist nicht Completed".into());
    }
    let canonical_root = path.canonicalize().map_err(|e| e.to_string())?;
    let mut seen = std::collections::HashSet::new();
    for node in root.descendants().filter(|n| n.is_element()) {
        let kind = node.tag_name().name();
        if !matches!(
            kind,
            "ScanSlice" | "ImagingSlice" | "LwpoSlice" | "Thumbnail"
        ) {
            continue;
        }
        let Some(filename) = node.attribute("filename") else {
            scan.warnings.push(format!("{kind}: Dateiverweis fehlt"));
            continue;
        };
        let relative = Path::new(filename);
        if !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
            || relative.as_os_str().is_empty()
        {
            scan.warnings
                .push(format!("Ungültiger Dateiverweis: {filename}"));
            continue;
        }
        if !seen.insert(filename.to_string()) {
            scan.warnings
                .push(format!("Doppelter Dateiverweis: {filename}"));
            continue;
        }
        let target = path.join(relative);
        match target.canonicalize() {
            Ok(resolved) if resolved.starts_with(&canonical_root) => (),
            _ => {
                scan.warnings.push(format!(
                    "Datei fehlt oder liegt außerhalb des Standpunkts: {filename}"
                ));
                continue;
            }
        }
        match fs::metadata(&target) {
            Ok(meta) if meta.is_file() && meta.len() > 0 => {
                scan.bytes = scan.bytes.saturating_add(meta.len());
                match kind {
                    "ScanSlice" => scan.scan_files += 1,
                    "ImagingSlice" => scan.image_files += 1,
                    _ => scan.preview_files += 1,
                }
            }
            _ => scan
                .warnings
                .push(format!("Datei leer oder nicht lesbar: {filename}")),
        }
    }
    if scan.scan_files == 0 {
        scan.warnings.push("Keine lesbaren Scan-Slices".into());
    }
    if scan.image_files == 0 {
        scan.warnings
            .push("Keine referenzierten Kamerabilder; RGB/Panorama nicht nachgewiesen".into());
    }
    if let Some(positions) = positions {
        let nodes: Vec<_> = positions
            .descendants()
            .filter(|n| {
                n.has_tag_name("SetupPosition") && n.attribute("SetupId") == Some(scan.id.as_str())
            })
            .collect();
        if nodes.len() > 1 {
            scan.warnings
                .push("Mehrere Projektpositionen für diese ID".into());
        } else if let Some(node) = nodes.first() {
            match parse_pose(node.attribute("Pose").unwrap_or_default()) {
                Ok(pose) => scan.pose = Some(pose),
                Err(error) => scan
                    .warnings
                    .push(format!("Projektposition ungültig: {error}")),
            }
        }
    }
    Ok(scan)
}

/// Prüft nur Inventar und Metadaten; bestätigt keine Geometrie oder Bilddecodierung.
pub fn inspect_project(input: &Path) -> Result<Project, String> {
    let root = if input.is_file() && input.file_name().is_some_and(|n| n == MARKER) {
        input.parent().ok_or("Projektpfad fehlt")?
    } else {
        input
    };
    if !root.join(MARKER).is_file() {
        return Err(format!(
            "{MARKER} fehlt. Bitte den vollständigen USB-Projektordner auswählen."
        ));
    }
    let mut project = Project {
        root: root.into(),
        scans: Vec::new(),
        warnings: Vec::new(),
    };
    for job in directories(root)? {
        if !job.join(TOC).is_file() {
            continue;
        }
        let job_name = job
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let position_path = job.join("SetupPositions");
        let positions_xml = if position_path.exists() {
            match read_xml(&position_path) {
                Ok(xml) => Some(xml),
                Err(error) => {
                    project.warnings.push(error);
                    None
                }
            }
        } else {
            None
        };
        let positions =
            positions_xml
                .as_deref()
                .and_then(|xml| match roxmltree::Document::parse(xml) {
                    Ok(doc) => Some(doc),
                    Err(error) => {
                        project
                            .warnings
                            .push(format!("{job_name}: Positionen nicht lesbar: {error}"));
                        None
                    }
                });
        for setup in directories(&job)? {
            if !setup.join(TOC).is_file() {
                continue;
            }
            match inspect_scan(&setup, &job_name, positions.as_ref()) {
                Ok(scan) => project.scans.push(scan),
                Err(error) => project
                    .warnings
                    .push(format!("{}: {error}", setup.display())),
            }
        }
    }
    if project.scans.is_empty() {
        project
            .warnings
            .push("Keine lesbaren Standpunkte gefunden; Ordnerstruktur bzw. Format prüfen.".into());
    }
    Ok(project)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub format: &'static str,
}

/// Validiert, dass eine einzelne Bilddatei lesbar decodiert werden kann.
///
/// Die Funktion prüft JPEG-, PNG- und JPEG-XR-Dateien und liefert nur die
/// geometrische Bildinformation zurück; sie entschlüsselt keine Gestalt oder
/// Scan-Positionen in den RTC360-Rohdaten.
pub fn decode_image_for_validation(path: &Path) -> Result<DecodedImage, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;

    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jxr"))
    {
        let image = openreadout_jpegxr::decode(&bytes, 1 << 30)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        return Ok(DecodedImage {
            width: image.width,
            height: image.height,
            channels: image.channels,
            format: "jpeg-xr",
        });
    }

    let image = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("{}: {e}", path.display()))?
        .decode()
        .map_err(|e| format!("{}: {e}", path.display()))?;

    let (width, height) = image.dimensions();
    let channels = match image.color() {
        image::ColorType::Rgb8 | image::ColorType::Rgb16 | image::ColorType::Rgb32F => 3,
        image::ColorType::L8 | image::ColorType::L16 => 1,
        image::ColorType::La8 | image::ColorType::La16 => 2,
        image::ColorType::Rgba8 | image::ColorType::Rgba16 | image::ColorType::Rgba32F => 4,
        _ => 1,
    };

    Ok(DecodedImage {
        width,
        height,
        channels,
        format: "image",
    })
}

/// Erstellt eine minimale, valide E57-Datei als Grundlage für spätere
/// Scan- oder Panorama-Exportprozesse. Die Datei enthält einen exemplarischen
/// Punkt, wird aber keine RTC360-Geometrie dekodieren.
pub fn export_placeholder_e57(path: &Path, name: &str, point: [f64; 3]) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;

    let mut writer = E57Writer::from_file(path, &format!("rtc360-{name}"))
        .map_err(|e| format!("{}: {e}", path.display()))?;

    let prototype = vec![
        Record {
            name: RecordName::CartesianX,
            data_type: RecordDataType::Double {
                min: None,
                max: None,
            },
        },
        Record {
            name: RecordName::CartesianY,
            data_type: RecordDataType::Double {
                min: None,
                max: None,
            },
        },
        Record {
            name: RecordName::CartesianZ,
            data_type: RecordDataType::Double {
                min: None,
                max: None,
            },
        },
        Record {
            name: RecordName::ColorRed,
            data_type: RecordDataType::Single {
                min: Some(0.0),
                max: Some(1.0),
            },
        },
        Record {
            name: RecordName::ColorGreen,
            data_type: RecordDataType::Single {
                min: Some(0.0),
                max: Some(1.0),
            },
        },
        Record {
            name: RecordName::ColorBlue,
            data_type: RecordDataType::Single {
                min: Some(0.0),
                max: Some(1.0),
            },
        },
    ];

    let mut cloud = writer
        .add_pointcloud("rtc360-placeholder", prototype)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    cloud.set_name(Some(name.to_owned()));
    cloud
        .add_point(vec![
            RecordValue::Double(point[0]),
            RecordValue::Double(point[1]),
            RecordValue::Double(point[2]),
            RecordValue::Single(0.0),
            RecordValue::Single(0.0),
            RecordValue::Single(0.0),
        ])
        .map_err(|e| format!("{}: {e}", path.display()))?;
    cloud
        .finalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writer
        .finalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;

    let _ = E57Reader::from_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pose_rejects_scaling_and_reflection() {
        assert!(parse_pose("[[1,0,0,12],[0,1,0,2],[0,0,1,3],[0,0,0,1]]").is_ok());
        assert!(parse_pose("[[2,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]]").is_err());
        assert!(parse_pose("[[-1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]]").is_err());
    }

    #[test]
    fn placeholder_export_creates_valid_e57_file() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rtc360-e57-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&temp_dir).unwrap();
        let path = temp_dir.join("placeholder.e57");

        export_placeholder_e57(&path, "standpunkt-1", [1.0, 2.0, 3.0]).unwrap();

        let reader = E57Reader::from_file(&path).unwrap();
        assert_eq!(reader.pointclouds().len(), 1);
        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn image_validation_accepts_standard_jpeg() {
        let temp_dir = std::env::temp_dir().join(format!(
            "rtc360-jpg-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&temp_dir).unwrap();
        let path = temp_dir.join("sample.jpg");
        let image = image::RgbImage::new(16, 12);
        image.save(&path).unwrap();

        let info = decode_image_for_validation(&path).unwrap();
        assert_eq!(info.width, 16);
        assert_eq!(info.height, 12);
        assert_eq!(info.channels, 3);

        fs::remove_dir_all(temp_dir).unwrap();
    }
}
