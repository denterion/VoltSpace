//! Restricted .kicad_pcb geometry overlay. No evaluation, includes or external resources.
use super::{board::*, *};
const BAD: Error = Error::Invalid("KiCad PCB syntax or unsupported geometry");
#[derive(Default)]
struct Expr {
    words: Vec<String>,
    children: Vec<Self>,
}
impl Expr {
    fn parse(s: &mut &str, depth: u8) -> Result<Self> {
        if depth > 40 {
            return Err(BAD);
        }
        *s = s.strip_prefix('(').ok_or(BAD)?;
        let mut item = Self::default();
        loop {
            *s = s.trim_start();
            match s.chars().next().ok_or(BAD)? {
                ')' => {
                    *s = &s[1..];
                    return Ok(item);
                }
                '(' => item.children.push(Self::parse(s, depth + 1)?),
                '"' => {
                    let mut value = String::new();
                    *s = &s[1..];
                    loop {
                        let ch = s.chars().next().ok_or(BAD)?;
                        *s = &s[ch.len_utf8()..];
                        match ch {
                            '"' => break,
                            '\\' => {
                                let c = s.chars().next().ok_or(BAD)?;
                                value.push(c);
                                *s = &s[c.len_utf8()..]
                            }
                            _ => value.push(ch),
                        }
                    }
                    item.words.push(value)
                }
                _ => {
                    let n = s
                        .find(|c: char| c.is_whitespace() || c == '(' || c == ')')
                        .ok_or(BAD)?;
                    item.words.push(s[..n].into());
                    *s = &s[n..]
                }
            }
        }
    }
    fn key(&self) -> &str {
        self.words.first().map_or("", String::as_str)
    }
    fn word(&self, i: usize) -> Result<&str> {
        self.words.get(i).map(String::as_str).ok_or(BAD)
    }
    fn one(&self, k: &str) -> Result<&Self> {
        let mut list = self.children.iter().filter(|x| x.key() == k);
        let v = list.next().ok_or(BAD)?;
        if list.next().is_some() {
            return Err(BAD);
        }
        Ok(v)
    }
    fn mm(&self, i: usize) -> Result<i32> {
        let n = self.word(i)?.parse::<f64>().map_err(|_| BAD)? * 100.;
        if n.abs() <= 1e7 && (n.round() - n).abs() < 1e-6 {
            Ok(n.round() as i32)
        } else {
            Err(BAD)
        }
    }
    fn xy(&self, k: &str) -> Result<Point> {
        let a = self.one(k)?;
        Ok([a.mm(1)?, a.mm(2)?])
    }
    fn pad(&self, at: Point) -> Result<Pad> {
        let drill = self.one("drill")?;
        if drill.words.len() != 2 || !drill.children.is_empty() {
            return Err(BAD);
        }
        Ok(Pad {
            at,
            diameter: self.one("size")?.mm(1)?,
            drill: drill.mm(1)?,
        })
    }
}
pub fn load(path: &Path, p: &Project) -> Result<Board> {
    import(&read(path)?, p)
}
pub fn import(mut s: &str, p: &Project) -> Result<Board> {
    if s.len() > 1_048_576 {
        return Err(Error::Limit("KiCad PCB"));
    }
    s = s.trim_start();
    let file = Expr::parse(&mut s, 0)?;
    if !s.trim().is_empty() || file.key() != "kicad_pcb" {
        return Err(BAD);
    }
    let outline = file.one("gr_rect")?;
    if outline.one("layer")?.word(1)? != "Edge.Cuts" {
        return Err(BAD);
    }
    let [x, y] = outline.xy("start")?;
    let relative = |[u, v]: Point| [u - x, v - y];
    let mut b = Board::new(Kind::Pcb);
    b.size = relative(outline.xy("end")?);
    for e in &file.children {
        match e.key() {
            "version" | "generator" | "generator_version" | "general" | "paper" | "title_block"
            | "setup" | "net" | "gr_rect" | "uuid" | "embedded_fonts" => (),
            "layers" => {
                for l in &e.children {
                    let n = l.word(1)?;
                    if n.ends_with(".Cu") && !matches!(n, "F.Cu" | "B.Cu") {
                        return Err(BAD);
                    }
                }
            }
            "via" => {
                let l = e.one("layers")?;
                if e.words.len() != 1 || l.word(1)? != "F.Cu" || l.word(2)? != "B.Cu" {
                    return Err(BAD);
                }
                b.vias.push(e.pad(relative(e.xy("at")?))?)
            }
            "segment" => b.tracks.push(Track {
                a: relative(e.xy("start")?),
                b: relative(e.xy("end")?),
                width: e.one("width")?.mm(1)?,
                back: match e.one("layer")?.word(1)? {
                    "F.Cu" => false,
                    "B.Cu" => true,
                    _ => return Err(BAD),
                },
            }),
            "footprint" => {
                if e.one("layer")?.word(1)? != "F.Cu"
                    || e.children.iter().any(|v| v.key() == "zone")
                    || e.children.iter().any(|v| {
                        matches!(
                            v.key(),
                            "fp_arc"
                                | "fp_rect"
                                | "fp_line"
                                | "fp_poly"
                                | "fp_circle"
                                | "fp_text"
                                | "fp_text_box"
                        ) && v.children.iter().any(|l| {
                            l.key() == "layer"
                                && l.word(1)
                                    .is_ok_and(|k| k == "Edge.Cuts" || k.ends_with(".Cu"))
                        })
                    })
                {
                    return Err(BAD);
                }
                let name = e
                    .children
                    .iter()
                    .find(|f| {
                        matches!(f.key(), "property" | "fp_text")
                            && f.word(1).is_ok_and(|n| n.eq_ignore_ascii_case("Reference"))
                    })
                    .ok_or(BAD)?
                    .word(2)?;
                let d = p
                    .circuit
                    .components
                    .iter()
                    .find(|d| d.name == name)
                    .ok_or_else(|| Error::Unsupported(name.into()))?;
                let [u, v] = relative(e.xy("at")?);
                let at = e.one("at")?;
                let angle = if at.words.len() == 3 {
                    0
                } else {
                    at.mm(3)?.rem_euclid(36000)
                };
                let mut pads = vec![None; d.terminals.len()];
                for pad in e.children.iter().filter(|a| a.key() == "pad") {
                    let size = pad.xy("size")?;
                    if pad.word(2)? != "thru_hole"
                        || pad.word(3)? != "circle"
                        || pad.children.iter().any(|v| {
                            matches!(v.key(), "padstack" | "primitives" | "remove_unused_layers")
                                && v.word(1).ok() != Some("no")
                        })
                        || size[0] != size[1]
                        || pad.one("layers")?.word(1)? != "*.Cu"
                    {
                        return Err(BAD);
                    }
                    let i = pad
                        .word(1)?
                        .parse::<usize>()
                        .map_err(|_| BAD)?
                        .checked_sub(1)
                        .ok_or(BAD)?;
                    let [a, b] = pad.xy("at")?;
                    let pos = match angle {
                        0 => [u + a, v + b],
                        9000 => [u + b, v - a],
                        18000 => [u - a, v - b],
                        27000 => [u - b, v + a],
                        _ => return Err(BAD),
                    };
                    if pads.get_mut(i).ok_or(BAD)?.replace(pad.pad(pos)?).is_some() {
                        return Err(BAD);
                    }
                }
                if b.parts
                    .insert(d.id, pads.into_iter().collect::<Option<_>>().ok_or(BAD)?)
                    .is_some()
                {
                    return Err(BAD);
                }
            }
            _ => return Err(Error::Unsupported(e.key().into())),
        }
    }
    b.validate(&p.circuit)?;
    Ok(b)
}
