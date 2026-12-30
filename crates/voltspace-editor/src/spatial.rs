use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
use voltspace_project::Surface;

pub(super) struct Space {
    pub target: V3,
    pub zoom: f32,
    pub selection: Vec<Object>,
    pub bends: Vec<[f32; 3]>,
    pub wire_z: f32,
    pub drag: Option<gizmo::Drag>,
    pub preview: Option<Project>,
}
impl Space {
    pub fn new(p: &Project) -> Self {
        let target = p
            .layout
            .positions
            .values()
            .copied()
            .map(V3::from_array)
            .sum::<V3>()
            / p.layout.positions.len() as f32;
        Self {
            target,
            zoom: 1.,
            selection: vec![],
            bends: vec![],
            wire_z: 0.,
            drag: None,
            preview: None,
        }
    }
    pub fn cancel(&mut self) {
        self.bends.clear();
        self.drag = None;
        self.preview = None;
    }
}

impl Document {
    pub fn pick_part(&mut self, id: Object, extend: bool) {
        let p = self.session.project();
        if !p.circuit.components.iter().any(|c| c.id == id) {
            self.select(Some(id));
            return;
        }
        let group = p
            .layout
            .groups
            .values()
            .find(|g| g.contains(&id))
            .cloned()
            .unwrap_or_else(|| vec![id]);
        let mut ids = if extend {
            self.spatial.selection.clone()
        } else {
            vec![]
        };
        let primary = if ids.contains(&id) {
            ids.retain(|i| !group.contains(i));
            ids.last().copied()
        } else {
            for key in group {
                if !ids.contains(&key) {
                    ids.push(key);
                }
            }
            Some(id)
        };
        self.select(primary);
        self.spatial.selection = ids;
    }
    pub fn place_part(&mut self, k: usize, at: V3, t: Words) {
        let Some(spec) = self.library.get(k) else {
            return;
        };
        let mut p = self.session.project().clone();
        let id = scene::place_spec(&mut p, spec, at.to_array());
        if self.edit(Command::Replace(p), t) {
            self.select(Some(id));
            self.set_tool(Tool::Move);
        }
    }
    pub fn wire_hit(&mut self, node: Object, t: Words) {
        if let Some(first) = self.first {
            if node == first {
                return;
            }
            let mut p = self.session.project().clone();
            let id = scene::connect(&mut p, [first, node], self.spatial.bends.clone());
            if !self.canvas.bends.is_empty() {
                p.layout
                    .sheet
                    .as_mut()
                    .unwrap()
                    .routes
                    .insert(id, self.canvas.bends.clone());
            }
            if !self.edit(Command::Replace(p), t) {
                return;
            }
            if !self.chain_wires {
                self.select(Some(id));
                return;
            }
            self.canvas.bends.clear();
            self.spatial.bends.clear();
        }
        {
            self.spatial.wire_z = self.session.project().layout.positions[&node][2];
            self.first = Some(node);
            self.select(Some(node));
        }
    }
    pub fn objects(&self) -> Vec<Object> {
        if self.spatial.selection.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.spatial.selection.clone()
        }
    }
    pub fn pivot(&self) -> Option<V3> {
        let p = self
            .spatial
            .preview
            .as_ref()
            .unwrap_or(self.session.project());
        if self.spatial.selection.len() == 1
            && let Some(c) = self.component()
        {
            return Some(voltspace_render::body_center(p, c));
        }
        let nodes = scene::nodes(p, &self.objects());
        if nodes.is_empty() {
            let w = p
                .circuit
                .wires
                .iter()
                .find(|w| Some(w.id) == self.selected)?;
            return Some(
                w.nodes
                    .map(|i| V3::from_array(p.layout.positions[&i]))
                    .into_iter()
                    .sum::<V3>()
                    * 0.5,
            );
        }
        Some(
            nodes
                .iter()
                .map(|id| V3::from_array(p.layout.positions[id]))
                .sum::<V3>()
                / nodes.len() as f32,
        )
    }
    pub(super) fn focus(&mut self) {
        if let Some(pt) = self.pivot() {
            self.spatial.target = pt;
            self.zoom = 2.;
        }
    }
    pub(super) fn group_selection(&mut self, ungroup: bool, t: Words) {
        let mut p = self.session.project().clone();
        if ungroup {
            scene::ungroup(&mut p, &self.spatial.selection);
        } else {
            scene::group(&mut p, &self.spatial.selection);
        }
        if &p != self.session.project() {
            self.edit(Command::Replace(p), t);
        }
    }
    fn paste(&mut self, src: &Project, selection: &[Object], t: Words) {
        if selection.is_empty() {
            return;
        }
        let mut p = self.session.project().clone();
        let pins = scene::nodes(src, selection);
        let mut offset = 0.75;
        while offset < 1000.
            && pins.iter().any(|n| {
                let [x, y, z] = src.layout.positions[n];
                p.layout
                    .positions
                    .values()
                    .any(|v| *v == [x + offset, y + offset, z])
            })
        {
            offset += 0.75;
        }
        let ids = scene::paste(&mut p, src, selection, [offset, offset, 0.]);
        if self.edit(Command::Replace(p), t) {
            self.select(ids.first().copied());
            self.spatial.selection = ids;
            self.set_tool(Tool::Move);
        }
    }
}
impl Editor {
    pub(super) fn clipboard_action(&mut self, key: Key, t: Words) {
        let d = self.doc();
        match key {
            Key::C if !d.spatial.selection.is_empty() => {
                self.clipboard = Some((d.session.project().clone(), d.spatial.selection.clone()))
            }
            Key::V => {
                if let Some((src, ids)) = self.clipboard.clone() {
                    self.doc_mut().paste(&src, &ids, t);
                }
            }
            Key::D => {
                let (src, ids) = (d.session.project().clone(), d.spatial.selection.clone());
                self.doc_mut().paste(&src, &ids, t);
            }
            _ => {}
        }
    }
    pub(super) fn spatial_keys(&mut self, ctx: &Context, t: Words) -> bool {
        let key = |key| ctx.input(|i| i.key_pressed(key));
        if ctx.input(|i| i.modifiers.command) {
            if key(Key::G) {
                self.doc_mut()
                    .group_selection(ctx.input(|i| i.modifiers.shift), t);
                return true;
            }
            for k in [Key::C, Key::V, Key::D] {
                if key(k) {
                    self.clipboard_action(k, t);
                    return true;
                }
            }
        } else if key(Key::H) {
            self.doc_mut().focus();
            return true;
        } else if self.doc().tool == Tool::Wire
            && self.doc().first.is_some()
            && (key(Key::PageUp) || key(Key::PageDown))
        {
            let delta = if key(Key::PageUp) { 0.25 } else { -0.25 };
            self.doc_mut().spatial.wire_z =
                (self.doc().spatial.wire_z + delta).clamp(-1000., 1000.);
            return true;
        } else if key(Key::Backspace) {
            self.doc_mut().spatial.bends.pop();
            return true;
        }
        false
    }
    pub(super) fn selection_menu(&mut self, ui: &mut Ui, t: Words) {
        let n = self.doc().spatial.selection.len();
        let grouped = self
            .doc()
            .session
            .project()
            .layout
            .groups
            .values()
            .any(|g| g.iter().any(|id| self.doc().spatial.selection.contains(id)));
        for (name, k, hint, enabled) in [
            (t.copy, Key::C, "Ctrl+C", n > 0),
            (t.paste, Key::V, "Ctrl+V", self.clipboard.is_some()),
            (t.duplicate_part, Key::D, "Ctrl+D", n > 0),
        ] {
            if ui
                .add_enabled(enabled, Button::new(name).shortcut_text(hint))
                .clicked()
            {
                self.clipboard_action(k, t);
                ui.close();
            }
        }
        for (label, hint, enabled, ungroup) in [
            (t.group, "Ctrl+G", n > 1, false),
            (t.ungroup, "Ctrl+Shift+G", grouped, true),
        ] {
            if ui
                .add_enabled(enabled, Button::new(label).shortcut_text(hint))
                .clicked()
            {
                self.doc_mut().group_selection(ungroup, t);
                ui.close();
            }
        }
    }
    pub(super) fn camera_menu(&mut self, ui: &mut Ui, t: Words) {
        if ui
            .add_enabled(
                self.doc().selected.is_some(),
                Button::new(t.focus).shortcut_text("H"),
            )
            .clicked()
        {
            self.doc_mut().focus();
            ui.close();
        }
        ui.menu_button(t.camera, |ui| {
            for (name, yaw, pitch) in [
                (t.top, 0., FRAC_PI_2),
                (t.bottom, 0., -FRAC_PI_2),
                (t.side, FRAC_PI_2, 0.),
                (t.left_view, -FRAC_PI_2, 0.),
                (t.front, 0., 0.),
                (t.back_view, PI, 0.),
            ] {
                if ui.button(name).clicked() {
                    self.doc_mut().yaw = yaw;
                    self.doc_mut().pitch = pitch;
                    ui.close();
                }
            }
        });
    }
    pub(super) fn spatial_properties(&mut self, ui: &mut Ui) {
        let t = self.t();
        let mut surface = self.doc().session.project().layout.surface;
        let surfaces = [
            (Surface::Space, t.space),
            (Surface::Bench, t.bench),
            (Surface::Pcb, t.pcb),
            (Surface::Breadboard, t.breadboard),
        ];
        ui.horizontal(|ui| {
            ui.label(t.surface);
            ComboBox::from_id_salt("surface")
                .width(ui.available_width())
                .selected_text(surfaces.iter().find(|(s, _)| *s == surface).unwrap().1)
                .show_ui(ui, |ui| {
                    for (s, label) in surfaces {
                        ui.selectable_value(&mut surface, s, label);
                    }
                });
        });
        if surface != self.doc().session.project().layout.surface {
            let mut p = self.doc().session.project().clone();
            p.layout.surface = surface;
            self.doc_mut().edit(Command::Replace(p), t);
        }
        ui.horizontal(|ui| {
            ui.label(t.quality);
            let modes = [t.fast, "4× MSAA", t.high];
            ComboBox::from_id_salt("quality")
                .width(ui.available_width())
                .selected_text(modes[self.layout.quality as usize])
                .show_ui(ui, |ui| {
                    for (i, s) in modes.into_iter().enumerate() {
                        let option = ui.selectable_value(&mut self.layout.quality, i as u8, s);
                        if i == 0 {
                            option.on_hover_text(if self.settings.english {
                                "For slower PCs. Simplified resistor bodies, shadows and MSAA off."
                            } else {
                                "Для слабых ПК. Упрощённые корпуса резисторов, без теней и MSAA."
                            });
                        }
                    }
                });
        });
        let d = self.doc_mut();
        if d.spatial.selection.len() > 1 {
            ui.label(format!(
                "{}  {}",
                t.selected_count,
                d.spatial.selection.len()
            ));
        }
        let p = d.session.project();
        if let Some(w) = p.circuit.wires.iter().find(|w| Some(w.id) == d.selected) {
            let mut route = p.layout.routes.get(&w.id).cloned().unwrap_or_default();
            let old = route.clone();
            let mut remove = None;
            let mut junction = None;
            ui.separator();
            ui.label(t.route);
            for (i, pt) in route.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.monospace(format!("{:02}", i + 1));
                    let width = (ui.available_width() - 62.) / 3.;
                    for (axis, x) in ["X", "Y", "Z"].into_iter().zip(pt) {
                        ui.add_sized(
                            [width, 20.],
                            DragValue::new(x)
                                .speed(0.025)
                                .range(-1000.0..=1000.)
                                .max_decimals(3),
                        )
                        .on_hover_text(axis);
                    }
                    if ui.small_button("+").on_hover_text(t.junction).clicked() {
                        junction = Some(i);
                    }
                    if ui.small_button("×").on_hover_text(t.remove).clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                route.remove(i);
            }
            if ui
                .add_enabled(route.len() < 128, Button::new(t.add_bend))
                .clicked()
            {
                let a = route
                    .last()
                    .copied()
                    .unwrap_or(p.layout.positions[&w.nodes[0]]);
                let b = p.layout.positions[&w.nodes[1]];
                route.push(std::array::from_fn(|i| (a[i] + b[i]) * 0.5));
            }
            if let Some(i) = junction {
                let mut next = p.clone();
                match scene::junction(&mut next, w.id, i) {
                    Ok(id) => {
                        if d.edit(Command::Replace(next), t) {
                            d.select(Some(id));
                        }
                    }
                    Err(e) => d.report(e),
                }
            } else if route != old {
                let mut next = p.clone();
                if route.is_empty() {
                    next.layout.routes.remove(&w.id);
                } else {
                    next.layout.routes.insert(w.id, route);
                }
                d.edit(Command::Replace(next), t);
            }
        }
        ui.separator();
    }
}
