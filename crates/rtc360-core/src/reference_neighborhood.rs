//! Zweck: Größte Referenzabweichungen in der lokalen Rohdatenumgebung prüfen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use crate::{
    packed_rows::decode_packed_row,
    raster::inspect_setup_raster,
    residuals::ResidualPoint,
    scv6::{decode_scan_slice, inspect_scan_rows, read_block},
};
use serde::Serialize;
use std::{collections::BTreeMap, fs::File, path::Path};

const REPORT_LIMIT: u64 = 8 * 1024 * 1024;
const MAX_POINTS: usize = 20;
const WINDOW_RADIUS: isize = 2;
const WINDOW_SIZE: usize = (WINDOW_RADIUS * 2 + 1) as usize;
const MASK_BLOCK: usize = 0;
const SPARSE_BLOCK: usize = 1;
const RUN_BLOCK: usize = 3;
const NIBBLE_BLOCK: usize = 4;
const BITS_PER_BYTE: usize = 8;
const RLE_PAIR_BYTES: usize = 2;
const NIBBLES_PER_BYTE: usize = 2;

#[derive(Serialize)]
pub struct Neighborhood {
    pub original_error: ResidualPoint,
    pub source_slice: String,
    pub center_range_m: f64,
    pub reference_range_m: f64,
    pub signed_center_error_m: f64,
    pub ranges_m: [[Option<f32>; WINDOW_SIZE]; WINDOW_SIZE],
    pub positive_window_samples: usize,
    pub window_min_m: Option<f64>,
    pub window_max_m: Option<f64>,
    pub window_span_m: Option<f64>,
    pub reference_inside_window_range: bool,
    pub center_intensity: u8,
    pub center_sparse_raw: Option<u8>,
    pub center_run_raw: u8,
    pub center_nibble_raw: u8,
    pub neighbor_median_m: Option<f64>,
    pub neighbor_mad_m: Option<f64>,
    pub center_minus_neighbor_median_m: Option<f64>,
}

#[derive(Serialize)]
pub struct NeighborhoodReport {
    pub source: String,
    pub comparison_report: String,
    pub method: &'static str,
    pub selection: &'static str,
    pub neighborhoods: Vec<Neighborhood>,
}

fn window(
    ranges: &[f32],
    rows: usize,
    columns: usize,
    row: usize,
    column: usize,
) -> [[Option<f32>; WINDOW_SIZE]; WINDOW_SIZE] {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let rr = row.checked_add_signed(r as isize - WINDOW_RADIUS)?;
            let cc = column.checked_add_signed(c as isize - WINDOW_RADIUS)?;
            if rr >= rows || cc >= columns {
                return None;
            }
            let value = ranges[rr * columns + cc];
            value.is_finite().then_some(value)
        })
    })
}

fn median(values: &mut [f64]) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.is_empty() {
        None
    } else if values.len().is_multiple_of(2) {
        Some((values[middle - 1] + values[middle]) / 2.0)
    } else {
        Some(values[middle])
    }
}

fn neighbor_statistics(
    values: &[[Option<f32>; WINDOW_SIZE]; WINDOW_SIZE],
) -> (Option<f64>, Option<f64>) {
    let mut neighbors: Vec<f64> = values
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells.iter().enumerate().filter_map(move |(column, value)| {
                if row == WINDOW_RADIUS as usize && column == WINDOW_RADIUS as usize {
                    return None;
                }
                value.filter(|v| v.is_finite() && *v > 0.0).map(f64::from)
            })
        })
        .collect();
    let middle = median(&mut neighbors);
    let mad = middle
        .and_then(|m| median(&mut neighbors.iter().map(|v| (v - m).abs()).collect::<Vec<_>>()));
    (middle, mad)
}

pub fn inspect_outliers(setup: &Path, comparison: &Path) -> Result<NeighborhoodReport, String> {
    inspect_selected_outliers(setup, comparison, "largest_errors")
}

pub fn inspect_range_outliers(
    setup: &Path,
    comparison: &Path,
) -> Result<NeighborhoodReport, String> {
    inspect_selected_outliers(setup, comparison, "largest_range_errors")
}

pub fn inspect_controls(setup: &Path, comparison: &Path) -> Result<NeighborhoodReport, String> {
    inspect_selected_outliers(setup, comparison, "control_points")
}

fn inspect_selected_outliers(
    setup: &Path,
    comparison: &Path,
    selection: &'static str,
) -> Result<NeighborhoodReport, String> {
    if std::fs::metadata(comparison)
        .map_err(|e| e.to_string())?
        .len()
        > REPORT_LIMIT
    {
        return Err("Vergleichsbericht überschreitet Größenlimit".into());
    }
    let text = std::fs::read_to_string(comparison).map_err(|e| e.to_string())?;
    let json: serde_json::Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let recorded_source = json["source"]
        .as_str()
        .ok_or("Quellpfad fehlt im Vergleichsbericht")?;
    let root = setup.canonicalize().map_err(|e| e.to_string())?;
    if Path::new(recorded_source)
        .canonicalize()
        .map_err(|e| e.to_string())?
        != root
    {
        return Err("Vergleichsbericht gehört zu einem anderen Standpunkt".into());
    }
    let values = json["residual_diagnostics"][selection]
        .as_array()
        .ok_or("Einzelfehler fehlen im Vergleichsbericht")?;
    if values.len() > MAX_POINTS {
        return Err("Zu viele Einzelfehler im Bericht".into());
    }
    let points: Vec<ResidualPoint> =
        serde_json::from_value(serde_json::Value::Array(values.clone()))
            .map_err(|e| e.to_string())?;
    let raster = inspect_setup_raster(&root)?;
    let mut groups: BTreeMap<usize, Vec<ResidualPoint>> = BTreeMap::new();
    for point in points {
        let placement = raster
            .slices
            .get(point.slice_index)
            .ok_or("Slice-Index außerhalb des Projekts")?;
        if point.raw_global_row < placement.row_offset as usize
            || point.raw_global_row >= placement.row_offset as usize + placement.rows as usize
            || point.raw_column >= raster.parameters.vertical_pixels as usize
        {
            return Err("Einzelfehler liegt außerhalb seines Slices".into());
        }
        if point
            .reference_xyz_m
            .iter()
            .chain(&point.predicted_xyz_m)
            .any(|x| !x.is_finite())
        {
            return Err("Nicht endliche Vergleichskoordinate".into());
        }
        groups.entry(point.slice_index).or_default().push(point);
    }
    let mut neighborhoods = Vec::new();
    for (slice_index, points) in groups {
        let placement = &raster.slices[slice_index];
        let path = root.join(&placement.filename);
        let slice = decode_scan_slice(&path)?;
        let metadata = inspect_scan_rows(&path)?;
        if metadata
            .rows
            .first()
            .is_none_or(|r| u64::from(r.prefix.row_offset_candidate) != placement.row_offset)
        {
            return Err("Slice-Metadaten widersprechen Zeilenoffset".into());
        }
        let columns = slice.container.columns as usize;
        let mut file = File::open(&path).map_err(|e| e.to_string())?;
        for point in points {
            let row = point.raw_global_row - placement.row_offset as usize;
            let column = point.raw_column;
            let center = f64::from(slice.ranges[row * columns + column]);
            if !center.is_finite() || center <= 0.0 {
                return Err("Mittelpunkt besitzt keine positive endliche Distanz".into());
            }
            let values = window(
                &slice.ranges,
                slice.container.rows as usize,
                columns,
                row,
                column,
            );
            let positive: Vec<f64> = values
                .iter()
                .flatten()
                .filter_map(|v| v.filter(|x| *x > 0.0).map(f64::from))
                .collect();
            let (neighbor_median, neighbor_mad) = neighbor_statistics(&values);
            let minimum = positive.iter().copied().reduce(f64::min);
            let maximum = positive.iter().copied().reduce(f64::max);
            let reference_range = point
                .reference_xyz_m
                .iter()
                .map(|x| x * x)
                .sum::<f64>()
                .sqrt();
            let blocks = &metadata.rows[row].blocks;
            let mut buffers = Vec::new();
            for (index, max) in [
                (MASK_BLOCK, columns.div_ceil(BITS_PER_BYTE)),
                (SPARSE_BLOCK, columns),
                (RUN_BLOCK, columns * RLE_PAIR_BYTES),
                (NIBBLE_BLOCK, columns.div_ceil(NIBBLES_PER_BYTE)),
            ] {
                if blocks[index].bytes as usize > max {
                    return Err("Zeilenblock überschreitet Rasterlimit".into());
                }
                buffers.push(read_block(
                    &mut file,
                    blocks[index].offset,
                    u64::from(blocks[index].bytes),
                )?);
            }
            let packed =
                decode_packed_row(columns, &buffers[0], &buffers[1], &buffers[2], &buffers[3])?;
            neighborhoods.push(Neighborhood {
                original_error: point,
                source_slice: placement.filename.clone(),
                center_range_m: center,
                reference_range_m: reference_range,
                signed_center_error_m: center - reference_range,
                ranges_m: values,
                positive_window_samples: positive.len(),
                window_min_m: minimum,
                window_max_m: maximum,
                window_span_m: minimum.zip(maximum).map(|(lo, hi)| hi - lo),
                reference_inside_window_range: minimum
                    .zip(maximum)
                    .is_some_and(|(lo, hi)| reference_range >= lo && reference_range <= hi),
                center_intensity: slice.intensities[row * columns + column],
                center_sparse_raw: packed.sparse_values[column],
                center_run_raw: packed.run_values[column],
                center_nibble_raw: packed.nibble_values[column],
                neighbor_median_m: neighbor_median,
                neighbor_mad_m: neighbor_mad,
                center_minus_neighbor_median_m: neighbor_median.map(|m| center - m),
            });
        }
    }
    neighborhoods.sort_by(|a, b| {
        if selection != "largest_errors" {
            return b
                .original_error
                .signed_range_error_m
                .abs()
                .total_cmp(&a.original_error.signed_range_error_m.abs());
        }
        b.original_error
            .xyz_error_m
            .total_cmp(&a.original_error.xyz_error_m)
    });
    Ok(NeighborhoodReport {
        source: setup.display().to_string(),
        comparison_report: comparison.display().to_string(),
        selection,
        method: "5x5-Rohdatenfenster um die im Feld selection bezeichneten Punkte (höchstens 20). Null = außerhalb des Slices/Rasters oder nicht endlich; negative Werte bleiben erhalten. Min/Max nur aus positiven Werten. Keine Neuzuordnung oder Filterung; zentrale Zusatzwerte ohne physikalische Interpretation.",
        neighborhoods,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_does_not_wrap_rows_or_hide_negative_values() {
        let data = [1.0, 2.0, 3.0, 4.0, -0.5, f32::NAN, 7.0, 8.0, 9.0];
        let result = window(&data, 3, 3, 0, 0);
        assert_eq!(result[2][2], Some(1.0));
        assert_eq!(result[3][3], Some(-0.5));
        assert_eq!(result[3][4], None);
        assert_eq!(result[2][1], None);
        assert_eq!(result[1][2], None);
        assert_eq!(result[4][4], Some(9.0));
    }
    #[test]
    fn neighbor_statistics_exclude_center_and_invalid_distances() {
        let mut values = [[None; WINDOW_SIZE]; WINDOW_SIZE];
        values[2][2] = Some(1000.0);
        values[0][0] = Some(1.0);
        values[0][1] = Some(3.0);
        values[0][2] = Some(-1.0);
        values[0][3] = Some(f32::NAN);
        assert_eq!(neighbor_statistics(&values), (Some(2.0), Some(1.0)));
        assert_eq!(
            neighbor_statistics(&[[None; WINDOW_SIZE]; WINDOW_SIZE]),
            (None, None)
        );
    }
}
