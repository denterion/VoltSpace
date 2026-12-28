use super::*;
use faer::{
    Col, Mat,
    linalg::solvers::Solve,
    sparse::{SparseColMat, Triplet},
};

/// Ground is index zero in the stamping API and absent from the linear system.
pub(super) struct System {
    pub entries: BTreeMap<(usize, usize), f64>,
    pub residual: Vec<f64>,
    pub scale: Vec<f64>,
}
impl System {
    pub fn new(n: usize) -> Self {
        Self {
            entries: BTreeMap::new(),
            residual: vec![0.; n],
            scale: vec![0.; n],
        }
    }
    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        if i != 0 && j != 0 && v != 0. {
            *self.entries.entry((i - 1, j - 1)).or_default() += v;
        }
    }
    pub fn term(&mut self, i: usize, v: f64) {
        if i != 0 {
            self.residual[i - 1] += v;
            self.scale[i - 1] += v.abs();
        }
    }
    pub fn correction(&self, stats: &mut Convergence) -> Result<Vec<f64>> {
        let n = self.residual.len();
        if n == 0 {
            return Ok(vec![0.]);
        }
        let mut norm = vec![0_f64; n];
        for (&(i, _), &v) in &self.entries {
            if !v.is_finite() {
                return Err(Error::Numerical);
            }
            norm[i] = norm[i].max(v.abs());
        }
        if norm.contains(&0.) {
            return Err(Error::Singular);
        }
        let rhs = Col::from_fn(n, |i| -self.residual[i] / norm[i]);
        if (0..n).any(|i| !rhs[i].is_finite()) {
            return Err(Error::Numerical);
        }
        stats.sparse = n >= 64 && self.entries.len() * 5 < n * n;
        let x = if stats.sparse {
            let entries: Vec<_> = self
                .entries
                .iter()
                .map(|(&(i, j), &v)| Triplet::new(i, j, v / norm[i]))
                .collect();
            let m = SparseColMat::<usize, f64>::try_new_from_triplets(n, n, &entries)
                .map_err(|_| Error::Numerical)?;
            m.sp_lu().map_err(|_| Error::Singular)?.solve(&rhs)
        } else {
            let mut m = Mat::<f64>::zeros(n, n);
            for (&(i, j), &v) in &self.entries {
                m[(i, j)] = v / norm[i];
            }
            let lu = m.partial_piv_lu();
            for i in 0..n {
                let pivot = lu.U()[(i, i)].abs();
                if pivot == 0. {
                    return Err(Error::Singular);
                }
                if pivot < f64::EPSILON || !pivot.is_finite() {
                    return Err(Error::Numerical);
                }
            }
            lu.solve(&rhs)
        };
        let mut out = vec![0.];
        for i in 0..n {
            if !x[i].is_finite() {
                return Err(Error::Numerical);
            }
            out.push(x[i]);
        }
        Ok(out)
    }
}
