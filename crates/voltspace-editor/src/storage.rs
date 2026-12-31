//! Desktop resources are data, never code. History is separate from live solver output.
mod recovery;
use super::*;
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    time::{Duration, Instant},
};
use voltspace_labs::school::Workbook;
use voltspace_physics::thermal::Profile;
use voltspace_project::archive::{self, Bundle};
const INDEX: &str = "voltspace-recent.json";
const SESSION: &str = "voltspace-tabs.json";
const AUTO: &str = ".voltspace-recovery-";
const INVALID: Error = Error::Invalid("project resources");
type Pack = Bundle<Workspace, Records>;
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    probes: Option<mount::Probes>,
    plan: analysis::Plan,
    span: f64,
    hz: f64,
    ambient: f64,
    thermal: bool,
    suppress_dc: bool,
    profiles: BTreeMap<Object, Profile>,
    links: Vec<(Object, Object, f64)>,
    digital: voltspace_solver::digital::Settings,
    logic: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Workspace {
    prefs: Preferences,
    selected: Option<Object>,
    zoom: f32,
    zoom_3d: f32,
    workbook: Option<Workbook>,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Records {
    analysis: Vec<[f64; 3]>,
    // These fields are displayed only in the archive inspector.
    volts: BTreeMap<Object, f64>,
    amperes: BTreeMap<Object, f64>,
    temperature: BTreeMap<Object, f64>,
    trace: Vec<(f64, f64)>,
    component: Option<Object>,
    reference: Vec<(f64, f64)>,
}
fn valid_trace(rows: &[(f64, f64)]) -> bool {
    rows.len() <= 16384
        && rows
            .iter()
            .all(|(x, y)| x.is_finite() && x.abs() <= 1e15 && y.is_finite() && y.abs() <= 1e25)
        && rows.windows(2).all(|w| w[0].0 < w[1].0)
}
fn validate(p: &Project, s: &Workspace, r: &Records) -> VsResult<()> {
    let component = |id: &Object| p.circuit.components.iter().any(|d| d.id == *id);
    let node = |id: &Object| p.layout.positions.contains_key(id);
    let a = &s.prefs;
    if let Some(probes) = a.probes {
        let board = p.layout.board.as_ref().ok_or(INVALID)?;
        if probes
            .points
            .iter()
            .any(|&point| board.group(point).is_none())
        {
            return Err(INVALID);
        }
    }
    a.plan.validate(p, &r.analysis)?;
    let logic = &a.digital;
    if !(1e-8..=100.).contains(&a.span)
        || !(1e-3..=1e7).contains(&a.hz)
        || !(-100.0..=200.).contains(&a.ambient)
        || !(0.0..=1000.).contains(&s.zoom)
        || !(0.0001..=1000.).contains(&s.zoom_3d)
        || !(1..=1_000_000_000_000).contains(&logic.stop_ns)
        || logic.delay_ns > 1_000_000_000
        || logic
            .delays
            .iter()
            .any(|(id, t)| !component(id) || *t > 1_000_000_000)
        || logic.stimuli.len() > 16384
        || logic
            .stimuli
            .iter()
            .any(|v| !node(&v.node) || v.ns > logic.stop_ns)
        || !valid_trace(&r.trace)
        || !valid_trace(&r.reference)
        || !r.volts.keys().all(node)
        || !r.amperes.keys().all(component)
        || !r.temperature.keys().all(component)
        || r.component.is_some_and(|id| !component(&id))
        || s.selected.is_some_and(|id| {
            !component(&id) && !node(&id) && !p.circuit.wires.iter().any(|w| w.id == id)
        })
        || r.volts
            .values()
            .chain(r.amperes.values())
            .chain(r.temperature.values())
            .any(|n| !n.is_finite())
    {
        return Err(INVALID);
    }
    let expected = voltspace_physics::thermal::Experiment::new(&p.circuit, a.ambient);
    if expected.parts.keys().ne(a.profiles.keys()) || a.links.len() > 4096 {
        return Err(INVALID);
    }
    let mut seen = std::collections::BTreeSet::new();
    for &(x, y, g) in &a.links {
        if x >= y
            || !seen.insert((x, y))
            || !a.profiles.contains_key(&x)
            || !a.profiles.contains_key(&y)
            || !(0.0..=2.).contains(&g)
        {
            return Err(INVALID);
        }
    }
    for b in a.profiles.values() {
        if ![b.capacity, b.resistance]
            .iter()
            .all(|v| (1e-5..=1e6).contains(v))
            || !(-0.02..=0.02).contains(&b.slope)
            || b.block.is_some_and(|(dims, k)| {
                !(0.01..=20.).contains(&k) || !dims.iter().all(|x| (1e-9..=100.).contains(x))
            })
            || [b.max_c, b.open_c]
                .into_iter()
                .flatten()
                .any(|n| !(-100.0..=2000.).contains(&n))
            || b.overload_seconds
                .is_some_and(|s| !(0.02..=1e5).contains(&s))
        {
            return Err(INVALID);
        }
    }
    if let Some(book) = &s.workbook {
        if archive::migrate(book.project.clone())? != archive::migrate(p.clone())? {
            return Err(INVALID);
        }
        Workbook::decode(&serde_json::to_vec(book).map_err(|e| Error::Json(e.to_string()))?)?;
    }
    Ok(())
}
pub(super) struct State {
    saved: Option<Preferences>,
    records: Records,
    reference_changed: bool,
    recovery: PathBuf,
    pub inspector: bool,
    restored: bool,
    local: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            saved: None,
            records: Records::default(),
            reference_changed: false,
            recovery: format!("{AUTO}{}.voltspace", Object::new_v4()).into(),
            inspector: false,
            restored: false,
            local: false,
        }
    }
}
impl Document {
    fn prefs(&self) -> Preferences {
        let m = &self.heat.model;
        let c = &self.session.project().circuit;
        let mut digital = self.logic.settings.clone();
        digital.stimuli.retain(|v| {
            v.ns <= digital.stop_ns
                && self
                    .session
                    .project()
                    .layout
                    .positions
                    .contains_key(&v.node)
        });
        digital
            .delays
            .retain(|id, _| c.components.iter().any(|d| d.id == *id));
        Preferences {
            probes: self
                .session
                .project()
                .layout
                .board
                .as_ref()
                .and_then(|_| self.mount.probes()),
            plan: self.analysis.plan(self.session.project()),
            span: self.rack.span,
            hz: self.rack.ac_hz,
            ambient: m.ambient,
            thermal: self.heat.active,
            suppress_dc: m.suppress_dc,
            profiles: m
                .parts
                .iter()
                .map(|(i, b)| (*i, b.profile.clone()))
                .collect(),
            links: m.links.iter().map(|(&(a, b), &k)| (a, b, k)).collect(),
            digital,
            logic: self.logic.active,
        }
    }
    pub fn baseline(&mut self) {
        self.storage.saved = Some(self.prefs())
    }
    pub fn extra_dirty(&self) -> bool {
        self.storage.restored
            || self.storage.reference_changed
            || self
                .storage
                .saved
                .as_ref()
                .is_some_and(|s| *s != self.prefs())
    }
    pub fn clear_snapshot(&mut self) {
        let reference = std::mem::take(&mut self.storage.records.reference);
        self.storage.records = Records {
            reference,
            ..Default::default()
        };
    }
    fn bundle(&self) -> VsResult<Pack> {
        let project = self.session.project().clone();
        let session = Workspace {
            prefs: self.prefs(),
            selected: self.selected,
            zoom: self.canvas.zoom,
            zoom_3d: self.zoom,
            workbook: self.practice.as_ref().map(|pr| pr.book.clone()),
        };
        let mut results = self.storage.records.clone();
        results.analysis = self.analysis.points();
        if let Some(data) = self.readings() {
            results.volts = data
                .volts
                .iter()
                .filter(|(id, _)| project.layout.positions.contains_key(id))
                .map(|(id, v)| (*id, *v))
                .collect();
            results.amperes = data
                .amperes
                .iter()
                .filter(|(id, _)| project.circuit.components.iter().any(|d| d.id == **id))
                .map(|(id, v)| (*id, *v))
                .collect();
        }
        if self.heat.active {
            results.temperature = self
                .heat
                .model
                .parts
                .iter()
                .map(|(id, b)| (*id, b.mean()))
                .collect()
        }
        if !self.samples.is_empty() {
            results.trace = self.samples.iter().copied().collect();
            results.component = self.component().map(|d| d.id);
        }
        validate(&project, &session, &results)?;
        Ok(Pack {
            project,
            session,
            results,
        })
    }
    fn unpack(pack: Pack, file: String, t: Words) -> VsResult<Self> {
        let Pack {
            project,
            session,
            results,
        } = pack;
        validate(&project, &session, &results)?;
        let mut d = Self::with_mode(project, file, t, Mode::Stop)?;
        let a = session.prefs;
        d.analysis.restore(a.plan, results.analysis.clone());
        if let Some(probes) = a.probes {
            d.mount.restore_probes(probes);
        }
        d.rack.span = a.span;
        d.rack.ac_hz = a.hz;
        d.heat.model.ambient = a.ambient;
        d.heat.active = a.thermal;
        d.heat.model.suppress_dc = a.suppress_dc;
        for (id, profile) in a.profiles {
            d.heat.model.parts.get_mut(&id).ok_or(INVALID)?.profile = profile
        }
        d.heat.model.links = a.links.into_iter().map(|(x, y, k)| ((x, y), k)).collect();
        d.heat.reset();
        d.logic.settings = a.digital;
        d.logic.active = a.logic;
        d.canvas.zoom = session.zoom;
        d.zoom = session.zoom_3d;
        d.select(session.selected);
        d.storage.records = results;
        if let Some(mut book) = session.workbook {
            book.project = d.session.project().clone();
            d.practice = Some(school::Practice::restored(book)?)
        }
        d.baseline();
        Ok(d)
    }
    fn checkpoint(&self) -> VsResult<()> {
        let pack = self.bundle()?;
        let bytes = pack.encode()?;
        Pack::decode(&bytes)?;
        write_atomic(&self.storage.recovery, &bytes)
    }
    pub fn clear_recovery(&mut self) {
        if let Err(e) = fs::remove_file(&self.storage.recovery)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            self.report(e)
        }
    }
    pub fn save_pack(&mut self, path: &Path) -> VsResult<()> {
        let pack = self.bundle()?;
        pack.save(path)?;
        self.storage.records = pack.results;
        self.storage.reference_changed = false;
        self.storage.restored = false;
        self.storage.local = true;
        self.baseline();
        if let Some(pr) = &mut self.practice {
            pr.mark_saved()?
        }
        self.clear_recovery();
        Ok(())
    }
    pub fn import_trace(&mut self, path: &Path) -> VsResult<()> {
        let input = bounded(path, 1_048_576)?;
        let mut lines = input.lines();
        if lines.next() != Some("time_s,voltage_V") {
            return Err(Error::Invalid("CSV: time_s,voltage_V"));
        }
        let mut rows = vec![];
        for line in lines {
            if rows.len() >= 16384 {
                return Err(Error::Limit("CSV rows"));
            }
            let (a, b) = line.split_once(',').ok_or(INVALID)?;
            rows.push((
                a.parse().map_err(|_| INVALID)?,
                b.parse().map_err(|_| INVALID)?,
            ))
        }
        if rows.len() < 2 || !valid_trace(&rows) {
            return Err(INVALID);
        }
        self.storage.records.reference = rows;
        self.storage.reference_changed = true;
        self.storage.inspector = true;
        Ok(())
    }
    pub fn trace_csv(&self) -> VsResult<String> {
        let rows = if !self.samples.is_empty() {
            self.samples.iter().copied().collect()
        } else if !self.storage.records.trace.is_empty() {
            self.storage.records.trace.clone()
        } else {
            self.storage.records.reference.clone()
        };
        if rows.len() < 2 || !valid_trace(&rows) {
            return Err(Error::Invalid("need two voltage samples"));
        }
        let mut csv = "time_s,voltage_V\n".to_string();
        for (t, v) in rows {
            csv.push_str(&format!("{t},{v}\n"))
        }
        Ok(csv)
    }
    pub fn archive_window(&mut self, ctx: &Context, palette: Palette, en: bool) {
        let tr = |ru, english| if en { english } else { ru };
        if !self.storage.inspector {
            return;
        }
        let r = &self.storage.records;
        Window::new(tr("Архив проекта", "Project archive"))
            .open(&mut self.storage.inspector)
            .default_size(vec2(560., 420.))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(tr(
                    "Снимок из файла · не используется решателем",
                    "File snapshot · excluded from simulation",
                ));
                if !r.analysis.is_empty() {
                    ui.label(format!(
                        "{} · {} {}",
                        tr("Откройте окно анализа", "Open analysis window"),
                        r.analysis.len(),
                        tr("точек", "points")
                    ));
                }
                if r.analysis.is_empty()
                    && r.volts.is_empty()
                    && r.amperes.is_empty()
                    && r.temperature.is_empty()
                    && r.trace.is_empty()
                    && r.reference.is_empty()
                {
                    ui.label(tr("Нет сохранённых измерений", "No saved measurements"));
                }
                for (label, rows) in [
                    (tr("Импорт CSV", "CSV reference"), &r.reference),
                    (tr("Запись напряжения", "Voltage trace"), &r.trace),
                ] {
                    if rows.len() > 1 {
                        ui.strong(label);
                        ui.allocate_ui(vec2(ui.available_width(), 168.), |ui| {
                            instruments::plot(
                                ui,
                                rows,
                                [rows[0].0, rows.last().unwrap().0],
                                ("s", "V"),
                                None,
                                palette,
                                false,
                            )
                        });
                    }
                }
                let c = &self.session.project().circuit;
                if let Some(part) = c.components.iter().find(|d| Some(d.id) == r.component) {
                    ui.label(format!("U · {}", part.name));
                }
                for n in &c.nodes {
                    if let Some(v) = r.volts.get(&n.id) {
                        ui.monospace(format!("{}    {v:.7} V", n.name));
                    }
                }
                for d in &c.components {
                    if let Some(i) = r.amperes.get(&d.id) {
                        ui.monospace(format!("{}    {i:.7} A", d.name));
                    }
                    if let Some(t) = r.temperature.get(&d.id) {
                        ui.monospace(format!("{}    {t:.3} °C", d.name));
                    }
                }
            });
    }
}
fn bounded(path: &Path, max: u64) -> VsResult<String> {
    let mut data = String::new();
    fs::File::open(path)?
        .take(max + 1)
        .read_to_string(&mut data)?;
    if data.len() as u64 > max {
        return Err(Error::Limit("text file"));
    }
    Ok(data)
}

pub(super) fn valid_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    !matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && upper.as_bytes()[3].is_ascii_digit())
        && !name.is_empty()
        && name.len() <= 80
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
}
const TAB_LIMIT: usize = 10;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TabList {
    names: Vec<String>,
    active: Option<String>,
}

fn same_file(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}

impl TabList {
    fn read(path: &Path) -> VsResult<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        if !path.symlink_metadata()?.is_file() {
            return Err(INVALID);
        }
        let list: Self =
            serde_json::from_str(&bounded(path, 4096)?).map_err(|e| Error::Json(e.to_string()))?;
        if list.names.len() > TAB_LIMIT
            || list.names.iter().enumerate().any(|(i, name)| {
                !valid_name(name) || list.names[..i].iter().any(|prev| same_file(prev, name))
            })
            || list
                .active
                .as_ref()
                .is_some_and(|name| !list.names.contains(name))
        {
            return Err(INVALID);
        }
        Ok(list)
    }

    fn capture(tabs: &[Document], active: usize) -> Self {
        let mut names = Vec::<String>::new();
        let current = &tabs[active];
        let selected = current.storage.local.then_some(&current.file);
        for d in tabs.iter().filter(|d| d.storage.local) {
            if names.iter().any(|name| same_file(name, &d.file)) {
                continue;
            }
            if names.len() == TAB_LIMIT {
                if !selected.is_some_and(|s| same_file(s, &d.file)) {
                    continue;
                }
                names.pop();
            }
            names.push(d.file.clone());
        }
        let active = selected.and_then(|s| names.iter().find(|n| same_file(n, s)).cloned());
        Self { names, active }
    }
}

#[derive(Default)]
struct LoadProgress {
    done: AtomicUsize,
    cancelled: AtomicBool,
}

#[derive(Clone, Copy, PartialEq)]
enum LoadSource {
    Previous,
    Local,
    Copy,
}

struct Reopen {
    source: LoadSource,
    labels: Vec<String>,
    progress: Arc<LoadProgress>,
    worker: std::thread::JoinHandle<Vec<VsResult<Document>>>,
}

pub(super) struct Files {
    reopening: Option<Reopen>,
    previous: TabList,
    track_tabs: bool,
    pub recent: Vec<String>,
    recovery: recovery::Catalog,
    last: Instant,
}
impl Default for Files {
    fn default() -> Self {
        Self {
            reopening: None,
            previous: TabList::default(),
            track_tabs: false,
            recent: vec![],
            recovery: recovery::Catalog::default(),
            last: Instant::now(),
        }
    }
}
impl Editor {
    pub(super) fn init_files(&mut self) -> VsResult<()> {
        self.scan_recoveries(Path::new("."));
        match TabList::read(Path::new(SESSION)) {
            Ok(list) => self.files.previous = list,
            Err(e) => self.doc_mut().report(e),
        }
        if Path::new(INDEX).try_exists()? {
            let names: Vec<String> = serde_json::from_str(&bounded(Path::new(INDEX), 4096)?)
                .map_err(|e| Error::Json(e.to_string()))?;
            if names.len() > 10 || !names.iter().all(|s| valid_name(s)) {
                return Err(INVALID);
            }
            self.files.recent = names
        }
        Ok(())
    }
    fn save_tabs(&self, path: &Path) -> VsResult<()> {
        // Leaving the welcome screen without working on a file preserves the previous list.
        if !self.files.track_tabs {
            return Ok(());
        }
        let list = TabList::capture(&self.tabs, self.active);
        let bytes = serde_json::to_vec(&list).map_err(|e| Error::Json(e.to_string()))?;
        write_atomic(path, &bytes)
    }
    pub(super) fn finish_exit(&mut self) {
        if let Err(e) = self.save_tabs(Path::new(SESSION)) {
            self.doc_mut().report(e);
        }
        for d in &mut self.tabs {
            d.clear_recovery();
        }
        self.exit_ready = true;
    }
    pub(super) fn previous_count(&self) -> usize {
        self.files.previous.names.len()
    }
    pub(super) fn reopening(&self) -> bool {
        self.files.reopening.is_some()
    }

    pub(super) fn reopen_tabs(&mut self, dir: &Path) {
        if self.reopening() || self.previous_count() == 0 {
            return;
        }
        let requests = self
            .files
            .previous
            .names
            .iter()
            .map(|name| (dir.join(format!("{name}.voltspace")), name.clone()))
            .collect();
        self.begin_load(requests, LoadSource::Previous);
    }

    fn begin_load(&mut self, requests: Vec<(PathBuf, String)>, source: LoadSource) {
        if self.reopening() || requests.is_empty() {
            return;
        }
        let labels = requests
            .iter()
            .map(|(path, name)| {
                path.file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_else(|| name.clone())
            })
            .collect();
        let t = self.t();
        let progress = Arc::new(LoadProgress::default());
        let status = progress.clone();
        let task = std::thread::Builder::new()
            .name("voltspace-reopen".into())
            .spawn(move || {
                let _span = tracing::info_span!("open_archives", count = requests.len()).entered();
                let mut results = Vec::with_capacity(requests.len());
                for (path, name) in requests {
                    if status.cancelled.load(Ordering::Relaxed) {
                        break;
                    }
                    results.push(Self::read_pack(&path, name, source == LoadSource::Copy, t));
                    status.done.store(results.len(), Ordering::Relaxed);
                }
                results
            });
        match task {
            Ok(worker) => {
                self.files.reopening = Some(Reopen {
                    progress,
                    worker,
                    source,
                    labels,
                })
            }
            Err(e) => self.doc_mut().report(e),
        }
    }

    pub(super) fn reopen_dialog(&mut self, ctx: &Context) {
        let Some(job) = &self.files.reopening else {
            return;
        };
        let done = job.progress.done.load(Ordering::Relaxed);
        let total = job.labels.len();
        let en = self.settings.english;
        let cancel = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        Modal::new("reopening".into()).show(ctx, |ui| {
            ui.set_width(300.);
            ui.strong(if en {
                "Opening projects"
            } else {
                "Открытие проектов"
            });
            ui.add(ProgressBar::new(done as f32 / total as f32).text(format!("{done} / {total}")));
            if let Some(name) = job.labels.get(done) {
                ui.add(Label::new(name.as_str()).truncate());
            }
            if job.progress.cancelled.load(Ordering::Relaxed) {
                ui.label(if en {
                    "Cancelling…"
                } else {
                    "Отмена…"
                });
            } else if ui.button(self.t().cancel).clicked() || cancel {
                job.progress.cancelled.store(true, Ordering::Relaxed);
            }
        });
        self.poll_reopen();
        ctx.request_repaint_after(Duration::from_millis(32));
    }

    // Only the UI thread publishes the completed batch. Cancellation wins
    // even if the worker has already returned before this frame.
    fn poll_reopen(&mut self) {
        let Some(job) = self.files.reopening.take_if(|job| job.worker.is_finished()) else {
            return;
        };
        let results = job.worker.join();
        if job.progress.cancelled.load(Ordering::Relaxed) {
            return;
        }
        let Ok(results) = results else {
            let error = if self.settings.english {
                "Project loading failed"
            } else {
                "Сбой загрузки проектов"
            };
            self.doc_mut().report(error);
            return;
        };
        let first = self.tabs.len();
        let mut selected = None;
        let mut errors = Vec::new();
        for (label, result) in job.labels.into_iter().zip(results) {
            match result {
                Ok(mut d) => {
                    if job.source == LoadSource::Previous
                        && Some(&d.file) == self.files.previous.active.as_ref()
                    {
                        selected = Some(self.tabs.len());
                    }
                    d.library = self.doc().library.clone();
                    self.tabs.push(d);
                }
                Err(e) => errors.push(format!("{label} · {e}")),
            }
        }
        if self.tabs.len() > first {
            self.active = selected.unwrap_or(first);
            match job.source {
                LoadSource::Previous => self.files.track_tabs = true,
                LoadSource::Local => self.remember(),
                LoadSource::Copy => {}
            }
        }
        if !errors.is_empty() {
            self.doc_mut().report(errors.join("\n"));
        }
    }
    pub(super) fn remember(&mut self) {
        self.files.track_tabs = true;

        let name = self.doc().file.clone();
        self.files.recent.retain(|n| !same_file(n, &name));
        self.files.recent.insert(0, name);
        self.files.recent.truncate(10);
        if let Err(e) = write_atomic(
            Path::new(INDEX),
            &serde_json::to_vec(&self.files.recent).unwrap(),
        ) {
            self.doc_mut().report(e)
        }
    }
    pub(super) fn drop_project(&mut self, ctx: &Context) {
        if ctx.current_pass_index() != 0 || self.dialog.is_some() {
            return;
        }
        let paths = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("voltspace"))
                })
                .take(TAB_LIMIT + 1)
                .map(Path::to_owned)
                .collect::<Vec<_>>()
        });
        if paths.len() > TAB_LIMIT {
            let message = if self.settings.english {
                "Drop up to 10 projects at a time."
            } else {
                "Перетащите не более 10 проектов за раз."
            };
            self.doc_mut().report(message);
            return;
        }
        // External files never become local save targets until explicitly saved.
        let requests = paths
            .into_iter()
            .enumerate()
            .map(|(i, path)| {
                let name = path
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .filter(|n| valid_name(n))
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("imported-{}", i + 1));
                (path, name)
            })
            .collect();
        self.begin_load(requests, LoadSource::Copy);
    }
    pub(super) fn autosave(&mut self) {
        if self.files.last.elapsed() < Duration::from_secs(60) {
            return;
        }
        self.files.last = Instant::now();
        for d in &mut self.tabs {
            if d.dirty() {
                if let Err(e) = d.checkpoint() {
                    d.report(e)
                }
            } else if d.storage.recovery.exists() {
                d.clear_recovery()
            }
        }
    }
    fn read_pack(path: &Path, name: String, restore: bool, t: Words) -> VsResult<Document> {
        let mut d = Document::unpack(Pack::load(path)?, name, t)?;
        d.storage.restored = restore;
        d.storage.local = !restore;
        Ok(d)
    }
    pub(super) fn load_pack(&mut self, path: &Path, restore: bool) {
        let source = if restore {
            LoadSource::Copy
        } else {
            LoadSource::Local
        };
        self.begin_load(vec![(path.to_owned(), self.filename.clone())], source);
    }
    pub(super) fn storage_menu(&mut self, ui: &mut Ui) {
        let tr = if self.settings.english {
            [
                "Recent",
                "Recovery",
                "Backup…",
                "Saved results",
                "Import CSV…",
                "Export CSV…",
                "Legacy JSON…",
                "Export JSON…",
                "Export glTF…",
            ]
        } else {
            [
                "Недавние",
                "Восстановление",
                "Открыть копию…",
                "Сохранённые результаты",
                "Импорт CSV…",
                "Экспорт CSV…",
                "Открыть JSON…",
                "Экспорт JSON…",
                "Экспорт glTF…",
            ]
        };
        if !self.files.recent.is_empty() {
            ui.menu_button(tr[0], |ui| {
                for name in self.files.recent.clone() {
                    if ui.button(&name).clicked() {
                        self.filename = name;
                        self.io(FileAction::Load, false);
                        ui.close();
                        break;
                    }
                }
            });
        }
        ui.menu_button(tr[1], |ui| self.recovery_menu(ui));
        if ui.button(tr[2]).clicked() {
            self.file_dialog(FileAction::Backup);
            ui.close()
        }
        if ui.button(tr[3]).clicked() {
            self.doc_mut().storage.inspector = true;
            ui.close()
        }
        for (name, action) in tr[4..].iter().zip([
            FileAction::CsvIn,
            FileAction::CsvOut,
            FileAction::JsonIn,
            FileAction::JsonOut,
            FileAction::Gltf,
        ]) {
            if ui.button(*name).clicked() {
                self.file_dialog(action);
                ui.close()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn editor() -> Editor {
        Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap()
    }
    fn temporary() -> PathBuf {
        std::env::temp_dir().join(format!("vs-test-{}.voltspace", Object::new_v4()))
    }
    #[derive(Debug)]
    struct DropPath(PathBuf);

    impl DroppedFile for DropPath {
        fn path(&self) -> &Path {
            &self.0
        }
        fn bytes(&self) -> Result<Vec<u8>, String> {
            panic!("use the bounded archive reader")
        }
    }

    fn drop_files(e: &mut Editor, paths: Vec<PathBuf>) {
        let input = RawInput {
            dropped_files: paths
                .into_iter()
                .map(|p| Arc::new(DropPath(p)) as DroppedFileHandle)
                .collect(),
            ..Default::default()
        };
        let mut frame = Context::default().run_ui(input, |ui| e.drop_project(ui.ctx()));
        frame.textures_delta.clear();
    }

    #[test]
    fn drop_multiple_projects_as_independent_copies() {
        let mut e = editor();
        let a = temporary();
        let b = temporary().with_extension("VOLTSPACE");
        let bytes = e.doc().bundle().unwrap().encode().unwrap();
        fs::write(&a, &bytes).unwrap();
        fs::write(&b, &bytes).unwrap();
        drop_files(
            &mut e,
            vec![temporary().with_extension("txt"), a.clone(), b.clone()],
        );
        let before = e.tabs.len();
        await_batch(&mut e);
        for p in [&a, &b] {
            assert_eq!(fs::read(p).unwrap(), bytes);
            fs::remove_file(p).unwrap();
        }
        assert_eq!(e.tabs.len(), 3);
        assert_eq!(before, 1);
        assert_eq!(e.tabs[1].file, a.file_stem().unwrap().to_str().unwrap());
        assert_eq!(e.tabs[2].file, b.file_stem().unwrap().to_str().unwrap());
        assert!(
            e.tabs[1..]
                .iter()
                .all(|d| d.dirty() && !d.storage.local && d.mode == Mode::Stop)
        );
        assert!(e.files.recent.is_empty() && !e.files.track_tabs);
    }

    #[test]
    fn oversized_drop_is_rejected_before_io() {
        let mut e = editor();
        drop_files(&mut e, (0..=TAB_LIMIT).map(|_| temporary()).collect());
        assert!(!e.reopening() && e.doc().error.as_ref().unwrap().contains("10"));
        assert_eq!(e.tabs.len(), 1);
    }

    #[test]
    fn backup_opens_in_editor_without_replacing_dirty_tab() {
        let mut e = editor();
        e.doc_mut().heat.model.ambient = 37.;
        let path = temporary().with_extension("voltspace.bak");
        e.doc().bundle().unwrap().save(&path).unwrap();
        e.filename = "backup-test".into();
        e.load_pack(&path, true);
        assert!(e.reopening());
        let ctx = Context::default();
        let mut view = View::default();
        let deadline = Instant::now() + Duration::from_secs(10);
        while e.reopening() {
            let mut out = ctx.run_ui(RawInput::default(), |ui| e.frame(ui.ctx(), &mut view));
            out.textures_delta.clear();
            assert!(Instant::now() < deadline);
        }
        fs::remove_file(path).unwrap();
        assert_eq!(e.active, 1);
        assert!(e.tabs[0].dirty() && e.doc().dirty());
        assert_eq!(e.doc().file, "backup-test");
        assert!(e.files.recent.is_empty() && !e.files.track_tabs);
    }

    #[test]
    fn failed_local_load_does_not_change_history() {
        let mut e = editor();
        let file = e.doc().file.clone();
        e.filename = "absent".into();
        e.load_pack(&temporary(), false);
        assert!(e.reopening());
        await_batch(&mut e);
        assert_eq!(e.doc().file, file);
        assert!(e.doc().error.is_some());
        assert!(e.files.recent.is_empty() && !e.files.track_tabs);
    }

    fn await_batch(e: &mut Editor) {
        let start = Instant::now();
        while e.reopening() {
            e.poll_reopen();
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn previous_tabs_roundtrip_and_partial_recovery() {
        let dir = temporary();
        fs::create_dir(&dir).unwrap();
        let index = dir.join(SESSION);
        let mut old = editor();
        for name in ["first", "missing", "broken", "last"] {
            old.create(true);
            let d = old.doc_mut();
            d.file = name.into();
            d.save_pack(&dir.join(format!("{name}.voltspace"))).unwrap();
        }
        old.files.track_tabs = true;
        old.create(false);
        old.active = 4;
        old.save_tabs(&index).unwrap();
        let mut fresh = editor();
        fresh.save_tabs(&index).unwrap();
        fresh.files.previous = TabList::read(&index).unwrap();
        assert_eq!(fresh.previous_count(), 4);
        fs::remove_file(dir.join("missing.voltspace")).unwrap();
        fs::write(dir.join("broken.voltspace"), b"broken").unwrap();
        fresh.start_page(true).unwrap();
        fresh.reopen_tabs(&dir);
        assert_eq!(fresh.tabs.len(), 1);
        await_batch(&mut fresh);
        fresh.leave_start();
        assert_eq!(
            fresh
                .tabs
                .iter()
                .map(|d| d.file.as_str())
                .collect::<Vec<_>>(),
            ["first", "last"]
        );
        assert_eq!(fresh.doc().file, "last");
        assert!(
            fresh
                .tabs
                .iter()
                .all(|d| !d.dirty() && d.mode == Mode::Stop)
        );
        let error = fresh.doc().error.as_ref().unwrap();
        assert!(error.contains("missing.voltspace") && error.contains("broken.voltspace"));
        let mut fallback = editor();
        fallback.files.previous = TabList::read(&index).unwrap();
        fallback.files.previous.active = Some("missing".into());
        fallback.reopen_tabs(&dir);
        await_batch(&mut fallback);
        assert_eq!(fallback.doc().file, "first");
        fresh.close(0, false);
        fresh.save_tabs(&index).unwrap();
        assert_eq!(TabList::read(&index).unwrap().names, ["last"]);
        for name in [
            "first.voltspace",
            "broken.voltspace",
            "last.voltspace",
            SESSION,
        ] {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn escape_discards_finished_batch_and_retry_works() {
        let mut e = editor();
        let path = temporary();
        e.doc().bundle().unwrap().save(&path).unwrap();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        let dir = path.parent().unwrap();
        e.files.previous.names = vec![name.clone()];
        e.start_page(true).unwrap();
        e.reopen_tabs(dir);
        let worker = &e.files.reopening.as_ref().unwrap().worker;
        let deadline = Instant::now() + Duration::from_secs(10);
        while !worker.is_finished() {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(
            e.files
                .reopening
                .as_ref()
                .unwrap()
                .progress
                .done
                .load(Ordering::Relaxed),
            1
        );
        let ctx = Context::default();
        let mut input = RawInput::default();
        input.events.push(bevy_egui::egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        let mut output = ctx.run_ui(input, |ui| e.start_screen(ui.ctx()));
        output.textures_delta.clear();
        assert!(e.start.is_some() && !e.reopening() && !e.files.track_tabs);
        assert_eq!(e.tabs.len(), 1);
        e.reopen_tabs(dir);
        await_batch(&mut e);
        assert_eq!(e.tabs.len(), 2);
        assert_eq!(e.doc().file, name);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn failed_batch_keeps_start_and_session() {
        let mut e = editor();
        e.start_page(true).unwrap();
        e.files.previous.names = vec!["absent".into()];
        e.reopen_tabs(&temporary());
        let worker = e.files.reopening.as_ref().unwrap().worker.thread().id();
        e.reopen_tabs(&temporary());
        assert_eq!(
            worker,
            e.files.reopening.as_ref().unwrap().worker.thread().id()
        );
        await_batch(&mut e);
        assert!(e.start.is_some() && !e.files.track_tabs);
        assert!(e.doc().error.as_ref().unwrap().contains("absent.voltspace"));
        assert_eq!(e.tabs.len(), 1);
    }
    #[test]
    fn previous_tabs_reject_invalid_entries() {
        let index = temporary();
        for data in [
            r#"{"names":["../outside"]}"#,
            r#"{"names":["CON"]}"#,
            r#"{"names":["a","a"]}"#,
            r#"{"names":["a"],"active":"b"}"#,
            r#"{"names":["a","b","c","d","e","f","g","h","i","j","k"]}"#,
        ] {
            fs::write(&index, data).unwrap();
            assert!(TabList::read(&index).is_err());
        }
        fs::write(&index, " ".repeat(4097)).unwrap();
        assert!(TabList::read(&index).is_err());
        fs::remove_file(index).unwrap();
    }
    #[test]
    fn previous_tabs_keep_active_file_at_limit() {
        let mut e = editor();
        for i in 0..12 {
            e.create(false);
            e.doc_mut().file = format!("file-{i}");
            e.doc_mut().storage.local = true;
        }
        let list = TabList::capture(&e.tabs, e.active);
        assert_eq!(list.names.len(), 10);
        assert_eq!(list.names.last(), list.active.as_ref());
        assert_eq!(list.active.as_deref(), Some("file-11"));
    }
    #[test]
    fn storage_archive_session_and_recovery() {
        let mut e = editor();
        let t = e.t();
        let path = temporary();
        let recovery = temporary();
        let d = e.doc_mut();
        d.storage.recovery = recovery.clone();
        d.tick(0.1);
        d.tick(0.1);
        d.heat.model.ambient = 31.;
        d.rack.span = 0.024;
        assert!(d.dirty());
        e.files.last = Instant::now() - Duration::from_secs(61);
        e.autosave();
        assert!(recovery.is_file());
        let b = Pack::load(&recovery).unwrap();
        assert_eq!(b.results.trace.len(), 2);
        let mut restored = Document::unpack(b, "test".into(), t).unwrap();
        assert_eq!(restored.heat.model.ambient, 31.);
        assert_eq!(restored.rack.span, 0.024);
        assert_eq!(restored.mode, Mode::Stop);
        assert!(restored.readings().is_none());
        assert!(!restored.storage.records.volts.is_empty());
        let mut snapshot = restored.bundle().unwrap();
        snapshot.results.analysis = vec![[0., 0., 0.], [0.001, 2.0, 0.]];
        let with_curve = Document::unpack(
            Pack::decode(&snapshot.encode().unwrap()).unwrap(),
            "test".into(),
            t,
        )
        .unwrap();
        assert_eq!(with_curve.analysis.points(), snapshot.results.analysis);
        let csv = temporary();
        fs::write(&csv, "time_s,voltage_V\n0,3\n1,5\n").unwrap();
        restored.import_trace(&csv).unwrap();
        fs::write(&csv, "time_s,voltage_V\n0,NaN\n1,5\n").unwrap();
        assert!(restored.import_trace(&csv).is_err());
        fs::remove_file(csv).unwrap();
        restored.save_pack(&path).unwrap();
        let mut loaded = Pack::load(&path).unwrap();
        assert_eq!(loaded.results.reference, [(0., 3.), (1., 5.)]);
        if let Some(dir) = std::env::var_os("VOLTSPACE_STORAGE_SAMPLES") {
            fs::copy(&path, Path::new(&dir).join("divider.voltspace")).unwrap();
        }
        loaded.session.prefs.span = 0.;
        assert!(Document::unpack(loaded, "test".into(), t).is_err());
        e.doc_mut().clear_recovery();
        assert!(!recovery.exists());
        fs::remove_file(path).unwrap()
    }
    #[test]
    fn board_probes_roundtrip_and_validation() {
        let mut e = editor();
        let t = e.t();
        e.sensor_demo(false).unwrap();
        let d = e.doc_mut();
        let mut probes = d.mount.probes().unwrap();
        probes.points.swap(0, 1);
        probes.ideal = false;
        // The default empty board is only a preview until the first edit.
        let mut preview = editor();
        let empty = preview.doc_mut();
        assert!(empty.session.project().layout.board.is_none());
        empty.mount.restore_probes(probes);
        assert!(empty.bundle().unwrap().session.prefs.probes.is_none());
        d.mount.restore_probes(probes);
        let pack = d.bundle().unwrap();
        let bytes = pack.encode().unwrap();
        let mut doc = Document::unpack(Pack::decode(&bytes).unwrap(), "probes".into(), t).unwrap();
        assert_eq!(doc.mount.probes(), Some(probes));
        assert!(doc.mount.meter_voltage().is_none());
        doc.mount.open = true;
        let ctx = Context::default();
        for _ in 0..2 {
            let mut frame = ctx.run_ui(RawInput::default(), |ui| doc.mounting(ui.ctx(), false));
            frame.textures_delta.clear();
        }
        let measured = doc.mount.meter_voltage().unwrap();
        assert!((measured + 5. / 2.001).abs() < 1e-10);
        assert!(!doc.extra_dirty());
        doc.mount.invalidate();
        assert!(doc.extra_dirty());
        let cleared = doc.bundle().unwrap();
        assert!(
            !serde_json::to_value(&cleared.session.prefs)
                .unwrap()
                .as_object()
                .unwrap()
                .contains_key("probes")
        );
        assert!(
            Document::unpack(
                Pack::decode(&cleared.encode().unwrap()).unwrap(),
                "legacy".into(),
                t
            )
            .unwrap()
            .mount
            .probes()
            .is_none()
        );
        for point in [[0, 0], [1, 1], [254, 9 * 254], [i32::MAX, i32::MIN]] {
            let mut bad = Pack::decode(&bytes).unwrap();
            bad.session.prefs.probes.as_mut().unwrap().points[0] = point;
            assert!(Document::unpack(bad, "invalid".into(), t).is_err());
        }
        let mut bad = Pack::decode(&bytes).unwrap();
        bad.project.layout.board = None;
        assert!(Document::unpack(bad, "missing".into(), t).is_err());
    }
    #[test]
    fn storage_laboratory_logic_and_board() {
        let mut e = editor();
        e.laboratory_demo().unwrap();
        e.counter_demo();
        e.mounting_demo(true).unwrap();
        for d in &e.tabs[1..] {
            let mut b = d.bundle().unwrap();
            let expected = archive::migrate(b.project.clone()).unwrap();
            let bytes = b.encode().unwrap();
            let restored =
                Document::unpack(Pack::decode(&bytes).unwrap(), "test".into(), e.t()).unwrap();
            assert_eq!(restored.session.project(), &expected);
            assert_eq!(restored.logic.settings, d.logic.settings);
            assert_eq!(d.practice.is_some(), restored.practice.is_some());
            if let Some(pr) = &restored.practice {
                assert!(pr.book.replay().is_ok())
            }
            b.results.volts.insert(Object::new_v4(), 1.0);
            assert!(Document::unpack(b, "bad".into(), e.t()).is_err())
        }
    }
    #[test]
    fn release_examples() {
        use voltspace_labs::school::Task;
        use voltspace_solver::{
            analysis::Control,
            transient::{Transient, simulate},
        };
        let mut e = editor();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/examples/alpha");
        let export = std::env::var_os("VOLTSPACE_EXPORT_EXAMPLES").is_some();
        if export {
            fs::create_dir_all(&root).unwrap();
        }
        for (file, lesson) in [
            ("dc", 1),
            ("rc", 11),
            ("rlc", 13),
            ("rectifier", 17),
            ("amplifier", 18),
            ("transformer", 16),
            ("counter", 0),
            ("thermal", 0),
        ] {
            let path = root.join(format!("{file}.voltspace"));
            if export {
                match file {
                    "counter" => e.counter_demo(),
                    "thermal" => e.thermal_demo(),
                    _ => {
                        let book = Workbook::new(Task::builtin(lesson).unwrap()).unwrap();
                        let mut p = book.project.clone();
                        if file == "rectifier" {
                            let defs = voltspace_components::builtins();
                            let s = defs.iter().find(|d| d.id == "vs.ac-voltage").unwrap();
                            let v = &mut p.circuit.components[0];
                            let mut ac = voltspace_components::instantiate(
                                s,
                                "VA1".into(),
                                v.nodes().to_vec(),
                            );
                            ac.id = v.id;
                            *v = ac;
                            p.name = "Half-wave rectifier".into();
                        }
                        let mut d = Document::open(p, file.into(), e.t()).unwrap();
                        if lesson == 16 {
                            d.practice =
                                Some(super::super::school::Practice::restored(book).unwrap());
                        }
                        let probe = match file {
                            "rectifier" => "R1",
                            "amplifier" => "Q1",
                            _ => "C1",
                        };
                        d.analysis.open(
                            d.session
                                .project()
                                .circuit
                                .components
                                .iter()
                                .find(|c| c.name == probe)
                                .map(|c| c.id),
                        );
                        e.tabs.push(d);
                        e.active = e.tabs.len() - 1;
                    }
                }
                fs::write(&path, e.doc().bundle().unwrap().encode().unwrap()).unwrap();
            }
            let d = Document::unpack(Pack::load(&path).unwrap(), file.into(), e.t()).unwrap();
            let p = d.session.project();
            let solve = || voltspace_solver::solve(&p.circuit, p.simulation).unwrap();
            match file {
                "transformer" => {
                    d.practice.unwrap().book.run().unwrap();
                }
                "counter" => assert!(
                    p.circuit
                        .components
                        .iter()
                        .any(|c| c.spec.as_ref().is_some_and(|s| s.id == "vs.counter"))
                ),
                "thermal" => {
                    assert!(d.heat.active);
                    solve();
                }
                "rectifier" | "rlc" | "rc" => {
                    let samples = simulate(
                        &p.circuit,
                        p.simulation,
                        &Transient {
                            stop: 0.02,
                            max_step: 0.00005,
                            frequency_hz: 50.,
                            ..Default::default()
                        },
                        &Control::default(),
                    )
                    .unwrap();
                    if file == "rectifier" {
                        let id = p.circuit.components[1].id;
                        let mut currents = samples.iter().map(|s| s.state.branches[&id][0].current);
                        assert!(currents.clone().any(|i| i > 0.003));
                        assert!(currents.all(|i| i > -1e-6));
                    }
                }
                _ => {
                    solve();
                }
            }
        }
    }
    #[test]
    fn storage_names() {
        for s in ["../bad", "bad.exe", "C:\\bad", "LPT1", "aux", ""] {
            assert!(!valid_name(s))
        }
        assert!(valid_name("Урок-2"))
    }
}
