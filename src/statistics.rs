use super::*;
use rusty_calculator::display::format_number;

impl Desktop {
    pub fn statistics(&mut self, ctx: &Context) {
        let Some(samples) = &mut self.calc.stats else {
            self.selection = 0;
            return;
        };
        let mut close = false;
        let mut load = None;
        let window = ViewportBuilder::default()
            .with_title("Statistics Box")
            .with_inner_size([278., 192.])
            .with_resizable(false);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("statistics"), window, |ctx, _| {
            close = ctx.input(|i| i.viewport().close_requested());
            CentralPanel::default()
                .frame(Frame::new().fill(luna::FACE).inner_margin(8))
                .show(ctx, |ui| {
                    self.selection = self.selection.min(samples.len().saturating_sub(1));
                    ui.label(format!("n = {}", samples.len()));
                    Frame::new()
                        .fill(luna::WHITE)
                        .stroke((1., luna::rgb(127, 157, 185)))
                        .show(ui, |ui| {
                            ui.set_min_size(vec2(258., 116.));
                            ScrollArea::vertical()
                                .max_height(116.)
                                .stick_to_bottom(true)
                                .show_rows(ui, 16., samples.len(), |ui, range| {
                                    for i in range {
                                        let label = format_number(&samples[i], false);
                                        if ui.selectable_label(i == self.selection, label).clicked()
                                        {
                                            self.selection = i;
                                        }
                                    }
                                });
                        });
                    ui.add_space(5.);
                    for (i, key) in ["RET", "LOAD", "CD", "CAD"].into_iter().enumerate() {
                        if luna::button(
                            ui,
                            rect(8. + 67. * i as f32, 155., 60., 26.),
                            key,
                            INK,
                            i == 0 || !samples.is_empty(),
                        ) {
                            match key {
                                "RET" => ctx
                                    .send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus),
                                "LOAD" => load = Some(self.selection),
                                "CD" => {
                                    samples.remove(self.selection);
                                }
                                _ => samples.clear(),
                            }
                            ctx.request_repaint_of(ViewportId::ROOT);
                        }
                    }
                });
        });
        if close {
            self.calc.stats = None;
            ctx.request_repaint();
        } else if let Some(i) = load {
            self.calc.load_sample(i);
        }
    }
}
