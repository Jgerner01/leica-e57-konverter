//! Zweck: Referenz-E57 ohne Pose-Anwendung auf Metadaten und Rohpunktattribute prüfen.
//! Hardware: Windows-PC. Autor: Codex für Johann Gerner.
use e57::{E57Reader, RecordDataType, RecordValue};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

const SAMPLE_COUNT: usize = 16;

#[derive(Serialize)]
pub struct CloudReference {
    pub name: Option<String>,
    pub guid: Option<String>,
    pub points: u64,
    pub metadata: String,
    pub samples_local: Vec<BTreeMap<String, f64>>,
}
#[derive(Serialize)]
pub struct ReferenceReport {
    pub clouds: Vec<CloudReference>,
    pub images: Vec<String>,
    pub coordinate_metadata: Option<String>,
}

/// Rohwerte werden entsprechend dem E57-Prototyp skaliert, jedoch nicht transformiert.
pub fn numeric(value: &RecordValue, data_type: &RecordDataType) -> f64 {
    match value {
        RecordValue::Single(value) => f64::from(*value),
        RecordValue::Double(value) => *value,
        RecordValue::Integer(value) => *value as f64,
        RecordValue::ScaledInteger(value) => match data_type {
            RecordDataType::ScaledInteger { scale, offset, .. } => *value as f64 * scale + offset,
            _ => f64::NAN,
        },
    }
}

pub fn inspect_reference(path: &Path) -> Result<ReferenceReport, String> {
    let mut reader = E57Reader::from_file(path).map_err(|e| e.to_string())?;
    let mut report = ReferenceReport {
        clouds: Vec::new(),
        images: reader
            .images()
            .iter()
            .map(|image| format!("{image:#?}"))
            .collect(),
        coordinate_metadata: reader.coordinate_metadata().map(str::to_owned),
    };
    for cloud in reader.pointclouds() {
        let mut samples_local = Vec::new();
        for values in reader
            .pointcloud_raw(&cloud)
            .map_err(|e| e.to_string())?
            .take(SAMPLE_COUNT)
        {
            let values = values.map_err(|e| e.to_string())?;
            samples_local.push(
                cloud
                    .prototype
                    .iter()
                    .zip(values.iter())
                    .map(|(field, value)| {
                        (
                            format!("{:?}", field.name),
                            numeric(value, &field.data_type),
                        )
                    })
                    .collect(),
            );
        }
        report.clouds.push(CloudReference {
            name: cloud.name.clone(),
            guid: cloud.guid.clone(),
            points: cloud.records,
            metadata: format!("{cloud:#?}"),
            samples_local,
        });
    }
    Ok(report)
}

const MAX_COMPARISON_RECORDS: usize = 100_000;
const RASTER_HALF: usize = 2;
const PIXEL_SHIFTS: [i32; 5] = [-2, -1, 0, 1, 2];

#[derive(Serialize)]
pub struct PixelShiftComparison {
    pub raw_column_shift: i32,
    pub matched: usize,
    pub range_rms_m: Option<f64>,
    pub tilt_xyz_rms_m: Option<f64>,
}

#[derive(Serialize)]
pub struct GeometryComparison {
    pub hypothesis: &'static str,
    pub reference_name: Option<String>,
    pub source_slice: String,
    pub scope: &'static str,
    pub geometry_verified: bool,
    pub reference_records_read: usize,
    pub matched: usize,
    pub skipped_invalid_or_outside: usize,
    pub range_rms_m: Option<f64>,
    pub range_max_abs_m: Option<f64>,
    pub xyz_rms_m: Option<f64>,
    pub xyz_max_m: Option<f64>,
    pub mean_xyz_residual_m: Option<[f64; 3]>,
    pub tilt_forward_rms_m: Option<f64>,
    pub tilt_transposed_rms_m: Option<f64>,
    pub reference_row_span: Option<[usize; 2]>,
    pub reference_column_span: Option<[usize; 2]>,
    pub range_abs_median_m: Option<f64>,
    pub range_abs_p95_m: Option<f64>,
    pub tilt_xyz_median_m: Option<f64>,
    pub tilt_xyz_p95_m: Option<f64>,
    pub tilt_xyz_max_m: Option<f64>,
    pub pixel_shift_comparison: Vec<PixelShiftComparison>,
}

/// Prüft eine explizite Arbeitshypothese am ersten Slice, ohne Kalibrierfreigabe.
/// E57-Pose wird bewusst nicht auf die scannerlokalen Referenzpunkte angewandt.
pub fn compare_first_slice(
    slice_path: &Path,
    reference: &Path,
) -> Result<GeometryComparison, String> {
    use e57::RecordName;
    let slice = crate::scv6::decode_scan_slice(slice_path)?;
    let rows = crate::scv6::inspect_scan_rows(slice_path)?;
    if rows
        .rows
        .first()
        .is_none_or(|r| r.prefix.row_offset_candidate != 0)
    {
        return Err("Vergleich verlangt den ersten Slice mit Zeilenoffset null".into());
    }
    let columns = slice.container.columns as usize;
    if !columns.is_multiple_of(RASTER_HALF) {
        return Err("Ungerade Rasterbreite nicht unterstützt".into());
    }
    let half = columns / RASTER_HALF;
    let xml = crate::read_xml(
        &slice_path
            .parent()
            .ok_or("Standpunktpfad fehlt")?
            .join(crate::TOC),
    )?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    let tilt = doc
        .descendants()
        .find(|n| n.has_tag_name("Tilt"))
        .and_then(|n| n.text())
        .map(|text| -> Result<[[f64; 3]; 3], String> {
            let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
            if value["Linear"][0] != "Matrix3x3" {
                return Err("Unbekannter Tilt-Matrixtyp".into());
            }
            let matrix = value["Linear"][1]
                .as_str()
                .ok_or("Tilt-Matrix fehlt")?
                .replace("][", "],[");
            let rotation: [[f64; 3]; 3] =
                serde_json::from_str(&matrix).map_err(|e| e.to_string())?;
            let homogeneous: [[f64; 4]; 4] = std::array::from_fn(|r| {
                std::array::from_fn(|c| {
                    if r < 3 && c < 3 {
                        rotation[r][c]
                    } else if r == 3 && c == 3 {
                        1.0
                    } else {
                        0.0
                    }
                })
            });
            crate::parse_pose(&serde_json::to_string(&homogeneous).map_err(|e| e.to_string())?)?;
            Ok(rotation)
        })
        .transpose()?;
    let mut reader = E57Reader::from_file(reference).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzpunktwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    let raster =
        crate::raster::inspect_setup_raster(slice_path.parent().ok_or("Standpunktpfad fehlt")?)?;
    let bounds = cloud
        .index_bounds
        .as_ref()
        .ok_or("Referenz-Rastergrenzen fehlen")?;
    if bounds.row_min != Some(0)
        || bounds.column_min != Some(0)
        || bounds.row_max != Some(half as i64 - 1)
        || bounds.column_max
            != Some((raster.parameters.horizontal_pixels * RASTER_HALF as u64) as i64 - 1)
    {
        return Err(
            "Referenzraster passt nicht zur untersuchten Zwei-Hemisphären-Hypothese".into(),
        );
    }
    let index = |name: RecordName| {
        cloud
            .prototype
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| format!("Referenzattribut fehlt: {name:?}"))
    };
    let coords = [
        index(RecordName::CartesianX)?,
        index(RecordName::CartesianY)?,
        index(RecordName::CartesianZ)?,
    ];
    let ri = index(RecordName::RowIndex)?;
    let ci = index(RecordName::ColumnIndex)?;
    let invalid = index(RecordName::CartesianInvalidState).ok();
    let mut result = GeometryComparison {
        hypothesis: "Erste Hemisphäre: raw_row=E57.column, raw_col=raw_width/2-E57.row; az=p0+raw_col*p2, el=p1+raw_col*p3; XYZ=(r*cos(el)*sin(az),r*cos(el)*cos(az),r*sin(el)). Keine Kinematikkorrektur.",
        reference_name: cloud.name.clone(),
        source_slice: slice_path.display().to_string(),
        scope: "Maximal die ersten 100000 Referenzdatensätze; nur erste Hemisphäre innerhalb des ersten Rohdaten-Slices. Keine Vollscan- oder Genauigkeitsfreigabe. Zuordnung ist eine geprüfte Hypothese, kein Nachweis jeder Punktkorrespondenz.",
        geometry_verified: false,
        reference_records_read: 0,
        matched: 0,
        skipped_invalid_or_outside: 0,
        range_rms_m: None,
        range_max_abs_m: None,
        xyz_rms_m: None,
        xyz_max_m: None,
        mean_xyz_residual_m: None,
        tilt_forward_rms_m: None,
        tilt_transposed_rms_m: None,
        reference_row_span: None,
        reference_column_span: None,
        range_abs_median_m: None,
        range_abs_p95_m: None,
        tilt_xyz_median_m: None,
        tilt_xyz_p95_m: None,
        tilt_xyz_max_m: None,
        pixel_shift_comparison: Vec::new(),
    };
    let (mut range_sum, mut xyz_sum, mut range_max, mut xyz_max) =
        (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    let mut residual_sum = [0.0; 3];
    let mut tilt_sums = [0.0_f64; 2];
    let mut range_errors = Vec::new();
    let mut tilt_errors = Vec::new();
    let mut shift_sums = [(0_usize, 0.0_f64, 0.0_f64); PIXEL_SHIFTS.len()];
    for values in reader
        .pointcloud_raw(cloud)
        .map_err(|e| e.to_string())?
        .take(MAX_COMPARISON_RECORDS)
    {
        let values = values.map_err(|e| e.to_string())?;
        result.reference_records_read += 1;
        let value = |i: usize| numeric(&values[i], &cloud.prototype[i].data_type);
        let row = value(ri);
        let col = value(ci);
        if !row.is_finite()
            || !col.is_finite()
            || row < 0.0
            || row > half as f64
            || col < 0.0
            || col >= slice.container.rows as f64
            || row.fract() != 0.0
            || col.fract() != 0.0
            || invalid.is_some_and(|i| value(i) != 0.0)
        {
            result.skipped_invalid_or_outside += 1;
            continue;
        }
        let raw_col = half - row as usize;
        let raw_row = col as usize;
        let range = f64::from(slice.ranges[raw_row * columns + raw_col]);
        let reference_xyz = coords.map(value);
        if !range.is_finite() || range <= 0.0 || reference_xyz.iter().any(|v| !v.is_finite()) {
            result.skipped_invalid_or_outside += 1;
            continue;
        }
        let p = rows.rows[raw_row].prefix.raw_f64;
        update_span(&mut result.reference_row_span, row as usize);
        update_span(&mut result.reference_column_span, col as usize);
        let reference_range = reference_xyz.iter().map(|v| v * v).sum::<f64>().sqrt();
        // Gemeinsame Punktmenge für alle Verschiebungen: kein Vorteil durch Auslassen ungültiger Nachbarwerte.
        let shifted = PIXEL_SHIFTS.map(|shift| {
            raw_col
                .checked_add_signed(shift as isize)
                .filter(|&c| c < columns)
                .map(|c| (c, f64::from(slice.ranges[raw_row * columns + c])))
                .filter(|(_, r)| r.is_finite() && *r > 0.0)
        });
        if shifted.iter().all(Option::is_some) {
            for (sum, entry) in shift_sums.iter_mut().zip(shifted) {
                let (c, r) = entry.ok_or("Interner Fehler bei Pixelverschiebung")?;
                let az = p[0] + c as f64 * p[2];
                let el = p[1] + c as f64 * p[3];
                let point = [
                    r * el.cos() * az.sin(),
                    r * el.cos() * az.cos(),
                    r * el.sin(),
                ];
                sum.0 += 1;
                sum.1 += (r - reference_range).powi(2);
                if let Some(matrix) = tilt {
                    let rotated = rotate(matrix, point);
                    sum.2 += (0..3)
                        .map(|i| (rotated[i] - reference_xyz[i]).powi(2))
                        .sum::<f64>();
                }
            }
        }
        let az = p[0] + raw_col as f64 * p[2];
        let el = p[1] + raw_col as f64 * p[3];
        let xyz = [
            range * el.cos() * az.sin(),
            range * el.cos() * az.cos(),
            range * el.sin(),
        ];
        let delta = std::array::from_fn::<_, 3, _>(|i| xyz[i] - reference_xyz[i]);
        if let Some(matrix) = tilt {
            let rotated = rotate(matrix, xyz);
            tilt_errors.push(
                (0..3)
                    .map(|i| (rotated[i] - reference_xyz[i]).powi(2))
                    .sum::<f64>()
                    .sqrt(),
            );
            for (mode, sum) in tilt_sums.iter_mut().enumerate() {
                for i in 0..3 {
                    let rotated: f64 = (0..3)
                        .map(|j| {
                            if mode == 0 {
                                matrix[i][j] * xyz[j]
                            } else {
                                matrix[j][i] * xyz[j]
                            }
                        })
                        .sum();
                    *sum += (rotated - reference_xyz[i]).powi(2);
                }
            }
        }
        let xyz_squared = delta.iter().map(|v| v * v).sum::<f64>();
        let range_delta = range - reference_xyz.iter().map(|v| v * v).sum::<f64>().sqrt();
        range_sum += range_delta.powi(2);
        range_errors.push(range_delta.abs());
        xyz_sum += xyz_squared;
        range_max = range_max.max(range_delta.abs());
        xyz_max = xyz_max.max(xyz_squared.sqrt());
        for i in 0..3 {
            residual_sum[i] += delta[i];
        }
        result.matched += 1;
    }
    if result.matched > 0 {
        let count = result.matched as f64;
        result.range_rms_m = Some((range_sum / count).sqrt());
        result.range_max_abs_m = Some(range_max);
        result.xyz_rms_m = Some((xyz_sum / count).sqrt());
        result.xyz_max_m = Some(xyz_max);
        result.mean_xyz_residual_m = Some(residual_sum.map(|v| v / count));
        if tilt.is_some() {
            result.tilt_forward_rms_m = Some((tilt_sums[0] / count).sqrt());
            result.tilt_transposed_rms_m = Some((tilt_sums[1] / count).sqrt());
        }
    }
    range_errors.sort_by(f64::total_cmp);
    tilt_errors.sort_by(f64::total_cmp);
    result.range_abs_median_m = percentile(&range_errors, 50);
    result.range_abs_p95_m = percentile(&range_errors, 95);
    result.tilt_xyz_median_m = percentile(&tilt_errors, 50);
    result.tilt_xyz_p95_m = percentile(&tilt_errors, 95);
    result.tilt_xyz_max_m = tilt_errors.last().copied();
    result.pixel_shift_comparison = PIXEL_SHIFTS
        .into_iter()
        .zip(shift_sums)
        .map(|(shift, (count, range, xyz))| PixelShiftComparison {
            raw_column_shift: shift,
            matched: count,
            range_rms_m: (count > 0).then(|| (range / count as f64).sqrt()),
            tilt_xyz_rms_m: (count > 0 && tilt.is_some()).then(|| (xyz / count as f64).sqrt()),
        })
        .collect();
    Ok(result)
}

fn rotate(matrix: [[f64; 3]; 3], point: [f64; 3]) -> [f64; 3] {
    matrix.map(|row| row.into_iter().zip(point).map(|(a, b)| a * b).sum())
}

fn update_span(span: &mut Option<[usize; 2]>, value: usize) {
    match span {
        Some([min, max]) => {
            *min = (*min).min(value);
            *max = (*max).max(value);
        }
        None => *span = Some([value, value]),
    }
}

// Nearest-rank-Quantil; Eingabe muss aufsteigend sortiert sein.
fn percentile(sorted: &[f64], percent: usize) -> Option<f64> {
    const PERCENT_SCALE: usize = 100;
    if sorted.is_empty() || percent == 0 || percent > PERCENT_SCALE {
        return None;
    }
    sorted
        .get((sorted.len() * percent).div_ceil(PERCENT_SCALE) - 1)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_statistics_handle_empty_data_and_outliers() {
        assert_eq!(percentile(&[], 95), None);
        assert_eq!(percentile(&[1.0, 2.0, 3.0, 100.0], 50), Some(2.0));
        assert_eq!(percentile(&[1.0, 2.0, 3.0, 100.0], 95), Some(100.0));
        let mut span = None;
        for value in [9, 3, 11, 5] {
            update_span(&mut span, value);
        }
        assert_eq!(span, Some([3, 11]));
        assert_eq!(
            rotate(
                [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                [2.0, 3.0, 4.0]
            ),
            [-3.0, 2.0, 4.0]
        );
    }

    #[test]
    fn reference_coordinates_apply_scale_and_offset_exactly_once() {
        let data_type = RecordDataType::ScaledInteger {
            min: -1_000_000,
            max: 1_000_000,
            scale: 0.00001,
            offset: 2.0,
        };
        assert!(
            (numeric(&RecordValue::ScaledInteger(-123_456), &data_type) - 0.76544).abs() < 1e-12
        );
        assert_eq!(
            numeric(
                &RecordValue::Integer(255),
                &RecordDataType::Integer { min: 0, max: 255 }
            ),
            255.0
        );
    }

    #[test]
    fn floating_coordinates_are_not_scaled_using_integer_metadata() {
        let data_type = RecordDataType::Double {
            min: None,
            max: None,
        };
        assert_eq!(numeric(&RecordValue::Double(-12.5), &data_type), -12.5);
        assert_eq!(numeric(&RecordValue::Single(0.5), &data_type), 0.5);
    }
}
