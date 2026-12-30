use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Icon {
    Select,
    Move,
    Rotate,
    Wire,
    Probe,
    Delete,
    Undo,
    Redo,
    Run,
    Pause,
    Stop,
    Fit,
    Grid,
    Add,
    Save,
    Open,
    Collapse,
    Expand,
    Detach,
    Dock,
    Star,
    Close,
    Search,
    Book,
    Video,
}
pub(super) fn button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    active: bool,
    enabled: bool,
) -> Response {
    let p = Palette::new(!ui.visuals().dark_mode);
    let response = ui.add_enabled(
        enabled,
        Button::new("")
            .min_size(Vec2::splat(22.))
            .frame_when_inactive(active)
            .selected(active),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            2,
            Stroke::new(1., p.sky),
            StrokeKind::Outside,
        );
    }
    if active {
        ui.painter().hline(
            response.rect.x_range(),
            response.rect.bottom(),
            Stroke::new(2., p.sky),
        );
    }
    let color = if !enabled {
        p.dim.linear_multiply(0.45)
    } else if active {
        p.sky
    } else {
        match icon {
            Icon::Run => p.mint,
            Icon::Stop => p.danger,
            Icon::Pause => p.copper,
            _ => p.ink,
        }
    };
    draw(ui.painter(), response.rect.center(), icon, color, active);
    if enabled {
        response.on_hover_text(label)
    } else {
        response.on_disabled_hover_text(label)
    }
}
pub(super) fn draw(p: &Painter, center: Pos2, icon: Icon, color: Color32, active: bool) {
    let at = |x: i32, y: i32| center + vec2(x as f32, y as f32);
    let stroke = Stroke::new(1.5, color);
    let line = |pts: &[(i32, i32)]| {
        p.add(Shape::line(
            pts.iter().map(|(x, y)| at(*x, *y)).collect(),
            stroke,
        ));
    };
    let dot = |x, y| {
        p.circle_filled(at(x, y), 2.3, color);
    };
    let rect = |a, b, c, d| {
        p.rect_stroke(
            Rect::from_two_pos(at(a, b), at(c, d)),
            1,
            stroke,
            StrokeKind::Middle,
        );
    };
    use Icon::*;
    match icon {
        Icon::Video => {
            line(&[(-8, -6), (8, -6), (8, 6), (-8, 6), (-8, -6)]);
            p.add(Shape::convex_polygon(
                vec![at(-2, -3), at(4, 0), at(-2, 3)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Book => {
            line(&[
                (-7, 6),
                (-7, -6),
                (-2, -6),
                (0, -4),
                (2, -6),
                (7, -6),
                (7, 6),
                (2, 6),
                (0, 7),
                (-2, 6),
                (-7, 6),
            ]);
            line(&[(0, -4), (0, 7)]);
        }
        Select => line(&[
            (-6, -8),
            (-4, 6),
            (0, 2),
            (4, 8),
            (7, 6),
            (3, 0),
            (7, -1),
            (-6, -8),
        ]),
        Move => {
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                line(&[(0, 0), (x * 8, y * 8)]);
                line(&[
                    (x * 5 - y * 3, y * 5 + x * 3),
                    (x * 8, y * 8),
                    (x * 5 + y * 3, y * 5 - x * 3),
                ]);
            }
        }
        Rotate => {
            line(&[(-6, -1), (-6, -5), (-1, -5)]);
            line(&[
                (-6, -5),
                (-2, -7),
                (3, -7),
                (7, -3),
                (7, 2),
                (3, 6),
                (-2, 6),
                (-6, 3),
            ]);
        }
        Wire => {
            dot(-6, 5);
            dot(6, -5);
            line(&[(-6, 5), (-1, 5), (-1, -5), (6, -5)]);
        }
        Probe => {
            p.circle_stroke(center, 7., stroke);
            line(&[(-4, -3), (0, 4), (4, -3)]);
        }
        Delete => {
            line(&[(-5, -4), (-4, 7), (4, 7), (5, -4)]);
            line(&[(-7, -5), (7, -5)]);
            line(&[(-2, -7), (2, -7)]);
            line(&[(0, -2), (0, 4)]);
        }
        Undo | Redo => {
            let s = if icon == Undo { 1 } else { -1 };
            line(&[(-2 * s, -7), (-7 * s, -2), (-2 * s, 3)]);
            line(&[(-7 * s, -2), (3 * s, -2), (6 * s, 1), (6 * s, 6)]);
        }
        Run => {
            p.add(Shape::convex_polygon(
                vec![at(-5, -7), at(7, 0), at(-5, 7)],
                color,
                Stroke::NONE,
            ));
        }
        Pause => {
            for x in [-4, 1] {
                p.rect_filled(Rect::from_two_pos(at(x, -6), at(x + 3, 6)), 0, color);
            }
        }
        Stop => {
            p.rect_filled(Rect::from_center_size(center, Vec2::splat(11.)), 1, color);
        }
        Fit => {
            for x in [-1, 1] {
                for y in [-1, 1] {
                    line(&[(x * 3, y * 7), (x * 7, y * 7), (x * 7, y * 3)]);
                }
            }
            dot(0, 0);
        }
        Grid => {
            rect(-7, -7, 7, 7);
            for i in [-2, 2] {
                line(&[(i, -7), (i, 7)]);
                line(&[(-7, i), (7, i)]);
            }
        }
        Add | Expand => {
            line(&[(-6, 0), (6, 0)]);
            line(&[(0, -6), (0, 6)]);
        }
        Collapse => line(&[(-6, 0), (6, 0)]),
        Close => {
            line(&[(-5, -5), (5, 5)]);
            line(&[(5, -5), (-5, 5)]);
        }
        Detach => {
            line(&[(-2, -6), (-6, -6), (-6, 6), (6, 6), (6, 2)]);
            line(&[(-1, 1), (6, -6), (1, -6)]);
            line(&[(6, -6), (6, -1)]);
        }
        Dock => {
            rect(-7, -6, 7, 6);
            line(&[(-2, -6), (-2, 6)]);
        }
        Open => {
            line(&[(-7, 6), (-7, -6), (-2, -6), (0, -4), (6, -4), (6, -1)]);
            line(&[(-7, 6), (-4, -1), (8, -1), (5, 6), (-7, 6)]);
        }
        Save => {
            rect(-6, -7, 6, 7);
            rect(-3, 1, 3, 7);
            line(&[(-3, -7), (-3, -3), (2, -3), (2, -7)]);
        }
        Star => {
            let pts = (0..10)
                .map(|i| {
                    center
                        + Vec2::angled(
                            i as f32 * std::f32::consts::PI / 5. - std::f32::consts::FRAC_PI_2,
                        ) * if i % 2 == 0 { 7.5 } else { 3.5 }
                })
                .collect();
            p.add(Shape::Path(egui_path(
                pts,
                if active { color } else { Color32::TRANSPARENT },
                stroke,
            )));
        }
        Search => {
            p.circle_stroke(at(-2, -2), 5., stroke);
            line(&[(2, 2), (7, 7)]);
        }
    }
}
fn egui_path(points: Vec<Pos2>, fill: Color32, stroke: Stroke) -> epaint::PathShape {
    epaint::PathShape {
        points,
        closed: true,
        fill,
        stroke: stroke.into(),
    }
}

/// Original 28 × 18 logical-pixel palette glyphs. Also used for the enlarged preview.
pub(super) fn device(
    p: &Painter,
    center: Pos2,
    spec: &voltspace_components::Spec,
    s: f32,
    c: Color32,
) {
    let pt = |x: f32, y: f32| center + vec2(x, y) * s;
    let stroke = Stroke::new((1.45 * s).clamp(1., 2.2), c);
    let path = |v: &[(i8, i8)]| {
        p.add(Shape::line(
            v.iter().map(|&(x, y)| pt(x as f32, y as f32)).collect(),
            stroke,
        ));
    };
    let leads = || {
        path(&[(-14, 0), (-8, 0)]);
        path(&[(8, 0), (14, 0)]);
    };
    let box_at = |w: f32| {
        p.rect_stroke(
            Rect::from_center_size(center, vec2(w, 14.) * s),
            1,
            stroke,
            StrokeKind::Middle,
        );
    };
    let text = |label: &str| {
        p.text(
            center,
            Align2::CENTER_CENTER,
            label,
            FontId::monospace((27. / label.chars().count() as f32).clamp(7., 11.) * s),
            c,
        );
    };
    let key = spec.symbol.as_str();
    match key {
        "BAT" => {
            path(&[(-14, 0), (-4, 0)]);
            path(&[(4, 0), (14, 0)]);
            path(&[(-4, -8), (-4, 8)]);
            path(&[(4, -4), (4, 4)]);
            path(&[(-12, -5), (-8, -5)]);
            path(&[(-10, -7), (-10, -3)]);
        }
        "AC" | "FUNC" | "PULSE" | "CLK" => {
            leads();
            p.circle_stroke(center, 8. * s, stroke);
            if matches!(key, "AC" | "FUNC") {
                path(&[(-6, 0), (-4, -3), (-2, -3), (2, 3), (4, 3), (6, 0)]);
            } else {
                path(&[(-6, 3), (-3, 3), (-3, -3), (3, -3), (3, 3), (6, 3)]);
            }
        }
        "SW" | "PB" | "SPDT" => {
            leads();
            for x in [-8., 8.] {
                p.circle_filled(pt(x, 0.), 2. * s, c);
            }
            path(&[(-8, 0), (6, -7)]);
            if key == "PB" {
                path(&[(0, -4), (0, -8)]);
                path(&[(-4, -8), (4, -8)]);
            }
            if key == "SPDT" {
                path(&[(7, -7), (14, -7)]);
            }
        }
        "LAMP" | "M" | "A" | "V" => {
            leads();
            p.circle_stroke(center, 8. * s, stroke);
            if key == "LAMP" {
                path(&[(-5, -5), (5, 5)]);
                path(&[(5, -5), (-5, 5)]);
            } else {
                text(key);
            }
        }
        "F" | "NTC" | "LDR" => {
            leads();
            p.rect_stroke(
                Rect::from_center_size(center, vec2(16., 8.) * s),
                0,
                stroke,
                StrokeKind::Middle,
            );
            match key {
                "F" => path(&[(-8, 0), (8, 0)]),
                "NTC" => path(&[(-9, 7), (-5, 7), (6, -7)]),
                _ => {
                    for x in [-2., 4.] {
                        p.arrow(pt(x, -9.), vec2(-4., 4.) * s, stroke);
                    }
                }
            }
        }
        "OP" => {
            path(&[(-8, -8), (9, 0), (-8, 8), (-8, -8)]);
            path(&[(9, 0), (14, 0)]);
            path(&[(-14, -4), (-8, -4)]);
            path(&[(-14, 4), (-8, 4)]);
            path(&[(-6, -3), (-2, -3)]);
            path(&[(-4, -5), (-4, -1)]);
            path(&[(-6, 3), (-2, 3)]);
        }
        "NPN" | "PNP" | "NMOS" => {
            path(&[(-14, 0), (-4, 0)]);
            path(&[(-4, -6), (-4, 6)]);
            let x = if key == "NMOS" {
                path(&[(-1, -6), (-1, 6)]);
                -1
            } else {
                -4
            };
            path(&[(x, -3), (6, -8), (12, -8)]);
            path(&[(x, 3), (6, 8), (12, 8)]);
            if key == "NPN" {
                p.arrow(pt(-1., 4.5), vec2(7., 3.5) * s, stroke);
            } else if key == "PNP" {
                p.arrow(pt(4., 7.), vec2(-7., -3.5) * s, stroke);
            }
        }
        "TR" => {
            for x in [-1, 1] {
                path(&[(x, -8), (x, 8)]);
                path(&[
                    (13 * x, -7),
                    (7 * x, -7),
                    (4 * x, -5),
                    (7 * x, -2),
                    (4 * x, 0),
                    (7 * x, 2),
                    (4 * x, 5),
                    (7 * x, 7),
                    (13 * x, 7),
                ]);
            }
        }
        "VCVS" | "VCCS" | "BR" => {
            leads();
            path(&[(-8, 0), (0, -8), (8, 0), (0, 8), (-8, 0)]);
            if key == "VCCS" {
                p.arrow(pt(-4., 0.), vec2(8., 0.) * s, stroke);
            } else {
                text(if key == "BR" { "~" } else { "+" });
            }
        }
        "ZD" => {
            leads();
            path(&[(-8, 0), (-5, 0), (-5, -6), (5, 0), (-5, 6), (-5, 0)]);
            path(&[(5, 0), (8, 0)]);
            path(&[(2, -6), (5, -6), (5, 6), (8, 6)]);
        }
        _ => {
            box_at(20.);
            for y in [-4, 4] {
                path(&[(-14, y), (-10, y)]);
                path(&[(10, y), (14, y)]);
            }
            text(match key {
                "AND" => "&",
                "OR" => "≥1",
                "NOT" => "1°",
                "XOR" => "=1",
                "NAND" => "&°",
                "NOR" => "≥1°",
                "XNOR" => "=1°",
                "D-FF" => "D",
                "JK-FF" => "JK",
                "T FF" => "T",
                "7SEG" => "8",
                _ => key,
            });
        }
    }
}

pub(super) fn equation(p: &Painter, center: Pos2, s: &str, color: Color32) {
    let line = |v: &[(i8, i8)]| {
        p.add(Shape::line(
            v.iter()
                .map(|&(x, y)| center + vec2(x as f32, y as f32))
                .collect(),
            Stroke::new(1.45, color),
        ));
    };
    if s.contains("/dt") || s.contains("sin") {
        line(&[(-8, 3), (-5, 3), (-2, -6), (2, 6), (5, -3), (8, -3)]);
    } else if s.contains('/') {
        line(&[(-8, 0), (8, 0)]);
        line(&[(-3, -5), (3, -5)]);
        line(&[(-3, 5), (3, 5)]);
    } else if s.contains("CLK") || s.starts_with("Y ") {
        line(&[(-8, 4), (-4, 4), (-4, -4), (3, -4), (3, 4), (8, 4)]);
    } else {
        line(&[(-6, 6), (-3, 5), (1, -5), (4, -6), (6, -5)]);
        line(&[(-5, -1), (4, -1)]);
    }
}
