//! Zweck: SCV6-Struktur prüfen und rohe Distanz-/Intensitätsraster decodieren.
//! Hardware: RTC360-USB-Projektordner. Autor: Codex für Johann Gerner.

use serde::Serialize;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const HEADER_BYTES: usize = 28;
const INTENSITY_HEADER_BYTES: usize = 16;
const WORD_BYTES: usize = 4;
const JXR_SIGNATURE: [u8; 4] = [0x49, 0x49, 0xbc, 0x01];
const JPEG_SIGNATURE: [u8; 2] = [0xff, 0xd8];
const MAX_BLOCK_BYTES: u64 = 128 * 1024 * 1024;
const MAX_PIXELS: u64 = 32 * 1024 * 1024;
const FLOAT_BYTES: usize = std::mem::size_of::<f32>();
const MAX_DECODE_BYTES: usize = MAX_PIXELS as usize * FLOAT_BYTES;
const TRAILING_PREFIX_BYTES: usize = 44;
const TRAILING_MARKER: u32 = 40;
const TRAILING_FLOAT_OFFSET: usize = 12;
const DOUBLE_BYTES: usize = std::mem::size_of::<f64>();
const ROW_BLOCK_COUNT: usize = 5;
const MAX_METADATA_ROWS: u32 = 65_536;

#[derive(Debug, Serialize)]
pub struct RowBlock {
    pub offset: u64,
    pub bytes: u32,
}

#[derive(Debug, Serialize)]
pub struct RowMetadata {
    pub prefix: TrailingMetadata,
    pub blocks: [RowBlock; ROW_BLOCK_COUNT],
}

#[derive(Debug, Serialize)]
pub struct ScanRows {
    pub rows: Vec<RowMetadata>,
    pub consumed_bytes: u64,
}

/// Liest die beobachtete Fünfblock-Variante vollständig, ohne Nutzdaten zu laden.
/// Die vier Float64-Werte bleiben ungeprüfte Rohparameter, keine Messwinkel.
pub fn inspect_scan_rows(path: &Path) -> Result<ScanRows, String> {
    let result = (|| {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        let container = inspect_reader(&mut file)?;
        read_rows(&mut file, &container)
    })();
    result.map_err(|e| format!("{}: {e}", path.display()))
}

fn read_rows(
    reader: &mut (impl Read + Seek),
    container: &ScanContainer,
) -> Result<ScanRows, String> {
    if container.rows > MAX_METADATA_ROWS {
        return Err("Zeilenmetadaten überschreiten Speicherlimit".into());
    }
    let end = container
        .trailing_offset
        .checked_add(container.trailing_bytes)
        .ok_or("Restblockgrenze zu groß")?;
    let minimum_row_bytes = (TRAILING_PREFIX_BYTES + ROW_BLOCK_COUNT * WORD_BYTES) as u64;
    if u64::from(container.rows) * minimum_row_bytes > container.trailing_bytes {
        return Err("Restblock zu kurz für die angegebene Zeilenzahl".into());
    }
    let mut offset = container.trailing_offset;
    let mut rows = Vec::new();
    let mut first_index: Option<u32> = None;
    for local_row in 0..container.rows {
        if end.saturating_sub(offset) < TRAILING_PREFIX_BYTES as u64 {
            return Err("Abgeschnittener Zeilenkopf".into());
        }
        let bytes = read_at::<TRAILING_PREFIX_BYTES>(reader, offset)?;
        let prefix = parse_trailing_prefix(&bytes)?.ok_or("Unbekannte Restblock-Zeilenvariante")?;
        let first = *first_index.get_or_insert(prefix.row_offset_candidate);
        if first.checked_add(local_row) != Some(prefix.row_offset_candidate)
            || prefix.columns_candidate != container.columns
        {
            return Err("Restblock-Zeilenindex oder Spaltenzahl widerspricht dem Raster".into());
        }
        offset += TRAILING_PREFIX_BYTES as u64;
        let mut blocks = std::array::from_fn(|_| RowBlock {
            offset: 0,
            bytes: 0,
        });
        for block in &mut blocks {
            if end.saturating_sub(offset) < WORD_BYTES as u64 {
                return Err("Blocklänge im Restblock fehlt".into());
            }
            let length = u32::from_le_bytes(read_at::<WORD_BYTES>(reader, offset)?);
            offset += WORD_BYTES as u64;
            if u64::from(length) > end.saturating_sub(offset) {
                return Err("Zeilennutzdaten überschreiten Dateigrenze".into());
            }
            *block = RowBlock {
                offset,
                bytes: length,
            };
            offset += u64::from(length);
        }
        rows.push(RowMetadata { prefix, blocks });
    }
    if offset != end {
        return Err("Nicht zugeordnete Bytes nach dem letzten Zeilenblock".into());
    }
    Ok(ScanRows {
        rows,
        consumed_bytes: offset - container.trailing_offset,
    })
}

/// Beobachtete Restblockvariante; Feldbedeutungen sind noch nicht bestätigt.
#[derive(Debug, Serialize)]
pub struct TrailingMetadata {
    pub marker: u32,
    pub row_offset_candidate: u32,
    pub columns_candidate: u32,
    pub raw_f64: [f64; 4],
}

fn parse_trailing_prefix(bytes: &[u8]) -> Result<Option<TrailingMetadata>, String> {
    if bytes.len() < WORD_BYTES || word(bytes, 0) != TRAILING_MARKER {
        return Ok(None);
    }
    if bytes.len() < TRAILING_PREFIX_BYTES {
        return Err("Restblock mit Kennung 40 ist abgeschnitten".into());
    }
    let mut raw_f64 = [0.0; 4];
    for (index, value) in raw_f64.iter_mut().enumerate() {
        let start = TRAILING_FLOAT_OFFSET + index * DOUBLE_BYTES;
        *value = f64::from_le_bytes(bytes[start..start + DOUBLE_BYTES].try_into().unwrap());
        if !value.is_finite() {
            return Err("Nicht endlicher Wert im Restblockpräfix".into());
        }
    }
    Ok(Some(TrailingMetadata {
        marker: word(bytes, 0),
        row_offset_candidate: word(bytes, 1),
        columns_candidate: word(bytes, 2),
        raw_f64,
    }))
}

/// Liest nur das beobachtete Präfix; unbekannte Varianten liefern None.
pub fn inspect_trailing_metadata(path: &Path) -> Result<Option<TrailingMetadata>, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let container = inspect_reader(&mut file)?;
    let length = container.trailing_bytes.min(TRAILING_PREFIX_BYTES as u64);
    let bytes = read_block(&mut file, container.trailing_offset, length)?;
    parse_trailing_prefix(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Rohes Raster ohne Winkelumrechnung oder Kalibrierung; Index bleibt erhalten.
pub struct DecodedSlice {
    pub container: ScanContainer,
    pub ranges: Vec<f32>,
    pub intensities: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct SliceStatistics {
    pub container: ScanContainer,
    pub samples: usize,
    pub positive_finite: usize,
    pub negative: usize,
    pub zero: usize,
    pub non_finite: usize,
    pub positive_min_raw: Option<f32>,
    pub positive_max_raw: Option<f32>,
    pub intensity_min: Option<u8>,
    pub intensity_max: Option<u8>,
}

impl DecodedSlice {
    pub fn statistics(self) -> SliceStatistics {
        let mut stats = SliceStatistics {
            container: self.container,
            samples: self.ranges.len(),
            positive_finite: 0,
            negative: 0,
            zero: 0,
            non_finite: 0,
            positive_min_raw: None,
            positive_max_raw: None,
            intensity_min: self.intensities.iter().copied().min(),
            intensity_max: self.intensities.iter().copied().max(),
        };
        for value in self.ranges {
            if !value.is_finite() {
                stats.non_finite += 1;
            } else if value < 0.0 {
                stats.negative += 1;
            } else if value == 0.0 {
                stats.zero += 1;
            } else {
                stats.positive_finite += 1;
                stats.positive_min_raw =
                    Some(stats.positive_min_raw.map_or(value, |v| v.min(value)));
                stats.positive_max_raw =
                    Some(stats.positive_max_raw.map_or(value, |v| v.max(value)));
            }
        }
        stats
    }
}

pub(crate) fn read_block(file: &mut File, offset: u64, length: u64) -> Result<Vec<u8>, String> {
    if length > MAX_BLOCK_BYTES {
        return Err("Komprimierter Bildblock überschreitet Speicherlimit".into());
    }
    let length = usize::try_from(length).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).map_err(|e| e.to_string())?;
    bytes.resize(length, 0);
    file.seek(SeekFrom::Start(offset))
        .map_err(|e| e.to_string())?;
    file.read_exact(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Decodiert ausschließlich die beiden Bildblöcke; keine metrische Freigabe.
pub fn decode_scan_slice(path: &Path) -> Result<DecodedSlice, String> {
    decode_slice_inner(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn decode_slice_inner(path: &Path) -> Result<DecodedSlice, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let container = inspect_reader(&mut file)?;
    let pixels = u64::from(container.rows) * u64::from(container.columns);
    if pixels > MAX_PIXELS {
        return Err("Scanraster überschreitet Pixellimit".into());
    }
    let range_bytes = read_block(&mut file, container.range_offset, container.range_bytes)?;
    let info =
        openreadout_jpegxr::probe(&range_bytes).map_err(|e| format!("Distanzheader: {e}"))?;
    if info.width != container.columns
        || info.height != container.rows
        || info.channels != 1
        || info.sample != openreadout_jpegxr::SampleType::F32
    {
        return Err("Distanzbild muss ein passendes einkanaliges Float32-Raster sein".into());
    }
    let decoded = openreadout_jpegxr::decode(&range_bytes, MAX_DECODE_BYTES)
        .map_err(|e| format!("Distanzdecoder: {e}"))?;
    drop(range_bytes);
    if decoded.data.len() != pixels as usize * FLOAT_BYTES {
        return Err("Distanzdecoder liefert unerwartete Datenlänge".into());
    }
    let ranges = decoded
        .data
        .as_chunks::<FLOAT_BYTES>()
        .0
        .iter()
        .map(|bytes| f32::from_le_bytes(*bytes))
        .collect();
    drop(decoded);
    let intensity_bytes = read_block(
        &mut file,
        container.intensity_offset,
        container.intensity_bytes,
    )?;
    let intensities = decode_intensity(intensity_bytes, &container)?;
    Ok(DecodedSlice {
        container,
        ranges,
        intensities,
    })
}

fn decode_intensity(
    intensity_bytes: Vec<u8>,
    container: &ScanContainer,
) -> Result<Vec<u8>, String> {
    use image::ImageDecoder;
    use std::io::Cursor;
    let pixels = u64::from(container.rows) * u64::from(container.columns);
    if pixels > MAX_PIXELS {
        return Err("Intensitätsraster überschreitet Pixellimit".into());
    }
    let mut decoder = image::codecs::jpeg::JpegDecoder::new(Cursor::new(intensity_bytes))
        .map_err(|e| format!("Intensitätsheader: {e}"))?;
    if decoder.dimensions() != (container.columns, container.rows)
        || decoder.color_type() != image::ColorType::L8
    {
        return Err("Intensitätsbild muss ein passendes 8-Bit-Grauraster sein".into());
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(container.columns);
    limits.max_image_height = Some(container.rows);
    limits.max_alloc = Some(MAX_DECODE_BYTES as u64);
    decoder.set_limits(limits).map_err(|e| e.to_string())?;
    let mut intensities = vec![0; pixels as usize];
    decoder
        .read_image(&mut intensities)
        .map_err(|e| format!("Intensitätsdecoder: {e}"))?;
    Ok(intensities)
}

#[derive(Debug, Serialize)]
pub struct ScanContainer {
    // Bedeutung unbekannt: bei Originaldaten nicht gleich der Slice-Anzahl.
    pub header_field_1: u32,
    pub rows: u32,
    pub columns: u32,
    pub reserved: u32,
    pub range_offset: u64,
    pub range_bytes: u64,
    pub intensity_offset: u64,
    pub intensity_bytes: u64,
    pub trailing_offset: u64,
    pub trailing_bytes: u64,
}

fn word(bytes: &[u8], index: usize) -> u32 {
    let start = index * WORD_BYTES;
    u32::from_le_bytes(bytes[start..start + WORD_BYTES].try_into().unwrap())
}

fn read_at<const N: usize>(
    reader: &mut (impl Read + Seek),
    offset: u64,
) -> Result<[u8; N], String> {
    reader
        .seek(SeekFrom::Start(offset))
        .map_err(|e| e.to_string())?;
    let mut buffer = [0; N];
    reader
        .read_exact(&mut buffer)
        .map_err(|e| format!("Unvollständige Daten bei Byte {offset}: {e}"))?;
    Ok(buffer)
}

/// Prüft Header, Blockgrenzen und Signaturen; decodiert keine Messgeometrie.
pub fn inspect_scan_container(path: &Path) -> Result<ScanContainer, String> {
    let result = (|| {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        inspect_reader(&mut file)
    })();
    result.map_err(|error| format!("{}: {error}", path.display()))
}

fn inspect_reader(reader: &mut (impl Read + Seek)) -> Result<ScanContainer, String> {
    let file_bytes = reader.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    let header = read_at::<HEADER_BYTES>(reader, 0)?;
    if &header[..WORD_BYTES] != b"SCV6" {
        return Err("Keine SCV6-Datei".into());
    }
    let rows = word(&header, 2);
    let columns = word(&header, 4);
    if rows == 0 || columns == 0 || word(&header, 5) != rows {
        return Err("Ungültige oder widersprüchliche Rasterdimensionen".into());
    }
    let range_offset = HEADER_BYTES as u64;
    let range_bytes = u64::from(word(&header, 3));
    let intensity_header_offset = range_offset + range_bytes;
    let intensity_offset = intensity_header_offset + INTENSITY_HEADER_BYTES as u64;
    if range_bytes < JXR_SIGNATURE.len() as u64 || intensity_offset > file_bytes {
        return Err("Distanzblock überschreitet Dateigrenze oder ist zu kurz".into());
    }
    if read_at::<4>(reader, range_offset)? != JXR_SIGNATURE {
        return Err("JPEG-XR-Signatur im Distanzblock fehlt".into());
    }
    let intensity_header = read_at::<INTENSITY_HEADER_BYTES>(reader, intensity_header_offset)?;
    if word(&intensity_header, 0) != columns || word(&intensity_header, 1) != rows {
        return Err("Intensitätsraster passt nicht zum Distanzraster".into());
    }
    if word(&intensity_header, 2) != 0 {
        return Err("Unbekannte Intensitätsheader-Variante".into());
    }
    let intensity_bytes = u64::from(word(&intensity_header, 3));
    let trailing_offset = intensity_offset + intensity_bytes;
    if intensity_bytes < JPEG_SIGNATURE.len() as u64 || trailing_offset > file_bytes {
        return Err("Intensitätsblock überschreitet Dateigrenze oder ist zu kurz".into());
    }
    if read_at::<2>(reader, intensity_offset)? != JPEG_SIGNATURE {
        return Err("JPEG-Signatur im Intensitätsblock fehlt".into());
    }
    Ok(ScanContainer {
        header_field_1: word(&header, 1),
        rows,
        columns,
        reserved: word(&header, 6),
        range_offset,
        range_bytes,
        intensity_offset,
        intensity_bytes,
        trailing_offset,
        trailing_bytes: file_bytes - trailing_offset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn row_fixture() -> (Vec<u8>, ScanContainer) {
        let mut bytes = Vec::new();
        for index in 0..2_u32 {
            for value in [40, index, 3] {
                bytes.extend(value.to_le_bytes());
            }
            for value in [4.5_f64, 5.2, 0.0, 0.000314] {
                bytes.extend(value.to_le_bytes());
            }
            for _ in 0..ROW_BLOCK_COUNT {
                bytes.extend(1_u32.to_le_bytes());
                bytes.push(0xab);
            }
        }
        let mut container = inspect_reader(&mut Cursor::new(fixture())).unwrap();
        container.rows = 2;
        container.columns = 3;
        container.trailing_offset = 0;
        container.trailing_bytes = bytes.len() as u64;
        (bytes, container)
    }

    #[test]
    fn row_blocks_cover_tail_exactly_and_preserve_payload_offsets() {
        let (bytes, container) = row_fixture();
        let result = read_rows(&mut Cursor::new(&bytes), &container).unwrap();
        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.rows[1].prefix.row_offset_candidate, 1);
        assert_eq!(result.consumed_bytes, bytes.len() as u64);
        for row in result.rows {
            for block in row.blocks {
                assert_eq!(bytes[block.offset as usize], 0xab);
                assert_eq!(block.bytes, 1);
            }
        }
    }

    #[test]
    fn row_blocks_reject_lengths_gaps_and_unconsumed_data() {
        let (bytes, mut container) = row_fixture();
        for offset in [0, 8, TRAILING_PREFIX_BYTES, 73] {
            let mut corrupt = bytes.clone();
            corrupt[offset] ^= 0xff;
            assert!(read_rows(&mut Cursor::new(corrupt), &container).is_err());
        }
        for length in 0..bytes.len() {
            container.trailing_bytes = length as u64;
            assert!(read_rows(&mut Cursor::new(&bytes[..length]), &container).is_err());
        }
        let mut extra = bytes.clone();
        extra.push(0);
        container.trailing_bytes = extra.len() as u64;
        assert!(read_rows(&mut Cursor::new(extra), &container).is_err());
    }

    #[test]
    fn trailing_prefix_preserves_raw_values_and_rejects_truncation() {
        let mut bytes = Vec::new();
        for value in [40_u32, 500, 16666] {
            bytes.extend(value.to_le_bytes());
        }
        for value in [4.5_f64, 5.2, -0.00000001, 0.000314] {
            bytes.extend(value.to_le_bytes());
        }
        let metadata = parse_trailing_prefix(&bytes).unwrap().unwrap();
        assert_eq!(metadata.row_offset_candidate, 500);
        assert_eq!(metadata.columns_candidate, 16666);
        assert_eq!(metadata.raw_f64, [4.5, 5.2, -0.00000001, 0.000314]);
        for length in WORD_BYTES..TRAILING_PREFIX_BYTES {
            assert!(parse_trailing_prefix(&bytes[..length]).is_err());
        }
        bytes[TRAILING_FLOAT_OFFSET..TRAILING_FLOAT_OFFSET + DOUBLE_BYTES]
            .copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(parse_trailing_prefix(&bytes).is_err());
        assert!(
            parse_trailing_prefix(&[0; TRAILING_PREFIX_BYTES])
                .unwrap()
                .is_none()
        );
        assert!(parse_trailing_prefix(&[]).unwrap().is_none());
    }

    #[test]
    fn statistics_account_for_invalid_samples_without_dropping_them() {
        let container = inspect_reader(&mut Cursor::new(fixture())).unwrap();
        let stats = DecodedSlice {
            container,
            ranges: vec![f32::NAN, f32::INFINITY, -0.5, 0.0, 2.0, 5.0],
            intensities: vec![0, 1, 2, 3, 4, 255],
        }
        .statistics();
        assert_eq!(stats.samples, 6);
        assert_eq!(stats.non_finite, 2);
        assert_eq!(stats.negative, 1);
        assert_eq!(stats.zero, 1);
        assert_eq!(stats.positive_finite, 2);
        assert_eq!(stats.positive_min_raw, Some(2.0));
        assert_eq!(stats.positive_max_raw, Some(5.0));
    }

    #[test]
    fn intensity_checks_actual_jpeg_dimensions_and_color_type() {
        let mut container = inspect_reader(&mut Cursor::new(fixture())).unwrap();
        container.columns = 8;
        container.rows = 4;
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .encode(&[128; 32], 8, 4, image::ExtendedColorType::L8)
            .unwrap();
        assert_eq!(
            decode_intensity(jpeg.clone(), &container).unwrap().len(),
            32
        );
        container.rows = 3;
        assert!(decode_intensity(jpeg, &container).is_err());
        container.rows = 4;
        let mut rgb = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut rgb)
            .encode(&[128; 96], 8, 4, image::ExtendedColorType::Rgb8)
            .unwrap();
        assert!(decode_intensity(rgb, &container).is_err());
        assert!(decode_intensity(vec![0xff, 0xd8], &container).is_err());
        container.rows = u32::MAX;
        assert!(
            decode_intensity(Vec::new(), &container)
                .unwrap_err()
                .contains("Pixellimit")
        );
    }

    fn fixture() -> Vec<u8> {
        let mut bytes = b"SCV6".to_vec();
        for value in [6_u32, 500, 4, 16666, 500, 1] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(JXR_SIGNATURE);
        for value in [16666_u32, 500, 0, 2] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(JPEG_SIGNATURE);
        bytes.extend([1, 2, 3]);
        bytes
    }

    #[test]
    fn preserves_unknown_fields_and_trailing_data() {
        let info = inspect_reader(&mut Cursor::new(fixture())).unwrap();
        assert_eq!(info.header_field_1, 6);
        assert_eq!(info.trailing_bytes, 3);
        assert_eq!(info.columns, 16666);
    }

    #[test]
    fn rejects_every_truncated_required_prefix() {
        let bytes = fixture();
        let required = bytes.len() - 3;
        for end in 0..required {
            assert!(
                inspect_reader(&mut Cursor::new(&bytes[..end])).is_err(),
                "Länge {end}"
            );
        }
    }

    #[test]
    fn rejects_corrupt_dimensions_lengths_and_signatures() {
        for offset in [0, 8, 12, 20, 28, 32, 36, 40, 44, 48] {
            let mut bytes = fixture();
            bytes[offset] ^= 0xff;
            assert!(
                inspect_reader(&mut Cursor::new(bytes)).is_err(),
                "Byte {offset}"
            );
        }
    }
}
