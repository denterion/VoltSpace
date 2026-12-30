//! Desktop presentation. GPU resources are disposable projections of a Project.
mod camera;
pub mod cut;
pub mod diagram;
pub mod export;
pub mod field;
mod models;
mod scene;
pub mod schematic;
pub use bevy::math::{Quat as Rotation, Vec3 as V3};
pub use camera::body_center;
#[derive(Component)]
struct KeyLight;

use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    core_pipeline::tonemapping::Tonemapping,
    mesh::Indices,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use voltspace_circuit::ComponentDefinition;
use voltspace_core::Id;
use voltspace_project::Project;

const BOARD: Handle<Shader> = uuid_handle!("5285f2d3-0246-454b-9a7f-d8bd7802f419");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Board {}
impl Material for Board {
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn fragment_shader() -> ShaderRef {
        BOARD.into()
    }
}
#[derive(Component)]
struct Part;

#[derive(Resource, Default)]
pub struct View {
    #[cfg(feature = "frame-profile")]
    pub profile_count: usize,
    pub field: field::Field,
    pub running: bool,
    pub scene: Option<Project>,
    pub selected: Option<Id>,
    pub selection: Vec<Id>,
    pub lit: Vec<Id>,
    pub target: Vec3,
    pub quality: u8,
    pub grid: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub ortho: bool,
    /// Desired pixel offset from window centre, in units of window height.
    pub offset: [f32; 2],
}
pub struct ViewPlugin;
impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<View>()
            .add_plugins(MaterialPlugin::<Board>::default())
            .add_plugins(MaterialPlugin::<field::Pulse>::default())
            .add_systems(Startup, (setup, field::setup))
            .add_systems(Update, (scene::rebuild, camera::orbit, field::motion));
    }
}
#[derive(Resource)]
struct Library {
    bands: [Handle<StandardMaterial>; 12],
    turn: Handle<Mesh>,
    block: Handle<Mesh>,
    ball: Handle<Mesh>,
    holes: Handle<Mesh>,
    grid: Handle<Mesh>,
    dark: Handle<StandardMaterial>,
    ivory: Handle<StandardMaterial>,
    pcb: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    lit: Handle<StandardMaterial>,
    led_colors: [[Handle<StandardMaterial>; 2]; 3],
    blue: Handle<StandardMaterial>,
    silk: Handle<StandardMaterial>,
    open: Handle<StandardMaterial>,
    resistor: Handle<Mesh>,
    resistor_low: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    plane: Handle<Mesh>,
    board: Handle<Board>,
    jacket: Handle<StandardMaterial>,
    copper: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    body: Handle<StandardMaterial>,
    selected: Handle<StandardMaterial>,
    source: Handle<StandardMaterial>,
    current: Handle<StandardMaterial>,
}

#[test]
fn bundled_shaders_validate_with_wgpu_31() {
    use wgpu::naga::{
        front::wgsl,
        valid::{Capabilities, ValidationFlags, Validator},
    };
    for (name, source) in [
        ("board", include_str!("../../../assets/shaders/board.wgsl")),
        ("flow", include_str!("../../../assets/shaders/flow.wgsl")),
    ] {
        let module = wgsl::parse_str(source).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }
}

fn axial_mesh() -> Mesh {
    let model = gltf::Gltf::from_slice(include_bytes!("../../../assets/models/axial.glb"))
        .expect("bundled glTF");
    let primitive = model.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|_| model.blob.as_deref());
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        reader.read_positions().unwrap().collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        reader.read_normals().unwrap().collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U32(
        reader.read_indices().unwrap().into_u32().collect(),
    ))
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shaders: ResMut<Assets<Shader>>,
    mut boards: ResMut<Assets<Board>>,
) {
    shaders
        .insert(
            BOARD.id(),
            Shader::from_wgsl(
                include_str!("../../../assets/shaders/board.wgsl"),
                "board.wgsl",
            ),
        )
        .unwrap();
    commands.spawn((
        Camera3d::default(),
        Tonemapping::Linear,
        Transform::from_xyz(3., 7., 6.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4350.,
            color: Color::srgb(1., 0.965, 0.91),
            shadow_maps_enabled: true,
            ..default()
        },
        KeyLight,
        Transform::from_xyz(3., 8., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 1600.,
            color: Color::srgb(0.74, 0.85, 1.),
            ..default()
        },
        Transform::from_xyz(-4., 2., -3.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let lit = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.06, 0.02),
        emissive: LinearRgba::rgb(1.8, 0.04, 0.01),
        ..default()
    });
    // Qualitative package colours, cached once. No spectral or optical power model.
    let led_colors =
        [[0.06, 0.86, 0.21], [0.12, 0.43, 1.0], [0.97, 0.96, 0.89]].map(|[r, g, b]| {
            [false, true].map(|lit| {
                let k = if lit { 1. } else { 0.52 };
                materials.add(StandardMaterial {
                    base_color: Color::srgb(r * k, g * k, b * k),
                    emissive: if lit {
                        LinearRgba::rgb(r * r, g * g, b * b)
                    } else {
                        LinearRgba::BLACK
                    },
                    ..default()
                })
            })
        });
    let mut mat = |r, g, b, metallic| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            metallic,
            perceptual_roughness: if metallic > 0.5 { 0.28 } else { 0.49 },
            ..default()
        })
    };
    commands.insert_resource(Library {
        bands: std::array::from_fn(|i| {
            let [r, g, b] = voltspace_components::BAND_RGB[i];
            mat(r, g, b, if i >= 10 { 0.6 } else { 0.05 })
        }),
        turn: meshes.add(Torus::new(0.20, 0.27)),
        block: meshes.add(Cuboid::default()),
        ball: meshes.add(Sphere::new(1.)),
        holes: meshes.add(scene::pattern(true)),
        grid: meshes.add(scene::pattern(false)),
        dark: mat(27, 36, 49, 0.15),
        ivory: mat(199, 203, 196, 0.03),
        pcb: mat(17, 88, 78, 0.16),
        wood: mat(129, 89, 61, 0.04),
        red: mat(156, 21, 32, 0.12),
        lit,
        led_colors,
        blue: mat(45, 98, 171, 0.03),
        silk: mat(88, 139, 145, 0.05),
        open: mat(244, 81, 53, 0.15),
        resistor: meshes.add(axial_mesh()),
        resistor_low: meshes.add(low_axial()),
        cylinder: meshes.add(Cylinder::new(1., 1.)),
        plane: meshes.add(Plane3d::default().mesh().size(48., 48.)),
        board: boards.add(Board {}),
        jacket: mat(221, 130, 45, 0.02),
        copper: mat(239, 157, 91, 0.68),
        metal: mat(198, 208, 216, 0.72),
        body: mat(48, 142, 255, 0.12),
        selected: mat(44, 245, 200, 0.12),
        source: mat(206, 84, 48, 0.04),
        current: mat(182, 118, 255, 0.22),
    });
}
// Fan out parallel branches in both projections, regardless of terminal order.
fn lane(circuit: &voltspace_circuit::Circuit, component: &voltspace_circuit::Component) -> f32 {
    let [a, b] = component.nodes();
    let matches = |[i, j]: [Id; 2]| (i == a && j == b) || (i == b && j == a);
    let wired = circuit.wires.iter().any(|w| matches(w.nodes));
    let mut before = 0;
    let mut count = 0;
    for c in &circuit.components {
        if matches(c.nodes()) {
            if c.id == component.id {
                before = count;
            }
            count += 1;
        }
    }
    let offset = if wired {
        before as f32 + 1.
    } else {
        before as f32 - (count as f32 - 1.) * 0.5
    };
    offset * if a < b { 1. } else { -1. }
}

#[test]
fn glb_geometry() {
    assert_eq!(axial_mesh().count_vertices(), 512);
}

#[cfg(feature = "frame-profile")]
pub fn profile_grid(app: &mut App) {
    app.add_systems(PostUpdate, grid_sample);
}
#[cfg(feature = "frame-profile")]
#[derive(Component)]
struct BenchmarkBody;
#[cfg(feature = "frame-profile")]
fn grid_sample(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut batch: Local<AxialBatches>,
    lib: Res<Library>,
    mut count: Local<usize>,
    grid: Query<Entity, With<BenchmarkBody>>,
    view: Res<View>,
) {
    let wanted = view.profile_count;
    if *count == wanted {
        return;
    }
    *count = wanted;
    for e in &grid {
        commands.entity(e).despawn();
    }
    let side = (wanted as f32).sqrt().ceil() as usize;
    let pitch = 5. / side as f32;
    let mut bodies = Vec::with_capacity(wanted);
    for i in 0..wanted {
        let at = |v: usize| (v as f32 + 0.5) * pitch - 2.5;
        bodies.push(
            Transform::from_xyz(at(i % side), 0.7, at(i / side))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(pitch * 0.8)),
        );
    }
    if view.quality == 0 && wanted >= 32 {
        for mesh in batch.update(&mut meshes, bodies) {
            commands.spawn((
                BenchmarkBody,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(lib.ivory.clone()),
                Transform::IDENTITY,
            ));
        }
        return;
    }
    for transform in bodies {
        commands.spawn((
            BenchmarkBody,
            Mesh3d(lib.axial(view.quality).clone()),
            MeshMaterial3d(lib.ivory.clone()),
            transform,
        ));
    }
}

fn low_axial() -> Mesh {
    Cylinder::new(0.15, 1.).mesh().resolution(8).build()
}
impl Library {
    fn axial(&self, quality: u8) -> &Handle<Mesh> {
        if quality == 0 {
            &self.resistor_low
        } else {
            &self.resistor
        }
    }
}
#[test]
fn fast_axial_preserves_length() {
    let mesh = low_axial();
    assert!(mesh.count_vertices() < axial_mesh().count_vertices() / 4);
    let bounds = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    for end in [-0.5, 0.5] {
        assert!(bounds.iter().any(|v| v[1] == end));
    }
}

#[derive(Default)]
struct AxialBatches {
    transforms: Vec<Transform>,
    handles: Vec<Handle<Mesh>>,
}
impl AxialBatches {
    // Limit each culling unit and reuse untouched groups during edits.
    fn update(&mut self, meshes: &mut Assets<Mesh>, transforms: Vec<Transform>) -> &[Handle<Mesh>] {
        const GROUP: usize = 64;
        for (i, chunk) in transforms.chunks(GROUP).enumerate() {
            let start = i * GROUP;
            if self
                .transforms
                .get(start..(start + GROUP).min(self.transforms.len()))
                == Some(chunk)
            {
                continue;
            }
            let base = low_axial();
            let mut merged = base.clone().transformed_by(chunk[0]);
            for &transform in &chunk[1..] {
                merged
                    .merge(&base.clone().transformed_by(transform))
                    .expect("same axial vertex layout");
            }
            let handle = meshes.add(merged);
            if i == self.handles.len() {
                self.handles.push(handle)
            } else {
                self.handles[i] = handle
            }
        }
        self.handles.truncate(transforms.len().div_ceil(GROUP));
        self.transforms = transforms;
        &self.handles
    }
}
#[test]
fn batches_refresh_only_changed_bodies() {
    let mut meshes = Assets::<Mesh>::default();
    let mut cache = AxialBatches::default();
    let mut bodies = vec![Transform::IDENTITY; 65];
    let ids = cache.update(&mut meshes, bodies.clone()).to_vec();
    assert_eq!(ids.len(), 2);
    assert_eq!(
        meshes.get(&ids[0]).unwrap().count_vertices(),
        64 * low_axial().count_vertices()
    );
    bodies[64].translation = Vec3::X;
    let next = cache.update(&mut meshes, bodies);
    assert_eq!(next[0], ids[0]);
    assert_ne!(next[1], ids[1]);
    assert!(cache.update(&mut meshes, vec![]).is_empty());
}
