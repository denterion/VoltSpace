use super::*;
use ac::Phasor;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use transient::Transient;

#[derive(Clone, Debug)]
pub struct Control {
    cancelled: Arc<AtomicBool>,
    start: Instant,
    timeout: Duration,
}
impl Default for Control {
    fn default() -> Self {
        Self::new(Duration::from_secs(30))
    }
}
impl Control {
    pub fn new(timeout: Duration) -> Self {
        Self {
            cancelled: Arc::default(),
            start: Instant::now(),
            timeout: timeout.min(Duration::from_secs(120)),
        }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            Err(Error::Cancelled)
        } else if self.start.elapsed() >= self.timeout {
            Err(Error::Limit("timeout"))
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Debug)]
pub enum Analysis {
    OperatingPoint,
    DcSweep {
        source: Id,
        values: Vec<f64>,
    },
    ParameterSweep {
        component: Id,
        values: Vec<f64>,
    },
    Ac {
        drives: ac::Drives,
        frequencies: Vec<f64>,
    },
    Transient(Transient),
}
pub fn grid(start: f64, end: f64, count: usize, log: bool) -> Result<Vec<f64>> {
    if !(2..=4096).contains(&count)
        || !start.is_finite()
        || !end.is_finite()
        || end <= start
        || log && start <= 0.
    {
        return Err(Error::Invalid("sweep range"));
    }
    let axis: Vec<_> = (0..count)
        .map(|i| {
            if i == 0 {
                return start;
            }
            if i == count - 1 {
                return end;
            }
            let t = i as f64 / (count - 1) as f64;
            if log {
                ((1. - t) * start.ln() + t * end.ln()).exp()
            } else {
                (1. - t) * start + t * end
            }
        })
        .collect();
    if axis.windows(2).any(|p| p[0] >= p[1] || !p[1].is_finite()) {
        return Err(Error::Invalid("sweep resolution exceeds f64 precision"));
    }
    Ok(axis)
}
pub type Trace = Vec<(f64, Phasor)>;
pub trait SimulationBackend: Send + Sync {
    fn run(
        &self,
        c: &Circuit,
        cfg: SimulationConfig,
        probe: [Id; 2],
        request: &Analysis,
        control: &Control,
    ) -> Result<Trace>;
}
pub struct NativeRustBackend;
pub fn validate(
    c: &Circuit,
    cfg: SimulationConfig,
    probe: [Id; 2],
    request: &Analysis,
) -> Result<()> {
    c.validate(cfg)?;
    if probe.iter().any(|id| !c.nodes.iter().any(|n| n.id == *id)) {
        return Err(Error::Invalid("voltage probe"));
    }
    match request {
        Analysis::DcSweep {
            source: component,
            values,
        }
        | Analysis::ParameterSweep { component, values } => {
            let d = c
                .components
                .iter()
                .find(|d| d.id == *component)
                .ok_or(Error::Invalid("sweep target"))?;
            if matches!(request, Analysis::DcSweep { .. })
                && !matches!(d.definition, VoltageSource | CurrentSource)
            {
                return Err(Error::Invalid("DC source"));
            }
            if values.is_empty()
                || values.len() > 4096
                || values.iter().any(|&v| !d.definition.valid(v))
            {
                return Err(Error::Invalid("sweep values"));
            }
        }
        Analysis::Ac {
            drives,
            frequencies,
        } => {
            if frequencies.is_empty()
                || frequencies.len() > 4096
                || frequencies.iter().any(|f| !(1e-12..=1e15).contains(f))
                || drives.is_empty()
                || drives.iter().any(|(id, v)| {
                    !v.norm().is_finite()
                        || !c.components.iter().any(|d| {
                            d.id == *id
                                && matches!(d.definition, VoltageSource | CurrentSource | AcVoltage)
                        })
                })
            {
                return Err(Error::Invalid("AC sweep"));
            }
        }
        Analysis::Transient(t) => t.validate(c)?,
        Analysis::OperatingPoint => {}
    }
    Ok(())
}
impl SimulationBackend for NativeRustBackend {
    fn run(
        &self,
        c: &Circuit,
        cfg: SimulationConfig,
        probe: [Id; 2],
        request: &Analysis,
        control: &Control,
    ) -> Result<Trace> {
        control.check()?;
        validate(c, cfg, probe, request)?;
        let expanded = voltspace_instruments::expand(c, cfg)?;
        if probe
            .iter()
            .any(|id| !expanded.circuit.nodes.iter().any(|n| n.id == *id))
        {
            return Err(Error::Invalid("unconnected probe"));
        }
        let [a, b] = probe;
        let read = |s: &SimulationResult| Phasor::new(s.volts[&a] - s.volts[&b], 0.);
        let result = match request {
            Analysis::OperatingPoint => vec![(0., read(&solve_controlled(c, cfg, control)?))],
            Analysis::ParameterSweep { component, values }
            | Analysis::DcSweep {
                source: component,
                values,
            } => {
                let mut copy = c.clone();
                let mut out = vec![];
                for &v in values {
                    control.check()?;
                    copy.components
                        .iter_mut()
                        .find(|d| d.id == *component)
                        .unwrap()
                        .parameter
                        .value_si = v;
                    out.push((v, read(&solve_controlled(&copy, cfg, control)?)));
                }
                out
            }
            Analysis::Ac {
                drives,
                frequencies,
            } => {
                let mut out = vec![];
                let prepared = ac::Prepared::new(&expanded.circuit, cfg, drives, Some(control))?;
                for &f in frequencies {
                    control.check()?;
                    let s = prepared.at(f)?;
                    out.push((f, s.volts[&a] - s.volts[&b]));
                }
                out
            }
            Analysis::Transient(t) => {
                let mut out = Vec::new();
                transient::stream(c, cfg, t, control, |s| {
                    out.push((s.time, read(&s.state)));
                    Ok(())
                })?;
                out
            }
        };
        control.check()?;
        if result.iter().any(|(_, v)| !v.is_finite()) {
            return Err(Error::Numerical);
        }
        Ok(result)
    }
}
