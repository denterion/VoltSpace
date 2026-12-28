//! Offline laboratory protocols. Persist inputs only and replay before reporting.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use voltspace_circuit::{ElectricalNode, Wire};
use voltspace_components::{builtins, instantiate};
use voltspace_core::{Error, Id, Result};
use voltspace_project::Project;
use voltspace_solver::{ac, analysis::Control, digital, solve, transient};
mod measure;
#[cfg(test)]
mod tests;
pub const COUNT: u8 = 20;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub lesson: u8,
    pub variant: u8,
    pub resistance_scale: f64,
    pub title: String,
    pub goal: String,
    pub theory: String,
    pub procedure: String,
    pub question: String,
    pub hint: String,
    pub relative: f64,
    pub absolute: f64,
    pub license: String,
}
impl Task {
    pub fn builtin(lesson: u8) -> Result<Self> {
        let line = include_str!("lessons.txt")
            .lines()
            .nth(lesson.saturating_sub(1) as usize)
            .filter(|_| lesson > 0)
            .ok_or(Error::Invalid("lesson"))?;
        let [title, goal, theory, procedure, question, hint]: [String; 6] = line
            .split('|')
            .map(String::from)
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| Error::Invalid("lesson fields"))?;
        Ok(Self {
            lesson,
            variant: 1,
            resistance_scale: 1.,
            title,
            goal,
            theory,
            procedure,
            question,
            hint,
            relative: 0.02,
            absolute: 0.0001,
            license: "CC-BY-4.0".into(),
        })
    }
    pub fn validate(&self) -> Result<()> {
        if !(1..=COUNT).contains(&self.lesson)
            || !(0.8..=1.2).contains(&self.resistance_scale)
            || !(1..=3).contains(&self.variant)
            || !(0.0..=0.2).contains(&self.relative)
            || !(0.0..=0.1).contains(&self.absolute)
            || self.title.len() > 100
            || self.title.chars().count() > 56
            || self.question.chars().count() > 400
            || self.license != "CC-BY-4.0"
            || [
                &self.title,
                &self.goal,
                &self.theory,
                &self.procedure,
                &self.question,
                &self.hint,
            ]
            .iter()
            .any(|s| {
                s.trim().is_empty()
                    || s.len() > 2048
                    || s.chars().any(|c| c.is_control() && c != '\n')
            })
        {
            return Err(Error::Invalid(
                "assignment fields, variant, license or tolerance",
            ));
        }
        Ok(())
    }
    pub fn columns(&self) -> [&'static str; 4] {
        match self.lesson {
            1 => ["V1 V", "I1 mA", "U1 V", "P1 mW"],
            2 => ["V1 V", "I1 mA", "U1 V", "U2 V"],
            3 => ["V1 V", "Iin mA", "I1 mA", "I2 mA"],
            4 | 6 => ["V1 V", "I1 mA", "I2 mA", "I3 mA"],
            5 => ["V1 V", "U2 V", "U1 V", "I1 mA"],
            7 => ["V1 V", "U3 V", "I1 mA", "I2 mA"],
            8 => ["V1 V", "U3 V", "V1 only V", "V2 only V"],
            9 => ["RL Ohm", "UL V", "IL mA", "PL mW"],
            10 => ["RL Ohm", "IL mA", "UL V", "PL mW"],
            11 | 13 => ["t ms", "Uc V", "I mA", "Ur V"],
            12 => ["t ms", "I mA", "Ul V", "Ur V"],
            14 => ["f Hz", "I mA", "Ul V", "Uc V"],
            15 => ["f Hz", "I mA", "Il mA", "Ic mA"],
            16 => ["t ms", "I2 mA", "I1 mA", "U1 V"],
            17 => ["V1 V", "Id mA", "Ud V", "Ur V"],
            18 => ["V1 V", "Ic mA", "Ib uA", "Uce V"],
            19 => ["2A+B", "Y", "A", "B"],
            _ => ["Uph V", "Uab V", "Ia mA", "In mA"],
        }
    }
    pub fn project(&self) -> Result<Project> {
        self.validate()?;
        let k = [1., 1.25, 1.5][self.variant as usize - 1];
        let mut p = Project::blank(self.title.clone());
        let mut roots = BTreeMap::from([(0, p.simulation.ground)]);
        let mut add = |name: &str, key: &str, v: f64, nets: &[u8]| {
            let mut nodes = vec![];
            for &net in nets {
                let id = Id::new_v4();
                let i = p.circuit.nodes.len();
                p.circuit.nodes.push(ElectricalNode {
                    id,
                    name: format!("N{i}"),
                });
                p.layout.positions.insert(
                    id,
                    [
                        i as f32 % 2. * 2. + (p.circuit.components.len() % 3) as f32 * 4. - 5.,
                        (p.circuit.components.len() / 3) as f32 * 3.,
                        net as f32 * 0.1,
                    ],
                );
                p.layout.pins.push(id);
                if let Some(&root) = roots.get(&net) {
                    p.circuit.wires.push(Wire {
                        id: Id::new_v4(),
                        nodes: [id, root],
                    })
                } else {
                    roots.insert(net, id);
                }
                nodes.push(id);
            }
            let spec = builtins()
                .iter()
                .find(|s| s.id == key)
                .expect("catalog contract");
            let mut c = instantiate(spec, name.into(), nodes);
            c.parameter.value_si = v;
            p.circuit.components.push(c);
        };
        const R: &str = "vs.resistor";
        const V: &str = "vs.dc-voltage";
        const L: &str = "vs.inductor";
        const C: &str = "vs.capacitor";
        let n = self.lesson;
        if !matches!(n, 16 | 19) {
            add(
                "V1",
                V,
                match n {
                    17 => 1.,
                    18 => 1.5,
                    20 => 12. * k,
                    _ => 6. * k,
                },
                &[1, 0],
            )
        }
        match n {
            1 => add("R1", R, 1000. * k, &[1, 0]),
            2 | 5 | 9 | 10 => {
                add("R1", R, 1000., &[1, 2]);
                add("R2", R, 2000., &[2, 0]);
                if n >= 9 {
                    add("RL", R, 1000., &[2, 0])
                }
            }
            3 => {
                add("R1", R, 1000., &[1, 0]);
                add("R2", R, 2000. * k, &[1, 0])
            }
            4 => {
                add("R1", R, 1000., &[1, 2]);
                add("R2", R, 2000., &[2, 0]);
                add("R3", R, 3000., &[2, 0])
            }
            6..=8 => {
                add("V2", V, 3., &[3, 0]);
                add("R1", R, 1000., &[1, 2]);
                add("R2", R, 2000., &[3, 2]);
                add("R3", R, 1500., &[2, 0])
            }
            11 => {
                add("R1", R, 1000. * k, &[1, 2]);
                add("C1", C, 1e-6, &[2, 0])
            }
            12 => {
                add("R1", R, 100., &[1, 2]);
                add("L1", L, 0.1 * k, &[2, 0])
            }
            13 | 14 => {
                add("R1", R, 20. * k, &[1, 2]);
                add("L1", L, 0.01, &[2, 3]);
                add("C1", C, 1e-6, &[3, 0])
            }
            15 => {
                add("R1", R, 1000. * k, &[1, 0]);
                add("L1", L, 0.01, &[1, 0]);
                add("C1", C, 1e-6, &[1, 0])
            }
            16 => {
                add("I1", "vs.dc-current", 0.1, &[0, 1]);
                add("T1", "vs.transformer", 2. * k, &[1, 0, 2, 3]);
                add("R1", R, 10., &[2, 3])
            }
            17 => {
                add("R1", R, 1000. * k, &[1, 2]);
                add("D1", "vs.diode", 0.7, &[2, 0])
            }
            18 => {
                add("V2", V, 5., &[3, 0]);
                add("RB", R, 100000., &[1, 2]);
                add("RC", R, 1000., &[3, 4]);
                add("Q1", "vs.npn", 100. * k, &[4, 0, 2])
            }
            19 => add(
                "U1",
                ["vs.and", "vs.or", "vs.xor"][self.variant as usize - 1],
                5.,
                &[1, 0, 2, 3],
            ),
            20 => {
                add("V2", V, 12. * k, &[2, 0]);
                add("V3", V, 12. * k, &[3, 0]);
                for (i, name) in ["R1", "R2", "R3"].iter().enumerate() {
                    add(name, R, 1000., &[i as u8 + 1, 0])
                }
            }
            _ => return Err(Error::Invalid("lesson")),
        }
        for c in &mut p.circuit.components {
            if c.definition == voltspace_circuit::ComponentDefinition::Resistor {
                c.parameter.value_si *= self.resistance_scale;
            }
        }
        let mut sheet = p.schematic()?;
        sheet.anchors.insert(p.simulation.ground, [-12., 13.]);
        p.set_sheet(sheet);
        p.validate()?;
        Ok(p)
    }
}
/// Canonical terminal partition, including the reference, independent of UUIDs and routing.
fn partition(p: &Project) -> Result<Vec<Vec<String>>> {
    p.validate()?;
    let mut labels: BTreeMap<_, Vec<String>> =
        BTreeMap::from([(p.simulation.ground, vec!["0".into()])]);
    for d in &p.circuit.components {
        for (i, id) in d.all_nodes().enumerate() {
            labels
                .entry(id)
                .or_default()
                .push(format!("{}.{}", d.name, i))
        }
    }
    let mut groups = vec![];
    for net in p.circuit.nets(p.simulation)? {
        let mut keys: Vec<_> = net
            .nodes
            .iter()
            .flat_map(|id| labels.remove(id).unwrap_or_default())
            .collect();
        if !keys.is_empty() {
            keys.sort();
            groups.push(keys)
        }
    }
    groups.sort();
    Ok(groups)
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workbook {
    pub task: Task,
    pub project: Project,
    pub student: String,
    pub predictions: [String; 3],
    pub answer: String,
    pub independent: bool,
    pub measured: bool,
    pub snapshot: bool,
}
impl Workbook {
    pub fn new(task: Task) -> Result<Self> {
        Ok(Self {
            project: task.project()?,
            task,
            student: String::new(),
            predictions: Default::default(),
            answer: String::new(),
            independent: false,
            measured: false,
            snapshot: true,
        })
    }
    pub fn verify(&self) -> Result<()> {
        let reference = self.task.project()?;
        if partition(&self.project)? != partition(&reference)? {
            return Err(Error::Invalid("topology / соединения выводов"));
        }
        for c in reference.circuit.components {
            if !self.project.circuit.components.iter().any(|d| {
                d.name == c.name
                    && d.definition == c.definition
                    && d.spec == c.spec
                    && d.parameter == c.parameter
            }) {
                return Err(Error::Invalid("component or value / тип или номинал"));
            }
        }
        Ok(())
    }
    pub fn run(&self) -> Result<Series> {
        self.verify()?;
        self.task.measure(&self.project)
    }
    pub fn replay(&self) -> Result<Series> {
        if !self.measured {
            return Err(Error::Invalid("run experiment first"));
        }
        self.run()
    }
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 1_048_576 {
            return Err(Error::Limit("workbook"));
        }
        let book: Self = serde_json::from_slice(bytes).map_err(|e| Error::Json(e.to_string()))?;
        book.project.validate()?;
        book.task.validate()?;
        if book.student.chars().count() > 48
            || book.answer.chars().count() > 600
            || book.predictions.iter().any(|s| s.chars().count() > 16)
        {
            return Err(Error::Limit("workbook text"));
        }
        if book.measured {
            book.verify()?
        }
        Ok(book)
    }
}
#[derive(Debug)]
pub struct Series {
    pub rows: Vec<[f64; 4]>,
}
impl Series {
    pub fn targets(&self) -> [usize; 3] {
        [0, self.rows.len() / 2, self.rows.len() - 1]
    }
    pub fn grade(&self, w: &Workbook) -> [bool; 3] {
        let mut i = 0;
        self.targets().map(|j| {
            let answer = w.predictions[i].trim().replace(',', ".").parse::<f64>();
            i += 1;
            let y = self.rows[j][1];
            answer.is_ok_and(|v| {
                v.is_finite() && (v - y).abs() <= w.task.absolute + w.task.relative * y.abs()
            })
        })
    }
    pub fn csv(&self, t: &Task) -> String {
        let mut out = t.columns().join(",");
        out.push('\n');
        for [a, b, c, d] in &self.rows {
            out.push_str(&format!("{a},{b},{c},{d}\n"))
        }
        out
    }
}
