//! Dedicated SI-coordinate laboratory, independent from editor display units.
use super::*;
use std::f64::consts::{PI, TAU};
use voltspace_physics::em::{Grid, *};
mod draw;
const HALF: f64 = 0.1;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Charge,
    Plates,
    Wire,
    Loop,
    Coil,
    Phi,
    Az,
}
use Kind::*;
impl Kind {
    fn electric(self) -> bool {
        matches!(self, Charge | Plates | Phi)
    }
    fn square(self) -> bool {
        matches!(self, Phi | Az)
    }
    fn xy(self) -> bool {
        matches!(self, Wire | Phi | Az)
    }
    fn unit(self) -> &'static str {
        if self.electric() { "V/m" } else { "T" }
    }
    fn title(self, en: bool) -> &'static str {
        match (self, en) {
            (Charge, false) => "Заряд",
            (Charge, true) => "Charge",
            (Plates, false) => "Пластины",
            (Plates, true) => "Plates",
            (Wire, false) => "Провод",
            (Wire, true) => "Wire",
            (Loop, false) => "Виток",
            (Loop, true) => "Loop",
            (Coil, false) => "Соленоид",
            (Coil, true) => "Solenoid",
            (Phi, _) => "φ · ρ",
            (Az, _) => "Az · Jz",
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
struct Setup {
    kind: Kind,
    radius: f64,
    length: f64,
    turns: u32,
    relative: f64,
    offset: f64,
    n: usize,
}
struct Section {
    key: Setup,
    samples: Vec<Option<V>>,
    reference: f64,
    grid: Option<(Grid, f64)>,
}
impl Setup {
    fn source(self) -> Source {
        let center = V::zeros();
        match self.kind {
            Charge => Source::Charge {
                at: center,
                coulomb: 1e-9,
            },
            Plates => Source::Plates {
                center,
                gap: self.length,
                volts: 1.,
            },
            Wire => Source::Wire {
                at: center,
                axis: V::z(),
                amps: 1.,
            },
            Loop => Source::Loop {
                center,
                radius: self.radius,
                amps: 1.,
            },
            Coil => Source::Solenoid {
                center,
                radius: self.radius,
                length: self.length,
                turns: self.turns,
                amps: 1.,
            },
            _ => unreachable!("Poisson uses a mesh"),
        }
    }
    fn medium(self) -> Medium {
        if self.kind.electric() {
            Medium {
                eps_r: self.relative,
                mu_r: 1.,
            }
        } else {
            Medium {
                eps_r: 1.,
                mu_r: self.relative,
            }
        }
    }
    fn position(self, [x, y]: [f64; 2]) -> V {
        if self.kind.xy() {
            V::new(x, y, self.offset)
        } else {
            V::new(x, self.offset, y)
        }
    }
    fn analytical(self, pt: [f64; 2]) -> VsResult<V> {
        let f = self.source().at(self.position(pt), self.medium())?;
        Ok(if self.kind.electric() { f.e } else { f.b })
    }
    fn grid(self, n: usize) -> VsResult<Grid> {
        let p = Square::sample(
            n,
            2. * HALF,
            self.medium(),
            |_, _| 0.,
            |x, y| {
                let unit = if self.kind == Phi { 1e-9 } else { 1. };
                unit * (PI * x / (2. * HALF)).sin() * (PI * y / (2. * HALF)).sin()
            },
        )?;
        if self.kind == Phi {
            Electrostatic.solve(&p)
        } else {
            Magnetostatic.solve(&p)
        }
    }
    fn build(self) -> VsResult<Section> {
        let n = self.n;
        let grid = if self.kind.square() {
            let fine = self.grid(n)?;
            let estimate = fine.fine_error(&self.grid(n / 2)?)?;
            Some((fine, estimate))
        } else {
            None
        };
        let mut samples = Vec::new();
        let mut values = vec![];
        for j in 0..=n {
            for i in 0..=n {
                let v = if let Some((g, _)) = &grid {
                    if self.kind == Phi {
                        Electrostatic.electric(g, i, j)
                    } else {
                        Magnetostatic.magnetic(g, i, j)
                    }
                } else {
                    self.analytical([i, j].map(|i| (2. * i as f64 / n as f64 - 1.) * HALF))
                }
                .ok();
                if let Some(v) = v {
                    values.push(v.norm())
                }
                samples.push(v);
            }
        }
        if values.is_empty() {
            return Err(Error::Invalid("empty field"));
        }
        values.sort_by(f64::total_cmp);
        let reference = values[values.len() * 95 / 100].max(f64::MIN_POSITIVE);
        Ok(Section {
            key: self,
            samples,
            reference,
            grid,
        })
    }
}
impl Section {
    fn node(&self, i: usize, j: usize) -> Option<V> {
        self.samples[j * (self.key.n + 1) + i]
    }
    fn interpolate(&self, p: [f64; 2]) -> Option<V> {
        let n = self.key.n;
        let [x, y] = p.map(|x| (x / HALF + 1.) * 0.5 * n as f64);
        if x < 0. || y < 0. || x > n as f64 || y > n as f64 {
            return None;
        }
        let (i, j) = ((x as usize).min(n - 1), (y as usize).min(n - 1));
        let (a, b) = (x - i as f64, y - j as f64);
        let mut v = V::zeros();
        for (u, w) in [(i, 1. - a), (i + 1, a)] {
            for (k, t) in [(j, 1. - b), (j + 1, b)] {
                if w * t > 0. {
                    v += self.node(u, k)? * (w * t);
                }
            }
        }
        Some(v)
    }
    fn probe(&self, p: [f64; 2]) -> Option<V> {
        if self.grid.is_some() {
            self.interpolate(p)
        } else {
            self.key.analytical(p).ok()
        }
    }
}
pub(super) struct Lab {
    pub open: bool,
    key: Setup,
    cache: Option<VsResult<Section>>,
    drive: f64,
    probes: [[f64; 2]; 2],
    active: usize,
    vectors: bool,
    lines: bool,
    map: bool,
    iso: bool,
    level: f64,
    angle: f32,
    mode: usize,
    phase: f64,
    running: bool,
    hz: f64,
    port: Option<Object>,
    core: Core,
    secondary: u32,
}
impl Default for Lab {
    fn default() -> Self {
        Self {
            open: false,
            key: Setup {
                kind: Loop,
                radius: 0.045,
                length: 0.08,
                turns: 12,
                relative: 1.,
                offset: 0.,
                n: 40,
            },
            cache: None,
            drive: 1.,
            probes: [[0., 0.018], [0.06, 0.038]],
            active: 0,
            vectors: true,
            lines: true,
            map: true,
            iso: false,
            level: 0.55,
            angle: 0.32,
            mode: 0,
            phase: 0.,
            running: false,
            hz: 50.,
            port: None,
            core: Core {
                area_m2: 0.0001,
                path_m: 0.1,
                gap_m: 0.001,
                mu_r: 1000.,
            },
            secondary: 6,
        }
    }
}
impl Lab {
    pub fn recording(&self) -> bool {
        self.open && self.mode == 3
    }
}
impl Editor {
    pub fn loop_surface(&mut self) {
        self.field_window();
        let lab = &mut self.doc_mut().em;
        lab.key.kind = Loop;
        lab.key.offset = 0.;
        lab.iso = true;
    }
    pub fn field_window(&mut self) {
        self.doc_mut().em.open = true;
    }
}
impl Document {
    pub fn em_window(&mut self, ctx: &Context, en: bool) {
        if !self.em.open {
            return;
        }
        let mut open = true;
        let tr = |ru, english| if en { english } else { ru };
        Window::new(tr(
            "Электромагнитное поле · СИ",
            "Electromagnetic field · SI",
        ))
        .open(&mut open)
        .default_pos(pos2(190., 80.))
        .default_size(vec2(780., 510.))
        .min_width(580.)
        .show(ctx, |ui| {
            let lab = &mut self.em;
            ui.horizontal_wrapped(|ui| {
                for k in [Charge, Plates, Wire, Loop, Coil, Phi, Az] {
                    if ui
                        .selectable_label(lab.key.kind == k, k.title(en))
                        .clicked()
                    {
                        lab.key.kind = k;
                        lab.key.offset = 0.;
                        lab.iso = false;
                        lab.drive = 1.;
                        lab.mode = 0;
                        lab.phase = 0.;
                    }
                }
            });
            ui.separator();
            let mut rendered = None;
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(245.);
                    ScrollArea::vertical()
                        .max_height(ui.available_height())
                        .show(ui, |ui| {
                            rendered = self.field_controls(ui, en);
                        });
                });
                ui.separator();
                if let Some(drive) = rendered {
                    self.em.draw(ui, drive, en);
                }
            });
        });
        self.em.open = open;
    }

    fn field_controls(&mut self, ui: &mut Ui, en: bool) -> Option<f64> {
        let ctx = ui.ctx().clone();
        let tr = |ru, english| if en { english } else { ru };
        let lab = &mut self.em;
        let components = &self.session.project().circuit.components;
        let mut selected = lab.port.or(self.selected);
        let state = self.result.as_ref().and_then(|r| r.as_ref().ok());
        let record = &self.rack.record;
        let span = self.rack.span;
        let k = lab.key.kind;
        let can_iso = matches!(k, Charge | Loop | Coil | Wire);
        ui.horizontal_wrapped(|ui| {
            for (i, s) in [tr("Задано", "Manual"), "sin", "DC", "t · MNA"]
                .iter()
                .enumerate()
            {
                if i >= 2 && (k.square() || k == Charge || i == 3 && self.heat.active) {
                    continue;
                }
                if ui.selectable_label(lab.mode == i, *s).clicked() {
                    lab.mode = i;
                    lab.phase = 0.;
                    lab.running = i == 1 || i == 3;
                }
            }
        });
        if lab.mode == 3 && self.heat.active {
            lab.mode = 2;
        }
        let mut drive = lab.drive;
        let mut port_state = state;
        let mut previous = None;
        if lab.mode == 1 || lab.mode == 3 {
            if lab.running
                && (lab.mode != 3 || self.mode == Mode::Run)
                && ctx.current_pass_index() == 0
            {
                lab.phase = (lab.phase + ctx.input(|i| i.stable_dt.min(0.1)) as f64 / 6.) % 1.;
                ctx.request_repaint();
            }
            ui.horizontal(|ui| {
                ui.checkbox(&mut lab.running, tr("Ход", "Play"));
                if ui
                    .add(Slider::new(&mut lab.phase, 0.0..=1.).show_value(false))
                    .changed()
                {
                    lab.running = false;
                }
            });
            if lab.mode == 1 {
                ui.add(DragValue::new(&mut lab.hz).range(0.001..=1e6).suffix(" Hz"));
                drive *= (TAU * lab.phase).sin();
                ui.label(format!("t = {}", quantity(lab.phase / lab.hz, "s")));
            } else {
                port_state = None;
                match record {
                    Some(Ok(cap)) => {
                        let j = cap
                            .frames
                            .partition_point(|s| s.time <= span * lab.phase)
                            .saturating_sub(1);
                        if let Some(frame) = cap.frames.get(j) {
                            ui.label(format!("t = {}", quantity(frame.time, "s")));
                            port_state = Some(&frame.state);
                            if j > 0 {
                                let a = &cap.frames[j - 1];
                                previous = Some((&a.state, frame.time - a.time));
                            }
                        }
                    }
                    Some(Err(e)) => {
                        ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                    }
                    None => {
                        ui.weak(tr("Ожидание записи · F5", "Waiting for record · F5"));
                    }
                }
            }
        }
        if lab.mode < 2 {
            let unit = match k {
                Charge => "nC",
                Plates => "V",
                Phi => "nC/m³",
                Az => "A/m²",
                _ => "A",
            };
            ui.horizontal(|ui| {
                ui.label(if lab.mode == 1 {
                    tr("Амплитуда", "Peak")
                } else {
                    tr("Источник", "Source")
                });
                if ui
                    .add(
                        DragValue::new(&mut lab.drive)
                            .speed(0.01)
                            .range(-1e6..=1e6)
                            .suffix(format!(" {unit}")),
                    )
                    .changed()
                {
                    drive = lab.drive
                        * if lab.mode == 1 {
                            (TAU * lab.phase).sin()
                        } else {
                            1.
                        };
                }
            });
        } else {
            ComboBox::from_id_salt("em-port")
                .selected_text(
                    components
                        .iter()
                        .find(|c| Some(c.id) == selected)
                        .map_or(tr("Ветвь", "Branch"), |c| &c.name),
                )
                .show_ui(ui, |ui| {
                    for c in components {
                        ui.selectable_value(&mut selected, Some(c.id), &c.name);
                    }
                });
            lab.port = selected;
            drive = match selected.and_then(|id| Port::read(port_state?, id, 0).ok()) {
                Some(port) => {
                    if k == Plates {
                        port.volts
                    } else {
                        port.amps
                    }
                }
                None => f64::NAN,
            };
            if drive.is_finite() {
                ui.label(format!(
                    "MNA · {}",
                    quantity(drive, if k == Plates { "V" } else { "A" })
                ));
            }
        }
        ui.separator();
        if matches!(k, Loop | Coil) {
            ui.add(Slider::new(&mut lab.key.radius, 0.01..=0.085).text("R · m"));
        }
        if matches!(k, Coil | Plates) {
            ui.add(Slider::new(&mut lab.key.length, 0.01..=0.16).text("L · m"));
        }
        if k == Coil {
            ui.add(Slider::new(&mut lab.key.turns, 1..=48).text("N"));
        }
        if k != Plates {
            ui.add(
                DragValue::new(&mut lab.key.relative)
                    .range(0.1..=1e5)
                    .prefix(if k.electric() { "εr  " } else { "μr  " }),
            );
        }
        if k.square() {
            ui.weak(tr(
                "Граница 0 · sin(πx/L) sin(πy/L)",
                "Boundary 0 · sin(πx/L) sin(πy/L)",
            ));
        }
        ui.horizontal(|ui| {
            ui.label(tr("Сетка", "Grid"));
            for n in [24, 40, 64] {
                ui.selectable_value(&mut lab.key.n, n, n.to_string());
            }
        });
        if can_iso
            && ui
                .checkbox(&mut lab.iso, tr("Изоповерхность", "Isosurface"))
                .changed()
        {
            lab.key.offset = 0.;
        }
        if lab.iso {
            ui.add(Slider::new(&mut lab.level, 0.05..=1.5).text("× P95"));
            ui.add(Slider::new(&mut lab.angle, -1.5..=1.5).text("rad"));
        } else {
            if matches!(k, Charge | Loop | Coil) {
                ui.add(Slider::new(&mut lab.key.offset, -0.09..=0.09).text("Y · m"));
            }
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut lab.map, tr("Карта", "Map"));
                ui.checkbox(&mut lab.vectors, tr("Векторы", "Vectors"));
                ui.checkbox(&mut lab.lines, tr("Линии", "Lines"));
            });
        }
        if !drive.is_finite() {
            ui.weak(tr("Нет результата ветви", "No branch solution"));
            return None;
        }
        if !matches!(&lab.cache, Some(Ok(s)) if s.key == lab.key) {
            lab.cache = Some(lab.key.build());
        }
        let section = match lab.cache.as_ref().unwrap() {
            Ok(s) => s,
            Err(e) => {
                ui.label(e.to_string());
                return None;
            }
        };
        if let Some((g, error)) = &section.grid {
            ui.label(format!(
                "SOR {}  r={:.1e}",
                g.iterations, g.relative_residual
            ));
            ui.label(format!(
                "≈ Δ{} {}",
                if k == Phi { "φ" } else { "Az" },
                quantity(error * drive.abs(), if k == Phi { "V" } else { "T·m" })
            ));
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(tr("Зонд · м", "Probe · m"));
            ui.selectable_value(&mut lab.active, 0, "A");
            ui.selectable_value(&mut lab.active, 1, "B");
        });
        ui.horizontal(|ui| {
            for (v, axis) in lab.probes[lab.active]
                .iter_mut()
                .zip(["X", if k.xy() { "Y" } else { "Z" }])
            {
                ui.add(
                    DragValue::new(v)
                        .speed(0.001)
                        .range(-HALF..=HALF)
                        .prefix(format!("{axis} ")),
                );
            }
        });
        if let Some(v) = section.probe(lab.probes[lab.active]) {
            let v = v * drive;
            if let Some(other) = section.probe(lab.probes[1 - lab.active]) {
                ui.label(format!(
                    "|A − B|  {}",
                    quantity((v - other * drive).norm(), k.unit())
                ));
            }
            ui.strong(format!(
                "|{}|  {}",
                if k.electric() { "E" } else { "B" },
                quantity(v.norm(), k.unit())
            ));
            for (axis, x) in ["X", "Y", "Z"].iter().zip(v.iter()) {
                ui.monospace(format!("{axis}  {}", quantity(*x, k.unit())));
            }
        } else {
            ui.weak(tr("Точка вне модели", "Undefined at probe"));
        }
        if k == Coil {
            ui.collapsing(
                tr("Отдельный магнитопровод", "Separate magnetic core"),
                |ui| {
                    ui.add(
                        DragValue::new(&mut lab.core.mu_r)
                            .range(1.0..=1e5)
                            .prefix("μr "),
                    );
                    ui.add(
                        DragValue::new(&mut lab.core.gap_m)
                            .speed(0.0001)
                            .range(0.0..=0.1)
                            .prefix("g ")
                            .suffix(" m"),
                    );
                    ui.add(
                        DragValue::new(&mut lab.secondary)
                            .range(1..=10000)
                            .prefix("N₂ "),
                    );
                    ui.label("ℓ 0.1 m · S 1 cm² · k 1");
                    if let Ok(t) = lab.core.windings(lab.key.turns, lab.secondary, 1.) {
                        let [a, b, m] = t.inductances();
                        for (key, v) in [("L₁", a), ("L₂", b), ("M", m)] {
                            ui.label(format!("{key} {}", quantity(v, "H")));
                        }
                        if let Ok(b) = lab.core.induction(drive * lab.key.turns as f64) {
                            ui.label(format!("B {}", quantity(b, "T")));
                        }
                        let emf = match lab.mode {
                            1 => Some(-m * lab.drive * TAU * lab.hz * (lab.phase * TAU).cos()),
                            3 => previous.and_then(|(s, dt)| {
                                induced_emf(
                                    m * Port::read(s, selected?, 0).ok()?.amps,
                                    m * drive,
                                    dt,
                                )
                                .ok()
                            }),
                            _ => Some(0.),
                        };
                        if let Some(e) = emf {
                            ui.label(format!("ε₂ {}", quantity(e, "V")));
                        }
                    }
                },
            );
        }

        Some(drive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sections_and_probe() {
        for kind in [Charge, Plates, Wire, Loop, Coil, Phi, Az] {
            let key = Setup {
                kind,
                ..Lab::default().key
            };
            let before = std::time::Instant::now();
            let s = key.build().unwrap();
            println!(
                "{} 40 intervals CPU {:?}",
                kind.title(true),
                before.elapsed()
            );
            let v = s.probe([0.025, 0.015]).unwrap();
            assert!(s.reference > 0. && v.norm() > 0.);
            if kind == Wire {
                assert!(s.probe([0.; 2]).is_none())
            }
            if kind == Phi {
                assert!(v.x > 0. && v.y > 0.)
            }
            if kind == Az {
                assert!(v.x < 0. && v.y > 0.)
            }
        }
    }
    #[test]
    fn mna_flux_and_return_voltage() {
        let p = voltspace_labs::divider().unwrap();
        let c = &p.circuit;
        let id = c
            .components
            .iter()
            .find(|x| x.definition == VoltageSource)
            .unwrap()
            .id;
        let state = voltspace_solver::solve(c, p.simulation).unwrap();
        let source = Port::read(&state, id, 0).unwrap();
        let field = Source::Loop {
            radius: 0.01,
            center: V::zeros(),
            amps: source.amps,
        };
        let flux = linkage(&[field], Medium::VACUUM, &[(V::zeros(), V::z() * 1e-6)], 50).unwrap();
        let emf = induced_emf(0., flux, 1e-6).unwrap();
        let driven = drive(c, p.simulation, id, emf).unwrap();
        let response = Port::read(&driven, id, 0).unwrap();
        assert!((response.volts - emf).abs() < 1e-12 && emf > 0.);
        assert!((response.amps - emf * source.amps / source.volts).abs() < 1e-12);
        assert_eq!(source.volts, 9.);
        assert!(Port::read(&state, id, 1).is_err());
    }
}
