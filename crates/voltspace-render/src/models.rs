//! Procedural packages and portable user meshes. All dimensions below are scene units.
use super::*;
use camera::{ports, world};
use voltspace_circuit::spec::Geometry;
use voltspace_components::{Package::*, spec};

pub(super) fn mesh(geometry: &Geometry) -> Mesh {
    let mut m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, geometry.vertices.clone())
    .with_inserted_indices(Indices::U32(geometry.indices.clone()));
    m.compute_normals();
    m
}
pub(super) fn draw(
    lib: &Library,
    p: &Project,
    c: &voltspace_circuit::Component,
    lit: bool,
    external: Option<&Handle<Mesh>>,
    put: &mut impl FnMut(&Handle<Mesh>, &Handle<StandardMaterial>, Vec3, Vec3, Vec3),
) {
    let part = spec(c);
    let [a, b] = ports(p, c);
    let axis = (b - a).try_normalize().unwrap_or(Vec3::X);
    let center = world(body_center(p, c).to_array());
    let l = (0.60 * a.distance(b)).clamp(0.20, 1.45);
    let up = axis
        .cross(Vec3::Y)
        .cross(axis)
        .try_normalize()
        .unwrap_or(Vec3::Z);
    let side = axis.cross(up);
    for (i, pin) in c.terminals.iter().enumerate() {
        let end = world(p.layout.positions[&pin.node]);
        let delta = end - center;
        let to = if c.terminals.len() > 2 {
            center + axis * if i % 2 == 0 { -0.18 } else { 0.18 } + side * delta.dot(side) * 0.66
        } else {
            center
        };
        if let Some(dir) = (end - to).try_normalize() {
            put(
                &lib.cylinder,
                &lib.metal,
                (to + end) * 0.5,
                dir,
                Vec3::new(0.033, to.distance(end), 0.033),
            );
        }
    }
    let body = |r, h| Vec3::new(r, h, r);
    if let Some(mesh) = external {
        put(mesh, &lib.body, center, axis, Vec3::splat(l));
        return;
    }
    if let Some(meter) = part.instrument {
        use voltspace_circuit::meter::Kind::*;
        let multi = matches!(meter.kind, Scope2 | Scope4 | Spectrum | Logic);
        let width = if multi { 1.46 } else { 1.12 };
        let paint = match meter.kind {
            Dmm | Ohmmeter => &lib.bands[4],
            Supply | Generator => &lib.blue,
            Ammeter => &lib.red,
            Voltmeter => &lib.source,
            Counter | Wattmeter => &lib.metal,
            _ => &lib.ivory,
        };
        put(&lib.block, paint, center, axis, body(0.58, width));
        let face = center + up * 0.305;
        put(
            &lib.block,
            &lib.dark,
            face - axis * 0.14,
            up,
            Vec3::new(if multi { 0.95 } else { 0.68 }, 0.045, 0.42),
        );
        let controls = if multi {
            3
        } else if meter.kind.source() {
            2
        } else {
            1
        };
        for i in 0..controls {
            let at = face
                + axis * (width * 0.35)
                + side * (i as f32 - (controls - 1) as f32 * 0.5) * 0.16;
            put(&lib.cylinder, &lib.dark, at, up, body(0.075, 0.11));
            put(
                &lib.cylinder,
                &lib.metal,
                at + up * 0.06,
                up,
                body(0.054, 0.03),
            );
        }
        for (i, pin) in c.terminals.iter().enumerate() {
            let end = world(p.layout.positions[&pin.node]);
            put(
                &lib.cylinder,
                if i == 1 {
                    &lib.dark
                } else {
                    &lib.bands[[1, 4, 6, 3, 5][i % 5]]
                },
                end + up * 0.035,
                up,
                body(0.082, 0.07),
            );
        }
        return;
    }
    let ring = |v: f32| center + axis * l * v;
    match part.package {
        Axial => {
            put(&lib.resistor, &lib.ivory, center, axis, body(1., l));
            if let Some(bands) = voltspace_components::bands(c.parameter.value_si) {
                for (i, offset) in bands.into_iter().zip([-0.36, -0.16, 0., 0.36]) {
                    put(
                        &lib.cylinder,
                        &lib.bands[i],
                        ring(offset),
                        axis,
                        body(if offset.abs() > 0.3 { 0.182 } else { 0.156 }, l * 0.070),
                    );
                }
            }
        }
        Diode | Led => {
            let led = part.package == Led;
            let mat = match part.id.as_str() {
                "vs.led-green" => &lib.led_colors[0][usize::from(lit)],
                "vs.led-blue" => &lib.led_colors[1][usize::from(lit)],
                "vs.led-white" => &lib.led_colors[2][usize::from(lit)],
                "vs.ir-emitter" => &lib.dark,
                _ if !led => &lib.dark,
                _ if lit => &lib.lit,
                _ => &lib.red,
            };
            let r = if led { 0.22 } else { 0.15 };
            put(&lib.cylinder, mat, center, axis, body(r, l * 0.78));
            if led {
                put(&lib.ball, mat, ring(-0.37), axis, Vec3::splat(r));
            }
            put(
                &lib.cylinder,
                if led { &lib.dark } else { &lib.ivory },
                ring(if led { 0.39 } else { 0.29 }),
                axis,
                body(r * 1.1, l * 0.1),
            );
        }
        Film => put(
            &lib.block,
            &lib.source,
            center,
            axis,
            Vec3::new(0.42, l * 0.75, 0.55),
        ),
        Electrolytic | Battery | Supply | Motor => {
            let (r, mat) = match part.package {
                Electrolytic => (0.26, &lib.blue),
                Battery => (0.29, &lib.dark),
                Motor => (0.32, &lib.metal),
                _ => (
                    0.29,
                    if c.definition == ComponentDefinition::CurrentSource {
                        &lib.current
                    } else {
                        &lib.source
                    },
                ),
            };
            put(&lib.cylinder, mat, center, axis, body(r, l));
            for sign in [-1., 1.] {
                put(
                    &lib.cylinder,
                    &lib.metal,
                    ring(sign * 0.5),
                    axis,
                    body(r * 0.88, 0.025),
                );
            }
            if part.package == Motor {
                put(
                    &lib.cylinder,
                    &lib.dark,
                    ring(0.4),
                    axis,
                    body(r * 1.02, 0.08),
                );
                put(
                    &lib.cylinder,
                    &lib.copper,
                    ring(0.59),
                    axis,
                    body(0.075, 0.27),
                );
            } else {
                put(
                    &lib.cylinder,
                    &lib.copper,
                    ring(-0.43),
                    axis,
                    body(r * 1.01, 0.075),
                );
                put(
                    &lib.cylinder,
                    &lib.ivory,
                    ring(0.37),
                    axis,
                    body(
                        r * 1.01,
                        if part.package == Electrolytic {
                            0.17
                        } else {
                            0.065
                        },
                    ),
                );
                if part.package == Battery {
                    put(
                        &lib.cylinder,
                        &lib.copper,
                        ring(-0.54),
                        axis,
                        body(0.105, 0.10),
                    );
                }
            }
        }
        Coil | Solenoid | Transformer => {
            if part.package == Transformer {
                put(&lib.block, &lib.dark, center, axis, Vec3::new(0.8, l, 1.05));
            } else {
                put(&lib.cylinder, &lib.dark, center, axis, body(0.15, l * 1.12));
            }
            for i in 0..10 {
                let base = ring((i as f32 - 4.5) * 0.09);
                let pt = if part.package == Transformer {
                    base + up * 0.33
                } else {
                    base
                };
                put(&lib.cylinder, &lib.copper, pt, axis, body(0.22, l * 0.078));
            }
        }
        Trimmer | Disc | Bulb => {
            if part.package == Bulb {
                put(
                    &lib.ball,
                    &lib.ivory,
                    center + up * 0.29,
                    up,
                    Vec3::splat(0.33),
                );
                put(&lib.cylinder, &lib.metal, center, up, body(0.2, 0.27));
            } else {
                put(
                    &lib.cylinder,
                    if part.package == Disc {
                        &lib.copper
                    } else {
                        &lib.blue
                    },
                    center,
                    up,
                    body(0.37, 0.25),
                );
                put(
                    &lib.cylinder,
                    &lib.ivory,
                    center + up * 0.13,
                    up,
                    body(0.26, 0.05),
                );
                put(
                    &lib.block,
                    &lib.dark,
                    center + up * 0.17,
                    axis,
                    Vec3::new(0.052, 0.36, 0.052),
                );
            }
        }
        Fuse => {
            put(&lib.cylinder, &lib.ivory, center, axis, body(0.13, l));
            for sign in [-1., 1.] {
                put(
                    &lib.cylinder,
                    &lib.metal,
                    ring(0.4 * sign),
                    axis,
                    body(0.155, l * 0.25),
                );
            }
        }
        Lever | Button => {
            put(
                &lib.block,
                &lib.dark,
                center,
                axis,
                Vec3::new(0.48, l * 0.78, 0.48),
            );
            if part.package == Button {
                let h = if c.parameter.value_si == 1. {
                    0.26
                } else {
                    0.36
                };
                put(
                    &lib.cylinder,
                    &lib.red,
                    center + h * up,
                    up,
                    body(0.19, 0.24),
                );
            } else {
                let dir = (up + axis * (c.parameter.value_si as f32 - 0.5)).normalize();
                put(
                    &lib.cylinder,
                    &lib.metal,
                    center + dir * 0.36,
                    dir,
                    body(0.075, 0.54),
                );
                put(
                    &lib.ball,
                    &lib.dark,
                    center + dir * 0.64,
                    dir,
                    Vec3::splat(0.11),
                );
            }
        }
        Transistor | Relay | Bridge | Chip | Display => {
            let height = 0.46 + 0.32 * (c.terminals.len().div_ceil(2) - 1) as f32;
            let color = if part.package == Relay {
                &lib.blue
            } else {
                &lib.dark
            };
            put(
                &lib.block,
                color,
                center,
                axis,
                Vec3::new(0.44, l * 0.72, height),
            );
            let size = if part.package == Display { 0.15 } else { 0.055 };
            let mark = if part.package == Display {
                if lit { &lib.lit } else { &lib.red }
            } else {
                &lib.ivory
            };
            let position = if part.package == Display {
                center
            } else {
                ring(-0.23)
            };
            put(&lib.ball, mark, position + up * 0.23, up, Vec3::splat(size));
        }
    }
}
