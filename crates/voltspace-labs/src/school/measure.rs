use super::*;
use std::f64::consts::TAU;
impl Task {
    pub(super) fn measure(&self, p: &Project) -> Result<Series> {
        let n = self.lesson;
        let mut c = p.circuit.clone();
        let cfg = p.simulation;
        let part = |name: &str| {
            p.circuit
                .components
                .iter()
                .find(|d| d.name == name)
                .expect("verified protocol")
        };
        let id = |name: &str| part(name).id;
        let value = |name: &str| part(name).parameter.value_si;
        let mut rows = vec![];
        match n {
            11..=13 => {
                let stop = match n {
                    11 => 5. * value("R1") * value("C1"),
                    12 => 5. * value("L1") / value("R1"),
                    _ => 0.002,
                };
                let samples = transient::simulate(
                    &c,
                    cfg,
                    &transient::Transient {
                        stop,
                        max_step: stop / 500.,
                        tolerance: 1e-6,
                        ..Default::default()
                    },
                    &Control::default(),
                )?;
                for i in 1..=20 {
                    let t = stop * i as f64 / 20.;
                    let s = samples
                        .iter()
                        .min_by(|a, b| (a.time - t).abs().total_cmp(&(b.time - t).abs()))
                        .ok_or(Error::Invalid("missing transient samples"))?;
                    let r = s.state.branches[&id("R1")][0];
                    let pair = if n == 12 {
                        [r.current * 1e3, s.state.branches[&id("L1")][0].voltage]
                    } else {
                        [s.state.branches[&id("C1")][0].voltage, r.current * 1e3]
                    };
                    rows.push([s.time * 1e3, pair[0], pair[1], r.voltage]);
                }
            }
            14 | 15 => {
                let f0 = 1. / (TAU * (value("L1") * value("C1")).sqrt());
                let drives = ac::Drives::from([(id("V1"), value("V1").into())]);
                for i in -8..=8 {
                    let f = f0 * 2f64.powf(i as f64 / 8.);
                    let s = ac::solve_ac(&c, cfg, f, &drives)?;
                    let mag = |name: &str| {
                        let v = s.branches[&id(name)][0];
                        if n == 14 {
                            v.voltage.norm()
                        } else {
                            v.current.norm() * 1e3
                        }
                    };
                    rows.push([
                        f,
                        s.branches[&id("V1")][0].current.norm() * 1e3,
                        mag("L1"),
                        mag("C1"),
                    ]);
                }
            }
            16 => {
                let model =
                    voltspace_physics::em::Transformer::new(0.1, 0.1 / value("T1").powi(2), 0.98)?;
                let mut old = [0.; 2];
                for i in 1..=10 {
                    let primary = value("I1") * i as f64 / 10.;
                    let step = model.loaded(old, primary, value("R1"), 0.001)?;
                    old = [primary, step.secondary_amps];
                    rows.push([i as f64, old[1] * 1e3, primary * 1e3, step.primary_volts])
                }
            }
            19 => {
                let dev = part("U1");
                let mut settings = digital::Settings {
                    stop_ns: 400,
                    ..Default::default()
                };
                for code in 0..4 {
                    for (mask, i) in [(2, 2), (1, 3)] {
                        settings.stimuli.push(digital::Stimulus {
                            ns: code * 100,
                            node: dev.terminals[i].node,
                            value: if code & mask == 0 {
                                digital::Level::Low
                            } else {
                                digital::Level::High
                            },
                        })
                    }
                }
                let trace = digital::simulate(&c, cfg, &settings)?;
                for code in 0..4 {
                    let bit = |i: usize| match trace
                        .sample(dev.terminals[i].node, code * 100 + 20)
                        .map(|s| s.value)
                    {
                        Some(digital::Level::Low) => Ok(0.),
                        Some(digital::Level::High) => Ok(1.),
                        _ => Err(Error::Invalid("X/Z")),
                    };
                    rows.push([code as f64, bit(0)?, bit(2)?, bit(3)?])
                }
            }
            20 => {
                for factor in [0.5, 1., 1.5] {
                    let mut drives = ac::Drives::new();
                    for (i, key) in ["V1", "V2", "V3"].iter().enumerate() {
                        drives.insert(
                            id(key),
                            ac::Phasor::from_polar(value(key) * factor, -TAU * i as f64 / 3.),
                        );
                    }
                    let s = ac::solve_ac(&c, cfg, 50., &drives)?;
                    let port = |key: &str| s.branches[&id(key)][0];
                    rows.push([
                        port("R1").voltage.norm(),
                        (port("R1").voltage - port("R2").voltage).norm(),
                        port("R1").current.norm() * 1e3,
                        (port("R1").current + port("R2").current + port("R3").current).norm() * 1e3,
                    ]);
                }
            }
            _ => {
                let key = if matches!(n, 9 | 10) { "RL" } else { "V1" };
                let factors: &[f64] = match n {
                    9 | 10 => &[0.25, 1., 4.],
                    17 => &[0.4, 0.6, 0.7, 0.8, 1., 1.5, 2.],
                    18 => &[0.5, 0.75, 1., 1.25, 1.5],
                    _ => &[0.5, 1., 1.5],
                };
                for factor in factors {
                    let x = value(key) * factor;
                    let set = |c: &mut voltspace_circuit::Circuit, k: &str, v: f64| {
                        c.components
                            .iter_mut()
                            .find(|d| d.name == k)
                            .unwrap()
                            .parameter
                            .value_si = v
                    };
                    set(&mut c, key, x);
                    let s = solve(&c, cfg)?;
                    let port = |k: &str| s.branches[&id(k)][0];
                    let u = |k: &str| port(k).voltage;
                    let i = |k: &str| port(k).current * 1e3;
                    let [y, z, w] = match n {
                        1 => [i("R1"), u("R1"), port("R1").watts * 1e3],
                        2 => [i("R1"), u("R1"), u("R2")],
                        3 => [-i("V1"), i("R1"), i("R2")],
                        4 | 6 => [i("R1"), i("R2"), i("R3")],
                        5 => [u("R2"), u("R1"), i("R1")],
                        7 => [u("R3"), i("R1"), i("R2")],
                        8 => {
                            let only = |k| -> Result<f64> {
                                let mut single = c.clone();
                                set(&mut single, k, 0.);
                                Ok(solve(&single, cfg)?.branches[&id("R3")][0].voltage)
                            };
                            [u("R3"), only("V2")?, only("V1")?]
                        }
                        9 => [u("RL"), i("RL"), port("RL").watts * 1e3],
                        10 => [i("RL"), u("RL"), port("RL").watts * 1e3],
                        17 => [i("D1"), u("D1"), u("R1")],
                        18 => [i("Q1"), s.branches[&id("Q1")][1].current * 1e6, u("Q1")],
                        _ => return Err(Error::Invalid("protocol")),
                    };
                    rows.push([x, y, z, w])
                }
            }
        }
        if !rows.iter().flatten().all(|v| v.is_finite()) {
            return Err(Error::Numerical);
        }
        Ok(Series { rows })
    }
}
