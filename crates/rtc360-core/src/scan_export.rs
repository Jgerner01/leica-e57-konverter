//! Zweck: Unkalibrierter Testexport echter SCV6-Punkte nach E57 oder RGB-CSV.
//! Hardware: Leica RTC360 / Windows-PC. Autor: Codex für Johann Gerner.

use crate::{
    imaging::PanoramaColors,
    raster::inspect_setup_raster,
    scv6::{decode_scan_slice, inspect_scan_rows},
};
use e57::{E57Writer, Record, RecordDataType, RecordName, RecordValue};
use serde::Serialize;
use std::{
    fs::{File, OpenOptions},
    io::{BufWriter, Write},
    path::Path,
};

const INTENSITY_MAX: i64 = 255;
const COLOR_MAX: i64 = 255;
/// Ersatzfarbe für Punkte, deren Panoramapixel ungültig ist; wird im Bericht gezählt.
const UNCOLORED_GRAY: u8 = 128;
const DIAGNOSTIC_DESCRIPTION: &str = "Unkalibrierter RTC360-Testexport: Rohwinkelhypothese mit XML-Tilt, keine Kinematikkorrektur; keine Messgenauigkeitsfreigabe. Keine Projektpose, RGB oder Panoramabilder in dieser E57.";
const COLORED_DESCRIPTION: &str = "Unkalibrierter RTC360-Testexport mit vorläufiger RGB-Zuordnung aus einem 2:1-Panorama: Rohwinkelhypothese mit XML-Tilt, keine Kinematikkorrektur, keine Parallaxen-/Verdeckungskorrektur; keine Messgenauigkeits- oder Farbfreigabe. Punkte ohne gültiges Panoramapixel sind grau (128) gefüllt.";

#[derive(Debug, Serialize)]
pub struct ExportReport {
    pub source: String,
    pub output: String,
    pub points: u64,
    pub skipped_invalid_ranges: u64,
    pub uncolored_points: u64,
    pub point_limit: Option<u64>,
    pub limit_reached: bool,
    pub geometry_verified: bool,
    pub rgb_verified: bool,
    pub panorama: Option<String>,
    pub panorama_yaw_deg: Option<f64>,
}

struct ExportPoint {
    xyz: [f64; 3],
    intensity: u8,
    row: i64,
    column: i64,
}

fn raw_point(
    range: f64,
    parameters: [f64; 4],
    column: usize,
    tilt: [[f64; 3]; 3],
) -> Result<[f64; 3], String> {
    let azimuth = parameters[0] + column as f64 * parameters[2];
    let elevation = parameters[1] + column as f64 * parameters[3];
    let point = [
        range * elevation.cos() * azimuth.sin(),
        range * elevation.cos() * azimuth.cos(),
        range * elevation.sin(),
    ];
    let rotated = tilt.map(|row| row.into_iter().zip(point).map(|(a, b)| a * b).sum::<f64>());
    if rotated.iter().any(|value| !value.is_finite()) {
        return Err("Nicht endliche Rohwinkel oder Koordinaten".into());
    }
    Ok(rotated)
}

/// Verwendet dieselbe unkalibrierte Winkelhypothese wie der vorhandene Referenzvergleich.
fn visit_points(
    setup: &Path,
    limit: Option<u64>,
    report: &mut ExportReport,
    mut emit: impl FnMut(ExportPoint) -> Result<(), String>,
) -> Result<(), String> {
    if limit == Some(0) {
        return Err("Punktlimit muss größer null sein".into());
    }
    let raster = inspect_setup_raster(setup)?;
    let tilt = crate::reference_grid::tilt_matrix(setup)?;
    for placement in raster.slices {
        let path = setup.join(&placement.filename);
        let slice = decode_scan_slice(&path)?;
        let metadata = inspect_scan_rows(&path)?;
        let width = slice.container.columns as usize;
        let height = slice.container.rows as usize;
        if metadata.rows.len() != height
            || slice.ranges.len() != width * height
            || slice.intensities.len() != width * height
        {
            return Err("Raster-/Metadatenlängen stimmen nicht überein".into());
        }
        for (row, parameters) in metadata.rows.iter().enumerate() {
            let global_row = placement.row_offset + row as u64;
            if u64::from(parameters.prefix.row_offset_candidate) != global_row {
                return Err("Zeilenoffset passt nicht zur Rasterzuordnung".into());
            }
            for column in 0..width {
                let index = row * width + column;
                let range = f64::from(slice.ranges[index]);
                if !range.is_finite() || range <= 0.0 {
                    report.skipped_invalid_ranges += 1;
                    continue;
                }
                let xyz = raw_point(range, parameters.prefix.raw_f64, column, tilt)?;
                emit(ExportPoint {
                    xyz,
                    intensity: slice.intensities[index],
                    row: global_row as i64,
                    column: column as i64,
                })?;
                report.points += 1;
                if limit.is_some_and(|maximum| report.points >= maximum) {
                    report.limit_reached = true;
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

fn report(setup: &Path, output: &Path, limit: Option<u64>) -> ExportReport {
    ExportReport {
        source: setup.display().to_string(),
        output: output.display().to_string(),
        points: 0,
        skipped_invalid_ranges: 0,
        uncolored_points: 0,
        point_limit: limit,
        limit_reached: false,
        geometry_verified: false,
        rgb_verified: false,
        panorama: None,
        panorama_yaw_deg: None,
    }
}

fn prototype(colored: bool) -> Vec<Record> {
    let mut records: Vec<_> = [
        RecordName::CartesianX,
        RecordName::CartesianY,
        RecordName::CartesianZ,
    ]
    .into_iter()
    .map(|name| Record {
        name,
        data_type: RecordDataType::Double {
            min: None,
            max: None,
        },
    })
    .collect();
    records.push(Record {
        name: RecordName::Intensity,
        data_type: RecordDataType::Integer {
            min: 0,
            max: INTENSITY_MAX,
        },
    });
    if colored {
        for name in [
            RecordName::ColorRed,
            RecordName::ColorGreen,
            RecordName::ColorBlue,
        ] {
            records.push(Record {
                name,
                data_type: RecordDataType::Integer {
                    min: 0,
                    max: COLOR_MAX,
                },
            });
        }
    }
    for name in [RecordName::RowIndex, RecordName::ColumnIndex] {
        records.push(Record {
            name,
            data_type: RecordDataType::Integer {
                min: 0,
                max: i64::from(u32::MAX),
            },
        });
    }
    records
}

fn values(point: ExportPoint, rgb: Option<[u8; 3]>) -> Vec<RecordValue> {
    let mut values = vec![
        RecordValue::Double(point.xyz[0]),
        RecordValue::Double(point.xyz[1]),
        RecordValue::Double(point.xyz[2]),
        RecordValue::Integer(i64::from(point.intensity)),
    ];
    if let Some(color) = rgb {
        values.extend(color.map(|channel| RecordValue::Integer(i64::from(channel))));
    }
    values.push(RecordValue::Integer(point.row));
    values.push(RecordValue::Integer(point.column));
    values
}

/// Schreibt echte Punkte, niemals Platzhalter. Vorhandene Ziele werden atomar abgewiesen.
pub fn export_e57(
    setup: &Path,
    destination: &Path,
    limit: Option<u64>,
) -> Result<ExportReport, String> {
    write_e57(setup, destination, limit, None)
}

/// Wie `export_e57`, ergänzt aber RGB je Punkt aus einem 2:1-Panorama (z. B. der TIF-Datei).
pub fn export_e57_colored(
    setup: &Path,
    panorama: &Path,
    destination: &Path,
    yaw: f64,
    limit: Option<u64>,
) -> Result<ExportReport, String> {
    let colors = PanoramaColors::open(panorama, yaw)?;
    let mut report = write_e57(setup, destination, limit, Some(&colors))?;
    report.panorama = Some(panorama.display().to_string());
    report.panorama_yaw_deg = Some(yaw);
    Ok(report)
}

fn write_e57(
    setup: &Path,
    destination: &Path,
    limit: Option<u64>,
    colors: Option<&PanoramaColors>,
) -> Result<ExportReport, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let identifier = format!("rtc360-diagnostic-{}-{stamp}", std::process::id());
    let mut writer = E57Writer::new(file, &identifier).map_err(|e| e.to_string())?;
    let mut cloud = writer
        .add_pointcloud(&format!("{identifier}-scan"), prototype(colors.is_some()))
        .map_err(|e| e.to_string())?;
    cloud.set_name(Some(format!(
        "{} – UNKALIBRIERT",
        setup.file_name().unwrap_or_default().to_string_lossy()
    )));
    cloud.set_description(Some(
        if colors.is_some() { COLORED_DESCRIPTION } else { DIAGNOSTIC_DESCRIPTION }.into(),
    ));
    let mut report = report(setup, destination, limit);
    let mut uncolored = 0;
    visit_points(setup, limit, &mut report, |point| {
        let rgb = colors.map(|colors| {
            colors.sample(point.xyz).unwrap_or_else(|| {
                uncolored += 1;
                [UNCOLORED_GRAY; 3]
            })
        });
        cloud.add_point(values(point, rgb)).map_err(|e| e.to_string())
    })?;
    report.uncolored_points = uncolored;
    if report.points == 0 {
        return Err("Keine positiven endlichen Rohpunkte vorhanden".into());
    }
    cloud.finalize().map_err(|e| e.to_string())?;
    writer.finalize().map_err(|e| e.to_string())?;
    Ok(report)
}

/// RGB stammt aus einem explizit gewählten Kugelpanorama im gleichen lokalen Bezug.
pub fn export_rgb_csv(
    setup: &Path,
    panorama: &Path,
    destination: &Path,
    yaw: f64,
    limit: Option<u64>,
) -> Result<ExportReport, String> {
    let colors = PanoramaColors::open(panorama, yaw)?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|e| e.to_string())?;
    let mut output = BufWriter::new(file);
    writeln!(
        output,
        "x,y,z,intensity,raw_row,raw_column,r,g,b,rgb_valid,geometry_verified,rgb_verified"
    )
    .map_err(|e| e.to_string())?;
    let mut report = report(setup, destination, limit);
    report.panorama = Some(panorama.display().to_string());
    report.panorama_yaw_deg = Some(yaw);
    let mut uncolored = 0;
    visit_points(setup, limit, &mut report, |point| {
        let [x, y, z] = point.xyz;
        let rgb = match colors.sample(point.xyz) {
            Some([r, g, b]) => format!("{r},{g},{b},true"),
            None => {
                uncolored += 1;
                ",,,false".into()
            }
        };
        writeln!(
            output,
            "{x},{y},{z},{},{},{},{rgb},false,false",
            point.intensity, point.row, point.column
        )
        .map_err(|e| e.to_string())
    })?;
    report.uncolored_points = uncolored;
    output.flush().map_err(|e| e.to_string())?;
    if report.points == 0 {
        return Err("Keine positiven endlichen Rohpunkte vorhanden".into());
    }
    Ok(report)
}

/// Ein fertiger Bericht kennzeichnet den erfolgreichen Abschluss; Teildateien sind keine Freigabe.
pub fn save_report(report: &ExportReport, path: &Path) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|e| e.to_string())?;
    let mut file: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_axes_tilt_and_invalid_parameters() {
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            raw_point(2.0, [0.0; 4], 0, identity).unwrap(),
            [0.0, 2.0, 0.0]
        );
        let rotation = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(
            raw_point(2.0, [0.0; 4], 0, rotation).unwrap(),
            [-2.0, 0.0, 0.0]
        );
        assert!(raw_point(2.0, [f64::NAN; 4], 0, identity).is_err());
    }
    #[test]
    fn e57_roundtrip_preserves_multiple_real_values_and_raster_indices() {
        let mut stream = std::io::Cursor::new(Vec::new());
        let mut writer = E57Writer::new(&mut stream, "test-file").unwrap();
        let mut cloud = writer.add_pointcloud("test-cloud", prototype(false)).unwrap();
        for row in 0..2 {
            cloud
                .add_point(values(
                    ExportPoint {
                        xyz: [1.25, -2.5, row as f64],
                        intensity: 173,
                        row,
                        column: 7,
                    },
                    None,
                ))
                .unwrap();
        }
        cloud.finalize().unwrap();
        writer.finalize().unwrap();
        drop(writer);
        stream.set_position(0);
        let mut reader = e57::E57Reader::new(stream).unwrap();
        let cloud = reader.pointclouds().remove(0);
        assert_eq!(cloud.records, 2);
        let points: Vec<_> = reader
            .pointcloud_raw(&cloud)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        for (row, point) in points.iter().enumerate() {
            assert!(matches!(point[0], RecordValue::Double(value) if value == 1.25));
            assert!(matches!(point[1], RecordValue::Double(value) if value == -2.5));
            assert!(matches!(point[2], RecordValue::Double(value) if value == row as f64));
            assert!(matches!(point[3], RecordValue::Integer(173)));
            assert!(matches!(point[4], RecordValue::Integer(value) if value == row as i64));
            assert!(matches!(point[5], RecordValue::Integer(7)));
        }
    }
    #[test]
    fn colored_e57_roundtrip_keeps_rgb_between_intensity_and_indices() {
        let mut stream = std::io::Cursor::new(Vec::new());
        let mut writer = E57Writer::new(&mut stream, "test-file").unwrap();
        let mut cloud = writer.add_pointcloud("test-cloud", prototype(true)).unwrap();
        cloud
            .add_point(values(
                ExportPoint {
                    xyz: [1.0, 2.0, 3.0],
                    intensity: 9,
                    row: 4,
                    column: 5,
                },
                Some([10, 200, 255]),
            ))
            .unwrap();
        cloud.finalize().unwrap();
        writer.finalize().unwrap();
        drop(writer);
        stream.set_position(0);
        let mut reader = e57::E57Reader::new(stream).unwrap();
        let cloud = reader.pointclouds().remove(0);
        let points: Vec<_> = reader
            .pointcloud_raw(&cloud)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(matches!(points[0][3], RecordValue::Integer(9)));
        assert!(matches!(points[0][4], RecordValue::Integer(10)));
        assert!(matches!(points[0][5], RecordValue::Integer(200)));
        assert!(matches!(points[0][6], RecordValue::Integer(255)));
        assert!(matches!(points[0][7], RecordValue::Integer(4)));
        assert!(matches!(points[0][8], RecordValue::Integer(5)));
    }
}
