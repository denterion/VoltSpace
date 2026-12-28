use super::*;
#[test]
fn all_protocols() {
    for lesson in 1..=COUNT {
        for variant in 1..=3 {
            let mut t = Task::builtin(lesson).unwrap();
            t.variant = variant;
            let w = Workbook::new(t).unwrap();
            let s = w
                .run()
                .unwrap_or_else(|e| panic!("{lesson}/{variant}: {e}"));
            assert!(s.rows.len() >= 3 && s.rows.windows(2).all(|pair| pair[0][0] < pair[1][0]));
            let k = [1., 1.25, 1.5][variant as usize - 1];
            let mut previous = 0.;
            for &[x, y, z, v] in &s.rows {
                let close = |a: f64, b: f64| {
                    assert!(
                        (a - b).abs() < 1e-7 + 1e-4 * b.abs(),
                        "{lesson}/{variant} x={x}: {a} versus {b}"
                    )
                };
                match lesson {
                    1 => {
                        close(y, x / k);
                        close(v, x * y)
                    }
                    2 => {
                        close(y, x / 3.);
                        close(x, z + v)
                    }
                    3 => {
                        close(y, x * (1. + 0.5 / k));
                        close(y, z + v)
                    }
                    4 => close(y, z + v),
                    5 => {
                        close(x, y + z);
                        close(y, 2. * v)
                    }
                    6 => {
                        close(x, y + 1.5 * v);
                        close(3., 2. * z + 1.5 * v);
                        close(v, y + z)
                    }
                    7 => close(y, (x + 1.5) / (1.5 + 1. / 1.5)),
                    8 => close(y, z + v),
                    9 => close(y, 4. * k * x / (x + 2000. / 3.)),
                    10 => close(y, 6. * k * (2000. / 3.) / (x + 2000. / 3.)),
                    11 => close(y, 6. * k * (1. - (-x / k).exp())),
                    12 => close(y, 60. * k * (1. - (-x / k).exp())),
                    13 => {
                        let a = 1000. * k;
                        let wd = (1e8 - a * a).sqrt();
                        let t = x * 0.001;
                        close(
                            y,
                            6. * k
                                * (1.
                                    - (-a * t).exp() * ((wd * t).cos() + a / wd * (wd * t).sin())),
                        )
                    }
                    14 | 15 => {
                        let omega = x * std::f64::consts::TAU;
                        let expected = if lesson == 14 {
                            6000. * k / (20. * k).hypot(omega * 0.01 - 1e6 / omega)
                        } else {
                            6000. * k * (0.001 / k).hypot(omega * 1e-6 - 100. / omega)
                        };
                        close(y, expected);
                        if x == s.rows[8][0] {
                            close(z, v)
                        }
                    }
                    16 => {
                        let l = 0.1 / (2. * k).powi(2);
                        close((l + 0.01) * y, l * previous - 0.98 * (0.1 * l).sqrt() * 10.);
                        previous = y
                    }
                    17 => {
                        close(x, z + v);
                        close(y, v / k);
                        let vt = 1.380649e-23 * 300.15 / 1.602176634e-19;
                        close(y, (z / vt).exp_m1() / (0.7_f64 / vt).exp_m1())
                    }
                    18 => {
                        close(y, z * k * 0.1);
                        close(5., v + y)
                    }
                    19 => {
                        let bits = (z as u8, v as u8);
                        close(
                            y,
                            match variant {
                                1 => bits.0 & bits.1,
                                2 => bits.0 | bits.1,
                                _ => bits.0 ^ bits.1,
                            } as f64,
                        )
                    }
                    20 => {
                        close(y, x * 3f64.sqrt());
                        close(v, 0.)
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
#[test]
fn replay_and_grading() {
    let mut w = Workbook::new(Task::builtin(1).unwrap()).unwrap();
    assert!(w.replay().is_err());
    let s = w.run().unwrap();
    w.predictions = ["3,05".into(), "NaN".into(), "9.3".into()];
    assert_eq!(s.grade(&w), [true, false, false]);
    w.measured = true;
    let bytes = serde_json::to_vec(&w).unwrap();
    let mut restored = Workbook::decode(&bytes).unwrap();
    assert_eq!(s.rows, restored.replay().unwrap().rows);
    restored.project.circuit.components.reverse();
    assert!(restored.verify().is_ok());
    restored.project.circuit.wires.pop();
    assert!(restored.replay().is_err());
    w.project.circuit.components[0].parameter.value_si += 0.1;
    assert!(w.verify().is_err());
    w.task.variant = 0;
    assert!(w.task.project().is_err());
}
