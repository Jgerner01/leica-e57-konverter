//! Zweck: E57-Anwesenheit in vorab ausgewählten Rohdatenfenstern prüfen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use e57::{E57Reader, RecordName};
use rtc360_core::{raster::inspect_setup_raster, reference::numeric};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
};

const SIZE: usize = 5;
const CENTER: usize = SIZE / 2;
const REPORT_LIMIT: u64 = 16 * 1024 * 1024;
type Key = (usize, usize);

fn index(value: f64, limit: usize) -> Result<usize, String> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value >= limit as f64 {
        return Err("Ungültiger Rasterindex".into());
    }
    Ok(value as usize)
}

fn keys(sample: &Value, width: usize, height: usize) -> Result<Vec<Key>, String> {
    let row = sample["raw_row"].as_u64().ok_or("Rohzeile fehlt")? as usize;
    let col = sample["raw_column"].as_u64().ok_or("Rohspalte fehlt")? as usize;
    let mut result = Vec::new();
    let middle = width / 2;
    for r in 0..SIZE {
        for c in 0..SIZE {
            let rr = row
                .checked_add_signed(r as isize - CENTER as isize)
                .filter(|v| *v < height)
                .ok_or("Fenster außerhalb Raster")?;
            let cc = col
                .checked_add_signed(c as isize - CENTER as isize)
                .filter(|v| *v > 0 && *v < width)
                .ok_or("Fenster außerhalb Raster")?;
            if (cc <= middle) != (col <= middle) {
                return Err("Fenster überschreitet Hemisphäre".into());
            }
            result.push(if col <= middle {
                (middle - cc, rr)
            } else {
                (cc - middle, rr + height)
            });
        }
    }
    Ok(result)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("Aufruf: occupancy_window_probe <Auswahl.json> <neuer Bericht.json>".into());
    }
    if Path::new(&args[1]).exists() {
        return Err("Ausgabe existiert bereits".into());
    }
    if fs::metadata(&args[0]).map_err(|e| e.to_string())?.len() > REPORT_LIMIT {
        return Err("Bericht zu groß".into());
    }
    let mut report: Value = serde_json::from_slice(&fs::read(&args[0]).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let source = report["source"].as_str().ok_or("Quelle fehlt")?.to_owned();
    let reference = report["reference"]
        .as_str()
        .ok_or("Referenz fehlt")?
        .to_owned();
    let raster = inspect_setup_raster(Path::new(&source))?;
    let width = raster.parameters.vertical_pixels as usize;
    let height = raster.parameters.horizontal_pixels as usize;
    if !width.is_multiple_of(2) {
        return Err("Gerade Rasterbreite erforderlich".into());
    }
    let windows = report["windows"].as_array_mut().ok_or("Fenster fehlen")?;
    let window_keys = windows
        .iter()
        .map(|w| keys(&w["sample"], width, height))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cells: BTreeMap<Key, (&str, Option<[f64; 3]>)> = BTreeMap::new();
    for key in window_keys.iter().flatten() {
        cells.entry(*key).or_insert(("missing", None));
    }
    let mut reader = E57Reader::from_file(&reference).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    let bounds = cloud.index_bounds.as_ref().ok_or("Rastergrenzen fehlen")?;
    if bounds.row_min != Some(0)
        || bounds.column_min != Some(0)
        || bounds.row_max != Some((width / 2 - 1) as i64)
        || bounds.column_max != Some((height * 2 - 1) as i64)
    {
        return Err("Referenzraster widersprüchlich".into());
    }
    let attr = |name: RecordName| {
        cloud
            .prototype
            .iter()
            .position(|p| p.name == name)
            .ok_or("Attribut fehlt")
    };
    let ri = attr(RecordName::RowIndex)?;
    let ci = attr(RecordName::ColumnIndex)?;
    let xyz = [
        attr(RecordName::CartesianX)?,
        attr(RecordName::CartesianY)?,
        attr(RecordName::CartesianZ)?,
    ];
    let invalid = attr(RecordName::CartesianInvalidState).ok();
    let mut read = 0_u64;
    for values in reader.pointcloud_raw(cloud).map_err(|e| e.to_string())? {
        let values = values.map_err(|e| e.to_string())?;
        read += 1;
        let value = |i: usize| numeric(&values[i], &cloud.prototype[i].data_type);
        let key = (index(value(ri), width / 2)?, index(value(ci), height * 2)?);
        if let Some(cell) = cells.get_mut(&key) {
            if cell.0 != "missing" {
                return Err("Doppelter E57-Fensterindex".into());
            }
            let point = xyz.map(value);
            let norm = point.iter().map(|v| v * v).sum::<f64>();
            *cell = if invalid.is_some_and(|i| value(i) != 0.0) || !norm.is_finite() || norm <= 0.0
            {
                ("invalid", None)
            } else {
                ("valid", Some(point))
            };
        }
    }
    if read != cloud.records {
        return Err("Referenz unvollständig".into());
    }
    for (window, keys) in windows.iter_mut().zip(window_keys) {
        if Some(cells[&keys[CENTER * SIZE + CENTER]].0) != window["sample"]["status"].as_str() {
            return Err("Mittelpunktstatus hat sich geändert".into());
        }
        window["reference_status"] = json!(
            keys.chunks(SIZE)
                .map(|row| row.iter().map(|k| cells[k].0).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        );
        window["reference_xyz_m"] = json!(
            keys.chunks(SIZE)
                .map(|row| row.iter().map(|k| cells[k].1).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        );
    }
    report["occupancy_probe"] = json!({"reference_records_read":read,"unique_requested_cells":cells.len(),
        "missing_cells":cells.values().filter(|c|c.0=="missing").count(),
        "invalid_cells":cells.values().filter(|c|c.0=="invalid").count(),
        "method":"Vollständige E57-Lesung; direkte Rohdatenorientierung, keine Verschiebung/Interpolation. Mittelpunkte gegen Auswahl bestätigt. XYZ scannerlokal ohne Pose; keine Rohdatenänderung."});
    serde_json::to_writer_pretty(
        File::create_new(&args[1]).map_err(|e| e.to_string())?,
        &report,
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_angles_preserve_their_float64_bits() {
        let value = -1.447_822_394_541_319e-8_f64;
        let encoded = serde_json::to_string(&value).unwrap();
        let decoded: f64 = serde_json::from_str(&encoded).unwrap();
        assert_eq!(value.to_bits(), decoded.to_bits());
    }
    #[test]
    fn windows_follow_both_hemispheres_and_reject_crossing() {
        let first = keys(&json!({"raw_row":10,"raw_column":20}), 100, 30).unwrap();
        let second = keys(&json!({"raw_row":10,"raw_column":70}), 100, 30).unwrap();
        assert_eq!(first[12], (30, 10));
        assert_eq!(first[0], (32, 8));
        assert_eq!(second[12], (20, 40));
        assert_eq!(second[0], (18, 38));
        assert!(keys(&json!({"raw_row":10,"raw_column":50}), 100, 30).is_err());
        assert!(keys(&json!({"raw_row":0,"raw_column":20}), 100, 30).is_err());
    }
}
