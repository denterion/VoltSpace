use super::*;
use voltspace_components::spec;
use voltspace_solver::analysis::{Analysis, Control, NativeRustBackend, SimulationBackend};

type Curve = Vec<(f64, f64)>;
pub(super) enum Sweep {
    Running(SweepJob),
    Done(VsResult<Curve>),
}
pub(super) struct SweepJob {
    control: Control,
    handle: Option<std::thread::JoinHandle<VsResult<Curve>>>,
}
impl Drop for SweepJob {
    fn drop(&mut self) {
        self.control.cancel();
    }
}
impl Sweep {
    fn start(project: &Project, component: Object, probe: [Object; 2], bounds: [f64; 2]) -> Self {
        let control = Control::default();
        let token = control.clone();
        let c = project.circuit.clone();
        let cfg = project.simulation;
        let worker = std::thread::Builder::new()
            .name("voltspace-graph".into())
            .spawn(move || {
                let values = (0..=48)
                    .map(|i| bounds[0] + (bounds[1] - bounds[0]) * i as f64 / 48.)
                    .collect();
                let request = Analysis::ParameterSweep { component, values };
                let points = NativeRustBackend.run(&c, cfg, probe, &request, &token)?;
                Ok(points.into_iter().map(|(x, v)| (x, v.re)).collect())
            });
        match worker {
            Ok(handle) => Self::Running(SweepJob {
                control,
                handle: Some(handle),
            }),
            Err(e) => Self::Done(Err(e.into())),
        }
    }
    pub fn poll(&mut self) -> Option<&VsResult<Curve>> {
        if let Self::Running(job) = self
            && job.handle.as_ref()?.is_finished()
        {
            *self = Self::Done(job.handle.take()?.join().unwrap_or(Err(Error::Numerical)));
        }
        match self {
            Self::Done(data) => Some(data),
            Self::Running(_) => None,
        }
    }
}

impl Editor {
    pub(super) fn output_tabs(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        ui.spacing_mut().item_spacing.x = 1.;
        ui.spacing_mut().button_padding.x = 5.;
        let errors = usize::from(self.doc().error.is_some())
            + usize::from(self.doc().diagnostic(t).is_some());
        ScrollArea::horizontal()
            .id_salt("result_tabs")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (o, s) in [
                        (Output::Scope, t.scope),
                        (
                            Output::Graph,
                            if self.doc().logic.active {
                                if self.settings.english {
                                    "Logic"
                                } else {
                                    "Логика"
                                }
                            } else {
                                t.plots
                            },
                        ),
                        (Output::Table, t.table),
                        (Output::Console, t.console),
                        (Output::Errors, t.errors),
                    ] {
                        let active = self.layout.output == o;
                        let label = if o == Output::Errors && errors != 0 {
                            RichText::new(format!("{s}  {errors}")).color(p.danger)
                        } else {
                            RichText::new(s)
                        };
                        let r = ui.selectable_label(active, label);
                        if r.clicked() {
                            self.layout.output = o;
                        }
                        if active {
                            ui.painter().hline(
                                r.rect.x_range(),
                                r.rect.bottom(),
                                Stroke::new(2., p.sky),
                            );
                        }
                    }
                });
            });
    }
    pub(super) fn results(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        let en = self.settings.english;
        let output = self.layout.output;
        let three = self.settings.view_3d;
        let d = self.doc_mut();
        match output {
            Output::Table => {
                let mut selected = None;
                ScrollArea::both().id_salt("measurements").show(ui, |ui| {
                    Grid::new("readings")
                        .striped(true)
                        .min_col_width((ui.available_width() / 5. - 12.).max(80.))
                        .show(ui, |ui| {
                            for s in [t.devices, t.links, t.voltage, t.current, t.power] {
                                ui.colored_label(p.dim, s);
                            }
                            ui.end_row();
                            let circuit = &d.session.project().circuit;
                            for c in &circuit.components {
                                if ui
                                    .selectable_label(d.selected == Some(c.id), &c.name)
                                    .clicked()
                                {
                                    selected = Some(c.id);
                                }
                                let [a, b] = c.nodes().map(|i| {
                                    &circuit.nodes.iter().find(|n| n.id == i).unwrap().name
                                });
                                ui.monospace(format!("{a} -> {b}"));
                                if let Some(s) = d.state(c) {
                                    for (v, u) in
                                        [(s.voltage, "V"), (s.current, "A"), (s.watts, "W")]
                                    {
                                        ui.monospace(quantity(v, u));
                                    }
                                } else {
                                    for _ in 0..3 {
                                        ui.label("—");
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
                if let Some(id) = selected {
                    if three {
                        d.pick_part(id, ui.input(|i| i.modifiers.shift));
                    } else {
                        d.select(Some(id));
                    }
                }
            }
            Output::Console | Output::Errors => {
                let console = output == Output::Console;
                let diagnostic = d.diagnostic(t);
                if ui
                    .add_enabled(
                        if console {
                            !d.log.is_empty()
                        } else {
                            d.error.is_some()
                        },
                        Button::new(t.clear),
                    )
                    .clicked()
                {
                    if console {
                        d.log.clear();
                    } else {
                        d.error = None;
                    }
                }
                ScrollArea::vertical()
                    .id_salt(("log", console))
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if console {
                            for line in &d.log {
                                ui.monospace(line);
                            }
                        } else {
                            if diagnostic.is_none() && d.error.is_none() {
                                ui.weak(t.no_errors);
                            }
                            for e in [diagnostic, d.error.clone()].into_iter().flatten() {
                                ui.colored_label(p.danger, e);
                            }
                        }
                    });
            }
            Output::Scope => {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        p.mint,
                        format!("U({})", d.component().map_or("—", |c| c.name.as_str())),
                    );
                    ui.weak(t.scope_note);
                });
                if d.samples.is_empty() {
                    ui.label(t.no_samples);
                    return;
                }
                let end = d.elapsed.max(10.);
                plot(
                    ui,
                    d.samples.make_contiguous(),
                    [end - 10., end],
                    ("s", "V"),
                    None,
                    p,
                    true,
                );
            }
            Output::Graph if d.logic.active => d.logic.chart(ui, d.session.project(), en, p),
            Output::Graph if d.heat.active => {
                ui.label(if en {
                    "Peak temperature · thermal model"
                } else {
                    "Максимальная температура · тепловая модель"
                });
                d.heat.graph(ui, d.selected, p, en);
            }
            Output::Graph => {
                let Some(c) = d.component().cloned() else {
                    ui.weak(t.empty);
                    return;
                };
                if d.readings().is_none() {
                    ui.label(t.no_samples);
                    return;
                }
                let project = d.session.project();
                if project.circuit.nodes.len() > 64 || project.circuit.components.len() > 64 {
                    ui.label(t.sweep_limit);
                    return;
                }
                let nominal = c.parameter.value_si;
                if c.meter().is_some() || matches!(c.definition, Switch | IdealSwitch | Spdt) {
                    ui.weak(t.sweep_off);
                    return;
                }
                let u = spec(&c).unit.clone();
                let mut bounds = if nominal == 0. {
                    [-1., 1.]
                } else {
                    [nominal * 0.25, nominal * 2.]
                };
                if bounds[0] > bounds[1] {
                    bounds.swap(0, 1);
                }
                bounds[0] = bounds[0].max(if !c.definition.valid(0.) {
                    1e-12
                } else {
                    -1e15
                });
                bounds[1] = bounds[1].min(1e15);
                let job = d
                    .sweep
                    .get_or_insert_with(|| Sweep::start(project, c.id, c.nodes(), bounds));
                let Some(data) = job.poll() else {
                    ui.spinner();
                    ui.ctx().request_repaint();
                    return;
                };
                let (points, name) = match data {
                    Ok(v) => (v, c.name),
                    Err(e) => {
                        ui.colored_label(p.danger, e.to_string());
                        return;
                    }
                };
                ui.horizontal(|ui| {
                    ui.colored_label(p.mint, format!("U({name})"));
                    ui.separator();
                    ui.label(format!("{}   {name}  [{}]", t.sweep, u));
                    ui.separator();
                    ui.colored_label(p.copper, format!("{}  {}", t.value, quantity(nominal, &u)));
                });
                plot(ui, points, bounds, (&u, "V"), Some(nominal), p, false);
            }
        }
    }
}

fn graduations([lo, hi]: [f64; 2], intervals: f64) -> Vec<f64> {
    let raw = (hi - lo) / intervals.max(1.);
    if !raw.is_finite() || raw <= 0. {
        return vec![];
    }
    let base = 10f64.powf(raw.log10().floor());
    let step = [1., 2., 2.5, 5., 10.]
        .into_iter()
        .map(|n| n * base)
        .find(|s| *s >= raw)
        .unwrap_or(raw);
    let first = (lo / step).ceil();
    (0..32)
        .map(|i| (first + i as f64) * step)
        .take_while(|v| *v <= hi)
        .collect()
}
pub(super) fn plot(
    ui: &mut Ui,
    points: &[(f64, f64)],
    bounds: [f64; 2],
    (unit, y_unit): (&str, &str),
    marker: Option<f64>,
    p: Palette,
    steps: bool,
) {
    let (r, response) =
        ui.allocate_exact_size(ui.available_size().max(vec2(90., 48.)), Sense::hover());
    let painter = ui.painter_at(r);
    let graph = Rect::from_min_max(r.min + vec2(95., 10.), r.max - vec2(42., 20.));
    if graph.width() < 32. || graph.height() < 12. {
        return;
    }
    let mut low = 0_f64;
    let mut high = 0_f64;
    for &(_, v) in points {
        low = low.min(v);
        high = high.max(v);
    }
    if low == high {
        high = 1.;
        low = -1.;
    }
    let pad = (high - low) * 0.09;
    if high > 0. {
        high += pad;
    }
    if low < 0. {
        low -= pad;
    }
    let x =
        |v: f64| graph.left() + graph.width() * ((v - bounds[0]) / (bounds[1] - bounds[0])) as f32;
    let y = |v: f64| graph.bottom() - graph.height() * ((v - low) / (high - low)) as f32;
    painter.rect_filled(graph, 0, p.bg);
    let ticks = (graph.height() / 29.).clamp(2., 7.);
    let label = |at, align, s| {
        painter.text(at, align, s, FontId::monospace(12.), p.dim);
    };
    for v in graduations([low, high], ticks as f64) {
        painter.hline(
            graph.x_range(),
            y(v),
            Stroke::new(
                1.,
                if v == 0. {
                    p.dim
                } else {
                    p.line.linear_multiply(0.65)
                },
            ),
        );
        label(
            pos2(graph.left() - 6., y(v)),
            Align2::RIGHT_CENTER,
            quantity(v, y_unit),
        );
    }
    let nx = (graph.width() / 76.).clamp(2., 16.);
    for v in graduations(bounds, nx as f64) {
        painter.vline(
            x(v),
            graph.y_range(),
            Stroke::new(1., p.line.linear_multiply(0.65)),
        );
        label(
            pos2(x(v), graph.bottom() + 4.),
            Align2::CENTER_TOP,
            if unit == "log Hz" {
                quantity(10_f64.powf(v), "Hz")
            } else {
                quantity(v, unit)
            },
        );
    }
    let mut vertices = Vec::new();
    for &(a, b) in points {
        if steps && let Some(last) = vertices.last() {
            let last: &Pos2 = last;
            vertices.push(pos2(x(a), last.y));
        }
        vertices.push(pos2(x(a), y(b)));
    }
    if vertices.len() == 1 {
        painter.circle_filled(vertices[0], 3., p.mint);
    }
    painter.add(Shape::line(vertices, Stroke::new(2., p.mint)));
    if let Some(v) = marker {
        painter.vline(x(v), graph.y_range(), Stroke::new(1.5, p.copper));
        if let Some(pair) = points.windows(2).find(|a| a[0].0 <= v && a[1].0 >= v) {
            let t = (v - pair[0].0) / (pair[1].0 - pair[0].0);
            painter.circle_filled(
                pos2(x(v), y(pair[0].1 + t * (pair[1].1 - pair[0].1))),
                4.,
                p.copper,
            );
        }
    }
    if let Some(at) = response.hover_pos().filter(|v| graph.contains(*v))
        && let Some(&(a, b)) = points
            .iter()
            .min_by(|a, b| (x(a.0) - at.x).abs().total_cmp(&(x(b.0) - at.x).abs()))
    {
        painter.vline(x(a), graph.y_range(), Stroke::new(1., p.dim));
        painter.hline(graph.x_range(), y(b), Stroke::new(1., p.dim));
        painter.circle_filled(pos2(x(a), y(b)), 3., p.ink);
        response.on_hover_text(format!(
            "{}    {}",
            if unit == "log Hz" {
                quantity(10_f64.powf(a), "Hz")
            } else {
                quantity(a, unit)
            },
            quantity(b, y_unit)
        ));
    }
}

#[test]
fn plot_ticks_keep_round_units_and_zero() {
    assert_eq!(graduations([0., 3750.], 4.), [0., 1000., 2000., 3000.]);
    assert_eq!(graduations([-0.5, 0.5], 4.), [-0.5, -0.25, 0., 0.25, 0.5]);
    assert!(graduations([1., 1.], 4.).is_empty());
}
