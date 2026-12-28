//! Instantaneous power, passive sign convention.
pub mod em;
pub mod thermal;
use voltspace_core::PhysicalState;
pub fn dc_state(voltage: f64, current: f64) -> PhysicalState {
    PhysicalState {
        voltage,
        current,
        watts: voltage * current,
    }
}

use std::collections::BTreeMap;
use voltspace_circuit::{
    Circuit, Component,
    ComponentDefinition::*,
    meter::{Kind, Range},
};
use voltspace_core::{Id, SimulationResult};

/// Port currents are positive into the device. Only bridge wires have unique currents.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub volts: BTreeMap<Id, f64>,
    pub wires: BTreeMap<Id, f64>,
    pub parts: BTreeMap<Id, Reading>,
    pub absorbed: f64,
    pub delivered: f64,
    pub balance: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub currents: Vec<f64>,
    pub voltage: f64,
    pub watts: f64,
    pub overload: bool,
    pub brightness: f32,
    pub charge: Option<f64>,
    pub omega: Option<f64>,
    pub on: Option<bool>,
}
fn reading(c: &Component, s: &SimulationResult) -> Option<Reading> {
    let pins: Vec<_> = c.all_nodes().collect();
    let mut i = vec![0.; pins.len()];
    let v = |a: usize, b: usize| Some(s.volts.get(&pins[a])? - s.volts.get(&pins[b])?);
    let mut port = |a: usize, b: usize, x: f64| {
        i[a] += x;
        i[b] -= x;
    };
    let mut watts = 0.;
    if let Some(m) = c.meter() {
        let mut load = |a, b| {
            if let Some(u) = v(a, b)
                && !m.ideal
            {
                let x = u / m.input;
                port(a, b, x);
                watts += u * x;
            }
        };
        if matches!(m.kind, Kind::Scope2 | Kind::Scope4 | Kind::Logic) {
            for j in 2..pins.len() {
                load(j, 1)
            }
        }
        if m.kind == Kind::Wattmeter {
            load(2, 3)
        }
        if !m.kind.source()
            && m.kind != Kind::Wattmeter
            && !matches!(m.range, Range::Adc | Range::Aac)
        {
            load(0, 1)
        }
        if let Some(u) = v(0, 1)
            && (m.kind.source()
                || m.kind == Kind::Wattmeter
                || matches!(m.range, Range::Adc | Range::Aac)
                || m.inject())
        {
            let x = *s.amperes.get(&c.id)? * if m.inject() { -1. } else { 1. };
            port(0, 1, x);
            watts += u * x;
        }
    } else {
        let pairs: &[(usize, usize)] = match c.definition {
            Potentiometer => &[(0, 2), (2, 1)],
            Spdt => &[(0, 1), (0, 2)],
            Npn | Pnp => &[(0, 1), (2, 1)],
            CoilRelay => &[(0, 1), (2, 3), (2, 4)],
            _ => &[(0, 1)],
        };
        let states = s.branches.get(&c.id)?;
        if states.len() != pairs.len() {
            return None;
        }
        for (&(a, b), st) in pairs.iter().zip(states) {
            port(a, b, st.current);
            watts += st.watts;
        }
    }
    let voltage = v(0, 1)?;
    let value = c.parameter.value_si;
    let mut r = Reading {
        voltage,
        watts,
        currents: i,
        ..Default::default()
    };
    if let Some(spec) = &c.spec {
        let [u_max, i_max, p_max] = spec.limits;
        r.overload = voltage.abs() > u_max
            || r.currents.iter().any(|a| a.abs() > i_max)
            || watts > p_max
            || s.branches
                .get(&c.id)
                .is_some_and(|states| states.iter().any(|p| p.voltage.abs() > u_max));
    }
    match c.definition {
        Capacitor => r.charge = Some(value * voltage),
        DcMotor => r.omega = Some(3. * (value / 0.8) * r.currents[0] / 0.02),
        HotLamp => r.brightness = (watts / 1.8).clamp(0., 1.) as f32,
        Led => {
            r.brightness = ((r.currents[0] - voltage * 1e-10).max(0.)
                / c.spec.as_ref().map_or(0.02, |s| s.limits[1]))
            .min(1.) as f32
        }
        CoilRelay => r.on = Some(voltage.abs() >= 0.8 * value),
        Switch | IdealSwitch | Spdt => r.on = Some(value == 1.),
        Indicator => r.on = Some(voltage >= value),
        And | Or | Not | Nand | Nor | Xor => r.on = Some(voltage >= 0.5 * value),
        _ => {}
    }
    Some(r)
}
struct Graph {
    edges: Vec<Vec<(usize, Id, f64)>>,
    seen: Vec<usize>,
    net: Vec<f64>,
    clock: usize,
}
impl Graph {
    // Low-link cut test by edge ID handles parallel wires and loops. Depth <= 256 nodes.
    fn walk(&mut self, a: usize, parent: Option<Id>, out: &mut BTreeMap<Id, f64>) -> (usize, f64) {
        self.clock += 1;
        self.seen[a] = self.clock;
        let mut low = self.clock;
        let mut sum = self.net[a];
        for j in 0..self.edges[a].len() {
            let (b, key, sign) = self.edges[a][j];
            if Some(key) == parent {
                continue;
            }
            if self.seen[b] != 0 {
                low = low.min(self.seen[b]);
                continue;
            }
            let (child, total) = self.walk(b, Some(key), out);
            if child > self.seen[a] {
                out.insert(key, sign * total);
            }
            low = low.min(child);
            sum += total;
        }
        (low, sum)
    }
}
pub fn snapshot(c: &Circuit, s: &SimulationResult) -> Snapshot {
    let mut out = Snapshot {
        balance: s.power_balance_w,
        ..Default::default()
    };
    let indices: BTreeMap<_, _> = c.nodes.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
    let n = indices.len();
    let mut g = Graph {
        edges: vec![vec![]; n],
        seen: vec![0; n],
        net: vec![0.; n],
        clock: 0,
    };
    for node in &c.nodes {
        if let Some(&v) = s.volts.get(&node.id) {
            out.volts.insert(node.id, v);
        }
    }
    for part in &c.components {
        if let Some(r) = reading(part, s) {
            for (id, &x) in part.all_nodes().zip(&r.currents) {
                g.net[indices[&id]] += x;
            }
            out.parts.insert(part.id, r);
        } else if part.meter().is_some() {
            // A shared COM can serve CH2 even with CH1 open.
            if let Some(m) = part.meter()
                && !m.ideal
            {
                let pins: Vec<_> = part.all_nodes().collect();
                let mut input = |a: usize, b: usize| {
                    if let (Some(u), Some(v)) = (s.volts.get(&pins[a]), s.volts.get(&pins[b])) {
                        let x = (u - v) / m.input;
                        g.net[indices[&pins[a]]] += x;
                        g.net[indices[&pins[b]]] -= x;
                    }
                };
                match m.kind {
                    Kind::Scope2 | Kind::Scope4 | Kind::Logic => {
                        for j in 2..pins.len() {
                            input(j, 1)
                        }
                    }
                    Kind::Wattmeter => input(2, 3),
                    _ => {}
                }
            }
        }
    }
    for p in s.branches.values().flatten() {
        out.absorbed += p.watts.max(0.);
        out.delivered += (-p.watts).max(0.);
    }
    for w in &c.wires {
        let [a, b] = w.nodes.map(|node| indices[&node]);
        g.edges[a].push((b, w.id, 1.));
        g.edges[b].push((a, w.id, -1.));
    }
    for j in 0..n {
        if g.seen[j] == 0 {
            g.walk(j, None, &mut out.wires);
        }
    }
    out
}
