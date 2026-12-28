use super::*;
use std::{io::Read, path::Path};
use voltspace_circuit::ElectricalNode;
use voltspace_components::{builtins, instantiate};
const MAX: usize = 262144;

pub fn load(path: &Path) -> Result<(Circuit, SimulationConfig)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > MAX as u64 {
        return Err(Error::Invalid("SPICE file type or size"));
    }
    let mut text = String::new();
    std::fs::File::open(path)?
        .take(MAX as u64 + 1)
        .read_to_string(&mut text)?;
    import(&text)
}
fn number(s: &str) -> Result<f64> {
    let (a, b) = s.split_at(s.trim_end_matches(|c: char| c.is_ascii_alphabetic()).len());
    let k = match b {
        "" => 1.,
        "t" => 1e12,
        "g" => 1e9,
        "meg" => 1e6,
        "k" => 1e3,
        "m" => 1e-3,
        "u" => 1e-6,
        "n" => 1e-9,
        "p" => 1e-12,
        "f" => 1e-15,
        _ => return Err(Error::Invalid("SPICE suffix")),
    };
    let v = a
        .parse::<f64>()
        .map_err(|_| Error::Invalid("SPICE value"))?
        * k;
    if !v.is_finite() {
        return Err(Error::Numerical);
    }
    Ok(v)
}
fn model(row: &str) -> Result<(String, String, f64)> {
    // Check delimiters before tokenization can erase malformed syntax.
    let bad = Error::Invalid(".model delimiters");
    if let Some((head, body)) = row.split_once('(') {
        let body = body
            .strip_suffix(')')
            .ok_or(Error::Invalid(".model closing parenthesis"))?;
        if head.contains(')') || head.split_whitespace().count() != 3 || body.contains(['(', ')']) {
            return Err(bad);
        }
    } else if row.contains(')') {
        return Err(bad);
    }
    if row
        .split('=')
        .skip(1)
        .any(|s| s.trim_start().is_empty() || s.trim_start().starts_with([',', ')']))
    {
        return Err(bad);
    }
    let clean = row.replace(['(', ')', ',', '='], " ");
    let args: Vec<_> = clean.split_whitespace().collect();
    if args.len() < 3 || args.len().is_multiple_of(2) {
        return Err(Error::Invalid(".model syntax"));
    }
    let mut fields = BTreeMap::new();
    for pair in args[3..].as_chunks::<2>().0 {
        if fields.insert(pair[0], number(pair[1])?).is_some() {
            return Err(Error::Invalid("duplicate .model field"));
        }
    }
    let is = fields
        .remove("is")
        .unwrap_or(if args[2] == "d" { 1e-14 } else { 1e-16 });
    let (key, value) = match args[2] {
        "d" if is > 0. && fields.remove("n").unwrap_or(1.) == 1. => {
            ("diode", VT * (1e-3 / is).ln_1p())
        }
        kind @ ("npn" | "pnp") if is == 1e-14 && fields.remove("br").unwrap_or(1.) == 1. => {
            (kind, fields.remove("bf").unwrap_or(100.))
        }
        _ => return Err(Error::Unsupported("SPICE .model parameters".into())),
    };
    if !fields.is_empty() {
        return Err(Error::Unsupported("extra .model fields".into()));
    }
    Ok((args[1].into(), key.into(), value))
}
/// Standard title line, strict element subset, mandatory .end.
pub fn import(text: &str) -> Result<(Circuit, SimulationConfig)> {
    if text.len() > MAX {
        return Err(Error::Limit("SPICE input"));
    }
    let text = text.to_ascii_lowercase();
    let mut rows = vec![];
    let mut models = BTreeMap::new();
    let mut end = false;
    for (i, line) in text.lines().enumerate().skip(1) {
        let s = line.trim();
        if s.is_empty() || s.starts_with('*') {
            continue;
        }
        if end || s.len() > 1024 || !s.is_ascii() {
            return Err(Error::Spice(format!("invalid line {}", i + 1)));
        }
        match s.split_whitespace().next().unwrap() {
            ".model" => {
                let (name, key, v) = model(s)?;
                if models.insert(name, (key, v)).is_some() {
                    return Err(Error::Invalid("duplicate .model"));
                }
            }
            ".op" if s == ".op" => {}
            ".end" if s == ".end" => end = true,
            _ if s.starts_with('.') => {
                return Err(Error::Spice(format!(
                    "unsupported directive on line {}",
                    i + 1
                )));
            }
            _ => rows.push((i + 1, s)),
        }
    }
    if !end || rows.is_empty() || rows.len() > 256 {
        return Err(Error::Invalid("SPICE title, .end or element count"));
    }
    let mut c = Circuit {
        nodes: vec![],
        components: vec![],
        wires: vec![],
    };
    let mut ids = BTreeMap::new();
    for (i, line) in rows {
        let bad = || Error::Spice(format!("unsupported element or syntax on line {i}"));
        let t: Vec<_> = line.split_whitespace().collect();
        let kind = t[0].as_bytes()[0];
        let count = match kind {
            b'e' | b'g' => 4,
            b'q' => 3,
            _ => 2,
        };
        let tail = t.get(count + 1..).ok_or_else(bad)?;
        let (key, v) = match (kind, tail) {
            (b'd' | b'q', [name]) => {
                let (key, v) = models.get(*name).ok_or_else(bad)?;
                if (kind == b'd') != (key == "diode") {
                    return Err(bad());
                }
                (key.as_str(), *v)
            }
            (b'v' | b'i', ["dc", v]) => (
                if kind == b'v' {
                    "dc-voltage"
                } else {
                    "dc-current"
                },
                number(v)?,
            ),
            (_, [v]) => (
                match kind {
                    b'r' => "resistor",
                    b'c' => "capacitor",
                    b'l' => "inductor",
                    b'v' => "dc-voltage",
                    b'i' => "dc-current",
                    b'e' => "vcvs",
                    b'g' => "vccs",
                    _ => return Err(bad()),
                },
                number(v)?,
            ),
            _ => return Err(bad()),
        };
        let mut pins = vec![];
        for &node in &t[1..=count] {
            if node.len() > 64 || !node.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err(bad());
            }
            let id = *ids.entry(node).or_insert_with(|| {
                let id = Id::new_v4();
                c.nodes.push(ElectricalNode {
                    id,
                    name: format!("N{}", c.nodes.len()),
                });
                id
            });
            pins.push(id);
        }
        if kind == b'q' {
            pins.swap(1, 2);
        }
        let spec = builtins()
            .iter()
            .find(|s| s.id.strip_prefix("vs.") == Some(key))
            .ok_or_else(bad)?;
        let mut part = instantiate(spec, t[0].to_ascii_uppercase(), pins);
        part.parameter.value_si = v;
        c.components.push(part);
    }
    let cfg = SimulationConfig {
        ground: *ids.get("0").ok_or(Error::MissingGround)?,
        relative_tolerance: 1e-9,
    };
    c.validate(cfg)?;
    Ok((c, cfg))
}
