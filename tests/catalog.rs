use voltspace_api::{Command, Session, scene};
use voltspace_circuit::{ComponentDefinition::*, ElectricalNode};
use voltspace_components::{Spec, builtins, instantiate, make};
use voltspace_core::{Error, Id};
use voltspace_project::Project;
use voltspace_solver::solve;

fn find(id: &str) -> &'static Spec {
    builtins()
        .iter()
        .find(|p| p.id == format!("vs.{id}"))
        .unwrap()
}
fn node(p: &mut Project) -> Id {
    let id = Id::new_v4();
    p.circuit.nodes.push(ElectricalNode {
        id,
        name: format!("N{}", p.circuit.nodes.len()),
    });
    p.layout.positions.insert(id, [0.; 3]);
    id
}
fn supply(p: &mut Project, v: f64) -> Id {
    let id = node(p);
    p.circuit.components.push(make(
        VoltageSource,
        format!("V{}", p.circuit.nodes.len()),
        [id, p.simulation.ground],
        v,
    ));
    id
}
#[test]
fn teaching_parts_follow_their_dc_models() {
    for (name, v, expected) in [
        ("shunt", 0.1, 1.),
        ("load", 5., 0.05),
        ("r220", 2.2, 0.01),
        ("r680", 3.4, 0.005),
        ("r2200", 2.2, 0.001),
        ("r100k", 10., 0.0001),
        ("r4700", 4.7, 0.001),
        ("r10000", 3.3, 0.00033),
        ("ceramic", 5., 0.),
        ("schottky", 0.5, 0.02 + 5e-11),
        ("diode-pwl", 0.5, 5e-11),
        ("diode-pwl", -1., -1e-10),
    ] {
        let mut p = Project::blank("Fixture".into());
        let a = supply(&mut p, v);
        let c = instantiate(find(name), "X1".into(), vec![a, p.simulation.ground]);
        let id = c.id;
        p.circuit.components.push(c);
        let s = solve(&p.circuit, p.simulation).unwrap();
        assert!(
            (s.branches[&id][0].current - expected).abs() < 1e-12,
            "{name}"
        );
    }
}
#[test]
fn complete_catalog_roundtrip_and_blocking() {
    assert_eq!(builtins().len(), 138);
    assert_eq!(
        builtins().iter().filter(|s| s.model.supported()).count(),
        80
    );
    assert_eq!(
        builtins()
            .iter()
            .filter(|s| s.category == voltspace_components::Category::Digital)
            .count(),
        55
    );
    // The full library exceeds the 256-node project budget. Keep the
    // original 65-part stress case and round-trip additional presets too.
    for batch in builtins().chunks(65) {
        let mut scene = Project::blank("Catalog batch".into());
        for (i, spec) in batch.iter().enumerate() {
            spec.validate().unwrap();
            let mut p = Project::blank("Validation".into());
            let id = scene::place_spec(&mut p, spec, [0.; 3]);
            p.validate().unwrap();
            let c = &p.circuit.components[0];
            assert_eq!(c.id, id);
            assert_eq!(c.terminals.len(), spec.pins.len());
            let result = solve(&p.circuit, p.simulation);
            if !spec.model.supported() {
                assert!(matches!(result,Err(Error::Unsupported(ref s)) if s.contains(&spec.id)));
                assert!(matches!(
                    voltspace_spice::export(&p.circuit, p.simulation),
                    Err(Error::Unsupported(_))
                ));
            } else {
                assert!(!matches!(result, Err(Error::Unsupported(_))));
            }
            scene::place_spec(
                &mut scene,
                spec,
                [(i % 7) as f32 * 3., (i / 7) as f32 * 4., 0.],
            );
        }
        let file = std::env::temp_dir().join(format!("catalog-{}.volt.json", Id::new_v4()));
        scene.save(&file).unwrap();
        let loaded = Project::load(&file).unwrap();
        std::fs::remove_file(file).unwrap();
        assert_eq!(loaded, scene);
    }
    let mut s = Session::new(voltspace_labs::divider().unwrap()).unwrap();
    let mut next = s.project().clone();
    scene::place_spec(&mut next, find("opamp"), [0.; 3]);
    s.execute(Command::Replace(next)).unwrap();
    assert_eq!(s.project().version, 3);
    s.undo();
    assert_eq!(s.project().version, 1);
}
#[test]
fn analog_ports_and_potentiometer() {
    let mut p = Project::blank("Analog".into());
    let a = supply(&mut p, 4.);
    let b = node(&mut p);
    let w = node(&mut p);
    let g = p.simulation.ground;
    let mut pot = instantiate(find("potentiometer"), "RV1".into(), vec![a, g, w]);
    pot.wiper = Some(0.25);
    p.circuit.components.push(pot);
    p.circuit
        .components
        .push(instantiate(find("vcvs"), "E1".into(), vec![b, g, w, g]));
    let s = solve(&p.circuit, p.simulation).unwrap();
    super::near(s.volts[&w], 3.);
    super::near(s.volts[&b], 6.);
    p.circuit.components.pop();
    p.circuit
        .components
        .push(instantiate(find("vccs"), "G1".into(), vec![b, g, w, g]));
    p.circuit
        .components
        .push(make(Resistor, "R1".into(), [b, g], 100.));
    let s = solve(&p.circuit, p.simulation).unwrap();
    super::near(s.volts[&b], -3.);
    let mut copied = p.clone();
    let ids = scene::paste(&mut copied, &p, &[p.circuit.components[1].id], [5., 0., 0.]);
    scene::transform(&mut copied, &ids, |[x, y, z]| [x, y, z + 1.]);
    copied.validate().unwrap();
    let copy = copied.circuit.components.last().unwrap();
    assert_eq!(copy.terminals.len(), 3);
    assert_eq!(copy.wiper, Some(0.25));
    assert!(
        copy.all_nodes()
            .all(|n| copied.layout.positions[&n][2] == 1.)
    );
}
#[test]
fn digital_truth_tables_and_indicator() {
    for (name, expected) in [
        ("and", [0, 0, 0, 1]),
        ("or", [0, 1, 1, 1]),
        ("not", [1, 1, 0, 0]),
        ("nor", [1, 0, 0, 0]),
        ("nand", [1, 1, 1, 0]),
        ("xor", [0, 1, 1, 0]),
    ] {
        for (i, y) in expected.into_iter().enumerate() {
            let mut p = Project::blank("Logic".into());
            let g = p.simulation.ground;
            let out = node(&mut p);
            let a = supply(&mut p, if i >= 2 { 5. } else { 0. });
            let b = supply(&mut p, if i % 2 == 1 { 5. } else { 0. });
            let mut ports = vec![out, g, a];
            if name != "not" {
                ports.push(b);
            }
            p.circuit
                .components
                .push(instantiate(find(name), "U1".into(), ports));
            p.circuit.components.push(instantiate(
                find("logic-indicator"),
                "H1".into(),
                vec![out, g],
            ));
            let s = solve(&p.circuit, p.simulation).unwrap();
            super::near(s.volts[&out], 5. * y as f64);
        }
    }
}
#[test]
fn contact_modes_and_dc_short() {
    let mut p = Project::blank("Contact".into());
    let a = supply(&mut p, 1.);
    let b = node(&mut p);
    let g = p.simulation.ground;
    p.circuit
        .components
        .push(instantiate(find("inductor"), "L1".into(), vec![a, b]));
    let contact = instantiate(find("switch"), "S1".into(), vec![b, g]);
    let id = contact.id;
    p.circuit.components.push(contact);
    for (value, expected) in [(0., 1e-9), (1., 100.)] {
        p.circuit.components.last_mut().unwrap().parameter.value_si = value;
        let s = solve(&p.circuit, p.simulation).unwrap();
        super::near(s.volts[&b], 1.);
        super::near(s.amperes[&id], expected);
    }
    p.circuit.components.last_mut().unwrap().parameter.value_si = 0.4;
    assert!(p.validate().is_err());
}

#[test]
fn expanded_logic_catalog_drives_real_nets() {
    use voltspace_solver::digital::{Settings, Stimulus, layout, simulate, truth_table};
    for spec in builtins()[95..117].iter().chain(&builtins()[132..138]) {
        let mut p = Project::blank(spec.en.clone());
        scene::place_spec(&mut p, spec, [0.; 3]);
        let c = &p.circuit.components[0];
        let (_, input, output) = layout(&spec.id).unwrap();
        let node = |key: &str| c.terminals[spec.pins.iter().position(|k| k == key).unwrap()].node;
        let rows = truth_table(&spec.id).unwrap();
        let mut cfg = Settings {
            stop_ns: rows.len() as u64 * 40,
            ..Default::default()
        };
        for (i, (x, _)) in rows.iter().enumerate() {
            for (key, &value) in input.split_whitespace().zip(x) {
                cfg.stimuli.push(Stimulus {
                    ns: i as u64 * 40,
                    node: node(key),
                    value,
                });
            }
        }
        let trace = simulate(&p.circuit, p.simulation, &cfg).unwrap();
        assert!(trace.conflicts.is_empty());
        for (i, (_, y)) in rows.iter().enumerate() {
            for (key, &value) in output.split_whitespace().zip(y) {
                assert_eq!(
                    trace.sample(node(key), i as u64 * 40 + 30).unwrap().value,
                    value,
                    "{} {key} {i}",
                    spec.id
                );
            }
        }
    }
}
