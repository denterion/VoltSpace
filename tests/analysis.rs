use voltspace_core::{Error, Id};
use voltspace_solver::{ac::*, analysis::*, transient::*};
use voltspace_spice::{NativeRustBackend, NgspiceBackend, SimulationBackend, export, import};
const RC: &str = "RC filter\nV1 in 0 1\nR1 in out 1k\nC1 out 0 1u\n.end";
const RL: &str = "RL filter\nV1 in 0 1\nR1 in out 100\nL1 out 0 100m\n.end";
const RLC: &str = "RLC\nV1 in 0 1\nR1 in mid 100\nL1 mid out 10m\nC1 out 0 1u\n.end";
fn ac(source: Id, frequencies: Vec<f64>) -> Analysis {
    Analysis::Ac {
        drives: [(source, Phasor::new(1., 0.))].into(),
        frequencies,
    }
}
#[test]
fn filter_power_and_resonance() {
    let (c, cfg) = import(RC).unwrap();
    let [source, r, cap] = std::array::from_fn(|i| c.components[i].id);
    let s = solve_ac(
        &c,
        cfg,
        1000. / std::f64::consts::TAU,
        &[(source, Phasor::i())].into(),
    )
    .unwrap();
    let p = s.branches[&cap][0];
    let (db, deg) = bode(p.voltage, Phasor::i()).unwrap();
    assert!((db + 3.01029995664).abs() < 1e-10 && (deg + 45.).abs() < 1e-10);
    assert!((peak(p.voltage) - 1.).abs() < 1e-12);
    assert!((p.impedance().unwrap() + 1000. * Phasor::i()).norm() < 1e-10);
    assert!((p.admittance().unwrap() - 0.001 * Phasor::i()).norm() < 1e-12);
    assert!((p.power().im + 0.0005).abs() < 1e-13);
    assert!((s.branches[&r][0].power().re - 0.0005).abs() < 1e-13);
    assert!((s.branches[&source][0].power_factor().unwrap() + 0.5_f64.sqrt()).abs() < 1e-12);
    let (c, cfg) = import(RLC).unwrap();
    let src = c.components[0].id;
    let f0 = 1e4 / std::f64::consts::TAU;
    let current = |f| {
        solve_ac(&c, cfg, f, &[(src, 1_f64.into())].into())
            .unwrap()
            .branches[&src][0]
            .current
            .norm()
    };
    assert!((current(f0) - 0.01).abs() < 1e-13);
    assert!(current(f0) > current(f0 / 2.) && current(f0) > current(2. * f0));
}
#[test]
fn charge_discharge_rl_events_and_error() {
    for method in [Method::BackwardEuler, Method::Trapezoidal] {
        for deck in [RC, RL] {
            let (c, cfg) = import(deck).unwrap();
            let t = Transient {
                stop: 0.002,
                max_step: 0.0004,
                method,
                events: vec![Event {
                    time: 0.001,
                    component: c.components[0].id,
                    value: 0.,
                }],
                ..Default::default()
            };
            let data = simulate(&c, cfg, &t, &Control::default()).unwrap();
            assert!(data.iter().any(|s| s.time == 0.001));
            assert_eq!(data.last().unwrap().time, t.stop);
            for s in &data {
                let p = s.state.branches[&c.components[2].id][0];
                let value = if deck == RC {
                    p.voltage
                } else {
                    100. * p.current
                };
                let expected = (1. - (-1000. * s.time.min(0.001)).exp())
                    * (-1000. * (s.time - 0.001).max(0.)).exp();
                assert!(
                    (value - expected).abs()
                        < if method == Method::BackwardEuler {
                            0.003
                        } else {
                            0.0005
                        },
                    "{method:?} {deck} {} {value} {expected}",
                    s.time
                );
                assert!(s.normalized_error <= 1.);
            }
            assert!(
                data.windows(3)
                    .any(|p| (p[2].time - 2. * p[1].time + p[0].time).abs() > 1e-10)
            );
        }
    }
}
#[test]
fn initial_conditions_and_ideal_switch() {
    let (mut c, cfg) = import(RC).unwrap();
    let spec = voltspace_components::builtins()
        .iter()
        .find(|s| s.id == "vs.ideal-switch")
        .unwrap();
    let pins = c.components[1].nodes();
    c.components.push(voltspace_components::instantiate(
        spec,
        "S1".into(),
        pins.to_vec(),
    ));
    let mut t = Transient {
        initial: Some([(c.components[2].id, 0.25)].into()),
        stop: 0.001,
        ..Default::default()
    };
    let data = simulate(&c, cfg, &t, &Control::default()).unwrap();
    assert!((data[0].state.volts[&pins[1]] - 0.25).abs() < 1e-12);
    t.events.push(Event {
        time: 0.0005,
        component: c.components[3].id,
        value: 1.,
    });
    // Shorting the resistor imposes a discontinuous capacitor voltage. Reject the ideal impulse.
    assert!(simulate(&c, cfg, &t, &Control::default()).is_err());
    c.components.pop();
    let g = cfg.ground;
    c.components.push(voltspace_components::instantiate(
        spec,
        "S1".into(),
        vec![pins[0], g],
    ));
    c.components[0] = voltspace_components::make(
        voltspace_circuit::ComponentDefinition::Resistor,
        "R2".into(),
        [pins[0], g],
        1000.,
    );
    t.events[0].component = c.components[3].id;
    let data = simulate(&c, cfg, &t, &Control::default()).unwrap();
    assert!((data.last().unwrap().state.volts[&pins[1]] - 0.25 * (-0.75_f64).exp()).abs() < 1e-4);
}
#[test]
fn safe_import_and_cancellation() {
    for line in [
        ".include secret",
        ".control",
        ".shell dir",
        "R1 1 0 NaN",
        "V1 1 0 PULSE(1 2)",
        ".model foo D(N=2)",
    ] {
        assert!(import(&format!("title\nV0 1 0 1\n{line}\n.end")).is_err());
    }
    for deck in [
        RC,
        RL,
        RLC,
        "diode\nV1 a 0 0.6\nD1 a 0 test\n.model test D(Is=10f N=1)\n.end",
        "bjt\nV1 c 0 2\nV2 b 0 0.6\nQ1 c b 0 qmod\n.model qmod npn(is=1e-14 bf=120 br=1)\n.end",
    ] {
        let (c, cfg) = import(deck).unwrap();
        let (d, other) = import(&export(&c, cfg).unwrap()).unwrap();
        let first = voltspace_solver::solve(&c, cfg).unwrap();
        let second = voltspace_solver::solve(&d, other).unwrap();
        for (a, b) in c.components.iter().zip(&d.components) {
            assert!((first.amperes[&a.id] - second.amperes[&b.id]).abs() < 1e-12);
        }
        let ctl = Control::default();
        ctl.cancel();
        assert!(matches!(
            NativeRustBackend.run(
                &c,
                cfg,
                c.components[0].nodes(),
                &Analysis::OperatingPoint,
                &ctl
            ),
            Err(Error::Cancelled)
        ));
        assert!(matches!(
            NativeRustBackend.run(
                &c,
                cfg,
                c.components[0].nodes(),
                &Analysis::OperatingPoint,
                &Control::new(std::time::Duration::ZERO)
            ),
            Err(Error::Limit(_))
        ));
    }
}
fn external_backend() -> NgspiceBackend {
    let bin = std::env::var_os("VOLTSPACE_NGSPICE").expect("VOLTSPACE_NGSPICE");
    NgspiceBackend::new(bin.into()).unwrap()
}

// Evaluate the piecewise-linear native recording at ngspice's adaptive times.
// ngspice UIC usually starts after t=0, so no extrapolation is needed.
fn trajectory_error(native: &Trace, reference: &Trace) -> f64 {
    assert!(native.len() >= 2 && reference.len() >= 2);
    let mut i = 1;
    let mut worst = 0_f64;
    for &(t, value) in reference {
        while i + 1 < native.len() && native[i].0 < t {
            i += 1;
        }
        let (a, u) = native[i - 1];
        let (b, v) = native[i];
        assert!(a <= t && t <= b && b > a);
        let delta = (u + (v - u) * ((t - a) / (b - a)) - value).norm();
        assert!(delta.is_finite());
        worst = worst.max(delta);
    }
    worst
}

#[test]
fn trajectory_detects_interior_error() {
    let samples = vec![(0., 0_f64.into()), (1., 1_f64.into()), (2., 0_f64.into())];
    let reference = vec![
        (0.5, 0.5_f64.into()),
        (1.5, 0_f64.into()),
        (2., 0_f64.into()),
    ];
    assert_eq!(trajectory_error(&samples, &reference), 0.5);
}

#[test]
fn native_analysis_cases() {
    analysis_cases(None);
}
#[test]
#[cfg_attr(not(ngspice_configured), ignore = "set VOLTSPACE_NGSPICE")]
fn compare_backends() {
    analysis_cases(Some(external_backend()));
}
fn analysis_cases(external: Option<NgspiceBackend>) {
    for (name, deck) in [
        ("RC", RC),
        ("RL", RL),
        ("RLC", RLC),
        (
            "D",
            "diode\nV1 in 0 1\nR1 in out 1k\nD1 out 0 test\n.model test D(Is=1e-14 N=1)\n.end",
        ),
    ] {
        let (c, cfg) = import(deck).unwrap();
        let probe = c.components.last().unwrap().nodes();
        let source = c.components[0].id;
        let requests = [
            Analysis::OperatingPoint,
            Analysis::DcSweep {
                source,
                values: vec![0.4, 1.],
            },
            Analysis::ParameterSweep {
                component: c.components[1].id,
                values: vec![200., 400.],
            },
            ac(source, grid(10., 10000., 3, true).unwrap()),
            Analysis::Transient(Transient {
                stop: 0.001,
                max_step: 1e-5,
                tolerance: 1e-5,
                ..Default::default()
            }),
        ];
        for (i, request) in requests.iter().enumerate() {
            let ctl = Control::default();
            let native = NativeRustBackend
                .run(&c, cfg, probe, request, &ctl)
                .unwrap();
            assert!(!native.is_empty());
            if let Some(ng) = &external {
                let reference = ng.run(&c, cfg, probe, request, &ctl).unwrap();
                let err = if i == 4 {
                    let peak = trajectory_error(&native, &reference);
                    println!("CURVE {name} {} {peak:e}", reference.len());
                    assert!(peak < 1e-3, "{name}: {peak} V");
                    (native.last().unwrap().1 - reference.last().unwrap().1).norm()
                } else {
                    assert_eq!(native.len(), reference.len());
                    native
                        .iter()
                        .zip(reference)
                        .map(|(a, b)| (a.1 - b.1).norm())
                        .fold(0., f64::max)
                };
                println!("CHECK {name} {i} {err:e}");
                assert!(
                    err < if i == 4 {
                        0.001
                    } else if name == "D" {
                        1e-4
                    } else {
                        1e-9
                    }
                );
            }
        }
    }
}

#[test]
fn sinusoidal_drive_and_cancellation_during_recording() {
    sinusoidal_case(None);
}
#[test]
#[cfg_attr(not(ngspice_configured), ignore = "set VOLTSPACE_NGSPICE")]
fn ngspice_sinusoidal_and_cancel() {
    sinusoidal_case(Some(external_backend()));
}
fn sinusoidal_case(external: Option<NgspiceBackend>) {
    let (mut c, cfg) = import(RC).unwrap();
    let spec = voltspace_components::builtins()
        .iter()
        .find(|d| d.id == "vs.ac-voltage")
        .unwrap();
    let probe = c.components[0].nodes();
    c.components[0] = voltspace_components::instantiate(spec, "VA1".into(), probe.to_vec());
    let t = Transient {
        frequency_hz: 100.,
        stop: 0.0025,
        max_step: 0.001,
        ..Default::default()
    };
    let ctl = Control::default();
    let data = simulate(&c, cfg, &t, &ctl).unwrap();
    assert!((data.last().unwrap().state.volts[&probe[0]] - 5.).abs() < 1e-10);
    assert!(
        data.windows(2)
            .all(|p| p[1].time - p[0].time <= 0.01 / 32. + 1e-15)
    );
    let freq = ac(c.components[0].id, vec![100.]);
    let response = NativeRustBackend.run(&c, cfg, probe, &freq, &ctl).unwrap();
    assert_eq!(response[0].1, Phasor::new(1., 0.));
    if let Some(ext) = external {
        let data = ext
            .run(&c, cfg, probe, &Analysis::Transient(t.clone()), &ctl)
            .unwrap();
        assert!((data.last().unwrap().1.re - 5.).abs() < 1e-8);
        let stop = Control::default();
        let token = stop.clone();
        let future = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(30));
            token.cancel();
        });
        let result = ext.run(
            &c,
            cfg,
            probe,
            &ac(c.components[0].id, grid(1., 100., 128, true).unwrap()),
            &stop,
        );
        future.join().unwrap();
        assert!(matches!(result, Err(Error::Cancelled)));
    }
    let result = simulate_with(&c, cfg, &t, &ctl, |s| {
        if s.time > 0. {
            ctl.cancel();
        }
        Ok(())
    });
    assert!(matches!(result, Err(Error::Cancelled)));
}
#[test]
fn sweep_values_and_limits() {
    let (c, cfg) = import("Divider\nV1 in 0 9\nR1 in out 1k\nR2 out 0 2k\n.end").unwrap();
    let probe = c.components[2].nodes();
    let ctl = Control::default();
    let dc = Analysis::DcSweep {
        source: c.components[0].id,
        values: vec![-3., 0., 3.],
    };
    let params = Analysis::ParameterSweep {
        component: c.components[2].id,
        values: vec![500., 1000., 2000.],
    };
    for (req, expected) in [(dc, [-2., 0., 2.]), (params, [3., 4.5, 6.])] {
        let trace = NativeRustBackend.run(&c, cfg, probe, &req, &ctl).unwrap();
        for ((_, actual), target) in trace.iter().zip(expected) {
            assert!((actual.re - target).abs() < 1e-12);
        }
    }
    assert_eq!(c.components[2].parameter.value_si, 2000.);
    assert!(grid(0., 1., 10, true).is_err());
    assert!(grid(1., 10., 4097, false).is_err());
    assert!(
        NativeRustBackend
            .run(&c, cfg, probe, &ac(c.components[0].id, vec![0.]), &ctl)
            .is_err()
    );
}

#[test]
fn streamed_samples_match_recording_across_events() {
    let (c, cfg) = import(RC).unwrap();
    let t = Transient {
        events: vec![Event {
            time: 0.003,
            component: c.components[0].id,
            value: 0.,
        }],
        ..Default::default()
    };
    let full = simulate(&c, cfg, &t, &Control::default()).unwrap();
    let mut i = 0;
    stream(&c, cfg, &t, &Control::default(), |s| {
        assert_eq!(s.time, full[i].time);
        assert_eq!(s.state, full[i].state);
        assert_eq!(s.normalized_error, full[i].normalized_error);
        i += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(i, full.len());
    let control = Control::default();
    control.cancel();
    assert!(matches!(
        voltspace_solver::solve_controlled(&c, cfg, &control),
        Err(Error::Cancelled)
    ));
}

#[test]
fn ac_ratios_remain_finite_under_common_scaling() {
    for scale in [1e-200, 1., 1e200] {
        let p = AcPort {
            voltage: Phasor::new(3. * scale, scale),
            current: Phasor::new(scale, -scale),
        };
        let z = p.impedance().expect("finite impedance");
        assert!((z - Phasor::new(1., 2.)).norm() < 1e-14);
        assert!((p.admittance().unwrap() * z - 1.).norm() < 1e-14);
        let (db, deg) = bode(p.voltage, p.current).unwrap();
        assert!((db - 10. * 5_f64.log10()).abs() < 1e-12);
        assert!((deg - 2_f64.atan().to_degrees()).abs() < 1e-12);
    }
    assert!(bode(Phasor::i(), Phasor::default()).is_none());
}
#[test]
fn ac_sweep_matches_independent_points() {
    for deck in [
        RC,
        RL,
        RLC,
        "diode\nV1 a 0 1\nR1 a b 1k\nD1 b 0 m\nC1 b 0 1u\n.model m D(IS=1e-14 N=1)\n.end",
        "dual\nI1 0 a 1m\nR1 a 0 1k\nV1 b 0 1\nC1 a b 1u\n.end",
    ] {
        let (c, cfg) = import(deck).unwrap();
        let mut drives = Drives::from([(c.components[0].id, Phasor::new(0.25, 0.5))]);
        if deck.starts_with("dual") {
            drives.insert(c.components[2].id, Phasor::i());
        }
        let frequencies = vec![5., 1e4, 0.01, 5., 1e6];
        let probe = c.components.last().unwrap().nodes();
        let req = Analysis::Ac {
            drives: drives.clone(),
            frequencies: frequencies.clone(),
        };
        let result = NativeRustBackend
            .run(&c, cfg, probe, &req, &Control::default())
            .unwrap();
        assert_eq!(result.len(), frequencies.len());
        for ((x, y), hz) in result.into_iter().zip(frequencies) {
            let single = solve_ac(&c, cfg, hz, &drives).unwrap();
            assert_eq!(x, hz);
            assert_eq!(y, single.volts[&probe[0]] - single.volts[&probe[1]]);
        }
    }
}
