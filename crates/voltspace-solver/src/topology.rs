use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Companion {
    pub voltage: f64,
    pub current: f64,
    pub rhs: f64,
}
pub(super) struct Device<'a> {
    pub c: &'a Component,
    pub pins: [usize; 5],
    pub branch: usize,
    pub companion: Option<Companion>,
}
pub(super) struct Topology<'a> {
    pub control: Option<&'a analysis::Control>,
    pub nodes: BTreeMap<Id, usize>,
    pub devices: Vec<Device<'a>>,
    pub nets: usize,
    pub size: usize,
    pub nonlinear: bool,
}
impl<'a> Topology<'a> {
    pub fn new(circuit: &'a Circuit, cfg: SimulationConfig) -> Result<Self> {
        Self::build(circuit, cfg, false)
    }
    pub fn build(circuit: &'a Circuit, cfg: SimulationConfig, dynamic: bool) -> Result<Self> {
        let groups = circuit.nets(cfg)?;
        circuit.require_dc()?;
        let mut nodes = BTreeMap::new();
        let mut nets = 0;
        for g in groups {
            let i = if g.nodes.contains(&cfg.ground) {
                0
            } else {
                nets += 1;
                nets
            };
            for id in g.nodes {
                nodes.insert(id, i);
            }
        }
        let mut size = nets;
        let mut nonlinear = false;
        let mut devices = vec![];
        let mut paths = vec![vec![]; nets + 1];
        let mut constraints = vec![Vec::<(usize, f64, &str)>::new(); nets + 1];
        for c in &circuit.components {
            let mut pins = [0; 5];
            for (p, id) in pins.iter_mut().zip(c.all_nodes()) {
                *p = nodes[&id];
            }
            let [a, b, u, v, nc] = pins;
            let value = c.parameter.value_si;
            let closed = c.definition == IdealSwitch && value == 1.;
            let branch = if closed
                || (dynamic && c.definition == Capacitor)
                || matches!(
                    c.definition,
                    VoltageSource | AcVoltage | Inductor | Vcvs | And | Or | Not | Nand | Nor | Xor
                ) {
                size += 1;
                size
            } else {
                0
            };
            nonlinear |= matches!(c.definition, Shockley | Npn | Pnp | Led | Diode);
            if closed
                || matches!(c.definition, VoltageSource | AcVoltage)
                || (!dynamic && c.definition == Inductor)
            {
                let drop = if c.definition == VoltageSource {
                    value
                } else {
                    0.
                };
                if a == b && drop != 0. {
                    return Err(Error::Short(c.name.clone()));
                }
                constraints[a].push((b, -drop, &c.name));
                constraints[b].push((a, drop, &c.name));
            }
            // A common-mode shift of an isolated group must leave all equations unchanged.
            let mut link = |i: usize, j: usize| {
                paths[i].push(j);
                paths[j].push(i);
            };
            match c.definition {
                CoilRelay => {
                    link(a, b);
                    link(u, v);
                    link(u, nc);
                }
                CurrentSource | Indicator => {}
                Capacitor if !dynamic => {}
                IdealSwitch if !closed => {}
                Vccs => link(u, v),
                Vcvs => {
                    link(a, b);
                    link(u, v);
                }
                Spdt | Potentiometer | Npn | Pnp => {
                    link(a, b);
                    link(a, u);
                }
                _ => link(a, b),
            }
            devices.push(Device {
                c,
                pins,
                branch,
                companion: None,
            });
        }
        // For each connected group of fixed voltage constraints, a cycle
        // leaves at least one branch current indeterminate even if KVL holds.
        let mut redundant = false;
        let mut potential = vec![None; nets + 1];
        for start in 0..=nets {
            if potential[start].is_some() {
                continue;
            }
            potential[start] = Some(0.);
            let mut vertices = 0;
            let mut degree = 0;
            let mut stack = vec![start];
            while let Some(i) = stack.pop() {
                vertices += 1;
                degree += constraints[i].len();
                for &(j, d, name) in &constraints[i] {
                    let p = potential[i].unwrap() + d;
                    if let Some(q) = potential[j] {
                        if (p - q).abs()
                            > 64. * f64::EPSILON * (p.abs() + q.abs() + d.abs()).max(1e-12)
                        {
                            return Err(Error::Conflict(name.into()));
                        }
                    } else {
                        potential[j] = Some(p);
                        stack.push(j);
                    }
                }
            }
            redundant |= degree / 2 >= vertices;
        }
        if redundant {
            return Err(Error::Singular);
        }
        let mut seen = vec![false; nets + 1];
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            if !seen[i] {
                seen[i] = true;
                stack.extend(&paths[i]);
            }
        }
        if let Some(n) = circuit.nodes.iter().find(|n| !seen[nodes[&n.id]]) {
            return Err(Error::Floating(n.name.clone()));
        }
        Ok(Self {
            control: None,
            nodes,
            devices,
            nets,
            size,
            nonlinear,
        })
    }
}
