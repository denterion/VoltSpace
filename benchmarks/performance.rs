use criterion::Criterion;
use std::{hint::black_box, time::Duration};
use voltspace_circuit::{ComponentDefinition::*, ElectricalNode, Wire};
use voltspace_components::{builtins, instantiate, make};
use voltspace_core::Id;
use voltspace_project::{Project, archive::Bundle};
use voltspace_solver::{
    profiling::Prepared,
    solve,
    transient::{Transient, simulate},
};

fn chain(n: usize, base: u128) -> Project {
    let id = |i: usize| Id::from_u128(base + i as u128 + 1);
    let mut p = Project::blank("Chain".into());
    p.circuit.nodes.clear();
    p.layout.positions.clear();
    p.simulation.ground = id(0);
    for i in 0..n {
        let a = id(i);
        p.circuit.nodes.push(ElectricalNode {
            id: a,
            name: format!("N{i}"),
        });
        p.layout
            .positions
            .insert(a, [(i % 10) as f32, (i / 10) as f32, 0.]);
        let mut d = if i == 0 {
            make(VoltageSource, "V1".into(), [id(n - 1), a], 5.)
        } else {
            make(Resistor, format!("R{i}"), [a, id(i - 1)], 1000.)
        };
        d.id = id(n + 3 * i);
        for (j, t) in d.terminals.iter_mut().enumerate() {
            t.id = id(n + 3 * i + 1 + j);
        }
        p.circuit.components.push(d);
    }
    p
}
fn main() {
    let mut c = Criterion::default()
        .without_plots()
        .sample_size(15)
        .warm_up_time(Duration::from_millis(250))
        .measurement_time(Duration::from_millis(750))
        .configure_from_args();
    for n in [10, 100, 1000, 10000] {
        let blocks: Vec<_> = (0..(n / 100).max(1))
            .map(|k| chain(n.min(100), k as u128 * 1000))
            .collect();
        let p = &blocks[0];
        let solved = solve(&p.circuit, p.simulation).unwrap();
        assert!(
            (solved.amperes[&p.circuit.components[1].id] - 0.005 / (n.min(100) - 1) as f64).abs()
                < 1e-12
        );
        let prep: Vec<_> = blocks
            .iter()
            .map(|p| Prepared::new(&p.circuit, p.simulation).unwrap())
            .collect();
        let systems: Vec<_> = prep.iter().map(|t| t.stamp().unwrap()).collect();
        c.bench_function(&format!("topology_{n}"), |b| {
            b.iter(|| {
                for p in &blocks {
                    black_box(Prepared::new(&p.circuit, p.simulation).unwrap());
                }
            })
        });
        c.bench_function(&format!("stamp_{n}"), |b| {
            b.iter(|| {
                for t in &prep {
                    black_box(t.stamp().unwrap());
                }
            })
        });
        c.bench_function(&format!("lu_{n}"), |b| {
            b.iter(|| {
                for s in &systems {
                    black_box(s.correction().unwrap());
                }
            })
        });
        c.bench_function(&format!("dc_{n}"), |b| {
            b.iter(|| {
                for p in &blocks {
                    black_box(solve(&p.circuit, p.simulation).unwrap());
                }
            })
        });
    }
    let mut wired = chain(100, 0);
    for i in 1..100 {
        wired.circuit.wires.push(Wire {
            id: Id::from_u128(500 + i as u128),
            nodes: [wired.circuit.nodes[i].id, wired.circuit.nodes[i - 1].id],
        });
    }
    c.bench_function("net_union_100", |b| {
        b.iter(|| wired.circuit.nets(wired.simulation).unwrap())
    });
    let mut p = chain(3, 0);
    let nodes = p.circuit.components[1].nodes();
    p.circuit.components[1] = instantiate(
        builtins().iter().find(|s| s.model == Shockley).unwrap(),
        "D1".into(),
        nodes.to_vec(),
    );
    let dc = || solve(&p.circuit, p.simulation).unwrap();
    println!("diode {:?}", dc().convergence);
    c.bench_function("diode", |b| b.iter(dc));
    p.circuit.components[1] = make(Capacitor, "C1".into(), nodes, 1e-6);
    let rc = || {
        simulate(
            &p.circuit,
            p.simulation,
            &Transient::default(),
            &Default::default(),
        )
        .unwrap()
    };
    let samples = rc();
    println!(
        "rc samples={} final={:.15}",
        samples.len(),
        samples.last().unwrap().state.volts[&nodes[0]]
    );
    c.bench_function("rc", |b| b.iter(rc));
    type File = Bundle<serde_json::Value, serde_json::Value>;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/examples/divider.voltspace");
    c.bench_function("load", |b| b.iter(|| File::load(&path).unwrap()));
    let (rc, cfg) = voltspace_spice::import("RC\nV1 a 0 1\nR1 a b 1k\nC1 b 0 1u\n.end").unwrap();
    let drives = [(rc.components[0].id, 1_f64.into())].into();
    let hz = 1000. / std::f64::consts::TAU;
    let cutoff = || voltspace_solver::ac::solve_ac(&rc, cfg, black_box(hz), &drives).unwrap();
    let u = cutoff().branches[&rc.components[2].id][0].voltage;
    assert!((u.re - 0.5).abs() < 1e-12 && (u.im + 0.5).abs() < 1e-12);
    c.bench_function("ac_rc_cutoff", |b| b.iter(cutoff));
    use voltspace_solver::analysis::{
        Analysis, Control, NativeRustBackend, SimulationBackend, grid,
    };
    let (diode, cfg) = voltspace_spice::import(
        "diode filter\nV1 a 0 1\nR1 a b 1k\nD1 b 0 m\nC1 b 0 1u\n.model m D(IS=1e-14 N=1)\n.end",
    )
    .unwrap();
    let request = Analysis::Ac {
        drives: [(diode.components[0].id, 1_f64.into())].into(),
        frequencies: grid(10., 1e5, 121, true).unwrap(),
    };
    let sweep = || {
        NativeRustBackend
            .run(
                &diode,
                cfg,
                diode.components[2].nodes(),
                &request,
                &Control::default(),
            )
            .unwrap()
    };
    let points = sweep();
    assert_eq!(points.len(), 121);
    assert!(points[0].1.norm() > points[120].1.norm());
    c.bench_function("ac_diode_sweep_121", |b| b.iter(sweep));
    c.final_summary();
}
