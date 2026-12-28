//! Trusted, statically linked Rust extensions. The archive loader cannot call this API.
use super::*;
use std::collections::BTreeMap;
use voltspace_components::Spec;
use voltspace_core::SimulationResult;
pub const API_VERSION: u32 = 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Component,
    Electrical,
    Physical,
    Instrument,
    Lesson,
    Visual,
    Compute,
}
pub struct Context<'a> {
    pub project: &'a Project,
    pub subject: Option<Id>,
    pub solution: Option<&'a SimulationResult>,
    pub time_s: f64,
    pub step_s: f64,
}
/// A two-terminal linearization at the supplied operating point (passive sign convention).
pub struct Linearization {
    pub current_a: f64,
    pub derivative_s: f64,
}
pub enum Output {
    Component(Box<Spec>),
    Electrical(Linearization),
    Physical {
        temperature_k: f64,
        power_w: f64,
    },
    Instrument {
        value: f64,
        unit: String,
    },
    Lesson {
        project: Box<Project>,
        instructions: String,
    },
    Visual {
        rgba: [f32; 4],
    },
    Compute {
        unit: String,
        series: Vec<[f64; 2]>,
    },
}
impl Output {
    fn validate(&self) -> Result<Kind> {
        let valid = |s: &str, n| {
            !s.trim().is_empty() && s.len() <= n && !s.chars().any(|c| c.is_control() && c != '\n')
        };
        Ok(match self {
            Self::Component(spec) => {
                spec.validate()?;
                Kind::Component
            }
            Self::Electrical(l) if l.current_a.is_finite() && l.derivative_s.is_finite() => {
                Kind::Electrical
            }
            Self::Physical {
                temperature_k,
                power_w,
            } if temperature_k.is_finite() && *temperature_k >= 0. && power_w.is_finite() => {
                Kind::Physical
            }
            Self::Instrument { value, unit } if value.is_finite() && valid(unit, 32) => {
                Kind::Instrument
            }
            Self::Lesson {
                project,
                instructions,
            } if valid(instructions, 4096) => {
                project.validate()?;
                Kind::Lesson
            }
            Self::Visual { rgba } if rgba.iter().all(|v| (0.0..=1.0).contains(v)) => Kind::Visual,
            Self::Compute { unit, series }
                if valid(unit, 32)
                    && (1..=16384).contains(&series.len())
                    && series.iter().flatten().all(|v| v.is_finite()) =>
            {
                Kind::Compute
            }
            _ => return Err(Error::Invalid("extension output")),
        })
    }
}
pub trait Extension: Send + Sync {
    fn id(&self) -> &'static str;
    fn version(&self) -> u32;
    fn kind(&self) -> Kind;
    fn evaluate(&self, ctx: &Context<'_>) -> Result<Output>;
}
#[derive(Default)]
pub struct Registry(BTreeMap<&'static str, Box<dyn Extension>>);
impl Registry {
    pub fn register(&mut self, extension: impl Extension + 'static) -> Result<()> {
        let key = extension.id();
        if extension.version() != API_VERSION
            || !(1..=64).contains(&key.len())
            || !key
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(&c))
            || self.0.contains_key(key)
            || self.0.len() >= 256
        {
            return Err(Error::Invalid("extension id, version or count"));
        }
        self.0.insert(key, Box::new(extension));
        Ok(())
    }
    pub fn list(&self) -> impl Iterator<Item = (&'static str, Kind)> + '_ {
        self.0.iter().map(|(&id, e)| (id, e.kind()))
    }
    pub fn evaluate(&self, key: &str, ctx: &Context<'_>) -> Result<Output> {
        let e = self
            .0
            .get(key)
            .ok_or(Error::Invalid("extension not registered"))?;
        ctx.project.validate()?;
        if !ctx.time_s.is_finite()
            || ctx.time_s < 0.
            || !ctx.step_s.is_finite()
            || ctx.step_s < 0.
            || ctx
                .subject
                .is_some_and(|id| !ctx.project.circuit.components.iter().any(|d| d.id == id))
        {
            return Err(Error::Invalid("extension context"));
        }
        let out = e.evaluate(ctx)?;
        if out.validate()? != e.kind() {
            return Err(Error::Invalid("extension kind"));
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Color(f32);
    impl Extension for Color {
        fn id(&self) -> &'static str {
            "demo.color"
        }
        fn version(&self) -> u32 {
            API_VERSION
        }
        fn kind(&self) -> Kind {
            Kind::Visual
        }
        fn evaluate(&self, _: &Context<'_>) -> Result<Output> {
            Ok(Output::Visual {
                rgba: [self.0, 0., 0., 1.],
            })
        }
    }
    #[test]
    fn explicit_and_checked() {
        let p = Project::blank("Test".into());
        let ctx = Context {
            project: &p,
            subject: None,
            solution: None,
            time_s: 0.,
            step_s: 0.,
        };
        let mut registry = Registry::default();
        assert!(registry.evaluate("demo.color", &ctx).is_err());
        registry.register(Color(f32::NAN)).unwrap();
        assert!(registry.register(Color(0.)).is_err());
        assert!(registry.evaluate("demo.color", &ctx).is_err());
    }
}
