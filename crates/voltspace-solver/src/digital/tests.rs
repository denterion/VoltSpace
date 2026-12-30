use super::*;
use Kind::*;
use logic::State;
#[test]
fn gates_tables_and_resolution() {
    for (name, expected) in [
        ("and", "0001"),
        ("or", "0111"),
        ("xor", "0110"),
        ("xnor", "1001"),
        ("nand", "1110"),
        ("nor", "1000"),
        ("not", "10"),
    ] {
        let rows = truth_table(&format!("vs.{name}")).unwrap();
        assert_eq!(
            rows.iter().map(|(_, y)| y[0].symbol()).collect::<String>(),
            expected
        );
    }
    assert_eq!(And.evaluate(&[Low, Z]).unwrap(), [Low]);
    assert_eq!(Or.evaluate(&[High, X]).unwrap(), [High]);
    assert_eq!(Mux.evaluate(&[Low, Low, Z]).unwrap(), [Low]);
    assert_eq!(Buffer.evaluate(&[X, Low]).unwrap(), [Z]);
    assert_eq!(resolve([Z, Z]), (Z, false));
    assert_eq!(resolve([Low, High, Z]), (X, true));
    assert_eq!(resolve([X, High]), (X, false));
    assert_eq!(resolve([Z, High]), (High, false));
    assert!(truth_table("vs.d-flipflop").is_none());
}
#[test]
fn routing_arithmetic_and_segments() {
    for i in 0..4 {
        let v = bits(i, 2);
        let y = Decoder.evaluate(&v).unwrap();
        assert_eq!(y, bits(1 << i, 4));
        assert_eq!(Encoder.evaluate(&y).unwrap(), [v[0], v[1], High]);
    }
    assert_eq!(Encoder.evaluate(&[High; 4]).unwrap(), [X, X, Low]);
    for i in 0..8 {
        let v = bits(i, 3);
        assert_eq!(
            Adder.evaluate(&v).unwrap(),
            bits(i.count_ones() as usize, 2)
        );
        let m = Mux.evaluate(&v).unwrap()[0];
        let k = i >> 2;
        assert_eq!(m, v[k]);
        assert_eq!(Demux.evaluate(&[m, v[2]]).unwrap()[k], m);
    }
    assert_eq!(Hex.evaluate(&bits(8, 4)).unwrap(), [High; 7]);
    assert_eq!(Hex.evaluate(&bits(0, 4)).unwrap(), bits(63, 7));
}
#[test]
fn storage_and_edges() {
    let mut rs = State::default();
    for (p, q) in [
        ([High, Low], High),
        ([Low, Low], High),
        ([Low, High], Low),
        ([High, High], X),
    ] {
        assert_eq!(rs.step(Rs, &p).unwrap()[0], q);
    }
    let mut d = State::default();
    for (p, q) in [
        ([Low, Low], X),
        ([High, High], High),
        ([Low, High], High),
        ([High, Low], High),
        ([Low, X], X),
    ] {
        assert_eq!(d.step(D, &p).unwrap()[0], q);
    }
    let mut t = State::default();
    t.step(T, &[High, High, Low]).unwrap();
    assert_eq!(t.step(T, &[High, Low, High]).unwrap(), [High, Low]);
    t.step(T, &[High, Low, Low]).unwrap();
    assert_eq!(t.step(T, &[High, Low, High]).unwrap(), [Low, High]);
    let mut jk = State::default();
    for (j, k, q) in [
        (High, Low, High),
        (High, High, Low),
        (Low, Low, Low),
        (High, High, High),
        (Low, High, Low),
    ] {
        jk.step(Jk, &[j, k, Low]).unwrap();
        assert_eq!(jk.step(Jk, &[j, k, High]).unwrap()[0], q);
    }
    let mut reg = State::default();
    reg.step(Register, &[High, Low, High, Low, Low]).unwrap();
    assert_eq!(
        reg.step(Register, &[High, Low, High, Low, High]).unwrap(),
        bits(5, 4)
    );
    let mut counter = State::default();
    counter.step(Counter, &[High, High, Low]).unwrap();
    for i in 1..=17 {
        assert_eq!(
            counter.step(Counter, &[Low, High, High]).unwrap(),
            bits(i % 16, 4)
        );
        counter.step(Counter, &[Low, High, Low]).unwrap();
    }
}
#[test]
fn ram_write_read_and_release() {
    let mut ram = State::default();
    let mut p = [High, Low, High, Low, Low, High, High, High, Low];
    assert_eq!(ram.step(Ram, &p).unwrap(), [X; 4]);
    p[8] = High;
    assert_eq!(ram.step(Ram, &p).unwrap(), bits(9, 4));
    p[6] = Low;
    p[0] = Low;
    assert_eq!(ram.step(Ram, &p).unwrap(), [X; 4]);
    p[0] = High;
    p[2] = Low;
    assert_eq!(ram.step(Ram, &p).unwrap(), bits(9, 4));
    p[7] = Low;
    assert_eq!(ram.step(Ram, &p).unwrap(), [Z; 4]);
}

#[test]
fn wide_gates_and_arithmetic_exhaustive() {
    for n in [3, 4] {
        for gate in ["and", "or", "xor", "nand", "nor", "xnor"] {
            let rows = truth_table(&format!("vs.{gate}{n}")).unwrap();
            assert_eq!(rows.len(), 1 << n);
            for (input, output) in rows {
                let ones = input.iter().filter(|&&b| b == High).count();
                let wanted = match gate {
                    "and" => ones == n,
                    "or" => ones > 0,
                    "nand" => ones < n,
                    "nor" => ones == 0,
                    "xor" => ones % 2 == 1,
                    _ => ones % 2 == 0,
                };
                assert_eq!(output, [if wanted { High } else { Low }]);
            }
        }
    }
    for v in 0..8 {
        let x = bits(v, 3);
        let (a, b, c) = ((v & 1) as i32, ((v >> 1) & 1) as i32, ((v >> 2) & 1) as i32);
        let sub = |y: Vec<Level>| i32::from(y[0] == High) - 2 * i32::from(y[1] == High);
        assert_eq!(sub(Subtractor.evaluate(&x).unwrap()), a - b - c);
        assert_eq!(sub(HalfSub.evaluate(&x[..2]).unwrap()), a - b);
        assert_eq!(
            HalfAdder.evaluate(&x[..2]).unwrap(),
            bits((a + b) as usize, 2)
        );
        assert_eq!(
            Majority.evaluate(&x).unwrap(),
            bits(usize::from(a + b + c >= 2), 1)
        );
        assert_eq!(
            Compare.evaluate(&x[..2]).unwrap(),
            bits(1usize << ((a - b + 1) as usize), 3)
        );
        assert_eq!(
            Implication.evaluate(&x[..2]).unwrap(),
            bits(usize::from(a <= b), 1)
        );
    }
    for v in 0..64 {
        let input = bits(v, 6);
        let selected = v >> 4;
        let value = Mux4.evaluate(&input).unwrap()[0];
        assert_eq!(value, input[selected]);
        assert_eq!(
            Demux4.evaluate(&[value, input[4], input[5]]).unwrap(),
            bits(usize::from(value == High) << selected, 4)
        );
    }
    assert_eq!(Majority.evaluate(&[Low, Z, Low]).unwrap(), [Low]);
    assert_eq!(OpenDrain.evaluate(&[Low]).unwrap(), [Z]);
    assert_eq!(OpenDrain.evaluate(&[High]).unwrap(), [Low]);
    assert_eq!(Repeater.evaluate(&[Z]).unwrap(), [X]);
}

#[test]
fn enabled_inverters_and_single_sided_outputs() {
    for (d, inv, drain, source) in [
        (Low, High, Low, High),
        (High, Low, Z, Z),
        (X, X, X, X),
        (Z, X, X, X),
    ] {
        assert_eq!(DrainBuffer.evaluate(&[d]).unwrap(), [drain]);
        assert_eq!(SourceNot.evaluate(&[d]).unwrap(), [source]);
        for (en, positive, negative) in [(Low, Z, inv), (High, inv, Z), (X, X, X), (Z, X, X)] {
            assert_eq!(TriNot.evaluate(&[d, en]).unwrap(), [positive]);
            assert_eq!(TriNotLow.evaluate(&[d, en]).unwrap(), [negative]);
        }
    }
}
#[test]
fn active_low_enable_and_open_source() {
    assert_eq!(OpenSource.evaluate(&[Low]).unwrap(), [Z]);
    assert_eq!(OpenSource.evaluate(&[High]).unwrap(), [High]);
    assert_eq!(OpenSource.evaluate(&[Z]).unwrap(), [X]);
    for bit in [High, Low, X, Z] {
        assert_eq!(BufferLow.evaluate(&[bit, High]).unwrap(), [Z]);
        assert_eq!(
            BufferLow.evaluate(&[bit, Low]).unwrap(),
            [if bit == Z { X } else { bit }]
        );
    }
}
