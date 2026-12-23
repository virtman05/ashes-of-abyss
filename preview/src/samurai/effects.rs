//! Small CPU-authored ribbons and impact particles. One bounded non-shadowing
//! skill light and no full-screen postprocessing; effects follow real game events.
use super::{
    duel::{
        Action, FighterClass, Move, Shot, CLEAVE_CONTACT, CLOSE_CONTACT_1, CLOSE_CONTACT_2,
        ENEMY_AREA_CONTACT, HEAVY_CONTACT, LIGHT_CONTACT, LUNGE_CONTACT,
    },
    impact_identity::ImpactKind,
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
#[derive(Component)]
pub(super) struct ChargeGlyph(usize);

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
    skill_volley: Handle<Mesh>,
    skill_lance: Handle<Mesh>,
    skill_arrow_material: Handle<StandardMaterial>,
    skill_arc: Handle<Mesh>,
    // Optional directed E contact meshes, built once for the equipped skill.
    skill_sector: Option<Handle<Mesh>>,
    q_sector: Option<Handle<Mesh>>,
    snare_spires: Option<Handle<Mesh>>,
    skill_crack: Handle<Mesh>,
    skill_sigil: Handle<Mesh>,
    skill_ring: Handle<Mesh>,
    ranged_accents: [Handle<Mesh>; 8],
    ranged_accent_material: Handle<StandardMaterial>,
    skill_tints: [Handle<StandardMaterial>; 4],
}

#[derive(Component)]
pub(super) struct Particle {
    age: f32,
    duration: f32,
    speed: Vec3,
    size: Vec3,
}

/// Short world-space geometry emitted only when an actual action contacts or
/// a real projectile is released. These are never damage/collision objects.
#[derive(Component)]
pub(super) struct SkillPulse {
    age: f32,
    duration: f32,
    from: Vec3,
    to: Vec3,
    yaw: f32,
    lift: f32,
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
    let skill_arrow = meshes.add(skill_projectile_mesh(FlightArt::PiercingArrow));
    let skill_volley = meshes.add(skill_projectile_mesh(FlightArt::VolleyArrow));
    let skill_lance = meshes.add(skill_projectile_mesh(FlightArt::LightningLance));
    let skill_arrow_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    // Three tiny reusable geometry assets. No full-screen effects or new lights.
    let skill_arc = meshes.add(moon_crescent(false));
    let skill_sector = match arena.duel.technique {
        super::duel::Technique::LunarCleave => {
            Some(meshes.add(sector_outline_mesh(arena.duel.heavy_arc(), 0.13, false)))
        }
        super::duel::Technique::ForwardFracture => {
            Some(meshes.add(sector_fracture_mesh(arena.duel.heavy_arc())))
        }
        super::duel::Technique::SnareStar => Some(meshes.add(snare_star_mesh(false))),
        _ => None,
    };
    let q_sector = match arena.duel.q_skill {
        super::duel::QSkill::MoonCrescent => {
            Some(meshes.add(sector_outline_mesh(arena.duel.q_arc(), 0.19, false)))
        }
        super::duel::QSkill::GroundSmash => {
            Some(meshes.add(sector_fracture_mesh(arena.duel.q_arc())))
        }
        _ => None,
    };
    let snare_spires = arena
        .duel
        .snare_star()
        .then(|| meshes.add(strokes_mesh(snare_spire_vertices())));
    let skill_crack = meshes.add(fracture_mesh());
    let skill_sigil = meshes.add(sigil_mesh());
    let skill_ring = meshes.add(Torus::new(0.94, 1.0));
    let ranged_accents = std::array::from_fn(|i| meshes.add(ranged_accent_mesh(i)));
    let ranged_accent_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let skill_tints = [
        Color::srgba(0.68, 0.88, 1.0, 0.78),
        Color::srgba(1.0, 0.49, 0.16, 0.78),
        Color::srgba(0.35, 0.92, 0.70, 0.72),
        Color::srgba(0.76, 0.48, 1.0, 0.78),
    ]
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })
    });
    if arena.duel.class == FighterClass::Mage {
        for i in 0..2 {
            commands.spawn((
                Name::new("Staff tip charge glyph"),
                ChargeGlyph(i),
                Mesh3d(skill_ring.clone()),
                MeshMaterial3d(skill_tints[3].clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ));
        }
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
        skill_arrow,
        skill_volley,
        skill_lance,
        skill_arrow_material,
        skill_arc,
        skill_sector,
        q_sector,
        snare_spires,
        skill_crack,
        skill_sigil,
        skill_ring,
        ranged_accents,
        ranged_accent_material,
        skill_tints,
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
        Move::Dash => Some(a.q_contact()),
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
    mut charge: Query<(&mut Transform, &mut Visibility), (With<ChargeOrb>, Without<ChargeGlyph>)>,
    mut glyphs: Query<(&ChargeGlyph, &mut Transform, &mut Visibility), Without<ChargeOrb>>,
) {
    let dt = time.delta_secs().min(0.05);
    effects.mage_tip = None;
    if let Ok((_, mut vis)) = charge.get_single_mut() {
        *vis = Visibility::Hidden;
    }
    for (_, _, mut vis) in &mut glyphs {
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
                if matches!(a.pose, Move::Heavy | Move::Shoot(Shot::Pierce)) {
                    let axis = (tr.transform_point(Vec3::Z) - tr.translation()).normalize_or_zero();
                    if axis.length_squared() > 0.5 {
                        let base = Quat::from_rotation_arc(Vec3::Y, axis);
                        for (ChargeGlyph(i), mut glyph, mut vis) in &mut glyphs {
                            glyph.translation = tip + axis * (*i as f32 - 0.5) * 0.13;
                            glyph.rotation = base
                                * Quat::from_rotation_z(
                                    (if *i == 0 { 1.0 } else { -1.0 }) * a.elapsed * 2.8,
                                );
                            let r = 0.09 + strength * 0.19 + *i as f32 * 0.04;
                            glyph.scale = Vec3::new(r, 0.48, r);
                            *vis = Visibility::Inherited;
                        }
                    }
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
    mut q: Query<(Entity, &mut Particle, &mut Transform), Without<SkillPulse>>,
    mut pulses: Query<(Entity, &mut SkillPulse, &mut Transform), Without<Particle>>,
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
    for (entity, mut fx, mut tr) in &mut pulses {
        fx.age += dt;
        if fx.age >= fx.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let u = (fx.age / fx.duration).clamp(0.0, 1.0);
        // Brief outward travel followed by thin dissolution; preserve the
        // actual maximum gameplay radius, never grow a damaging-looking
        // circle beyond it.
        tr.scale = fx.from.lerp(fx.to, (u * 1.7).min(1.0))
            * (1.0 - ((u - 0.60) / 0.40).clamp(0.0, 1.0) * 0.95);
        tr.rotate_y(fx.yaw * dt);
        tr.translation.y += fx.lift * dt;
    }
}
// Flat strokes are authored inside a unit disk. Scaling by the actual
// collision radius keeps the effect readable without painting a false region.
fn stroke(out: &mut Vec<[f32; 3]>, a: Vec2, b: Vec2, width: f32) {
    let v = (b - a).normalize_or_zero();
    let n = Vec2::new(-v.y, v.x) * width * 0.5;
    for p in [a + n, a - n, b - n, a + n, b - n, b + n] {
        out.push([p.x, 0.0, p.y]);
    }
}
fn strokes_mesh(vertices: Vec<[f32; 3]>) -> Mesh {
    debug_assert!(vertices
        .iter()
        .all(|v| v[0].is_finite() && v[2].is_finite() && v[0] * v[0] + v[2] * v[2] <= 1.0001));
    let n = vertices.len();
    let mut mesh = empty_mesh();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, 1.0]; n]);
    mesh
}
// Flat +Z sector uses the exact contact dot threshold. Outer rim is
// radius 1; boundary rays use inner angular strips, so even thick strokes
// never extend beyond the damaging sector. Chord interpolation stays inside
// the convex sector (both actual arcs are less than 180 degrees).
fn sector_outline_vertices(dot: f32, width: f32, rays: bool) -> Vec<[f32; 3]> {
    assert!((0.0..1.0).contains(&dot));
    let half = dot.acos();
    let mut vertices = Vec::new();
    let polar = |r: f32, a: f32| [r * a.sin(), 0.0, r * a.cos()];
    let mut quad = |a, b, c, d| vertices.extend([a, b, c, a, c, d]);
    for i in 0..32 {
        let a = -half + 2.0 * half * i as f32 / 32.0;
        let b = -half + 2.0 * half * (i + 1) as f32 / 32.0;
        quad(
            polar(1.0, a),
            polar(1.0, b),
            polar(1.0 - width, b),
            polar(1.0 - width, a),
        );
    }
    if rays {
        // Inner edge strips; the apex is included without adding a full disk.
        for (a, b) in [(-half, -half + 0.026), (half - 0.026, half)] {
            quad(
                polar(1.0, a),
                polar(1.0, b),
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
            );
        }
    }
    vertices
}

pub(super) fn sector_outline_mesh(dot: f32, width: f32, rays: bool) -> Mesh {
    strokes_mesh(sector_outline_vertices(dot, width, rays))
}

// A true circular boundary plus an inset engraved star. No opaque
// disk: hostile markers remain visible through the player's ground spell.
// The contact variant omits the perimeter and illuminates only the star.
fn snare_star_vertices(warning: bool) -> Vec<[f32; 3]> {
    let polar = |r: f32, a: f32| [r * a.sin(), 0., r * a.cos()];
    let mut out = Vec::new();
    if warning {
        for i in 0..36 {
            let a = std::f32::consts::TAU * i as f32 / 36.;
            let b = std::f32::consts::TAU * (i + 1) as f32 / 36.;
            let p = polar(1., a);
            let q = polar(1., b);
            let r = polar(0.964, b);
            let s = polar(0.964, a);
            out.extend([p, q, r, p, r, s]);
        }
    }
    for i in 0..10 {
        let a = std::f32::consts::TAU * i as f32 / 10.;
        let b = std::f32::consts::TAU * (i + 1) as f32 / 10.;
        let inner = 0.34;
        let outer = 0.82;
        let p = polar(if i % 2 == 0 { outer } else { inner }, a);
        let q = polar(if i % 2 == 0 { inner } else { outer }, b);
        // Same stroke formula, entirely inset within radius one.
        stroke(
            &mut out,
            Vec2::new(p[0], p[2]),
            Vec2::new(q[0], q[2]),
            if warning { 0.027 } else { 0.105 },
        );
    }
    out
}

// Five low constellation shards, all batched in one mesh/draw call.
// Each is two crossed vertical diamonds. No particles or light entities.
fn snare_spire_vertices() -> Vec<[f32; 3]> {
    let mut out = Vec::new();
    for i in 0..5 {
        let a = std::f32::consts::TAU * i as f32 / 5.;
        let dir = [a.sin(), a.cos()];
        let center = [dir[0] * 0.58, dir[1] * 0.58];
        for axis in [dir, [-dir[1], dir[0]]] {
            let lo = [center[0], 0.03, center[1]];
            let hi = [center[0], 0.72, center[1]];
            let left = [center[0] - axis[0] * 0.07, 0.28, center[1] - axis[1] * 0.07];
            let right = [center[0] + axis[0] * 0.07, 0.28, center[1] + axis[1] * 0.07];
            out.extend([lo, left, hi, lo, hi, right]);
        }
    }
    out
}

pub(super) fn snare_star_mesh(warning: bool) -> Mesh {
    strokes_mesh(snare_star_vertices(warning))
}

fn sector_fracture_mesh(dot: f32) -> Mesh {
    let half = dot.acos();
    let mut vertices = Vec::new();
    // Five jagged spokes within the paid forward fan, not the old radial
    // crack. Their angular inset is sufficient even for the thickest line.
    for i in 0..5 {
        let center = half * (i as f32 / 2.0 - 1.0) * 0.78;
        let mut points = Vec::new();
        for (j, r) in [0.18, 0.35, 0.55, 0.74, 0.9].into_iter().enumerate() {
            let a = center
                + if j % 2 == 0 {
                    0.0
                } else {
                    if i % 2 == 0 {
                        0.055
                    } else {
                        -0.055
                    }
                };
            points.push(Vec2::new(a.sin(), a.cos()) * r);
        }
        for (j, p) in points.windows(2).enumerate() {
            stroke(&mut vertices, p[0], p[1], 0.022 - 0.003 * j as f32);
        }
    }
    // Complete outline of the actual sector, no dust/cracks to the rear.
    vertices.extend(sector_outline_vertices(dot, 0.026, true));
    debug_assert!(vertices.iter().all(|v| {
        let r = v[0].hypot(v[2]);
        r <= 1.0001 && (r < 0.00001 || v[2] / r >= dot - 0.0001)
    }));
    strokes_mesh(vertices)
}

fn fracture_mesh() -> Mesh {
    let mut vertices = Vec::new();
    for i in 0..7 {
        let a = i as f32 * std::f32::consts::TAU / 7.0;
        let dir = Vec2::new(a.sin(), a.cos());
        let side = Vec2::new(-dir.y, dir.x) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let points = [
            dir * 0.06,
            dir * 0.28 + side * 0.06,
            dir * 0.49 - side * 0.04,
            dir * 0.69 + side * 0.075,
            dir * (0.91 - 0.08 * (i % 3) as f32),
        ];
        for (j, p) in points.windows(2).enumerate() {
            stroke(&mut vertices, p[0], p[1], 0.018 - 0.003 * j as f32);
        }
        stroke(
            &mut vertices,
            points[2],
            points[2] + dir * 0.15 + side * 0.15,
            0.009,
        );
        stroke(
            &mut vertices,
            points[3],
            points[3] + dir * 0.12 - side * 0.12,
            0.007,
        );
    }
    strokes_mesh(vertices)
}
fn sigil_mesh() -> Mesh {
    let mut vertices = Vec::new();
    // Original geometrical seal, six open runic chevrons around a pair of
    // triangles; no solid disc under the enemy hazard marker.
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0;
        let dir = Vec2::new(a.sin(), a.cos());
        let side = Vec2::new(-dir.y, dir.x);
        let point = dir * 0.80;
        stroke(
            &mut vertices,
            point - side * 0.085 - dir * 0.13,
            point,
            0.014,
        );
        stroke(
            &mut vertices,
            point,
            point + side * 0.085 - dir * 0.13,
            0.014,
        );
        stroke(&mut vertices, point - dir * 0.19, point - dir * 0.06, 0.010);
    }
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0;
        let b = a + 2.0 * std::f32::consts::TAU / 6.0;
        stroke(
            &mut vertices,
            Vec2::new(a.sin(), a.cos()) * 0.46,
            Vec2::new(b.sin(), b.cos()) * 0.46,
            0.010,
        );
    }
    strokes_mesh(vertices)
}
fn pulse(
    commands: &mut Commands,
    name: &'static str,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    at: Vec3,
    rotation: Quat,
    from: Vec3,
    to: Vec3,
    duration: f32,
    yaw: f32,
    lift: f32,
) {
    commands.spawn((
        Name::new(name),
        SkillPulse {
            age: 0.0,
            duration,
            from,
            to,
            yaw,
            lift,
        },
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(at)
            .with_rotation(rotation)
            .with_scale(from),
    ));
}
/// Four original local fantasy glyph silhouettes: long focused gold/teal
/// rune, compact crystal star, violet broken pulse, wide split magic fan.
/// These are short-lived decorations, not Flight meshes or collision shapes.
fn ranged_accent_vertices(index: usize) -> Vec<([f32; 3], [f32; 4])> {
    let gold = [1.0, 0.68, 0.20, 0.9];
    let mint = [0.35, 1.0, 0.88, 0.95];
    let white = [1.0, 0.98, 0.94, 0.95];
    let purple = [0.64, 0.31, 1.0, 0.85];
    let lilac = [0.95, 0.73, 1.0, 0.96];
    let mut verts = Vec::new();
    // Two crossed thin planes keep the runes readable from either the
    // top-down game camera or an oblique angle. Never a circle/disc.
    let mut shard = |x: f32, z0: f32, z1: f32, w: f32, lean: f32, tint: [f32; 4]| {
        let zm = z0 + (z1 - z0) * 0.46;
        let points = [
            [x - lean, 0.0, z0],
            [x - w, 0.0, zm],
            [x + lean, 0.0, z1],
            [x - lean, 0.0, z0],
            [x + lean, 0.0, z1],
            [x + w, 0.0, zm],
        ];
        for p in points {
            verts.push((p, tint));
        }
        for p in points {
            verts.push(([0.0, p[0], p[2]], tint));
        }
    };
    match index {
        0 => {
            // Crossbow Q: focused rune streak with two tiny flanking ticks.
            shard(0.0, -0.16, 0.72, 0.055, 0.0, white);
            for sign in [-1.0, 1.0] {
                shard(sign * 0.095, -0.08, 0.40, 0.026, sign * 0.055, gold);
                shard(sign * 0.16, 0.10, 0.28, 0.045, -sign * 0.025, mint);
            }
        }
        1 => {
            // Crossbow E: a compact faceted crystal star, not a pressure ring.
            shard(0.0, -0.12, 0.38, 0.12, 0.0, mint);
            for sign in [-1.0, 1.0] {
                shard(sign * 0.21, -0.11, 0.29, 0.085, sign * 0.15, gold);
                shard(sign * 0.34, 0.04, 0.20, 0.05, sign * 0.035, white);
            }
        }
        2 => {
            // Arcane Q: angular luminous pulse, asymmetrical segments.
            shard(-0.08, -0.12, 0.32, 0.075, 0.08, lilac);
            shard(0.055, 0.18, 0.58, 0.065, -0.095, white);
            shard(-0.12, 0.05, 0.42, 0.040, -0.04, purple);
            shard(0.19, -0.10, 0.21, 0.06, 0.05, purple);
        }
        3 => {
            // Arcane E: broad split fan. These short shards dissipate at
            // the actual release/contact instead of suggesting more shots.
            shard(0.0, -0.08, 0.31, 0.12, 0.0, lilac);
            for sign in [-1.0, 1.0] {
                shard(sign * 0.22, -0.16, 0.22, 0.12, sign * 0.19, purple);
                shard(sign * 0.41, -0.04, 0.12, 0.08, sign * 0.10, lilac);
            }
        }
        4 => {
            // MoonThread first wave: three short moon-white split corners.
            shard(0., -0.10, 0.38, 0.07, 0., white);
            for sign in [-1., 1.] {
                shard(sign * 0.19, -0.08, 0.28, 0.07, sign * 0.14, mint);
            }
        }
        5 => {
            // MoonThread follow-up: long needle with two lunar edge marks.
            shard(0., -0.08, 0.72, 0.09, 0., white);
            for sign in [-1., 1.] {
                shard(sign * 0.14, 0.03, 0.48, 0.025, -sign * 0.10, mint);
            }
        }
        6 => {
            // First star pulse: cyan/lilac diamond with an offset spark.
            shard(0., -0.22, 0.42, 0.16, 0., lilac);
            shard(-0.23, -0.12, 0.25, 0.06, 0.11, mint);
            shard(0.23, -0.12, 0.25, 0.06, -0.11, white);
        }
        7 => {
            // Later star pulses: compact crossing constellation fragments.
            shard(-0.10, -0.12, 0.62, 0.06, 0.13, lilac);
            shard(0.10, -0.12, 0.62, 0.06, -0.13, white);
            shard(0., 0.09, 0.35, 0.17, 0., mint);
        }
        _ => unreachable!("eight authored accents"),
    }
    verts
}

fn ranged_accent_mesh(index: usize) -> Mesh {
    let (positions, colors): (Vec<_>, Vec<_>) = ranged_accent_vertices(index).into_iter().unzip();
    let n = positions.len();
    let mut mesh = empty_mesh();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]);
    mesh
}

fn ranged_accent_index(kit: crate::bow_visual::RangedVisualKit, shot: Shot) -> Option<usize> {
    use crate::bow_visual::RangedVisualKit::*;
    match (kit, shot) {
        (Crossbow, Shot::Pierce) => Some(0),
        (Crossbow, Shot::Volley) => Some(1),
        (ArcaneFocus, Shot::Pierce) => Some(2),
        (ArcaneFocus, Shot::Volley) => Some(3),
        _ => None,
    }
}

fn alternate_ranged_q_index(
    skill: super::duel::QSkill,
    shot: Shot,
    followup: bool,
) -> Option<usize> {
    use super::duel::QSkill::*;
    if shot != Shot::Pierce {
        return None;
    }
    match skill {
        MoonThread => Some(4 + usize::from(followup)),
        StarCharges => Some(6 + usize::from(followup)),
        _ => None,
    }
}

/// The only release embellishment that leaves the bow/staff: emitted after
/// the simulation returned a released_shot and the actual origin is known.
/// Misses still have a muzzle release, never sparks at the enemy.
pub(super) fn projectile_release(
    commands: &mut Commands,
    effects: &Effects,
    class: FighterClass,
    kit: crate::bow_visual::RangedVisualKit,
    skill: super::duel::QSkill,
    followup: bool,
    shot: Shot,
    origin: Vec3,
    direction: Vec3,
    angles: &[f32],
    rich: bool,
) {
    use crate::bow_visual::RangedVisualKit;
    if (kit == RangedVisualKit::Bow && !matches!(shot, Shot::Pierce | Shot::Volley))
        || direction.length_squared() < 0.5
    {
        return;
    }
    let i = match (class, kit) {
        (FighterClass::Mage, _) | (_, RangedVisualKit::ArcaneFocus) => 3,
        (_, RangedVisualKit::Crossbow) => 1,
        _ => 2,
    };
    let extent = match shot {
        Shot::Pierce => 0.60,
        Shot::Volley => 0.42,
        Shot::Normal => 0.26,
    };
    let tint = effects.skill_tints[i].clone();
    let accent =
        alternate_ranged_q_index(skill, shot, followup).or_else(|| ranged_accent_index(kit, shot));
    if let Some(i) = accent {
        // Replace, rather than stack on top of, the previously generic
        // muzzle ring. The actual origin and direction are unchanged.
        pulse(
            commands,
            "Actual fantasy skill release glyph",
            effects.ranged_accents[i].clone(),
            effects.ranged_accent_material.clone(),
            origin,
            Quat::from_rotation_arc(Vec3::Z, direction),
            Vec3::splat(0.48),
            Vec3::splat(0.94),
            if shot == Shot::Pierce { 0.22 } else { 0.17 },
            0.0,
            0.0,
        );
    } else {
        let rot = Quat::from_rotation_arc(Vec3::Y, direction);
        pulse(
            commands,
            "Actual release pressure ring",
            effects.skill_ring.clone(),
            tint.clone(),
            origin + direction * 0.10,
            rot,
            Vec3::new(0.16, 0.65, 0.16),
            Vec3::new(extent, 0.55, extent),
            if shot == Shot::Normal { 0.12 } else { 0.22 },
            0.0,
            0.0,
        );
    }
    // Muzzle wake fragments follow the very same angle list as actual shots.
    // They never fly across the arena or resemble extra arrows.
    for (j, angle) in angles.iter().take(5).enumerate() {
        let dir = Quat::from_rotation_y(*angle) * direction;
        let n = if rich && accent.is_none() { 2 } else { 1 };
        for layer in 0..n {
            let side = dir.cross(Vec3::Y).normalize_or_zero() * (layer as f32 - 0.5) * 0.11;
            let size = match accent {
                Some(0) => Vec3::new(0.045, 0.045, 0.62),
                Some(1) => Vec3::new(0.075, 0.075, 0.23),
                Some(2) => Vec3::new(0.075, 0.075, 0.36),
                Some(3) => Vec3::new(0.11, 0.07, 0.17),
                Some(4) => Vec3::new(0.065, 0.055, 0.25),
                Some(5) => Vec3::new(0.035, 0.035, 0.54),
                Some(6 | 7) => Vec3::new(0.12, 0.09, 0.18),
                _ => Vec3::new(0.035, 0.035, if shot == Shot::Pierce { 0.74 } else { 0.43 }),
            };
            commands.spawn((
                Name::new("Actual projectile muzzle wake"),
                Particle {
                    age: 0.0,
                    duration: 0.18,
                    speed: dir * 3.2 + side,
                    size,
                },
                Mesh3d(effects.spark_mesh.clone()),
                MeshMaterial3d(if j % 2 == 0 {
                    tint.clone()
                } else {
                    effects.gold.clone()
                }),
                Transform::from_translation(origin + dir * 0.15 + side)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
                    .with_scale(size),
            ));
        }
    }
}
/// Stationary Q has its own true-sector mesh and never uses dash dust.
pub(super) fn alternate_q_contact(
    commands: &mut Commands,
    effects: &Effects,
    skill: super::duel::QSkill,
    center: Vec3,
    facing: Vec3,
    radius: f32,
) {
    use super::duel::QSkill::*;
    let Some(mesh) = &effects.q_sector else {
        return;
    };
    let rot = Quat::from_rotation_y(facing.x.atan2(facing.z));
    let floor = center.with_y(0.065);
    match skill {
        MoonCrescent => {
            // Narrow expanding edge, visibly distinct from the wide double E.
            pulse(
                commands,
                "Q moon travelling edge",
                mesh.clone(),
                effects.skill_tints[2].clone(),
                floor + Vec3::Y * 0.48,
                rot,
                Vec3::new(radius * 0.29, 1., radius * 0.29),
                Vec3::new(radius, 1., radius),
                0.32,
                0.,
                0.,
            );
        }
        GroundSmash => {
            // Two bounded, nested fracture fronts, no generic full circle.
            for (j, tint) in [effects.skill_tints[1].clone(), effects.gold.clone()]
                .into_iter()
                .enumerate()
            {
                let r = radius * if j == 0 { 1. } else { 0.60 };
                pulse(
                    commands,
                    "Q ground smash fracture front",
                    mesh.clone(),
                    tint,
                    floor + Vec3::Y * (0.03 * j as f32),
                    rot,
                    Vec3::new(r * 0.24, 1., r * 0.24),
                    Vec3::new(r, 1., r),
                    0.37,
                    0.,
                    0.,
                );
            }
        }
        _ => {}
    }
}

/// Contact effect for the alternate E skills. Return false for all
/// existing/default techniques so old effects are completely untouched.
pub(super) fn alternate_heavy_contact(
    commands: &mut Commands,
    effects: &Effects,
    technique: super::duel::Technique,
    arc: f32,
    center: Vec3,
    facing: Vec3,
    radius: f32,
    rich: bool,
) -> bool {
    use super::duel::Technique::{ForwardFracture, LunarCleave, SnareStar, VoidNova};
    let yaw = facing.x.atan2(facing.z);
    let floor = center.with_y(0.065);
    match technique {
        LunarCleave => {
            if let Some(mesh) = &effects.skill_sector {
                for (j, tint) in [effects.skill_tints[0].clone(), effects.gold.clone()]
                    .into_iter()
                    .enumerate()
                {
                    let end = radius * if j == 0 { 1.0 } else { 0.84 };
                    pulse(
                        commands,
                        "Lunar E directed arc",
                        mesh.clone(),
                        tint,
                        floor + Vec3::Y * (0.17 + 0.065 * j as f32),
                        Quat::from_rotation_y(yaw),
                        Vec3::new(end * 0.52, 1.0, end * 0.52),
                        Vec3::new(end, 1.0, end),
                        0.31,
                        0.0,
                        0.0,
                    );
                }
            }
        }
        ForwardFracture => {
            if let Some(mesh) = &effects.skill_sector {
                pulse(
                    commands,
                    "Forward E jagged fracture fan",
                    mesh.clone(),
                    effects.skill_tints[1].clone(),
                    floor,
                    Quat::from_rotation_y(yaw),
                    Vec3::new(radius * 0.27, 1.0, radius * 0.27),
                    Vec3::new(radius, 1.0, radius),
                    0.46,
                    0.0,
                    0.0,
                );
            }
            // Inset debris follows the actual forward fan, with the same
            // pre-existing rich/low particle budget as the radial version.
            let n = if rich { 7 } else { 4 };
            let half = arc.acos();
            for i in 0..n {
                let a = yaw + half * 0.72 * (2.0 * i as f32 / (n - 1) as f32 - 1.0);
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                let size = Vec3::new(0.09, 0.16, 0.21);
                commands.spawn((
                    Name::new("Forward fracture debris"),
                    Particle {
                        age: 0.0,
                        duration: 0.37,
                        speed: dir * radius * 0.55 + Vec3::Y,
                        size,
                    },
                    Mesh3d(effects.spark_mesh.clone()),
                    MeshMaterial3d(effects.dust.clone()),
                    Transform::from_translation(floor + dir * radius * 0.39)
                        .with_rotation(Quat::from_rotation_y(a))
                        .with_scale(size),
                ));
            }
        }
        SnareStar => {
            // One real ground activation (including a genuine miss). Target
            // impact sparks elsewhere still require authoritative HP loss.
            if let Some(mesh) = &effects.skill_sector {
                pulse(
                    commands,
                    "Snare star actual locked contact",
                    mesh.clone(),
                    effects.skill_tints[2].clone(),
                    floor + Vec3::Y * 0.04,
                    Quat::IDENTITY,
                    Vec3::new(radius * 0.66, 1., radius * 0.66),
                    Vec3::new(radius, 1., radius),
                    0.42,
                    0.,
                    0.,
                );
            }
            if let Some(mesh) = &effects.snare_spires {
                pulse(
                    commands,
                    "Snare star five rising runes",
                    mesh.clone(),
                    effects.gold.clone(),
                    floor + Vec3::Y * 0.06,
                    Quat::IDENTITY,
                    Vec3::new(radius * 0.86, 0.34, radius * 0.86),
                    Vec3::new(radius, 1.08, radius),
                    0.32,
                    0.,
                    0.,
                );
            }
            // Short exact-radius boundary accent, contained within the disk
            // and below the hostile warning marker's important upper geometry.
            pulse(
                commands,
                "Snare star radial contact crest",
                effects.skill_ring.clone(),
                effects.skill_tints[2].clone(),
                floor + Vec3::Y * 0.12,
                Quat::IDENTITY,
                Vec3::new(radius * 0.45, 0.11, radius * 0.45),
                Vec3::new(radius, 0.09, radius),
                0.24,
                0.,
                0.,
            );
        }
        VoidNova => {
            // Player-centered dephasing violet/cyan pulse. Neither ring
            // exceeds the actual radial reach, and no opaque disc obscures
            // hostile warning markers.
            for (j, tint) in [
                effects.skill_tints[3].clone(),
                effects.skill_tints[2].clone(),
            ]
            .into_iter()
            .enumerate()
            {
                let end = radius * if j == 0 { 1.0 } else { 0.70 };
                pulse(
                    commands,
                    "Void E expanding pressure wave",
                    effects.skill_ring.clone(),
                    tint,
                    floor + Vec3::Y * (0.14 + j as f32 * 0.25),
                    Quat::IDENTITY,
                    Vec3::new(end * 0.20, 0.55, end * 0.20),
                    Vec3::new(end, 0.26, end),
                    0.36,
                    0.0,
                    0.0,
                );
            }
            let n = if rich { 5 } else { 2 };
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                pulse(
                    commands,
                    "Void E rising shards",
                    effects.spark_mesh.clone(),
                    effects.skill_tints[3].clone(),
                    floor + dir * radius * 0.57 + Vec3::Y * 0.16,
                    Quat::from_rotation_y(a) * Quat::from_rotation_x(0.20),
                    Vec3::new(0.065, 0.14, 0.065),
                    Vec3::new(0.045, 0.78, 0.045),
                    0.29,
                    0.0,
                    1.3,
                );
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod alternate_e_sector_tests {
    use super::*;
    #[test]
    fn snare_star_warning_is_exact_disk_and_impact_is_inset() {
        let warning = snare_star_vertices(true);
        let impact = snare_star_vertices(false);
        assert_eq!(warning.len(), 276);
        assert_eq!(impact.len(), 60);
        let r = |p: &[f32; 3]| p[0] * p[0] + p[2] * p[2];
        assert!(warning.iter().any(|p| r(p) > 0.999));
        assert!(warning.iter().all(|p| r(p) <= 1.0001 && p[1] == 0.));
        assert!(impact.iter().all(|p| r(p) < 0.80 && p[1] == 0.));
        let spires = snare_spire_vertices();
        assert_eq!(spires.len(), 60);
        assert!(spires
            .iter()
            .all(|p| r(p) < 0.45 && (0.03..=0.72).contains(&p[1])));
        assert!(spires.iter().any(|p| p[1] >= 0.71));
    }

    #[test]
    fn exact_sector_outline_is_inside_real_contact_geometry() {
        for dot in [0.82_f32, 0.65, 0.25] {
            for rays in [false, true] {
                let points = sector_outline_vertices(dot, 0.035, rays);
                assert!(points.len() <= 204);
                let half = dot.acos();
                assert!(points.iter().any(|v| v[2] > 0.999));
                assert!(points
                    .iter()
                    .any(|v| (v[0] - half.sin()).abs() < 0.0001 && (v[2] - dot).abs() < 0.0001));
                assert!(points
                    .iter()
                    .any(|v| (v[0] + half.sin()).abs() < 0.0001 && (v[2] - dot).abs() < 0.0001));
                assert!(points.iter().all(|v| {
                    let r = v[0].hypot(v[2]);
                    r <= 1.0001 && (r < 0.00001 || v[2] / r >= dot - 0.0001)
                }));
            }
        }
    }
}

/// Non-ultimate skill contact geometry. The caller provides the locked actual
/// cast center or the real player position, rather than a guessed hit point.
/// Radius is the game's E radius sampled before resources are consumed.
pub(super) fn skill_contact(
    commands: &mut Commands,
    effects: &Effects,
    class: FighterClass,
    pose: Move,
    center: Vec3,
    facing: Vec3,
    radius: f32,
    rich: bool,
) {
    let yaw = facing.x.atan2(facing.z);
    let floor = center.with_y(0.065);
    match (class, pose) {
        (FighterClass::Samurai, Move::Dash) => {
            pulse(
                commands,
                "Blade Q directional crescent",
                effects.skill_arc.clone(),
                effects.skill_tints[0].clone(),
                center + Vec3::Y * 1.05,
                Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.20),
                Vec3::new(0.72, 1.0, 0.72),
                Vec3::new(1.72, 1.0, 1.72),
                0.22,
                1.25,
                0.0,
            );
        }
        (FighterClass::Samurai, Move::Heavy) => {
            // Two opposed tapered arcs read as a single sweeping circle,
            // not an additional hit. Stage retains its exact ground radius.
            for j in 0..2 {
                pulse(
                    commands,
                    "Blade E circular arc",
                    effects.skill_arc.clone(),
                    effects.skill_tints[0].clone(),
                    center + Vec3::Y * (0.63 + j as f32 * 0.14),
                    Quat::from_rotation_y(yaw + j as f32 * std::f32::consts::PI)
                        * Quat::from_rotation_x(0.14),
                    Vec3::new(radius * 0.42, 1.0, radius * 0.42),
                    Vec3::new(radius * 0.94, 1.0, radius * 0.94),
                    0.31,
                    2.2,
                    0.0,
                );
            }
        }
        (FighterClass::Barbarian, Move::Dash) => {
            // Compact rear inertia: directional dust and tapered orange rim,
            // explicitly not a radial area attack.
            pulse(
                commands,
                "Axe Q inertia crescent",
                effects.skill_arc.clone(),
                effects.skill_tints[1].clone(),
                center + Vec3::Y * 0.56,
                Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.55),
                Vec3::splat(0.55),
                Vec3::new(1.25, 1.0, 1.25),
                0.26,
                0.75,
                -0.5,
            );
            dust(commands, effects, floor, -facing * 1.35);
        }
        (FighterClass::Barbarian, Move::Heavy | Move::Ultimate(FighterClass::Barbarian)) => {
            pulse(
                commands,
                "Axe actual terrain fracture",
                effects.skill_crack.clone(),
                effects.skill_tints[1].clone(),
                floor,
                Quat::from_rotation_y(yaw),
                Vec3::new(radius * 0.25, 1.0, radius * 0.25),
                Vec3::new(radius, 1.0, radius),
                if matches!(pose, Move::Ultimate(_)) {
                    0.72
                } else {
                    0.46
                },
                0.0,
                0.0,
            );
            let n = if rich { 7 } else { 4 };
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                let size = Vec3::new(0.09, 0.16, 0.21);
                commands.spawn((
                    Name::new("Displaced ground fragment"),
                    Particle {
                        age: 0.0,
                        duration: 0.37,
                        speed: dir * radius * 0.55 + Vec3::Y * 1.0,
                        size,
                    },
                    Mesh3d(effects.spark_mesh.clone()),
                    MeshMaterial3d(effects.dust.clone()),
                    Transform::from_translation(floor + dir * radius * 0.39)
                        .with_rotation(Quat::from_rotation_y(a))
                        .with_scale(size),
                ));
            }
        }
        (FighterClass::Mage, Move::Heavy | Move::Ultimate(FighterClass::Mage)) => {
            pulse(
                commands,
                "Arcane actual seal",
                effects.skill_sigil.clone(),
                effects.skill_tints[3].clone(),
                floor + Vec3::Y * 0.03,
                Quat::from_rotation_y(yaw),
                Vec3::new(radius * 0.58, 1.0, radius * 0.58),
                Vec3::new(radius * 0.95, 1.0, radius * 0.95),
                0.39,
                0.5,
                0.0,
            );
            let n = if rich { 6 } else { 3 };
            // Thin ascending glyph-flames inside the exact cast disk; do not
            // obscure hostile rings/meteors with opaque floor fills.
            for i in 0..n {
                let a = i as f32 * std::f32::consts::TAU / n as f32;
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                pulse(
                    commands,
                    "Arcane ascending glyph",
                    effects.spark_mesh.clone(),
                    effects.skill_tints[3].clone(),
                    floor + dir * radius * 0.68 + Vec3::Y * 0.18,
                    Quat::from_rotation_y(a) * Quat::from_rotation_x(0.08),
                    Vec3::new(0.045, 0.14, 0.045),
                    Vec3::new(0.065, 0.62, 0.065),
                    0.30,
                    0.0,
                    1.4,
                );
            }
        }
        _ => {}
    }
}

/// A short local impact signature only after an authoritative target HP
/// decrease. Ground contact/release VFX remain independent on misses.
/// Replace part of the old 12-particle budget, not add another shower.
pub(super) fn target_impact(
    commands: &mut Commands,
    effects: &Effects,
    class: FighterClass,
    kit: crate::bow_visual::RangedVisualKit,
    skill: super::duel::QSkill,
    followup: bool,
    kind: ImpactKind,
    center: Vec3,
    direction: Vec3,
    rich: bool,
) {
    let magic = class == FighterClass::Mage;
    if let ImpactKind::Projectile(shot) = kind {
        if let Some(i) = alternate_ranged_q_index(skill, shot, followup).or_else(|| {
            if class == FighterClass::Archer {
                ranged_accent_index(kit, shot)
            } else {
                None
            }
        }) {
            // A confirmed HP decrease and the actual incoming heading are
            // required by the caller. No impact glyph for whiffs/blocked shots.
            let dir = direction.normalize_or_zero();
            if dir.length_squared() > 0.5 {
                pulse(
                    commands,
                    "Confirmed fantasy skill impact glyph",
                    effects.ranged_accents[i].clone(),
                    effects.ranged_accent_material.clone(),
                    center,
                    Quat::from_rotation_arc(Vec3::Z, dir),
                    Vec3::splat(0.38),
                    Vec3::splat(1.05),
                    0.29,
                    0.0,
                    0.0,
                );
                // Replace the former seven sparks + ring(+echo) with
                // three/five compact local shards. No additional hit events.
                let side = dir.cross(Vec3::Y).normalize_or_zero();
                let n = if rich { 5 } else { 3 };
                for j in 0..n {
                    let u = 2.0 * j as f32 / (n - 1) as f32 - 1.0;
                    let travel = (side * u + Vec3::Y * (0.6 + 0.5 * (1.0 - u.abs())) + dir * 0.28)
                        .normalize_or_zero();
                    let size = if i < 2 {
                        Vec3::new(0.06, 0.045, 0.18)
                    } else {
                        Vec3::new(0.085, 0.055, 0.13)
                    };
                    commands.spawn((
                        Name::new("Confirmed fantasy crystal fragment"),
                        Particle {
                            age: 0.0,
                            duration: 0.23,
                            speed: travel * 1.35,
                            size,
                        },
                        Mesh3d(effects.spark_mesh.clone()),
                        MeshMaterial3d(if i < 2 || matches!(i, 4 | 5) {
                            effects.gold.clone()
                        } else {
                            effects.violet.clone()
                        }),
                        Transform::from_translation(center)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Z, travel))
                            .with_scale(size),
                    ));
                }
                return;
            }
        }
    }
    if !kind.power() || kind == ImpactKind::Ultimate {
        burst(commands, effects, center, kind.power(), magic);
        return;
    }
    // A compact edge flash along the actual incoming Flight heading (or
    // real melee facing). Never an additional arrow, area or damage object.
    let dir = direction.normalize_or_zero();
    let dir = if dir == Vec3::ZERO { Vec3::Z } else { dir };
    let tint = match class {
        FighterClass::Samurai => 0,
        FighterClass::Barbarian => 1,
        FighterClass::Archer => 2,
        FighterClass::Mage => 3,
    };
    let (mesh, rotation, from, to) = match (class, kind) {
        (FighterClass::Mage, ImpactKind::Projectile(Shot::Pierce)) => (
            effects.skill_lance.clone(),
            Quat::from_rotation_arc(Vec3::Z, dir),
            Vec3::splat(0.35),
            Vec3::splat(0.62),
        ),
        (FighterClass::Archer, ImpactKind::Projectile(Shot::Pierce)) => (
            effects.spark_mesh.clone(),
            Quat::from_rotation_arc(Vec3::Z, dir),
            Vec3::new(0.08, 0.08, 0.30),
            Vec3::new(0.055, 0.055, 0.85),
        ),
        (FighterClass::Archer, ImpactKind::Projectile(Shot::Volley)) => (
            effects.skill_ring.clone(),
            Quat::from_rotation_arc(Vec3::Y, dir),
            Vec3::new(0.12, 0.5, 0.12),
            Vec3::new(0.46, 0.42, 0.46),
        ),
        (FighterClass::Mage, _) => (
            effects.skill_sigil.clone(),
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            Vec3::splat(0.28),
            Vec3::splat(0.62),
        ),
        (FighterClass::Barbarian, _) => (
            effects.skill_arc.clone(),
            Quat::from_rotation_y(dir.x.atan2(dir.z)) * Quat::from_rotation_z(1.05),
            Vec3::splat(0.25),
            Vec3::splat(0.67),
        ),
        _ => (
            effects.skill_arc.clone(),
            Quat::from_rotation_y(dir.x.atan2(dir.z)) * Quat::from_rotation_z(0.50),
            Vec3::splat(0.22),
            Vec3::splat(0.66),
        ),
    };
    // Seven ordinary short sparks + one pulse on low, +one on desktop:
    // never exceed the previous twelve-power-spark entity count.
    burst(commands, effects, center, false, magic);
    pulse(
        commands,
        "Confirmed class impact edge",
        mesh.clone(),
        effects.skill_tints[tint].clone(),
        center,
        rotation,
        from,
        to,
        0.24,
        0.0,
        0.0,
    );
    if rich {
        pulse(
            commands,
            "Confirmed class impact echo",
            mesh,
            effects.skill_tints[tint].clone(),
            center + Vec3::Y * 0.12,
            rotation * Quat::from_rotation_z(-0.45),
            from * 0.75,
            to * 0.75,
            0.19,
            0.0,
            0.0,
        );
    }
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

/// Single-sided ground stamp and one shared ornamented rim. The continuous
/// outer band remains the authoritative contact boundary; inner dashes and
/// eight inward-pointing ticks suggest the meteor's centre without changing
/// the radius. No shaders, textures, new entities or transparency stack.
fn meteor_ground_mesh(ornamented: bool) -> Mesh {
    let mut verts = Vec::<[f32; 3]>::new();
    let pt = |r: f32, a: f32| [r * a.cos(), 0.0, r * a.sin()];
    let mut band = |r0: f32, r1: f32, a: f32, b: f32| {
        verts.extend_from_slice(&[
            pt(r0, a),
            pt(r1, b),
            pt(r1, a),
            pt(r0, a),
            pt(r0, b),
            pt(r1, b),
        ]);
    };
    use std::f32::consts::TAU;
    if ornamented {
        for i in 0..64 {
            let a = i as f32 * TAU / 64.0;
            let b = (i + 1) as f32 * TAU / 64.0;
            band(0.956, 1.0, a, b);
            if i % 8 < 5 {
                band(0.78, 0.798, a, b);
            }
        }
        for i in 0..8 {
            let a = i as f32 * TAU / 8.0;
            verts.extend_from_slice(&[pt(0.61, a), pt(0.75, a + 0.035), pt(0.75, a - 0.035)]);
        }
    } else {
        for i in 0..64 {
            let a = i as f32 * TAU / 64.0;
            let b = (i + 1) as f32 * TAU / 64.0;
            verts.extend_from_slice(&[[0., 0., 0.], pt(1.0, b), pt(1.0, a)]);
        }
    }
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
    let rim = mat(materials, Color::srgb(1.0, 0.37, 0.10), false);
    let danger = mat(materials, Color::srgba(1.0, 0.18, 0.04, 0.20), true);
    let rock = mat(materials, Color::srgb(0.48, 0.17, 0.085), false);
    let glow = mat(materials, Color::srgb(1.0, 0.75, 0.22), false);
    let trail = mat(materials, Color::srgba(1.0, 0.48, 0.13, 0.72), true);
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
    // Render the falling hot stone and tapered translucent wake as distinct
    // meshes, rather than three flat orange spheres. Same fifteen entities,
    // same contacts and exact marked ground circle.
    let meteor_stone = meshes.add(super::floor_mesh::crystal_mesh());
    let meteor_ground = meshes.add(meteor_ground_mesh(false));
    let meteor_rim = meshes.add(meteor_ground_mesh(true));
    let meteor_wake = meshes.add(sky_streak_mesh());
    for index in 0..3 {
        for (kind, mesh, material, name) in [
            (
                MeteorKind::Ring,
                meteor_rim.clone(),
                rim.clone(),
                "Meteor radius ring",
            ),
            (
                MeteorKind::Disk,
                meteor_ground.clone(),
                danger.clone(),
                "Meteor marked ground",
            ),
            (
                MeteorKind::Core,
                meteor_stone.clone(),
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
                meteor_wake.clone(),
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
            visibility.set_if_neq(if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if !active {
                continue;
            }
            let radius = d.enemy_area_radius();
            let extent = radius * (t / ENEMY_AREA_CONTACT).clamp(0.03, 1.0);
            let angle = visual.index as f32 * std::f32::consts::TAU / 3.0;
            transform.translation = Vec3::new(d.target_location[0], 0.08, d.target_location[1]);
            transform.rotation = Quat::from_rotation_y(angle);
            transform.scale = Vec3::new(extent, 1.0, extent);
            continue;
        }
        if matches!(visual.kind, MeteorKind::CoreBeacon) {
            let active = d.king_core && !d.won && !d.lost;
            visibility.set_if_neq(if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if !active {
                continue;
            }
            transform.translation = Vec3::new(d.target_location[0], 0.10, d.target_location[1]);
            transform.scale = Vec3::new(1.15, 0.5, 1.15);
            continue;
        }
        if matches!(visual.kind, MeteorKind::RotPool | MeteorKind::RotPoolRim) {
            let pool = d.rot_pools[visual.index];
            let active = pool.left > 0.0 && !d.won && !d.lost;
            visibility.set_if_neq(if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if !active {
                continue;
            }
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
            visibility.set_if_neq(Visibility::Hidden);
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
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let [x, z] = center.unwrap();
        let p = meteor_progress(visual.index, t);
        let landed = t >= contact;
        let pulse = ((t - contact) / 0.25).clamp(0.0, 1.0);
        let y = 5.0 * (1.0 - p).powf(1.22) + 0.16;
        visibility.set_if_neq(Visibility::Inherited);
        match visual.kind {
            MeteorKind::RotWarning | MeteorKind::RotWarningRim => {
                transform.translation = Vec3::new(x, 0.07 + visual.index as f32 * 0.004, z);
                transform.scale = Vec3::new(rot, 1.0, rot);
                if landed {
                    visibility.set_if_neq(Visibility::Hidden);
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
                    visibility.set_if_neq(Visibility::Hidden);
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
                    visibility.set_if_neq(Visibility::Hidden);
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
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
            MeteorKind::Ring => {
                transform.translation = Vec3::new(x, 0.063 + 0.003 * visual.index as f32, z);
                // Exact radius during warning; impact ring then expands for 0.25s.
                let radius = METEOR_RADIUS * if landed { 1.0 + pulse * 0.20 } else { 1.0 };
                transform.scale = Vec3::new(radius, 0.8, radius);
            }
            MeteorKind::Disk => {
                transform.translation = Vec3::new(x, 0.042 + 0.004 * visual.index as f32, z);
                transform.scale = Vec3::new(METEOR_RADIUS, 1.0, METEOR_RADIUS);
                if landed {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
            MeteorKind::Core => {
                transform.translation = Vec3::new(x, y, z);
                transform.rotation =
                    Quat::from_rotation_x(t * 2.7) * Quat::from_rotation_y(t * 2.1);
                transform.scale = Vec3::new(0.76, 0.72, 0.69);
                if landed {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
            MeteorKind::Glow => {
                transform.translation = Vec3::new(x + 0.05, y - 0.07, z + 0.09);
                transform.scale = Vec3::splat(0.19);
                if landed {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
            MeteorKind::Trail => {
                transform.translation = Vec3::new(x, y + 0.62, z);
                transform.rotation = Quat::from_rotation_arc(Vec3::Z, Vec3::NEG_Y);
                transform.scale = Vec3::new(0.48, 0.48, 1.58);
                if landed {
                    visibility.set_if_neq(Visibility::Hidden);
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
fn moon_crescent(blue: bool) -> Mesh {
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
            } else if blue {
                [0.16, 0.55, 0.95, 1.0]
            } else {
                [1.0, 1.0, 1.0, 0.20]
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
/// Raised, two-band crescent for Lunar Rift. Same 64 triangles as the
/// original flat crescent: 16 segments, two bands. A white narrow cutting
/// bevel and deeper curved cyan-blue body read from the normal top-down
/// combat camera instead of collapsing into a pair of waist-high lines.
/// The visual radius remains inside the actual forward attack wedge.
fn lunar_blade_mesh() -> Mesh {
    let n = 16;
    let sample = |i: usize, band: usize| {
        let t = i as f32 / n as f32;
        let a = (t - 0.5) * 2.65;
        let taper = (std::f32::consts::PI * t).sin().max(0.0);
        let (r, y, color) = match band {
            0 => (1.0, 0.22 * taper, [1.0, 1.0, 1.0, 1.0]),
            1 => (1.0 - 0.105 * taper, 0.05 * taper, [0.48, 0.94, 1.0, 1.0]),
            _ => (1.0 - 0.46 * taper, -0.34 * taper, [0.14, 0.32, 0.87, 1.0]),
        };
        (Vec3::new(r * a.sin(), y, r * a.cos()), color)
    };
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    for i in 0..n {
        for b in 0..2 {
            for id in [
                [(i, b), (i + 1, b), (i + 1, b + 1)],
                [(i, b), (i + 1, b + 1), (i, b + 1)],
            ] {
                let t = id.map(|(i, b)| sample(i, b));
                let normal = (t[1].0 - t[0].0)
                    .cross(t[2].0 - t[0].0)
                    .normalize_or_zero()
                    .to_array();
                for (p, c) in t {
                    positions.push(p.to_array());
                    colors.push(c);
                    normals.push(normal);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// Arc presentation uses existing authored pulse clocks, never modifies
/// hit tests. Keep charge tight; the two raised crescents appear together
/// only in the short real attack window, then recede before the next slash.
fn lunar_blade_pose(
    slot: usize,
    t: f32,
    radius: f32,
    facing: Vec3,
    center: Vec3,
) -> Option<Transform> {
    let times = FighterClass::Samurai.ultimate_times();
    let last = times.iter().enumerate().rev().find(|(_, p)| p.0 <= t);
    let age = last.map_or(-1., |(_, p)| t - p.0);
    let contact = (0.0..0.24).contains(&age);
    if slot > 1 || slot == 1 && !contact {
        return None;
    }
    let index = if contact {
        last.unwrap().0
    } else {
        times
            .iter()
            .position(|p| p.0 >= t)
            .unwrap_or(times.len() - 1)
    };
    let yaw = facing.x.atan2(facing.z);
    let phase = if contact {
        (age / 0.24).clamp(0., 1.)
    } else {
        0.0
    };
    let radius = if contact {
        // Outer blade reaches the real arc radius without exceeding it.
        radius
            * if slot == 0 {
                0.89 + 0.09 * phase
            } else {
                0.70 + 0.22 * phase
            }
    } else {
        (0.72 + 0.38 * (t / FighterClass::Samurai.ultimate_duration()).clamp(0., 1.)).min(radius)
    };
    let tilt = [0.28, -0.33, 0.12][index];
    let echo = if slot == 0 { 0.0 } else { 0.16 };
    Some(
        Transform::from_translation(center + Vec3::Y * (0.94 + echo))
            .with_rotation(
                Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(tilt + if slot == 0 { 0.0 } else { -0.21 }),
            )
            .with_scale(Vec3::new(radius, 1.0, radius)),
    )
}

/// A tapered cross-shaped trail rather than a solid fluorescent bar.
/// +Z is the bright leading tip; the tail has zero alpha. Shared by the
/// Archer charge specks and the actual timed sky-volley presentation.
fn sky_streak_mesh() -> Mesh {
    let mut positions = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let stops = [
        (-0.50, 0.02, 0.0),
        (-0.20, 0.27, 0.24),
        (0.18, 0.50, 0.74),
        (0.37, 0.30, 1.0),
        (0.50, 0.012, 0.96),
    ];
    for axis in [Vec3::X, Vec3::Y] {
        let n = axis.cross(Vec3::Z).normalize_or_zero().to_array();
        for r in 0..stops.len() - 1 {
            for (j, side) in [
                (r, -1.0),
                (r, 1.0),
                (r + 1, 1.0),
                (r, -1.0),
                (r + 1, 1.0),
                (r + 1, -1.0),
            ] {
                let (z, width, alpha) = stops[j];
                positions.push((axis * width * side + Vec3::Z * z).to_array());
                let gold = 0.76 + 0.24 * (z + 0.5);
                colors.push([1.0, gold, 0.84 + 0.16 * (z + 0.5), alpha]);
                normals.push(n);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// The sky-volley's actual descending visual arrows have a pointed head,
/// slim shaft, feathered tail and fading trail, rather than broad neon
/// cones. Two crossed silhouettes make them legible at the arena camera.
/// 14 triangles, fewer than the shared 16-triangle streak.
fn sky_arrow_mesh() -> Mesh {
    let mut positions = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    for axis in [Vec3::X, Vec3::Y] {
        let n = axis.cross(Vec3::Z).normalize_or_zero().to_array();
        let mut tri = |v: [(f32, f32, f32); 3]| {
            for (w, z, alpha) in v {
                positions.push((axis * w + Vec3::Z * z).to_array());
                normals.push(n);
                colors.push([1.0, 0.86 + 0.14 * (z + 0.5), 0.85 + 0.15 * (z + 0.5), alpha]);
            }
        };
        // Faint wake beneath the opaque shaft; the alpha fades to zero.
        tri([(-0.02, -0.5, 0.0), (0.02, -0.5, 0.0), (0.27, -0.19, 0.24)]);
        tri([
            (-0.02, -0.5, 0.0),
            (0.27, -0.19, 0.24),
            (-0.27, -0.19, 0.24),
        ]);
        // Shaft, distinct fletching and triangular arrowhead.
        tri([
            (-0.075, -0.29, 0.75),
            (0.075, -0.29, 0.75),
            (0.075, 0.24, 0.98),
        ]);
        tri([
            (-0.075, -0.29, 0.75),
            (0.075, 0.24, 0.98),
            (-0.075, 0.24, 0.98),
        ]);
        tri([
            (-0.075, -0.31, 0.70),
            (-0.34, -0.31, 0.46),
            (-0.075, -0.08, 0.88),
        ]);
        tri([
            (0.075, -0.31, 0.70),
            (0.34, -0.31, 0.46),
            (0.075, -0.08, 0.88),
        ]);
        tri([(-0.46, 0.20, 0.91), (0.46, 0.20, 0.91), (0.0, 0.50, 1.0)]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// Fixed-size open celestial bow sigil: bent limbs, drawn string and one
/// downward-pointing arrow. Replaces the generic floating sphere in F only;
/// the normal Q/E gathering spark and all gameplay hit clocks are untouched.
fn sky_bow_emblem() -> Mesh {
    let mut vertices = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let mut push = |tri: [Vec2; 3], tint: [f32; 4]| {
        for p in tri {
            vertices.push([p.x, p.y, 0.]);
            colors.push(tint);
        }
    };
    let white = [1., 1., 0.9, 1.];
    let gold = [1., 0.75, 0.50, 1.];
    {
        let mut strip = |a: Vec2, b: Vec2, w: f32, tint| {
            let d = b - a;
            let n = Vec2::new(-d.y, d.x).normalize_or_zero() * w;
            push([a - n, a + n, b + n], tint);
            push([a - n, b + n, b - n], tint);
        };
        let limb = |i: usize| {
            let x = (i as f32 / 16.0) * 1.8 - 0.9;
            Vec2::new(x, -0.24 + 0.58 * (x / 0.9).powi(2))
        };
        for i in 0..16 {
            let w = 0.035 + 0.035 * (1.0 - ((i as f32 + 0.5) / 8.0 - 1.0).abs());
            strip(
                limb(i),
                limb(i + 1),
                w,
                if i % 2 == 0 { white } else { gold },
            );
        }
        let string = Vec2::new(0., 0.67);
        strip(limb(0), string, 0.018, white);
        strip(string, limb(16), 0.018, white);
        strip(Vec2::new(0., 0.72), Vec2::new(0., -0.77), 0.045, white);
    }
    push(
        [
            Vec2::new(-0.18, -0.61),
            Vec2::new(0.18, -0.61),
            Vec2::new(0., -0.94),
        ],
        white,
    );
    for sign in [-1., 1.] {
        push(
            [
                Vec2::new(0., 0.60),
                Vec2::new(sign * 0.17, 0.79),
                Vec2::new(0., 0.84),
            ],
            gold,
        );
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; vertices.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Starfall's ritual seal. An unbroken outer border is the exact gameplay
/// radius; small inner diamonds/engraved arc fragments are ornament, not
/// extra hit zones. Open floor keeps enemy warning decals visible.
fn mage_ritual_seal_mesh() -> Mesh {
    let mut positions = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let point = |r: f32, a: f32| [r * a.cos(), 0.0, r * a.sin()];
    let outer = [1.0, 1.0, 1.0, 1.0];
    let etched = [0.78, 0.63, 1.0, 1.0];
    let mut band = |inner: f32, out: f32, a: f32, b: f32, tint: [f32; 4]| {
        positions.extend_from_slice(&[
            point(inner, a),
            point(out, b),
            point(out, a),
            point(inner, a),
            point(inner, b),
            point(out, b),
        ]);
        colors.extend_from_slice(&[tint; 6]);
    };
    for i in 0..64 {
        let a = i as f32 * std::f32::consts::TAU / 64.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 64.;
        band(0.952, 1.0, a, b, outer);
        if i % 16 < 6 {
            band(0.73, 0.75, a, b, etched);
        }
    }
    drop(band);
    // Eight narrow open diamonds around the centre distinguish the spell
    // from an ordinary circle without drawing a second collision boundary.
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.;
        let v = [
            point(0.82, a),
            point(0.66, a + 0.085),
            point(0.52, a),
            point(0.66, a - 0.085),
        ];
        let inner = [
            point(0.765, a),
            point(0.66, a + 0.045),
            point(0.58, a),
            point(0.66, a - 0.045),
        ];
        for j in 0..4 {
            let k = (j + 1) % 4;
            for x in [v[j], v[k], inner[k], v[j], inner[k], inner[j]] {
                positions.push(x);
                colors.push(etched);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Four-point fragments in two crossed planes, same 16 triangles as the
/// shared streak. Before Starfall they orbit/descend; after the actual
/// final pulse they scatter like broken pieces of the central star.
fn mage_star_fragment_mesh() -> Mesh {
    let outline = [
        (0., 0.5),
        (0.115, 0.12),
        (0.46, 0.),
        (0.115, -0.11),
        (0., -0.5),
        (-0.115, -0.11),
        (-0.46, 0.),
        (-0.115, 0.12),
    ];
    let mut positions = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    for axis in [Vec3::X, Vec3::Y] {
        let normal = axis.cross(Vec3::Z).normalize_or_zero().to_array();
        for i in 0..8 {
            let j = (i + 1) % 8;
            let col = |k: usize| {
                if k == 0 {
                    [1., 1., 1., 0.96]
                } else if k % 2 == 0 {
                    [0.88, 0.76, 1., 0.45]
                } else {
                    [1., 0.92, 1., 0.86]
                }
            };
            let point = |k: usize| axis * outline[k].0 + Vec3::Z * outline[k].1;
            for (p, c) in [
                (Vec3::ZERO, [1., 1., 1., 1.]),
                (point(i), col(i)),
                (point(j), col(j)),
            ] {
                positions.push(p.to_array());
                colors.push(c);
                normals.push(normal);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// First/second pulse's existing rule radius is always the outer seal.
/// The former expanding post-impact ring implied a smaller hit area.
fn mage_ritual_radius(slot: usize, t: f32, radius: f32, radius_scale: f32) -> f32 {
    if slot == 0 {
        radius
    } else if t < 1.34 {
        radius * 0.52
    } else {
        ((0.7 + ((t - 1.34) * 8.0).min(3.5)) * radius_scale).min(radius)
    }
}

/// A faceted six-point star for the mage's descending focus. It has a
/// compact bright body and long tapering points, with no collision/trigger.
fn astral_star_mesh() -> Mesh {
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, color: [f32; 4]| {
        if (b - a).cross(c - a).dot(out) < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
            colors.push(color);
        }
    };
    for k in 0..3 {
        for sign in [-1.0, 1.0] {
            let axis = axes[k] * sign;
            let u = axes[(k + 1) % 3];
            let v = axes[(k + 2) % 3];
            let base = [
                axis * 0.18 + u * 0.30,
                axis * 0.18 + v * 0.30,
                axis * 0.18 - u * 0.30,
                axis * 0.18 - v * 0.30,
            ];
            let tip = axis * if k == 1 { 1.0 } else { 0.78 };
            for i in 0..4 {
                let j = (i + 1) % 4;
                let tint = if i % 2 == 0 {
                    [1.0, 0.82, 1.0, 1.0]
                } else {
                    [0.62, 0.40, 0.94, 1.0]
                };
                tri(base[i], base[j], tip, (base[i] + base[j] + tip) / 3.0, tint);
                tri(
                    Vec3::ZERO,
                    base[j],
                    base[i],
                    axis * -1.0,
                    [0.84, 0.67, 1.0, 1.0],
                );
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn setup_ultimate_visuals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    class: FighterClass,
) {
    let ring = meshes.add(Torus::new(0.94, 1.0));
    let core = if class == FighterClass::Mage {
        meshes.add(astral_star_mesh())
    } else {
        meshes.add(Sphere::new(1.0).mesh().uv(14, 7))
    };
    let shards = if class == FighterClass::Mage {
        meshes.add(mage_star_fragment_mesh())
    } else if class == FighterClass::Archer {
        meshes.add(sky_streak_mesh())
    } else {
        meshes.add(Cuboid::new(1.0, 1.0, 1.0))
    };
    let thin_ring = (class == FighterClass::Archer).then(|| meshes.add(Torus::new(0.974, 1.0)));
    let mage_seal = (class == FighterClass::Mage).then(|| meshes.add(mage_ritual_seal_mesh()));
    let sky_arrow = (class == FighterClass::Archer).then(|| meshes.add(sky_arrow_mesh()));
    let sky_emblem = (class == FighterClass::Archer).then(|| meshes.add(sky_bow_emblem()));
    let crescent = if class == FighterClass::Samurai {
        Some(meshes.add(lunar_blade_mesh()))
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
    let trail = matches!(class, FighterClass::Archer | FighterClass::Mage).then(|| {
        let colors = if class == FighterClass::Archer {
            [
                Color::srgba(0.25, 0.91, 0.66, 0.87),
                Color::srgba(1.0, 0.86, 0.48, 0.90),
            ]
        } else {
            [
                Color::srgba(0.75, 0.43, 1.0, 0.91),
                Color::srgba(1.0, 0.87, 0.61, 0.88),
            ]
        };

        [
            materials.add(StandardMaterial {
                base_color: colors[0],
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: colors[1],
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            }),
        ]
    });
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
        } else if class == FighterClass::Archer && i == 27 {
            sky_emblem.as_ref().unwrap().clone()
        } else if class == FighterClass::Mage && i == 0 {
            mage_seal.as_ref().unwrap().clone()
        } else if class == FighterClass::Archer && (10..27).contains(&i) {
            sky_arrow.as_ref().unwrap().clone()
        } else if class == FighterClass::Archer && (i == 1 || i >= 28) {
            thin_ring.as_ref().unwrap().clone()
        } else if i < 2 {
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
            } else if class == FighterClass::Archer && i == 27 {
                accent.clone()
            } else if matches!(class, FighterClass::Archer | FighterClass::Mage)
                && (3..28).contains(&i)
            {
                trail.as_ref().unwrap()[i % 2].clone()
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
    bow_pose: Res<crate::bow_visual::BowVisualPose>,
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
    // Archer uses this same pool for Q/E charge, but not for idle, movement or X.
    let charging = d.class == FighterClass::Archer
        && matches!(d.player.pose, Move::Shoot(Shot::Pierce | Shot::Volley))
        && !d.lost
        && !d.won;
    if !active && !charging {
        if let Ok((mut lamp, _)) = lighting.get_single_mut() {
            if lamp.intensity != 0.0 {
                lamp.intensity = 0.0;
            }
        }
        for (_, _, mut vis) in &mut q {
            vis.set_if_neq(Visibility::Hidden);
        }
        return;
    }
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
        } else if lamp.intensity != 0.0 {
            lamp.intensity = 0.0;
        }
    }
    for (UltimateVisual(i), mut tr, mut vis) in &mut q {
        if class == FighterClass::Archer {
            // Evaluate in a local copy. Hidden pool entries must not dirty ECS transforms.
            let mut next = *tr;
            let showing = archer_spectacle(
                *i,
                &mut next,
                d.player,
                bow_pose.release,
                target,
                impact_radius,
            );
            if showing {
                tr.set_if_neq(next);
            }
            vis.set_if_neq(if showing {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            continue;
        }
        if !active || t > duration {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        vis.set_if_neq(Visibility::Inherited);
        tr.rotation = Quat::IDENTITY;
        let phase = (t / duration).clamp(0.0, 1.0);
        let ring = |r: f32| Vec3::new(r, 0.7, r);
        let age = last_hit.map_or(-1.0, |at| t - at);
        match class {
            FighterClass::Samurai => {
                // Three sweeping crescents follow the actual landed contact clocks.
                if *i < 2 {
                    if let Some(pose) = lunar_blade_pose(*i, t, impact_radius, facing, center) {
                        *tr = pose;
                    } else {
                        vis.set_if_neq(Visibility::Hidden);
                    }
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
                    vis.set_if_neq(Visibility::Hidden);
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
                    // Outer boundary is the actual full-radius hit even
                    // before/at contact; only the inner shockwave animates.
                    tr.scale = ring(if *i == 0 {
                        impact_radius
                    } else {
                        (r * radius_scale).min(impact_radius) * 0.8
                    });
                } else if *i > 2 && age >= 0.0 && age < 0.56 {
                    let n = (*i - 3) as f32;
                    let a = (n % 11.0) * 0.571;
                    let dir = Vec3::new(a.sin(), 0.0, a.cos());
                    if n < 11.0 {
                        // The contact event emits a single branching ground fracture;
                        // avoid a second set of straight glowing placeholder bars.
                        vis.set_if_neq(Visibility::Hidden);
                        continue;
                    }
                    tr.translation = center
                        + dir * (0.6 + age * 5.6) * radius_scale
                        + Vec3::Y * (0.08 + (age * 14.0).sin().max(0.0) * 0.45);
                    tr.rotation = Quat::from_rotation_y(a) * Quat::from_rotation_z(age * 3.0);
                    tr.scale = Vec3::new(0.24, 0.42, 0.7) * (1.0 - age / 0.56).max(0.03);
                } else {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
            FighterClass::Archer => unreachable!(),
            FighterClass::Mage => {
                if *i < 2 {
                    let r = mage_ritual_radius(*i, t, impact_radius, radius_scale);
                    tr.translation = center
                        + Vec3::Y
                            * if *i == 0 {
                                0.07
                            } else if t < 1.34 {
                                1.5 + 0.35 * (t * 4.0).cos()
                            } else {
                                // Same orbit becomes a low shock ripple on actual
                                // final pulse, inside the still-present seal.
                                0.12 + 0.23 * (1.0 - ((t - 1.34) / 0.28).clamp(0.0, 1.0))
                            };
                    tr.scale = ring(r);
                    if *i == 1 && t < 1.34 {
                        tr.rotation =
                            Quat::from_rotation_z(t * 1.8) * Quat::from_rotation_y(t * 3.2);
                    }
                } else if *i == 2 {
                    if t > 1.34 {
                        vis.set_if_neq(Visibility::Hidden);
                        continue;
                    }
                    let fall = ((t - 0.75) / 0.59).clamp(0.0, 1.0);
                    // Keep the focus below the upper HUD at the
                    // normal combat camera; it still descends on
                    // the existing final impact clock.
                    tr.translation = center + Vec3::Y * (1.95 * (1.0 - fall) + 0.40);
                    tr.rotation = Quat::from_rotation_y(t * 2.8) * Quat::from_rotation_z(t * 0.32);
                    tr.scale = Vec3::splat(0.34 + 0.50 * (t / 1.1).min(1.0));
                } else {
                    let n = (*i - 3) as f32;
                    if n < 6.0 && t <= 1.34 {
                        let fall = ((t - 0.75) / 0.59).clamp(0.0, 1.0);
                        let a = n * std::f32::consts::TAU / 6.0 + t * 3.0;
                        tr.translation = center
                            + Vec3::new(a.cos() * 0.46, 2.0 * (1.0 - fall) + 0.88, a.sin() * 0.46);
                        tr.rotation = Quat::from_rotation_arc(Vec3::Z, Vec3::NEG_Y);
                        tr.scale = Vec3::new(0.12, 0.12, 1.5 + fall * 0.65);
                        continue;
                    }
                    let a = n * 0.571 + t * 1.6;
                    let r = if t < 1.34 {
                        (1.9 * (1.0 - phase * 0.55)).min((impact_radius - 0.45).max(0.1))
                    } else {
                        (0.5 + ((t - 1.34) * 6.0).min(3.2)).min((impact_radius - 0.73).max(0.1))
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
                    tr.scale = Vec3::new(0.16, 0.16, if t < 1.34 { 0.9 } else { 1.45 });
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
    nock: Option<crate::bow_visual::BowReleasePose>,
    target: Vec3,
    radius: f32,
) -> bool {
    let t = action.elapsed;
    let beam = |tr: &mut Transform, pos, direction, width, length| {
        tr.translation = pos;
        tr.rotation = Quat::from_rotation_arc(Vec3::Z, direction);
        tr.scale = Vec3::new(width, width, length);
    };
    tr.rotation = Quat::IDENTITY;
    match action.pose {
        Move::Shoot(shot @ (Shot::Pierce | Shot::Volley)) => {
            let Some(nock) = nock else {
                return false;
            };
            let facing = nock.orientation * Vec3::Z;
            let origin = nock.position + facing * 0.20;
            let front = Quat::from_rotation_arc(Vec3::Y, facing);
            let at = action.next_shot_contact(shot);
            if t >= at || shot == Shot::Volley && action.volley_waves >= 3 {
                return false;
            }
            let start = if shot == Shot::Volley && action.volley_waves > 0 {
                at - (action.last_shot_contact(shot) - action.shot_contact(shot)) * 0.5
            } else {
                0.0
            };
            let charge = ((t - start) / (at - start).max(0.01)).clamp(0.0, 1.0);
            // This pool draws only the gathering energy before release.
            // Every released wave is instead emitted from the real nock and
            // actual Flight direction by projectile_release below.
            if i < 2 {
                let r = 0.54 - charge * 0.14 + i as f32 * 0.10;
                tr.translation = origin + facing * (-0.10 + i as f32 * 0.17);
                tr.rotation = front * Quat::from_rotation_y(t * 3.0);
                tr.scale = Vec3::new(r, 1.1, r);
                return true;
            }
            if i == 2 {
                tr.translation = origin + facing * 0.16;
                tr.scale = Vec3::splat(0.06 + charge * 0.16);
                return true;
            }
            if i < 10 {
                let a = (i - 3) as f32 * 2.4 + t * 7.0;
                let local = Vec3::new(a.cos(), a.sin(), 0.0);
                let lateral = Quat::from_rotation_arc(Vec3::Z, facing) * local;
                let r = 0.16 + 0.38 * (1.0 - charge);
                let dir = (facing + lateral * 0.5).normalize();
                beam(
                    tr,
                    origin + lateral * r - facing * 0.18,
                    dir,
                    0.032,
                    0.12 + charge * 0.23,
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
                // Generic sphere remains the nock-charge spark, not the
                // ultimate's celestial source.
                return false;
            }
            if i == 27 {
                // Keep the drawn bow below the warning HUD in the ordinary camera.
                tr.translation = target + Vec3::Y * (2.03 + 0.14 * (t * 4.0).sin());
                tr.rotation =
                    Quat::from_rotation_x(-0.22) * Quat::from_rotation_y(0.18 * (t * 3.0).sin());
                tr.scale = Vec3::splat(0.54 + 0.08 * (t * 9.0).sin().abs());
                return t < times.last().unwrap().0;
            }
            if i >= 28 {
                if i == 28 || i == 29 {
                    tr.translation = target + Vec3::Y * (2.7 + (i - 28) as f32 * 0.25);
                    tr.rotation = Quat::from_rotation_y(t * 4.0)
                        * Quat::from_rotation_z(0.32 * ((i - 28) as f32 * 2.0 - 1.0));
                    tr.scale = Vec3::new(radius * 0.68, 0.9, radius * 0.68);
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
                        if i % 3 == 0 { 0.12 } else { 0.075 },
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

// Distinct compact meshes on the existing authoritative Flight entity,
// all oriented +Z. No extra projectiles, transforms or collision shape.
#[derive(Clone, Copy)]
enum FlightArt {
    PiercingArrow,
    VolleyArrow,
    LightningLance,
}
fn skill_projectile_mesh(art: FlightArt) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    // z, radius, centerline x, vertex color. All use five rings, six sides.
    // Q is a long needle, E a compact feather, the lance has an angular
    // violet-white centerline rather than a stretched basic spark-orb.
    let rings = match art {
        FlightArt::PiercingArrow => [
            (-1.35, 0.006, 0.0, [0.09, 0.70, 0.55, 1.0]),
            (-0.85, 0.025, 0.0, [0.15, 0.95, 0.74, 1.0]),
            (0.25, 0.042, 0.0, [0.65, 1.0, 0.86, 1.0]),
            (0.52, 0.095, 0.0, [1.0, 0.92, 0.38, 1.0]),
            (0.84, 0.002, 0.0, [1.0, 1.0, 0.90, 1.0]),
        ],
        FlightArt::VolleyArrow => [
            (-0.77, 0.008, 0.0, [0.12, 0.55, 0.52, 1.0]),
            (-0.46, 0.105, 0.0, [0.24, 0.92, 0.75, 1.0]),
            (0.14, 0.036, 0.0, [0.44, 1.0, 0.91, 1.0]),
            (0.30, 0.064, 0.0, [0.70, 1.0, 0.62, 1.0]),
            (0.53, 0.002, 0.0, [1.0, 1.0, 0.78, 1.0]),
        ],
        FlightArt::LightningLance => [
            (-1.16, 0.015, -0.07, [0.29, 0.10, 0.64, 1.0]),
            (-0.70, 0.060, 0.12, [0.57, 0.28, 1.0, 1.0]),
            (-0.21, 0.105, -0.12, [0.83, 0.63, 1.0, 1.0]),
            (0.38, 0.075, 0.075, [0.96, 0.88, 1.0, 1.0]),
            (0.82, 0.002, 0.0, [1.0, 0.98, 1.0, 1.0]),
        ],
    };
    let vertex = |r: usize, side: usize| {
        let angle = side as f32 * std::f32::consts::TAU / 6.0;
        let (z, width, offset, color) = rings[r];
        (
            [offset + width * angle.cos(), width * angle.sin(), z],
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
/// Both new launches and restored Flight snapshots use the same visual scale.
pub(super) fn projectile_visual_scale(class: FighterClass, shot: Shot) -> Vec3 {
    if class == FighterClass::Archer && shot == Shot::Pierce {
        Vec3::new(1.35, 1.35, 1.25)
    } else {
        Vec3::ONE
    }
}
pub(super) fn skill_projectile(
    effects: &Effects,
    class: FighterClass,
    shot: Shot,
) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
    let mesh = match (class, shot) {
        (FighterClass::Archer, Shot::Pierce) => effects.skill_arrow.clone(),
        (FighterClass::Archer, Shot::Volley) => effects.skill_volley.clone(),
        (FighterClass::Mage, Shot::Pierce) => effects.skill_lance.clone(),
        _ => return None,
    };
    Some((mesh, effects.skill_arrow_material.clone()))
}

#[cfg(test)]
mod idle_change_tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Dirty {
        transforms: usize,
        visibility: usize,
        lamps: usize,
    }

    fn observe_ultimate(
        transforms: Query<Entity, (With<UltimateVisual>, Changed<Transform>)>,
        visibility: Query<Entity, (With<UltimateVisual>, Changed<Visibility>)>,
        lamps: Query<Entity, (With<UltimateLight>, Changed<PointLight>)>,
        mut dirty: ResMut<Dirty>,
    ) {
        dirty.transforms = transforms.iter().count();
        dirty.visibility = visibility.iter().count();
        dirty.lamps = lamps.iter().count();
    }

    fn assert_clean(app: &App) {
        let d = app.world().resource::<Dirty>();
        assert_eq!((d.transforms, d.visibility, d.lamps), (0, 0, 0));
    }

    #[test]
    fn three_projectile_meshes_are_distinct_bounded_and_finite() {
        use bevy::render::mesh::VertexAttributeValues;
        let mut points = Vec::new();
        for art in [
            FlightArt::PiercingArrow,
            FlightArt::VolleyArrow,
            FlightArt::LightningLance,
        ] {
            let mesh = skill_projectile_mesh(art);
            let Some(VertexAttributeValues::Float32x3(verts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("positions")
            };
            assert_eq!(verts.len(), 4 * 6 * 6);
            let Some(VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("colors")
            };
            assert_eq!(colors.len(), verts.len());
            assert!(verts.iter().flatten().all(|v| v.is_finite()));
            assert!(verts
                .iter()
                .all(|v| v[0].abs() < 0.25 && v[1].abs() < 0.12 && v[2] >= -1.35 && v[2] <= 0.84));
            let nose = verts.iter().max_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
            assert!(nose[2] >= 0.50 && nose[0].hypot(nose[1]) < 0.003);
            points.push(verts.clone());
        }
        assert_ne!(points[0], points[1]);
        assert_ne!(points[0], points[2]);
        assert_ne!(points[1], points[2]);
        assert_eq!(
            projectile_visual_scale(FighterClass::Mage, Shot::Pierce),
            Vec3::ONE
        );
        assert_eq!(
            projectile_visual_scale(FighterClass::Archer, Shot::Pierce),
            Vec3::new(1.35, 1.35, 1.25)
        );
    }

    #[test]
    fn meteor_stamp_is_planar_with_exact_outer_contact_radius() {
        use bevy::render::mesh::VertexAttributeValues;
        for (ornamented, expected) in [(false, 64 * 3), (true, 64 * 6 + 40 * 6 + 8 * 3)] {
            let mesh = meteor_ground_mesh(ornamented);
            let Some(VertexAttributeValues::Float32x3(verts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("positions")
            };
            assert_eq!(verts.len(), expected);
            let mut max_radius = 0.0f32;
            for v in verts {
                assert_eq!(v[1], 0.0);
                max_radius = max_radius.max(v[0].hypot(v[2]));
                assert!(v[0].hypot(v[2]) <= 1.00001);
            }
            assert!((max_radius - 1.0).abs() < 0.00001);
            for tri in verts.chunks_exact(3) {
                let a = Vec3::from_array(tri[0]);
                let b = Vec3::from_array(tri[1]);
                let c = Vec3::from_array(tri[2]);
                assert!((b - a).cross(c - a).y > 0.0);
            }
        }
    }

    #[test]
    fn mage_starfall_seal_and_fragments_are_bounded_and_keep_actual_outer_radius() {
        use bevy::render::mesh::VertexAttributeValues;
        for (mesh, count, seal) in [
            (mage_ritual_seal_mesh(), (64 * 2 + 24 * 2 + 8 * 8) * 3, true),
            (mage_star_fragment_mesh(), 16 * 3, false),
        ] {
            let Some(VertexAttributeValues::Float32x3(verts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("positions")
            };
            assert_eq!(verts.len(), count);
            for p in verts {
                assert!(p.iter().all(|v| v.is_finite() && v.abs() <= 1.00001));
                if seal {
                    assert_eq!(p[1], 0.0);
                    assert!(p[0].hypot(p[2]) <= 1.00001);
                }
            }
        }
        for r in [1.55, 2.8, 3.7] {
            for t in [0.0, 0.78, 1.33, 1.34, 1.57, 1.88] {
                assert_eq!(mage_ritual_radius(0, t, r, r / 2.8), r);
                let inner = mage_ritual_radius(1, t, r, r / 2.8);
                assert!(inner <= r && inner > 0.0);
            }
        }
    }

    #[test]
    fn lunar_crescent_budget_and_reveal_follow_authored_pulses() {
        use bevy::render::mesh::VertexAttributeValues;
        let mesh = lunar_blade_mesh();
        let Some(VertexAttributeValues::Float32x3(verts)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions")
        };
        assert_eq!(verts.len(), 64 * 3);
        assert!(verts
            .iter()
            .all(|p| p[0].hypot(p[2]) <= 1.00001 && p[1] >= -0.341 && p[1] <= 0.221));
        assert!(verts.iter().any(|p| p[1] < -0.30));
        for radius in [2.45, 3.10] {
            let at = FighterClass::Samurai.ultimate_times();
            assert!(lunar_blade_pose(0, 0.1, radius, Vec3::Z, Vec3::ZERO).is_some());
            assert!(lunar_blade_pose(1, 0.1, radius, Vec3::Z, Vec3::ZERO).is_none());
            for (time, _) in at {
                for slot in 0..=1 {
                    let pose =
                        lunar_blade_pose(slot, *time + 0.02, radius, Vec3::Z, Vec3::ZERO).unwrap();
                    assert!(pose.scale.x <= radius && pose.scale.z <= radius);
                    assert!(pose.scale.x >= radius * 0.70);
                }
                assert!(lunar_blade_pose(1, *time + 0.25, radius, Vec3::Z, Vec3::ZERO).is_none());
            }
        }
    }

    #[test]
    fn sky_bow_and_arrow_meshes_are_bounded_and_f_only_slots() {
        use bevy::render::mesh::VertexAttributeValues;
        for (mesh, count) in [(sky_arrow_mesh(), 14 * 3), (sky_bow_emblem(), 41 * 3)] {
            let Some(VertexAttributeValues::Float32x3(verts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("positions")
            };
            assert_eq!(verts.len(), count);
            for v in verts {
                assert!(v.iter().all(|p| p.is_finite() && p.abs() <= 1.0));
            }
        }
        let mut tr = Transform::IDENTITY;
        let mut action = Action::default();
        action.pose = Move::Ultimate(FighterClass::Archer);
        action.elapsed = 0.2;
        assert!(!archer_spectacle(2, &mut tr, action, None, Vec3::ZERO, 3.0));
        assert!(archer_spectacle(27, &mut tr, action, None, Vec3::ZERO, 3.0));
        assert!(tr.translation.y < 2.8);
        action = Action::default();
        action.pose = Move::Shoot(Shot::Pierce);
        let nock = Some(crate::bow_visual::BowReleasePose {
            position: Vec3::ZERO,
            orientation: Quat::IDENTITY,
        });
        assert!(archer_spectacle(2, &mut tr, action, nock, Vec3::ZERO, 3.0));
        assert!(!archer_spectacle(
            27,
            &mut tr,
            action,
            nock,
            Vec3::ZERO,
            3.0
        ));
    }

    #[test]
    fn archer_pool_idle_does_not_dirty_transforms_and_preserves_charge_and_ultimate() {
        let mut app = App::new();
        let mut arena = Arena::default();
        arena.duel = arena.duel.with_class(FighterClass::Archer);
        app.insert_resource(arena)
            .insert_resource(crate::bow_visual::BowVisualPose {
                release: Some(crate::bow_visual::BowReleasePose {
                    position: Vec3::Y,
                    orientation: Quat::IDENTITY,
                }),
            })
            .init_resource::<Dirty>()
            .add_systems(Update, (update_ultimates, observe_ultimate).chain());
        app.world_mut().spawn((Actor::Player, Transform::IDENTITY));
        let lamp = app
            .world_mut()
            .spawn((
                UltimateLight,
                PointLight {
                    intensity: 0.0,
                    ..default()
                },
                Transform::IDENTITY,
            ))
            .id();
        let pool: Vec<_> = (0..48)
            .map(|i| {
                app.world_mut()
                    .spawn((
                        UltimateVisual(i),
                        Transform::from_rotation(Quat::from_rotation_x(0.7)),
                        Visibility::Hidden,
                    ))
                    .id()
            })
            .collect();
        app.update();
        app.update();
        assert_clean(&app);
        assert_eq!(
            app.world().get::<Transform>(pool[0]).unwrap().rotation,
            Quat::from_rotation_x(0.7)
        );
        // Real authored Q charge path and F path, not a game-rule outcome.
        for pose in [
            Move::Shoot(Shot::Pierce),
            Move::Shoot(Shot::Volley),
            Move::Ultimate(FighterClass::Archer),
        ] {
            {
                let mut a = app.world_mut().resource_mut::<Arena>();
                a.duel.player.pose = pose;
                a.duel.player.elapsed = 0.1;
            }
            app.update();
            assert_eq!(
                app.world().get::<Visibility>(pool[0]),
                Some(&Visibility::Inherited)
            );
            assert_ne!(
                app.world().get::<Transform>(pool[0]).unwrap().rotation,
                Quat::from_rotation_x(0.7)
            );
            if matches!(pose, Move::Ultimate(_)) {
                assert!(app.world().get::<PointLight>(lamp).unwrap().intensity > 0.0);
            } else {
                assert_eq!(app.world().get::<PointLight>(lamp).unwrap().intensity, 0.0);
                assert_eq!(
                    app.world().get::<Visibility>(pool[47]),
                    Some(&Visibility::Hidden)
                );
            }
        }
        app.world_mut().resource_mut::<Arena>().duel.player.pose = Move::Idle;
        app.update();
        assert!(pool
            .iter()
            .all(|&id| app.world().get::<Visibility>(id) == Some(&Visibility::Hidden)));
        assert_eq!(app.world().get::<PointLight>(lamp).unwrap().intensity, 0.0);
        app.update();
        assert_clean(&app);
    }

    fn observe_meteors(
        transforms: Query<Entity, (With<MeteorVisual>, Changed<Transform>)>,
        visibility: Query<Entity, (With<MeteorVisual>, Changed<Visibility>)>,
        mut dirty: ResMut<Dirty>,
    ) {
        dirty.transforms = transforms.iter().count();
        dirty.visibility = visibility.iter().count();
    }

    #[test]
    fn king_inactive_hazards_do_not_dirty_and_active_roots_are_restored() {
        let mut app = App::new();
        let mut arena = Arena::default();
        arena.duel = arena.duel.with_elite_guard(true).with_boss(true);
        assert!(arena.duel.is_king());
        app.insert_resource(arena)
            .init_resource::<Dirty>()
            .add_systems(Update, (update_meteors, observe_meteors).chain());
        let ids: Vec<_> = [
            MeteorKind::RootSpoke,
            MeteorKind::CoreBeacon,
            MeteorKind::RotPool,
            MeteorKind::RotPoolRim,
            MeteorKind::RiftStrip,
        ]
        .into_iter()
        .map(|kind| {
            app.world_mut()
                .spawn((
                    MeteorVisual { index: 0, kind },
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .id()
        })
        .collect();
        app.update();
        app.update();
        assert_clean(&app);
        {
            let mut a = app.world_mut().resource_mut::<Arena>();
            a.duel.target.pose = Move::AreaWindup;
            a.duel.target.elapsed = ENEMY_AREA_CONTACT * 0.5;
            a.duel.target_location = [2.0, -3.0];
        }
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(ids[0]),
            Some(&Visibility::Inherited)
        );
        let root = app.world().get::<Transform>(ids[0]).unwrap();
        assert_eq!(root.translation, Vec3::new(2.0, 0.08, -3.0));
        assert!(root.scale.x > 0.0);
        app.world_mut().resource_mut::<Arena>().duel.target.pose = Move::Idle;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(ids[0]),
            Some(&Visibility::Hidden)
        );
        app.update();
        assert_clean(&app);
    }
}

#[cfg(test)]
mod ranged_accent_tests {
    use super::*;
    #[test]
    fn eight_distinct_bounded_fantasy_skill_glyphs() {
        let glyphs: Vec<_> = (0..8).map(ranged_accent_vertices).collect();
        let bounds = |g: &Vec<([f32; 3], [f32; 4])>| {
            g.iter().fold([0.0_f32; 3], |mut acc, (p, _)| {
                for i in 0..3 {
                    acc[i] = acc[i].max(p[i].abs());
                }
                acc
            })
        };
        for (i, g) in glyphs.iter().enumerate() {
            assert!(g.len() <= 60 && !g.is_empty() && g.len() % 3 == 0);
            assert!(g
                .iter()
                .all(|(p, c)| p.iter().all(|v| v.is_finite() && v.abs() <= 0.75)
                    && c.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))));
            for old in &glyphs[..i] {
                assert_ne!(g, old);
            }
        }
        let q = bounds(&glyphs[0]);
        let e = bounds(&glyphs[1]);
        assert!(q[2] > e[2] && e[0] > q[0]);
        let q = bounds(&glyphs[2]);
        let e = bounds(&glyphs[3]);
        assert!(q[2] > e[2] && e[0] > q[0]);
    }

    #[test]
    fn chosen_ranged_q_glyphs_only_apply_to_actual_pierce_waves() {
        use super::super::duel::QSkill::*;
        for (skill, base) in [(MoonThread, 4), (StarCharges, 6)] {
            assert_eq!(
                alternate_ranged_q_index(skill, Shot::Pierce, false),
                Some(base)
            );
            assert_eq!(
                alternate_ranged_q_index(skill, Shot::Pierce, true),
                Some(base + 1)
            );
            assert_eq!(alternate_ranged_q_index(skill, Shot::Normal, false), None);
            assert_eq!(alternate_ranged_q_index(skill, Shot::Volley, true), None);
        }
        assert_eq!(alternate_ranged_q_index(Dash, Shot::Pierce, true), None);
    }

    #[test]
    fn ordinary_bow_and_normal_attack_keep_existing_effects() {
        use crate::bow_visual::RangedVisualKit::*;
        for shot in [Shot::Normal, Shot::Pierce, Shot::Volley] {
            assert_eq!(ranged_accent_index(Bow, shot), None);
        }
        for kit in [Crossbow, ArcaneFocus] {
            assert_eq!(ranged_accent_index(kit, Shot::Normal), None);
        }
        assert_eq!(ranged_accent_index(Crossbow, Shot::Pierce), Some(0));
        assert_eq!(ranged_accent_index(Crossbow, Shot::Volley), Some(1));
        assert_eq!(ranged_accent_index(ArcaneFocus, Shot::Pierce), Some(2));
        assert_eq!(ranged_accent_index(ArcaneFocus, Shot::Volley), Some(3));
    }
}
