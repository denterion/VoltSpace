use std::{hint::black_box, time::Instant};
use voltspace_circuit::{Circuit, ComponentDefinition::*, ElectricalNode};
use voltspace_components::{builtins, instantiate, make};
use voltspace_core::{Id, SimulationConfig};

fn measure(label: &str, c: &Circuit, config: SimulationConfig, reps: u32) {
    let sample = voltspace_solver::solve(c, config).unwrap().convergence;
    let start = Instant::now();
    for _ in 0..reps {
        black_box(voltspace_solver::solve(black_box(c), config).unwrap());
    }
    println!(
        "{label} n={} sparse={} iterations={} runs={reps} mean={:?}",
        sample.unknowns,
        sample.sparse,
        sample.iterations,
        start.elapsed() / reps
    );
}
fn main() {
    let p = voltspace_labs::divider().unwrap();
    measure("divider", &p.circuit, p.simulation, 10000);
    let g = p.simulation.ground;
    let mut c = Circuit {
        nodes: vec![ElectricalNode {
            id: g,
            name: "GND".into(),
        }],
        components: vec![],
        wires: vec![],
    };
    for i in 1..=200 {
        let a = Id::new_v4();
        let b = c.nodes[i - 1].id;
        c.nodes.push(ElectricalNode {
            id: a,
            name: format!("N{i}"),
        });
        c.components
            .push(make(Resistor, format!("R{i}"), [a, b], 1000.));
        if [2, 32, 64, 200].contains(&i) {
            c.components
                .push(make(VoltageSource, "V1".into(), [a, g], 5.));
            measure("chain", &c, p.simulation, 200);
            if i == 2 {
                let d = builtins().iter().find(|s| s.model == Shockley).unwrap();
                c.components.push(instantiate(d, "D1".into(), vec![b, g]));
                measure("diode", &c, p.simulation, 500);
                c.components.pop();
            }
            c.components.pop();
        }
    }
}
