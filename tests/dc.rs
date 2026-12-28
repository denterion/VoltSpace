use voltspace_api::{Command, Event, Session};
use voltspace_circuit::{ComponentDefinition::*, ElectricalNode, Wire};
use voltspace_components::make;
use voltspace_core::{Error, Id};
use voltspace_labs::{divider, sweep};
use voltspace_project::{Project, Settings};
use voltspace_solver::solve;

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-11, "{a} != {b}");
}

#[test]
fn divider_obeys_kcl_and_power_balance() {
    let p = divider().unwrap();
    let result = solve(&p.circuit, p.simulation).unwrap();
    let [supply, r1, r2] = std::array::from_fn(|i| &p.circuit.components[i]);
    let v = |c: &voltspace_circuit::Component| {
        voltspace_instruments::voltage(&result, c.nodes()).unwrap()
    };
    let i =
        |c: &voltspace_circuit::Component| voltspace_instruments::current(&result, c.id).unwrap();
    near(v(r2), 6.);
    near(v(r1), 3.);
    near(i(supply), -0.003);
    near(i(r1), i(r2));
    near(voltspace_physics::dc_state(v(r2), i(r2)).watts, 0.018);
    near(p.circuit.components.iter().map(|c| v(c) * i(c)).sum(), 0.);
    assert!(result.relative_residual < 1e-12);
    assert_eq!(p.circuit.nets(p.simulation).unwrap().len(), 3);
}

#[test]
fn current_injection_and_parallel_resistors() {
    let mut p = divider().unwrap();
    let ends = p.circuit.components[0].nodes();
    p.circuit.components = vec![
        make(CurrentSource, "I1".into(), ends, -0.01),
        make(Resistor, "R1".into(), ends, 1000.),
        make(Resistor, "R2".into(), ends, 1000.),
    ];
    p.circuit.nodes.retain(|n| ends.contains(&n.id));
    p.circuit.wires.clear();
    let result = solve(&p.circuit, p.simulation).unwrap();
    near(result.volts[&ends[0]], 5.);
}

#[test]
fn floating_net_and_voltage_loops_rejected() {
    let mut p = divider().unwrap();
    let ends = p.circuit.components[0].nodes();
    let check = |p: &Project, kind: &str| {
        assert!(matches!(
            (solve(&p.circuit, p.simulation), kind),
            (Err(Error::Floating(_)), "floating")
                | (Err(Error::Short(_)), "short")
                | (Err(Error::Conflict(_)), "conflict")
        ))
    };
    p.circuit
        .components
        .push(make(VoltageSource, "V2".into(), ends, 8.));
    check(&p, "conflict");
    p.circuit.components.pop();
    p.circuit.wires.push(Wire {
        id: Id::new_v4(),
        nodes: ends,
    });
    check(&p, "short");
    p.circuit.wires.pop();
    p.circuit.nodes.push(ElectricalNode {
        id: Id::new_v4(),
        name: "floating".into(),
    });
    check(&p, "floating");
}

#[test]
fn wire_order_and_resistor_short() {
    let mut p = divider().unwrap();
    let id = p.circuit.components[2].id;
    let nodes = p.circuit.components[2].nodes();
    p.circuit.wires.push(Wire {
        id: Id::new_v4(),
        nodes,
    });
    let nets = p.circuit.nets(p.simulation).unwrap();
    p.circuit.wires.reverse();
    assert_eq!(nets, p.circuit.nets(p.simulation).unwrap());
    near(solve(&p.circuit, p.simulation).unwrap().amperes[&id], 0.);
}

#[test]
fn sweeps_preserve_order_and_base() {
    let p = divider().unwrap();
    let r = p.circuit.components[2].id;
    let out = p.circuit.nodes[1].id;
    let results = sweep(&p, r, &[2000., 1000., 500.]).unwrap();
    for (s, v) in results.iter().zip([6., 4.5, 3.]) {
        near(s.volts[&out], v);
    }
    assert_eq!(p, divider().unwrap());
    assert!(sweep(&p, r, &[0.]).is_err());
}

#[test]
fn edits_are_atomic_and_undo_preserves_ids() {
    let p = divider().unwrap();
    let target = p.circuit.components[1].id;
    let mut s = Session::new(p.clone()).unwrap();
    assert_eq!(
        s.execute(Command::SetValue(target, 750.)).unwrap(),
        Event::Edited
    );
    assert_eq!(s.undo(), Some(Event::Undone));
    assert_eq!(s.project(), &p);
    for value in [f64::NAN, f64::INFINITY, 0., -1.] {
        assert!(s.execute(Command::SetValue(target, value)).is_err());
    }
    assert!(s.execute(Command::Remove(p.simulation.ground)).is_err());
    assert_eq!(s.project(), &p);
    assert_eq!(s.redo(), Some(Event::Redone));
    near(s.project().circuit.components[1].parameter.value_si, 750.);
    s.undo();
    s.execute(Command::Move(p.simulation.ground, [1., 2., 3.]))
        .unwrap();
    assert!(!s.can_redo());
}

#[test]
fn version_identity_and_layout_checked() {
    assert!(matches!(
        Project::decode(r#"{"version":42}"#),
        Err(Error::Version(42))
    ));
    let mut p = divider().unwrap();
    let node = p.circuit.nodes[0].id;
    p.circuit.components[0].id = node;
    assert!(p.validate().is_err());
    let mut p = divider().unwrap();
    p.layout.positions.remove(&node);
    assert!(p.validate().is_err());
    let mut p = divider().unwrap();
    p.circuit.components[1].terminals[0].node = Id::new_v4();
    assert!(p.validate().is_err());
}

#[test]
fn atomic_round_trip() {
    let path = std::env::temp_dir().join(format!("voltspace-{}.json", Id::new_v4()));
    let mut p = divider().unwrap();
    p.save(&path).unwrap();
    p.circuit.components[1].parameter.value_si = 1.234567890123456;
    p.save(&path).unwrap();
    assert_eq!(Project::load(&path).unwrap(), p);
    p.version = 0;
    assert!(p.save(&path).is_err());
    assert_eq!(Project::load(&path).unwrap().version, 1);
    let s = Settings {
        english: true,
        view_3d: true,
        hide_grid: false,
    };
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), s);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn spice_merges_ground_and_blocks_injection() {
    let mut p = divider().unwrap();
    let deck = voltspace_spice::export(&p.circuit, p.simulation).unwrap();
    assert!(
        deck.contains(" 0 9e0\n") && deck.contains(" 0 2e3\n") && deck.ends_with(".op\n.end\n")
    );
    p.circuit.components[0].name = "V1\n.include other".into();
    assert!(voltspace_spice::export(&p.circuit, p.simulation).is_err());
}

#[test]
fn blank_to_complete_circuit_through_commands() {
    let p = Project::blank("Lab".into());
    let g = p.simulation.ground;
    let mut s = Session::new(p).unwrap();
    let a = Id::new_v4();
    let b = Id::new_v4();
    for (id, name, x) in [(a, "A", 1.), (b, "B", 2.)] {
        s.execute(Command::AddNode(
            ElectricalNode {
                id,
                name: name.into(),
            },
            [x, 0., 0.],
        ))
        .unwrap();
    }
    let source = make(VoltageSource, "V1".into(), [a, g], -5.);
    let r = make(Resistor, "R1".into(), [b, g], 100.);
    let id = r.id;
    s.execute(Command::Insert(source)).unwrap();
    s.execute(Command::Insert(r)).unwrap();
    s.execute(Command::Connect(Wire {
        id: Id::new_v4(),
        nodes: [a, b],
    }))
    .unwrap();
    let project = s.project();
    near(
        solve(&project.circuit, project.simulation).unwrap().amperes[&id],
        -0.05,
    );
    for _ in 0..5 {
        s.undo().unwrap();
    }
    let p = s.project();
    assert_eq!(solve(&p.circuit, p.simulation).unwrap().volts[&g], 0.);
    assert!(p.circuit.components.is_empty());
}

#[test]
fn invalid_wire_is_reported_without_indexing_missing_nodes() {
    let mut p = divider().unwrap();
    p.circuit.wires[0].nodes[0] = Id::new_v4();
    assert!(p.circuit.nets(p.simulation).is_err());
    assert!(solve(&p.circuit, p.simulation).is_err());
}

#[test]
fn history_is_bounded() {
    let p = divider().unwrap();
    let id = p.circuit.components[1].id;
    let mut s = Session::new(p).unwrap();
    for value in 1..=68 {
        s.execute(Command::SetValue(id, value as f64)).unwrap();
    }
    for _ in 0..64 {
        s.undo().unwrap();
    }
    assert!(s.undo().is_none());
    assert_eq!(s.project().circuit.components[1].parameter.value_si, 4.);
}

#[test]
fn led_operating_point_and_reverse_bias() {
    let mut p = voltspace_labs::led_scene().unwrap();
    let calc = |p: &Project| solve(&p.circuit, p.simulation).unwrap();
    let s = calc(&p);
    let [v, r, c, d] = std::array::from_fn(|i| p.circuit.components[i].id);
    let current = (5. - 1.9 + 1.9e-9) / (330. + 10. + 330e-9);
    near(s.amperes[&d], current);
    near(s.amperes[&c], 0.);
    near(s.amperes[&r], -s.amperes[&v]);
    near(s.amperes[&r], s.amperes[&d]);
    p.circuit.components[3].terminals.swap(0, 1);
    let s = calc(&p);
    assert!(s.amperes[&d] < 0. && s.amperes[&d].abs() < 1e-9);
    assert!(voltspace_spice::export(&p.circuit, p.simulation).is_err());
}

#[test]
fn spatial_build_edit_reload_and_network_isolation() {
    use voltspace_api::scene;
    use voltspace_project::Surface;
    let mut p = Project::blank("Crossings".into());
    p.layout.surface = Surface::Breadboard;
    let a = scene::place(&mut p, Resistor, [0., -1., 0.], 100.);
    let b = scene::place(&mut p, Capacitor, [0., 1., 0.], 0.001);
    let [a1, a2] = p.circuit.components[0].nodes();
    let [b1, b2] = p.circuit.components[1].nodes();
    let w = scene::connect(&mut p, [a1, b2], vec![[0.; 3]]);
    scene::connect(&mut p, [a2, b1], vec![[0.; 3]]);
    let g = p.simulation.ground;
    scene::connect(&mut p, [a1, g], vec![]);
    let nets = p.circuit.nets(p.simulation).unwrap();
    assert_eq!(nets.len(), 2);
    assert!(nets.iter().any(|net| net.nodes.contains(&a1)
        && net.nodes.contains(&b2)
        && net.nodes.contains(&g)
        && !net.nodes.contains(&b1)));
    let mut session = Session::new(p.clone()).unwrap();
    scene::group(&mut p, &[a, b]);
    scene::transform(&mut p, &[a, b], |[x, y, z]| [-y, x, z + 0.5]);
    assert_eq!(p.layout.routes[&w][0], [0., 0., 0.5]);
    scene::transform(&mut p, &[a], |[x, y, z]| [x + 1., y, z]);
    assert_eq!(p.layout.routes[&w][0], [0., 0., 0.5]);
    assert_eq!(p.circuit, session.project().circuit);
    session.execute(Command::Replace(p.clone())).unwrap();
    let path = std::env::temp_dir().join(format!("scene-{}.volt.json", Id::new_v4()));
    session.project().save(&path).unwrap();
    let loaded = Project::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded, p);
    assert_eq!(loaded.circuit.nets(loaded.simulation).unwrap(), nets);
    let copied = scene::paste(&mut p, &loaded, &[a, b], [4., 0., 0.]);
    p.validate().unwrap();
    assert_eq!(p.layout.groups.len(), 2);
    assert_eq!(p.circuit.wires.len(), 5);
    assert_eq!(p.circuit.nets(p.simulation).unwrap().len(), 4);
    scene::remove(&mut p, &copied);
    assert_eq!(p, loaded);
    session.execute(Command::Remove(a)).unwrap();
    assert!(session.project().circuit.wires.is_empty());
    assert!(session.project().layout.routes.is_empty());
    assert!(session.project().layout.groups.is_empty());
    session.undo();
    assert_eq!(session.project(), &loaded);
    session.redo();
    assert!(session.project().circuit.wires.is_empty());
}

#[test]
fn upgrade_is_transactional_and_invalid_routes_never_commit() {
    use voltspace_api::scene;
    let base = divider().unwrap();
    let mut session = Session::new(base.clone()).unwrap();
    let mut p = base.clone();
    let w = p.circuit.wires[0].id;
    p.layout.routes.insert(w, vec![[0., 0., 0.5]]);
    session.execute(Command::Replace(p)).unwrap();
    assert_eq!(session.project().version, 2);
    let mut p = session.project().clone();
    p.layout.routes.insert(Id::new_v4(), vec![[0.; 3]]);
    assert!(session.execute(Command::Replace(p)).is_err());
    let mut p = session.project().clone();
    let id = p.circuit.components[0].id;
    scene::group(&mut p, &[id, id]);
    assert!(session.execute(Command::Replace(p)).is_err());
    session.undo();
    assert_eq!(session.project(), &base);
}

#[test]
fn explicit_junction_preserves_branches_and_demo_round_trip() {
    use voltspace_api::scene;
    let mut p = voltspace_labs::led_scene().unwrap();
    let w = p.circuit.wires[0].clone();
    let via = p.layout.routes[&w.id][0];
    let j = scene::junction(&mut p, w.id, 0).unwrap();
    assert_eq!(p.layout.positions[&j], via);
    let branch = p.circuit.components[0].nodes()[0];
    scene::connect(&mut p, [j, branch], vec![[via[0], via[1], 0.5]]);
    let n = p
        .circuit
        .nets(p.simulation)
        .unwrap()
        .into_iter()
        .find(|n| n.nodes.contains(&j))
        .unwrap();
    assert!(w.nodes.iter().all(|i| n.nodes.contains(i)));
    assert_eq!(
        p.circuit
            .wires
            .iter()
            .filter(|w| w.nodes.contains(&j))
            .count(),
        3
    );
    let led = p.circuit.components[3].id;
    scene::transform(&mut p, &[led], |[x, y, z]| [x - 0.25, y, z + 0.25]);
    let path = std::env::temp_dir().join(format!("led-{}.volt.json", Id::new_v4()));
    p.save(&path).unwrap();
    let restored = Project::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(restored, p);
    let s = solve(&restored.circuit, restored.simulation).unwrap();
    assert!((s.amperes[&led] - 0.009117647).abs() < 1e-8);
}
mod catalog;
