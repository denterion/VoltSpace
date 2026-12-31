use super::*;
use voltspace_project::board::{Board, Kind, PITCH, Pad, Point, Report, RouteHint, Track};
#[derive(Clone, Copy, PartialEq, Default)]
enum Action {
    #[default]
    Place,
    Route,
    Via,
    Cut,
    Remove,
    Probe,
}
pub(super) struct Mount {
    pub open: bool,
    tool: Action,
    pending: Option<Point>,
    back: bool,
    preview: bool,
    labels: bool,
    zoom: f32,
    pan: Vec2,
    angle: f32,
    pitch: i32,
    width: i32,
    vertical: bool,
    path: String,
    check: Option<VsResult<Report>>,
    message: String,
    dc: Vec<String>,
    meter: SocketMeter,
}
impl Default for Mount {
    fn default() -> Self {
        Self {
            open: false,
            tool: Action::Place,
            pending: None,
            back: false,
            preview: false,
            labels: true,
            zoom: 1.,
            pan: Vec2::ZERO,
            angle: -0.32,
            pitch: 4,
            width: 45,
            vertical: false,
            path: "board.kicad_pcb".into(),
            check: None,
            message: String::new(),
            dc: vec![],
            meter: SocketMeter::default(),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Probes {
    pub points: [Point; 2],
    pub ideal: bool,
}
impl Mount {
    /// Save only a complete pair. A partial selection is a transient gesture.
    pub(super) fn probes(&self) -> Option<Probes> {
        Some(Probes {
            points: self.meter.points.as_slice().try_into().ok()?,
            ideal: self.meter.ideal,
        })
    }
    pub(super) fn restore_probes(&mut self, probes: Probes) {
        self.meter.clear();
        self.meter.points.extend(probes.points);
        self.meter.ideal = probes.ideal;
        self.tool = Action::Probe;
        self.preview = false;
        self.pending = None;
    }
    pub fn invalidate(&mut self) {
        self.pending = None;
        self.check = None;
        self.meter.clear();
        self.dc.clear();
        self.message.clear()
    }
}
#[derive(Default)]
struct SocketMeter {
    move_lead: Option<usize>,
    points: Vec<Point>,
    ideal: bool,
    reading: Option<VsResult<f64>>,
}

impl SocketMeter {
    fn clear(&mut self) {
        self.points.clear();
        self.move_lead = None;
        self.reading = None;
    }
    fn touch(&mut self, pt: Point) {
        self.reading = None;
        if let Some(i) = self.move_lead
            && let Some(lead) = self.points.get_mut(i)
        {
            *lead = pt;
            return;
        }
        if self.points.len() == 2 {
            self.clear();
        }
        self.points.push(pt);
    }
    fn measure(
        &self,
        b: &Board,
        p: &Project,
        report: &Report,
        contacts: [Point; 2],
    ) -> VsResult<f64> {
        let (mut c, cfg) = b.assembled(p)?;
        let node = |at| {
            report
                .socket_node(&c, at)
                .ok_or(Error::Invalid("unconnected socket"))
        };
        let nodes = [node(contacts[0])?, node(contacts[1])?];
        if !self.ideal {
            voltspace_instruments::load_voltmeter(&mut c, nodes);
        }
        let result = voltspace_solver::solve(&c, cfg)?;
        voltspace_instruments::voltage(&result, nodes).ok_or(Error::Invalid("unconnected socket"))
    }
    fn panel(&mut self, ui: &mut Ui, en: bool, b: &Board, p: &Project, report: &Report) {
        let tr = |ru, english| if en { english } else { ru };
        ui.horizontal(|ui| {
            let was_ideal = self.ideal;
            ui.selectable_value(&mut self.ideal, true, tr("Идеальный", "Ideal"));
            ui.selectable_value(&mut self.ideal, false, tr("10 МОм", "10 MΩ"));
            if was_ideal != self.ideal {
                self.reading = None;
            }
        });
        if let &[red, black] = self.points.as_slice() {
            ui.horizontal(|ui| {
                ui.label(tr("Перенос", "Move"));
                ui.selectable_value(&mut self.move_lead, None, tr("Пара", "Pair"));
                ui.selectable_value(&mut self.move_lead, Some(0), "+");
                ui.selectable_value(&mut self.move_lead, Some(1), "COM");
            });
            if self.reading.is_none() {
                self.reading = Some(self.measure(b, p, report, [red, black]));
            }
            match self.reading.as_ref().unwrap() {
                Ok(value) => {
                    let color = if ui.visuals().dark_mode {
                        Color32::from_rgb(90, 227, 192)
                    } else {
                        Color32::from_rgb(0, 94, 83)
                    };
                    ui.label(
                        RichText::new(format!("{value:+.6} V"))
                            .monospace()
                            .size(19.)
                            .strong()
                            .color(color),
                    );
                }
                Err(Error::Invalid("unconnected socket")) => {
                    ui.label(tr("Нет контакта с цепью", "No circuit contact"));
                }
                Err(e) => {
                    ui.label(e.to_string());
                }
            }
        } else if self.points.is_empty() {
            ui.label(tr("Выберите +", "Select +"));
        } else {
            ui.label(tr("Выберите COM", "Select COM"));
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.points.len() == 2,
                    Button::new(tr("Поменять ±", "Swap ±")),
                )
                .clicked()
            {
                self.points.swap(0, 1);
                self.reading = None;
            }
            if ui.button(tr("Сброс", "Reset")).clicked() {
                self.clear();
            }
        });
    }
}
impl Editor {
    pub fn mount_preview(&mut self) {
        self.doc_mut().mount.preview = true;
    }
    /// External 3.3 V divider. The DevKit header contributes passive contacts only.
    pub fn esp32_demo(&mut self) -> VsResult<()> {
        let mut p = voltspace_labs::divider()?;
        p.name = "ESP32 · IO34".into();
        p.circuit.components[0].parameter.value_si = 3.3;
        let mut b = Board::new(Kind::Esp32);
        for (c, pair) in p.circuit.components.iter().zip([
            [[1, 1], [14, 1]],
            [[1, 3], [5, 3]],
            [[5, 4], [14, 4]],
        ]) {
            b.parts.insert(
                c.id,
                pair.map(|pt| Pad::new(pt.map(|x| x * PITCH))).to_vec(),
            );
        }
        p.set_board(b)?;
        self.next += 1;
        self.open(Ok(p), format!("esp32-{}", self.next));
        self.doc_mut().mount.open = true;
        Ok(())
    }
    pub fn strip_demo(&mut self) -> VsResult<()> {
        let mut p = voltspace_labs::divider()?;
        p.name = "R1 · R2 · Stripboard".into();
        let mut board = Board::new(Kind::Strip16);
        for (part, pair) in p.circuit.components.iter().zip([
            [[2, 3], [2, 12]],
            [[6, 3], [6, 7]],
            [[14, 3], [14, 12]],
        ]) {
            board.parts.insert(
                part.id,
                pair.map(|pt| Pad::new(pt.map(|x| x * PITCH))).to_vec(),
            );
        }
        board.tracks.push(Track {
            a: [11 * PITCH, 7 * PITCH],
            b: [11 * PITCH, 3 * PITCH],
            width: 50,
            back: false,
        });
        board.toggle_cut([3, 8])?;
        p.set_board(board)?;
        self.next += 1;
        self.open(Ok(p), format!("strip-{}", self.next));
        let m = &mut self.doc_mut().mount;
        m.open = true;
        m.tool = Action::Cut;
        Ok(())
    }
    pub fn rails_demo(&mut self) -> VsResult<()> {
        self.rail_divider(false)
    }
    pub fn repair_demo(&mut self) -> VsResult<()> {
        self.rail_divider(true)
    }
    fn rail_divider(&mut self, repair: bool) -> VsResult<()> {
        let mut p = voltspace_labs::divider()?;
        let mut b = Board::new(Kind::Split830);
        let grid = |x, y| [x * PITCH, y * PITCH];
        for (d, pads) in p.circuit.components.iter().zip([
            [grid(23, 1), grid(23, 2)],
            [grid(37, 6), grid(42, 6)],
            [grid(42, 7), grid(47, 7)],
        ]) {
            b.parts.insert(d.id, pads.map(Pad::new).to_vec());
        }
        for (a, b_end) in [
            (grid(37, 1), grid(37, 4)),
            (grid(47, 2), grid(47, 4)),
            (grid(29, 2), grid(31, 2)),
            (grid(29, 1), grid(31, 1)),
        ] {
            b.tracks.push(Track {
                a,
                b: b_end,
                back: false,
                width: 50,
            });
        }
        let bridge = if repair {
            b.tracks.pop();
            Some(
                b.inspect(&p)?
                    .suggest_bridge()
                    .ok_or(voltspace_core::Error::Invalid("rail divider"))?,
            )
        } else {
            None
        };
        p.set_board(b)?;
        self.next += 1;
        self.open(Ok(p), format!("rails-{}", self.next));
        let m = &mut self.doc_mut().mount;
        m.open = true;
        if let Some([from, _]) = bridge {
            m.tool = Action::Route;
            m.pending = Some(from);
        }
        Ok(())
    }
    pub fn mounting_demo(&mut self, pcb: bool) -> VsResult<()> {
        self.mounted_divider(pcb, None)
    }
    pub fn sensor_demo(&mut self, light: bool) -> VsResult<()> {
        self.mounted_divider(false, Some(if light { "vs.ldr-20k" } else { "vs.ntc-10k" }))
    }
    fn mounted_divider(&mut self, pcb: bool, sensor: Option<&str>) -> VsResult<()> {
        let mut p = voltspace_labs::divider()?;
        if let Some(key) = sensor {
            let part = voltspace_components::builtins()
                .iter()
                .find(|s| s.id == key)
                .ok_or(Error::Invalid("sensor"))?;
            p.name = format!("{} · 5 V", part.symbol);
            p.circuit.components[0].parameter.value_si = 5.;
            p.circuit.components[1].parameter.value_si = part.nominal;
            let load = &mut p.circuit.components[2];
            load.name = format!("{}1", part.prefix);
            load.spec = Some(Box::new(part.clone()));
            load.parameter.value_si = part.nominal;
        }
        let mut b = Board::new(if pcb { Kind::Pcb } else { Kind::Half });
        let positions = if pcb {
            [
                [[1500, 1250], [1500, 3750]],
                [[3200, 1250], [4500, 1250]],
                [[4500, 3750], [3200, 3750]],
            ]
        } else {
            [[[2, 1], [2, 2]], [[8, 6], [14, 6]], [[14, 7], [20, 7]]]
                .map(|pair| pair.map(|p| p.map(|x| x * PITCH)))
        };
        for (d, pads) in p.circuit.components.iter().zip(positions) {
            b.parts.insert(d.id, pads.map(Pad::new).to_vec());
        }
        if pcb {
            for (a, end, back) in [
                ([1500, 1250], [3200, 1250], false),
                ([4500, 1250], [6000, 1250], false),
                ([6000, 1250], [6000, 3750], true),
                ([6000, 3750], [4500, 3750], true),
                ([3200, 3750], [1500, 3750], false),
            ] {
                b.tracks.push(Track {
                    a,
                    b: end,
                    back,
                    width: 65,
                });
            }
            b.vias.push(Pad::new([6000, 1250]));
        } else {
            for x in [8, 20] {
                b.tracks.push(Track {
                    a: [x * PITCH, if x == 8 { PITCH } else { 2 * PITCH }],
                    b: [x * PITCH, 4 * PITCH],
                    back: false,
                    width: 50,
                });
            }
        }
        p.set_board(b)?;
        self.next += 1;
        let load = p.circuit.components[2].id;
        self.open(Ok(p), format!("mount-{}", self.next));
        let doc = self.doc_mut();
        doc.mount.open = true;
        if sensor.is_some() {
            doc.select(Some(load));
            doc.mount.tool = Action::Probe;
            doc.mount.meter.ideal = true;
            doc.mount.meter.points = vec![[14 * PITCH, 8 * PITCH], [20 * PITCH, 8 * PITCH]];
        }
        Ok(())
    }
}
impl Document {
    pub fn mounting(&mut self, ctx: &Context, en: bool) {
        if !self.mount.open {
            return;
        }
        let tr = |ru, english| if en { english } else { ru };
        let mut open = true;
        let mut history = None;
        let mut selection = self.selected;
        let mut update = None;
        let mut sensor_edit = None;
        let p = self.session.project();
        let m = &mut self.mount;
        let mut b = p
            .layout
            .board
            .as_deref()
            .cloned()
            .unwrap_or_else(|| Board::new(Kind::Half));
        let pcb = b.kind == Kind::Pcb;
        let strips = b.kind.prototyping().is_some_and(|(_, strip)| strip);
        if m.tool == Action::Cut && !strips || m.tool == Action::Probe && pcb {
            m.tool = Action::Place;
        }
        if m.check.is_none() {
            m.check = Some(b.inspect(p))
        }
        let mut changed = false;
        let window = Window::new(tr("Физический монтаж", "Physical assembly"))
            .id(Id::new("mount"))
            .open(&mut open)
            .default_pos(pos2(90., 65.))
            .default_size(vec2(1070., 555.))
            .min_size(vec2(690., 390.));
        let content = |ui: &mut Ui| {
            ui.horizontal_wrapped(|ui| {
                for (kind, label) in [
                    (Kind::Mini, "170"),
                    (Kind::Half, "400"),
                    (Kind::Full, "830"),
                    (Kind::Pcb, "PCB"),
                ] {
                    if ui
                        .selectable_label(b.kind == kind, label)
                        .on_hover_text(tr(
                            "Новая плата · заменяет текущий монтаж",
                            "New board · replaces current layout",
                        ))
                        .clicked()
                        && b.kind != kind
                    {
                        b = Board::new(kind);
                        changed = true;
                        m.tool = Action::Place;
                        m.zoom = 1.;
                        m.pan = Vec2::ZERO;
                    }
                }
                ui.separator();
                for (tool, name) in [
                    (Action::Place, tr("Установка", "Place")),
                    (
                        Action::Route,
                        if pcb {
                            tr("Дорожка", "Track")
                        } else {
                            tr("Перемычка", "Jumper")
                        },
                    ),
                    (Action::Via, "Via"),
                    (Action::Cut, tr("Разрез", "Cut")),
                    (Action::Remove, tr("Снять", "Remove")),
                ] {
                    if (pcb || tool != Action::Via)
                        && (strips || tool != Action::Cut)
                        && ui
                            .selectable_label(m.tool == tool && !m.preview, name)
                            .clicked()
                    {
                        m.preview = false;
                        m.pending = None;
                        m.tool = tool
                    }
                }
                ui.toggle_value(&mut m.preview, "3D");
                if ui.button(tr("Вписать", "Fit")).clicked() {
                    m.zoom = 1.;
                    m.pan = Vec2::ZERO
                }
                for (redo, name, enabled) in [
                    (false, text(en).undo, self.session.can_undo()),
                    (true, text(en).redo, self.session.can_redo()),
                ] {
                    if ui.add_enabled(enabled, Button::new(name)).clicked() {
                        history = Some(redo)
                    }
                }
                ui.toggle_value(&mut m.labels, tr("Подписи", "Labels"));
                ui.separator();
                ui.menu_button(
                    match b.kind {
                        Kind::Split830 => tr("830 · разрыв", "830 · split").to_owned(),
                        Kind::Bare300 => "300".to_owned(),
                        Kind::Bare630 => "630".to_owned(),
                        _ => match b.kind.prototyping() {
                            Some((w, strip)) => format!(
                                "{} {w}×18",
                                if strip {
                                    tr("Полосы", "Strip")
                                } else {
                                    tr("Площадки", "Pads")
                                }
                            ),
                            None => b
                                .kind
                                .breakout()
                                .unwrap_or(tr("Платы", "Boards"))
                                .to_owned(),
                        },
                    },
                    |ui| {
                        for (kind, label) in [
                            (
                                Kind::Split830,
                                tr("830 · раздельные шины", "830 · split rails"),
                            ),
                            (Kind::Bare300, tr("300 · без шин", "300 · no rails")),
                            (Kind::Bare630, tr("630 · без шин", "630 · no rails")),
                            (Kind::ArduinoNano, "Arduino Nano"),
                            (Kind::RaspberryPiPico, "Pico"),
                            (Kind::ArduinoUno, "Uno R3"),
                            (Kind::RaspberryPi40, "Pi 40"),
                            (Kind::ArduinoMega, "Mega 2560 R3"),
                            (Kind::RaspberryPi26, "Pi 26 rev. 2"),
                            (Kind::Esp32, "ESP32-DevKitC V4"),
                            (Kind::Esp32S3, "ESP32-S3-DevKitC-1"),
                            (Kind::Esp32C3, "ESP32-C3-DevKitM-1"),
                        ] {
                            if ui
                                .selectable_label(b.kind == kind, label)
                                .on_hover_text(format!(
                                    "{} · {}",
                                    kind.breakout()
                                        .unwrap_or(tr("Макетная плата", "Breadboard")),
                                    tr(
                                        "Новая плата заменит монтаж",
                                        "New board replaces the layout"
                                    )
                                ))
                                .clicked()
                                && b.kind != kind
                            {
                                b = Board::new(kind);
                                changed = true;
                                m.tool = Action::Place;
                                m.preview = false;
                                m.zoom = 1.;
                                m.pan = Vec2::ZERO;
                                ui.close();
                            }
                        }
                        ui.separator();
                        for kind in [
                            Kind::Perf12,
                            Kind::Perf24,
                            Kind::Perf36,
                            Kind::Strip16,
                            Kind::Strip32,
                        ] {
                            let (w, strip) = kind.prototyping().unwrap();
                            let name = if strip {
                                tr("Полосы", "Stripboard")
                            } else {
                                tr("Отдельные площадки", "Perfboard")
                            };
                            if ui
                                .selectable_label(b.kind == kind, format!("{name} · {w} × 18"))
                                .on_hover_text(tr(
                                    "Заменяет текущий монтаж",
                                    "Replaces current layout",
                                ))
                                .clicked()
                                && b.kind != kind
                            {
                                b = Board::new(kind);
                                changed = true;
                                m.tool = Action::Place;
                                m.preview = false;
                                m.zoom = 1.;
                                m.pan = Vec2::ZERO;
                                ui.close();
                            }
                        }
                    },
                );
            });
            if changed {
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if pcb {
                    ui.label("mm");
                    for axis in &mut b.size {
                        let mut v = *axis as f32 / 100.;
                        if ui
                            .add(DragValue::new(&mut v).range(5.0..=500.).speed(0.5))
                            .changed()
                        {
                            *axis = (v * 100.).round() as i32;
                            changed = true
                        }
                    }
                    ui.selectable_value(&mut m.back, false, "F.Cu");
                    ui.selectable_value(&mut m.back, true, "B.Cu");
                    ui.label(tr("Ширина", "Width"));
                    ui.add(
                        DragValue::new(&mut m.width)
                            .range(1..=500)
                            .suffix(" × 0.01 mm"),
                    );
                } else {
                    ui.label("2.54 mm");
                    if let Some(name) = b.kind.breakout() {
                        ui.small(format!(
                            "{} · {}",
                            name,
                            tr(
                                "макет без питания и прошивки",
                                "passive breakout, no firmware"
                            )
                        ));
                    }
                }
                if m.preview {
                    ui.add(
                        Slider::new(&mut m.angle, -std::f32::consts::PI..=std::f32::consts::PI)
                            .show_value(false)
                            .text(tr("Поворот", "Orbit")),
                    );
                } else if m.tool == Action::Place
                    && selection.is_some_and(|id| b.parts.contains_key(&id))
                {
                    ui.label(tr(
                        "Перенос посадочного места · для смены шага снимите компонент",
                        "Move footprint · remove to change span",
                    ));
                } else if m.tool == Action::Place {
                    ui.label(tr("Шаг", "Span"));
                    ui.add(
                        DragValue::new(&mut m.pitch)
                            .range(1..=20)
                            .suffix(" × 2.54 mm"),
                    );
                    ui.checkbox(&mut m.vertical, tr("Вертикально", "Vertical"));
                }
                if m.pending.is_some() && ui.button(tr("Отмена", "Cancel")).clicked() {
                    m.pending = None
                }
            });
            ui.separator();
            let body = |ui: &mut Ui| {
                let h = ui.available_height().max(280.);
                ui.allocate_ui_with_layout(vec2(213., h), Layout::top_down(Align::Min), |ui| {
                    ScrollArea::vertical().max_height(h).show(ui, |ui| {
                        ui.set_width(205.);
                        ui.strong(tr("Компоненты", "Components"));
                        for d in &p.circuit.components {
                            let mark = if b.parts.contains_key(&d.id) {
                                "[+]"
                            } else {
                                "[ ]"
                            };
                            if ui
                                .selectable_label(
                                    selection == Some(d.id),
                                    format!("{mark}  {}   ·   {} pin", d.name, d.terminals.len()),
                                )
                                .clicked()
                            {
                                selection = Some(d.id);
                                m.tool = Action::Place;
                                m.preview = false;
                                m.pending = None
                            }
                        }
                        if let Some(part)=p.circuit.components.iter().find(|c|Some(c.id)==selection)
                            && let Some(value)=super::panels::sensor_controls(ui,part,en) {
                            sensor_edit=Some((part.id,value));
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("KiCad");
                            ui.add(TextEdit::singleline(&mut m.path).desired_width(144.));
                        });
                        if ui
                            .button(tr("Импорт .kicad_pcb", "Import .kicad_pcb"))
                            .clicked()
                        {
                            match voltspace_project::kicad::load(Path::new(&m.path), p) {
                                Ok(board) => {
                                    b = board;
                                    changed = true;
                                    m.zoom = 1.;
                                    m.pan = Vec2::ZERO
                                }
                                Err(e) => m.message = e.to_string(),
                            }
                        }
                        ui.separator();
                        let run=ui.horizontal(|ui|{
                            let run=ui.button(tr("DC по монтажу","Assembly DC")).clicked();
                            if !pcb && ui.selectable_label(m.tool==Action::Probe,tr("Щупы · V DC","Probes · V DC")).clicked() {
                                m.pending=None;
                                m.tool=Action::Probe;
                            }
                            run
                        }).inner;
                        if m.tool==Action::Probe && let Some(Ok(report))=&m.check {
                            m.meter.panel(ui,en,&b,p,report);
                        }
                        if run {
                            m.message.clear();
                            m.dc.clear();
                            match b.assembled(p).and_then(|(c, cfg)| {
                                voltspace_solver::solve(&c, cfg).map(|s| (c, s))
                            }) {
                                Ok((c, s)) => {
                                    for d in c.components {
                                        let [a, b] = d.nodes();
                                        m.dc.push(format!(
                                            "{}  {:.5} V",
                                            d.name,
                                            s.volts[&a] - s.volts[&b]
                                        ))
                                    }
                                }
                                Err(e) => m.message = e.to_string(),
                            }
                        }
                        for line in &m.dc {
                            ui.monospace(line);
                        }
                        if !m.message.is_empty() {
                            ui.colored_label(ui.visuals().error_fg_color, &m.message);
                        }
                        ui.separator();
                        match m.check.as_ref().unwrap() {
                            Err(e) => {
                                ui.label(e.to_string());
                            }
                            Ok(report) => {
                                ui.strong(format!("DRC   ·   {}", report.issues.len()));
                                if !report.joins.is_empty()
                                    && ui
                                        .button(tr(
                                            "Добавить связи в схему",
                                            "Add joins to schematic",
                                        ))
                                        .on_hover_text(tr(
                                            "Включая замыкания! Старые связи сохранятся.",
                                            "Includes shorts! Existing wires are retained.",
                                        ))
                                        .clicked()
                                {
                                    let mut next = p.clone();
                                    match next.add_mount_connections() {
                                        Ok(()) => update = Some(next),
                                        Err(e) => m.message = e.to_string(),
                                    }
                                }
                                if !pcb && !report.opens.is_empty()
                                    && ui.button(tr("Подсказать перемычку","Suggest jumper"))
                                        .on_hover_text(tr("Выбрать начало для устранения обрыва","Pick a free start for an open net")).clicked()
                                {
                                    m.message.clear();
                                    if let Some([from,_])=report.suggest_bridge() {
                                        m.preview=false;
                                        m.tool=Action::Route;
                                        m.pending=Some(from);
                                    } else {
                                        m.message=tr("Нет свободной пары. Проверьте замыкания и занятые гнёзда.","No free pair. Check shorts and occupied sockets.").into();
                                    }
                                }
                                for issue in &report.issues {
                                    ui.monospace(issue_text(issue,en));
                                }
                            }
                        }
                    });
                });
                ui.separator();
                ui.vertical(|ui|{
 let tip=if m.preview && m.tool==Action::Probe {
 tr("Щелчок — поставить щуп · перетаскивание — вращение · ПКМ — сброс","Click a socket to probe · drag to orbit · right click to clear")
 }else if m.preview{
 tr("3D · ЛКМ — вращение, колесо — масштаб","3D · drag to orbit, wheel to zoom")
 }else if m.tool==Action::Probe {
 tr("ЛКМ — сначала +, затем COM · ПКМ — сброс · Измерение по монтажу","Click + then COM · right click to clear · measures the physical board")
 }else if !pcb && m.tool==Action::Route {
 if m.pending.is_some() {
 tr("Кольца — исходная сеть · квадраты — варианты соединения по схеме · ПКМ — отмена","Rings mark the source net · squares mark matching sockets · right click cancels")
 } else {
 tr("Выберите свободное гнездо. Кольца показывают соединённые контакты.","Select a free socket. Rings show connected contacts.")
 }
 }else if m.tool==Action::Cut{
 tr("Щёлкните между отверстиями, чтобы разрезать полосу. Повторный щелчок восстановит медь.","Click between holes to cut a strip. Click the gap again to restore copper.")
 }else{
 tr("ЛКМ — действие  ·  ПКМ — отмена  ·  СКМ — сдвиг  ·  Колесо — масштаб",
 "Click to edit  ·  right click to cancel  ·  middle drag to pan  ·  wheel to zoom")
 };
 ui.small(tip);
 if !changed{changed=m.canvas(ui,p,&mut b,selection,en);}
 });
            };
            ui.horizontal_top(body);
        };
        window.show(ctx, content);
        m.open = open;
        if changed {
            let mut next = p.clone();
            match next.set_board(b) {
                Ok(()) => update = Some(next),
                Err(e) => m.message = e.to_string(),
            }
        }
        if selection != self.selected {
            self.select(selection)
        }
        if let Some(redo) = history {
            self.history(redo, text(en))
        } else if let Some(next) = update {
            self.edit(Command::Replace(next), text(en));
        } else if let Some((id, value)) = sensor_edit {
            let points = self.mount.meter.points.clone();
            if self.edit(Command::SetValue(id, value), text(en)) {
                self.mount.meter.points = points;
            }
        }
    }
}
// A conductor may obstruct other sockets but not its own contacts.
enum Obstacle {
    Solid(Body),
    Conductor(Body, [Pos2; 2]),
    Label(Rect),
}

impl Obstacle {
    fn blocks(&self, socket: Pos2, pointer: Pos2) -> bool {
        let body = match self {
            Self::Label(bounds) => return bounds.contains(socket) || bounds.contains(pointer),
            Self::Conductor(_, contacts) if contacts.contains(&socket) => return false,
            Self::Solid(body) | Self::Conductor(body, _) => body,
        };
        body.covers(socket) || body.covers(pointer)
    }
}

// Screen-space stroke. A disc is a segment with coincident ends.
struct Body {
    start: Pos2,
    end: Pos2,
    radius: f32,
}

impl Body {
    fn covers(&self, pos: Pos2) -> bool {
        let span = self.end - self.start;
        let t = (pos - self.start).dot(span) / span.length_sq().max(f32::EPSILON);
        (self.start + span * t.clamp(0., 1.)).distance_sq(pos) <= self.radius * self.radius
    }
}

fn probe_alternative(
    report: &Report,
    socket: Point,
    flat: impl Fn(Point) -> Pos2,
    visible: Rect,
    obstacles: &[Obstacle],
) -> Option<Pos2> {
    let origin = flat(socket);
    report
        .connected_holes(socket)
        .filter(|&pt| pt != socket && report.route_hint(None, pt) == Some(RouteHint::Free))
        .map(flat)
        .filter(|&at| visible.contains(at) && !obstacles.iter().any(|item| item.blocks(at, at)))
        .min_by(|a, b| a.distance_sq(origin).total_cmp(&b.distance_sq(origin)))
}

fn probe_tag(rect: Rect, at: Pos2, index: usize, first: Option<Pos2>) -> Pos2 {
    let edge = rect.shrink2(vec2(19., 11.));
    let mut tag = edge.clamp(
        at + vec2(
            if index == 0 { -20. } else { 20. },
            if at.y > edge.bottom() - 28. {
                -25.
            } else {
                25.
            },
        ),
    );
    if index == 1
        && let Some(p) = first
    {
        let other = probe_tag(rect, p, 0, None);
        if (tag.x - other.x).abs() < 37. && (tag.y - other.y).abs() < 20. {
            tag.y = if other.y > edge.center().y {
                other.y - 47.
            } else {
                other.y + 47.
            };
        }
    }
    tag
}
fn issue_text(issue: &str, en: bool) -> String {
    if !en {
        for (code, ru) in [
            ("OPEN ", "Обрыв"),
            ("SHORT ", "Замыкание"),
            ("UNPLACED ", "Не установлен"),
            ("ISLAND ", "Без подключения"),
            ("DRILL / RING ", "Сверление / кольцо"),
            ("WIDTH ", "Ширина"),
            ("EDGE ", "Край"),
            ("PAD OVERLAP ", "Перекрытие площадок"),
            ("CLEARANCE ", "Зазор"),
        ] {
            if let Some(detail) = issue.strip_prefix(code) {
                return format!("{ru} · {detail}");
            }
        }
    }
    issue.to_owned()
}
impl Mount {
    fn canvas(
        &mut self,
        ui: &mut Ui,
        p: &Project,
        b: &mut Board,
        selected: Option<Object>,
        en: bool,
    ) -> bool {
        let (r, g) = ui.allocate_painter(
            ui.available_size().max(vec2(300., 220.)),
            Sense::click_and_drag(),
        );
        let rect = r.rect;
        let pcb = b.kind == Kind::Pcb;
        let rgb = Color32::from_rgb;
        let ink = rgb(19, 26, 34);
        let gold = rgb(246, 190, 87);
        let pale = rgb(203, 213, 218);
        let cyan = rgb(78, 219, 227);
        g.rect_filled(rect, 1., ink);
        if r.dragged_by(PointerButton::Middle) {
            self.pan += r.drag_delta()
        }
        if r.secondary_clicked() {
            if self.tool == Action::Probe {
                self.meter.clear();
            }
            self.pending = None
        }
        if self.preview && r.dragged_by(PointerButton::Primary) {
            self.angle += r.drag_delta().x * 0.01
        }
        if r.hovered() {
            let factor = ui.input(|i| i.smooth_scroll_delta.y);
            self.zoom = (self.zoom * (factor * 0.004).exp()).clamp(0.5, 15.);
        }
        let w = b.size[0] as f32;
        let h = b.size[1] as f32;
        let (sin, cos) = if self.preview {
            self.angle.sin_cos()
        } else {
            (0., 1.)
        };
        let tilt = if self.preview { 0.62 } else { 1. };
        let scale = self.zoom
            * ((rect.width() - 52.) / (w * cos.abs() + h * sin.abs()))
                .min((rect.height() - 70.) / ((w * sin.abs() + h * cos.abs()) * tilt));
        let center = rect.center() + self.pan;
        let project = |[x, y]: Point, z: f32| {
            let x = x as f32 - w / 2.;
            let y = y as f32 - h / 2.;
            center
                + vec2(
                    x * cos - y * sin,
                    (x * sin + y * cos) * tilt - if self.preview { z * 0.78 } else { 0. },
                ) * scale
        };
        let flat = |p| project(p, 0.);
        let size = b.size;
        let outline = [[0, 0], [size[0], 0], size, [0, size[1]]];
        if self.preview {
            for i in 0..4 {
                let a = outline[i];
                let b = outline[(i + 1) % 4];
                g.add(Shape::convex_polygon(
                    vec![flat(a), flat(b), project(b, -160.), project(a, -160.)],
                    if pcb {
                        rgb(16, 54, 49)
                    } else {
                        rgb(99, 112, 123)
                    },
                    Stroke::NONE,
                ));
            }
        }
        g.add(Shape::convex_polygon(
            outline.map(flat).to_vec(),
            if pcb { rgb(21, 83, 70) } else { pale },
            Stroke::new(1., rgb(115, 155, 147)),
        ));
        let line = |a, b, w: f32, col| {
            g.line_segment([a, b], Stroke::new(w.max(1.), col));
        };
        let label = |at, s: String, col| {
            g.text(at, Align2::CENTER_CENTER, s, FontId::monospace(12.), col);
        };
        if let Some(name) = b.kind.breakout() {
            let grid = |x, y| flat([x * PITCH, y * PITCH]);
            let lower = [0, 12 * PITCH];
            let upper = [size[0], 7 * PITCH];
            let panel = [[0, upper[1]], upper, [size[0], lower[1]], lower];
            let mask = if matches!(
                b.kind,
                Kind::ArduinoNano | Kind::ArduinoUno | Kind::ArduinoMega
            ) {
                rgb(21, 83, 128)
            } else {
                rgb(19, 95, 76)
            };
            g.add(Shape::convex_polygon(
                panel.map(flat).to_vec(),
                mask,
                Stroke::NONE,
            ));
            label(center, name.to_owned(), Color32::WHITE);
            if !self.preview {
                label(
                    grid(1, 9),
                    if matches!(b.kind, Kind::Esp32 | Kind::Esp32S3 | Kind::Esp32C3) {
                        "1"
                    } else if b.kind.pi_header() {
                        "1 · 2"
                    } else {
                        "USB"
                    }
                    .into(),
                    pale,
                );
            }
            for x in 1..size[0] / PITCH {
                for (a, z, row) in [(1, 5, 6), (14, 18, 13)] {
                    let Some(pin) = b.kind.header(x, a == 14) else {
                        continue;
                    };
                    let color = match pin {
                        "GND" | "AGND" => rgb(57, 92, 127),
                        "3V3" | "5V" | "VIN" | "VSYS" | "VBUS" => rgb(187, 66, 42),
                        _ => rgb(51, 105, 90),
                    };
                    line(grid(x, a), grid(x, z), 113. * scale, rgb(163, 182, 188));
                    if !self.preview && scale * PITCH as f32 > 14. {
                        let font = (scale * PITCH as f32 / 2.6).clamp(7., 13.);
                        g.text(
                            grid(x, row),
                            Align2::CENTER_CENTER,
                            pin,
                            FontId::monospace(font),
                            color,
                        );
                    }
                }
            }
            for pt in b.holes() {
                g.circle_filled(flat(pt), 46. * scale, ink);
            }
        } else if let Some((w, strip)) = b.kind.prototyping() {
            let copper = rgb(179, 103, 50);
            if strip {
                for y in 1..=18 {
                    let mut start = PITCH;
                    for &[_, left] in b.strip_cuts.range([y, 1]..[y, w]) {
                        let mid = left * PITCH + PITCH / 2;
                        line(
                            flat([start, y * PITCH]),
                            flat([mid - 40, y * PITCH]),
                            160. * scale,
                            copper,
                        );
                        line(
                            flat([mid, y * PITCH - 96]),
                            flat([mid, y * PITCH + 96]),
                            2.,
                            rgb(155, 35, 41),
                        );
                        start = mid + 40;
                    }
                    line(
                        flat([start, y * PITCH]),
                        flat([w * PITCH, y * PITCH]),
                        160. * scale,
                        copper,
                    );
                }
            }
            for pt in b.holes() {
                if !strip {
                    g.circle_filled(flat(pt), 86. * scale, copper);
                }
                g.circle_filled(flat(pt), 43. * scale, ink);
            }
        } else if !pcb {
            let grid = |x, y| flat([x * PITCH, y * PITCH]);
            for &(start, end) in b.rail_spans() {
                for y in [1, 2, 17, 18] {
                    let color = if y % 2 == 1 {
                        rgb(205, 61, 55)
                    } else {
                        rgb(31, 94, 189)
                    };
                    let dy = if y % 2 == 1 { -135 } else { 135 };
                    line(
                        flat([start * PITCH - 110, y * PITCH + dy]),
                        flat([end * PITCH + 110, y * PITCH + dy]),
                        2.,
                        color,
                    );
                }
            }
            for y in [4, 11] {
                for x in 1..size[0] / PITCH {
                    line(grid(x, y), grid(x, y + 4), 112. * scale, rgb(173, 187, 195));
                    if y == 4 && (x == 1 || x % 5 == 0) {
                        label(grid(x, 3), x.to_string(), ink)
                    }
                }
            }
            for (i, y) in (4..=8).chain(11..=15).enumerate() {
                if scale * PITCH as f32 > 12. {
                    label(
                        flat([85, y * PITCH]),
                        ((b'A' + i as u8) as char).to_string(),
                        ink,
                    )
                }
            }
            line(
                flat([0, size[1] / 2]),
                flat([size[0], size[1] / 2]),
                125. * scale,
                rgb(143, 158, 168),
            );
            for pt in b.holes() {
                g.circle_filled(flat(pt), 46. * scale, ink);
            }
        } else if !self.preview {
            let step = if scale > 0.08 { 250 } else { 500 };
            for x in (step..size[0]).step_by(step as usize) {
                for y in (step..size[1]).step_by(step as usize) {
                    let pt = flat([x, y]);
                    if rect.contains(pt) {
                        g.circle_filled(pt, 1., rgb(66, 128, 112));
                    }
                }
            }
        }
        let mut obstacles = Vec::new();
        let probing = self.preview && self.tool == Action::Probe && r.hovered();
        let mut record = |item| {
            if probing {
                obstacles.push(item);
            }
        };
        let conductor = |start, end, width: f32, contacts| {
            Obstacle::Conductor(
                Body {
                    start,
                    end,
                    radius: width.max(1.) * 0.5,
                },
                contacts,
            )
        };
        for t in &b.tracks {
            let col = if pcb {
                if t.back {
                    rgb(99, 163, 255)
                } else {
                    rgb(250, 117, 84)
                }
            } else if t.a[1] == PITCH {
                rgb(204, 49, 44)
            } else {
                rgb(28, 92, 198)
            };
            let (a, end) = (flat(t.a), flat(t.b));
            let mid = |v: Point| project(v, 260.);
            for (u, v) in if pcb {
                [(a, end); 3]
            } else {
                [(a, mid(t.a)), (mid(t.a), mid(t.b)), (mid(t.b), end)]
            } {
                let width = t.width as f32 * scale;
                record(conductor(u, v, width, [a, end]));
                line(u, v, width, col);
                if pcb {
                    break;
                }
            }
        }
        if let Some(Ok(report)) = &self.check {
            for [a, end] in &report.opens {
                g.add(Shape::dashed_line(
                    &[flat(*a), flat(*end)],
                    Stroke::new(1.3, if pcb { cyan } else { rgb(153, 63, 145) }),
                    6.,
                    4.,
                ));
            }
        }
        for pad in b.vias.iter().chain(b.parts.values().flatten()) {
            let radius = if pcb { pad.diameter as f32 / 2. } else { 53. };
            g.circle_filled(flat(pad.at), radius * scale, gold);
            if pcb {
                g.circle_filled(flat(pad.at), pad.drill as f32 * 0.5 * scale, ink);
            }
        }
        for d in &p.circuit.components {
            let Some(pads) = b.parts.get(&d.id) else {
                continue;
            };
            let a = pads[0].at;
            let end = pads[pads.len() - 1].at;
            let z = if self.preview { 260. } else { 0. };
            let (u, v) = (project(a, z), project(end, z));
            let c = if selected == Some(d.id) { cyan } else { gold };
            if pads.len() == 2 {
                let contacts = [flat(a), flat(end)];
                let lead = if pcb { pale } else { rgb(82, 91, 104) };
                for (start, end, color) in
                    [(contacts[0], u, pale), (contacts[1], v, pale), (u, v, lead)]
                {
                    record(conductor(start, end, 35. * scale, contacts));
                    line(start, end, 35. * scale, color);
                }
                let width = (200. * scale).clamp(9., 42.);
                let mid = u.lerp(v, 0.5);
                let sensor = d
                    .spec
                    .as_deref()
                    .and_then(voltspace_components::sensor::Sensor::from_spec);
                if let Some(sensor) = sensor {
                    let r = width * 0.84;
                    record(Obstacle::Solid(Body {
                        start: mid,
                        end: mid,
                        radius: r + 1.5,
                    }));
                    g.circle_filled(mid, r + 1.5, ink);
                    if sensor.curve == voltspace_components::sensor::Curve::Ntc {
                        g.circle_filled(mid, r, rgb(26, 98, 154));
                        g.circle_stroke(mid, r * 0.78, Stroke::new(1., rgb(75, 155, 204)));
                        line(
                            mid + vec2(-0.4, -0.28) * r,
                            mid + vec2(0.4, 0.28) * r,
                            1.8,
                            Color32::WHITE,
                        );
                    } else {
                        g.circle_filled(mid, r, rgb(245, 212, 162));
                        let mut last = mid - vec2(0.48, 0.55) * r;
                        for i in 0..4 {
                            let x = if i % 2 == 0 { 0.48 } else { -0.48 };
                            let next = mid + vec2(x, -0.55 + 0.36 * i as f32) * r;
                            line(last, next, (r * 0.14).max(1.), rgb(137, 53, 27));
                            last = next;
                        }
                    }
                } else {
                    let (left, right) = (u.lerp(v, 0.22), u.lerp(v, 0.78));
                    record(Obstacle::Solid(Body {
                        start: left,
                        end: right,
                        radius: width * 0.5 + 1.,
                    }));
                    line(left, right, width + 2., ink);
                    let resistor = d.definition == Resistor;
                    line(
                        u.lerp(v, 0.23),
                        u.lerp(v, 0.77),
                        width,
                        if resistor {
                            rgb(224, 188, 135)
                        } else {
                            rgb(55, 72, 88)
                        },
                    );
                    if resistor
                        && u.distance(v) > width * 2.2
                        && let Some(bands) = voltspace_components::bands(d.parameter.value_si)
                    {
                        let cross = (v - u).normalized().rot90() * width * 0.47;
                        for (f, index) in [0.29, 0.41, 0.53, 0.71].into_iter().zip(bands) {
                            let at = u.lerp(v, f);
                            let [red, green, blue] = voltspace_components::BAND_RGB[index];
                            line(at - cross, at + cross, width * 0.24, rgb(red, green, blue));
                        }
                    }
                }
            } else {
                for pad in pads {
                    let contact = flat(pad.at);
                    let top = project(pad.at, z);
                    record(conductor(contact, top, 35. * scale, [contact; 2]));
                    line(contact, top, 35. * scale, pale)
                }
                for pair in pads.windows(2) {
                    let start = project(pair[0].at, z);
                    let end = project(pair[1].at, z);
                    let width = (100. * scale).max(1.);
                    record(Obstacle::Solid(Body {
                        start,
                        end,
                        radius: width * 0.5,
                    }));
                    line(start, end, width, rgb(42, 49, 54))
                }
            }
            g.circle_stroke(
                flat(a),
                110. * scale,
                Stroke::new(1.5, if pcb { Color32::WHITE } else { ink }),
            );
            let at = u.lerp(v, 0.5) - vec2(0., (160. * scale).max(17.));
            if self.labels {
                let text = g.layout_no_wrap(d.name.clone(), FontId::monospace(12.), c);
                let bounds = Rect::from_center_size(at, text.size() + vec2(10., 3.));
                record(Obstacle::Label(bounds));
                g.rect_filled(bounds, 2., ink);
                g.galley(at - text.size() * 0.5, text, c);
            }
        }
        if self.tool == Action::Probe {
            for (i, &pt) in self.meter.points.iter().enumerate() {
                let (color, name) = if i == 0 {
                    (rgb(193, 34, 41), "+")
                } else {
                    (rgb(31, 43, 61), "COM")
                };
                let at = flat(pt);
                let tag = probe_tag(rect, at, i, self.meter.points.first().map(|&p| flat(p)));
                line(at, tag, 3., color);
                g.circle_filled(at, 5., color);
                g.circle_stroke(at, 6., Stroke::new(1.5, Color32::WHITE));
                let bounds = Rect::from_center_size(tag, vec2(34., 17.));
                record(Obstacle::Label(bounds));
                g.rect_filled(bounds, 2., color);
                label(tag, name.to_string(), Color32::WHITE);
            }
        }
        if self.preview && (self.tool != Action::Probe || pcb) {
            return false;
        }
        let tr = |ru, english| if en { english } else { ru };
        let report = self.check.as_ref().and_then(|result| result.as_ref().ok());
        let ring = (PITCH as f32 * scale * 0.34).clamp(2.5, 10.);
        let highlight = |report: &Report, pt, color| {
            for other in report.connected_holes(pt) {
                g.circle_stroke(flat(other), ring, Stroke::new(1.7, color));
            }
        };
        if !pcb && let (Some(a), Some(report)) = (self.pending, report) {
            highlight(report, a, rgb(141, 65, 8));
            for target in report.repair_targets(a) {
                let box_rect = Rect::from_center_size(flat(target), Vec2::splat(2. * ring));
                g.rect_stroke(
                    box_rect,
                    0.,
                    Stroke::new(1.8, rgb(0, 104, 75)),
                    StrokeKind::Middle,
                );
            }
            g.circle_filled(flat(a), ring + 1., ink);
            g.circle_filled(flat(a), ring, gold);
        }
        let Some(pos) = r.hover_pos() else {
            return false;
        };
        // Invert the same board-plane transform used by flat(), in reverse order.
        let offset = (pos - center) / scale;
        let y = offset.y / tilt;
        let delta = vec2(offset.x * cos + y * sin, y * cos - offset.x * sin) + vec2(w, h) * 0.5;
        if self.tool == Action::Cut {
            if let Some(gap @ [row, left]) =
                b.strip_gap([delta.x.round() as i32, delta.y.round() as i32])
            {
                let mid = left * PITCH + PITCH / 2;
                let restore = b.strip_cuts.contains(&gap);
                line(
                    flat([mid, row * PITCH - 110]),
                    flat([mid, row * PITCH + 110]),
                    3.,
                    if restore {
                        rgb(0, 170, 102)
                    } else {
                        rgb(230, 49, 60)
                    },
                );
                if r.clicked() {
                    return b.toggle_cut(gap).is_ok();
                }
            }
            return false;
        }
        let step = if pcb { 50. } else { PITCH as f32 };
        let snap = |v: f32| ((v / step).round() * step) as i32;
        let mut pt = [snap(delta.x), snap(delta.y)];
        if self.tool == Action::Probe {
            // Leave a dead zone between projected sockets. Never guess on a boundary.
            let socket = vec2(pt[0] as f32, pt[1] as f32);
            if b.group(pt).is_none() || (self.preview && (delta - socket).length() > step * 0.46) {
                return false;
            }
            let at = flat(pt);
            if obstacles.iter().any(|item| item.blocks(at, pos)) {
                ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                let alternative = report.and_then(|report| {
                    probe_alternative(
                        report,
                        pt,
                        flat,
                        g.clip_rect().shrink(ring + 3.),
                        &obstacles,
                    )
                });
                let message = if let Some(at) = alternative {
                    g.circle_stroke(at, ring + 1., Stroke::new(4., ink));
                    g.circle_stroke(at, ring + 1., Stroke::new(2., cyan));
                    tr(
                        "Гнездо закрыто · кольцо — та же сеть",
                        "Blocked · ring marks the same net",
                    )
                } else {
                    tr(
                        "Гнездо закрыто · поверните плату",
                        "Blocked · rotate the board",
                    )
                };
                let at = rect.center_top() + vec2(0., 14.);
                g.rect_filled(Rect::from_center_size(at, vec2(276., 22.)), 2., ink);
                label(at, message.to_owned(), gold);
                return false;
            }
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        let hint = report.and_then(|report| report.route_hint(self.pending, pt));
        if !pcb
            && let Some(report) = report
            && hint.is_some()
        {
            if self.pending.is_none() {
                highlight(report, pt, rgb(0, 111, 100));
            }
            if let Some(name) = b.kind.header(pt[0] / PITCH, pt[1] >= 14 * PITCH) {
                let text = if b.kind.pi_header() {
                    format!(
                        "#{} · {}",
                        2 * (pt[0] / PITCH) - i32::from(pt[1] < 14 * PITCH),
                        name
                    )
                } else {
                    name.to_owned()
                };
                label(rect.right_bottom() - vec2(60., 13.), text, gold);
            }
        }
        let mut hit = None;
        let mut best = if pcb {
            12.
        } else {
            (scale * PITCH as f32 * 0.5).min(12.)
        };
        for (id, pads) in &b.parts {
            for (i, pad) in pads.iter().enumerate() {
                let dist = flat(pad.at).distance(pos);
                if dist < best {
                    best = dist;
                    hit = Some((*id, i));
                    if pcb {
                        pt = pad.at
                    }
                }
            }
        }
        if pcb && hit.is_none() {
            for v in b
                .vias
                .iter()
                .map(|v| v.at)
                .chain(b.tracks.iter().flat_map(|t| [t.a, t.b]))
            {
                let dist = flat(v).distance(pos);
                if dist < best {
                    best = dist;
                    pt = v
                }
            }
        }
        let pin = hit
            .and_then(|(id, i)| {
                p.circuit
                    .components
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| format!("{} · {}", d.name, i + 1))
            })
            .unwrap_or_default();
        label(
            rect.left_bottom() + vec2(150., -13.),
            format!(
                "{:.2} × {:.2} mm  {pin}",
                pt[0] as f32 / 100.,
                pt[1] as f32 / 100.
            ),
            pale,
        );
        let mark = |v| {
            g.circle_stroke(
                flat(v),
                6.,
                Stroke::new(2., if pcb { cyan } else { rgb(151, 42, 141) }),
            );
        };
        mark(pt);
        let mut wire_color = gold;
        if !pcb && self.tool == Action::Route {
            use RouteHint::*;
            let (msg, color) = match hint {
                Some(Occupied) => (tr("Занято", "Occupied"), rgb(255, 132, 113)),
                Some(Conflict) => (
                    tr("Разные сети по схеме", "Schematic mismatch"),
                    rgb(255, 132, 113),
                ),
                Some(Connected) => (tr("Уже соединено", "Already connected"), gold),
                Some(Repair) => (tr("Устранит обрыв", "Repairs open"), rgb(85, 228, 175)),
                Some(Free) => (tr("Свободно", "Free"), cyan),
                None => (tr("Вне гнезда", "No socket"), pale),
            };
            wire_color = color;
            let at = rect.center_top() + vec2(0., 14.);
            g.rect_filled(Rect::from_center_size(at, vec2(196., 22.)), 2., ink);
            g.text(
                at,
                Align2::CENTER_CENTER,
                msg,
                FontId::proportional(13.),
                color,
            );
        }
        if let Some(a) = self.pending {
            line(flat(a), flat(pt), 2., wire_color)
        }
        let click = r.clicked();
        if !pcb && self.tool != Action::Remove && b.group(pt).is_none() {
            return false;
        }
        match self.tool {
            Action::Probe if click && !pcb => {
                self.meter.touch(pt);
                ui.ctx().request_repaint();
            }
            Action::Place => {
                if let Some(d) = p.circuit.components.iter().find(|d| Some(d.id) == selected) {
                    if let Some(existing) = b.parts.get(&d.id) {
                        let [x, y] = existing[0].at;
                        let mut pads = existing.clone();
                        for pad in &mut pads {
                            pad.at = [pt[0] + pad.at[0] - x, pt[1] + pad.at[1] - y];
                            mark(pad.at);
                        }
                        if click {
                            b.parts.insert(d.id, pads);
                        }
                        return click;
                    }
                    let mut pads = vec![];
                    for i in 0..d.terminals.len() {
                        let (x, y) = if d.terminals.len() == 2 {
                            (i as i32 * self.pitch, 0)
                        } else {
                            ((i / 2) as i32, (i % 2) as i32 * self.pitch)
                        };
                        let (x, y) = if self.vertical { (y, x) } else { (x, y) };
                        let v = [pt[0] + x * PITCH, pt[1] + y * PITCH];
                        mark(v);
                        pads.push(Pad::new(v));
                    }
                    if click {
                        b.parts.insert(d.id, pads);
                        return true;
                    }
                }
            }
            Action::Route if click => {
                if !pcb && matches!(hint, None | Some(RouteHint::Occupied)) {
                    return false;
                }
                if let Some(a) = self.pending.take() {
                    if a == pt {
                        return false;
                    }
                    b.tracks.push(Track {
                        a,
                        b: pt,
                        back: pcb && self.back,
                        width: if pcb { self.width } else { 50 },
                    });
                    return true;
                }
                self.pending = Some(pt)
            }
            Action::Via if click && pcb => {
                b.vias.push(Pad {
                    at: pt,
                    diameter: 100,
                    drill: 50,
                });
                return true;
            }
            Action::Remove if click => {
                if let Some((id, _)) = hit {
                    b.parts.remove(&id);
                    return true;
                }
                if let Some(i) = b.vias.iter().position(|v| v.at == pt) {
                    b.vias.remove(i);
                    return true;
                }
                if let Some(i) = b.tracks.iter().rposition(|t| {
                    let a = flat(t.a);
                    let v = flat(t.b) - a;
                    (!pcb || self.back == t.back)
                        && (a + v * ((pos - a).dot(v) / v.length_sq()).clamp(0., 1.)).distance(pos)
                            < 8.
                }) {
                    b.tracks.remove(i);
                    return true;
                }
            }
            _ => (),
        }
        false
    }
}

#[cfg(test)]
#[test]
fn diagnostic_language_preserves_labels() {
    for (code, ru) in [
        ("SHORT", "Замыкание"),
        ("OPEN", "Обрыв"),
        ("ISLAND", "Без подключения"),
    ] {
        let issue = format!("{code} R1.1 ↔ V1.1");
        assert_eq!(issue_text(&issue, true), issue);
        assert_eq!(issue_text(&issue, false), format!("{ru} · R1.1 ↔ V1.1"));
    }
    assert_eq!(issue_text("OTHER R2.1", false), "OTHER R2.1");
}

#[cfg(test)]
impl Mount {
    pub(super) fn meter_voltage(&self) -> Option<f64> {
        self.meter.reading.as_ref()?.as_ref().ok().copied()
    }
}

#[cfg(test)]
#[test]
fn sensor_dividers_and_meter_loading() {
    use voltspace_components::sensor::Sensor;
    let mut e = Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap();
    let mut meter = SocketMeter {
        ideal: true,
        ..Default::default()
    };
    let at = |x, y| [x * PITCH, y * PITCH];
    for light in [false, true] {
        e.sensor_demo(light).unwrap();
        let mut p = e.doc().session.project().clone();
        let d = &p.circuit.components[2];
        let curve = Sensor::from_spec(d.spec.as_ref().unwrap()).unwrap();
        let read = |p: &Project, m: &SocketMeter, a, b| {
            let board = p.layout.board.as_ref().unwrap();
            m.measure(board, p, &board.inspect(p).unwrap(), [a, b])
        };
        let red = at(14, 8);
        let black = at(20, 8);
        let initial = p.clone();
        assert!((read(&p, &meter, red, black).unwrap() - 2.5).abs() < 1e-10);
        assert!((read(&p, &meter, black, red).unwrap() + 2.5).abs() < 1e-10);
        assert_eq!(read(&p, &meter, red, at(14, 5)).unwrap(), 0.);
        assert!(read(&p, &meter, red, at(14, 11)).is_err());
        assert!((read(&p, &meter, at(1, 1), at(29, 2)).unwrap() - 5.).abs() < 1e-10);
        meter.ideal = false;
        let reference = if light { 20000. } else { 10000. };
        let expected = 5. / (2. + reference / 1e7);
        assert!((read(&p, &meter, red, black).unwrap() - expected).abs() < 1e-10);
        assert_eq!(p, initial);
        meter.ideal = true;
        let ratio = if light {
            10_f64.powf(-0.7)
        } else {
            (3950_f64 * (1. / 323.15 - 1. / 298.15)).exp()
        };
        p.circuit.components[2].parameter.value_si =
            curve.resistance(if light { 100. } else { 50. }).unwrap();
        let reopened = Project::decode(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(reopened, p);
        let v = read(&reopened, &meter, red, black).unwrap();
        assert!((v - 5. * ratio / (1. + ratio)).abs() < 1e-10);
    }
}

#[test]
fn probe_tags_stay_separate_at_edges_and_in_reverse_order() {
    let rect = Rect::from_min_size(Pos2::ZERO, vec2(300., 220.));
    for first in [pos2(5., 5.), pos2(295., 215.), pos2(160., 90.)] {
        for second in [first, first - vec2(40., 0.), first - vec2(0., 10.)] {
            let a = probe_tag(rect, first, 0, None);
            let b = probe_tag(rect, second, 1, Some(first));
            assert!(rect.contains(a) && rect.contains(b));
            assert!((a.x - b.x).abs() >= 37. || (a.y - b.y).abs() >= 20.);
        }
    }
}

#[cfg(test)]
#[test]
fn rotated_board_probe_clicks() {
    let mut e = Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap();
    e.sensor_demo(false).unwrap();
    let p = e.doc().session.project();
    let mut board = *p.layout.board.clone().unwrap();
    let ctx = Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(880., 640.));
    let pan = vec2(43., -27.);
    let zoom = 1.4;
    let mut mount = Mount {
        tool: Action::Probe,
        preview: true,
        angle: std::f32::consts::FRAC_PI_2,
        zoom,
        pan,
        ..Default::default()
    };
    let [w, h] = board.size.map(|n| n as f32);
    let scale = zoom * (828. / h).min(570. / (w * 0.62));
    let target = |x: i32, y: i32| {
        screen.center()
            + pan
            + vec2(
                h / 2. - (y * PITCH) as f32,
                ((x * PITCH) as f32 - w / 2.) * 0.62,
            ) * scale
    };
    let mut click = |mount: &mut Mount, pos: Pos2| {
        for pressed in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            input.events.push(bevy_egui::egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(bevy_egui::egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
            let mut frame = ctx.run_ui(input, |ui| {
                assert!(!mount.canvas(ui, p, &mut board, None, false));
            });
            frame.textures_delta.clear();
        }
    };
    click(&mut mount, target(14, 8));
    click(&mut mount, target(20, 8));
    let points = mount.probes().expect("two projected sockets").points;
    assert_eq!(points, [[14 * PITCH, 8 * PITCH], [20 * PITCH, 8 * PITCH]]);
    click(&mut mount, target(14, 10));
    assert_eq!(mount.probes().unwrap().points, points);
    click(&mut mount, target(14, 8).lerp(target(15, 8), 0.5));
    assert_eq!(mount.probes().unwrap().points, points);
    mount.meter.reading = Some(Ok(2.5));
    mount.meter.move_lead = Some(1);
    // At 90 degrees R1 hides (10,6) and the NTC disc hides (16,7).
    for pos in [target(10, 6), target(16, 7), target(7, 1), target(13, 6)] {
        click(&mut mount, pos);
        assert_eq!(mount.probes().unwrap().points, points);
        assert_eq!(mount.meter_voltage(), Some(2.5));
    }
    mount.angle = 0.;
    mount.zoom = 1.;
    let front_scale = (828. / w).min(570. / (h * 0.62));
    let label_center = screen.center()
        + pan
        + vec2(
            11. * PITCH as f32 - w / 2.,
            (6. * PITCH as f32 - h / 2.) * 0.62 - 260. * 0.78,
        ) * front_scale
        - vec2(0., (160. * front_scale).max(17.));
    click(&mut mount, label_center);
    assert_eq!(mount.probes().unwrap().points, points);
    mount.labels = false;
    click(&mut mount, label_center);
    assert_eq!(mount.probes().unwrap().points[1], [11 * PITCH, 4 * PITCH]);
    mount.labels = true;
    mount.angle = std::f32::consts::FRAC_PI_2;
    mount.zoom = zoom;
    click(&mut mount, target(8, 1));
    assert_eq!(mount.probes().unwrap().points[1], [8 * PITCH, PITCH]);
    click(&mut mount, target(14, 5));
    assert_eq!(
        mount.probes().unwrap().points,
        [points[0], [14 * PITCH, 5 * PITCH]]
    );
    assert!(mount.meter.reading.is_none());
    mount.meter.move_lead = Some(0);
    click(&mut mount, target(20, 8));
    assert_eq!(
        mount.probes().unwrap().points,
        [points[1], [14 * PITCH, 5 * PITCH]]
    );
    mount.meter.clear();
    assert!(mount.meter.move_lead.is_none());
}

#[cfg(test)]
#[test]
fn probe_alternative_stays_on_net_and_skips_hidden_or_occupied_holes() {
    let mut e = Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap();
    e.sensor_demo(false).unwrap();
    let p = e.doc().session.project();
    let board = p.layout.board.as_ref().unwrap();
    let report = board.inspect(p).unwrap();
    let flat = |[x, y]: Point| pos2(x as f32 / PITCH as f32, y as f32 / PITCH as f32);
    let at = [14 * PITCH, 8 * PITCH];
    // Rows 7 and 6 are occupied by the NTC and R1.
    let visible = Rect::from_min_max(pos2(0., 0.), pos2(30., 20.));
    let pick =
        |bounds, obstacles: &[Obstacle]| probe_alternative(&report, at, flat, bounds, obstacles);
    assert_eq!(pick(visible, &[]), Some(pos2(14., 5.)));
    let disc = Body {
        start: pos2(14., 5.),
        end: pos2(14., 5.),
        radius: 0.4,
    };
    assert_eq!(pick(visible, &[Obstacle::Solid(disc)]), Some(pos2(14., 4.)));
    let bar = Body {
        start: pos2(13., 4.5),
        end: pos2(15., 4.5),
        radius: 0.6,
    };
    assert_eq!(pick(visible, &[Obstacle::Solid(bar)]), None);
    assert_eq!(
        pick(Rect::from_min_max(pos2(0., 6.), pos2(30., 20.)), &[]),
        None
    );
}
