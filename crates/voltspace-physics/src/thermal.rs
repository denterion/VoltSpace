//! Quasi-static DC coupling. Temperatures in °C, differences in K, all other quantities SI.
use std::collections::BTreeMap;
use voltspace_circuit::{Circuit, Component, ComponentDefinition::*};
use voltspace_components::spec;
use voltspace_core::{Error, Id, Result, SimulationConfig, SimulationResult};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub capacity: f64,
    pub resistance: f64,
    /// Fraction/K for resistors, V/K for forward knees.
    pub slope: f64,
    pub max_c: Option<f64>,
    pub open_c: Option<f64>,
    pub overload_seconds: Option<f64>,
    /// Homogeneous cuboid (metres), conductivity W/(m K).
    pub block: Option<([f64; 3], f64)>,
}
#[derive(Clone, Debug)]
pub struct Body {
    pub profile: Profile,
    pub cells: Vec<f64>,
    pub failed: Option<(&'static str, f64)>,
    pub warnings: Vec<&'static str>,
    pub i2t: f64,
    stress: f64,
}
impl Body {
    pub fn mean(&self) -> f64 {
        self.cells.iter().sum::<f64>() / self.cells.len() as f64
    }
    pub fn peak(&self) -> f64 {
        self.cells.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    }
    pub fn new(c: &Component, ambient: f64) -> Option<Self> {
        // Illustrative package parameters. No assumed destruction temperatures.
        let (capacity, resistance, slope) = match c.definition {
            Resistor if spec(c).id == "vs.fuse" => (0.25, 85., 0.),
            Resistor => (0.05, 250., 0.0001),
            Led => (0.035, 300., -0.002),
            Shockley | Diode => (0.04, 160., -0.002),
            HotLamp => (0.2, 110., 0.),
            CoilRelay => (3., 65., 0.),
            Npn | Pnp => (0.08, 200., 0.),
            _ => return None,
        };
        Some(Self {
            profile: Profile {
                capacity,
                resistance,
                slope,
                max_c: None,
                open_c: None,
                overload_seconds: None,
                block: None,
            },
            cells: vec![ambient],
            failed: None,
            warnings: vec![],
            i2t: 0.,
            stress: 0.,
        })
    }
}
#[derive(Clone, Debug)]
pub struct Experiment {
    pub ambient: f64,
    pub suppress_dc: bool,
    pub time: f64,
    pub parts: BTreeMap<Id, Body>,
    /// Explicit reciprocal thermal contacts, W/K.
    pub links: BTreeMap<(Id, Id), f64>,
}
#[derive(Default)]
struct Network {
    rows: Vec<Vec<(usize, f64)>>,
    diag: Vec<f64>,
    rhs: Vec<f64>,
    temp: Vec<f64>,
}
impl Network {
    fn couple(&mut self, a: usize, b: usize, g: f64) -> Result<()> {
        if a == b || !g.is_finite() || g < 0. {
            return Err(Error::Invalid("thermal contact"));
        }
        for (i, j) in [(a, b), (b, a)] {
            self.diag[i] += g;
            self.rows[i].push((j, g));
        }
        Ok(())
    }
    fn add(&mut self, b: &Body, ambient: f64, power: f64, dt: f64) -> Result<usize> {
        let p = &b.profile;
        let start = self.temp.len();
        let (shape, length, k) = match p.block {
            Some((dims, k)) => ([5, 3, 3], dims, k),
            None => ([1, 1, 1], [1.; 3], 1.),
        };
        if [
            p.capacity,
            p.resistance,
            dt,
            k,
            length[0],
            length[1],
            length[2],
        ]
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.)
            || !ambient.is_finite()
            || ambient <= -273.15
            || !power.is_finite()
            || power < 0.
            || b.cells.is_empty()
        {
            return Err(Error::Invalid("thermal parameters"));
        }
        let count = shape.iter().product::<usize>();
        let h: [f64; 3] = std::array::from_fn(|i| length[i] / shape[i] as f64);
        let volume = h.iter().product::<f64>();
        let area = 2. * (length[0] * length[1] + length[1] * length[2] + length[2] * length[0]);
        let mass = p.capacity / (count as f64 * dt);
        let mean = b.mean();
        for j in 0..count {
            let at = start + j;
            let old = if b.cells.len() == count {
                b.cells[j]
            } else {
                mean
            };
            self.temp.push(old);
            self.rows.push(vec![]);
            self.diag.push(mass);
            let mut exposed = 0.;
            for (i, stride) in [1, shape[0], shape[0] * shape[1]].into_iter().enumerate() {
                let pos = j / stride % shape[i];
                let face = volume / h[i];
                if pos == 0 {
                    exposed += face;
                } else {
                    self.couple(at, at - stride, k * face / h[i])?;
                }
                if pos + 1 == shape[i] {
                    exposed += face;
                }
            }
            let loss = exposed / (area * p.resistance);
            self.diag[at] += loss;
            // Uniform axial heater along the centre line of the block.
            let source = if j / shape[0] == (shape[1] * shape[2]) / 2 {
                power / shape[0] as f64
            } else {
                0.
            };
            self.rhs.push(mass * old + loss * ambient + source);
        }
        Ok(start)
    }
    fn solve(&mut self) -> Result<()> {
        // Backward Euler, strictly diagonally dominant conductance matrix.
        for _ in 0..512 {
            let mut change = 0_f64;
            for (i, row) in self.rows.iter().enumerate() {
                let t = (self.rhs[i] + row.iter().map(|&(j, g)| g * self.temp[j]).sum::<f64>())
                    / self.diag[i];
                if !t.is_finite() || t <= -273.15 {
                    return Err(Error::Numerical);
                }
                change = change.max((t - self.temp[i]).abs());
                self.temp[i] = t;
            }
            if change < 1e-10 {
                return Ok(());
            }
        }
        Err(Error::NoConvergence(512))
    }
}
impl Experiment {
    pub fn reset(&mut self) {
        self.time = 0.;
        for b in self.parts.values_mut() {
            b.cells.fill(self.ambient);
            b.failed = None;
            b.warnings.clear();
            b.stress = 0.;
            b.i2t = 0.;
        }
    }
    pub fn new(c: &Circuit, ambient: f64) -> Self {
        Self {
            ambient,
            suppress_dc: false,
            time: 0.,
            links: BTreeMap::new(),
            parts: c
                .components
                .iter()
                .filter_map(|x| Some((x.id, Body::new(x, ambient)?)))
                .collect(),
        }
    }
    pub fn operating(&self, c: &Circuit, cfg: SimulationConfig) -> Result<SimulationResult> {
        let mut net = c.clone();
        for x in &mut net.components {
            if self.suppress_dc && matches!(x.definition, VoltageSource | CurrentSource) {
                x.parameter.value_si = 0.;
            }
            let Some(b) = self.parts.get(&x.id) else {
                continue;
            };
            if b.failed.is_some() {
                let mut s = spec(x).clone();
                s.model = IdealSwitch;
                s.nominal = 0.;
                s.unit = "0/1".into();
                x.spec = Some(Box::new(s));
                x.definition = IdealSwitch;
                x.parameter.value_si = 0.;
                continue;
            }
            let delta = b.mean() - if x.definition == Shockley { 27. } else { 25. };
            match x.definition {
                Resistor => x.parameter.value_si *= 1. + b.profile.slope * delta,
                Shockley | Led | Diode => x.parameter.value_si += b.profile.slope * delta,
                _ => {}
            }
        }
        voltspace_solver::solve(&net, cfg)
    }
    /// Bound a DC interval by the first adiabatic fuse event.
    pub fn interval(&self, c: &Circuit, s: &SimulationResult, step: f64) -> f64 {
        let mut dt = step;
        for x in &c.components {
            if x.definition == Resistor
                && x.parameter.value_si == 0.2065
                && spec(x).id == "vs.fuse"
                && let Some(b) = self.parts.get(&x.id)
                && b.failed.is_none()
                && let Some(&i) = s.amperes.get(&x.id)
                && i.abs() > spec(x).limits[1]
            {
                dt = dt.min((0.215 - b.i2t) / i.powi(2));
            }
        }
        dt
    }
    /// Advance from the electrical solution at the start of this interval.
    pub fn advance(&mut self, c: &Circuit, s: &SimulationResult, dt: f64) -> Result<()> {
        if !(dt > 0. && dt.is_finite() && (self.time + dt).is_finite()) {
            return Err(Error::Invalid("thermal step"));
        }
        let mut net = Network::default();
        let mut starts = BTreeMap::new();
        for (&id, b) in &self.parts {
            let ports = s
                .branches
                .get(&id)
                .filter(|v| !v.is_empty())
                .ok_or(Error::Invalid("missing thermal power"))?;
            let watts = ports.iter().map(|x| x.watts).sum::<f64>();
            if !watts.is_finite() {
                return Err(Error::Numerical);
            }
            starts.insert(id, net.add(b, self.ambient, watts.max(0.), dt)?);
        }
        for (&(a, b), &g) in &self.links {
            let index = |i| {
                starts
                    .get(&i)
                    .copied()
                    .ok_or(Error::Invalid("missing thermal contact"))
            };
            net.couple(index(a)?, index(b)?, g)?;
        }
        net.solve()?;
        self.time += dt;
        for x in &c.components {
            let Some(b) = self.parts.get_mut(&x.id) else {
                continue;
            };
            let i = starts[&x.id];
            b.cells = net.temp[i..i + if b.profile.block.is_some() { 45 } else { 1 }].to_vec();
            b.warnings.clear();
            if b.failed.is_some() {
                continue;
            }
            let ports = &s.branches[&x.id];
            let [u, a, p] = spec(x).limits;
            if ports.iter().any(|v| v.voltage.abs() > u) {
                b.warnings.push("U")
            }
            if ports.iter().any(|v| v.current.abs() > a) {
                b.warnings
                    .push(if x.definition == Led { "LED I" } else { "I" })
            }
            if ports.iter().map(|v| v.watts).sum::<f64>() > p {
                b.warnings.push("P")
            }
            if b.profile.max_c.is_some_and(|t| b.peak() >= t) {
                b.warnings.push("T")
            }
            b.stress = if b.warnings.is_empty() {
                0.
            } else {
                b.stress + dt
            };
            if spec(x).id == "vs.fuse" && x.parameter.value_si == 0.2065 {
                let current = ports[0].current.abs();
                b.i2t = if current > a {
                    b.i2t + dt * current.powi(2)
                } else {
                    0.
                };
                if b.i2t >= 0.215 - 1e-14 {
                    b.failed = Some(("I²t", self.time))
                }
            } else if x.terminals.len() == 2 {
                if b.profile.open_c.is_some_and(|t| b.peak() >= t) {
                    b.failed = Some(("T", self.time))
                } else if !b.warnings.is_empty()
                    && b.profile.overload_seconds.is_some_and(|d| b.stress >= d)
                {
                    b.failed = Some((b.warnings[0], self.time))
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use voltspace_circuit::ElectricalNode;
    fn circuit(key: &str, voltage: f64) -> (Circuit, SimulationConfig, Id) {
        let g = Id::new_v4();
        let a = Id::new_v4();
        let make = |id: &str, name: &str| {
            let sp = voltspace_components::builtins()
                .iter()
                .find(|s| s.id == id)
                .unwrap();
            voltspace_components::instantiate(sp, name.to_string(), vec![a, g])
        };
        let mut v = make("vs.dc-voltage", "V1");
        v.parameter.value_si = voltage;
        let part = make(key, "X1");
        let id = part.id;
        let c = Circuit {
            nodes: vec![
                ElectricalNode {
                    id: g,
                    name: "GND".into(),
                },
                ElectricalNode {
                    id: a,
                    name: "IN".into(),
                },
            ],
            components: vec![v, part],
            wires: vec![],
        };
        (
            c,
            SimulationConfig {
                ground: g,
                relative_tolerance: 1e-9,
            },
            id,
        )
    }
    fn check(y: f64, target: f64, limit: f64) {
        let error = (y - target).abs();
        println!(
            "target={target:.9} measured={y:.9} absolute={error:.9} relative={:.9}",
            error / target.abs()
        );
        assert!(error < limit)
    }
    #[test]
    fn exponential_heating_and_cooling() {
        let (mut c, cfg, id) = circuit("vs.resistor", 10.);
        let mut h = Experiment::new(&c, 25.);
        h.parts.get_mut(&id).unwrap().profile.slope = 0.;
        let mut target = 0.;
        for steady in [25., 0.] {
            let s = h.operating(&c, cfg).unwrap();
            for _ in 0..1250 {
                h.advance(&c, &s, 0.01).unwrap();
            }
            target = steady + (target - steady) * (-1_f64).exp();
            check(h.parts[&id].mean() - 25., target, 0.004);
            c.components[0].parameter.value_si = 0.;
        }
    }
    #[test]
    fn coupled_bodies_conserve_exchange() {
        let (c, _, id) = circuit("vs.resistor", 0.);
        let mut a = Experiment::new(&c, 25.).parts.remove(&id).unwrap();
        let mut b = a.clone();
        a.cells[0] = 35.;
        b.cells[0] = 15.;
        for _ in 0..500 {
            let mut n = Network::default();
            n.add(&a, 25., 0., 0.002).unwrap();
            n.add(&b, 25., 0., 0.002).unwrap();
            n.couple(0, 1, 0.01).unwrap();
            n.solve().unwrap();
            a.cells[0] = n.temp[0];
            b.cells[0] = n.temp[1];
        }
        check(a.mean() + b.mean(), 50., 1e-8);
        check(a.mean() - b.mean(), 20. * (-0.48_f64).exp(), 0.004);
    }
    #[test]
    fn insulated_block_cosine_mode() {
        let (c, _, id) = circuit("vs.resistor", 0.);
        let mut b = Experiment::new(&c, 25.).parts.remove(&id).unwrap();
        b.profile.block = Some(([1.; 3], 1.));
        b.profile.capacity = 1.;
        b.profile.resistance = 1e15;
        let pi = std::f64::consts::PI;
        b.cells = (0..45)
            .map(|j| 25. + (pi * ((j % 5) as f64 + 0.5) / 5.).cos())
            .collect();
        let initial = b.cells[0] - 25.;
        for _ in 0..100 {
            let mut n = Network::default();
            n.add(&b, 25., 0., 0.0005).unwrap();
            n.solve().unwrap();
            b.cells = n.temp;
        }
        check(b.mean(), 25., 1e-8);
        check((b.cells[0] - 25.) / initial, (-pi * pi * 0.05).exp(), 0.012);
        check(
            (b.cells[0] - 25.) / initial,
            (1. + 0.0005 * 100. * (pi / 10.).sin().powi(2)).powi(-100),
            1e-8,
        );
    }
    #[test]
    fn fuse_pulse_opens_and_reset_restores() {
        let (c, cfg, id) = circuit("vs.fuse", 0.2065);
        let mut h = Experiment::new(&c, 25.);
        let s = h.operating(&c, cfg).unwrap();
        h.advance(&c, &s, 0.214).unwrap();
        assert!(h.parts[&id].failed.is_none());
        let dt = h.interval(&c, &s, 0.02);
        h.advance(&c, &s, dt).unwrap();
        check(h.time, 0.215, 1e-12);
        assert_eq!(h.operating(&c, cfg).unwrap().amperes[&id], 0.);
        h.reset();
        check(h.operating(&c, cfg).unwrap().amperes[&id], 1., 1e-10);
    }
    #[test]
    fn electrical_feedback_limits_and_latched_failure() {
        for (key, u, warning) in [("vs.resistor", 110., "U"), ("vs.led", 2.2, "LED I")] {
            let (c, cfg, id) = circuit(key, u);
            let mut h = Experiment::new(&c, 25.);
            let s = h.operating(&c, cfg).unwrap();
            h.advance(&c, &s, 0.02).unwrap();
            let b = &h.parts[&id];
            assert!(
                b.warnings.contains(&warning) && b.warnings.contains(&"P") && b.failed.is_none()
            );
            let hot = h.operating(&c, cfg).unwrap();
            assert_eq!(hot.amperes[&id] > s.amperes[&id], key == "vs.led");
            let p = &mut h.parts.get_mut(&id).unwrap().profile;
            if key == "vs.led" {
                p.overload_seconds = Some(0.04)
            } else {
                p.open_c = Some(30.)
            }
            h.advance(&c, &hot, 0.02).unwrap();
            let open = h.operating(&c, cfg).unwrap();
            assert_eq!(open.amperes[&id], 0.);
            assert_eq!(crate::snapshot(&c, &open).parts[&id].brightness, 0.);
        }
    }
}
