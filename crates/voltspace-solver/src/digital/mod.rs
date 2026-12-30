//! Four-state discrete events. Integer nanoseconds, simultaneous driver commits.
mod logic;
pub mod mixed;
use Level::*;
pub use logic::{Kind, Row, bits, layout, truth_table};
use std::collections::{BTreeMap, BTreeSet};
use voltspace_circuit::{Circuit, spec::Category};
use voltspace_core::{Error, Id, Result, SimulationConfig};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Level {
    Low,
    High,
    X,
    Z,
}
pub fn resolve(values: impl IntoIterator<Item = Level>) -> (Level, bool) {
    let (mut lo, mut hi, mut x) = (false, false, false);
    for v in values {
        match v {
            Low => lo = true,
            High => hi = true,
            X => x = true,
            Z => {}
        }
    }
    (
        if x || lo && hi {
            X
        } else if lo {
            Low
        } else if hi {
            High
        } else {
            Z
        },
        lo && hi,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stimulus {
    pub ns: u64,
    pub node: Id,
    pub value: Level,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub stop_ns: u64,
    pub delay_ns: u64,
    pub delays: BTreeMap<Id, u64>,
    pub stimuli: Vec<Stimulus>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            stop_ns: 4_000_000,
            delay_ns: 10,
            delays: BTreeMap::new(),
            stimuli: vec![],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub ns: u64,
    pub value: Level,
    pub conflict: bool,
}
#[derive(Debug)]
pub struct Record {
    pub stop_ns: u64,
    pub nets: BTreeMap<Id, Id>,
    pub traces: BTreeMap<Id, Vec<Change>>,
    pub labels: BTreeMap<Id, String>,
    pub conflicts: Vec<(u64, Id)>,
}
impl Record {
    pub fn sample(&self, node: Id, ns: u64) -> Option<Change> {
        if ns > self.stop_ns {
            return None;
        }
        let trace = self.traces.get(self.nets.get(&node)?)?;
        trace
            .get(trace.partition_point(|c| c.ns <= ns).checked_sub(1)?)
            .copied()
    }
    pub fn next(&self, ns: u64) -> Option<u64> {
        self.traces
            .values()
            .filter_map(|t| t.get(t.partition_point(|c| c.ns <= ns)).map(|c| c.ns))
            .min()
    }
}
/// An external logic engine can supply timestamped pin drives and consume resolved traces.
/// A driver is identified by its original terminal node, not by its merged electrical net.
pub trait DigitalBackend {
    fn simulate(&self, c: &Circuit, cfg: SimulationConfig, settings: &Settings) -> Result<Record>;
}
pub struct EventSolver;
impl DigitalBackend for EventSolver {
    fn simulate(&self, c: &Circuit, cfg: SimulationConfig, settings: &Settings) -> Result<Record> {
        simulate(c, cfg, settings)
    }
}
struct Device {
    kind: Kind,
    inputs: Vec<Id>,
    outputs: Vec<usize>,
    state: logic::State,
    delay: u64,
}
#[derive(Clone, Copy)]
struct Event {
    driver: usize,
    value: Level,
    half_period: Option<u64>,
}
struct Driver {
    net: Id,
    level: Level,
    requested: Level,
}
const BUDGET: usize = 200_000;
pub fn simulate(c: &Circuit, cfg: SimulationConfig, settings: &Settings) -> Result<Record> {
    let stop = settings.stop_ns;
    if stop == 0 || stop > 1_000_000_000_000 || settings.stimuli.len() > BUDGET {
        return Err(Error::Limit("digital interval or events"));
    }
    let mut record = Record {
        stop_ns: stop,
        nets: BTreeMap::new(),
        traces: BTreeMap::new(),
        labels: BTreeMap::new(),
        conflicts: vec![],
    };
    for net in c.nets(cfg)? {
        for node in net.nodes {
            record.nets.insert(node, net.id);
        }
        record.traces.insert(
            net.id,
            vec![Change {
                ns: 0,
                value: Z,
                conflict: false,
            }],
        );
    }
    let mut drivers = Vec::<Driver>::new();
    // Resolve constant weak drivers once. They only participate when every
    // normal driver on the net releases it, including external stimuli.
    let mut pulls = BTreeMap::<Id, Vec<Level>>::new();
    let mut by_net = BTreeMap::<Id, Vec<usize>>::new();
    let mut consumers = BTreeMap::<Id, Vec<usize>>::new();
    let mut external = BTreeMap::new();
    let mut queue = BTreeMap::<u64, Vec<Event>>::new();
    let mut devices = vec![];
    let mut attach = |net: Id, level: Level| {
        let i = drivers.len();
        drivers.push(Driver {
            net,
            level,
            requested: level,
        });
        by_net.entry(net).or_default().push(i);
        i
    };
    attach(record.nets[&cfg.ground], Low);
    let mut initial = vec![];
    for part in &c.components {
        let spec = part
            .spec
            .as_ref()
            .filter(|s| s.category == Category::Digital)
            .ok_or_else(|| Error::Unsupported(format!("digital: {}", part.name)))?;
        let (kind, inputs, outputs) =
            layout(&spec.id).ok_or_else(|| Error::Unsupported(spec.id.clone()))?;
        let reference = if kind == Kind::Segments { "K" } else { "GND" };
        let expected = inputs
            .split_whitespace()
            .chain(outputs.split_whitespace())
            .chain([reference])
            .collect::<BTreeSet<_>>();
        if expected.len() != spec.pins.len()
            || !spec.pins.iter().all(|p| expected.contains(p.as_str()))
        {
            return Err(Error::Invalid("digital pinout"));
        }
        let node =
            |key: &str| part.terminals[spec.pins.iter().position(|p| p == key).unwrap()].node;
        let net = |key: &str| record.nets[&node(key)];
        attach(net(reference), Low);
        let mut input_nets = vec![];
        let mut output_drivers = vec![];
        for pin in inputs.split_whitespace() {
            let id = net(pin);
            record
                .labels
                .entry(id)
                .or_insert_with(|| format!("{}.{}", part.name, pin));
            consumers.entry(id).or_default().push(devices.len());
            input_nets.push(id);
        }
        for pin in outputs.split_whitespace() {
            let id = net(pin);
            record.labels.insert(id, format!("{}.{}", part.name, pin));
            if matches!(kind, Kind::PullUp | Kind::PullDown) {
                pulls
                    .entry(id)
                    .or_default()
                    .push(if kind == Kind::PullUp { High } else { Low });
                continue;
            }
            let driver = attach(id, X);
            output_drivers.push(driver);
            match kind {
                Kind::Clock => {
                    let half = (5e8 / part.parameter.value_si).round();
                    if !(1.0..=1e15).contains(&half) {
                        return Err(Error::Invalid("clock half period (ns)"));
                    }
                    initial.push(Event {
                        driver,
                        value: Low,
                        half_period: Some(half as u64),
                    });
                }
                Kind::Input => {
                    let level = match part.parameter.value_si {
                        0. => Low,
                        1. => High,
                        2. => X,
                        3. => Z,
                        _ => return Err(Error::Invalid("digital input 0/1/2/3")),
                    };
                    external.insert(node(pin), driver);
                    initial.push(Event {
                        driver,
                        value: level,
                        half_period: None,
                    });
                }
                _ => {}
            }
        }
        devices.push(Device {
            kind,
            inputs: input_nets,
            outputs: output_drivers,
            state: logic::State::default(),
            delay: settings
                .delays
                .get(&part.id)
                .copied()
                .unwrap_or(settings.delay_ns),
        });
    }
    let biases: BTreeMap<_, _> = pulls
        .into_iter()
        .map(|(net, levels)| (net, resolve(levels)))
        .collect();
    queue.insert(0, initial);
    for s in &settings.stimuli {
        let net = *record
            .nets
            .get(&s.node)
            .ok_or(Error::Invalid("stimulus node"))?;
        if s.ns > stop {
            return Err(Error::Invalid("stimulus beyond record"));
        }
        let driver = *external.entry(s.node).or_insert_with(|| attach(net, Z));
        queue.entry(s.ns).or_default().push(Event {
            driver,
            value: s.value,
            half_period: None,
        });
    }
    let mut remaining = BUDGET;
    let mut first = true;
    let mut last_time = 0;
    let mut delta = 0;
    while let Some((ns, events)) = queue.pop_first() {
        delta = if ns == last_time { delta + 1 } else { 1 };
        last_time = ns;
        if delta > 1024 {
            return Err(Error::Limit("zero-delay feedback"));
        }
        remaining = remaining
            .checked_sub(events.len())
            .ok_or(Error::Limit("digital event budget"))?;
        let mut changed = BTreeSet::new();
        let mut pending = BTreeSet::new();
        if first {
            changed.extend(record.traces.keys().copied());
            pending.extend(0..devices.len());
            first = false;
        }
        for e in events {
            let d = &mut drivers[e.driver];
            d.level = e.value;
            changed.insert(d.net);
            if let Some(half) = e.half_period
                && ns + half <= stop
            {
                queue.entry(ns + half).or_default().push(Event {
                    value: if e.value == Low { High } else { Low },
                    ..e
                });
            }
        }
        for id in changed {
            let (value, conflict) = resolve(
                by_net
                    .get(&id)
                    .into_iter()
                    .flatten()
                    .map(|&i| drivers[i].level),
            );
            let (value, conflict) = if value == Z {
                biases.get(&id).copied().unwrap_or((Z, false))
            } else {
                (value, conflict)
            };
            let trace = record.traces.get_mut(&id).unwrap();
            let prev = *trace.last().unwrap();
            if (value, conflict) == (prev.value, prev.conflict) {
                continue;
            }
            if conflict && !prev.conflict {
                record.conflicts.push((ns, id));
            }
            if prev.ns == ns {
                trace.pop();
            }
            trace.push(Change {
                ns,
                value,
                conflict,
            });
            if let Some(list) = consumers.get(&id) {
                pending.extend(list);
            }
        }
        for i in pending {
            let d = &mut devices[i];
            if d.outputs.is_empty() || d.inputs.is_empty() {
                continue;
            }
            remaining = remaining
                .checked_sub(1)
                .ok_or(Error::Limit("digital evaluation budget"))?;
            let inputs = d
                .inputs
                .iter()
                .map(|id| record.traces[id].last().unwrap().value)
                .collect::<Vec<_>>();
            let next = d.state.step(d.kind, &inputs)?;
            for (&driver, value) in d.outputs.iter().zip(next) {
                let port = &mut drivers[driver];
                if port.requested != value {
                    port.requested = value;
                    if d.delay <= stop - ns {
                        queue.entry(ns + d.delay).or_default().push(Event {
                            driver,
                            value,
                            half_period: None,
                        });
                    }
                }
            }
        }
    }
    Ok(record)
}
#[cfg(test)]
mod tests;
