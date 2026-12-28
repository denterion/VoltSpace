//! Scene edits operate on a draft. Commit once via Session::execute(Command::Replace).
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use voltspace_circuit::ComponentDefinition as Kind;

pub type Point = [f32; 3];
fn name(p: &Project, prefix: &str) -> String {
    (1..)
        .map(|i| format!("{prefix}{i}"))
        .find(|s| {
            !p.circuit
                .nodes
                .iter()
                .any(|n| s.eq_ignore_ascii_case(&n.name))
                && !p
                    .circuit
                    .components
                    .iter()
                    .any(|n| s.eq_ignore_ascii_case(&n.name))
        })
        .unwrap()
}
fn pin(p: &mut Project, at: Point) -> Id {
    let id = Id::new_v4();
    p.circuit.nodes.push(ElectricalNode {
        id,
        name: name(p, "N"),
    });
    p.layout.positions.insert(id, at);
    p.layout.pins.push(id);
    id
}
fn add(p: &mut Project, kind: Kind, ends: [Id; 2], value: f64) -> Id {
    let prefix = match kind {
        Kind::Resistor => "R",
        Kind::VoltageSource => "V",
        Kind::CurrentSource => "I",
        Kind::Capacitor => "C",
        Kind::Led => "D",
        _ => "U",
    };
    let c = voltspace_components::make(kind, name(p, prefix), ends, value);
    let id = c.id;
    p.circuit.components.push(c);
    p.sync_sheet();
    id
}
pub fn place(p: &mut Project, kind: Kind, center: Point, value: f64) -> Id {
    let ends = [-1., 1.].map(|s| pin(p, [center[0] + s, center[1], center[2]]));
    add(p, kind, ends, value)
}
pub fn place_spec(p: &mut Project, spec: &voltspace_components::Spec, center: Point) -> Id {
    let n = spec.pins.len();
    let rows = n.div_ceil(2);
    let nodes = (0..n)
        .map(|i| {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let count = if i % 2 == 0 { rows } else { n / 2 };
            let y = (i / 2) as f32 - (count - 1) as f32 * 0.5;
            pin(p, [center[0] + side, center[1] + y * 0.64, center[2]])
        })
        .collect();
    let part = voltspace_components::instantiate(spec, name(p, &spec.prefix), nodes);
    let id = part.id;
    p.circuit.components.push(part);
    p.sync_sheet();
    id
}
pub fn connect(p: &mut Project, nodes: [Id; 2], bends: Vec<Point>) -> Id {
    let id = Id::new_v4();
    p.circuit.wires.push(Wire { id, nodes });
    if !bends.is_empty() {
        p.layout.routes.insert(id, bends);
    }
    id
}
/// Explicitly promote one bend to an electrical node; the first segment retains its id.
pub fn junction(p: &mut Project, wire: Id, index: usize) -> Result<Id> {
    let pts = p.layout.routes.get(&wire).ok_or(Error::Invalid("route"))?;
    let at = *pts.get(index).ok_or(Error::Invalid("bend"))?;
    let left = pts[..index].to_vec();
    let right = pts[index + 1..].to_vec();
    let id = Id::new_v4();
    let label = name(p, "J");
    let w = p
        .circuit
        .wires
        .iter_mut()
        .find(|w| w.id == wire)
        .ok_or(Error::Invalid("wire"))?;
    let end = std::mem::replace(&mut w.nodes[1], id);
    p.circuit.nodes.push(ElectricalNode { id, name: label });
    p.layout.positions.insert(id, at);
    if left.is_empty() {
        p.layout.routes.remove(&wire);
    } else {
        p.layout.routes.insert(wire, left);
    }
    let split = connect(p, [id, end], right);
    if let Some(sheet) = &mut p.layout.sheet {
        let map = sheet.positions(&p.circuit);
        let a = p.circuit.wires.iter().find(|w| w.id == wire).unwrap().nodes[0];
        let path = sheet.routes.remove(&wire).unwrap_or_default();
        let mid = path.len() / 2;
        let left = if mid == 0 { map[&a] } else { path[mid - 1] };
        let right = path.get(mid).copied().unwrap_or(map[&end]);
        let at = if left[0] != right[0] {
            [(left[0] + right[0]) / 2., left[1]]
        } else {
            [left[0], (left[1] + right[1]) / 2.]
        };
        sheet.anchors.insert(id, at);
        sheet.routes.insert(wire, path[..mid].to_vec());
        sheet.routes.insert(split, path[mid..].to_vec());
    }
    Ok(id)
}
pub fn ungroup(p: &mut Project, ids: &[Id]) {
    p.layout
        .groups
        .retain(|_, g| !g.iter().any(|id| ids.contains(id)));
}
pub fn group(p: &mut Project, ids: &[Id]) {
    if ids.len() > 1 {
        ungroup(p, ids);
        p.layout.groups.insert(Id::new_v4(), ids.to_vec());
    }
}
pub fn remove(p: &mut Project, ids: &[Id]) {
    p.circuit.components.retain(|c| !ids.contains(&c.id));
    if let Some(b) = &mut p.layout.board {
        b.parts.retain(|id, _| !ids.contains(id));
    }
    let unused: BTreeSet<_> = p
        .layout
        .pins
        .iter()
        .copied()
        .filter(|n| {
            !p.circuit
                .components
                .iter()
                .any(|c| c.all_nodes().any(|id| id == *n))
        })
        .collect();
    p.circuit
        .wires
        .retain(|w| !ids.contains(&w.id) && !w.nodes.iter().any(|n| unused.contains(n)));
    p.layout
        .routes
        .retain(|id, _| p.circuit.wires.iter().any(|w| w.id == *id));
    p.layout.pins.retain(|n| !unused.contains(n));
    p.layout.positions.retain(|n, _| !unused.contains(n));
    p.circuit.nodes.retain(|n| !unused.contains(&n.id));
    p.layout.groups.retain(|_, g| {
        g.retain(|i| !ids.contains(i));
        g.len() > 1
    });
    p.sync_sheet();
}
pub fn nodes(p: &Project, ids: &[Id]) -> BTreeSet<Id> {
    p.circuit
        .components
        .iter()
        .filter(|c| ids.contains(&c.id))
        .flat_map(Component::all_nodes)
        .chain(
            ids.iter()
                .copied()
                .filter(|n| p.layout.positions.contains_key(n)),
        )
        .collect()
}
pub fn transform(p: &mut Project, ids: &[Id], map: impl Fn(Point) -> Point) {
    let moved = nodes(p, ids);
    for id in &moved {
        if let Some(at) = p.layout.positions.get_mut(id) {
            *at = map(*at);
        }
    }
    for w in &p.circuit.wires {
        if w.nodes.iter().all(|n| moved.contains(n))
            && let Some(route) = p.layout.routes.get_mut(&w.id)
        {
            for point in route {
                *point = map(*point);
            }
        }
    }
}
/// Copy only internal connections. Never reuse source ids, even across documents.
pub fn paste(p: &mut Project, src: &Project, ids: &[Id], offset: Point) -> Vec<Id> {
    let shift = |at: Point| std::array::from_fn(|i| at[i] + offset[i]);
    let terminals = nodes(src, ids);
    // Keep intermediate junctions along internal connections, prune dangling external leads.
    let mut internal = terminals.clone();
    let mut adjacency = BTreeMap::<Id, Vec<Id>>::new();
    for w in &src.circuit.wires {
        let [a, b] = w.nodes;
        adjacency.entry(a).or_default().push(b);
        adjacency.entry(b).or_default().push(a);
    }
    let mut todo: Vec<_> = internal.iter().copied().collect();
    while let Some(node) = todo.pop() {
        for n in adjacency.get(&node).into_iter().flatten() {
            if !terminals.contains(n)
                && src
                    .circuit
                    .components
                    .iter()
                    .any(|d| d.all_nodes().any(|id| id == *n))
            {
                continue;
            }
            if internal.insert(*n) {
                todo.push(*n);
            }
        }
    }
    loop {
        let before = internal.clone();
        internal.retain(|n| {
            terminals.contains(n)
                || adjacency[n].iter().filter(|a| before.contains(*a)).count() >= 2
        });
        if internal == before {
            break;
        }
    }
    let junctions: Vec<_> = internal.difference(&terminals).copied().collect();
    let pins: BTreeMap<_, _> = internal
        .into_iter()
        .map(|n| (n, pin(p, shift(src.layout.positions[&n]))))
        .collect();
    for n in junctions {
        p.layout.pins.retain(|i| *i != pins[&n]);
    }
    let mut wires = BTreeMap::new();
    let mut parts = BTreeMap::new();
    for c in &src.circuit.components {
        if ids.contains(&c.id) {
            let mut clone = c.clone();
            let id = Id::new_v4();
            clone.id = id;
            clone.name = name(p, &voltspace_components::spec(c).prefix);
            for terminal in &mut clone.terminals {
                terminal.id = Id::new_v4();
                terminal.node = pins[&terminal.node];
            }
            p.circuit.components.push(clone);
            parts.insert(c.id, id);
        }
    }
    for w in &src.circuit.wires {
        if let [Some(a), Some(b)] = w.nodes.map(|n| pins.get(&n)) {
            let path = src
                .layout
                .routes
                .get(&w.id)
                .into_iter()
                .flatten()
                .copied()
                .map(shift)
                .collect();
            wires.insert(w.id, connect(p, [*a, *b], path));
        }
    }
    for g in src.layout.groups.values() {
        if g.iter().all(|id| parts.contains_key(id)) {
            group(p, &g.iter().map(|id| parts[id]).collect::<Vec<_>>());
        }
    }
    if let Some(old) = &src.layout.sheet {
        if p.layout.sheet.is_none() {
            p.set_sheet(Default::default());
        }
        let sheet = p.layout.sheet.as_mut().unwrap();
        let delta = [offset[0] * 8., offset[1] * 8.];
        let translate = |[x, y]: [f32; 2]| [x + delta[0], y + delta[1]];
        for (src, id) in &parts {
            let mut pose = old.parts[src];
            pose.center = translate(pose.center);
            sheet.parts.insert(*id, pose);
        }
        for (src, id) in pins {
            if let Some(at) = old.anchors.get(&src) {
                sheet.anchors.insert(id, translate(*at));
            }
        }
        for (src, id) in wires {
            if let Some(path) = old.routes.get(&src) {
                sheet
                    .routes
                    .insert(id, path.iter().copied().map(translate).collect());
            }
            if let Some(name) = old.buses.get(&src) {
                sheet.buses.insert(id, name.clone());
            }
        }
    }
    p.sync_sheet();
    parts.into_values().collect()
}
