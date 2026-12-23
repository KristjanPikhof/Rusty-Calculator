#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod help;
mod input;
mod luna;
mod scientific_panel;
mod statistics;

use eframe::egui::*;
use luna::{BLUE, INK, RED, rect};
use rusty_calculator::Calculator;
use std::sync::{Arc, LazyLock};

static ICON: LazyLock<Arc<IconData>> = LazyLock::new(|| {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/rusty-calculator.png"))
        .expect("invalid embedded application icon")
        .into()
});

fn app_viewport() -> ViewportBuilder {
    ViewportBuilder::default()
        .with_app_id(env!("CARGO_PKG_NAME"))
        .with_icon(Arc::clone(&ICON))
}

const TITLE: &str = "Rusty Calculator";
const STANDARD: Vec2 = vec2(260., 260.);
const SCIENTIFIC: Vec2 = vec2(482., 313.);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: app_viewport()
            .with_inner_size(STANDARD)
            .with_decorations(false)
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(Visuals::light());
            Ok(Box::<Desktop>::default())
        }),
    )
}

#[derive(Default)]
struct Desktop {
    calc: Calculator,
    selection: usize,
    dialog: Option<help::Dialog>,
    logo: Option<TextureHandle>,
}

impl Desktop {
    fn size(&self) -> Vec2 {
        if self.calc.scientific {
            SCIENTIFIC
        } else {
            STANDARD
        }
    }

    fn key(&mut self, ui: &mut Ui, r: Rect, key: &'static str, color: Color32) {
        let caption = if key == "Clear" { "C" } else { key };
        if luna::button(ui, r, caption, color, self.calc.enabled(key)) {
            self.calc.press(key);
            ui.ctx().request_repaint();
        }
    }

    fn standard(&mut self, ui: &mut Ui) {
        const GRID: [[&str; 6]; 4] = [
            ["MC", "7", "8", "9", "/", "sqrt"],
            ["MR", "4", "5", "6", "*", "%"],
            ["MS", "1", "2", "3", "-", "1/x"],
            ["M+", "0", "+/-", ".", "+", "="],
        ];
        for (row, y) in GRID.into_iter().zip([123., 156., 188., 221.]) {
            for (key, x) in row.into_iter().zip([12., 58., 97., 136., 175., 214.]) {
                let color = if key.starts_with('M') || matches!(key, "/" | "*" | "-" | "+" | "=") {
                    RED
                } else {
                    BLUE
                };
                self.key(ui, rect(x, y, 34., 27.), key, color);
            }
        }
    }

    fn menu(&mut self, ui: &mut Ui) {
        for (name, x) in [("Edit", 5.), ("View", 35.), ("Help", 69.)] {
            let r = rect(x, 29., 30., 18.);
            let response = ui.interact(r, Id::new(name), Sense::click());
            if response.hovered() {
                ui.painter().rect_filled(r, 0, luna::rgb(192, 218, 250));
            }
            luna::label(ui.painter(), r, name, INK);
            Popup::menu(&response).show(|ui| match name {
                "Edit" => {
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(self.calc.display());
                        ui.close();
                    }
                    if ui.button("Paste").clicked() {
                        ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
                        ui.close();
                    }
                }
                "View" => {
                    for (label, scientific) in [("Standard", false), ("Scientific", true)] {
                        if ui
                            .radio(self.calc.scientific == scientific, label)
                            .clicked()
                        {
                            self.calc.switch(scientific);
                            ui.ctx()
                                .send_viewport_cmd(ViewportCommand::InnerSize(self.size()));
                            ui.close();
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut self.calc.grouping, "Digit grouping");
                }
                _ => {
                    if ui.button("Help Topics").clicked() {
                        self.dialog = Some(help::Dialog::Topics);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("About Rusty Calculator").clicked() {
                        self.dialog = Some(help::Dialog::About);
                        ui.close();
                    }
                }
            });
        }
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let dialog_was_open = self.dialog.is_some();
        if !dialog_was_open {
            if ctx.input(|i| i.key_pressed(Key::F1)) {
                self.dialog = Some(help::Dialog::Topics);
            } else {
                self.input(ctx);
            }
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let size = self.size();
            let logo = self.logo.get_or_insert_with(|| {
                let pixels = ColorImage::from_rgba_unmultiplied(
                    [ICON.width as usize, ICON.height as usize],
                    &ICON.rgba,
                );
                ctx.load_texture("logo", pixels, TextureOptions::LINEAR)
            });
            luna::window(ui, size, TITLE, logo.id());
            self.menu(ui);
            let (x, y) = if self.calc.scientific {
                (222., 110.)
            } else {
                (0., 87.)
            };
            for (key, offset, w) in [
                ("Backspace", 58., 61.),
                ("CE", 124., 60.),
                ("Clear", 189., 60.),
            ] {
                self.key(ui, rect(x + offset, y, w, 27.), key, RED);
            }
            if self.calc.scientific {
                self.scientific(ui);
            } else {
                self.standard(ui);
            }
            let memory = if self.calc.has_memory() { "M" } else { "" };
            luna::indicator(
                ui.painter(),
                rect(
                    if self.calc.scientific { 195. } else { 16. },
                    y + 2.,
                    25.,
                    24.,
                ),
                memory,
            );
            luna::display(ui.painter(), size.x, &self.calc.display());
        });
        // Render immediately, but don't let the menu's Enter press dismiss the new dialog.
        if self.dialog.is_some_and(|dialog| dialog.show(ctx)) && dialog_was_open {
            self.dialog = None;
            ctx.request_repaint();
        }
        self.statistics(ctx);
    }
}
