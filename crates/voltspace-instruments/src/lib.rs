//! Bench equivalents and signal processing, independent of graphics and the integrator.
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    f64::consts::TAU,
};
pub use voltspace_circuit::meter::*;
use voltspace_circuit::{spec::*, *};
use voltspace_core::{Error, Id, Result, SimulationConfig, SimulationResult};
pub mod signal;
pub fn voltage(result: &SimulationResult, [positive, negative]: [Id; 2]) -> Option<f64> {
    Some(result.volts.get(&positive)? - result.volts.get(&negative)?)
}
pub fn current(result: &SimulationResult, component: Id) -> Option<f64> {
    result.amperes.get(&component).copied()
}
pub fn spec(kind: Kind) -> Spec {
    use Kind::*;
    let (prefix, ru, en, symbol) = match kind {
        Ammeter => ("AM", "Амперметр", "Ammeter", "A"),
        Voltmeter => ("VM", "Вольтметр", "Voltmeter", "V"),
        Ohmmeter => ("OM", "Омметр", "Ohmmeter", "Ω"),
        Dmm => ("DMM", "Мультиметр", "Multimeter", "DMM"),
        Wattmeter => ("WM", "Ваттметр", "Wattmeter", "W"),
        Scope2 => ("DSO", "Осциллограф 2 канала", "2-channel scope", "DSO2"),
        Scope4 => ("MSO", "Осциллограф 4 канала", "4-channel scope", "DSO4"),
        Generator => (
            "FG",
            "Функциональный генератор",
            "Function generator",
            "GEN",
        ),
        TrueRms => (
            "TRMS",
            "Вольтметр RMS (AC + DC)",
            "True RMS voltmeter (AC + DC)",
            "RMS",
        ),
        PeakToPeak => ("VPP", "Измеритель размаха", "Peak-to-peak meter", "Vpp"),
        Period => ("PER", "Измеритель периода", "Period meter", "T"),
        Duty => ("DT", "Измеритель заполнения", "Duty cycle meter", "D%"),
        Crest => ("CF", "Измеритель пик-фактора", "Crest factor meter", "CF"),
        Dbv => ("DBV", "Измеритель уровня dBV", "Voltage level meter", "dBV"),
        Counter => ("FC", "Частотомер", "Counter", "Hz"),
        Spectrum => ("SA", "Анализатор спектра", "Spectrum analyzer", "FFT"),
        Logic => ("LA", "Логический анализатор", "Logic analyzer", "LA4"),
        Supply => ("PS", "Лабораторный источник", "Bench supply", "DC"),
    };
    let m = Meter::new(kind);
    let (nominal, unit, formula) = match kind {
        Supply => (5., "V", "U = Uset − I Rout"),
        Generator => (2., "V", "U = offset + A f(t) − I Rout"),
        Ammeter | Wattmeter => (m.shunt, "Ω", "Ush = I Rsh"),
        Ohmmeter => (m.test_a, "A", "R = U / Itest"),
        TrueRms => (m.input, "Ω", "Urms = √mean(U²)"),
        PeakToPeak => (m.input, "Ω", "Upp = max(U) − min(U)"),
        Period => (m.input, "Ω", "T = 1/f"),
        Duty => (m.input, "Ω", "D = 100% · Thigh/T"),
        Crest => (m.input, "Ω", "CF = max(|U|)/Urms"),
        Dbv => (m.input, "Ω", "L = 20 log10(Urms/1V)"),
        _ => (m.input, "Ω", "Iin = U / Rin"),
    };
    Spec {
        instrument: Some(m),
        id: format!("vs.bench.{}", prefix.to_lowercase()),
        prefix: prefix.into(),
        ru: ru.into(),
        en: en.into(),
        symbol: symbol.into(),
        model: ComponentDefinition::Unavailable,
        category: Category::Source,
        package: Package::Display,
        nominal,
        unit: unit.into(),
        pins: kind.pins().iter().map(|p| p.to_string()).collect(),
        limits: [100., 10., 100.],
        dimensions_mm: [160., 100., 70.],
        material: "ABS".into(),
        formula: formula.into(),
        doc_ru: "Виртуальный прибор. Подключайте щупы проводами. Настройки в окне прибора.".into(),
        doc_en: "Virtual instrument. Wire the probes and open the instrument to configure it."
            .into(),
        license: "GPL-3.0-only".into(),
        source: "VoltSpace".into(),
        mesh: None,
    }
}
pub fn waveform(m: Meter, amplitude: f64, time: f64) -> f64 {
    let x = (time * m.frequency + m.phase / 360.).rem_euclid(1.);
    m.offset
        + amplitude
            * match m.wave {
                Wave::Sine => (TAU * x).sin(),
                Wave::Square => {
                    if x < 0.5 {
                        1.
                    } else {
                        -1.
                    }
                }
                Wave::RampUp => 2. * x - 1.,
                Wave::RampDown => 1. - 2. * x,
                Wave::Triangle => 1. - 4. * (x - 0.5).abs(),
            }
}
pub type Drives = BTreeMap<Id, (Meter, f64)>;
pub struct Network<'a> {
    pub circuit: Cow<'a, Circuit>,
    pub drives: Drives,
}
fn unique(c: &Circuit) -> String {
    (0..)
        .map(|i| format!("VSX{i}"))
        .find(|s| {
            !c.components.iter().any(|d| d.name.eq_ignore_ascii_case(s))
                && !c.nodes.iter().any(|n| n.name.eq_ignore_ascii_case(s))
        })
        .unwrap()
}
fn branch(c: &mut Circuit, id: Id, definition: ComponentDefinition, nodes: [Id; 2], value_si: f64) {
    let name = unique(c);
    c.components.push(Component {
        id,
        name,
        definition,
        terminals: nodes
            .map(|node| Terminal {
                id: Id::new_v4(),
                node,
            })
            .to_vec(),
        parameter: Parameter { value_si },
        spec: None,
        wiper: None,
    });
}
/// Add the default voltmeter input to a temporary circuit for an on-board DC reading.
pub fn load_voltmeter(c: &mut Circuit, nodes: [Id; 2]) {
    if nodes[0] != nodes[1] {
        branch(
            c,
            Id::new_v4(),
            ComponentDefinition::Resistor,
            nodes,
            Meter::new(Kind::Voltmeter).input,
        );
    }
}
pub fn expand(src: &Circuit, cfg: SimulationConfig) -> Result<Network<'_>> {
    use ComponentDefinition::*;
    use Kind::*;
    let mut drives = Drives::new();
    if !src.components.iter().any(|d| d.meter().is_some()) {
        return Ok(Network {
            circuit: Cow::Borrowed(src),
            drives,
        });
    }
    src.validate(cfg)?;
    let mut c = src.clone();
    c.components.retain(|d| d.meter().is_none());
    let mut attached: BTreeSet<_> = c.components.iter().flat_map(Component::all_nodes).collect();
    attached.insert(cfg.ground);
    attached.extend(src.wires.iter().flat_map(|w| w.nodes));
    let mut unused = BTreeSet::new();
    let mut injecting = false;
    let mut powered = c.components.iter().any(|d| {
        matches!(d.definition, VoltageSource | CurrentSource | AcVoltage)
            && d.parameter.value_si != 0.
    });
    for part in &src.components {
        let Some(m) = part.meter() else { continue };
        let pins: Vec<_> = part.all_nodes().collect();
        unused.extend(pins.iter().filter(|n| !attached.contains(n)).copied());
        let [a, b] = part.nodes();
        let connected = |p: Id, q: Id| attached.contains(&p) && attached.contains(&q);
        let input = |net: &mut Circuit, id, p, q| {
            if !m.ideal && connected(p, q) {
                branch(net, id, Resistor, [p, q], m.input)
            }
        };
        if m.kind == Wattmeter {
            input(&mut c, Id::new_v4(), pins[2], pins[3]);
        }
        if matches!(m.kind, Scope2 | Scope4 | Logic) {
            for &p in &pins[2..] {
                input(&mut c, Id::new_v4(), p, b)
            }
        }
        if !connected(a, b) {
            continue;
        }
        if m.kind.source() {
            let mut out = a;
            if !m.ideal {
                out = Id::new_v4();
                c.nodes.push(ElectricalNode {
                    id: out,
                    name: unique(&c),
                });
                branch(&mut c, Id::new_v4(), Resistor, [out, a], m.output);
            }
            let value = part.parameter.value_si;
            powered |= value != 0. || m.kind == Generator && m.offset != 0.;
            let dc = if m.kind == Generator {
                drives.insert(part.id, (m, value));
                m.offset
            } else {
                value
            };
            branch(&mut c, part.id, VoltageSource, [out, b], dc);
        } else if m.inject() {
            if injecting {
                return Err(Error::Invalid("multiple test currents"));
            }
            injecting = true;
            input(&mut c, Id::new_v4(), a, b);
            branch(&mut c, part.id, CurrentSource, [b, a], m.test_a);
        } else if matches!(m.range, Range::Adc | Range::Aac) || m.kind == Wattmeter {
            if m.ideal {
                branch(&mut c, part.id, VoltageSource, [a, b], 0.)
            } else {
                branch(&mut c, part.id, Resistor, [a, b], m.shunt)
            }
        } else {
            input(&mut c, part.id, a, b)
        }
    }
    if injecting && powered {
        return Err(Error::Invalid(
            "disconnect power before resistance / diode test",
        ));
    }
    c.nodes.retain(|n| !unused.contains(&n.id));
    c.validate(cfg)?;
    Ok(Network {
        circuit: Cow::Owned(c),
        drives,
    })
}
/// Instantaneous ports. Missing leads are not interpreted as zero.
pub fn read(part: &Component, s: &SimulationResult) -> Vec<Option<f64>> {
    let Some(m) = part.meter() else { return vec![] };
    let [a, b] = part.nodes();
    let v = voltage(s, [a, b]);
    let i = current(s, part.id);
    match m.kind {
        Kind::Wattmeter => {
            let u = voltage(s, [part.terminals[2].node, part.terminals[3].node]);
            vec![u.zip(i).map(|(x, y)| x * y), u, i]
        }
        Kind::Generator | Kind::Supply => vec![v, i.map(|x| -x)],
        Kind::Scope2 | Kind::Scope4 | Kind::Logic => part
            .all_nodes()
            .enumerate()
            .filter(|(k, _)| *k != 1)
            .map(|(_, n)| voltage(s, [n, b]))
            .collect(),
        _ => vec![match m.range {
            Range::Adc | Range::Aac => i,
            Range::Ohms | Range::Continuity => v.map(|u| u / m.test_a),
            _ => v,
        }],
    }
}
