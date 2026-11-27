//! Zweck: Zusatzwerte an vorab räumlich ausgewählten Rohpositionen mit E57 vergleichen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use e57::{E57Reader, RecordName};
use rtc360_core::{
    packed_rows::decode_packed_row, raster::inspect_setup_raster, reference::numeric,
    scv6::inspect_scan_rows,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const ROW_BINS: usize = 5;
const COLUMN_BINS: usize = 32;
const HALVES: usize = 2;
const BLOCKS: [usize; 4] = [0, 1, 3, 4];
const MAX_BLOCK_BYTES: u64 = 128 * 1024 * 1024;

fn read_block(file: &mut File, offset: u64, length: u64) -> Result<Vec<u8>, String> {
    if length > MAX_BLOCK_BYTES {
        return Err("Zusatzblock überschreitet Speicherlimit".into());
    }
    let mut bytes = vec![0; length as usize];
    file.seek(SeekFrom::Start(offset))
        .map_err(|e| e.to_string())?;
    file.read_exact(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

#[derive(Serialize)]
struct Sample {
    slice: String,
    raw_row: usize,
    raw_column: usize,
    e57_row: usize,
    e57_column: usize,
    mask: bool,
    sparse: Option<u8>,
    run: u8,
    nibble: u8,
    status: &'static str,
}

fn bin_centers(size: usize, bins: usize) -> Result<Vec<usize>, String> {
    if bins == 0 || size < bins {
        return Err("Raster zu klein für die feste Stichprobe".into());
    }
    Ok((0..bins)
        .map(|i| ((2 * i + 1) * size) / (2 * bins))
        .collect())
}

fn reference_key(row: usize, column: usize, width: usize, height: usize) -> Option<(usize, usize)> {
    if !width.is_multiple_of(HALVES) || row >= height || column >= width || column == 0 {
        return None;
    }
    let middle = width / HALVES;
    // Die gemeinsame Zenitspalte gehört hier deterministisch zur ersten Hemisphäre.
    if column <= middle {
        Some((middle - column, row))
    } else {
        Some((column - middle, row + height))
    }
}

fn index(value: f64, limit: usize) -> Result<usize, String> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value >= limit as f64 {
        return Err("Ungültiger E57-Rasterindex".into());
    }
    Ok(value as usize)
}

fn analyze(setup: &Path, reference: &Path) -> Result<serde_json::Value, String> {
    let raster = inspect_setup_raster(setup)?;
    let width = raster.parameters.vertical_pixels as usize;
    let height = raster.parameters.horizontal_pixels as usize;
    if !width.is_multiple_of(HALVES) {
        return Err("Gerade Rasterbreite erforderlich".into());
    }
    let columns = bin_centers(width, COLUMN_BINS)?;
    let mut samples = BTreeMap::new();
    for placement in &raster.slices {
        let path = setup.join(&placement.filename);
        let metadata = inspect_scan_rows(&path)?;
        if metadata.rows.len() != placement.rows as usize {
            return Err("Zeilenzahl widersprüchlich".into());
        }
        let mut file = File::open(&path).map_err(|e| e.to_string())?;
        for local_row in bin_centers(metadata.rows.len(), ROW_BINS)? {
            let row = &metadata.rows[local_row];
            let global_row = placement.row_offset as usize + local_row;
            if row.prefix.row_offset_candidate as usize != global_row
                || row.prefix.columns_candidate as usize != width
            {
                return Err("Zeilenmetadaten widersprechen Raster".into());
            }
            let buffers: Vec<_> = BLOCKS
                .iter()
                .map(|&i| {
                    read_block(
                        &mut file,
                        row.blocks[i].offset,
                        u64::from(row.blocks[i].bytes),
                    )
                })
                .collect::<Result<_, _>>()?;
            let packed =
                decode_packed_row(width, &buffers[0], &buffers[1], &buffers[2], &buffers[3])?;
            for &column in &columns {
                let key = reference_key(global_row, column, width, height)
                    .ok_or("Nicht abbildbare Stichprobe")?;
                let sample = Sample {
                    slice: placement.filename.clone(),
                    raw_row: global_row,
                    raw_column: column,
                    e57_row: key.0,
                    e57_column: key.1,
                    mask: packed.sparse_values[column].is_some(),
                    sparse: packed.sparse_values[column],
                    run: packed.run_values[column],
                    nibble: packed.nibble_values[column],
                    status: "missing",
                };
                if samples.insert(key, sample).is_some() {
                    return Err("Doppelte Stichprobenposition".into());
                }
            }
        }
    }
    eprintln!(
        "{}: {} Rohpositionen vor Referenzlesen gewählt",
        setup.display(),
        samples.len()
    );
    let mut reader = E57Reader::from_file(reference).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    let bounds = cloud.index_bounds.as_ref().ok_or("Rastergrenzen fehlen")?;
    if bounds.row_min != Some(0)
        || bounds.column_min != Some(0)
        || bounds.row_max != Some((width / HALVES - 1) as i64)
        || bounds.column_max != Some((height * HALVES - 1) as i64)
    {
        return Err("Referenzraster passt nicht".into());
    }
    let attribute = |name: RecordName| {
        cloud
            .prototype
            .iter()
            .position(|r| r.name == name)
            .ok_or("Referenzattribut fehlt")
    };
    let ri = attribute(RecordName::RowIndex)?;
    let ci = attribute(RecordName::ColumnIndex)?;
    let xyz = [
        attribute(RecordName::CartesianX)?,
        attribute(RecordName::CartesianY)?,
        attribute(RecordName::CartesianZ)?,
    ];
    let invalid = attribute(RecordName::CartesianInvalidState).ok();
    let mut read = 0_u64;
    for values in reader.pointcloud_raw(cloud).map_err(|e| e.to_string())? {
        let values = values.map_err(|e| e.to_string())?;
        read += 1;
        let value = |i: usize| numeric(&values[i], &cloud.prototype[i].data_type);
        let key = (
            index(value(ri), width / HALVES)?,
            index(value(ci), height * HALVES)?,
        );
        if let Some(sample) = samples.get_mut(&key) {
            if sample.status != "missing" {
                return Err("Doppelter Referenzindex in Stichprobe".into());
            }
            let point = xyz.map(value);
            let squared = point.iter().map(|x| x * x).sum::<f64>();
            sample.status = if invalid.is_some_and(|i| value(i) != 0.0)
                || !squared.is_finite()
                || squared <= 0.0
            {
                "invalid"
            } else {
                "valid"
            };
        }
    }
    if read != cloud.records {
        return Err("Referenz unvollständig".into());
    }
    let mut counts: BTreeMap<String, BTreeMap<u8, usize>> = BTreeMap::new();
    for sample in samples.values() {
        *counts
            .entry(sample.status.into())
            .or_default()
            .entry(sample.nibble)
            .or_default() += 1;
    }
    Ok(serde_json::json!({"source":setup, "reference":reference,
        "method":"Feste Bin-Mittelpunkte: fünf Zeilen pro Slice, 32 Spalten über beide Hemisphären. Auswahl ohne E57, Distanz, Zusatzwerte oder Fehlerfenster. Gleiche Gewichtung je Slice, kein Zufallssample. Keine Geometrieänderung oder Filterung. Rohdistanzen nicht decodiert; missing kann auch fehlende Echos enthalten.",
        "rows_per_slice":ROW_BINS, "columns_per_row":COLUMN_BINS,
        "reference_records_read":read, "sample_count":samples.len(), "nibble_by_status":counts,
        "samples":samples.values().collect::<Vec<_>>()}))
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err(
            "Aufruf: attribute_presence_probe <Standpunkt> <Referenz.e57> <Bericht.json>".into(),
        );
    }
    let report = analyze(Path::new(&args[0]), Path::new(&args[1]))?;
    // Existierende Ergebnisse nicht versehentlich überschreiben.
    let file = File::create_new(&args[2]).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(file, &report).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centers_are_unique_and_stay_inside_even_short_slice() {
        assert_eq!(bin_centers(5, 5).unwrap(), [0, 1, 2, 3, 4]);
        assert_eq!(bin_centers(167, 5).unwrap(), [16, 50, 83, 116, 150]);
        assert!(bin_centers(4, 5).is_err());
        assert!(bin_centers(10, 0).is_err());
    }
    #[test]
    fn hemisphere_mapping_and_invalid_indices() {
        assert_eq!(reference_key(3, 40, 100, 20), Some((10, 3)));
        assert_eq!(reference_key(3, 60, 100, 20), Some((10, 23)));
        assert_eq!(reference_key(3, 50, 100, 20), Some((0, 3)));
        assert_eq!(reference_key(3, 0, 100, 20), None);
        assert_eq!(reference_key(20, 40, 100, 20), None);
        for value in [-1.0, 0.5, f64::NAN, 20.0] {
            assert!(index(value, 20).is_err());
        }
    }
}
