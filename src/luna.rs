//! Lightweight, resolution-independent drawing for the XP Luna desktop controls.
use eframe::egui::{Color32 as Color, *};

pub const FACE: Color = rgb(236, 233, 216);
pub const RED: Color = rgb(255, 0, 0);
pub const BLUE: Color = rgb(0, 0, 255);
pub const INK: Color = Color::BLACK;
pub const WHITE: Color = Color::WHITE;
pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r, g, b)
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

pub fn outline(p: &Painter, r: Rect, radius: u8, color: Color) {
    p.rect_stroke(r, radius, (1., color), StrokeKind::Inside);
}

fn gradient(p: &Painter, r: Rect, top: Color, bottom: Color) {
    let mut mesh = Mesh::default();
    for (pos, color) in [
        (r.left_top(), top),
        (r.right_top(), top),
        (r.right_bottom(), bottom),
        (r.left_bottom(), bottom),
    ] {
        mesh.colored_vertex(pos, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

pub fn label(p: &Painter, r: Rect, text: &str, color: Color) {
    let mut font = FontId::proportional(11.5);
    let width = p.layout_no_wrap(text.into(), font.clone(), color).size().x;
    if width > r.width() - 3. {
        font.size *= (r.width() - 3.) / width;
    }
    p.text(r.center(), Align2::CENTER_CENTER, text, font, color);
}

pub fn button(ui: &mut Ui, r: Rect, text: &str, color: Color, enabled: bool) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(
        r,
        ui.id().with((text, r.left() as i32, r.top() as i32)),
        sense,
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    let p = ui.painter();
    let pressed = response.is_pointer_button_down_on();
    let (top, bottom) = if pressed {
        (rgb(192, 190, 183), WHITE)
    } else {
        (WHITE, rgb(232, 232, 233))
    };
    let border = if enabled {
        rgb(0, 60, 116)
    } else {
        rgb(195, 194, 183)
    };
    p.rect_filled(r, 3, if enabled { bottom } else { rgb(245, 244, 234) });
    if enabled {
        gradient(p, r.shrink(1.), top, bottom);
        outline(
            p,
            r.shrink(1.),
            2,
            if pressed { rgb(168, 167, 163) } else { WHITE },
        );
        if response.hovered() && !pressed {
            p.rect_stroke(r.shrink(1.), 2, (2., rgb(255, 193, 78)), StrokeKind::Inside);
        } else if response.has_focus() {
            outline(p, r.shrink(2.), 1, rgb(52, 137, 231));
        }
    }
    outline(p, r, 3, border);
    let offset = if pressed { Vec2::splat(1.) } else { Vec2::ZERO };
    label(
        p,
        r.translate(offset),
        text,
        if enabled { color } else { rgb(155, 154, 144) },
    );
    enabled && response.clicked()
}

pub fn indicator(p: &Painter, r: Rect, text: &str) {
    outline(p, r, 0, WHITE);
    p.line_segment([r.left_bottom(), r.left_top()], (1., rgb(110, 108, 96)));
    p.line_segment([r.left_top(), r.right_top()], (1., rgb(110, 108, 96)));
    outline(p, r.shrink(1.), 0, rgb(213, 210, 194));
    label(p, r, text, INK);
}

pub fn display(p: &Painter, width: f32, text: &str) {
    let r = rect(11., 51., width - 21., 23.);
    p.rect_filled(r, 0, WHITE);
    outline(p, r, 0, rgb(127, 157, 185));
    let mut size = 12.5;
    let w = p
        .layout_no_wrap(text.into(), FontId::monospace(size), INK)
        .size()
        .x;
    if w > r.width() - 12. {
        size *= (r.width() - 12.) / w;
    }
    p.text(
        r.right_center() - vec2(7., 1.),
        Align2::RIGHT_CENTER,
        text,
        FontId::monospace(size),
        INK,
    );
}

pub fn window(ui: &mut Ui, size: Vec2, title: &str) {
    let w = size.x;
    let p = ui.painter();
    let frame = Rect::from_min_size(Pos2::ZERO, size);
    p.rect_filled(frame, 0, rgb(0, 81, 226));
    outline(p, frame, 0, rgb(0, 30, 160));
    outline(p, frame.shrink(1.), 0, rgb(0, 56, 216));
    p.rect_filled(rect(4., 29., w - 8., size.y - 33.), 0, FACE);
    gradient(
        p,
        rect(2., 1., w - 4., 4.),
        rgb(77, 160, 255),
        rgb(0, 104, 245),
    );
    gradient(
        p,
        rect(2., 5., w - 4., 15.),
        rgb(0, 104, 245),
        rgb(0, 81, 220),
    );
    gradient(
        p,
        rect(2., 20., w - 4., 9.),
        rgb(0, 81, 220),
        rgb(0, 121, 255),
    );
    // Hand-drawn calculator icon.
    p.rect_filled(rect(8., 8., 11., 15.), 1, rgb(0, 45, 126));
    p.rect_filled(rect(7., 7., 11., 15.), 1, rgb(202, 220, 239));
    p.rect_filled(rect(8., 8., 9., 4.), 0, rgb(62, 95, 121));
    p.rect_filled(rect(9., 9., 7., 2.), 0, rgb(193, 232, 203));
    for y in 0..3 {
        for x in 0..3 {
            p.rect_filled(
                rect(8. + x as f32 * 3., 13. + y as f32 * 3., 2., 2.),
                0,
                if x == 2 {
                    rgb(218, 74, 40)
                } else {
                    rgb(55, 101, 158)
                },
            );
        }
    }
    for (x, y, color) in [
        (25., 17., rgb(0, 30, 100)),
        (24., 16., WHITE),
        (24.5, 16., WHITE),
    ] {
        p.text(
            pos2(x, y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(13.5),
            color,
        );
    }
    if ui
        .interact(rect(4., 1., w - 78., 27.), Id::new("title"), Sense::drag())
        .drag_started()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    for (i, name) in ["Minimize", "Maximize", "Close"].iter().enumerate() {
        let r = rect(w - 72. + 23. * i as f32, 5., 21., 21.);
        let res = ui.interact(
            r,
            Id::new(name),
            if i == 1 {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        res.widget_info(|| WidgetInfo::labeled(WidgetType::Button, i != 1, *name));
        let p = ui.painter();
        let (top, bottom) = if i == 2 {
            (rgb(255, 155, 116), rgb(216, 42, 4))
        } else {
            (rgb(118, 170, 255), rgb(0, 60, 208))
        };
        gradient(p, r.shrink(1.), top, bottom);
        if res.hovered() && i != 1 {
            p.rect_filled(r.shrink(1.), 2, Color::from_white_alpha(50));
        }
        let fg = if i == 1 { rgb(130, 178, 255) } else { WHITE };
        outline(p, r, 3, fg);
        let c = r.center();
        if i == 0 {
            p.rect_filled(
                Rect::from_center_size(c + vec2(-2., 4.), vec2(8., 3.)),
                0,
                fg,
            );
        } else if i == 1 {
            outline(p, r.shrink(5.), 0, fg);
        } else {
            for d in [-5., 5.] {
                let v = vec2(d, 5.);
                p.line_segment([c - v, c + v], (2., fg));
            }
        }
        if res.clicked() {
            ui.ctx().send_viewport_cmd(if i == 0 {
                ViewportCommand::Minimized(true)
            } else {
                ViewportCommand::Close
            });
        }
    }
}
