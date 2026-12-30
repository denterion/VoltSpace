use super::*;
use std::collections::VecDeque;
use voltspace_circuit::{Component, Wire};
use voltspace_components::Spec;
use voltspace_core::PhysicalState;
use voltspace_instruments::{current, voltage};
use voltspace_solver::analysis::Control;

struct DcJob {
    control: Control,
    worker: std::thread::JoinHandle<VsResult<SimulationResult>>,
    retry: bool,
}
#[derive(Default)]
struct Pending(Option<DcJob>);
impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(job) = &self.0 {
            job.control.cancel();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mode {
    Run,
    Pause,
    Stop,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Tool {
    Select,
    Move,
    Rotate,
    Wire,
    Probe,
    Delete,
    Node,
    Insert(usize),
}
impl Tool {
    pub fn label(self, t: Words) -> &'static str {
        match self {
            Self::Select => t.select,
            Self::Move => t.move_tool,
            Self::Rotate => t.rotate,
            Self::Wire => t.wire,
            Self::Probe => t.probe,
            Self::Delete => t.remove,
            Self::Node => t.node,
            Self::Insert(_) => t.place_part,
        }
    }
    pub fn paired(self) -> bool {
        matches!(self, Self::Wire | Self::Probe | Self::Insert(_))
    }
}
pub(super) struct Document {
    dc: Pending,
    pub storage: storage::State,
    pub practice: Option<school::Practice>,
    pub mount: mount::Mount,
    pub logic: digital::Analyzer,
    pub em: fields::Lab,
    pub heat: heat::Heat,
    pub visual: visual::Display,
    pub rack: bench::Rack,
    pub analysis: analysis::Workbench,
    pub library: std::sync::Arc<Vec<Spec>>,
    pub spatial: spatial::Space,
    pub session: Session,
    pub file: String,
    pub saved: Project,
    pub selected: Option<Object>,
    pub value: String,
    pub tag: String,
    pub mode: Mode,
    pub result: Option<VsResult<SimulationResult>>,
    pub canvas: Canvas,
    pub wire_preview: sheet::WirePreview,
    pub zoom: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub tool: Tool,
    pub first: Option<Object>,
    pub chain_wires: bool,
    pub probe: Option<[Object; 2]>,
    pub ends: [Object; 2],
    pub log: VecDeque<String>,
    pub error: Option<String>,
    pub elapsed: f64,
    pub samples: VecDeque<(f64, f64)>,
    pub sweep: Option<instruments::Sweep>,
}

impl Document {
    pub fn open(project: Project, file: String, t: Words) -> VsResult<Self> {
        Self::with_mode(project, file, t, Mode::Run)
    }

    pub(super) fn with_mode(
        project: Project,
        file: String,
        t: Words,
        mode: Mode,
    ) -> VsResult<Self> {
        let mut project = project;
        project.validate()?;
        project.set_sheet(project.schematic()?);
        let session = Session::new(project.clone())?;
        let initial = project.circuit.components.last().map(|c| c.id);
        let mut d = Self {
            dc: Pending::default(),
            library: std::sync::Arc::new(voltspace_components::builtins().to_vec()),
            spatial: spatial::Space::new(&project),
            result: None,
            ends: [project.circuit.nodes[0].id, project.simulation.ground],
            storage: Default::default(),
            practice: None,
            mount: Default::default(),
            logic: Default::default(),
            em: Default::default(),
            heat: heat::Heat::new(&project),
            session,
            file,
            saved: project,
            selected: None,
            value: String::new(),
            tag: String::new(),
            mode,
            canvas: Canvas::default(),
            wire_preview: Default::default(),
            zoom: 1.,
            yaw: 0.36,
            pitch: 0.88,
            tool: Tool::Select,
            first: None,
            chain_wires: false,
            probe: None,
            log: VecDeque::new(),
            error: None,
            elapsed: 0.,
            samples: VecDeque::new(),
            sweep: None,
            visual: Default::default(),
            rack: Default::default(),
            analysis: Default::default(),
        };
        if mode == Mode::Run {
            d.solve();
        }
        d.select(initial);
        d.baseline();
        d.note(if mode == Mode::Stop {
            t.stopped
        } else {
            t.ready
        });
        Ok(d)
    }
    pub fn multipart(&self) -> bool {
        matches!(self.tool,Tool::Insert(i) if self.library[i].pins.len()>2)
    }
    pub fn dirty(&self) -> bool {
        self.session.project() != &self.saved
            || self.extra_dirty()
            || self.practice.as_ref().is_some_and(|s| s.dirty())
    }
    pub fn note(&mut self, s: impl AsRef<str>) {
        if self.log.len() >= 128 {
            self.log.pop_front();
        }
        self.log
            .push_back(format!("{:7.2}   {}", self.elapsed, s.as_ref()));
    }
    pub fn report(&mut self, e: impl ToString) {
        let s = e.to_string();
        tracing::warn!(error=%s,"Action failed");
        self.note(&s);
        self.error = Some(s);
    }
    pub fn select(&mut self, id: Option<Object>) {
        if self.selected != id {
            self.sweep = None;
            self.samples.clear();
        }
        self.spatial.selection.clear();
        if let Some(key) = id
            && self
                .session
                .project()
                .circuit
                .components
                .iter()
                .any(|c| c.id == key)
        {
            self.spatial.selection.push(key);
        }
        self.selected = id;
        let p = self.session.project();
        self.tag = id
            .and_then(|id| {
                p.circuit
                    .nodes
                    .iter()
                    .find(|n| n.id == id)
                    .map(|n| n.name.clone())
                    .or_else(|| {
                        p.circuit
                            .components
                            .iter()
                            .find(|d| d.id == id)
                            .map(|d| d.name.clone())
                    })
                    .or_else(|| p.layout.sheet.as_ref()?.buses.get(&id).cloned())
            })
            .unwrap_or_default();
        self.value = self
            .component()
            .map(|c| c.parameter.value_si.to_string())
            .unwrap_or_default();
    }
    pub fn component(&self) -> Option<&Component> {
        self.session
            .project()
            .circuit
            .components
            .iter()
            .find(|c| Some(c.id) == self.selected)
    }
    pub fn readings(&self) -> Option<&SimulationResult> {
        self.result.as_ref()?.as_ref().ok()
    }
    pub fn state(&self, c: &Component) -> Option<PhysicalState> {
        if c.meter().is_some() {
            return None;
        }
        let s = self.readings()?;
        let mut state = voltspace_physics::dc_state(voltage(s, c.nodes())?, current(s, c.id)?);
        state.watts = s.branches.get(&c.id)?.iter().map(|p| p.watts).sum();
        Some(state)
    }
    pub fn diagnostic(&self, t: Words) -> Option<String> {
        if self.logic.active {
            return self
                .logic
                .result
                .as_ref()
                .and_then(|r| r.as_ref().err())
                .map(ToString::to_string);
        }
        if let Err(Error::Unsupported(list)) = self.session.project().circuit.require_native() {
            return Some(format!("{} · {}", t.no_dc, list));
        }
        match &self.result {
            Some(Err(Error::Singular)) => Some(t.singular.into()),
            Some(Err(Error::Floating(n))) => Some(format!("{} · {n}", t.floating_net)),
            Some(Err(Error::Short(n))) => Some(format!("{} · {n}", t.source_short)),
            Some(Err(Error::Conflict(n))) => Some(format!("{} · {n}", t.source_conflict)),
            Some(Err(Error::NoConvergence(n))) => Some(format!("{} · {n}", t.not_converged)),
            Some(Err(Error::Numerical)) => Some(t.numerical.into()),
            Some(Err(e)) => Some(e.to_string()),
            _ => None,
        }
    }
    pub fn computing(&self) -> bool {
        self.dc.0.is_some()
    }
    pub fn tick(&mut self, dt: f64) {
        if self.mode != Mode::Run {
            return;
        }
        if let Some(job) = &self.dc.0 {
            if !job.worker.is_finished() {
                return;
            }
            let job = self.dc.0.take().unwrap();
            if job.retry {
                self.solve();
                return;
            }
            self.result = Some(job.worker.join().unwrap_or(Err(Error::Numerical)));
        }
        self.thermal_tick(dt);
        if self.heat.active {
            self.elapsed = self.heat.model.time;
        } else {
            self.elapsed += dt;
        }
        if let Some(v) = self.component().and_then(|c| self.state(c))
            && self
                .samples
                .back()
                .is_none_or(|(time, _)| self.elapsed - time >= 0.05)
        {
            self.samples.push_back((self.elapsed, v.voltage));
        }
        while self
            .samples
            .front()
            .is_some_and(|(time, _)| self.elapsed - time > 10.)
        {
            self.samples.pop_front();
        }
    }
    pub fn playback_mode(&self) -> Mode {
        if self.logic.active {
            self.logic.playback()
        } else {
            self.mode
        }
    }
    pub fn simulate(&mut self, mode: Mode, t: Words) {
        if self.logic.active {
            self.logic.control(self.session.project(), mode);
            return;
        }
        if mode != Mode::Stop && self.session.project().circuit.require_native().is_err() {
            self.note(t.no_dc);
            return;
        }
        self.visual.field.data = None;
        self.mode = mode;
        if mode != Mode::Run {
            self.dc = Pending::default();
        }
        match mode {
            Mode::Run => {
                self.solve();
                self.note(t.running);
            }
            Mode::Pause => self.note(t.pause),
            Mode::Stop => {
                self.heat.reset();
                self.result = None;
                self.sweep = None;
                self.samples.clear();
                self.elapsed = 0.;
                self.note(t.stopped);
            }
        }
    }
    pub(super) fn solve(&mut self) {
        let p = self.session.project();
        if p.circuit.require_native().is_err() {
            self.mode = Mode::Stop;
            self.elapsed = 0.;
        }
        let circuit = &p.circuit;
        if self.mode == Mode::Run
            && !self.heat.active
            && (circuit.components.len() >= 32
                || circuit
                    .components
                    .iter()
                    .any(|d| matches!(d.definition, Shockley | Npn | Pnp)))
        {
            self.result = None;
            self.sweep = None;
            self.samples.clear();
            if let Some(old) = &mut self.dc.0 {
                old.control.cancel();
                old.retry = true;
                return;
            }
            let control = Control::default();
            let token = control.clone();
            let c = circuit.clone();
            let cfg = p.simulation;
            match std::thread::Builder::new()
                .name("voltspace-dc".into())
                .spawn(move || {
                    let _span = tracing::info_span!("dc", parts = c.components.len()).entered();
                    voltspace_solver::solve_controlled(&c, cfg, &token)
                }) {
                Ok(worker) => {
                    self.dc.0 = Some(DcJob {
                        control,
                        worker,
                        retry: false,
                    })
                }
                Err(e) => self.result = Some(Err(e.into())),
            }
            return;
        }
        self.dc = Pending::default();
        self.result = (self.mode == Mode::Run).then(|| {
            if self.heat.active {
                self.heat.model.operating(&p.circuit, p.simulation)
            } else {
                voltspace_solver::solve(&p.circuit, p.simulation)
            }
        });
        if self.readings().is_none() {
            self.samples.clear();
        }
        self.sweep = None;
    }
    pub fn set_tool(&mut self, tool: Tool) {
        self.wire_preview = Default::default();
        self.spatial.cancel();
        self.tool = tool;
        self.first = None;
        self.canvas.bends.clear();
        self.probe = None;
    }
    fn changed(&mut self, event: Event, t: Words) {
        self.wire_preview = Default::default();
        if let Some(pr) = &mut self.practice {
            pr.invalidate();
            pr.sync(self.session.project())
        }
        self.samples.clear();
        self.clear_snapshot();
        self.mount.invalidate();
        self.logic.invalidate();
        self.heat.sync(self.session.project());
        self.rack.invalidate();
        self.visual.field.data = None;
        self.visual.position = 0.;
        self.analysis.invalidate();
        self.error = None;
        self.solve();
        let p = self.session.project();
        for id in &mut self.ends {
            if !p.layout.positions.contains_key(id) {
                *id = p.simulation.ground;
            }
        }
        self.first = None;
        self.canvas.bends.clear();
        self.probe = self
            .probe
            .filter(|ids| ids.iter().all(|id| p.layout.positions.contains_key(id)));
        let selected = self.selected.filter(|id| {
            p.layout.positions.contains_key(id)
                || p.circuit.components.iter().any(|c| c.id == *id)
                || p.circuit.wires.iter().any(|w| w.id == *id)
        });
        let mut keep = self.spatial.selection.clone();
        keep.retain(|id| p.circuit.components.iter().any(|c| c.id == *id));
        self.spatial.cancel();
        self.select(selected);
        if !keep.is_empty() {
            self.spatial.selection = keep;
        }
        self.note(match event {
            Event::Edited => t.applied,
            Event::Undone => t.undo,
            Event::Redone => t.redo,
        });
        if let Some(e) = self.diagnostic(t) {
            self.note(e);
        }
    }
    pub fn edit(&mut self, command: Command, t: Words) -> bool {
        match self.session.execute(command) {
            Ok(event) => {
                self.changed(event, t);
                true
            }
            Err(error) => {
                self.report(match error {
                    Error::InvalidValue(_) => t.error_value.to_owned(),
                    _ => format!("{} · {error}", t.invalid),
                });
                false
            }
        }
    }
    pub fn history(&mut self, redo: bool, t: Words) {
        if let Some(e) = if redo {
            self.session.redo()
        } else {
            self.session.undo()
        } {
            self.changed(e, t);
        }
    }
    pub fn reset(&mut self) {
        self.spatial.target = spatial::Space::new(self.session.project()).target;
        self.spatial.zoom = 1.;
        self.zoom = 1.;
        self.canvas = Canvas::default();
        self.canvas.request_fit = true;
        self.yaw = 0.36;
        self.pitch = 0.88;
        self.set_tool(Tool::Select);
    }
    pub(super) fn name(&self, prefix: &str) -> String {
        let circuit = &self.session.project().circuit;
        (1..)
            .map(|i| format!("{prefix}{i}"))
            .find(|s| {
                !circuit
                    .components
                    .iter()
                    .any(|c| s.eq_ignore_ascii_case(&c.name))
                    && !circuit
                        .nodes
                        .iter()
                        .any(|n| s.eq_ignore_ascii_case(&n.name))
            })
            .unwrap()
    }
    pub fn add_node(&mut self, at: [f32; 3], t: Words) {
        let id = Object::new_v4();
        if self.edit(
            Command::AddNode(
                ElectricalNode {
                    id,
                    name: self.name("N"),
                },
                at,
            ),
            t,
        ) {
            self.ends[0] = id;
            self.select(Some(id));
            self.set_tool(Tool::Select);
        }
    }
    pub fn insert(&mut self, kind: usize, t: Words) {
        if self.ends[0] == self.ends[1] {
            return;
        }
        let (cmd, id) = if kind == WIRE {
            let id = Object::new_v4();
            (
                Command::Connect(Wire {
                    id,
                    nodes: self.ends,
                }),
                id,
            )
        } else {
            let Some(spec) = self.library.get(kind) else {
                return;
            };
            if spec.pins.len() != 2 {
                return;
            }
            let c = voltspace_components::instantiate(
                spec,
                self.name(&spec.prefix),
                self.ends.to_vec(),
            );
            let id = c.id;
            (Command::Insert(c), id)
        };
        if self.edit(cmd, t) {
            self.select(Some(id));
            self.set_tool(Tool::Select);
        }
    }
    pub fn remove(&mut self, id: Object, t: Words) {
        let p = self.session.project();
        if p.simulation.ground == id
            || p.circuit.wires.iter().any(|w| w.nodes.contains(&id))
            || p.circuit
                .components
                .iter()
                .any(|c| c.all_nodes().any(|n| n == id))
        {
            self.report(t.disconnected);
        } else if self.spatial.selection.len() > 1 && self.spatial.selection.contains(&id) {
            let mut p = self.session.project().clone();
            scene::remove(&mut p, &self.spatial.selection);
            self.edit(Command::Replace(p), t);
        } else {
            self.edit(Command::Remove(id), t);
        }
    }
    pub fn rotate(&mut self, t: Words) {
        if (self.spatial.selection.len() > 1
            || self.component().is_some_and(|c| c.terminals.len() > 2))
            && let Some(center) = self.pivot()
        {
            let mut p = self.session.project().clone();
            scene::transform(&mut p, &self.spatial.selection, |[x, y, z]| {
                [center.x + center.y - y, center.y + x - center.x, z]
            });
            self.edit(Command::Replace(p), t);
        } else if let Some(c) = self.component() {
            let p = &self.session.project().layout.positions;
            let ids = c.nodes();
            let [a, b] = ids.map(|i| p[&i]);
            let (x, y) = ((a[0] + b[0]) / 2., (a[1] + b[1]) / 2.);
            self.edit(
                Command::MovePair(ids.map(|i| {
                    let v = p[&i];
                    (i, [x + y - v[1], y + v[0] - x, v[2]])
                })),
                t,
            );
        }
    }
    pub fn hit(&mut self, id: Object, t: Words) {
        if self.tool.paired() {
            if !self.session.project().layout.positions.contains_key(&id) {
                return;
            }
            if self.tool == Tool::Wire {
                self.plan_wire(id, t);
                self.wire_hit(id, t);
                if self.first.is_none() {
                    self.set_tool(Tool::Select);
                }
                return;
            }
            if let Some(a) = self.first {
                if a == id {
                    return;
                }
                self.ends = [a, id];
                self.first = None;
                match self.tool {
                    Tool::Probe => {
                        self.probe = Some(self.ends);
                        self.select(Some(id));
                    }
                    Tool::Insert(k) => self.insert(k, t),
                    _ => unreachable!(),
                }
            } else {
                self.first = Some(id);
                self.probe = None;
            }
        } else {
            self.select(Some(id));
            match self.tool {
                Tool::Delete => self.remove(id, t),
                Tool::Rotate => self.rotate_sheet(t),
                _ => {}
            }
        }
    }
}
