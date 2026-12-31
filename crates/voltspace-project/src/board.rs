//! Mount coordinates and diameters in 10 µm units. Pin order follows Component::terminals.
use super::*;
use std::collections::BTreeSet;
use voltspace_circuit::Wire;
pub type Point = [i32; 2];
pub const PITCH: i32 = 254;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Mini,
    Half,
    Full,
    Pcb,
    ArduinoNano,
    RaspberryPiPico,
    ArduinoUno,
    RaspberryPi40,
    Esp32,
    Esp32S3,
    Esp32C3,
    ArduinoMega,
    RaspberryPi26,
    Perf12,
    Perf24,
    Perf36,
    Strip16,
    Strip32,
    Split830,
    Bare300,
    Bare630,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub a: Point,
    pub b: Point,
    pub back: bool,
    pub width: i32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    pub at: Point,
    pub diameter: i32,
    pub drill: i32,
}
impl Pad {
    pub fn new(at: Point) -> Self {
        Self {
            at,
            diameter: 180,
            drill: 90,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub kind: Kind,
    pub size: Point,
    pub parts: BTreeMap<Id, Vec<Pad>>,
    pub tracks: Vec<Track>,
    pub vias: Vec<Pad>,
    /// One-based [row, column immediately left of the gap], in hole indices.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub strip_cuts: BTreeSet<Point>,
}
// Logical breakout strips, USB to the left. No GPIO drivers or implicit sources.
const ESP32: [&[&str]; 2] = [
    &[
        "3V3", "EN", "VP", "VN", "IO34", "IO35", "IO32", "IO33", "IO25", "IO26", "IO27", "IO14",
        "IO12", "GND", "IO13", "D2", "D3", "CMD", "5V",
    ],
    &[
        "GND", "IO23", "IO22", "TX", "RX", "IO21", "GND", "IO19", "IO18", "IO5", "IO17", "IO16",
        "IO4", "IO0", "IO2", "IO15", "D1", "D0", "CLK",
    ],
];
const ESP32S3: [&[&str]; 2] = [
    &[
        "3V3", "3V3", "RST", "IO4", "IO5", "IO6", "IO7", "IO15", "IO16", "IO17", "IO18", "IO8",
        "IO3", "IO46", "IO9", "IO10", "IO11", "IO12", "IO13", "IO14", "5V", "GND",
    ],
    &[
        "GND", "TX", "RX", "IO1", "IO2", "IO42", "IO41", "IO40", "IO39", "IO38", "IO37", "IO36",
        "IO35", "IO0", "IO45", "IO48", "IO47", "IO21", "IO20", "IO19", "GND", "GND",
    ],
];
const ESP32C3: [&[&str]; 2] = [
    &[
        "GND", "3V3", "3V3", "IO2", "IO3", "GND", "RST", "GND", "IO0", "IO1", "IO10", "GND", "5V",
        "5V", "GND",
    ],
    &[
        "GND", "TX", "RX", "GND", "IO9", "IO8", "GND", "IO7", "IO6", "IO5", "IO4", "GND", "IO18",
        "IO19", "GND",
    ],
];
const ARDUINOMEGA: [&[&str]; 2] = [
    &[
        "SCL", "SDA", "REF", "GND", "D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9",
        "D10", "D11", "D12", "D13", "D14", "D15", "D16", "D17", "D18", "D19", "D20", "D21", "D22",
        "D24", "D26", "D28", "D30", "D32", "D34", "D36", "D38", "D40", "D42", "D44", "D46", "D48",
        "D50", "D52",
    ],
    &[
        "IOREF", "RST", "3V3", "5V", "GND", "GND", "VIN", "A0", "A1", "A2", "A3", "A4", "A5", "A6",
        "A7", "A8", "A9", "A10", "A11", "A12", "A13", "A14", "A15", "D23", "D25", "D27", "D29",
        "D31", "D33", "D35", "D37", "D39", "D41", "D43", "D45", "D47", "D49", "D51", "D53", "5V",
        "5V", "GND", "GND",
    ],
];
const UNO: [&[&str]; 2] = [
    &[
        "SCL", "SDA", "REF", "GND", "D13", "D12", "D11", "D10", "D9", "D8", "D7", "D6", "D5", "D4",
        "D3", "D2", "D1", "D0",
    ],
    &[
        "IOREF", "RST", "3V3", "5V", "GND", "GND", "VIN", "A0", "A1", "A2", "A3", "A4", "A5",
    ],
];
const PI40: [&[&str]; 2] = [
    &[
        "3V3", "GP2", "GP3", "GP4", "GND", "GP17", "GP27", "GP22", "3V3", "GP10", "GP9", "GP11",
        "GND", "GP0", "GP5", "GP6", "GP13", "GP19", "GP26", "GND",
    ],
    &[
        "5V", "5V", "GND", "GP14", "GP15", "GP18", "GND", "GP23", "GP24", "GND", "GP25", "GP8",
        "GP7", "GP1", "GND", "GP12", "GND", "GP16", "GP20", "GP21",
    ],
];
const NANO: [&[&str]; 2] = [
    &[
        "D12", "D11", "D10", "D9", "D8", "D7", "D6", "D5", "D4", "D3", "D2", "GND", "RST", "RX0",
        "TX1",
    ],
    &[
        "D13", "3V3", "REF", "A0", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "5V", "RST", "GND",
        "VIN",
    ],
];
const PICO: [&[&str]; 2] = [
    &[
        "VBUS", "VSYS", "GND", "EN", "3V3", "REF", "GP28", "AGND", "GP27", "GP26", "RUN", "GP22",
        "GND", "GP21", "GP20", "GP19", "GP18", "GND", "GP17", "GP16",
    ],
    &[
        "GP0", "GP1", "GND", "GP2", "GP3", "GP4", "GP5", "GND", "GP6", "GP7", "GP8", "GP9", "GND",
        "GP10", "GP11", "GP12", "GP13", "GND", "GP14", "GP15",
    ],
];
impl Kind {
    pub fn prototyping(self) -> Option<(i32, bool)> {
        match self {
            Self::Perf12 => Some((12, false)),
            Self::Perf24 => Some((24, false)),
            Self::Perf36 => Some((36, false)),
            Self::Strip16 => Some((16, true)),
            Self::Strip32 => Some((32, true)),
            _ => None,
        }
    }
    pub fn pi_header(self) -> bool {
        matches!(self, Self::RaspberryPi26 | Self::RaspberryPi40)
    }

    pub fn breakout(self) -> Option<&'static str> {
        match self {
            Self::Esp32 => Some("ESP32-DevKitC V4"),
            Self::Esp32S3 => Some("ESP32-S3-DevKitC-1"),
            Self::Esp32C3 => Some("ESP32-C3-DevKitM-1"),
            Self::ArduinoMega => Some("Arduino Mega 2560 R3"),
            Self::RaspberryPi26 => Some("Raspberry Pi P1 rev. 2"),
            Self::ArduinoNano => Some("Arduino Nano"),
            Self::RaspberryPiPico => Some("Raspberry Pi Pico"),
            Self::RaspberryPi40 => Some("Raspberry Pi GPIO 40 · BCM"),
            Self::ArduinoUno => Some("Arduino Uno R3"),
            _ => None,
        }
    }

    pub fn header(self, column: i32, lower: bool) -> Option<&'static str> {
        let rows = match self {
            Self::Esp32 => ESP32,
            Self::Esp32S3 => ESP32S3,
            Self::Esp32C3 => ESP32C3,
            Self::ArduinoMega => ARDUINOMEGA,
            Self::ArduinoNano => NANO,
            Self::RaspberryPiPico => PICO,
            Self::RaspberryPi26 if column <= 13 => PI40,
            Self::RaspberryPi40 => PI40,
            Self::ArduinoUno => UNO,
            _ => return None,
        };
        rows[usize::from(lower)]
            .get(usize::try_from(column).ok()?.checked_sub(1)?)
            .copied()
    }

    fn columns(self) -> i32 {
        match self {
            Self::Mini => 17,
            Self::Half | Self::Bare300 => 30,
            Self::Full | Self::Split830 | Self::Bare630 => 63,
            Self::Pcb => 0,
            Self::Esp32 => 19,
            Self::Esp32C3 => 15,
            Self::Esp32S3 => 22,
            Self::ArduinoMega => 43,
            Self::RaspberryPi26 => 13,
            Self::ArduinoNano => 15,
            Self::RaspberryPiPico => 20,
            Self::RaspberryPi40 => 20,
            Self::ArduinoUno => 18,
            other => other.prototyping().expect("board dimensions").0,
        }
    }
}
impl Board {
    pub fn new(kind: Kind) -> Self {
        let size = match kind {
            Kind::Pcb => [8000, 5000],
            _ => [(kind.columns() + 1) * PITCH, 19 * PITCH],
        };
        Self {
            kind,
            size,
            parts: BTreeMap::new(),
            tracks: vec![],
            vias: vec![],
            strip_cuts: BTreeSet::new(),
        }
    }
    fn valid_gap(&self, [row, left]: Point) -> bool {
        self.kind.prototyping().is_some_and(|(width, strip)| {
            strip && (1..=18).contains(&row) && (1..width).contains(&left)
        })
    }
    /// Return the gap nearest to the cursor in board coordinates. A click on a pad is ignored.
    pub fn strip_gap(&self, [x, y]: Point) -> Option<Point> {
        let left = x.div_euclid(PITCH);
        let row = (y.checked_add(PITCH / 2)?).div_euclid(PITCH);
        let gap = [row, left];
        (self.valid_gap(gap)
            && x.abs_diff(left * PITCH + PITCH / 2) <= (PITCH / 3) as u32
            && y.abs_diff(row * PITCH) <= (PITCH / 3) as u32)
            .then_some(gap)
    }
    pub fn toggle_cut(&mut self, gap: Point) -> Result<()> {
        if !self.valid_gap(gap) {
            return Err(Error::Invalid("strip cut position"));
        }
        if !self.strip_cuts.insert(gap) {
            self.strip_cuts.remove(&gap);
        }
        Ok(())
    }
    pub fn holes(&self) -> impl Iterator<Item = Point> + '_ {
        (1..=self.kind.columns())
            .flat_map(|x| (1..=18).map(move |y| [x * PITCH, y * PITCH]))
            .filter(|&p| self.group(p).is_some())
    }
    /// Inclusive rail spans in grid columns. Each span is one isolated bus per row.
    pub fn rail_spans(&self) -> &'static [(i32, i32)] {
        match self.kind {
            Kind::Half => &[(1, 29)],
            Kind::Full => &[(1, 59)],
            Kind::Split830 => &[(1, 29), (31, 59)],
            _ => &[],
        }
    }
    /// Gaps after every five rail holes. A–E and F–J are isolated.
    pub fn group(&self, [x, y]: Point) -> Option<Point> {
        if x % PITCH != 0 || y % PITCH != 0 {
            return None;
        }
        let (x, y) = (x / PITCH, y / PITCH);
        if !(1..=self.kind.columns()).contains(&x) {
            return None;
        }
        if let Some((_, strip)) = self.kind.prototyping() {
            if !(1..=18).contains(&y) {
                return None;
            }
            let start = if strip {
                self.strip_cuts
                    .range([y, 1]..[y, x])
                    .next_back()
                    .map_or(1, |[_, left]| left + 1)
            } else {
                x
            };
            return Some([start, y]);
        }
        if self.kind.breakout().is_some() {
            let lower = match y {
                1..=5 => false,
                14..=18 => true,
                _ => return None,
            };
            return match self.kind.header(x, lower)? {
                "GND" | "AGND" => Some([0, 0]),
                "RST" => Some([0, 1]),
                "SCL" | "A5" if self.kind == Kind::ArduinoUno => Some([0, 2]),
                "SDA" | "A4" if self.kind == Kind::ArduinoUno => Some([0, 3]),
                "IOREF" | "5V" if self.kind == Kind::ArduinoUno => Some([0, 4]),
                "SDA" | "D20" if self.kind == Kind::ArduinoMega => Some([0, 7]),
                "SCL" | "D21" if self.kind == Kind::ArduinoMega => Some([0, 8]),
                "IOREF" if self.kind == Kind::ArduinoMega => Some([0, 6]),
                "3V3" => Some([0, 5]),
                "5V" => Some([0, 6]),
                _ => Some([x, if lower { 14 } else { 1 }]),
            };
        }
        match y {
            4..=8 => Some([x, 4]),
            11..=15 => Some([x, 11]),
            1 | 2 | 17 | 18 if (x - 1) % 6 < 5 => self
                .rail_spans()
                .iter()
                .position(|&(start, end)| (start..=end).contains(&x))
                .map(|index| [index as i32, y]),
            _ => None,
        }
    }
    pub fn validate(&self, c: &Circuit) -> Result<()> {
        let pcb = self.kind == Kind::Pcb;
        if self.strip_cuts.len() > 31 * 18
            || self.strip_cuts.iter().any(|&gap| !self.valid_gap(gap))
        {
            return Err(Error::Invalid("strip cut position"));
        }
        if !self.size.iter().all(|v| (500..=50000).contains(v))
            || (!pcb && (self.size != Self::new(self.kind).size || !self.vias.is_empty()))
            || self.tracks.len() > 1024
            || self.vias.len() > 256
        {
            return Err(Error::Invalid("board limits"));
        }
        let mut used = BTreeSet::new();
        let mut accept = |p: Point| {
            if pcb {
                (0..=self.size[0]).contains(&p[0]) && (0..=self.size[1]).contains(&p[1])
            } else {
                self.group(p).is_some() && used.insert(p)
            }
        };
        for (id, pads) in &self.parts {
            if !c
                .components
                .iter()
                .any(|d| d.id == *id && pads.len() == d.terminals.len())
            {
                return Err(Error::Invalid("footprint pins"));
            }
        }
        if self.parts.values().flatten().chain(&self.vias).count() > 1024 {
            return Err(Error::Limit("pads"));
        }
        for pad in self.parts.values().flatten().chain(&self.vias) {
            if !accept(pad.at)
                || !(10..=1000).contains(&pad.diameter)
                || !(1..pad.diameter).contains(&pad.drill)
            {
                return Err(Error::Invalid(
                    "pad outside board, missing or occupied hole",
                ));
            }
        }
        for t in &self.tracks {
            if t.a == t.b
                || !accept(t.a)
                || !accept(t.b)
                || !(1..=500).contains(&t.width)
                || (!pcb && t.back)
            {
                return Err(Error::Invalid("route or occupied hole"));
            }
        }
        Ok(())
    }
}
/// An extractor must supply an independent augmented network for simulation.
pub trait ParasiticExtractor {
    fn extract(&self, ideal: &Circuit, layout: &Board) -> Result<Circuit>;
}
/// Advisory only. A schematic mismatch is allowed in a physical experiment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteHint {
    Occupied,
    Connected,
    Repair,
    Conflict,
    Free,
}

#[derive(Default, Debug)]
pub struct Report {
    // Snapshot of the same disjoint sets as the DRC. Also includes empty sockets.
    sockets: BTreeMap<Point, usize>,
    occupied: BTreeSet<Point>,
    expected: BTreeMap<usize, BTreeSet<Id>>,
    pub issues: Vec<String>,
    contacts: BTreeMap<Id, usize>,
    /// Extra physical joins between distinct schematic nets. Never silently commit.
    pub joins: Vec<[Id; 2]>,
    pub opens: Vec<[Point; 2]>,
}
fn distance_squared(a: Point, b: Point) -> i64 {
    i64::from(a[0] - b[0]).pow(2) + i64::from(a[1] - b[1]).pow(2)
}
impl Report {
    /// Resolve a socket on the assembled circuit from this board snapshot.
    /// A rail with no electrical terminal has no potential in the circuit.
    pub fn socket_node(&self, assembled: &Circuit, at: Point) -> Option<Id> {
        let group = self.sockets.get(&at)?;
        assembled
            .components
            .iter()
            .flat_map(|d| &d.terminals)
            .find(|t| self.contacts.get(&t.id) == Some(group))
            .map(|t| t.node)
    }
    /// All holes on the same physical conductor, including paths through jumpers.
    pub fn connected_holes(&self, at: Point) -> impl Iterator<Item = Point> + '_ {
        let start = self.sockets.get(&at);
        self.sockets
            .iter()
            .filter_map(move |(&pt, id)| (Some(id) == start).then_some(pt))
    }
    /// Free targets that reconnect a split schematic net without a known short.
    pub fn repair_targets(&self, from: Point) -> impl Iterator<Item = Point> + '_ {
        self.sockets
            .keys()
            .copied()
            .filter(move |&pt| self.route_hint(Some(from), pt) == Some(RouteHint::Repair))
    }
    /// Choose a short available bridge for the first repairable open.
    /// This is a suggestion, not a change to the board or the schematic.
    pub fn suggest_bridge(&self) -> Option<[Point; 2]> {
        self.opens.iter().find_map(|&[a, b]| {
            let from = self
                .connected_holes(a)
                .filter(|pt| !self.occupied.contains(pt))
                .min_by_key(|pt| distance_squared(*pt, b))?;
            let to = self
                .connected_holes(b)
                .filter(|&pt| self.route_hint(Some(from), pt) == Some(RouteHint::Repair))
                .min_by_key(|pt| distance_squared(*pt, from))?;
            Some([from, to])
        })
    }
    /// Non-PCB boards only. Missing coordinates are not routing targets.
    pub fn route_hint(&self, from: Option<Point>, to: Point) -> Option<RouteHint> {
        use RouteHint::*;
        let end = self.sockets.get(&to)?;
        if self.occupied.contains(&to) {
            return Some(Occupied);
        }
        let Some(from) = from else { return Some(Free) };
        let start = self.sockets.get(&from)?;
        if start == end {
            return Some(Connected);
        }
        Some(match (self.expected.get(start), self.expected.get(end)) {
            (Some(a), Some(b)) if a.len() == 1 && a == b => Repair,
            (Some(_), Some(_)) => Conflict,
            _ => Free,
        })
    }
}
struct Copper {
    a: Point,
    b: Point,
    r: f64,
    mask: u8,
    pin: Option<(Id, String, Id)>,
}
fn cross(a: Point, b: Point, p: Point) -> i64 {
    i64::from(b[0] - a[0]) * i64::from(p[1] - a[1])
        - i64::from(b[1] - a[1]) * i64::from(p[0] - a[0])
}
fn distance(a: Point, b: Point, p: Point) -> f64 {
    let [x, y] = [f64::from(b[0] - a[0]), f64::from(b[1] - a[1])];
    let [u, v] = [f64::from(p[0] - a[0]), f64::from(p[1] - a[1])];
    let t = ((x * u + y * v) / (x * x + y * y).max(1.)).clamp(0., 1.);
    (u - t * x).hypot(v - t * y)
}
fn gap(s: &Copper, t: &Copper) -> f64 {
    let straddles =
        |s: &Copper, t: &Copper| cross(s.a, s.b, t.a).signum() * cross(s.a, s.b, t.b).signum() < 0;
    let d = if straddles(s, t) && straddles(t, s) {
        0.
    } else {
        distance(s.a, s.b, t.a)
            .min(distance(s.a, s.b, t.b))
            .min(distance(t.a, t.b, s.a))
            .min(distance(t.a, t.b, s.b))
    };
    d - s.r - t.r
}
fn root(parent: &[usize], mut i: usize) -> usize {
    while parent[i] != i {
        i = parent[i]
    }
    i
}
impl Board {
    /// Rebuild the electrical graph only from actual contacts. The first grounded
    /// terminal anchors the reference, even if a ground jumper was removed.
    pub fn assembled(&self, p: &Project) -> Result<(Circuit, SimulationConfig)> {
        let report = self.inspect(p)?;
        let mut c = p.circuit.clone();
        let mut cfg = p.simulation;
        let ground = c
            .nets(cfg)?
            .into_iter()
            .find(|n| n.nodes.contains(&cfg.ground))
            .ok_or(Error::MissingGround)?;
        c.nodes.clear();
        c.wires.clear();
        let mut groups = BTreeMap::new();
        let mut reference = None;
        for d in &mut c.components {
            for t in &mut d.terminals {
                let r = report
                    .contacts
                    .get(&t.id)
                    .ok_or(Error::Invalid("unplaced device"))?;
                let id = *groups.entry(*r).or_insert_with(|| {
                    let id = Id::new_v4();
                    c.nodes.push(voltspace_circuit::ElectricalNode {
                        id,
                        name: format!("CONTACT_{r}"),
                    });
                    id
                });
                if ground.nodes.contains(&t.node) {
                    reference.get_or_insert(id);
                }
                t.node = id;
            }
        }
        cfg.ground = reference.ok_or(Error::MissingGround)?;
        c.validate(cfg)?;
        Ok((c, cfg))
    }
    pub fn inspect(&self, p: &Project) -> Result<Report> {
        self.validate(&p.circuit)?;
        let nets: BTreeMap<_, _> = p
            .circuit
            .nets(p.simulation)?
            .into_iter()
            .flat_map(|net| net.nodes.into_iter().map(move |n| (n, net.id)))
            .collect();
        let mut report = Report::default();
        let pcb = self.kind == Kind::Pcb;
        let mut shapes = Vec::new();
        let mut add_pad = |pad: &Pad, pin, report: &mut Report| {
            if pcb && (pad.drill < 30 || pad.diameter - pad.drill < 30) {
                report.issues.push(format!("DRILL / RING {:?}", pad.at))
            }
            shapes.push(Copper {
                a: pad.at,
                b: pad.at,
                r: pad.diameter as f64 / 2.,
                mask: 3,
                pin,
            });
        };
        for d in &p.circuit.components {
            if let Some(pads) = self.parts.get(&d.id) {
                for (i, (pad, node)) in pads.iter().zip(d.all_nodes()).enumerate() {
                    add_pad(
                        pad,
                        Some((node, format!("{}.{}", d.name, i + 1), d.terminals[i].id)),
                        &mut report,
                    )
                }
            } else {
                report.issues.push(format!("UNPLACED {}", d.name))
            }
        }
        for v in &self.vias {
            add_pad(v, None, &mut report)
        }
        for t in &self.tracks {
            if pcb && t.width < 20 {
                report.issues.push(format!("WIDTH {:?}", t.a))
            }
            shapes.push(Copper {
                a: t.a,
                b: t.b,
                r: t.width as f64 / 2.,
                mask: if t.back { 2 } else { 1 },
                pin: None,
            });
        }
        let mut parent: Vec<_> = (0..shapes.len()).collect();
        let mut groups = BTreeMap::new();
        let mut near = Vec::new();
        for (i, s) in shapes.iter().enumerate() {
            if !pcb {
                for pt in [s.a, s.b] {
                    let j = *groups.entry(self.group(pt).unwrap()).or_insert(i);
                    let ri = root(&parent, i);
                    parent[ri] = root(&parent, j);
                }
                continue;
            }
            if [s.a, s.b].into_iter().any(|[x, y]| {
                f64::from(x.min(y).min(self.size[0] - x).min(self.size[1] - y)) < s.r + 25.
            }) {
                report.issues.push(format!("EDGE {:?}", s.a))
            }
            for (j, t) in shapes[..i].iter().enumerate() {
                if s.mask & t.mask == 0 {
                    continue;
                }
                let g = gap(s, t);
                if g <= 0. {
                    let ri = root(&parent, i);
                    parent[ri] = root(&parent, j);
                    if s.mask == 3 && t.mask == 3 {
                        report.issues.push(format!("PAD OVERLAP {:?}", s.a))
                    }
                } else if g < 20. {
                    if near.len() >= 4096 {
                        return Err(Error::Limit("clearance pairs"));
                    }
                    near.push((i, j))
                }
            }
        }
        if !pcb {
            let mut next = shapes.len();
            for hole in self.holes() {
                let key = self.group(hole).unwrap();
                let id = *groups.entry(key).or_insert_with(|| {
                    let id = next;
                    next += 1;
                    id
                });
                report.sockets.insert(
                    hole,
                    if id < shapes.len() {
                        root(&parent, id)
                    } else {
                        id
                    },
                );
            }
            report
                .occupied
                .extend(shapes.iter().flat_map(|s| [s.a, s.b]));
        }
        let mut seen = BTreeMap::new();
        let mut by_net = BTreeMap::new();
        let mut physical = BTreeSet::new();
        for (i, s) in shapes.iter().enumerate() {
            if let Some((node, label, terminal)) = &s.pin {
                let r = root(&parent, i);
                report.contacts.insert(*terminal, r);
                let net = nets[node];
                if !pcb {
                    report.expected.entry(r).or_default().insert(net);
                }
                let (n, name) = seen.entry(r).or_insert((*node, label));
                if nets[n] != net && physical.insert((r, net)) {
                    report.issues.push(format!("SHORT {name} ↔ {label}"));
                    report.joins.push([*n, *node]);
                }
                let (other, at, first) = by_net.entry(net).or_insert((r, s.a, label));
                if *other != r {
                    report.issues.push(format!("OPEN {first} ↔ {label}"));
                    report.opens.push([*at, s.a])
                }
            }
        }
        for (i, j) in near {
            if root(&parent, i) != root(&parent, j) {
                report
                    .issues
                    .push(format!("CLEARANCE {:?} / {:?}", shapes[i].a, shapes[j].a))
            }
        }
        for (i, s) in shapes.iter().enumerate() {
            if !seen.contains_key(&root(&parent, i)) {
                report.issues.push(format!("ISLAND {:?}", s.a))
            }
        }
        Ok(report)
    }
}
impl Project {
    pub fn set_board(&mut self, b: Board) -> Result<()> {
        b.validate(&self.circuit)?;
        self.version = VERSION;
        self.layout.board = Some(Box::new(b));
        Ok(())
    }
    pub fn add_mount_connections(&mut self) -> Result<()> {
        let b = self
            .layout
            .board
            .as_ref()
            .ok_or(Error::Invalid("no board"))?;
        let report = b.inspect(self)?;
        let mut c = self.circuit.clone();
        for nodes in report.joins {
            c.wires.push(Wire {
                id: Id::new_v4(),
                nodes,
            })
        }
        c.validate(self.simulation)?;
        self.circuit = c;
        self.sync_sheet();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn divider() -> Project {
        Project::decode(include_str!("../../../assets/examples/divider.volt.json")).unwrap()
    }
    #[test]
    fn strip_segments_and_invalid_gaps() {
        for (kind, width) in [(Kind::Strip16, 16), (Kind::Strip32, 32)] {
            let mut b = Board::new(kind);
            let pt = |x, y| [x * PITCH, y * PITCH];
            assert_eq!(b.strip_gap(pt(1, 1)), None);
            assert_eq!(b.strip_gap([PITCH * 3 / 2, PITCH]), Some([1, 1]));
            for gap in [[1, 1], [1, width - 1], [18, 4]] {
                b.toggle_cut(gap).unwrap();
            }
            for row in 1..=18 {
                for x in 1..width {
                    assert_eq!(
                        b.group(pt(x, row)) == b.group(pt(x + 1, row)),
                        !b.strip_cuts.contains(&[row, x])
                    );
                }
            }
            for gap in [[0, 2], [1, 0], [1, width], [19, 1]] {
                assert!(b.toggle_cut(gap).is_err());
            }
            b.toggle_cut([1, 1]).unwrap();
            assert_eq!(b.group(pt(1, 1)), b.group(pt(2, 1)));
        }
        let mut b = Board::new(Kind::Perf12);
        assert!(b.toggle_cut([1, 1]).is_err());
        b.strip_cuts.insert([1, 1]);
        assert!(b.validate(&divider().circuit).is_err());
    }
    #[test]
    fn expanded_boards_roundtrip_and_grouping() {
        use Kind::*;
        let pt = |x, y| [x * PITCH, y * PITCH];
        for (kind, count) in [
            (Esp32, 38),
            (Esp32S3, 44),
            (Esp32C3, 30),
            (ArduinoMega, 85),
            (RaspberryPi26, 26),
            (Perf12, 216),
            (Perf24, 432),
            (Perf36, 648),
            (Strip16, 288),
            (Strip32, 576),
        ] {
            let mut board = Board::new(kind);
            assert_eq!(
                board.holes().count(),
                if kind.breakout().is_some() {
                    count * 5
                } else {
                    count
                },
                "{kind:?}"
            );
            assert!(board.group(pt(kind.columns() + 1, 1)).is_none());
            let mut p = divider();
            let id = p.circuit.components[0].id;
            board
                .parts
                .insert(id, vec![Pad::new(pt(1, 1)), Pad::new(pt(2, 1))]);
            let joined = matches!(kind, Strip16 | Strip32 | Esp32S3);
            assert_eq!(
                !board.inspect(&p).unwrap().joins.is_empty(),
                joined,
                "{kind:?}"
            );
            p.set_board(board).unwrap();
            assert_eq!(
                Project::decode(&serde_json::to_string(&p).unwrap()).unwrap(),
                p
            );
        }
        let mega = Board::new(ArduinoMega);
        assert_eq!(mega.group(pt(1, 1)), mega.group(pt(26, 1)));
        assert_eq!(mega.group(pt(2, 1)), mega.group(pt(25, 1)));
        assert_eq!(mega.group(pt(1, 14)), mega.group(pt(41, 14)));
        assert_eq!(RaspberryPi26.header(14, true), None);
        assert_eq!(Esp32C3.header(14, true), Some("IO19"));
    }
    #[test]
    fn breakout_aliases_and_missing_sockets() {
        let group = |kind, x, y| Board::new(kind).group([x * PITCH, y * PITCH]);
        let uno = Kind::ArduinoUno;
        assert_eq!(Board::new(uno).holes().count(), 155);
        assert_eq!(group(uno, 1, 1), group(uno, 13, 14));
        assert_eq!(group(uno, 2, 1), group(uno, 12, 14));
        assert_eq!(group(uno, 1, 14), group(uno, 4, 14));
        assert_ne!(group(uno, 1, 1), group(uno, 2, 1));
        assert_eq!(group(uno, 14, 14), None);
        let pi = Kind::RaspberryPi40;
        assert_eq!(group(pi, 1, 1), group(pi, 9, 1));
        assert_eq!(group(pi, 1, 14), group(pi, 2, 14));
        assert_eq!(pi.header(20, true), Some("GP21"));
    }
    #[test]
    fn breakout_grouping_mount_and_roundtrip() {
        for (kind, n, top, bottom, gnd1, gnd2) in [
            (Kind::ArduinoNano, 15, "D12", "D13", 12, 14),
            (Kind::RaspberryPiPico, 20, "VBUS", "GP0", 3, 18),
            (Kind::RaspberryPi40, 20, "3V3", "5V", 5, 3),
        ] {
            let mut board = Board::new(kind);
            assert_eq!(board.holes().count(), n * 10);
            assert_eq!(kind.header(1, false), Some(top));
            assert_eq!(kind.header(1, true), Some(bottom));
            let pt = |x, y| [x * PITCH, y * PITCH];
            assert_eq!(board.group(pt(gnd1, 3)), board.group(pt(gnd2, 14)));
            assert_eq!(board.group(pt(1, 1)), board.group(pt(1, 5)));
            assert_ne!(board.group(pt(1, 1)), board.group(pt(1, 15)));
            assert_eq!(board.group(pt(1, 8)), None);
            let mut p = divider();
            let id = p.circuit.components[0].id;
            board
                .parts
                .insert(id, vec![Pad::new(pt(1, 1)), Pad::new(pt(1, 14))]);
            assert!(board.inspect(&p).unwrap().joins.is_empty());
            board.tracks.push(Track {
                a: pt(1, 2),
                b: pt(1, 15),
                width: 50,
                back: false,
            });
            assert_eq!(board.inspect(&p).unwrap().joins.len(), 1);
            p.set_board(board).unwrap();
            let restored = Project::decode(&serde_json::to_string(&p).unwrap()).unwrap();
            assert_eq!(restored, p);
        }
    }

    #[test]
    fn jumper_paths_ignore_crossings_and_follow_cuts() {
        let pt = |x, y| [x * PITCH, y * PITCH];
        let p = divider();
        let mut b = Board::new(Kind::Strip16);
        b.toggle_cut([3, 8]).unwrap();
        for (a, end) in [((2, 3), (12, 7)), ((2, 7), (5, 11)), ((12, 3), (3, 5))] {
            b.tracks.push(Track {
                a: pt(a.0, a.1),
                b: pt(end.0, end.1),
                back: false,
                width: 50,
            });
        }
        let r = b.inspect(&p).unwrap();
        let start = pt(1, 3);
        assert_eq!(r.connected_holes(start).count(), 40);
        assert!(r.connected_holes(start).any(|p| p == pt(16, 11)));
        assert!(!r.connected_holes(start).any(|p| p == pt(16, 3)));
        assert_eq!(r.route_hint(Some(start), pt(16, 3)), Some(RouteHint::Free));
        assert_eq!(
            r.route_hint(Some(start), pt(12, 7)),
            Some(RouteHint::Occupied)
        );
        assert_eq!(
            r.route_hint(Some(start), pt(6, 11)),
            Some(RouteHint::Connected)
        );
        assert_eq!(r.route_hint(Some(start), pt(17, 1)), None);
        b.toggle_cut([3, 8]).unwrap();
        assert_eq!(b.inspect(&p).unwrap().connected_holes(start).count(), 64);
    }
    #[test]
    fn segmented_and_bare_boards() {
        for (kind, count) in [
            (Kind::Bare300, 300),
            (Kind::Bare630, 630),
            (Kind::Split830, 830),
        ] {
            let b = Board::new(kind);
            assert_eq!(b.holes().count(), count);
            let mut p = divider();
            p.set_board(b).unwrap();
            assert_eq!(
                Project::decode(&serde_json::to_string(&p).unwrap()).unwrap(),
                p
            );
        }
        let pt = |x, y| [x * PITCH, y * PITCH];
        let split = Board::new(Kind::Split830);
        let full = Board::new(Kind::Full);
        assert!(split.holes().eq(full.holes()));
        let mut buses = BTreeSet::new();
        for row in [1, 2, 17, 18] {
            assert_eq!(split.group(pt(30, row)), None);
            assert_eq!(full.group(pt(29, row)), full.group(pt(31, row)));
            for (start, end) in [(1, 29), (31, 59)] {
                let key = split.group(pt(start, row)).unwrap();
                assert!(buses.insert(key));
                assert_eq!(
                    split
                        .holes()
                        .filter(|&p| split.group(p) == Some(key))
                        .count(),
                    25
                );
                assert_eq!(split.group(pt(end, row)), Some(key));
            }
        }
    }
    #[test]
    fn contacts_and_rails() {
        for (kind, n) in [(Kind::Mini, 170), (Kind::Half, 400), (Kind::Full, 830)] {
            assert_eq!(Board::new(kind).holes().count(), n)
        }
        let mut p = divider();
        let mut b = Board::new(Kind::Half);
        let pt = |x, y| [x * PITCH, y * PITCH];
        assert_eq!(b.group(pt(1, 1)), b.group(pt(29, 1)));
        assert_ne!(b.group(pt(2, 8)), b.group(pt(2, 11)));
        assert_ne!(b.group(pt(1, 1)), b.group(pt(1, 2)));
        let d = &p.circuit.components[0];
        b.parts
            .insert(d.id, vec![Pad::new(pt(1, 4)), Pad::new(pt(1, 8))]);
        assert_eq!(b.inspect(&p).unwrap().joins.len(), 1);
        b.tracks.push(Track {
            a: pt(1, 4),
            b: pt(2, 4),
            back: false,
            width: 50,
        });
        assert!(b.validate(&p.circuit).is_err());
        b.tracks.clear();
        p.set_board(b).unwrap();
        p.add_mount_connections().unwrap();
        assert_eq!(p.circuit.wires.len(), 2);
        assert!(
            p.layout
                .board
                .as_ref()
                .unwrap()
                .inspect(&p)
                .unwrap()
                .joins
                .is_empty()
        );
    }
    #[test]
    fn crossing_and_clearance() {
        let p = divider();
        let mut b = Board::new(Kind::Pcb);
        b.parts.insert(
            p.circuit.components[0].id,
            vec![Pad::new([500, 1500]), Pad::new([1500, 500])],
        );
        b.tracks = vec![
            Track {
                a: [500, 1500],
                b: [2500, 1500],
                back: false,
                width: 40,
            },
            Track {
                a: [1500, 500],
                b: [1500, 2500],
                back: true,
                width: 40,
            },
        ];
        assert!(b.inspect(&p).unwrap().joins.is_empty());
        b.tracks[1].back = false;
        assert_eq!(b.inspect(&p).unwrap().joins.len(), 1);
        b.tracks[1].b = [1500, 1450];
        let r = b.inspect(&p).unwrap();
        assert!(r.joins.is_empty());
        assert!(r.issues.iter().any(|s| s.starts_with("CLEARANCE")));
    }
    #[test]
    fn kicad_overlay() {
        let p = divider();
        let sample = include_str!("../../../assets/examples/divider.kicad_pcb");
        let board = crate::kicad::import(sample, &p).unwrap();
        assert!(board.inspect(&p).unwrap().issues.is_empty());
        assert!(
            crate::kicad::import(
                &sample.replace("(property", "(zone (layers \"F.Cu\")) (property"),
                &p
            )
            .is_err()
        );
        let source = r#"(kicad_pcb (version 20240108)
 (gr_rect (start 10 5)(end 50 25)(layer "Edge.Cuts"))
 (footprint "R" (layer "F.Cu")(at 20 15 90)(property "Reference" "R1")
 (pad "2" thru_hole circle (at 2.54 0)(size 1.8 1.8)(drill 0.9)(layers "*.Cu" "*.Mask"))
 (pad "1" thru_hole circle (at 0 0)(size 1.8 1.8)(drill 0.9)(layers "*.Cu" "*.Mask")))
 (segment(start 20 15)(end 25 15)(width 0.4)(layer "B.Cu"))
 (via(at 25 15)(size 1)(drill 0.5)(layers "F.Cu" "B.Cu")))"#;
        let b = crate::kicad::import(source, &p).unwrap();
        assert_eq!(b.parts[&p.circuit.components[1].id][1].at, [1000, 746]);
        assert!(b.tracks[0].back);
        assert_eq!(b.vias[0].at, [1500, 1000]);
        for bad in [
            source.replace("R1", "U3"),
            source.replace("circle", "rect"),
            source.replace("segment", "zone"),
            source.replace("2.54", "2.541"),
            "(".repeat(200),
        ] {
            assert!(crate::kicad::import(&bad, &p).is_err());
        }
    }
}
