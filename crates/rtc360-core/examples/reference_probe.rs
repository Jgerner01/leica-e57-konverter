//! Zweck: Begrenzte Diagnose von Rasterzuordnung und Referenzdistanzen.
//! Hardware: RTC360-Testdaten. Autor: Codex für Johann Gerner.
use std::path::Path;
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("Aufruf: reference_probe <Slice.scan> <Referenz.e57>".into());
    }
    let slice = rtc360_core::scv6::decode_scan_slice(Path::new(&args[0]))?;
    let report = rtc360_core::reference::inspect_reference(Path::new(&args[1]))?;
    let points = &report.clouds.first().ok_or("Keine Wolke")?.samples_local;
    let columns = slice.container.columns as usize;
    let mut best = Vec::new();
    for raw_row in 0..slice.container.rows.min(4) as usize {
        for direction in [-1_i64, 1] {
            for offset in -(columns as i64)..(2 * columns) as i64 {
                let mut errors = Vec::new();
                for point in points {
                    let index = offset
                        + direction * point.get("RowIndex").ok_or("RowIndex fehlt")?.round() as i64;
                    if index < 0 || index >= columns as i64 {
                        break;
                    }
                    let range = slice.ranges[raw_row * columns + index as usize] as f64;
                    if !range.is_finite() || range <= 0.0 {
                        break;
                    }
                    let reference = ["CartesianX", "CartesianY", "CartesianZ"]
                        .iter()
                        .map(|k| point[*k].powi(2))
                        .sum::<f64>()
                        .sqrt();
                    errors.push(range - reference);
                }
                if errors.len() != points.len() {
                    continue;
                }
                let rms = (errors.iter().map(|v| v * v).sum::<f64>() / errors.len() as f64).sqrt();
                best.push((rms, raw_row, direction, offset, errors));
            }
        }
    }
    best.sort_by(|a, b| a.0.total_cmp(&b.0));
    best.truncate(8);
    println!(
        "{}",
        serde_json::to_string_pretty(&best).map_err(|e| e.to_string())?
    );
    Ok(())
}
