#![windows_subsystem = "windows"]
//! Mein Tool. `--screenshot bild.png` speichert ein Bild des Fensters und beendet das Programm, das braucht release.yml.
//! Aussehen, Einstellungen und Updates kommen aus https://github.com/DcBexter/rust-bausteine.
use eframe::egui;
use rust_bausteine::update::{Event, Program, TEXTS, Updater};
use rust_bausteine::{look, settings, update};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const ABOUT: &str = "Short description";

/// Die Dateinamen nie ändern: Veröffentlichte Versionen suchen genau danach.
const PROGRAM: Program = Program {
    name: "Mein Tool",
    about: ABOUT,
    repo: env!("CARGO_PKG_REPOSITORY"),
    version: env!("CARGO_PKG_VERSION"),
    licence: include_str!("../LICENSE"),
    exe: "Mein-Tool.exe",
    tar_gz: "Mein-Tool-Linux-x86_64.tar.gz",
    deb: "Mein-Tool-Linux-amd64.deb",
    rpm: "Mein-Tool-Linux-x86_64.rpm",
    licences: "LIZENZEN.txt",
    in_archive: "bin/mein-tool",
    packaged: "/usr/bin/mein-tool",
    companions: &[],
    start_args: &[],
    terminal: false,
    special: || None,
    translate: german,
};

/// Die deutsche Fassung der Texte aus dem Update-Fenster.
fn german(english: &'static str) -> &'static str {
    if english == ABOUT {
        return "Kurze Beschreibung";
    }
    TEXTS.iter().find(|text| text.0 == english).map_or(english, |text| text.1)
}

/// Was das Programm behält. Eigene Felder kommen dazu, ältere Dateien lassen sich trotzdem laden.
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Conf {
    #[serde(flatten)]
    update: update::Settings,
}

struct App {
    file: PathBuf,
    conf: Conf,
    updater: Updater,
    logo: egui::TextureHandle,
    /// eine Meldung, bis sie jemand schließt
    note: Option<String>,
    shot: Option<PathBuf>,
    frames: u32,
    started: Instant,
}

/// Die Meldung, wenn die Einstellungen nicht zu laden sind.
fn problem_text(problem: &settings::Problem) -> String {
    match problem {
        settings::Problem::Damaged { kept } => format!(
            "Die Einstellungen waren beschädigt. Sie liegen jetzt in {}, das Programm beginnt mit neuen.",
            kept.display()
        ),
        settings::Problem::Unreadable(error) => {
            format!("Die Einstellungen ließen sich nicht lesen. Die Datei bleibt unverändert.\n{error}")
        }
    }
}

fn save(path: &Path, img: &egui::ColorImage) -> image::ImageResult<()> {
    let [w, h] = img.resolution();
    image::save_buffer(path, img.as_raw(), w as u32, h as u32, image::ExtendedColorType::Rgba8)
}

impl App {
    fn new(ctx: &egui::Context, shot: Option<PathBuf>, icon: &egui::IconData) -> Self {
        look::set_up(ctx, look::Density::Normal);
        let logo = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
        let mut app = App {
            file: settings::folder("Mein Tool", "mein-tool").unwrap_or_default().join("settings.json"),
            conf: Conf::default(),
            updater: Updater::new(PROGRAM),
            logo: ctx.load_texture("logo", logo, egui::TextureOptions::LINEAR),
            note: None,
            shot,
            frames: 0,
            started: Instant::now(),
        };
        // das Bild für release.yml sieht immer gleich aus
        if app.shot.is_none() {
            match settings::load(&app.file) {
                Ok(found) => app.conf = found.unwrap_or_default(),
                Err(problem) => app.note = Some(problem_text(&problem)),
            }
            app.updater.start(ctx, &app.conf.update);
        }
        app
    }

    fn store(&mut self) {
        if let Err(e) = settings::save(&self.file, &self.conf) {
            self.note = Some(format!("Die Einstellungen ließen sich nicht speichern.\n{e}"));
        }
    }

    fn windows(&mut self, ctx: &egui::Context) {
        if let Some(note) = &self.note {
            let answer = look::dialog(ctx, "Einstellungen", 420.0, |ui| {
                ui.label(note);
                look::buttons(ui, |ui| look::main_button(ui, "OK").clicked())
            });
            if answer.inner || answer.should_close() {
                self.note = None;
            }
        }
        match self.updater.show(ctx, self.logo.id(), &mut self.conf.update) {
            Some(Event::Save) => self.store(),
            Some(Event::Install(version)) => {
                self.store();
                self.updater.install(ctx, version);
            }
            None => {}
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = &self.shot else { return };
        self.frames += 1;
        // die ersten Bilder sind noch nicht fertig aufgebaut
        if self.frames == 30 {
            let path = path.clone();
            ctx.request_screenshot(move |img: std::sync::Arc<egui::ColorImage>| {
                std::process::exit(if save(&path, &img).is_ok() { 0 } else { 1 });
            });
        }
        if self.started.elapsed() > Duration::from_secs(40) {
            eprintln!("Kein Bild nach 40 Sekunden");
            std::process::exit(2);
        }
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.screenshot(&ctx);
        egui::Panel::top("menu").show(ui, |ui| {
            look::menu_bar(ui, |ui| {
                ui.menu_button("Hilfe", |ui| {
                    if ui.button("Über Mein Tool").clicked() {
                        self.updater.open_about();
                    }
                });
                self.updater.button(ui, &self.conf.update);
            })
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Mein Tool");
            ui.label("Hier entsteht das Programm.");
        });
        self.windows(&ctx);
    }
}

/// Der Pfad hinter `--screenshot`.
fn shot_path(args: &[String]) -> Option<PathBuf> {
    let at = args.iter().position(|a| a == "--screenshot")?;
    args.get(at + 1).map(PathBuf::from)
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../packaging/icon.png")).expect("icon.png");
    // Wayland ordnet das Fenster über diese Kennung der Datei mein-tool.desktop zu
    let viewport = egui::ViewportBuilder::default()
        // so hoch, dass die Knöpfe im Über-Fenster auch unter einer längeren Beschreibung zu sehen sind
        .with_inner_size([800.0, 560.0])
        .with_min_inner_size([480.0, 360.0])
        .with_icon(icon.clone())
        .with_app_id("mein-tool");
    let shot = shot_path(&args);
    eframe::run_native(
        "Mein Tool",
        eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, shot, &icon)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_is_named() {
        let text = problem_text(&settings::Problem::Damaged { kept: "settings.damaged.json".into() });
        assert!(text.starts_with("Die Einstellungen waren beschädigt"), "{text}");
        assert!(text.contains("settings.damaged.json"), "{text}");
    }

    #[test]
    fn screenshot_path() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(shot_path(&args(&["--screenshot", "a.png"])), Some("a.png".into()));
        assert_eq!(shot_path(&args(&["--screenshot"])), None);
        assert_eq!(shot_path(&args(&[])), None);
    }

    /// Abstände und Farben kommen aus rust-bausteine.
    #[test]
    fn looks_like_the_others() {
        look::check::sources(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    }
}
