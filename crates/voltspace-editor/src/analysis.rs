use super::*;
use std::sync::{Arc, Mutex};
use voltspace_solver::{
    ac::Phasor,
    analysis::{Analysis, Control, NativeRustBackend, SimulationBackend, Trace, grid},
    transient::{Event as TimedEvent, Method, Transient, stream},
};
use voltspace_spice::NgspiceBackend;

#[derive(Default)]
struct Progress {
    paused: bool,
    step: bool,
    point: Option<(f64, f64)>,
}
struct Job {
    control: Control,
    progress: Arc<Mutex<Progress>>,
    worker: std::thread::JoinHandle<VsResult<Trace>>,
}
struct Recording {
    trace: Trace,
    index: usize,
    playing: bool,
    clock: f64,
    speed: f64,
}
impl Recording {
    fn tick(&mut self, dt: f64) {
        if !self.playing {
            return;
        }
        let end = self.trace.last().unwrap().0;
        self.clock = (self.clock + dt * self.speed).min(end);
        self.index = self
            .trace
            .partition_point(|p| p.0 <= self.clock)
            .saturating_sub(1);
        if self.clock >= end {
            self.playing = false;
        }
    }
    fn seek(&mut self, i: usize) {
        self.playing = false;
        self.index = i.min(self.trace.len() - 1);
        self.clock = self.trace[self.index].0;
    }
}
pub(super) struct Workbench {
    visible: bool,
    kind: usize,
    probe: Option<Object>,
    target: Option<Object>,
    low: f64,
    high: f64,
    count: usize,
    settings: Transient,
    ic: Option<Object>,
    initial: f64,
    equilibrium: bool,
    event: Option<Object>,
    event_time: f64,
    event_value: f64,
    external: bool,
    phase: bool,
    job: Option<Job>,
    record: Option<Recording>,
    error: Option<String>,
}
impl Default for Workbench {
    fn default() -> Self {
        Self {
            visible: false,
            kind: 0,
            probe: None,
            target: None,
            low: 10.,
            high: 100000.,
            count: 61,
            settings: Transient::default(),
            ic: None,
            initial: 0.,
            equilibrium: false,
            event: None,
            event_time: 0.005,
            event_value: 0.,
            external: false,
            phase: false,
            job: None,
            record: None,
            error: None,
        }
    }
}
impl Drop for Workbench {
    fn drop(&mut self) {
        self.invalidate();
    }
}
fn choose(
    ui: &mut Ui,
    label: &str,
    value: &mut Option<Object>,
    parts: &[&voltspace_circuit::Component],
    optional: bool,
) {
    if !parts.iter().any(|d| Some(d.id) == *value) {
        *value = if optional {
            None
        } else {
            parts.first().map(|d| d.id)
        };
    }
    ui.label(label);
    let title = parts
        .iter()
        .find(|d| Some(d.id) == *value)
        .map_or("—", |c| &c.name);
    ComboBox::from_id_salt(label)
        .width(92.)
        .selected_text(title)
        .show_ui(ui, |ui| {
            if optional {
                ui.selectable_value(value, None, "—");
            }
            for c in parts {
                ui.selectable_value(value, Some(c.id), &c.name);
            }
        });
}
fn number(ui: &mut Ui, v: &mut f64, unit: &str) {
    let speed = (v.abs() * 0.01).max(1e-8);
    ui.add(DragValue::new(v).speed(speed).max_decimals(12).suffix(unit));
}
impl Workbench {
    fn missing_input(&self, en: bool) -> Option<&'static str> {
        if self.probe.is_none() {
            return Some(if en {
                "Select a component to measure voltage."
            } else {
                "Выберите компонент для измерения напряжения."
            });
        }
        if self.target.is_some() {
            return None;
        }
        match (self.kind, en) {
            (1, true) => Some("AC requires an independent voltage or current source."),
            (1, false) => Some("Для AC нужен независимый источник напряжения или тока."),
            (2, true) => Some("DC Sweep requires a DC voltage or current source."),
            (2, false) => Some("Для DC Sweep нужен источник постоянного напряжения или тока."),
            (3, true) => Some("Select a component to sweep."),
            (3, false) => Some("Выберите компонент для развёртки."),
            _ => None,
        }
    }
    pub fn rlc(&mut self, project: &Project) -> VsResult<()> {
        self.open(
            project
                .circuit
                .components
                .iter()
                .find(|c| c.definition == Capacitor)
                .map(|d| d.id),
        );
        self.settings.stop = 0.004;
        self.settings.max_step = 2e-5;
        self.start(project, false)
    }
    pub fn open(&mut self, selected: Option<Object>) {
        if self.probe.is_none() {
            self.probe = selected;
        }
        self.visible = true;
    }
    pub fn invalidate(&mut self) {
        if let Some(job) = self.job.take() {
            job.control.cancel();
        }
        self.record = None;
        self.error = None;
    }
    fn request(&self) -> VsResult<Analysis> {
        let target = || self.target.ok_or(Error::Invalid("source or sweep target"));
        Ok(match self.kind {
            0 => {
                let mut t = self.settings.clone();
                t.initial = if self.equilibrium {
                    None
                } else {
                    Some(self.ic.map(|id| (id, self.initial)).into_iter().collect())
                };
                if let Some(component) = self.event {
                    t.events.push(TimedEvent {
                        time: self.event_time,
                        component,
                        value: self.event_value,
                    });
                }
                Analysis::Transient(t)
            }
            1 => Analysis::Ac {
                drives: [(target()?, Phasor::new(1., 0.))].into(),
                frequencies: grid(self.low, self.high, self.count, true)?,
            },
            2 => Analysis::DcSweep {
                source: target()?,
                values: grid(self.low, self.high, self.count, false)?,
            },
            3 => Analysis::ParameterSweep {
                component: target()?,
                values: grid(self.low, self.high, self.count, false)?,
            },
            _ => Analysis::OperatingPoint,
        })
    }
    fn start(&mut self, project: &Project, paused: bool) -> VsResult<()> {
        self.invalidate();
        let request = self.request()?;
        let probe = project
            .circuit
            .components
            .iter()
            .find(|c| Some(c.id) == self.probe)
            .ok_or(Error::Invalid("voltage probe"))?
            .nodes();
        let c = project.circuit.clone();
        let cfg = project.simulation;
        let external = self.external;
        let control = Control::new(std::time::Duration::from_secs(120));
        let ctl = control.clone();
        let progress = Arc::new(Mutex::new(Progress {
            paused,
            ..Default::default()
        }));
        let shared = progress.clone();
        let worker = std::thread::Builder::new()
            .name("voltspace-analysis".into())
            .spawn(move || {
                if external {
                    let path = std::env::var_os("VOLTSPACE_NGSPICE")
                        .ok_or(Error::Invalid("VOLTSPACE_NGSPICE"))?;
                    return NgspiceBackend::new(path.into())?.run(&c, cfg, probe, &request, &ctl);
                }
                if let Analysis::Transient(t) = &request {
                    let net = voltspace_instruments::expand(&c, cfg)?;
                    if probe
                        .iter()
                        .any(|id| !net.circuit.nodes.iter().any(|n| n.id == *id))
                    {
                        return Err(Error::Invalid("unconnected probe"));
                    }
                    let read = |s: &voltspace_solver::transient::Sample| {
                        s.state.volts[&probe[0]] - s.state.volts[&probe[1]]
                    };
                    let mut trace = Vec::new();
                    stream(&c, cfg, t, &ctl, |s| {
                        let volts = read(&s);
                        trace.push((s.time, Phasor::new(volts, 0.)));
                        shared.lock().unwrap().point = Some((s.time, volts));
                        if s.time == t.stop {
                            return Ok(());
                        }
                        loop {
                            ctl.check()?;
                            {
                                let mut p = shared.lock().unwrap();
                                if !p.paused || std::mem::take(&mut p.step) {
                                    break;
                                }
                            }
                            std::thread::sleep(std::time::Duration::from_millis(8));
                        }
                        Ok(())
                    })?;
                    Ok(trace)
                } else {
                    NativeRustBackend.run(&c, cfg, probe, &request, &ctl)
                }
            })?;
        self.job = Some(Job {
            control,
            progress,
            worker,
        });
        Ok(())
    }
    pub fn show(&mut self, ctx: &Context, project: &Project, en: bool, palette: Palette) {
        if !self.visible {
            return;
        }
        let t = text(en);
        let mut open = true;
        Window::new(t.transient)
            .open(&mut open)
            .default_pos(pos2(32., 96.))
            .default_size(vec2(728., 420.))
            .min_width(420.)
            .show(ctx, |ui| {
                if self.job.as_ref().is_some_and(|j| j.worker.is_finished()) {
                    let job = self.job.take().unwrap();
                    match job.worker.join().unwrap_or(Err(Error::Numerical)) {
                        Ok(trace) => {
                            self.record = Some(Recording {
                                trace,
                                index: 0,
                                playing: false,
                                clock: 0.,
                                speed: 0.01,
                            })
                        }
                        Err(e) => self.error = Some(e.to_string()),
                    }
                }
                let c = &project.circuit;
                let all: Vec<_> = c
                    .components
                    .iter()
                    .filter(|c| c.meter().is_none())
                    .collect();
                let previous = (
                    self.kind,
                    self.probe,
                    self.target,
                    self.low,
                    self.high,
                    self.count,
                    self.external,
                );
                let options = (
                    self.settings.frequency_hz,
                    self.settings.stop,
                    self.settings.max_step,
                    self.settings.tolerance,
                    self.settings.method,
                    self.ic,
                    self.initial,
                    self.equilibrium,
                    self.event,
                    self.event_time,
                    self.event_value,
                );
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (i, name) in [
                            "Transient",
                            "AC · Bode",
                            "DC Sweep",
                            if en { "Parameter" } else { "Параметр" },
                            "DC OP",
                        ]
                        .iter()
                        .enumerate()
                        {
                            if ui.selectable_value(&mut self.kind, i, *name).changed() {
                                self.target = None;
                                (self.low, self.high) = if i == 1 {
                                    (10., 100000.)
                                } else if i == 3 {
                                    (1., 1000.)
                                } else {
                                    (0., 5.)
                                };
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        choose(ui, "U", &mut self.probe, &all, false);
                        if (1..=3).contains(&self.kind) {
                            // The mode can change earlier in this same frame.
                            let sources: Vec<_> = all
                                .iter()
                                .copied()
                                .filter(|d| {
                                    matches!(d.definition, VoltageSource | CurrentSource)
                                        || (self.kind == 1 && d.definition == AcVoltage)
                                })
                                .collect();
                            choose(
                                ui,
                                if self.kind == 3 {
                                    t.value
                                } else if en {
                                    "Source"
                                } else {
                                    "Источник"
                                },
                                &mut self.target,
                                if self.kind == 3 { &all } else { &sources },
                                false,
                            );
                        }
                        ui.add_enabled(
                            std::env::var_os("VOLTSPACE_NGSPICE").is_some(),
                            Checkbox::new(&mut self.external, "ngspice"),
                        )
                        .on_disabled_hover_text("VOLTSPACE_NGSPICE");
                    });
                    if self.kind == 0 {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("T");
                            number(ui, &mut self.settings.stop, " s");
                            ui.label("Δt max");
                            number(ui, &mut self.settings.max_step, " s");
                            if all.iter().any(|d| d.definition == AcVoltage) {
                                number(ui, &mut self.settings.frequency_hz, " Hz");
                            }
                            ui.label("tol");
                            number(ui, &mut self.settings.tolerance, "");
                            ui.selectable_value(
                                &mut self.settings.method,
                                Method::BackwardEuler,
                                "BE",
                            );
                            ui.selectable_value(
                                &mut self.settings.method,
                                Method::Trapezoidal,
                                "Trap",
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(
                                &mut self.equilibrium,
                                if en {
                                    "DC initial state"
                                } else {
                                    "Старт из DC"
                                },
                            );
                            if !self.equilibrium {
                                let storage: Vec<_> = all
                                    .iter()
                                    .copied()
                                    .filter(|d| matches!(d.definition, Capacitor | Inductor))
                                    .collect();
                                choose(ui, "IC", &mut self.ic, &storage, true);
                                if let Some(part) = storage.iter().find(|d| Some(d.id) == self.ic) {
                                    number(
                                        ui,
                                        &mut self.initial,
                                        if part.definition == Capacitor {
                                            " V"
                                        } else {
                                            " A"
                                        },
                                    );
                                }
                            }
                            if !self.external {
                                let events: Vec<_> = all
                                    .iter()
                                    .copied()
                                    .filter(|d| {
                                        matches!(
                                            d.definition,
                                            VoltageSource
                                                | CurrentSource
                                                | Switch
                                                | Spdt
                                                | IdealSwitch
                                        )
                                    })
                                    .collect();
                                choose(
                                    ui,
                                    if en { "Event" } else { "Событие" },
                                    &mut self.event,
                                    &events,
                                    true,
                                );
                                if self.event.is_some() {
                                    number(ui, &mut self.event_time, " s");
                                    ui.label("→");
                                    number(ui, &mut self.event_value, "");
                                }
                            } else {
                                self.event = None;
                            }
                        });
                    } else if self.kind != 4 {
                        ui.horizontal_wrapped(|ui| {
                            let selected_target = all.iter().find(|d| Some(d.id) == self.target);
                            let unit = if self.kind == 1 {
                                "Hz"
                            } else {
                                selected_target
                                    .map_or("", |d| voltspace_components::unit(d.definition))
                            };
                            number(ui, &mut self.low, unit);
                            ui.label("…");
                            number(ui, &mut self.high, unit);
                            ui.add(DragValue::new(&mut self.count).range(2..=256).prefix("N "));
                            if self.kind == 1 {
                                if let Some(source) = selected_target {
                                    let drive_unit = if source.definition == CurrentSource {
                                        "A"
                                    } else {
                                        "V"
                                    };
                                    ui.label(format!("1 {drive_unit} RMS · 0°"));
                                }
                                ui.selectable_value(&mut self.phase, false, "dBV");
                                ui.selectable_value(&mut self.phase, true, "°");
                            }
                        });
                    }
                });
                if previous
                    != (
                        self.kind,
                        self.probe,
                        self.target,
                        self.low,
                        self.high,
                        self.count,
                        self.external,
                    )
                    || options
                        != (
                            self.settings.frequency_hz,
                            self.settings.stop,
                            self.settings.max_step,
                            self.settings.tolerance,
                            self.settings.method,
                            self.ic,
                            self.initial,
                            self.equilibrium,
                            self.event,
                            self.event_time,
                            self.event_value,
                        )
                {
                    self.invalidate();
                }
                ui.separator();
                let step = if en { "Step" } else { "Шаг" };
                ui.horizontal_wrapped(|ui| {
                    if let Some(job) = &self.job {
                        ctx.request_repaint();
                        if self.kind == 0 && !self.external {
                            let mut p = job.progress.lock().unwrap();
                            if ui.button(if p.paused { t.run } else { t.pause }).clicked() {
                                p.paused = !p.paused;
                            }
                            if ui.add_enabled(p.paused, Button::new(step)).clicked() {
                                p.step = true;
                            }
                            if let Some((x, y)) = p.point {
                                ui.monospace(format!("{x:.6e} s   {y:.6e} V"));
                                ui.add(
                                    ProgressBar::new((x / self.settings.stop) as f32)
                                        .desired_width(96.)
                                        .show_percentage(),
                                );
                            }
                        } else {
                            ui.spinner();
                        }
                        if ui.button(t.stop).clicked() {
                            self.invalidate();
                        }
                    } else {
                        let missing = self.missing_input(en);
                        let start = ui
                            .add_enabled(missing.is_none(), Button::new(t.run))
                            .clicked();
                        let manual = self.kind == 0
                            && !self.external
                            && ui
                                .add_enabled(
                                    missing.is_none(),
                                    Button::new(if en {
                                        "Start paused"
                                    } else {
                                        "Старт с паузой"
                                    }),
                                )
                                .clicked();
                        if let Some(reason) = missing {
                            ui.colored_label(palette.dim, reason);
                        }
                        if (start || manual)
                            && let Err(e) = self.start(project, manual)
                        {
                            self.error = Some(e.to_string());
                        }
                    }
                });
                if let Some(e) = &self.error {
                    ui.colored_label(palette.danger, e);
                }
                if let Some(rec) = &mut self.record {
                    if self.kind == 0 {
                        if ctx.current_pass_index() == 0 {
                            rec.tick(ctx.input(|i| i.unstable_dt) as f64);
                        }
                        if rec.playing {
                            ctx.request_repaint();
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(if rec.playing {
                                    t.pause
                                } else if en {
                                    "Replay"
                                } else {
                                    "Воспроизвести"
                                })
                                .clicked()
                            {
                                if rec.index + 1 == rec.trace.len() {
                                    rec.seek(0);
                                }
                                rec.playing = !rec.playing;
                            }
                            if ui.button(t.stop).clicked() {
                                rec.seek(0);
                            }
                            if ui
                                .add_enabled(rec.index + 1 < rec.trace.len(), Button::new(step))
                                .clicked()
                            {
                                rec.seek(rec.index + 1);
                            }
                            let speed = rec.speed;
                            ui.add(
                                DragValue::new(&mut rec.speed)
                                    .range(1e-9..=1e6)
                                    .speed(speed * 0.05)
                                    .suffix("×"),
                            );
                            let mut i = rec.index;
                            if ui
                                .add(Slider::new(&mut i, 0..=rec.trace.len() - 1))
                                .changed()
                            {
                                rec.seek(i);
                            }
                            let (x, y) = rec.trace[rec.index];
                            ui.monospace(format!("{}  {}", quantity(x, "s"), quantity(y.re, "V")));
                        });
                    }
                    if rec.trace.len() == 1 {
                        ui.monospace(format!("{:.9e} V", rec.trace[0].1.re));
                        return;
                    }
                    let mut points = vec![];
                    for &(x, y) in &rec.trace {
                        if self.kind == 1 {
                            if y.norm() == 0. {
                                ui.label(if en {
                                    "Zero response. Phase and dB undefined."
                                } else {
                                    "Нулевой отклик. Фаза и дБ не определены."
                                });
                                return;
                            }
                            points.push((
                                x.log10(),
                                if self.phase {
                                    y.arg().to_degrees()
                                } else {
                                    20. * y.norm().log10()
                                },
                            ));
                        } else {
                            points.push((x, y.re));
                        }
                    }
                    let unit = match self.kind {
                        0 => "s",
                        1 => "log Hz",
                        _ => self
                            .target
                            .and_then(|id| all.iter().find(|d| d.id == id))
                            .map_or("", |d| voltspace_components::unit(d.definition)),
                    };
                    let y = if self.kind == 1 {
                        if self.phase { "°" } else { "dBV" }
                    } else {
                        "V"
                    };
                    instruments::plot(
                        ui,
                        &points,
                        [points[0].0, points.last().unwrap().0],
                        (unit, y),
                        (self.kind == 0).then_some(rec.trace[rec.index].0),
                        palette,
                        false,
                    );
                }
            });
        self.visible = open;
        if !open && self.job.is_some() {
            self.invalidate();
        }
    }
}

/// Portable analysis controls. Never restore an external process or a running job.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    kind: usize,
    probe: Option<Object>,
    target: Option<Object>,
    low: f64,
    high: f64,
    count: usize,
    frequency: f64,
    stop: f64,
    max_step: f64,
    tolerance: f64,
    trapezoidal: bool,
    initial: f64,
    ic: Option<Object>,
    equilibrium: bool,
    event: Option<Object>,
    event_time: f64,
    event_value: f64,
    phase: bool,
}
impl Workbench {
    pub fn plan(&self, p: &Project) -> Plan {
        let exists = |id: &Object| p.circuit.components.iter().any(|d| d.id == *id);
        Plan {
            kind: self.kind,
            probe: self.probe.filter(exists),
            target: self.target.filter(exists),
            low: self.low,
            high: self.high,
            count: self.count,
            frequency: self.settings.frequency_hz,
            stop: self.settings.stop,
            max_step: self.settings.max_step,
            tolerance: self.settings.tolerance,
            trapezoidal: self.settings.method == Method::Trapezoidal,
            initial: self.initial,
            ic: self.ic.filter(exists),
            equilibrium: self.equilibrium,
            event: self.event.filter(exists),
            event_time: self.event_time,
            event_value: self.event_value,
            phase: self.phase,
        }
    }
    pub fn points(&self) -> Vec<[f64; 3]> {
        self.record
            .as_ref()
            .map(|r| r.trace.iter().map(|(x, v)| [*x, v.re, v.im]).collect())
            .unwrap_or_default()
    }
    pub fn restore(&mut self, a: Plan, rows: Vec<[f64; 3]>) {
        self.kind = a.kind;
        self.probe = a.probe;
        self.target = a.target;
        self.low = a.low;
        self.high = a.high;
        self.count = a.count;
        self.settings.frequency_hz = a.frequency;
        self.settings.stop = a.stop;
        self.settings.max_step = a.max_step;
        self.settings.tolerance = a.tolerance;
        self.settings.method = if a.trapezoidal {
            Method::Trapezoidal
        } else {
            Method::BackwardEuler
        };
        self.initial = a.initial;
        self.ic = a.ic;
        self.equilibrium = a.equilibrium;
        self.event = a.event;
        self.event_time = a.event_time;
        self.event_value = a.event_value;
        self.phase = a.phase;
        if let Some(first) = rows.first() {
            self.record = Some(Recording {
                index: 0,
                playing: false,
                clock: first[0],
                speed: 0.01,
                trace: rows
                    .into_iter()
                    .map(|[t, r, i]| (t, Phasor::new(r, i)))
                    .collect(),
            });
        }
    }
}
impl Plan {
    pub fn validate(&self, p: &Project, rows: &[[f64; 3]]) -> VsResult<()> {
        if self.kind > 4
            || !(2..=256).contains(&self.count)
            || [self.probe, self.target, self.ic, self.event]
                .into_iter()
                .flatten()
                .any(|id| !p.circuit.components.iter().any(|c| c.id == id))
            || [
                self.low,
                self.high,
                self.frequency,
                self.stop,
                self.max_step,
                self.tolerance,
                self.initial,
                self.event_time,
                self.event_value,
            ]
            .iter()
            .any(|n| !n.is_finite() || n.abs() > 1e15)
            || rows.len() > 32768
            || rows
                .iter()
                .flatten()
                .any(|n| !n.is_finite() || n.abs() > 1e25)
            || rows.windows(2).any(|w| w[0][0] >= w[1][0])
            || (self.kind == 1 && rows.iter().any(|v| v[0] <= 0.))
        {
            return Err(Error::Invalid("analysis resource"));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_source_blocks_only_sweeps() {
        let mut w = Workbench::default();
        assert!(w.missing_input(false).is_some());
        w.open(Some(Object::new_v4()));
        for kind in 0..5 {
            w.kind = kind;
            w.target = None;
            for en in [false, true] {
                assert_eq!(w.missing_input(en).is_some(), (1..=3).contains(&kind));
            }
            w.target = Some(Object::new_v4());
            assert!(w.missing_input(false).is_none());
        }
    }
    #[test]
    fn replay_uses_sample_times() {
        let mut r = Recording {
            trace: [0., 0.001, 0.008, 0.01]
                .map(|x| (x, Phasor::new(x, 0.)))
                .to_vec(),
            index: 0,
            clock: 0.,
            playing: true,
            speed: 0.01,
        };
        r.tick(0.5);
        assert_eq!(r.index, 1);
        r.seek(2);
        r.tick(1.);
        assert_eq!(r.index, 2);
        r.playing = true;
        r.speed = 2.;
        r.tick(0.1);
        assert_eq!(r.index, 3);
        assert!(!r.playing);
    }
    #[test]
    fn paused_worker_advances_one_accepted_step() {
        let project = voltspace_labs::divider().unwrap();
        let mut w = Workbench::default();
        w.open(Some(project.circuit.components[2].id));
        w.start(&project, true).unwrap();
        let job = w.job.as_ref().unwrap();
        let wait = |min: f64| {
            for _ in 0..500 {
                if let Some(point) = job.progress.lock().unwrap().point
                    && point.0 >= min
                {
                    return point;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            panic!("worker did not produce sample")
        };
        assert_eq!(wait(0.).0, 0.);
        job.progress.lock().unwrap().step = true;
        let (time, v) = wait(1e-10);
        assert_eq!(time, w.settings.max_step);
        assert!((v - 6.).abs() < 1e-10);
        job.control.cancel();
        assert!(matches!(
            w.job.take().unwrap().worker.join().unwrap(),
            Err(Error::Cancelled)
        ));
    }
    #[test]
    fn charts_render_at_workspace_sizes() {
        let project = voltspace_labs::divider().unwrap();
        for size in [vec2(1280., 720.), vec2(1920., 1080.), vec2(2560., 1440.)] {
            let ctx = Context::default();
            let mut w = Workbench::default();
            w.open(Some(project.circuit.components[2].id));
            for kind in 0..5 {
                w.kind = kind;
                w.target = Some(project.circuit.components[0].id);
                w.record = Some(Recording {
                    trace: vec![(1., Phasor::new(1., 0.)), (2., Phasor::new(0.5, 0.1))],
                    playing: false,
                    clock: 0.,
                    speed: 1.,
                    index: 0,
                });
                for en in [false, true] {
                    let input = RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let mut frame =
                        ctx.run_ui(input, |ui| w.show(ui.ctx(), &project, en, Palette::new(en)));
                    frame.textures_delta.clear();
                    assert!(
                        !frame.shapes.is_empty()
                            && frame.shapes.iter().all(|s| s.clip_rect.is_finite())
                    );
                }
            }
        }
    }
}
