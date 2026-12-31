//! Static, educational sensor curves. Only resistance is passed to the solver.
use super::{Spec, builtins};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Curve {
    Ntc,
    Light,
}

#[derive(Clone, Copy, Debug)]
pub struct Sensor {
    pub curve: Curve,
    reference: f64,
}

impl Sensor {
    pub fn from_spec(spec: &Spec) -> Option<Self> {
        let curve = match spec.id.as_str() {
            "vs.ntc-10k" | "vs.ntc-100k" => Curve::Ntc,
            "vs.ldr-20k" | "vs.ldr-100k" => Curve::Light,
            _ => return None,
        };
        // Do not assign a curve to an imported part based on its name alone.
        builtins().contains(spec).then_some(Self {
            curve,
            reference: spec.nominal,
        })
    }

    /// Celsius or lux, limited to the exercise range.
    pub fn resistance(self, stimulus: f64) -> Option<f64> {
        let ratio = match self.curve {
            Curve::Ntc if (-40.0..=125.).contains(&stimulus) => {
                (3950. * ((stimulus + 273.15).recip() - 1. / 298.15)).exp()
            }
            Curve::Light if (1.0..=10000.).contains(&stimulus) => (stimulus / 10.).powf(-0.7),
            _ => return None,
        };
        Some(self.reference * ratio)
    }

    pub fn stimulus(self, ohms: f64) -> Option<f64> {
        let (lo, hi) = match self.curve {
            Curve::Ntc => (-40., 125.),
            Curve::Light => (1., 10000.),
        };
        if !(self.resistance(hi)?..=self.resistance(lo)?).contains(&ohms) {
            return None;
        }
        let ratio = ohms / self.reference;
        let x = match self.curve {
            Curve::Ntc => (1. / 298.15 + ratio.ln() / 3950.).recip() - 273.15,
            Curve::Light => 10. * ratio.powf(-1. / 0.7),
        };
        Some(x.clamp(lo, hi))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_and_bounds() {
        let mut count = 0;
        for spec in builtins() {
            let Some(sensor) = Sensor::from_spec(spec) else {
                continue;
            };
            count += 1;
            let (lo, mid, hi) = match sensor.curve {
                Curve::Ntc => (-40., 25., 125.),
                Curve::Light => (1., 10., 10000.),
            };
            assert_eq!(sensor.resistance(mid), Some(spec.nominal));
            for x in [lo, mid, hi] {
                let r = sensor.resistance(x).unwrap();
                assert!((sensor.stimulus(r).unwrap() - x).abs() < 1e-8);
            }
            assert!(sensor.resistance(lo) > sensor.resistance(hi));
            for invalid in [lo - 1., hi + 1., f64::NAN, f64::INFINITY] {
                assert!(sensor.resistance(invalid).is_none());
            }
            assert_eq!(sensor.stimulus(0.), None);
            let mut custom = spec.clone();
            custom.nominal *= 2.;
            assert!(Sensor::from_spec(&custom).is_none());
        }
        assert_eq!(count, 4);
    }
}
