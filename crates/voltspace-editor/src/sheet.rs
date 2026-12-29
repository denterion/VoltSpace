use super::*;
use voltspace_project::sheet::{Point, Sheet};
use voltspace_render::diagram::Diagram;
mod routing;

/// One entry per document, including a failed search. Sheet edits invalidate it.
#[derive(Default)]
pub(super) struct WirePreview {
    nodes: Option<[Object; 2]>,
    bends: Option<Vec<Point>>,
}
impl WirePreview {
    pub(super) fn path(&mut self, p: &Project, nodes: [Object; 2]) -> Option<&[Point]> {
        if self.nodes != Some(nodes) {
            let sheet = p.layout.sheet.as_deref()?;
            self.bends = routing::plan(p, sheet, nodes, None).filter(|bends| {
                sheet.routes.values().map(Vec::len).sum::<usize>() + bends.len() <= 4096
            });
            self.nodes = Some(nodes);
        }
        self.bends.as_deref()
    }
}

impl Document {
    pub(super) fn plan_wire(&mut self, node: Object, t: Words) {
        let Some(start) = self.first else {
            return;
        };
        if start == node || !self.canvas.bends.is_empty() {
            return;
        }
        match self
            .wire_preview
            .path(self.session.project(), [start, node])
        {
            Some(bends) => self.canvas.bends.extend_from_slice(bends),
            None => self.note(t.route_default),
        }
    }

    pub(super) fn reroute_wire(&mut self, id: Object, t: Words) {
        let p = self.session.project();
        let Some(w) = p.circuit.wires.iter().find(|w| w.id == id) else {
            return;
        };
        let mut sheet = p.schematic().unwrap();
        if sheet.buses.contains_key(&id) {
            return;
        }
        let Some(bends) = routing::plan(p, &sheet, w.nodes, Some(id)) else {
            self.report(t.route_failed);
            return;
        };
        if bends.is_empty() {
            sheet.routes.remove(&id);
        } else {
            sheet.routes.insert(id, bends);
        }
        self.edit_sheet(sheet, t);
    }
    pub fn edit_sheet(&mut self, sheet: Sheet, t: Words) {
        let mut p = self.session.project().clone();
        if p.layout.sheet.as_deref() != Some(&sheet) {
            p.set_sheet(sheet);
            self.edit(Command::Replace(p), t);
        }
    }
    pub fn arrange(&mut self, t: Words) {
        let p = self.session.project();
        match Sheet::arrange(&p.circuit, p.simulation) {
            Ok(mut sheet) => {
                if let Some(old) = &p.layout.sheet {
                    sheet.ansi = old.ansi;
                    sheet.buses = old.buses.clone();
                }
                self.edit_sheet(sheet, t);
                self.canvas = Canvas::default();
                self.canvas.request_fit = true;
            }
            Err(e) => self.report(e),
        }
    }
    pub fn rotate_sheet(&mut self, t: Words) {
        let mut s = self.session.project().schematic().unwrap();
        let ids = &self.spatial.selection;
        if ids.is_empty() {
            return;
        }
        let mut bounds = Rect::NOTHING;
        for id in ids {
            bounds.extend_with(s.parts[id].center.into());
        }
        let center = bounds.center();
        for id in ids {
            let part = s.parts.get_mut(id).unwrap();
            let delta = Pos2::from(part.center) - center;
            part.center = (center + vec2(-delta.y, delta.x)).into();
            part.turn = (part.turn + 1) % 4;
        }
        self.edit_sheet(s, t);
    }
    pub fn place_sheet(&mut self, kind: Option<usize>, at: Point, t: Words) {
        let mut p = self.session.project().clone();
        let i = (0..)
            .find(|&i| {
                let x = (i % 8) as f32 * 3.;
                let y = (i / 8) as f32 * 3.;
                p.layout
                    .positions
                    .values()
                    .all(|pt| (pt[0] - x).abs() > 1.4 || (pt[1] - y).abs() > 1.4)
            })
            .unwrap();
        let pos = [(i % 8) as f32 * 3., (i / 8) as f32 * 3., 0.];
        let id = if let Some(k) = kind {
            let Some(spec) = self.library.get(k) else {
                return;
            };
            let id = scene::place_spec(&mut p, spec, pos);
            p.layout
                .sheet
                .as_mut()
                .unwrap()
                .parts
                .get_mut(&id)
                .unwrap()
                .center = at;
            id
        } else {
            let id = Object::new_v4();
            p.circuit.nodes.push(ElectricalNode {
                id,
                name: self.name("N"),
            });
            p.layout.positions.insert(id, pos);
            p.layout.sheet.as_mut().unwrap().anchors.insert(id, at);
            id
        };
        if self.edit(Command::Replace(p), t) {
            self.select(Some(id));
            self.set_tool(Tool::Select);
        }
    }
    pub fn junction_sheet(&mut self, wire: Object, index: usize, at: Point, t: Words) {
        let mut p = self.session.project().clone();
        let mut sheet = p.schematic().unwrap();
        let diagram = Diagram::new(&p, &sheet, None);
        let path = &diagram.paths[&wire];
        if index + 1 >= path.len()
            || path.first() == Some(&at.into())
            || path.last() == Some(&at.into())
        {
            return;
        }
        let [a, b] = p.circuit.wires.iter().find(|w| w.id == wire).unwrap().nodes;
        // Split the first spatial segment without changing its shape.
        let start = p.layout.positions[&a];
        let end = p.layout.positions[&b];
        let route = p.layout.routes.entry(wire).or_default();
        let next = route.first().copied().unwrap_or(end);
        route.insert(0, std::array::from_fn(|i| (start[i] + next[i]) * 0.5));
        match scene::junction(&mut p, wire, 0) {
            Ok(id) => {
                let other = p.circuit.wires.last().unwrap().id;
                sheet.anchors.insert(id, at);
                sheet.routes.insert(
                    wire,
                    path[1..index + 1].iter().map(|p| [p.x, p.y]).collect(),
                );
                sheet.routes.insert(
                    other,
                    path[index + 1..path.len() - 1]
                        .iter()
                        .map(|p| [p.x, p.y])
                        .collect(),
                );
                sheet.buses.remove(&wire);
                p.set_sheet(sheet);
                if self.edit(Command::Replace(p), t) {
                    self.select(Some(id));
                    self.set_tool(Tool::Select);
                }
            }
            Err(e) => self.report(e),
        }
    }
    pub fn sheet_action(&mut self, action: Interaction, extend: bool, t: Words) {
        match action {
            Interaction::Select(id) if matches!(self.tool, Tool::Select | Tool::Move) => {
                self.pick_part(id, extend)
            }
            Interaction::Select(id) => self.hit(id, t),
            Interaction::Menu(id) => {
                if !id.is_some_and(|id| self.spatial.selection.contains(&id)) {
                    self.select(id);
                }
            }
            Interaction::Change(sheet) => self.edit_sheet(sheet, t),
            Interaction::BoxSelect(ids) => {
                self.select(ids.first().copied());
                self.spatial.selection = ids;
            }
            Interaction::Place(at) => self.place_sheet(
                if let Tool::Insert(k) = self.tool {
                    Some(k)
                } else {
                    None
                },
                at,
                t,
            ),
            Interaction::Drop(k, at) => self.place_sheet(Some(k), at, t),
            Interaction::Bend(p) => {
                if self.canvas.bends.len() < 128 {
                    self.canvas.bends.push(p);
                }
            }
            Interaction::Junction(w, i, p) => self.junction_sheet(w, i, p, t),
            Interaction::Clear => {
                self.select(None);
                self.wire_preview = Default::default();
                self.first = None;
                self.spatial.bends.clear();
                self.canvas.bends.clear();
                self.probe = None;
            }
        }
    }
    pub fn sheet_properties(&mut self, ui: &mut Ui, en: bool, t: Words) {
        let Some(id) = self.selected else {
            return;
        };
        let p = self.session.project();
        let node = p.circuit.nodes.iter().any(|n| n.id == id);
        let wire = p.circuit.wires.iter().any(|w| w.id == id);
        if !node && !wire && !p.circuit.components.iter().any(|c| c.id == id) {
            return;
        }
        let ground = p.simulation.ground == id;
        ui.horizontal(|ui| {
            ui.label(if wire {
                if en { "Bus" } else { "Шина" }
            } else if en {
                "Name"
            } else {
                "Имя"
            });
            let r = ui.add(
                TextEdit::singleline(&mut self.tag)
                    .char_limit(24)
                    .desired_width(96.),
            );
            if ui.button("OK").clicked()
                || r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
            {
                let mut p = self.session.project().clone();
                if let Some(n) = p.circuit.nodes.iter_mut().find(|n| n.id == id) {
                    n.name = self.tag.clone();
                } else if let Some(c) = p.circuit.components.iter_mut().find(|c| c.id == id) {
                    c.name = self.tag.clone();
                } else {
                    let s = p.layout.sheet.as_mut().unwrap();
                    if self.tag.is_empty() {
                        s.buses.remove(&id);
                    } else {
                        s.buses.insert(id, self.tag.clone());
                    }
                }
                self.edit(Command::Replace(p), t);
            }
        });
        if node
            && !ground
            && ui
                .button(if en {
                    "Set as ground"
                } else {
                    "Назначить землёй"
                })
                .clicked()
        {
            let mut p = self.session.project().clone();
            p.simulation.ground = id;
            p.layout.pins.retain(|n| *n != id);
            self.edit(Command::Replace(p), t);
        }
        if wire {
            let mut sheet = self.session.project().schematic().unwrap();
            if sheet.buses.contains_key(&id) {
                return;
            }
            if ui
                .button(if en {
                    "Route around symbols"
                } else {
                    "Обойти компоненты"
                })
                .clicked()
            {
                self.reroute_wire(id, t);
                return;
            }
            if sheet.routes.contains_key(&id)
                && ui
                    .button(if en {
                        "Reset 2D route"
                    } else {
                        "Сбросить трассу 2D"
                    })
                    .clicked()
            {
                sheet.routes.remove(&id);
                self.edit_sheet(sheet, t);
            }
        }
    }
}
impl Editor {
    pub fn split_view(&mut self) {
        self.split = true;
        self.settings.view_3d = false;
        self.doc_mut().canvas.request_fit = true;
    }
    pub(super) fn rotate_active(&mut self, t: Words) {
        if self.settings.view_3d {
            self.doc_mut().rotate(t);
        } else {
            self.doc_mut().rotate_sheet(t);
        }
    }
}
