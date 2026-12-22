use super::*;

#[derive(Clone, Copy)]
pub enum Dialog {
    Topics,
    About,
}

impl Dialog {
    pub fn show(self, ctx: &Context) -> bool {
        let title = match self {
            Self::Topics => "Calculator Help",
            Self::About => "About Rusty Calculator",
        };
        let frame = Frame::new()
            .fill(luna::FACE)
            .stroke((3., luna::rgb(0, 81, 226)))
            .corner_radius(3);
        let dialog = Modal::new(Id::new("help-dialog")).frame(frame)
            .backdrop_color(Color32::from_black_alpha(30)).show(ctx, |ui| {
                ui.set_width(226.);
                let (bar,_) = ui.allocate_exact_size(vec2(226.,24.),Sense::hover());
                ui.painter().rect_filled(bar,0,luna::rgb(0,81,226));
                ui.painter().text(bar.left_center()+vec2(6.,0.),Align2::LEFT_CENTER,title,FontId::proportional(13.),luna::WHITE);
                Frame::new().inner_margin(10).show(ui, |ui| {
                    ui.visuals_mut().override_text_color = Some(INK);
                    match self {
                        Self::About => {
                            ui.strong(concat!("Rusty Calculator ", env!("CARGO_PKG_VERSION")));
                            ui.add_space(5.);
                            ui.label("An open-source rebuild of the Windows XP Calculator, written in Rust for fun.");
                            ui.add_space(5.);
                            ui.label("MIT License • Rusty Calculator contributors");
                            ui.label("Not affiliated with Microsoft.");
                        }
                        Self::Topics => {
                            ui.label("Use View to switch between Standard and Scientific.");
                            ui.label("Press the decimal key to enter a fraction, such as 0.5.");
                            ui.label("Enter = result     F9 = change sign\nEsc = clear         Delete = clear entry");
                            ui.label("In Scientific, press Sta to open the statistics box and Dat to add a value.");
                        }
                    }
                    ui.add_space(6.);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r,_) = ui.allocate_exact_size(vec2(67.,24.), Sense::hover());
                        if luna::button(ui,r,"OK",INK,true) { ui.close(); }
                    });
                });
            });
        dialog.should_close() || ctx.input(|i| i.key_pressed(Key::Enter))
    }
}
