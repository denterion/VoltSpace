//! Strict SPICE subset. User text is never executed.
mod import;
mod process;
pub use import::{import, load};
pub use process::NgspiceBackend;
use std::{collections::BTreeMap, fmt::Write};
use voltspace_circuit::{Circuit, ComponentDefinition::*};
use voltspace_core::{Error, Id, Result, SimulationConfig};
pub use voltspace_solver::analysis::{NativeRustBackend, SimulationBackend};
use voltspace_solver::{ac::Drives, analysis::Analysis};
const VT: f64 = 1.380649e-23 * 300.15 / 1.602176634e-19;
pub fn export(circuit: &Circuit, config: SimulationConfig) -> Result<String> {
    if circuit.components.iter().any(|d| d.definition == AcVoltage) {
        return Err(Error::Unsupported("AC waveform export".into()));
    }
    let (mut text, _) = deck(circuit, config, &Analysis::OperatingPoint)?;
    text.push_str(".op\n.end\n");
    Ok(text)
}
fn deck(
    circuit: &Circuit,
    config: SimulationConfig,
    request: &Analysis,
) -> Result<(String, BTreeMap<Id, usize>)> {
    circuit.require_dc()?;
    let mut deck = String::from("* VoltSpace DC\n");
    let mut names = BTreeMap::new();
    for (i, net) in circuit.nets(config)?.into_iter().enumerate() {
        let number = if net.nodes.contains(&config.ground) {
            0
        } else {
            i + 1
        };
        for n in net.nodes {
            names.insert(n, number);
        }
    }
    let empty = Drives::new();
    let drives = match request {
        Analysis::Ac { drives, .. } => drives,
        _ => &empty,
    };
    for (i, c) in circuit.components.iter().enumerate() {
        let pins: Vec<_> = c.all_nodes().map(|n| names[&n]).collect();
        let (a, b) = (pins[0], pins[1]);
        let v = c.parameter.value_si;
        let prefix = match c.definition {
            Resistor => "R",
            Inductor => "L",
            VoltageSource => "V",
            AcVoltage => {
                match request {
                    Analysis::Transient(t) => {
                        writeln!(deck, "V{i} {a} {b} DC 0 SIN(0 {v:e} {:e})", t.frequency_hz)
                            .unwrap()
                    }
                    Analysis::Ac { .. } => {
                        let q = drives.get(&c.id).copied().unwrap_or_default();
                        writeln!(
                            deck,
                            "V{i} {a} {b} DC 0 AC {:e} {:e}",
                            q.norm(),
                            q.arg().to_degrees()
                        )
                        .unwrap();
                    }
                    _ => writeln!(deck, "V{i} {a} {b} 0").unwrap(),
                }
                continue;
            }
            CurrentSource => "I",
            Capacitor => "C",
            Vcvs | Vccs => {
                let letter = if c.definition == Vcvs { "E" } else { "G" };
                writeln!(deck, "{letter}{i} {a} {b} {} {} {v:e}", pins[2], pins[3]).unwrap();
                continue;
            }
            Shockley => {
                let is = 1e-3 / (v / VT).exp_m1();
                writeln!(deck, "D{i} {a} {b} MD{i}\n.model MD{i} D(IS={is:e} N=1)").unwrap();
                continue;
            }
            Npn | Pnp => {
                let model = if c.definition == Npn { "NPN" } else { "PNP" };
                writeln!(
                    deck,
                    "Q{i} {a} {} {b} MQ{i}\n.model MQ{i} {model}(IS=1e-14 BF={v:e} BR=1)",
                    pins[2]
                )
                .unwrap();
                continue;
            }
            _ => return Err(Error::Unsupported(format!("SPICE {}", c.name))),
        };
        write!(deck, "{prefix}{i} {a} {b} {v:e}").unwrap();
        if let Some(q) = drives.get(&c.id) {
            write!(deck, " AC {:e} {:e}", q.norm(), q.arg().to_degrees()).unwrap();
        }
        if let Analysis::Transient(t) = request
            && let Some(value) = t.initial.as_ref().and_then(|ic| ic.get(&c.id))
        {
            write!(deck, " IC={value:e}").unwrap();
        }
        deck.push('\n');
    }
    Ok((deck, names))
}
