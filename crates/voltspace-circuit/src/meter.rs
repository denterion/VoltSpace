//! Persisted electrical settings. Display controls belong to the editor.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Ammeter,
    Voltmeter,
    Ohmmeter,
    Dmm,
    Wattmeter,
    Scope2,
    Scope4,
    Generator,
    Counter,
    Spectrum,
    Logic,
    Supply,
    TrueRms,
    PeakToPeak,
    Period,
    Duty,
    Crest,
    Dbv,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Range {
    Vdc,
    Vac,
    Adc,
    Aac,
    Ohms,
    Diode,
    Continuity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wave {
    Sine,
    Square,
    Triangle,
    RampUp,
    RampDown,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meter {
    pub kind: Kind,
    pub range: Range,
    pub ideal: bool,
    pub input: f64,
    pub shunt: f64,
    pub output: f64,
    pub test_a: f64,
    pub threshold: f64,
    pub frequency: f64,
    pub offset: f64,
    pub phase: f64,
    pub wave: Wave,
}
impl Kind {
    pub const ALL: [Kind; 18] = [
        Self::Ammeter,
        Self::Voltmeter,
        Self::Ohmmeter,
        Self::Dmm,
        Self::Wattmeter,
        Self::Scope2,
        Self::Scope4,
        Self::Generator,
        Self::Counter,
        Self::Spectrum,
        Self::Logic,
        Self::Supply,
        Self::TrueRms,
        Self::PeakToPeak,
        Self::Period,
        Self::Duty,
        Self::Crest,
        Self::Dbv,
    ];
    pub fn signal_meter(self) -> bool {
        matches!(
            self,
            Self::TrueRms | Self::PeakToPeak | Self::Period | Self::Duty | Self::Crest | Self::Dbv
        )
    }
    pub fn pins(self) -> &'static [&'static str] {
        use Kind::*;
        match self {
            Scope2 => &["CH1", "COM", "CH2"],
            Scope4 | Logic => &["CH1", "COM", "CH2", "CH3", "CH4"],
            Wattmeter => &["I+", "I-", "V+", "V-"],
            Generator | Supply => &["OUT", "COM"],
            _ => &["+", "COM"],
        }
    }
    pub fn ranges(self) -> &'static [Range] {
        use Range::*;
        match self {
            Self::Ammeter => &[Adc, Aac],
            Self::Ohmmeter => &[Ohms],
            Self::Voltmeter => &[Vdc, Vac],
            Self::Dmm => &[Vdc, Vac, Adc, Aac, Ohms, Diode, Continuity],
            _ => &[Vdc],
        }
    }
    pub fn source(self) -> bool {
        matches!(self, Self::Supply | Self::Generator)
    }
}
impl Meter {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            range: kind.ranges()[0],
            ideal: false,
            input: if kind.signal_meter()
                || matches!(
                    kind,
                    Kind::Scope2 | Kind::Scope4 | Kind::Counter | Kind::Spectrum | Kind::Logic
                ) {
                1e6
            } else {
                1e7
            },
            shunt: 0.1,
            output: if kind == Kind::Generator { 50. } else { 0.05 },
            test_a: 0.001,
            threshold: match kind {
                Kind::Logic => 1.5,
                Kind::Duty => 0.,
                _ => 30.,
            },
            frequency: 1000.,
            offset: 0.,
            phase: 0.,
            wave: Wave::Sine,
        }
    }
    pub fn inject(self) -> bool {
        matches!(self.range, Range::Ohms | Range::Diode | Range::Continuity)
    }
    pub fn validate(self) -> Result<()> {
        if !self.kind.ranges().contains(&self.range)
            || !(1.0..=1e12).contains(&self.input)
            || ![self.shunt, self.output]
                .iter()
                .all(|v| (1e-6..=1e6).contains(v))
            || !(1e-9..=1.).contains(&self.test_a)
            || !(1e-6..=1e9).contains(&self.frequency)
            || !(-360.0..=360.).contains(&self.phase)
            || !(-1e9..=1e9).contains(&self.offset)
            || !(-1e9..=1e9).contains(&self.threshold)
            || (self.range == Range::Continuity && self.threshold < 0.)
        {
            return Err(Error::Invalid("instrument settings"));
        }
        Ok(())
    }
}
impl Component {
    pub fn meter(&self) -> Option<Meter> {
        self.spec.as_ref()?.instrument
    }
}
