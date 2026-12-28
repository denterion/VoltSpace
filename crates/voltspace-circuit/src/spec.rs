//! Portable metadata. No renderer handles, filesystem lookups or executable expressions.
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Passive,
    Source,
    Semiconductor,
    Electromechanical,
    Digital,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Package {
    Axial,
    Trimmer,
    Film,
    Electrolytic,
    Coil,
    Disc,
    Supply,
    Battery,
    Diode,
    Led,
    Bridge,
    Transistor,
    Chip,
    Transformer,
    Relay,
    Lever,
    Button,
    Fuse,
    Motor,
    Solenoid,
    Bulb,
    Display,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub vertices: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}
impl Geometry {
    pub fn validate(&self) -> Result<()> {
        if !(3..=4096).contains(&self.vertices.len())
            || !(3..=24576).contains(&self.indices.len())
            || !self.indices.len().is_multiple_of(3)
            || self
                .vertices
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || v.abs() > 1.01)
            || self
                .indices
                .iter()
                .any(|i| *i as usize >= self.vertices.len())
        {
            return Err(Error::Invalid("mesh"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument: Option<meter::Meter>,
    pub id: String,
    pub ru: String,
    pub en: String,
    pub prefix: String,
    pub category: Category,
    pub pins: Vec<String>,
    pub nominal: f64,
    pub unit: String,
    pub model: ComponentDefinition,
    pub symbol: String,
    pub package: Package,
    pub limits: [f64; 3],
    pub dimensions_mm: [f64; 3],
    pub material: String,
    pub formula: String,
    pub doc_ru: String,
    pub doc_en: String,
    pub source: String,
    pub license: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<Geometry>,
}
impl Spec {
    pub fn name(&self, en: bool) -> &str {
        if en { &self.en } else { &self.ru }
    }
    pub fn doc(&self, en: bool) -> &str {
        if en { &self.doc_en } else { &self.doc_ru }
    }
    pub fn validate(&self) -> Result<()> {
        let text = |s: &str, n: usize| {
            !s.trim().is_empty() && s.len() <= n && !s.chars().any(char::is_control)
        };
        if let Some(m) = self.instrument {
            m.validate()?;
            if self.model != ComponentDefinition::Unavailable || self.pins != m.kind.pins() {
                return Err(Error::Invalid("instrument terminals"));
            }
        }
        if !text(&self.id, 64)
            || !self
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(&c))
            || !text(&self.prefix, 8)
            || !self.prefix.bytes().all(|c| c.is_ascii_alphabetic())
            || !text(&self.unit, 16)
            || !text(&self.symbol, 16)
            || !text(&self.ru, 100)
            || !text(&self.en, 100)
            || [
                &self.material,
                &self.source,
                &self.license,
                &self.formula,
                &self.doc_ru,
                &self.doc_en,
            ]
            .iter()
            .any(|s| !text(s, 512))
        {
            return Err(Error::Invalid("catalog metadata"));
        }
        if !(2..=16).contains(&self.pins.len())
            || self.pins.iter().any(|s| !text(s, 12))
            || self.pins.iter().collect::<BTreeSet<_>>().len() != self.pins.len()
            || self.model.arity().is_some_and(|n| n != self.pins.len())
        {
            return Err(Error::Invalid("model pinout"));
        }
        if !self.model.valid(self.nominal)
            || self.model.unit().is_some_and(|u| u != self.unit)
            || self
                .limits
                .iter()
                .chain(&self.dimensions_mm)
                .any(|x| !x.is_finite() || *x <= 0. || *x > 1e15)
        {
            return Err(Error::Invalid("catalog nominal, unit or limits"));
        }
        if let Some(mesh) = &self.mesh {
            mesh.validate()?;
        }
        Ok(())
    }
}
