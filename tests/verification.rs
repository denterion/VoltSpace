//! Independent checks, SI unless stated otherwise. Run with --nocapture for measured errors.
use voltspace_instruments::signal::{phase, spectrum, stats};
use voltspace_solver::{ac::*, analysis::*, transient::*};
use voltspace_spice::{NgspiceBackend, import};
const FILTER: &str = "lowpass\nV1 a 0 1\nR1 a b 1k\nC1 b 0 1u\n.end";
#[test]
fn log_grid_preserves_bounds() {
    let axis = grid(1e-12, 1e15, 100, true).unwrap();
    assert_eq!(axis[0], 1e-12);
    assert_eq!(axis[99], 1e15);
    assert!(axis.windows(2).all(|p| p[0] < p[1]));
}
#[test]
fn unrepresentable_grid_rejected() {
    assert!(grid(1., 1_f64.next_up(), 3, false).is_err());
}
#[test]
fn invalid_sampling_period_is_not_a_measurement() {
    let y = [-1., 1., -1., 1., -1., 1., -1., 1.];
    for dt in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(stats(&y, dt).period.is_none());
        assert!(phase(&y, &y, dt).is_none());
        assert!(spectrum(&y, dt).is_empty());
    }
}
#[test]
fn model_syntax_is_not_repaired_silently() {
    for model in ["D(IS=1e-14", "D IS=1e-14)", "D(IS==1e-14)"] {
        assert!(
            import(&format!("audit\nD1 a 0 m\n.model m {model}\n.end")).is_err(),
            "{model}"
        );
    }
}
#[test]
#[cfg_attr(not(ngspice_configured), ignore = "set VOLTSPACE_NGSPICE")]
fn same_ground_probe() {
    let bin = std::env::var_os("VOLTSPACE_NGSPICE").expect("VOLTSPACE_NGSPICE");
    let (c, cfg) = import(FILTER).unwrap();
    let ng = NgspiceBackend::new(bin.into()).unwrap();
    for req in [
        Analysis::OperatingPoint,
        Analysis::Ac {
            drives: [(c.components[0].id, Phasor::i())].into(),
            frequencies: vec![10.],
        },
    ] {
        let run = |backend: &dyn SimulationBackend| {
            backend
                .run(&c, cfg, [cfg.ground; 2], &req, &Control::default())
                .unwrap()
        };
        assert_eq!(run(&ng), run(&NativeRustBackend));
    }
}

fn check(name: &str, got: f64, reference: f64, atol: f64, rtol: f64) {
    let delta = (got - reference).abs();
    let relative = if reference == 0. {
        None
    } else {
        Some(delta / reference.abs())
    };
    println!("AUDIT {name} got={got:.12e} abs={delta:.6e} rel={relative:?}");
    assert!(
        delta <= atol + rtol * reference.abs(),
        "{name} {got} vs {reference}"
    );
}
#[test]
fn ac_transient_and_nonzero_inductor_current() {
    let (c, cfg) = import(FILTER).unwrap();
    let drives = [(c.components[0].id, 1_f64.into())].into();
    let cap = c.components[2].id;
    let mut max_error = 0_f64;
    for hz in grid(1., 1e5, 121, true).unwrap() {
        let s = solve_ac(&c, cfg, hz, &drives).unwrap();
        let target = 1. / Phasor::new(1., std::f64::consts::TAU * hz * 0.001);
        let got = s.branches[&cap][0].voltage;
        let err = (got - target).norm();
        assert!(err.is_finite());
        max_error = max_error.max(err);
        let balance: Phasor = s.branches.values().flatten().map(|p| p.power()).sum();
        assert!(balance.norm() < 1e-14);
    }
    check("RC_max_complex_V", max_error, 0., 1e-12, 0.);
    for method in [Method::BackwardEuler, Method::Trapezoidal] {
        let opt = Transient {
            initial: Some([(cap, 0.3)].into()),
            method,
            stop: 0.001,
            tolerance: 1e-5,
            ..Default::default()
        };
        let result = simulate(&c, cfg, &opt, &Control::default()).unwrap();
        check(
            &format!("{method:?}_V"),
            result.last().unwrap().state.branches[&cap][0].voltage,
            1. - 0.7 / 1_f64.exp(),
            if method == Method::BackwardEuler {
                1e-3
            } else {
                1e-4
            },
            0.,
        );
    }
    let (c, cfg) = import("RL\nV1 a 0 0\nR1 a b 100\nL1 b 0 100m\n.end").unwrap();
    let id = c.components[2].id;
    let opt = Transient {
        stop: 0.001,
        initial: Some([(id, -0.01)].into()),
        tolerance: 1e-6,
        ..Default::default()
    };
    let result = simulate(&c, cfg, &opt, &Control::default()).unwrap();
    check(
        "RL_IC_A",
        result[0].state.branches[&id][0].current,
        -0.01,
        1e-14,
        0.,
    );
    check(
        "RL_tau_A",
        result.last().unwrap().state.branches[&id][0].current,
        -0.01 / 1_f64.exp(),
        0.,
        1e-4,
    );
}

#[test]
fn field_and_heat_references() {
    use voltspace_physics::{em::*, thermal::Experiment};
    let wire = Source::Wire {
        at: V::zeros(),
        axis: V::z(),
        amps: 1.,
    };
    let b = wire.at(V::x(), Medium::VACUUM).unwrap().b;
    check(
        "wire_CODATA_T",
        b.y,
        1.256_637_061_27e-6 / std::f64::consts::TAU,
        0.,
        2e-10,
    );
    let p = Square::sample(
        32,
        1.,
        Medium::VACUUM,
        |x, y| 1. + x * x + 2. * y * y,
        |_, _| -6. * 8.854_187_818_8e-12,
    )
    .unwrap();
    let u = Electrostatic.solve(&p).unwrap();
    let mut max_error = 0_f64;
    for i in 0..=32 {
        for j in 0..=32 {
            let expected = 1. + ((i * i + 2 * j * j) as f64) / 1024.;
            let error = (u.value(i, j).unwrap() - expected).abs();
            assert!(error.is_finite());
            max_error = max_error.max(error);
        }
    }
    check("Poisson_max_V", max_error, 0., 1e-7, 0.);
    let (c, cfg) = import("P\nV1 a 0 5\nR1 a 0 1k\n.end").unwrap();
    let id = c.components[1].id;
    let s = voltspace_solver::solve(&c, cfg).unwrap();
    let mut h = Experiment::new(&c, 20.);
    let profile = &mut h.parts.get_mut(&id).unwrap().profile;
    profile.capacity = 0.1;
    profile.resistance = 100.;
    profile.slope = 0.;
    for _ in 0..1000 {
        h.advance(&c, &s, 0.01).unwrap();
    }
    check(
        "thermal_delta_K",
        h.parts[&id].mean() - 20.,
        2.5 * (1. - (-1_f64).exp()),
        0.001,
        0.,
    );
}
fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 16
}
#[test]
fn property_parallel_permutation_and_scaling() {
    let mut seed = 0x5eed;
    let mut worst = [0_f64; 4];
    for _ in 0..256 {
        let v = (next(&mut seed) % 2001) as f64 / 100. - 10.;
        let mut deck = format!("generated\nV1 a 0 {v}\n");
        let mut g = 0.;
        for k in 0..2 + next(&mut seed) % 12 {
            let r = 10. + (next(&mut seed) % 9990) as f64;
            g += 1. / r;
            deck.push_str(&format!("R{k} a 0 {r}\n"));
        }
        let (mut c, cfg) = import(&(deck + ".end")).unwrap();
        let src = c.components[0].id;
        for scale in [1., 10.] {
            let s = voltspace_solver::solve(&c, cfg).unwrap();
            let ports: Vec<_> = c.components.iter().map(|x| s.branches[&x.id][0]).collect();
            let errs = [
                (s.amperes[&src] + v * g / scale).abs(),
                ports.iter().map(|p| p.current).sum::<f64>().abs(),
                ports
                    .iter()
                    .map(|p| (p.voltage - v).abs())
                    .fold(0., f64::max),
                ports.iter().map(|p| p.watts).sum::<f64>().abs(),
            ];
            for (w, e) in worst.iter_mut().zip(errs) {
                assert!(e < 1e-11);
                *w = w.max(e);
            }
            c.components.reverse();
            for d in &mut c.components {
                if d.id != src {
                    d.parameter.value_si *= 10.;
                }
            }
        }
    }
    println!("AUDIT max Ohm_A KCL_A KVL_V power_W {worst:?}");
}

#[test]
fn mutation_fuzz_local_formats() {
    use voltspace_project::{archive::Bundle, kicad};
    type Pack = Bundle<Vec<u32>, Vec<f64>>;
    let pack = Pack {
        project: voltspace_labs::divider().unwrap(),
        session: vec![1],
        results: vec![1.5],
    };
    let bytes = pack.encode().unwrap();
    Pack::decode(&bytes).unwrap();
    let mut seed = 0x5eed;
    for _ in 0..2048 {
        let mut data = bytes.clone();
        let k = next(&mut seed) as usize % data.len();
        data[k] ^= 1 << (next(&mut seed) % 8);
        assert!(Pack::decode(&data).is_err(), "accepted bit flip at {k}");
        assert!(Pack::decode(&bytes[..k]).is_err());
        let mut text = FILTER.as_bytes().to_vec();
        for _ in 0..1 + next(&mut seed) % 6 {
            let k = next(&mut seed) as usize % text.len();
            text[k] = next(&mut seed) as u8;
        }
        let text = String::from_utf8_lossy(&text);
        if let Ok((c, cfg)) = import(&text) {
            c.validate(cfg).unwrap();
        }
        let _ = kicad::import(&format!("(kicad_pcb {text})"), &pack.project);
    }
}
