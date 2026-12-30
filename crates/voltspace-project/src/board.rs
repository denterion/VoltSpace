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
}
// Logical breakout strips, USB to the left. No GPIO drivers or implicit sources.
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
    pub fn breakout(self) -> Option<&'static str> {
        match self {
            Self::ArduinoNano => Some("Arduino Nano"),
            Self::RaspberryPiPico => Some("Raspberry Pi Pico"),
            Self::RaspberryPi40 => Some("Raspberry Pi GPIO 40 · BCM"),
            Self::ArduinoUno => Some("Arduino Uno R3"),
            _ => None,
        }
    }

    pub fn header(self, column: i32, lower: bool) -> Option<&'static str> {
        let rows = match self {
            Self::ArduinoNano => NANO,
            Self::RaspberryPiPico => PICO,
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
            Self::Half => 30,
            Self::Full => 63,
            Self::Pcb => 0,
            Self::ArduinoNano => 15,
            Self::RaspberryPiPico => 20,
            Self::RaspberryPi40 => 20,
            Self::ArduinoUno => 18,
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
        }
    }
    pub fn holes(&self) -> impl Iterator<Item = Point> + '_ {
        (1..=self.kind.columns())
            .flat_map(|x| (1..=18).map(move |y| [x * PITCH, y * PITCH]))
            .filter(|&p| self.group(p).is_some())
    }
    /// Continuous rails, gaps after every five holes. A–E and F–J are isolated.
    pub fn group(&self, [x, y]: Point) -> Option<Point> {
        if x % PITCH != 0 || y % PITCH != 0 {
            return None;
        }
        let (x, y) = (x / PITCH, y / PITCH);
        if !(1..=self.kind.columns()).contains(&x) {
            return None;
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
                "3V3" if self.kind == Kind::RaspberryPi40 => Some([0, 5]),
                "5V" if self.kind == Kind::RaspberryPi40 => Some([0, 6]),
                _ => Some([x, if lower { 14 } else { 1 }]),
            };
        }
        match y {
            4..=8 => Some([x, 4]),
            11..=15 => Some([x, 11]),
            1 | 2 | 17 | 18
                if self.kind != Kind::Mini
                    && (x - 1) % 6 < 5
                    && x <= if self.kind == Kind::Full { 60 } else { 30 } =>
            {
                Some([0, y])
            }
            _ => None,
        }
    }
    pub fn validate(&self, c: &Circuit) -> Result<()> {
        let pcb = self.kind == Kind::Pcb;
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
#[derive(Default, Debug)]
pub struct Report {
    pub issues: Vec<String>,
    contacts: BTreeMap<Id, usize>,
    /// Extra physical joins between distinct schematic nets. Never silently commit.
    pub joins: Vec<[Id; 2]>,
    pub opens: Vec<[Point; 2]>,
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
        let mut seen = BTreeMap::new();
        let mut by_net = BTreeMap::new();
        let mut physical = BTreeSet::new();
        for (i, s) in shapes.iter().enumerate() {
            if let Some((node, label, terminal)) = &s.pin {
                let r = root(&parent, i);
                report.contacts.insert(*terminal, r);
                let net = nets[node];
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
