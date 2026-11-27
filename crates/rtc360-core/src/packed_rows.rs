//! Zweck: Beobachtete sparse Byte-, RLE- und Nibble-Strukturen verlustfrei lesen.
//! Hardware: Leica RTC360. Autor: Codex für Johann Gerner.

const BITS_PER_BYTE: usize = 8;
const NIBBLES_PER_BYTE: usize = 2;
const NIBBLE_BITS: usize = 4;
const NIBBLE_MASK: u8 = 0x0f;
const RLE_PAIR_BYTES: usize = 2;
const MAX_COLUMNS: usize = 1_048_576;

/// Keine physikalische Bedeutung zugewiesen; None bedeutet nur kein Byte im Sparse-Block.
pub struct PackedRow {
    pub sparse_values: Vec<Option<u8>>,
    pub run_values: Vec<u8>,
    pub nibble_values: Vec<u8>,
}

pub fn decode_packed_row(
    columns: usize,
    mask: &[u8],
    sparse: &[u8],
    runs: &[u8],
    nibbles: &[u8],
) -> Result<PackedRow, String> {
    if columns == 0 || columns > MAX_COLUMNS {
        return Err("Spaltenzahl außerhalb des Decoderlimits".into());
    }
    if mask.len() != columns.div_ceil(BITS_PER_BYTE)
        || nibbles.len() != columns.div_ceil(NIBBLES_PER_BYTE)
    {
        return Err("Bit-/Nibble-Blocklänge widerspricht Spaltenzahl".into());
    }
    let set_bits = (0..columns)
        .filter(|&column| mask[column / BITS_PER_BYTE] & (1 << (column % BITS_PER_BYTE)) != 0)
        .count();
    if sparse.len() != set_bits {
        return Err("Sparse-Blocklänge widerspricht Anzahl gesetzter Rasterbits".into());
    }
    let (pairs, remainder) = runs.as_chunks::<RLE_PAIR_BYTES>();
    if !remainder.is_empty() {
        return Err("Unvollständiges RLE-Paar".into());
    }
    let mut run_values = Vec::with_capacity(columns);
    for &[count, value] in pairs {
        let count = usize::from(count);
        if count == 0 || count > columns - run_values.len() {
            return Err("RLE-Länge ist null oder überschreitet Raster".into());
        }
        run_values.resize(run_values.len() + count, value);
    }
    if run_values.len() != columns {
        return Err("RLE-Daten decken Raster nicht vollständig ab".into());
    }
    let mut sparse_values = Vec::with_capacity(columns);
    let mut nibble_values = Vec::with_capacity(columns);
    let mut sparse_index = 0;
    for column in 0..columns {
        let present = mask[column / BITS_PER_BYTE] & (1 << (column % BITS_PER_BYTE)) != 0;
        sparse_values.push(if present {
            let value = sparse[sparse_index];
            sparse_index += 1;
            Some(value)
        } else {
            None
        });
        let shift = if column % NIBBLES_PER_BYTE == 0 {
            NIBBLE_BITS
        } else {
            0
        };
        nibble_values.push((nibbles[column / NIBBLES_PER_BYTE] >> shift) & NIBBLE_MASK);
    }
    Ok(PackedRow {
        sparse_values,
        run_values,
        nibble_values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expands_without_shifting_columns_and_ignores_padding() {
        let row = decode_packed_row(
            5,
            &[0b11110101],
            &[0, 127, 255],
            &[2, 8, 3, 9],
            &[0x12, 0x34, 0x5f],
        )
        .unwrap();
        assert_eq!(
            row.sparse_values,
            [Some(0), None, Some(127), None, Some(255)]
        );
        assert_eq!(row.run_values, [8, 8, 9, 9, 9]);
        assert_eq!(row.nibble_values, [1, 2, 3, 4, 5]);
    }
    #[test]
    fn rejects_sparse_and_rle_corruption() {
        for sparse in [&[1][..], &[1, 2, 3][..]] {
            assert!(decode_packed_row(2, &[3], sparse, &[2, 0], &[0]).is_err());
        }
        for runs in [&[1][..], &[0, 1, 2, 0][..], &[3, 0][..], &[1, 0][..]] {
            assert!(decode_packed_row(2, &[3], &[1, 2], runs, &[0]).is_err());
        }
        assert!(decode_packed_row(MAX_COLUMNS + 1, &[], &[], &[], &[]).is_err());
        assert!(decode_packed_row(2, &[], &[], &[2, 0], &[0]).is_err());
    }
}
