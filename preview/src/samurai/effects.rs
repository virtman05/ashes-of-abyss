//! Small CPU-authored ribbons and impact particles. No added lights, textures,
//! or full-screen postprocessing; all contact effects follow actual game events.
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
    if arena.duel.mage && arena.duel.mini {
        setup_meteor_visuals(&mut commands, &mut meshes, &mut materials);
    }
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
}

fn setup_meteor_visuals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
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
    use super::duel::{meteor_progress, METEOR_FALL, METEOR_RADIUS, METEOR_WARN};
    for (visual, mut transform, mut visibility) in &mut q {
        let d = &arena.duel;
        let t = d.target.elapsed;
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
