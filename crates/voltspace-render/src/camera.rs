use super::*;
use std::f32::consts::FRAC_PI_8;

// Scene coordinates use Z for height. Bevy uses Y for height.
pub(super) fn world(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0], p[2] + 0.32, p[1])
}
pub(super) fn local(v: Vec3) -> Vec3 {
    Vec3::new(v.x, v.z, v.y - 0.32)
}

pub(super) fn ports(p: &Project, c: &voltspace_circuit::Component) -> [Vec3; 2] {
    [0, 1].map(|side| {
        let points = c.terminals.iter().skip(side).step_by(2);
        let count = points.len();
        points
            .map(|t| world(p.layout.positions[&t.node]))
            .sum::<Vec3>()
            / count as f32
    })
}
pub fn body_center(p: &Project, c: &voltspace_circuit::Component) -> Vec3 {
    if c.terminals.len() > 2 {
        let [a, b] = ports(p, c);
        return local((a + b) * 0.5);
    }
    let [a, b] = c.nodes().map(|n| world(p.layout.positions[&n]));
    let axis = (b - a).try_normalize().unwrap_or(Vec3::Y);
    local(
        (a + b) * 0.5
            + axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X) * lane(&p.circuit, c),
    )
}

impl View {
    fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
    }
    fn height(&self) -> f32 {
        2. * FRAC_PI_8.tan() * self.distance
    }
    fn camera(&self) -> Transform {
        let shift = Vec3::new(
            -self.offset[0] * self.height(),
            self.offset[1] * self.height(),
            self.distance,
        );
        Transform::from_translation(world(self.target.to_array()) + self.rotation() * shift)
            .with_rotation(self.rotation())
    }
    /// Project and unproject in units of window height with origin at its centre.
    pub fn project(&self, point: Vec3) -> Option<[f32; 2]> {
        let cam = self.camera();
        let pos = cam.rotation.inverse() * (world(point.to_array()) - cam.translation);
        if pos.z >= -0.1 {
            return None;
        }
        let depth = if self.ortho { self.distance } else { -pos.z };
        Some((Vec2::new(pos.x, -pos.y) / (2. * depth * FRAC_PI_8.tan())).to_array())
    }
    pub fn ray(&self, screen: [f32; 2]) -> (Vec3, Vec3) {
        let cam = self.camera();
        let lateral = cam.rotation * Vec3::new(screen[0], -screen[1], 0.) * self.height();
        let (origin, dir) = if self.ortho {
            (cam.translation + lateral, cam.rotation * Vec3::NEG_Z)
        } else {
            (
                cam.translation,
                (lateral + cam.rotation * Vec3::NEG_Z * self.distance).normalize(),
            )
        };
        (local(origin), Vec3::new(dir.x, dir.z, dir.y))
    }
    pub fn plane(&self, screen: [f32; 2], point: Vec3, normal: Vec3) -> Option<Vec3> {
        let (origin, dir) = self.ray(screen);
        let denom = dir.dot(normal);
        if denom.abs() < 1e-4 {
            return None;
        }
        let t = (point - origin).dot(normal) / denom;
        (0.1..4000.).contains(&t).then_some(origin + dir * t)
    }
    pub fn pan(&self, delta: [f32; 2]) -> Vec3 {
        let v = self.rotation() * Vec3::new(-delta[0], delta[1], 0.) * self.height();
        Vec3::new(v.x, v.z, v.y)
    }
    pub fn pick(&self, point: [f32; 2], radius: f32) -> Option<Id> {
        let p = self.scene.as_ref()?;
        let cursor = Vec2::from_array(point);
        let mut best = None;
        let mut distance = radius;
        for c in &p.circuit.components {
            if let Some(at) = self.project(body_center(p, c)) {
                let delta = cursor.distance(Vec2::from_array(at));
                if delta < distance {
                    distance = delta;
                    best = Some(c.id);
                }
            }
        }
        best
    }
}
pub(super) fn orbit(
    view: Res<View>,
    mut camera: Single<(&mut Transform, &mut Projection, &mut Msaa), With<Camera3d>>,
    mut lights: Query<&mut DirectionalLight, With<KeyLight>>,
) {
    if view.scene.is_none() {
        return;
    }
    let (transform, projection, msaa) = &mut *camera;
    transform.set_if_neq(view.camera());
    msaa.set_if_neq(if view.quality == 0 {
        Msaa::Off
    } else {
        Msaa::Sample4
    });
    for mut light in &mut lights {
        let shadows = view.quality >= 2;
        if light.shadow_maps_enabled != shadows {
            light.shadow_maps_enabled = shadows;
        }
    }
    if view.ortho {
        let height = view.height();
        if !matches!(&**projection,Projection::Orthographic(v) if matches!(v.scaling_mode,bevy::camera::ScalingMode::FixedVertical{viewport_height} if viewport_height==height))
        {
            **projection = OrthographicProjection {
                scaling_mode: bevy::camera::ScalingMode::FixedVertical {
                    viewport_height: height,
                },
                ..OrthographicProjection::default_3d()
            }
            .into();
        }
    } else if !matches!(&**projection, Projection::Perspective(_)) {
        **projection = PerspectiveProjection::default().into();
    }
}

#[test]
fn projection_round_trip() {
    for ortho in [false, true] {
        for pitch in [-1.57, -0.46, 0.8, 1.57] {
            let view = View {
                pitch,
                yaw: 0.47,
                distance: 11.,
                offset: [0.08, -0.11],
                ortho,
                target: Vec3::new(1., -0.2, 0.5),
                ..default()
            };
            let pt = Vec3::new(1.2, -0.3, 1.);
            let hit = view.plane(view.project(pt).unwrap(), pt, Vec3::Z).unwrap();
            assert!(hit.distance(pt) < 1e-4);
        }
    }
}
