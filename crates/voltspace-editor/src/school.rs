use super::*;
use std::io::Read;
use voltspace_labs::school::{COUNT, Series, Task, Workbook};
fn read(path: &str) -> VsResult<Vec<u8>> {
    let mut data = vec![];
    std::fs::File::open(path)?
        .take(1_048_577)
        .read_to_end(&mut data)?;
    if data.len() > 1_048_576 {
        return Err(Error::Limit("1 MiB"));
    }
    Ok(data)
}
fn json(value: &impl serde::Serialize) -> VsResult<Vec<u8>> {
    let b = serde_json::to_vec_pretty(value).map_err(|e| Error::Json(e.to_string()))?;
    if b.len() > 1_048_576 {
        return Err(Error::Limit("1 MiB"));
    }
    Ok(b)
}
#[derive(Default)]
struct Files {
    base: String,
    message: String,
    replace: Option<PathBuf>,
}
impl Files {
    fn save(&mut self, ext: &str, bytes: VsResult<Vec<u8>>) {
        let path = PathBuf::from(format!("{}.{ext}", self.base));
        if self.base.is_empty()
            || self.base.len() > 80
            || !self
                .base
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        {
            self.message = "A–Z, 0–9, _, -".into();
            return;
        }
        if path.exists() && self.replace.as_ref() != Some(&path) {
            self.message = format!(
                "Повторите для замены / Repeat to replace  {}",
                path.display()
            );
            self.replace = Some(path);
            return;
        }
        self.replace = None;
        self.message = match bytes.and_then(|b| write_atomic(&path, &b)) {
            Ok(()) => format!("OK · {}", path.display()),
            Err(e) => e.to_string(),
        };
    }
}
pub(super) struct Library {
    pub open: bool,
    draft: Task,
    teacher: bool,
    path: String,
    files: Files,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            open: false,
            draft: Task::builtin(1).unwrap(),
            teacher: false,
            path: "lab.task.json".into(),
            files: Files {
                base: "lab".into(),
                ..Default::default()
            },
        }
    }
}
pub(super) struct Practice {
    pub open: bool,
    pub book: Workbook,
    data: Option<Series>,
    files: Files,
    tab: usize,
    column: usize,
    graded: bool,
    saved: Vec<u8>,
}
impl Practice {
    pub fn restored(book: Workbook) -> VsResult<Self> {
        let saved = json(&book)?;
        let book = Workbook::decode(&saved)?;
        let data = if book.measured {
            Some(book.replay()?)
        } else {
            None
        };
        let base = format!("lab-{:02}-{}", book.task.lesson, book.task.variant);
        Ok(Self {
            open: true,
            saved,
            book,
            data,
            files: Files {
                base,
                ..Default::default()
            },
            tab: 0,
            column: 1,
            graded: false,
        })
    }
    pub fn mark_saved(&mut self) -> VsResult<()> {
        self.saved = json(&self.book)?;
        Ok(())
    }
    pub fn sync(&mut self, p: &Project) {
        self.book.project = p.clone();
    }
    pub fn invalidate(&mut self) {
        self.book.measured = false;
        self.data = None;
        self.graded = false;
        self.files.message.clear()
    }
    pub fn dirty(&self) -> bool {
        json(&self.book).as_ref().ok() != Some(&self.saved)
    }
    fn measure(&mut self) -> VsResult<()> {
        self.invalidate();
        self.data = Some(self.book.run()?);
        self.book.measured = true;
        Ok(())
    }
}
impl Editor {
    fn begin_lab(&mut self, book: Workbook) -> VsResult<()> {
        let base = format!("lab-{:02}-{}", book.task.lesson, book.task.variant);
        let mut d = Document::open(book.project.clone(), base.clone(), self.t())?;
        d.library = self.doc().library.clone();
        d.simulate(Mode::Stop, self.t());
        d.canvas.zoom = if book.project.circuit.components.len() > 4 {
            0.52
        } else {
            0.72
        };
        d.practice = Some(Practice::restored(book)?);
        self.tabs.push(d);
        self.active = self.tabs.len() - 1;
        self.view(false);
        self.school.open = false;
        Ok(())
    }
    pub fn laboratory_library(&mut self) {
        self.school.open = true;
    }
    pub fn laboratory_demo(&mut self) -> VsResult<()> {
        self.begin_lab(Workbook::new(Task::builtin(11)?)?)?;
        let pr = self.doc_mut().practice.as_mut().unwrap();
        pr.measure()?;
        pr.tab = 1;
        Ok(())
    }
    pub(super) fn classroom(&mut self, ctx: &Context) {
        let en = self.settings.english;
        let tr = |ru, english| if en { english } else { ru };
        if self.school.open {
            let mut open = true;
            let mut launch = None;
            let lib = &mut self.school;
            let contents = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut lib.teacher, false, tr("Библиотека", "Library"));
                    ui.selectable_value(&mut lib.teacher, true, tr("Конструктор", "Author"));
                    ui.separator();
                    ui.label("CC BY 4.0");
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Начать работу", "Start lab")).clicked() {
                        launch = Some(Workbook::new(lib.draft.clone()));
                    }
                    ui.add(TextEdit::singleline(&mut lib.path).desired_width(200.));
                    if ui.button(tr("Импорт задания", "Import task")).clicked() {
                        let res = read(&lib.path)
                            .and_then(|b| {
                                serde_json::from_slice::<Task>(&b)
                                    .map_err(|e| Error::Json(e.to_string()))
                            })
                            .and_then(|t| {
                                t.validate()?;
                                Ok(t)
                            });
                        match res {
                            Ok(t) => {
                                lib.draft = t;
                                lib.files.message = "OK".into()
                            }
                            Err(e) => lib.files.message = e.to_string(),
                        }
                    }
                    if ui.button(tr("Открыть прогресс", "Resume")).clicked() {
                        launch = Some(read(&lib.path).and_then(|b| Workbook::decode(&b)));
                    }
                });
                if !lib.files.message.is_empty() {
                    ui.label(&lib.files.message);
                }
                ui.separator();
                ui.horizontal_top(|ui| {
                    let h = ui.available_height().max(244.);
                    ui.allocate_ui_with_layout(vec2(300., h), Layout::top_down(Align::Min), |ui| {
                        ScrollArea::vertical()
                            .id_salt("lessons")
                            .max_height(h)
                            .show(ui, |ui| {
                                ui.set_width(284.);
                                for i in 1..=COUNT {
                                    let task = Task::builtin(i).unwrap();
                                    if ui
                                        .selectable_label(
                                            lib.draft.lesson == i,
                                            format!("{i:02}   {}", task.title),
                                        )
                                        .clicked()
                                    {
                                        lib.draft = task;
                                        lib.files.message.clear();
                                    }
                                }
                            });
                    });
                    ui.add(Separator::default().vertical().spacing(8.));
                    ui.vertical(|ui| {
                        let t = &mut lib.draft;
                        ui.horizontal(|ui| {
                            ui.label(tr("Вариант", "Variant"));
                            for v in 1..=3 {
                                ui.selectable_value(&mut t.variant, v, v.to_string());
                            }
                        });
                        ScrollArea::vertical()
                            .id_salt("task")
                            .max_height(h - 38.)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if lib.teacher {
                                    for (label, field) in [
                                        ("Название / Title", &mut t.title),
                                        ("Цель / Goal", &mut t.goal),
                                        ("Теория / Theory", &mut t.theory),
                                        ("Задание / Procedure", &mut t.procedure),
                                        ("Вопрос / Question", &mut t.question),
                                        ("Подсказка / Hint", &mut t.hint),
                                    ] {
                                        ui.label(label);
                                        ui.add(
                                            TextEdit::multiline(field)
                                                .desired_rows(2)
                                                .desired_width(f32::INFINITY),
                                        );
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("± abs");
                                        ui.add(
                                            DragValue::new(&mut t.absolute)
                                                .range(0.0..=0.1)
                                                .speed(0.0001),
                                        );
                                        ui.label("± rel");
                                        ui.add(
                                            DragValue::new(&mut t.relative)
                                                .range(0.0..=0.2)
                                                .speed(0.001),
                                        );
                                        if t.lesson != 19 {
                                            ui.label("R ×");
                                            ui.add(
                                                DragValue::new(&mut t.resistance_scale)
                                                    .range(0.8..=1.2)
                                                    .speed(0.01),
                                            );
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            TextEdit::singleline(&mut lib.files.base)
                                                .desired_width(130.),
                                        );
                                        if ui.button(tr("Сохранить задание", "Save task")).clicked()
                                        {
                                            lib.files.save(
                                                "task.json",
                                                t.validate().and_then(|_| json(t)),
                                            )
                                        }
                                    });
                                } else {
                                    ui.heading(&t.title);
                                    ui.label(&t.goal);
                                    ui.separator();
                                    math::show(ui, &t.theory, false);
                                    ui.add_space(8.);
                                    ui.strong(tr("Практика", "Exercise"));
                                    ui.label(&t.procedure);
                                    if let Ok(p) = t.project() {
                                        ui.separator();
                                        for d in p.circuit.components {
                                            ui.monospace(description(&d));
                                        }
                                    }
                                }
                            });
                    });
                });
            };
            Window::new("VoltSpace Laboratory")
                .open(&mut open)
                .default_pos(pos2(150., 72.))
                .default_size(vec2(862., 560.))
                .min_size(vec2(670., 390.))
                .show(ctx, contents);
            lib.open = open;
            if let Some(result) = launch
                && let Err(e) = result.and_then(|w| self.begin_lab(w))
            {
                self.school.files.message = e.to_string()
            }
        }
        let d = self.doc_mut();
        if let Some(mut pr) = d.practice.take() {
            if pr.open
                && let Some(id) = pr.show(ctx, en)
            {
                d.select(Some(id))
            }
            d.practice = Some(pr);
        }
    }
}
fn description(c: &voltspace_circuit::Component) -> String {
    format!(
        "{} · {}   {} {}",
        c.name,
        voltspace_components::spec(c).id,
        c.parameter.value_si,
        voltspace_components::unit(c.definition)
    )
}
pub(super) fn points(s: &Series, k: usize, r: Rect) -> Vec<Pos2> {
    let limits = |j: usize| {
        s.rows
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(v[j]), b.max(v[j]))
            })
    };
    let (left, right) = limits(0);
    let (lo, hi) = limits(k);
    s.rows
        .iter()
        .map(|v| {
            pos2(
                r.left() + r.width() * ((v[0] - left) / (right - left)) as f32,
                r.bottom()
                    - r.height()
                        * if hi == lo {
                            0.5
                        } else {
                            ((v[k] - lo) / (hi - lo)) as f32
                        },
            )
        })
        .collect()
}
fn explanation(lesson: u8, [x, y, z, v]: [f64; 4]) -> String {
    match lesson {
        1..=3 => format!("R = U / I = {:.3} Ω", 1000. * x / y),
        4 => format!("I1 − I2 − I3 = {:.3e} mA", y - z - v),
        5 => format!("E − U1 − U2 = {:.3e} V", x - y - z),
        6 => format!("I1 + I2 = {:.4} mA   ·   I3 = {v:.4} mA", y + z),
        7 => format!("I3 = I1 + I2 = {:.4} mA   ·   U3 = {y:.4} V", z + v),
        8 => format!("U − (U' + U'') = {:.3e} V", y - z - v),
        9 | 10 => format!("PL = UL × IL = {:.4} mW", y * z),
        11 => format!("Uc + Ur = {:.4} V", y + v),
        12 => format!("Ul + Ur = {:.4} V", z + v),
        13 => format!("dUc/dt = I/C = {z:.4} V/ms"),
        14 => format!("Ul − Uc = {:.4} V", z - v),
        15 => format!("Ic − Il = {:.4} mA", v - z),
        16 => format!("I2 / I1 = {:.5}", y / z),
        17 => format!("Ud + Ur = {:.5} V", z + v),
        18 => format!("β = Ic / Ib = {:.3}", 1000. * y / z),
        19 => format!("A = {z}   B = {v}   →   Y = {y}"),
        20 => format!("Uab / Uph = {:.6}   ·   √3 ≈ 1.732051", y / x),
        _ => unreachable!(),
    }
}
fn graph(ui: &mut Ui, s: &Series, columns: [&str; 4], k: usize) -> [f64; 4] {
    let (r, g) = ui.allocate_painter(vec2(ui.available_width(), 158.), Sense::hover());
    let rect = r.rect.shrink2(vec2(12., 24.));
    let pts = points(s, k, rect);
    let ink = ui.visuals().text_color();
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(63, 215, 193)
    } else {
        Color32::from_rgb(0, 104, 97)
    };
    for i in 0..=4 {
        let y = rect.top() + rect.height() * i as f32 / 4.;
        g.hline(
            rect.x_range(),
            y,
            Stroke::new(1., ui.visuals().faint_bg_color),
        );
    }
    for pair in pts.windows(2) {
        g.line_segment([pair[0], pair[1]], Stroke::new(1.7, color));
    }
    for pt in &pts {
        g.circle_filled(*pt, 3., color);
    }
    let i = r
        .hover_pos()
        .and_then(|p| {
            pts.iter()
                .enumerate()
                .min_by(|a, b| (a.1.x - p.x).abs().total_cmp(&(b.1.x - p.x).abs()))
                .map(|(i, _)| i)
        })
        .unwrap_or(s.rows.len() / 2);
    let row = s.rows[i];
    g.circle_stroke(pts[i], 6., Stroke::new(1.5, ink));
    g.text(
        r.rect.left_top(),
        Align2::LEFT_TOP,
        format!(
            "{}  {:.6}     {}  {:.6}",
            columns[0], row[0], columns[k], row[k]
        ),
        FontId::monospace(12.),
        ink,
    );
    for (p, a, v) in [
        (r.rect.left_bottom(), Align2::LEFT_BOTTOM, s.rows[0][0]),
        (
            r.rect.right_bottom(),
            Align2::RIGHT_BOTTOM,
            s.rows.last().unwrap()[0],
        ),
    ] {
        g.text(p, a, format!("{v:.4}"), FontId::monospace(11.), ink);
    }
    row
}
impl Practice {
    fn show(&mut self, ctx: &Context, en: bool) -> Option<Object> {
        let tr = |ru, english| if en { english } else { ru };
        let mut selected = None;
        let mut open = true;
        let contents = |ui: &mut Ui| {
            let w = &mut self.book;
            let task = w.task.clone();
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{:02}   {}", task.lesson, task.title));
                ui.label(format!("{} {}", tr("Вариант", "Variant"), task.variant));
            });
            ui.horizontal_wrapped(|ui| {
                for (j, name) in [
                    tr("Задание", "Assignment"),
                    tr("Опыт", "Experiment"),
                    tr("Проверка", "Review"),
                    tr("Отчёт", "Report"),
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut self.tab, j, *name);
                }
            });
            ui.separator();
            let h = ui.available_height();
            let body = |ui: &mut Ui| {
                ui.set_width(ui.available_width());
                let col = task.columns();
                match self.tab {
                    0 => {
                        ui.label(&task.goal);
                        ui.checkbox(
                            &mut w.independent,
                            tr("Самостоятельная работа", "Independent work"),
                        );
                        if !w.independent {
                            ui.collapsing(
                                tr("Физический закон", "Physical law"),
                                |ui| {
                                    math::show(ui, &task.theory, false);
                                },
                            );
                        }
                        ui.separator();
                        ui.strong(tr(
                            "1   Проверьте схему и номиналы",
                            "1   Check connections and values",
                        ));
                        for c in &w.project.circuit.components {
                            if ui
                                .selectable_label(false, description(c))
                                .on_hover_text(tr("Подсветить на схеме", "Highlight on schematic"))
                                .clicked()
                            {
                                selected = Some(c.id)
                            }
                        }
                        if ui
                            .button(tr("Проверить топологию", "Check topology"))
                            .clicked()
                        {
                            self.files.message = match w.verify() {
                                Ok(()) => "OK".into(),
                                Err(e) => e.to_string(),
                            }
                        }
                        ui.strong(tr(
                            "2   Выполните серию измерений",
                            "2   Run the measurement series",
                        ));
                        ui.label(&task.procedure);
                        ui.strong(tr(
                            "3   Рассчитайте три значения и ответьте на вопрос",
                            "3   Calculate three values and explain",
                        ));
                        ui.label(&task.question);
                    }
                    1 => {
                        if let Some(s) = &self.data {
                            ui.horizontal_wrapped(|ui| {
                                for (j, label) in col.iter().enumerate().skip(1) {
                                    ui.selectable_value(&mut self.column, j, *label);
                                }
                            });
                            if !w.independent || self.graded || self.column != 1 {
                                let row = graph(ui, s, col, self.column);
                                if !w.independent {
                                    ui.monospace(explanation(task.lesson, row))
                                        .on_hover_text(&task.theory);
                                }
                            } else {
                                ui.small(tr(
                                    "График откроется после проверки",
                                    "Check results to reveal this plot",
                                ));
                            }
                            ui.separator();
                            Grid::new("measurements")
                                .striped(true)
                                .spacing(vec2(12., 4.))
                                .show(ui, |ui| {
                                    for key in col {
                                        ui.strong(key);
                                    }
                                    ui.end_row();
                                    for (i, row) in s.rows.iter().enumerate() {
                                        for (j, x) in row.iter().enumerate() {
                                            let value = if w.independent
                                                && j == 1
                                                && s.targets().contains(&i)
                                                && !self.graded
                                            {
                                                "?".into()
                                            } else {
                                                format!("{x:.5}")
                                            };
                                            ui.monospace(value);
                                        }
                                        ui.end_row();
                                    }
                                });
                        } else {
                            ui.label(&task.procedure);
                        }
                    }
                    2 => {
                        if !w.independent {
                            ui.collapsing(tr("Подсказка", "Hint"), |ui| {
                                ui.label(&task.hint);
                            });
                        }
                        if let Some(s) = &self.data {
                            ui.label(format!(
                                "{}  ± ({} + {} × |y|)",
                                col[1], task.absolute, task.relative
                            ));
                            let scores = s.grade(w);
                            for (i, j) in s.targets().iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.monospace(format!("{}  {:10.5}", col[0], s.rows[*j][0]));
                                    if ui
                                        .add(
                                            TextEdit::singleline(&mut w.predictions[i])
                                                .char_limit(16)
                                                .desired_width(104.),
                                        )
                                        .changed()
                                    {
                                        self.graded = false
                                    }
                                    if self.graded {
                                        ui.label(if scores[i] { "OK" } else { "×" });
                                    }
                                });
                            }
                            if ui
                                .button(tr("Проверить расчёты", "Check results"))
                                .clicked()
                            {
                                self.graded = true
                            }
                            if self.graded {
                                ui.strong(format!(
                                    "{} / 3",
                                    s.grade(w).into_iter().filter(|v| *v).count()
                                ));
                            }
                        } else {
                            ui.label(tr("Сначала выполните опыт", "Run the experiment first"));
                        }
                        ui.label(&task.question);
                        ui.label(tr(
                            "Какие измерения подтверждают вывод?",
                            "Which readings support your conclusion?",
                        ));
                        ui.add(
                            TextEdit::multiline(&mut w.answer)
                                .char_limit(600)
                                .desired_width(f32::INFINITY)
                                .desired_rows(4),
                        );
                        ui.small(tr(
                            "Текст проверяет преподаватель",
                            "Written answers are reviewed by the teacher",
                        ));
                    }
                    _ => {
                        ui.label(tr("Участник", "Student"));
                        ui.add(TextEdit::singleline(&mut w.student).char_limit(48));
                        ui.checkbox(
                            &mut w.snapshot,
                            tr("Включить снимок схемы", "Include schematic snapshot"),
                        );
                        ui.label(tr(
                            "Имя файла без расширения",
                            "File name without extension",
                        ));
                        ui.text_edit_singleline(&mut self.files.base);
                        ui.horizontal(|ui| {
                            for ext in ["pdf", "html", "csv"] {
                                if ui
                                    .add_enabled(w.measured, Button::new(ext.to_uppercase()))
                                    .clicked()
                                {
                                    self.files.save(ext, report::export(w, ext))
                                }
                            }
                        });
                        ui.small(tr(
                            "Отчёт пересчитывает опыт. Прогресс хранится отдельно в .work.json.",
                            "Report replays the experiment. Progress is separate in .work.json.",
                        ));
                    }
                }
            };
            ScrollArea::vertical()
                .id_salt(("practice", self.tab))
                .max_height((h - 86.).max(176.))
                .auto_shrink([false, false])
                .show(ui, body);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Выполнить опыт", "Run experiment")).clicked() {
                    match self.measure() {
                        Ok(()) => self.tab = 1,
                        Err(e) => self.files.message = e.to_string(),
                    }
                }
                if ui
                    .button(tr("Сохранить прогресс", "Save progress"))
                    .clicked()
                {
                    let data = json(&self.book);
                    if let Ok(bytes) = &data {
                        self.files.save("work.json", Ok(bytes.clone()));
                        if self.files.message.starts_with("OK") {
                            self.saved = bytes.clone()
                        }
                    } else if let Err(e) = data {
                        self.files.message = e.to_string()
                    }
                }
            });
            ui.label(&self.files.message);
        };
        Window::new("VoltSpace Laboratory · Практикум")
            .open(&mut open)
            .default_pos(pos2((ctx.viewport_rect().width() - 488.).max(0.), 78.))
            .default_size(vec2(460., 530.))
            .min_size(vec2(390., 345.))
            .show(ctx, contents);
        self.open = open;
        selected
    }
}
