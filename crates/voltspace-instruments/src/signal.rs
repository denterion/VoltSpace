//! Uniform sampling after adaptive integration. All axes are in SI.
use super::*;
#[derive(Debug, Clone)]
pub struct Trace {
    pub dt: f64,
    pub channels: Vec<Option<Vec<f64>>>,
}
pub const N: usize = 1024;

/// Time strictly above threshold over complete rising-to-rising cycles.
/// Linear interpolation also handles a plateau exactly on the threshold.
fn duty_percent(y: &[f64], level: f64) -> Option<f64> {
    let mut rising = edges(y, level, true);
    let first = rising.next()?;
    let last = rising.last()?;
    let mut high = 0.;
    for (i, pair) in y.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let (lo, hi) = match (a > level, b > level) {
            (true, true) => (0., 1.),
            (false, true) => (crossing_fraction(a, b, level), 1.),
            (true, false) => (0., crossing_fraction(a, b, level)),
            _ => continue,
        };
        let i = i as f64;
        high += ((i + hi).min(last) - (i + lo).max(first)).max(0.);
    }
    Some(100. * high / (last - first))
}

/// A missing or undefined measurement never becomes a zero in the UI or CSV.
pub fn signal_reading(m: Meter, y: &[f64], dt: f64) -> Option<f64> {
    use Kind::*;
    if y.len() < 2 || !dt.is_finite() || dt <= 0. || !y.iter().all(|v| v.is_finite()) {
        return None;
    }
    let s = stats(y, dt);
    let value = match m.kind {
        TrueRms => s.rms,
        PeakToPeak => 2. * s.amplitude,
        Period => s.period?,
        Duty => duty_percent(y, m.threshold)?,
        Crest => y.iter().map(|x| x.abs()).fold(0., f64::max) / s.rms,
        Dbv => 20. * s.rms.log10(),
        _ => return None,
    };
    value.is_finite().then_some(value)
}
#[test]
fn signal_meters_handle_offset_threshold_and_missing_data() {
    use Kind::*;
    let read = |k, y: &[f64]| signal_reading(Meter::new(k), y, 0.001);
    let y = [-1., 1., -1., -1., -1., 1., -1.];
    assert_eq!(read(Duty, &y), Some(25.));
    assert_eq!(read(Duty, &[0., 1., 0., 0., 1.]), Some(200. / 3.));
    assert_eq!(read(TrueRms, &[1., 1.]), Some(1.));
    assert_eq!(read(Dbv, &[1., 1.]), Some(0.));
    assert_eq!(read(PeakToPeak, &[-3., 2.]), Some(5.));
    for kind in [Period, Duty, Crest, Dbv] {
        assert_eq!(read(kind, &[0.; 12]), None);
    }
    assert_eq!(read(TrueRms, &[0., f64::NAN]), None);
}

impl Trace {
    pub fn sample<'a>(
        part: &Component,
        frames: impl Iterator<Item = (f64, &'a SimulationResult)>,
    ) -> Result<Self> {
        let rows: Vec<_> = frames.map(|(t, s)| (t, read(part, s))).collect();
        if rows.len() < 2
            || rows[0].0 != 0.
            || rows
                .windows(2)
                .any(|p| p[1].0 <= p[0].0 || !p[1].0.is_finite())
        {
            return Err(Error::Invalid("sample times"));
        }
        let dt = rows.last().unwrap().0 / N as f64;
        if dt == 0. || !(1. / dt).is_finite() {
            return Err(Error::Invalid("unrepresentable sampling rate"));
        }
        if rows
            .iter()
            .flat_map(|(_, row)| row.iter().flatten())
            .any(|x| !x.is_finite())
        {
            return Err(Error::Numerical);
        }
        let mut channels = vec![];
        for ch in 0..rows[0].1.len() {
            let mut i = 1;
            let y = (0..N)
                .map(|k| {
                    let t = k as f64 * dt;
                    while i + 1 < rows.len() && rows[i].0 < t {
                        i += 1
                    }
                    let (a, x) = &rows[i - 1];
                    let (b, y) = &rows[i];
                    let f = (t - a) / (b - a);
                    let (u, v) = (x[ch]?, y[ch]?);
                    Some(if u == v { u } else { u * (1. - f) + v * f })
                })
                .collect::<Option<Vec<_>>>();
            channels.push(y);
        }
        Ok(Self { dt, channels })
    }
    pub fn get(&self, ch: usize) -> Option<&[f64]> {
        self.channels.get(ch)?.as_deref()
    }
    pub fn csv(&self, labels: &[&str]) -> String {
        let mut out = format!("time_s,{}\n", labels.join(","));
        for i in 0..N {
            out.push_str(&(i as f64 * self.dt).to_string());
            for c in &self.channels {
                out.push(',');
                if let Some(y) = c {
                    out.push_str(&y[i].to_string());
                }
            }
            out.push('\n');
        }
        out
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub mean: f64,
    pub rms: f64,
    pub ac: f64,
    pub amplitude: f64,
    pub period: Option<f64>,
}
pub fn edges(y: &[f64], level: f64, rising: bool) -> impl Iterator<Item = f64> + '_ {
    y.windows(2).enumerate().filter_map(move |(i, w)| {
        let [a, b] = [w[0], w[1]];
        let cross = if rising {
            a <= level && b > level
        } else {
            a >= level && b < level
        };
        if cross {
            Some(i as f64 + crossing_fraction(a, b, level))
        } else {
            None
        }
    })
}
fn crossing_fraction(a: f64, b: f64, level: f64) -> f64 {
    if (b - a).is_finite() {
        (level - a) / (b - a)
    } else {
        (level * 0.5 - a * 0.5) / (b * 0.5 - a * 0.5)
    }
}

/// Diagnostics for the observed rising edges. Spread is (max - min) / mean.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub intervals: usize,
    pub spread: f64,
    first_sample: f64,
}

// Require a low-to-high excursion, but timestamp the last midpoint crossing
// before confirmation. This leaves the manual oscilloscope trigger untouched.
fn timing(y: &[f64], mid: f64, band: f64) -> Option<(Timing, f64)> {
    let mut armed = y[0] <= mid;
    let mut pending = None;
    let mut confirmed = y.windows(2).enumerate().filter_map(|(i, pair)| {
        let (a, b) = (pair[0], pair[1]);
        if b <= mid - band {
            armed = true;
            pending = None;
        }
        if armed && a <= mid && b > mid {
            pending = Some(i as f64 + crossing_fraction(a, b, mid));
        }
        if armed && b >= mid + band {
            armed = false;
            return pending.take();
        }
        None
    });
    let first_sample = confirmed.next()?;
    let mut last = first_sample;
    let (mut min, mut max) = (f64::INFINITY, 0_f64);
    let mut intervals = 0;
    for next in confirmed {
        let gap = next - last;
        min = min.min(gap);
        max = max.max(gap);
        intervals += 1;
        last = next;
    }
    if intervals == 0 {
        return None;
    }
    let mean = (last - first_sample) / intervals as f64;
    Some((
        Timing {
            intervals,
            spread: (max - min) / mean,
            first_sample,
        },
        mean,
    ))
}
// A power of two preserves the mantissa when removing the common exponent.
// Compensate the sum so that subtracting DC does not create spectral lines.
fn centered(y: &[f64]) -> (f64, f64) {
    let peak = y.iter().fold(0_f64, |a, v| a.max(v.abs()));
    let scale = f64::from_bits(peak.to_bits() & f64::INFINITY.to_bits()).max(f64::MIN_POSITIVE);
    let (mut sum, mut correction) = (0., 0.);
    for v in y {
        let x = v / scale - correction;
        let next = sum + x;
        correction = (next - sum) - x;
        sum = next;
    }
    (scale, sum / y.len() as f64)
}

/// Empty or nonfinite records have undefined magnitudes and no period.
pub fn stats(y: &[f64], dt: f64) -> Stats {
    measure(y, dt).0
}

/// Keep interval diagnostics even if spread exceeds the 10% display limit.
pub fn measure(y: &[f64], dt: f64) -> (Stats, Option<Timing>) {
    if y.is_empty() || y.iter().any(|v| !v.is_finite()) {
        return (
            Stats {
                mean: f64::NAN,
                rms: f64::NAN,
                ac: f64::NAN,
                amplitude: f64::NAN,
                period: None,
            },
            None,
        );
    }
    let n = y.len() as f64;
    let (scale, dc) = centered(y);
    let mean = dc * scale;
    let ac = (y.iter().map(|x| (x / scale - dc).powi(2)).sum::<f64>() / n).sqrt() * scale;
    let rms = mean.hypot(ac);
    let lo = y.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let amplitude = hi.midpoint(-lo);
    let cycles = if dt.is_finite() && dt > 0. && amplitude > 1e-12 * rms {
        timing(y, hi.midpoint(lo), amplitude * 0.05)
    } else {
        None
    };
    let period = cycles
        .filter(|(t, _)| t.spread <= 0.10)
        .map(|(_, mean)| dt * mean)
        .filter(|v| v.is_finite() && *v > 0. && v.recip().is_finite());
    (
        Stats {
            mean,
            rms,
            ac,
            amplitude,
            period,
        },
        cycles.map(|(t, _)| t),
    )
}
/// Relative phase of equal-frequency signals from interpolated rising crossings.
pub fn phase(reference: &[f64], other: &[f64], dt: f64) -> Option<f64> {
    let (a, ta) = measure(reference, dt);
    let (b, tb) = measure(other, dt);
    let p = a.period?;
    if (b.period? / p - 1.).abs() > 0.02 {
        return None;
    }
    let offset = (ta?.first_sample - tb?.first_sample) * (dt / p);
    Some((offset * 360. + 180.).rem_euclid(360.) - 180.)
}
/// Single-sided peak amplitudes, periodic Hann window with coherent-gain correction.
pub fn spectrum(y: &[f64], dt: f64) -> Vec<(f64, f64)> {
    let n = y.len();
    if n < 4
        || !n.is_power_of_two()
        || !dt.is_finite()
        || dt <= 0.
        || !(0.5 / dt).is_finite()
        || y.iter().any(|v| !v.is_finite())
    {
        return vec![];
    }
    // Estimate DC separately to avoid spreading it over the first Hann bin.
    let (unit, dc) = centered(y);
    let mut data = vec![(0., 0.); n];
    for (i, &v) in y.iter().enumerate() {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        data[j].0 = (v / unit - dc) * (1. - (TAU * i as f64 / n as f64).cos()) * 0.5;
    }
    let mut len = 2;
    while len <= n {
        for group in data.chunks_exact_mut(len) {
            for j in 0..len / 2 {
                let (s, c) = (-TAU * j as f64 / len as f64).sin_cos();
                let (x, y) = group[j + len / 2];
                let (a, b) = group[j];
                let (re, im) = (c * x - s * y, c * y + s * x);
                group[j] = (a + re, b + im);
                group[j + len / 2] = (a - re, b - im);
            }
        }
        len *= 2;
    }
    data[..=n / 2]
        .iter()
        .enumerate()
        .map(|(i, (re, im))| {
            if i == 0 {
                return (0., dc.abs() * unit);
            }
            let scale = if i == n / 2 { 2. } else { 4. };
            (
                (i as f64 / n as f64) / dt,
                re.hypot(*im) * scale / n as f64 * unit,
            )
        })
        .collect()
}

#[test]
fn counter_rejects_chatter_at_midlevel() {
    // Two extra transitions inside the hysteresis band per cycle.
    let cycle = [-1., -0.02, 0.02, -0.02, 0.02, 1., 1., -1.];
    let signal = cycle.repeat(6);
    let shifted: Vec<_> = signal.iter().map(|x| 5. + x * 0.25).collect();
    assert_eq!(stats(&signal, 0.001).period, Some(0.008));
    assert_eq!(stats(&shifted, 0.001).period, Some(0.008));
    assert!(phase(&signal, &shifted, 0.001).unwrap().abs() < 1e-10);
    assert_eq!(edges(&signal, 0., true).count(), 12);
}

#[test]
fn irregular_edges_do_not_define_a_frequency() {
    let y = [-1., 1., -1., 1., 1., 1., 1., -1., 1.];
    let (s, timing) = measure(&y, 0.001);
    let timing = timing.unwrap();
    assert_eq!(timing.intervals, 2);
    assert!((timing.spread - 3. / 3.5).abs() < 1e-14);
    assert_eq!(s.period, None);
    assert_eq!(phase(&y, &y, 0.001), None);
    assert_eq!(stats(&[-1., 1., -1., 0.01], 0.001).period, None);
}

#[test]
fn counter_on_partial_cycles_with_high_frequency_interference() {
    let dt = 1. / 100_000.;
    for phase in [0., 0.25, 1.5, 3.1, 5.9] {
        let y: Vec<_> = (0..N)
            .map(|i| {
                let t = i as f64 * dt;
                2. + (TAU * 997. * t + phase).sin() + 0.04 * (TAU * 38_000. * t).sin()
            })
            .collect();
        let (s, timing) = measure(&y, dt);
        let hz = s.period.unwrap().recip();
        assert!(timing.unwrap().intervals >= 9);
        assert!((hz - 997.).abs() < 2., "{phase}: {hz} Hz");
    }
}

#[test]
fn constant_dc_has_no_ac_or_spectral_lines() {
    let y = [0.1; N];
    let s = stats(&y, 0.001);
    assert_eq!(s.ac, 0.);
    assert_eq!(s.mean, 0.1);
    assert_eq!(s.rms, 0.1);
    let bins = spectrum(&y, 0.001);
    assert_eq!(bins[0].1, 0.1);
    assert!(bins[1..].iter().all(|bin| bin.1 == 0.));
}

#[test]
fn square_wave_is_scale_invariant() {
    for scale in [1e200, 1e-200, 1e308] {
        let y = [-scale, scale, -scale, scale, -scale, scale, -scale, scale];
        let s = stats(&y, 0.001);
        assert_eq!(s.rms, scale);
        assert_eq!(s.ac, scale);
        assert_eq!(s.amplitude, scale);
        assert_eq!(s.period, Some(0.002));
        assert_eq!(phase(&y, &y, 0.001), Some(0.));
        assert_eq!(edges(&y, 0., true).next(), Some(0.5));
        assert!((spectrum(&y, 0.001)[4].1 / scale - 1.).abs() < 1e-12);
    }
}

#[test]
fn nonfinite_sample_cannot_produce_a_period() {
    let y = [-1., 1., -1., 1., f64::NAN, -1., 1.];
    assert!(stats(&y, 0.001).period.is_none());
    assert!(phase(&y, &y, 0.001).is_none());
}

#[test]
fn nyquist_and_dc_are_not_doubled() {
    let y = [5., 1., 5., 1., 5., 1., 5., 1.];
    let bins = spectrum(&y, 0.001);
    assert_eq!(bins[0], (0., 3.));
    assert_eq!(bins[4].0, 500.);
    assert!((bins[4].1 - 2.).abs() < 1e-12);
    assert!(spectrum(&[f64::NAN; 8], 0.001).is_empty());
}
