//! Schematic coordinates in grid units. No camera or world-space data.
use super::*;
use std::collections::BTreeSet;
use voltspace_circuit::{Component, ComponentDefinition::*};
pub type Point = [f32; 2];
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pose {
    pub center: Point,
    pub turn: u8,
}
impl Pose {
    pub fn local(self, [x, y]: Point) -> Point {
        let [dx, dy] = match self.turn % 4 {
            0 => [x, y],
            1 => [-y, x],
            2 => [-x, -y],
            _ => [y, -x],
        };
        [self.center[0] + dx, self.center[1] + dy]
    }
    pub fn pin(self, i: usize, n: usize) -> Point {
        let rows = if i.is_multiple_of(2) {
            n.div_ceil(2)
        } else {
            n / 2
        };
        self.local([
            if i.is_multiple_of(2) { -6. } else { 6. },
            (i / 2) as f32 * 3. - (rows - 1) as f32 * 1.5,
        ])
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sheet {
    pub ansi: bool,
    pub parts: BTreeMap<Id, Pose>,
    /// Free nodes and explicit junction anchors. Other contacts follow their symbols.
    pub anchors: BTreeMap<Id, Point>,
    pub routes: BTreeMap<Id, Vec<Point>>,
    /// Each lane is still a separate Wire, grouped by the bus name.
    pub buses: BTreeMap<Id, String>,
}
impl Sheet {
    pub fn positions(&self, c: &Circuit) -> BTreeMap<Id, Point> {
        let mut positions = self.anchors.clone();
        for part in &c.components {
            if let Some(pose) = self.parts.get(&part.id) {
                for (i, n) in part.all_nodes().enumerate() {
                    positions
                        .entry(n)
                        .or_insert_with(|| pose.pin(i, part.terminals.len()));
                }
            }
        }
        positions
    }
    fn ordered(c: &Circuit, cfg: SimulationConfig) -> Result<Vec<&Component>> {
        let mut net = BTreeMap::new();
        for group in c.nets(cfg)? {
            for node in group.nodes {
                net.insert(node, group.id);
            }
        }
        let mut todo: Vec<_> = c.components.iter().collect();
        let mut order = vec![];
        let mut reached = BTreeSet::new();
        while !todo.is_empty() {
            let i = todo
                .iter()
                .position(|part| {
                    part.all_nodes()
                        .any(|id| net[&id] != net[&cfg.ground] && reached.contains(&net[&id]))
                })
                .or_else(|| {
                    todo.iter().position(|part| {
                        matches!(part.definition, VoltageSource | AcVoltage | CurrentSource)
                    })
                })
                .unwrap_or(0);
            let part = todo.remove(i);
            reached.extend(part.all_nodes().map(|n| net[&n]));
            order.push(part);
        }
        Ok(order)
    }
    pub fn arrange(c: &Circuit, cfg: SimulationConfig) -> Result<Self> {
        let mut s = Self::default();
        let parts = Self::ordered(c, cfg)?;
        // A supply and up to three series elements fit on the four sides of a loop.
        if (2..=4).contains(&parts.len())
            && parts.iter().all(|d| d.terminals.len() == 2)
            && matches!(
                parts[0].definition,
                VoltageSource | CurrentSource | AcVoltage
            )
        {
            let mut net = BTreeMap::new();
            for group in c.nets(cfg)? {
                for node in group.nodes {
                    net.insert(node, group.id);
                }
            }
            let mut cursor = net[&parts[0].nodes()[0]];
            let mut poses = vec![Pose {
                center: [-12., 0.],
                turn: 1,
            }];
            for (i, d) in parts.iter().skip(1).enumerate() {
                let [a, b] = d.nodes().map(|id| net[&id]);
                if a != cursor && b != cursor {
                    break;
                }
                let (center, turn) = match (parts.len(), i) {
                    (2, _) | (_, 1) => ([12., 0.], 1),
                    (_, 0) => ([0., -9.], 0),
                    _ => ([0., 9.], 2),
                };
                poses.push(Pose {
                    center,
                    turn: if cursor == a { turn } else { (turn + 2) % 4 },
                });
                cursor = if cursor == a { b } else { a };
            }
            if poses.len() == parts.len() && cursor == net[&parts[0].nodes()[1]] {
                for (d, pose) in parts.iter().zip(poses) {
                    s.parts.insert(d.id, pose);
                }
            }
        }
        if s.parts.is_empty() {
            let width = (parts.len() as f32).sqrt().ceil().max(1.) as usize;
            let height = parts.len().div_ceil(width);
            let pitch = parts
                .iter()
                .map(|c| c.terminals.len().div_ceil(2) * 3 + 6)
                .max()
                .unwrap_or(12)
                .max(12) as f32;
            for (i, part) in parts.into_iter().enumerate() {
                let center = [
                    ((i % width) as f32 - (width - 1) as f32 * 0.5) * 20.,
                    ((i / width) as f32 - (height - 1) as f32 * 0.5) * pitch,
                ];
                s.parts.insert(part.id, Pose { center, turn: 0 });
            }
        }
        s.sync(c);
        Ok(s)
    }
    pub fn sync(&mut self, c: &Circuit) {
        let exists = |id: &Id| c.wires.iter().any(|w| w.id == *id);
        self.routes.retain(|id, _| exists(id));
        self.buses.retain(|id, _| exists(id));
        self.anchors
            .retain(|id, _| c.nodes.iter().any(|n| n.id == *id));
        self.parts
            .retain(|id, _| c.components.iter().any(|d| d.id == *id));
        for part in &c.components {
            if !self.parts.contains_key(&part.id) {
                let center = self.vacant();
                self.parts.insert(part.id, Pose { center, turn: 0 });
            }
        }
        let positions = self.positions(c);
        for n in &c.nodes {
            if !positions.contains_key(&n.id) {
                self.anchors.insert(n.id, self.vacant());
            }
        }
    }
    fn vacant(&self) -> Point {
        for i in 0.. {
            let at = [[0., -20., 20., -40., 40.][i % 5], (i / 5) as f32 * 30.];
            if self
                .parts
                .values()
                .map(|p| &p.center)
                .chain(self.anchors.values())
                .all(|p| (p[0] - at[0]).abs() >= 16. || (p[1] - at[1]).abs() >= 15.)
            {
                return at;
            }
        }
        unreachable!()
    }
    pub fn shift(&mut self, c: &Circuit, ids: &[Id], [dx, dy]: Point) {
        let move_point = |p: &mut Point| {
            p[0] += dx;
            p[1] += dy;
        };
        let moved: BTreeSet<_> = c
            .components
            .iter()
            .filter(|d| ids.contains(&d.id))
            .flat_map(Component::all_nodes)
            .collect();
        for id in ids {
            if let Some(p) = self.parts.get_mut(id) {
                move_point(&mut p.center);
            }
            if let Some(a) = self.anchors.get_mut(id) {
                move_point(a);
            }
        }
        for w in &c.wires {
            if w.nodes.iter().all(|n| moved.contains(n))
                && let Some(path) = self.routes.get_mut(&w.id)
            {
                path.iter_mut().for_each(move_point);
            }
        }
    }
    pub(super) fn validate(&self, c: &Circuit) -> Result<()> {
        let valid = |p: &Point| p.iter().all(|v| v.abs() <= 1_000_000.);
        let wire = |id: &Id| c.wires.iter().any(|w| w.id == *id);
        if self.parts.len() != c.components.len()
            || c.components.iter().any(|d| !self.parts.contains_key(&d.id))
            || self
                .parts
                .values()
                .any(|p| !valid(&p.center) || p.turn >= 4)
            || self
                .anchors
                .iter()
                .any(|(id, p)| !valid(p) || !c.nodes.iter().any(|n| n.id == *id))
            || self.positions(c).len() != c.nodes.len()
            || self.routes.values().map(Vec::len).sum::<usize>() > 4096
            || self
                .routes
                .iter()
                .any(|(id, r)| !wire(id) || r.len() > 128 || !r.iter().all(valid))
            || self.buses.iter().any(|(id, s)| {
                !wire(id)
                    || s.is_empty()
                    || s.len() > 24
                    || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
        {
            return Err(Error::Invalid("schematic layout"));
        }
        Ok(())
    }
}
impl Project {
    pub fn schematic(&self) -> Result<Sheet> {
        match &self.layout.sheet {
            Some(s) => Ok((**s).clone()),
            None => Sheet::arrange(&self.circuit, self.simulation),
        }
    }
    pub fn set_sheet(&mut self, sheet: Sheet) {
        self.version = self.version.max(4);
        self.layout.sheet = Some(Box::new(sheet));
    }
    pub fn sync_sheet(&mut self) {
        if let Some(s) = &mut self.layout.sheet {
            s.sync(&self.circuit);
        }
    }
}
