//! Zweck: Referenz über beide Hemisphären und alle Slices verteilt vergleichen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use crate::{
    raster::inspect_setup_raster,
    reference::numeric,
    scv6::{decode_scan_slice, inspect_scan_rows},
};
use e57::{E57Reader, RecordName};
use serde::Serialize;
use std::path::Path;

const SAMPLE_STRIDE: u64 = 1024;
const MAX_SAMPLES: u64 = 1_000_000;
const HALF_COUNT: usize = 2;
const SHIFTS: [isize; 5] = [-2, -1, 0, 1, 2];

#[derive(Clone)]
struct Sample {
    raw_row: usize,
    raw_col: usize,
    xyz: [f64; 3],
}

#[derive(Default)]
struct Accumulator {
    range: Vec<f64>,
    xyz: Vec<f64>,
}

#[derive(Serialize)]
pub struct GridCell {
    pub slice_index: usize,
    pub hemisphere: usize,
    pub row_order: &'static str,
    pub raw_column_shift: isize,
    pub selected: usize,
    pub matched_common: usize,
    pub range_rms_m: Option<f64>,
    pub range_p95_m: Option<f64>,
    pub xyz_tilt_rms_m: Option<f64>,
    pub xyz_tilt_median_m: Option<f64>,
    pub xyz_tilt_p95_m: Option<f64>,
    pub xyz_tilt_max_m: Option<f64>,
}

#[derive(Serialize)]
pub struct GridReport {
    pub source: String,
    pub reference: String,
    pub reference_records_read: u64,
    pub sampled_records: u64,
    pub invalid_sampled_records: u64,
    pub sample_stride: u64,
    pub geometry_verified: bool,
    pub method: &'static str,
    pub cells: Vec<GridCell>,
    pub residual_diagnostics: crate::residuals::ResidualReport,
    pub direction_diagnostics: crate::direction_probe::DirectionReport,
    pub frozen_profile_report: Option<String>,
}

fn raster_index(value: f64, size: usize) -> Result<usize, String> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value >= size as f64 {
        return Err("Referenzindex außerhalb des erwarteten Rasters".into());
    }
    Ok(value as usize)
}

fn mapping(
    row: usize,
    column: usize,
    width: usize,
    height: usize,
    reverse: bool,
) -> (usize, usize, usize) {
    let hemisphere = column / height;
    let mut raw_row = column % height;
    if reverse {
        raw_row = height - 1 - raw_row;
    }
    let raw_col = if hemisphere == 0 {
        width / HALF_COUNT - row
    } else {
        width / HALF_COUNT + row
    };
    (hemisphere, raw_row, raw_col)
}

pub(crate) fn tilt_matrix(setup: &Path) -> Result<[[f64; 3]; 3], String> {
    let xml = crate::read_xml(&setup.join(crate::TOC))?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    let text = doc
        .descendants()
        .find(|n| n.has_tag_name("Tilt"))
        .and_then(|n| n.text())
        .ok_or("Tilt-Matrix fehlt")?;
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if value["Linear"][0] != "Matrix3x3" {
        return Err("Unbekannte Tilt-Konvention".into());
    }
    let text = value["Linear"][1]
        .as_str()
        .ok_or("Tilt-Matrix fehlt")?
        .replace("][", "],[");
    let matrix: [[f64; 3]; 3] = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let pose: [[f64; 4]; 4] = std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            if r < 3 && c < 3 {
                matrix[r][c]
            } else if r == 3 && c == 3 {
                1.0
            } else {
                0.0
            }
        })
    });
    crate::parse_pose(&serde_json::to_string(&pose).map_err(|e| e.to_string())?)?;
    Ok(matrix)
}

fn quantile(sorted: &[f64], percent: usize) -> Option<f64> {
    const PERCENT: usize = 100;
    if sorted.is_empty() {
        None
    } else {
        sorted
            .get((sorted.len() * percent).div_ceil(PERCENT) - 1)
            .copied()
    }
}
fn rms(values: &[f64]) -> Option<f64> {
    (!values.is_empty())
        .then(|| (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt())
}

/// Liest die Referenz vollständig, vergleicht aber nur jeden 1024. Datensatz.
pub fn compare_grid(setup: &Path, reference: &Path) -> Result<GridReport, String> {
    compare_grid_with_profile(setup, reference, None)
}

fn profile_from_json(json: &serde_json::Value) -> Result<[f64; 6], String> {
    let models = json["direction_diagnostics"]["models"]
        .as_array()
        .ok_or("Richtungsmodelle fehlen im vollständigen Vergleichsbericht")?;
    let matches: Vec<_> = models
        .iter()
        .filter(|model| model["model"] == "profile_tangents_1_sin_el_cos_el")
        .collect();
    if matches.len() != 1 {
        return Err("Genau ein angepasstes Profilmodell erforderlich".into());
    }
    let coefficients: [f64; 6] = serde_json::from_value(matches[0]["coefficients_rad"].clone())
        .map_err(|e| e.to_string())?;
    if coefficients.iter().any(|v| !v.is_finite()) {
        return Err("Nicht endliche Profilkoeffizienten".into());
    }
    Ok(coefficients)
}

/// Optional: unveränderte Profilkoeffizienten eines anderen Standpunkts prüfen.
pub fn compare_grid_with_profile(
    setup: &Path,
    reference: &Path,
    profile_report: Option<&Path>,
) -> Result<GridReport, String> {
    const REPORT_LIMIT: u64 = 8 * 1024 * 1024;
    let frozen_profile = profile_report
        .map(|path| {
            if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > REPORT_LIMIT {
                return Err("Profilbericht überschreitet Größenlimit".into());
            }
            let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            let json: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
                .map_err(|e| e.to_string())?;
            let source = json["source"]
                .as_str()
                .ok_or("Quellstandpunkt im Profilbericht fehlt")?;
            if Path::new(source)
                .canonicalize()
                .map_err(|e| e.to_string())?
                == setup.canonicalize().map_err(|e| e.to_string())?
            {
                return Err("Übertragungsprüfung benötigt einen anderen Standpunkt".into());
            }
            profile_from_json(&json)
        })
        .transpose()?;
    let raster = inspect_setup_raster(setup)?;
    let width = usize::try_from(raster.parameters.vertical_pixels).map_err(|e| e.to_string())?;
    let height = usize::try_from(raster.parameters.horizontal_pixels).map_err(|e| e.to_string())?;
    if !width.is_multiple_of(HALF_COUNT) {
        return Err("Gerade Rohdatenbreite erforderlich".into());
    }
    let tilt = tilt_matrix(setup)?;
    let mut reader = E57Reader::from_file(reference).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzpunktwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    if cloud.records.div_ceil(SAMPLE_STRIDE) > MAX_SAMPLES {
        return Err("Referenz überschreitet Stichprobenlimit".into());
    }
    let bounds = cloud
        .index_bounds
        .as_ref()
        .ok_or("Referenz-Rastergrenzen fehlen")?;
    if bounds.row_min != Some(0)
        || bounds.column_min != Some(0)
        || bounds.row_max != Some((width / HALF_COUNT - 1) as i64)
        || bounds.column_max != Some((height * HALF_COUNT - 1) as i64)
    {
        return Err("Referenzraster passt nicht zur Hemisphärenhypothese".into());
    }
    let index = |name: RecordName| {
        cloud
            .prototype
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| format!("Attribut fehlt: {name:?}"))
    };
    let ri = index(RecordName::RowIndex)?;
    let ci = index(RecordName::ColumnIndex)?;
    let xyz_indices = [
        index(RecordName::CartesianX)?,
        index(RecordName::CartesianY)?,
        index(RecordName::CartesianZ)?,
    ];
    let invalid = index(RecordName::CartesianInvalidState).ok();
    // Drei unabhängige Gruppen: erste Hälfte direkt, zweite direkt, zweite rückwärts.
    let mut buckets: Vec<[Vec<Sample>; 3]> = raster
        .slices
        .iter()
        .map(|_| std::array::from_fn(|_| Vec::new()))
        .collect();
    let mut report = GridReport {
        source: setup.display().to_string(),
        reference: reference.display().to_string(),
        reference_records_read: 0,
        sampled_records: 0,
        invalid_sampled_records: 0,
        sample_stride: SAMPLE_STRIDE,
        geometry_verified: false,
        method: "Jeder 1024. E57-Datensatz; lokale XYZ ohne E57-Pose; XML-Tilt vorwärts. Zweite Hälfte mit direkter und umgekehrter Rohzeile. Pro Gruppe gemeinsame positive Nachbarpunkte für Spaltenverschiebungen -2..2. Keine Kinematikkorrektur und keine Genauigkeitsfreigabe.",
        cells: Vec::new(),
        residual_diagnostics: Default::default(),
        direction_diagnostics: Default::default(),
        frozen_profile_report: profile_report.map(|p| p.display().to_string()),
    };
    for (record, values) in reader
        .pointcloud_raw(cloud)
        .map_err(|e| e.to_string())?
        .enumerate()
    {
        let values = values.map_err(|e| e.to_string())?;
        report.reference_records_read += 1;
        if !(record as u64).is_multiple_of(SAMPLE_STRIDE) {
            continue;
        }
        report.sampled_records += 1;
        let value = |i: usize| numeric(&values[i], &cloud.prototype[i].data_type);
        let row = raster_index(value(ri), width / HALF_COUNT)?;
        let column = raster_index(value(ci), height * HALF_COUNT)?;
        let xyz = xyz_indices.map(value);
        if invalid.is_some_and(|i| value(i) != 0.0) || xyz.iter().any(|x| !x.is_finite()) {
            report.invalid_sampled_records += 1;
            continue;
        }
        for reverse in [false, true] {
            if reverse && column < height {
                continue;
            }
            let (hemisphere, raw_row, raw_col) = mapping(row, column, width, height, reverse);
            let slice_index = raster
                .slices
                .iter()
                .position(|s| {
                    raw_row as u64 >= s.row_offset
                        && (raw_row as u64) < s.row_offset + u64::from(s.rows)
                })
                .ok_or("Rohzeile keinem Slice zugeordnet")?;
            let group = if reverse { 2 } else { hemisphere };
            buckets[slice_index][group].push(Sample {
                raw_row: raw_row - raster.slices[slice_index].row_offset as usize,
                raw_col,
                xyz,
            });
        }
    }
    if report.reference_records_read != cloud.records {
        return Err("Referenz nicht vollständig gelesen".into());
    }
    eprintln!(
        "{} Referenzdatensätze gelesen; {} Stichproben. Vergleiche Rohdaten-Slices.",
        report.reference_records_read, report.sampled_records
    );
    let mut diagnostics = crate::residuals::Diagnostics::default();
    let mut direction_probe = crate::direction_probe::DirectionProbe::default();
    for (slice_index, placement) in raster.slices.iter().enumerate() {
        let path = setup.join(&placement.filename);
        let slice = decode_scan_slice(&path)?;
        let metadata = inspect_scan_rows(&path)?;
        if metadata
            .rows
            .first()
            .is_none_or(|r| u64::from(r.prefix.row_offset_candidate) != placement.row_offset)
        {
            return Err("Restblock-Zeilenoffset passt nicht zum Slice".into());
        }
        for (group, samples) in buckets[slice_index].iter().enumerate() {
            let mut sums: [Accumulator; SHIFTS.len()] =
                std::array::from_fn(|_| Accumulator::default());
            for sample in samples {
                let positions = SHIFTS.map(|shift| {
                    sample
                        .raw_col
                        .checked_add_signed(shift)
                        .filter(|&c| c < width)
                        .map(|c| (c, f64::from(slice.ranges[sample.raw_row * width + c])))
                        .filter(|(_, r)| r.is_finite() && *r > 0.0)
                });
                if positions.iter().any(Option::is_none) {
                    continue;
                }
                let p = metadata.rows[sample.raw_row].prefix.raw_f64;
                let reference_range = sample.xyz.iter().map(|v| v * v).sum::<f64>().sqrt();
                for (sum, position) in sums.iter_mut().zip(positions) {
                    let (column, range) = position.ok_or("Interner Zuordnungsfehler")?;
                    let az = p[0] + column as f64 * p[2];
                    let el = p[1] + column as f64 * p[3];
                    let point = [
                        range * el.cos() * az.sin(),
                        range * el.cos() * az.cos(),
                        range * el.sin(),
                    ];
                    let rotated =
                        tilt.map(|row| row.into_iter().zip(point).map(|(a, b)| a * b).sum::<f64>());
                    if group < HALF_COUNT && column == sample.raw_col {
                        // Inverse einer geprüften Rotationsmatrix: Transponierte.
                        let local_reference = std::array::from_fn(|i| {
                            (0..3).map(|j| tilt[j][i] * sample.xyz[j]).sum()
                        });
                        direction_probe.observe(slice_index, group, az, el, range, local_reference);
                        diagnostics.observe(crate::residuals::ResidualPoint {
                            hemisphere: group,
                            slice_index,
                            raw_global_row: placement.row_offset as usize + sample.raw_row,
                            raw_column: column,
                            reference_xyz_m: sample.xyz,
                            predicted_xyz_m: rotated,
                            signed_range_error_m: 0.0,
                            xyz_error_m: 0.0,
                        });
                    }
                    sum.range.push((range - reference_range).abs());
                    sum.xyz.push(
                        (0..3)
                            .map(|i| (rotated[i] - sample.xyz[i]).powi(2))
                            .sum::<f64>()
                            .sqrt(),
                    );
                }
            }
            for (shift, mut sum) in SHIFTS.into_iter().zip(sums) {
                sum.range.sort_by(f64::total_cmp);
                sum.xyz.sort_by(f64::total_cmp);
                report.cells.push(GridCell {
                    slice_index,
                    hemisphere: usize::from(group != 0),
                    row_order: if group == 2 { "reversed" } else { "direct" },
                    raw_column_shift: shift,
                    selected: samples.len(),
                    matched_common: sum.xyz.len(),
                    range_rms_m: rms(&sum.range),
                    range_p95_m: quantile(&sum.range, 95),
                    xyz_tilt_rms_m: rms(&sum.xyz),
                    xyz_tilt_median_m: quantile(&sum.xyz, 50),
                    xyz_tilt_p95_m: quantile(&sum.xyz, 95),
                    xyz_tilt_max_m: sum.xyz.last().copied(),
                });
            }
        }
        eprintln!(
            "Slice {} von {} geprüft",
            slice_index + 1,
            raster.slices.len()
        );
    }
    report.residual_diagnostics = diagnostics.finish();
    report.direction_diagnostics = direction_probe.finish(frozen_profile);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_profile_requires_one_complete_model() {
        let model = serde_json::json!({"model": "profile_tangents_1_sin_el_cos_el", "coefficients_rad": [1e-3, 0.0, 0.0, 0.0, 0.0, 0.0]});
        let report = |models| serde_json::json!({"direction_diagnostics": {"models": models}});
        assert_eq!(
            profile_from_json(&report(vec![model.clone()])).unwrap()[0],
            1e-3
        );
        assert!(profile_from_json(&report(vec![model.clone(), model])).is_err());
        for coefficients in [
            serde_json::json!(null),
            serde_json::json!([0, 0]),
            serde_json::json!([0, 0, 0, 0, 0, "NaN"]),
        ] {
            assert!(profile_from_json(&report(vec![serde_json::json!({"model": "profile_tangents_1_sin_el_cos_el", "coefficients_rad": coefficients})])).is_err());
        }
    }
    #[test]
    fn mapping_keeps_hemispheres_and_reverse_order_distinct() {
        assert_eq!(mapping(0, 0, 100, 20, false), (0, 0, 50));
        assert_eq!(mapping(49, 19, 100, 20, false), (0, 19, 1));
        assert_eq!(mapping(49, 20, 100, 20, false), (1, 0, 99));
        assert_eq!(mapping(49, 20, 100, 20, true), (1, 19, 99));
        assert_eq!(mapping(0, 39, 100, 20, true), (1, 0, 50));
    }
    #[test]
    fn indices_and_empty_statistics_are_checked() {
        for bad in [-1.0, 20.0, 0.5, f64::NAN, f64::INFINITY] {
            assert!(raster_index(bad, 20).is_err());
        }
        assert_eq!(raster_index(19.0, 20).unwrap(), 19);
        assert_eq!(quantile(&[], 95), None);
        assert_eq!(rms(&[]), None);
        assert_eq!(quantile(&[1.0, 2.0, 3.0, 4.0], 50), Some(2.0));
    }
}
