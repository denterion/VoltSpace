use super::*;

fn item(ui: &mut Ui, name: &str, key: &str, enabled: bool) -> bool {
    let response = ui.add_enabled(enabled, Button::new(name).shortcut_text(key));
    if response.clicked() {
        ui.close();
        true
    } else {
        false
    }
}
const TOOLS: [(Tool, Icon, &str); 6] = [
    (Tool::Select, Icon::Select, "S"),
    (Tool::Move, Icon::Move, "M"),
    (Tool::Rotate, Icon::Rotate, "R"),
    (Tool::Wire, Icon::Wire, "W"),
    (Tool::Probe, Icon::Probe, "V"),
    (Tool::Delete, Icon::Delete, "D"),
];
impl Editor {
    pub(super) fn keys(&mut self, ctx: &Context) {
        let t = self.t();
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.dialog.take().is_none() {
                self.tool(Tool::Select);
            }
            return;
        }
        if ctx.egui_wants_keyboard_input() || self.dialog.is_some() {
            return;
        }
        let key = |key| ctx.input(|i| i.key_pressed(key));
        if !self.settings.view_3d && ctx.input(|i| i.key_pressed(Key::Backspace)) {
            self.doc_mut().canvas.bends.pop();
            return;
        }
        if (self.settings.view_3d || ctx.input(|i| i.modifiers.command))
            && self.spatial_keys(ctx, t)
        {
            return;
        }
        if ctx.input(|i| i.modifiers.command) {
            if key(Key::Z) {
                self.doc_mut().history(false, t);
            }
            if key(Key::Y) {
                self.doc_mut().history(true, t);
            }
            if key(Key::S) {
                self.save();
            }
            if key(Key::O) {
                self.file_dialog(FileAction::Load);
            }
            if key(Key::N) {
                self.create(false);
            }
            if key(Key::W) {
                self.close(self.active, false);
            }
            if key(Key::Tab) {
                self.active = (self.active + 1) % self.tabs.len();
            }
            return;
        }
        for ((tool, _, _), k) in
            TOOLS
                .into_iter()
                .zip([Key::S, Key::M, Key::R, Key::W, Key::V, Key::D])
        {
            if key(k) {
                self.tool(tool);
            }
        }
        if key(Key::Delete)
            && let Some(id) = self.doc().selected
        {
            self.doc_mut().remove(id, t);
        }
        if key(Key::F) {
            self.doc_mut().reset();
        }
        if key(Key::G) {
            self.settings.hide_grid = !self.settings.hide_grid;
        }
        if key(Key::Num2) {
            self.view(false);
        }
        if key(Key::Num4) {
            self.split_view();
        }
        if key(Key::Num3) {
            self.view(true);
        }
        if key(Key::F1) {
            self.dialog = Some(Dialog::Help);
        }
        if key(Key::Space) {
            let m = if self.doc().playback_mode() == Mode::Run {
                Mode::Pause
            } else {
                Mode::Run
            };
            self.doc_mut().simulate(m, t);
        }
        if key(Key::F5) {
            self.doc_mut().simulate(Mode::Run, t);
        }
        if key(Key::F6) {
            self.doc_mut().simulate(Mode::Stop, t);
        }
    }
    pub(super) fn chrome(&mut self, root: &mut Ui) {
        let p = self.palette;
        let frame = Frame::NONE
            .inner_margin(Margin::symmetric(8, 3))
            .fill(p.panel);
        Panel::top("menu")
            .resizable(false)
            .exact_size(32.)
            .frame(frame)
            .show(root, |ui| {
                ui.horizontal_centered(|ui| self.menus(ui));
            });
        Panel::top("tools")
            .resizable(false)
            .exact_size(36.)
            .frame(frame.fill(p.strip))
            .show(root, |ui| {
                ui.horizontal_centered(|ui| self.toolbar(ui));
            });
        Panel::bottom("status")
            .resizable(false)
            .exact_size(27.)
            .frame(frame.inner_margin(Margin::symmetric(8, 1)))
            .show(root, |ui| {
                ui.horizontal_centered(|ui| self.status(ui));
            });
    }
    fn menus(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        let (r, home) = ui.allocate_exact_size(Vec2::splat(22.), Sense::click());
        start::signature(ui.painter(), r, p.mint);
        let label = if self.settings.english {
            "Start page"
        } else {
            "Стартовый экран"
        };
        home.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
        if home.has_focus() {
            ui.painter()
                .rect_stroke(r, 1, Stroke::new(1., p.sky), StrokeKind::Outside);
        }
        if home.on_hover_text(label).clicked()
            && let Err(e) = self.start_page(false)
        {
            self.doc_mut().report(e);
        }
        if ui.available_width() > 990. {
            ui.label(RichText::new("VoltSpace").strong().size(16.));
        }
        ui.separator();
        ui.spacing_mut().item_spacing.x = 2.;
        ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        ui.menu_button(t.file, |ui| {
            if item(
                ui,
                if self.settings.english {
                    "Start page"
                } else {
                    "Стартовый экран"
                },
                "",
                true,
            ) && let Err(e) = self.start_page(false)
            {
                self.doc_mut().report(e);
            }
            if item(ui, t.blank, "Ctrl+N", true) {
                self.create(false);
            }
            if item(ui, t.load, "Ctrl+O", true) {
                self.file_dialog(FileAction::Load);
            }
            if item(ui, t.save, "Ctrl+S", true) {
                self.save();
            }
            if item(ui, t.save_as, "", true) {
                self.file_dialog(FileAction::Save);
            }
            self.storage_menu(ui);
            if item(ui, t.import_spice, "", true) {
                self.file_dialog(FileAction::Import);
            }
            for (label, action) in [("SVG…", FileAction::Svg), ("PNG…", FileAction::Png)] {
                if item(ui, label, "", true) {
                    self.file_dialog(action);
                }
            }
            if item(ui, t.export, "", true) {
                self.file_dialog(FileAction::Export);
            }
            ui.separator();
            if item(ui, t.close_tab, "Ctrl+W", true) {
                self.close(self.active, false);
            }
        });
        ui.menu_button(t.edit, |ui| {
            self.selection_menu(ui, t);
            ui.separator();
            if item(ui, t.undo, "Ctrl+Z", self.doc().session.can_undo()) {
                self.doc_mut().history(false, t);
            }
            if item(ui, t.redo, "Ctrl+Y", self.doc().session.can_redo()) {
                self.doc_mut().history(true, t);
            }
            if item(ui, t.rotate, "", self.doc().component().is_some()) {
                self.rotate_active(t);
            }
            if item(ui, t.remove, "Del", self.doc().selected.is_some())
                && let Some(id) = self.doc().selected
            {
                self.doc_mut().remove(id, t);
            }
        });
        ui.menu_button(t.view, |ui| {
            self.visual_menu(ui, false);
            if item(
                ui,
                if self.settings.english {
                    "Split view"
                } else {
                    "Разделить экран"
                },
                "4",
                true,
            ) {
                self.split_view();
            }
            if item(
                ui,
                if self.settings.english {
                    "Arrange schematic"
                } else {
                    "Построить схему"
                },
                "",
                true,
            ) {
                self.doc_mut().arrange(t);
            }
            let mut sheet = self.doc().session.project().schematic().unwrap();
            ui.horizontal(|ui| {
                ui.label(if self.settings.english {
                    "Symbols"
                } else {
                    "Обозначения"
                });
                if ui.selectable_value(&mut sheet.ansi, false, "IEC").changed()
                    || ui.selectable_value(&mut sheet.ansi, true, "ANSI").changed()
                {
                    self.doc_mut().edit_sheet(sheet, t);
                }
            });
            ui.separator();
            if self.settings.view_3d {
                self.camera_menu(ui, t);
                ui.separator();
            }
            for (d, name) in [
                (Dock::Library, t.library),
                (Dock::Properties, t.inspector),
                (Dock::Results, t.output),
            ] {
                let c = self.layout.panel(d);
                if ui.selectable_label(!c.hidden, name).clicked() {
                    c.hidden = !c.hidden;
                }
            }
            if item(ui, t.swap, "", true) {
                self.layout.swapped = !self.layout.swapped;
                self.layout_epoch += 1;
            }
            if item(ui, t.reset_layout, "", true) {
                self.layout.reset_panels();
                self.layout_epoch += 1;
            }
            ui.separator();
            if item(ui, t.fit, "F", true) {
                self.doc_mut().reset();
            }
            if ui
                .selectable_label(!self.settings.hide_grid, t.grid)
                .clicked()
            {
                self.settings.hide_grid = !self.settings.hide_grid;
            }
            ui.checkbox(&mut self.layout.snap, t.snap);
            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.layout.light, false, t.dark);
                ui.selectable_value(&mut self.layout.light, true, t.light);
            });
            ui.label(t.scale);
            ui.horizontal(|ui| {
                for percent in [80, 90, 100, 110, 125, 150] {
                    ui.selectable_value(&mut self.layout.scale, percent, format!("{percent}%"));
                }
            });
        });
        ui.menu_button(t.devices, |ui| {
            if item(ui, t.node, "", true) {
                self.tool(Tool::Node);
            }
            if item(ui, t.wire, "W", true) {
                self.kind = WIRE;
                self.tool(Tool::Wire);
            }
            if item(ui, t.reload_parts, "", true) {
                self.reload_parts();
                self.layout.panel(Dock::Library).hidden = false;
            }
            ui.separator();
            let library = self.doc().library.clone();
            for (category, name) in panels::categories(t) {
                ui.menu_button(name, |ui| {
                    for (i, spec) in library
                        .iter()
                        .enumerate()
                        .filter(|(_, part)| part.category == category)
                    {
                        if item(
                            ui,
                            spec.name(self.settings.english),
                            if spec.model.supported() { "" } else { "! DC" },
                            true,
                        ) {
                            self.kind = i;
                            self.tool(Tool::Insert(i));
                        }
                    }
                });
            }
        });
        ui.menu_button(t.simulation, |ui| {
            for (name, key, m) in [
                (t.run, "F5", Mode::Run),
                (t.pause, "Space", Mode::Pause),
                (t.stop, "F6", Mode::Stop),
            ] {
                if item(ui, name, key, self.mode_available(m)) {
                    self.doc_mut().simulate(m, t);
                }
            }
            ui.separator();
            if item(ui, t.transient, "", true) {
                let d = self.doc_mut();
                d.analysis.open(d.selected);
            }
        });
        ui.menu_button(t.tools, |ui| {
            self.bench_menu(ui, false);
            for (tool, _, key) in TOOLS {
                if item(ui, tool.label(t), key, true) {
                    self.tool(tool);
                }
            }
            ui.separator();
            for (out, name) in [
                (Output::Scope, t.scope),
                (Output::Graph, t.plots),
                (Output::Table, t.table),
                (Output::Console, t.console),
                (Output::Errors, t.errors),
            ] {
                if item(ui, name, "", true) {
                    self.output(out);
                }
            }
        });
        ui.menu_button(t.lab, |ui| {
            if item(ui, "VoltSpace Laboratory", "", true) {
                self.school.open = true
            }
            if let Some(pr) = &mut self.doc_mut().practice
                && item(ui, "Laboratory · Практикум", "", true)
            {
                pr.open = true
            }
            ui.separator();
            if item(
                ui,
                if self.settings.english {
                    "Physical assembly"
                } else {
                    "Физический монтаж"
                },
                "",
                true,
            ) {
                self.doc_mut().mount.open = true;
            }
            if item(
                ui,
                if self.settings.english {
                    "NTC · temperature and voltage"
                } else {
                    "NTC · температура и напряжение"
                },
                "",
                true,
            ) && let Err(e) = self.sensor_demo(false)
            {
                self.doc_mut().report(e);
            }
            if item(
                ui,
                if self.settings.english {
                    "LDR · light and voltage"
                } else {
                    "LDR · свет и напряжение"
                },
                "",
                true,
            ) && let Err(e) = self.sensor_demo(true)
            {
                self.doc_mut().report(e);
            }
            if item(
                ui,
                if self.settings.english {
                    "Repair a broken supply rail"
                } else {
                    "Практикум · восстановить питание"
                },
                "",
                true,
            ) && let Err(e) = self.repair_demo()
            {
                self.doc_mut().report(e);
            }
            if item(
                ui,
                if self.settings.english {
                    "830 · split power rails"
                } else {
                    "830 · раздельные шины питания"
                },
                "",
                true,
            ) && let Err(e) = self.rails_demo()
            {
                self.doc_mut().report(e);
            }
            if item(
                ui,
                if self.settings.english {
                    "Stripboard · resistor bypass"
                } else {
                    "Полосовая плата · шунтирование R1"
                },
                "",
                true,
            ) && let Err(e) = self.strip_demo()
            {
                self.doc_mut().report(e);
            }
            if item(ui, "ESP32 · IO34 · 3.3 V", "", true)
                && let Err(e) = self.esp32_demo()
            {
                self.doc_mut().report(e);
            }
            for (pcb, name) in [(false, "Breadboard · 400"), (true, "PCB · F.Cu / B.Cu")] {
                if item(ui, name, "", true)
                    && let Err(e) = self.mounting_demo(pcb)
                {
                    self.doc_mut().report(e);
                }
            }
            ui.separator();
            if item(
                ui,
                if self.settings.english {
                    "Digital analyzer"
                } else {
                    "Цифровой анализатор"
                },
                "",
                true,
            ) {
                self.digital_analyzer();
            }
            if item(
                ui,
                if self.settings.english {
                    "Counter and HEX display"
                } else {
                    "Счётчик и HEX-индикатор"
                },
                "",
                true,
            ) {
                self.counter_demo();
            }
            if item(
                ui,
                if self.settings.english {
                    "Open drain and pull-up"
                } else {
                    "Открытый сток и подтяжка"
                },
                "",
                true,
            ) {
                self.pull_demo();
            }
            if item(
                ui,
                if self.settings.english {
                    "Electromagnetic field"
                } else {
                    "Электромагнитное поле"
                },
                "",
                true,
            ) {
                self.field_window();
            }
            if item(
                ui,
                if self.settings.english {
                    "Heating and cooling"
                } else {
                    "Нагрев и охлаждение"
                },
                "",
                true,
            ) {
                self.thermal_demo();
            }
            self.bench_menu(ui, true);
            for (ac, ru, en) in [
                (true, "Ток в двух ветвях · 50 Гц", "Branch currents · 50 Hz"),
                (false, "Реле, двигатель и лампа", "Relay, motor and lamp"),
            ] {
                if item(ui, if self.settings.english { en } else { ru }, "", true) {
                    self.field_lab(ac);
                }
            }
            if item(ui, "RLC · 1 V · 4 ms", "", true)
                && let Err(e) = self.rlc_demo()
            {
                self.doc_mut().report(e);
            }
            if item(ui, t.demo, "", true) {
                self.demo();
            }
            if item(ui, t.example, "", true) {
                self.create(true);
            }
            if item(ui, t.sweep, "", self.doc().component().is_some()) {
                self.output(Output::Graph);
            }
        });
        ui.menu_button(t.help, |ui| {
            if item(
                ui,
                if self.settings.english {
                    "First experiment"
                } else {
                    "Вводный инструктаж"
                },
                "",
                true,
            ) && let Err(e) = self.start_tour()
            {
                self.doc_mut().report(e);
            }
            if item(
                ui,
                if self.settings.english {
                    "Video tutorial"
                } else {
                    "Видеоурок"
                },
                "",
                true,
            ) && let Err(e) = self.start_video()
            {
                self.doc_mut().report(e);
            }
            if item(ui, t.shortcuts, "F1", true) {
                self.dialog = Some(Dialog::Help);
            }
            ui.label(format!("VoltSpace {} · GPL-3.0", env!("CARGO_PKG_VERSION")));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .button(if self.settings.english { "RU" } else { "EN" })
                .on_hover_text(t.language)
                .clicked()
            {
                self.settings.english = !self.settings.english;
            }
            if ui.available_width() > 85. {
                let label = if self.layout.light { t.dark } else { t.light };
                if ui.button(label).clicked() {
                    self.layout.light = !self.layout.light;
                }
            }
        });
    }
    fn mode_available(&self, m: Mode) -> bool {
        if self.doc().logic.active {
            return matches!(self.doc().logic.result, Some(Ok(_)))
                && self.doc().playback_mode() != m
                && (m != Mode::Pause || self.doc().playback_mode() == Mode::Run);
        }
        if self
            .doc()
            .session
            .project()
            .circuit
            .require_native()
            .is_err()
        {
            return false;
        }
        match m {
            Mode::Pause => self.doc().playback_mode() == Mode::Run,
            _ => self.doc().playback_mode() != m,
        }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        ui.spacing_mut().item_spacing.x = 3.;
        ui.spacing_mut().interact_size.y = 26.;
        for (icon, name, a) in [
            (Icon::Add, t.blank, 0),
            (Icon::Open, t.load, 1),
            (Icon::Save, t.save, 2),
        ] {
            if button(ui, icon, name, false, true).clicked() {
                match a {
                    0 => self.create(false),
                    1 => self.file_dialog(FileAction::Load),
                    _ => self.save(),
                }
            }
        }
        ui.separator();
        if button(ui, Icon::Undo, t.undo, false, self.doc().session.can_undo()).clicked() {
            self.doc_mut().history(false, t);
        }
        if button(ui, Icon::Redo, t.redo, false, self.doc().session.can_redo()).clicked() {
            self.doc_mut().history(true, t);
        }
        ui.separator();
        for (tool, icon, key) in TOOLS {
            let name = format!(
                "{}  ·  {}",
                if self.settings.view_3d && tool == Tool::Rotate {
                    t.spin
                } else {
                    tool.label(t)
                },
                key
            );
            if button(ui, icon, &name, self.doc().tool == tool, true).clicked() {
                self.tool(tool);
            }
        }
        ui.separator();
        for three in [false, true] {
            if ui
                .selectable_label(
                    !self.split && self.settings.view_3d == three,
                    if three { " 3D " } else { " 2D " },
                )
                .clicked()
            {
                self.view(three);
            }
        }
        if ui
            .selectable_label(self.split, "2|3")
            .on_hover_text("2D + 3D  [4]")
            .clicked()
        {
            self.split_view();
        }
        if self.split || self.settings.view_3d {
            self.visual_menu(ui, true);
        }
        if button(ui, Icon::Grid, t.grid, !self.settings.hide_grid, true).clicked() {
            self.settings.hide_grid = !self.settings.hide_grid;
        }
        if button(ui, Icon::Fit, t.fit, false, true).clicked() {
            self.doc_mut().reset();
        }
        let three = self.settings.view_3d;
        let d = self.doc_mut();
        let zoom = if three {
            &mut d.zoom
        } else {
            &mut d.canvas.zoom
        };
        if *zoom == 0. {
            *zoom = 1.;
        }
        if button(ui, Icon::Collapse, t.zoom_out, false, true).clicked() {
            *zoom = (*zoom / 1.2).max(if three { 0.25 } else { 0.003 });
        }
        ui.monospace(format!("{:3.0}%", *zoom * 100.));
        if button(ui, Icon::Add, t.zoom_in, false, true).clicked() {
            *zoom = (*zoom * 1.2).min(if three { 4. } else { 8. });
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for (icon, name, m) in [
                (Icon::Stop, t.stop, Mode::Stop),
                (Icon::Pause, t.pause, Mode::Pause),
                (Icon::Run, t.run, Mode::Run),
            ] {
                if button(
                    ui,
                    icon,
                    name,
                    self.doc().playback_mode() == m,
                    self.mode_available(m),
                )
                .clicked()
                {
                    self.doc_mut().simulate(m, t);
                }
            }
            ui.separator();
            let d = self.doc();
            if d.computing() {
                ui.spinner();
            }
            let (s, c) = match d.mode {
                _ if d.logic.active => ("0 / 1 / X / Z", p.mint),
                _ if d.session.project().circuit.require_native().is_err() => (t.no_dc, p.danger),
                Mode::Run if d.diagnostic(t).is_some() => (t.failed, p.danger),
                Mode::Run if d.heat.active => (
                    if self.settings.english {
                        "Heat DC"
                    } else {
                        "Нагрев DC"
                    },
                    p.mint,
                ),
                Mode::Run => (t.running, p.mint),
                Mode::Pause => (t.pause, p.copper),
                Mode::Stop => (t.stopped, p.dim),
            };
            ui.colored_label(c, s);
            if !d.logic.active && ui.available_width() > 120. {
                ui.monospace(format!(
                    "{:6.1} s ",
                    if d.heat.active {
                        d.heat.model.time
                    } else {
                        d.elapsed
                    }
                ))
                .on_hover_text(t.simulation_time);
            }
        });
    }
    fn status(&self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        let d = self.doc();
        ui.colored_label(p.sky, d.tool.label(t));
        ui.separator();
        let message = if let Some(e) = &d.error {
            e.as_str()
        } else if d.logic.active {
            if self.settings.english {
                "Digital · time in ns"
            } else {
                "Цифровой режим · время в нс"
            }
        } else if d.session.project().circuit.require_native().is_err() {
            t.no_dc
        } else if !self.settings.view_3d && d.multipart() {
            t.single_place
        } else if self.settings.view_3d && d.tool == Tool::Wire {
            if d.first.is_some() {
                t.route_tip
            } else {
                t.wire_hint
            }
        } else if self.settings.view_3d && matches!(d.tool, Tool::Insert(_)) {
            t.place_3d
        } else if d.first.is_some() {
            t.second
        } else if d.tool.paired() {
            t.pair
        } else if self.settings.view_3d {
            t.orbit
        } else {
            match d.tool {
                Tool::Move => t.drag,
                Tool::Rotate => t.rotate_hint,
                Tool::Delete => t.delete_hint,
                Tool::Node => t.place,
                _ => t.pan,
            }
        };
        ui.add(
            Label::new(
                RichText::new(message)
                    .color(if d.error.is_some() { p.danger } else { p.dim })
                    .size(13.),
            )
            .truncate(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some([x, y, _]) = d.canvas.cursor
                && !self.settings.view_3d
            {
                ui.monospace(format!("X {x:.2}   Y {y:.2}"));
                ui.separator();
            }
            if ui.available_width() > 210. {
                ui.colored_label(
                    p.dim,
                    format!(
                        "{}  {}     {}  {}",
                        t.nets,
                        d.session.project().circuit.nodes.len(),
                        t.devices,
                        d.session.project().circuit.components.len()
                    ),
                );
            }
        });
    }
    pub(super) fn modal(&mut self, ctx: &Context) {
        let t = self.t();
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        let mut keep = true;
        Modal::new("dialog".into()).show(ctx, |ui| {
            ui.set_width(390.);
            match &dialog {
                Dialog::Help => {
                    ui.heading(t.shortcuts);
                    ui.label(t.manual);
                    ui.label(t.controls3);
                    ui.label(format!(
                        "Ctrl+C/V · {} / {}   Ctrl+D · {}   Ctrl+G · {}",
                        t.copy, t.paste, t.duplicate_part, t.group
                    ));
                    ui.separator();
                    for (tool, _, key) in TOOLS {
                        ui.label(format!("{key}     {}", tool.label(t)));
                    }
                    ui.label(format!(
                        "F   {}     G   {}     2 / 3   2D / 3D",
                        t.fit, t.grid
                    ));
                    ui.label(format!(
                        "F5   {}     Space   {}     F6   {}",
                        t.run, t.pause, t.stop
                    ));
                    ui.label(format!(
                        "Ctrl+Z   {}     Ctrl+Y   {}     Ctrl+S   {}",
                        t.undo, t.redo, t.save
                    ));
                    if ui.button(t.close).clicked() {
                        keep = false;
                    }
                }
                Dialog::Exit => {
                    ui.heading(t.discard);
                    for d in self.tabs.iter().filter(|d| d.dirty()) {
                        ui.monospace(format!("{}.voltspace", d.file));
                    }
                    ui.horizontal(|ui| {
                        if ui.button(t.cancel).clicked() {
                            keep = false;
                        }
                        if ui.button(t.discard_action).clicked() {
                            self.finish_exit();
                            keep = false;
                        }
                    });
                }
                Dialog::Close(i) => {
                    ui.heading(t.discard);
                    ui.label(&self.tabs[*i].file);
                    ui.horizontal(|ui| {
                        if ui.button(t.cancel).clicked() {
                            keep = false;
                        }
                        if ui.button(t.discard_action).clicked() {
                            self.close(*i, true);
                            keep = false;
                        }
                    });
                }
                Dialog::Overwrite(a, path) => {
                    ui.heading(t.replace);
                    ui.label(path.display().to_string());
                    ui.horizontal(|ui| {
                        if ui.button(t.cancel).clicked() {
                            keep = false;
                        }
                        if ui.button(t.save).clicked() {
                            self.io(*a, true);
                            keep = false;
                        }
                    });
                }
                Dialog::File(a) => {
                    let label = match a {
                        FileAction::Import => t.import_spice,
                        FileAction::Load => t.load,
                        FileAction::Save => t.save_as,
                        FileAction::Export => t.export,
                        FileAction::Svg => "SVG",
                        FileAction::Png => "PNG",
                        FileAction::Backup => ".voltspace.bak",
                        FileAction::CsvIn => "CSV → VoltSpace",
                        FileAction::CsvOut => "VoltSpace → CSV",
                        FileAction::JsonIn => "JSON → VoltSpace",
                        FileAction::JsonOut => "VoltSpace → JSON",
                        FileAction::Gltf => "glTF",
                    };
                    ui.heading(label);
                    if matches!(a, FileAction::Save | FileAction::Load) {
                        ui.label(".voltspace");
                    }
                    ui.label(t.path);
                    let edit = ui.text_edit_singleline(&mut self.filename);
                    ui.horizontal(|ui| {
                        if ui.button(t.cancel).clicked() {
                            keep = false;
                        }
                        if ui.button(label).clicked()
                            || edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                        {
                            self.io(*a, false);
                            keep = false;
                        }
                    });
                }
            }
        });
        if keep {
            self.dialog = Some(dialog);
        }
    }
}
