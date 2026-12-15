//! Zweck: RTC360-Inventar als JSON ausgeben. Hardware: Windows-PC. Autor: Codex für Johann Gerner.
use std::{path::PathBuf, process::ExitCode};
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if (args.len() == 4 && args[0] == "export-test-e57")
        || (args.len() == 6
            && (args[0] == "export-scan-rgb" || args[0] == "export-e57-rgb"))
    {
        return image_result((|| {
            let maximum = args
                .last()
                .and_then(|value| value.to_str())
                .ok_or("Punktlimit fehlt")?
                .parse::<u64>()
                .map_err(|e| e.to_string())?;
            let limit = (maximum > 0).then_some(maximum);
            let setup = PathBuf::from(&args[1]);
            let destination = PathBuf::from(&args[2]);
            let report = if args[0] == "export-test-e57" {
                rtc360_core::scan_export::export_e57(&setup, &destination, limit)?
            } else {
                let yaw = args[4]
                    .to_str()
                    .ok_or("Yaw fehlt")?
                    .parse::<f64>()
                    .map_err(|e| e.to_string())?;
                let panorama = PathBuf::from(&args[3]);
                if args[0] == "export-e57-rgb" {
                    rtc360_core::scan_export::export_e57_colored(
                        &setup,
                        &panorama,
                        &destination,
                        yaw,
                        limit,
                    )?
                } else {
                    rtc360_core::scan_export::export_rgb_csv(
                        &setup,
                        &panorama,
                        &destination,
                        yaw,
                        limit,
                    )?
                }
            };
            rtc360_core::scan_export::save_report(&report, &destination.with_extension("json"))?;
            Ok(format!(
                "{} unkalibrierte Scandatenpunkte exportiert: {}",
                report.points,
                destination.display()
            ))
        })());
    }
    if args.len() == 3 && args[0] == "export-panorama-tiff" {
        return image_result(
            rtc360_core::imaging::export_panorama_tiff(
                &PathBuf::from(&args[1]),
                &PathBuf::from(&args[2]),
            )
            .map(|(width, height)| format!("Panorama-TIFF {width}×{height} geschrieben.")),
        );
    }
    if args.len() == 3 && args[0] == "plan-hdr" {
        return image_result(rtc360_core::hdr::export_hdr_plan(
            &PathBuf::from(&args[1]), &PathBuf::from(&args[2]),
        ).map(|count| format!("{count} HDR-Gruppen geplant; Prüfhinweise stehen im Bericht, noch keine Bildfusion.")));
    }
    if args.len() == 3 && args[0] == "export-images" {
        return image_result((|| {
            let project = rtc360_core::inspect_project(&PathBuf::from(&args[1]))?;
            let destination = PathBuf::from(&args[2]);
            let paths: Vec<_> = project.scans.iter().map(|scan| scan.path.clone()).collect();
            let count = rtc360_core::imaging::export_images(&paths, &destination)?;
            Ok(format!(
                "{count} Bilddateien exportiert: {}",
                destination.display()
            ))
        })());
    }
    if args.len() == 3 && args[0] == "decode-img" {
        return image_result(
            rtc360_core::imaging::decode_img_raster(
                &PathBuf::from(&args[1]),
                &PathBuf::from(&args[2]),
            )
            .map(|()| "JPEG-LS-Raster als 16-Bit-PNG gespeichert; noch kein RGB-Bild.".into()),
        );
    }
    if args.len() == 5 && args[0] == "colorize-xyz" {
        return image_result((|| {
            let yaw = args[4]
                .to_str()
                .ok_or("Yaw ungültig")?
                .parse::<f64>()
                .map_err(|e| e.to_string())?;
            let count = rtc360_core::imaging::colorize_csv(
                &PathBuf::from(&args[1]),
                &PathBuf::from(&args[2]),
                &PathBuf::from(&args[3]),
                yaw,
            )?;
            Ok(format!(
                "{count} Punkte verarbeitet; RGB-Zuordnung vorläufig, nicht kalibriert."
            ))
        })());
    }
    if args.len() == 3 && (args[0] == "compare-windows" || args[0] == "compare-control-windows") {
        let compare = if args[0] == "compare-control-windows" {
            rtc360_core::reference_windows::compare_control_windows
        } else {
            rtc360_core::reference_windows::compare_windows
        };
        return match compare(&PathBuf::from(&args[1]), &PathBuf::from(&args[2]))
            .and_then(|report| serde_json::to_string_pretty(&report).map_err(|e| e.to_string()))
        {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Fenstervergleich fehlgeschlagen: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 3 && (args[0] == "inspect-outliers" || args[0] == "inspect-range-outliers") {
        let inspect = if args[0] == "inspect-range-outliers" {
            rtc360_core::reference_neighborhood::inspect_range_outliers
        } else {
            rtc360_core::reference_neighborhood::inspect_outliers
        };
        return match inspect(&PathBuf::from(&args[1]), &PathBuf::from(&args[2]))
            .and_then(|report| serde_json::to_string_pretty(&report).map_err(|e| e.to_string()))
        {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Umgebungsprüfung fehlgeschlagen: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if (args.len() == 3 || args.len() == 4) && args[0] == "compare-grid" {
        let profile_report = args.get(3).map(PathBuf::from);
        return match rtc360_core::reference_grid::compare_grid_with_profile(
            &PathBuf::from(&args[1]),
            &PathBuf::from(&args[2]),
            profile_report.as_deref(),
        )
        .and_then(|report| serde_json::to_string_pretty(&report).map_err(|e| e.to_string()))
        {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Rastervergleich fehlgeschlagen: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 3 && args[0] == "compare-reference" {
        return match rtc360_core::reference::compare_first_slice(
            &PathBuf::from(&args[1]),
            &PathBuf::from(&args[2]),
        ) {
            Ok(report) => match serde_json::to_string_pretty(&report) {
                Ok(json) => {
                    println!("{json}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            },
            Err(error) => {
                eprintln!("Vergleich fehlgeschlagen: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() != 2
        || (args[0] != "inspect"
            && args[0] != "inspect-e57"
            && args[0] != "inspect-scan"
            && args[0] != "decode-scan"
            && args[0] != "inspect-rows"
            && args[0] != "analyze-scan"
            && args[0] != "inspect-raster")
    {
        eprintln!("Bildexport: rtc360-cli export-images <Projektordner> <neuer Zielordner>");
        eprintln!(
            "E57-Test: rtc360-cli export-test-e57 <Standpunkt> <neue.e57> <Punktlimit, 0=alle>"
        );
        eprintln!(
            "Scan-RGB: rtc360-cli export-scan-rgb <Standpunkt> <neue.csv> <2:1-Panorama> <Yaw-Grad> <Punktlimit, 0=alle>"
        );
        eprintln!(
            "E57 mit RGB: rtc360-cli export-e57-rgb <Standpunkt> <neue.e57> <2:1-Panorama, z. B. TIF> <Yaw-Grad> <Punktlimit, 0=alle>"
        );
        eprintln!("Panorama-TIFF: rtc360-cli export-panorama-tiff <2:1-Panorama> <neue.tif>");
        eprintln!("Bildraster: rtc360-cli decode-img <Datei.img> <neues Raster.png>");
        eprintln!("HDR-Plan: rtc360-cli plan-hdr <manifest.json> <neuer Plan.json>");
        eprintln!(
            "RGB vorläufig: rtc360-cli colorize-xyz <2:1-Panorama> <XYZ.csv> <neue RGB.csv> <Yaw-Grad>"
        );
        eprintln!(
            "Zusätzlich: rtc360-cli compare-grid <Standpunktordner> <Referenz.e57> [Profilbericht.json]"
        );
        eprintln!("Zusätzlich: rtc360-cli inspect-outliers <Standpunktordner> <Vergleich.json>");
        eprintln!("Zusätzlich: rtc360-cli compare-windows <Standpunktordner> <Vergleich.json>");
        eprintln!(
            "Zusätzlich: rtc360-cli compare-control-windows <Standpunktordner> <Vergleich.json>"
        );
        eprintln!(
            "Zusätzlich: rtc360-cli inspect-range-outliers <Standpunktordner> <Vergleich.json>"
        );
        eprintln!(
            "Aufruf: rtc360-cli inspect <Projektordner oder project.rtc360>\n        rtc360-cli inspect-scan <SCV6-Datei.scan>\n        rtc360-cli decode-scan <SCV6-Datei.scan>\n        rtc360-cli inspect-raster <Standpunktordner>\n        rtc360-cli inspect-rows <SCV6-Datei.scan>\n        rtc360-cli analyze-scan <SCV6-Datei.scan>\n        rtc360-cli inspect-e57 <Referenz.e57>\n        rtc360-cli compare-reference <erster Slice.scan> <Referenz.e57>"
        );
        return ExitCode::FAILURE;
    }
    let path = PathBuf::from(&args[1]);
    let result = if args[0] == "inspect-e57" {
        rtc360_core::reference::inspect_reference(&path)
            .and_then(|report| serde_json::to_value(report).map_err(|e| e.to_string()))
    } else if args[0] == "analyze-scan" {
        rtc360_core::scan_analysis::analyze_scan(&path)
            .and_then(|report| serde_json::to_value(report).map_err(|e| e.to_string()))
    } else if args[0] == "inspect-rows" {
        rtc360_core::scv6::inspect_scan_rows(&path)
            .and_then(|report| serde_json::to_value(report).map_err(|e| e.to_string()))
    } else if args[0] == "inspect-raster" {
        rtc360_core::raster::inspect_setup_raster(&path)
            .and_then(|report| serde_json::to_value(report).map_err(|e| e.to_string()))
    } else if args[0] == "inspect-scan" {
        rtc360_core::scv6::inspect_scan_container(&path)
            .and_then(|scan| serde_json::to_value(scan).map_err(|e| e.to_string()))
    } else if args[0] == "decode-scan" {
        rtc360_core::scv6::decode_scan_slice(&path)
            .and_then(|scan| serde_json::to_value(scan.statistics()).map_err(|e| e.to_string()))
    } else {
        rtc360_core::inspect_project(&path)
            .and_then(|project| serde_json::to_value(project).map_err(|e| e.to_string()))
    };
    match result {
        Ok(value) => match serde_json::to_string_pretty(&value) {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("JSON-Ausgabe fehlgeschlagen: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("Projektprüfung fehlgeschlagen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn image_result(result: Result<String, String>) -> ExitCode {
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Bildverarbeitung fehlgeschlagen: {error}");
            ExitCode::FAILURE
        }
    }
}
