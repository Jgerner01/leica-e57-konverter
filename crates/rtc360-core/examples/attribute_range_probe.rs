//! Zweck: Rohdistanzklassen an unveränderten Positionen der Anwesenheitsstichprobe ergänzen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use rtc360_core::{raster::inspect_setup_raster, scv6::decode_scan_slice};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::Path,
};

const REPORT_LIMIT: u64 = 16 * 1024 * 1024;
const HALVES: usize = 2;

fn range_class(value: f32) -> &'static str {
    if !value.is_finite() {
        "nonfinite"
    } else if value > 0.0 {
        "positive"
    } else if value == 0.0 {
        "zero"
    } else {
        "negative"
    }
}

fn integer(sample: &Value, name: &str) -> Result<usize, String> {
    usize::try_from(
        sample[name]
            .as_u64()
            .ok_or_else(|| format!("Rasterindex fehlt: {name}"))?,
    )
    .map_err(|e| e.to_string())
}

fn local_index(
    row: usize,
    column: usize,
    offset: usize,
    rows: usize,
    columns: usize,
) -> Result<usize, String> {
    let local = row
        .checked_sub(offset)
        .filter(|r| *r < rows)
        .ok_or("Zeile außerhalb des Slices")?;
    if column >= columns {
        return Err("Spalte außerhalb des Slices".into());
    }
    Ok(local * columns + column)
}

fn enrich(input: &Path) -> Result<Value, String> {
    if fs::metadata(input).map_err(|e| e.to_string())?.len() > REPORT_LIMIT {
        return Err("Stichprobenbericht zu groß".into());
    }
    let mut report: Value = serde_json::from_slice(&fs::read(input).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let source = report["source"]
        .as_str()
        .ok_or("Quellpfad fehlt")?
        .to_owned();
    let setup = Path::new(&source);
    let raster = inspect_setup_raster(setup)?;
    let width = raster.parameters.vertical_pixels as usize;
    let height = raster.parameters.horizontal_pixels as usize;
    if !width.is_multiple_of(HALVES) {
        return Err("Gerade Rasterbreite erforderlich".into());
    }
    let count = integer(&report, "sample_count")?;
    let samples = report["samples"]
        .as_array_mut()
        .ok_or("Stichproben fehlen")?;
    if samples.len() != count {
        return Err("Stichprobenzahl widersprüchlich".into());
    }
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for (i, sample) in samples.iter().enumerate() {
        let filename = sample["slice"].as_str().ok_or("Slice fehlt")?;
        if !raster.slices.iter().any(|s| s.filename == filename) {
            return Err("Unbekannter Slice".into());
        }
        if sample.get("raw_range_class").is_some() {
            return Err("Bericht enthält bereits Rohdistanzklassen".into());
        }
        let row = integer(sample, "raw_row")?;
        let col = integer(sample, "raw_column")?;
        if row >= height || col == 0 || col >= width || !keys.insert((row, col)) {
            return Err("Ungültige/doppelte Rohposition".into());
        }
        let middle = width / HALVES;
        let expected = if col <= middle {
            (middle - col, row)
        } else {
            (col - middle, row + height)
        };
        if expected != (integer(sample, "e57_row")?, integer(sample, "e57_column")?) {
            return Err("E57-Zuordnung widersprüchlich".into());
        }
        groups.entry(filename.into()).or_default().push(i);
    }
    let mut decoded_samples = 0_u64;
    let mut decoded_slices = 0;
    for placement in &raster.slices {
        let Some(indices) = groups.get(&placement.filename) else {
            continue;
        };
        let slice = decode_scan_slice(&setup.join(&placement.filename))?;
        if slice.container.columns as usize != width || slice.container.rows != placement.rows {
            return Err("Decodiertes Raster widersprüchlich".into());
        }
        decoded_samples += slice.ranges.len() as u64;
        for &i in indices {
            let sample = &mut samples[i];
            let index = local_index(
                integer(sample, "raw_row")?,
                integer(sample, "raw_column")?,
                placement.row_offset as usize,
                placement.rows as usize,
                width,
            )?;
            let value = slice.ranges[index];
            sample["raw_range_m"] = if value.is_finite() {
                json!(f64::from(value))
            } else {
                Value::Null
            };
            sample["raw_range_bits"] = json!(value.to_bits());
            sample["raw_range_class"] = json!(range_class(value));
        }
        decoded_slices += 1;
        eprintln!(
            "{}: Slice {}/{} ergänzt",
            setup.display(),
            decoded_slices,
            groups.len()
        );
    }
    report["range_probe"] = json!({"input_report":input, "decoded_slices":decoded_slices,
        "decoded_raw_samples":decoded_samples,
        "method":"Unveränderte ursprüngliche Stichprobenpositionen. Vollständiger bestehender Rasterdecoder, keine Filterung. Rohwerte als exakte Float32-Werte in Float64, Bitmuster zusätzlich gespeichert. Negative, nullwertige und nicht endliche Distanzen getrennt. E57-Anwesenheit aus gespeichertem Bericht übernommen; keine erneute E57-Lesung. Positive Rohdistanz ist kein Nachweis eines gültigen Echos."});
    Ok(report)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err(
            "Aufruf: attribute_range_probe <Anwesenheitsbericht.json> <neuer Bericht.json>".into(),
        );
    }
    if Path::new(&args[1]).exists() {
        return Err("Ausgabedatei existiert bereits".into());
    }
    let report = enrich(Path::new(&args[0]))?;
    let file = File::create_new(&args[1]).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(file, &report).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_classes_include_negative_zero_and_all_nonfinite_values() {
        for value in [0.0, -0.0] {
            assert_eq!(range_class(value), "zero");
        }
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(range_class(value), "nonfinite");
        }
        assert_eq!(range_class(-0.5), "negative");
        assert_eq!(range_class(f32::from_bits(1)), "positive");
    }
    #[test]
    fn global_rows_do_not_wrap_into_adjacent_slices() {
        assert_eq!(local_index(501, 3, 500, 167, 10), Ok(13));
        for (row, column) in [(499, 0), (667, 0), (500, 10)] {
            assert!(local_index(row, column, 500, 167, 10).is_err());
        }
    }
}
