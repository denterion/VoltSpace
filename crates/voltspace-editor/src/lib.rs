//! Desktop workspace. Each document owns a separate transactional session.
mod analysis;
mod bench;
mod chrome;
mod digital;
mod document;
mod fields;
mod gizmo;
mod heat;
mod icons;
mod instruments;
mod layout;
mod math;
mod mount;
mod panels;
mod report;
mod school;
mod sheet;
mod spatial;
mod start;
mod storage;
mod tutorial;
mod viewport;
mod visual;
use bevy_egui::egui::*;
use document::{Document, Mode, Tool};
use icons::{Icon, button};
use layout::{Dock, LayoutConfig, Output};
use std::path::{Path, PathBuf};
use voltspace_api::{Command, Event, Session, scene};
use voltspace_circuit::{ComponentDefinition::*, ElectricalNode};
use voltspace_core::{Error, Id as Object, Result as VsResult, SimulationResult};
use voltspace_i18n::{Text, text};
use voltspace_project::{Project, Settings, write_atomic};
use voltspace_render::{Rotation, V3};
use voltspace_render::{View, schematic::*};
const WIRE: usize = usize::MAX;
const SETTINGS: &str = "voltspace-settings.json";
const LAYOUT: &str = "voltspace-ui.json";
type Words = &'static Text<'static>;

pub struct Editor {
    start: Option<start::Start>,
    files: storage::Files,
    school: school::Library,
    split: bool,
    clipboard: Option<(Project, Vec<Object>)>,
    tabs: Vec<Document>,
    active: usize,
    next: u32,
    settings: Settings,
    layout: LayoutConfig,
    stored: LayoutConfig,
    search: String,
    kind: usize,
    only_favorites: bool,
    only_dc: bool,
    dialog: Option<Dialog>,
    filename: String,
    palette: Palette,
    layout_epoch: u32,
    exit_ready: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum FileAction {
    Backup,
    CsvIn,
    CsvOut,
    JsonIn,
    JsonOut,
    Gltf,
    Import,
    Load,
    Save,
    Export,
    Svg,
    Png,
}
enum Dialog {
    File(FileAction),
    Overwrite(FileAction, PathBuf),
    Close(usize),
    Exit,
    Help,
}

impl Editor {
    pub fn new() -> VsResult<Self> {
        let mut errors = Vec::new();
        let settings = if Path::new(SETTINGS).exists() {
            Settings::load(Path::new(SETTINGS)).unwrap_or_else(|e| {
                errors.push(e.to_string());
                Settings::default()
            })
        } else {
            Settings::default()
        };
        let layout = LayoutConfig::load().unwrap_or_else(|e| {
            errors.push(e.to_string());
            LayoutConfig::default()
        });
        let mut editor = Self::with_config(settings, layout)?;
        editor.reload_parts();
        if let Err(e) = editor.init_files() {
            editor.doc_mut().report(e)
        }
        for e in errors {
            editor.doc_mut().report(e);
        }
        Ok(editor)
    }
    fn with_config(settings: Settings, layout: LayoutConfig) -> VsResult<Self> {
        let doc = Document::open(
            voltspace_labs::divider()?,
            "divider".into(),
            text(settings.english),
        )?;
        Ok(Self {
            start: None,
            files: Default::default(),
            school: Default::default(),
            split: false,
            clipboard: None,
            tabs: vec![doc],
            active: 0,
            next: 1,
            settings,
            stored: layout.clone(),
            palette: Palette::new(layout.light),
            layout,
            search: String::new(),
            kind: 0,
            only_favorites: false,
            only_dc: false,
            dialog: None,
            filename: String::new(),
            layout_epoch: 0,
            exit_ready: false,
        })
    }
    fn reload_parts(&mut self) {
        match voltspace_components::load_folder(Path::new("components")) {
            Ok(items) => {
                let library = std::sync::Arc::new(items);
                if self.kind != WIRE {
                    self.kind = self
                        .doc()
                        .library
                        .get(self.kind)
                        .and_then(|old| library.iter().position(|part| part.id == old.id))
                        .unwrap_or(0);
                }
                for d in &mut self.tabs {
                    d.library = library.clone();
                    if matches!(d.tool, Tool::Insert(_)) {
                        d.set_tool(Tool::Select);
                    }
                }
                let t = self.t();
                self.doc_mut()
                    .note(format!("{} · {}", t.loaded_parts, library.len()));
            }
            Err(e) => self.doc_mut().report(e),
        }
    }
    fn t(&self) -> Words {
        text(self.settings.english)
    }
    fn doc(&self) -> &Document {
        &self.tabs[self.active]
    }
    fn doc_mut(&mut self) -> &mut Document {
        &mut self.tabs[self.active]
    }
    fn open(&mut self, p: VsResult<Project>, name: String) {
        match p.and_then(|p| Document::open(p, name, self.t())) {
            Ok(mut d) => {
                d.library = self.doc().library.clone();
                self.tabs.push(d);
                self.active = self.tabs.len() - 1;
                if self.doc().session.project().needs_v2()
                    || self.doc().session.project().needs_v3()
                {
                    self.view(true);
                }
            }
            Err(e) => self.doc_mut().report(e),
        }
    }
    fn create(&mut self, example: bool) {
        let t = self.t();
        self.next += 1;
        let (p, name) = if example {
            (voltspace_labs::divider(), "divider")
        } else {
            (Ok(Project::blank(t.blank.into())), "circuit")
        };
        self.open(p, format!("{name}-{}", self.next));
    }
    fn netlist_project(
        name: String,
        circuit: voltspace_circuit::Circuit,
        simulation: voltspace_core::SimulationConfig,
    ) -> VsResult<Project> {
        let mut project = Project::blank(name);
        let width = (circuit.nodes.len() as f32).sqrt().ceil() as usize;
        project.layout.positions = circuit
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let col = i % width;
                let row = i / width;
                (
                    n.id,
                    [
                        (col as f32 - (width - 1) as f32 / 2.) * 3.,
                        (row as f32 - (width - 1) as f32 / 2.) * 3.,
                        0.,
                    ],
                )
            })
            .collect();
        project.circuit = circuit;
        project.simulation = simulation;
        project.validate()?;
        Ok(project)
    }
    pub fn rlc_demo(&mut self) -> VsResult<()> {
        let (c, cfg) = voltspace_spice::import(include_str!("../../../assets/examples/rlc.cir"))?;
        let project = Self::netlist_project("RLC".into(), c, cfg)?;
        let mut d = Document::open(project, "rlc".into(), self.t())?;
        d.library = self.doc().library.clone();
        d.analysis.rlc(d.session.project())?;
        self.tabs.push(d);
        self.active = self.tabs.len() - 1;
        self.view(false);
        Ok(())
    }
    pub fn demo(&mut self) {
        self.next += 1;
        self.open(voltspace_labs::led_scene(), format!("led-{}", self.next));
        self.view(true);
        self.doc_mut().set_tool(Tool::Move);
    }
    fn close(&mut self, i: usize, force: bool) {
        if !force && self.tabs[i].dirty() {
            self.dialog = Some(Dialog::Close(i));
            return;
        }
        if self.tabs.len() == 1 {
            self.create(false);
        }
        self.tabs.remove(i).clear_recovery();
        if self.active > i {
            self.active -= 1;
        }
        self.active = self.active.min(self.tabs.len() - 1);
    }
    fn file_dialog(&mut self, a: FileAction) {
        self.filename = self.doc().file.clone();
        self.dialog = Some(Dialog::File(a));
    }
    fn io(&mut self, action: FileAction, overwrite: bool) {
        let t = self.t();
        if !storage::valid_name(&self.filename) {
            self.doc_mut()
                .report(format!("{} · A–Z, 0–9, _, -", t.invalid));
            return;
        }
        let path = PathBuf::from(format!(
            "{}.{}",
            self.filename,
            match action {
                FileAction::Export | FileAction::Import => "cir",
                FileAction::Svg => "svg",
                FileAction::Png => "png",
                FileAction::Backup => "voltspace.bak",
                FileAction::CsvIn | FileAction::CsvOut => "csv",
                FileAction::JsonIn | FileAction::JsonOut => "volt.json",
                FileAction::Gltf => "gltf",
                _ => "voltspace",
            }
        ));
        if action == FileAction::Import {
            let imported = voltspace_spice::load(&path)
                .and_then(|(c, cfg)| Self::netlist_project(self.filename.clone(), c, cfg));
            self.open(imported, format!("{}-import", self.filename));
            return;
        }
        if action == FileAction::CsvIn {
            if let Err(e) = self.doc_mut().import_trace(&path) {
                self.doc_mut().report(e)
            }
            return;
        }
        if action == FileAction::JsonIn
            || action == FileAction::Load
                && !path.exists()
                && path.with_extension("volt.json").exists()
        {
            self.open(
                Project::load(&PathBuf::from(format!("{}.volt.json", self.filename)))
                    .and_then(voltspace_project::archive::migrate),
                self.filename.clone(),
            );
            return;
        }
        if matches!(action, FileAction::Load | FileAction::Backup) {
            self.load_pack(&path, action == FileAction::Backup);
            return;
        }
        if !overwrite && path.exists() {
            self.dialog = Some(Dialog::Overwrite(action, path));
            return;
        }
        let p = self.doc().session.project();
        let res = if action == FileAction::Save {
            self.doc_mut().save_pack(&path)
        } else if action == FileAction::JsonOut {
            p.save(&path)
        } else if action == FileAction::CsvOut {
            self.doc()
                .trace_csv()
                .and_then(|s| write_atomic(&path, s.as_bytes()))
        } else if action == FileAction::Gltf {
            voltspace_render::export::gltf(p).and_then(|s| write_atomic(&path, &s))
        } else if action == FileAction::Svg {
            voltspace_render::export::svg(p).and_then(|s| write_atomic(&path, s.as_bytes()))
        } else if action == FileAction::Png {
            voltspace_render::export::png(p).and_then(|bytes| write_atomic(&path, &bytes))
        } else {
            voltspace_spice::export(&p.circuit, p.simulation)
                .and_then(|s| write_atomic(&path, s.as_bytes()))
        };
        match res {
            Ok(()) => {
                self.doc_mut().error = None;
                if action == FileAction::Save {
                    self.doc_mut().saved = self.doc().session.project().clone();
                    self.doc_mut().file = self.filename.clone();
                    self.remember();
                }
                self.doc_mut()
                    .note(format!("{} · {}", t.saved, path.display()));
            }
            Err(e) => self.doc_mut().report(e),
        }
    }
    pub fn request_exit(&mut self) {
        if self.tabs.iter().any(Document::dirty) {
            self.dialog = Some(Dialog::Exit);
        } else {
            self.finish_exit();
        }
    }
    pub fn exit_ready(&self) -> bool {
        self.exit_ready
    }
    fn save(&mut self) {
        self.filename = self.doc().file.clone();
        self.io(FileAction::Save, false);
    }
    fn view(&mut self, three: bool) {
        self.split = false;
        self.settings.view_3d = three;
        if !three {
            self.doc_mut().spatial.cancel();
        } else if let Some(id) = self.doc().selected
            && self.doc().spatial.selection.len() < 2
        {
            self.doc_mut().pick_part(id, false);
        }
        self.doc_mut().set_tool(Tool::Select);
    }
    fn tool(&mut self, tool: Tool) {
        self.doc_mut().set_tool(tool);
    }
    fn output(&mut self, out: Output) {
        self.layout.output = out;
        self.layout.panel(Dock::Results).hidden = false;
    }
    pub fn show(&mut self, ctx: &Context, view: &mut View) {
        let before = self.settings;
        self.frame(ctx, view);
        if before != self.settings
            && let Err(e) = self.settings.save(Path::new(SETTINGS))
        {
            self.doc_mut().report(e);
        }
        if self.layout != self.stored && !ctx.input(|i| i.pointer.any_down()) {
            if let Err(e) = self.layout.save() {
                self.doc_mut().report(e);
            }
            self.stored = self.layout.clone();
        }
    }
    fn frame(&mut self, ctx: &Context, view: &mut View) {
        self.style(ctx);
        self.poll_recoveries(ctx);
        let previous = self.tabs.len();
        if !self.reopening() {
            self.drop_project(ctx);
        }
        self.autosave();
        if self.start.is_some() {
            view.scene = None;
            if self.tabs.len() == previous {
                self.start_screen(ctx);
            }
            if self.tabs.len() > previous {
                self.leave_start();
            }
            return;
        }
        let dt = ctx.input(|i| i.unstable_dt) as f64;
        if ctx.current_pass_index() == 0 {
            for d in &mut self.tabs {
                d.logic.tick(d.session.project(), dt);
                d.tick(dt);
            }
        }
        if !self.reopening() {
            self.keys(ctx);
        }
        let mut root = Ui::new(
            ctx.clone(),
            "desktop".into(),
            UiBuilder::new()
                .layer_id(LayerId::background())
                .max_rect(ctx.viewport_rect()),
        );
        if self.reopening() {
            root.disable();
        }
        self.chrome(&mut root);
        // Inspector and viewport must consume the same accepted transient step.
        if self.split || self.settings.view_3d {
            let tick = if ctx.current_pass_index() == 0 {
                ctx.input(|i| i.stable_dt.min(0.1))
            } else {
                0.
            };
            self.doc_mut().update_visual(tick);
        }
        self.docks(&mut root, view);
        let en = self.settings.english;
        let palette = self.palette;
        let d = self.doc_mut();
        d.analysis.show(ctx, d.session.project(), en, palette);
        d.bench(ctx, en, text(en));
        d.em_window(ctx, en);
        d.mounting(ctx, en);
        d.archive_window(ctx, palette, en);
        self.classroom(ctx);
        if self.reopening() {
            self.reopen_dialog(ctx);
        } else {
            self.modal(ctx);
        }
    }
}
#[cfg(test)]
mod tests;
