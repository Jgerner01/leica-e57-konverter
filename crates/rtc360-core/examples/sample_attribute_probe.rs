//! Zweck: Gespeicherte XYZ-Typmetadaten separat für den Probe-Reader lesen.
//! Hardware: Windows-PC / RTC360. Autor: Codex für Johann Gerner.
use e57::{E57Reader, Record, RecordDataType, RecordName};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

type GridKey = (i64, i64);

const MAX_REQUEST_BYTES: u64 = 1_048_576;
const MAX_REQUEST_POSITIONS: usize = 10_080;
const PROGRESS_RECORD_INTERVAL: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PhaseTimes {
    delivery: Duration,
    processing: Duration,
}

impl PhaseTimes {
    fn add(&mut self, delivery: Duration, processing: Duration) {
        self.delivery += delivery;
        self.processing += processing;
    }
}

fn read_positions(input: impl Read) -> Result<Vec<GridKey>, String> {
    let mut bytes = Vec::new();
    input
        .take(MAX_REQUEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Positionseingabe nicht lesbar: {e}"))?;
    if bytes.len() as u64 > MAX_REQUEST_BYTES {
        return Err("Positionseingabe überschreitet die Bytegrenze".into());
    }
    let positions: Vec<GridKey> = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Erwartet wird eine JSON-Liste aus [Zeile, Spalte]: {e}"))?;
    if positions.len() > MAX_REQUEST_POSITIONS {
        return Err("Zu viele angeforderte Rasterpositionen".into());
    }
    let mut unique = std::collections::BTreeSet::new();
    if positions
        .iter()
        .any(|&key| key.0 < 0 || key.1 < 0 || !unique.insert(key))
    {
        return Err("Ungültige oder doppelte angeforderte Rasterposition".into());
    }
    Ok(positions)
}

fn read_selected_cells(path: &Path, requested: &[GridKey]) -> Result<Value, String> {
    let started = Instant::now();
    read_selected_cells_with_progress(path, requested, |read, total, complete, times| {
        eprintln!(
            "Lesefortschritt: {read}/{total} Datensätze; {:.3} s; vollständig={complete}",
            started.elapsed().as_secs_f64()
        );
        eprintln!(
            "Phasenzeiten kumuliert: Lieferung={:.6} s; Verarbeitung={:.6} s",
            times.delivery.as_secs_f64(),
            times.processing.as_secs_f64()
        );
    })
}

fn progress_due(records_read: u64) -> bool {
    records_read > 0 && records_read % PROGRESS_RECORD_INTERVAL == 0
}

fn read_selected_cells_with_progress(
    path: &Path,
    requested: &[GridKey],
    mut progress: impl FnMut(u64, u64, bool, PhaseTimes),
) -> Result<Value, String> {
    let mut selected = BTreeMap::new();
    for &key in requested {
        if key.0 < 0 || key.1 < 0 || selected.insert(key, None).is_some() {
            return Err("Ungültige oder doppelte angeforderte Rasterposition".into());
        }
    }
    let mut reader = E57Reader::from_file(path).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzwolke erforderlich".into());
    }
    let cloud = &clouds[0];
    let attributes = xyz_attribute_types(&cloud.prototype)?;
    let attribute_index = |name: RecordName| -> Result<usize, String> {
        let matches: Vec<_> = cloud
            .prototype
            .iter()
            .enumerate()
            .filter(|(_, record)| record.name == name)
            .map(|(index, _)| index)
            .collect();
        match matches.as_slice() {
            [index] => Ok(*index),
            _ => Err("Raster-/Statusattribut fehlt oder ist doppelt".into()),
        }
    };
    let row_index = attribute_index(RecordName::RowIndex)?;
    let column_index = attribute_index(RecordName::ColumnIndex)?;
    let xyz_indices = [
        attribute_index(RecordName::CartesianX)?,
        attribute_index(RecordName::CartesianY)?,
        attribute_index(RecordName::CartesianZ)?,
    ];
    let invalid_index = if cloud
        .prototype
        .iter()
        .any(|r| r.name == RecordName::CartesianInvalidState)
    {
        Some(attribute_index(RecordName::CartesianInvalidState)?)
    } else {
        None
    };
    let mut records_read = 0_u64;
    let mut times = PhaseTimes::default();
    progress(records_read, cloud.records, false, times);
    let mut points = reader.pointcloud_raw(cloud).map_err(|e| e.to_string())?;
    loop {
        // Lieferung umfasst next() einschließlich I/O/Decodierung, nicht nur I/O.
        let delivery_started = Instant::now();
        let values = points.next();
        let delivery_elapsed = delivery_started.elapsed();
        let Some(values) = values else {
            times.add(delivery_elapsed, Duration::ZERO);
            break;
        };
        let processing_started = Instant::now();
        let values = values.map_err(|e| e.to_string())?;
        records_read += 1;
        // Rasteridentitäten direkt als Integer erhalten, ohne Float-Rundung.
        let grid_index = |index: usize| match values[index] {
            e57::RecordValue::Integer(value) if value >= 0 => Ok(value),
            _ => Err("Rasterindex muss ein nichtnegativer Integer sein".to_string()),
        };
        let key = (grid_index(row_index)?, grid_index(column_index)?);
        if let Some(cell) = selected.get_mut(&key) {
            if cell.is_some() {
                return Err("Doppelte gelesene E57-Probezelle".into());
            }
            let numeric = |index: usize| {
                rtc360_core::reference::numeric(&values[index], &cloud.prototype[index].data_type)
            };
            let point = xyz_indices.map(numeric);
            let valid = !invalid_index.is_some_and(|index| numeric(index) != 0.0)
                && point.iter().all(|value| value.is_finite())
                && point.iter().any(|value| *value != 0.0);
            *cell = Some(json!({"e57_row":key.0,"e57_column":key.1,
                "status":if valid {"valid"} else {"invalid"},
                "reference_xyz_m":if valid {Some(point)} else {None}}));
        }
        times.add(delivery_elapsed, processing_started.elapsed());
        if progress_due(records_read) {
            // Ausgabezeit und abschließender JSON-Aufbau sind nicht enthalten.
            progress(records_read, cloud.records, false, times);
        }
    }
    if records_read != cloud.records {
        return Err("Referenz unvollständig".into());
    }
    // Abschluss erst nach vollständiger Lesung und bestätigter Datensatzanzahl.
    progress(records_read, cloud.records, true, times);
    // Fehlende Zellen bleiben abwesend; Python ergänzt sie anhand der festen Liste.
    let cells: Vec<_> = requested
        .iter()
        .filter_map(|key| selected[key].clone())
        .collect();
    Ok(json!({"cells":cells,"xyz_attribute_types":attributes}))
}

fn attribute_type(data_type: &RecordDataType) -> Value {
    // Fehlende Float-Grenzen bleiben null; keine gemessenen Grenzen erfinden.
    match data_type {
        RecordDataType::Single { min, max } => json!({"kind":"Single","min":min,"max":max}),
        RecordDataType::Double { min, max } => json!({"kind":"Double","min":min,"max":max}),
        RecordDataType::Integer { min, max } => json!({"kind":"Integer","min":min,"max":max}),
        RecordDataType::ScaledInteger {
            min,
            max,
            scale,
            offset,
        } => json!({"kind":"ScaledInteger","min":min,"max":max,"scale":scale,"offset":offset}),
    }
}

fn xyz_attribute_types(prototype: &[Record]) -> Result<Value, String> {
    let mut result = serde_json::Map::new();
    for (name, key) in [
        (RecordName::CartesianX, "cartesianX"),
        (RecordName::CartesianY, "cartesianY"),
        (RecordName::CartesianZ, "cartesianZ"),
    ] {
        let matches: Vec<_> = prototype.iter().filter(|r| r.name == name).collect();
        if matches.len() != 1 {
            return Err(format!("Genau ein Attribut {key} erforderlich"));
        }
        result.insert(key.into(), attribute_type(&matches[0].data_type));
    }
    Ok(Value::Object(result))
}

fn read_attribute_types(path: &Path) -> Result<Value, String> {
    let reader = E57Reader::from_file(path).map_err(|e| e.to_string())?;
    let clouds = reader.pointclouds();
    if clouds.len() != 1 {
        return Err("Genau eine Referenzwolke erforderlich".into());
    }
    xyz_attribute_types(&clouds[0].prototype)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let selection_mode = args.len() == 2 && args[1] == "--positions-stdin";
    if args.len() != 1 && !selection_mode {
        return Err("Aufruf: sample_attribute_probe <Referenz.e57> [--positions-stdin]".into());
    }
    if selection_mode {
        // Nur angeforderte Zellen und Typmetadaten; keine Geometriefreigabe.
        let positions = read_positions(std::io::stdin().lock())?;
        println!("{}", read_selected_cells(Path::new(&args[0]), &positions)?);
        return Ok(());
    }
    println!(
        "{}",
        json!({"xyz_attribute_types":read_attribute_types(Path::new(&args[0]))?,
        "geometry_verified":false})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use e57::{E57Writer, RecordValue};
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn phase_times_accumulate_separately() {
        const DELIVERY: Duration = Duration::from_millis(7);
        const PROCESSING: Duration = Duration::from_millis(3);
        let mut times = PhaseTimes::default();
        times.add(DELIVERY, PROCESSING);
        times.add(DELIVERY, Duration::ZERO);
        assert_eq!(times.delivery, DELIVERY * 2);
        assert_eq!(times.processing, PROCESSING);
    }

    #[test]
    fn progress_is_limited_to_record_boundaries() {
        assert!(!progress_due(0));
        assert!(!progress_due(PROGRESS_RECORD_INTERVAL - 1));
        assert!(progress_due(PROGRESS_RECORD_INTERVAL));
        assert!(!progress_due(PROGRESS_RECORD_INTERVAL + 1));
        assert!(progress_due(PROGRESS_RECORD_INTERVAL * 2));
    }

    #[test]
    fn position_json_is_bounded_and_strict() {
        assert_eq!(
            read_positions(&b"[[1,0],[3,0],[0,0]]"[..]).unwrap(),
            vec![(1, 0), (3, 0), (0, 0)]
        );
        assert!(read_positions(&b"[]"[..]).unwrap().is_empty());
        for invalid in [
            "null",
            "[[true,0]]",
            "[[1.0,0]]",
            "[[1]]",
            "[[1,0,2]]",
            "[[-1,0]]",
            "[[0,0],[0,0]]",
            "[] []",
            "[[9223372036854775808,0]]",
        ] {
            assert!(read_positions(invalid.as_bytes()).is_err(), "{invalid}");
        }
        let positions: Vec<_> = (0..MAX_REQUEST_POSITIONS).map(|row| (row, 0)).collect();
        let mut bytes = serde_json::to_vec(&positions).unwrap();
        assert_eq!(
            read_positions(bytes.as_slice()).unwrap().len(),
            MAX_REQUEST_POSITIONS
        );
        bytes = serde_json::to_vec(&vec![(0, 0); MAX_REQUEST_POSITIONS + 1]).unwrap();
        assert!(
            read_positions(bytes.as_slice())
                .unwrap_err()
                .contains("Zu viele")
        );
        let bytes = vec![b' '; (MAX_REQUEST_BYTES + 1) as usize];
        assert!(
            read_positions(bytes.as_slice())
                .unwrap_err()
                .contains("Bytegrenze")
        );
    }

    #[test]
    fn selected_file_cells_preserve_order_status_and_xyz() {
        check_selected_file_cells(None);
    }

    #[test]
    fn selected_file_cells_remain_local_with_scan_pose() {
        // 180 Grad um Z plus Translation: globale XYZ wären [8.75, 22.5, 33.75].
        const TRANSLATION: [f64; 3] = [10.0, 20.0, 30.0];
        let pose = e57::Transform {
            rotation: e57::Quaternion {
                w: 0.0,
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            translation: e57::Translation {
                x: TRANSLATION[0],
                y: TRANSLATION[1],
                z: TRANSLATION[2],
            },
        };
        check_selected_file_cells(Some(pose));
    }

    fn check_selected_file_cells(pose: Option<e57::Transform>) {
        const LAST_INDEX: i64 = 3;
        const MAX_INVALID_STATE: i64 = 2;
        const VALID_STATE: i64 = 0;
        const INVALID_STATE: i64 = 1;
        let mut prototype: Vec<_> = [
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
        for name in [
            RecordName::RowIndex,
            RecordName::ColumnIndex,
            RecordName::CartesianInvalidState,
        ] {
            let maximum = if name == RecordName::CartesianInvalidState {
                MAX_INVALID_STATE
            } else {
                LAST_INDEX
            };
            prototype.push(Record {
                name,
                data_type: RecordDataType::Integer {
                    min: 0,
                    max: maximum,
                },
            });
        }
        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/sample-attribute-tests");
        fs::create_dir_all(&directory).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = directory.join(format!("selection-{}-{nonce}.e57", std::process::id()));
        let mut writer = E57Writer::from_file(&path, "selection-test").unwrap();
        let mut cloud = writer.add_pointcloud("cloud", prototype).unwrap();
        cloud.set_transform(pose.clone());
        for (row, state) in [(0, VALID_STATE), (1, INVALID_STATE), (2, VALID_STATE)] {
            cloud
                .add_point(vec![
                    RecordValue::Double(1.25),
                    RecordValue::Double(-2.5),
                    RecordValue::Double(3.75),
                    RecordValue::Integer(row),
                    RecordValue::Integer(0),
                    RecordValue::Integer(state),
                ])
                .unwrap();
        }
        cloud.finalize().unwrap();
        writer.finalize().unwrap();
        drop(writer);
        // Gespeicherte Pose nachweisen, damit der Test nicht ohne Pose besteht.
        let reader = E57Reader::from_file(&path).unwrap();
        let clouds = reader.pointclouds();
        match (&pose, &clouds[0].transform) {
            (Some(expected), Some(actual)) => {
                assert_eq!(
                    [
                        actual.rotation.w,
                        actual.rotation.x,
                        actual.rotation.y,
                        actual.rotation.z
                    ],
                    [
                        expected.rotation.w,
                        expected.rotation.x,
                        expected.rotation.y,
                        expected.rotation.z
                    ]
                );
                assert_eq!(
                    [
                        actual.translation.x,
                        actual.translation.y,
                        actual.translation.z
                    ],
                    [
                        expected.translation.x,
                        expected.translation.y,
                        expected.translation.z
                    ]
                );
            }
            (None, None) => {}
            _ => panic!("Gespeicherte Pose entspricht nicht dem Testfall"),
        }
        // Reihenfolge weicht von der Datei ab; Zeile 2 ist nicht angefordert, 3 fehlt.
        let result = read_selected_cells(&path, &[(1, 0), (3, 0), (0, 0)]).unwrap();
        let mut events = Vec::new();
        let observed = read_selected_cells_with_progress(
            &path,
            &[(1, 0), (3, 0), (0, 0)],
            |read, total, complete, times| events.push((read, total, complete, times)),
        )
        .unwrap();
        const STORED_RECORDS: u64 = 3;
        assert_eq!(observed, result);
        assert_eq!(
            events
                .iter()
                .map(|&(read, total, complete, _)| (read, total, complete))
                .collect::<Vec<_>>(),
            vec![
                (0, STORED_RECORDS, false),
                (STORED_RECORDS, STORED_RECORDS, true)
            ]
        );
        assert_eq!(events[0].3, PhaseTimes::default());
        assert!(events[1].3.delivery >= events[0].3.delivery);
        assert!(events[1].3.processing >= events[0].3.processing);
        events.clear();
        assert!(
            read_selected_cells_with_progress(
                &path,
                &[(0, 0), (0, 0)],
                |read, total, complete, times| events.push((read, total, complete, times)),
            )
            .is_err()
        );
        assert!(events.is_empty());
        assert_eq!(
            result["cells"],
            json!([
                {"e57_row":1,"e57_column":0,"status":"invalid","reference_xyz_m":null},
                {"e57_row":0,"e57_column":0,"status":"valid","reference_xyz_m":[1.25,-2.5,3.75]}
            ])
        );
        assert_eq!(
            result["xyz_attribute_types"],
            read_attribute_types(&path).unwrap()
        );
        assert!(read_selected_cells(&path, &[(0, 0), (0, 0)]).is_err());
        assert!(read_selected_cells(&path, &[(-1, 0)]).is_err());
        assert_eq!(read_selected_cells(&path, &[]).unwrap()["cells"], json!([]));
        // Testdatei bleibt für eine manuelle Gegenprüfung erhalten.
    }

    #[test]
    fn file_roundtrip_preserves_types_and_stored_integer_bounds() {
        const MIN: i64 = -100;
        const MAX: i64 = 100;
        const SCALE: f64 = 0.001;
        const OFFSET: f64 = 2.0;
        let prototype = vec![
            Record {
                name: RecordName::CartesianX,
                data_type: RecordDataType::ScaledInteger {
                    min: MIN,
                    max: MAX,
                    scale: SCALE,
                    offset: OFFSET,
                },
            },
            Record {
                name: RecordName::CartesianY,
                data_type: RecordDataType::Single {
                    min: Some(-10.0),
                    max: Some(10.0),
                },
            },
            Record {
                name: RecordName::CartesianZ,
                data_type: RecordDataType::Double {
                    min: None,
                    max: None,
                },
            },
        ];
        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/sample-attribute-tests");
        fs::create_dir_all(&directory).unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = directory.join(format!("types-{}-{nonce}.e57", std::process::id()));
        let mut writer = E57Writer::from_file(&path, "attribute-test").unwrap();
        let mut cloud = writer.add_pointcloud("cloud", prototype).unwrap();
        cloud
            .add_point(vec![
                RecordValue::ScaledInteger(1),
                RecordValue::Single(3.0),
                RecordValue::Double(4.0),
            ])
            .unwrap();
        cloud.finalize().unwrap();
        writer.finalize().unwrap();
        drop(writer);
        let result = read_attribute_types(&path).unwrap();
        assert_eq!(
            result,
            json!({
                "cartesianX":{"kind":"ScaledInteger","min":MIN,"max":MAX,"scale":SCALE,"offset":OFFSET},
                "cartesianY":{"kind":"Single","min":-10.0,"max":10.0},
                "cartesianZ":{"kind":"Double","min":null,"max":null}
            })
        );
        // Testdatei bleibt für eine manuelle Gegenprüfung erhalten.
    }

    #[test]
    fn integer_metadata_and_ambiguous_prototypes() {
        let record = Record {
            name: RecordName::CartesianX,
            data_type: RecordDataType::Integer { min: -2, max: 7 },
        };
        assert_eq!(
            attribute_type(&record.data_type),
            json!({"kind":"Integer","min":-2,"max":7})
        );
        assert!(xyz_attribute_types(&[]).is_err());
        assert!(xyz_attribute_types(&[record.clone(), record]).is_err());
    }
}
