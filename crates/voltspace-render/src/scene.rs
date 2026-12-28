use super::*;
use camera::world;
use voltspace_project::Surface;

// Batch all repeating board details into a pair of immutable meshes.
pub(super) fn pattern(holes: bool) -> Mesh {
    let mut result = None::<Mesh>;
    let mut add = |at: Vec3, size: Vec3| {
        let tile = Mesh::from(Cuboid::default())
            .transformed_by(Transform::from_translation(at).with_scale(size));
        if let Some(m) = &mut result {
            m.merge(&tile).unwrap();
        } else {
            result = Some(tile);
        }
    };
    for x in -15i32..=15 {
        let px = x as f32 * 0.25;
        if holes {
            for y in -9i32..=9 {
                if y == 0 || y.abs() == 7 {
                    continue;
                }
                add(
                    Vec3::new(px, 0.008, y as f32 * 0.25),
                    Vec3::new(0.083, 0.012, 0.083),
                );
            }
        } else {
            add(Vec3::new(px, 0.003, 0.), Vec3::new(0.006, 0.004, 4.75));
            if x.abs() <= 9 {
                add(Vec3::new(0., 0.003, px), Vec3::new(7.5, 0.004, 0.006));
            }
        }
    }
    result.unwrap()
}
#[derive(PartialEq, Clone)]
struct Instance(Handle<Mesh>, Handle<StandardMaterial>, Transform);
type CacheKey = (Project, Vec<Id>, Vec<Id>, bool, bool);
#[derive(Default)]
pub(super) struct Cache {
    custom: std::collections::BTreeMap<Id, (voltspace_circuit::spec::Geometry, Handle<Mesh>)>,
    key: Option<CacheKey>,
    fast: bool,
    axial: AxialBatches,
    field: field::Field,
    paint: field::Paint,
    items: Vec<(Entity, Instance)>,
    plane: Option<Entity>,
}
pub(super) fn rebuild(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    view: Res<View>,
    lib: Res<Library>,
    mut cache: Local<Cache>,
) {
    let below = view.pitch.sin() < 0.;
    let Some(p) = &view.scene else {
        if cache.key.take().is_some() {
            for (e, _) in cache.items.drain(..) {
                commands.entity(e).despawn();
            }
            cache.axial = default();
            if let Some(e) = cache.plane.take() {
                commands.entity(e).despawn();
            }
        }
        return;
    };
    let mut selection = view.selection.clone();
    if let Some(id) = view.selected {
        selection.push(id);
    }
    if cache
        .key
        .as_ref()
        .is_some_and(|(project, ids, lit, grid, under)| {
            project == p
                && cache.fast == (view.quality == 0)
                && *ids == selection
                && lit == &view.lit
                && *grid == view.grid
                && *under == below
                && cache.field == view.field
        })
    {
        return;
    }
    let f = &view.field;
    cache.fast = view.quality == 0;
    use field::Layer;
    cache.field = f.clone();
    if f.layer != Layer::Exterior {
        cache.paint.update(&mut materials, f);
    }
    cache.key = Some((
        p.clone(),
        selection.clone(),
        view.lit.clone(),
        view.grid,
        below,
    ));
    let space = p.layout.surface == Surface::Space;
    if view.grid && space && !below {
        if cache.plane.is_none() {
            cache.plane = Some(
                commands
                    .spawn((
                        Part,
                        Mesh3d(lib.plane.clone()),
                        MeshMaterial3d(lib.board.clone()),
                    ))
                    .id(),
            );
        }
    } else if let Some(e) = cache.plane.take() {
        commands.entity(e).despawn();
    }
    let cache = &mut *cache;
    let glass = cache.paint.glass.clone();
    let mut count = 0;
    let mut bodies = Vec::new();
    let mut put =
        |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, at: Vec3, axis: Vec3, scale: Vec3| {
            let transform = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis))
                .with_scale(scale);
            let instance = Instance(mesh.clone(), mat.clone(), transform);
            if let Some((entity, previous)) = cache.items.get_mut(count) {
                if *previous != instance {
                    commands.entity(*entity).insert((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        transform,
                    ));
                    if mat == &glass {
                        commands
                            .entity(*entity)
                            .insert(bevy::light::NotShadowCaster);
                    } else if previous.1 != *mat {
                        commands
                            .entity(*entity)
                            .remove::<bevy::light::NotShadowCaster>();
                    }
                    *previous = instance;
                }
            } else {
                let entity = commands
                    .spawn((
                        Part,
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        transform,
                    ))
                    .id();
                if mat == &glass {
                    commands.entity(entity).insert(bevy::light::NotShadowCaster);
                }
                cache.items.push((entity, instance));
            }
            count += 1;
        };
    if !space && !below {
        let (mat, size) = match p.layout.surface {
            Surface::Bench => (&lib.wood, Vec3::new(13., 0.35, 9.)),
            Surface::Breadboard => (&lib.ivory, Vec3::new(8., 0.22, 5.)),
            _ => (&lib.pcb, Vec3::new(8., 0.09, 5.)),
        };
        put(&lib.block, mat, Vec3::NEG_Y * size.y * 0.5, Vec3::Y, size);
        if view.grid {
            put(&lib.grid, &lib.silk, Vec3::ZERO, Vec3::Y, Vec3::ONE);
        }
        if p.layout.surface == Surface::Breadboard {
            put(&lib.holes, &lib.dark, Vec3::ZERO, Vec3::Y, Vec3::ONE);
            put(
                &lib.block,
                &lib.dark,
                Vec3::Y * 0.01,
                Vec3::Y,
                Vec3::new(7.8, 0.01, 0.12),
            );
            for s in [-1., 1.] {
                for (offset, material) in [(1.87, &lib.blue), (2.38, &lib.red)] {
                    put(
                        &lib.block,
                        material,
                        Vec3::new(0., 0.01, offset * s),
                        Vec3::Y,
                        Vec3::new(7.75, 0.01, 0.03),
                    );
                }
            }
        } else if p.layout.surface == Surface::Pcb {
            for x in [-3.75, 3.75] {
                for z in [-2.25, 2.25] {
                    put(
                        &lib.cylinder,
                        &lib.metal,
                        Vec3::new(x, 0., z),
                        Vec3::Y,
                        Vec3::new(0.13, 0.02, 0.13),
                    );
                    put(
                        &lib.cylinder,
                        &lib.dark,
                        Vec3::new(x, 0.01, z),
                        Vec3::Y,
                        Vec3::new(0.08, 0.02, 0.08),
                    );
                }
            }
        }
    }
    let voltage_color = |id: Id| {
        if f.layer != Layer::Voltage {
            return None;
        }
        let v = f.data.as_ref()?.volts.get(&id)?;
        Some(cache.paint.scale(f, *v))
    };
    let position = |id: Id| world(p.layout.positions[&id]);
    let mut net = Vec::new();
    if let Some(id) = view.selected {
        let seed = p
            .circuit
            .wires
            .iter()
            .find(|w| w.id == id)
            .map_or(id, |w| w.nodes[0]);
        if p.layout.positions.contains_key(&seed)
            && let Ok(nets) = p.circuit.nets(p.simulation)
            && let Some(n) = nets.into_iter().find(|n| n.nodes.contains(&seed))
        {
            net = n.nodes;
        }
    }
    let mut degree = std::collections::BTreeMap::new();
    for n in p
        .circuit
        .components
        .iter()
        .flat_map(|c| c.all_nodes())
        .chain(p.circuit.wires.iter().flat_map(|w| w.nodes))
    {
        *degree.entry(n).or_insert(0) += 1;
    }
    let radial = |r, l| Vec3::new(r, l, r);
    for n in &p.circuit.nodes {
        let at = position(n.id);
        let wired = p.circuit.wires.iter().any(|w| w.nodes.contains(&n.id));
        let color = if net.contains(&n.id) {
            &lib.selected
        } else if wired || degree.get(&n.id).copied().unwrap_or(0) > 1 {
            &lib.copper
        } else {
            &lib.open
        };
        let color = voltage_color(n.id).unwrap_or(color);
        put(&lib.cylinder, color, at, Vec3::Y, radial(0.135, 0.115));
        put(
            &lib.cylinder,
            &lib.metal,
            at + Vec3::Y * 0.06,
            Vec3::Y,
            radial(0.089, 0.04),
        );
        if view.quality > 0 {
            put(
                &lib.cylinder,
                &lib.dark,
                at + Vec3::Y * 0.081,
                Vec3::Y,
                radial(0.043, 0.006),
            );
        }
    }
    for w in &p.circuit.wires {
        let [a, b] = w.nodes.map(position);
        let mat = if net.contains(&w.nodes[0]) {
            &lib.selected
        } else if w.nodes.contains(&p.simulation.ground) {
            &lib.blue
        } else {
            &lib.jacket
        };
        let potential = voltage_color(w.nodes[0]);
        let mat = potential.unwrap_or(mat);
        let mut prev = a;
        for end in p
            .layout
            .routes
            .get(&w.id)
            .into_iter()
            .flatten()
            .copied()
            .map(world)
            .chain([b])
        {
            if let Some(axis) = (end - prev).try_normalize() {
                put(
                    &lib.cylinder,
                    mat,
                    (prev + end) * 0.5,
                    axis,
                    radial(0.05, end.distance(prev)),
                );
                if view.quality > 0 && potential.is_none() && end.distance(prev) > 0.56 {
                    for (anchor, inward) in [(prev, axis), (end, -axis)] {
                        if anchor == a || anchor == b {
                            put(
                                &lib.cylinder,
                                &lib.metal,
                                anchor + inward * 0.153,
                                axis,
                                radial(0.061, 0.075),
                            );
                            put(
                                &lib.cylinder,
                                &lib.dark,
                                anchor + inward * 0.226,
                                axis,
                                radial(0.068, 0.075),
                            );
                        }
                    }
                }
            }
            if end != b {
                put(&lib.ball, mat, end, Vec3::Y, Vec3::splat(0.051));
            }
            prev = end;
        }
    }
    cache
        .custom
        .retain(|id, _| p.circuit.components.iter().any(|c| c.id == *id));
    for c in &p.circuit.components {
        let xray = f.layer == Layer::Xray && view.selected == Some(c.id) && cut::supported(c);
        let external = voltspace_components::spec(c).mesh.as_ref().map(|geo| {
            let entry = cache
                .custom
                .entry(c.id)
                .or_insert_with(|| (geo.clone(), meshes.add(models::mesh(geo))));
            if &entry.0 != geo {
                *entry = (geo.clone(), meshes.add(models::mesh(geo)));
            }
            entry.1.clone()
        });
        models::draw(
            &lib,
            p,
            c,
            view.lit.contains(&c.id),
            external.as_ref(),
            &mut |mesh, mat, center, axis, size| {
                if xray {
                    if mat == &lib.metal && mesh == &lib.cylinder && size.x == 0.033 {
                        put(mesh, mat, center, axis, size);
                    }
                    return;
                }
                let mut color = mat;
                if f.layer == Layer::Thermal
                    && size.x != 0.033
                    && let Some(&t) = f.temperatures.get(&c.id)
                {
                    color = cache.paint.scale(f, t);
                }
                if let Some(r) = f.reading(c.id) {
                    if f.layer == Layer::Power && size.x != 0.033 {
                        color = cache.paint.scale(f, r.watts);
                    }
                    if f.layer == Layer::State {
                        if (c.definition == ComponentDefinition::HotLamp && mesh == &lib.ball)
                            || (c.definition == ComponentDefinition::Led
                                && (mat == &lib.red || mat == &lib.lit))
                        {
                            color = &cache.paint.bulbs[(r.brightness * 32.).round() as usize];
                        }
                        if r.on == Some(true)
                            && mat == &lib.dark
                            && c.definition.logic(false, false).is_some()
                        {
                            color = &lib.selected;
                        }
                    }
                }
                let mesh = if mesh == &lib.resistor {
                    lib.axial(view.quality)
                } else {
                    mesh
                };
                if mesh == &lib.resistor_low
                    && color == &lib.ivory
                    && p.circuit.components.len() >= 32
                {
                    bodies.push(
                        Transform::from_translation(center)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis))
                            .with_scale(size),
                    );
                } else {
                    put(mesh, color, center, axis, size);
                }
            },
        );
        if xray {
            cut::draw(&lib, p, c, &cache.paint, f.highlight, &mut put);
        }
        if f.layer == Layer::State
            && let Some(r) = f.reading(c.id)
        {
            let ctr = world(body_center(p, c).to_array());
            let [a, b] = camera::ports(p, c);
            let axis = (b - a).try_normalize().unwrap_or(Vec3::X);
            if let Some(angle) = f.rotors.get(&c.id) {
                let arm = Quat::from_axis_angle(axis, *angle) * axis.any_orthonormal_vector();
                let shaft = ctr + axis * (a.distance(b) * 0.6).clamp(0.2, 1.45) * 0.69;
                put(&lib.cylinder, &lib.ivory, shaft, arm, radial(0.034, 0.61));
                put(
                    &lib.ball,
                    &lib.red,
                    shaft + arm * 0.3,
                    axis,
                    Vec3::splat(0.064),
                );
            }
            if c.definition == ComponentDefinition::CoilRelay {
                let base = ctr + Vec3::Y * 0.58;
                let end =
                    base + axis * 0.38 + Vec3::Y * if r.on == Some(true) { 0.13 } else { -0.13 };
                for s in [-1., 1.] {
                    put(
                        &lib.ball,
                        &lib.copper,
                        base + axis * 0.38 + Vec3::Y * s * 0.13,
                        axis,
                        Vec3::splat(0.06),
                    );
                }
                put(
                    &lib.cylinder,
                    &lib.selected,
                    (base + end) * 0.5,
                    (end - base).normalize(),
                    radial(0.04, base.distance(end)),
                );
            }
        }
    }
    for handle in cache.axial.update(&mut meshes, bodies) {
        put(handle, &lib.ivory, Vec3::ZERO, Vec3::Y, Vec3::ONE);
    }
    for (entity, _) in cache.items.drain(count..) {
        commands.entity(entity).despawn();
    }
}
