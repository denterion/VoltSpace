//! Graph of electrical connections independent of layout and rendering.
pub mod meter;
mod model;
pub mod spec;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use voltspace_core::{Error, Id, Result, SimulationConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComponentDefinition {
    Resistor,
    VoltageSource,
    AcVoltage,
    CurrentSource,
    Capacitor,
    Led,
    Diode,
    Shockley,
    Npn,
    Pnp,
    IdealSwitch,
    Potentiometer,
    Switch,
    Spdt,
    Inductor,
    Vcvs,
    Vccs,
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    Indicator,
    HotLamp,
    DcMotor,
    CoilRelay,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub value_si: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terminal {
    pub id: Id,
    pub node: Id,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub id: Id,
    pub name: String,
    pub definition: ComponentDefinition,
    pub terminals: Vec<Terminal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<Box<spec::Spec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiper: Option<f64>,
    pub parameter: Parameter,
}
impl Component {
    pub fn all_nodes(&self) -> impl Iterator<Item = Id> + '_ {
        self.terminals.iter().map(|t| t.node)
    }
    /// Ordered measurement port of a validated device. The remaining pins have separate roles.
    pub fn nodes(&self) -> [Id; 2] {
        [self.terminals[0].node, self.terminals[1].node]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElectricalNode {
    pub id: Id,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    pub id: Id,
    pub nodes: [Id; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub id: Id,
    pub nodes: Vec<Id>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circuit {
    pub nodes: Vec<ElectricalNode>,
    pub components: Vec<Component>,
    pub wires: Vec<Wire>,
}

impl Circuit {
    pub fn validate(&self, cfg: SimulationConfig) -> Result<()> {
        if self.nodes.len() > 256 || self.components.len() > 256 || self.wires.len() > 512 {
            return Err(Error::Invalid("circuit size"));
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        let mut unique = |id: Id| !id.is_nil() && ids.insert(id);
        let mut named = |s: &str| {
            (1..=24).contains(&s.len())
                && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                && names.insert(s.to_ascii_uppercase())
        };
        for n in &self.nodes {
            if !unique(n.id) || !named(&n.name) {
                return Err(Error::Invalid("node identity"));
            }
        }
        let mut lookup = Vec::new();
        if self.nodes.len() >= 32 {
            lookup.extend(self.nodes.iter().map(|n| n.id));
            lookup.sort_unstable();
        }
        let exists = |id| {
            if lookup.is_empty() {
                self.nodes.iter().any(|n| n.id == id)
            } else {
                lookup.binary_search(&id).is_ok()
            }
        };
        if !exists(cfg.ground) {
            return Err(Error::MissingGround);
        }
        if !(1e-14..=1e-4).contains(&cfg.relative_tolerance) {
            return Err(Error::Invalid("relative tolerance"));
        }
        for c in &self.components {
            if !unique(c.id)
                || !named(&c.name)
                || !c.terminals.iter().all(|t| unique(t.id) && exists(t.node))
            {
                return Err(Error::Invalid("component or terminal"));
            }
            if let Some(spec) = &c.spec {
                spec.validate()?;
                if c.definition != spec.model || c.terminals.len() != spec.pins.len() {
                    return Err(Error::Invalid("catalog instance"));
                }
            } else if !c.definition.legacy() || c.terminals.len() != 2 {
                return Err(Error::Invalid("missing spec"));
            }
            if !c.definition.valid(c.parameter.value_si)
                || match (c.definition, c.wiper) {
                    (ComponentDefinition::Potentiometer, Some(k)) => !(0.001..=0.999).contains(&k),
                    (ComponentDefinition::Potentiometer, None) => true,
                    (_, v) => v.is_some(),
                }
            {
                return Err(Error::InvalidValue(c.name.clone()));
            }
        }
        for w in &self.wires {
            if !unique(w.id) || w.nodes[0] == w.nodes[1] || !w.nodes.into_iter().all(exists) {
                return Err(Error::Invalid("wire"));
            }
        }
        Ok(())
    }

    pub fn require_native(&self) -> Result<()> {
        self.check_models(true)
    }
    pub fn require_dc(&self) -> Result<()> {
        self.check_models(false)
    }
    fn check_models(&self, instruments: bool) -> Result<()> {
        let blocked = self
            .components
            .iter()
            .filter(|c| !(c.definition.supported() || instruments && c.meter().is_some()))
            .map(|c| {
                format!(
                    "{} ({})",
                    c.name,
                    c.spec.as_ref().map_or("?", |s| &s.id[..])
                )
            })
            .collect::<Vec<_>>();
        if blocked.is_empty() {
            Ok(())
        } else {
            Err(Error::Unsupported(blocked.join(", ")))
        }
    }
    /// The smallest node UUID identifies each ideal conductor, irrespective of wire order.
    pub fn nets(&self, config: SimulationConfig) -> Result<Vec<Net>> {
        self.validate(config)?;
        let mut nodes: Vec<_> = self.nodes.iter().map(|n| n.id).collect();
        nodes.sort_unstable();
        if self.wires.is_empty() {
            return Ok(nodes
                .into_iter()
                .map(|id| Net {
                    id,
                    nodes: vec![id],
                })
                .collect());
        }
        // Sorted indices keep the smallest UUID as the representative, including cycles.
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut roots: Vec<_> = (0..nodes.len()).collect();
        for w in &self.wires {
            let [a, b] = w
                .nodes
                .map(|n| root(&mut roots, nodes.binary_search(&n).expect("validated wire")));
            roots[a.max(b)] = a.min(b);
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for (i, &node) in nodes.iter().enumerate() {
            groups
                .entry(nodes[root(&mut roots, i)])
                .or_default()
                .push(node);
        }
        Ok(groups
            .into_iter()
            .map(|(id, nodes)| Net { id, nodes })
            .collect())
    }
}

#[test]
fn net_identity_survives_cycles_and_order() {
    let cfg = SimulationConfig {
        ground: Id::from_u128(1),
        relative_tolerance: 1e-9,
    };
    let mut c = Circuit {
        nodes: (1..=64)
            .rev()
            .map(|n| ElectricalNode {
                id: Id::from_u128(n),
                name: format!("N{n}"),
            })
            .collect(),
        components: vec![],
        wires: vec![],
    };
    for n in (1..=62).rev() {
        c.wires.push(Wire {
            id: Id::from_u128(100 + n),
            nodes: [Id::from_u128(n), Id::from_u128(n % 62 + 1)],
        });
    }
    let nets = c.nets(cfg).unwrap();
    assert_eq!(nets.len(), 3);
    assert_eq!(nets[0].id, cfg.ground);
    assert_eq!(
        nets[0].nodes,
        (1..=62).map(Id::from_u128).collect::<Vec<_>>()
    );
    c.wires.reverse();
    c.nodes.reverse();
    assert_eq!(nets, c.nets(cfg).unwrap());
    c.wires[0].nodes[0] = Id::from_u128(999);
    assert!(c.nets(cfg).is_err());
}
