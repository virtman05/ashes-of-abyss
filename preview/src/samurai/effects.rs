//! Small CPU-authored ribbons and impact particles. One bounded non-shadowing
//! skill light and no full-screen postprocessing; effects follow real game events.
use super::{
    duel::{
        Action, FighterClass, Move, Shot, CLEAVE_CONTACT, CLOSE_CONTACT_1, CLOSE_CONTACT_2,
        ENEMY_AREA_CONTACT, HEAVY_CONTACT, LIGHT_CONTACT, LUNGE_CONTACT,
    },
    Actor, Arena,
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::{mesh::PrimitiveTopology, view::NoFrustumCulling},
};

#[derive(Component)]
pub(super) struct CombatWeaponJoint(pub Actor);
#[derive(Component)]
pub(super) struct ChargeOrb;

#[derive(Clone, Copy)]
struct Swath {
    base: Vec3,
    tip: Vec3,
    age: f32,
}

#[derive(Resource)]
pub(super) struct Effects {
    ribbons: [Handle<Mesh>; 2],
    samples: [Vec<Swath>; 2],
    spark_mesh: Handle<Mesh>,
    dust_mesh: Handle<Mesh>,
    gold: Handle<StandardMaterial>,
    violet: Handle<StandardMaterial>,
    rune_colors: [Handle<StandardMaterial>; 4],
    dust: Handle<StandardMaterial>,
    trail_reported: [bool; 2],
    ribbon_visible: [bool; 2],
    pub mage_tip: Option<Vec3>,
    skill_arrow: Handle<Mesh>,
    skill_arrow_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(super) struct Particle {
    age: f32,
    duration: f32,
    speed: Vec3,
    size: Vec3,
}

pub(super) fn setup(
    mut commands: Commands,
    arena: Res<Arena>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ribbon_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let ribbons = std::array::from_fn(|_| {
        let mesh = meshes.add(empty_mesh());
        commands.spawn((
            Name::new("Actual animated weapon ribbon"),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(ribbon_material.clone()),
            Transform::IDENTITY,
            NoFrustumCulling,
        ));
        mesh
    });
    let spark_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let dust_mesh = meshes.add(Sphere::new(1.0).mesh().uv(8, 4));
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.70, 0.27),
        emissive: Color::srgb(1.0, 0.50, 0.12).to_linear(),
        unlit: true,
        ..default()
    });
    let violet = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.52, 1.0),
        emissive: Color::srgb(0.74, 0.37, 1.0).to_linear(),
        unlit: true,
        ..default()
    });
    let rune_colors = [
        Color::srgb(0.95, 0.12, 0.2),
        Color::srgb(1.0, 0.36, 0.05),
        Color::srgb(0.3, 0.82, 1.0),
        Color::srgb(0.36, 0.93, 0.25),
    ]
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            ..default()
        })
    });
    let dust = materials.add(StandardMaterial {
        base_color: Color::srgba(0.62, 0.54, 0.40, 0.30),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Name::new("Magic charge at staff tip"),
        ChargeOrb,
        Mesh3d(dust_mesh.clone()),
        MeshMaterial3d(violet.clone()),
        Transform::from_scale(Vec3::splat(0.01)),
        Visibility::Hidden,
    ));
    if (arena.duel.mage && arena.duel.mini) || arena.duel.boss {
        setup_meteor_visuals(
            &mut commands,
            &mut meshes,
            &mut materials,
            if arena.duel.is_king() {
                super::duel::GroundHazard::Rift
            } else {
                arena.duel.ground_hazard()
            },
        );
    }
    setup_ultimate_visuals(&mut commands, &mut meshes, &mut materials, arena.duel.class);
    let skill_arrow = meshes.add(skill_arrow_mesh());
    let skill_arrow_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.insert_resource(Effects {
        ribbons,
        samples: std::array::from_fn(|_| Vec::with_capacity(12)),
        spark_mesh,
        dust_mesh,
        gold,
        violet,
        rune_colors,
        dust,
        trail_reported: [false; 2],
        ribbon_visible: [false; 2],
        mage_tip: None,
        skill_arrow,
        skill_arrow_material,
    });
}
fn empty_mesh() -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0, 0.0, 0.0, 0.0]; 3]);
    m
}
fn trail_contact(a: Action) -> Option<f32> {
    match a.pose {
        Move::Ultimate(FighterClass::Samurai | FighterClass::Barbarian) => match a.pose {
            Move::Ultimate(c) => c
                .ultimate_times()
                .iter()
                .map(|(t, _)| *t)
                .min_by(|x, y| (a.elapsed - *x).abs().total_cmp(&(a.elapsed - *y).abs())),
            _ => None,
        },
        Move::Light(_) => Some(LIGHT_CONTACT),
        Move::Dash => Some(0.235),
        Move::Heavy => Some(HEAVY_CONTACT),
        Move::Lunge => Some(LUNGE_CONTACT),
        Move::CloseSlash(1) => Some(CLOSE_CONTACT_1),
        Move::CloseSlash(_) => Some(CLOSE_CONTACT_2),
        Move::AreaWindup => Some(ENEMY_AREA_CONTACT),
        Move::Cleave => Some(CLEAVE_CONTACT),
        Move::Windup => Some(0.57),
        _ => None,
    }
}
/// Sample the genuine animated weapon hand after transform propagation; trails
/// are drawn between successive blade positions, not a static circle.
pub(super) fn weapon_ribbons(
    time: Res<Time>,
    mut effects: ResMut<Effects>,
    arena: Res<Arena>,
    joints: Query<(&CombatWeaponJoint, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut charge: Query<(&mut Transform, &mut Visibility), With<ChargeOrb>>,
) {
    let dt = time.delta_secs().min(0.05);
    effects.mage_tip = None;
    if let Ok((_, mut vis)) = charge.get_single_mut() {
        *vis = Visibility::Hidden;
    }
    for chain in &mut effects.samples {
        for s in chain.iter_mut() {
            s.age += dt;
        }
        chain.retain(|s| s.age < 0.145);
    }
    for (joint, tr) in &joints {
        let index = joint.0.index();
        let a = if index == 0 {
            arena.duel.player
        } else {
            arena.duel.target
        };
        let caster = if index == 0 {
            matches!(arena.duel.class, FighterClass::Mage | FighterClass::Archer)
        } else {
            arena.duel.mage || arena.duel.queen
        };
        if index == 0 && arena.duel.class == FighterClass::Mage {
            let tip = tr.transform_point(Vec3::new(
                0.0,
                0.04,
                if arena.duel.weapon == super::duel::Weapon::Orb {
                    0.32
                } else {
                    0.92
                },
            ));
            effects.mage_tip = Some(tip);
            let windup = match a.pose {
                Move::Shoot(shot) if a.elapsed < a.shot_contact(shot) => {
                    Some((a.elapsed / a.shot_contact(shot)).clamp(0.0, 1.0))
                }
                Move::Heavy if a.elapsed < HEAVY_CONTACT => {
                    Some((a.elapsed / HEAVY_CONTACT).clamp(0.0, 1.0))
                }
                Move::Parry => Some((1.0 - a.elapsed / a.duration()).clamp(0.0, 1.0)),
                _ => None,
            };
            if let Some(strength) = windup {
                if let Ok((mut trans, mut vis)) = charge.get_single_mut() {
                    trans.translation = tip;
                    trans.scale = Vec3::splat(0.045 + strength * 0.13);
                    *vis = Visibility::Inherited;
                }
            }
        }
        let active = !caster
            && !arena.duel.won
            && !arena.duel.lost
            && trail_contact(a).is_some_and(|at| a.elapsed > at - 0.16 && a.elapsed < at + 0.12);
        // Current blade/haft is mounted on the armature's +Z axis.
        if active {
            let base = tr.transform_point(Vec3::new(0.0, 0.04, 0.18));
            let tip = tr.transform_point(Vec3::new(
                0.0,
                0.04,
                if arena.duel.class == FighterClass::Barbarian && index == 0 {
                    0.72
                } else {
                    1.0
                },
            ));
            let chain = &mut effects.samples[index];
            if chain.last().is_none_or(|s| s.tip.distance(tip) > 0.025) {
                if chain.len() == 12 {
                    chain.remove(0);
                }
                chain.push(Swath {
                    base,
                    tip,
                    age: 0.0,
                });
            }
        }
        let chain = &effects.samples[index];
        let tint = if index == 0 {
            if a.linked {
                [0.62, 0.88, 1.0]
            } else if arena.duel.class == FighterClass::Barbarian {
                [1.0, 0.40, 0.13]
            } else {
                [1.0, 0.85, 0.42]
            }
        } else {
            [1.0, 0.19, 0.13]
        };
        let mut positions = Vec::with_capacity(chain.len() * 6);
        let mut colors = Vec::with_capacity(chain.len() * 6);
        for pair in chain.windows(2) {
            let a = pair[0];
            let b = pair[1];
            // Discontinuous poses (restart/teleport) must never draw across the room.
            if a.tip.distance(b.tip) > 1.65 {
                continue;
            }
            for (p, age, edge) in [
                (a.base, a.age, false),
                (a.tip, a.age, true),
                (b.tip, b.age, true),
                (a.base, a.age, false),
                (b.tip, b.age, true),
                (b.base, b.age, false),
            ] {
                let fade = (1.0 - age / 0.145).clamp(0.0, 1.0);
                positions.push(p.to_array());
                colors.push([
                    tint[0],
                    tint[1],
                    tint[2],
                    fade * if edge { 0.80 } else { 0.14 },
                ]);
            }
        }
        if positions.len() > 0 && !effects.trail_reported[index] {
            effects.trail_reported[index] = true;
            info!(
                "Combat ribbon: {} animated blade vertices ({})",
                positions.len(),
                if index == 0 { "player" } else { "enemy" }
            );
        }
        let visible = !positions.is_empty();
        if !visible && !effects.ribbon_visible[index] {
            continue;
        }
        effects.ribbon_visible[index] = visible;
        if let Some(mesh) = meshes.get_mut(&effects.ribbons[index]) {
            if positions.is_empty() {
                positions.extend([[0.0, 0.0, 0.0]; 3]);
                colors.extend([[0.0, 0.0, 0.0, 0.0]; 3]);
            }
            let len = positions.len();
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; len]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        }
    }
}
pub(super) fn reflected_arrow(effects: &Effects, magic: bool) -> Handle<StandardMaterial> {
    if magic {
        effects.violet.clone()
    } else {
        effects.rune_colors[0].clone()
    }
}

pub(super) fn rune_arrow(
    effects: &Effects,
    rune: super::duel::Rune,
) -> Option<Handle<StandardMaterial>> {
    use super::duel::Rune;
    let index = match rune {
        Rune::Blood => 0,
        Rune::Ember => 1,
        Rune::Frost => 2,
        Rune::Venom => 3,
        Rune::None => return None,
    };
    Some(effects.rune_colors[index].clone())
}

pub(super) fn rune_burst(
    commands: &mut Commands,
    effects: &Effects,
    center: Vec3,
    rune: super::duel::Rune,
) {
    use super::duel::Rune;
    let color = match rune {
        Rune::Blood => 0,
        Rune::Ember => 1,
        Rune::Frost => 2,
        Rune::Venom => 3,
        _ => return,
    };
    for i in 0..8 {
        let angle = i as f32 * 2.399963;
        let dir = Vec3::new(angle.cos(), 0.35 + (i % 3) as f32 * 0.25, angle.sin()).normalize();
        let size = Vec3::new(0.045, 0.045, 0.15);
        commands.spawn((
            Name::new("Rune effect"),
            Particle {
                age: 0.0,
                duration: 0.42,
                speed: dir * 2.0,
                size,
            },
            Mesh3d(effects.spark_mesh.clone()),
            MeshMaterial3d(effects.rune_colors[color].clone()),
            Transform::from_translation(center)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
                .with_scale(size),
        ));
    }
}

pub(super) fn burst(
    commands: &mut Commands,
    effects: &Effects,
    center: Vec3,
    power: bool,
    magic: bool,
) {
    let n = if power { 12 } else { 7 };
    for i in 0..n {
        let angle = i as f32 * 2.399963;
        let dir = Vec3::new(angle.cos(), 0.45 + (i % 3) as f32 * 0.32, angle.sin()).normalize();
        let size = Vec3::new(0.026, 0.026, if power { 0.19 } else { 0.10 });
        let speed = dir * if power { 3.1 } else { 2.1 };
        commands.spawn((
            Name::new("Contact sparks"),
            Particle {
                age: 0.0,
                duration: if power { 0.31 } else { 0.22 },
                speed,
                size,
            },
            Mesh3d(effects.spark_mesh.clone()),
            MeshMaterial3d(if magic {
                effects.violet.clone()
            } else {
                effects.gold.clone()
            }),
            Transform::from_translation(center)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
                .with_scale(size),
        ));
    }
}
pub(super) fn dust(commands: &mut Commands, effects: &Effects, center: Vec3, back: Vec3) {
    for i in 0..5 {
        let angle = i as f32 * 2.399963;
        let dir = Vec3::new(angle.cos(), 0.20, angle.sin()) * 0.7 + back;
        let size = Vec3::splat(0.11 + (i % 3) as f32 * 0.035).with_y(0.06);
        commands.spawn((
            Name::new("Footwork dust"),
            Particle {
                age: 0.0,
                duration: 0.26,
                speed: dir,
                size,
            },
            Mesh3d(effects.dust_mesh.clone()),
            MeshMaterial3d(effects.dust.clone()),
            Transform::from_translation(center + Vec3::Y * 0.07).with_scale(size),
        ));
    }
}
pub(super) fn update_particles(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut fx, mut tr) in &mut q {
        fx.age += dt;
        if fx.age >= fx.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let u = fx.age / fx.duration;
        tr.translation += fx.speed * dt * (1.0 - u * 0.6);
        tr.scale = fx.size * (1.0 - u).max(0.01);
    }
}
pub(super) fn impact_class(a: Action, class: FighterClass) -> (bool, bool) {
    let power = matches!(
        a.pose,
        Move::Heavy
            | Move::Dash
            | Move::Light(3)
            | Move::Cleave
            | Move::Nova
            | Move::Shoot(Shot::Pierce | Shot::Volley)
    );
    (power, class == FighterClass::Mage)
}

pub(super) fn area_burst(
    commands: &mut Commands,
    effects: &Effects,
    center: Vec3,
    radius: f32,
    magic: bool,
) {
    for i in 0..12 {
        let angle = i as f32 * std::f32::consts::TAU / 12.0;
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        let size = Vec3::new(0.026, 0.07, 0.26);
        commands.spawn((
            Name::new("Actual skill impact wave"),
            Particle {
                age: 0.0,
                duration: 0.29,
                speed: dir * (radius * 2.7),
                size,
            },
            Mesh3d(effects.spark_mesh.clone()),
            MeshMaterial3d(if magic {
                effects.violet.clone()
            } else {
                effects.gold.clone()
            }),
            Transform::from_translation(center + dir * (radius * 0.36) + Vec3::Y * 0.12)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
                .with_scale(size),
        ));
    }
}

#[derive(Component)]
pub(super) struct MeteorVisual {
    index: usize,
    kind: MeteorKind,
}
#[derive(Clone, Copy)]
enum MeteorKind {
    Ring,
    Disk,
    Core,
    Glow,
    Trail,
    RiftStrip,
    RiftLeft,
    RiftRight,
    RiftImpact,
    OrbitBand,
    OrbitOuter,
    OrbitInner,
    OrbitFall,
    RotWarning,
    RotWarningRim,
    RotPool,
    RotPoolRim,
    CoreBeacon,
    RootSpoke,
}

/// A low-cost, tapered branching root silhouette in the ground plane. The
/// whole mesh grows outward during the actual rooted slam tell.
fn rot_root_mesh() -> Mesh {
    let mut verts = Vec::<[f32; 3]>::new();
    let mut ribbon = |path: &[(f32, f32, f32)]| {
        for pair in path.windows(2) {
            let (ax, az, aw) = pair[0];
            let (bx, bz, bw) = pair[1];
            let n = Vec2::new(-(bz - az), bx - ax).normalize_or_zero();
            let a = [ax + n.x * aw, 0.0, az + n.y * aw];
            let b = [ax - n.x * aw, 0.0, az - n.y * aw];
            let c = [bx + n.x * bw, 0.0, bz + n.y * bw];
            let d = [bx - n.x * bw, 0.0, bz - n.y * bw];
            verts.extend_from_slice(&[a, b, c, c, b, d]);
        }
    };
    ribbon(&[
        (0., 0., 0.055),
        (-0.02, 0.25, 0.044),
        (0.08, 0.45, 0.038),
        (-0.07, 0.70, 0.022),
        (0.11, 0.99, 0.003),
    ]);
    ribbon(&[
        (-0.02, 0.25, 0.030),
        (-0.24, 0.39, 0.021),
        (-0.33, 0.64, 0.004),
    ]);
    ribbon(&[
        (0.08, 0.45, 0.027),
        (0.32, 0.59, 0.016),
        (0.42, 0.74, 0.003),
    ]);
    ribbon(&[
        (-0.07, 0.70, 0.015),
        (-0.24, 0.84, 0.010),
        (-0.24, 0.94, 0.002),
    ]);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; verts.len()]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, verts);
    mesh
}

fn setup_meteor_visuals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    hazard: super::duel::GroundHazard,
) {
    // All three share meshes/materials: a bounded 15 drawables, no shadow/light costs.
    let ring = meshes.add(Torus::new(0.94, 1.0));
    let disk = meshes.add(Cylinder::new(1.0, 0.012));
    let core = meshes.add(Sphere::new(1.0).mesh().uv(10, 5));
    let mat = |materials: &mut Assets<StandardMaterial>, color: Color, blend: bool| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: if blend {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            cull_mode: None,
            ..default()
        })
    };
    let rim = mat(materials, Color::srgb(1.0, 0.24, 0.06), false);
    let danger = mat(materials, Color::srgba(1.0, 0.17, 0.035, 0.23), true);
    let rock = mat(materials, Color::srgb(0.92, 0.24, 0.055), false);
    let glow = mat(materials, Color::srgb(1.0, 0.75, 0.22), false);
    let trail = mat(materials, Color::srgba(1.0, 0.43, 0.07, 0.46), true);
    use super::duel::{GroundHazard, ORBIT_INNER, ORBIT_OUTER};
    if hazard != GroundHazard::Meteor {
        let block = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        let stripe = mat(materials, Color::srgba(1.0, 0.28, 0.04, 0.34), true);
        let edge = mat(materials, Color::srgb(1.0, 0.62, 0.12), false);
        let blast = mat(materials, Color::srgb(0.65, 0.94, 0.23), false);
        if hazard == GroundHazard::Rift {
            let rot_warning = mat(materials, Color::srgba(1.0, 0.63, 0.08, 0.24), true);
            let rot_rim = mat(materials, Color::srgb(1.0, 0.74, 0.18), false);
            let rot_pool = mat(materials, Color::srgba(0.33, 0.74, 0.07, 0.39), true);
            let pool_rim = mat(materials, Color::srgb(0.64, 0.94, 0.19), false);
            let branching_roots = meshes.add(rot_root_mesh());
            let root_color = mat(materials, Color::srgb(0.60, 0.78, 0.16), false);
            for index in 0..3 {
                commands.spawn((
                    Name::new("Rooted King branching ground roots"),
                    MeteorVisual {
                        index,
                        kind: MeteorKind::RootSpoke,
                    },
                    Mesh3d(branching_roots.clone()),
                    MeshMaterial3d(root_color.clone()),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ));
                for (kind, mesh, material, name) in [
                    (
                        MeteorKind::RotWarning,
                        disk.clone(),
                        rot_warning.clone(),
                        "Corruption warning ground",
                    ),
                    (
                        MeteorKind::RotWarningRim,
                        ring.clone(),
                        rot_rim.clone(),
                        "Corruption warning edge",
                    ),
                    (
                        MeteorKind::RotPool,
                        disk.clone(),
                        rot_pool.clone(),
                        "Persistent corruption ground",
                    ),
                    (
                        MeteorKind::RotPoolRim,
                        ring.clone(),
                        pool_rim.clone(),
                        "Persistent corruption edge",
                    ),
                ] {
                    commands.spawn((
                        Name::new(name),
                        MeteorVisual { index, kind },
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                    ));
                }
            }
            commands.spawn((
                Name::new("Exposed King core beacon"),
                MeteorVisual {
                    index: 0,
                    kind: MeteorKind::CoreBeacon,
                },
                Mesh3d(ring.clone()),
                MeshMaterial3d(glow.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ));
        }
        let orbit_band = if hazard == GroundHazard::Orbit {
            let mut verts = Vec::new();
            for i in 0..48 {
                let a = i as f32 * std::f32::consts::TAU / 48.0;
                let b = (i + 1) as f32 * std::f32::consts::TAU / 48.0;
                let pt = |r: f32, angle: f32| [r * angle.cos(), 0.0, r * angle.sin()];
                verts.extend_from_slice(&[
                    pt(ORBIT_INNER, a),
                    pt(ORBIT_OUTER, a),
                    pt(ORBIT_OUTER, b),
                    pt(ORBIT_INNER, a),
                    pt(ORBIT_OUTER, b),
                    pt(ORBIT_INNER, b),
                ]);
            }
            let mut m = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            );
            m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; verts.len()]);
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, verts);
            Some(meshes.add(m))
        } else {
            None
        };
        let violet_danger = mat(materials, Color::srgba(0.78, 0.2, 1.0, 0.32), true);
        let violet_edge = mat(materials, Color::srgb(0.95, 0.6, 1.0), false);
        let orbit_disk = meshes.add(Cylinder::new(1.0, 0.012));
        for index in 0..3 {
            let variants = if let Some(band) = &orbit_band {
                [
                    (
                        MeteorKind::OrbitBand,
                        if index == 1 {
                            orbit_disk.clone()
                        } else {
                            band.clone()
                        },
                        violet_danger.clone(),
                        "Orbit danger annulus",
                    ),
                    (
                        MeteorKind::OrbitOuter,
                        ring.clone(),
                        violet_edge.clone(),
                        "Orbit outer boundary",
                    ),
                    (
                        MeteorKind::OrbitInner,
                        ring.clone(),
                        violet_edge.clone(),
                        "Orbit safe center boundary",
                    ),
                    (
                        MeteorKind::OrbitFall,
                        ring.clone(),
                        violet_edge.clone(),
                        "Descending lunar seal",
                    ),
                ]
            } else {
                [
                    (
                        MeteorKind::RiftStrip,
                        block.clone(),
                        stripe.clone(),
                        "Rift rectangular warning",
                    ),
                    (
                        MeteorKind::RiftLeft,
                        block.clone(),
                        edge.clone(),
                        "Rift left boundary",
                    ),
                    (
                        MeteorKind::RiftRight,
                        block.clone(),
                        edge.clone(),
                        "Rift right boundary",
                    ),
                    (
                        MeteorKind::RiftImpact,
                        block.clone(),
                        blast.clone(),
                        "Rot shard rising line",
                    ),
                ]
            };
            for (kind, mesh, material, name) in variants {
                commands.spawn((
                    Name::new(name),
                    MeteorVisual { index, kind },
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ));
            }
        }
        return;
    }
    for index in 0..3 {
        for (kind, mesh, material, name) in [
            (
                MeteorKind::Ring,
                ring.clone(),
                rim.clone(),
                "Meteor radius ring",
            ),
            (
                MeteorKind::Disk,
                disk.clone(),
                danger.clone(),
                "Meteor marked ground",
            ),
            (
                MeteorKind::Core,
                core.clone(),
                rock.clone(),
                "Falling meteor",
            ),
            (
                MeteorKind::Glow,
                core.clone(),
                glow.clone(),
                "Meteor glowing heart",
            ),
            (
                MeteorKind::Trail,
                core.clone(),
                trail.clone(),
                "Meteor falling trail",
            ),
        ] {
            commands.spawn((
                Name::new(name),
                MeteorVisual { index, kind },
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                Visibility::Hidden,
            ));
        }
    }
}

pub(super) fn update_meteors(
    arena: Res<Arena>,
    mut q: Query<(&MeteorVisual, &mut Transform, &mut Visibility)>,
) {
    use super::duel::{
        meteor_progress, rift_angle, METEOR_FALL, METEOR_RADIUS, METEOR_WARN, ORBIT_CORE_RADIUS,
        ORBIT_INNER, ORBIT_OUTER, RIFT_HALF_LENGTH, RIFT_HALF_WIDTH,
    };
    for (visual, mut transform, mut visibility) in &mut q {
        let d = &arena.duel;
        let t = d.target.elapsed;
        let rot = super::duel::ROT_RADIUS;
        if matches!(visual.kind, MeteorKind::RootSpoke) {
            let active = d.is_king()
                && d.elite_phase() == 1
                && d.target.pose == Move::AreaWindup
                && t <= ENEMY_AREA_CONTACT + 0.13
                && !d.won
                && !d.lost;
            *visibility = if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            let radius = d.enemy_area_radius();
            let extent = radius * (t / ENEMY_AREA_CONTACT).clamp(0.03, 1.0);
            let angle = visual.index as f32 * std::f32::consts::TAU / 3.0;
            transform.translation = Vec3::new(d.target_location[0], 0.08, d.target_location[1]);
            transform.rotation = Quat::from_rotation_y(angle);
            transform.scale = Vec3::new(extent, 1.0, extent);
            continue;
        }
        if matches!(visual.kind, MeteorKind::CoreBeacon) {
            *visibility = if d.king_core && !d.won && !d.lost {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            transform.translation = Vec3::new(d.target_location[0], 0.10, d.target_location[1]);
            transform.scale = Vec3::new(1.15, 0.5, 1.15);
            continue;
        }
        if matches!(visual.kind, MeteorKind::RotPool | MeteorKind::RotPoolRim) {
            let pool = d.rot_pools[visual.index];
            *visibility = if pool.left > 0.0 && !d.won && !d.lost {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            transform.translation = Vec3::new(
                pool.center[0],
                0.052 + visual.index as f32 * 0.004,
                pool.center[1],
            );
            transform.scale = Vec3::new(rot, 1.0, rot);
            continue;
        }
        let rot_warning = matches!(
            visual.kind,
            MeteorKind::RotWarning | MeteorKind::RotWarningRim
        );
        let rift = matches!(
            visual.kind,
            MeteorKind::RiftStrip
                | MeteorKind::RiftLeft
                | MeteorKind::RiftRight
                | MeteorKind::RiftImpact
        );
        if rot_warning && d.ground_hazard() != super::duel::GroundHazard::Rot
            || rift && d.ground_hazard() != super::duel::GroundHazard::Rift
        {
            *visibility = Visibility::Hidden;
            continue;
        }
        let start = METEOR_WARN[visual.index];
        let contact = start + METEOR_FALL;
        let center = d.meteor_centers[visual.index];
        let active = d.target.pose == Move::MeteorRain
            && !d.won
            && !d.lost
            && t >= start
            && t <= contact + 0.25;
        if !active || center.is_none() {
            *visibility = Visibility::Hidden;
            continue;
        }
        let [x, z] = center.unwrap();
        let p = meteor_progress(visual.index, t);
        let landed = t >= contact;
        let pulse = ((t - contact) / 0.25).clamp(0.0, 1.0);
        let y = 5.0 * (1.0 - p).powf(1.22) + 0.16;
        *visibility = Visibility::Inherited;
        match visual.kind {
            MeteorKind::RotWarning | MeteorKind::RotWarningRim => {
                transform.translation = Vec3::new(x, 0.07 + visual.index as f32 * 0.004, z);
                transform.scale = Vec3::new(rot, 1.0, rot);
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::RotPool
            | MeteorKind::RotPoolRim
            | MeteorKind::CoreBeacon
            | MeteorKind::RootSpoke => unreachable!(),
            MeteorKind::RiftStrip
            | MeteorKind::RiftLeft
            | MeteorKind::RiftRight
            | MeteorKind::RiftImpact => {
                let angle = rift_angle(visual.index);
                let lateral = match visual.kind {
                    MeteorKind::RiftLeft => -RIFT_HALF_WIDTH,
                    MeteorKind::RiftRight => RIFT_HALF_WIDTH,
                    _ => 0.0,
                };
                transform.rotation = Quat::from_rotation_y(angle);
                let edge = matches!(visual.kind, MeteorKind::RiftLeft | MeteorKind::RiftRight);
                let impact = matches!(visual.kind, MeteorKind::RiftImpact);
                transform.translation = Vec3::new(
                    x + angle.cos() * lateral,
                    if impact {
                        0.35 * (1.0 - pulse)
                    } else {
                        0.045 + visual.index as f32 * 0.004
                    },
                    z - angle.sin() * lateral,
                );
                transform.scale = Vec3::new(
                    if edge { 0.055 } else { RIFT_HALF_WIDTH * 2.0 },
                    if impact {
                        (0.65 * (1.0 - pulse)).max(0.015)
                    } else {
                        0.018
                    },
                    RIFT_HALF_LENGTH * 2.0,
                );
                if (impact && !landed) || (!impact && landed) {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::OrbitBand => {
                transform.translation = Vec3::new(x, 0.043 + visual.index as f32 * 0.004, z);
                transform.scale = if visual.index == 1 {
                    Vec3::new(ORBIT_CORE_RADIUS, 1.0, ORBIT_CORE_RADIUS)
                } else {
                    Vec3::ONE
                };
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::OrbitOuter | MeteorKind::OrbitInner | MeteorKind::OrbitFall => {
                let radius = if visual.index == 1 {
                    ORBIT_CORE_RADIUS
                } else if matches!(visual.kind, MeteorKind::OrbitInner) {
                    ORBIT_INNER
                } else {
                    ORBIT_OUTER
                };
                let falling = matches!(visual.kind, MeteorKind::OrbitFall);
                transform.translation = Vec3::new(
                    x,
                    if falling {
                        3.7 * (1.0 - p) + 0.09
                    } else {
                        0.09 + visual.index as f32 * 0.004
                    },
                    z,
                );
                transform.scale = Vec3::new(radius, 0.7, radius);
                if falling && landed
                    || (visual.index == 1 && matches!(visual.kind, MeteorKind::OrbitInner))
                {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::Ring => {
                transform.translation = Vec3::new(x, 0.095 + 0.003 * visual.index as f32, z);
                // Exact radius during warning; impact ring then expands for 0.25s.
                let radius = METEOR_RADIUS * if landed { 1.0 + pulse * 0.20 } else { 1.0 };
                transform.scale = Vec3::new(radius, 0.8, radius);
            }
            MeteorKind::Disk => {
                transform.translation = Vec3::new(x, 0.042 + 0.004 * visual.index as f32, z);
                transform.scale = Vec3::new(METEOR_RADIUS, 1.0, METEOR_RADIUS);
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::Core => {
                transform.translation = Vec3::new(x, y, z);
                transform.rotation =
                    Quat::from_rotation_x(t * 2.7) * Quat::from_rotation_y(t * 2.1);
                transform.scale = Vec3::splat(0.36);
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::Glow => {
                transform.translation = Vec3::new(x + 0.08, y - 0.08, z + 0.10);
                transform.scale = Vec3::splat(0.27);
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
            MeteorKind::Trail => {
                transform.translation = Vec3::new(x, y + 0.48, z);
                transform.scale = Vec3::new(0.22, 0.78, 0.22);
                if landed {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }
}

/// Reusable fixed-budget effects for the four class ultimates. They are placed
/// in world space, not screen overlays; no added lights or simulation objects.
#[derive(Component)]
pub(super) struct UltimateVisual(usize);
#[derive(Component)]
pub(super) struct UltimateLight;
// A swept crescent mesh, tapering to a real blade-like rim at both ends.
fn moon_crescent() -> Mesh {
    let mut vertices = Vec::new();
    let mut colors = Vec::new();
    let n = 32;
    let sample = |i: usize, outer: bool| {
        let t = i as f32 / n as f32;
        let angle = (t - 0.5) * 2.65;
        let width = (std::f32::consts::PI * t).sin() * 0.32;
        let r = if outer { 1.0 } else { 1.0 - width };
        (
            [r * angle.sin(), 0.0, r * angle.cos()],
            if outer {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.16, 0.55, 0.95, 1.0]
            },
        )
    };
    for i in 0..n {
        for (j, outer) in [
            (i, false),
            (i, true),
            (i + 1, true),
            (i, false),
            (i + 1, true),
            (i + 1, false),
        ] {
            let (v, c) = sample(j, outer);
            vertices.push(v);
            colors.push(c);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; vertices.len()],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}
fn setup_ultimate_visuals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    class: FighterClass,
) {
    let ring = meshes.add(Torus::new(0.94, 1.0));
    let core = meshes.add(Sphere::new(1.0).mesh().uv(14, 7));
    let shards = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let crescent = if class == FighterClass::Samurai {
        Some(meshes.add(moon_crescent()))
    } else {
        None
    };
    let (main, accent) = match class {
        FighterClass::Samurai => (Color::srgb(0.46, 0.82, 1.0), Color::srgb(0.98, 0.94, 1.0)),
        FighterClass::Barbarian => (Color::srgb(1.0, 0.42, 0.06), Color::srgb(1.0, 0.83, 0.20)),
        FighterClass::Archer => (Color::srgb(0.20, 0.96, 0.68), Color::srgb(0.99, 0.98, 0.56)),
        FighterClass::Mage => (Color::srgb(0.69, 0.36, 1.0), Color::srgb(1.0, 0.94, 0.72)),
    };
    let make = |materials: &mut Assets<StandardMaterial>, c| {
        materials.add(StandardMaterial {
            base_color: c,
            unlit: true,
            cull_mode: None,
            ..default()
        })
    };
    commands.spawn((
        UltimateLight,
        PointLight {
            color: main,
            intensity: 0.0,
            range: 5.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::IDENTITY,
    ));
    let main = make(materials, main);
    let accent = make(materials, accent);
    let shadow_mesh = (class == FighterClass::Archer).then(|| meshes.add(Circle::new(1.0)));
    let shadow_material = (class == FighterClass::Archer).then(|| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.015, 0.035, 0.022, 0.48),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })
    });
    for i in 0..if class == FighterClass::Archer {
        48
    } else {
        24
    } {
        let mesh = if i >= 32 {
            shadow_mesh.as_ref().unwrap().clone()
        } else if i < 2 && crescent.is_some() {
            crescent.as_ref().unwrap().clone()
        } else if i < 2 || (class == FighterClass::Archer && i >= 28) {
            ring.clone()
        } else if i == 2 {
            core.clone()
        } else {
            shards.clone()
        };
        commands.spawn((
            Name::new("Class ultimate effect"),
            UltimateVisual(i),
            Mesh3d(mesh),
            MeshMaterial3d(if i >= 32 {
                shadow_material.as_ref().unwrap().clone()
            } else if i % 2 == 0 {
                main.clone()
            } else {
                accent.clone()
            }),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }
}

pub(super) fn update_ultimates(
    arena: Res<Arena>,
    actors: Query<(&Actor, &Transform), (Without<UltimateVisual>, Without<UltimateLight>)>,
    mut q: Query<
        (&UltimateVisual, &mut Transform, &mut Visibility),
        (Without<Actor>, Without<UltimateLight>),
    >,
    mut lighting: Query<
        (&mut PointLight, &mut Transform),
        (With<UltimateLight>, Without<Actor>, Without<UltimateVisual>),
    >,
) {
    let d = &arena.duel;
    let active = matches!(d.player.pose, Move::Ultimate(_)) && !d.lost && !d.won;
    let Some((_, player)) = actors.iter().find(|(kind, _)| **kind == Actor::Player) else {
        return;
    };
    let t = d.player.elapsed;
    let class = d.class;
    let duration = class.ultimate_duration();
    let facing = arena.facing.normalize_or_zero();
    let target = Vec3::new(d.ultimate_center[0], 0.07, d.ultimate_center[1]);
    let center = if matches!(class, FighterClass::Archer | FighterClass::Mage) {
        target
    } else {
        player.translation
    };
    let impact_index = class
        .ultimate_times()
        .iter()
        .position(|(at, _)| *at + 0.20 >= t)
        .unwrap_or(class.ultimate_times().len() - 1);
    let impact_radius = d.ultimate_radius(impact_index);
    let radius_scale = impact_radius / class.ultimate_range();
    let last_hit = class
        .ultimate_times()
        .iter()
        .rev()
        .find(|(at, _)| *at <= t)
        .map(|(at, _)| *at);
    if let Ok((mut lamp, mut tr)) = lighting.get_single_mut() {
        if active {
            tr.translation = center + Vec3::Y * 2.0;
            let pulse = last_hit.map_or(0.0, |at| (1.0 - (t - at) / 0.28).clamp(0.0, 1.0));
            let base = if arena.mobile { 45000.0 } else { 80000.0 };
            lamp.intensity = base * (0.6 + (t / duration).clamp(0.0, 1.0) * 0.4)
                + if super::web::duel_flashes_enabled() {
                    base * 0.8 * pulse
                } else {
                    0.0
                };
        } else {
            lamp.intensity = 0.0;
        }
    }
    for (UltimateVisual(i), mut tr, mut vis) in &mut q {
        if class == FighterClass::Archer {
            *vis = if !d.lost
                && !d.won
                && archer_spectacle(
                    *i,
                    &mut tr,
                    d.player,
                    player.translation,
                    facing,
                    target,
                    impact_radius,
                ) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            continue;
        }
        if !active || t > duration {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        tr.rotation = Quat::IDENTITY;
        let phase = (t / duration).clamp(0.0, 1.0);
        let ring = |r: f32| Vec3::new(r, 0.7, r);
        let age = last_hit.map_or(-1.0, |at| t - at);
        match class {
            FighterClass::Samurai => {
                // Three sweeping crescents follow the actual landed contact clocks.
                if *i < 2 {
                    let hit = last_hit.map_or(0.0, |at| t - at);
                    let active = age >= 0.0 && age < 0.24;
                    let r = if active {
                        impact_radius * (0.78 + hit * 0.9)
                    } else {
                        0.72 + phase * 0.72
                    };
                    let yaw = facing.x.atan2(facing.z);
                    let tilt = [0.35, -0.46, 0.12][impact_index];
                    tr.translation = center + Vec3::Y * (0.95 + *i as f32 * 0.16);
                    tr.rotation =
                        Quat::from_rotation_y(yaw + if *i == 0 { 0.0 } else { hit * 2.7 - 0.12 })
                            * Quat::from_rotation_x(tilt);
                    tr.scale = Vec3::new(r, 1.0, r);
                } else if *i > 2 && age >= 0.0 && age < 0.24 {
                    let n = (*i - 3) as f32;
                    let angle =
                        ((n % 11.0) * 0.24 - 1.2) * if d.talents.has(13) { 1.35 } else { 1.0 };
                    let dir = Quat::from_rotation_y(angle) * facing;
                    tr.translation = center
                        + dir * (1.0 + age * 7.0) * radius_scale
                        + Vec3::Y * (0.7 + n % 3.0 * 0.21);
                    tr.rotation = Quat::from_rotation_arc(Vec3::Z, dir)
                        * Quat::from_rotation_z((n % 3.0 - 1.0) * 0.6);
                    tr.scale = Vec3::new(0.09, 0.10, 1.6 * (1.0 - age / 0.24).max(0.02));
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            FighterClass::Barbarian => {
                if *i < 2 {
                    let r = if age < 0.0 {
                        0.8 + phase * 2.7
                    } else {
                        0.9 + (age * 7.4).min(3.35)
                    };
                    tr.translation = center + Vec3::Y * (0.07 + *i as f32 * 0.08);
                    tr.scale = ring(r * radius_scale * if *i == 0 { 1.0 } else { 0.8 });
                } else if *i > 2 && age >= 0.0 && age < 0.56 {
                    let n = (*i - 3) as f32;
                    let a = (n % 11.0) * 0.571;
                    let dir = Vec3::new(a.sin(), 0.0, a.cos());
                    if n < 11.0 {
                        tr.translation = center + dir * impact_radius * 0.5 + Vec3::Y * 0.08;
                        tr.rotation = Quat::from_rotation_y(a);
                        tr.scale = Vec3::new(0.085, 0.035, impact_radius * (0.35 + age * 1.1));
                        continue;
                    }
                    tr.translation = center
                        + dir * (0.6 + age * 5.6) * radius_scale
                        + Vec3::Y * (0.08 + (age * 14.0).sin().max(0.0) * 0.45);
                    tr.rotation = Quat::from_rotation_y(a) * Quat::from_rotation_z(age * 3.0);
                    tr.scale = Vec3::new(0.24, 0.42, 0.7) * (1.0 - age / 0.56).max(0.03);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            FighterClass::Archer => unreachable!(),
            FighterClass::Mage => {
                if *i < 2 {
                    let r = if t < 1.34 {
                        impact_radius * if *i == 0 { 1.0 } else { 0.52 }
                    } else {
                        (0.7 + ((t - 1.34) * 8.0).min(3.5)) * radius_scale
                    };
                    tr.translation = center
                        + Vec3::Y
                            * (if *i == 0 {
                                0.07
                            } else {
                                1.5 + 0.35 * (t * 4.0).cos()
                            });
                    tr.scale = ring(r);
                    if *i == 1 {
                        tr.rotation =
                            Quat::from_rotation_z(t * 1.8) * Quat::from_rotation_y(t * 3.2);
                    }
                } else if *i == 2 {
                    if t > 1.34 {
                        *vis = Visibility::Hidden;
                        continue;
                    }
                    let fall = ((t - 0.75) / 0.59).clamp(0.0, 1.0);
                    tr.translation = center + Vec3::Y * (3.6 * (1.0 - fall) + 0.4);
                    tr.scale = Vec3::splat(0.18 + 0.84 * (t / 1.1).min(1.0));
                } else {
                    let n = (*i - 3) as f32;
                    if n < 6.0 && t <= 1.34 {
                        let fall = ((t - 0.75) / 0.59).clamp(0.0, 1.0);
                        let a = n * std::f32::consts::TAU / 6.0 + t * 3.0;
                        tr.translation = center
                            + Vec3::new(a.cos() * 0.46, 3.8 * (1.0 - fall) + 1.4, a.sin() * 0.46);
                        tr.rotation = Quat::IDENTITY;
                        tr.scale = Vec3::new(0.13, 1.5 + fall * 0.65, 0.13);
                        continue;
                    }
                    let a = n * 0.571 + t * 1.6;
                    let r = if t < 1.34 {
                        1.9 * (1.0 - phase * 0.55)
                    } else {
                        0.5 + ((t - 1.34) * 6.0).min(3.2)
                    };
                    let dir = Vec3::new(a.cos(), 0.0, a.sin());
                    tr.translation = center
                        + dir * r
                        + Vec3::Y
                            * (if t < 1.34 {
                                2.0 + (t * 11.0 + n).sin() * 0.7
                            } else {
                                0.2 + phase * 0.5
                            });
                    tr.rotation = Quat::from_rotation_arc(Vec3::Z, dir);
                    tr.scale = Vec3::new(0.12, 0.12, if t < 1.34 { 0.9 } else { 1.45 });
                }
            }
        }
    }
}

// A reusable pool; visuals only, no extra hitboxes or phantom projectiles.
// Shot waves are aligned to the actual charge/release times (including quick draw).
fn archer_spectacle(
    i: usize,
    tr: &mut Transform,
    action: Action,
    player: Vec3,
    facing: Vec3,
    target: Vec3,
    radius: f32,
) -> bool {
    let t = action.elapsed;
    let origin = player + Vec3::Y * 1.14 + facing * 0.53;
    let front = Quat::from_rotation_arc(Vec3::Y, facing);
    let beam = |tr: &mut Transform, pos, direction, width, length| {
        tr.translation = pos;
        tr.rotation = Quat::from_rotation_arc(Vec3::Z, direction);
        tr.scale = Vec3::new(width, width, length);
    };
    tr.rotation = Quat::IDENTITY;
    match action.pose {
        Move::Shoot(shot @ (Shot::Pierce | Shot::Volley)) => {
            let at = action.shot_contact(shot);
            let waves = if shot == Shot::Volley && action.duration() > at + 0.5 {
                3
            } else {
                1
            };
            let wave = (((t - at).max(0.0) / 0.26).floor() as usize).min(waves - 1);
            let release = at + wave as f32 * 0.26;
            let age = t - release;
            let charge = (if wave == 0 {
                t / at
            } else {
                (t - (release - 0.26)) / 0.26
            })
            .clamp(0.0, 1.0);
            let pierce = shot == Shot::Pierce;
            if i < 2 {
                let r = if age < 0.0 {
                    0.76 - charge * 0.18 + i as f32 * 0.15
                } else {
                    0.35 + age * 4.6 + i as f32 * 0.20
                };
                tr.translation = origin
                    + facing
                        * (if age < 0.0 {
                            -0.15 + i as f32 * 0.28
                        } else {
                            age * 8.0
                        });
                tr.rotation = front * Quat::from_rotation_y(t * 3.0);
                tr.scale = Vec3::new(r, 1.1, r);
                return true;
            }
            if i == 2 {
                if age >= 0.22 {
                    return false;
                }
                tr.translation = origin + facing * 0.20;
                tr.scale = Vec3::splat(if age < 0.0 {
                    0.09 + charge * 0.25
                } else {
                    0.65 * (1.0 - age / 0.22).max(0.04)
                });
                return true;
            }
            // Inward sparks during the draw; the long projectile shafts themselves are
            // drawn by the real Flight entities, never by speculative hit locations.
            if age < 0.0 && i < 15 {
                let a = (i - 3) as f32 * 2.4 + t * 8.0;
                let local = Vec3::new(a.cos(), a.sin(), 0.0);
                let lateral = Quat::from_rotation_arc(Vec3::Z, facing) * local;
                let r = 0.25 + 0.65 * (1.0 - charge);
                let dir = (facing + lateral * 0.5).normalize();
                beam(
                    tr,
                    origin + lateral * r - facing * (0.2 + 0.3 * charge),
                    dir,
                    0.055,
                    0.18 + charge * 0.45,
                );
                return true;
            }
            if age >= 0.0 && age < 0.23 && i >= 3 && i < 18 {
                let angles = action.projectile_angles(shot);
                let lane = (i - 3) % angles.len();
                let layer = (i - 3) / angles.len();
                if layer > 2 {
                    return false;
                }
                let dir = Quat::from_rotation_y(angles[lane]) * facing;
                // Streak only at the muzzle; release particles will follow the actual direction.
                let length = (if pierce { 2.1 } else { 1.25 }) * (1.0 - age / 0.23).max(0.05);
                beam(
                    tr,
                    origin
                        + dir * (length * 0.5 + age * 7.0)
                        + Vec3::Y * (layer as f32 - 1.0) * 0.065,
                    dir,
                    if layer == 0 { 0.13 } else { 0.045 },
                    length,
                );
                return true;
            }
            false
        }
        Move::Ultimate(FighterClass::Archer) => {
            let times = FighterClass::Archer.ultimate_times();
            // The dark moving dots double as a visual reminder that the arrows
            // land inside the already marked gameplay disk, never outside it.
            if i >= 32 {
                let Some((at, _)) = times.iter().find(|(at, _)| *at >= t) else {
                    return false;
                };
                let n = (i - 32) as f32;
                let lead = if *at == times[0].0 { 0.53 } else { 0.29 };
                let start = *at - lead + (n % 4.0) * 0.023;
                if t < start {
                    return false;
                }
                let p = ((t - start) / (*at - start)).clamp(0.0, 1.0);
                let a = n * 2.39996;
                let radial = Vec3::new(a.cos(), 0.0, a.sin());
                let r = radius * (0.14 + 0.78 * ((n * 0.618).fract()));
                tr.translation = target + radial * r * (0.75 + 0.25 * p) + Vec3::Y * 0.018;
                tr.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                tr.scale = Vec3::new(0.07 + p * 0.18, 0.12 + p * 0.12, 1.0);
                return true;
            }
            let next = times.iter().find(|(at, _)| *at >= t);
            let previous = times.iter().rev().find(|(at, _)| *at <= t);
            let age = previous.map_or(-1.0, |(at, _)| t - *at);
            if i == 0 || i == 1 {
                tr.translation = target + Vec3::Y * (0.08 + i as f32 * 0.10);
                let r = if i == 0 {
                    radius
                } else {
                    radius * (0.7 + 0.10 * (t * 9.0).sin())
                };
                tr.scale = Vec3::new(r, 1.4, r);
                return true;
            }
            if i == 2 {
                tr.translation = target + Vec3::Y * (3.25 + 0.35 * (t * 4.0).sin());
                tr.scale = Vec3::splat(0.48 + 0.20 * (t * 11.0).sin().abs());
                return t < times.last().unwrap().0;
            }
            if i >= 28 {
                if i == 28 || i == 29 {
                    tr.translation = target + Vec3::Y * (3.5 + (i - 28) as f32 * 0.35);
                    tr.rotation = Quat::from_rotation_y(t * 4.0)
                        * Quat::from_rotation_z(0.32 * ((i - 28) as f32 * 2.0 - 1.0));
                    tr.scale = Vec3::new(radius * 0.84, 1.4, radius * 0.84);
                    return t < times.last().unwrap().0 + 0.12;
                }
                if age < 0.0 || age > 0.29 {
                    return false;
                }
                tr.translation = target + Vec3::Y * (0.18 + (i - 30) as f32 * 0.22);
                let r = radius * (0.30 + age * 2.7).min(1.0);
                tr.scale = Vec3::new(r, 1.35, r);
                return true;
            }
            let n = (i - 3) as f32;
            let a = n * 2.39996;
            let radial = Vec3::new(a.cos(), 0.0, a.sin());
            let r = radius * (0.14 + 0.78 * ((n * 0.618).fract()));
            if let Some((at, _)) = next {
                let lead = if *at == times[0].0 { 0.53 } else { 0.29 };
                let start = *at - lead + (n % 4.0) * 0.023;
                if t >= start {
                    let p = ((t - start) / (*at - start)).clamp(0.0, 1.0);
                    let dir = (Vec3::NEG_Y + radial * 0.22).normalize();
                    let length = (0.8 + 1.15 * (1.0 - p))
                        * if *at == times.last().unwrap().0 {
                            1.25
                        } else {
                            1.0
                        };
                    beam(
                        tr,
                        target
                            + radial * r * (0.75 + 0.25 * p)
                            + Vec3::Y * (0.22 + 3.45 * (1.0 - p).powf(1.2)),
                        dir,
                        if i % 3 == 0 { 0.13 } else { 0.065 },
                        length,
                    );
                    return true;
                }
            }
            if age >= 0.0 && age < 0.22 {
                let dir = (radial + Vec3::Y * 0.64).normalize();
                beam(
                    tr,
                    target
                        + radial * (r * 0.55 + age * 5.0).min(radius)
                        + Vec3::Y * (0.20 + age * 2.6),
                    dir,
                    0.09,
                    0.78 * (1.0 - age / 0.22),
                );
                return true;
            }
            false
        }
        _ => false,
    }
}

// Actual traveling Q/E projectile mesh, aligned along its +Z flight axis. Its
// gold-white tip and teal tapered wake are readable at the game's camera distance.
fn skill_arrow_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    let rings = [
        (-1.35, 0.006, [0.09, 0.70, 0.55, 1.0]),
        (-0.85, 0.032, [0.15, 0.95, 0.74, 1.0]),
        (0.25, 0.065, [0.65, 1.0, 0.86, 1.0]),
        (0.52, 0.105, [1.0, 0.92, 0.38, 1.0]),
        (0.84, 0.002, [1.0, 1.0, 0.90, 1.0]),
    ];
    let vertex = |r: usize, side: usize| {
        let angle = side as f32 * std::f32::consts::TAU / 6.0;
        let (z, width, color) = rings[r];
        (
            [width * angle.cos(), width * angle.sin(), z],
            color,
            [angle.cos(), angle.sin(), 0.0],
        )
    };
    for r in 0..rings.len() - 1 {
        for side in 0..6 {
            for (row, k) in [
                (r, side),
                (r, side + 1),
                (r + 1, side),
                (r + 1, side),
                (r, side + 1),
                (r + 1, side + 1),
            ] {
                let (p, c, n) = vertex(row, k);
                positions.push(p);
                colors.push(c);
                normals.push(n);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh
}
pub(super) fn archer_skill_projectile(
    effects: &Effects,
    shot: Shot,
) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
    matches!(shot, Shot::Pierce | Shot::Volley).then(|| {
        (
            effects.skill_arrow.clone(),
            effects.skill_arrow_material.clone(),
        )
    })
}
