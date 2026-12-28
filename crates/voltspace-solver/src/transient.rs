//! Independent physical clock and adaptive implicit integration.
use super::*;
use analysis::Control;
use topology::Companion;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    BackwardEuler,
    Trapezoidal,
}
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub time: f64,
    pub component: Id,
    pub value: f64,
}
#[derive(Clone, Debug)]
pub struct Transient {
    pub frequency_hz: f64,
    pub stop: f64,
    pub max_step: f64,
    pub tolerance: f64,
    pub method: Method,
    /// None starts in DC equilibrium. Some uses explicit capacitor voltages and inductor currents.
    pub initial: Option<BTreeMap<Id, f64>>,
    pub events: Vec<Event>,
}
impl Default for Transient {
    fn default() -> Self {
        Self {
            frequency_hz: 50.,
            stop: 0.01,
            max_step: 1e-4,
            tolerance: 1e-4,
            method: Method::Trapezoidal,
            initial: Some(BTreeMap::new()),
            events: vec![],
        }
    }
}
#[derive(Clone, Debug)]
pub struct Sample {
    pub time: f64,
    pub state: SimulationResult,
    pub normalized_error: f64,
}
impl Transient {
    pub fn validate(&self, c: &Circuit) -> Result<()> {
        if !(1e-9..=1e12).contains(&self.frequency_hz)
            || !(1e-15..=1e9).contains(&self.stop)
            || !(1e-18..=self.stop).contains(&self.max_step)
            || !(1e-9..=0.1).contains(&self.tolerance)
            || self.events.len() > 1024
        {
            return Err(Error::Invalid(
                "transient interval, tolerance or event count",
            ));
        }
        if let Some(ic) = &self.initial {
            for (id, v) in ic {
                if !v.is_finite()
                    || !c
                        .components
                        .iter()
                        .any(|d| d.id == *id && matches!(d.definition, Capacitor | Inductor))
                {
                    return Err(Error::Invalid("initial state"));
                }
            }
        }
        let mut last = 0.;
        for e in &self.events {
            if !(last..=self.stop).contains(&e.time)
                || !c.components.iter().any(|d| {
                    d.id == e.component
                        && matches!(
                            d.definition,
                            VoltageSource | CurrentSource | Switch | IdealSwitch | Spdt
                        )
                        && d.definition.valid(e.value)
                })
            {
                return Err(Error::Invalid("switch or source event"));
            }
            last = e.time;
        }
        Ok(())
    }
}
fn step(
    t: &mut Topology<'_>,
    cfg: SimulationConfig,
    prev: &BTreeMap<Id, PhysicalState>,
    h: f64,
    settings: &Transient,
    time: f64,
    drives: &voltspace_instruments::Drives,
) -> Result<SimulationResult> {
    let trap = settings.method == Method::Trapezoidal;
    for d in &mut t.devices {
        if let Some(&(meter, amplitude)) = drives.get(&d.c.id) {
            d.companion = Some(Companion {
                voltage: 1.,
                current: 0.,
                rhs: voltspace_instruments::waveform(meter, amplitude, time),
            });
        }
        if d.c.definition == AcVoltage {
            let rhs = d.c.parameter.value_si
                * (std::f64::consts::TAU * settings.frequency_hz * time).sin();
            d.companion = Some(Companion {
                voltage: 1.,
                current: 0.,
                rhs,
            });
        }
        let cap = d.c.definition == Capacitor;
        if !cap && d.c.definition != Inductor {
            continue;
        }
        let old = prev[&d.c.id];
        // C: U - h/(k C) I = Uold + (k-1) h/(k C) Iold. L is dual.
        let z = h / (if trap { 2. } else { 1. } * d.c.parameter.value_si);
        let (state, rate) = if cap {
            (old.voltage, old.current)
        } else {
            (old.current, old.voltage)
        };
        let rhs = state + if trap { z * rate } else { 0. };
        d.companion = Some(if cap {
            Companion {
                voltage: 1.,
                current: -z,
                rhs,
            }
        } else {
            Companion {
                voltage: -z,
                current: 1.,
                rhs,
            }
        });
    }
    operating(t, cfg, Strategy::Auto)
}
fn memory(c: &Circuit, s: &SimulationResult) -> BTreeMap<Id, PhysicalState> {
    c.components
        .iter()
        .filter(|d| matches!(d.definition, Capacitor | Inductor))
        .map(|d| (d.id, s.branches[&d.id][0]))
        .collect()
}
pub fn simulate(
    c: &Circuit,
    cfg: SimulationConfig,
    settings: &Transient,
    control: &Control,
) -> Result<Vec<Sample>> {
    simulate_with(c, cfg, settings, control, |_| Ok(()))
}
pub fn simulate_with(
    c: &Circuit,
    cfg: SimulationConfig,
    settings: &Transient,
    control: &Control,
    mut observe: impl FnMut(&Sample) -> Result<()>,
) -> Result<Vec<Sample>> {
    let mut out = Vec::new();
    stream(c, cfg, settings, control, |sample| {
        observe(&sample)?;
        out.push(sample);
        Ok(())
    })?;
    Ok(out)
}
/// Deliver accepted steps by value. Callers retaining one probe can discard all other state.
pub fn stream(
    c: &Circuit,
    cfg: SimulationConfig,
    settings: &Transient,
    control: &Control,
    mut observe: impl FnMut(Sample) -> Result<()>,
) -> Result<()> {
    control.check()?;
    c.validate(cfg)?;
    settings.validate(c)?;
    let net = voltspace_instruments::expand(c, cfg)?;
    let drives = &net.drives;
    let mut c = net.circuit.into_owned();
    let mut events = settings.events.iter().peekable();
    let mut time = 0.;
    let max_step = if c.components.iter().any(|d| d.definition == AcVoltage) {
        settings.max_step.min(1. / (32. * settings.frequency_hz))
    } else {
        settings.max_step
    };
    let max_step = drives
        .values()
        .fold(max_step, |h, (m, _)| h.min(1. / (64. * m.frequency)));
    let mut h = max_step;
    let mut accepted = None;
    let mut history = if let Some(ic) = &settings.initial {
        c.components
            .iter()
            .filter(|d| matches!(d.definition, Capacitor | Inductor))
            .map(|d| {
                let value = ic.get(&d.id).copied().unwrap_or_default();
                (
                    d.id,
                    PhysicalState {
                        voltage: value,
                        current: value,
                        watts: 0.,
                    },
                )
            })
            .collect()
    } else {
        let dc = solve_controlled(&c, cfg, control)?;
        let state = memory(&c, &dc);
        if drives.is_empty() {
            accepted = Some(dc);
        }
        state
    };
    let mut samples = 0;
    // Events can change constraints and branches. Rebuild only at their exact boundaries.
    let mut topology = None;
    let mut attempts = 0;
    let mut error = 0.;
    let limit = (300_000 / (c.nodes.len() + c.components.len()).max(1)).min(20000);
    loop {
        control.check()?;
        if samples >= limit {
            return Err(Error::Limit("recording length"));
        }
        if events.peek().is_some_and(|e| e.time == time) {
            topology = None;
            while let Some(e) = events.next_if(|e| e.time == time) {
                c.components
                    .iter_mut()
                    .find(|d| d.id == e.component)
                    .unwrap()
                    .parameter
                    .value_si = e.value;
                accepted = None;
            }
        }
        if topology.is_none() {
            let mut t = Topology::build(&c, cfg, true)?;
            t.control = Some(control);
            topology = Some(t);
        }
        let t = topology.as_mut().unwrap();
        let state = match accepted.take() {
            Some(s) => s,
            None => step(t, cfg, &history, 0., settings, time, drives)?,
        };
        history = memory(&c, &state);
        samples += 1;
        observe(Sample {
            time,
            state,
            normalized_error: error,
        })?;
        control.check()?;
        if time == settings.stop {
            break;
        }
        let boundary = events.peek().map_or(settings.stop, |e| e.time);
        loop {
            attempts += 1;
            control.check()?;
            if attempts > 50000 {
                return Err(Error::Limit("integration attempts"));
            }
            let end = (time + h).min(boundary);
            let dt = end - time;
            if dt <= 0. || !dt.is_finite() {
                return Err(Error::Numerical);
            }
            let full = step(t, cfg, &history, dt, settings, end, drives)?;
            let half = step(t, cfg, &history, dt / 2., settings, time + dt / 2., drives)?;
            let fine = step(t, cfg, &memory(&c, &half), dt / 2., settings, end, drives)?;
            let order = if settings.method == Method::BackwardEuler {
                1.
            } else {
                2.
            };
            error = 0.;
            for d in &c.components {
                let field = |s: &SimulationResult| {
                    let p = s.branches[&d.id][0];
                    if d.definition == Capacitor {
                        p.voltage
                    } else {
                        p.current
                    }
                };
                if !matches!(d.definition, Capacitor | Inductor) {
                    continue;
                }
                let (a, b) = (field(&full), field(&fine));
                let floor = if d.definition == Capacitor {
                    1e-8
                } else {
                    1e-11
                };
                let scale = floor + settings.tolerance * a.abs().max(b.abs());
                error = f64::max(error, (a - b).abs() / ((2_f64.powf(order) - 1.) * scale));
            }
            if !error.is_finite() {
                return Err(Error::Numerical);
            }
            h = max_step.min(dt * (0.9 * error.powf(-1. / (order + 1.))).clamp(0.2, 2.));
            if error <= 1. {
                time = end;
                if events.peek().is_some_and(|e| e.time == end) {
                    history = memory(&c, &fine);
                }
                accepted = Some(fine);
                break;
            }
        }
    }
    Ok(())
}
