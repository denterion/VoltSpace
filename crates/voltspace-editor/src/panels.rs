use super::*;
use voltspace_components::{Category, Package, Spec, spec};
use voltspace_instruments::voltage;

fn symbol(ui: &Ui, at: Pos2, i: usize, s: f32, c: Color32) {
    let pt = |x: f32, y: f32| at + vec2(x, y) * s;
    let stroke = Stroke::new(1.6, c);
    let p = ui.painter();
    if matches!(i, 0 | 6 | 7) {
        for sign in [-1., 1.] {
            p.line_segment([pt(14. * sign, 0.), pt(8. * sign, 0.)], stroke);
        }
        p.rect_stroke(
            Rect::from_two_pos(pt(-8., -4.), pt(8., 4.)),
            0,
            stroke,
            StrokeKind::Middle,
        );
        if i == 6 {
            p.arrow(pt(-8., 8.), vec2(16., -16.) * s, stroke);
        }
        if i == 7 {
            p.arrow(pt(0., -10.), vec2(0., 6.) * s, stroke);
        }
    } else if i == 8 {
        p.add(Shape::line(
            (0..=36)
                .map(|k| {
                    pt(
                        k as f32 * 28. / 36. - 14.,
                        2. - 6. * (k as f32 * std::f32::consts::PI / 12.).sin().abs(),
                    )
                })
                .collect(),
            stroke,
        ));
    } else if matches!(i, 4 | 5 | 9 | 10) {
        for sign in [-1., 1.] {
            p.line_segment([pt(14. * sign, 0.), pt(4. * sign, 0.)], stroke);
            p.line_segment([pt(4. * sign, -6.), pt(4. * sign, 6.)], stroke);
        }
        if i == 10 {
            p.line_segment([pt(-11., -5.), pt(-5., -5.)], stroke);
            p.line_segment([pt(-8., -8.), pt(-8., -2.)], stroke);
        }
        if i == 5 || i == 9 {
            p.add(Shape::convex_polygon(
                vec![pt(-4., -6.), pt(-4., 6.), pt(4., 0.)],
                c,
                Stroke::NONE,
            ));
            if i == 5 {
                p.arrow(pt(5., -4.), vec2(4., -4.) * s, stroke);
            }
        }
    } else if i == 3 {
        p.line_segment([pt(-12., 0.), pt(12., 0.)], stroke);
        for x in [-12., 12.] {
            p.circle_filled(pt(x, 0.), 2. * s, c);
        }
    } else {
        p.circle_stroke(at, 7. * s, stroke);
        for sign in [-1., 1.] {
            p.line_segment([pt(7. * sign, 0.), pt(14. * sign, 0.)], stroke);
        }
        p.line_segment([pt(-4., 0.), pt(4., 0.)], stroke);
        if i == 1 {
            p.line_segment([pt(0., -4.), pt(0., 4.)], stroke);
        } else {
            p.add(Shape::line(
                vec![pt(1., -3.), pt(4., 0.), pt(1., 3.)],
                stroke,
            ));
        }
    }
}
fn section(ui: &mut Ui, title: &str, p: Palette) {
    ui.add_space(3.);
    ui.add_space(6.);
    ui.label(RichText::new(title).color(p.ink).strong().size(13.));
}
fn row(ui: &mut Ui, key: &str, v: impl ToString, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(key);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(v.to_string()).monospace().color(color));
        });
    });
}
pub(super) fn categories(t: Words) -> [(Category, &'static str); 5] {
    [
        (Category::Passive, t.passive),
        (Category::Source, t.sources),
        (Category::Semiconductor, t.semi),
        (Category::Electromechanical, t.electric_mech),
        (Category::Digital, t.digital),
    ]
}
fn mark(ui: &Ui, at: Pos2, spec: &Spec, size: f32, color: Color32) {
    let idx = match spec.symbol.as_str() {
        "R" => 0,
        "DC" => 1,
        "I" => 2,
        "C" => 4,
        "LED" => 5,
        "R↗" => 6,
        "POT" => 7,
        "L" => 8,
        "D" => 9,
        "C+" => 10,
        _ => {
            icons::device(ui.painter(), at, spec, size, color);
            return;
        }
    };
    symbol(ui, at, idx, size, color);
}
fn normalized(s: &str) -> String {
    s.replace("МОм", "megaω")
        .replace("MΩ", "megaω")
        .replace("MOhm", "megaω")
        .replace("Mohm", "megaω")
        .to_lowercase()
        .replace(',', ".")
        .replace("мк", "µ")
        .replace(['μ', 'u'], "µ")
        .replace("ом", "ω")
        .replace("ohm", "ω")
        .replace("гн", "h")
        .replace('ф', "f")
        .replace('п', "p")
        .replace('н', "n")
        .replace('м', "m")
        .replace('к', "k")
}
fn matches_part(part: &Spec, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let text = format!(
        "{} {} {} {} {} {} {:?} {:?}",
        part.id,
        part.ru,
        part.en,
        part.prefix,
        part.symbol,
        part.pins.join(" "),
        part.model,
        part.package
    )
    .to_lowercase();
    let nominal = normalized(&quantity(part.nominal, &part.unit)).replace(' ', "");
    query.split_whitespace().all(|word| {
        let n = normalized(word);
        if word.starts_with(|c: char| c.is_ascii_digit()) && n.ends_with('ω') {
            return nominal == n;
        }
        text.contains(&word.to_lowercase()) || nominal.contains(&n)
    })
}
pub(super) fn sensor_controls(
    ui: &mut Ui,
    c: &voltspace_circuit::Component,
    en: bool,
) -> Option<f64> {
    use voltspace_components::sensor::{Curve, Sensor};
    let sensor = Sensor::from_spec(spec(c))?;
    let (label, unit, values) = match sensor.curve {
        Curve::Ntc => (
            if en {
                "Temperature"
            } else {
                "Температура"
            },
            "°C",
            [0, 25, 50, 75],
        ),
        Curve::Light => (
            if en {
                "Illuminance"
            } else {
                "Освещённость"
            },
            if en { "lx" } else { "лк" },
            [1, 10, 100, 1000],
        ),
    };
    let current = sensor.stimulus(c.parameter.value_si);
    let text = current
        .map(|v| format!("{v:.2} {unit}"))
        .unwrap_or_else(|| {
            if en {
                "out of range".into()
            } else {
                "вне диапазона".into()
            }
        });
    ui.label(format!("{label} · {text}"));
    let mut choice = None;
    ui.horizontal_wrapped(|ui| {
        for x in values {
            let on = current.is_some_and(|v| (v - f64::from(x)).abs() < 1e-8);
            if ui.selectable_label(on, x.to_string()).clicked() && !on {
                choice = sensor.resistance(x.into());
            }
        }
    });
    ui.monospace(quantity(c.parameter.value_si, "Ω"));
    choice
}

fn details(ui: &mut Ui, part: &Spec, t: Words, en: bool) {
    ui.label(part.doc(en));
    ui.monospace(&part.id);
    ui.label(format!("{} · {}", t.pinout, part.pins.join("  ")));
    if let Some(m) = part.instrument {
        ui.label(format!("{} · {:?}", t.model, m.kind));
    } else {
        ui.label(format!("{} · {:?}", t.model, part.model));
    }
    math::show(ui, &part.formula, true);
    if !part.model.supported() && part.instrument.is_none() {
        ui.colored_label(ui.visuals().warn_fg_color, t.no_dc);
    }
    ui.label(t.ratings);
    let [v, i, p] = part.limits;
    ui.monospace(format!("{v} V   {i} A   {p} W"));
    let [x, y, z] = part.dimensions_mm;
    ui.label(format!("{} · {x} × {y} × {z}", t.dimensions));
    ui.label(&part.material);
    ui.weak(t.provenance);
    ui.label(&part.source);
    ui.monospace(&part.license);
}
#[test]
fn part_search_accepts_units_and_multiple_words() {
    let parts = voltspace_components::builtins();
    assert!(!matches_part(
        parts.iter().find(|p| p.id == "vs.r1m").unwrap(),
        "1mΩ"
    ));
    for (query, id) in [
        ("ceramic 100nf", "vs.ceramic"),
        ("22пФ", "vs.c22p"),
        ("1МОм", "vs.r1m"),
        ("1MΩ", "vs.r1m"),
        ("680ohm", "vs.r680"),
        ("100 нф керамич", "vs.ceramic"),
        ("резистор 1ком", "vs.resistor"),
        ("дроссель 2,2мгн", "vs.choke"),
        ("schottky 300mv", "vs.schottky"),
    ] {
        let matches: Vec<_> = parts
            .iter()
            .filter(|s| matches_part(s, query))
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(matches, [id], "{query}");
    }
}
impl Editor {
    pub(super) fn library(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
            icons::draw(ui.painter(), r.center(), Icon::Search, p.dim, false);
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text(t.search)
                    .desired_width(ui.available_width()),
            );
        });
        let en = self.settings.english;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.only_favorites, false, t.all);
            ui.selectable_value(&mut self.only_favorites, true, t.favorites);
            ui.toggle_value(&mut self.only_dc, "DC")
                .on_hover_text(if en {
                    "Only parts with a DC model"
                } else {
                    "Только элементы с моделью для расчёта DC"
                });
        });
        let library = self.doc().library.clone();
        let query = self.search.trim().to_owned();
        let mut found = false;
        ScrollArea::vertical()
            .id_salt("parts")
            .max_height((ui.available_height() * 0.54).clamp(185., 415.))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (cat, title) in categories(t) {
                    let rows: Vec<_> = library
                        .iter()
                        .enumerate()
                        .filter(|(i, s)| {
                            s.category == cat
                                && (!self.only_favorites || self.layout.favorite(*i, &s.id))
                                && (!self.only_dc || s.model.supported())
                                && matches_part(s, &query)
                        })
                        .collect();
                    if rows.is_empty() {
                        continue;
                    }
                    found = true;
                    CollapsingHeader::new(RichText::new(title).color(p.dim))
                        .id_salt(title)
                        .default_open(cat == Category::Passive)
                        .open(
                            (!query.is_empty() || self.only_favorites || self.only_dc)
                                .then_some(true),
                        )
                        .show(ui, |ui| {
                            for (i, part) in rows {
                                ui.push_id(&part.id, |ui| {
                                    ui.horizontal(|ui| {
                                        let width = (ui.available_width() - 30.).max(60.);
                                        let (r, response) = ui.allocate_exact_size(
                                            vec2(width, 25.),
                                            Sense::click_and_drag(),
                                        );
                                        response.dnd_set_drag_payload(i);
                                        let active = self.kind == i;
                                        if active || response.hovered() {
                                            ui.painter().rect_filled(
                                                r,
                                                1,
                                                if active { p.active } else { p.strip },
                                            );
                                        }
                                        let color = if part.model.supported() {
                                            p.sky
                                        } else {
                                            p.copper
                                        };
                                        mark(ui, r.left_center() + vec2(16., 0.), part, 0.9, color);
                                        let name = part.name(en);
                                        let mut job = text::LayoutJob::simple_singleline(
                                            name.to_owned(),
                                            FontId::proportional(13.),
                                            p.ink,
                                        );
                                        job.wrap = text::TextWrapping::truncate_at_width(
                                            (width - 34.).max(1.),
                                        );
                                        let label = ui.painter().layout_job(job);
                                        ui.painter_at(r).galley(
                                            r.left_center() + vec2(33., -label.size().y * 0.5),
                                            label,
                                            p.ink,
                                        );
                                        if active || response.has_focus() {
                                            ui.painter().vline(
                                                r.left() + 1.,
                                                r.y_range(),
                                                Stroke::new(2., p.sky),
                                            );
                                        }
                                        let show_star = response.hovered() || response.has_focus();
                                        response.widget_info(|| {
                                            WidgetInfo::labeled(WidgetType::Button, true, name)
                                        });
                                        if response
                                            .on_hover_ui(|ui| {
                                                ui.set_max_width(265.);
                                                ui.strong(name);
                                                details(ui, part, t, en);
                                            })
                                            .clicked()
                                        {
                                            self.kind = i;
                                            self.tool(Tool::Insert(i));
                                        }
                                        let (r, star) = ui
                                            .allocate_exact_size(Vec2::splat(20.), Sense::click());
                                        let fav = self.layout.favorite(i, &part.id);
                                        star.widget_info(|| {
                                            WidgetInfo::selected(
                                                WidgetType::Checkbox,
                                                true,
                                                fav,
                                                t.favorite,
                                            )
                                        });
                                        if fav || show_star || star.hovered() || star.has_focus() {
                                            icons::draw(
                                                ui.painter(),
                                                r.center(),
                                                Icon::Star,
                                                if fav || star.hovered() {
                                                    p.copper
                                                } else {
                                                    p.dim
                                                },
                                                fav,
                                            );
                                        }
                                        if star.on_hover_text(t.favorite).clicked() {
                                            if i < 3 {
                                                self.layout.favorites[i] = !fav;
                                            } else if i < 5 {
                                                self.layout.more_favorites[i - 3] = !fav;
                                            } else if fav {
                                                self.layout.starred.remove(&part.id);
                                            } else {
                                                self.layout.starred.insert(part.id.clone());
                                            }
                                        }
                                    })
                                });
                            }
                        });
                }
            });
        if !found {
            ui.weak(t.none_found);
            if ui
                .button(if en {
                    "Clear filters"
                } else {
                    "Сбросить фильтры"
                })
                .clicked()
            {
                self.search.clear();
                self.only_favorites = false;
                self.only_dc = false;
            }
        }
        section(ui, t.preview, p);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::hover());
        ui.painter().rect_filled(r, 1, p.bg);
        if let Some(part) = library.get(self.kind) {
            mark(ui, r.left_center() + vec2(30., 0.), part, 1.55, p.sky);
            ui.painter().text(
                r.left_center() + vec2(64., 0.),
                Align2::LEFT_CENTER,
                quantity(part.nominal, &part.unit),
                FontId::monospace(14.),
                p.ink,
            );
            ui.label(part.name(en));
            if !part.model.supported() && part.instrument.is_none() {
                ui.colored_label(p.copper, t.no_dc);
            }
            ui.collapsing(t.datasheet, |ui| details(ui, part, t, en));
        } else {
            symbol(ui, r.center(), 3, 1.5, p.sky);
        }
        ui.horizontal(|ui| {
            if ui.button(format!("+ {}", t.node)).clicked() {
                self.tool(Tool::Node);
            }
            if ui
                .selectable_label(self.doc().tool == Tool::Wire, t.wire)
                .clicked()
            {
                self.kind = WIRE;
                self.tool(Tool::Wire);
            }
        });
        if self.doc().tool == Tool::Wire {
            let en = self.settings.english;
            ui.checkbox(
                &mut self.doc_mut().chain_wires,
                if en {
                    "Chain wires"
                } else {
                    "Провода цепочкой"
                },
            )
            .on_hover_text(if en {
                "Continue from each terminal. Esc to finish."
            } else {
                "Продолжать с последнего вывода. Esc — завершить."
            });
        }
        ui.collapsing(t.links, |ui| {
            let k = self.kind;
            if library.get(k).is_some_and(|s| s.pins.len() > 2) {
                ui.label(t.single_place);
                return;
            }
            let d = self.doc_mut();
            let nodes = &d.session.project().circuit.nodes;
            for (i, key) in [t.from, t.to].into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(key);
                    if let Some(n) = nodes.iter().find(|n| n.id == d.ends[i]) {
                        ComboBox::from_id_salt(("node", i))
                            .selected_text(&n.name)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for n in nodes {
                                    ui.selectable_value(&mut d.ends[i], n.id, &n.name);
                                }
                            });
                    }
                });
            }
            if ui
                .add_enabled(d.ends[0] != d.ends[1], Button::new(t.start))
                .clicked()
            {
                d.insert(k, t);
            }
        });
        section(ui, t.scene, p);
        let d = self.doc_mut();
        let circuit = &d.session.project().circuit;
        let mut pick = None;
        for c in &circuit.components {
            ui.horizontal(|ui| {
                let selected = d.selected == Some(c.id) || d.spatial.selection.contains(&c.id);
                if ui.selectable_label(selected, &c.name).clicked() {
                    pick = Some(c.id);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(quantity(c.parameter.value_si, &spec(c).unit))
                            .color(if selected { p.mint } else { p.dim })
                            .monospace(),
                    );
                });
            });
        }
        ui.collapsing(format!("{} ({})", t.nets, circuit.nodes.len()), |ui| {
            for n in &circuit.nodes {
                if ui
                    .selectable_label(d.selected == Some(n.id), &n.name)
                    .clicked()
                {
                    pick = Some(n.id);
                }
            }
        });
        ui.collapsing(format!("{} ({})", t.wire, circuit.wires.len()), |ui| {
            for w in &circuit.wires {
                let [a, b] = w
                    .nodes
                    .map(|i| &circuit.nodes.iter().find(|n| n.id == i).unwrap().name);
                if ui
                    .selectable_label(d.selected == Some(w.id), format!("{a} - {b}"))
                    .clicked()
                {
                    pick = Some(w.id);
                }
            }
        });
        if let Some(id) = pick {
            d.pick_part(id, ui.input(|i| i.modifiers.shift));
            d.set_tool(Tool::Select);
        }
    }
    pub(super) fn inspector(&mut self, ui: &mut Ui) {
        let t = self.t();
        let p = self.palette;
        if self.settings.view_3d {
            self.spatial_properties(ui);
        }
        let en = self.settings.english;
        let three = self.settings.view_3d;
        let showing_scene = three || self.split;
        let d = self.doc_mut();
        if d.visual.field.layer == voltspace_render::field::Layer::Thermal {
            d.thermal_panel(ui, en);
        }
        if d.logic.active {
            d.logic.panel(ui, d.session.project(), d.selected, en);
        }
        d.sheet_properties(ui, en, t);
        let c = d.component().cloned();
        let project = d.session.project();
        let selected = d.selected;
        let node = project
            .circuit
            .nodes
            .iter()
            .find(|n| Some(n.id) == selected);
        let wire = project
            .circuit
            .wires
            .iter()
            .find(|w| Some(w.id) == selected);
        let ends = c
            .as_ref()
            .map(|c| c.nodes())
            .or_else(|| wire.map(|w| w.nodes));
        let positions = if let Some(part) = &c {
            part.all_nodes().collect::<Vec<_>>()
        } else if let Some(ids) = ends {
            ids.to_vec()
        } else {
            node.map(|n| vec![n.id]).unwrap_or_default()
        };
        if let Some(c) = &c {
            let part = spec(c);
            ui.horizontal_wrapped(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(32., 24.), Sense::hover());
                mark(ui, r.center(), part, 1., p.mint);
                ui.label(RichText::new(&c.name).strong().color(p.mint));
                ui.label(part.name(en));
            });
            if !d.logic.active && !part.model.supported() && part.instrument.is_none() {
                ui.colored_label(p.danger, t.no_dc);
            }
            ui.collapsing(t.datasheet, |ui| details(ui, part, t, en));
            if let Some(value) = sensor_controls(ui, c, en) {
                d.edit(Command::SetValue(c.id, value), t);
            }
            if let Some(mut k) = c.wiper {
                ui.label(t.wiper);
                if ui
                    .add(Slider::new(&mut k, 0.001..=0.999).fixed_decimals(3))
                    .changed()
                {
                    let mut next = d.session.project().clone();
                    if let Some(item) = next
                        .circuit
                        .components
                        .iter_mut()
                        .find(|item| item.id == c.id)
                    {
                        item.wiper = Some(k);
                    }
                    d.edit(Command::Replace(next), t);
                }
            }
            if matches!(c.definition, Switch | IdealSwitch | Spdt) {
                let mut on = c.parameter.value_si == 1.;
                if ui.checkbox(&mut on, t.static_mode).changed() {
                    d.edit(Command::SetValue(c.id, if on { 1. } else { 0. }), t);
                }
            }
            if part.package == Package::Axial
                && voltspace_components::bands(c.parameter.value_si).is_none()
            {
                ui.weak(t.code_unavailable);
            }
            ui.label(format!("{} · {}", t.pinout, part.pins.join("  ")));
            section(ui, t.electric, p);
            if part.instrument.is_some() {
                if ui
                    .button(if en {
                        "Open instrument"
                    } else {
                        "Открыть прибор"
                    })
                    .clicked()
                {
                    d.rack.open(c.id);
                }
            } else {
                ui.horizontal(|ui| {
                    ui.label(if c.definition == Led { t.knee } else { t.value });
                    let edit = ui.add(
                        TextEdit::singleline(&mut d.value)
                            .desired_width((ui.available_width() - 54.).max(40.))
                            .font(TextStyle::Monospace),
                    );
                    ui.monospace(&spec(c).unit);
                    if ui.button("OK").on_hover_text(t.apply).clicked()
                        || edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        match d.value.trim().replace(',', ".").parse::<f64>() {
                            Ok(v) => {
                                d.edit(Command::SetValue(c.id, v), t);
                            }
                            Err(_) => d.report(t.error_value),
                        }
                    }
                });
            }
        } else if let Some(n) = node {
            ui.label(format!(
                "{}   {}",
                if n.id == project.simulation.ground {
                    t.ground
                } else {
                    t.node_name
                },
                n.name
            ));
        } else if wire.is_some() {
            ui.label(t.wire);
            ui.weak(t.no_current);
        } else {
            ui.weak(t.empty);
        }
        if three && !positions.is_empty() {
            section(ui, t.physical, p);
            ui.horizontal(|ui| {
                ui.add_sized([43., 18.], Label::new(RichText::new(t.node_name).small()));
                let width = (ui.available_width() - 20.) / 3.;
                for name in ["X", "Y", "Z"] {
                    ui.add_sized([width, 18.], Label::new(name));
                }
            })
            .response
            .on_hover_text(t.axis);
            for (i, id) in positions.into_iter().enumerate() {
                let project = d.session.project();
                let mut pos = project.layout.positions[&id];
                let n = &project
                    .circuit
                    .nodes
                    .iter()
                    .find(|n| n.id == id)
                    .unwrap()
                    .name;
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [43., 20.],
                        Label::new(
                            RichText::new(c.as_ref().map_or(n, |c| &spec(c).pins[i]))
                                .monospace()
                                .size(12.),
                        )
                        .truncate(),
                    )
                    .on_hover_text(n);
                    let width = (ui.available_width() - 20.) / 3.;
                    for v in &mut pos {
                        ui.add_sized(
                            [width, 20.],
                            DragValue::new(v)
                                .speed(0.02)
                                .range(-1000.0..=1000.)
                                .max_decimals(2),
                        );
                    }
                });
                if pos != project.layout.positions[&id] {
                    d.edit(Command::Move(id, pos), t);
                }
            }
            if let Some([a, b]) = ends {
                let map = &d.session.project().layout.positions;
                let length = (0..3)
                    .map(|i| (map[&a][i] - map[&b][i]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                row(ui, t.length, format!("{length:.3}"), p.ink);
            }
        }
        if d.logic.active {
            if let Some(part) = c.as_ref() {
                section(ui, t.measure, p);
                for (id, pin) in part.all_nodes().zip(&spec(part).pins) {
                    if let Some(&v) = d.logic.view.nodes.get(&id) {
                        row(ui, pin, v, logic_color(v));
                    }
                }
            }
            return;
        }
        section(ui, t.measure, p);
        let overlay = showing_scene
            && d.rack.playback
            && !matches!(
                d.visual.field.layer,
                voltspace_render::field::Layer::Exterior | voltspace_render::field::Layer::Xray
            );
        if overlay
            && let Some(s) = &d.visual.field.data
            && let Some(time) = d.visual.sample
        {
            ui.strong(format!("3D   t = {}", quantity(time, "s")));
            if let Some(id) = selected {
                if let Some(r) = s.parts.get(&id) {
                    row(ui, t.voltage, quantity(r.voltage, "V"), p.mint);
                    row(ui, t.current, quantity(r.currents[0], "A"), p.sky);
                    row(ui, t.power, quantity(r.watts, "W"), p.copper);
                } else if let Some(v) = s.volts.get(&id) {
                    row(ui, t.voltage, quantity(*v, "V"), p.mint);
                } else if let Some(i) = s.wires.get(&id) {
                    row(ui, t.current, quantity(*i, "A"), p.sky);
                }
            }
        }
        if let Some(label) = c.as_ref().and_then(|part| d.rack.sample_label(part, en)) {
            ui.weak(if en {
                "Recorded signal"
            } else {
                "Запись сигнала"
            });
            ui.colored_label(p.sky, RichText::new(label).monospace());
        }
        if overlay || c.as_ref().is_some_and(|c| c.meter().is_some()) {
            ui.weak(if en {
                "DC operating point"
            } else {
                "Рабочая точка DC"
            });
        }
        if let Some(s) = c.as_ref().and_then(|c| d.state(c)) {
            for (key, value, u, color) in [
                (t.voltage, s.voltage, "V", p.mint),
                (t.current, s.current, "A", p.sky),
                (t.power, s.watts, "W", p.copper),
            ] {
                row(ui, key, quantity(value, u), color);
            }
        } else if let Some(s) = d.readings() {
            if let Some(v) = selected.and_then(|id| s.volts.get(&id)) {
                row(ui, t.voltage, quantity(*v, "V"), p.mint);
            } else if let Some(v) = ends.and_then(|ids| voltage(s, ids)) {
                row(ui, t.voltage, quantity(v, "V"), p.mint);
            } else {
                ui.weak(t.empty);
            }
        } else {
            ui.weak(match d.mode {
                Mode::Stop => t.stopped,
                Mode::Pause => t.pause,
                Mode::Run => t.failed,
            });
        }
        if let Some(v) = d.probe.and_then(|ids| voltage(d.readings()?, ids)) {
            row(ui, t.probe_result, quantity(v, "V"), p.mint);
        }
        section(ui, t.settings, p);
        let tolerance = d.session.project().simulation.relative_tolerance;
        ui.horizontal(|ui| {
            ui.label(t.tolerance);
            ComboBox::from_id_salt("tol")
                .selected_text(format!("{tolerance:e}"))
                .show_ui(ui, |ui| {
                    for v in [1e-6, 1e-9, 1e-12, 1e-14] {
                        if ui
                            .selectable_label(v == tolerance, format!("{v:e}"))
                            .clicked()
                        {
                            d.edit(Command::SetTolerance(v), t);
                        }
                    }
                });
        });
        if let Some(s) = d.readings() {
            row(ui, t.iterations, s.convergence.iterations, p.dim);
            row(ui, t.balance_w, format!("{:.2e}", s.power_balance_w), p.dim);
            row(
                ui,
                t.residual,
                format!("{:.2e}", s.relative_residual),
                p.dim,
            );
        }
        if let Some(c) = &c
            && let Some(s) = d.state(c)
        {
            let part = spec(c);
            if c.definition == Indicator {
                ui.label(format!(
                    "{} · {}",
                    t.binary,
                    u8::from(s.voltage >= c.parameter.value_si)
                ));
            }
            if c.terminals.len() > 2 {
                ui.weak(t.multinote);
            }
            let [v, i, w] = part.limits;
            if s.voltage.abs() > v || s.current.abs() > i || s.watts.abs() > w {
                ui.colored_label(p.copper, t.exceed);
            }
            if part.package == Package::Electrolytic && s.voltage < 0. {
                ui.colored_label(p.danger, t.reverse);
            }
        }
        section(ui, t.warn, p);
        if d.error.is_none() && d.diagnostic(t).is_none() {
            ui.colored_label(p.dim, t.no_errors);
        }
        for msg in [d.error.clone(), d.diagnostic(t)].into_iter().flatten() {
            ui.colored_label(p.danger, msg);
        }
        if let Some(id) = selected {
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(t.remove).clicked() {
                    d.remove(id, t);
                }
                if c.is_some() && button(ui, Icon::Rotate, t.rotate, false, true).clicked() {
                    if three {
                        d.rotate(t);
                    } else {
                        d.rotate_sheet(t);
                    }
                }
            });
        }
    }
}
