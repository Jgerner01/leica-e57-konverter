//! Zweck: Unbekannte Bit-/Nibble-Blöcke mit Distanzklassen vergleichen.
//! Hardware: Leica RTC360. Autor: Codex für Johann Gerner.
use crate::scv6::{decode_scan_slice, inspect_scan_rows};
use serde::Serialize;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const BITS_PER_BYTE: usize = 8;
const NIBBLES_PER_BYTE: usize = 2;
const NIBBLE_BITS: usize = 4;
const NIBBLE_VALUES: usize = 16;
const NIBBLE_MASK: u8 = 0x0f;
const DISTANCE_CLASSES: usize = 4;
const MASK_BLOCK: usize = 0;
const NIBBLE_BLOCK: usize = 4;
const SPARSE_BLOCK: usize = 1;
const RLE_BLOCK: usize = 3;
const BYTE_VALUES: usize = 256;
const RLE_PAIR_BYTES: usize = 2;

#[derive(Debug, Default, Serialize)]
pub struct PackedComparison {
    // Spalten: positiv endlich, negativ endlich, null, nicht endlich.
    pub bit_lsb: [[u64; DISTANCE_CLASSES]; 2],
    pub bit_msb: [[u64; DISTANCE_CLASSES]; 2],
    pub nibble_low_first: [[u64; DISTANCE_CLASSES]; NIBBLE_VALUES],
    pub nibble_high_first: [[u64; DISTANCE_CLASSES]; NIBBLE_VALUES],
}

#[derive(Debug, Serialize)]
pub struct ScanAnalysis {
    pub distance_classes: [&'static str; DISTANCE_CLASSES],
    pub rows: usize,
    pub samples: usize,
    pub comparison: PackedComparison,
    pub row_parameter_min_raw: [f64; 4],
    pub row_parameter_max_raw: [f64; 4],
    pub semantics_verified: bool,
    pub sparse_samples: u64,
    pub sparse_equals_intensity: u64,
    pub run_value_counts: Vec<u64>,
}

fn distance_class(value: f32) -> usize {
    if !value.is_finite() {
        3
    } else if value < 0.0 {
        1
    } else if value == 0.0 {
        2
    } else {
        0
    }
}

fn compare_row(
    ranges: &[f32],
    bits: &[u8],
    nibbles: &[u8],
    output: &mut PackedComparison,
) -> Result<(), String> {
    if bits.len() != ranges.len().div_ceil(BITS_PER_BYTE)
        || nibbles.len() != ranges.len().div_ceil(NIBBLES_PER_BYTE)
    {
        return Err("Blocklänge passt nicht zur Bit-/Nibble-Hypothese".into());
    }
    for (column, &range) in ranges.iter().enumerate() {
        let class = distance_class(range);
        let bit_index = column % BITS_PER_BYTE;
        let byte = bits[column / BITS_PER_BYTE];
        output.bit_lsb[((byte >> bit_index) & 1) as usize][class] += 1;
        output.bit_msb[((byte >> (BITS_PER_BYTE - 1 - bit_index)) & 1) as usize][class] += 1;
        let shift = (column % NIBBLES_PER_BYTE) * NIBBLE_BITS;
        let byte = nibbles[column / NIBBLES_PER_BYTE];
        output.nibble_low_first[((byte >> shift) & NIBBLE_MASK) as usize][class] += 1;
        output.nibble_high_first[((byte >> (NIBBLE_BITS - shift)) & NIBBLE_MASK) as usize]
            [class] += 1;
    }
    Ok(())
}

/// Forschungsbericht: Korrelationen erhalten, keine Gültigkeitsmaske ableiten.
pub fn analyze_scan(path: &Path) -> Result<ScanAnalysis, String> {
    let metadata = inspect_scan_rows(path)?;
    let slice = decode_scan_slice(path)?;
    let columns = slice.container.columns as usize;
    if metadata.rows.len() != slice.container.rows as usize {
        return Err("Metadaten passen nicht zum Distanzraster".into());
    }
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut comparison = PackedComparison::default();
    let mut sparse_samples = 0;
    let mut sparse_equals_intensity = 0;
    let mut run_value_counts = vec![0; BYTE_VALUES];
    let mut minimum = [f64::INFINITY; 4];
    let mut maximum = [f64::NEG_INFINITY; 4];
    for (index, row) in metadata.rows.iter().enumerate() {
        let mut buffers = [Vec::new(), Vec::new()];
        for (buffer, (block_index, expected)) in buffers.iter_mut().zip([
            (MASK_BLOCK, columns.div_ceil(BITS_PER_BYTE)),
            (NIBBLE_BLOCK, columns.div_ceil(NIBBLES_PER_BYTE)),
        ]) {
            let block = &row.blocks[block_index];
            if block.bytes as usize != expected {
                return Err(format!(
                    "Zeile {index}, Block {block_index}: unerwartete Länge"
                ));
            }
            buffer.resize(expected, 0);
            file.seek(SeekFrom::Start(block.offset))
                .map_err(|e| e.to_string())?;
            file.read_exact(buffer).map_err(|e| e.to_string())?;
        }
        let sparse_block = &row.blocks[SPARSE_BLOCK];
        let run_block = &row.blocks[RLE_BLOCK];
        if sparse_block.bytes as usize > columns
            || run_block.bytes as usize > columns * RLE_PAIR_BYTES
        {
            return Err(format!(
                "Zeile {index}: Sparse-/RLE-Block überschreitet maximale Rasterlänge"
            ));
        }
        let sparse = crate::scv6::read_block(
            &mut file,
            sparse_block.offset,
            u64::from(sparse_block.bytes),
        )?;
        let runs =
            crate::scv6::read_block(&mut file, run_block.offset, u64::from(run_block.bytes))?;
        let packed = crate::packed_rows::decode_packed_row(
            columns,
            &buffers[0],
            &sparse,
            &runs,
            &buffers[1],
        )?;
        for (column, value) in packed.sparse_values.iter().enumerate() {
            if let Some(value) = value {
                sparse_samples += 1;
                if *value == slice.intensities[index * columns + column] {
                    sparse_equals_intensity += 1;
                }
            }
        }
        for value in packed.run_values {
            run_value_counts[usize::from(value)] += 1;
        }
        compare_row(
            &slice.ranges[index * columns..(index + 1) * columns],
            &buffers[0],
            &buffers[1],
            &mut comparison,
        )?;
        for parameter in 0..4 {
            minimum[parameter] = minimum[parameter].min(row.prefix.raw_f64[parameter]);
            maximum[parameter] = maximum[parameter].max(row.prefix.raw_f64[parameter]);
        }
    }
    Ok(ScanAnalysis {
        distance_classes: ["positive_finite", "negative_finite", "zero", "non_finite"],
        rows: metadata.rows.len(),
        samples: slice.ranges.len(),
        comparison,
        row_parameter_min_raw: minimum,
        row_parameter_max_raw: maximum,
        semantics_verified: false,
        sparse_samples,
        sparse_equals_intensity,
        run_value_counts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_both_orders_and_ignores_padding() {
        let mut result = PackedComparison::default();
        compare_row(
            &[2.0, -0.5, 0.0, f32::NAN, f32::INFINITY],
            &[0b11100001],
            &[0x21, 0x43, 0xf5],
            &mut result,
        )
        .unwrap();
        assert_eq!(result.bit_lsb, [[0, 1, 1, 2], [1, 0, 0, 0]]);
        assert_eq!(result.bit_msb, [[0, 0, 0, 2], [1, 1, 1, 0]]);
        assert_eq!(result.nibble_low_first[1], [1, 0, 0, 0]);
        assert_eq!(result.nibble_low_first[5], [0, 0, 0, 1]);
        assert_eq!(result.nibble_low_first[15], [0; DISTANCE_CLASSES]);
        assert_eq!(result.nibble_high_first[15], [0, 0, 0, 1]);
        assert_eq!(result.nibble_high_first.iter().flatten().sum::<u64>(), 5);
    }
    #[test]
    fn rejects_incorrect_packed_lengths() {
        let mut output = PackedComparison::default();
        assert!(compare_row(&[1.0; 9], &[0], &[0; 5], &mut output).is_err());
        assert!(compare_row(&[1.0; 9], &[0; 2], &[0; 4], &mut output).is_err());
    }
}
