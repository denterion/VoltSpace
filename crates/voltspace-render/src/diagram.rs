//! A single set of diagram primitives for the canvas and both file formats.
use super::schematic::quantity;
use bevy_egui::egui::*;
use std::collections::{BTreeMap, BTreeSet};
use voltspace_circuit::{Component, ComponentDefinition::*, ElectricalNode};
use voltspace_core::{Id as Object, SimulationResult};
use voltspace_project::{
    Project,
    sheet::{Pose, Sheet},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Ink {
    Symbol,
    Wire,
    Bus,
    Label,
    Value,
    Background,
}
pub enum Mark {
    Stroke(Vec<Pos2>, f32),
    Dot(Pos2, f32),
    Text(Pos2, String, f32),
}
pub struct Primitive {
    pub owner: Object,
    pub ink: Ink,
    pub mark: Mark,
}
pub struct Diagram {
    pub marks: Vec<Primitive>,
    pub ports: Vec<(Object, Pos2)>,
    pub bodies: Vec<(Object, Rect)>,
    pub paths: BTreeMap<Object, Vec<Pos2>>,
    pub bounds: Rect,
}
/// Half-size in the local, unrotated sheet frame. Shared with wire routing.
pub fn symbol_half_size(terminals: usize) -> [f32; 2] {
    if terminals > 2 {
        [3.8, (terminals.div_ceil(2) as f32 * 1.5).max(2.4)]
    } else {
        [2.7, 1.65]
    }
}
const LABEL_HEIGHT: f32 = 1.08;

fn text_bounds(at: Pos2, text: &str, height: f32) -> Rect {
    Rect::from_center_size(
        at,
        vec2(text.chars().count() as f32 * height * 0.64, height * 1.3),
    )
}

fn captions(c: &Component, pose: Pose) -> [(Pos2, String); 2] {
    let spec = voltspace_components::spec(c);
    let center = Pos2::from(pose.center);
    let half = symbol_half_size(c.terminals.len())[1];
    let (name, value) = if pose.turn.is_multiple_of(2) {
        (vec2(0., -half - 1.2), vec2(0., half + 1.2))
    } else {
        (vec2(half + 3.4, -0.75), vec2(half + 3.4, 0.75))
    };
    let description = if spec.instrument.is_some_and(|m| !m.kind.source()) {
        spec.pins.join(" ")
    } else {
        quantity(c.parameter.value_si, &spec.unit)
    };
    [
        (center + name, c.name.clone()),
        (center + value, description),
    ]
}

/// Sheet-space estimates shared with diagram fitting, independent of zoom.
pub fn caption_bounds(c: &Component, pose: Pose) -> [Rect; 2] {
    captions(c, pose).map(|(at, text)| text_bounds(at, &text, LABEL_HEIGHT))
}
pub fn orthogonal(points: impl IntoIterator<Item = Pos2>) -> Vec<Pos2> {
    let mut result: Vec<Pos2> = vec![];
    for p in points {
        if let Some(&last) = result.last() {
            if last == p {
                continue;
            }
            if last.x != p.x && last.y != p.y {
                result.push(pos2(p.x, last.y));
            }
        }
        result.push(p);
    }
    result
}
/// Expand implicit elbows exactly as on the sheet. Buses use separate lanes.
pub fn wire_path(s: &Sheet, id: Object, a: Pos2, b: Pos2) -> Vec<Pos2> {
    let bends = s
        .routes
        .get(&id)
        .into_iter()
        .flatten()
        .copied()
        .map(Pos2::from);
    orthogonal(std::iter::once(a).chain(bends).chain([b]))
}

pub fn node_label_bounds(at: Pos2, name: &str) -> Rect {
    text_bounds(at, name, LABEL_HEIGHT)
}

/// Resolve shared pins using the first owning component in circuit order.
pub fn node_labels<'a>(
    project: &'a Project,
    s: &'a Sheet,
) -> impl Fn(&ElectricalNode, Pos2) -> Option<Pos2> + 'a {
    let pins: BTreeSet<_> = project.layout.pins.iter().copied().collect();
    let mut vertical = BTreeMap::new();
    for part in &project.circuit.components {
        let rotated = s.parts[&part.id].turn % 2 == 1;
        for id in part.all_nodes() {
            vertical.entry(id).or_insert(rotated);
        }
    }
    move |n, at| {
        let id = n.id;
        let offset = if id == project.simulation.ground {
            vec2(0., 3.1)
        } else if pins.contains(&id)
            && !s.anchors.contains_key(&id)
            && n.name
                .strip_prefix('N')
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        } else if vertical.get(&id) == Some(&true) {
            vec2(if at.x < 0. { -3. } else { 3. }, 0.3)
        } else {
            vec2(0., -1.25)
        };
        Some(at + offset)
    }
}

pub fn closest(path: &[Pos2], p: Pos2) -> Option<(usize, Pos2)> {
    path.windows(2)
        .enumerate()
        .map(|(i, w)| {
            let v = nalgebra::Vector2::new(w[1].x - w[0].x, w[1].y - w[0].y);
            let to = nalgebra::Vector2::new(p.x - w[0].x, p.y - w[0].y);
            let fraction = (v.dot(&to) / v.norm_squared().max(f32::EPSILON)).clamp(0., 1.);
            (i, w[0] + (w[1] - w[0]) * fraction)
        })
        .min_by(|a, b| a.1.distance_sq(p).total_cmp(&b.1.distance_sq(p)))
}
impl Diagram {
    fn add(&mut self, owner: Object, ink: Ink, mark: Mark) {
        match &mark {
            Mark::Stroke(pts, _) => {
                for &p in pts {
                    self.bounds.extend_with(p);
                }
            }
            Mark::Dot(p, _) => self.bounds.extend_with(*p),
            Mark::Text(p, s, h) => self.bounds = self.bounds.union(text_bounds(*p, s, *h)),
        }
        self.marks.push(Primitive { owner, ink, mark });
    }
    fn label(&mut self, id: Object, at: Pos2, s: String, ink: Ink) {
        self.add(id, ink, Mark::Text(at, s, LABEL_HEIGHT));
    }
    pub fn new(project: &Project, s: &Sheet, result: Option<&SimulationResult>) -> Self {
        let mut d = Self {
            marks: vec![],
            ports: vec![],
            bodies: vec![],
            paths: BTreeMap::new(),
            bounds: Rect::NOTHING,
        };
        let c = &project.circuit;
        let positions = s.positions(c);
        let mut buses = BTreeMap::<&str, Vec<Object>>::new();
        for w in &c.wires {
            if let Some(name) = s.buses.get(&w.id) {
                buses.entry(name).or_default().push(w.id);
            }
        }
        let baseline = positions.values().map(|p| p[1]).fold(0., f32::max) + 6.;
        let mut lane_y = baseline;
        let mut lanes = BTreeMap::new();
        for (name, ids) in buses {
            let left = positions.values().map(|p| p[0]).fold(0., f32::min) - 4.;
            for (i, id) in ids.into_iter().enumerate() {
                lanes.insert(id, (lane_y, left));
                d.label(
                    id,
                    pos2(left - 4., lane_y),
                    format!("{name}[{i}]"),
                    Ink::Bus,
                );
                lane_y += 1.7;
            }
            lane_y += 2.;
        }
        let mut degree = BTreeMap::<Object, usize>::new();
        for w in &c.wires {
            for id in w.nodes {
                *degree.entry(id).or_default() += 1;
            }
            let [a, b] = w.nodes.map(|n| Pos2::from(positions[&n]));
            let (path, ink) = if let Some(&(y, left)) = lanes.get(&w.id) {
                let x = if a.x == b.x { b.x + 2. } else { b.x };
                let start = pos2(a.x, y);
                d.add(
                    w.id,
                    Ink::Bus,
                    Mark::Stroke(vec![pos2(left, y), pos2(a.x.min(x), y)], 0.22),
                );
                (
                    orthogonal([a, start, pos2(x, y), pos2(x, b.y), b]),
                    Ink::Bus,
                )
            } else {
                (wire_path(s, w.id, a, b), Ink::Wire)
            };
            d.add(w.id, Ink::Background, Mark::Stroke(path.clone(), 0.55));
            d.add(w.id, ink, Mark::Stroke(path.clone(), 0.18));
            d.paths.insert(w.id, path);
        }
        for part in &c.components {
            let pose = s.parts[&part.id];
            for (i, node) in part.all_nodes().enumerate() {
                *degree.entry(node).or_default() += 1;
                let tip = Pos2::from(pose.pin(i, part.terminals.len()));
                let at = Pos2::from(positions[&node]);
                if at != tip {
                    let path = if pose.turn.is_multiple_of(2) {
                        orthogonal([tip, at])
                    } else {
                        orthogonal([at, tip])
                    };
                    d.add(node, Ink::Wire, Mark::Stroke(path, 0.17));
                }
                d.ports.push((node, tip));
            }
        }
        for part in &c.components {
            d.symbol(part, s.parts[&part.id], s.ansi);
        }
        let label_position = node_labels(project, s);
        for n in &c.nodes {
            let id = n.id;
            let at = Pos2::from(positions[&id]);
            d.ports.push((id, at));
            let count = degree.get(&id).copied().unwrap_or(0);
            let ground = id == project.simulation.ground;
            d.add(
                id,
                Ink::Wire,
                Mark::Dot(at, if count >= 3 { 0.39 } else { 0.29 }),
            );
            if count <= 1 && !ground {
                d.add(id, Ink::Background, Mark::Dot(at, 0.17));
            }
            if ground {
                d.add(
                    id,
                    Ink::Symbol,
                    Mark::Stroke(vec![at, at + vec2(0., 1.2)], 0.16),
                );
                for k in 0..3 {
                    let h = 1.2 + k as f32 * 0.38;
                    let w = 1.1 - k as f32 * 0.35;
                    d.add(
                        id,
                        Ink::Symbol,
                        Mark::Stroke(vec![at + vec2(-w, h), at + vec2(w, h)], 0.16),
                    );
                }
            }
            if let Some(label_at) = label_position(n, at) {
                d.label(id, label_at, n.name.clone(), Ink::Label);
                if let Some(v) = result.and_then(|r| r.volts.get(&id)) {
                    d.label(
                        id,
                        label_at + vec2(0., if ground { 1.3 } else { -1.3 }),
                        quantity(*v, "V"),
                        Ink::Value,
                    );
                }
            }
        }
        d
    }
    fn symbol(&mut self, c: &Component, pose: Pose, ansi: bool) {
        let id = c.id;
        let spec = voltspace_components::spec(c);
        let at = |x, y| Pos2::from(pose.local([x, y]));
        let center = at(0., 0.);
        let count = c.terminals.len();
        let multi = count > 2;
        let [body, half] = symbol_half_size(count);
        self.bodies
            .push((id, Rect::from_two_pos(at(-body, -half), at(body, half))));
        let mut stroke = |pts: &[[f32; 2]]| {
            self.add(
                id,
                Ink::Symbol,
                Mark::Stroke(
                    pts.iter().map(|p| Pos2::from(pose.local(*p))).collect(),
                    0.17,
                ),
            );
        };
        let rect = |w: f32, h: f32| [[-w, -h], [w, -h], [w, h], [-w, h], [-w, -h]];
        if multi {
            stroke(&rect(body, half));
            for i in 0..count {
                let sign = if i.is_multiple_of(2) { -1. } else { 1. };
                let rows = if sign < 0. {
                    count.div_ceil(2)
                } else {
                    count / 2
                };
                let y = (i / 2) as f32 * 3. - (rows - 1) as f32 * 1.5;
                stroke(&[[sign * 6., y], [sign * body, y]]);
            }
            self.label(id, center, spec.symbol.clone(), Ink::Symbol);
            for (i, pin) in spec.pins.iter().enumerate() {
                let p = Pos2::from(pose.pin(i, count));
                self.add(
                    id,
                    Ink::Label,
                    Mark::Text(
                        p + at(if i.is_multiple_of(2) { 1.2 } else { -1.2 }, -0.65).to_vec2()
                            - center.to_vec2(),
                        pin.clone(),
                        0.83,
                    ),
                );
            }
        } else {
            let w = match c.definition {
                Resistor => 2.3,
                Capacitor => 0.36,
                Diode | Led | Shockley => 1.15,
                VoltageSource | AcVoltage | CurrentSource => 1.65,
                Switch | IdealSwitch => 1.5,
                Inductor => 2.4,
                _ => 2.2,
            };
            stroke(&[[-6., 0.], [-w, 0.]]);
            stroke(&[[w, 0.], [6., 0.]]);
            match c.definition {
                Resistor => {
                    if ansi {
                        stroke(&[
                            [-w, 0.],
                            [-2., -0.9],
                            [-1.2, 0.9],
                            [-0.4, -0.9],
                            [0.4, 0.9],
                            [1.2, -0.9],
                            [2., 0.9],
                            [w, 0.],
                        ]);
                    } else {
                        stroke(&rect(w, 0.78));
                    }
                    if spec.id == "vs.rheostat" {
                        stroke(&[[-1.6, 1.6], [1.6, -1.6], [0.95, -1.48]]);
                        stroke(&[[1.6, -1.6], [1.48, -0.95]]);
                    }
                }
                Capacitor => {
                    for x in [-w, w] {
                        stroke(&[[x, -1.4], [x, 1.4]]);
                    }
                    if spec.pins[0] == "+" {
                        self.label(id, at(-1.35, -0.95), "+".into(), Ink::Symbol);
                    }
                }
                Diode | Led | Shockley => {
                    stroke(&[[-w, -1.28], [w, 0.], [-w, 1.28], [-w, -1.28]]);
                    stroke(&[[w, -1.28], [w, 1.28]]);
                    if c.definition == Led {
                        for x in [0., 1.] {
                            stroke(&[[x, -1.], [x + 0.9, -1.9], [x + 0.4, -1.86]]);
                            stroke(&[[x + 0.9, -1.9], [x + 0.86, -1.4]]);
                        }
                    }
                }
                Switch | IdealSwitch => {
                    stroke(&[
                        [-w, 0.],
                        [w, if c.parameter.value_si == 0. { -1.5 } else { 0. }],
                    ]);
                    for x in [-w, w] {
                        self.add(id, Ink::Symbol, Mark::Dot(at(x, 0.), 0.23));
                    }
                }
                Inductor => {
                    let points: Vec<_> = (0..=48)
                        .map(|i| {
                            [
                                -w + 0.1 * i as f32,
                                -(i as f32 * std::f32::consts::PI / 12.).sin().abs() * 0.92,
                            ]
                        })
                        .collect();
                    stroke(&points);
                }
                VoltageSource | AcVoltage | CurrentSource => {
                    let circle: Vec<_> = (0..=48)
                        .map(|i| {
                            let a = i as f32 * std::f32::consts::TAU / 48.;
                            [w * a.cos(), w * a.sin()]
                        })
                        .collect();
                    stroke(&circle);
                    match c.definition {
                        CurrentSource => {
                            stroke(&[[-1., 0.], [1., 0.], [0.4, -0.45]]);
                            stroke(&[[1., 0.], [0.4, 0.45]]);
                        }
                        AcVoltage => {
                            let points: Vec<_> = (0..=24)
                                .map(|i| {
                                    [
                                        -1.2 + 0.1 * i as f32,
                                        -(i as f32 * std::f32::consts::TAU / 24.).sin() * 0.57,
                                    ]
                                })
                                .collect();
                            stroke(&points);
                        }
                        _ => {
                            self.label(id, at(-0.75, 0.), "+".into(), Ink::Symbol);
                            self.label(id, at(0.75, 0.), "−".into(), Ink::Symbol);
                        }
                    }
                }
                _ => {
                    stroke(&rect(w, 1.35));
                    self.label(id, center, spec.symbol.clone(), Ink::Symbol);
                }
            }
        }
        let [(name_at, name), (value_at, value)] = captions(c, pose);
        self.label(id, name_at, name, Ink::Label);
        self.label(id, value_at, value, Ink::Value);
    }
}
