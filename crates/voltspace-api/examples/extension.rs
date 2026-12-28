//! Trusted host example. Add a validated component, then evaluate its conductance.
use voltspace_api::{Command, Session, extensions::*, scene};
use voltspace_core::{Error, Result};
use voltspace_project::Project;
struct Conductance;
impl Extension for Conductance {
    fn id(&self) -> &'static str {
        "education.conductance"
    }
    fn version(&self) -> u32 {
        API_VERSION
    }
    fn kind(&self) -> Kind {
        Kind::Instrument
    }
    fn evaluate(&self, c: &Context<'_>) -> Result<Output> {
        let d = c
            .project
            .circuit
            .components
            .iter()
            .find(|d| {
                Some(d.id) == c.subject
                    && d.definition == voltspace_circuit::ComponentDefinition::Resistor
            })
            .ok_or(Error::Invalid("select resistor"))?;
        Ok(Output::Instrument {
            value: d.parameter.value_si.recip(),
            unit: "S".into(),
        })
    }
}
fn main() -> Result<()> {
    let mut registry = Registry::default();
    registry.register(Conductance)?;
    let mut session = Session::new(Project::blank("Extension example".into()))?;
    let mut draft = session.project().clone();
    let mut spec = voltspace_components::builtins()
        .iter()
        .find(|s| s.id == "vs.resistor")
        .unwrap()
        .clone();
    spec.id = "education.resistor".into();
    spec.nominal = 2000.;
    spec.validate()?;
    let id = scene::place_spec(&mut draft, &spec, [0., 0., 0.]);
    session.execute(Command::Replace(draft))?;
    let context = Context {
        project: session.project(),
        subject: Some(id),
        solution: None,
        time_s: 0.,
        step_s: 0.,
    };
    let Output::Instrument { value, unit } =
        registry.evaluate("education.conductance", &context)?
    else {
        return Err(Error::Invalid("unexpected output"));
    };
    assert_eq!(value, 0.0005);
    println!("{value} {unit}");
    Ok(())
}
