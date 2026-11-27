//! Zweck: Unkalibrierte Winkel und lokale Rohfenster für Nibble-4-Stichproben ergänzen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use rtc360_core::{
    raster::inspect_setup_raster,
    scv6::{decode_scan_slice, inspect_scan_rows},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
};

const RADIUS: isize = 2;
const SIZE: usize = (RADIUS * 2 + 1) as usize;
const TARGET_NIBBLE: u64 = 4;
const REPORT_LIMIT: u64 = 16 * 1024 * 1024;

fn window(
    values: &[f32],
    rows: usize,
    columns: usize,
    row: usize,
    column: usize,
) -> [[Option<f64>; SIZE]; SIZE] {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let rr = row.checked_add_signed(r as isize - RADIUS)?;
            let cc = column.checked_add_signed(c as isize - RADIUS)?;
            if rr >= rows || cc >= columns {
                return None;
            }
            let value = values[rr * columns + cc];
            value.is_finite().then_some(f64::from(value))
        })
    })
}

fn index(value: &Value, key: &str) -> Result<usize, String> {
    usize::try_from(
        value[key]
            .as_u64()
            .ok_or_else(|| format!("Index fehlt: {key}"))?,
    )
    .map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err(
            "Aufruf: attribute_context_probe <Rohdistanzbericht.json> <neuer Bericht.json>".into(),
        );
    }
    if Path::new(&args[1]).exists() {
        return Err("Ausgabedatei existiert bereits".into());
    }
    if fs::metadata(&args[0]).map_err(|e| e.to_string())?.len() > REPORT_LIMIT {
        return Err("Bericht zu groß".into());
    }
    let mut report: Value = serde_json::from_slice(&fs::read(&args[0]).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let source = report["source"]
        .as_str()
        .ok_or("Quellpfad fehlt")?
        .to_owned();
    let setup = Path::new(&source);
    let raster = inspect_setup_raster(setup)?;
    let samples = report["samples"]
        .as_array_mut()
        .ok_or("Stichproben fehlen")?;
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, sample) in samples.iter().enumerate() {
        if sample["nibble"].as_u64() != Some(TARGET_NIBBLE) {
            continue;
        }
        let name = sample["slice"].as_str().ok_or("Slice fehlt")?;
        if !raster.slices.iter().any(|s| s.filename == name) {
            return Err("Unbekannter Slice".into());
        }
        if sample.get("context").is_some() {
            return Err("Kontext bereits vorhanden".into());
        }
        groups.entry(name.into()).or_default().push(i);
    }
    let mut enriched = 0;
    for placement in &raster.slices {
        let Some(indices) = groups.get(&placement.filename) else {
            continue;
        };
        let path = setup.join(&placement.filename);
        let slice = decode_scan_slice(&path)?;
        let metadata = inspect_scan_rows(&path)?;
        let columns = slice.container.columns as usize;
        let rows = slice.container.rows as usize;
        if columns != raster.parameters.vertical_pixels as usize
            || rows != placement.rows as usize
            || metadata.rows.len() != rows
        {
            return Err("Raster widersprüchlich".into());
        }
        for &i in indices {
            let sample = &mut samples[i];
            let global_row = index(sample, "raw_row")?;
            let column = index(sample, "raw_column")?;
            let row = global_row
                .checked_sub(placement.row_offset as usize)
                .filter(|r| *r < rows)
                .ok_or("Zeile außerhalb des Slices")?;
            if column >= columns {
                return Err("Spalte außerhalb des Rasters".into());
            }
            let range = slice.ranges[row * columns + column];
            if sample["raw_range_bits"].as_u64() != Some(u64::from(range.to_bits())) {
                return Err("Rohdistanz hat sich geändert".into());
            }
            let prefix = &metadata.rows[row].prefix;
            if prefix.row_offset_candidate as usize != global_row
                || prefix.columns_candidate as usize != columns
            {
                return Err("Zeilenmetadaten widersprüchlich".into());
            }
            let p = prefix.raw_f64;
            let az = p[0] + column as f64 * p[2];
            let el = p[1] + column as f64 * p[3];
            if !az.is_finite() || !el.is_finite() {
                return Err("Nicht endliche Winkel".into());
            }
            let x = el.cos() * az.sin();
            let y = el.cos() * az.cos();
            sample["context"] = json!({"slice_index":placement.index,
                "row_parameters":p, "raw_azimuth_rad":az, "raw_mirror_angle_rad":el,
                "direction_azimuth_deg":y.atan2(x).to_degrees().rem_euclid(360.0),
                "direction_elevation_deg":el.sin().clamp(-1.0,1.0).asin().to_degrees(),
                "ranges_m":window(&slice.ranges, rows, columns, row, column)});
            enriched += 1;
        }
        eprintln!("{}: Slice {} geprüft", setup.display(), placement.index);
    }
    report["context_probe"] = json!({"input_report":args[0], "enriched_samples":enriched,
        "method":"Nur Nibble 4, ursprüngliche Auswahl unverändert. 5x5-Rohfenster, null bei Grenze/nicht endlichem Wert; negative Werte erhalten. Winkel aus vier Rohparametern, keine Neigung/Kinematikkorrektur. Richtungsazimut von +X nach +Y, Elevation [-90,90]. Nur Diagnose, keine Filterung."});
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
    fn window_keeps_negative_values_and_never_wraps_edges() {
        let result = window(&[1.0, -0.5, f32::NAN, 4.0], 2, 2, 0, 0);
        assert_eq!(result[2][2], Some(1.0));
        assert_eq!(result[2][3], Some(-0.5));
        assert_eq!(result[3][2], None);
        assert_eq!(result[3][3], Some(4.0));
        assert_eq!(result[1][2], None);
        assert_eq!(result[2][4], None);
    }
}
