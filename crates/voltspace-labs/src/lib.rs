//! Reproducible voltage-divider lab and ordered parallel sweeps.
pub mod school;
use rayon::prelude::*;
use voltspace_core::{Error, Id, Result, SimulationResult};
use voltspace_project::Project;

pub fn led_scene() -> Result<Project> {
    Project::decode(include_str!("../../../assets/examples/led.volt.json"))
}

pub fn divider() -> Result<Project> {
    Project::decode(include_str!("../../../assets/examples/divider.volt.json"))
}

pub fn sweep(project: &Project, component: Id, values: &[f64]) -> Result<Vec<SimulationResult>> {
    project.validate()?;
    let i = project
        .circuit
        .components
        .iter()
        .position(|c| c.id == component)
        .ok_or(Error::Invalid("sweep target"))?;
    values
        .par_iter()
        .map(|value| {
            let mut circuit = project.circuit.clone();
            circuit.components[i].parameter.value_si = *value;
            voltspace_solver::solve(&circuit, project.simulation)
        })
        .collect()
}
