use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Hash)]
pub(super) enum Dock {
    Library,
    Properties,
    Results,
}
impl Dock {
    fn title(self, t: Words) -> &'static str {
        match self {
            Self::Library => t.library,
            Self::Properties => t.inspector,
            Self::Results => t.output,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) enum Output {
    Scope,
    #[default]
    Graph,
    Table,
    Console,
    Errors,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct PanelConfig {
    pub hidden: bool,
    pub floating: bool,
    pub size: f32,
    pub rect: [f32; 4],
}
impl PanelConfig {
    fn new(size: f32, rect: [f32; 4]) -> Self {
        Self {
            size,
            rect,
            hidden: false,
            floating: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct LayoutConfig {
    pub panels: [PanelConfig; 3],
    pub swapped: bool,
    pub light: bool,
    pub scale: u16,
    pub favorites: [bool; 3],
    pub more_favorites: [bool; 2],
    pub starred: std::collections::BTreeSet<String>,
    pub intro_seen: bool,
    pub quality: u8,
    pub ortho: bool,
    pub snap: bool,
    pub output: Output,
}
impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            panels: [
                PanelConfig::new(225., [32., 90., 245., 460.]),
                PanelConfig::new(267., [640., 90., 282., 460.]),
                PanelConfig::new(0., [265., 330., 620., 206.]),
            ],
            swapped: false,
            light: false,
            scale: 100,
            favorites: [false; 3],
            more_favorites: [false; 2],
            starred: Default::default(),
            intro_seen: false,
            quality: 2,
            ortho: false,
            snap: true,
            output: Output::Graph,
        }
    }
}
impl LayoutConfig {
    pub fn favorite(&self, i: usize, id: &str) -> bool {
        if i < 3 {
            self.favorites[i]
        } else {
            if i < 5 {
                self.more_favorites[i - 3]
            } else {
                self.starred.contains(id)
            }
        }
    }
    pub fn reset_panels(&mut self) {
        self.panels = Self::default().panels;
        self.swapped = false;
    }
    pub fn panel(&mut self, d: Dock) -> &mut PanelConfig {
        &mut self.panels[d as usize]
    }
    pub fn load() -> VsResult<Self> {
        if !Path::new(LAYOUT).exists() {
            return Ok(Self::default());
        }
        let mut l: Self = serde_json::from_slice(&std::fs::read(LAYOUT)?)
            .map_err(|e| Error::Json(e.to_string()))?;
        l.scale = l.scale.clamp(80, 150);
        l.quality = l.quality.min(2);
        for p in &l.panels {
            if !(0.0..=10000.).contains(&p.size)
                || p.rect.iter().any(|v| v.abs() > 10000.)
                || p.rect[2] < 1.
                || p.rect[3] < 1.
            {
                return Err(Error::Invalid("panel"));
            }
        }
        Ok(l)
    }
    pub fn save(&self) -> VsResult<()> {
        write_atomic(
            Path::new(LAYOUT),
            &serde_json::to_vec_pretty(self).map_err(|e| Error::Json(e.to_string()))?,
        )
    }
}

impl Editor {
    pub(super) fn style(&mut self, ctx: &Context) {
        let native = ctx.viewport_rect().size() * ctx.zoom_factor();
        let zoom = (self.layout.scale as f32 / 100.)
            .min(native.x / 950.)
            .min(native.y / 550.)
            .max(0.5);
        if (ctx.zoom_factor() - zoom).abs() > 0.002 {
            ctx.set_zoom_factor(zoom);
        }
        let light = self.layout.light;
        self.palette = Palette::new(light);
        let p = self.palette;
        ctx.global_style_mut(|s| {
            let v = &mut s.visuals;
            *v = if light {
                Visuals::light()
            } else {
                Visuals::dark()
            };
            v.panel_fill = p.panel;
            v.window_fill = p.panel;
            v.faint_bg_color = p.strip;
            v.weak_text_color = Some(p.dim);
            v.window_stroke = Stroke::new(1., p.line);
            v.widgets.open.weak_bg_fill = p.active;
            v.widgets.open.fg_stroke.color = p.ink;
            v.widgets.hovered.fg_stroke.color = p.ink;
            v.widgets.active.fg_stroke.color = p.ink;
            v.widgets.hovered.bg_stroke = Stroke::new(1., p.sky);
            v.widgets.active.bg_stroke = Stroke::new(1., p.mint);
            v.widgets.inactive.bg_stroke = Stroke::NONE;
            v.extreme_bg_color = p.bg;
            v.window_corner_radius = 2.into();
            v.menu_corner_radius = 2.into();
            v.widgets.noninteractive.bg_stroke = Stroke::new(1., p.line);
            v.widgets.noninteractive.fg_stroke.color = p.ink;
            v.widgets.inactive.fg_stroke.color = p.ink;
            v.widgets.inactive.weak_bg_fill = p.strip;
            v.widgets.hovered.weak_bg_fill = p.active;
            v.widgets.active.weak_bg_fill = p.active;
            v.selection.bg_fill = p.active;
            v.selection.stroke = Stroke::new(1., p.sky);
            for w in [
                &mut v.widgets.noninteractive,
                &mut v.widgets.inactive,
                &mut v.widgets.hovered,
                &mut v.widgets.active,
                &mut v.widgets.open,
            ] {
                w.corner_radius = 2.into();
                w.expansion = 0.;
            }
            s.spacing.item_spacing = vec2(5., 4.);
            s.spacing.button_padding = vec2(6., 3.);
            s.spacing.interact_size.y = 22.;
            s.spacing.indent = 10.;
            s.spacing.scroll.fade.strength = 0.;
            s.spacing.combo_width = 70.;
            for (style, font) in [
                (TextStyle::Body, FontId::proportional(14.)),
                (TextStyle::Button, FontId::proportional(14.)),
                (TextStyle::Monospace, FontId::monospace(13.5)),
                (TextStyle::Heading, FontId::proportional(16.)),
            ] {
                s.text_styles.insert(style, font);
            }
        });
    }
    pub(super) fn docks(&mut self, root: &mut Ui, view: &mut View) {
        let size = root.available_size();
        let (l, r) = if self.layout.swapped {
            (Dock::Properties, Dock::Library)
        } else {
            (Dock::Library, Dock::Properties)
        };
        let mut edges = Vec::new();
        for d in [l, r, Dock::Results] {
            let spec = self.layout.panel(d).clone();
            if spec.floating && !spec.hidden {
                continue;
            }
            let bottom = d == Dock::Results;
            let automatic = (size.y * 0.28).clamp(170., 340.).round();
            let ideal = if bottom && spec.size == 0. {
                automatic
            } else {
                spec.size
            };
            let key = Id::new((
                "dock",
                d,
                spec.hidden,
                self.layout_epoch,
                if bottom { automatic as i32 } else { 0 },
            ));
            let (mut panel, min, max) = if bottom {
                (Panel::bottom(key), 128., (size.y * 0.49).max(128.))
            } else {
                let min = if d == Dock::Library { 189. } else { 219. };
                (
                    if d == l {
                        Panel::left(key)
                    } else {
                        Panel::right(key)
                    },
                    min,
                    (size.x * 0.285).max(min),
                )
            };
            let folded = spec.hidden;
            if folded {
                panel = panel.exact_size(27.).resizable(false);
            } else {
                panel = panel.exact_size(ideal.clamp(min, max)).resizable(false);
            }
            let frame = Frame::NONE.fill(self.palette.panel);
            let response = panel
                .frame(frame)
                .show(root, |ui| {
                    if folded {
                        let t = self.t();
                        ui.horizontal(|ui| {
                            if button(ui, Icon::Expand, t.expand, false, true).clicked() {
                                self.layout.panel(d).hidden = false;
                            }
                            if bottom {
                                ui.label(d.title(t));
                            }
                        });
                    } else {
                        ui.set_min_size(ui.available_size());
                        self.panel_contents(ui, d, false);
                    }
                })
                .response;
            if !folded {
                edges.push((d, response.rect, min, max));
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(root, |ui| self.workspace(ui, view));
        // Register splitters last so the canvas cannot intercept a drag on the seam.
        for (d, rect, min, max) in edges {
            let (a, b, icon) = if d == l {
                (
                    rect.right_top(),
                    rect.right_bottom(),
                    CursorIcon::ResizeHorizontal,
                )
            } else if d == r {
                (
                    rect.left_top(),
                    rect.left_bottom(),
                    CursorIcon::ResizeHorizontal,
                )
            } else {
                (
                    rect.left_top(),
                    rect.right_top(),
                    CursorIcon::ResizeVertical,
                )
            };
            let edge = root
                .interact(
                    Rect::from_two_pos(a, b).expand(3.),
                    Id::new(("split", d)),
                    Sense::drag(),
                )
                .on_hover_cursor(icon);
            if edge.hovered() || edge.dragged() {
                root.painter()
                    .line_segment([a, b], Stroke::new(1.5, self.palette.sky));
            }
            if (edge.dragged() || edge.drag_stopped())
                && let Some(at) = edge.interact_pointer_pos()
            {
                let size = if d == l {
                    at.x - rect.left()
                } else if d == r {
                    rect.right() - at.x
                } else {
                    rect.bottom() - at.y
                };
                self.layout.panel(d).size = size.clamp(min, max);
            }
        }
        for d in [l, r, Dock::Results] {
            let spec = self.layout.panel(d).clone();
            if !spec.floating || spec.hidden {
                continue;
            }
            let [x, y, w, h] = spec.rect;
            let response = Window::new(d.title(self.t()))
                .id(Id::new(("float", d, self.layout_epoch)))
                .default_pos(pos2(x, y))
                .default_size(vec2(w, h))
                .min_width(if d == Dock::Results { 390. } else { 210. })
                .min_height(140.)
                .collapsible(false)
                .frame(Frame::window(root.style()).inner_margin(5))
                .show(root.ctx(), |ui| {
                    let size = ui.available_size();
                    ui.set_min_size(size);
                    self.panel_contents(ui, d, true)
                });
            if let Some(window) = response
                && root.input(|i| i.pointer.any_down() || i.pointer.any_released())
            {
                let rect = window.response.rect;
                self.layout.panel(d).rect = [
                    rect.min.x,
                    rect.min.y,
                    window.inner.map_or(w, |s| s.x),
                    window.inner.map_or(h, |s| s.y),
                ];
            }
        }
    }
    fn panel_contents(&mut self, ui: &mut Ui, d: Dock, floating: bool) -> Vec2 {
        let t = self.t();
        let p = self.palette;
        let size = ui.available_size();
        let bottom = d == Dock::Results;
        let (rect, _) = ui.allocate_exact_size(vec2(size.x, 28.), Sense::hover());
        ui.painter().rect_filled(rect, 0, p.panel);
        ui.painter()
            .hline(rect.x_range(), rect.bottom(), Stroke::new(1., p.line));
        let mut header = ui.new_child(
            UiBuilder::new()
                .max_rect(rect.shrink2(vec2(3., 1.)))
                .layout(Layout::right_to_left(Align::Center)),
        );
        if button(&mut header, Icon::Collapse, t.collapse, false, true).clicked() {
            self.layout.panel(d).hidden = true;
        }
        if button(
            &mut header,
            if floating { Icon::Dock } else { Icon::Detach },
            if floating { t.dock } else { t.detach },
            false,
            true,
        )
        .clicked()
        {
            self.layout.panel(d).floating = !floating;
            self.layout_epoch += 1;
        }
        let grip = header.available_rect_before_wrap();
        let mut title = header.new_child(
            UiBuilder::new()
                .max_rect(grip)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let drag = title
            .allocate_response(
                vec2(if bottom { 14. } else { grip.width() }, 23.),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::Grab);
        for i in 0..3 {
            for j in 0..2 {
                title.painter().circle_filled(
                    drag.rect.min + vec2(5. + 4. * j as f32, 7. + 4. * i as f32),
                    1.,
                    p.dim,
                );
            }
        }
        if !floating
            && drag.drag_stopped()
            && let Some(at) = drag.interact_pointer_pos()
        {
            let panel = self.layout.panel(d);
            panel.floating = true;
            panel.rect = [at.x - 20., at.y - 15., size.x, size.y];
            self.layout_epoch += 1;
        }
        if bottom {
            self.output_tabs(&mut title);
        } else {
            title.painter().text(
                drag.rect.left_center() + vec2(19., 0.),
                Align2::LEFT_CENTER,
                d.title(t),
                FontId::proportional(14.),
                p.ink,
            );
        }
        let rect = ui.available_rect_before_wrap().shrink2(vec2(8., 3.));
        let mut body = ui.new_child(UiBuilder::new().max_rect(rect));
        body.set_clip_rect(rect.intersect(ui.clip_rect()));
        if bottom {
            self.results(&mut body);
        } else {
            ScrollArea::vertical()
                .id_salt(("scroll", d))
                .auto_shrink([false, false])
                .show(&mut body, |ui| match d {
                    Dock::Library => self.library(ui),
                    Dock::Properties => self.inspector(ui),
                    _ => unreachable!(),
                });
        }
        size
    }
}
