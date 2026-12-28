//! Shared SI quantities, identities and errors. No windowing dependencies.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use uuid::Uuid as Id;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimulationConfig {
    pub ground: Id,
    pub relative_tolerance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimulationResult {
    pub volts: BTreeMap<Id, f64>,
    /// Current in the first reported port. See branches for multiport devices.
    pub amperes: BTreeMap<Id, f64>,
    pub relative_residual: f64,
    pub branches: BTreeMap<Id, Vec<PhysicalState>>,
    pub power_balance_w: f64,
    pub convergence: Convergence,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Convergence {
    pub iterations: usize,
    pub damped_steps: usize,
    pub source_steps: usize,
    pub gmin_steps: usize,
    pub sparse: bool,
    pub unknowns: usize,
    pub max_kcl_a: f64,
    pub max_constraint_v: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicalState {
    pub voltage: f64,
    pub current: f64,
    /// Passive sign convention, negative for delivered power.
    pub watts: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Simulation cancelled")]
    Cancelled,
    #[error("Simulation resource limit: {0}")]
    Limit(&'static str),
    #[error("SPICE: {0}")]
    Spice(String),
    #[error("No DC model: {0}")]
    Unsupported(String),
    #[error("Invalid data: {0}")]
    Invalid(&'static str),
    #[error("Unsupported project version {0}")]
    Version(u32),
    #[error("Missing reference node (ground)")]
    MissingGround,
    #[error("Invalid component value: {0}")]
    InvalidValue(String),
    #[error("Floating DC net: {0}")]
    Floating(String),
    #[error("Shorted voltage source: {0}")]
    Short(String),
    #[error("Contradictory voltage constraints at {0}")]
    Conflict(String),
    #[error("No convergence after {0} iterations")]
    NoConvergence(usize),
    #[error("Singular MNA matrix or dependent voltage constraints")]
    Singular,
    #[error("Non-finite result or residual above tolerance")]
    Numerical,
    #[error("JSON: {0}")]
    Json(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
