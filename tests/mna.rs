use voltspace_circuit::{Circuit, ComponentDefinition::*, ElectricalNode};
use voltspace_components::{builtins, instantiate, make};
use voltspace_core::{Error, Id, SimulationConfig};
use voltspace_solver::{Strategy, solve, solve_with};

fn id(i: usize) -> Id {
    Id::from_u128(1 + i as u128)
}
fn cfg() -> SimulationConfig {
    SimulationConfig {
        ground: id(0),
        relative_tolerance: 1e-10,
    }
}
fn empty(n: usize) -> Circuit {
    Circuit {
        nodes: (0..=n)
            .map(|i| ElectricalNode {
                id: id(i),
                name: format!("N{i}"),
            })
            .collect(),
        components: vec![],
        wires: vec![],
    }
}
fn device(kind: &str, name: &str, pins: &[usize]) -> voltspace_circuit::Component {
    let spec = builtins()
        .iter()
        .find(|s| s.id == format!("vs.{kind}"))
        .unwrap();
    instantiate(spec, name.into(), pins.iter().copied().map(id).collect())
}
// Restricted fixture syntax shared with ngspice. No user input or project files.
fn fixture(n: usize, deck: &str) -> Circuit {
    let mut c = empty(n);
    for line in deck.lines() {
        let t: Vec<_> = line.split_whitespace().collect();
        let pin = |k: usize| t[k].parse::<usize>().unwrap();
        let name = t[0];
        let part = match name.as_bytes()[0] {
            b'D' => device("diode", name, &[pin(1), pin(2)]),
            b'Q' => device(t[4], name, &[pin(1), pin(3), pin(2)]),
            x => make(
                match x {
                    b'R' => Resistor,
                    b'V' => VoltageSource,
                    b'I' => CurrentSource,
                    _ => panic!(),
                },
                name.into(),
                [id(pin(1)), id(pin(2))],
                t[3].parse().unwrap(),
            ),
        };
        c.components.push(part);
    }
    c
}
const VT: f64 = 1.380649e-23 * 300.15 / 1.602176634e-19;
fn reference(deck: &str, expr: &str) -> f64 {
    let bin =
        std::path::PathBuf::from(std::env::var_os("VOLTSPACE_NGSPICE").expect("VOLTSPACE_NGSPICE"));
    assert!(
        bin.is_absolute() && bin.is_file(),
        "expected absolute ngspice executable path"
    );
    let path = std::env::temp_dir().join(format!("vs-{}.cir", Id::new_v4()));
    let is = 1e-3 / (0.7 / VT).exp_m1();
    let input = format!(
        "VoltSpace reference\n{deck}\n.model ds D(is={is:e} n=1)\n.model npn npn(is=1e-14 bf=100 br=1)\n.model pnp pnp(is=1e-14 bf=100 br=1)\n.options reltol=1e-12 abstol=1e-16 vntol=1e-14 gmin=1e-18\n.control\nset numdgt=16\nop\nlet answer = {expr}\nprint answer\nquit\n.endc\n.end\n"
    );
    std::fs::write(&path, input).unwrap();
    let out = std::process::Command::new(bin)
        .args(["-n", "-b"])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(out.status.success(), "{out:?}");
    let log = String::from_utf8_lossy(&out.stdout);
    log.lines()
        .find_map(|s| s.strip_prefix("answer = "))
        .unwrap_or_else(|| panic!("{out:?}"))
        .trim()
        .parse()
        .unwrap()
}
#[test]
fn analytical_and_spice() {
    dc_cases(false);
}
#[test]
#[cfg_attr(not(ngspice_configured), ignore = "set VOLTSPACE_NGSPICE")]
fn ngspice_dc_cases() {
    dc_cases(true);
}
fn dc_cases(external: bool) {
    let ic = 1e-14 * ((0.6 / VT).exp_m1() - 2. * (-1.4 / VT).exp_m1());
    let divider = "V1 1 0 9\nR1 1 2 1000\nR2 2 0 2000";
    let parallel = "V1 1 0 7\nR1 1 0 330\nR2 1 0 470";
    for (name, n, deck, expr, expected) in [
        ("Ohm", 1, "V1 1 0 5\nR1 1 0 330", "-i(v1)", 5. / 330.),
        ("Series", 2, divider, "-i(v1)", 0.003),
        ("Parallel", 1, parallel, "-i(v1)", 7. / 330. + 7. / 470.),
        ("Divider", 2, divider, "v(2)", 6.),
        (
            "Wheatstone",
            3,
            "V1 1 0 10\nR1 1 2 1000\nR2 2 0 1000\nR3 1 3 1000\nR4 3 0 2000\nR5 2 3 1000",
            "v(3)-v(2)",
            10. / 13.,
        ),
        (
            "KCL",
            1,
            parallel,
            "v(1)/330+v(1)/470",
            7. / 330. + 7. / 470.,
        ),
        ("KVL", 2, divider, "v(1,2)+v(2)", 9.),
        ("Power", 1, parallel, "-v(1)*i(v1)", 49. / 330. + 49. / 470.),
        (
            "Thevenin",
            2,
            "V1 1 0 6\nR1 1 2 500\nR2 2 0 1200",
            "v(2)",
            6. * 12. / 17.,
        ),
        (
            "Norton",
            2,
            "I1 0 2 0.012\nR1 2 0 500\nR2 2 0 1200\nR3 1 0 1",
            "v(2)",
            6. * 12. / 17.,
        ),
        (
            "Shockley",
            2,
            "V1 1 0 1.7\nR1 1 2 1000\nD1 2 0 ds",
            "v(2)",
            0.7,
        ),
        (
            "Injection",
            1,
            "I1 0 1 0.0037\nD1 1 0 ds",
            "v(1)",
            VT * (3.7 * (0.7 / VT).exp_m1()).ln_1p(),
        ),
        ("NPN", 2, "V1 1 0 2\nV2 2 0 0.6\nQ1 1 2 0 npn", "-i(v1)", ic),
        (
            "PNP",
            2,
            "V1 1 0 -2\nV2 2 0 -0.6\nQ1 1 2 0 pnp",
            "-i(v1)",
            -ic,
        ),
    ] {
        let c = fixture(n, deck);
        let s = solve(&c, cfg()).unwrap();
        let port = |i: usize| s.branches[&c.components[i].id][0];
        let got = match expr {
            "-i(v1)" => -port(0).current,
            "v(1)" => s.volts[&id(1)],
            "v(2)" => s.volts[&id(2)],
            "v(3)-v(2)" => s.volts[&id(3)] - s.volts[&id(2)],
            "v(1)/330+v(1)/470" => {
                let sum = port(1).current + port(2).current;
                assert!((sum + port(0).current).abs() < 1e-14);
                sum
            }
            "v(1,2)+v(2)" => port(1).voltage + port(2).voltage,
            "-v(1)*i(v1)" => port(1).watts + port(2).watts,
            _ => unreachable!(),
        };
        assert!(s.power_balance_w.abs() < 1e-12);
        let compare = |label: &str, target: f64, limit: f64| {
            let abs = (got - target).abs();
            let rel = abs / target.abs();
            println!("REF {name} {label} {got:.12e} {target:.12e} {abs:.4e} {rel:.4e}");
            assert!(rel < limit, "{name}: {rel}");
        };
        if external {
            let spice = reference(deck, expr);
            compare(
                "ngspice",
                spice,
                if matches!(name, "NPN" | "PNP" | "Shockley" | "Injection") {
                    2e-5
                } else {
                    1e-10
                },
            );
        } else {
            compare("analytic", expected, 1e-10);
        }
    }
}
#[test]
fn continuation_returns_unmodified_solution() {
    let c = fixture(2, "V1 1 0 1.7\nR1 1 2 1000\nD1 2 0 ds");
    for strategy in [
        Strategy::Direct,
        Strategy::SourceStepping,
        Strategy::GminStepping,
    ] {
        let s = solve_with(&c, cfg(), strategy).unwrap();
        assert!((s.volts[&id(2)] - 0.7).abs() < 1e-12);
        assert!(s.convergence.max_kcl_a < 1e-14);
        match strategy {
            Strategy::SourceStepping => assert_eq!(s.convergence.source_steps, 16),
            Strategy::GminStepping => assert_eq!(s.convergence.gmin_steps, 7),
            _ => assert!(s.convergence.damped_steps > 0),
        }
    }
}
#[test]
fn ideal_contact_and_failures() {
    let mut c = fixture(2, "V1 1 0 5\nR1 2 0 1000");
    c.components.push(device("ideal-switch", "S1", &[1, 2]));
    assert_eq!(solve(&c, cfg()).unwrap().volts[&id(2)], 0.);
    c.components[2].parameter.value_si = 1.;
    let s = solve(&c, cfg()).unwrap();
    assert_eq!(s.volts[&id(2)], 5.);
    assert!((s.amperes[&c.components[2].id] - 0.005).abs() < 1e-14);
    assert!(matches!(
        solve(
            &c,
            SimulationConfig {
                ground: id(8),
                ..cfg()
            }
        ),
        Err(Error::MissingGround)
    ));
    c.components[1].parameter.value_si = 0.;
    assert!(matches!(solve(&c, cfg()), Err(Error::InvalidValue(_))));
    assert!(matches!(
        solve(&fixture(1, "V1 1 0 1\nV2 1 0 1"), cfg()),
        Err(Error::Singular)
    ));
}
#[test]
fn impossible_reverse_bias_and_logic_cycle_are_rejected() {
    let c = fixture(1, "I1 1 0 0.001\nD1 1 0 ds");
    assert!(solve(&c, cfg()).is_err());
    let mut c = empty(1);
    c.components.push(device("not", "U1", &[1, 0, 1]));
    assert!(matches!(solve(&c, cfg()), Err(Error::NoConvergence(32))));
}
#[test]
fn saturated_bjt_ports_and_polarity() {
    for (model, sign) in [("npn", 1.), ("pnp", -1.)] {
        let mut c = fixture(2, "V1 1 0 0.05\nV2 2 0 0.65");
        for v in &mut c.components {
            v.parameter.value_si *= sign;
        }
        let q = device(model, "Q1", &[1, 0, 2]);
        let key = q.id;
        c.components.push(q);
        let s = solve(&c, cfg()).unwrap();
        let ports = &s.branches[&key];
        let f = 1e-14 * (0.65 / VT).exp_m1();
        let r = 1e-14 * (0.60 / VT).exp_m1();
        assert!((ports[0].current - sign * (f - 2. * r)).abs() < 1e-14);
        assert!((ports[1].current - sign * (f / 100. + r)).abs() < 1e-14);
        assert!(s.power_balance_w.abs() < 1e-14);
    }
}
#[test]
fn generated_series_networks() {
    // Product of topology, polarity and impedance scales, including sparse crossover.
    for n in [2, 3, 7, 31, 62, 63, 64, 100, 200] {
        for v in [-7., 0.125, 11.] {
            for scale in [0.1, 1000., 1e8] {
                let mut c = empty(n);
                c.components
                    .push(make(VoltageSource, "V1".into(), [id(n), id(0)], v));
                let mut total = 0.;
                for i in 1..=n {
                    let r = scale * ((i * 17) % 11 + 1) as f64;
                    total += r;
                    c.components
                        .push(make(Resistor, format!("R{i}"), [id(i), id(i - 1)], r));
                }
                let s = solve(&c, cfg()).unwrap();
                assert_eq!(s.convergence.sparse, n + 1 >= 64);
                for part in &c.components[1..] {
                    assert!((s.amperes[&part.id] * total / v - 1.).abs() < 1e-9);
                }
                c.components.reverse();
                let t = solve(&c, cfg()).unwrap();
                for (k, u) in s.volts {
                    assert!((u - t.volts[&k]).abs() < 1e-9);
                }
            }
        }
    }
}
