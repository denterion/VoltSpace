use super::*;

fn editor() -> Editor {
    Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap()
}

#[test]
fn reload_preserves_part_and_cancels_pending_placement() {
    let mut e = editor();
    e.kind = 3;
    e.tool(Tool::Insert(3));
    e.reload_parts();
    assert_eq!(e.doc().library[e.kind].id, "vs.capacitor");
    assert!(matches!(e.doc().tool, Tool::Select));
}

#[test]
fn separate_tabs_and_history() {
    let mut e = editor();
    let t = e.t();
    let id = e.doc().selected.unwrap();
    e.doc_mut().edit(Command::SetValue(id, 1000.), t);
    e.create(true);
    assert!(!e.doc().session.can_undo());
    assert_eq!(e.doc().component().unwrap().parameter.value_si, 2000.);
    e.close(1, false);
    assert!(e.doc().dirty());
    e.close(0, false);
    assert!(matches!(e.dialog, Some(Dialog::Close(0))));
    e.doc_mut().history(false, t);
    assert!(!e.doc().dirty());
}

#[test]
fn paused_edits_invalidate_values_and_resume_recomputes() {
    let mut e = editor();
    let t = e.t();
    let d = e.doc_mut();
    let id = d.selected.unwrap();
    d.tick(0.1);
    assert_eq!(d.samples.len(), 1);
    d.simulate(Mode::Pause, t);
    d.tick(1.0);
    assert_eq!(d.elapsed, 0.1);
    assert!(d.readings().is_some());
    d.edit(Command::SetValue(id, 1000.), t);
    assert!(d.readings().is_none());
    d.simulate(Mode::Run, t);
    assert!((d.state(d.component().unwrap()).unwrap().voltage - 4.5).abs() < 1e-10);
    d.simulate(Mode::Stop, t);
    assert!(d.samples.is_empty() && d.readings().is_none() && d.elapsed == 0.);
}

#[test]
fn probe_rotate_wire_and_delete() {
    let mut e = editor();
    let t = e.t();
    let d = e.doc_mut();
    let p = d.session.project().clone();
    let c = &p.circuit.components[2];
    let [a, b] = c.nodes();
    d.set_tool(Tool::Probe);
    d.hit(a, t);
    d.hit(b, t);
    let u = voltspace_instruments::voltage(d.readings().unwrap(), d.probe.unwrap()).unwrap();
    assert!((u - 6.).abs() < 1e-10);
    d.set_tool(Tool::Rotate);
    d.hit(c.id, t);
    assert_ne!(d.session.project().layout, p.layout);
    assert_eq!(d.session.project().circuit, p.circuit);
    d.history(false, t);
    assert_eq!(d.session.project(), &p);
    d.set_tool(Tool::Wire);
    d.hit(a, t);
    d.hit(b, t);
    assert_eq!(d.session.project().circuit.wires.len(), 2);
    assert_eq!(d.readings().unwrap().amperes[&c.id], 0.);
    d.remove(d.selected.unwrap(), t);
    assert_eq!(d.session.project(), &p);
    d.remove(p.simulation.ground, t);
    assert!(d.error.is_some());
}

#[test]
fn persisted_layout_round_trip() {
    let mut layout = LayoutConfig {
        light: true,
        scale: 125,
        ortho: true,
        swapped: true,
        ..Default::default()
    };
    layout.favorites[2] = true;
    layout.panel(Dock::Results).floating = true;
    layout.panel(Dock::Library).hidden = true;
    let bytes = serde_json::to_vec(&layout).unwrap();
    assert_eq!(
        layout,
        serde_json::from_slice::<LayoutConfig>(&bytes).unwrap()
    );
}

#[test]
fn both_languages_at_three_sizes() {
    for size in [vec2(1280., 720.), vec2(1920., 1080.), vec2(2560., 1440.)] {
        for light in [false, true] {
            let ctx = Context::default();
            let config = LayoutConfig {
                light,
                ..Default::default()
            };
            let mut editor = Editor::with_config(
                Settings {
                    english: light,
                    ..Default::default()
                },
                config,
            )
            .unwrap();
            let mut view = View::default();
            for output in [
                Output::Graph,
                Output::Table,
                Output::Scope,
                Output::Console,
                Output::Errors,
            ] {
                editor.layout.output = output;
                editor.stored = editor.layout.clone();
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                };
                let mut frame = ctx.run_ui(input, |ui| editor.frame(ui.ctx(), &mut view));
                frame.textures_delta.clear();
                assert!(frame.shapes.len() > 50);
                assert!(frame.shapes.iter().all(|s| s.clip_rect.is_finite()));
                if output == Output::Graph {
                    let start = std::time::Instant::now();
                    let job = editor.doc_mut().sweep.as_mut().unwrap();
                    while job.poll().is_none() {
                        assert!(start.elapsed().as_secs() < 10);
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    assert_eq!(job.poll().unwrap().as_ref().unwrap().len(), 49);
                    let mut graph = ctx.run_ui(
                        RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        },
                        |ui| editor.frame(ui.ctx(), &mut view),
                    );
                    graph.textures_delta.clear();
                    assert!(graph.shapes.iter().all(|s| s.clip_rect.is_finite()));
                }
            }
        }
    }
}

struct Screen {
    editor: Editor,
    ctx: Context,
    view: View,
}
impl Screen {
    fn new() -> Self {
        let mut screen = Self {
            editor: editor(),
            ctx: Context::default(),
            view: View::default(),
        };
        screen.frame(vec![]);
        screen.frame(vec![]);
        screen
    }
    fn frame(&mut self, events: Vec<bevy_egui::egui::Event>) {
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
            ..Default::default()
        };
        let mut output = self
            .ctx
            .run_ui(input, |ui| self.editor.frame(ui.ctx(), &mut self.view));
        output.textures_delta.clear();
    }
    fn drag(&mut self, from: Pos2, to: Pos2) {
        use bevy_egui::egui::Event::{PointerButton as Press, PointerMoved};
        let button = |pos, pressed| Press {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![PointerMoved(from)]);
        self.frame(vec![button(from, true)]);
        self.frame(vec![PointerMoved(to)]);
        self.frame(vec![button(to, false)]);
        self.frame(vec![]);
    }
    fn click(&mut self, x: f32, y: f32) {
        let pos = pos2(x, y);
        self.drag(pos, pos);
    }
}
#[test]
fn pointer_toolbar_cube_and_panels() {
    let mut s = Screen::new();
    s.click(1236., 50.);
    assert_eq!(s.editor.doc().mode, Mode::Pause);
    s.click(1210., 50.);
    assert_eq!(s.editor.doc().mode, Mode::Run);
    s.click(200., 194.);
    assert!(s.editor.layout.favorites[0]);
    s.click(210., 82.);
    assert!(s.editor.layout.panel(Dock::Library).hidden);
    s.click(12., 81.);
    assert!(!s.editor.layout.panel(Dock::Library).hidden);
    s.click(966., 146.);
    assert!(s.editor.settings.view_3d);
    s.click(288., 120.);
    assert!(s.editor.layout.ortho);
    assert!(s.view.ortho);
}
#[test]
fn dock_resize_detach_and_tab_switch() {
    let mut s = Screen::new();
    s.drag(pos2(225., 320.), pos2(269., 320.));
    assert!(s.editor.layout.panel(Dock::Library).size > 255.);
    s.drag(pos2(620., 518.), pos2(620., 475.));
    assert!(s.editor.layout.panel(Dock::Results).size > 200.);
    s.drag(pos2(76., 82.), pos2(425., 180.));
    assert!(s.editor.layout.panel(Dock::Library).floating);
    s.click(18., 50.);
    assert_eq!(s.editor.tabs.len(), 2);
    assert_eq!(s.editor.active, 1);
    s.click(102., 82.);
    assert_eq!(s.editor.active, 0);
}

#[test]
fn exit_protects_unsaved_background_tabs() {
    let mut e = editor();
    let t = e.t();
    let id = e.doc().selected.unwrap();
    e.doc_mut().edit(Command::SetValue(id, 1500.), t);
    e.create(true);
    e.request_exit();
    assert!(!e.exit_ready());
    assert!(matches!(e.dialog, Some(Dialog::Exit)));
    e.dialog = None;
    e.tabs[0].history(false, t);
    e.request_exit();
    assert!(e.exit_ready());
}

#[test]
fn select_part_and_move_as_one_edit() {
    let mut s = Screen::new();
    s.click(620., 189.);
    assert_eq!(s.editor.doc().component().unwrap().name, "R1");
    let base = s.editor.doc().session.project().clone();
    s.drag(pos2(620., 189.), pos2(649., 205.));
    assert_ne!(s.editor.doc().session.project().layout, base.layout);
    let t = s.editor.t();
    s.editor.doc_mut().history(false, t);
    assert_eq!(s.editor.doc().session.project(), &base);
}

impl Screen {
    fn scene_point(&self, point: V3) -> Pos2 {
        let [x, y] = self.view.project(point).unwrap();
        pos2(640. + 720. * x, 360. + 720. * y)
    }
}
#[test]
fn native_pointer_drop_move_route_edit_and_reopen() {
    let mut s = Screen::new();
    s.editor.create(false);
    s.editor.view(true);
    s.frame(vec![]);
    s.frame(vec![]);
    s.drag(pos2(80., 194.), pos2(600., 260.));
    assert_eq!(
        s.editor.doc().session.project().circuit.components.len(),
        1,
        "drag from library"
    );
    let base = s.editor.doc().session.project().clone();
    let pivot = s.editor.doc().pivot().unwrap();
    let center = s.scene_point(pivot);
    let direction = (s.scene_point(pivot + V3::X) - center).normalized();
    s.drag(center + direction * 32., center + direction * 78.);
    let moved = s.editor.doc().session.project().clone();
    let keys = base.circuit.components[0].nodes();
    assert_ne!(
        base.layout.positions[&keys[0]][0],
        moved.layout.positions[&keys[0]][0]
    );
    assert_eq!(
        base.layout.positions[&keys[0]][1..],
        moved.layout.positions[&keys[0]][1..]
    );
    let t = s.editor.t();
    s.editor.doc_mut().history(false, t);
    assert_eq!(s.editor.doc().session.project(), &base);
    s.editor.doc_mut().history(true, t);
    let g = base.simulation.ground;
    s.editor.tool(Tool::Wire);
    let a = s.scene_point(V3::from_array(moved.layout.positions[&keys[0]]));
    let b = s.scene_point(V3::from_array(moved.layout.positions[&g]));
    s.click(a.x, a.y);
    s.click(460., 350.);
    s.click(b.x, b.y);
    let wired = s.editor.doc().session.project().clone();
    assert_eq!(wired.circuit.wires.len(), 1);
    let w = wired.circuit.wires[0].id;
    let bend = wired.layout.routes[&w][0];
    s.editor.tool(Tool::Select);
    let q = s.scene_point(V3::from_array(bend));
    s.drag(q, q + vec2(34., -50.));
    let edited = s.editor.doc().session.project().clone();
    assert_ne!(edited.layout.routes[&w][0], bend);
    assert_eq!(edited.circuit, wired.circuit);
    let file = std::env::temp_dir().join(format!("vs3d-{}.volt.json", Object::new_v4()));
    edited.save(&file).unwrap();
    s.editor.open(Project::load(&file), "reloaded".into());
    std::fs::remove_file(file).unwrap();
    assert_eq!(s.editor.doc().session.project(), &edited);
    assert_eq!(
        s.editor.doc().session.project().circuit.wires[0].nodes,
        [keys[0], g]
    );
}

#[test]
fn demo_selection_group_duplicate_rotate_delete() {
    let mut s = Screen::new();
    s.editor.demo();
    s.frame(vec![]);
    let t = s.editor.t();
    let base = s.editor.doc().session.project().clone();
    let [a, b] = [0, 1].map(|i| base.circuit.components[i].id);
    let d = s.editor.doc_mut();
    d.pick_part(a, false);
    d.pick_part(b, true);
    d.group_selection(false, t);
    d.pick_part(a, false);
    assert_eq!(d.spatial.selection.len(), 2);
    s.editor.clipboard_action(Key::C, t);
    s.editor.clipboard_action(Key::V, t);
    assert_eq!(s.editor.doc().session.project().circuit.components.len(), 6);
    let d = s.editor.doc_mut();
    d.remove(d.selected.unwrap(), t);
    assert_eq!(d.session.project().circuit, base.circuit);
    d.pick_part(a, false);
    d.group_selection(true, t);
    d.pick_part(a, false);
    d.set_tool(Tool::Rotate);
    s.frame(vec![]);
    let mid = s.editor.doc().pivot().unwrap();
    let range = s.view.pan([64. / 720., 0.]).length();
    let origin = s.scene_point(mid + V3::new(0.707, 0.707, 0.) * range);
    let end = s.scene_point(mid + V3::new(-0.707, 0.707, 0.) * range);
    s.drag(origin, end);
    assert_ne!(
        s.editor.doc().session.project().layout.positions,
        base.layout.positions
    );
    assert_eq!(s.editor.doc().session.project().circuit, base.circuit);
    s.editor.doc_mut().history(false, t);
    assert_eq!(s.editor.doc().session.project(), &base);
}

#[test]
fn axes_preserve_other_coordinates_and_camera_focus() {
    let mut s = Screen::new();
    s.editor.demo();
    s.frame(vec![]);
    let t = s.editor.t();
    for axis in 0..3 {
        let base = s.editor.doc().session.project().clone();
        let mid = s.editor.doc().pivot().unwrap();
        let center = s.scene_point(mid);
        let direction = (s.scene_point(mid + [V3::X, V3::Y, V3::Z][axis]) - center).normalized();
        s.drag(center + direction * 34., center + direction * 72.);
        let moved = s.editor.doc().session.project();
        let pin = base.circuit.components[3].nodes()[0];
        for i in 0..3 {
            assert_eq!(
                moved.layout.positions[&pin][i] != base.layout.positions[&pin][i],
                axis == i,
                "axis {axis}, coordinate {i}"
            );
        }
        s.editor.doc_mut().history(false, t);
        assert_eq!(s.editor.doc().session.project(), &base);
        s.frame(vec![]);
    }
    s.frame(vec![bevy_egui::egui::Event::Key {
        key: Key::H,
        physical_key: Some(Key::H),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(s.view.target, s.editor.doc().pivot().unwrap());
    assert_eq!(s.editor.doc().zoom, 2.);
    s.editor.doc_mut().reset();
    assert_eq!(s.editor.doc().zoom, 1.);
}

#[test]
fn unavailable_part_stops_recording_and_blocks_restart() {
    let mut e = editor();
    let t = e.t();
    let d = e.doc_mut();
    let k = d.library.iter().position(|s| s.id == "vs.opamp").unwrap();
    d.tick(0.1);
    d.place_part(k, V3::ZERO, t);
    d.simulate(Mode::Run, t);
    assert_eq!(d.mode, Mode::Stop);
    assert!(d.readings().is_none() && d.samples.is_empty());
    assert!(d.diagnostic(t).unwrap().contains("vs.opamp"));
    d.history(false, t);
    d.simulate(Mode::Run, t);
    assert!(d.readings().is_some());
}

#[test]
fn sheet_and_scene_share_edits_but_not_positions() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    e.split_view();
    let d = e.doc_mut();
    let k = d
        .library
        .iter()
        .position(|s| s.id == "vs.resistor")
        .unwrap();
    d.place_sheet(Some(k), [-12., -6.], t);
    let first = d.selected.unwrap();
    let a = d.component().unwrap().nodes();
    let physical = d.session.project().layout.positions.clone();
    d.rotate_sheet(t);
    assert_eq!(d.session.project().layout.positions, physical);
    d.place_part(k, V3::new(0., 3., 1.), t);
    let second = d.selected.unwrap();
    let b = d.component().unwrap().nodes();
    let before = d.session.project().schematic().unwrap();
    assert!(before.parts.contains_key(&second));
    d.rotate(t);
    assert_eq!(d.session.project().schematic().unwrap(), before);
    d.set_tool(Tool::Wire);
    d.hit(a[1], t);
    d.sheet_action(Interaction::Bend([5., 5.]), false, t);
    d.spatial.bends.push([1., 2., 3.]);
    d.wire_hit(b[0], t);
    let w = d.selected.unwrap();
    assert_eq!(
        d.session.project().schematic().unwrap().routes[&w],
        [[5., 5.]]
    );
    assert_eq!(d.session.project().layout.routes[&w], [[1., 2., 3.]]);
    d.junction_sheet(w, 0, [0., 0.], t);
    assert_eq!(d.session.project().circuit.wires.len(), 2);
    let junction = d.selected.unwrap();
    let p = d.session.project();
    let net = p.circuit.nets(p.simulation).unwrap();
    assert!(
        net.iter()
            .any(|g| [a[1], junction, b[0]].iter().all(|n| g.nodes.contains(n)))
    );
    assert!(d.edit(Command::SetValue(first, 4700.), t));
    d.pick_part(first, false);
    d.pick_part(second, true);
    let snapshot = d.session.project().clone();
    e.clipboard_action(Key::C, t);
    e.clipboard_action(Key::V, t);
    let d = e.doc_mut();
    let pasted = d.session.project().clone();
    assert_eq!(pasted.circuit.components.len(), 4);
    assert_eq!(pasted.circuit.wires.len(), 4);
    assert_eq!(pasted.schematic().unwrap().parts.len(), 4);
    assert_eq!(pasted.circuit.components[2].parameter.value_si, 4700.);
    assert_eq!(pasted.layout.routes.len(), 2);
    d.history(false, t);
    assert_eq!(d.session.project(), &snapshot);
    d.history(true, t);
    assert_eq!(d.session.project(), &pasted);
    let path = std::env::temp_dir().join(format!("sheet-{}.volt.json", Object::new_v4()));
    pasted.save(&path).unwrap();
    let loaded = Project::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(loaded, pasted);
    d.select(Some(first));
    d.remove(first, t);
    assert!(
        !d.session
            .project()
            .schematic()
            .unwrap()
            .parts
            .contains_key(&first)
    );
    d.history(false, t);
    assert_eq!(d.session.project(), &loaded);
}
#[test]
fn split_pointer_drop_and_selection() {
    let mut s = Screen::new();
    s.editor.create(false);
    s.editor.split_view();
    s.frame(vec![]);
    s.frame(vec![]);
    s.drag(pos2(80., 194.), pos2(430., 215.));
    let d = s.editor.doc();
    assert_eq!(d.session.project().circuit.components.len(), 1);
    let id = d.selected.unwrap();
    assert_eq!(s.view.selected, Some(id));
    assert_eq!(
        s.view.scene.as_ref().unwrap().circuit,
        d.session.project().circuit
    );
    let old = d.session.project().layout.positions.clone();
    s.drag(pos2(430., 215.), pos2(465., 240.));
    assert_eq!(s.editor.doc().session.project().layout.positions, old);
    s.editor.view(true);
    s.frame(vec![]);
    assert_eq!(s.view.selected, Some(id));
    let t = s.editor.t();
    s.editor.doc_mut().remove(id, t);
    s.editor.view(false);
    s.frame(vec![]);
    assert!(
        s.editor
            .doc()
            .session
            .project()
            .schematic()
            .unwrap()
            .parts
            .is_empty()
    );
}
#[test]
fn exports_and_bus_do_not_mutate_connectivity() {
    let mut e = editor();
    let t = e.t();
    let d = e.doc_mut();
    let orig = d.session.project().clone();
    let nodes = &orig.circuit.nodes;
    let mut p = orig.clone();
    let first = p.circuit.wires[0].id;
    let other = scene::connect(&mut p, [nodes[0].id, nodes[1].id], vec![]);
    let nets = p.circuit.nets(p.simulation).unwrap();
    let mut sheet = p.schematic().unwrap();
    sheet.buses.insert(first, "DATA".into());
    sheet.buses.insert(other, "DATA".into());
    p.set_sheet(sheet);
    p.name = "Test <&>".into();
    assert!(d.edit(Command::Replace(p), t));
    let p = d.session.project();
    let svg = voltspace_render::export::svg(p).unwrap();
    assert!(svg.contains("DATA[0]") && svg.contains("DATA[1]") && svg.contains("&lt;&amp;&gt;"));
    let raster = voltspace_render::export::png(p).unwrap();
    assert!(raster.starts_with(b"\x89PNG\r\n\x1a\n") && raster.len() > 2000);
    let diagram = voltspace_render::diagram::Diagram::new(p, &p.schematic().unwrap(), None);
    for route in diagram.paths.values() {
        assert!(
            route
                .windows(2)
                .all(|p| p[0].x == p[1].x || p[0].y == p[1].y)
        );
    }
    let mut s = p.schematic().unwrap();
    s.ansi = true;
    d.edit_sheet(s, t);
    let p = d.session.project();
    assert_ne!(svg, voltspace_render::export::svg(p).unwrap());
    assert_eq!(p.circuit.nets(p.simulation).unwrap(), nets);
    assert_eq!(p.layout.positions, orig.layout.positions);
    let mut invalid = p.clone();
    invalid.layout.sheet.as_mut().unwrap().parts.clear();
    assert!(invalid.validate().is_err());

    let rheostat = d
        .library
        .iter()
        .position(|part| part.id == "vs.rheostat")
        .unwrap();
    d.place_sheet(Some(rheostat), [30., 0.], t);
    let p = d.session.project();
    for ansi in [false, true] {
        let mut sheet = p.schematic().unwrap();
        sheet.ansi = ansi;
        let diagram = voltspace_render::diagram::Diagram::new(p, &sheet, None);
        let arrow=diagram.marks.iter().any(|m|Some(m.owner)==d.selected &&
            matches!(&m.mark,voltspace_render::diagram::Mark::Stroke(points,_) if points.len()==3 && points[0]==pos2(28.4,1.6)));
        assert!(arrow);
    }
}

#[test]
fn hover_preview_matches_committed_wire() {
    use bevy_egui::egui::Event::PointerMoved;
    let mut s = Screen::new();
    s.editor.create(false);
    s.editor.view(false);
    s.editor.layout.snap = false;
    let t = s.editor.t();
    let d = s.editor.doc_mut();
    d.place_sheet(Some(0), [0., 4.], t);
    let [a, b] = [[-12., 4.], [12., 4.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    d.canvas = Canvas::default();
    d.set_tool(Tool::Wire);
    let original = d.session.project().clone();
    let probe = pos2(600., 250.);
    s.frame(vec![PointerMoved(probe)]);
    s.frame(vec![PointerMoved(probe)]);
    let [x, y, _] = s.editor.doc().canvas.cursor.unwrap();
    let origin = probe - vec2(x, y) * 13.;
    let screen = |p: Pos2| origin + p.to_vec2() * 13.;
    let start = screen(pos2(-12., 4.));
    let target = screen(pos2(12., 4.)) + vec2(4., 2.);
    s.click(start.x, start.y);
    assert_eq!(s.editor.doc().first, Some(a));
    let mut frame = s.ctx.run_ui(
        RawInput {
            events: vec![PointerMoved(target)],
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
            ..Default::default()
        },
        |ui| s.editor.frame(ui.ctx(), &mut s.view),
    );
    frame.textures_delta.clear();
    let preview = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Path(p) if p.points.first().is_some_and(|p| p.distance(start) < 0.1) => {
                Some(p.points.clone())
            }
            _ => None,
        })
        .expect("wire preview");
    assert_eq!(s.editor.doc().session.project(), &original);
    s.click(target.x, target.y);
    let p = s.editor.doc().session.project();
    let w = p.circuit.wires.last().unwrap();
    assert_eq!(w.nodes, [a, b]);
    let diagram = voltspace_render::diagram::Diagram::new(p, &p.schematic().unwrap(), None);
    let path = &diagram.paths[&w.id];
    assert_eq!(preview.len(), path.len(), "{preview:?} vs {path:?}");
    assert!(
        preview
            .iter()
            .zip(path)
            .all(|(q, v)| q.distance(screen(*v)) < 0.1)
    );
}

#[test]
fn preview_follows_rotation_and_history_without_editing_the_sheet() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    d.place_sheet(Some(0), [0., 10.], t);
    let part = d.selected.unwrap();
    let pair = [[-12., 7.], [12., 7.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    let preview = |doc: &mut Document| {
        doc.wire_preview
            .path(doc.session.project(), pair)
            .unwrap()
            .to_vec()
    };
    let before = d.session.project().clone();
    let path = preview(d);
    assert!(!path.is_empty(), "name is in the direct path");
    assert_eq!(preview(d), path);
    assert_eq!(d.session.project(), &before);
    let mut sheet = before.schematic().unwrap();
    sheet.parts.get_mut(&part).unwrap().center = [0., 30.];
    sheet.parts.get_mut(&part).unwrap().turn = 1;
    d.edit_sheet(sheet, t);
    assert!(preview(d).is_empty());
    d.history(false, t);
    assert_eq!(preview(d), path);
    d.history(true, t);
    assert!(preview(d).is_empty());
}

#[test]
fn wire_chain_keeps_last_pin_until_escape() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    let [a, b, c] = [[-10., 10.], [2., 10.], [10., 15.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    d.chain_wires = true;
    d.set_tool(Tool::Wire);
    for id in [a, b, c] {
        d.hit(id, t);
        assert_eq!(d.first, Some(id));
    }
    let wires = &d.session.project().circuit.wires;
    assert_eq!(wires[wires.len() - 2].nodes, [a, b]);
    assert_eq!(wires.last().unwrap().nodes, [b, c]);
    d.set_tool(Tool::Select);
    assert!(d.first.is_none());
}

#[test]
fn wire_avoids_component_and_roundtrips_with_undo() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    d.place_sheet(Some(0), [0., 10.], t);
    let obstacle = d.selected.unwrap();
    let [a, b] = [[-12., 10.], [12., 10.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    let before = d.session.project().clone();
    d.set_tool(Tool::Wire);
    d.hit(a, t);
    d.hit(b, t);
    let wire = d.selected.unwrap();
    let p = d.session.project().clone();
    let sheet = p.schematic().unwrap();
    let diagram = voltspace_render::diagram::Diagram::new(&p, &sheet, None);
    let body = diagram
        .bodies
        .iter()
        .find(|(id, _)| *id == obstacle)
        .unwrap()
        .1;
    let path = &diagram.paths[&wire];
    let part = p
        .circuit
        .components
        .iter()
        .find(|c| c.id == obstacle)
        .unwrap();
    for label in voltspace_render::diagram::caption_bounds(part, sheet.parts[&obstacle]) {
        assert!(
            path.windows(2)
                .all(|s| !label.intersects(Rect::from_two_pos(s[0], s[1]))),
            "wire {path:?} overlaps label {label:?}"
        );
    }
    assert!(
        path.windows(2)
            .all(|s| !body.intersects(Rect::from_two_pos(s[0], s[1]))),
        "{path:?}"
    );
    assert_eq!(p.layout.routes, before.layout.routes);
    assert_eq!(p.circuit.wires.last().unwrap().nodes, [a, b]);
    assert_eq!(
        Project::decode(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    d.history(false, t);
    assert_eq!(d.session.project(), &before);
    d.history(true, t);
    assert_eq!(d.session.project(), &p);
}

#[test]
fn reroute_is_explicit_for_manual_bends_and_preserves_a_blocked_route() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    let [a, b, obstacle] = [[-9., 12.], [9., 12.], [0., 12.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    d.set_tool(Tool::Wire);
    d.hit(a, t);
    d.sheet_action(Interaction::Bend([0., 12.]), false, t);
    d.hit(b, t);
    let wire = d.selected.unwrap();
    let manual = d.session.project().clone();
    assert_eq!(manual.schematic().unwrap().routes[&wire], [[0., 12.]]);
    d.reroute_wire(wire, t);
    let routed = d.session.project().clone();
    assert_eq!(manual.circuit, routed.circuit);
    assert_eq!(manual.layout.routes, routed.layout.routes);
    let mut sheet = routed.schematic().unwrap();
    assert_eq!(sheet.routes[&wire].len(), 2);
    d.history(false, t);
    assert_eq!(d.session.project(), &manual);
    d.history(true, t);
    assert_eq!(d.session.project(), &routed);
    sheet.buses.insert(wire, "DATA".into());
    d.edit_sheet(sheet.clone(), t);
    d.reroute_wire(wire, t);
    assert_eq!(d.session.project().schematic().unwrap(), sheet);
    sheet.buses.remove(&wire);
    sheet.anchors.insert(obstacle, sheet.anchors[&a]);
    d.edit_sheet(sheet.clone(), t);
    d.reroute_wire(wire, t);
    assert_eq!(d.session.project().schematic().unwrap(), sheet);
    assert_eq!(d.error.as_deref(), Some(t.route_failed));
}

#[test]
fn routing_separates_parallel_runs_without_joining_nets() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    let [a, b, c, z] = [[-10., 4.], [10., 4.], [-8., 10.], [8., 10.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    d.set_tool(Tool::Wire);
    d.hit(a, t);
    d.canvas.bends = vec![[-4., 10.], [4., 10.], [4., 4.]];
    d.hit(b, t);
    let existing = d.selected.unwrap();
    let before = d.session.project().clone();
    d.set_tool(Tool::Wire);
    d.hit(c, t);
    d.hit(z, t);
    let id = d.selected.unwrap();
    let after = d.session.project().clone();
    let sheet = after.schematic().unwrap();
    let diagram = voltspace_render::diagram::Diagram::new(&after, &sheet, None);
    let path = &diagram.paths[&id];
    assert!(
        path.windows(2).all(|s| s[0].y != s[1].y
            || (s[0].y - 10.).abs() >= 1.
            || s[0].x.max(s[1].x) <= -4.
            || s[0].x.min(s[1].x) >= 4.),
        "{path:?}"
    );
    assert_eq!(
        sheet.routes[&existing],
        before.schematic().unwrap().routes[&existing]
    );
    assert!(
        !after
            .circuit
            .nets(after.simulation)
            .unwrap()
            .iter()
            .any(|net| net.nodes.contains(&a) && net.nodes.contains(&c))
    );
    d.reroute_wire(id, t);
    assert_eq!(&after, d.session.project());
    d.history(false, t);
    assert_eq!(&before, d.session.project());
    d.history(true, t);
    assert_eq!(&after, d.session.project());
}

#[test]
fn routing_leaves_room_for_node_names() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    let [a, b, _] = [[-8., 10.], [8., 10.], [0., 11.25]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    d.set_tool(Tool::Wire);
    d.hit(a, t);
    d.hit(b, t);
    let p = d.session.project();
    let diagram = voltspace_render::diagram::Diagram::new(p, &p.schematic().unwrap(), None);
    let path = &diagram.paths[&d.selected.unwrap()];
    let label = Rect::from_center_size(pos2(0., 10.), vec2(1.3, 1.3));
    assert!(
        path.windows(2)
            .all(|s| !label.intersects(Rect::from_two_pos(s[0], s[1]))),
        "{path:?}"
    );
}

#[test]
fn crossing_is_insulated_until_explicitly_joined() {
    let mut e = editor();
    e.create(false);
    let t = e.t();
    let d = e.doc_mut();
    let [a, b, c, z] = [[-8., 0.], [8., 0.], [0., -8.], [0., 8.]].map(|at| {
        d.place_sheet(None, at, t);
        d.selected.unwrap()
    });
    let [horizontal, vertical] = [[a, b], [c, z]].map(|[start, end]| {
        d.set_tool(Tool::Wire);
        d.hit(start, t);
        d.hit(end, t);
        d.selected.unwrap()
    });
    let connected = |p: &Project| {
        p.circuit
            .nets(p.simulation)
            .unwrap()
            .iter()
            .any(|g| g.nodes.contains(&a) && g.nodes.contains(&z))
    };
    let before = d.session.project().clone();
    assert!(!connected(&before));
    d.junction_sheet(horizontal, 0, [0., 0.], t);
    let mid = d.selected.unwrap();
    assert!(!connected(d.session.project()));
    d.junction_sheet(vertical, 0, [0., 1.], t);
    let other = d.selected.unwrap();
    d.set_tool(Tool::Wire);
    d.wire_hit(mid, t);
    d.canvas.bends.push([2., 0.]);
    d.hit(other, t);
    assert!(connected(d.session.project()));
    assert_eq!(
        d.session.project().schematic().unwrap().routes[&d.selected.unwrap()],
        [[2., 0.]]
    );
    for _ in 0..3 {
        d.history(false, t);
    }
    assert_eq!(&before, d.session.project());
}

#[test]
fn branch_currents_reverse_and_ideal_cycles_are_ambiguous() {
    use voltspace_solver::{
        analysis::Control,
        transient::{Transient, simulate},
    };
    let mut p = visual::lab(true);
    let ac = Transient {
        stop: 0.02,
        max_step: 0.0001,
        ..Default::default()
    };
    let frames = simulate(&p.circuit, p.simulation, &ac, &Control::default()).unwrap();
    let nearest = |t: f64| {
        frames
            .iter()
            .min_by(|a, b| (a.time - t).abs().total_cmp(&(b.time - t).abs()))
            .unwrap()
    };
    let data = |t| voltspace_physics::snapshot(&p.circuit, &nearest(t).state);
    let forward = data(0.005);
    let w = &p.circuit.wires;
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-8, "{x} vs {y}");
    close(forward.wires[&w[0].id], 0.0075);
    close(forward.wires[&w[1].id], 0.0025);
    close(
        forward.parts[&p.circuit.components[1].id].currents[0],
        0.005,
    );
    close(data(0.015).wires[&w[0].id], -0.0075);
    close(data(0.).wires[&w[0].id], 0.);
    close(forward.absorbed, 0.0375);
    close(forward.absorbed, forward.delivered);
    for wire in w {
        let [a, b] = wire.nodes;
        assert_eq!(forward.volts[&a], forward.volts[&b]);
    }
    let key = w[1].id;
    let ends = w[1].nodes;
    let duplicate = scene::connect(&mut p, ends, vec![]);
    let sample = voltspace_physics::snapshot(&p.circuit, &nearest(0.005).state);
    assert!(!sample.wires.contains_key(&key) && !sample.wires.contains_key(&duplicate));
    close(sample.wires[&p.circuit.wires[0].id], 0.0075);
}
#[test]
fn relay_contacts_lamp_and_viscous_motor_follow_solution() {
    let mut p = visual::lab(false);
    let get = |p: &Project| {
        let s = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
        assert!(s.power_balance_w.abs() < 1e-9);
        voltspace_physics::snapshot(&p.circuit, &s)
    };
    let off = get(&p);
    let ids: Vec<_> = p.circuit.components.iter().map(|c| c.id).collect();
    assert_eq!(off.parts[&ids[2]].on, Some(false));
    assert!(off.parts[&ids[4]].brightness > 0.6);
    assert!(off.parts[&ids[3]].omega.unwrap().abs() < 0.001);
    p.circuit.components[1].parameter.value_si = 1.;
    let on = get(&p);
    assert_eq!(on.parts[&ids[2]].on, Some(true));
    assert!(on.parts[&ids[4]].brightness < 1e-6);
    let omega = on.parts[&ids[3]].omega.unwrap();
    assert!((omega - 0.75 * 5. / 0.02).abs() < 0.1);
    p.circuit.components[0].parameter.value_si = 15.;
    assert!(get(&p).parts[&ids[3]].overload);
}
#[test]
fn rendering_never_changes_circuit_or_readings() {
    use voltspace_render::field::Layer::*;
    let mut e = editor();
    e.visual_demo(Flow);
    let d = e.doc_mut();
    let before = d.session.project().clone();
    let solution = d.readings().unwrap().clone();
    for mode in [Flow, Voltage, Power, State, Xray, Exterior] {
        d.visual.field.layer = mode;
        d.update_visual(0.1);
        if mode == State {
            let cap = before
                .circuit
                .components
                .iter()
                .find(|c| c.definition == Capacitor)
                .unwrap();
            let r = d.visual.field.reading(cap.id).unwrap();
            assert_eq!(r.charge, Some(cap.parameter.value_si * r.voltage));
        }
        assert_eq!(&before, d.session.project());
        assert_eq!(Some(&solution), d.readings());
    }
    assert!(!d.session.can_undo());
}
#[test]
fn all_seven_sections_have_labels_and_anchors() {
    let mut p = Project::blank("Cuts".into());
    for id in [
        "vs.resistor",
        "vs.capacitor",
        "vs.inductor",
        "vs.transformer",
        "vs.diode",
        "vs.npn",
        "vs.motor",
    ] {
        let s = voltspace_components::builtins()
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        scene::place_spec(&mut p, s, [0., 0., 0.]);
        let c = p.circuit.components.last().unwrap();
        assert!(voltspace_render::cut::supported(c));
        for en in [true, false] {
            assert!(
                voltspace_render::cut::notes(s.package, en)
                    .unwrap()
                    .iter()
                    .all(|(a, b)| !a.is_empty() && !b.is_empty())
            );
        }
        let [a, b, c] = voltspace_render::cut::anchors(&p, c);
        assert!(a.distance(b) > 0.1 && b.distance(c) > 0.1);
    }
}

#[test]
fn playback_uses_accepted_steps_and_respects_pause() {
    use voltspace_solver::{
        analysis::Control,
        transient::{Transient, simulate},
    };
    let mut e = editor();
    e.field_lab(true);
    let t = e.t();
    let d = e.doc_mut();
    let project = d.session.project();
    let wire = project.circuit.wires[0].id;
    let frames = simulate(
        &project.circuit,
        project.simulation,
        &Transient {
            stop: d.rack.span,
            ..Default::default()
        },
        &Control::default(),
    )
    .unwrap();
    let original = d.readings().unwrap().clone();
    d.rack.record = Some(Ok(bench::Capture {
        traces: Default::default(),
        spectra: Default::default(),
        frames,
    }));
    d.visual.animate = false;
    d.visual.position = 0.125;
    d.update_visual(0.1);
    let first = d.visual.field.data.clone().unwrap();
    assert!(first.wires[&wire] > 0.007);
    d.update_visual(0.1);
    assert_eq!(d.visual.position, 0.125);
    d.visual.position = 0.375;
    d.update_visual(0.1);
    assert!(d.visual.field.data.as_ref().unwrap().wires[&wire] < -0.007);
    d.visual.animate = true;
    d.simulate(Mode::Pause, t);
    d.update_visual(0.1);
    assert_eq!(d.visual.position, 0.375);
    assert_eq!(d.readings(), Some(&original));
    d.simulate(Mode::Stop, t);
    d.bench(&Context::default(), false, t);
    d.update_visual(0.);
    assert!(d.visual.field.data.is_none());
}

#[test]
fn thermal_lab_cooling_pause_reset_and_ideal_mode() {
    let mut e = editor();
    e.thermal_demo();
    let t = e.t();
    let d = e.doc_mut();
    let id = d.selected.unwrap();
    let project = d.session.project().clone();
    assert!(d.heat.active);
    d.heat.model.parts.get_mut(&id).unwrap().profile.block = Some(([0.006, 0.002, 0.002], 1.));
    for _ in 0..10 {
        d.tick(0.1);
    }
    let hot = d.heat.model.parts[&id].peak();
    assert!(hot > 25.);
    assert_eq!(d.heat.model.parts[&id].cells.len(), 45);
    d.simulate(Mode::Pause, t);
    d.tick(0.1);
    assert_eq!(hot, d.heat.model.parts[&id].peak());
    d.heat.model.suppress_dc = true;
    d.simulate(Mode::Run, t);
    d.tick(0.2);
    assert!(d.heat.model.parts[&id].peak() < hot);
    d.update_visual(0.);
    assert_eq!(
        d.visual.field.temperatures[&id],
        d.heat.model.parts[&id].peak()
    );
    d.physical(false);
    assert_eq!(&project, d.session.project());
    assert_eq!(
        d.readings().unwrap(),
        &voltspace_solver::solve(&project.circuit, project.simulation).unwrap()
    );
    assert_eq!(d.heat.model.time, 0.);
}

#[test]
fn meter_follows_sensor_controls_and_history() {
    let mut screen = Screen::new();
    screen.editor.sensor_demo(false).unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    let initial = screen.editor.doc().session.project().clone();
    let read = |s: &Screen| s.editor.doc().mount.meter_voltage().unwrap();
    screen.click(220., 438.); // 10 MOhm
    screen.frame(vec![]);
    assert!((read(&screen) - 5. / 2.001).abs() < 1e-10);
    screen.click(168., 294.); // 50 degrees Celsius
    screen.frame(vec![]);
    let ratio = (3950_f64 * (1. / 323.15 - 1. / 298.15)).exp();
    assert!((read(&screen) - 5. / (1. + 1. / ratio + 0.001)).abs() < 1e-10);
    screen.click(644., 114.); // Undo
    screen.frame(vec![]);
    assert_eq!(screen.editor.doc().session.project(), &initial);
    assert!(screen.editor.doc().mount.meter_voltage().is_none());
}

#[test]
fn meter_on_breadboard_uses_clicked_contacts() {
    let mut screen = Screen::new();
    screen.editor.sensor_demo(false).unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    let reading = |s: &Screen| s.editor.doc().mount.meter_voltage();
    assert!((reading(&screen).unwrap() - 2.5).abs() < 1e-10);
    let initial = screen.editor.doc().session.project().clone();
    screen.click(822., 367.); // Column 20, row E
    screen.frame(vec![]);
    assert_eq!(reading(&screen), None);
    screen.click(707., 367.); // Column 14, row E
    screen.frame(vec![]);
    assert!((reading(&screen).unwrap() + 2.5).abs() < 1e-10);
    assert_eq!(screen.editor.doc().session.project(), &initial);
}

#[test]
fn repair_hints_separate_physical_and_schematic_nets() {
    use voltspace_project::board::{PITCH, RouteHint::*};
    let mut e = editor();
    e.repair_demo().unwrap();
    let p = e.doc().session.project();
    let b = p.layout.board.as_ref().unwrap();
    let r = b.inspect(p).unwrap();
    let pt = |x, y| [x * PITCH, y * PITCH];
    let a = pt(29, 1);
    let b_end = pt(31, 1);
    assert_eq!(r.suggest_bridge(), Some([a, b_end]));
    assert_eq!(r.route_hint(Some(a), pt(1, 2)), Some(Conflict));
    assert_eq!(r.route_hint(Some(a), pt(2, 1)), Some(Connected));
    assert_eq!(r.route_hint(Some(a), pt(23, 1)), Some(Occupied));
    assert_eq!(r.route_hint(Some(a), pt(37, 6)), Some(Occupied));
    assert_eq!(r.route_hint(Some(a), pt(37, 8)), Some(Repair));
    assert_eq!(r.route_hint(Some(a), pt(37, 11)), Some(Free));
    assert_eq!(r.repair_targets(a).count(), 27);
    assert_eq!(r.connected_holes(a).count(), 25);
    assert_eq!(r.connected_holes(b_end).count(), 30);
    assert_eq!(r.connected_holes(pt(1, 2)).count(), 55);
    assert!(r.connected_holes(pt(1, 2)).any(|hole| hole == pt(47, 7)));
    assert_eq!(b.tracks.len(), 3);
}

#[test]
fn repair_pointer_skips_occupied_and_restores_power() {
    let mut screen = Screen::new();
    screen.editor.repair_demo().unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    let before = screen.editor.doc().session.project().clone();
    screen.click(185., 140.); // Cancel the initial suggestion
    screen.click(170., 403.); // Suggest jumper from the DRC panel
    assert_eq!(screen.editor.doc().session.project(), &before);
    screen.click(796., 292.); // Column 37 already holds a jumper
    assert_eq!(screen.editor.doc().session.project(), &before);
    screen.click(723., 292.); // Column 31
    let p = screen.editor.doc().session.project();
    let board = p.layout.board.as_ref().unwrap();
    assert_eq!(p.circuit, before.circuit);
    assert_eq!(board.tracks.len(), 4);
    let r = board.inspect(p).unwrap();
    assert!(r.issues.is_empty());
    assert!(r.suggest_bridge().is_none());
    assert_eq!(r.connected_holes(board.tracks[3].a).count(), 55);
    let (c, cfg) = board.assembled(p).unwrap();
    let v = voltspace_solver::solve(&c, cfg).unwrap().volts[&c.components[2].nodes()[0]];
    assert!((v - 6.).abs() < 1e-10);
}

#[test]
fn split_rail_pointer_removes_and_restores_supply() {
    let mut screen = Screen::new();
    screen.editor.rails_demo().unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    let board = |s: &Screen| {
        s.editor
            .doc()
            .session
            .project()
            .layout
            .board
            .clone()
            .unwrap()
    };
    let original = board(&screen);
    screen.click(467., 114.); // Remove
    screen.click(710., 292.); // Positive jumper, columns 29 to 31
    let mut expected = original.clone();
    expected.tracks.pop();
    assert_eq!(board(&screen).tracks, expected.tracks);
    screen.click(644., 114.); // Undo
    assert_eq!(board(&screen), original);
}

#[test]
fn split_rail_bridge_controls_divider() {
    let mut e = editor();
    e.rails_demo().unwrap();
    let p = e.doc().session.project();
    let mut b = p.layout.board.clone().unwrap();
    let read = |b: &voltspace_project::board::Board| {
        let (c, cfg) = b.assembled(p).unwrap();
        voltspace_solver::solve(&c, cfg).unwrap().volts[&c.components[2].nodes()[0]]
    };
    assert!(b.inspect(p).unwrap().issues.is_empty());
    assert!((read(&b) - 6.).abs() < 1e-10);
    let bridge = b.tracks.pop().unwrap();
    assert!(!b.inspect(p).unwrap().opens.is_empty());
    assert!(read(&b).abs() < 1e-10);
    b.tracks.push(bridge);
    assert!((read(&b) - 6.).abs() < 1e-10);
}

#[test]
fn strip_pointer_restores_and_cuts_copper() {
    let mut screen = Screen::new();
    screen.editor.strip_demo().unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    for expected in [false, true] {
        screen.click(736., 272.);
        let board = screen
            .editor
            .doc()
            .session
            .project()
            .layout
            .board
            .as_ref()
            .unwrap();
        assert_eq!(board.strip_cuts.contains(&[3, 8]), expected);
    }
}

#[test]
fn strip_cut_roundtrip_and_history() {
    let mut editor = editor();
    editor.strip_demo().unwrap();
    let t = editor.t();
    let d = editor.doc_mut();
    let initial = d.session.project().clone();
    let read = |p: &Project| {
        let b = p.layout.board.as_ref().unwrap();
        let (c, cfg) = b.assembled(p).unwrap();
        voltspace_solver::solve(&c, cfg).unwrap().volts[&c.components[2].nodes()[0]]
    };
    let restored = Project::decode(&serde_json::to_string(&initial).unwrap()).unwrap();
    assert_eq!(restored, initial);
    assert!((read(&restored) - 6.).abs() < 1e-10);
    let mut next = restored;
    next.layout
        .board
        .as_mut()
        .unwrap()
        .toggle_cut([3, 8])
        .unwrap();
    assert_eq!(next.circuit, initial.circuit);
    assert!(d.edit(Command::Replace(next), t));
    assert!((read(d.session.project()) - 9.).abs() < 1e-10);
    d.history(false, t);
    assert_eq!(*d.session.project(), initial);
    d.history(true, t);
    assert!((read(d.session.project()) - 9.).abs() < 1e-10);
}

#[test]
fn esp32_physical_divider_matches_schematic() {
    let mut e = editor();
    e.esp32_demo().unwrap();
    let p = e.doc().session.project();
    let board = p.layout.board.as_ref().unwrap();
    let check = board.inspect(p).unwrap();
    assert!(check.issues.is_empty(), "{:?}", check.issues);
    let (c, cfg) = board.assembled(p).unwrap();
    for (c, cfg) in [(&c, cfg), (&p.circuit, p.simulation)] {
        let result = voltspace_solver::solve(c, cfg).unwrap();
        assert!((result.volts[&c.components[2].nodes()[0]] - 2.2).abs() < 1e-10);
    }
}

#[test]
fn mount_dividers_and_history() {
    for pcb in [false, true] {
        let mut e = editor();
        e.mounting_demo(pcb).unwrap();
        let t = e.t();
        let d = e.doc_mut();
        let p = d.session.project().clone();
        let b = p.layout.board.as_ref().unwrap();
        let check = b.inspect(&p).unwrap();
        assert!(check.issues.is_empty(), "{:?}", check.issues);
        let (c, cfg) = b.assembled(&p).unwrap();
        let result = voltspace_solver::solve(&c, cfg).unwrap();
        let out = c.components[2].nodes()[0];
        assert!((result.volts[&out] - 6.).abs() < 1e-10);
        let mut broken = p.clone();
        let board = broken.layout.board.as_mut().unwrap();
        if pcb {
            board.vias.clear()
        } else {
            board.tracks.remove(0);
        }
        assert_eq!(board.inspect(&p).unwrap().opens.len(), 1);
        let (c, cfg) = board.assembled(&p).unwrap();
        let s = voltspace_solver::solve(&c, cfg).unwrap();
        assert!(s.amperes[&c.components[1].id].abs() < 1e-10);
        assert_eq!(broken.circuit, p.circuit);
        assert!(d.edit(Command::Replace(broken.clone()), t));
        d.history(false, t);
        assert_eq!(d.session.project(), &p);
        d.history(true, t);
        assert_eq!(d.session.project(), &broken);
        let path = std::env::temp_dir().join(format!("{}.json", Object::new_v4()));
        p.save(&path).unwrap();
        assert_eq!(Project::load(&path).unwrap(), p);
        std::fs::remove_file(path).unwrap();
        assert!(d.edit(Command::Remove(p.circuit.components[2].id), t));
        assert_eq!(
            d.session
                .project()
                .layout
                .board
                .as_ref()
                .unwrap()
                .parts
                .len(),
            2
        );
    }
}

#[test]
fn mount_pointer_edit_jumper_and_footprint() {
    let mut screen = Screen::new();
    screen.editor.mounting_demo(false).unwrap();
    screen.frame(vec![]);
    screen.frame(vec![]);
    let board = |s: &Screen| {
        s.editor
            .doc()
            .session
            .project()
            .layout
            .board
            .clone()
            .unwrap()
    };
    let before = board(&screen);
    screen.click(467., 114.); // Remove
    screen.click(592., 271.);
    assert_eq!(board(&screen).tracks.len(), 1);
    screen.click(405., 114.); // Jumper
    screen.click(592., 234.);
    screen.click(592., 291.);
    let p = screen.editor.doc().session.project();
    assert!(board(&screen).inspect(p).unwrap().issues.is_empty());
    let id = p.circuit.components[2].id;
    screen.click(143., 248.); // R2
    screen.click(707., 329.);
    assert_eq!(board(&screen).parts, before.parts, "occupied hole");
    screen.click(707., 367.);
    assert_eq!(board(&screen).parts[&id][0].at, [14 * 254, 8 * 254]);
}

#[test]
fn laboratory_reports() {
    use voltspace_labs::school::{Task, Workbook};
    let mut w = Workbook::new(Task::builtin(11).unwrap()).unwrap();
    assert!(report::export(&w, "html").is_err());
    w.measured = true;
    w.student = "<script>test</script>".into();
    let text = String::from_utf8(report::export(&w, "html").unwrap()).unwrap();
    assert!(!text.contains("<script>"));
    assert!(text.contains("&lt;script&gt;"));
    assert!(text.contains("viewBox="));
    w.student.clear();
    let pdf = report::export(&w, "pdf").unwrap();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(pdf.ends_with(b"%%EOF\n"));
    let csv = report::export(&w, "csv").unwrap();
    assert_eq!(String::from_utf8(csv.clone()).unwrap().lines().count(), 21);
    if let Some(dir) = std::env::var_os("VOLTSPACE_LAB_SAMPLES") {
        for (name, bytes) in [
            ("rc.pdf", pdf),
            ("rc.csv", csv),
            ("rc.html", report::export(&w, "html").unwrap()),
            ("rc.task.json", serde_json::to_vec_pretty(&w.task).unwrap()),
        ] {
            std::fs::write(Path::new(&dir).join(name), bytes).unwrap();
        }
    }
    w.project.circuit.wires.clear();
    assert!(report::export(&w, "csv").is_err());
}

#[test]
fn laboratory_pointer_start_and_run() {
    let mut screen = Screen::new();
    screen.editor.laboratory_library();
    for _ in 0..5 {
        screen.frame(vec![])
    }
    screen.click(214., 453.);
    screen.click(553., 193.);
    screen.click(192., 157.);
    assert_eq!(screen.editor.tabs.len(), 2);
    let d = screen.editor.doc();
    assert_eq!(d.session.project().name, "Заряд RC-цепи");
    assert_eq!(
        d.session.project().circuit.components[1].parameter.value_si,
        1250.
    );
    assert!(!d.dirty());
    screen.click(851., 540.);
    assert!(screen.editor.doc().dirty());
}

#[test]
fn graph_worker_tracks_new_nominal_and_selection() {
    let mut editor = editor();
    let ctx = Context::default();
    let mut view = View::default();
    let t = editor.t();
    let id = editor.doc().selected.unwrap();
    for r in [2000., 1000.] {
        if r == 1000. {
            editor.doc_mut().edit(Command::SetValue(id, r), t);
            assert!(editor.doc().sweep.is_none());
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
            ..Default::default()
        };
        let mut frame = ctx.run_ui(input, |ui| editor.frame(ui.ctx(), &mut view));
        frame.textures_delta.clear();
        let job = editor.doc_mut().sweep.as_mut().unwrap();
        let start = std::time::Instant::now();
        while job.poll().is_none() {
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let curve = job.poll().unwrap().as_ref().unwrap();
        assert_eq!(curve[0].0, r * 0.25);
        for &(x, y) in curve {
            assert!((y - 9. * x / (1000. + x)).abs() < 1e-10);
        }
    }
    editor.doc_mut().select(None);
    assert!(editor.doc().sweep.is_none());
}

#[test]
fn running_dc_replaces_stale_jobs_and_stops() {
    let e = editor();
    let t = e.t();
    let mut p = e.doc().session.project().clone();
    for i in 0..64 {
        p.circuit.components.push(voltspace_components::make(
            Resistor,
            format!("RX{i}"),
            p.circuit.components[1].nodes(),
            1000.,
        ));
    }
    p.layout.sheet = None;
    let mut d = Document::open(p, "test".into(), t).unwrap();
    assert!(d.computing());
    let id = d.session.project().circuit.components[1].id;
    d.edit(Command::SetValue(id, 1500.), t);
    d.simulate(Mode::Stop, t);
    d.tick(0.1);
    assert!(!d.computing() && d.readings().is_none());
    d.simulate(Mode::Run, t);
    d.edit(Command::SetValue(id, 1800.), t);
    let p = d.session.project();
    let expected = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
    let start = std::time::Instant::now();
    while d.computing() {
        assert!(start.elapsed().as_secs() < 10);
        std::thread::sleep(std::time::Duration::from_millis(2));
        d.tick(0.);
    }
    assert_eq!(d.readings(), Some(&expected));
}

#[test]
fn start_preview_opens_the_chosen_value_and_keeps_user_tabs() {
    let mut s = Screen::new();
    s.editor.start_page(true).unwrap();
    assert!(!s.editor.layout.intro_seen);
    s.frame(vec![]);
    s.click(452., 629.);
    s.click(1160., 635.);
    assert!(s.editor.start.is_none());
    assert!(s.editor.layout.intro_seen);
    assert_eq!(s.editor.tabs.len(), 1);
    let project = s.editor.doc().session.project();
    let r2 = &project.circuit.components[2];
    assert_eq!(r2.parameter.value_si, 1000.);
    let sol = voltspace_solver::solve(&project.circuit, project.simulation).unwrap();
    assert!((sol.branches[&r2.id][0].voltage - 4.5).abs() < 1e-10);
    s.editor.start_page(false).unwrap();
    s.frame(vec![]);
    s.click(95., 102.);
    assert!(s.editor.start.is_none());
    assert_eq!(s.editor.tabs.len(), 2);
    assert!(
        s.editor
            .doc()
            .session
            .project()
            .circuit
            .components
            .is_empty()
    );
    assert_eq!(
        s.editor.tabs[0].session.project().circuit.components[2]
            .parameter
            .value_si,
        1000.
    );
}

#[test]
fn first_experiment_skip_persists_and_can_be_replayed() {
    let mut s = Screen::new();
    let escape = |s: &mut Screen| {
        for pressed in [true, false] {
            s.frame(vec![bevy_egui::egui::Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    };
    s.editor.start_page(true).unwrap();
    escape(&mut s);
    assert!(s.editor.start.is_some());
    let json = serde_json::to_string(&s.editor.layout).unwrap();
    let saved: LayoutConfig = serde_json::from_str(&json).unwrap();
    assert!(saved.intro_seen);
    s.editor = Editor::with_config(Settings::default(), saved).unwrap();
    s.editor.start_page(true).unwrap();
    escape(&mut s);
    assert!(s.editor.start.is_none());
    s.editor.start_tour().unwrap();
    escape(&mut s);
    assert!(s.editor.start.is_some());
    escape(&mut s);
    assert!(s.editor.start.is_none());
}

#[test]
fn tutorial_wiring_solves_meter_and_load() {
    for step in 0..=7 {
        let mut e = editor();
        e.wiring_lesson(step);
        let p = e.doc().session.project();
        p.validate().unwrap();
        assert_eq!(
            p.circuit.wires.len(),
            [0, 0, 0, 1, 2, 3, 3, 5][step as usize]
        );
        if step == 7 {
            let result = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
            let load = &p.circuit.components[1];
            let meter = &p.circuit.components[2];
            assert!((result.branches[&load.id][0].current - 0.005).abs() < 1e-10);
            assert!(
                (voltspace_instruments::voltage(&result, meter.nodes()).unwrap() - 5.).abs() < 1e-9
            );
        }
    }
}

#[test]
fn tutorial_opens_without_changing_the_active_project() {
    let mut screen = Screen::new();
    let before = screen.editor.doc().session.project().clone();
    for en in [false, true] {
        screen.editor.settings.english = en;
        screen.editor.start_video().unwrap();
        screen.frame(vec![]);
        screen.frame(vec![]);
        screen.editor.leave_start();
        assert_eq!(&before, screen.editor.doc().session.project());
    }
}

#[test]
fn start_keyboard_modal_and_escape_preserve_edits() {
    let mut s = Screen::new();
    let t = s.editor.t();
    let id = s.editor.doc().selected.unwrap();
    s.editor.doc_mut().edit(Command::SetValue(id, 1500.), t);
    s.editor.start_page(false).unwrap();
    s.frame(vec![]);
    let key = |s: &mut Screen, key| {
        for pressed in [true, false] {
            s.frame(vec![bevy_egui::egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    };
    s.click(94., 141.);
    assert!(matches!(
        s.editor.dialog,
        Some(Dialog::File(FileAction::Load))
    ));
    key(&mut s, Key::Escape);
    assert!(s.editor.dialog.is_none() && s.editor.start.is_some());
    key(&mut s, Key::F1);
    key(&mut s, Key::Escape);
    assert!(s.editor.start.is_some());
    key(&mut s, Key::Escape);
    assert!(s.editor.start.is_none());
    assert_eq!(s.editor.tabs.len(), 1);
    assert_eq!(
        s.editor.doc().component().unwrap().parameter.value_si,
        1500.
    );
    assert!(s.editor.doc().dirty() && s.editor.doc().session.can_undo());
}
