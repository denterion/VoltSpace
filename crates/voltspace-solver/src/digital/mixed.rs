//! Explicit A/D thresholds and Thevenin logic output into an independent MNA port.
use super::{Level, Stimulus};
use voltspace_circuit::{
    Circuit, Component, ComponentDefinition::*, ElectricalNode, Parameter, Terminal,
};
use voltspace_core::{Error, Id, Result, SimulationConfig, SimulationResult};
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    pub vil: f64,
    pub vih: f64,
    pub low: f64,
    pub high: f64,
    pub output_ohms: f64,
}
impl Levels {
    fn validate(self) -> Result<()> {
        if [self.vil, self.vih, self.low, self.high, self.output_ohms]
            .iter()
            .all(|v| v.is_finite())
            && self.low <= self.vil
            && self.vil < self.vih
            && self.vih <= self.high
            && Resistor.valid(self.output_ohms)
        {
            Ok(())
        } else {
            Err(Error::Invalid("logic voltage levels or output resistance"))
        }
    }
    pub fn adc(self, volts: f64) -> Result<Level> {
        self.validate()?;
        if !volts.is_finite() {
            return Err(Error::Numerical);
        }
        Ok(if volts <= self.vil {
            Level::Low
        } else if volts >= self.vih {
            Level::High
        } else {
            Level::X
        })
    }
    pub fn sample(
        self,
        s: &SimulationResult,
        pins: [Id; 2],
        node: Id,
        ns: u64,
    ) -> Result<Stimulus> {
        let read = |id| {
            s.volts
                .get(&id)
                .copied()
                .ok_or(Error::Invalid("missing ADC voltage"))
        };
        Ok(Stimulus {
            node,
            ns,
            value: self.adc(read(pins[0])? - read(pins[1])?)?,
        })
    }
    /// Replace a reserved voltage source in a copy. Z disconnects the source, X has no voltage.
    pub fn drive(
        self,
        net: &Circuit,
        cfg: SimulationConfig,
        port: Id,
        value: Level,
    ) -> Result<SimulationResult> {
        self.validate()?;
        net.validate(cfg)?;
        let mut c = net.clone();
        let i = c
            .components
            .iter()
            .position(|x| x.id == port && x.definition == VoltageSource && x.meter().is_none())
            .ok_or(Error::Invalid("DAC port"))?;
        match value {
            Level::X => return Err(Error::Invalid("indeterminate DAC signal")),
            Level::Z => {
                c.components.remove(i);
            }
            Level::High | Level::Low => {
                let unique = |prefix: &str| {
                    (0..)
                        .map(|i| format!("{prefix}{i}"))
                        .find(|s| {
                            !c.components.iter().any(|d| d.name.eq_ignore_ascii_case(s))
                                && !c.nodes.iter().any(|n| n.name.eq_ignore_ascii_case(s))
                        })
                        .unwrap()
                };
                let (node, name) = (unique("DACN"), unique("DACR"));
                let internal = Id::new_v4();
                c.nodes.push(ElectricalNode {
                    id: internal,
                    name: node,
                });
                let source = &mut c.components[i];
                let out = source.terminals[0].node;
                source.terminals[0].node = internal;
                source.parameter.value_si = if value == Level::High {
                    self.high
                } else {
                    self.low
                };
                c.components.push(Component {
                    id: Id::new_v4(),
                    name,
                    definition: Resistor,
                    spec: None,
                    wiper: None,
                    terminals: [internal, out]
                        .map(|node| Terminal {
                            id: Id::new_v4(),
                            node,
                        })
                        .to_vec(),
                    parameter: Parameter {
                        value_si: self.output_ohms,
                    },
                });
            }
        }
        crate::solve(&c, cfg)
    }
}
