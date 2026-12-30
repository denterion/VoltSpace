use super::Level::{self, *};
use voltspace_core::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Majority,
    HalfAdder,
    HalfSub,
    Subtractor,
    Compare,
    Implication,
    Repeater,
    OpenDrain,
    PullUp,
    PullDown,
    OpenSource,
    TriNot,
    TriNotLow,
    DrainBuffer,
    SourceNot,
    BufferLow,
    Mux4,
    Demux4,
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    Xnor,
    Mux,
    Demux,
    Decoder,
    Encoder,
    Adder,
    Buffer,
    Hex,
    Rs,
    D,
    Jk,
    T,
    Register,
    Counter,
    Ram,
    Clock,
    Input,
    Indicator,
    Segments,
}
use Kind::*;
/// Inputs and outputs are ordered by function. The schematic terminal order may differ.
pub fn layout(id: &str) -> Option<(Kind, &'static str, &'static str)> {
    Some(match id {
        "vs.majority" => (Majority, "A B C", "Y"),
        "vs.half-adder" => (HalfAdder, "A B", "SUM COUT"),
        "vs.half-sub" => (HalfSub, "A B", "DIFF BOR"),
        "vs.subtractor" => (Subtractor, "A B BIN", "DIFF BOR"),
        "vs.compare" => (Compare, "A B", "LT EQ GT"),
        "vs.implication" => (Implication, "A B", "Y"),
        "vs.buffer" => (Repeater, "A", "Y"),
        "vs.pull-up" => (PullUp, "", "Y"),
        "vs.pull-down" => (PullDown, "", "Y"),
        "vs.open-source" => (OpenSource, "A", "Y"),
        "vs.tristate-not" => (TriNot, "D EN", "Y"),
        "vs.tristate-not-low" => (TriNotLow, "D EN_N", "Y"),
        "vs.open-drain-buffer" => (DrainBuffer, "A", "Y"),
        "vs.open-source-not" => (SourceNot, "A", "Y"),
        "vs.tristate-low" => (BufferLow, "D EN_N", "Y"),
        "vs.open-drain" => (OpenDrain, "A", "Y"),
        "vs.mux4" => (Mux4, "D0 D1 D2 D3 S0 S1", "Y"),
        "vs.demux4" => (Demux4, "D S0 S1", "Y0 Y1 Y2 Y3"),
        "vs.and3" => (And, "A B C", "Y"),
        "vs.and4" => (And, "A B C D", "Y"),
        "vs.or3" => (Or, "A B C", "Y"),
        "vs.or4" => (Or, "A B C D", "Y"),
        "vs.xor3" => (Xor, "A B C", "Y"),
        "vs.xor4" => (Xor, "A B C D", "Y"),
        "vs.nand3" => (Nand, "A B C", "Y"),
        "vs.nand4" => (Nand, "A B C D", "Y"),
        "vs.nor3" => (Nor, "A B C", "Y"),
        "vs.nor4" => (Nor, "A B C D", "Y"),
        "vs.xnor3" => (Xnor, "A B C", "Y"),
        "vs.xnor4" => (Xnor, "A B C D", "Y"),
        "vs.and" => (And, "A B", "Y"),
        "vs.or" => (Or, "A B", "Y"),
        "vs.not" => (Not, "A", "Y"),
        "vs.nand" => (Nand, "A B", "Y"),
        "vs.nor" => (Nor, "A B", "Y"),
        "vs.xor" => (Xor, "A B", "Y"),
        "vs.xnor" => (Xnor, "A B", "Y"),
        "vs.mux" => (Mux, "A B S", "Y"),
        "vs.demux" => (Demux, "D S", "Y0 Y1"),
        "vs.decoder" => (Decoder, "A0 A1", "Y0 Y1 Y2 Y3"),
        "vs.encoder" => (Encoder, "I0 I1 I2 I3", "Y0 Y1 VALID"),
        "vs.adder" => (Adder, "A B CIN", "SUM COUT"),
        "vs.tristate" => (Buffer, "D EN", "Y"),
        "vs.hex" => (Hex, "D0 D1 D2 D3", "A B C D E F G"),
        "vs.rs-latch" => (Rs, "S R", "Q /Q"),
        "vs.d-flipflop" => (D, "D CLK", "Q /Q"),
        "vs.jk-flipflop" => (Jk, "J K CLK", "Q /Q"),
        "vs.t-flipflop" => (T, "T RST CLK", "Q /Q"),
        "vs.register" => (Register, "D0 D1 D2 D3 CLK", "Q0 Q1 Q2 Q3"),
        "vs.counter" => (Counter, "RST EN CLK", "Q0 Q1 Q2 Q3"),
        "vs.ram" => (Ram, "A0 A1 D0 D1 D2 D3 WE OE CLK", "Q0 Q1 Q2 Q3"),
        "vs.clock" => (Clock, "", "Y"),
        "vs.logic-input" => (Input, "", "Y"),
        "vs.logic-indicator" => (Indicator, "IN", ""),
        "vs.seven-segment" => (Segments, "A B C D E F G DP", ""),
        _ => return None,
    })
}
impl Level {
    pub fn symbol(self) -> char {
        match self {
            Low => '0',
            High => '1',
            X => 'X',
            Z => 'Z',
        }
    }
    fn invert(self) -> Self {
        match self {
            Low => High,
            High => Low,
            _ => X,
        }
    }
    fn bit(self) -> Self {
        if self == Z { X } else { self }
    }
    fn and(self, r: Self) -> Self {
        match (self, r) {
            (Low, _) | (_, Low) => Low,
            (High, High) => High,
            _ => X,
        }
    }
    fn or(self, r: Self) -> Self {
        self.invert().and(r.invert()).invert()
    }
    fn xor(self, r: Self) -> Self {
        match self {
            Low => r.bit(),
            High => r.invert(),
            _ => X,
        }
    }
}
fn mux(a: Level, b: Level, s: Level) -> Level {
    match s {
        Low => a,
        High => b,
        _ if a == b => a,
        _ => X,
    }
}
fn number(bits: &[Level]) -> Option<usize> {
    bits.iter().enumerate().try_fold(0, |n, (i, b)| match b {
        Low => Some(n),
        High => Some(n | (1 << i)),
        _ => None,
    })
}
pub fn bits(n: usize, width: usize) -> Vec<Level> {
    (0..width)
        .map(|i| {
            if i < usize::BITS as usize && n & (1 << i) != 0 {
                High
            } else {
                Low
            }
        })
        .collect()
}
/// Binary rows, least significant column first. Stateful devices have no static table.
pub type Row = (Vec<Level>, Vec<Level>);
pub fn truth_table(id: &str) -> Option<Vec<Row>> {
    let (kind, pins, _) = layout(id)?;
    let width = pins.split_whitespace().count();
    let mut rows = vec![];
    for i in 0..1 << width {
        let input = bits(i, width);
        let y = kind.evaluate(&input).ok()?;
        rows.push((input, y));
    }
    Some(rows)
}
impl Kind {
    pub fn evaluate(self, p: &[Level]) -> Result<Vec<Level>> {
        let invalid = || Error::Invalid("combinational inputs");
        let y = match (self, p) {
            (Not, [a]) => vec![a.invert()],
            (Repeater, [a]) => vec![a.bit()],
            (Implication, [a, b]) => vec![a.invert().or(*b)],
            (OpenSource, [a]) => vec![mux(Z, High, *a)],
            (TriNot, [d, en]) => vec![mux(Z, d.invert(), *en)],
            (TriNotLow, [d, en]) => vec![mux(d.invert(), Z, *en)],
            (DrainBuffer, [a]) => vec![mux(Low, Z, *a)],
            (SourceNot, [a]) => vec![mux(High, Z, *a)],
            (BufferLow, [d, en]) => vec![mux(d.bit(), Z, *en)],
            (OpenDrain, [a]) => vec![mux(Z, Low, *a)],
            (HalfAdder, [a, b]) => vec![a.xor(*b), a.and(*b)],
            (HalfSub, [a, b]) => vec![a.xor(*b), a.invert().and(*b)],
            (Subtractor, [a, b, c]) => {
                vec![a.xor(*b).xor(*c), a.invert().and(b.or(*c)).or(b.and(*c))]
            }
            (Compare, [a, b]) => vec![a.invert().and(*b), a.xor(*b).invert(), a.and(b.invert())],
            (Majority, [a, b, c]) => vec![a.and(*b).or(a.and(*c)).or(b.and(*c))],
            (Mux4, [a, b, c, d, s0, s1]) => vec![mux(
                mux(a.bit(), b.bit(), *s0),
                mux(c.bit(), d.bit(), *s0),
                *s1,
            )],
            (Demux4, [d, s0, s1]) => Decoder
                .evaluate(&[*s0, *s1])?
                .into_iter()
                .map(|en| d.and(en))
                .collect(),
            (And | Or | Nand | Nor | Xor | Xnor, [a, b, tail @ ..]) if tail.len() <= 2 => {
                let combine = match self {
                    And | Nand => Level::and,
                    Or | Nor => Level::or,
                    _ => Level::xor,
                };
                let y = tail.iter().copied().fold(combine(*a, *b), combine);
                vec![if matches!(self, Nand | Nor | Xnor) {
                    y.invert()
                } else {
                    y
                }]
            }
            (Mux, [a, b, s]) => vec![mux(a.bit(), b.bit(), *s)],
            (Demux, [d, s]) => vec![d.and(s.invert()), d.and(*s)],
            (Decoder, [a, b]) => vec![
                a.invert().and(b.invert()),
                a.and(b.invert()),
                a.invert().and(*b),
                a.and(*b),
            ],
            (Encoder, [_, _, _, _]) => match number(p) {
                Some(n) if n.is_power_of_two() => {
                    let mut v = bits(n.trailing_zeros() as usize, 2);
                    v.push(High);
                    v
                }
                Some(_) => vec![X, X, Low],
                None => vec![X; 3],
            },
            (Adder, [a, b, c]) => vec![a.xor(*b).xor(*c), a.and(*b).or(a.and(*c)).or(b.and(*c))],
            (Buffer, [d, en]) => vec![mux(Z, d.bit(), *en)],
            (Hex, [_, _, _, _]) => number(p).map_or_else(
                || vec![X; 7],
                |n| {
                    bits(
                        [
                            0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f, 0x77, 0x7c,
                            0x39, 0x5e, 0x79, 0x71,
                        ][n],
                        7,
                    )
                },
            ),
            _ => return Err(invalid()),
        };
        Ok(y)
    }
}
pub(super) struct State {
    clock: Level,
    q: [Level; 4],
    words: [[Level; 4]; 4],
}
impl Default for State {
    fn default() -> Self {
        Self {
            clock: X,
            q: [X; 4],
            words: [[X; 4]; 4],
        }
    }
}
impl State {
    pub fn step(&mut self, kind: Kind, p: &[Level]) -> Result<Vec<Level>> {
        if !matches!(kind, Rs | D | T | Jk | Register | Counter | Ram) {
            return kind.evaluate(p);
        }
        let clk = p[p.len() - 1].bit();
        // An ambiguous edge merges the hold and rising-edge outcomes.
        let edge = match (self.clock, clk) {
            (Low, High) => High,
            (Low, X) | (X, High) => X,
            _ => Low,
        };
        self.clock = clk;
        let q = self.q[0];
        let next = match kind {
            Rs => match (p[0], p[1]) {
                (High, Low) => High,
                (Low, High) => Low,
                (Low, Low) => q,
                _ => X,
            },
            D => mux(q, p[0].bit(), edge),
            T => mux(mux(q, q.xor(p[0]), edge), Low, p[1]),
            Jk => mux(q, mux(p[0].bit(), p[1].invert(), q), edge),
            Register => {
                for (v, d) in self.q.iter_mut().zip(p) {
                    *v = mux(*v, d.bit(), edge);
                }
                return Ok(self.q.to_vec());
            }
            Counter => {
                let mut carry = p[1].and(edge);
                for v in &mut self.q {
                    let old = *v;
                    *v = mux(old.xor(carry), Low, p[0]);
                    carry = carry.and(old);
                }
                return Ok(self.q.to_vec());
            }
            Ram => {
                let address = number(&p[..2]);
                let write = edge.and(p[6]);
                for (n, word) in self.words.iter_mut().enumerate() {
                    let select = address.map_or(X, |a| if a == n { High } else { Low });
                    for (v, d) in word.iter_mut().zip(&p[2..6]) {
                        *v = mux(*v, d.bit(), write.and(select));
                    }
                }
                let data = address.map_or([X; 4], |a| self.words[a]);
                return Ok(data.map(|v| mux(Z, v, p[7])).to_vec());
            }
            _ => unreachable!(),
        };
        self.q[0] = next;
        Ok(vec![next, next.invert()])
    }
}
