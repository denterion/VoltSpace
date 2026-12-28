//! Exploded educational sections. Geometry and separation are not to scale.
use super::*;
use voltspace_components::Package::{self, *};
type Notes = [(&'static str, &'static str); 3];
pub fn notes(package: Package, en: bool) -> Option<Notes> {
    Some(match (package, en) {
        (Axial, false) => [
            ("Колпачок", "Передаёт ток от вывода к плёнке."),
            ("Керамика", "Изолирующая основа отводит тепло."),
            (
                "Плёнка",
                "Резистивный слой задаёт сопротивление. Спираль удлиняет путь тока.",
            ),
        ],
        (Axial, true) => [
            ("End cap", "Connects the lead to the film."),
            ("Ceramic", "Insulating heat-spreading support."),
            ("Film", "The helical path increases resistance."),
        ],
        (Film | Electrolytic, false) => [
            ("Обкладка A", "Накапливает заряд +Q при U > 0."),
            ("Диэлектрик", "Разделяет проводники и поляризуется в поле."),
            ("Обкладка B", "Заряд противоположного знака −Q."),
        ],
        (Film | Electrolytic, true) => [
            ("Plate A", "Stores +Q for U > 0."),
            ("Dielectric", "Polarizes and separates the plates."),
            ("Plate B", "Stores the opposite charge −Q."),
        ],
        (Coil, false) => [
            ("Витки", "Ток создаёт магнитное поле."),
            ("Сердечник", "Магнитный материал меняет индуктивность."),
            ("Провод", "Витки изолированы друг от друга."),
        ],
        (Coil, true) => [
            ("Turns", "Current produces a magnetic field."),
            ("Core", "Magnetic material changes inductance."),
            ("Wire", "Adjacent turns are insulated."),
        ],
        (Transformer, false) => [
            ("Первичная", "Переменный ток создаёт меняющийся поток."),
            ("Магнитопровод", "Связывает обмотки магнитным потоком."),
            ("Вторичная", "Изменение потока индуцирует ЭДС."),
        ],
        (Transformer, true) => [
            ("Primary", "AC produces changing flux."),
            ("Core", "Links both windings magnetically."),
            ("Secondary", "Changing flux induces an EMF."),
        ],
        (Diode | Led, false) => [
            ("p-область", "Основные носители — дырки."),
            ("Переход", "Обеднённый слой создаёт потенциальный барьер."),
            ("n-область", "Основные носители — электроны."),
        ],
        (Diode | Led, true) => [
            ("p region", "Holes are majority carriers."),
            ("Junction", "The depletion region forms a barrier."),
            ("n region", "Electrons are majority carriers."),
        ],
        (Transistor, false) => [
            ("Коллектор", "Собирает носители в активном режиме."),
            ("База", "Тонкая область управляет током коллектора."),
            ("Эмиттер", "Инжектирует носители в базу."),
        ],
        (Transistor, true) => [
            ("Collector", "Collects carriers in forward active mode."),
            ("Base", "Thin control region."),
            ("Emitter", "Injects carriers into the base."),
        ],
        (Motor, false) => [
            ("Коллектор", "Переключает ток в обмотке ротора."),
            ("Ротор", "Ток в поле статора создаёт момент."),
            ("Вал", "Передаёт механическую мощность нагрузке."),
        ],
        (Motor, true) => [
            ("Commutator", "Reverses rotor winding current."),
            ("Rotor", "Current in the stator field produces torque."),
            ("Shaft", "Delivers mechanical power."),
        ],
        _ => return None,
    })
}
pub fn supported(c: &voltspace_circuit::Component) -> bool {
    let s = voltspace_components::spec(c);
    notes(s.package, false).is_some()
        && (s.package != Transistor
            || matches!(
                c.definition,
                ComponentDefinition::Npn | ComponentDefinition::Pnp
            ))
}
fn basis(p: &Project, c: &voltspace_circuit::Component) -> (Vec3, Vec3, f32) {
    let [a, b] = camera::ports(p, c);
    let axis = (b - a).try_normalize().unwrap_or(Vec3::X);
    (
        camera::world(body_center(p, c).to_array()),
        axis,
        (a.distance(b) * 0.68).clamp(0.9, 1.8),
    )
}
pub fn anchors(p: &Project, c: &voltspace_circuit::Component) -> [Vec3; 3] {
    let (center, axis, l) = basis(p, c);
    (if voltspace_components::spec(c).package == Axial {
        [-0.45, 0., 0.28]
    } else {
        [-0.34, 0., 0.34]
    })
    .map(|v| camera::local(center + axis * l * v))
}
pub(super) fn draw(
    lib: &Library,
    p: &Project,
    c: &voltspace_circuit::Component,
    paint: &field::Paint,
    focus: usize,
    put: &mut impl FnMut(&Handle<Mesh>, &Handle<StandardMaterial>, Vec3, Vec3, Vec3),
) {
    let (center, axis, l) = basis(p, c);
    let at = |x: f32| center + axis * l * x;
    let shade = |i, m: &Handle<StandardMaterial>| {
        if i == focus {
            lib.selected.clone()
        } else {
            m.clone()
        }
    };
    let package = voltspace_components::spec(c).package;
    let tube = |r, h| Vec3::new(r, h, r);
    put(
        &lib.cylinder,
        &paint.glass,
        center,
        axis,
        tube(0.37, l * 1.1),
    );
    match package {
        Axial => {
            put(
                &lib.cylinder,
                &shade(1, &lib.ivory),
                center,
                axis,
                tube(0.14, l * 0.9),
            );
            for x in [-0.45, 0.45] {
                put(
                    &lib.cylinder,
                    &shade(0, &lib.metal),
                    at(x),
                    axis,
                    tube(0.21, l * 0.12),
                );
            }
            let radial = axis.any_orthonormal_vector();
            let point = |k: f32| {
                at(0.8 * k - 0.4)
                    + Quat::from_axis_angle(axis, k * std::f32::consts::TAU * 6.) * radial * 0.16
            };
            for i in 0..96 {
                let a = point(i as f32 / 96.);
                let b = point((i + 1) as f32 / 96.);
                put(
                    &lib.cylinder,
                    &shade(2, &lib.copper),
                    (a + b) * 0.5,
                    (b - a).normalize(),
                    tube(0.023, a.distance(b) * 1.12),
                );
            }
        }
        Film | Electrolytic | Diode | Led | Transistor => {
            let cap = matches!(package, Film | Electrolytic);
            let pnp = c.definition == ComponentDefinition::Pnp;
            for (i, x) in [-0.32, 0., 0.32].into_iter().enumerate() {
                let mat = if i == 1 {
                    if package == Transistor {
                        &lib.red
                    } else {
                        &lib.ivory
                    }
                } else if package == Transistor {
                    &lib.blue
                } else if i == 0 {
                    &lib.copper
                } else {
                    &lib.blue
                };
                let mat = if pnp {
                    if i == 1 { &lib.blue } else { &lib.red }
                } else {
                    mat
                };
                let h = if cap {
                    0.055
                } else if i == 1 {
                    0.09
                } else {
                    0.25
                };
                put(
                    &lib.cylinder,
                    &shade(i, mat),
                    at(x),
                    axis,
                    tube(0.28, l * h),
                );
            }
        }
        Coil | Transformer => {
            put(
                &lib.cylinder,
                &shade(1, &lib.dark),
                center,
                axis,
                tube(0.16, l),
            );
            for (idx, sign) in [(0, -1.), (2, 1.)] {
                for i in 0..6 {
                    let m = if idx == 2 && package == Transformer {
                        &lib.blue
                    } else {
                        &lib.copper
                    };
                    put(
                        &lib.turn,
                        &shade(idx, m),
                        at(sign * (0.1 + 0.07 * i as f32)),
                        axis,
                        Vec3::splat(1.),
                    );
                }
            }
        }
        Motor => {
            put(
                &lib.cylinder,
                &shade(2, &lib.metal),
                center,
                axis,
                tube(0.055, l * 1.2),
            );
            put(
                &lib.cylinder,
                &shade(0, &lib.copper),
                at(-0.35),
                axis,
                tube(0.14, l * 0.18),
            );
            put(
                &lib.cylinder,
                &shade(1, &lib.dark),
                center,
                axis,
                tube(0.19, l * 0.43),
            );
            for i in 0..6 {
                let radial = Quat::from_axis_angle(axis, i as f32 * std::f32::consts::TAU / 6.)
                    * axis.any_orthonormal_vector();
                put(
                    &lib.cylinder,
                    &shade(1, &lib.copper),
                    center + radial * 0.2,
                    axis,
                    tube(0.045, l * 0.4),
                );
            }
        }
        _ => {}
    }
}
