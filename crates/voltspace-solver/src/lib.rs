//! DC modified nodal analysis in SI units. No UI, ECS or graphics dependencies.
pub mod ac;
pub mod analysis;
pub mod digital;
mod matrix;
mod stamp;
mod topology;
pub mod transient;
use matrix::System;
use stamp::Stage;
use std::collections::{BTreeMap, BTreeSet};
use topology::Topology;
use voltspace_circuit::{Circuit, Component, ComponentDefinition::*};
use voltspace_core::{
    Convergence, Error, Id, PhysicalState, Result, SimulationConfig, SimulationResult,
};

#[derive(Clone, Copy, Debug, Default)]
pub enum Strategy {
    #[default]
    Auto,
    Direct,
    SourceStepping,
    GminStepping,
}
const FULL: Stage = Stage {
    drive: 1.,
    gmin: 0.,
};
pub fn solve(circuit: &Circuit, cfg: SimulationConfig) -> Result<SimulationResult> {
    solve_with(circuit, cfg, Strategy::Auto)
}
pub fn solve_controlled(
    c: &Circuit,
    cfg: SimulationConfig,
    control: &analysis::Control,
) -> Result<SimulationResult> {
    control.check()?;
    let net = voltspace_instruments::expand(c, cfg)?;
    let mut t = Topology::new(&net.circuit, cfg)?;
    t.control = Some(control);
    let result = operating(&t, cfg, Strategy::Auto)?;
    control.check()?;
    Ok(result)
}
pub fn solve_with(
    circuit: &Circuit,
    cfg: SimulationConfig,
    strategy: Strategy,
) -> Result<SimulationResult> {
    let net = voltspace_instruments::expand(circuit, cfg)?;
    let t = Topology::new(&net.circuit, cfg)?;
    operating(&t, cfg, strategy)
}
fn operating(
    t: &Topology<'_>,
    cfg: SimulationConfig,
    strategy: Strategy,
) -> Result<SimulationResult> {
    let mut active = BTreeSet::new();
    let mut stats = Convergence {
        unknowns: t.size,
        ..Default::default()
    };
    for _ in 0..32 {
        let x = t.point(cfg.relative_tolerance, &active, strategy, &mut stats)?;
        let mut next = BTreeSet::new();
        for d in &t.devices {
            let [a, b, u, v, _] = d.pins;
            let high = |pin: usize| x[pin] - x[b] >= d.c.parameter.value_si * 0.5;
            if d.c.definition.logic(high(u), high(v)) == Some(true)
                || (d.c.definition == CoilRelay
                    && (x[a] - x[b]).abs() >= 0.8 * d.c.parameter.value_si)
            {
                next.insert(d.c.id);
            }
        }
        if active == next {
            let mut branches = BTreeMap::new();
            let m = t.linearize::<false>(&x, &active, FULL, Some(&mut branches), None)?;
            let relative_residual = t.error(&m, cfg.relative_tolerance, &mut stats)?;
            let amperes = branches
                .iter()
                .map(|(&id, ports)| (id, ports[0].current))
                .collect();
            let volts = t.nodes.iter().map(|(&id, &i)| (id, x[i])).collect();
            let power_balance_w: f64 = branches.values().flatten().map(|s| s.watts).sum();
            if !power_balance_w.is_finite() {
                return Err(Error::Numerical);
            }
            return Ok(SimulationResult {
                volts,
                amperes,
                branches,
                power_balance_w,
                relative_residual,
                convergence: stats,
            });
        }
        active = next;
    }
    Err(Error::NoConvergence(stats.iterations))
}
impl Topology<'_> {
    fn error(&self, m: &System, tol: f64, stats: &mut Convergence) -> Result<f64> {
        let mut worst = 0_f64;
        stats.max_kcl_a = 0.;
        stats.max_constraint_v = 0.;
        for (i, (&r, &s)) in m.residual.iter().zip(&m.scale).enumerate() {
            let floor = if i < self.nets {
                stats.max_kcl_a = stats.max_kcl_a.max(r.abs());
                1e-14
            } else {
                stats.max_constraint_v = stats.max_constraint_v.max(r.abs());
                1e-12
            };
            if !r.is_finite() || !s.is_finite() {
                return Err(Error::Numerical);
            }
            worst = worst.max(r.abs() / (s + floor / tol));
        }
        Ok(worst)
    }
    fn newton(
        &self,
        x: &mut [f64],
        tol: f64,
        active: &BTreeSet<Id>,
        stage: Stage,
        stats: &mut Convergence,
    ) -> Result<()> {
        for _ in 0..100 {
            if let Some(control) = self.control {
                control.check()?;
            }
            let m = self.stamp(x, active, stage, None)?;
            let dx = m.correction(stats)?;
            stats.iterations += 1;
            let alpha = self.damping(&dx);
            if alpha < 1. {
                stats.damped_steps += 1;
            }
            let mut small = true;
            for i in 1..x.len() {
                let floor = if i <= self.nets { 1e-10 } else { 1e-14 };
                x[i] += alpha * dx[i];
                small &= dx[i].abs() <= floor + tol * x[i].abs();
            }
            if small || !self.nonlinear {
                let check = self.linearize::<false>(x, active, stage, None, None)?;
                if self.error(&check, tol, stats)? <= tol {
                    return Ok(());
                }
                if !self.nonlinear {
                    return Err(Error::Numerical);
                }
            }
        }
        Err(Error::NoConvergence(stats.iterations))
    }
    fn point(
        &self,
        tol: f64,
        active: &BTreeSet<Id>,
        strategy: Strategy,
        stats: &mut Convergence,
    ) -> Result<Vec<f64>> {
        let mut x = vec![0.; self.size + 1];
        if !self.nonlinear || matches!(strategy, Strategy::Direct | Strategy::Auto) {
            match self.newton(&mut x, tol, active, FULL, stats) {
                Ok(()) => return Ok(x),
                Err(_) if self.nonlinear && matches!(strategy, Strategy::Auto) => x.fill(0.),
                Err(e) => return Err(e),
            }
        }
        if matches!(strategy, Strategy::Auto | Strategy::SourceStepping) {
            let path = (1..=16).try_for_each(|i| {
                stats.source_steps += 1;
                self.newton(
                    &mut x,
                    tol,
                    active,
                    Stage {
                        drive: f64::from(i) / 16.,
                        gmin: 0.,
                    },
                    stats,
                )
            });
            if path.is_ok() || matches!(strategy, Strategy::SourceStepping) {
                return path.map(|_| x);
            }
            x.fill(0.);
        }
        for gmin in [1e-2, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12, 0.] {
            stats.gmin_steps += 1;
            self.newton(&mut x, tol, active, Stage { drive: 1., gmin }, stats)?;
        }
        Ok(x)
    }
}

#[cfg(feature = "profiling")]
pub mod profiling {
    use super::*;
    pub struct Prepared<'a>(Topology<'a>, Vec<f64>);
    pub struct Stamped(System);
    impl<'a> Prepared<'a> {
        pub fn new(c: &'a Circuit, cfg: SimulationConfig) -> Result<Self> {
            let t = Topology::new(c, cfg)?;
            let zero = vec![0.; t.size + 1];
            Ok(Self(t, zero))
        }
        pub fn stamp(&self) -> Result<Stamped> {
            self.0
                .stamp(&self.1, &BTreeSet::new(), FULL, None)
                .map(Stamped)
        }
    }
    impl Stamped {
        pub fn correction(&self) -> Result<Vec<f64>> {
            self.0.correction(&mut Convergence::default())
        }
    }
}
