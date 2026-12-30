use super::*;
use std::fmt::Write;
const COLORS: [Color32; 5] = [
    Color32::from_rgb(255, 201, 65),
    Color32::from_rgb(67, 211, 255),
    Color32::from_rgb(251, 127, 178),
    Color32::from_rgb(88, 222, 140),
    Color32::WHITE,
];
pub(super) fn plot_kind(k: Kind) -> bool {
    matches!(k, Scope2 | Scope4 | Spectrum | Logic | Generator)
}
pub(super) struct Panel {
    time: f64,
    scale: [f64; 4],
    channel: usize,
    level: f64,
    rising: bool,
    trigger: bool,
    xy: bool,
    math: usize,
    cursors: [f64; 2],
    saved: String,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            time: 0.0005,
            scale: [1.; 4],
            channel: 0,
            level: 0.,
            rising: true,
            trigger: false,
            xy: false,
            math: 0,
            cursors: [0.2, 0.6],
            saved: String::new(),
        }
    }
}
pub(super) fn labels(m: Meter) -> &'static [&'static str] {
    match m.kind {
        Wattmeter => &["power_W", "voltage_V", "current_A"],
        Generator | Supply => &["voltage_V", "current_A"],
        Scope2 => &["CH1_V", "CH2_V"],
        Scope4 | Logic => &["CH1_V", "CH2_V", "CH3_V", "CH4_V"],
        _ => match m.range {
            Range::Adc | Range::Aac => &["current_A"],
            Range::Ohms | Range::Continuity => &["resistance_ohm"],
            _ => &["voltage_V"],
        },
    }
}
fn grid(ui: &mut Ui) -> (Painter, Rect) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 184.), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 0, Color32::from_rgb(11, 19, 26));
    for (n, horizontal) in [(10, false), (8, true)] {
        for i in 1..n {
            let f = i as f32 / n as f32;
            let stroke = Stroke::new(1., Color32::from_gray(if i * 2 == n { 78 } else { 43 }));
            if horizontal {
                p.hline(r.x_range(), r.top() + r.height() * f, stroke);
            } else {
                p.vline(r.left() + r.width() * f, r.y_range(), stroke);
            }
        }
    }
    (p, r)
}
fn save(c: &Component, content: String) -> VsResult<String> {
    use std::io::Write;
    let file = format!("voltspace-{}-{}.csv", c.name, Object::new_v4());
    let mut out = std::fs::File::create_new(&file)?;
    out.write_all(content.as_bytes())?;
    out.flush()?;
    Ok(file)
}
fn raw_csv(m: Meter, data: &Trace, bins: Option<&[(f64, f64)]>) -> String {
    if let Some(bins) = bins {
        let mut raw = String::from("frequency_Hz,peak_V\n");
        for (f, v) in bins {
            writeln!(raw, "{f},{v}").unwrap();
        }
        return raw;
    }
    if m.kind != Logic {
        return data.csv(labels(m));
    }
    let mut raw = String::from("time_s,D1,D2,D3,D4\n");
    for i in 0..N {
        write!(raw, "{}", i as f64 * data.dt).unwrap();
        for ch in &data.channels {
            raw.push(',');
            if let Some(y) = ch {
                raw.push(if y[i] >= m.threshold { '1' } else { '0' });
            }
        }
        raw.push('\n');
    }
    raw
}

pub(crate) fn sample_label(m: Meter, data: &Trace, en: bool) -> Option<String> {
    if !m.kind.signal_meter() {
        return None;
    }
    let y = data.get(0)?;
    Some(match signal::signal_reading(m, y, data.dt) {
        Some(v) if v != 0. && v.abs() < 1e-5 => format!("{v:.5e} {}", reading_unit(m.kind)),
        Some(v) => format!("{v:.7} {}", reading_unit(m.kind)),
        None => tr(en, "Нет корректного измерения", "No valid reading").into(),
    })
}
fn reading_unit(kind: Kind) -> &'static str {
    match kind {
        TrueRms => "V RMS",
        PeakToPeak => "Vpp",
        Period => "s",
        Duty => "%",
        Crest => "CF",
        Dbv => "dBV",
        _ => "",
    }
}
fn summary_csv(m: Meter, data: &Trace) -> String {
    if m.kind.signal_meter() {
        let value = data
            .get(0)
            .and_then(|y| signal::signal_reading(m, y, data.dt))
            .map(|v| v.to_string())
            .unwrap_or_default();
        let threshold = if m.kind == Duty {
            m.threshold.to_string()
        } else {
            String::new()
        };
        return format!(
            "instrument,reading,unit,threshold_V\n{:?},{value},{},{threshold}\n",
            m.kind,
            reading_unit(m.kind)
        );
    }
    let mut summary = String::from(
        "channel,mean,rms,ac_rms,amplitude,frequency_Hz,period_s,phase_deg,continuity\n",
    );
    let field = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
    for (i, &label) in labels(m).iter().enumerate() {
        let Some(y) = data.get(i) else { continue };
        let s = signal::stats(y, data.dt);
        let phase = data.get(0).and_then(|x| signal::phase(x, y, data.dt));
        let continuity = match m.range {
            Range::Continuity if s.mean <= m.threshold => "1",
            Range::Continuity => "0",
            _ => "",
        };
        writeln!(
            summary,
            "{label},{},{},{},{},{},{},{},{continuity}",
            s.mean,
            s.rms,
            s.ac,
            s.amplitude,
            field(s.period.map(f64::recip)),
            field(s.period),
            field(phase)
        )
        .unwrap();
    }
    summary
}

fn export_buttons(
    ui: &mut Ui,
    m: Meter,
    data: &Trace,
    bins: Option<&[(f64, f64)]>,
    en: bool,
) -> Option<String> {
    let available = data.channels.iter().any(Option::is_some);
    let raw = ui.add_enabled(
        available && (m.kind != Spectrum || bins.is_some()),
        Button::new("CSV"),
    );
    let summary = ui.add_enabled(available, Button::new(tr(en, "Итоги CSV", "Summary CSV")));
    if raw.clicked() {
        Some(raw_csv(m, data, bins))
    } else if summary.clicked() {
        Some(summary_csv(m, data))
    } else {
        None
    }
}

impl Panel {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        m: Meter,
        data: &Trace,
        bins: Option<&[(f64, f64)]>,
        c: &Component,
        en: bool,
    ) {
        let scope = matches!(m.kind, Scope2 | Scope4);
        if m.kind == Spectrum {
            if let Some(bins) = bins {
                let (f, peak) = bins
                    .iter()
                    .copied()
                    .skip(1)
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                ui.monospace(format!(
                    "Δf {:.4} Hz    0 … {:.1} Hz    Hann",
                    bins[1].0,
                    bins.last().unwrap().0
                ));
                if peak > 1e-12 * bins[0].1 {
                    ui.strong(format!("MAX   {f:.3} Hz    {peak:.6e} Vpk"));
                } else {
                    ui.weak(tr(en, "Нет переменной составляющей", "No AC signal"));
                }
                let peak = peak.max(bins[0].1);
                let (p, r) = grid(ui);
                for &(hz, v) in bins {
                    let x = r.left() + r.width() * (hz / bins.last().unwrap().0) as f32;
                    let top = r.bottom() - r.height() * (v / peak.max(1e-24)).min(1.) as f32;
                    p.vline(x, top..=r.bottom(), Stroke::new(1.3, COLORS[1]));
                }
            } else {
                ui.weak("CH1 —");
            }
        } else if scope || matches!(m.kind, Logic | Generator) {
            self.plot(ui, m, data, en);
        } else if let Some(y) = data.get(0) {
            let (s, timing) = signal::measure(y, data.dt);
            let reading = match m.kind {
                k if k.signal_meter() => {
                    sample_label(m, data, en).unwrap_or_else(|| String::from("—"))
                }
                Counter if timing.is_some() && s.period.is_none() => {
                    tr(en, "Нестабильный период", "Unstable period").into()
                }
                Counter => s
                    .period
                    .map(|t| format!("{:.5} Hz", 1. / t))
                    .unwrap_or_else(|| tr(en, "Недостаточно фронтов", "Insufficient edges").into()),
                Wattmeter => format!("{:.7} W", s.mean),
                _ => match m.range {
                    Range::Adc => format!("{:.8} A", s.mean),
                    Range::Aac => format!("{:.8} A RMS", s.ac),
                    Range::Vac => format!("{:.7} V RMS", s.ac),
                    Range::Ohms => format!("{:.6} Ω", s.mean),
                    Range::Continuity => format!(
                        "{:.4} Ω  ·  {}",
                        s.mean,
                        if s.mean <= m.threshold {
                            tr(en, "Замкнуто", "Closed")
                        } else {
                            tr(en, "Разрыв", "Open")
                        }
                    ),
                    Range::Diode => format!("{:.6} V   Vf", s.mean),
                    Range::Vdc => format!("{:.7} V", s.mean),
                },
            };
            ui.label(RichText::new(reading).monospace().size(21.).strong());
            if matches!(m.kind, Counter | Period)
                && let Some(t) = timing
            {
                if t.intervals == 1 {
                    ui.weak(tr(
                        en,
                        "Один интервал. Увеличьте запись для проверки.",
                        "One interval. Extend the record to check stability.",
                    ));
                } else {
                    ui.monospace(format!(
                        "{} {}   ·   {} {:.2}%",
                        tr(en, "Интервалы", "Intervals"),
                        t.intervals,
                        tr(en, "Разброс", "Spread"),
                        t.spread * 100.
                    ))
                    .on_hover_text(tr(
                        en,
                        "(Tmax − Tmin) / Tср. Предел 10 %.",
                        "(Tmax − Tmin) / Tmean. Limit 10%.",
                    ));
                }
            }
            if m.kind == Wattmeter {
                ui.monospace(format!(
                    "U rms {:.5} V     I rms {:.7} A",
                    signal::stats(data.get(1).unwrap(), data.dt).rms,
                    signal::stats(data.get(2).unwrap(), data.dt).rms
                ));
            }
        } else {
            ui.weak(tr(en, "Подключите щупы", "Connect leads"));
        }
        if m.kind.source()
            && let Some(i) = data.get(1)
        {
            let a = signal::stats(i, data.dt);
            ui.monospace(format!("I out  {:.7} A DC    {:.7} A RMS", a.mean, a.rms));
        }
        ui.horizontal_wrapped(|ui| {
            ui.weak(format!("{}   ·   {:.3} kSa/s", N, 0.001 / data.dt));
            if let Some(csv) = export_buttons(ui, m, data, bins, en) {
                self.saved = save(c, csv).unwrap_or_else(|e| e.to_string());
            }
        });
        if !self.saved.is_empty() {
            ui.small(&self.saved);
        }
    }
    fn plot(&mut self, ui: &mut Ui, m: Meter, data: &Trace, en: bool) {
        let logic = m.kind == Logic;
        let scope = matches!(m.kind, Scope2 | Scope4);
        let count = if m.kind == Generator {
            1
        } else {
            data.channels.len()
        };
        ui.horizontal_wrapped(|ui| {
            for (j, &color) in COLORS.iter().enumerate().take(count) {
                ui.selectable_value(
                    &mut self.channel,
                    j,
                    RichText::new(format!(
                        "CH{}{}",
                        j + 1,
                        if data.get(j).is_some() { "" } else { " —" }
                    ))
                    .color(if ui.visuals().dark_mode {
                        color
                    } else {
                        ui.visuals().text_color()
                    }),
                );
            }
            if !self.xy {
                number(
                    ui,
                    &mut self.time,
                    " s/div",
                    data.dt * 0.5,
                    data.dt * N as f64 / 10.,
                );
            }
            if !logic {
                number(ui, &mut self.scale[self.channel], " V/div", 1e-9, 1e9);
            }
            if scope {
                ui.checkbox(&mut self.xy, "XY");
            }
        });
        if !self.xy {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.trigger, tr(en, "Запуск по уровню", "Trigger"));
                if self.trigger {
                    ui.selectable_value(&mut self.rising, true, "↑");
                    ui.selectable_value(&mut self.rising, false, "↓");
                    number(ui, &mut self.level, " V", -1e9, 1e9);
                }
                if scope {
                    for (i, label) in [tr(en, "M выкл.", "M off"), "1+2", "1−2", "1×2"]
                        .iter()
                        .enumerate()
                    {
                        ui.selectable_value(&mut self.math, i, *label);
                    }
                }
            });
        }
        let y = data.get(self.channel);
        let span = (self.time * 10. / data.dt).min((N - 1) as f64);
        let start = if self.trigger && !self.xy {
            let edge = y.and_then(|y| signal::edges(y, self.level, self.rising).next());
            if edge.is_none() {
                ui.weak(tr(en, "Нет запуска по уровню", "No trigger crossing"));
                return;
            }
            edge.unwrap()
        } else {
            0.
        };
        let (p, r) = grid(ui);
        let pos = |x: f64, y: f64| {
            pos2(
                r.left() + x as f32 * r.width(),
                r.center().y - y.clamp(-20., 20.) as f32 * r.height() / 8.,
            )
        };
        let pair = data.get(0).zip(data.get(1));
        if self.xy {
            if let Some((x, y)) = pair {
                p.line(
                    x.iter()
                        .zip(y)
                        .map(|(x, y)| pos(0.5 + x / self.scale[0] / 10., y / self.scale[1]))
                        .collect(),
                    Stroke::new(1.6, COLORS[3]),
                );
            } else {
                ui.weak("XY   CH1 / CH2 —");
            }
        } else {
            let last = (start + span).ceil().min((N - 1) as f64) as usize;
            let first = start.floor() as usize;
            for (ch, &color) in COLORS.iter().enumerate().take(count) {
                let Some(y) = data.get(ch) else { continue };
                let mut points = vec![];
                for (i, &v) in y.iter().enumerate().take(last + 1).skip(first) {
                    let x = (i as f64 - start) / span;
                    let ordinate = if logic {
                        2.3 - 2. * ch as f64 + if v >= m.threshold { 1. } else { 0. }
                    } else {
                        v / self.scale[ch]
                    };
                    let at = pos(x, ordinate);
                    if logic && let Some(old) = points.last().copied() {
                        let old: Pos2 = old;
                        points.push(pos2(at.x, old.y));
                    }
                    points.push(at);
                }
                p.line(points, Stroke::new(1.45, color));
            }
            if self.math > 0
                && let Some((a, b)) = pair
            {
                let vals = (first..=last)
                    .map(|i| {
                        let v = match self.math {
                            1 => a[i] + b[i],
                            2 => a[i] - b[i],
                            _ => a[i] * b[i],
                        };
                        pos((i as f64 - start) / span, v / self.scale[0])
                    })
                    .collect();
                p.line(vals, Stroke::new(1.3, COLORS[4]));
                ui.small(if self.math == 3 {
                    "M · CH1 scale (V²)"
                } else {
                    "M · CH1 scale (V)"
                });
            }
            if let Some(y) = y {
                ui.horizontal_wrapped(|ui| {
                    for (name, f) in ["A", "B"].iter().zip(&mut self.cursors) {
                        ui.label(*name);
                        ui.add(Slider::new(f, 0.0..=1.0).show_value(false));
                        p.vline(
                            pos(*f, 0.).x,
                            r.y_range(),
                            Stroke::new(1., Color32::LIGHT_GRAY),
                        );
                    }
                });
                let [a, b] = self.cursors.map(|v| start + span * v);
                if let Some((dt, dv)) = cursor_delta(y, data.dt, a, b, logic) {
                    ui.monospace(format!("Δt {dt:.6e} s    ΔV {dv:.6e} V"));
                } else {
                    ui.weak(tr(en, "Курсор вне записи", "Cursor outside capture"));
                }
            }
        }
        if let Some(y) = y {
            let s = signal::stats(y, data.dt);
            ui.monospace(format!(
                "CH{}    RMS {:.5} V    A {:.5} V    DC {:.5} V",
                self.channel + 1,
                s.rms,
                s.amplitude,
                s.mean
            ));
            if let Some(t) = s.period {
                let phi = data
                    .get(0)
                    .and_then(|a| signal::phase(a, y, data.dt))
                    .map(|v| format!("{v:.2}°"))
                    .unwrap_or_else(|| "—".into());
                ui.monospace(format!("{:.4} Hz    T {:.6e} s    φ/CH1 {phi}", 1. / t, t));
            }
        }
    }
}

// Fractional indices follow the same straight segments as the analog trace.
fn cursor_delta(y: &[f64], dt: f64, a: f64, b: f64, logic: bool) -> Option<(f64, f64)> {
    let at = |x: f64| {
        if !(0.0..=y.len().checked_sub(1)? as f64).contains(&x) {
            return None;
        }
        if logic {
            return Some(y[x.floor() as usize]);
        }
        let f = x.fract();
        Some(y[x.floor() as usize] * (1. - f) + y[x.ceil() as usize] * f)
    };
    Some(((b - a) * dt, at(b)? - at(a)?))
}

#[test]
fn csv_buttons_export_measured_values() {
    use bevy_egui::egui::Event::{PointerButton as Press, PointerMoved};
    let ctx = Context::default();
    let (project, id) = reference(Counter);
    let cap = acquire(&project, 0.01, 50., &Control::default()).unwrap();
    let trace = &cap.traces[&id];
    let mut result = None;
    let mut frame = |events| {
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                rect = ui
                    .horizontal(|ui| {
                        if let Some(csv) =
                            export_buttons(ui, Meter::new(Counter), trace, None, true)
                        {
                            result = Some(csv);
                        }
                    })
                    .response
                    .rect;
            },
        );
        output.textures_delta.clear();
        (rect, result.take())
    };
    let (rect, _) = frame(vec![]);
    let mut click = |x| {
        let pos = pos2(x, rect.center().y);
        frame(vec![PointerMoved(pos)]);
        let button = |pressed| Press {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![button(true)]);
        frame(vec![button(false)]).1.unwrap()
    };
    let raw = click(rect.left() + 12.);
    assert_eq!(raw, trace.csv(&["voltage_V"]));
    let summary = click(rect.right() - 15.);
    let row: Vec<_> = summary.lines().nth(1).unwrap().split(',').collect();
    assert_eq!(row.len(), 9);
    assert!((row[5].parse::<f64>().unwrap() - 1000.).abs() < 0.01);
}

#[test]
fn csv_preserves_missing_readings_and_spectrum_units() {
    let trace = Trace {
        dt: 0.001,
        channels: vec![Some(vec![1.5; N]), None, Some(vec![0.; N]), None],
    };
    let logic = raw_csv(Meter::new(Logic), &trace, None);
    assert_eq!(logic.lines().nth(1), Some("0,1,,0,"));
    let bins = signal::spectrum(trace.get(0).unwrap(), trace.dt);
    let csv = raw_csv(Meter::new(Spectrum), &trace, Some(&bins));
    assert!(csv.starts_with("frequency_Hz,peak_V\n0,1.5\n"));
    assert_eq!(csv.lines().count(), N / 2 + 2);
    let irregular = Trace {
        dt: 0.001,
        channels: vec![Some(vec![-1., 1., -1., 1., 1., 1., 1., -1., 1.])],
    };
    let summary = summary_csv(Meter::new(Counter), &irregular);
    assert!(summary_csv(Meter::new(PeakToPeak), &irregular).contains("PeakToPeak,2,Vpp,"));
    assert!(summary_csv(Meter::new(Period), &irregular).contains("Period,,s,"));
    assert!(summary.lines().nth(1).unwrap().ends_with(",,,,"));
}

#[test]
fn cursors_interpolate_without_extrapolating() {
    let ramp = [0., 4., 8.];
    assert_eq!(
        cursor_delta(&ramp, 0.5, 0.125, 0.375, false),
        Some((0.125, 1.))
    );
    assert_eq!(
        cursor_delta(&ramp, 0.5, 0.125, 0.375, true),
        Some((0.125, 0.))
    );
    assert_eq!(
        cursor_delta(&ramp, 0.5, 2., 0.25, false),
        Some((-0.875, -7.))
    );
    assert_eq!(cursor_delta(&ramp, 0.5, 1., 2.01, false), None);
}
