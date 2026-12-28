//! Linear homogeneous media, SI units. Local axes of windings and plates are +Z.
mod grid;
mod port;
pub use grid::*;
pub use port::*;
use std::f64::consts::{PI, TAU};
use voltspace_core::{Error, Result};
pub type V = nalgebra::Vector3<f64>;
pub const EPS0: f64 = 8.854_187_818_8e-12;
pub const MU0: f64 = 4e-7 * PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medium {
    pub eps_r: f64,
    pub mu_r: f64,
}
impl Medium {
    pub const VACUUM: Self = Self {
        eps_r: 1.,
        mu_r: 1.,
    };
    fn check(self) -> Result<()> {
        positive(&[self.eps_r, self.mu_r])
    }
}
fn positive(v: &[f64]) -> Result<()> {
    if v.iter().all(|x| x.is_finite() && *x > 0.) {
        Ok(())
    } else {
        Err(Error::Invalid("positive SI parameters required"))
    }
}
fn finite(p: V) -> Result<V> {
    if p.iter().all(|x| x.is_finite()) {
        Ok(p)
    } else {
        Err(Error::Numerical)
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Fields {
    pub e: V,
    pub b: V,
}

#[derive(Clone, Debug)]
pub enum Source {
    Charge {
        at: V,
        coulomb: f64,
    },
    Plates {
        center: V,
        gap: f64,
        volts: f64,
    },
    Wire {
        at: V,
        axis: V,
        amps: f64,
    },
    Path {
        vertices: Vec<V>,
        amps: f64,
    },
    Loop {
        center: V,
        radius: f64,
        amps: f64,
    },
    Solenoid {
        center: V,
        radius: f64,
        length: f64,
        turns: u32,
        amps: f64,
    },
}
/// Exact Biot–Savart integral over one oriented straight segment, without μI/(4π).
fn segment(a: V, b: V, p: V) -> Result<V> {
    let d = b - a;
    let len = d.norm();
    positive(&[len])?;
    let n = d / len;
    let z = (p - a).dot(&n);
    let r = n.cross(&(p - a));
    let rr = r.norm_squared();
    if rr <= 1e-28 * len * len {
        return if (0.0..=len).contains(&z) {
            Err(Error::Invalid("on current filament"))
        } else {
            Ok(V::zeros())
        };
    }
    let cos = |x: f64| x / (x * x + rr).sqrt();
    finite(r * ((cos(z) - cos(z - len)) / rr))
}
/// Exact on axis. Off axis integrate azimuth by periodic midpoint quadrature.
fn ring(p: V, r: f64, mu_i: f64) -> Result<V> {
    positive(&[r])?;
    let rho = p.x.hypot(p.y);
    if rho == 0. {
        return finite(V::z() * (mu_i * r * r / (2. * (r * r + p.z * p.z).powf(1.5))));
    }
    let distance = (rho - r).hypot(p.z);
    if distance < r * 1e-12 {
        return Err(Error::Invalid("on circular filament"));
    }
    let count = (24. * r / distance).ceil().max(48.) as usize;
    if count > 4096 {
        return Err(Error::Limit("too close to winding for quadrature"));
    }
    let (mut radial, mut axial) = (0., 0.);
    for i in 0..count {
        let c = ((i as f64 + 0.5) * TAU / count as f64).cos();
        let d2 = distance * distance + 2. * rho * r * (1. - c);
        let w = 1. / (d2 * d2.sqrt());
        radial += p.z * c * w;
        axial += (r - rho * c) * w;
    }
    finite(V::new(radial * p.x / rho, radial * p.y / rho, axial) * (mu_i * r / (2. * count as f64)))
}
impl Source {
    pub fn at(&self, p: V, m: Medium) -> Result<Fields> {
        finite(p)?;
        m.check()?;
        let mu = m.mu_r * MU0;
        let mut f = Fields::default();
        match *self {
            Self::Charge { at, coulomb } => {
                let d = p - at;
                positive(&[d.norm()])?;
                f.e = d * (coulomb / (4. * PI * EPS0 * m.eps_r * d.norm().powi(3)));
            }
            Self::Plates { center, gap, volts } => {
                positive(&[gap])?;
                finite(center)?;
                let z = (p.z - center.z).abs();
                if z == gap / 2. || !volts.is_finite() {
                    return Err(Error::Invalid("plate surface or voltage"));
                }
                if z < gap / 2. {
                    f.e.z = volts / gap;
                }
            }
            Self::Wire { at, axis, amps } => {
                positive(&[axis.norm()])?;
                let r = axis.normalize().cross(&(p - at));
                positive(&[r.norm_squared()])?;
                f.b = r * (mu * amps / (TAU * r.norm_squared()));
            }
            Self::Path { ref vertices, amps } => {
                if !(2..=65536).contains(&vertices.len()) {
                    return Err(Error::Invalid("current path"));
                }
                for pair in vertices.windows(2) {
                    f.b += segment(pair[0], pair[1], p)?;
                }
                f.b *= mu * amps / (4. * PI);
            }
            Self::Loop {
                center,
                radius,
                amps,
            } => f.b = ring(p - center, radius, mu * amps)?,
            Self::Solenoid {
                center,
                radius,
                length,
                turns,
                amps,
            } => {
                positive(&[length, radius])?;
                if !(1..=4096).contains(&turns) {
                    return Err(Error::Limit("winding count"));
                }
                let pitch = length / turns as f64;
                for i in 0..turns {
                    let z = (i as f64 + 0.5) * pitch - length / 2.;
                    f.b += ring(p - center - V::z() * z, radius, mu * amps)?;
                }
            }
        }
        finite(f.e)?;
        finite(f.b)?;
        Ok(f)
    }
}
/// Continuous thin winding, finite length, on-axis reference (distinct from discrete turns).
pub fn solenoid_axis(
    z: f64,
    radius: f64,
    length: f64,
    turns: u32,
    amps: f64,
    mu_r: f64,
) -> Result<f64> {
    positive(&[radius, length, turns as f64, mu_r])?;
    let cos = |x: f64| x / x.hypot(radius);
    let b = MU0 * mu_r * turns as f64 * amps / (2. * length)
        * (cos(z + length / 2.) - cos(z - length / 2.));
    if b.is_finite() {
        Ok(b)
    } else {
        Err(Error::Numerical)
    }
}
pub fn superpose(sources: &[Source], p: V, m: Medium) -> Result<Fields> {
    m.check()?;
    finite(p)?;
    let mut total = Fields::default();
    for s in sources {
        let f = s.at(p, m)?;
        total.e += f.e;
        total.b += f.b;
    }
    finite(total.e)?;
    finite(total.b)?;
    Ok(total)
}
#[cfg(test)]
mod tests;
