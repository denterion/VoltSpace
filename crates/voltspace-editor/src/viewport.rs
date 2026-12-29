use super::*;
use voltspace_instruments::voltage;

impl Editor {
    fn project_tabs(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        ui.spacing_mut().item_spacing.x = 2.;
        if button(ui, Icon::Add, t.blank, false, true).clicked() {
            self.create(false);
        }
        let mut close = None;
        ScrollArea::horizontal().id_salt("projects").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, d) in self.tabs.iter().enumerate() {
                    let selected = i == self.active;
                    let name = if d.session.project().name == "Divider 01" && d.file == "divider" {
                        t.example
                    } else {
                        &d.file
                    };
                    let mut label = name.chars().take(24).collect::<String>();
                    if d.dirty() {
                        label.push_str(" *");
                    }
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            let tab = ui
                                .selectable_label(
                                    selected,
                                    RichText::new(label).color(if selected {
                                        p.ink
                                    } else {
                                        p.dim
                                    }),
                                )
                                .on_hover_text(format!("{}.voltspace", d.file));
                            if tab.clicked() {
                                self.active = i;
                            }
                            if tab.middle_clicked()
                                || button(ui, Icon::Close, t.close_tab, false, true).clicked()
                            {
                                close = Some(i);
                            }
                            if selected {
                                ui.painter().hline(
                                    tab.rect.x_range(),
                                    tab.rect.bottom() + 2.,
                                    Stroke::new(2., p.sky),
                                );
                            }
                            ui.separator();
                        });
                    });
                }
            });
        });
        if let Some(i) = close {
            self.close(i, false);
        }
    }
    fn canvas_menu(&mut self, response: Response, three: bool, t: Words) {
        response.context_menu(|ui| {
            if three {
                self.camera_menu(ui, t);
                ui.separator();
            }
            self.selection_menu(ui, t);
            ui.separator();
            if ui.button(t.fit).clicked() {
                self.doc_mut().reset();
                ui.close();
            }
            if ui.button(t.node).clicked() {
                self.tool(Tool::Node);
                ui.close();
            }
            if ui.button(t.wire).clicked() {
                self.tool(Tool::Wire);
                ui.close();
            }
            if ui.button(t.probe).clicked() {
                self.tool(Tool::Probe);
                ui.close();
            }
            if let Some(id) = self.doc().selected {
                ui.separator();
                if self.doc().component().is_some() && ui.button(t.rotate).clicked() {
                    if three {
                        self.doc_mut().rotate(t);
                    } else {
                        self.doc_mut().rotate_sheet(t);
                    }
                    ui.close();
                }
                if ui.button(t.remove).clicked() {
                    self.doc_mut().remove(id, t);
                    ui.close();
                }
            }
        });
    }
    pub(super) fn workspace(&mut self, ui: &mut Ui, view: &mut View) {
        let t = self.t();
        let p = self.palette;
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 29.), Sense::hover());
        ui.painter().rect_filled(bar, 0, p.panel);
        let mut tabs = ui.new_child(
            UiBuilder::new()
                .max_rect(bar.shrink2(vec2(4., 1.)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        self.project_tabs(&mut tabs);
        let area = ui.available_rect_before_wrap();
        ui.painter().rect_filled(
            Rect::from_min_max(bar.left_bottom(), area.right_top()),
            0,
            p.panel,
        );
        ui.painter()
            .hline(bar.x_range(), area.top() - 0.5, Stroke::new(1., p.line));
        let screen = ui.ctx().viewport_rect();
        let three = self.settings.view_3d || self.split;
        let mut rect = area;
        if self.split {
            rect.min.x = area.center().x + 1.;
            if ui.input(|i| i.pointer.any_pressed())
                && let Some(p) = ui.input(|i| i.pointer.hover_pos())
                && area.contains(p)
            {
                self.settings.view_3d = rect.contains(p);
            }
            ui.painter()
                .vline(area.center().x, area.y_range(), Stroke::new(2., p.line));
        }
        if !three || self.split {
            let mut plane = area;
            if self.split {
                plane.max.x = area.center().x - 1.;
            }
            let mut child = ui.new_child(UiBuilder::new().max_rect(plane).id_salt("drawing"));
            child.set_clip_rect(plane.intersect(ui.clip_rect()));
            let grid = !self.settings.hide_grid;
            let snap = self.layout.snap && !ui.input(|i| i.modifiers.alt);
            let d = self.doc_mut();
            let drawing = Drawing {
                logic: &d.logic.view,
                project: d.session.project(),
                selected: d.selected,
                selection: &d.spatial.selection,
                result: d.result.as_ref().and_then(|r| r.as_ref().ok()),
                grid,
                placing: matches!(d.tool, Tool::Insert(_)),
                node: d.tool == Tool::Node,
                wiring: d.tool == Tool::Wire,
                moving: matches!(d.tool, Tool::Move | Tool::Select),
                snap,
                first: d.first,
                palette: p,
            };
            let preview = &mut d.wire_preview;
            let project = d.session.project();
            let (response, action) = d.canvas.draw_routed(&mut child, drawing, move |nodes| {
                preview.path(project, nodes).ok_or(t.route_default)
            });
            if let Some(action) = action {
                d.sheet_action(action, ui.input(|i| i.modifiers.shift), t);
            }
            if let Some([a, b]) = d.probe
                && let Some(v) = d.readings().and_then(|s| voltage(s, [a, b]))
            {
                let names = [a, b].map(|id| {
                    &d.session
                        .project()
                        .circuit
                        .nodes
                        .iter()
                        .find(|n| n.id == id)
                        .unwrap()
                        .name
                });
                ui.painter_at(plane).text(
                    plane.left_top() + vec2(12., 10.),
                    Align2::LEFT_TOP,
                    format!("U({},{}) = {}", names[0], names[1], quantity(v, "V")),
                    FontId::monospace(14.),
                    p.mint,
                );
            }
            self.canvas_menu(response, false, t);
        }
        if three {
            let response = self.canvas_3d(ui, view, rect);
            self.canvas_menu(response, true, t);
        }
        let corner = rect.right_top() + vec2(-47., 45.);
        let cube = Rect::from_center_size(corner, Vec2::splat(75.));
        let control = ui.interact(cube, ui.id().with("cube"), Sense::click());
        let d = self.doc();
        let yaw = if three { d.yaw } else { 0.55 };
        let pitch = if three { d.pitch } else { 0.56 };
        if let Some((yaw, pitch)) = orientation(ui, &control, yaw, pitch, t, p) {
            self.view(true);
            self.doc_mut().yaw = yaw;
            self.doc_mut().pitch = pitch;
        }
        if three {
            let projection = if self.layout.ortho {
                t.ortho
            } else {
                t.perspective
            };
            if ui
                .put(
                    Rect::from_min_size(rect.left_top() + vec2(8., 8.), vec2(128., 23.)),
                    Button::new(projection).fill(p.panel),
                )
                .clicked()
            {
                self.layout.ortho = !self.layout.ortho;
            }
        }
        if three {
            self.sync_view(view, rect, screen);
        } else {
            view.scene = None;
        }
    }
}

fn orientation(
    ui: &Ui,
    r: &Response,
    yaw: f32,
    pitch: f32,
    t: Words,
    p: Palette,
) -> Option<(f32, f32)> {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let axes = [vec2(cy, sy * sp), vec2(0., -cp), vec2(-sy, cy * sp)];
    let depths = [sy * cp, sp, cy * cp];
    let mut result = None;
    let center = r.rect.center();
    let painter = ui.painter();
    for i in 0..3 {
        if depths[i].abs() < 0.001 {
            continue;
        }
        let sign = depths[i].signum();
        let mid = center + axes[i] * sign * 17.;
        let a = axes[(i + 1) % 3] * 17.;
        let b = axes[(i + 2) % 3] * 17.;
        let points = [mid - a - b, mid + a - b, mid + a + b, mid - a + b];
        let hover = r.hover_pos().is_some_and(|at| {
            let delta = at - mid;
            let cross = |v: Vec2, w: Vec2| v.x * w.y - v.y * w.x;
            let det = cross(a, b).abs();
            cross(delta, a).abs() <= det && cross(delta, b).abs() <= det
        });
        let fill = if hover {
            p.active
        } else {
            [p.panel, p.line, p.strip][i]
        };
        painter.add(Shape::convex_polygon(
            points.to_vec(),
            fill,
            Stroke::new(1., p.dim),
        ));
        if depths[i].abs() > 0.33 {
            painter.text(
                mid,
                Align2::CENTER_CENTER,
                ["X", "Z", "Y"][i],
                FontId::monospace(12.),
                [p.danger, p.mint, p.sky][i],
            );
        }
        if hover {
            r.clone().on_hover_text(if sign > 0. {
                [t.side, t.top, t.front][i]
            } else {
                [t.left_view, t.bottom, t.back_view][i]
            });
            if r.clicked() {
                result = Some(
                    [
                        (sign * std::f32::consts::FRAC_PI_2, 0.),
                        (0., sign * std::f32::consts::FRAC_PI_2),
                        (if sign > 0. { 0. } else { std::f32::consts::PI }, 0.),
                    ][i],
                );
            }
        }
    }
    if r.double_clicked() {
        return Some((0.36, 0.88));
    }
    result
}
