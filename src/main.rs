#![windows_subsystem = "windows"]
//! Mein Tool. `--screenshot bild.png` speichert ein Bild des Fensters und beendet das Programm, das braucht release.yml.
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct App {
    shot: Option<PathBuf>,
    frames: u32,
    started: Instant,
}

fn save(path: &Path, img: &egui::ColorImage) -> image::ImageResult<()> {
    let [w, h] = img.size;
    image::save_buffer(path, img.as_raw(), w as u32, h as u32, image::ExtendedColorType::Rgba8)
}

impl App {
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
        self.screenshot(&ui.ctx().clone());
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Mein Tool");
            ui.label("Hier entsteht das Programm.");
        });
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
    let viewport =
        egui::ViewportBuilder::default().with_inner_size([800.0, 520.0]).with_icon(icon).with_app_id("mein-tool");
    let app = App { shot: shot_path(&args), frames: 0, started: Instant::now() };
    eframe::run_native(
        "Mein Tool",
        eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(|_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_path() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(shot_path(&args(&["--screenshot", "a.png"])), Some("a.png".into()));
        assert_eq!(shot_path(&args(&["--screenshot"])), None);
        assert_eq!(shot_path(&args(&[])), None);
    }
}
