use super::*;
use voltspace_render::diagram::{Diagram, Ink, Mark};

pub(super) struct Start {
    initial: bool,
    demo: Project,
    solution: SimulationResult,
    r2: f64,
    guide: bool,
    video: Option<tutorial::Tutorial>,
    tour: Option<Lesson>,
}

#[derive(Clone, Copy, PartialEq)]
enum Lesson {
    Inspect,
    Adjust,
    Read,
}

pub(super) fn signature(paint: &Painter, rect: Rect, color: Color32) {
    let at = |x: f32, y: f32| rect.min + vec2(x * rect.width(), y * rect.height());
    let stroke = Stroke::new(rect.width() * 0.088, color);
    paint.line(
        vec![
            at(0.02, 0.22),
            at(0.24, 0.22),
            at(0.46, 0.86),
            at(0.73, 0.12),
            at(0.87, 0.12),
        ],
        stroke,
    );
    paint.circle_stroke(
        at(0.90, 0.12),
        rect.width() * 0.075,
        Stroke::new(rect.width() * 0.056, color),
    );
    paint.line_segment([at(0.68, 0.57), at(0.94, 0.57)], stroke);
}

fn action(ui: &mut Ui, icon: Icon, name: &str, key: &str, p: Palette) -> bool {
    let response = ui.add(
        Button::new("")
            .frame_when_inactive(false)
            .min_size(vec2(ui.available_width(), 34.)),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let rect = response.rect;
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 2, p.active);
    }
    icons::draw(
        ui.painter(),
        rect.left_center() + vec2(16., 0.),
        icon,
        p.sky,
        false,
    );
    ui.painter().text(
        rect.left_center() + vec2(38., 0.),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(15.),
        p.ink,
    );
    ui.painter().text(
        rect.right_center() - vec2(10., 0.),
        Align2::RIGHT_CENTER,
        key,
        FontId::monospace(12.),
        p.dim,
    );
    response.clicked()
}
impl Editor {
    pub fn start_page(&mut self, initial: bool) -> VsResult<()> {
        let demo = voltspace_labs::divider()?;
        let solution = voltspace_solver::solve(&demo.circuit, demo.simulation)?;
        let r2 = demo.circuit.components[2].parameter.value_si;
        self.start = Some(Start {
            initial,
            demo,
            solution,
            r2,
            guide: false,
            video: None,
            tour: (initial && !self.layout.intro_seen).then_some(Lesson::Inspect),
        });
        Ok(())
    }
    pub(super) fn start_video(&mut self) -> VsResult<()> {
        self.start_page(false)?;
        if let Some(page) = &mut self.start {
            page.video = Some(tutorial::Tutorial::new());
        }
        Ok(())
    }
    pub(super) fn start_tour(&mut self) -> VsResult<()> {
        self.start_page(false)?;
        if let Some(page) = &mut self.start {
            page.tour = Some(Lesson::Inspect);
        }
        Ok(())
    }
    pub(super) fn leave_start(&mut self) {
        if self.start.take().is_some_and(|s| s.initial)
            && self.tabs.len() > 1
            && !self.tabs[0].dirty()
        {
            self.close(0, false);
        }
    }
    pub(super) fn start_screen(&mut self, ctx: &Context) {
        let mut page = self.start.take().unwrap();
        let en = self.settings.english;
        let tr = |ru, eng| if en { eng } else { ru };
        let t = self.t();
        let p = self.palette;
        let mut resume = false;
        let mut new = false;
        let mut open = false;
        let mut lab = false;
        let mut divider = false;
        let loading = self.reopening();
        if !loading && ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.dialog.take().is_none() {
                if page.video.is_some() {
                    page.video = None;
                } else if page.guide {
                    page.guide = false
                } else if page.tour.take().is_some() {
                    self.layout.intro_seen = true;
                } else {
                    resume = true
                }
            }
        } else if !loading && self.dialog.is_none() {
            new = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::N));
            open = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O));
            if ctx.input(|i| i.key_pressed(Key::F1)) {
                page.guide = page.video.take().is_some() || !page.guide;
            }
        }
        let mut root = Ui::new(
            ctx.clone(),
            "start".into(),
            UiBuilder::new()
                .layer_id(LayerId::background())
                .max_rect(ctx.viewport_rect()),
        );
        if loading {
            root.disable();
        }
        let screen = root.max_rect();
        root.painter().rect_filled(screen, 0, p.bg);
        let width = (screen.width() * 0.25).clamp(265., 355.);
        let rail = Rect::from_min_size(screen.min, vec2(width, screen.height()));
        root.painter().rect_filled(rail, 0, p.panel);
        root.painter()
            .vline(rail.right(), rail.y_range(), Stroke::new(1., p.line));
        root.scope_builder(
            UiBuilder::new().max_rect(rail.shrink2(vec2(20., 24.))),
            |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(35.), Sense::hover());
                    signature(ui.painter(), r, p.mint);
                    ui.add_space(4.);
                    ui.label(RichText::new("VoltSpace").strong().size(24.));
                });
                ui.add_space(23.);
                new |= action(
                    ui,
                    Icon::Add,
                    tr("Новый проект", "New project"),
                    "Ctrl+N",
                    p,
                );
                open |= action(
                    ui,
                    Icon::Open,
                    tr("Открыть проект", "Open project"),
                    "Ctrl+O",
                    p,
                );
                lab = action(
                    ui,
                    Icon::Probe,
                    tr("Лабораторные работы", "Laboratory"),
                    "",
                    p,
                );
                if action(ui, Icon::Book, tr("Документация", "Documentation"), "F1", p)
                {
                    page.guide = page.video.take().is_some() || !page.guide;
                }
                if action(
                    ui,
                    Icon::Probe,
                    tr("Вводный инструктаж", "First experiment"),
                    "",
                    p,
                ) {
                    page.guide = false;
                    page.video=None;
                    page.tour = Some(Lesson::Inspect);
                }
                if action(ui,Icon::Video,tr("Видеоурок","Video tutorial"),"01:35",p){
                    page.video=Some(tutorial::Tutorial::new());
                }
                ui.add_space(12.);
                ui.separator();
                ui.add_space(8.);
                ui.label(
                    RichText::new(tr("Недавние проекты", "Recent projects"))
                        .strong()
                        .color(p.dim),
                );
                ScrollArea::vertical()
                    .max_height((ui.available_height() - 62.).max(60.))
                    .show(ui, |ui| {
                        let count = self.previous_count();
                        if page.initial && count > 0 {
                            let label = tr("Открыть прошлые вкладки", "Reopen previous tabs");
                            let hint = tr(
                                "Открыть сохранённые версии. Несохранённые изменения ищите в меню восстановления.",
                                "Open saved versions. Check Recovery for unsaved changes.",
                            );
                            if ui.button(format!("{label} ({count})")).on_hover_text(hint).clicked() {
                                self.reopen_tabs(Path::new("."));
                            }
                        }
                        self.recovery_button(ui);
                        if self.files.recent.is_empty() {
                            ui.add_space(4.);
                            ui.colored_label(
                                p.dim,
                                tr(
                                    "Здесь появятся сохранённые проекты.",
                                    "Saved projects will appear here.",
                                ),
                            );
                        }
                        for name in self.files.recent.clone() {
                            if ui
                                .add(Button::new(&name).truncate().frame_when_inactive(false))
                                .on_hover_text(format!("{name}.voltspace"))
                                .clicked()
                            {
                                self.filename = name;
                                self.io(FileAction::Load, false);
                                break;
                            }
                        }
                    });
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .button(if self.layout.light { t.dark } else { t.light })
                            .clicked()
                        {
                            self.layout.light = !self.layout.light
                        }
                        if ui
                            .button(tr("EN", "RU"))
                            .on_hover_text(t.language)
                            .clicked()
                        {
                            self.settings.english = !en
                        }
                    });
                });
            },
        );
        let area = Rect::from_min_max(rail.right_top(), screen.max);
        let bounds = Rect::from_center_size(
            area.center(),
            vec2(
                (area.width() - 80.).min(940.),
                (area.height() - 58.).min(724.),
            ),
        );
        let content = |ui: &mut Ui| {
            if let Some(video) = &mut page.video {
                if ui
                    .button(tr(
                        "Собрать самому · новая схема 2D",
                        "Try it · new 2D circuit",
                    ))
                    .clicked()
                {
                    new = true;
                    self.view(false);
                }
                if video.show(ui, en) {
                    page.video = None;
                }
                return;
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if page.guide {
                        tr("Документация", "Documentation")
                    } else if page.tour.is_some() {
                        tr("Первый опыт", "First experiment")
                    } else {
                        tr("Демонстрационные схемы", "Example circuits")
                    })
                    .size(20.)
                    .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(if page.tour.is_some() || page.guide {
                            tr("К редактору", "Editor")
                        } else {
                            tr("К редактору  ·  Esc", "Editor  ·  Esc")
                        })
                        .clicked()
                    {
                        resume = true;
                    }
                });
            });
            ui.add_space(9.);
            if let Some(error) = &self.doc().error {
                ui.colored_label(p.danger, error);
            }
            if page.guide {
                ui.separator();
                ScrollArea::vertical().show(ui,|ui|{
                    for (title,body) in [
                        (tr("01   Сборка схемы","01   Build a circuit"),t.manual),
                        (tr("02   Пространственная сцена","02   3D workspace"),t.controls3),
                        (tr("03   Расчёт и измерения","03   Analysis and measurement"),tr("F5 запускает расчёт, пробел приостанавливает его, F6 останавливает. Выберите компонент для просмотра напряжения, тока и мощности. Во вкладке «Графики» наведите указатель на кривую, чтобы прочитать точку.","F5 runs the simulation, Space pauses it and F6 stops it. Select a component to inspect voltage, current and power. Hover the plot to read a sample.")),
                        (tr("04   Проекты","04   Projects"),tr("Ctrl+S сохраняет .voltspace в рабочей папке. Для открытия укажите имя без расширения или перетащите файл в окно. После сбоя используйте меню восстановления.","Ctrl+S saves a .voltspace file in the working directory. Enter a name without the extension or drop a file on the window. After a crash use Recovery."))]{
                        ui.add_space(14.);ui.colored_label(p.sky,RichText::new(title).strong());ui.label(body);
                    }
                    ui.add_space(15.);
                    if ui.button(tr("К примерам","Back to examples")).clicked(){page.guide=false;}
                });
                return;
            }
            if let Some(step) = page.tour {
                let (index, title, instruction) = match step {
                    Lesson::Inspect => (
                        1,
                        tr("Найдите выход OUT", "Locate OUT"),
                        tr(
                            "Источник даёт 9 В. R1 и R2 делят напряжение. На схеме выделен R2. Напряжение на нём, ток и мощность показаны под схемой.",
                            "The supply delivers 9 V. R1 and R2 divide the voltage. R2 is highlighted. Its voltage, current and power appear below the circuit.",
                        ),
                    ),
                    Lesson::Adjust => (
                        2,
                        tr("Измените сопротивление", "Change the resistance"),
                        tr(
                            "Под схемой выберите для R2 значение 1 кОм. Сопротивления сравняются. Как изменится напряжение на выходе?",
                            "Choose 1 kΩ for R2 below the diagram to match R1. What happens to the output voltage?",
                        ),
                    ),
                    Lesson::Read => (
                        3,
                        tr("Проверьте результат", "Check the result"),
                        tr(
                            "При равных сопротивлениях на выходе половина напряжения питания. Откройте схему, выберите R2 и измените номинал в свойствах. F5 — расчёт, Ctrl+S — сохранить.",
                            "Equal resistances split the supply in half. Open the circuit, select R2 and edit its value in Properties. F5 runs the solver. Ctrl+S saves your work.",
                        ),
                    ),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(p.mint, RichText::new(format!("{index} / 3")).monospace());
                    ui.strong(title);
                    if step != Lesson::Inspect && ui.button(tr("Назад", "Back")).clicked() {
                        page.tour = Some(if step == Lesson::Read {
                            Lesson::Adjust
                        } else {
                            Lesson::Inspect
                        });
                    }
                    if step == Lesson::Inspect && ui.button(tr("Далее", "Next")).clicked() {
                        page.tour = Some(Lesson::Adjust);
                    }
                    if step == Lesson::Adjust
                        && page.r2 == 1000.
                        && ui.button(tr("Проверить", "Check")).clicked()
                    {
                        page.tour = Some(Lesson::Read);
                    }
                    let label = if step == Lesson::Read {
                        tr("Готово", "Done")
                    } else {
                        tr("Пропустить  ·  Esc", "Skip  ·  Esc")
                    };
                    if ui.button(label).clicked() {
                        page.tour = None;
                        self.layout.intro_seen = true;
                    }
                });
                ui.label(instruction);
            } else {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("LED  ·  3D").clicked() {
                        self.demo();
                    }
                    if ui.button("RLC  ·  4 ms").clicked()
                        && let Err(e) = self.rlc_demo()
                    {
                        self.doc_mut().report(e);
                    }
                    if ui
                        .button(tr("Цифровой счётчик", "Digital counter"))
                        .clicked()
                    {
                        self.counter_demo();
                    }
                    if ui.button(tr("Нагрев", "Thermal")).clicked() {
                        self.thermal_demo();
                    }
                });
            }
            ui.add_space(8.);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr("Делитель напряжения", "Voltage divider"))
                        .size(16.)
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.colored_label(p.dim, "DC   /   9 V");
                });
            });
            let (r, _) = ui.allocate_exact_size(
                vec2(
                    ui.available_width(),
                    (ui.available_height() - 93.).max(130.),
                ),
                Sense::hover(),
            );
            page.preview(ui, r, p);
            ui.separator();
            ui.add_space(6.);
            ui.horizontal(|ui| {
                ui.monospace("R2");
                let mut value = page.r2;
                for (ohms, label) in [
                    (470., "470 Ω"),
                    (1000., "1 kΩ"),
                    (2000., "2 kΩ"),
                    (4700., "4.7 kΩ"),
                ] {
                    ui.selectable_value(&mut value, ohms, label);
                }
                if value != page.r2 {
                    page.demo.circuit.components[2].parameter.value_si = value;
                    match voltspace_solver::solve(&page.demo.circuit, page.demo.simulation) {
                        Ok(s) => {
                            page.solution = s;
                            page.r2 = value;
                            if page.tour.is_some() {
                                page.tour = Some(if value == 1000. {
                                    Lesson::Read
                                } else {
                                    Lesson::Adjust
                                });
                            }
                        }
                        Err(e) => {
                            page.demo.circuit.components[2].parameter.value_si = page.r2;
                            self.doc_mut().report(e);
                        }
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    divider = ui
                        .add(
                            Button::new(
                                RichText::new(tr("Открыть схему", "Open circuit"))
                                    .color(p.bg)
                                    .strong(),
                            )
                            .fill(p.mint)
                            .min_size(vec2(145., 31.)),
                        )
                        .clicked();
                });
            });
            let state = page.solution.branches[&page.demo.circuit.components[2].id][0];
            ui.horizontal(|ui| {
                for (k, v, color) in [
                    ("U", quantity(state.voltage, "V"), p.mint),
                    ("I", quantity(state.current, "A"), p.sky),
                    ("P", quantity(state.watts, "W"), p.copper),
                ] {
                    ui.label(RichText::new(format!("{k}  {v}")).monospace().color(color));
                    ui.add_space(14.);
                }
            });
        };
        root.scope_builder(UiBuilder::new().max_rect(bounds), content);
        if divider {
            self.layout.intro_seen |= page.tour.is_some();
            self.next += 1;
            self.open(Ok(page.demo.clone()), format!("divider-{}", self.next));
            self.view(false);
        }
        if new {
            self.create(false);
        }
        if open {
            self.file_dialog(FileAction::Load);
            self.filename.clear();
        }
        if lab {
            self.laboratory_library();
            resume = true;
        }
        if self.reopening() {
            self.reopen_dialog(ctx);
        } else {
            self.modal(ctx);
        }
        if !resume {
            self.start = Some(page);
        }
    }
}

impl Start {
    fn preview(&self, ui: &Ui, rect: Rect, p: Palette) {
        let Ok(sheet) = self.demo.schematic() else {
            return;
        };
        let diagram = Diagram::new(&self.demo, &sheet, Some(&self.solution));
        let paint = ui.painter_at(rect);
        let b = diagram.bounds.expand(2.);
        let scale = (rect.width() / b.width())
            .min(rect.height() / b.height())
            .min(21.);
        let screen = |pt: Pos2| rect.center() + (pt - b.center()) * scale;
        let spacing = scale.max(11.);
        for x in 0..(rect.width() / spacing) as i32 {
            for y in 0..(rect.height() / spacing) as i32 {
                paint.circle_filled(
                    rect.min + vec2(x as f32 + 0.5, y as f32 + 0.5) * spacing,
                    0.8,
                    p.line.linear_multiply(0.65),
                );
            }
        }
        for m in diagram.marks {
            let color = match m.ink {
                Ink::Background => p.bg,
                _ if m.owner == self.demo.circuit.components[2].id => p.mint,
                Ink::Wire => p.sky,
                Ink::Value => p.dim,
                _ => p.ink,
            };
            match m.mark {
                Mark::Stroke(pts, w) => {
                    paint.line(
                        pts.into_iter().map(screen).collect(),
                        Stroke::new((w * scale).clamp(1.3, 2.4), color),
                    );
                }
                Mark::Dot(a, r) => {
                    paint.circle_filled(screen(a), (r * scale).max(3.), color);
                }
                Mark::Text(a, text, size) => {
                    let g = paint.layout_no_wrap(
                        text,
                        FontId::monospace((size * scale).clamp(11., 17.)),
                        color,
                    );
                    let badge = Rect::from_center_size(screen(a), g.size());
                    paint.rect_filled(badge.expand(2.), 0, p.bg);
                    paint.galley(badge.min, g, color);
                }
            }
        }
    }
}
