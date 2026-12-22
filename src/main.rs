#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui;

const TITLE: &str = "Rusty Calculator";

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([260.0, 252.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|_| Ok(Box::new(Desktop))))
}

struct Desktop;

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("0.");
        });
    }
}
