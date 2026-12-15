//! Zweck: Verlustfreier Bildexport und vorläufige RGB-Zuordnung aus Kugelpanoramen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.

use image::{ImageReader, Rgb32FImage};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, Read, Write},
    path::{Component, Path},
};

const CONTAINER_HEADER: usize = 12;
const IMAGE_HEADER: usize = 20;
const CUBEMAP_HEADER: usize = 11;
const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_METADATA_BYTES: u64 = 8 * 1024 * 1024;
const MAX_PIXELS: u64 = 128 * 1024 * 1024;
const EXR_MAGIC: [u8; 4] = [0x76, 0x2f, 0x31, 0x01];
const JLS_MAGIC: [u8; 4] = [0xff, 0xd8, 0xff, 0xf7];
const CHANNEL_MAX: f32 = 255.0;
const CHANNEL_MAX_16: f32 = 65535.0;
const SRGB_THRESHOLD: f32 = 0.0031308;
const SRGB_LINEAR_FACTOR: f32 = 12.92;
const SRGB_SCALE: f32 = 1.055;
const SRGB_OFFSET: f32 = 0.055;
const SRGB_GAMMA: f32 = 2.4;

#[derive(Debug, Deserialize, Serialize)]
pub struct ImageEntry {
    pub filename: String,
    pub bytes: u64,
    pub attributes: BTreeMap<String, String>,
    pub extracted: Vec<String>,
    pub warning: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ImageExport {
    pub source: String,
    pub rgb_verified: bool,
    pub images: Vec<ImageEntry>,
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_FILE_BYTES {
        return Err(format!(
            "Bild überschreitet Größenlimit: {}",
            path.display()
        ));
    }
    fs::read(path).map_err(|e| e.to_string())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(bytes).map_err(|e| e.to_string())
}

/// Ein eigener nummerierter Ordner pro Standpunkt verhindert Namenskollisionen.
pub fn export_images(setups: &[std::path::PathBuf], destination: &Path) -> Result<usize, String> {
    export_images_with_hdr(setups, destination, true)
}

/// HDR-Option steuert zusätzliche EXR-Nutzdaten und Belichtungspläne; Originale bleiben vollständig.
pub fn export_images_with_hdr(
    setups: &[std::path::PathBuf],
    destination: &Path,
    include_hdr: bool,
) -> Result<usize, String> {
    if setups.is_empty() {
        return Err("Keine Standpunkte ausgewählt".into());
    }
    fs::create_dir(destination)
        .map_err(|e| format!("Bildziel muss neu sein ({}): {e}", destination.display()))?;
    let mut count = 0;
    for (index, setup) in setups.iter().enumerate() {
        let report = export_setup_images_with_hdr(
            setup,
            &destination.join(format!("standpunkt-{:03}", index + 1)),
            include_hdr,
        )?;
        count += report.images.len();
    }
    Ok(count)
}

/// Trennt die beobachtete IMG-Variante anhand expliziter Längenfelder.
/// Das TIFF enthält Metadaten ohne Pixel; JPEG-LS ist noch kein RGB-Bild.
pub fn unpack_img(bytes: &[u8]) -> Result<(Vec<u8>, &[u8]), String> {
    let length = |offset: usize| -> Result<usize, String> {
        let word: [u8; 8] = bytes
            .get(offset..offset + 8)
            .ok_or("IMG-Kopf abgeschnitten")?
            .try_into()
            .map_err(|_| "IMG-Längenfeld ungültig")?;
        usize::try_from(u64::from_le_bytes(word)).map_err(|_| "IMG-Länge zu groß".into())
    };
    if bytes.get(..4) != Some(&[124, 0, 0, 0]) {
        return Err("Unbekannte IMG-Kennung".into());
    }
    let metadata_end = CONTAINER_HEADER
        .checked_add(length(4)?)
        .ok_or("IMG-Längenüberlauf")?;
    let compressed = bytes
        .get(CONTAINER_HEADER..metadata_end)
        .ok_or("IMG-Metadaten abgeschnitten")?;
    let mut metadata = Vec::new();
    flate2::read::ZlibDecoder::new(compressed)
        .take(MAX_METADATA_BYTES + 1)
        .read_to_end(&mut metadata)
        .map_err(|e| e.to_string())?;
    if metadata.len() as u64 > MAX_METADATA_BYTES || !metadata.starts_with(b"II\x2a\0") {
        return Err("IMG-Metadaten sind kein unterstütztes TIFF".into());
    }
    let payload_start = metadata_end
        .checked_add(IMAGE_HEADER)
        .ok_or("IMG-Längenüberlauf")?;
    if bytes.get(metadata_end..metadata_end + 4) != Some(&[124, 0, 0, 0]) {
        return Err("Unbekannter IMG-Bildblock".into());
    }
    let payload_end = payload_start
        .checked_add(length(metadata_end + 4)?)
        .ok_or("IMG-Längenüberlauf")?;
    let payload = bytes
        .get(payload_start..payload_end)
        .ok_or("JPEG-LS abgeschnitten")?;
    if payload_end != bytes.len()
        || !payload.starts_with(&JLS_MAGIC)
        || !payload.ends_with(&[0xff, 0xd9])
    {
        return Err("Unbekannte JPEG-LS-Blockstruktur".into());
    }
    Ok((metadata, payload))
}

/// Exportiert alle Bilddateien des Standpunkts einschließlich nicht referenzierter Dateien.
/// Originale bleiben unverändert. Ein bereits vorhandenes Ziel wird abgewiesen.
pub fn export_setup_images(setup: &Path, destination: &Path) -> Result<ImageExport, String> {
    export_setup_images_with_hdr(setup, destination, true)
}

fn export_setup_images_with_hdr(
    setup: &Path,
    destination: &Path,
    include_hdr: bool,
) -> Result<ImageExport, String> {
    let setup = setup.canonicalize().map_err(|e| e.to_string())?;
    let xml = crate::read_xml(&setup.join(crate::TOC))?;
    let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
    let mut references = BTreeMap::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        if matches!(
            node.tag_name().name(),
            "ImagingSlice" | "LwpoSlice" | "Thumbnail"
        ) {
            let filename = node
                .attribute("filename")
                .ok_or("Bildverweis ohne Dateiname")?;
            if Path::new(filename).components().count() != 1
                || !Path::new(filename)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err("Unsicherer Bildverweis".into());
            }
            let path = setup
                .join(filename)
                .canonicalize()
                .map_err(|e| format!("{filename}: {e}"))?;
            if !path.starts_with(&setup) {
                return Err("Bild liegt außerhalb des Standpunkts".into());
            }
            references.insert(
                filename.to_owned(),
                node.attributes()
                    .map(|a| (a.name().to_owned(), a.value().to_owned()))
                    .collect(),
            );
        }
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&setup).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let extension = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        if references.contains_key(&name)
            || matches!(
                extension.as_str(),
                "img"
                    | "cubemap"
                    | "thumbnail"
                    | "jpg"
                    | "jpeg"
                    | "png"
                    | "exr"
                    | "jxr"
                    | "tif"
                    | "tiff"
            )
        {
            if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
                return Err(format!("Kein reguläres Bild: {name}"));
            }
            files.push((name, path));
        }
    }
    files.sort();
    if files.is_empty() {
        return Err("Keine Bilddateien gefunden".into());
    }
    fs::create_dir(destination)
        .map_err(|e| format!("Ziel muss neu sein ({}): {e}", destination.display()))?;
    let original = destination.join("original");
    let extracted = destination.join("extracted");
    fs::create_dir(&original).map_err(|e| e.to_string())?;
    fs::create_dir(&extracted).map_err(|e| e.to_string())?;
    write_new(&destination.join("setup.xml"), xml.as_bytes())?;
    let mut report = ImageExport {
        source: setup.display().to_string(),
        rgb_verified: false,
        images: Vec::new(),
    };
    for (name, path) in files {
        let bytes = read_limited(&path)?;
        write_new(&original.join(&name), &bytes)?;
        let mut item = ImageEntry {
            filename: name.clone(),
            bytes: bytes.len() as u64,
            attributes: references.remove(&name).unwrap_or_default(),
            extracted: Vec::new(),
            warning: None,
        };
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("img"))
        {
            match unpack_img(&bytes) {
                Ok((metadata, payload)) => {
                    for (suffix, data) in [("metadata.tiff", metadata.as_slice()), ("jls", payload)]
                    {
                        let filename = format!("{name}.{suffix}");
                        write_new(&extracted.join(&filename), data)?;
                        item.extracted.push(filename);
                    }
                }
                Err(error) => item.warning = Some(error),
            }
        } else if include_hdr
            && bytes
                .get(CUBEMAP_HEADER..)
                .is_some_and(|p| p.starts_with(&EXR_MAGIC))
        {
            let filename = format!("{name}.exr");
            write_new(&extracted.join(&filename), &bytes[CUBEMAP_HEADER..])?;
            item.extracted.push(filename);
        }
        report.images.push(item);
    }
    if include_hdr {
        write_new(
            &destination.join("hdr-plan.json"),
            &serde_json::to_vec_pretty(&crate::hdr::plan_hdr(&report))
                .map_err(|e| e.to_string())?,
        )?;
    }
    write_new(
        &destination.join("manifest.json"),
        &serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
    )?;
    Ok(report)
}

/// Decodiert das unveränderte JPEG-LS-Raster als 16-Bit-PNG, ausdrücklich ohne Bayer-Annahme.
pub fn decode_img_raster(source: &Path, destination: &Path) -> Result<(), String> {
    if destination.exists() {
        return Err("Ausgabedatei existiert bereits".into());
    }
    let bytes = read_limited(source)?;
    let (_, payload) = unpack_img(&bytes)?;
    let decoder = codecsls::jpegls::Decoder::new(payload).map_err(|e| e.to_string())?;
    let frame = decoder.frame();
    if frame.components != 1
        || frame.bits_per_sample <= 8
        || u64::from(frame.width) * u64::from(frame.height) > MAX_PIXELS
    {
        return Err("Nicht unterstütztes IMG-Raster".into());
    }
    let decoded = decoder.decode().map_err(|e| e.to_string())?;
    let values = decoded
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .collect::<Vec<_>>();
    let image = image::ImageBuffer::<image::Luma<u16>, Vec<u16>>::from_raw(
        frame.width,
        frame.height,
        values,
    )
    .ok_or("Ungültige Rastergröße")?;
    image
        .save_with_format(destination, image::ImageFormat::Png)
        .map_err(|e| e.to_string())
}

/// Vorläufige Punktfarben aus einem explizit equirektangularen 2:1-Panorama.
/// Bezug: +Z oben, +X bei Bildmitte, Azimut positiv nach +Y/rechts, Yaw in Grad.
pub struct PanoramaColors {
    image: Rgb32FImage,
    yaw: f64,
    hdr: bool,
}

impl PanoramaColors {
    pub fn open(path: &Path, yaw_degrees: f64) -> Result<Self, String> {
        if !yaw_degrees.is_finite() {
            return Err("Yaw muss endlich sein".into());
        }
        let (image, hdr) = load_panorama(path)?;
        Ok(Self {
            image: image.to_rgb32f(),
            yaw: yaw_degrees.to_radians(),
            hdr,
        })
    }

    pub fn sample(&self, point: [f64; 3]) -> Option<[u8; 3]> {
        if point.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let radius = point[0].hypot(point[1]).hypot(point[2]);
        if radius == 0.0 || !radius.is_finite() {
            return None;
        }
        let azimuth = point[1].atan2(point[0]) - self.yaw;
        let u = (azimuth / std::f64::consts::TAU + 0.5).rem_euclid(1.0);
        let v = 0.5 - (point[2] / radius).clamp(-1.0, 1.0).asin() / std::f64::consts::PI;
        let x = (u * f64::from(self.image.width())).floor() as u32;
        let y = ((v * f64::from(self.image.height())).floor() as u32).min(self.image.height() - 1);
        let pixel = self.image.get_pixel(x.min(self.image.width() - 1), y);
        if pixel.0.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some(pixel.0.map(|value| {
            let value = if self.hdr { tonemap_srgb(value) } else { value };
            (value.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u8
        }))
    }
}

/// Vorschau: Reinhard-Tonemapping für lineares EXR, danach sRGB-Übertragung.
fn tonemap_srgb(value: f32) -> f32 {
    let linear = value.max(0.0) / (1.0 + value.max(0.0));
    if linear <= SRGB_THRESHOLD {
        linear * SRGB_LINEAR_FACTOR
    } else {
        SRGB_SCALE * linear.powf(1.0 / SRGB_GAMMA) - SRGB_OFFSET
    }
}

/// Liest ein Panorama (PNG/JPEG/TIFF/EXR) und verlangt das Seitenverhältnis 2:1.
fn load_panorama(path: &Path) -> Result<(image::DynamicImage, bool), String> {
    let reader = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let hdr = reader.format() == Some(image::ImageFormat::OpenExr);
    let image = reader.decode().map_err(|e| e.to_string())?;
    if image.width() != image.height().saturating_mul(2) || image.height() == 0 {
        return Err("Panorama muss equirektangular im Seitenverhältnis 2:1 sein; Cubemaps sind nicht zulässig".into());
    }
    Ok((image, hdr))
}

/// Schreibt ein vorhandenes 2:1-Panorama als 16-Bit-RGB-TIFF in eine neue Datei.
/// EXR erhält Tonemapping und sRGB-Übertragung; LDR-Werte bleiben unverändert.
/// Es entsteht kein neues Panorama aus IMG-Rohdaten.
pub fn export_panorama_tiff(source: &Path, destination: &Path) -> Result<(u32, u32), String> {
    let (image, hdr) = load_panorama(source)?;
    let converted = if hdr {
        let float = image.to_rgb32f();
        let mut output = image::ImageBuffer::<image::Rgb<u16>, Vec<u16>>::new(float.width(), float.height());
        for (target, pixel) in output.pixels_mut().zip(float.pixels()) {
            let rgb = pixel.0.map(|value| {
                if value.is_finite() {
                    (tonemap_srgb(value).clamp(0.0, 1.0) * CHANNEL_MAX_16).round() as u16
                } else {
                    0
                }
            });
            *target = image::Rgb(rgb);
        }
        image::DynamicImage::ImageRgb16(output)
    } else {
        image::DynamicImage::ImageRgb16(image.to_rgb16())
    };
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    let mut writer = std::io::BufWriter::new(file);
    converted
        .write_to(&mut writer, image::ImageFormat::Tiff)
        .map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())?;
    Ok((converted.width(), converted.height()))
}

/// Erwartet CSV x,y,z in scannerlokalen Metern, mit optionaler Kopfzeile.
pub fn colorize_csv(
    panorama: &Path,
    source: &Path,
    destination: &Path,
    yaw: f64,
) -> Result<usize, String> {
    let colors = PanoramaColors::open(panorama, yaw)?;
    let input = std::io::BufReader::new(fs::File::open(source).map_err(|e| e.to_string())?);
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    let mut output = std::io::BufWriter::new(file);
    writeln!(output, "x,y,z,r,g,b,rgb_valid,rgb_verified").map_err(|e| e.to_string())?;
    let mut count = 0;
    for (index, line) in input.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        if index == 0 && line.trim().eq_ignore_ascii_case("x,y,z") {
            continue;
        }
        let coordinates: Vec<f64> = line
            .split(',')
            .map(|s| s.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .map_err(|e| format!("CSV-Zeile {}: {e}", index + 1))?;
        let point: [f64; 3] = coordinates.try_into().map_err(|_| {
            format!(
                "CSV-Zeile {}: genau drei Koordinaten erforderlich",
                index + 1
            )
        })?;
        if let Some([r, g, b]) = colors.sample(point) {
            writeln!(
                output,
                "{},{},{},{r},{g},{b},true,false",
                point[0], point[1], point[2]
            )
        } else {
            writeln!(
                output,
                "{},{},{},,,,false,false",
                point[0], point[1], point[2]
            )
        }
        .map_err(|e| e.to_string())?;
        count += 1;
    }
    output.flush().map_err(|e| e.to_string())?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn img_export_preserves_original_metadata_and_payload() {
        let frame = codecsls::jpegls::FrameInfo {
            width: 2,
            height: 2,
            bits_per_sample: 12,
            components: 1,
        };
        let values = [0_u16, 512, 2048, 4095];
        let pixels: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let payload = codecsls::jpegls::encode(frame, &pixels).unwrap();
        let mut compressor =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        compressor.write_all(b"II\x2a\0metadata").unwrap();
        let compressed = compressor.finish().unwrap();
        let mut bytes = vec![124, 0, 0, 0];
        bytes.extend_from_slice(&(compressed.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&compressed);
        bytes.extend_from_slice(&[124, 0, 0, 0]);
        bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&(pixels.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&payload);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("rtc360-image-test-{}-{stamp}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let setup = root.join("setup");
        fs::create_dir(&setup).unwrap();
        fs::write(setup.join("raw.img"), &bytes).unwrap();
        fs::write(setup.join(crate::TOC), "<Setup><ImagingSlice filename=\"raw.img\" cameraId=\"1\" exposureTimeInMilliseconds=\"10\"/></Setup>").unwrap();
        let destination = root.join("images");
        let report = export_setup_images(&setup, &destination).unwrap();
        assert_eq!(report.images.len(), 1);
        let hdr_path = destination.join("hdr-plan.json");
        let hdr_bytes = fs::read(&hdr_path).unwrap();
        let hdr: serde_json::Value = serde_json::from_slice(&hdr_bytes).unwrap();
        assert_eq!(hdr["unassigned"][0]["filename"], "raw.img");
        let regenerated = root.join("hdr-plan.json");
        crate::hdr::export_hdr_plan(&destination.join("manifest.json"), &regenerated).unwrap();
        assert_eq!(fs::read(&regenerated).unwrap(), hdr_bytes);
        assert!(
            crate::hdr::export_hdr_plan(&destination.join("manifest.json"), &regenerated).is_err()
        );
        assert_eq!(fs::read(&regenerated).unwrap(), hdr_bytes);
        assert!(report.images[0].warning.is_none());
        assert_eq!(
            report.images[0].attributes["exposureTimeInMilliseconds"],
            "10"
        );
        assert_eq!(
            fs::read(destination.join("original/raw.img")).unwrap(),
            bytes
        );
        assert_eq!(
            fs::read(destination.join("extracted/raw.img.jls")).unwrap(),
            payload
        );
        assert!(export_setup_images(&setup, &destination).is_err());
        let png = root.join("raster.png");
        decode_img_raster(&setup.join("raw.img"), &png).unwrap();
        assert_eq!(image::open(png).unwrap().to_luma16().as_raw(), &values);
        let cubemap = [vec![0; CUBEMAP_HEADER], EXR_MAGIC.to_vec()].concat();
        fs::write(setup.join("hdr.cubemap"), &cubemap).unwrap();
        let without_hdr = root.join("without-hdr");
        export_setup_images_with_hdr(&setup, &without_hdr, false).unwrap();
        assert!(!without_hdr.join("hdr-plan.json").exists());
        assert!(!without_hdr.join("extracted/hdr.cubemap.exr").exists());
        assert_eq!(
            fs::read(without_hdr.join("original/hdr.cubemap")).unwrap(),
            cubemap
        );
        let with_hdr = root.join("with-hdr");
        export_setup_images_with_hdr(&setup, &with_hdr, true).unwrap();
        assert!(with_hdr.join("hdr-plan.json").exists());
        assert_eq!(
            fs::read(with_hdr.join("extracted/hdr.cubemap.exr")).unwrap(),
            EXR_MAGIC
        );
        bytes.pop();
        assert!(unpack_img(&bytes).is_err());
        // Nur den vom Test selbst angelegten, eindeutig benannten Ordner entfernen.
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn hdr_values_are_tonemapped_and_invalid_values_remain_uncolored() {
        let image = Rgb32FImage::from_pixel(2, 1, image::Rgb([1.0, 0.0, f32::NAN]));
        let mut colors = PanoramaColors {
            image,
            yaw: 0.0,
            hdr: true,
        };
        assert_eq!(colors.sample([1.0, 0.0, 0.0]), None);
        colors.image = Rgb32FImage::from_pixel(2, 1, image::Rgb([1.0, 0.0, 1.0]));
        assert_eq!(colors.sample([1.0, 0.0, 0.0]), Some([188, 0, 188]));
    }

    #[test]
    fn directions_seam_poles_and_invalid_points() {
        let image = Rgb32FImage::from_fn(8, 4, |x, y| {
            image::Rgb([x as f32 / 7.0, y as f32 / 3.0, 0.0])
        });
        let colors = PanoramaColors {
            image,
            yaw: 0.0,
            hdr: false,
        };
        assert_eq!(colors.sample([1.0, 0.0, 0.0]), Some([146, 170, 0]));
        assert_eq!(colors.sample([-1.0, 0.0, 0.0]), Some([0, 170, 0]));
        assert_eq!(colors.sample([0.0, 0.0, 1.0]), Some([146, 0, 0]));
        assert_eq!(colors.sample([0.0, 0.0, -1.0]), Some([146, 255, 0]));
        assert_eq!(colors.sample([0.0; 3]), None);
        assert_eq!(colors.sample([f64::NAN, 0.0, 0.0]), None);
        let rotated = PanoramaColors {
            yaw: std::f64::consts::FRAC_PI_2,
            ..colors
        };
        assert_eq!(rotated.sample([0.0, 1.0, 0.0]), Some([146, 170, 0]));
    }

    #[test]
    fn rejects_truncated_and_overflowing_img() {
        for size in 0..CONTAINER_HEADER {
            assert!(unpack_img(&vec![0; size]).is_err());
        }
        let mut bytes = vec![124, 0, 0, 0];
        bytes.extend_from_slice(&u64::MAX.to_le_bytes());
        assert!(unpack_img(&bytes).is_err());
    }

    #[test]
    fn panorama_tiff_roundtrip_rejects_wrong_ratio_and_existing_target() {
        let dir = std::env::temp_dir().join(format!("rtc360-pano-tiff-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut png = image::RgbImage::new(4, 2);
        png.put_pixel(2, 0, image::Rgb([200, 100, 50]));
        let source = dir.join("pano.png");
        png.save(&source).unwrap();
        let tiff = dir.join("pano.tif");
        assert_eq!(export_panorama_tiff(&source, &tiff).unwrap(), (4, 2));
        assert!(export_panorama_tiff(&source, &tiff).is_err());
        let colors = PanoramaColors::open(&tiff, 0.0).unwrap();
        // Azimut 0 (+X) liegt bei Bildmitte, Höhenwinkel knapp über Horizont: Zeile 0.
        assert_eq!(colors.sample([1.0, 0.0, 0.1]), Some([200, 100, 50]));
        image::RgbImage::new(3, 2).save(dir.join("bad.png")).unwrap();
        assert!(export_panorama_tiff(&dir.join("bad.png"), &dir.join("bad.tif")).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
