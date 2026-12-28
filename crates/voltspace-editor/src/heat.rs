use super::*;
use std::collections::{BTreeMap, VecDeque};
use voltspace_physics::thermal::Experiment;
use voltspace_render::field::Layer;
const STEP: f64 = 0.02;
pub(super) struct Heat {
    pub active: bool,
    pub model: Experiment,
    pub span: f64,
    history: BTreeMap<Object, VecDeque<(f64, f64)>>,
    pending: f64,
}
impl Heat {
    pub fn new(p: &Project) -> Self {
        Self {
            active: false,
            model: Experiment::new(&p.circuit, 25.),
            history: BTreeMap::new(),
            pending: 0.,
            span: 100.,
        }
    }
    pub fn reset(&mut self) {
        self.history.clear();
        self.pending = 0.;
        self.model.reset();
    }
    pub fn sync(&mut self, p: &Project) {
        let mut next = Experiment::new(&p.circuit, self.model.ambient);
        next.time = self.model.time;
        next.suppress_dc = self.model.suppress_dc;
        for (id, b) in &mut next.parts {
            if let Some(old) = self.model.parts.remove(id) {
                *b = old;
            }
        }
        next.links = std::mem::take(&mut self.model.links);
        next.links
            .retain(|(a, b), _| next.parts.contains_key(a) && next.parts.contains_key(b));
        self.history.retain(|id, _| next.parts.contains_key(id));
        self.model = next;
    }
    pub fn graph(&self, ui: &mut Ui, id: Option<Object>, p: Palette, en: bool) {
        let Some(h) = id.and_then(|i| self.history.get(&i)) else {
            ui.weak(if en {
                "Select a thermal component · F5"
            } else {
                "Выберите компонент с тепловой моделью · F5"
            });
            return;
        };
        let points: Vec<_> = h.iter().copied().collect();
        let start = points[0].0;
        instruments::plot(
            ui,
            &points,
            [start, (start + 1.).max(self.model.time)],
            ("s", "°C"),
            None,
            p,
            false,
        );
    }
}
impl Document {
    pub fn thermal_tick(&mut self, dt: f64) {
        if !self.heat.active || self.mode != Mode::Run {
            return;
        }
        self.heat.pending += dt.clamp(0., 0.2);
        while self.heat.pending + 1e-12 >= STEP {
            let Some(Ok(s)) = &self.result else { return };
            let p = self.session.project();
            let heat = &mut self.heat;
            let step = heat.model.interval(&p.circuit, s, STEP);
            heat.pending -= step;
            if let Err(e) = heat.model.advance(&p.circuit, s, step) {
                self.result = Some(Err(e));
                self.visual.field.data = None;
                return;
            }
            for (&id, b) in &heat.model.parts {
                let h = heat.history.entry(id).or_default();
                if h.back().is_none_or(|(t, _)| heat.model.time - t >= 0.099) {
                    h.push_back((heat.model.time, b.peak()));
                    if h.len() > 900 {
                        h.pop_front();
                    }
                }
            }
            self.visual.field.data = None;
            self.result = Some(heat.model.operating(&p.circuit, p.simulation));
        }
    }
    pub fn physical(&mut self, active: bool) {
        self.heat.active = active;
        self.heat.model.suppress_dc = false;
        self.elapsed = 0.;
        self.samples.clear();
        self.heat.reset();
        self.rack.playback = false;
        self.visual.field.data = None;
        self.solve();
    }
    pub fn thermal_panel(&mut self, ui: &mut Ui, en: bool) {
        let tr = |ru, english| if en { english } else { ru };
        let mut active = self.heat.active;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut active, false, tr("Идеал", "Ideal"));
            ui.selectable_value(&mut active, true, tr("Физика DC", "Physical DC"));
            if ui.button(tr("Сброс", "Reset")).clicked() || active != self.heat.active {
                self.physical(active);
            }
        });
        if !active {
            ui.weak(tr(
                "Включите физику для расчёта нагрева",
                "Enable physics to calculate heating",
            ));
            return;
        }
        if self
            .session
            .project()
            .circuit
            .components
            .iter()
            .any(|c| matches!(c.definition, VoltageSource | CurrentSource))
            && ui
                .checkbox(
                    &mut self.heat.model.suppress_dc,
                    tr("Обнулить источники DC", "Zero DC sources"),
                )
                .changed()
        {
            self.visual.field.data = None;
            self.solve();
        }
        let part = self.component().cloned();
        let model = &mut self.heat.model;
        ui.horizontal(|ui| {
            ui.label("Tamb");
            ui.add(
                DragValue::new(&mut model.ambient)
                    .range(-100.0..=200.)
                    .speed(0.2)
                    .suffix(" °C"),
            );
            ui.label(format!("{:.2} s", model.time));
        });
        for x in &self.session.project().circuit.components {
            if let Some(b) = model.parts.get(&x.id) {
                if let Some((cause, time)) = b.failed {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        format!("{} · {} {cause} · {time:.2} s", x.name, tr("Обрыв", "Open")),
                    );
                } else if !b.warnings.is_empty() {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!(
                            "{} · {} {}",
                            x.name,
                            tr("Перегрузка", "Overload"),
                            b.warnings.join(", ")
                        ),
                    );
                }
            }
        }
        let Some(c) = part else { return };
        let Some(b) = model.parts.get_mut(&c.id) else {
            ui.weak(tr("Нет тепловой модели", "No thermal model"));
            return;
        };
        ui.label(format!(
            "{}    {:.2} °C    ΔT {:+.2} K",
            c.name,
            b.peak(),
            b.peak() - model.ambient
        ));
        let p = &mut b.profile;
        let spec = voltspace_components::spec(&c);
        ui.collapsing(
            tr("Тепловая модель ≈", "Thermal model ≈"),
            |ui| {
                for (name, v, unit) in [
                    ("Cth", &mut p.capacity, " J/K"),
                    ("Rth", &mut p.resistance, " K/W"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        let speed = (*v * 0.01).max(0.00001);
                        ui.add(
                            DragValue::new(v)
                                .range(0.00001..=1e6)
                                .speed(speed)
                                .suffix(unit),
                        );
                    });
                }
                if matches!(c.definition, Resistor | Led | Shockley | Diode) && spec.id != "vs.fuse"
                {
                    ui.horizontal(|ui| {
                        ui.label(if c.definition == Resistor {
                            "α /K"
                        } else {
                            "dVf/dT V/K"
                        });
                        ui.add(
                            DragValue::new(&mut p.slope)
                                .range(-0.02..=0.02)
                                .speed(0.00001),
                        );
                    });
                }
                if c.definition == Resistor && spec.id != "vs.fuse" {
                    let mut block = p.block.is_some();
                    if ui
                        .checkbox(&mut block, tr("Блок 5×3×3", "Block 5×3×3"))
                        .changed()
                    {
                        p.block = block.then_some((spec.dimensions_mm.map(|x| x * 0.001), 1.));
                    }
                    if let Some((_, k)) = &mut p.block {
                        ui.add(
                            DragValue::new(k)
                                .range(0.01..=20.)
                                .speed(0.01)
                                .suffix(" W/(m·K)"),
                        );
                        ui.label(format!(
                            "Tmean {:.2} °C",
                            b.cells.iter().sum::<f64>() / b.cells.len() as f64
                        ));
                        if b.cells.len() == 45 {
                            for (i, slice) in b.cells.as_chunks::<15>().0.iter().enumerate() {
                                ui.label(format!("Z{} · °C", i + 1));
                                for row in slice.as_chunks::<5>().0 {
                                    ui.monospace(
                                        row.iter()
                                            .map(|t| format!("{t:.1}"))
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                    );
                                }
                            }
                        }
                    }
                }
            },
        );
        if spec.id == "vs.fuse" {
            if c.parameter.value_si == 0.2065 {
                ui.label(format!("I²t  {:.4} / 0.215 A²s", b.i2t));
            } else {
                ui.weak(tr("Нет кривой для этого R", "No curve for this R"));
            }
        }
        ui.collapsing(
            tr("Ограничения и отказ", "Limits and failure"),
            |ui| {
                let [u, i, w] = spec.limits;
                ui.label(format!("{u} V   {i} A   {w} W"));
                ui.weak(tr("Пороги пользователя", "User-defined thresholds"));
                ui.push_id(c.id, |ui| {
                    threshold(ui, "T max", &mut p.max_c, false);
                    if c.terminals.len() == 2 && spec.id != "vs.fuse" {
                        threshold(ui, tr("Обрыв T", "Open T"), &mut p.open_c, false);
                        threshold(
                            ui,
                            tr("Перегрузка", "Overload"),
                            &mut p.overload_seconds,
                            true,
                        );
                    }
                });
            },
        );
        ui.collapsing(
            tr("Тепловые связи · Вт/К", "Thermal links · W/K"),
            |ui| {
                for x in &self.session.project().circuit.components {
                    if x.id == c.id || !model.parts.contains_key(&x.id) {
                        continue;
                    }
                    let pair = (x.id.min(c.id), x.id.max(c.id));
                    let mut g = model.links.get(&pair).copied().unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.label(&x.name);
                        if ui
                            .add(DragValue::new(&mut g).range(0.0..=2.).speed(0.0001))
                            .changed()
                        {
                            if g == 0. {
                                model.links.remove(&pair);
                            } else {
                                model.links.insert(pair, g);
                            }
                        }
                    });
                }
            },
        );
        ui.separator();
    }
}
fn threshold(ui: &mut Ui, title: &str, v: &mut Option<f64>, seconds: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label(title);
        let id = ui.make_persistent_id(title);
        let mut draft = ui
            .data_mut(|d| d.get_temp::<String>(id))
            .unwrap_or_default();
        let r = ui.add(
            TextEdit::singleline(&mut draft)
                .desired_width(48.)
                .hint_text(if seconds { "s" } else { "°C" }),
        );
        let number = draft.replace(',', ".").parse::<f64>().ok().filter(|x| {
            if seconds {
                (0.02..=1e5).contains(x)
            } else {
                (-100.0..=2000.).contains(x)
            }
        });
        if ui
            .add_enabled(number.is_some(), Button::new("OK"))
            .clicked()
            || (number.is_some() && r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
        {
            *v = number;
        }
        ui.data_mut(|d| d.insert_temp(id, draft));
        if let Some(value) = *v
            && ui.small_button(format!("{value} ×")).clicked()
        {
            *v = None;
        }
    });
}
impl Editor {
    pub fn thermal_demo(&mut self) {
        let mut p = visual::lab(true);
        p.name = "Thermal DC".into();
        let c = &mut p.circuit.components;
        let s = voltspace_components::builtins()
            .iter()
            .find(|x| x.id == "vs.dc-voltage")
            .unwrap();
        c[0].definition = VoltageSource;
        c[0].name = "V1".into();
        c[0].spec = Some(Box::new(s.clone()));
        c[0].parameter.value_si = 5.;
        c[1].parameter.value_si = 82.;
        let (a, b) = (c[1].id, c[2].id);
        self.next += 1;
        self.open(Ok(p), format!("thermal-{}", self.next));
        self.view(true);
        self.output(Output::Graph);
        let d = self.doc_mut();
        d.select(Some(a));
        d.heat.span = 50.;
        d.visual.field.layer = Layer::Thermal;
        d.heat.model.links.insert((a.min(b), a.max(b)), 0.002);
        d.physical(true);
    }
}
