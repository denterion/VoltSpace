//! Read-only projection. No electrical values are inferred from geometry.
use super::*;
use std::{collections::BTreeMap, sync::Arc};
use voltspace_physics::Snapshot;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layer {
    #[default]
    Exterior,
    Flow,
    Voltage,
    Power,
    Thermal,
    State,
    Xray,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub layer: Layer,
    pub data: Option<Arc<Snapshot>>,
    pub palette: usize,
    pub intensity: f32,
    pub range: [f64; 2],
    pub opacity: f32,
    pub highlight: usize,
    pub temperatures: BTreeMap<Id, f64>,
    pub rotors: BTreeMap<Id, f32>,
}
impl Default for Field {
    fn default() -> Self {
        Self {
            layer: Layer::Exterior,
            data: None,
            palette: 0,
            intensity: 1.,
            range: [0., 5.],
            opacity: 0.18,
            highlight: 0,
            temperatures: BTreeMap::new(),
            rotors: BTreeMap::new(),
        }
    }
}
impl Field {
    pub fn color(&self, value: f64) -> [u8; 3] {
        let [a, b] = self.range;
        let t = ((value - a) / (b - a)).clamp(0., 1.) as f32;
        let colors: &[[f32; 3]] = match self.palette {
            1 => &[[15., 41., 90.], [55., 158., 199.], [255., 226., 89.]],
            2 => &[[55., 55., 55.], [150., 150., 150.], [255., 255., 255.]],
            _ if self.layer == Layer::Thermal => &[
                [49., 35., 99.],
                [132., 58., 140.],
                [211., 88., 88.],
                [251., 166., 59.],
                [255., 244., 178.],
            ],
            _ => &[[49., 118., 255.], [83., 221., 190.], [255., 103., 45.]],
        };
        let t = t * (colors.len() - 1) as f32;
        let k = (t as usize).min(colors.len() - 2);
        std::array::from_fn(|i| {
            ((colors[k][i] + (colors[k + 1][i] - colors[k][i]) * (t - k as f32))
                * (0.25 + 0.75 * self.intensity)) as u8
        })
    }
    pub fn reading(&self, id: Id) -> Option<&voltspace_physics::Reading> {
        self.data.as_ref()?.parts.get(&id)
    }
}
#[derive(Default)]
pub(super) struct Paint {
    pub ramp: Vec<Handle<StandardMaterial>>,
    pub bulbs: Vec<Handle<StandardMaterial>>,
    pub glass: Handle<StandardMaterial>,
    key: Option<(usize, f32, f32, bool)>,
}
impl Paint {
    pub fn update(&mut self, materials: &mut Assets<StandardMaterial>, field: &Field) {
        let key = (
            field.palette,
            field.intensity,
            field.opacity,
            field.layer == Layer::Thermal,
        );
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        self.glass = materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.82, 1., field.opacity),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.32,
            ..default()
        });
        self.ramp = (0..=64)
            .map(|k| {
                let [a, b] = field.range;
                let [r, g, b] = field.color(a + (b - a) * k as f64 / 64.);
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    unlit: true,
                    ..default()
                })
            })
            .collect();
        self.bulbs = (0..=32)
            .map(|k| {
                let t = field.intensity * k as f32 / 32.;
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.22 + 0.78 * t, 0.10 + 0.65 * t, 0.04 + 0.22 * t),
                    emissive: LinearRgba::rgb(3. * t, 1.3 * t, 0.18 * t),
                    ..default()
                })
            })
            .collect()
    }
    pub fn scale(&self, field: &Field, v: f64) -> &Handle<StandardMaterial> {
        let [a, b] = field.range;
        &self.ramp[(64. * ((v - a) / (b - a)).clamp(0., 1.)).round() as usize]
    }
}
const SHADER: Handle<Shader> = uuid_handle!("aafde88c-1f12-422b-b6b6-5047c4c6a012");
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct Pulse {
    #[uniform(0)]
    tint: Vec4,
}
impl Material for Pulse {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}
#[derive(Resource)]
pub(super) struct Markers {
    cone: Handle<Mesh>,
    dot: Handle<Mesh>,
    colors: [Handle<Pulse>; 3],
}
pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shaders: ResMut<Assets<Shader>>,
    mut materials: ResMut<Assets<Pulse>>,
) {
    shaders
        .insert(
            SHADER.id(),
            Shader::from_wgsl(
                include_str!("../../../assets/shaders/flow.wgsl"),
                "flow.wgsl",
            ),
        )
        .unwrap();
    commands.insert_resource(Markers {
        cone: meshes.add(Cone::new(1., 1.)),
        dot: meshes.add(Sphere::new(1.).mesh().ico(1).unwrap()),
        colors: [[0.02, 1., 0.74, 1.], [1., 0.82, 0.03, 1.], [1., 1., 1., 1.]].map(|v| {
            materials.add(Pulse {
                tint: Vec4::from_array(v),
            })
        }),
    });
}
#[derive(Default)]
pub(super) struct Stream {
    pool: Vec<Entity>,
    phase: BTreeMap<(Id, usize), f32>,
}
pub(super) fn motion(
    view: Res<View>,
    time: Res<Time>,
    mut commands: Commands,
    markers: Res<Markers>,
    mut stream: Local<Stream>,
) {
    let mut count = 0;
    let f = &view.field;
    if f.layer == Layer::Flow
        && let (Some(p), Some(data)) = (&view.scene, &f.data)
    {
        let dt = if view.running {
            time.delta_secs().min(0.08)
        } else {
            0.
        };
        let color = &markers.colors[f.palette.min(2)];
        let mut draw = |key: (Id, usize), path: Vec<Vec3>, amps: f64| {
            if amps.abs() < 1e-12 || f.intensity <= 0. {
                return;
            }
            let total = path.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>();
            if total < 0.04 {
                return;
            }
            let dir = amps.signum() as f32;
            let level = (amps.abs() as f32 * 1000.).ln_1p().min(6.) / 6.;
            // Keep the arrow/dot/dot pattern continuous when the phase wraps.
            let n = 3 * (total / 1.65).round().clamp(1., 8.) as usize;
            let phase = stream.phase.entry(key).or_insert(0.3);
            *phase = (*phase + dt * dir * (0.55 + 1.5 * level)).rem_euclid(n as f32);
            let offset = *phase;
            for i in 0..n {
                let arrow = i % 3 == 0;
                let mut distance = total * ((i as f32 + offset) / n as f32).fract();
                for s in path.windows(2) {
                    let delta = s[1] - s[0];
                    let length = delta.length();
                    if length <= 1e-6 {
                        continue;
                    }
                    if distance > length {
                        distance -= length;
                        continue;
                    }
                    let axis = delta / length;
                    let size = (0.6 + 0.4 * level) * f.intensity;
                    let (mesh, scale) = if arrow {
                        (
                            &markers.cone,
                            Vec3::new(0.119, 0.26_f32.min(total * 0.25), 0.119),
                        )
                    } else {
                        (&markers.dot, Vec3::splat(0.072))
                    };
                    let t = Transform::from_translation(s[0] + axis * distance)
                        .with_scale(scale * size)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis * dir));
                    let bundle = (Mesh3d(mesh.clone()), MeshMaterial3d(color.clone()), t);
                    if let Some(&e) = stream.pool.get(count) {
                        commands.entity(e).insert(bundle);
                    } else {
                        stream.pool.push(commands.spawn(bundle).id());
                    }
                    count += 1;
                    break;
                }
            }
        };
        let pos = |n| camera::world(p.layout.positions[&n]);
        for w in &p.circuit.wires {
            if let Some(&amps) = data.wires.get(&w.id) {
                let path = std::iter::once(pos(w.nodes[0]))
                    .chain(
                        p.layout
                            .routes
                            .get(&w.id)
                            .into_iter()
                            .flatten()
                            .copied()
                            .map(camera::world),
                    )
                    .chain([pos(w.nodes[1])])
                    .collect();
                draw((w.id, 0), path, amps);
            }
        }
        for c in &p.circuit.components {
            if let Some(r) = data.parts.get(&c.id) {
                let center = camera::world(body_center(p, c).to_array());
                for (i, (pin, &amps)) in c.all_nodes().zip(&r.currents).enumerate() {
                    let a = pos(pin);
                    let delta = a - center;
                    let tip =
                        center + delta.normalize_or_zero() * (delta.length() * 0.55).min(0.68);
                    draw((c.id, i), vec![a, tip], amps);
                }
            }
        }
        stream
            .phase
            .retain(|(id, _), _| data.parts.contains_key(id) || data.wires.contains_key(id));
    } else {
        stream.phase.clear();
    }
    for e in stream.pool.drain(count..) {
        commands.entity(e).despawn();
    }
}

#[test]
fn thermal_ramp_increases_in_luma_and_clamps() {
    let f = Field {
        layer: Layer::Thermal,
        range: [0., 100.],
        ..Default::default()
    };
    let light = |t| {
        let [r, g, b] = f.color(t);
        2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b)
    };
    for k in 0..64 {
        assert!(light(k as f64 * 100. / 64.) < light((k + 1) as f64 * 100. / 64.));
    }
    assert_eq!(f.color(-10.), f.color(0.));
    assert_eq!(f.color(130.), f.color(100.));
}
