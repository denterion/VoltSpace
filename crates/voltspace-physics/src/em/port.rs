//! Circuit ports use the same passive sign convention as MNA.
use super::*;
use voltspace_circuit::{Circuit, ComponentDefinition};
use voltspace_core::{Id, SimulationConfig, SimulationResult};

#[derive(Clone, Copy, Debug)]
pub struct Port {
    pub volts: f64,
    pub amps: f64,
}
impl Port {
    pub fn read(state: &SimulationResult, id: Id, branch: usize) -> Result<Self> {
        let p = state
            .branches
            .get(&id)
            .and_then(|b| b.get(branch))
            .ok_or(Error::Invalid("missing MNA port"))?;
        if !p.voltage.is_finite() || !p.current.is_finite() {
            return Err(Error::Numerical);
        }
        Ok(Self {
            volts: p.voltage,
            amps: p.current,
        })
    }
    /// Signed charge on the first plate, if a capacitance model is available.
    pub fn charge(self, farads: f64) -> Result<f64> {
        positive(&[farads])?;
        scalar(self.volts * farads)
    }
}
fn scalar(x: f64) -> Result<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Error::Numerical)
    }
}
/// Signed induced EMF for a winding, not the passive voltage drop.
pub fn induced_emf(previous_linkage: f64, linkage: f64, dt: f64) -> Result<f64> {
    positive(&[dt])?;
    scalar((previous_linkage - linkage) / dt)
}
/// Flux linkage from oriented area elements (normal times area, m²).
pub fn linkage(sources: &[Source], m: Medium, patches: &[(V, V)], turns: u32) -> Result<f64> {
    if patches.is_empty() || turns == 0 {
        return Err(Error::Invalid("flux surface"));
    }
    let mut flux = 0.;
    for &(p, area) in patches {
        flux += superpose(sources, p, m)?.b.dot(&area);
    }
    scalar(flux * turns as f64)
}
/// Prescribed field EMF applied to a dedicated voltage port in a temporary circuit.
pub fn drive(c: &Circuit, cfg: SimulationConfig, id: Id, volts: f64) -> Result<SimulationResult> {
    let mut copy = c.clone();
    let x = copy
        .components
        .iter_mut()
        .find(|x| {
            x.id == id && x.definition == ComponentDefinition::VoltageSource && x.meter().is_none()
        })
        .ok_or(Error::Invalid("DC voltage port required"))?;
    x.parameter.value_si = scalar(volts)?;
    voltspace_solver::solve(&copy, cfg)
}
#[derive(Clone, Copy, Debug)]
pub struct Core {
    pub path_m: f64,
    pub area_m2: f64,
    pub gap_m: f64,
    pub mu_r: f64,
}
impl Core {
    pub fn reluctance(self) -> Result<f64> {
        positive(&[self.path_m, self.area_m2, self.mu_r])?;
        if self.gap_m < 0. {
            return Err(Error::Invalid("negative gap"));
        }
        scalar((self.path_m / self.mu_r + self.gap_m) / (MU0 * self.area_m2))
    }
    pub fn induction(self, ampere_turns: f64) -> Result<f64> {
        scalar(ampere_turns / (self.reluctance()? * self.area_m2))
    }
    pub fn windings(self, n1: u32, n2: u32, k: f64) -> Result<Transformer> {
        let r = self.reluctance()?;
        Transformer::new((n1 as f64).powi(2) / r, (n2 as f64).powi(2) / r, k)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Transformer {
    l1: f64,
    l2: f64,
    mutual: f64,
}
impl Transformer {
    pub fn new(l1: f64, l2: f64, k: f64) -> Result<Self> {
        positive(&[l1, l2])?;
        if !(-1.0..=1.).contains(&k) {
            return Err(Error::Invalid("coupling coefficient"));
        }
        Ok(Self {
            l1,
            l2,
            mutual: scalar(k * l1.sqrt() * l2.sqrt())?,
        })
    }
    pub fn inductances(self) -> [f64; 3] {
        [self.l1, self.l2, self.mutual]
    }
    pub fn flux(self, [a, b]: [f64; 2]) -> Result<[f64; 2]> {
        Ok([
            scalar(self.l1 * a + self.mutual * b)?,
            scalar(self.mutual * a + self.l2 * b)?,
        ])
    }
    /// Backward Euler with imposed primary current, R = copper + external secondary load.
    pub fn loaded(
        self,
        previous: [f64; 2],
        primary: f64,
        resistance: f64,
        dt: f64,
    ) -> Result<WindingStep> {
        positive(&[dt, resistance])?;
        let i2 = scalar(
            (self.l2 * previous[1] - self.mutual * (primary - previous[0]))
                / (self.l2 + dt * resistance),
        )?;
        let before = self.flux(previous)?;
        let after = self.flux([primary, i2])?;
        Ok(WindingStep {
            secondary_amps: i2,
            primary_volts: -induced_emf(before[0], after[0], dt)?,
            secondary_emf: induced_emf(before[1], after[1], dt)?,
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub struct WindingStep {
    pub secondary_amps: f64,
    pub primary_volts: f64,
    pub secondary_emf: f64,
}
