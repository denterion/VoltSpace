use super::*;
use std::sync::Arc;
use voltspace_render::{
    body_center, cut,
    field::{Field, Layer, Layer::*},
};
pub(super) struct Display {
    pub field: Field,
    pub animate: bool,
    pub labels: bool,
    pub position: f64,
    legend: bool,
    manual: bool,
    limits: [f64; 2],
    pub sample: Option<f64>,
    seconds: f64,
}
impl Default for Display {
    fn default() -> Self {
        Self {
            field: Field::default(),
            animate: true,
            labels: true,
            position: 0.,
            legend: true,
            manual: false,
            limits: [-5., 5.],
            sample: None,
            seconds: 6.,
        }
    }
}
fn tr(en: bool, ru: &'static str, english: &'static str) -> &'static str {
    if en { english } else { ru }
}
fn name(layer: Layer, en: bool) -> &'static str {
    match layer {
        Exterior => tr(en, "Внешний вид", "Exterior"),
        Flow => tr(en, "Ток", "Current flow"),
        Voltage => tr(en, "Потенциалы", "Voltage map"),
        Power => tr(en, "Мощность", "Power"),
        Thermal => tr(en, "Тепловизор", "Thermal vision"),
        State => tr(en, "Состояние", "Component state"),
        Xray => tr(en, "Разрез", "X-ray"),
    }
}
impl Editor {
    pub(super) fn visual_menu(&mut self, ui: &mut Ui, compact: bool) {
        let en = self.settings.english;
        let layer = self.doc().visual.field.layer;
        let caption = if compact {
            name(layer, en)
        } else {
            tr(en, "Визуализация 3D", "3D visualization")
        };
        ui.menu_button(caption, |ui| {
            for mode in [Exterior, Flow, Voltage, Power, State, Thermal, Xray] {
                if ui.selectable_label(layer == mode, name(mode, en)).clicked() {
                    if !self.split {
                        self.view(true);
                    }
                    if mode == Thermal {
                        self.output(Output::Graph);
                    }
                    let d = self.doc_mut();
                    d.visual.field.layer = mode;
                    if mode == Xray && d.component().is_some_and(cut::supported) {
                        d.focus();
                    }
                    ui.close();
                }
            }
            if layer == Exterior {
                return;
            }
            ui.separator();
            ui.set_max_width(320.);
            let d = self.doc_mut();
            if layer == Xray {
                if let Some(c) = d.component().filter(|c| cut::supported(c)) {
                    let notes = cut::notes(voltspace_components::spec(c).package, en).unwrap();
                    for (i, (title, help)) in notes.into_iter().enumerate() {
                        if ui
                            .selectable_label(d.visual.field.highlight == i, title)
                            .on_hover_text(help)
                            .clicked()
                        {
                            d.visual.field.highlight = i;
                        }
                    }
                    if ui.button(tr(en, "Приблизить", "Focus")).clicked() {
                        d.focus();
                        d.zoom = 2.8;
                    }
                } else {
                    ui.weak(tr(
                        en,
                        "Выберите деталь с разрезом",
                        "Select a cutaway component",
                    ));
                }
                ui.add(Slider::new(&mut d.visual.field.opacity, 0.0..=0.8).text(tr(
                    en,
                    "Корпус",
                    "Shell",
                )));
            } else {
                let can_ac = d
                    .session
                    .project()
                    .circuit
                    .components
                    .iter()
                    .any(|c| c.definition == AcVoltage);
                let v = &mut d.visual;
                if layer != Thermal {
                    ui.checkbox(&mut v.animate, tr(en, "Анимация", "Animation"));
                }
                ui.add(Slider::new(&mut v.field.intensity, 0.0..=1.0).text(tr(
                    en,
                    "Интенсивность",
                    "Intensity",
                )));
                if matches!(layer, Flow | Power | Voltage | Thermal) {
                    for (i, label) in [
                        tr(en, "Синий — оранжевый", "Blue – orange"),
                        tr(en, "Синий — жёлтый", "Blue – yellow"),
                        tr(en, "Яркость", "Grayscale"),
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.selectable_value(&mut v.field.palette, i, *label);
                    }
                }
                if layer == Voltage {
                    ui.checkbox(&mut v.manual, tr(en, "Задать диапазон", "Manual range"));
                    if v.manual {
                        ui.horizontal(|ui| {
                            for x in &mut v.limits {
                                ui.add(
                                    DragValue::new(x)
                                        .speed(0.1)
                                        .range(-1e15..=1e15)
                                        .suffix(" V"),
                                );
                            }
                        });
                        if v.limits[0] >= v.limits[1] {
                            ui.colored_label(ui.visuals().error_fg_color, "min ≥ max");
                        }
                    }
                }
                ui.separator();
                if layer == Thermal {
                    ui.add(Slider::new(&mut d.heat.span, 1.0..=500.).text("ΔT · K"));
                }
                if !d.heat.active && layer != Thermal {
                    ui.checkbox(
                        &mut d.rack.playback,
                        tr(en, "Переходный процесс", "Transient playback"),
                    );
                    if d.rack.playback {
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            ui.label(tr(en, "Запись", "Record"));
                            let step = d.rack.span * 0.02;
                            changed |= ui
                                .add(
                                    DragValue::new(&mut d.rack.span)
                                        .range(1e-8..=100.)
                                        .speed(step)
                                        .max_decimals(10)
                                        .suffix(" s"),
                                )
                                .changed();
                            if can_ac {
                                changed |= ui
                                    .add(
                                        DragValue::new(&mut d.rack.ac_hz)
                                            .range(0.001..=1e7)
                                            .suffix(" Hz"),
                                    )
                                    .changed();
                            }
                        });
                        if changed {
                            d.rack.invalidate();
                            v.position = 0.;
                        }
                        ui.add(Slider::new(&mut v.seconds, 1.0..=60.).text(tr(
                            en,
                            "с на запись",
                            "s per record",
                        )));
                        if ui
                            .add(Slider::new(&mut v.position, 0.0..=1.).text("t/T"))
                            .changed()
                        {
                            v.animate = false;
                        }
                    }
                }
                ui.separator();
            }
            ui.checkbox(&mut d.visual.labels, tr(en, "Подписи", "Labels"));
            ui.checkbox(&mut d.visual.legend, tr(en, "Легенда", "Legend"));
        });
    }
    pub fn field_lab(&mut self, ac: bool) {
        self.next += 1;
        self.open(Ok(lab(ac)), format!("field-{}", self.next));
        self.view(true);
        let d = self.doc_mut();
        d.set_tool(Tool::Select);
        d.visual.field.layer = if ac { Flow } else { State };
        d.rack.playback = ac;
        d.rack.span = 0.04;
        d.visual.seconds = 8.;
        d.zoom = 0.85;
    }
    pub fn visual_demo(&mut self, layer: Layer) {
        self.demo();
        let d = self.doc_mut();
        d.set_tool(Tool::Select);
        let key = d
            .session
            .project()
            .circuit
            .components
            .iter()
            .find(|c| c.definition == Resistor)
            .map(|c| c.id);
        d.select(key);
        d.visual.field.layer = layer;
        if layer == Xray {
            d.focus();
            d.zoom = 2.8;
        }
    }
}
impl Document {
    pub(super) fn update_visual(&mut self, dt: f32) {
        let v = &mut self.visual;
        let f = &mut v.field;
        let dynamic = self.rack.playback
            && !self.heat.active
            && !matches!(f.layer, Exterior | Xray | Thermal);
        f.temperatures.clear();
        if self.heat.active && f.layer == Thermal && self.mode != Mode::Stop {
            for (&id, b) in &self.heat.model.parts {
                f.temperatures.insert(id, b.peak());
            }
        }
        if matches!(f.layer, Exterior | Xray) {
            f.data = None;
            return;
        }
        let running = self.mode == Mode::Run && v.animate;
        let (stamp, state) = if dynamic {
            let Some(Ok(cap)) = &self.rack.record else {
                f.data = None;
                return;
            };
            if running {
                v.position = (v.position + dt as f64 / v.seconds) % 1.;
            }
            let t = self.rack.span * v.position;
            let index = cap
                .frames
                .partition_point(|s| s.time <= t)
                .saturating_sub(1);
            let s = &cap.frames[index];
            (Some(s.time), Some(&s.state))
        } else {
            (None, self.result.as_ref().and_then(|r| r.as_ref().ok()))
        };
        let Some(s) = state else {
            f.data = None;
            return;
        };
        if f.data.is_none() || stamp != v.sample {
            f.data = Some(Arc::new(voltspace_physics::snapshot(
                &self.session.project().circuit,
                s,
            )));
            v.sample = stamp;
        }
        let data = f.data.as_ref().unwrap();
        f.range = match f.layer {
            Thermal => [
                self.heat.model.ambient,
                self.heat.model.ambient + self.heat.span,
            ],
            Voltage if v.manual && v.limits[0] < v.limits[1] => v.limits,
            Voltage => {
                let a = data.volts.values().copied().fold(0., f64::min);
                let b = data.volts.values().copied().fold(0., f64::max);
                if b > a { [a, b] } else { [-1., 1.] }
            }
            Power => {
                let peak = data
                    .parts
                    .values()
                    .map(|r| r.watts.abs())
                    .fold(1e-15, f64::max);
                [-peak, peak]
            }
            _ => [0., 1.],
        };
        f.rotors.retain(|id, _| data.parts.contains_key(id));
        if f.layer == State {
            for (&id, r) in &data.parts {
                if let Some(w) = r.omega {
                    let angle = f.rotors.entry(id).or_default();
                    if running {
                        *angle = (*angle + (w as f32 * 0.03).clamp(-12., 12.) * dt)
                            .rem_euclid(std::f32::consts::TAU);
                    }
                }
            }
        }
    }
    pub(super) fn visual_labels(
        &self,
        p: &Painter,
        project: impl Fn(V3) -> Option<Pos2>,
        en: bool,
    ) {
        let v = &self.visual;
        let f = &v.field;
        if f.layer == Exterior {
            return;
        }
        let area = p.clip_rect();
        let scene = self
            .spatial
            .preview
            .as_ref()
            .unwrap_or(self.session.project());
        let mut occupied = Vec::<Rect>::new();
        let mut tag = |pt: Pos2, s: String, color: Color32| {
            let text = p.layout_no_wrap(s, FontId::monospace(12.), color);
            let original = Rect::from_center_size(pt, text.size()).expand2(vec2(5., 2.));
            let Some(rect) = [0., -22., 22., -44., 44.]
                .into_iter()
                .map(|dy| original.translate(vec2(0., dy)))
                .find(|r| {
                    area.contains_rect(*r) && occupied.iter().all(|other| !other.intersects(*r))
                })
            else {
                return;
            };
            occupied.push(rect);
            let pos = rect.center() - text.size() * 0.5;
            if rect.center() != pt {
                p.line_segment([pt, rect.center()], Stroke::new(1., Color32::GRAY));
            }
            p.rect_filled(rect, 2, Color32::from_black_alpha(215));
            p.galley(pos, text, color);
        };
        let footer = |s: String| {
            let text = p.layout(
                s,
                FontId::proportional(12.),
                Color32::WHITE,
                (area.width() - 30.).max(40.),
            );
            let pos = area.left_bottom() + vec2(12., -text.size().y - 10.);
            p.rect_filled(
                Rect::from_min_size(pos, text.size()).expand(5.),
                2,
                Color32::from_black_alpha(215),
            );
            p.galley(pos, text, Color32::WHITE);
        };
        if f.layer == Xray {
            let Some(c) = scene
                .circuit
                .components
                .iter()
                .find(|c| Some(c.id) == self.selected && cut::supported(c))
            else {
                if v.legend {
                    footer(tr(en,"Разрез · Выберите резистор, конденсатор, катушку, трансформатор, диод, BJT или двигатель","X-ray · Select R, C, L, transformer, diode, BJT or motor").into());
                }
                return;
            };
            let notes = cut::notes(voltspace_components::spec(c).package, en).unwrap();
            if v.labels {
                for (i, anchor) in cut::anchors(scene, c).into_iter().enumerate() {
                    if let Some(at) = project(anchor) {
                        let end = at + vec2((i as f32 - 1.) * 47., if i == 1 { 84. } else { -85. });
                        let color = if i == f.highlight {
                            Color32::from_rgb(63, 246, 199)
                        } else {
                            Color32::WHITE
                        };
                        p.line_segment([at, end], Stroke::new(1., color));
                        p.circle_filled(at, 3., color);
                        tag(end, notes[i].0.into(), color);
                    }
                }
            }
            if v.legend {
                footer(format!(
                    "{}   ·   {}   ·   {}",
                    tr(en, "Учебный разрез", "Illustrative section"),
                    notes[f.highlight].0,
                    notes[f.highlight].1
                ));
            }
            return;
        }
        if f.layer == Thermal && !self.heat.active {
            footer(
                tr(
                    en,
                    "Идеальный режим · включите «Физика DC» в свойствах",
                    "Ideal mode · enable Physical DC in Properties",
                )
                .into(),
            );
            return;
        }
        let Some(data) = &f.data else {
            if v.legend {
                let message = if self.rack.playback {
                    match &self.rack.record {
                        Some(Err(e)) => e.to_string(),
                        _ if self.mode == Mode::Run => tr(en, "Расчёт…", "Solving…").into(),
                        _ => "F5".to_string(),
                    }
                } else {
                    self.diagnostic(text(en))
                        .unwrap_or_else(|| "F5".to_string())
                };
                footer(message);
            }
            return;
        };
        let pos = |n| project(V3::from_array(scene.layout.positions[&n]));
        let mut warnings = vec![];
        for c in &scene.circuit.components {
            let Some(r) = data.parts.get(&c.id) else {
                continue;
            };
            let [u_max, i_max, p_max] = voltspace_components::spec(c).limits;
            let overload = r.overload
                || r.voltage.abs() > u_max
                || r.currents.iter().any(|i| i.abs() > i_max)
                || r.watts > p_max;
            if overload {
                warnings.push(c.name.as_str());
            }
            if !v.labels
                || scene.circuit.components.len() > 30 && self.selected != Some(c.id) && !overload
            {
                continue;
            }
            let Some(at) = project(body_center(scene, c)) else {
                continue;
            };
            let approximate =
                matches!(c.definition, HotLamp | DcMotor | CoilRelay) && f.layer != State;
            let q = match f.layer {
                Thermal => {
                    let Some(b) = self.heat.model.parts.get(&c.id) else {
                        continue;
                    };
                    let status = if b.failed.is_some() {
                        tr(en, "ОБРЫВ", "OPEN").to_owned()
                    } else {
                        b.warnings.join(" ")
                    };
                    format!("{:.1} °C {status}", b.peak())
                }
                Flow => quantity(r.currents[0], "A"),
                Power => quantity(r.watts, "W"),
                Voltage => format!("ΔU {}", quantity(r.voltage, "V")),
                State => {
                    if let Some(q) = r.charge {
                        format!("Q {}", quantity(q, "C"))
                    } else if let Some(w) = r.omega {
                        format!("≈ {:.0} rpm", w * 60. / std::f64::consts::TAU)
                    } else if let Some(on) = r.on {
                        match c.definition {
                            CoilRelay => {
                                if on {
                                    "≈ COM–NO"
                                } else {
                                    "≈ COM–NC"
                                }
                            }
                            Spdt => {
                                if on {
                                    "A–2"
                                } else {
                                    "A–1"
                                }
                            }
                            Switch | IdealSwitch => {
                                if on {
                                    "ON"
                                } else {
                                    "OFF"
                                }
                            }
                            _ => {
                                if on {
                                    "HIGH"
                                } else {
                                    "LOW"
                                }
                            }
                        }
                        .into()
                    } else if matches!(c.definition, HotLamp | Led) {
                        format!("≈ {:.0}%", 100. * r.brightness)
                    } else {
                        String::new()
                    }
                }
                _ => String::new(),
            };
            let alert = overload && f.layer == Power
                || f.layer == Thermal
                    && self
                        .heat
                        .model
                        .parts
                        .get(&c.id)
                        .is_some_and(|b| b.failed.is_some() || !b.warnings.is_empty());
            tag(
                at + vec2(0., -33.),
                format!(
                    "{}{}  {}{q}",
                    if alert { "! " } else { "" },
                    c.name,
                    if approximate { "≈ " } else { "" }
                ),
                if alert {
                    Color32::from_rgb(255, 154, 83)
                } else {
                    Color32::WHITE
                },
            );
        }
        if v.labels
            && f.layer == Voltage
            && let Ok(nets) = scene.circuit.nets(scene.simulation)
        {
            for net in nets {
                let key = self.selected.filter(|s| net.nodes.contains(s)).or_else(|| {
                    scene
                        .circuit
                        .nodes
                        .iter()
                        .find(|n| net.nodes.contains(&n.id))
                        .map(|n| n.id)
                });
                if let Some(id) = key
                    && let Some(&val) = data.volts.get(&id)
                    && let Some(pt) = pos(id)
                {
                    tag(pt + vec2(0., -16.), quantity(val, "V"), Color32::WHITE);
                }
            }
        }
        if v.labels && f.layer == Flow {
            for w in &scene.circuit.wires {
                let [Some(a), Some(b)] = w.nodes.map(pos) else {
                    continue;
                };
                let mut prev = a;
                let mut center = a + (b - a) * 0.5;
                let mut longest = 0.;
                for end in scene
                    .layout
                    .routes
                    .get(&w.id)
                    .into_iter()
                    .flatten()
                    .filter_map(|pt| project(V3::from_array(*pt)))
                    .chain([b])
                {
                    if prev.distance(end) > longest {
                        longest = prev.distance(end);
                        center = prev + (end - prev) * 0.5;
                    }
                    prev = end;
                }
                if longest < 64. && self.selected != Some(w.id) && data.wires.contains_key(&w.id) {
                    continue;
                }
                let current = data
                    .wires
                    .get(&w.id)
                    .map(|i| quantity(i.abs(), "A"))
                    .unwrap_or_else(|| tr(en, "Не определён", "Indeterminate").into());
                tag(
                    center + vec2(0., 17.),
                    current,
                    Color32::from_rgb(157, 254, 232),
                );
            }
        }
        if !v.legend {
            return;
        }
        let stamp = v
            .sample
            .map(|t| format!("t = {}", quantity(t, "s")))
            .unwrap_or_else(|| "DC".into());
        let msg = match f.layer {
            Thermal => format!(
                "{} · {:.2} s",
                tr(en, "≈ T max · тепловая модель", "≈ Peak T · thermal model"),
                self.heat.model.time
            ),
            Flow => tr(
                en,
                "Ток · расчёт   |   Скорость маркеров условна",
                "Calculated current   |   Illustrative marker speed",
            )
            .into(),
            Voltage => tr(
                en,
                "Потенциал относительно GND · расчёт",
                "Calculated potential relative to GND",
            )
            .into(),
            Power => format!(
                "{} {}   {} {}   ΣP {}{}",
                tr(en, "Приём", "Absorbed"),
                quantity(data.absorbed, "W"),
                tr(en, "Отдача", "Delivered"),
                quantity(data.delivered, "W"),
                quantity(data.balance, "W"),
                if warnings.is_empty() {
                    String::new()
                } else {
                    format!(
                        "   ! {} {}",
                        tr(en, "Перегрузка", "Overload"),
                        warnings.join(", ")
                    )
                }
            ),
            State => tr(
                en,
                "Q и логика · расчёт   |   ≈ модель   |   Яркость и движение условны",
                "Q and logic · calculated   |   ≈ model   |   Illustrative light and motion",
            )
            .into(),
            _ => String::new(),
        };
        footer(format!("{stamp}   ·   {msg}"));
        if matches!(f.layer, Voltage | Power | Thermal) {
            let unit = if f.layer == Thermal {
                "°C"
            } else if f.layer == Voltage {
                "V"
            } else {
                "W"
            };
            let [lo, hi] = f.range;
            let center = area.left_top() + vec2(120., 53.);
            p.rect_filled(
                Rect::from_center_size(center + vec2(0., 11.), vec2(218., 40.)),
                2,
                Color32::from_black_alpha(195),
            );
            for i in 0..=64 {
                let [r, g, b] = f.color(lo + (hi - lo) * i as f64 / 64.);
                p.rect_filled(
                    Rect::from_min_size(center + vec2(i as f32 * 2.5 - 81., 0.), vec2(3., 7.)),
                    0,
                    Color32::from_rgb(r, g, b),
                );
            }
            for (dx, value) in [(-69., lo), (0., lo * 0.5 + hi * 0.5), (69., hi)] {
                let x = dx * 81. / 69.;
                p.line_segment(
                    [center + vec2(x, 7.), center + vec2(x, 10.)],
                    Stroke::new(1., Color32::WHITE),
                );
                p.text(
                    center + vec2(dx, 18.),
                    Align2::CENTER_CENTER,
                    quantity(value, unit),
                    FontId::monospace(11.),
                    Color32::WHITE,
                );
            }
        }
    }
}

pub(super) fn lab(ac: bool) -> Project {
    let mut p = Project::blank(if ac { "AC 50 Hz" } else { "Relay DC" }.into());
    p.layout.surface = voltspace_project::Surface::Pcb;
    let g = p.simulation.ground;
    p.layout.positions.insert(g, [0., 2.1, 0.]);
    let add = |p: &mut Project, id: &str, x, y| {
        let spec = voltspace_components::builtins()
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        scene::place_spec(p, spec, [x, y, 0.]);
        p.circuit
            .components
            .last()
            .unwrap()
            .all_nodes()
            .collect::<Vec<_>>()
    };
    let v = add(
        &mut p,
        if ac { "vs.ac-voltage" } else { "vs.dc-voltage" },
        0.,
        -1.9,
    );
    let wire = |p: &mut Project, a, b, pts: Vec<[f32; 3]>| {
        scene::connect(p, [a, b], pts);
    };
    if ac {
        let a = add(&mut p, "vs.resistor", 0., -0.6);
        let b = add(&mut p, "vs.resistor", 0., 0.9);
        p.circuit.components.last_mut().unwrap().parameter.value_si = 2000.;
        wire(&mut p, v[0], a[0], vec![[-2., -1.9, 0.], [-2., -0.6, 0.]]);
        wire(&mut p, a[0], b[0], vec![[-2.8, -0.6, 0.], [-2.8, 0.9, 0.]]);
        wire(&mut p, b[1], a[1], vec![[2.8, 0.9, 0.], [2.8, -0.6, 0.]]);
        wire(&mut p, a[1], v[1], vec![[2., -0.6, 0.], [2., -1.9, 0.]]);
        wire(&mut p, b[1], g, vec![[1., 2.1, 0.]]);
    } else {
        let sw = add(&mut p, "vs.switch", -2., -0.65);
        let k = add(&mut p, "vs.relay", 1., -0.2);
        let motor = add(&mut p, "vs.motor", -1.85, 1.3);
        let bulb = add(&mut p, "vs.lamp", 1.85, 1.3);
        for (a, b) in [
            (v[1], g),
            (v[0], sw[0]),
            (sw[1], k[0]),
            (k[1], g),
            (v[0], k[2]),
            (k[3], motor[0]),
            (k[4], bulb[0]),
            (motor[1], g),
            (bulb[1], g),
        ] {
            wire(&mut p, a, b, vec![]);
        }
    }
    p
}
