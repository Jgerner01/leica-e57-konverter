//! Zweck: XML-Aufnahmeparameter und vollständige SCV6-Rasterzuordnung prüfen.
//! Hardware: Leica RTC360. Autor: Codex für Johann Gerner.
use crate::{TOC, read_xml, scv6::inspect_scan_container};
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Component, Path},
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    static FIXTURE_COUNTER: AtomicU64 = AtomicU64::new(0);
    struct Fixture(std::path::PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "rtc360-raster-{}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            for index in 0..2 {
                let mut bytes = b"SCV6".to_vec();
                for value in [6_u32, 1, 4, 3, 1, 0] {
                    bytes.extend(value.to_le_bytes());
                }
                bytes.extend([0x49, 0x49, 0xbc, 0x01]);
                for value in [3_u32, 1, 0, 2] {
                    bytes.extend(value.to_le_bytes());
                }
                bytes.extend([0xff, 0xd8]);
                fs::write(path.join(format!("{index}-test.scan")), bytes).unwrap();
            }
            Self(path)
        }
        fn xml(&self, refs: &str) -> String {
            let xml = format!(
                r#"<Setup><ScanParameters AzRotationIsClockwise="1"
              MeasuredRaster='{{"Horizontal":["uint64","2"],"Vertical":["uint64","3"]}}'
              ClippingWindow='{{"Center":{{"Azimuth":["Angle","179deg"],"Elevation":["Angle","90deg"]}},"Size":{{"Horizontal":["Angle","183deg"],"Vertical":["Angle","300deg"]}}}}'/>{refs}</Setup>"#
            );
            fs::write(self.0.join(TOC), &xml).unwrap();
            xml
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    const REFS: &str = r#"<ScanSlice format="21" filename="1-test.scan"/><ScanSlice format="21" filename="0-test.scan"/>"#;

    #[test]
    fn sorts_slices_and_preserves_clockwise_metadata() {
        let fixture = Fixture::new();
        fixture.xml(REFS);
        let report = inspect_setup_raster(&fixture.0).unwrap();
        assert_eq!(report.total_samples, 6);
        assert_eq!(report.slices[0].filename, "0-test.scan");
        assert_eq!(report.slices[1].row_offset, 1);
        assert!(report.parameters.clockwise);
        assert!(!report.geometry_verified);
    }
    #[test]
    fn rejects_gaps_duplicates_missing_files_and_traversal() {
        let fixture = Fixture::new();
        for refs in [
            r#"<ScanSlice format="21" filename="1-test.scan"/>"#,
            r#"<ScanSlice format="21" filename="0-test.scan"/><ScanSlice format="21" filename="0-other.scan"/>"#,
            r#"<ScanSlice format="21" filename="0-missing.scan"/>"#,
            r#"<ScanSlice format="21" filename="../0-test.scan"/>"#,
        ] {
            fixture.xml(refs);
            assert!(inspect_setup_raster(&fixture.0).is_err());
        }
    }
    #[test]
    fn rejects_bad_parameters_and_incomplete_raster() {
        let fixture = Fixture::new();
        let xml = fixture.xml(REFS);
        for changed in [
            xml.replace("MeasuredRaster", "RequestedRaster"),
            xml.replace("183deg", "NaNdeg"),
            xml.replace("183deg", "183rad"),
            xml.replace("AzRotationIsClockwise=\"1\"", "AzRotationIsClockwise=\"2\""),
            xml.replace("[\"uint64\",\"2\"]", "[\"uint64\",\"0\"]"),
            xml.replace("[\"uint64\",\"2\"]", "[\"uint64\",\"3\"]"),
            xml.replace("[\"uint64\",\"3\"]", "[\"uint64\",\"4\"]"),
        ] {
            fs::write(fixture.0.join(TOC), changed).unwrap();
            assert!(inspect_setup_raster(&fixture.0).is_err());
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RasterParameters {
    pub horizontal_pixels: u64,
    pub vertical_pixels: u64,
    pub azimuth_center_deg: f64,
    pub elevation_center_raw_deg: f64,
    pub horizontal_size_deg: f64,
    pub vertical_size_deg: f64,
    pub clockwise: bool,
    pub nominal_horizontal_step_deg: f64,
    pub nominal_vertical_step_deg: f64,
}
#[derive(Debug, Serialize)]
pub struct SlicePlacement {
    pub index: usize,
    pub filename: String,
    pub row_offset: u64,
    pub rows: u32,
    pub trailing_metadata: Option<crate::scv6::TrailingMetadata>,
    pub trailing_raster_matches: Option<bool>,
}
#[derive(Debug, Serialize)]
pub struct RasterReport {
    pub parameters: RasterParameters,
    pub slices: Vec<SlicePlacement>,
    pub total_samples: u64,
    pub geometry_verified: bool,
}
fn typed_text<'a>(value: &'a Value, kind: &str) -> Result<&'a str, String> {
    let pair = value.as_array().ok_or("Typ-Wert-Paar fehlt")?;
    if pair.len() != 2 || pair[0].as_str() != Some(kind) {
        return Err(format!("Erwarteter Parametertyp: {kind}"));
    }
    pair[1]
        .as_str()
        .ok_or_else(|| "Parameterwert ist kein Text".into())
}
fn angle(value: &Value) -> Result<f64, String> {
    let number: f64 = typed_text(value, "Angle")?
        .strip_suffix("deg")
        .ok_or("Winkeleinheit deg fehlt")?
        .parse()
        .map_err(|_| "Ungültiger Winkel")?;
    if !number.is_finite() {
        return Err("Nicht endlicher Winkel".into());
    }
    Ok(number)
}
fn pixels(value: &Value) -> Result<u64, String> {
    let number: u64 = typed_text(value, "uint64")?
        .parse()
        .map_err(|_| "Ungültige Rastergröße")?;
    if number == 0 || number > u64::from(u32::MAX) {
        return Err("Rastergröße außerhalb des Wertebereichs".into());
    }
    Ok(number)
}
fn parse_parameters(node: roxmltree::Node<'_, '_>) -> Result<RasterParameters, String> {
    let window: Value = serde_json::from_str(
        node.attribute("ClippingWindow")
            .ok_or("ClippingWindow fehlt")?,
    )
    .map_err(|e| e.to_string())?;
    // Angeforderte Raster sind kein Nachweis des tatsächlich aufgenommenen Rasters.
    let raster: Value = serde_json::from_str(
        node.attribute("MeasuredRaster")
            .ok_or("MeasuredRaster fehlt")?,
    )
    .map_err(|e| e.to_string())?;
    let horizontal_pixels = pixels(&raster["Horizontal"])?;
    let vertical_pixels = pixels(&raster["Vertical"])?;
    let horizontal_size_deg = angle(&window["Size"]["Horizontal"])?;
    let vertical_size_deg = angle(&window["Size"]["Vertical"])?;
    if horizontal_size_deg <= 0.0 || vertical_size_deg <= 0.0 {
        return Err("Ungültiges Winkelfenster".into());
    }
    let clockwise = match node.attribute("AzRotationIsClockwise") {
        Some("0") => false,
        Some("1") => true,
        _ => return Err("Drehsinn fehlt oder ist unbekannt".into()),
    };
    Ok(RasterParameters {
        horizontal_pixels,
        vertical_pixels,
        azimuth_center_deg: angle(&window["Center"]["Azimuth"])?,
        elevation_center_raw_deg: angle(&window["Center"]["Elevation"])?,
        horizontal_size_deg,
        vertical_size_deg,
        clockwise,
        nominal_horizontal_step_deg: horizontal_size_deg / horizontal_pixels as f64,
        nominal_vertical_step_deg: vertical_size_deg / vertical_pixels as f64,
    })
}
/// Prüft Vollständigkeit; nominale Winkel sind keine kalibrierte Geometrie.
pub fn inspect_setup_raster(path: &Path) -> Result<RasterReport, String> {
    let xml = read_xml(&path.join(TOC))?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    if !doc.root_element().has_tag_name("Setup") {
        return Err("Kein Setup-XML".into());
    }
    let nodes: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("ScanParameters"))
        .collect();
    if nodes.len() != 1 {
        return Err("Genau ein ScanParameters-Element erforderlich".into());
    }
    let parameters = parse_parameters(nodes[0])?;
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    let mut ordered = BTreeMap::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("ScanSlice")) {
        if node.attribute("format") != Some("21") {
            return Err("Unbekanntes ScanSlice-Format".into());
        }
        let filename = node.attribute("filename").ok_or("Slice-Dateiname fehlt")?;
        let components: Vec<_> = Path::new(filename).components().collect();
        if components.len() != 1 || !matches!(components[0], Component::Normal(_)) {
            return Err("Slice-Dateiname muss direkt im Standpunkt liegen".into());
        }
        let index: usize = filename
            .split_once('-')
            .ok_or("Slice-Index fehlt")?
            .0
            .parse()
            .map_err(|_| "Ungültiger Slice-Index")?;
        if ordered.insert(index, filename).is_some() {
            return Err("Doppelter Slice-Index".into());
        }
    }
    let mut slices = Vec::new();
    let mut row_offset = 0_u64;
    for (expected, (index, filename)) in ordered.into_iter().enumerate() {
        if index != expected {
            return Err(format!("Slice-Lücke: Index {expected} fehlt"));
        }
        let target = root
            .join(filename)
            .canonicalize()
            .map_err(|e| format!("{filename}: {e}"))?;
        if !target.starts_with(&root) {
            return Err("Slice liegt außerhalb des Standpunkts".into());
        }
        let container = inspect_scan_container(&target)?;
        if u64::from(container.columns) != parameters.vertical_pixels {
            return Err(format!(
                "{filename}: Rasterbreite widerspricht MeasuredRaster"
            ));
        }
        let trailing_metadata = crate::scv6::inspect_trailing_metadata(&target)?;
        let trailing_raster_matches = trailing_metadata.as_ref().map(|metadata| {
            u64::from(metadata.row_offset_candidate) == row_offset
                && metadata.columns_candidate == container.columns
        });
        slices.push(SlicePlacement {
            index,
            filename: filename.into(),
            row_offset,
            rows: container.rows,
            trailing_metadata,
            trailing_raster_matches,
        });
        row_offset = row_offset
            .checked_add(u64::from(container.rows))
            .ok_or("Zeilensumme zu groß")?;
    }
    if row_offset != parameters.horizontal_pixels {
        return Err("Slice-Zeilensumme widerspricht MeasuredRaster".into());
    }
    let total_samples = row_offset
        .checked_mul(parameters.vertical_pixels)
        .ok_or("Rasterprodukt zu groß")?;
    Ok(RasterReport {
        parameters,
        slices,
        total_samples,
        geometry_verified: false,
    })
}
