//! Uniform sampling after adaptive integration. All axes are in SI.
use super::*;
#[derive(Debug, Clone)]
pub struct Trace {
    pub dt: f64,
    pub channels: Vec<Option<Vec<f64>>>,
}
pub const N: usize = 1024;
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
                    Some(x[ch]? * (1. - f) + y[ch]? * f)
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
            Some(i as f64 + (level - a) / (b - a))
        } else {
            None
        }
    })
}
pub fn stats(y: &[f64], dt: f64) -> Stats {
    let n = y.len() as f64;
    let mean = y.iter().sum::<f64>() / n;
    let rms = (y.iter().map(|x| x * x).sum::<f64>() / n).sqrt();
    let ac = (y.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
    let lo = y.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let amplitude = (hi - lo) * 0.5;
    let e: Vec<_> = edges(y, (hi + lo) * 0.5, true).collect();
    let period = (dt.is_finite() && dt > 0. && e.len() >= 2 && amplitude > 1e-12 * rms.max(1.))
        .then(|| dt * (e[e.len() - 1] - e[0]) / (e.len() - 1) as f64)
        .filter(|v| v.is_finite() && *v > 0.);
    Stats {
        mean,
        rms,
        ac,
        amplitude,
        period,
    }
}
/// Relative phase of equal-frequency signals from interpolated rising crossings.
pub fn phase(reference: &[f64], other: &[f64], dt: f64) -> Option<f64> {
    let a = stats(reference, dt);
    let b = stats(other, dt);
    let p = a.period?;
    if (b.period? / p - 1.).abs() > 0.02 {
        return None;
    }
    let first = |y: &[f64]| {
        let lo = y.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        edges(y, (lo + hi) * 0.5, true).next()
    };
    Some(((first(reference)? - first(other)?) * dt / p * 360. + 180.).rem_euclid(360.) - 180.)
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
    let dc = y.iter().sum::<f64>() / n as f64;
    let mut data = vec![(0., 0.); n];
    for (i, &v) in y.iter().enumerate() {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        data[j].0 = (v - dc) * (1. - (TAU * i as f64 / n as f64).cos()) * 0.5;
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
                return (0., dc.abs());
            }
            let scale = if i == n / 2 { 2. } else { 4. };
            ((i as f64 / n as f64) / dt, re.hypot(*im) * scale / n as f64)
        })
        .collect()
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
