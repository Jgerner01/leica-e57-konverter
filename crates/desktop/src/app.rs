//! Zweck: Projektansicht, Auswahl und Exportvorbereitung.
//! Hardware: Windows-PC. Autor: Codex für Johann Gerner.
use eframe::egui::{self, Color32, RichText};
use rtc360_core::{Project, inspect_project};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub const WINDOW_SIZE: [f32; 2] = [1180.0, 800.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [900.0, 660.0];
const SIDEBAR_WIDTH: f32 = 310.0;
const SPACE: f32 = 12.0;
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const EXPORT_DIRECTORY_NAME: &str = "Exporte";
const TEST_POINT_LIMIT: u64 = 100_000;
const MAX_TEST_POINT_LIMIT: u64 = 100_000_000;
const EXPORT_PANEL_HEIGHT: f32 = 285.0;
const BLUE: Color32 = Color32::from_rgb(28, 96, 180);
const MUTED: Color32 = Color32::from_rgb(88, 101, 120);
const WARNING: Color32 = Color32::from_rgb(153, 91, 12);

#[derive(Default, PartialEq)]
enum DetailTab {
    #[default]
    Panorama,
    Data,
    Position,
}

pub struct ConverterApp {
    updater: crate::update::Updater,
    project: Option<Project>,
    selection: Vec<bool>,
    active: Option<usize>,
    search: String,
    destination: String,
    include_hdr: bool,
    limit_points: bool,
    point_limit: u64,
    tab: DetailTab,
    pending: Option<Receiver<Result<Project, String>>>,
    export_pending: Option<Receiver<Result<String, String>>>,
    rgb_yaw: f64,
    status: String,
    logs: Vec<String>,
    show_log: bool,
    show_settings: bool,
}

impl ConverterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let mut updater = crate::update::Updater::default();
        updater.search_quietly(&cc.egui_ctx);
        Self {
            updater,
            project: None, selection: Vec::new(), active: None, search: String::new(),
            destination: String::new(), include_hdr: true, limit_points: true, point_limit: TEST_POINT_LIMIT, tab: DetailTab::default(),
            pending: None, export_pending: None, rgb_yaw: 0.0, status: "Projektordner öffnen, um Standpunkte zu prüfen.".into(),
            logs: vec!["Entwicklungsstand: Projektinventar und Oberfläche. E57-Konvertierung noch nicht verfügbar.".into()],
            show_log: false, show_settings: false,
        }
    }

    fn load(&mut self, path: PathBuf) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.status = "Projektinventar wird eingelesen …".into();
        self.logs
            .push(format!("Projekt öffnen: {}", path.display()));
        std::thread::spawn(move || {
            let _ = tx.send(inspect_project(&path));
        });
    }

    fn poll(&mut self) {
        if let Some(receiver) = &self.export_pending {
            let result = match receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Export wurde unerwartet beendet.".into()))
                }
            };
            if let Some(result) = result {
                self.export_pending = None;
                self.status =
                    result.unwrap_or_else(|error| format!("Export fehlgeschlagen: {error}"));
                self.logs.push(self.status.clone());
            }
        }
        let Some(receiver) = &self.pending else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("Importprozess wurde unerwartet beendet.".into())
            }
        };
        self.pending = None;
        match result {
            Ok(project) => {
                self.destination = project
                    .root
                    .join(EXPORT_DIRECTORY_NAME)
                    .display()
                    .to_string();
                self.selection = vec![true; project.scans.len()];
                self.active = (!project.scans.is_empty()).then_some(0);
                self.status = format!(
                    "{} Standpunkte eingelesen. Decoderprüfung steht noch aus.",
                    project.scans.len()
                );
                self.logs.extend(project.warnings.iter().cloned());
                self.logs.push(self.status.clone());
                self.search.clear();
                self.project = Some(project);
            }
            Err(error) => {
                self.status = error.clone();
                self.logs.push(error);
            }
        }
    }

    fn preflight(&mut self) {
        let count = self.selection.iter().filter(|v| **v).count();
        self.logs
            .push(format!("Auswahl prüfen: {count} Standpunkte."));
        if count == 0 {
            self.logs.push("Kein Standpunkt ausgewählt.".into());
        }
        if self.destination.is_empty() {
            self.logs.push("Zielordner fehlt.".into());
        } else {
            let destination = PathBuf::from(&self.destination);
            if destination.exists() && !destination.is_dir() {
                self.logs.push("Zielpfad ist kein Ordner.".into());
            } else if !destination.exists() {
                self.logs
                    .push("Zielordner wird beim Export angelegt.".into());
            }
        }
        if let Some(project) = &self.project {
            self.logs.extend(project.warnings.iter().cloned());
            for (scan, selected) in project.scans.iter().zip(&self.selection) {
                if !selected {
                    continue;
                }
                for warning in &scan.warnings {
                    self.logs.push(format!("{}: {warning}", scan.name));
                }
            }
        }
        self.logs.push("E57/RGB: unkalibrierter Testexport, scannerlokal mit XML-Tilt. RGB benötigt ein passend ausgerichtetes 2:1-Panorama. HDR-Option exportiert vorhandene EXR und den Belichtungsplan, keine neue Fusion.".into());
        self.show_log = true;
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(RichText::new("RTC360 → E57").color(BLUE));
            ui.label(
                RichText::new("LOKAL · WINDOWS · RECAP")
                    .small()
                    .color(MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("Hilfe", |ui| {
                    self.updater.menu_entry(ui);
                    ui.separator();
                    ui.label(format!(
                        "{} {}",
                        crate::version::PROGRAMM,
                        crate::version::FULL
                    ));
                });
                if ui.button("Einstellungen").clicked() {
                    self.show_settings = true;
                }
            });
        });
        ui.add_space(SPACE);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.pending.is_none() && self.export_pending.is_none(),
                    egui::Button::new("Projekt öffnen …"),
                )
                .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .set_title("RTC360-USB-Projektordner auswählen")
                    .pick_folder()
            {
                self.load(path);
            }
            if let Some(project) = &self.project {
                ui.label(project.root.display().to_string());
            } else {
                ui.label("Vollständigen Ordner mit project.rtc360 auswählen");
            }
        });
        ui.add_space(SPACE);
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(SPACE);
        ui.heading("Standpunkte");
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Scan oder Job suchen …"));
        ui.horizontal(|ui| {
            if ui.button("Alle auswählen").clicked() {
                self.selection.fill(true);
            }
            if ui.button("Keine").clicked() {
                self.selection.fill(false);
            }
        });
        ui.separator();
        let Some(project) = &self.project else {
            ui.label("Noch kein Projekt geöffnet.");
            return;
        };
        let filter = self.search.to_lowercase();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, scan) in project.scans.iter().enumerate() {
                if !format!("{} {}", scan.name, scan.job)
                    .to_lowercase()
                    .contains(&filter)
                {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.selection[index], "");
                    if ui
                        .selectable_label(self.active == Some(index), &scan.name)
                        .clicked()
                    {
                        self.active = Some(index);
                    }
                });
                ui.label(RichText::new(&scan.job).small().color(MUTED));
                let label = if scan.warnings.is_empty() {
                    "Inventar gelesen · Decoder ungeprüft".into()
                } else {
                    format!("{} Hinweise · prüfen", scan.warnings.len())
                };
                ui.label(RichText::new(label).small().color(WARNING));
                ui.separator();
            }
        });
    }

    fn detail(&mut self, ui: &mut egui::Ui) {
        ui.add_space(SPACE);
        let scan = self
            .project
            .as_ref()
            .and_then(|p| self.active.and_then(|i| p.scans.get(i)));
        let Some(scan) = scan else {
            ui.heading("Vom Scanner zum offenen Format");
            ui.label("Öffne einen RTC360-Projektordner und wähle die gewünschten Standpunkte aus.");
            ui.add_space(SPACE);
            ui.group(|ui| {
                ui.strong("Erster Entwicklungsstand");
                ui.label("Projektinventar, Dateiprüfung und Positionsanzeige sind verfügbar.");
                ui.label("Unten stehen Bildexport, E57-Testexport und Scandatenexport mit RGB zur Verfügung.");
            });
            return;
        };
        ui.heading(&scan.name);
        ui.label(RichText::new(&scan.job).color(MUTED));
        ui.add_space(SPACE);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, DetailTab::Panorama, "Panorama");
            ui.selectable_value(&mut self.tab, DetailTab::Data, "Scandaten");
            ui.selectable_value(&mut self.tab, DetailTab::Position, "Position");
        });
        ui.separator();
        egui::ScrollArea::vertical().id_salt("detail").show(ui, |ui| {
            match self.tab {
                DetailTab::Panorama => {
                    ui.add_space(SPACE);
                    ui.group(|ui| {
                        ui.set_min_height(150.0);
                        ui.heading("Panoramadecodierung ausstehend");
                        ui.label("Eine Bildvorschau wird erst nach erfolgreicher Decodierung angezeigt.");
                        ui.label(format!("{} Kameradateien · {} Vorschaudateien referenziert und vorhanden", scan.image_files, scan.preview_files));
                        ui.label("Dateivorkommen bestätigt weder RGB-Zuordnung noch ein vollständiges Panorama.");
                    });
                }
                DetailTab::Data => {
                    egui::Grid::new("metadata").striped(true).show(ui, |ui| {
                        for (key, value) in [
                            ("Standpunkt-ID", scan.id.clone()), ("Aufnahme", scan.created.clone()),
                            ("Scanner", scan.device.clone()), ("Scan-Slices", scan.scan_files.to_string()),
                            ("Kameradateien", scan.image_files.to_string()), ("Referenzierte Bytes", scan.bytes.to_string()),
                        ] { ui.label(key); ui.label(value); ui.end_row(); }
                    });
                    ui.label(scan.path.display().to_string());
                }
                DetailTab::Position => {
                    if let Some(pose) = scan.pose {
                        ui.strong("Projektposition gefunden – geometrisch noch nicht verifiziert");
                        for row in pose { ui.monospace(format!("{:>12.6} {:>12.6} {:>12.6} {:>12.6}", row[0],row[1],row[2],row[3])); }
                        ui.label("Quelle: SetupPositions. Vorhandene Aufstellung, keine neue Registrierung.");
                    } else { ui.label("Keine gültige Projektposition für diesen Standpunkt gefunden."); }
                }
            }
            ui.add_space(SPACE);
            for warning in &scan.warnings { ui.colored_label(WARNING, warning); }
        });
    }

    fn selected_paths(&self) -> Vec<PathBuf> {
        self.project
            .as_ref()
            .map(|project| {
                project
                    .scans
                    .iter()
                    .zip(&self.selection)
                    .filter(|(_, selected)| **selected)
                    .map(|(scan, _)| scan.path.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn start_export(
        &mut self,
        kind: &str,
        work: impl FnOnce(PathBuf) -> Result<String, String> + Send + 'static,
    ) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let parent = PathBuf::from(self.destination.trim());
        let destination = parent.join(format!("RTC360-{kind}-{stamp}"));
        let (tx, rx) = mpsc::channel();
        self.export_pending = Some(rx);
        self.status = format!("{kind} läuft: {}", destination.display());
        self.logs.push(self.status.clone());
        std::thread::spawn(move || {
            let result = (|| {
                std::fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
                work(destination)
            })();
            let _ = tx.send(result);
        });
    }

    fn export(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("exports").max_height(EXPORT_PANEL_HEIGHT).show(ui, |ui| {
            ui.heading("Exportfunktionen testen");
            let count = self.selection.iter().filter(|selected| **selected).count();
            let idle = self.pending.is_none() && self.export_pending.is_none();
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Zielordner");
                    ui.text_edit_singleline(&mut self.destination);
                    if ui.button("Auswählen …").clicked()
                        && let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.destination = path.display().to_string();
                    }
                });
                ui.small("Jeder Export erstellt einen neuen Unterordner. Vorhandene Dateien bleiben erhalten.");
                let ready = self.project.is_some() && count > 0 && !self.destination.trim().is_empty();
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{count} Standpunkte ausgewählt"));
                    ui.checkbox(&mut self.limit_points, "Testlimit je Standpunkt (E57/RGB)");
                    ui.add_enabled(self.limit_points, egui::DragValue::new(&mut self.point_limit).range(1..=MAX_TEST_POINT_LIMIT));
                    if ui.add_enabled(ready, egui::Button::new("Auswahl prüfen")).clicked() { self.preflight(); }
                });
                let limit = self.limit_points.then_some(self.point_limit);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(ready, egui::Button::new("E57 exportieren …")).clicked() {
                        let paths = self.selected_paths();
                        self.start_export("E57-Testexport", move |destination| {
                            std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
                            let mut total = 0;
                            for (index, setup) in paths.iter().enumerate() {
                                let path = destination.join(format!("standpunkt-{:03}-unkalibriert.e57", index + 1));
                                let report = rtc360_core::scan_export::export_e57(setup, &path, limit)?;
                                rtc360_core::scan_export::save_report(&report, &path.with_extension("json"))?;
                                total += report.points;
                            }
                            Ok(format!("{} E57-Dateien, {total} unkalibrierte Punkte: {}", paths.len(), destination.display()))
                        });
                    }
                    ui.label("XYZ + Intensität · scannerlokal · unkalibriert · ohne RGB/Panorama");
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(ready, egui::Button::new("Bilder exportieren …")).clicked() {
                        let paths = self.selected_paths();
                        let hdr = self.include_hdr;
                        self.start_export("Bilder", move |destination| {
                            let count = rtc360_core::imaging::export_images_with_hdr(&paths, &destination, hdr)?;
                            Ok(format!("{count} Bildoriginale exportiert (HDR-Zusatzexport: {}): {}", if hdr { "ja" } else { "nein" }, destination.display()))
                        });
                    }
                    ui.checkbox(&mut self.include_hdr, "HDR: vorhandene EXR + Belichtungsplan");
                });
                ui.small("Alle Originalbilder und JPEG-LS/TIFF werden exportiert. HDR-Fusion aus IMG ist noch nicht verfügbar.");
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(ready && count == 1, egui::Button::new("Scandaten mit RGB exportieren …"))
                        .on_disabled_hover_text("Genau einen Standpunkt auswählen; anschließend dessen 2:1-Panorama wählen.")
                        .clicked()
                        && let Some(panorama) = rfd::FileDialog::new().set_title("Passendes equirektangulares 2:1-Panorama des Standpunkts")
                            .add_filter("Panorama", &["png", "jpg", "jpeg", "exr"]).pick_file() {
                        let setup = self.selected_paths().remove(0);
                        let yaw = self.rgb_yaw;
                        self.start_export("RGB-Testexport", move |destination| {
                            std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
                            let path = destination.join("scandaten-rgb-unkalibriert.csv");
                            let report = rtc360_core::scan_export::export_rgb_csv(&setup, &panorama, &path, yaw, limit)?;
                            rtc360_core::scan_export::save_report(&report, &path.with_extension("json"))?;
                            Ok(format!("{} Scandatenpunkte als RGB-CSV ({} ohne Farbe), unkalibriert: {}", report.points, report.uncolored_points, destination.display()))
                        });
                    }
                    ui.label("Panorama-Yaw (Grad)");
                    ui.add(egui::DragValue::new(&mut self.rgb_yaw));
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(idle, egui::Button::new("Panorama als TIF exportieren …"))
                        .clicked()
                        && let Some(source) = rfd::FileDialog::new().set_title("Vorhandenes equirektangulares 2:1-Panorama")
                            .add_filter("Panorama", &["png", "jpg", "jpeg", "tif", "tiff", "exr"]).pick_file() {
                        self.start_export("Panorama-TIF", move |destination| {
                            std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
                            let path = destination.join("panorama-2zu1.tif");
                            let (width, height) = rtc360_core::imaging::export_panorama_tiff(&source, &path)?;
                            Ok(format!("Panorama {width}×{height} als 16-Bit-TIF: {}", path.display()))
                        });
                    }
                    if ui.add_enabled(ready && count == 1, egui::Button::new("E57 mit RGB aus Panorama-TIF …"))
                        .on_disabled_hover_text("Genau einen Standpunkt auswählen; anschließend dessen 2:1-Panorama (TIF) wählen.")
                        .clicked()
                        && let Some(panorama) = rfd::FileDialog::new().set_title("Passendes equirektangulares 2:1-Panorama (TIF) des Standpunkts")
                            .add_filter("Panorama", &["tif", "tiff", "png", "jpg", "jpeg", "exr"]).pick_file() {
                        let setup = self.selected_paths().remove(0);
                        let yaw = self.rgb_yaw;
                        self.start_export("E57-RGB-Testexport", move |destination| {
                            std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
                            let path = destination.join("scandaten-rgb-unkalibriert.e57");
                            let report = rtc360_core::scan_export::export_e57_colored(&setup, &panorama, &path, yaw, limit)?;
                            rtc360_core::scan_export::save_report(&report, &path.with_extension("json"))?;
                            Ok(format!("{} Punkte als farbige E57 ({} ohne Panoramafarbe, grau), unkalibriert: {}", report.points, report.uncolored_points, destination.display()))
                        });
                    }
                });
                ui.small("TIF: konvertiert ein vorhandenes 2:1-Panorama (kein Stitching aus IMG). Farbige E57: ein Standpunkt + Panorama; Yaw wie oben. Vorläufig, unkalibriert.");
                ui.small("RGB-CSV: ein Standpunkt + eigenes 2:1-Panorama; XYZ, Intensität, Rasterposition und RGB. Keine kalibrierte Farbzuordnung.");
            });
        });
    }
}

impl eframe::App for ConverterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        if self.pending.is_some() || self.export_pending.is_some() {
            ui.ctx().request_repaint_after(POLL_INTERVAL);
        }
        egui::Panel::top("header").show(ui, |ui| self.header(ui));
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.pending.is_some() || self.export_pending.is_some() {
                    ui.spinner();
                }
                ui.label(&self.status);
                if ui.button("Protokoll").clicked() {
                    self.show_log = true;
                }
            });
        });
        egui::Panel::bottom("export")
            .exact_size(EXPORT_PANEL_HEIGHT)
            .show(ui, |ui| self.export(ui));
        egui::Panel::left("scans")
            .default_size(SIDEBAR_WIDTH)
            .resizable(true)
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default().show(ui, |ui| self.detail(ui));
        self.updater.show(&ui.ctx().clone());
        egui::Window::new("Prüfprotokoll")
            .open(&mut self.show_log)
            .default_width(680.0)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.logs {
                            ui.label(line);
                        }
                    });
            });
        egui::Window::new("Einstellungen")
            .open(&mut self.show_settings)
            .show(ui.ctx(), |ui| {
                ui.label("Zielprofil: Autodesk ReCap · aktuelle Version");
                ui.label("Verarbeitung: lokal, Originaldateien bleiben unverändert.");
                ui.label("Speicher- und Parallelitätsoptionen folgen mit dem Konverter.");
                ui.label(format!("Programmversion: {}", env!("CARGO_PKG_VERSION")));
            });
    }
}
