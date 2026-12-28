//! Versioned, bounded, self-contained files. Never deserialize graphics objects.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
use voltspace_circuit::Circuit;
use voltspace_core::{Error, Id, Result, SimulationConfig};

pub mod archive;
pub mod board;
pub mod kicad;
pub mod sheet;
pub const VERSION: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Surface {
    #[default]
    Space,
    Bench,
    Pcb,
    Breadboard,
}
impl Surface {
    fn free(&self) -> bool {
        *self == Self::Space
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneLayout {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Box<board::Board>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<Box<sheet::Sheet>>,
    pub positions: BTreeMap<Id, [f32; 3]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub routes: BTreeMap<Id, Vec<[f32; 3]>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub groups: BTreeMap<Id, Vec<Id>>,
    #[serde(default, skip_serializing_if = "Surface::free")]
    pub surface: Surface,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pins: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub circuit: Circuit,
    pub simulation: SimulationConfig,
    pub layout: SceneLayout,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub english: bool,
    pub view_3d: bool,
    pub hide_grid: bool,
}

fn json_error(e: serde_json::Error) -> Error {
    Error::Json(e.to_string())
}
fn read(path: &Path) -> Result<String> {
    let mut s = String::new();
    File::open(path)?.take(1_048_577).read_to_string(&mut s)?;
    if s.len() > 1_048_576 {
        return Err(Error::Invalid("file > 1 MiB"));
    }
    Ok(s)
}
fn parse<T: DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_str(s).map_err(json_error)
}
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension(format!("{}.tmp", Id::new_v4()));
    let mut f = File::create_new(&temp)?;
    let result = (|| {
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result.map_err(Error::from)
}

impl Project {
    pub fn blank(name: String) -> Self {
        let ground = Id::new_v4();
        Self {
            name,
            version: VERSION,
            circuit: Circuit {
                components: vec![],
                wires: vec![],
                nodes: vec![voltspace_circuit::ElectricalNode {
                    id: ground,
                    name: "GND".into(),
                }],
            },
            simulation: SimulationConfig {
                ground,
                relative_tolerance: 1e-9,
            },
            layout: SceneLayout {
                board: None,
                sheet: None,
                positions: BTreeMap::from([(ground, [0., 1.4, 0.])]),
                groups: BTreeMap::new(),
                routes: BTreeMap::new(),
                pins: vec![],
                surface: Surface::Space,
            },
        }
    }

    pub fn needs_v3(&self) -> bool {
        self.circuit
            .components
            .iter()
            .any(|c| c.spec.is_some() || c.terminals.len() != 2)
    }
    pub fn needs_v2(&self) -> bool {
        use voltspace_circuit::ComponentDefinition::{Capacitor, Led};
        !self.layout.routes.is_empty()
            || !self.layout.groups.is_empty()
            || !self.layout.pins.is_empty()
            || !self.layout.surface.free()
            || self
                .circuit
                .components
                .iter()
                .any(|c| matches!(c.definition, Capacitor | Led))
    }
    pub fn validate(&self) -> Result<()> {
        if !(1..=VERSION).contains(&self.version)
            || self.version == 1 && self.needs_v2()
            || self.version < 3 && self.needs_v3()
        {
            return Err(Error::Version(self.version));
        }
        if self.name.trim().is_empty()
            || self.name.len() > 128
            || self.name.contains(char::is_control)
        {
            return Err(Error::Invalid("project name"));
        }
        self.circuit.validate(self.simulation)?;
        if let Some(b) = &self.layout.board {
            if self.version < 5 {
                return Err(Error::Version(self.version));
            }
            b.validate(&self.circuit)?;
        }
        if let Some(sheet) = &self.layout.sheet {
            if self.version < 4 {
                return Err(Error::Version(self.version));
            }
            sheet.validate(&self.circuit)?;
        }
        let positions = &self.layout.positions;
        if positions.len() != self.circuit.nodes.len()
            || !self.circuit.nodes.iter().all(|n| {
                positions
                    .get(&n.id)
                    .is_some_and(|p| p.iter().all(|v| v.abs() <= 1000.0))
            })
        {
            return Err(Error::Invalid("layout"));
        }
        let mut members = std::collections::BTreeSet::new();
        let c = &self.circuit;
        for (id, group) in &self.layout.groups {
            if id.is_nil()
                || positions.contains_key(id)
                || c.wires.iter().any(|w| w.id == *id)
                || c.components
                    .iter()
                    .any(|v| v.id == *id || v.terminals.iter().any(|t| t.id == *id))
                || group.len() < 2
                || !group
                    .iter()
                    .all(|i| members.insert(*i) && c.components.iter().any(|v| v.id == *i))
            {
                return Err(Error::Invalid("group"));
            }
        }
        let mut pins = std::collections::BTreeSet::new();
        if !self.layout.pins.iter().all(|i| {
            pins.insert(i)
                && positions.contains_key(i)
                && *i != self.simulation.ground
                && c.components
                    .iter()
                    .any(|part| part.all_nodes().any(|n| n == *i))
        }) {
            return Err(Error::Invalid("pin"));
        }
        if self.layout.routes.values().map(Vec::len).sum::<usize>() > 4096 {
            return Err(Error::Invalid("route count"));
        }
        for (id, points) in &self.layout.routes {
            if !c.wires.iter().any(|w| w.id == *id)
                || points.len() > 128
                || !points.iter().flatten().all(|v| v.abs() <= 1000.)
            {
                return Err(Error::Invalid("route"));
            }
        }
        Ok(())
    }
    pub fn decode(s: &str) -> Result<Self> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        let header: Header = parse(s)?;
        if !(1..=VERSION).contains(&header.version) {
            return Err(Error::Version(header.version));
        }
        let project: Self = parse(s)?;
        project.validate()?;
        Ok(project)
    }
    pub fn load(path: &Path) -> Result<Self> {
        Self::decode(&read(path)?)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        let bytes = serde_json::to_vec_pretty(self).map_err(json_error)?;
        if bytes.len() > 1_048_576 {
            return Err(Error::Invalid("file > 1 MiB"));
        }
        write_atomic(path, &bytes)
    }
}
impl Settings {
    pub fn load(path: &Path) -> Result<Self> {
        parse(&read(path)?)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        write_atomic(path, &serde_json::to_vec_pretty(self).map_err(json_error)?)
    }
}
