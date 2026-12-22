use super::*;

const GRID: [[&str; 11]; 5] = [
    [
        "Sta", "F-E", "(", ")", "MC", "7", "8", "9", "/", "Mod", "And",
    ],
    [
        "Ave", "dms", "Exp", "ln", "MR", "4", "5", "6", "*", "Or", "Xor",
    ],
    [
        "Sum", "sin", "x^y", "log", "MS", "1", "2", "3", "-", "Lsh", "Not",
    ],
    [
        "s", "cos", "x^2", "n!", "M+", "0", "+/-", ".", "+", "=", "Int",
    ],
    [
        "Dat", "tan", "x^3", "1/x", "pi", "A", "B", "C", "D", "E", "F",
    ],
];

impl Desktop {
    fn option(&mut self, ui: &mut Ui, x: f32, y: f32, key: &'static str, selected: bool) {
        let check = matches!(key, "Inv" | "Hyp");
        let r = rect(x, y, if key.len() > 5 { 73. } else { 52. }, 20.);
        let enabled = self.calc.enabled(key);
        let response = ui.interact(
            r,
            Id::new(key),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response.widget_info(|| {
            WidgetInfo::selected(
                if check {
                    WidgetType::Checkbox
                } else {
                    WidgetType::RadioButton
                },
                enabled,
                selected,
                key,
            )
        });
        let p = ui.painter();
        let mark = rect(x, y + 4., 12., 12.);
        let radius = if check { 1 } else { 6 };
        p.rect_filled(mark, radius, luna::WHITE);
        luna::outline(
            p,
            mark,
            radius,
            if response.hovered() || response.has_focus() {
                luna::rgb(217, 150, 22)
            } else {
                luna::rgb(43, 83, 133)
            },
        );
        if selected {
            let green = luna::rgb(32, 151, 40);
            if check {
                let a = mark.center();
                p.add(Shape::line(
                    vec![a + vec2(-4., -1.), a + vec2(-1., 2.), a + vec2(4., -3.)],
                    (2., green),
                ));
            } else {
                p.circle_filled(mark.center(), 3., green);
            }
        }
        p.text(
            pos2(x + 16., y + 10.),
            Align2::LEFT_CENTER,
            key,
            FontId::proportional(11.5),
            if enabled { INK } else { Color32::GRAY },
        );
        if enabled && response.clicked() {
            self.calc.press(key);
            ui.ctx().request_repaint();
        }
    }

    pub fn scientific(&mut self, ui: &mut Ui) {
        for r in [
            rect(11., 79., 211., 26.),
            rect(225., 79., 246., 26.),
            rect(11., 110., 126., 27.),
        ] {
            luna::outline(ui.painter(), r, 3, luna::rgb(205, 201, 187));
        }
        for (i, (key, base)) in [("Hex", 16), ("Dec", 10), ("Oct", 8), ("Bin", 2)]
            .into_iter()
            .enumerate()
        {
            self.option(ui, 18. + 51. * i as f32, 82., key, self.calc.base == base);
        }
        if self.calc.base == 10 {
            for (i, key) in ["Degrees", "Radians", "Grads"].into_iter().enumerate() {
                self.option(ui, 235. + 83. * i as f32, 82., key, self.calc.angle == key);
            }
        } else {
            for (i, (key, bits)) in [("Qword", 64), ("Dword", 32), ("Word", 16), ("Byte", 8)]
                .into_iter()
                .enumerate()
            {
                self.option(ui, 232. + 61. * i as f32, 82., key, self.calc.bits == bits);
            }
        }
        self.option(ui, 18., 113., "Inv", self.calc.inverse);
        self.option(ui, 76., 113., "Hyp", self.calc.hyperbolic);
        let depth = self.calc.depth();
        luna::indicator(
            ui.painter(),
            rect(147., 112., 25., 24.),
            &if depth > 0 {
                depth.to_string()
            } else {
                String::new()
            },
        );
        for (i, row) in GRID.into_iter().enumerate() {
            for (j, key) in row.into_iter().enumerate() {
                let x = [
                    12., 61., 100., 139., 188., 237., 276., 315., 354., 393., 432.,
                ][j];
                let color = match j {
                    1..=3 => luna::rgb(255, 0, 255),
                    0 | 5..=7 => BLUE,
                    _ if i == 4 => BLUE,
                    _ => RED,
                };
                self.key(
                    ui,
                    rect(x, 147. + (32.5 * i as f32).round(), 36., 27.),
                    key,
                    color,
                );
            }
        }
    }
}
