use super::*;
use crate::thermal::Experiment;
use voltspace_circuit::Circuit;
use voltspace_core::SimulationResult;

/// Solver-independent input/output contract. No graphics state or simulation clock.
pub trait FieldSolver {
    type Problem;
    type Solution;
    fn solve(&self, input: &Self::Problem) -> Result<Self::Solution>;
}
pub trait ElectrostaticSolver: FieldSolver<Problem = Square, Solution = Grid> {
    fn electric(&self, g: &Grid, x: usize, y: usize) -> Result<V> {
        Ok(-g.gradient(x, y)?)
    }
}
pub trait MagnetostaticSolver: FieldSolver<Problem = Square, Solution = Grid> {
    fn magnetic(&self, g: &Grid, x: usize, y: usize) -> Result<V> {
        let d = g.gradient(x, y)?;
        Ok(V::new(d.y, -d.x, 0.))
    }
}
pub struct HeatStep<'a> {
    pub state: &'a Experiment,
    pub circuit: &'a Circuit,
    pub solution: &'a SimulationResult,
    pub dt: f64,
}
pub trait ThermalFieldSolver {
    fn heat_step(&self, input: HeatStep<'_>) -> Result<Experiment>;
}
pub struct ThermalVolumes;
impl ThermalFieldSolver for ThermalVolumes {
    fn heat_step(&self, input: HeatStep<'_>) -> Result<Experiment> {
        let mut next = input.state.clone();
        next.advance(input.circuit, input.solution, input.dt)?;
        Ok(next)
    }
}

/// Row-major nodal data on [0,side]², n intervals. Only perimeter Dirichlet values are used.
pub struct Square {
    pub n: usize,
    pub side: f64,
    pub medium: Medium,
    pub boundary: Vec<f64>,
    pub density: Vec<f64>,
}
impl Square {
    pub fn sample(
        n: usize,
        side: f64,
        medium: Medium,
        boundary: impl Fn(f64, f64) -> f64,
        density: impl Fn(f64, f64) -> f64,
    ) -> Result<Self> {
        if !(2..=256).contains(&n) {
            return Err(Error::Limit("square intervals 2..256"));
        }
        positive(&[side])?;
        medium.check()?;
        let mut bc = vec![0.; (n + 1) * (n + 1)];
        let mut rhs = bc.clone();
        for j in 0..=n {
            for i in 0..=n {
                let k = j * (n + 1) + i;
                let (x, y) = (i as f64 * side / n as f64, j as f64 * side / n as f64);
                if i == 0 || j == 0 || i == n || j == n {
                    bc[k] = boundary(x, y)
                } else {
                    rhs[k] = density(x, y)
                }
            }
        }
        Ok(Self {
            n,
            side,
            medium,
            boundary: bc,
            density: rhs,
        })
    }
}
pub struct Grid {
    n: usize,
    side: f64,
    values: Vec<f64>,
    pub iterations: usize,
    pub relative_residual: f64,
}
impl Grid {
    pub fn intervals(&self) -> usize {
        self.n
    }
    pub fn value(&self, x: usize, y: usize) -> Result<f64> {
        if x > self.n || y > self.n {
            return Err(Error::Invalid("grid index"));
        }
        Ok(self.values[y * (self.n + 1) + x])
    }
    fn gradient(&self, x: usize, y: usize) -> Result<V> {
        if x == 0 || y == 0 || x >= self.n || y >= self.n {
            return Err(Error::Invalid("gradient requires interior node"));
        }
        finite(
            V::new(
                self.value(x + 1, y)? - self.value(x - 1, y)?,
                self.value(x, y + 1)? - self.value(x, y - 1)?,
                0.,
            ) * (self.n as f64 / (2. * self.side)),
        )
    }
    /// Richardson estimate for smooth second-order solutions of the same problem.
    pub fn fine_error(&self, coarse: &Self) -> Result<f64> {
        if self.n != 2 * coarse.n || self.side != coarse.side {
            return Err(Error::Invalid("nested grids required"));
        }
        let mut diff = 0_f64;
        for j in 0..=coarse.n {
            for i in 0..=coarse.n {
                diff = diff.max((self.value(2 * i, 2 * j)? - coarse.value(i, j)?).abs());
            }
        }
        Ok(diff / 3.)
    }
}
pub struct Electrostatic;
pub struct Magnetostatic;
impl ElectrostaticSolver for Electrostatic {}
impl MagnetostaticSolver for Magnetostatic {}
impl FieldSolver for Electrostatic {
    type Problem = Square;
    type Solution = Grid;
    fn solve(&self, input: &Square) -> Result<Grid> {
        poisson(input, 1. / (EPS0 * input.medium.eps_r))
    }
}
impl FieldSolver for Magnetostatic {
    type Problem = Square;
    type Solution = Grid;
    fn solve(&self, input: &Square) -> Result<Grid> {
        poisson(input, MU0 * input.medium.mu_r)
    }
}
fn poisson(p: &Square, scale: f64) -> Result<Grid> {
    p.medium.check()?;
    positive(&[p.side, scale])?;
    let n = p.n;
    if !(2..=256).contains(&n)
        || p.density.len() != (n + 1) * (n + 1)
        || p.boundary.len() != p.density.len()
        || p.density.iter().chain(&p.boundary).any(|x| !x.is_finite())
    {
        return Err(Error::Invalid("grid data"));
    }
    let mut u = p.boundary.clone();
    let h = p.side / n as f64;
    positive(&[h * h])?;
    let w = n + 1;
    let rhs: Vec<_> = p.density.iter().map(|x| x * scale * h * h).collect();
    let mut norm = 0_f64;
    let residual =
        |u: &[f64], k: usize| rhs[k] + u[k - 1] + u[k + 1] + u[k - w] + u[k + w] - 4. * u[k];
    for j in 1..n {
        for i in 1..n {
            let k = j * w + i;
            u[k] = 0.;
            norm = norm.max(rhs[k].abs());
        }
    }
    for v in &u {
        norm = norm.max(v.abs())
    }
    if !norm.is_finite() {
        return Err(Error::Numerical);
    }
    let omega = 2. / (1. + (PI / n as f64).sin());
    for iteration in 1..=6000 {
        for j in 1..n {
            for i in 1..n {
                let k = j * w + i;
                u[k] += 0.25 * omega * residual(&u, k);
            }
        }
        let mut max = 0_f64;
        for j in 1..n {
            for i in 1..n {
                let r = residual(&u, j * w + i);
                if !r.is_finite() {
                    return Err(Error::Numerical);
                }
                max = max.max(r.abs());
            }
        }
        if max <= 1e-10 * norm {
            return Ok(Grid {
                n,
                side: p.side,
                values: u,
                iterations: iteration,
                relative_residual: if norm == 0. { 0. } else { max / norm },
            });
        }
    }
    Err(Error::NoConvergence(6000))
}
