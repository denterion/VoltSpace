use super::*;
use std::{
    fs,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};
use voltspace_solver::{
    ac::Phasor,
    analysis::{Control, Trace, validate},
    transient::Method,
};

pub struct NgspiceBackend {
    executable: PathBuf,
}
struct Job(PathBuf);
impl Drop for Job {
    fn drop(&mut self) {
        for name in ["job.cir", "result.dat", "errors.log"] {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
const MAX: u64 = 2_097_152;
impl NgspiceBackend {
    /// Set only from trusted application configuration. Never use a path from a netlist.
    pub fn new(executable: PathBuf) -> Result<Self> {
        if !executable.is_absolute() || !executable.is_file() {
            return Err(Error::Invalid("absolute ngspice executable path"));
        }
        Ok(Self {
            executable: executable.canonicalize()?,
        })
    }
    fn execute(&self, deck: String, complex: bool, control: &Control) -> Result<Trace> {
        control.check()?;
        let path = std::env::temp_dir().join(format!("voltspace-{}", Id::new_v4()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&path)?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&path)?;
        let job = Job(path);
        fs::write(job.0.join("job.cir"), deck)?;
        let output = job.0.join("result.dat");
        let errors = job.0.join("errors.log");
        let mut cmd = Command::new(&self.executable);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .current_dir(&job.0)
            .args(["-n", "-b", "job.cir"])
            .env("HOME", &job.0)
            .env("SPICE_ASCIIRAWFILE", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(fs::File::create_new(&errors)?)
            .spawn()?;
        let status = loop {
            let check = control.check().and_then(|_| {
                if [&output, &errors]
                    .iter()
                    .any(|p| p.metadata().is_ok_and(|m| m.len() > MAX))
                {
                    return Err(Error::Limit("ngspice output"));
                }
                Ok(child.try_wait()?)
            });
            match check {
                Ok(Some(status)) => break status,
                Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e);
                }
            }
        };
        control.check()?;
        let mut log = String::new();
        fs::File::open(errors)?
            .take(8192)
            .read_to_string(&mut log)?;
        if !status.success()
            || !output.is_file()
            || log.to_lowercase().contains("error")
            || log.contains("aborted")
            || log.to_lowercase().contains("singular matrix")
        {
            return Err(Error::Spice(format!("ngspice {status}: {log}")));
        }
        let mut text = String::new();
        fs::File::open(output)?
            .take(MAX + 1)
            .read_to_string(&mut text)?;
        if text.is_empty() || text.len() as u64 > MAX {
            return Err(Error::Limit("empty or oversized ngspice output"));
        }
        let mut trace = vec![];
        for line in text.lines() {
            let v: Vec<_> = line
                .split_whitespace()
                .map(str::parse::<f64>)
                .collect::<std::result::Result<_, _>>()
                .map_err(|_| Error::Invalid("ngspice data"))?;
            if v.len() != if complex { 3 } else { 2 } || v.iter().any(|x| !x.is_finite()) {
                return Err(Error::Invalid("ngspice data"));
            }
            trace.push((v[0], Phasor::new(v[1], if complex { v[2] } else { 0. })));
        }
        if trace.is_empty() {
            return Err(Error::Invalid("empty trace"));
        }
        Ok(trace)
    }
}
impl SimulationBackend for NgspiceBackend {
    fn run(
        &self,
        c: &Circuit,
        cfg: SimulationConfig,
        probe: [Id; 2],
        request: &Analysis,
        control: &Control,
    ) -> Result<Trace> {
        control.check()?;
        validate(c, cfg, probe, request)?;
        let mut copy = c.clone();
        let single = [0.];
        let axis = match request {
            Analysis::Ac { frequencies, .. } => frequencies.as_slice(),
            Analysis::DcSweep { values, .. } | Analysis::ParameterSweep { values, .. } => {
                values.as_slice()
            }
            _ => &single,
        };
        if axis.len() > 256 {
            return Err(Error::Limit("ngspice: 256 points"));
        }
        let mut out = vec![];
        for &x in axis {
            control.check()?;
            if let Analysis::DcSweep {
                source: component, ..
            }
            | Analysis::ParameterSweep { component, .. } = request
            {
                copy.components
                    .iter_mut()
                    .find(|d| d.id == *component)
                    .unwrap()
                    .parameter
                    .value_si = x;
            }
            let (mut text, names) = deck(&copy, cfg, request)?;
            let [a, b] = probe.map(|id| names[&id]);
            let expr = match (a, b) {
                (0, 0) => {
                    // Ground has no ngspice vector. Subtract the same solved vector
                    // to preserve its time/frequency axis and still detect failed solves.
                    let node = names
                        .values()
                        .copied()
                        .find(|&n| n != 0)
                        .ok_or(Error::Invalid("no non-ground node"))?;
                    format!("v({node})-v({node})")
                }
                (0, _) => format!("-v({b})"),
                (_, 0) => format!("v({a})"),
                _ => format!("v({a})-v({b})"),
            };
            let command = match request {
                Analysis::Ac { .. } => format!("ac lin 1 {x:e} {x:e}"),
                Analysis::Transient(t) => {
                    if !t.events.is_empty() {
                        return Err(Error::Unsupported("ngspice switch events".into()));
                    }
                    if t.stop / t.max_step > 20000. {
                        return Err(Error::Limit("ngspice steps"));
                    }
                    let method = match t.method {
                        Method::BackwardEuler => "gear maxord=1",
                        Method::Trapezoidal => "trap",
                    };
                    writeln!(text, ".options method={method} reltol={:e}", t.tolerance).unwrap();
                    let uic = if t.initial.is_some() { " uic" } else { "" };
                    format!("tran {0:e} {1:e} 0 {0:e}{uic}", t.max_step, t.stop)
                }
                _ => "op".into(),
            };
            write!(text,".control\nset numdgt=16\n{command}\nlet measured = {expr}\nwrdata result.dat measured\nquit\n.endc\n.end\n").unwrap();
            let data = self.execute(text, matches!(request, Analysis::Ac { .. }), control)?;
            if let Analysis::Transient(t) = request {
                if (data.last().unwrap().0 - t.stop).abs() > 1e-8 * t.stop
                    || data.windows(2).any(|p| p[1].0 <= p[0].0)
                {
                    return Err(Error::Invalid("incomplete ngspice transient"));
                }
                return Ok(data);
            }
            if data.len() != 1 {
                return Err(Error::Invalid("ngspice point count"));
            }
            out.push((x, data[0].1));
        }
        Ok(out)
    }
}
