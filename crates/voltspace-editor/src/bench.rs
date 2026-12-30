//! Instruments share one physical acquisition per document, independent of render time.
use super::*;
use std::collections::BTreeMap;
use voltspace_circuit::Component;
use voltspace_instruments::{
    self as vi, Kind,
    Kind::*,
    Meter, Range, Wave,
    signal::{self, N, Trace},
};
use voltspace_solver::{
    analysis::Control,
    transient::{Transient, simulate},
};
mod display;
pub(super) struct Capture {
    pub traces: BTreeMap<Object, Trace>,
    pub spectra: BTreeMap<Object, Vec<(f64, f64)>>,
    pub frames: Vec<voltspace_solver::transient::Sample>,
}
struct Job {
    ctl: Control,
    thread: std::thread::JoinHandle<VsResult<Capture>>,
}
impl Drop for Rack {
    fn drop(&mut self) {
        self.invalidate()
    }
}
pub(super) struct Rack {
    windows: BTreeMap<Object, display::Panel>,
    job: Option<Job>,
    pub record: Option<VsResult<Capture>>,
    pub playback: bool,
    pub span: f64,
    pub ac_hz: f64,
}
impl Default for Rack {
    fn default() -> Self {
        Self {
            windows: BTreeMap::new(),
            job: None,
            record: None,
            playback: false,
            span: 0.01,
            ac_hz: 50.,
        }
    }
}
fn acquire(p: &Project, span: f64, hz: f64, ctl: &Control) -> VsResult<Capture> {
    for part in &p.circuit.components {
        let frequency = match part.meter() {
            Some(m) if m.kind == Generator => m.frequency,
            _ if part.definition == AcVoltage => hz,
            _ => continue,
        };
        if frequency * span > N as f64 / 8. {
            return Err(Error::Invalid(
                "undersampling: shorten record to at least 8 samples per period",
            ));
        }
    }
    let settings = Transient {
        frequency_hz: hz,
        stop: span,
        max_step: span / N as f64,
        ..Default::default()
    };
    let frames = simulate(&p.circuit, p.simulation, &settings, ctl)?;
    let mut out = BTreeMap::new();
    let mut spectra = BTreeMap::new();
    for part in p.circuit.components.iter().filter(|c| c.meter().is_some()) {
        ctl.check()?;
        let trace = Trace::sample(part, frames.iter().map(|s| (s.time, &s.state)))?;
        if part.meter().is_some_and(|m| m.kind == Spectrum)
            && let Some(y) = trace.get(0)
        {
            let bins = signal::spectrum(y, trace.dt);
            if bins.is_empty() || bins.iter().any(|(_, v)| !v.is_finite()) {
                return Err(Error::Numerical);
            }
            spectra.insert(part.id, bins);
        }
        out.insert(part.id, trace);
    }
    Ok(Capture {
        traces: out,
        spectra,
        frames,
    })
}
impl Rack {
    pub fn sample_label(&self, part: &Component, en: bool) -> Option<String> {
        let trace = self.record.as_ref()?.as_ref().ok()?.traces.get(&part.id)?;
        display::sample_label(part.meter()?, trace, en)
    }
    pub fn open(&mut self, id: Object) {
        self.windows.entry(id).or_default();
    }
    pub fn invalidate(&mut self) {
        if let Some(job) = self.job.take() {
            job.ctl.cancel()
        }
        self.record = None;
    }
    fn poll(&mut self, p: &Project, mode: Mode, ctx: &Context, playback: bool) {
        self.windows.retain(|id, _| {
            p.circuit
                .components
                .iter()
                .any(|c| c.id == *id && c.meter().is_some())
        });
        if self.windows.is_empty() && !playback || mode == Mode::Stop {
            self.invalidate();
            return;
        }
        if mode == Mode::Pause {
            if let Some(job) = self.job.take() {
                job.ctl.cancel()
            }
            return;
        }
        if self.job.as_ref().is_some_and(|j| j.thread.is_finished()) {
            let job = self.job.take().unwrap();
            self.record = Some(job.thread.join().unwrap_or(Err(Error::Numerical)));
        }
        if self.job.is_none() && self.record.is_none() {
            let project = p.clone();
            let ctl = Control::default();
            let control = ctl.clone();
            let (span, hz) = (self.span, self.ac_hz);
            match std::thread::Builder::new()
                .name("instrument capture".into())
                .spawn(move || acquire(&project, span, hz, &control))
            {
                Ok(thread) => self.job = Some(Job { ctl, thread }),
                Err(e) => self.record = Some(Err(e.into())),
            }
        }
        if self.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(40))
        }
    }
}
fn tr(en: bool, ru: &'static str, english: &'static str) -> &'static str {
    if en { english } else { ru }
}
impl Editor {
    pub(super) fn bench_menu(&mut self, ui: &mut Ui, lab: bool) {
        let en = self.settings.english;
        let t = self.t();
        ui.menu_button(
            tr(en, "Измерительные приборы", "Instruments"),
            |ui| {
                for k in Kind::ALL {
                    let spec = vi::spec(k);
                    if ui.button(spec.name(en)).clicked() {
                        if lab {
                            self.meter_demo(k)
                        } else {
                            self.doc_mut().add_meter(k, t)
                        }
                        ui.close();
                    }
                }
                if !lab {
                    ui.separator();
                    let d = self.doc_mut();
                    for c in &d.session.project().circuit.components {
                        if let Some(s) = c.spec.as_ref().filter(|s| s.instrument.is_some())
                            && ui.button(format!("{}   {}", c.name, s.name(en))).clicked()
                        {
                            d.rack.open(c.id);
                            ui.close();
                        }
                    }
                }
            },
        );
    }
    /// Replay the same editing commands used for the beginner lesson captures.
    pub fn wiring_lesson(&mut self, step: u8) {
        self.create(false);
        self.view(false);
        let t = self.t();
        let d = self.doc_mut();
        d.simulate(Mode::Stop, t);
        let g = d.session.project().simulation.ground;
        if step >= 1 {
            d.place_sheet(Some(1), [-7., -6.], t);
        }
        if step >= 2 {
            d.place_sheet(Some(0), [6., -6.], t);
            let parts = &d.session.project().circuit.components;
            let [plus, minus] = parts[0].nodes();
            let [a, b] = parts[1].nodes();
            for (i, [x, y]) in [[plus, a], [minus, g], [b, g]].into_iter().enumerate() {
                if step as usize >= i + 3 {
                    d.set_tool(Tool::Wire);
                    d.hit(x, t);
                    d.hit(y, t);
                }
            }
            if step >= 6 {
                d.add_meter(Voltmeter, t);
                let meter = d.selected.unwrap();
                if step >= 7 {
                    let p = d.session.project();
                    let [hi, lo] = p.circuit.components.last().unwrap().nodes();
                    let draft = rewire(p, &[(hi, Some(a)), (lo, Some(b))]);
                    d.edit(Command::Replace(draft), t);
                    d.rack.open(meter);
                    d.simulate(Mode::Run, t);
                }
            }
        }
        d.canvas.request_fit = true;
    }
    pub fn rms_demo(&mut self) {
        self.meter_demo(TrueRms);
    }
    pub fn scope_demo(&mut self) {
        self.meter_demo(Scope4);
        self.view(true);
    }
    pub fn meter_demo(&mut self, k: Kind) {
        let (p, id) = reference(k);
        self.next += 1;
        self.open(Ok(p), format!("bench-{}", self.next));
        if self.doc().component().is_some_and(|c| c.id == id) {
            self.view(false);
            let d = self.doc_mut();
            d.canvas.request_fit = true;
            d.rack.open(id);
        }
    }
}
impl Document {
    fn add_meter(&mut self, k: Kind, t: Words) {
        let mut p = self.session.project().clone();
        let index = (0..)
            .find(|i| {
                p.layout.positions.values().all(|v| {
                    (v[0] - ((*i % 6) as f32 - 2.) * 3.).abs() > 1.4
                        || (v[1] - (*i / 6) as f32 * 3.).abs() > 1.4
                })
            })
            .unwrap();
        let id = scene::place_spec(
            &mut p,
            &vi::spec(k),
            [((index % 6) as f32 - 2.) * 3., (index / 6) as f32 * 3., 0.],
        );
        if self.edit(Command::Replace(p), t) {
            self.select(Some(id));
            self.rack.open(id);
            self.canvas.request_fit = true;
        }
    }
    pub fn bench(&mut self, ctx: &Context, en: bool, t: Words) {
        let p = self.session.project();
        let playback = self.rack.playback
            && !matches!(
                self.visual.field.layer,
                voltspace_render::field::Layer::Exterior | voltspace_render::field::Layer::Xray
            );
        self.rack
            .poll(p, self.mode, ctx, playback || self.em.recording());
        let rack = &mut self.rack;
        let mut next = None;
        let mut close = vec![];
        let mut refresh = false;
        for (index, (&id, panel)) in rack.windows.iter_mut().enumerate() {
            let Some(c) = p.circuit.components.iter().find(|c| c.id == id) else {
                continue;
            };
            let spec = voltspace_components::spec(c);
            let Some(mut m) = c.meter() else { continue };
            let mut level = c.parameter.value_si;
            let mut open = true;
            let title = format!("{}   ·   {}", c.name, spec.name(en));
            Window::new(title)
                .id(Id::new(("bench", id)))
                .open(&mut open)
                .default_pos(pos2(24., 84.) + Vec2::splat((index % 6) as f32 * 32.))
                .default_height(if display::plot_kind(m.kind) {
                    560.
                } else {
                    300.
                })
                .default_width(if display::plot_kind(m.kind) {
                    540.
                } else {
                    360.
                })
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(en, "Запись", "Record"));
                        let speed = rack.span * 0.02;
                        refresh |= ui
                            .add(
                                DragValue::new(&mut rack.span)
                                    .range(1e-8..=100.)
                                    .speed(speed)
                                    .max_decimals(10)
                                    .suffix(" s"),
                            )
                            .changed();
                        if p.circuit
                            .components
                            .iter()
                            .any(|c| c.definition == AcVoltage)
                        {
                            ui.label("AC");
                            refresh |= ui
                                .add(
                                    DragValue::new(&mut rack.ac_hz)
                                        .range(1e-3..=1e7)
                                        .speed(1.)
                                        .suffix(" Hz"),
                                )
                                .changed();
                        }
                        if ui
                            .button("↻")
                            .on_hover_text(tr(en, "Новая запись", "New capture"))
                            .clicked()
                        {
                            refresh = true
                        }
                    });
                    ui.separator();
                    let trace = match &rack.record {
                        Some(Ok(map)) => map
                            .traces
                            .get(&id)
                            .map(|t| (t, map.spectra.get(&id).map(Vec::as_slice))),
                        Some(Err(e)) => {
                            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                            None
                        }
                        None => {
                            ui.weak(match self.mode {
                                Mode::Stop => t.stopped,
                                Mode::Pause => t.pause,
                                Mode::Run => tr(en, "Расчёт…", "Acquiring…"),
                            });
                            None
                        }
                    };
                    if let Some((trace, bins)) = trace {
                        panel.show(ui, m, trace, bins, c, en);
                    }
                    ui.separator();
                    if let Some((pin, target)) = probes(ui, p, c, en) {
                        next = Some(rewire(p, &[(pin, target)]));
                    }
                    if (matches!(m.kind, Voltmeter | Dmm)
                        || m.kind.signal_meter()
                        || m.kind == Counter)
                        && matches!(m.range, Range::Vdc | Range::Vac)
                        && c.all_nodes().count() == 2
                        && c.all_nodes().all(|pin| {
                            p.circuit
                                .wires
                                .iter()
                                .filter(|w| w.nodes.contains(&pin))
                                .count()
                                <= 1
                        })
                    {
                        ui.menu_button(
                            tr(en, "Измерить на…", "Measure across…"),
                            |ui| {
                                for part in p.circuit.components.iter().filter(|part| {
                                    part.meter().is_none() && part.all_nodes().count() == 2
                                }) {
                                    if ui.button(&part.name).clicked() {
                                        let [a, b] = c.nodes();
                                        let [x, y] = part.nodes();
                                        next = Some(rewire(p, &[(a, Some(x)), (b, Some(y))]));
                                        ui.close();
                                    }
                                }
                            },
                        );
                    }
                    controls(ui, &mut m, &mut level, en);
                    if Some(m) != c.meter() || level != c.parameter.value_si {
                        let mut draft = p.clone();
                        let part = draft
                            .circuit
                            .components
                            .iter_mut()
                            .find(|d| d.id == id)
                            .unwrap();
                        part.spec.as_mut().unwrap().instrument = Some(m);
                        part.parameter.value_si = match m.kind {
                            Supply | Generator => level,
                            Ammeter | Wattmeter => m.shunt,
                            Ohmmeter => m.test_a,
                            _ => m.input,
                        };
                        next = Some(draft);
                    }
                });
            if !open {
                close.push(id)
            }
        }
        for id in close {
            rack.windows.remove(&id);
        }
        if refresh {
            rack.invalidate()
        }
        if let Some(p) = next {
            self.edit(Command::Replace(p), t);
        }
    }
}
// Replace the selected leads together so Undo restores both the wiring and its routes.
fn rewire(p: &Project, changes: &[(Object, Option<Object>)]) -> Project {
    let mut draft = p.clone();
    let old: Vec<_> = p
        .circuit
        .wires
        .iter()
        .filter(|w| changes.iter().any(|(pin, _)| w.nodes.contains(pin)))
        .map(|w| w.id)
        .collect();
    scene::remove(&mut draft, &old);
    for &(pin, target) in changes {
        if let Some(node) = target {
            let ends = [pin, node];
            let bends = crate::sheet::WirePreview::default()
                .path(&draft, ends)
                .map(<[_]>::to_vec);
            let id = scene::connect(&mut draft, ends, vec![]);
            if let Some(route) = bends.filter(|b| !b.is_empty())
                && let Some(s) = &mut draft.layout.sheet
            {
                s.routes.insert(id, route);
            }
        }
    }
    draft
}
fn probes(ui: &mut Ui, p: &Project, c: &Component, en: bool) -> Option<(Object, Option<Object>)> {
    let mut change = None;
    let pins = &voltspace_components::spec(c).pins;
    ui.horizontal_wrapped(|ui| {
        for (pin, name) in c.all_nodes().zip(pins) {
            let ends: Vec<_> = p
                .circuit
                .wires
                .iter()
                .filter(|w| w.nodes.contains(&pin))
                .flat_map(|w| w.nodes)
                .filter(|n| *n != pin)
                .collect();
            let label = ends
                .iter()
                .filter_map(|id| p.circuit.nodes.iter().find(|n| n.id == *id))
                .map(|n| n.name.as_str())
                .collect::<Vec<_>>()
                .join(",");
            ui.label(name);
            ComboBox::from_id_salt(pin)
                .width(78.)
                .selected_text(if label.is_empty() { "—" } else { &label })
                .show_ui(ui, |ui| {
                    if !ends.is_empty()
                        && ui
                            .button(tr(en, "Снять провода", "Disconnect leads"))
                            .clicked()
                    {
                        change = Some((pin, None))
                    }
                    if ends.len() <= 1 {
                        for n in &p.circuit.nodes {
                            if ends.contains(&n.id) || c.all_nodes().any(|v| v == n.id) {
                                continue;
                            }
                            let owner = p
                                .circuit
                                .components
                                .iter()
                                .find_map(|part| {
                                    part.all_nodes().position(|v| v == n.id).map(|i| {
                                        format!(
                                            "{} · {}",
                                            part.name,
                                            voltspace_components::spec(part).pins[i]
                                        )
                                    })
                                })
                                .unwrap_or_default();
                            if ui.button(format!("{}  {owner}", n.name)).clicked() {
                                change = Some((pin, Some(n.id)))
                            }
                        }
                    }
                });
        }
    });
    change
}
fn number(ui: &mut Ui, v: &mut f64, unit: &str, min: f64, max: f64) {
    let speed = (v.abs() * 0.02).max(min.max(0.)).max(0.000001);
    ui.add(
        DragValue::new(v)
            .speed(speed)
            .range(min..=max)
            .max_decimals(10)
            .suffix(unit),
    );
}
fn controls(ui: &mut Ui, m: &mut Meter, level: &mut f64, en: bool) {
    ui.horizontal_wrapped(|ui| {
        if m.kind.ranges().len() > 1 {
            for r in m.kind.ranges() {
                ui.selectable_value(
                    &mut m.range,
                    *r,
                    match r {
                        Range::Vdc => "V DC",
                        Range::Vac => "V AC",
                        Range::Adc => "A DC",
                        Range::Aac => "A AC",
                        Range::Ohms => "Ω",
                        Range::Diode => tr(en, "Диод", "Diode"),
                        Range::Continuity => tr(en, "Прозвонка", "Continuity"),
                    },
                );
            }
        }
        ui.checkbox(&mut m.ideal, tr(en, "Идеальный", "Ideal"));
    });
    if m.kind.source() {
        ui.horizontal_wrapped(|ui| {
            ui.label(if m.kind == Supply { "DC" } else { "Vpk" });
            number(ui, level, " V", -1e6, 1e6);
            if m.kind == Generator {
                for (wave, label) in [
                    (Wave::Sine, "sin"),
                    (Wave::Square, tr(en, "Меандр", "Square")),
                    (Wave::Triangle, tr(en, "Треуг.", "Triangle")),
                    (Wave::RampUp, tr(en, "Пила ↑", "Ramp ↑")),
                    (Wave::RampDown, tr(en, "Пила ↓", "Ramp ↓")),
                ] {
                    ui.selectable_value(&mut m.wave, wave, label);
                }
                number(ui, &mut m.frequency, " Hz", 1e-6, 1e9);
                ui.label("DC");
                number(ui, &mut m.offset, " V", -1e6, 1e6);
                number(ui, &mut m.phase, "°", -360., 360.);
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        let current = matches!(m.range, Range::Adc | Range::Aac);
        if !m.ideal {
            if m.kind.source() {
                ui.label("Rout");
                number(ui, &mut m.output, " Ω", 1e-6, 1e6);
            } else {
                if current || m.kind == Wattmeter {
                    ui.label("Rsh");
                    number(ui, &mut m.shunt, " Ω", 1e-6, 1e6);
                }
                if !current {
                    ui.label("Rin");
                    number(ui, &mut m.input, " Ω", 1., 1e12);
                }
            }
        }
        if m.inject() {
            ui.label("I test");
            number(ui, &mut m.test_a, " A", 1e-9, 1.);
        }
        if m.range == Range::Continuity {
            ui.label("≤");
            number(ui, &mut m.threshold, " Ω", 0., 1e9);
        }
        if matches!(m.kind, Logic | Duty) {
            ui.label(if m.kind == Duty { "HIGH >" } else { "HIGH ≥" });
            number(ui, &mut m.threshold, " V", -1e6, 1e6);
        }
    });
}

/// One-kilohm load with a known supply or waveform and explicit test leads.
fn reference(k: Kind) -> (Project, Object) {
    let mut p = Project::blank(format!("{} reference", vi::spec(k).prefix));
    let g = p.simulation.ground;
    let load = scene::place(&mut p, Resistor, [0., -1., 0.], 1000.);
    let pins = |p: &Project, id| {
        p.circuit
            .components
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .nodes()
    };
    let [hi, lo] = pins(&p, load);
    scene::connect(&mut p, [lo, g], vec![]);
    let signal = k.signal_meter() || matches!(k, Scope2 | Scope4 | Spectrum | Logic | Counter);
    let input = if signal {
        Some(scene::place_spec(
            &mut p,
            &vi::spec(Generator),
            [-2., 1., 0.],
        ))
    } else if k.source() || k == Ohmmeter {
        None
    } else {
        Some(scene::place(&mut p, VoltageSource, [-2., 1., 0.], 5.))
    };
    let id = scene::place_spec(&mut p, &vi::spec(k), [2., 1., 0.]);
    let terminals: Vec<_> = p.circuit.components.last().unwrap().all_nodes().collect();

    if let Some(source) = input {
        let [pos, neg] = pins(&p, source);
        scene::connect(&mut p, [neg, g], vec![]);
        if matches!(k, Ammeter | Wattmeter) {
            scene::connect(&mut p, [pos, terminals[0]], vec![]);
            scene::connect(&mut p, [terminals[1], hi], vec![]);
        } else if terminals.len() == 2 {
            scene::connect(&mut p, [pos, hi], vec![]);
        }
    }
    if !matches!(k, Ammeter | Wattmeter) {
        scene::connect(&mut p, [terminals[0], hi], vec![]);
        scene::connect(&mut p, [terminals[1], lo], vec![]);
    }
    if k == Wattmeter {
        scene::connect(&mut p, [terminals[2], hi], vec![]);
        scene::connect(&mut p, [terminals[3], lo], vec![]);
    } else if terminals.len() > 2 {
        let [pos, _] = pins(&p, input.unwrap());
        let r = scene::place(&mut p, Resistor, [-2., -1., 0.], 1000.);
        let [a, b] = pins(&p, r);
        scene::connect(&mut p, [a, pos], vec![]);
        scene::connect(&mut p, [b, hi], vec![]);
        scene::connect(&mut p, [terminals[2], pos], vec![]);
        for (i, &pin) in terminals[3..].iter().enumerate() {
            let mut s = vi::spec(Generator);
            let m = s.instrument.as_mut().unwrap();
            let at = if i == 0 {
                m.phase = 90.;
                s.nominal = 1.5;
                [0., -2.5, 0.]
            } else {
                m.wave = Wave::Triangle;
                m.frequency = 500.;
                s.nominal = 0.65;
                [0., 2.5, 0.]
            };
            let key = scene::place_spec(&mut p, &s, at);
            let [a, b] = pins(&p, key);
            scene::connect(&mut p, [a, pin], vec![]);
            scene::connect(&mut p, [b, g], vec![]);
        }
    }
    // Keep the instrument selected on opening, independent of auxiliary parts.
    let i = p
        .circuit
        .components
        .iter()
        .position(|c| c.id == id)
        .unwrap();
    let meter = p.circuit.components.remove(i);
    p.circuit.components.push(meter);
    (p, id)
}

#[cfg(test)]
mod tests {
    #[test]
    fn quick_probe_replaces_both_leads_without_shorting_the_load() {
        let (p, id) = reference(Voltmeter);
        let [a, b] = p
            .circuit
            .components
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .nodes();
        let [x, y] = p.circuit.components[0].nodes();
        let next = rewire(&p, &[(a, Some(y)), (b, Some(x))]);
        assert_eq!(next.circuit.wires.len(), p.circuit.wires.len());
        for ends in [[a, y], [b, x]] {
            assert!(next.circuit.wires.iter().any(|w| w.nodes == ends));
        }
        assert!(
            next.circuit
                .wires
                .iter()
                .any(|w| w.nodes == [y, p.simulation.ground])
        );
    }
    use super::*;
    fn close(actual: f64, expected: f64) {
        let error = (actual - expected).abs();
        assert!(
            error < 1e-8 + expected.abs() * 2e-6,
            "{actual} vs {expected}, absolute error {error}"
        );
    }
    fn set(p: &mut Project, id: Object, m: Meter) {
        p.circuit
            .components
            .iter_mut()
            .find(|c| c.id == id)
            .unwrap()
            .spec
            .as_mut()
            .unwrap()
            .instrument = Some(m);
    }
    fn dc(p: &Project, id: Object) -> f64 {
        let s = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
        vi::read(
            p.circuit.components.iter().find(|c| c.id == id).unwrap(),
            &s,
        )[0]
        .unwrap()
    }
    #[test]
    fn trace_rejects_bad_rates_and_nonfinite_readings() {
        let (p, id) = reference(Voltmeter);
        let part = p.circuit.components.iter().find(|c| c.id == id).unwrap();
        let mut state = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
        let sample = |s: &voltspace_core::SimulationResult, stop| {
            Trace::sample(part, [(0., s), (stop, s)].into_iter())
        };
        assert!(sample(&state, f64::from_bits(1)).is_err());
        state.volts.insert(part.nodes()[0], f64::INFINITY);
        assert!(sample(&state, 1.).is_err());
    }

    #[test]
    fn all_instrument_reference_circuits() {
        for k in Kind::ALL {
            let (p, id) = reference(k);
            p.validate().unwrap();
            let roundtrip = Project::decode(&serde_json::to_string(&p).unwrap()).unwrap();
            assert_eq!(roundtrip, p);
            let cap = acquire(&p, 0.01, 50., &Control::default()).unwrap();
            let data = &cap.traces[&id];
            let y = data.get(0).unwrap();
            let s = signal::stats(y, data.dt);
            assert_eq!(
                data.csv(display::labels(vi::spec(k).instrument.unwrap()))
                    .lines()
                    .count(),
                N + 1
            );
            match k {
                Voltmeter | Dmm => close(s.mean, 5.),
                Ammeter => close(s.mean, 5. / 1000.1),
                Ohmmeter => close(s.mean, 1. / (1. / 1000. + 1. / 1e7)),
                Wattmeter => {
                    let r = 1. / (1. / 1000. + 1. / 1e7);
                    close(s.mean, 25. * r / (r + 0.1_f64).powi(2));
                }
                Supply => {
                    close(s.mean, 5. * 1000. / 1000.05);
                    close(data.get(1).unwrap()[0], 5. / 1000.05);
                }
                Generator => close(s.rms, 2. / 1.05 / 2f64.sqrt()),
                Counter => close(1. / s.period.unwrap(), 1000.),
                TrueRms | PeakToPeak | Period | Duty | Crest | Dbv => {
                    let peak = 2.0_f64 / (1. + 50. * (0.001 + 1e-6));
                    let expected = match k {
                        TrueRms => peak / 2f64.sqrt(),
                        PeakToPeak => 2. * peak,
                        Period => 0.001,
                        Duty => 50.,
                        Crest => 2f64.sqrt(),
                        Dbv => 20. * (peak / 2f64.sqrt()).log10(),
                        _ => unreachable!(),
                    };
                    assert!(display::sample_label(Meter::new(k), data, true).is_some());
                    close(
                        signal::signal_reading(Meter::new(k), y, data.dt).unwrap(),
                        expected,
                    );
                }
                Spectrum => {
                    let bins = &cap.spectra[&id];
                    assert_eq!(*bins, signal::spectrum(y, data.dt));
                    close(bins[10].0, 1000.);
                    close(bins[10].1, 2. / (1. + 50. * (0.001 + 1e-6)));
                }
                Scope2 | Scope4 | Logic => {
                    let r = 1. / (0.001 + 1e-6);
                    let source = 2. / (1. + 50. * (1e-6 + 1. / (1000. + r)));
                    close(s.amplitude, source * r / (1000. + r));
                    close(
                        signal::stats(data.get(1).unwrap(), data.dt).amplitude,
                        source,
                    );
                    if k != Scope2 {
                        close(
                            signal::stats(data.get(2).unwrap(), data.dt).amplitude,
                            1.5 / 1.00005,
                        );
                        close(
                            signal::stats(data.get(3).unwrap(), data.dt).amplitude,
                            0.65 / 1.00005,
                        );
                        assert!(
                            (signal::phase(y, data.get(2).unwrap(), data.dt).unwrap() - 90.).abs()
                                < 0.01
                        );
                    }
                    if k == Logic {
                        assert!(y.iter().all(|v| *v < 1.5));
                        assert!(data.get(1).unwrap().iter().any(|v| *v >= 1.5));
                    }
                }
            }
        }
    }
    #[test]
    fn dc_spectrum_and_sampling_guards() {
        let bins = signal::spectrum(&[5.; N], 0.001);
        assert_eq!(bins[0], (0., 5.));
        assert!(bins.iter().skip(1).all(|p| p.1 == 0.));
        let (p, _) = reference(Generator);
        assert!(acquire(&p, 1., 50., &Control::default()).is_err());
        let mut m = Meter::new(Generator);
        m.wave = Wave::Square;
        assert_eq!(vi::waveform(m, 2., 0.00025), 2.);
        assert_eq!(vi::waveform(m, 2., 0.00075), -2.);
        for (wave, sign) in [(Wave::RampUp, 1.), (Wave::RampDown, -1.)] {
            m.wave = wave;
            close(vi::waveform(m, 2., 0.00025), -sign);
            close(vi::waveform(m, 2., 0.00075), sign);
        }
    }
    #[test]
    fn dmm_modes_and_loading() {
        let (mut p, id) = reference(Ohmmeter);
        let mut m = Meter::new(Dmm);
        m.ideal = true;
        m.range = Range::Ohms;
        set(&mut p, id, m);
        close(dc(&p, id), 1000.);
        m.range = Range::Continuity;
        set(&mut p, id, m);
        assert!(dc(&p, id) > m.threshold);
        p.circuit.components[0].parameter.value_si = 1.;
        assert!(dc(&p, id) < m.threshold);
        m.range = Range::Diode;
        set(&mut p, id, m);
        p.circuit.components[0].definition = Led;
        p.circuit.components[0].parameter.value_si = 1.8;
        close(dc(&p, id), 1.81);
        let (mut p, id) = reference(Ammeter);
        m.range = Range::Adc;
        set(&mut p, id, m);
        close(dc(&p, id), 0.005);
        m.range = Range::Ohms;
        set(&mut p, id, m);
        assert!(voltspace_solver::solve(&p.circuit, p.simulation).is_err());
        for (k, range, expected) in [(Ammeter, Range::Aac, 0.002), (Voltmeter, Range::Vac, 2.)] {
            let (mut p, id) = reference(k);
            m.range = range;
            set(&mut p, id, m);
            let src = p
                .circuit
                .components
                .iter_mut()
                .find(|c| c.definition == VoltageSource)
                .unwrap();
            *src = voltspace_components::instantiate(
                &vi::spec(Generator),
                "FG".into(),
                src.nodes().to_vec(),
            );
            src.spec
                .as_mut()
                .unwrap()
                .instrument
                .as_mut()
                .unwrap()
                .ideal = true;
            let cap = acquire(&p, 0.01, 50., &Control::default()).unwrap();
            let t = &cap.traces[&id];
            close(
                signal::stats(t.get(0).unwrap(), t.dt).ac,
                expected / 2f64.sqrt(),
            );
        }
    }
    #[test]
    fn phase_trigger_and_disconnected_probes() {
        let (mut p, id) = reference(Scope2);
        let generator = scene::place_spec(&mut p, &vi::spec(Generator), [4., 4., 0.]);
        let [a, b] = p.circuit.components.last().unwrap().nodes();
        let ch = p
            .circuit
            .components
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .terminals[2]
            .node;
        let wire = p
            .circuit
            .wires
            .iter()
            .find(|w| w.nodes.contains(&ch))
            .unwrap()
            .id;
        scene::remove(&mut p, &[wire]);
        let mut m = Meter::new(Generator);
        m.phase = 90.;
        set(&mut p, generator, m);
        let ground = p.simulation.ground;
        scene::connect(&mut p, [b, ground], vec![]);
        scene::connect(&mut p, [a, ch], vec![]);
        let cap = acquire(&p, 0.01, 50., &Control::default()).unwrap();
        let t = &cap.traces[&id];
        let a = t.get(0).unwrap();
        let b = t.get(1).unwrap();
        assert!((signal::phase(a, b, t.dt).unwrap() - 90.).abs() < 0.01);
        assert_eq!(signal::edges(a, 0., false).count(), 10);
        let (mut p, _) = reference(Voltmeter);
        let key = scene::place_spec(&mut p, &vi::spec(Scope4), [4., 4., 0.]);
        let s = voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
        assert_eq!(
            vi::read(
                p.circuit.components.iter().find(|c| c.id == key).unwrap(),
                &s
            ),
            vec![None; 4]
        );
    }
}
