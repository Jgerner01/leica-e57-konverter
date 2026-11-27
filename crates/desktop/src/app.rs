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
const EXPORT_DIRECTORY_NAME: &str = "E57";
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
    project_pose: bool,
    tab: DetailTab,
    pending: Option<Receiver<Result<Project, String>>>,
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
            destination: String::new(), project_pose: false, tab: DetailTab::default(),
            pending: None, status: "Projektordner öffnen, um Standpunkte zu prüfen.".into(),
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
                if self.project_pose && scan.pose.is_none() {
                    self.logs.push(format!(
                        "{}: Projektposition fehlt oder ist ungültig.",
                        scan.name
                    ));
                }
            }
        }
        self.logs.push("Export gesperrt: Geometrie-, RGB- und Panoramadecoder sind noch nicht implementiert und validiert.".into());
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
                    ui.label(format!("{} {}", crate::version::PROGRAMM, crate::version::FULL));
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
                    self.pending.is_none(),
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
                ui.label("RGB, Panoramen und E57-Export werden als nächste Verarbeitungsschritte ergänzt.");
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

    fn export(&mut self, ui: &mut egui::Ui) {
        ui.add_space(SPACE);
        ui.heading("Export");
        ui.horizontal(|ui| {
            ui.label("Zielordner");
            ui.text_edit_singleline(&mut self.destination);
            if ui.button("Auswählen …").clicked()
                && let Some(path) = rfd::FileDialog::new().pick_folder()
            {
                self.destination = path.display().to_string();
            }
        });
        ui.label("Ausgabe: eine E57 je Standpunkt");
        ui.horizontal(|ui| {
            ui.label("Positionen");
            ui.radio_value(&mut self.project_pose, false, "Scannerlokal");
            ui.radio_value(
                &mut self.project_pose,
                true,
                "VIS-/Projektpositionen übernehmen",
            );
        });
        if self.project_pose {
            ui.small("Vorhandene Aufstellung übernehmen – keine neue Registrierung. Umsetzung und Prüfung stehen aus.");
        }
        ui.label("Pflichtumfang: XYZ · Intensität · RGB-Punktfarben · Panorama");
        ui.horizontal(|ui| {
            ui.label(format!(
                "{} Standpunkte ausgewählt",
                self.selection.iter().filter(|s| **s).count()
            ));
            if ui
                .add_enabled(
                    self.project.is_some() && self.pending.is_none(),
                    egui::Button::new("Auswahl prüfen"),
                )
                .clicked()
            {
                self.preflight();
            }
            ui.add_enabled(false, egui::Button::new("E57 exportieren"))
                .on_disabled_hover_text(
                    "Export erst nach Implementierung und Validierung der Decoder verfügbar.",
                );
        });
        ui.add_space(SPACE);
    }
}

impl eframe::App for ConverterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll();
        if self.pending.is_some() {
            ui.ctx().request_repaint_after(POLL_INTERVAL);
        }
        egui::Panel::top("header").show(ui, |ui| self.header(ui));
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.pending.is_some() {
                    ui.spinner();
                }
                ui.label(&self.status);
                if ui.button("Protokoll").clicked() {
                    self.show_log = true;
                }
            });
        });
        egui::Panel::bottom("export").show(ui, |ui| self.export(ui));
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
