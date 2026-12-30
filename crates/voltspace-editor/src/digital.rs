use super::*;
use voltspace_solver::digital::{self as sim, Level, Record, Stimulus};

#[derive(Default)]
pub(super) struct Analyzer {
    pub active: bool,
    pub view: LogicView,
    pub settings: sim::Settings,
    pub result: Option<VsResult<Record>>,
    cursor: u64,
    playing: bool,
    fraction: f64,
    duration: f64,
    pin: usize,
}
fn tr(en: bool, ru: &'static str, english: &'static str) -> &'static str {
    if en { english } else { ru }
}
impl Analyzer {
    pub fn playback(&self) -> Mode {
        if self.playing {
            Mode::Run
        } else if self.cursor == 0 {
            Mode::Stop
        } else {
            Mode::Pause
        }
    }
    pub fn control(&mut self, p: &Project, mode: Mode) {
        self.playing = mode == Mode::Run;
        if mode == Mode::Stop {
            self.cursor = 0;
            self.fraction = 0.;
            self.seek(p);
        }
    }
    pub fn invalidate(&mut self) {
        self.result = None;
        self.view = LogicView::default();
    }
    fn seek(&mut self, p: &Project) {
        let Some(Ok(r)) = &self.result else { return };
        self.view.nodes.clear();
        for n in &p.circuit.nodes {
            if let Some(s) = r.sample(n.id, self.cursor) {
                self.view.nodes.insert(n.id, s.value.symbol());
            }
        }
        for c in &p.circuit.components {
            if let Some(part) = &c.spec
                && part.id == "vs.seven-segment"
            {
                let bits = ["A", "B", "C", "D", "E", "F", "G", "DP"].map(|key| {
                    let i = part.pins.iter().position(|v| v == key).unwrap();
                    self.view.nodes[&c.terminals[i].node]
                });
                self.view.digits.insert(c.id, bits);
            }
        }
    }
    pub fn tick(&mut self, p: &Project, dt: f64) {
        if !self.active {
            return;
        }
        if self.result.is_none() {
            self.settings.stimuli.retain(|s| {
                p.circuit.nodes.iter().any(|n| n.id == s.node) && s.ns <= self.settings.stop_ns
            });
            self.result = Some(sim::simulate(&p.circuit, p.simulation, &self.settings));
            self.cursor = self.cursor.min(self.settings.stop_ns);
            self.seek(p);
        }
        if self.playing && matches!(self.result, Some(Ok(_))) {
            self.fraction +=
                dt.clamp(0., 0.2) * self.settings.stop_ns as f64 / self.duration.max(1.);
            let delta = self.fraction.floor() as u64;
            self.fraction -= delta as f64;
            self.cursor = (self.cursor + delta) % (self.settings.stop_ns + 1);
            self.seek(p);
        }
    }
    pub fn panel(&mut self, ui: &mut Ui, p: &Project, selected: Option<Object>, en: bool) {
        ui.horizontal(|ui| {
            ui.strong(tr(en, "Цифровой режим", "Digital mode"));
            if ui.button(tr(en, "Закрыть", "Close")).clicked() {
                self.active = false;
                self.invalidate();
            }
        });
        if !self.active {
            return;
        }
        let mut dirty = false;
        ui.horizontal(|ui| {
            ui.label(tr(en, "Запись", "Record"));
            dirty |= ui
                .add(
                    DragValue::new(&mut self.settings.stop_ns)
                        .range(1..=1_000_000_000_000_u64)
                        .speed(100.)
                        .suffix(" ns"),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label(tr(en, "Задержка", "Delay"));
            dirty |= ui
                .add(
                    DragValue::new(&mut self.settings.delay_ns)
                        .range(0..=1_000_000_000_u64)
                        .suffix(" ns"),
                )
                .changed();
        });
        if let Some(c) = p.circuit.components.iter().find(|c| Some(c.id) == selected)
            && let Some(s) = &c.spec
            && let Some((kind, inputs, outputs)) = sim::layout(&s.id)
        {
            if !inputs.is_empty() && !outputs.is_empty() {
                ui.horizontal(|ui| {
                    let mut custom = self.settings.delays.contains_key(&c.id);
                    if ui.checkbox(&mut custom, format!("Δt {}", c.name)).changed() {
                        dirty = true;
                        if custom {
                            self.settings.delays.insert(c.id, self.settings.delay_ns);
                        } else {
                            self.settings.delays.remove(&c.id);
                        }
                    }
                    if let Some(t) = self.settings.delays.get_mut(&c.id) {
                        dirty |= ui
                            .add(DragValue::new(t).range(0..=1_000_000_000_u64).suffix(" ns"))
                            .changed();
                    }
                });
            }
            if let Some(rows) = sim::truth_table(&s.id) {
                ui.collapsing(
                    tr(en, "Таблица истинности", "Truth table"),
                    |ui| {
                        ui.monospace(format!("{inputs} -> {outputs}"));
                        let values = |v: Vec<Level>| {
                            v.into_iter()
                                .map(|b| b.symbol().to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        };
                        for (x, y) in rows {
                            ui.monospace(format!("{} -> {}", values(x), values(y)));
                        }
                    },
                );
            }
            let keys = if kind == sim::Kind::Input {
                "Y"
            } else {
                inputs
            };
            let pins: Vec<_> = keys
                .split_whitespace()
                .filter_map(|k| s.pins.iter().position(|v| v == k))
                .collect();
            if !pins.is_empty() {
                if !pins.contains(&self.pin) {
                    self.pin = pins[0];
                }
                ui.label(tr(en, "Сигнал в позиции курсора", "Drive at cursor"));
                ui.horizontal_wrapped(|ui| {
                    ComboBox::from_id_salt("digital_pin")
                        .width(58.)
                        .selected_text(&s.pins[self.pin])
                        .show_ui(ui, |ui| {
                            for &i in &pins {
                                ui.selectable_value(&mut self.pin, i, &s.pins[i]);
                            }
                        });
                    let node = c.terminals[self.pin].node;
                    for value in [Level::Low, Level::High, Level::X, Level::Z] {
                        if ui.button(value.symbol().to_string()).clicked() {
                            self.settings
                                .stimuli
                                .retain(|x| x.node != node || x.ns != self.cursor);
                            self.settings.stimuli.push(Stimulus {
                                ns: self.cursor,
                                node,
                                value,
                            });
                            self.playing = false;
                            dirty = true;
                        }
                    }
                });
            }
        }
        if !self.settings.stimuli.is_empty()
            && ui
                .button(tr(en, "Очистить воздействия", "Clear stimuli"))
                .clicked()
        {
            self.settings.stimuli.clear();
            dirty = true;
        }
        if let Some(Ok(r)) = &self.result {
            if let Some(&(ns, net)) = r.conflicts.first() {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!(
                        "{} ×{} · {} ns · {}",
                        tr(en, "Конфликт", "Conflict"),
                        r.conflicts.len(),
                        ns,
                        r.labels.get(&net).map_or("GND", String::as_str)
                    ),
                );
            }
        } else if let Some(Err(e)) = &self.result {
            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
        }
        if dirty {
            self.invalidate();
        }
        ui.separator();
    }
    pub fn chart(&mut self, ui: &mut Ui, p: &Project, en: bool, palette: Palette) {
        let Some(result) = &self.result else { return };
        let r = match result {
            Ok(r) => r,
            Err(e) => {
                ui.colored_label(palette.danger, e.to_string());
                return;
            }
        };
        let mut cursor = self.cursor;
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.playing, tr(en, "Ход", "Play"));
            if ui.button(tr(en, "В начало", "Rewind")).clicked() {
                cursor = 0;
                self.playing = false;
            }
            if ui.button(tr(en, "След. событие", "Next event")).clicked() {
                cursor = r.next(cursor).unwrap_or(r.stop_ns);
                self.playing = false;
            }
            if ui
                .add(
                    DragValue::new(&mut cursor)
                        .range(0..=r.stop_ns)
                        .suffix(" ns"),
                )
                .changed()
            {
                self.playing = false;
            }
            ui.add(
                DragValue::new(&mut self.duration)
                    .range(1.0..=120.)
                    .speed(0.2)
                    .suffix(tr(en, " с/запись", " s/record")),
            );
            ui.label(format!("T = {} ns", r.stop_ns));
        });
        let mut rows: Vec<_> = r.labels.iter().collect();
        rows.sort_by_key(|(id, name)| (r.traces[id].len() <= 1, *name));
        ScrollArea::vertical()
            .id_salt("events")
            .show_rows(ui, 20., rows.len(), |ui, range| {
                for index in range {
                    let (&net, name) = rows[index];
                    let (area, response) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 20.),
                        Sense::click_and_drag(),
                    );
                    if area.width() < 145. {
                        continue;
                    }
                    let draw = ui.painter_at(area);
                    let graph = Rect::from_min_max(area.min + vec2(112., 0.), area.max);
                    let x = |ns: u64| {
                        graph.left() + graph.width() * (ns as f64 / r.stop_ns as f64) as f32
                    };
                    if (response.clicked() || response.dragged())
                        && let Some(at) = response.interact_pointer_pos()
                    {
                        cursor = (((at.x - graph.left()) / graph.width()).clamp(0., 1.) as f64
                            * r.stop_ns as f64)
                            .round() as u64;
                        self.playing = false;
                    }
                    let changes = &r.traces[&net];
                    let now = changes[changes.partition_point(|c| c.ns <= cursor) - 1];
                    draw.text(
                        area.left_center(),
                        Align2::LEFT_CENTER,
                        name,
                        FontId::monospace(11.5),
                        palette.ink,
                    );
                    draw.rect_filled(graph, 0, BG);
                    draw.rect_filled(
                        Rect::from_center_size(area.left_center() + vec2(98., 0.), vec2(18., 18.)),
                        1,
                        BG,
                    );
                    draw.text(
                        area.left_center() + vec2(98., 0.),
                        Align2::CENTER_CENTER,
                        now.value.symbol(),
                        FontId::monospace(12.),
                        logic_color(now.value.symbol()),
                    );
                    for i in 1..10 {
                        draw.vline(
                            graph.left() + i as f32 * graph.width() / 10.,
                            graph.y_range(),
                            Stroke::new(1., Color32::from_white_alpha(30)),
                        );
                    }
                    let y = |v| {
                        graph.center().y
                            + match v {
                                Level::High => -6.,
                                Level::Low => 6.,
                                _ => 0.,
                            }
                    };
                    for (i, c) in changes.iter().enumerate() {
                        let a = x(c.ns);
                        let b = changes.get(i + 1).map_or(graph.right(), |v| x(v.ns));
                        let color = logic_color(c.value.symbol());
                        if i > 0 {
                            draw.line_segment(
                                [pos2(a, y(changes[i - 1].value)), pos2(a, y(c.value))],
                                Stroke::new(1., color),
                            );
                        }
                        if c.value == Level::X || c.value == Level::Z {
                            draw.rect_filled(
                                Rect::from_min_max(
                                    pos2(a, graph.top() + 2.),
                                    pos2(b, graph.bottom() - 2.),
                                ),
                                0,
                                color.gamma_multiply(if c.conflict { 0.65 } else { 0.2 }),
                            );
                            if b - a > 16. {
                                draw.text(
                                    pos2((a + b) * 0.5, y(c.value)),
                                    Align2::CENTER_CENTER,
                                    c.value.symbol(),
                                    FontId::monospace(11.),
                                    color,
                                );
                            }
                        } else {
                            draw.hline(a..=b, y(c.value), Stroke::new(1.7, color));
                        }
                    }
                    draw.vline(x(cursor), graph.y_range(), Stroke::new(1.3, palette.copper));
                }
            });
        if self.cursor != cursor {
            self.cursor = cursor;
            self.seek(p);
        }
    }
}
impl Editor {
    pub fn digital_analyzer(&mut self) {
        self.output(Output::Graph);
        self.layout.panel(Dock::Properties).hidden = false;
        let d = self.doc_mut();
        d.logic.active = true;
        d.logic.duration = 12.;
        d.logic.invalidate();
    }
    pub fn pull_demo(&mut self) {
        let (p, bus) = pull_circuit();
        self.next += 1;
        self.open(Ok(p), format!("pull-{}", self.next));
        self.view(false);
        self.digital_analyzer();
        let d = self.doc_mut();
        d.select(Some(bus));
        d.canvas.request_fit = true;
        d.logic.settings.stop_ns = 4000;
        d.logic.playing = true;
    }
    pub fn counter_demo(&mut self) {
        let (p, rst, id) = demo();
        self.next += 1;
        self.open(Ok(p), format!("logic-{}", self.next));
        self.view(true);
        self.digital_analyzer();
        let d = self.doc_mut();
        d.select(Some(id));
        d.zoom = 0.78;
        d.logic.settings.stop_ns = 10_000;
        d.logic.settings.stimuli = vec![
            Stimulus {
                ns: 0,
                node: rst,
                value: Level::High,
            },
            Stimulus {
                ns: 100,
                node: rst,
                value: Level::Low,
            },
        ];
        d.logic.playing = true;
    }
}
fn pull_circuit() -> (Project, Object) {
    let mut p = Project::blank("Open drain · 1 MHz".into());
    let mut add = |key: &str, x, y| {
        let spec = voltspace_components::builtins()
            .iter()
            .find(|s| s.id == key)
            .unwrap();
        scene::place_spec(&mut p, spec, [x, y, 0.]);
        p.circuit
            .components
            .last()
            .unwrap()
            .all_nodes()
            .collect::<Vec<_>>()
    };
    let clock = add("vs.clock", 4., 0.);
    let gate = add("vs.open-drain", 1., 0.);
    let pull = add("vs.pull-up", -2., -2.);
    let led = add("vs.logic-indicator", -4., 0.);
    p.circuit.components[0].parameter.value_si = 1e6;
    let ground = p.simulation.ground;
    for pair in [
        [clock[0], gate[2]],
        [gate[0], pull[0]],
        [pull[0], led[0]],
        [clock[1], ground],
        [gate[1], ground],
        [pull[1], gate[1]],
        [led[1], pull[1]],
    ] {
        scene::connect(&mut p, pair, vec![]);
    }
    let mut sheet = p.schematic().expect("valid pull-up topology");
    sheet.routes.clear();
    sheet.anchors.insert(ground, [-22., 9.]);
    for (part, (center, turn)) in p.circuit.components.iter().zip([
        ([-16., 1.5], 2),
        ([2., 0.], 0),
        ([2., -9.], 0),
        ([2., -17.], 0),
    ]) {
        sheet
            .parts
            .insert(part.id, voltspace_project::sheet::Pose { center, turn });
    }
    sheet.routes.insert(p.circuit.wires[4].id, vec![[8., 9.]]);
    p.set_sheet(sheet);
    (p, gate[0])
}
fn demo() -> (Project, Object, Object) {
    let mut p = Project::blank("Counter HEX".into());
    p.layout.surface = voltspace_project::Surface::Bench;
    let mut add = |id: &str, x, y| {
        let s = voltspace_components::builtins()
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        scene::place_spec(&mut p, s, [x, y, 0.]);
        p.circuit
            .components
            .last()
            .unwrap()
            .all_nodes()
            .collect::<Vec<_>>()
    };
    let clk = add("vs.clock", 4.2, 1.3);
    let hi = add("vs.logic-input", 4.2, 0.);
    let rst = add("vs.logic-input", 4.2, -1.3);
    let q = add("vs.counter", 1.25, 0.);
    let hex = add("vs.hex", -1.6, 0.);
    let display = add("vs.seven-segment", -4.5, 0.);
    let counter = p.circuit.components[3].id;
    p.circuit.components[0].parameter.value_si = 1e6;
    p.circuit.components[2].parameter.value_si = 0.;
    let mut wire = |a, b| {
        scene::connect(&mut p, [a, b], vec![]);
    };
    wire(clk[0], q[7]);
    wire(hi[0], q[5]);
    wire(rst[0], q[3]);
    for i in 0..4 {
        wire(q[i * 2], hex[3 + i * 2]);
    }
    for (a, b) in [0, 2, 4, 6, 8, 10, 11]
        .into_iter()
        .zip([0, 2, 3, 4, 5, 6, 7])
    {
        wire(hex[a], display[b]);
    }
    wire(display[8], display[1]);
    p.layout
        .positions
        .insert(p.simulation.ground, [0., 2.3, 0.]);
    let mut sheet = p.schematic().expect("valid demo topology");
    sheet.routes.clear();
    sheet.anchors.insert(p.simulation.ground, [0., 13.]);
    for (c, at) in p.circuit.components.iter().zip([
        [28., 10.],
        [28., 0.],
        [28., -10.],
        [9., 0.],
        [-9., 0.],
        [-28., 0.],
    ]) {
        sheet.parts.insert(
            c.id,
            voltspace_project::sheet::Pose {
                center: at,
                turn: 0,
            },
        );
    }
    p.set_sheet(sheet);
    (p, rst[0], counter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Level::*;
    fn place(p: &mut Project, id: &str) -> Vec<Object> {
        let s = voltspace_components::builtins()
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        scene::place_spec(p, s, [0.; 3]);
        p.circuit.components.last().unwrap().all_nodes().collect()
    }
    #[test]
    fn weak_pulls_yield_to_active_outputs_and_preserve_conflicts() {
        let (mut p, bus) = pull_circuit();
        let run = |p: &Project| {
            sim::simulate(
                &p.circuit,
                p.simulation,
                &sim::Settings {
                    stop_ns: 2000,
                    ..Default::default()
                },
            )
            .unwrap()
        };
        let r = run(&p);
        assert!(r.conflicts.is_empty());
        let samples = [100, 600].map(|ns| r.sample(bus, ns).unwrap().value);
        assert!(samples.contains(&Low) && samples.contains(&High));
        let released = if samples[0] == High { 100 } else { 600 };
        let driven = 700 - released;
        let down = place(&mut p, "vs.pull-down");
        scene::connect(&mut p, [down[0], bus], vec![]);
        let r = run(&p);
        let c = r.sample(bus, released).unwrap();
        assert_eq!((c.value, c.conflict), (X, true));
        let c = r.sample(bus, driven).unwrap();
        assert_eq!((c.value, c.conflict), (Low, false));
    }
    #[test]
    fn catalog_pin_contracts() {
        let check = |p: &Project| {
            let r = sim::simulate(&p.circuit, p.simulation, &sim::Settings::default()).unwrap();
            assert!(r.conflicts.is_empty());
        };
        let mut p = Project::blank("Logic batch".into());
        for s in voltspace_components::builtins()
            .iter()
            .filter(|s| s.category == voltspace_components::Category::Digital)
        {
            if p.circuit.nodes.len() + s.pins.len() > 256 {
                check(&p);
                p = Project::blank("Logic batch".into());
            }
            place(&mut p, &s.id);
        }
        check(&p);
    }
    #[test]
    fn clock_counter_hex_propagation() {
        let (p, rst, counter) = demo();
        let mut a = Analyzer {
            active: true,
            ..Default::default()
        };
        a.settings.stop_ns = 20_000;
        a.settings.stimuli = vec![
            Stimulus {
                ns: 0,
                node: rst,
                value: High,
            },
            Stimulus {
                ns: 100,
                node: rst,
                value: Low,
            },
        ];
        a.tick(&p, 0.);
        let first = p
            .circuit
            .components
            .iter()
            .find(|x| x.id == counter)
            .unwrap()
            .terminals[0]
            .node;
        let r = a.result.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(r.sample(first, 509).unwrap().value, Low);
        assert_eq!(r.sample(first, 510).unwrap().value, High);
        assert_eq!(r.sample(first, 1510).unwrap().value, Low);
        let id = p.circuit.components.last().unwrap().id;
        a.cursor = 519;
        a.seek(&p);
        assert_eq!(
            &a.view.digits[&id],
            &['1', '1', '1', '1', '1', '1', '0', '0']
        );
        a.cursor = 520;
        a.seek(&p);
        assert_eq!(
            &a.view.digits[&id],
            &['0', '1', '1', '0', '0', '0', '0', '0']
        );
        a.cursor = 15520;
        a.seek(&p);
        assert_eq!(
            &a.view.digits[&id],
            &['1', '1', '1', '1', '1', '1', '0', '0']
        );
    }
    #[test]
    fn simultaneous_inputs_transport_and_conflict() {
        let mut p = Project::blank("Events".into());
        let gate = place(&mut p, "vs.xor");
        let probe = place(&mut p, "vs.logic-indicator");
        scene::connect(&mut p, [gate[0], probe[0]], vec![]);
        let mut s = sim::Settings {
            stop_ns: 100,
            ..Default::default()
        };
        for (ns, node, value) in [
            (0, gate[2], Low),
            (0, gate[3], Low),
            (10, gate[2], High),
            (10, gate[3], High),
            (20, gate[2], Low),
            (21, gate[2], High),
            (50, probe[0], High),
            (55, probe[0], Z),
        ] {
            s.stimuli.push(Stimulus { ns, node, value });
        }
        let r = sim::simulate(&p.circuit, p.simulation, &s).unwrap();
        let y = |ns| r.sample(gate[0], ns).unwrap().value;
        assert_eq!(
            [y(9), y(10), y(20), y(30), y(31), y(50), y(55)],
            [X, Low, Low, High, Low, X, Low]
        );
        assert_eq!(r.conflicts, [(50, r.nets[&gate[0]])]);
        assert!(r.sample(probe[0], 50).unwrap().conflict);
        assert_eq!(r.next(10), Some(20));
        s.delay_ns = 0;
        let direct = sim::simulate(&p.circuit, p.simulation, &s).unwrap();
        assert_eq!(direct.sample(gate[0], 20).unwrap().value, High);
    }
    #[test]
    fn adc_gate_and_loaded_dac() {
        let p = voltspace_labs::divider().unwrap();
        let c = &p.circuit;
        let source = &c.components[0];
        let levels = sim::mixed::Levels {
            vil: 0.8,
            vih: 2.,
            low: 0.,
            high: 3.3,
            output_ohms: 300.,
        };
        assert_eq!(levels.adc(1.5).unwrap(), X);
        let mut digital = Project::blank("ADC".into());
        let inv = place(&mut digital, "vs.not");
        let mut settings = sim::Settings::default();
        for (ns, b) in [(0, High), (100, Low), (200, Z)] {
            let result = levels.drive(c, p.simulation, source.id, b).unwrap();
            let stimulus = levels.sample(&result, source.nodes(), inv[2], ns).unwrap();
            if b == High {
                assert!((result.volts[&source.nodes()[0]] - 3.).abs() < 1e-10);
            }
            settings.stimuli.push(stimulus);
        }
        let r = sim::simulate(&digital.circuit, digital.simulation, &settings).unwrap();
        assert_eq!(r.sample(inv[0], 10).unwrap().value, Low);
        assert_eq!(r.sample(inv[0], 110).unwrap().value, High);
        assert!(levels.drive(c, p.simulation, source.id, X).is_err());
    }
}
