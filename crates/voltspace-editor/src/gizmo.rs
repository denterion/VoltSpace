//! Picking, wire routing and transform handles share the Bevy camera projection.
use super::*;
use std::f32::consts::{PI, TAU};
use voltspace_render::body_center;

const AXES: [V3; 3] = [V3::X, V3::Y, V3::Z];
const COLORS: [Color32; 3] = [
    Color32::from_rgb(255, 97, 92),
    Color32::from_rgb(114, 226, 137),
    Color32::from_rgb(78, 168, 255),
];
#[derive(Clone, Copy, Debug)]
enum Hit {
    Pin(Object),
    Part(Object),
    Wire(Object),
    Bend(Object, usize),
    Axis(usize),
    Ring(usize),
}
#[derive(Clone, Copy)]
pub(super) struct Drag {
    hit: Hit,
    origin: Pos2,
    pivot: V3,
}
struct Screen<'a> {
    view: &'a View,
    screen: Rect,
    painter: Painter,
}
fn snap(v: V3, on: bool) -> V3 {
    if on { (v * 4.).round() * 0.25 } else { v }
}
fn segment(at: Pos2, a: Pos2, b: Pos2) -> f32 {
    let line = b - a;
    at.distance(a + line * ((at - a).dot(line) / line.length_sq().max(0.001)).clamp(0., 1.))
}
impl Screen<'_> {
    fn norm(&self, at: Pos2) -> [f32; 2] {
        let d = (at - self.screen.center()) / self.screen.height();
        [d.x, d.y]
    }
    fn at(&self, pt: V3) -> Option<Pos2> {
        let [x, y] = self.view.project(pt)?;
        Some(self.screen.center() + vec2(x, y) * self.screen.height())
    }
    fn route_point(&self, d: &Document, first: Object, at: Pos2, grid: bool) -> Option<V3> {
        let mut center = V3::from_array(d.session.project().layout.positions[&first]);
        center.z = d.spatial.wire_z;
        self.work_plane(at, center).map(|pt| snap(pt, grid))
    }
    fn work_plane(&self, at: Pos2, center: V3) -> Option<V3> {
        let normal = if self.view.pitch.sin().abs() > 0.15 {
            V3::Z
        } else if self.view.yaw.sin().abs() > 0.7 {
            V3::X
        } else {
            V3::Y
        };
        self.view.plane(self.norm(at), center, normal)
    }
    fn pick(&self, d: &Document, at: Pos2) -> Option<Hit> {
        let p = d.session.project();
        let pos = |n: &Object| self.at(V3::from_array(p.layout.positions[n]));
        let depth = |pt: V3| pt.distance(self.view.ray(self.norm(at)).0);
        let mut best = None;
        let mut score = f32::INFINITY;
        let mut test = |hit: Hit, dist: f32| {
            if dist < score {
                score = dist;
                best = Some(hit);
            }
        };
        for n in &p.circuit.nodes {
            if let Some(q) = pos(&n.id)
                && q.distance(at) < 14.
            {
                test(
                    Hit::Pin(n.id),
                    q.distance(at) - 100.
                        + depth(V3::from_array(p.layout.positions[&n.id])) * 0.001,
                );
            }
        }
        for w in &p.circuit.wires {
            let mut last = pos(&w.nodes[0]);
            let points = p.layout.routes.get(&w.id).into_iter().flatten();
            for (i, next) in points
                .map(|v| self.at(V3::from_array(*v)))
                .chain([pos(&w.nodes[1])])
                .enumerate()
            {
                if let Some(b) = next {
                    if Some(w.id) == d.selected
                        && i < p.layout.routes.get(&w.id).map_or(0, Vec::len)
                        && b.distance(at) < 10.
                    {
                        test(Hit::Bend(w.id, i), b.distance(at) - 70.);
                    }
                    if let Some(a) = last
                        && segment(at, a, b) < 8.
                    {
                        test(Hit::Wire(w.id), segment(at, a, b) + 15.);
                    }
                }
                last = next;
            }
        }
        for c in &p.circuit.components {
            let [a, b] = c.nodes().map(|n| V3::from_array(p.layout.positions[&n]));
            let mid = body_center(p, c);
            let half = (b - a).normalize_or_zero() * (a.distance(b) * 0.3).min(0.725);
            if let (Some(left), Some(right)) = (self.at(mid - half), self.at(mid + half)) {
                let r = self
                    .at(mid + V3::Z * 0.25)
                    .zip(self.at(mid))
                    .map_or(0., |(a, b)| a.distance(b));
                let dist = segment(at, left, right);
                if dist < r.max(15.) {
                    test(Hit::Part(c.id), dist + depth(mid) * 0.001);
                }
            }
        }
        best
    }
    fn handles(&self, d: &Document, cursor: Pos2) -> Option<Hit> {
        if !matches!(d.tool, Tool::Rotate | Tool::Move) || d.spatial.selection.is_empty() {
            return None;
        }
        let pivot = d.pivot()?;
        let center = self.at(pivot)?;
        let mut best = None;
        let mut near = 8.;
        let unit = self.view.pan([1. / self.screen.height(), 0.]).length();
        let painter = &self.painter;
        for i in 0..3 {
            let mut color = COLORS[i];
            if d.tool == Tool::Move {
                let Some(tip) = self.at(pivot + AXES[i] * unit * 83.) else {
                    continue;
                };
                let axis = tip - center;
                if axis.length() < 12. {
                    continue;
                }
                let u = axis.normalized();
                let perp = vec2(-u.y, u.x);
                let dist = segment(cursor, center + u * 7., tip);
                if dist < near {
                    near = dist;
                    best = Some(Hit::Axis(i));
                    color = Color32::WHITE;
                }
                painter.line_segment(
                    [center, tip],
                    Stroke::new(4.5, Color32::from_black_alpha(158)),
                );
                painter.line_segment([center, tip], Stroke::new(2.4, color));
                painter.add(Shape::convex_polygon(
                    vec![
                        tip + u * 3.,
                        tip - u * 11. + perp * 5.,
                        tip - u * 11. - perp * 5.,
                    ],
                    color,
                    Stroke::NONE,
                ));
                painter.text(
                    tip + u * 15.,
                    Align2::CENTER_CENTER,
                    ["X", "Y", "Z"][i],
                    FontId::monospace(14.),
                    color,
                );
            } else {
                let pts: Vec<_> = (0..=96)
                    .filter_map(|j| {
                        let (s, c) = (TAU * j as f32 / 96.).sin_cos();
                        self.at(pivot+(AXES[(i+1)%3]*c+AXES[(i+2)%3]*s)*unit*64.)
                    })
                    .collect();
                for edge in pts.windows(2) {
                    let dist = segment(cursor, edge[0], edge[1]);
                    if dist < near {
                        best = Some(Hit::Ring(i));
                        near = dist;
                        color = Color32::WHITE;
                    }
                }
                painter.add(Shape::line(
                    pts.clone(),
                    Stroke::new(4., Color32::from_black_alpha(150)),
                ));
                painter.add(Shape::line(pts, Stroke::new(2., color)));
            }
        }
        painter.circle(
            center,
            5.,
            Color32::from_gray(27),
            Stroke::new(1.5, Color32::WHITE),
        );
        best
    }
    fn transform(&self, d: &Document, drag: Drag, at: Pos2, grid: bool) -> Option<Project> {
        let mut next = d.session.project().clone();
        let Drag { hit, pivot, origin } = drag;
        let ids = d.objects();
        if let Hit::Ring(i) = hit {
            let point = |pos| {
                self.view
                    .plane(self.norm(pos), pivot, AXES[i])
                    .and_then(|v| (v - pivot).try_normalize())
            };
            let mut angle = if let (Some(a), Some(b)) = (point(origin), point(at)) {
                AXES[i].dot(a.cross(b)).atan2(a.dot(b))
            } else {
                (at.x - origin.x + origin.y - at.y) * 0.012
            };
            if grid {
                angle = (angle * 12. / PI).round() * PI / 12.;
            }
            let q = Rotation::from_axis_angle(AXES[i], angle);
            scene::transform(&mut next, &ids, |pt| {
                (pivot + q * (V3::from_array(pt) - pivot)).to_array()
            });
            self.readout(at, format!("{:.1}°", angle.to_degrees()));
        } else {
            let delta = if let Hit::Axis(i) = hit {
                // Use the plane through the axis most nearly facing the camera.
                let ray = self.view.ray(self.norm(origin)).1;
                let normal = (ray - AXES[i] * ray.dot(AXES[i])).try_normalize()?;
                let start = self.view.plane(self.norm(origin), pivot, normal)?;
                let end = self.view.plane(self.norm(at), pivot, normal)?;
                let k = (end - start).dot(AXES[i]);
                let mut end = pivot + AXES[i] * k;
                end[i] = snap(end, grid)[i];
                end - pivot
            } else {
                let v = self.work_plane(at, pivot)? - self.work_plane(origin, pivot)?;
                let mut end = snap(pivot + v, grid);
                for i in 0..3 {
                    if v[i].abs() < 1e-5 {
                        end[i] = pivot[i];
                    }
                }
                end - pivot
            };
            let pos = pivot + delta;
            self.readout(
                at,
                format!("X {:.2}   Y {:.2}   Z {:.2}", pos.x, pos.y, pos.z),
            );
            if let Hit::Bend(id, i) = hit {
                *next.layout.routes.get_mut(&id)?.get_mut(i)? = pos.to_array();
            } else {
                scene::transform(&mut next, &ids, |pt| {
                    (V3::from_array(pt) + delta).to_array()
                });
            }
        }
        Some(next)
    }
    fn readout(&self, at: Pos2, s: String) {
        let anchor = at + vec2(12., 18.);
        let galley = self
            .painter
            .layout_no_wrap(s, FontId::monospace(12.), Color32::WHITE);
        self.painter.rect_filled(
            Rect::from_min_size(anchor, galley.size()).expand(4.),
            2,
            Color32::from_black_alpha(210),
        );
        self.painter.galley(anchor, galley, Color32::WHITE);
    }
    fn overlay(&self, d: &Document, cursor: Option<Pos2>, grid: bool, t: Words) {
        let p = d.spatial.preview.as_ref().unwrap_or(d.session.project());
        let painter = &self.painter;
        let pos = |n| self.at(V3::from_array(p.layout.positions[&n]));
        let mint = Color32::from_rgb(77, 244, 206);
        let nodes = p.circuit.nodes.iter();
        for n in nodes {
            let Some(pt) = pos(n.id) else { continue };
            let linked = p.circuit.wires.iter().any(|w| w.nodes.contains(&n.id))
                || p.circuit
                    .components
                    .iter()
                    .filter(|c| c.all_nodes().any(|id| id == n.id))
                    .take(2)
                    .count()
                    > 1;
            let near = cursor.is_some_and(|q| q.distance(pt) < 13.);
            let active = d.first == Some(n.id) || d.selected == Some(n.id);
            let color = if active {
                mint
            } else if linked {
                Color32::from_rgb(255, 194, 98)
            } else {
                COLORS[0]
            };
            if !linked || near || active || d.tool.paired() {
                painter.circle_stroke(
                    pt,
                    if near || active { 10. } else { 6. },
                    Stroke::new(1.7, color),
                );
            }
            if near {
                let mut label = n.name.clone();
                for c in &p.circuit.components {
                    for (i, node) in c.all_nodes().enumerate() {
                        if node == n.id {
                            label +=
                                &format!("  {}.{}", c.name, voltspace_components::spec(c).pins[i]);
                        }
                    }
                }
                self.readout(
                    pt,
                    format!(
                        "{label} · {}",
                        if linked { t.linked_pin } else { t.open_pin }
                    ),
                );
            } else if n.id == p.simulation.ground {
                painter.text(
                    pt + vec2(0., 13.),
                    Align2::CENTER_TOP,
                    "GND",
                    FontId::monospace(12.),
                    Color32::WHITE,
                );
            }
        }
        for c in &p.circuit.components {
            if let Some(pt) = self.at(body_center(p, c)) {
                let selected = d.spatial.selection.contains(&c.id);
                let desc = voltspace_components::spec(c);
                if d.tool == Tool::Wire
                    || (d.visual.field.layer == voltspace_render::field::Layer::Exterior
                        && (selected
                            || matches!(
                                desc.package,
                                voltspace_components::Package::Electrolytic
                                    | voltspace_components::Package::Diode
                                    | voltspace_components::Package::Led
                                    | voltspace_components::Package::Battery
                            )))
                {
                    for (i, node) in c.all_nodes().enumerate() {
                        if let Some(q) = pos(node) {
                            let offset = (q - pt).normalized() * 17.;
                            let tag = Rect::from_center_size(
                                q + offset,
                                vec2(desc.pins[i].len() as f32 * 7. + 6., 14.),
                            );
                            painter.rect_filled(tag, 1, Color32::from_black_alpha(185));
                            painter.text(
                                q + offset,
                                Align2::CENTER_CENTER,
                                &desc.pins[i],
                                FontId::monospace(11.),
                                Color32::WHITE,
                            );
                        }
                    }
                }
                if selected {
                    painter.circle_stroke(pt, 20., Stroke::new(1., mint));
                }
                if (p.circuit.components.len() <= 24 || selected)
                    && (!d.visual.labels
                        || d.visual.field.layer == voltspace_render::field::Layer::Exterior)
                {
                    let at = pt + vec2(-19., -27.);
                    let tag =
                        Rect::from_center_size(at, vec2(c.name.len() as f32 * 7.5 + 10., 17.));
                    painter.rect_filled(tag, 2, Color32::from_black_alpha(176));
                    painter.text(
                        at,
                        Align2::CENTER_CENTER,
                        &c.name,
                        FontId::monospace(12.),
                        if selected { mint } else { Color32::WHITE },
                    );
                }
            }
        }
        if let Some(id) = d.selected
            && let Some(route) = p.layout.routes.get(&id)
        {
            for pt in route {
                if let Some(point) = self.at(V3::from_array(*pt)) {
                    painter.rect(
                        Rect::from_center_size(point, Vec2::splat(10.)),
                        1,
                        Color32::BLACK,
                        Stroke::new(2., mint),
                        StrokeKind::Inside,
                    );
                }
            }
        }
        if let Some(id) = d.first
            && d.tool == Tool::Wire
            && let Some(start) = pos(id)
        {
            painter.text(
                painter.clip_rect().left_bottom() + vec2(12., -10.),
                Align2::LEFT_BOTTOM,
                format!("Z {:.2}   PgUp / PgDn", d.spatial.wire_z),
                FontId::monospace(13.),
                mint,
            );
            let mut points = vec![start];
            for v in &d.spatial.bends {
                if let Some(pt) = self.at(V3::from_array(*v)) {
                    points.push(pt);
                    painter.circle_filled(pt, 4., mint);
                }
            }
            if let Some(at) = cursor
                && let Some(pt) = self.route_point(d, id, at, grid).and_then(|v| self.at(v))
            {
                points.push(pt);
            }
            painter.add(Shape::line(points, Stroke::new(2., mint)));
        }
    }
}

impl Editor {
    pub(super) fn sync_view(&self, view: &mut View, rect: Rect, screen: Rect) {
        let d = self.doc();
        let p = d.spatial.preview.as_ref().unwrap_or(d.session.project());
        if view.scene.as_ref() != Some(p) {
            view.scene = Some(p.clone());
        }
        view.field.clone_from(&d.visual.field);
        view.running = d.mode == Mode::Run && d.visual.animate;
        view.selected = d.selected;
        view.selection.clone_from(&d.spatial.selection);
        view.lit = p
            .circuit
            .components
            .iter()
            .filter(|c| {
                if d.visual.field.layer == voltspace_render::field::Layer::State
                    && let Some(r) = d.visual.field.reading(c.id)
                {
                    return r.on == Some(true) || r.brightness > 0.;
                }
                d.state(c).is_some_and(|s| {
                    c.definition == Led && s.current > 1e-6
                        || c.definition == Indicator && s.voltage >= c.parameter.value_si
                })
            })
            .map(|c| c.id)
            .collect();
        view.grid = !self.settings.hide_grid;
        view.yaw = d.yaw;
        view.pitch = d.pitch;
        view.target = d.spatial.target;
        view.ortho = self.layout.ortho;
        view.quality = self.layout.quality;
        let off = (rect.center() - screen.center()) / screen.height();
        view.offset = [off.x, off.y];
        let distance = if p.layout.surface == voltspace_project::Surface::Space {
            8.2
        } else {
            9.6
        };
        view.distance = distance * screen.height()
            / rect.height().min(rect.width() * 0.76).max(80.)
            / d.spatial.zoom;
    }
    pub(super) fn canvas_3d(&mut self, ui: &mut Ui, view: &mut View, rect: Rect) -> Response {
        let r = ui.allocate_rect(rect, Sense::click_and_drag());
        let screen = ui.ctx().viewport_rect();
        let grid = self.layout.snap && !ui.input(|i| i.modifiers.alt);
        let t = self.t();
        let self_english = self.settings.english;
        self.sync_view(view, rect, screen);
        let s = Screen {
            view,
            screen,
            painter: ui.painter_at(rect),
        };
        let cursor = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|v| rect.contains(*v) && r.contains_pointer());
        let d = self.doc_mut();
        if r.hovered() {
            d.zoom =
                (d.zoom * (ui.input(|i| i.smooth_scroll_delta.y) * 0.002).exp()).clamp(0.25, 4.);
        }
        let dt = ui.input(|i| i.stable_dt.min(0.1));
        d.spatial.zoom += (d.zoom - d.spatial.zoom) * (1. - (-dt * 18.).exp());
        if (d.zoom - d.spatial.zoom).abs() < 0.0001 {
            d.spatial.zoom = d.zoom;
        } else {
            ui.ctx().request_repaint();
        }
        let payload = r.dnd_hover_payload::<usize>();
        let released = r.dnd_release_payload::<usize>();
        let insert =
            payload
                .or_else(|| released.clone())
                .map(|k| *k)
                .or(if let Tool::Insert(k) = d.tool {
                    Some(k)
                } else {
                    None
                });
        let plane = V3::new(d.spatial.target.x, d.spatial.target.y, 0.);
        let at = r.interact_pointer_pos().or(cursor);
        if let Some(k) = insert
            && let Some(at) = cursor
            && let Some(pt) = s.work_plane(at, plane)
        {
            let pt = snap(pt, grid);
            if let (Some(a), Some(b)) = (s.at(pt - V3::X), s.at(pt + V3::X)) {
                let color = Color32::from_rgb(63, 255, 215);
                s.painter.line_segment([a, b], Stroke::new(2., color));
                for end in [a, b] {
                    s.painter.circle_stroke(end, 6., Stroke::new(2., color));
                }
                s.readout(
                    at,
                    format!(
                        "{}   {:.2}  {:.2}  {:.2}",
                        d.library[k].name(self_english),
                        pt.x,
                        pt.y,
                        pt.z
                    ),
                );
            }
            if released.is_some() || r.clicked() {
                d.place_part(k, pt, t);
            }
        }
        let start = ui.input(|i| i.pointer.press_origin()).or(at);
        let hovered = s.handles(
            d,
            if r.drag_started() { start } else { cursor }.unwrap_or(Pos2::ZERO),
        );
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if r.drag_started_by(PointerButton::Primary)
            && let Some(origin) = start
            && matches!(d.tool, Tool::Select | Tool::Move | Tool::Rotate)
        {
            let hit = hovered.or_else(|| s.pick(d, origin));
            if let Some(hit) = hit {
                let pivot = match hit {
                    Hit::Bend(id, i) => {
                        Some(V3::from_array(d.session.project().layout.routes[&id][i]))
                    }
                    Hit::Axis(_) | Hit::Ring(_) => d.pivot(),
                    Hit::Part(id) if d.tool != Tool::Rotate => {
                        if !d.spatial.selection.contains(&id) {
                            d.pick_part(id, false);
                        }
                        d.pivot()
                    }
                    Hit::Pin(id) if d.tool == Tool::Move => {
                        d.select(Some(id));
                        d.pivot()
                    }
                    _ => None,
                };
                if let Some(pivot) = pivot {
                    d.spatial.drag = Some(Drag { origin, pivot, hit });
                }
            }
        }
        if let Some(drag) = d.spatial.drag {
            if let Some(at) = at {
                d.spatial.preview = s.transform(d, drag, at, grid);
            }
            if r.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                if let Some(next) = d.spatial.preview.take()
                    && &next != d.session.project()
                {
                    d.edit(Command::Replace(next), t);
                }
                d.spatial.drag = None;
            }
        } else if r.dragged() {
            let delta = r.drag_delta();
            if r.dragged_by(PointerButton::Middle) || ui.input(|i| i.modifiers.shift) {
                d.spatial.target +=
                    view.pan([delta.x / screen.height(), delta.y / screen.height()]);
            } else if r.dragged_by(PointerButton::Primary) {
                d.yaw -= delta.x * 0.01;
                d.pitch = (d.pitch + delta.y * 0.01).clamp(-PI / 2., PI / 2.);
            }
        }
        if (r.clicked() || r.secondary_clicked())
            && let Some(at) = at
            && (insert.is_none() || r.secondary_clicked())
        {
            let hit = s.pick(d, at);
            let shift = ui.input(|i| i.modifiers.shift);
            let tool = if r.secondary_clicked() {
                Tool::Select
            } else {
                d.tool
            };
            match (tool, hit) {
                (Tool::Node, _) => {
                    if let Some(pt) = s.work_plane(at, plane) {
                        d.add_node(snap(pt, grid).to_array(), t);
                    }
                }
                (Tool::Wire, Some(Hit::Pin(id))) => d.wire_hit(id, t),
                (Tool::Wire, _) => {
                    if let Some(first) = d.first
                        && d.spatial.bends.len() < 128
                        && let Some(pt) = s.route_point(d, first, at, grid)
                    {
                        d.spatial.bends.push(pt.to_array());
                    }
                }
                (Tool::Probe, Some(Hit::Pin(id))) => d.hit(id, t),
                (Tool::Probe, _) => {}
                (Tool::Delete, Some(Hit::Bend(id, i))) => {
                    let mut p = d.session.project().clone();
                    if let Some(pts) = p.layout.routes.get_mut(&id) {
                        pts.remove(i);
                    }
                    d.edit(Command::Replace(p), t);
                }
                (Tool::Delete, Some(Hit::Wire(id) | Hit::Part(id) | Hit::Pin(id))) => {
                    d.remove(id, t)
                }
                (_, Some(Hit::Part(id))) => {
                    if !(r.secondary_clicked() && d.spatial.selection.contains(&id)) {
                        d.pick_part(id, shift);
                    }
                }
                (_, Some(Hit::Pin(id) | Hit::Wire(id) | Hit::Bend(id, _))) => d.select(Some(id)),
                (_, None) if !r.secondary_clicked() && hovered.is_none() => d.select(None),
                _ => {}
            }
        }
        s.overlay(d, cursor, grid, t);
        d.visual_labels(&s.painter, |v| s.at(v), self_english);
        if d.logic.active {
            let p = d.session.project();
            for c in &p.circuit.components {
                for n in c.all_nodes() {
                    if let Some(at) = s.at(V3::from_array(p.layout.positions[&n])) {
                        d.logic.view.pin(&s.painter, n, at);
                    }
                }
                if let Some(at) = s.at(body_center(p, c)) {
                    d.logic.view.display(&s.painter, c.id, at);
                }
            }
        }
        r
    }
}
