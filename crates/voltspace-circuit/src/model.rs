//! Supported operating-point contracts. Independent of case, symbol and category.
use super::ComponentDefinition::{self, *};
impl ComponentDefinition {
    pub fn unit(self) -> Option<&'static str> {
        Some(match self {
            Resistor | Potentiometer => "Ω",
            VoltageSource | AcVoltage | Led | Diode | Shockley | Indicator | And | Or | Not
            | Nand | Nor | Xor | HotLamp | DcMotor | CoilRelay => "V",
            CurrentSource => "A",
            Npn | Pnp => "A/A",
            Capacitor => "F",
            Inductor => "H",
            Vcvs => "V/V",
            Vccs => "S",
            Switch | IdealSwitch | Spdt => "0/1",
            Unavailable => return None,
        })
    }
    pub fn arity(self) -> Option<usize> {
        Some(match self {
            CoilRelay => 5,
            Potentiometer | Spdt | Npn | Pnp | Not => 3,
            Vcvs | Vccs | And | Or | Nand | Nor | Xor => 4,
            Unavailable => return None,
            _ => 2,
        })
    }
    pub fn valid(self, v: f64) -> bool {
        v.is_finite()
            && v.abs() <= 1e15
            && match self {
                Resistor | Potentiometer | Capacitor | Inductor | Diode | Led | And | Or | Not
                | Nand | Nor | Xor | Indicator => v >= 1e-12,
                Switch | IdealSwitch | Spdt => v == 0. || v == 1.,
                HotLamp | DcMotor | CoilRelay => (0.01..=1e6).contains(&v),
                AcVoltage => v > 0.,
                Shockley => (0.05..=3.).contains(&v),
                Npn | Pnp => (0.01..=1e6).contains(&v),
                _ => true,
            }
    }
    pub fn logic(self, a: bool, b: bool) -> Option<bool> {
        Some(match self {
            And => a && b,
            Or => a || b,
            Not => !a,
            Nand => !(a && b),
            Nor => !(a || b),
            Xor => a ^ b,
            _ => return None,
        })
    }
    pub fn supported(self) -> bool {
        self != Unavailable
    }
    pub fn legacy(self) -> bool {
        matches!(
            self,
            Resistor | VoltageSource | CurrentSource | Led | Capacitor
        )
    }
}
