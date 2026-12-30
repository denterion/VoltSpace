//! Typesetting for built-in equations. Never evaluate text from project files.
//! Only known quotients get stacked, so units, paths and unknown notation survive.
use super::*;

// Longer expressions take priority over their inner terms.
const QUOTIENTS: &[(&str, &str, &str)] = &[
    ("Thigh/T", "Thigh", "T"),
    ("max(|U|)/Urms", "max(|U|)", "Urms"),
    ("Urms/1V", "Urms", "1 V"),
    ("U / Rin", "U", "Rin"),
    ("U / Itest", "U", "Itest"),
    (
        "(E1/R1 + E2/R2)/(1/R1 + 1/R2 + 1/R3)",
        "E1/R1 + E2/R2",
        "1/R1 + 1/R2 + 1/R3",
    ),
    ("I² (dL/dx)/2", "I² · dL/dx", "2"),
    ("Ke Kt / (3 R)", "Ke · Kt", "3 · R"),
    ("Kt I / B", "Kt · I", "B"),
    ("Un² / 1.8 W", "Un²", "1.8 W"),
    ("Un / 0.8 A", "Un", "0.8 A"),
    ("max(0,U−Vf)/10", "max(0, U − Vf)", "10"),
    ("max(0,U−Vf)/R", "max(0, U − Vf)", "R"),
    ("E R2/(R1+R2)", "E · R2", "R1 + R2"),
    ("1/(2π√(LC))", "1", "2π√(LC)"),
    ("1/(ωC)", "1", "ωC"),
    ("1/(ωL)", "1", "ωL"),
    ("1/(LC)", "1", "LC"),
    ("R/(2L)", "R", "2L"),
    ("1/298.15", "1", "298.15"),
    ("dU/dt", "dU", "dt"),
    ("dI/dt", "dI", "dt"),
    ("dL/dx", "dL", "dx"),
    ("E/Eref", "E", "Eref"),
    ("Ud/Vt", "Ud", "Vt"),
    ("U/VT", "U", "VT"),
    ("Up/Us", "Up", "Us"),
    ("Np/Ns", "Np", "Ns"),
    ("L1/n²", "L1", "n²"),
    ("E1/R1", "E1", "R1"),
    ("E2/R2", "E2", "R2"),
    ("1/R1", "1", "R1"),
    ("1/R2", "1", "R2"),
    ("1/R3", "1", "R3"),
    ("E/R1", "E", "R1"),
    ("t/RC", "t", "RC"),
    ("tR/L", "tR", "L"),
    ("1/f", "1", "f"),
    ("1/T", "1", "T"),
    ("1/R", "1", "R"),
    ("U/R", "U", "R"),
    ("L/R", "L", "R"),
    ("E/R", "E", "R"),
    ("L/C", "L", "C"),
];
fn pretty(s: &str) -> String {
    let input = s.replace("1e-10", "10⁻¹⁰").replace(" * ", " · ");
    let mut text = String::new();
    let mut index = false;
    for ch in input.chars() {
        if index && ch.is_ascii_digit() {
            text.push(
                ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][ch as usize - '0' as usize],
            );
        } else {
            index = matches!(ch, 'R' | 'L' | 'U' | 'E' | 'I' | 'V' | 'f');
            text.push(ch);
        }
    }
    text
}
enum Part<'a> {
    Text(&'a str),
    Fraction(&'static str, &'static str),
}
fn split(mut s: &str) -> Vec<Part<'_>> {
    let mut result = Vec::new();
    while let Some((at, (key, num, den))) = QUOTIENTS
        .iter()
        .filter_map(|q| s.find(q.0).map(|pos| (pos, q)))
        .min_by_key(|(pos, _)| *pos)
    {
        if at > 0 {
            result.push(Part::Text(&s[..at]));
        }
        result.push(Part::Fraction(num, den));
        s = &s[at + key.len()..];
    }
    if !s.is_empty() {
        result.push(Part::Text(s));
    }
    result
}
struct Block {
    size: Vec2,
    // Render once to relative egui shapes. Nested fractions use the same layout.
    shapes: Vec<Shape>,
}
impl Block {
    fn add(&mut self, mut child: Self, offset: Vec2) {
        for shape in &mut child.shapes {
            shape.translate(offset);
        }
        self.shapes.extend(child.shapes);
    }
    fn row(ui: &Ui, s: &str, size: f32) -> Self {
        let children: Vec<_> = split(s)
            .into_iter()
            .map(|p| Self::item(ui, p, size))
            .collect();
        let h = children.iter().map(|c| c.size.y).fold(0., f32::max);
        let mut row = Self {
            size: vec2(0., h),
            shapes: vec![],
        };
        for child in children {
            let offset = vec2(row.size.x, (h - child.size.y) * 0.5);
            row.size.x += child.size.x;
            row.add(child, offset);
        }
        row
    }
    fn item(ui: &Ui, part: Part<'_>, size: f32) -> Self {
        let color = ui.visuals().text_color();
        match part {
            Part::Text(t) => {
                let g = ui
                    .painter()
                    .layout_no_wrap(pretty(t), FontId::proportional(size), color);
                Self {
                    size: g.size(),
                    shapes: vec![Shape::galley(Pos2::ZERO, g, color)],
                }
            }
            Part::Fraction(num, den) => {
                let sub = (size * 0.94).max(10.);
                let a = Self::row(ui, num, sub);
                let b = Self::row(ui, den, sub);
                let width = a.size.x.max(b.size.x) + 8.;
                let mid = a.size.y.max(b.size.y) + 2.;
                let mut out = Self {
                    size: vec2(width, 2. * mid),
                    shapes: vec![Shape::line_segment(
                        [pos2(1., mid), pos2(width - 1., mid)],
                        Stroke::new(1.2, color),
                    )],
                };
                let top = vec2((width - a.size.x) * 0.5, mid - 2. - a.size.y);
                let bottom = vec2((width - b.size.x) * 0.5, mid + 2.);
                out.add(a, top);
                out.add(b, bottom);
                out
            }
        }
    }
}
pub(super) fn show(ui: &mut Ui, source: &str, icon: bool) {
    if source.len() > 512 || source.contains("://") || source.contains('\n') {
        ui.label(source);
        return;
    }
    let size = TextStyle::Body.resolve(ui.style()).size;
    let mut blocks = Vec::new();
    for part in split(source) {
        match part {
            Part::Text(t) => {
                for word in t.split_inclusive(' ') {
                    blocks.push(Block::item(ui, Part::Text(word), size));
                }
            }
            f => blocks.push(Block::item(ui, f, size)),
        }
    }
    let h = blocks.iter().map(|b| b.size.y).fold(18., f32::max);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0., 3.);
        if icon {
            let (r, _) = ui.allocate_exact_size(vec2(25., h), Sense::hover());
            icons::equation(
                ui.painter(),
                r.center(),
                source,
                ui.visuals().hyperlink_color,
            );
        }
        for b in blocks {
            let (r, _) = ui.allocate_exact_size(vec2(b.size.x, h), Sense::hover());
            let mut shape = Shape::Vec(b.shapes);
            shape.translate(r.min.to_vec2() + vec2(0., (h - b.size.y) * 0.5));
            ui.painter().add(shape);
        }
    })
    .response
    .on_hover_text(source);
}
#[test]
fn fractions_cover_the_catalog_and_keep_units() {
    for s in voltspace_components::builtins() {
        for p in split(&s.formula) {
            if let Part::Text(t) = p {
                assert!(!t.contains('/'), "{}", s.id);
            }
        }
    }
    assert!(matches!(split("рад/с").as_slice(), [Part::Text("рад/с")]));
    assert!(matches!(
        split(QUOTIENTS[0].0).as_slice(),
        [Part::Fraction(_, _)]
    ));
    assert_eq!(pretty("R1 * I2"), "R₁ · I₂");
    assert_eq!(pretty("R25"), "R₂₅");
}

#[test]
fn equations_and_symbols_render_in_both_themes() {
    let ctx = Context::default();
    for light in [true, false] {
        ctx.set_visuals(if light {
            Visuals::light()
        } else {
            Visuals::dark()
        });
        let mut frame = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(260., 10000.))),
                ..Default::default()
            },
            |ui| {
                show(ui, QUOTIENTS[0].0, false);
                for spec in voltspace_components::builtins() {
                    show(ui, &spec.formula, true);
                    let (r, _) = ui.allocate_exact_size(vec2(32., 22.), Sense::hover());
                    icons::device(
                        ui.painter(),
                        r.center(),
                        spec,
                        1.,
                        ui.visuals().text_color(),
                    );
                }
            },
        );
        frame.textures_delta.clear();
        assert!(frame.shapes.len() > 300);
    }
}
