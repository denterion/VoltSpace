use super::diagram::{Diagram, Ink, Mark, closest, orthogonal};
use bevy_egui::egui::*;
use voltspace_core::{Id as Object, SimulationResult};
use voltspace_project::Project;
use voltspace_project::sheet::{Point, Sheet};

pub const INK: Color32 = Color32::from_rgb(232, 235, 239);
pub const DIM: Color32 = Color32::from_rgb(171, 181, 193);
pub const MINT: Color32 = Color32::from_rgb(80, 219, 183);
pub const SKY: Color32 = Color32::from_rgb(116, 188, 255);
pub const BG: Color32 = Color32::from_rgb(13, 20, 32);
const COPPER: Color32 = Color32::from_rgb(255, 185, 106);

#[derive(Clone, Copy)]
pub struct Palette {
    pub ink: Color32,
    pub dim: Color32,
    pub bg: Color32,
    pub panel: Color32,
    pub strip: Color32,
    pub line: Color32,
    pub sky: Color32,
    pub mint: Color32,
    pub copper: Color32,
    pub active: Color32,
    pub danger: Color32,
}
impl Palette {
    pub fn new(light: bool) -> Self {
        let c = Color32::from_rgb;
        if light {
            Self {
                ink: c(32, 43, 54),
                dim: c(68, 82, 95),
                bg: c(249, 250, 252),
                panel: c(242, 243, 245),
                strip: c(227, 230, 234),
                line: c(188, 200, 211),
                sky: c(17, 83, 148),
                mint: c(0, 95, 78),
                copper: c(140, 66, 4),
                active: c(212, 229, 244),
                danger: c(175, 46, 22),
            }
        } else {
            Self {
                ink: INK,
                dim: DIM,
                bg: c(22, 25, 29),
                panel: c(33, 37, 43),
                strip: c(42, 47, 54),
                line: c(64, 71, 80),
                sky: SKY,
                mint: MINT,
                copper: COPPER,
                active: c(36, 64, 85),
                danger: c(255, 131, 110),
            }
        }
    }
}
pub fn quantity(value: f64, unit: &str) -> String {
    // Keep angles, Celsius and logarithmic scales in their displayed units.
    if matches!(unit, "°" | "°C" | "dB" | "dBV") {
        if value != 0. && value.abs() < 0.001 {
            return format!("{value:.3e} {unit}");
        }
        let s = format!("{value:.3}");
        return format!("{} {unit}", s.trim_end_matches('0').trim_end_matches('.'));
    }
    let (factor, prefix) = match value.abs() {
        v if v >= 1e9 => (1e9, "G"),
        v if v >= 1e6 => (1e6, "M"),
        v if v >= 1e3 => (1e3, "k"),
        v if v == 0. || v >= 1. => (1., ""),
        v if v >= 1e-3 => (1e-3, "m"),
        v if v >= 1e-6 => (1e-6, "µ"),
        v if v >= 1e-9 => (1e-9, "n"),
        v if v >= 1e-12 => (1e-12, "p"),
        _ => return format!("{value:.3e} {unit}"),
    };
    let s = format!("{:.3}", value / factor);
    format!(
        "{} {prefix}{unit}",
        s.trim_end_matches('0').trim_end_matches('.')
    )
}

#[test]
fn display_units_preserve_the_scale_of_measurement() {
    assert_eq!(quantity(-0.25, "dBV"), "-0.25 dBV");
    assert_eq!(quantity(22e-12, "F"), "22 pF");
    assert_eq!(quantity(0.5, "°"), "0.5 °");
    assert_eq!(quantity(0.01, "°C"), "0.01 °C");
    assert_eq!(quantity(0.01, "V"), "10 mV");
}

pub enum Interaction {
    Select(Object),
    Menu(Option<Object>),
    Place(Point),
    Clear,
    Bend(Point),
    Change(Sheet),
    Junction(Object, usize, Point),
    BoxSelect(Vec<Object>),
    Drop(usize, Point),
}
#[derive(Default)]
pub struct Canvas {
    pan: Vec2,
    drag: Option<(Vec<Object>, Pos2)>,
    marquee: Option<Pos2>,
    pub bends: Vec<Point>,
    pub cursor: Option<[f32; 3]>,
    pub zoom: f32,
    pub request_fit: bool,
}
pub struct Drawing<'a> {
    pub logic: &'a LogicView,
    pub project: &'a Project,
    pub selected: Option<Object>,
    pub selection: &'a [Object],
    pub result: Option<&'a SimulationResult>,
    pub grid: bool,
    pub placing: bool,
    pub node: bool,
    pub wiring: bool,
    pub moving: bool,
    pub snap: bool,
    pub first: Option<Object>,
    pub palette: Palette,
}
impl Canvas {
    pub fn fit(&mut self, project: &Project, rect: Rect) {
        if let Ok(sheet) = project.schematic() {
            let bounds = Diagram::new(project, &sheet, None).bounds.expand(3.);
            let scale = (rect.width() / bounds.width())
                .min(rect.height() / bounds.height())
                .clamp(0.05, 70.);
            self.zoom = scale / 13.;
            self.pan = -bounds.center().to_vec2() * scale;
        }
    }
    pub fn draw(&mut self, ui: &mut Ui, d: Drawing<'_>) -> (Response, Option<Interaction>) {
        self.draw_routed(ui, d, |_| Ok(&[]))
    }
    /// Ask the editor for a route only when hovering a distinct destination
    /// with no manual bends. An error means the ordinary elbow will be used.
    pub fn draw_routed<'a>(
        &mut self,
        ui: &mut Ui,
        d: Drawing<'_>,
        route: impl FnOnce([Object; 2]) -> Result<&'a [Point], &'a str>,
    ) -> (Response, Option<Interaction>) {
        let response = ui.allocate_rect(ui.available_rect_before_wrap(), Sense::click_and_drag());
        let action = self.paint(ui, &response, d, route);
        (response, action)
    }
    fn paint<'a>(
        &mut self,
        ui: &Ui,
        r: &Response,
        d: Drawing<'_>,
        route: impl FnOnce([Object; 2]) -> Result<&'a [Point], &'a str>,
    ) -> Option<Interaction> {
        let rect = r.rect;
        let theme = d.palette;
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, theme.bg);
        if self.request_fit {
            self.fit(d.project, rect);
            self.request_fit = false;
        }
        if self.zoom == 0. {
            self.zoom = 1.;
        }
        if r.hovered()
            && let Some(p) = r.hover_pos()
        {
            let next = (self.zoom * (ui.input(|i| i.smooth_scroll_delta.y) * 0.002).exp())
                .clamp(0.003, 8.);
            self.pan += (p - rect.center() - self.pan) * (1. - next / self.zoom);
            self.zoom = next;
        }
        let scale = self.zoom * 13.;
        let origin = rect.center() + self.pan;
        let screen = |p: Pos2| origin + p.to_vec2() * scale;
        let snap = |v: Vec2| {
            if d.snap {
                vec2(v.x.round(), v.y.round())
            } else {
                v
            }
        };
        let world = |p: Pos2| snap((p - origin) / scale).to_pos2();
        let pointer = r.interact_pointer_pos().or_else(|| r.hover_pos());
        self.cursor = pointer.filter(|&p| rect.contains(p)).map(|p| {
            let v = world(p);
            [v.x, v.y, 0.]
        });
        if d.grid {
            let mut step = scale;
            while step < 8. {
                step *= 5.;
            }
            for vertical in [true, false] {
                let (min, max, base) = if vertical {
                    (rect.left(), rect.right(), origin.x)
                } else {
                    (rect.top(), rect.bottom(), origin.y)
                };
                let first = ((min - base) / step).floor();
                for i in 0..=((max - min) / step).ceil() as i32 + 1 {
                    let n = first + i as f32;
                    let v = base + n * step;
                    let weight = if n == 0. {
                        0.60
                    } else if n % 5. == 0. {
                        0.40
                    } else {
                        0.14
                    };
                    let stroke = Stroke::new(1., theme.line.linear_multiply(weight));
                    if vertical {
                        painter.vline(v, rect.y_range(), stroke);
                    } else {
                        painter.hline(rect.x_range(), v, stroke);
                    }
                }
            }
        }
        let project = d.project;
        let mut sheet = project.schematic().ok()?;
        if let Some((ids, start)) = &self.drag
            && let Some(p) = pointer
        {
            let delta = snap((p - *start) / scale);
            if let Some(&id) = ids.first()
                && project.layout.positions.contains_key(&id)
            {
                let at = sheet.positions(&project.circuit)[&id];
                sheet.anchors.insert(id, at);
            }
            sheet.shift(&project.circuit, ids, delta.into());
        }
        let diagram = Diagram::new(project, &sheet, d.result);
        let hit_test = |p: Pos2| {
            let at = ((p - origin) / scale).to_pos2();
            let pin = diagram
                .ports
                .iter()
                .filter(|(_, v)| p.distance(screen(*v)) < 9.)
                .min_by(|a, b| at.distance_sq(a.1).total_cmp(&at.distance_sq(b.1)))
                .map(|v| v.0);
            let part = diagram
                .bodies
                .iter()
                .rev()
                .find(|(_, box_)| box_.contains(at))
                .map(|v| v.0);
            let line = diagram
                .paths
                .iter()
                .filter_map(|(&id, path)| closest(path, at).map(|(i, q)| (id, i, q)))
                .filter(|(_, _, q)| screen(*q).distance(p) < 7.)
                .min_by(|a, b| a.2.distance_sq(at).total_cmp(&b.2.distance_sq(at)));
            (pin, part, line)
        };
        let (pin, part, line) = pointer.map(hit_test).unwrap_or_default();
        let target = pin.or(part).or(line.map(|v| v.0));
        for m in &diagram.marks {
            let selected = d.selected == Some(m.owner)
                || d.selection.contains(&m.owner)
                || d.first == Some(m.owner);
            let color = match m.ink {
                Ink::Background => theme.bg,
                _ if selected => theme.mint,
                _ if target == Some(m.owner) => theme.copper,
                Ink::Wire => theme.sky,
                Ink::Bus => theme.copper,
                Ink::Symbol | Ink::Label => theme.ink,
                Ink::Value => theme.dim,
            };
            match &m.mark {
                Mark::Stroke(pts, w) => {
                    if pts.len() > 1 {
                        painter.line(
                            pts.iter().copied().map(screen).collect(),
                            Stroke::new((scale * w).clamp(1., 18.), color),
                        );
                    }
                }
                Mark::Dot(p, radius) => {
                    painter.circle_filled(screen(*p), (scale * radius).max(1.6), color);
                }
                Mark::Text(p, text, size) if scale > 4. => {
                    let font = FontId::monospace((size * scale).clamp(10., 36.));
                    let galley = painter.layout_no_wrap(text.clone(), font, color);
                    let badge = Rect::from_center_size(screen(*p), galley.size());
                    painter.rect_filled(badge.expand(1.), 0, theme.bg);
                    painter.galley(badge.min, galley, color);
                }
                _ => {}
            }
        }
        if !d.logic.nodes.is_empty() {
            for &(id, pos) in &diagram.ports {
                d.logic.pin(&painter, id, screen(pos));
            }
            for &(id, rect) in &diagram.bodies {
                d.logic.display(&painter, id, screen(rect.center()));
            }
        }
        if let Some(start) = self.marquee
            && let Some(p) = pointer
        {
            painter.rect_stroke(
                Rect::from_two_pos(start, p),
                0,
                Stroke::new(1., theme.sky),
                StrokeKind::Inside,
            );
        }
        if d.wiring
            && let Some(first) = d.first
            && let Some(p) = pointer
        {
            let nodes = sheet.positions(&project.circuit);
            if let Some(&v) = nodes.get(&first) {
                let destination = pin.filter(|&id| id != first);
                let end = destination.map_or_else(|| world(p), |id| Pos2::from(nodes[&id]));
                let mut color = theme.mint;
                let mut bends = self.bends.as_slice();
                if bends.is_empty()
                    && let Some(id) = destination
                {
                    match route([first, id]) {
                        Ok(path) => bends = path,
                        Err(message) => {
                            color = theme.copper;
                            r.clone().on_hover_text(message);
                            painter.text(
                                screen(end) + vec2(9., -9.),
                                Align2::LEFT_BOTTOM,
                                "!",
                                FontId::monospace(17.),
                                color,
                            );
                        }
                    }
                }
                let pts = orthogonal(
                    std::iter::once(Pos2::from(v))
                        .chain(bends.iter().copied().map(Pos2::from))
                        .chain([end]),
                );
                if pts.len() > 1 {
                    painter.line(
                        pts.into_iter().map(screen).collect(),
                        Stroke::new(2., color),
                    );
                }
            }
        }
        if r.hovered() && (target.is_some() || d.placing || d.wiring || d.node) {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        if let Some(k) = r.dnd_release_payload::<usize>()
            && let Some(p) = ui.input(|i| i.pointer.hover_pos())
        {
            return Some(Interaction::Drop(*k, world(p).into()));
        }
        if r.secondary_clicked() {
            return Some(Interaction::Menu(target));
        }
        if r.drag_started_by(PointerButton::Primary)
            && d.moving
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            let (node, part, _) = hit_test(start);
            if let Some(id) = part {
                self.drag = Some((
                    if d.selection.contains(&id) {
                        d.selection.to_vec()
                    } else {
                        vec![id]
                    },
                    start,
                ));
            } else if let Some(id) = node {
                sheet.anchors.entry(id).or_insert(world(start).into());
                self.drag = Some((vec![id], start));
            } else if ui.input(|i| i.modifiers.shift) {
                self.marquee = Some(start);
            }
        }
        if r.dragged() && self.drag.is_none() && self.marquee.is_none() {
            self.pan += r.drag_delta();
        }
        if r.drag_stopped() {
            if self.drag.take().is_some() {
                return Some(Interaction::Change(sheet));
            }
            if !d.logic.nodes.is_empty() {
                for &(id, pos) in &diagram.ports {
                    d.logic.pin(&painter, id, screen(pos));
                }
                for &(id, rect) in &diagram.bodies {
                    d.logic.display(&painter, id, screen(rect.center()));
                }
            }
            if let Some(start) = self.marquee.take()
                && let Some(end) = pointer
            {
                let area = Rect::from_two_pos(start, end);
                return Some(Interaction::BoxSelect(
                    diagram
                        .bodies
                        .iter()
                        .filter(|(_, body)| area.contains(screen(body.center())))
                        .map(|v| v.0)
                        .collect(),
                ));
            }
        }
        if r.clicked() {
            let p = world(pointer?);
            if d.node
                && pin.is_none()
                && let Some((id, i, point)) = line
            {
                let seg = &diagram.paths[&id][i..=i + 1];
                let q = if seg[0].x == seg[1].x {
                    pos2(point.x, p.y)
                } else {
                    pos2(p.x, point.y)
                };
                return Some(Interaction::Junction(
                    id,
                    i,
                    q.clamp(seg[0].min(seg[1]), seg[0].max(seg[1])).into(),
                ));
            }
            if d.node
                && let Some(n) = pin
            {
                return Some(Interaction::Select(n));
            }
            if d.node || d.placing && pin.is_none() {
                return Some(Interaction::Place(p.into()));
            }
            if d.wiring && d.first.is_some() && pin.is_none() {
                return Some(Interaction::Bend(p.into()));
            }
            return Some(target.map_or(Interaction::Clear, Interaction::Select));
        }
        None
    }
}

#[derive(Default)]
pub struct LogicView {
    pub nodes: std::collections::BTreeMap<Object, char>,
    pub digits: std::collections::BTreeMap<Object, [char; 8]>,
}
pub fn logic_color(v: char) -> Color32 {
    match v {
        '1' => MINT,
        '0' => SKY,
        'Z' => Color32::from_rgb(180, 172, 212),
        _ => Color32::from_rgb(255, 123, 88),
    }
}
impl LogicView {
    pub fn pin(&self, p: &Painter, id: Object, point: Pos2) {
        if let Some(&v) = self.nodes.get(&id) {
            let at = point + vec2(0., -9.);
            p.rect_filled(Rect::from_center_size(at, vec2(13., 14.)), 1, BG);
            p.text(
                at,
                Align2::CENTER_CENTER,
                v,
                FontId::monospace(12.),
                logic_color(v),
            );
        }
    }
    pub fn display(&self, p: &Painter, id: Object, point: Pos2) {
        let Some(bits) = self.digits.get(&id) else {
            return;
        };
        p.rect_filled(Rect::from_center_size(point, vec2(27., 40.)), 2, BG);
        let lines = [
            (-6, -15, 6, -15),
            (8, -13, 8, -2),
            (8, 2, 8, 13),
            (-6, 15, 6, 15),
            (-8, 2, -8, 13),
            (-8, -13, -8, -2),
            (-6, 0, 6, 0),
            (11, 14, 11, 15),
        ];
        for (&bit, (x, y, u, v)) in bits.iter().zip(lines) {
            let color = if bit == '0' {
                Color32::from_rgb(39, 51, 66)
            } else {
                logic_color(bit)
            };
            p.line_segment(
                [
                    point + vec2(x as f32, y as f32),
                    point + vec2(u as f32, v as f32),
                ],
                Stroke::new(3., color),
            );
        }
    }
}

#[test]
fn palette_text_contrast() {
    fn luminance(c: Color32) -> f64 {
        let [r, g, b] = [c.r(), c.g(), c.b()].map(|v| {
            let x = f64::from(v) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    for p in [Palette::new(true), Palette::new(false)] {
        for surface in [p.bg, p.panel, p.strip] {
            for text in [p.ink, p.dim, p.sky, p.mint, p.copper, p.danger] {
                let (a, b) = (luminance(surface), luminance(text));
                assert!(
                    (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                    "{text:?} on {surface:?}"
                );
            }
        }
    }
}
