use super::*;
const VT: f64 = 1.380649e-23 * 300.15 / 1.602176634e-19;
fn junction(v: f64, is: f64) -> (f64, f64) {
    let z = v / VT;
    (is * z.exp_m1(), is * z.exp() / VT)
}
#[derive(Clone, Copy)]
pub(super) struct Stage {
    pub drive: f64,
    pub gmin: f64,
}
impl Topology<'_> {
    pub fn stamp(
        &self,
        x: &[f64],
        active: &BTreeSet<Id>,
        stage: Stage,
        output: Option<&mut BTreeMap<Id, Vec<PhysicalState>>>,
    ) -> Result<System> {
        self.linearize::<true>(x, active, stage, output, None)
    }
    // Residual checks and final port readings do not consume the Jacobian.
    pub fn linearize<const JACOBIAN: bool>(
        &self,
        x: &[f64],
        active: &BTreeSet<Id>,
        stage: Stage,
        mut output: Option<&mut BTreeMap<Id, Vec<PhysicalState>>>,
        mut ports: Option<&mut Vec<ac::Port>>,
    ) -> Result<System> {
        let mut m = System::new(self.size);
        for (i, &voltage) in x.iter().enumerate().take(self.nets + 1).skip(1) {
            if JACOBIAN {
                m.add(i, i, stage.gmin);
            }
            m.term(i, voltage * stage.gmin);
        }
        for d in &self.devices {
            let c = d.c;
            let [a, b, u, v, nc] = d.pins;
            let p = c.parameter.value_si;
            let voltage = x[a] - x[b];
            let k = d.branch;
            if let Some(eq) = d.companion {
                if JACOBIAN {
                    m.add(k, a, eq.voltage);
                    m.add(k, b, -eq.voltage);
                    m.add(k, k, eq.current);
                }
                m.term(k, eq.voltage * x[a]);
                m.term(k, -eq.voltage * x[b]);
                m.term(k, eq.current * x[k]);
                m.term(k, -eq.rhs);
            } else if k != 0 {
                if JACOBIAN {
                    m.add(k, a, 1.);
                    m.add(k, b, -1.);
                }
                m.term(k, x[a]);
                m.term(k, -x[b]);
                match c.definition {
                    Vcvs => {
                        if JACOBIAN {
                            m.add(k, u, -p);
                            m.add(k, v, p);
                        }
                        m.term(k, -p * (x[u] - x[v]));
                    }
                    VoltageSource => m.term(k, -stage.drive * p),
                    _ if active.contains(&c.id) => m.term(k, -p),
                    _ => {}
                }
            }
            // Each port contributes opposite KCL terms and the same signed Jacobian.
            let mut port =
                |i: usize, j: usize, current: f64, derivatives: &[(usize, f64)]| -> Result<()> {
                    let voltage = x[i] - x[j];
                    let watts = voltage * current;
                    if !watts.is_finite() {
                        return Err(Error::Numerical);
                    }
                    if let Some(map) = output.as_deref_mut() {
                        map.entry(c.id).or_default().push(PhysicalState {
                            voltage,
                            current,
                            watts,
                        });
                    }
                    if let Some(list) = ports.as_deref_mut() {
                        list.push(ac::Port {
                            id: c.id,
                            a: i,
                            b: j,
                            derivatives: derivatives.to_vec(),
                        });
                    }
                    m.term(i, current);
                    m.term(j, -current);
                    if JACOBIAN {
                        for &(col, g) in derivatives {
                            m.add(i, col, g);
                            m.add(j, col, -g);
                        }
                    }
                    Ok(())
                };
            let mut ohmic =
                |i: usize, j: usize, g: f64| port(i, j, (x[i] - x[j]) * g, &[(i, g), (j, -g)]);
            let contact = |closed: bool| if closed { 100. } else { 1e-9 };
            match c.definition {
                Resistor => ohmic(a, b, 1. / p)?,
                HotLamp => ohmic(a, b, 1.8 / (p * p))?,
                // Steady viscous load: U = Ra I + Ke Kt I/B, B = Ke Kt/(3 Ra).
                DcMotor => ohmic(a, b, 0.8 / (4. * p))?,
                CoilRelay => {
                    let on = active.contains(&c.id);
                    ohmic(a, b, 1. / 125.)?;
                    ohmic(u, v, contact(on))?;
                    ohmic(u, nc, contact(!on))?;
                }
                Switch => ohmic(a, b, contact(p == 1.))?,
                Spdt => {
                    ohmic(a, b, contact(p == 0.))?;
                    ohmic(a, u, contact(p == 1.))?;
                }
                Potentiometer => {
                    let w = c.wiper.ok_or(Error::Invalid("wiper"))?;
                    ohmic(a, u, 1. / (p * w))?;
                    ohmic(u, b, 1. / (p * (1. - w)))?;
                }
                Led | Diode => {
                    let g = 1e-10 + if voltage > p { 0.1 } else { 0. };
                    port(
                        a,
                        b,
                        voltage * 1e-10 + 0.1 * (voltage - p).max(0.),
                        &[(a, g), (b, -g)],
                    )?;
                }
                Shockley => {
                    let (i, g) = junction(voltage, 1e-3 / (p / VT).exp_m1());
                    port(a, b, i, &[(a, g), (b, -g)])?;
                }
                Npn | Pnp => {
                    // C, E, B. Ebers–Moll with reverse beta = 1.
                    let sign = if c.definition == Npn { 1. } else { -1. };
                    let (f, gf) = junction(sign * (x[u] - x[b]), 1e-14);
                    let (r, gr) = junction(sign * (x[u] - x[a]), 1e-14);
                    port(
                        a,
                        b,
                        sign * (f - 2. * r),
                        &[(u, gf - 2. * gr), (b, -gf), (a, 2. * gr)],
                    )?;
                    port(
                        u,
                        b,
                        sign * (f / p + r),
                        &[(u, gf / p + gr), (b, -gf / p), (a, -gr)],
                    )?;
                }
                CurrentSource => port(a, b, p * stage.drive, &[])?,
                Vccs => port(a, b, p * (x[u] - x[v]), &[(u, p), (v, -p)])?,
                Capacitor if k != 0 => port(a, b, x[k], &[(k, 1.)])?,
                Capacitor | Indicator => port(a, b, 0., &[])?,
                IdealSwitch if k == 0 => port(a, b, 0., &[])?,
                Unavailable => return Err(Error::Unsupported(c.name.clone())),
                _ => port(a, b, x[k], &[(k, 1.)])?,
            }
        }
        Ok(m)
    }
    pub fn damping(&self, dx: &[f64]) -> f64 {
        let mut largest = 0.1_f64;
        for d in &self.devices {
            let [a, b, u, ..] = d.pins;
            match d.c.definition {
                Shockley => largest = largest.max(dx[a] - dx[b]),
                Npn | Pnp => {
                    let s = if d.c.definition == Npn { 1. } else { -1. };
                    largest = largest.max(s * (dx[u] - dx[b])).max(s * (dx[u] - dx[a]));
                }
                _ => {}
            }
        }
        0.1 / largest
    }
}
