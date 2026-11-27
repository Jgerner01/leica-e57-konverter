//! Zweck: E57- und Rohdistanzfenster an identischen Rasterpositionen vergleichen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use crate::{
    raster::inspect_setup_raster,
    reference::numeric,
    reference_neighborhood::{Neighborhood, inspect_range_outliers},
};
use e57::{E57Reader, RecordName};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

const SIZE: usize = 5;
const CENTER: usize = SIZE / 2;
const HALVES: usize = 2;
const REPORT_LIMIT: u64 = 8 * 1024 * 1024;
const LARGE_ERROR_M: f64 = 0.01;
const CENTER_TOLERANCE_M: f64 = 1e-8;
type Grid = [[Option<f64>; SIZE]; SIZE];
type Key = (usize, usize);

#[derive(Default)]
struct ReferenceCell {
    seen: bool,
    range: Option<f64>,
}

#[derive(Serialize)]
pub struct PairedWindow {
    pub raw: Neighborhood,
    pub reference_ranges_m: Grid,
    pub reference_status: [[&'static str; SIZE]; SIZE],
    pub signed_range_errors_m: Grid,
    pub statistics: WindowStatistics,
}

#[derive(Default, Serialize)]
pub struct WindowStatistics {
    pub paired_neighbors: usize,
    pub neighbor_error_rms_m: Option<f64>,
    pub neighbors_at_least_10mm: usize,
    pub large_neighbors_same_sign_as_center: usize,
    pub paired_edges: usize,
    pub raw_total_variation_m: f64,
    pub reference_total_variation_m: f64,
}

#[derive(Serialize)]
pub struct WindowReport {
    pub selection: &'static str,
    pub comparison_report: String,
    pub source: String,
    pub reference: String,
    pub reference_records_read: u64,
    pub requested_reference_cells: usize,
    pub missing_reference_cells: usize,
    pub invalid_reference_cells: usize,
    pub method: &'static str,
    pub windows: Vec<PairedWindow>,
}

fn inverse_mapping(
    row: usize,
    column: usize,
    hemisphere: usize,
    width: usize,
    height: usize,
) -> Option<Key> {
    if row >= height || column >= width || hemisphere >= HALVES {
        return None;
    }
    let middle = width / HALVES;
    let e57_row = if hemisphere == 0 {
        middle.checked_sub(column)?
    } else {
        column.checked_sub(middle)?
    };
    (e57_row < middle).then_some((e57_row, row + hemisphere * height))
}

fn window_keys(point: &Neighborhood, width: usize, height: usize) -> [[Option<Key>; SIZE]; SIZE] {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            // Gleiche Grenzen wie im bereits neu eingelesenen Rohfenster.
            point.ranges_m[r][c]?;
            let row = point
                .original_error
                .raw_global_row
                .checked_add_signed(r as isize - CENTER as isize)?;
            let column = point
                .original_error
                .raw_column
                .checked_add_signed(c as isize - CENTER as isize)?;
            inverse_mapping(row, column, point.original_error.hemisphere, width, height)
        })
    })
}

fn statistics(raw: &Grid, reference: &Grid) -> WindowStatistics {
    let mut result = WindowStatistics::default();
    let center_error = raw[CENTER][CENTER]
        .zip(reference[CENTER][CENTER])
        .map(|(a, b)| a - b);
    let mut squared = 0.0;
    for r in 0..SIZE {
        for c in 0..SIZE {
            let Some((a, b)) = raw[r][c]
                .zip(reference[r][c])
                .filter(|(a, b)| *a > 0.0 && *b > 0.0)
            else {
                continue;
            };
            let error = a - b;
            if (r, c) != (CENTER, CENTER) {
                result.paired_neighbors += 1;
                squared += error * error;
                if error.abs() >= LARGE_ERROR_M {
                    result.neighbors_at_least_10mm += 1;
                    if center_error.is_some_and(|e| e * error > 0.0) {
                        result.large_neighbors_same_sign_as_center += 1;
                    }
                }
            }
            for (rr, cc) in [(r + 1, c), (r, c + 1)] {
                if rr >= SIZE || cc >= SIZE {
                    continue;
                }
                if let Some((aa, bb)) = raw[rr][cc]
                    .zip(reference[rr][cc])
                    .filter(|(a, b)| *a > 0.0 && *b > 0.0)
                {
                    result.paired_edges += 1;
                    result.raw_total_variation_m += (a - aa).abs();
                    result.reference_total_variation_m += (b - bb).abs();
                }
            }
        }
    }
    result.neighbor_error_rms_m =
        (result.paired_neighbors > 0).then(|| (squared / result.paired_neighbors as f64).sqrt());
    result
}

fn index(value: f64, limit: usize) -> Result<usize, String> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value >= limit as f64 {
        return Err("Ungültiger E57-Rasterindex".into());
    }
    Ok(value as usize)
}

pub fn compare_windows(setup: &Path, comparison: &Path) -> Result<WindowReport, String> {
    compare_selected_windows(setup, comparison, false)
}

pub fn compare_control_windows(setup: &Path, comparison: &Path) -> Result<WindowReport, String> {
    compare_selected_windows(setup, comparison, true)
}

fn compare_selected_windows(
    setup: &Path,
    comparison: &Path,
    controls: bool,
) -> Result<WindowReport, String> {
    if std::fs::metadata(comparison)
        .map_err(|e| e.to_string())?
        .len()
        > REPORT_LIMIT
    {
        return Err("Vergleichsbericht zu groß".into());
    }
    let text = std::fs::read_to_string(comparison).map_err(|e| e.to_string())?;
    let json: serde_json::Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let reference = json["reference"].as_str().ok_or("Referenzpfad fehlt")?;
    let neighborhoods = if controls {
        crate::reference_neighborhood::inspect_controls(setup, comparison)?
    } else {
        inspect_range_outliers(setup, comparison)?
    };
    if neighborhoods.neighborhoods.is_empty() {
        return Err("Keine ausgewählten Vergleichspunkte vorhanden".into());
    }
    let raster = inspect_setup_raster(setup)?;
    let width = raster.parameters.vertical_pixels as usize;
    let height = raster.parameters.horizontal_pixels as usize;
    if !width.is_multiple_of(HALVES) {
        return Err("Gerade Rasterbreite erforderlich".into());
    }
    let keys: Vec<_> = neighborhoods
        .neighborhoods
        .iter()
        .map(|n| window_keys(n, width, height))
        .collect();
    let mut requested: BTreeMap<Key, ReferenceCell> = BTreeMap::new();
    for key in keys.iter().flatten().flatten().flatten() {
        requested.entry(*key).or_default();
    }
    let mut reader = E57Reader::from_file(reference).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine E57-Punktwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    let bounds = cloud
        .index_bounds
        .as_ref()
        .ok_or("E57-Rastergrenzen fehlen")?;
    if bounds.row_min != Some(0)
        || bounds.column_min != Some(0)
        || bounds.row_max != Some((width / HALVES - 1) as i64)
        || bounds.column_max != Some((height * HALVES - 1) as i64)
    {
        return Err("E57-Raster passt nicht zum Standpunkt".into());
    }
    let attribute = |name: RecordName| {
        cloud
            .prototype
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| format!("Attribut fehlt: {name:?}"))
    };
    let row_index = attribute(RecordName::RowIndex)?;
    let column_index = attribute(RecordName::ColumnIndex)?;
    let xyz = [
        attribute(RecordName::CartesianX)?,
        attribute(RecordName::CartesianY)?,
        attribute(RecordName::CartesianZ)?,
    ];
    let invalid = attribute(RecordName::CartesianInvalidState).ok();
    let mut read = 0;
    for values in reader.pointcloud_raw(cloud).map_err(|e| e.to_string())? {
        let values = values.map_err(|e| e.to_string())?;
        read += 1;
        let value = |i: usize| numeric(&values[i], &cloud.prototype[i].data_type);
        let key = (
            index(value(row_index), width / HALVES)?,
            index(value(column_index), height * HALVES)?,
        );
        if let Some(cell) = requested.get_mut(&key) {
            if cell.seen {
                return Err("Doppelter E57-Rasterindex im angeforderten Fenster".into());
            }
            cell.seen = true;
            let coordinates = xyz.map(value);
            let range = coordinates.iter().map(|x| x * x).sum::<f64>().sqrt();
            if !invalid.is_some_and(|i| value(i) != 0.0) && range.is_finite() && range > 0.0 {
                cell.range = Some(range);
            }
        }
    }
    if read != cloud.records {
        return Err("E57 nicht vollständig gelesen".into());
    }
    let mut windows = Vec::new();
    for (raw, keys) in neighborhoods.neighborhoods.into_iter().zip(keys) {
        let reference_ranges_m =
            keys.map(|row| row.map(|key| key.and_then(|k| requested[&k].range)));
        let reference_status = keys.map(|row| {
            row.map(|key| match key {
                None => "not_requested",
                Some(k) if !requested[&k].seen => "missing",
                Some(k) if requested[&k].range.is_none() => "invalid",
                Some(_) => "valid",
            })
        });
        if reference_ranges_m[CENTER][CENTER]
            .is_none_or(|r| (r - raw.reference_range_m).abs() > CENTER_TOLERANCE_M)
        {
            return Err("E57-Mittelpunkt widerspricht gespeichertem Referenzvergleich".into());
        }
        let raw_grid = raw
            .ranges_m
            .map(|row| row.map(|value| value.map(f64::from)));
        let signed_range_errors_m = std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                raw_grid[r][c]
                    .zip(reference_ranges_m[r][c])
                    .filter(|(a, _)| *a > 0.0)
                    .map(|(a, b)| a - b)
            })
        });
        let statistics = statistics(&raw_grid, &reference_ranges_m);
        windows.push(PairedWindow {
            raw,
            reference_ranges_m,
            reference_status,
            signed_range_errors_m,
            statistics,
        });
    }
    Ok(WindowReport {
        selection: neighborhoods.selection,
        comparison_report: comparison.display().to_string(),
        source: setup.display().to_string(),
        reference: reference.into(),
        reference_records_read: read,
        requested_reference_cells: requested.len(),
        missing_reference_cells: requested.values().filter(|c| !c.seen).count(),
        invalid_reference_cells: requested
            .values()
            .filter(|c| c.seen && c.range.is_none())
            .count(),
        method: "5x5-Fenster in Rohdatenorientierung, direkte Hemisphärenzuordnung. E57 vollständig gelesen, lokale XYZ ohne Pose. Keine Neuzuordnung, Interpolation oder Filterung. Not_requested: Rohwert fehlt/ist nicht endlich oder Fenster überschreitet die Hemisphäre. Statistik nur aus positiven endlichen Paaren. Nachbarfehler ohne Mittelpunkt; Variation über identische horizontale/vertikale Kanten jeweils einmal.",
        windows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_mapping_preserves_halves_and_rejects_crossing() {
        assert_eq!(inverse_mapping(3, 40, 0, 100, 20), Some((10, 3)));
        assert_eq!(inverse_mapping(3, 60, 1, 100, 20), Some((10, 23)));
        assert_eq!(inverse_mapping(3, 51, 0, 100, 20), None);
        assert_eq!(inverse_mapping(3, 49, 1, 100, 20), None);
        assert_eq!(inverse_mapping(3, 0, 0, 100, 20), None);
        assert_eq!(inverse_mapping(20, 50, 0, 100, 20), None);
    }
    #[test]
    fn center_does_not_inflate_neighbor_error_and_edges_count_once() {
        let mut raw = [[Some(10.0); SIZE]; SIZE];
        let reference = raw;
        raw[CENTER][CENTER] = Some(11.0);
        let result = statistics(&raw, &reference);
        assert_eq!(result.paired_neighbors, 24);
        assert_eq!(result.neighbor_error_rms_m, Some(0.0));
        assert_eq!(result.paired_edges, 40);
        assert_eq!(result.raw_total_variation_m, 4.0);
        assert_eq!(result.reference_total_variation_m, 0.0);
        assert_eq!(
            statistics(&[[None; SIZE]; SIZE], &reference).paired_edges,
            0
        );
    }
}
