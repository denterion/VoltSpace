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
impl Panel {
    pub(super) fn show(&mut self, ui: &mut Ui, m: Meter, data: &Trace, c: &Component, en: bool) {
        let scope = matches!(m.kind, Scope2 | Scope4);
        let mut csv = None;
        if m.kind == Spectrum {
            if let Some(y) = data.get(0) {
                let bins = signal::spectrum(y, data.dt);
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
                if peak > 1e-12 * bins[0].1.max(1.) {
                    ui.strong(format!("MAX   {f:.3} Hz    {peak:.6} Vpk"));
                } else {
                    ui.weak(tr(en, "Нет переменной составляющей", "No AC signal"));
                }
                let peak = peak.max(bins[0].1);
                let (p, r) = grid(ui);
                for &(hz, v) in &bins {
                    let x = r.left() + r.width() * (hz / bins.last().unwrap().0) as f32;
                    let top = r.bottom() - r.height() * (v / peak.max(1e-24)).min(1.) as f32;
                    p.vline(x, top..=r.bottom(), Stroke::new(1.3, COLORS[1]));
                }
                csv = Some(bins);
            } else {
                ui.weak("CH1 —");
            }
        } else if scope || matches!(m.kind, Logic | Generator) {
            self.plot(ui, m, data, en);
        } else if let Some(y) = data.get(0) {
            let s = signal::stats(y, data.dt);
            let reading = match m.kind {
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
            if ui
                .add_enabled(
                    data.channels.iter().any(Option::is_some),
                    Button::new("CSV"),
                )
                .clicked()
            {
                let mut raw = data.csv(labels(m));
                if m.kind == Logic {
                    raw = String::from("time_s,D1,D2,D3,D4\n");
                    for i in 0..N {
                        write!(raw, "{}", i as f64 * data.dt).unwrap();
                        for ch in &data.channels {
                            raw.push(',');
                            if let Some(y) = ch {
                                raw.push(if y[i] >= m.threshold { '1' } else { '0' })
                            }
                        }
                        raw.push('\n');
                    }
                }
                if let Some(bins) = csv {
                    raw = String::from("frequency_Hz,peak_V\n");
                    for (f, v) in bins {
                        writeln!(raw, "{f},{v}").unwrap();
                    }
                }
                self.saved = save(c, raw).unwrap_or_else(|e| e.to_string());
            }
            if data.channels.iter().any(Option::is_some) && ui.button(tr(en,"Итоги CSV","Summary CSV")).clicked(){
                let mut summary=String::from("channel,mean,rms,ac_rms,amplitude,frequency_Hz,period_s,phase_deg,continuity\n");
                for (i,&label) in labels(m).iter().enumerate(){
                    if let Some(y)=data.get(i){
                        let s=signal::stats(y,data.dt);
                        let field=|v:Option<f64>|v.map(|v|v.to_string()).unwrap_or_default();
                        let phase=data.get(0).and_then(|x|signal::phase(x,y,data.dt));
                        let continuity=if m.range==Range::Continuity{if s.mean<=m.threshold{"1"}else{"0"}}else{""};
                        writeln!(summary,"{label},{},{},{},{},{},{},{},{continuity}",s.mean,s.rms,s.ac,s.amplitude,field(s.period.map(|t|1./t)),field(s.period),field(phase)).unwrap();
                    }
                }
                self.saved=save(c,summary).unwrap_or_else(|e|e.to_string());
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
                let [a, b] = self.cursors.map(|v| (start + span * v).round() as usize);
                if a < N && b < N {
                    ui.monospace(format!(
                        "Δt {:.6e} s    ΔV {:.6} V",
                        (b as f64 - a as f64) * data.dt,
                        y[b] - y[a]
                    ));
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
