//! Zweck: OpenEXR-Decodierung einer RTC360-Würfelfläche untersuchen.
//! Hardware: RTC360-Testdaten. Autor: Codex für Johann Gerner.
use std::{io::Cursor, path::PathBuf};
fn main() -> Result<(), String> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("Cubemap-Pfad fehlt")?);
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let payload = if bytes.starts_with(&[0x76, 0x2f, 0x31, 0x01]) {
        &bytes[..]
    } else {
        bytes.get(11..).ok_or("Container zu kurz")?
    };
    let image = image::ImageReader::with_format(Cursor::new(payload), image::ImageFormat::OpenExr)
        .decode()
        .map_err(|e| e.to_string())?;
    println!("{} x {} {:?}", image.width(), image.height(), image.color());
    Ok(())
}
