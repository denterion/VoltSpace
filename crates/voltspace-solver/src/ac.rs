//! RMS phasors and small-signal analysis around the DC bias.
use super::*;
pub use num_complex::Complex64 as Phasor;
pub type Drives = BTreeMap<Id, Phasor>;
pub(super) struct Port {
    pub id: Id,
    pub a: usize,
    pub b: usize,
    pub derivatives: Vec<(usize, f64)>,
}
#[derive(Clone, Debug)]
pub struct Response {
    pub hz: f64,
    pub volts: BTreeMap<Id, Phasor>,
    pub branches: BTreeMap<Id, Vec<AcPort>>,
}
#[derive(Clone, Copy, Debug)]
pub struct AcPort {
    pub voltage: Phasor,
    pub current: Phasor,
}
fn ratio(a: Phasor, b: Phasor) -> Option<Phasor> {
    // Normalize before complex division squares the denominator. The ratio
    // stays representable even when the common scale squared would not.
    let scale = b.re.abs().max(b.im.abs());
    if scale == 0. || !a.is_finite() || !b.is_finite() {
        return None;
    }
    let r = (a / scale) / (b / scale);
    r.is_finite().then_some(r)
}
impl AcPort {
    pub fn impedance(self) -> Option<Phasor> {
        ratio(self.voltage, self.current)
    }
    pub fn admittance(self) -> Option<Phasor> {
        ratio(self.current, self.voltage)
    }
    /// Real part is active power, imaginary part is reactive power.
    pub fn power(self) -> Phasor {
        self.voltage * self.current.conj()
    }
    pub fn apparent(self) -> f64 {
        self.power().norm()
    }
    pub fn power_factor(self) -> Option<f64> {
        let s = self.apparent();
        (s > 0.).then(|| self.power().re / s)
    }
}
pub fn peak(rms: Phasor) -> f64 {
    rms.norm() * std::f64::consts::SQRT_2
}
pub fn bode(output: Phasor, input: Phasor) -> Option<(f64, f64)> {
    let h = ratio(output, input)?;
    (h.norm() > 0.).then(|| (20. * h.norm().log10(), h.arg().to_degrees()))
}
pub fn solve_ac(c: &Circuit, cfg: SimulationConfig, hz: f64, drives: &Drives) -> Result<Response> {
    let network = voltspace_instruments::expand(c, cfg)?;
    if !(1e-12..=1e15).contains(&hz) {
        return Err(Error::Invalid("AC frequency or excitation"));
    }
    Prepared::new(&network.circuit, cfg, drives, None)?.at(hz)
}

// Immutable within one sweep. Only the reactive terms and factorization depend on Hz.
pub(super) struct Prepared<'a> {
    topology: Topology<'a>,
    ports: Vec<Port>,
    conductance: BTreeMap<(usize, usize), f64>,
    drives: &'a Drives,
    tolerance: f64,
}
impl<'a> Prepared<'a> {
    pub(super) fn new(
        c: &'a Circuit,
        cfg: SimulationConfig,
        drives: &'a Drives,
        control: Option<&analysis::Control>,
    ) -> Result<Self> {
        if drives.is_empty() {
            return Err(Error::Invalid("AC frequency or excitation"));
        }
        for (id, v) in drives {
            if !v.is_finite()
                || !c.components.iter().any(|d| {
                    d.id == *id && matches!(d.definition, VoltageSource | CurrentSource | AcVoltage)
                })
            {
                return Err(Error::Invalid("AC source"));
            }
        }
        let mut t = Topology::build(c, cfg, true)?;
        let n = t.size;
        let mut bias = vec![0.; n + 1];
        if t.nonlinear {
            let op = match control {
                Some(token) => solve_controlled(c, cfg, token)?,
                None => solve(c, cfg)?,
            };
            for (&node, &i) in &t.nodes {
                bias[i] = op.volts[&node];
            }
        }
        for d in &mut t.devices {
            if d.c.definition == Capacitor {
                d.companion = Some(topology::Companion {
                    current: 1.,
                    ..Default::default()
                });
            }
            if d.c.definition == CoilRelay {
                return Err(Error::Unsupported("AC relay".into()));
            }
            if d.c.definition.logic(false, false).is_some() {
                return Err(Error::Unsupported("AC digital logic".into()));
            }
        }
        let mut ports = vec![];
        let real = t.linearize::<true>(&bias, &BTreeSet::new(), FULL, None, Some(&mut ports))?;
        Ok(Self {
            topology: t,
            ports,
            conductance: real.entries,
            drives,
            tolerance: cfg.relative_tolerance,
        })
    }

    pub(super) fn at(&self, hz: f64) -> Result<Response> {
        let t = &self.topology;
        let n = t.size;
        let drives = self.drives;
        // [G -B; B G] [Re X; Im X] = [Re b; Im b].
        let mut m = System::new(2 * n);
        for (&(i, j), &g) in &self.conductance {
            m.add(i + 1, j + 1, g);
            m.add(i + 1 + n, j + 1 + n, g);
        }
        for d in &t.devices {
            let [a, b, ..] = d.pins;
            let k = d.branch;
            let mut imag = |i: usize, j: usize, value: f64| {
                if i != 0 && j != 0 {
                    m.add(i, j + n, -value);
                    m.add(i + n, j, value);
                }
            };
            let w = std::f64::consts::TAU * hz * d.c.parameter.value_si;
            match d.c.definition {
                Capacitor => {
                    imag(k, a, -w);
                    imag(k, b, w);
                }
                Inductor => imag(k, k, -w),
                _ => {}
            }
            if let Some(&v) = drives.get(&d.c.id) {
                let mut rhs = |i: usize, q: Phasor| {
                    if i != 0 {
                        m.term(i, -q.re);
                        m.term(i + n, -q.im);
                    }
                };
                if k != 0 {
                    rhs(k, v);
                } else {
                    rhs(a, -v);
                    rhs(b, v);
                }
            }
        }
        let x = m.correction(&mut Convergence::default())?;
        for (&(i, j), &g) in &m.entries {
            let term = g * x[j + 1];
            m.residual[i] += term;
            m.scale[i] += term.abs();
        }
        for (&r, &s) in m.residual.iter().zip(&m.scale) {
            if !r.is_finite() || !s.is_finite() || r.abs() > 1e-14 + self.tolerance * s {
                return Err(Error::Numerical);
            }
        }
        let at = |i: usize| {
            if i == 0 {
                Phasor::default()
            } else {
                Phasor::new(x[i], x[n + i])
            }
        };
        let volts = t.nodes.iter().map(|(&id, &i)| (id, at(i))).collect();
        let mut branches = BTreeMap::<Id, Vec<AcPort>>::new();
        for p in &self.ports {
            let current = if p.derivatives.is_empty() {
                drives.get(&p.id).copied().unwrap_or_default()
            } else {
                p.derivatives.iter().map(|&(i, g)| at(i) * g).sum()
            };
            let port = AcPort {
                voltage: at(p.a) - at(p.b),
                current,
            };
            if !port.power().is_finite() {
                return Err(Error::Numerical);
            }
            branches.entry(p.id).or_default().push(port);
        }
        Ok(Response {
            hz,
            volts,
            branches,
        })
    }
}
