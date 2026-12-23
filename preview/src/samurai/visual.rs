#[path = "boss_model.rs"]
mod boss_model;
#[path = "kit_geometry.rs"]
mod kit_geometry;
#[cfg(feature = "group-core")]
pub(super) use kit_geometry::{RigJointFilter, VisualKit};
#[path = "run_gait.rs"]
mod run_gait;

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use bevy::{
    animation::{graph::AnimationNodeIndex, transition::AnimationTransitions, RepeatAnimation},
    asset::{LoadState, RecursiveDependencyLoadState},
    gltf::Gltf,
    prelude::*,
    render::{render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
    scene::SceneInstanceReady,
};

use super::{
    duel::{
        Armor, Gear, Kit, Move, SetPiece, Weapon, CLOSE_CONTACT_1, CLOSE_CONTACT_2,
        ENEMY_AREA_CONTACT, HEAVY_CONTACT, LIGHT_CONTACT, LUNGE_CONTACT,
    },
    Actor, Arena, FLINCH_DURATION,
};

const MODEL: &str = "models/characters/samurai/samurai.glb";
const NAMES: [&str; 14] = [
    "Idle",
    "Walk",
    "Run",
    "Dodge",
    "Light1",
    "Light2",
    "Light3",
    "Parry",
    "Dash",
    "HeavyCombo",
    "Hit",
    "HitReaction",
    "Death",
    "LightCombo",
];

const COMBAT_CLIPS: &str = "models/characters/samurai/combat-clips.glb";
const AUTHORED: [&str; 53] = [
    "CoffinChop",
    "ObsidianCleave",
    "ExecutionerSweep",
    "BastionBrace",
    "BastionCharge",
    "BastionSlam",
    "BastionStuck",
    "BastionSweep",
    "QueenSeal",
    "SnareStarCast",
    "QueenEcho",
    "QueenNova",
    "QueenMeteor",
    "QueenLunge",
    "QueenOpen",
    "EaterRitual",
    "EaterMeteor",
    "HunterPounce",
    "PostureBreak",
    "BladeVictory",
    "BossCollapse",
    "UltimateMoon",
    "UltimateQuake",
    "UltimateRain",
    "UltimateStar",
    "CombatRoll",
    "BladeRoll",
    "AxeRoll",
    "MageRoll",
    "BladeGuard",
    "AxeGuard",
    "HeavyRecoil",
    "CombatSlash1",
    "CombatSlash2",
    "CombatSlash3",
    "CombatDash",
    "CombatSweep",
    "AxeSlam",
    "MageQuick",
    "MagePower",
    "MageArea",
    "MageWard",
    "BowFocus",
    "CombatBackstep",
    "AxeSlash1",
    "AxeSlash2",
    "AxeSlash3",
    "LinkSlash",
    "BowPierce",
    "BowVolley",
    "BowStrafe",
    "BowStrafePierce",
    "BowStrafeVolley",
];

#[derive(Resource)]
pub(super) struct SamuraiModel(Handle<Gltf>, Option<Handle<Gltf>>, Handle<Gltf>);

#[derive(Component)]
pub(super) struct Fallback;

#[derive(Component)]
pub(super) struct PlayerSwordJoint;
#[derive(Component)]
pub(super) struct PlayerPelvisJoint;

#[derive(Clone)]
struct Clips {
    graph: Handle<AnimationGraph>,
    indices: HashMap<&'static str, (AnimationNodeIndex, Handle<AnimationClip>)>,
}

impl Clips {
    fn choose(&self, pose: Move) -> (&'static str, AnimationNodeIndex, &Handle<AnimationClip>) {
        self.choose_authored(pose, None)
    }
    fn choose_authored(
        &self,
        pose: Move,
        authored: Option<&'static str>,
    ) -> (&'static str, AnimationNodeIndex, &Handle<AnimationClip>) {
        let preferred = authored
            .filter(|n| self.indices.contains_key(n))
            .unwrap_or_else(|| match pose {
                Move::Idle => "Idle",
                Move::Walk => "Walk",
                Move::Run => "Run",
                Move::Dodge => "Dodge",
                Move::Ultimate(_) | Move::Heavy | Move::AreaWindup | Move::Cleave | Move::Nova => {
                    "HeavyCombo"
                }
                Move::Light(1) | Move::Windup => "Light1",
                Move::Light(2) => "Light2",
                Move::Light(_) => "Light3",
                Move::Parry | Move::Guard => "Parry",
                Move::Cast | Move::EchoCast | Move::MeteorRain => "HeavyCombo",
                Move::Dash | Move::Lunge => "Dash",
                Move::Shoot(_) => "Idle",
                Move::Backstep => "Walk",
                Move::Retreat => "Walk",
                Move::CloseSlash(1) => "Light1",
                Move::CloseSlash(_) => "Light2",
                Move::Open => "HitReaction",
                Move::Hit | Move::Countered => "HitReaction",
                Move::Down => "Death",
            });
        let name = if self.indices.contains_key(preferred) {
            preferred
        } else {
            match preferred {
                "Run" if self.indices.contains_key("Walk") => "Walk",
                "HeavyCombo" if self.indices.contains_key("Light3") => "Light3",
                "Light2" | "Light3" | "Dash" if self.indices.contains_key("Light1") => "Light1",
                "HitReaction" if self.indices.contains_key("Hit") => "Hit",
                "Death" if self.indices.contains_key("Hit") => "Hit",
                _ => "Idle",
            }
        };
        let &(index, ref clip) = self
            .indices
            .get(name)
            .expect("Idle is checked during loading");
        (name, index, clip)
    }
}

#[derive(Component)]
pub(super) struct PendingScene {
    actor: Actor,
    root: Entity,
    clips: Clips,
}

#[derive(Component)]
pub(super) struct FighterAnimation {
    actor: Actor,
    root: Entity,
    run_gait: run_gait::RunGait,
    run_diagnostics: bool,
    clips: Clips,
    current: Move,
    current_clip: &'static str,
    seen: HashSet<&'static str>,
}

pub(super) fn load_model(mut commands: Commands, assets: Res<AssetServer>, arena: Res<Arena>) {
    commands.insert_resource(SamuraiModel(
        assets.load(MODEL),
        (arena.duel.class == super::duel::FighterClass::Archer)
            .then(|| assets.load("models/characters/archer/eirin.glb")),
        assets.load(COMBAT_CLIPS),
    ));
}

pub(super) fn resolve_model(
    mut commands: Commands,
    pending: Option<Res<SamuraiModel>>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    roots: Query<(Entity, &Actor)>,
    mut arena: ResMut<Arena>,
) {
    let Some(pending) = pending else {
        return;
    };
    for handle in std::iter::once(&pending.0)
        .chain(pending.1.iter())
        .chain(std::iter::once(&pending.2))
    {
        match assets.get_load_states(handle.id()) {
            Some((LoadState::Failed(problem), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(problem))) => {
                error!("Samurai model unavailable: {problem}");
                arena.model_problem = true;
                commands.remove_resource::<SamuraiModel>();
                return;
            }
            _ if !assets.is_loaded_with_dependencies(handle.id()) => return,
            _ => {}
        }
    }
    for (root, &actor) in &roots {
        let handle = if actor == Actor::Player {
            pending.1.as_ref().unwrap_or(&pending.0)
        } else {
            &pending.0
        };
        let Some(gltf) = gltfs.get(handle) else {
            return;
        };
        let Some(scene) = gltf.default_scene.as_ref().or_else(|| gltf.scenes.first()) else {
            arena.model_problem = true;
            commands.remove_resource::<SamuraiModel>();
            return;
        };
        if !gltf.named_animations.contains_key("Idle")
            || !gltf.named_animations.contains_key("Walk")
        {
            error!("Samurai glTF requires named Idle and Walk clips");
            arena.model_problem = true;
            commands.remove_resource::<SamuraiModel>();
            return;
        }
        let Some(combat) = gltfs.get(&pending.2) else {
            return;
        };
        let mut named: Vec<_> = NAMES
            .into_iter()
            .filter_map(|name| gltf.named_animations.get(name).map(|h| (name, h.clone())))
            .collect();
        named.extend(
            AUTHORED
                .into_iter()
                .filter_map(|name| combat.named_animations.get(name).map(|h| (name, h.clone()))),
        );
        if AUTHORED
            .iter()
            .any(|name| !combat.named_animations.contains_key(*name))
        {
            error!("Combat animation pack is incomplete");
            arena.model_problem = true;
            commands.remove_resource::<SamuraiModel>();
            return;
        }
        let (graph, nodes) = AnimationGraph::from_clips(named.iter().map(|(_, clip)| clip.clone()));
        let indices = named
            .into_iter()
            .zip(nodes)
            .map(|((name, clip), node)| (name, (node, clip)))
            .collect();
        let binding = Clips {
            graph: graphs.add(graph),
            indices,
        };
        info!(
            "Samurai animation clips: {:?}",
            binding.indices.keys().collect::<Vec<_>>()
        );

        let child = commands
            .spawn((
                PendingScene {
                    actor,
                    root,
                    clips: binding.clone(),
                },
                SceneRoot(scene.clone()),
                Visibility::Hidden,
            ))
            .observe(scene_ready)
            .id();
        commands.entity(root).add_child(child);
    }
    commands.remove_resource::<SamuraiModel>();
}

/// Both duel and group mount the same class-valid actual weapon geometry on
/// the animated right hand. Invalid weapon IDs never substitute an axe.
pub(super) fn mount_barbarian_weapon(
    commands: &mut Commands,
    entity: Entity,
    weapon: Weapon,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> bool {
    if !matches!(weapon, Weapon::Axe | Weapon::Maul) {
        return false;
    }
    let grip = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.13, 0.065),
        perceptual_roughness: 0.87,
        ..default()
    });
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.43, 0.46),
        metallic: 0.78,
        perceptual_roughness: 0.38,
        ..default()
    });
    let edge = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.80, 0.81),
        metallic: 0.85,
        perceptual_roughness: 0.26,
        ..default()
    });
    let shaft = meshes.add(Cuboid::new(0.046, 0.046, 0.91));
    let maul = weapon == Weapon::Maul;
    let head = meshes.add(Cuboid::new(
        if maul { 0.19 } else { 0.085 },
        if maul { 0.27 } else { 0.33 },
        0.22,
    ));
    let bevel = meshes.add(Cuboid::new(
        if maul { 0.20 } else { 0.065 },
        if maul { 0.055 } else { 0.075 },
        0.24,
    ));
    commands.entity(entity).with_children(|c| {
        c.spawn((
            Name::new("Barbarian haft"),
            Mesh3d(shaft),
            MeshMaterial3d(grip),
            Transform::from_xyz(0.0, 0.04, 0.30),
        ));
        c.spawn((
            Name::new("Barbarian weapon head"),
            Mesh3d(head),
            MeshMaterial3d(metal),
            Transform::from_xyz(0.0, if maul { 0.04 } else { 0.15 }, 0.67),
        ));
        c.spawn((
            Name::new("Barbarian weapon edge"),
            Mesh3d(bevel),
            MeshMaterial3d(edge),
            Transform::from_xyz(0.0, if maul { 0.18 } else { 0.32 }, 0.67),
        ));
    });
    info!(
        "Barbarian weapon mounted: {}",
        if maul { "maul" } else { "axe" }
    );
    true
}

/// Shared selected armor-piece material lookup; the group deliberately
/// admits only Ronin torso until full torso parity, but uses the same slot tint.
pub(super) fn equipment_piece_for_node(armor: Armor, kit: Kit, name: &str) -> SetPiece {
    if name.starts_with("SamuraiArmor_Head") || name.starts_with("Ranger_Hood") {
        kit.head
    } else if name.starts_with("Ranger_Bracers") || name.starts_with("SamuraiArmor_lowerarm") {
        kit.hands
    } else if name.starts_with("Ranger_Feet") {
        kit.feet
    } else if armor == Armor::Wind
        && (name.starts_with("SamuraiArmor_spine")
            || name.starts_with("SamuraiArmor_upperarm")
            || name.starts_with("Ranger_Body")
            || name.starts_with("Ranger_Pauldron"))
    {
        SetPiece::Wind
    } else {
        SetPiece::Plain
    }
}
pub(super) fn equipment_piece_tint(piece: SetPiece, base: Color) -> Color {
    let color = base.to_linear();
    match piece {
        SetPiece::Guard => Color::linear_rgba(
            color.red * 0.25 + 0.035,
            color.green * 0.45 + 0.10,
            color.blue * 0.65 + 0.17,
            color.alpha,
        ),
        SetPiece::Wind => Color::linear_rgba(
            color.red * 0.32 + 0.035,
            color.green * 0.78 + 0.12,
            color.blue * 0.38 + 0.045,
            color.alpha,
        ),
        SetPiece::Plain => base,
    }
}

/// Exact authored normal Longbow appearance, also used by the gated group
/// rig. Keep the actual Eirin bow node and its grip/nock hierarchy intact.
pub(super) fn longbow_node_scale(
    class: super::duel::FighterClass,
    weapon: Weapon,
    name: &str,
) -> Option<Vec3> {
    (class == super::duel::FighterClass::Archer
        && weapon == Weapon::Longbow
        && name == "Eirin_Recurve_Bow")
        .then_some(Vec3::new(1.0, 1.24, 1.06))
}
pub(super) fn longbow_limb_tint(
    class: super::duel::FighterClass,
    weapon: Weapon,
    name: &str,
) -> Option<Color> {
    (class == super::duel::FighterClass::Archer
        && weapon == Weapon::Longbow
        && name.starts_with("Eirin_Recurve_Bow.")
        && !name.ends_with(".2"))
    .then_some(Color::srgb(0.82, 0.65, 0.32))
}

#[cfg(test)]
mod longbow_visual_tests {
    use super::*;
    use crate::samurai::duel::FighterClass;
    #[test]
    fn normal_and_group_use_only_actual_eirin_longbow_node_and_limb_material() {
        assert_eq!(
            longbow_node_scale(FighterClass::Archer, Weapon::Longbow, "Eirin_Recurve_Bow"),
            Some(Vec3::new(1.0, 1.24, 1.06))
        );
        assert!(
            longbow_node_scale(FighterClass::Archer, Weapon::Recurve, "Eirin_Recurve_Bow")
                .is_none()
        );
        assert!(longbow_node_scale(FighterClass::Archer, Weapon::Longbow, "hand_l").is_none());
        assert_eq!(
            longbow_limb_tint(FighterClass::Archer, Weapon::Longbow, "Eirin_Recurve_Bow.0"),
            Some(Color::srgb(0.82, 0.65, 0.32))
        );
        assert!(
            longbow_limb_tint(FighterClass::Archer, Weapon::Longbow, "Eirin_Recurve_Bow.2")
                .is_none()
        );
    }
}

/// Rigid hood shell and split cloth panels on the existing humanoid joints.
/// The front is open so the original character face remains visible.
pub(super) fn mage_hood_mesh() -> Mesh {
    let slices = 12;
    let opening = 0.94_f32;
    let rings = [
        (-0.04, 0.185, 0.165),
        (0.055, 0.185, 0.175),
        (0.16, 0.160, 0.165),
        (0.245, 0.090, 0.115),
        (0.29, 0.008, 0.035),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut face = |a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
        }
    };
    let point = |r: usize, k: usize| {
        let (y, x, z) = rings[r];
        let angle = opening + (std::f32::consts::TAU - 2.0 * opening) * k as f32 / slices as f32;
        Vec3::new(x * angle.sin(), y, z * angle.cos() - 0.012)
    };
    for r in 0..rings.len() - 1 {
        for k in 0..slices {
            let a = point(r, k);
            let b = point(r, k + 1);
            let c = point(r + 1, k + 1);
            let d = point(r + 1, k);
            // This angular direction yields outward normals on the back/side.
            face(a, b, c);
            face(a, c, d);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

pub(super) fn mage_cloth_panel() -> Mesh {
    let points = [
        [-0.11, 0.02, 0.0],
        [0.11, 0.02, 0.0],
        [0.14, 0.38, 0.015],
        [-0.14, 0.38, 0.015],
        [0.0, 0.49, 0.045],
    ];
    let order = [0, 1, 2, 0, 2, 3, 3, 2, 4];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, order.map(|i| points[i]).to_vec())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 9])
}

fn scene_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    pending: Query<&PendingScene>,
    children: Query<&Children>,
    silhouettes: Query<(), With<Fallback>>,
    scene_spawner: Res<SceneSpawner>,
    mut players: Query<&mut AnimationPlayer>,
    names: Query<&Name>,
    rig_joints: Query<(), kit_geometry::RigJointFilter>,
    materials_on_mesh: Query<&MeshMaterial3d<StandardMaterial>>,
    local_transforms: Query<&Transform>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut arena: ResMut<Arena>,
    assets: Res<AssetServer>,
) {
    let scene = trigger.entity();
    let Ok(data) = pending.get(scene) else {
        return;
    };
    let mut count = 0;
    let mut enemy_materials = HashMap::new();
    let sculpt = (data.actor == Actor::Target)
        .then(|| boss_model::Form::for_duel(&arena.duel))
        .flatten()
        .map(|form| {
            info!("Distinct enemy sculpture: {:?}", form);
            boss_model::Sculpt::new(form, &mut meshes, &mut materials, &assets)
        });
    let kit_visuals = (data.actor == Actor::Player).then(|| {
        kit_geometry::VisualKit::new(
            arena.duel.kit,
            arena.duel.class == super::duel::FighterClass::Archer,
            &mut meshes,
            &mut materials,
        )
    });
    let mut storm_parts = 0;
    let mut guard_parts = 0;
    for entity in scene_spawner.iter_instance_entities(trigger.event().instance_id) {
        if let Some(kit) = &kit_visuals {
            if rig_joints.contains(entity) {
                if let Ok(name) = names.get(entity) {
                    kit.mount(&mut commands, entity, name.as_str());
                }
            }
        }
        if let Some(sculpt) = &sculpt {
            if materials_on_mesh.get(entity).is_ok() {
                commands.entity(entity).insert(Visibility::Hidden);
            } else if let Ok(name) = names.get(entity) {
                sculpt.mount(&mut commands, entity, name.as_str());
            }
        }
        if sculpt.is_none()
            && (arena.duel.stalker
                || arena.duel.elite
                || arena.duel.shield
                || arena.duel.mage
                || arena.duel.mini)
            && data.actor == Actor::Target
        {
            // Mesh 8 primitives 0–2 are the brass and the two straw brim materials.
            // Leave charcoal mask, black linen and plate on the same animated rig.
            if (arena.duel.stalker
                || arena.duel.shield
                || arena.duel.mage
                || arena.duel.boss
                || arena.duel.mini)
                && names.get(entity).is_ok_and(|name| {
                    matches!(
                        name.as_str(),
                        "SamuraiArmor_Head.0" | "SamuraiArmor_Head.1" | "SamuraiArmor_Head.2"
                    )
                })
            {
                commands.entity(entity).insert(Visibility::Hidden);
            }

            if let Ok(mesh) = materials_on_mesh.get(entity) {
                if let Some(mut tint) = materials.get(&mesh.0).cloned() {
                    let replacement = enemy_materials.entry(mesh.0.id()).or_insert_with(|| {
                        let color = tint.base_color.to_linear();
                        tint.base_color = if arena.duel.queen {
                            Color::linear_rgba(
                                color.red * 0.55 + 0.12,
                                color.green * 0.22 + 0.025,
                                color.blue * 0.78 + 0.18,
                                color.alpha,
                            )
                        } else if arena.duel.boss {
                            Color::linear_rgba(
                                color.red * 0.18 + 0.035,
                                color.green * 0.32 + 0.045,
                                color.blue * 0.22 + 0.018,
                                color.alpha,
                            )
                        } else if arena.duel.mini {
                            let d = &arena.duel;
                            if d.stalker {
                                Color::linear_rgba(
                                    color.red * 0.20 + 0.025,
                                    color.green * 0.55 + 0.05,
                                    color.blue * 0.24 + 0.03,
                                    color.alpha,
                                )
                            } else if d.mage {
                                Color::linear_rgba(
                                    color.red * 0.44 + 0.13,
                                    color.green * 0.15 + 0.025,
                                    color.blue * 0.72 + 0.20,
                                    color.alpha,
                                )
                            } else if d.shield {
                                Color::linear_rgba(
                                    color.red * 0.64 + 0.21,
                                    color.green * 0.46 + 0.10,
                                    color.blue * 0.18 + 0.02,
                                    color.alpha,
                                )
                            } else if d.elite && d.chapter2 {
                                Color::linear_rgba(
                                    color.red * 0.15 + 0.025,
                                    color.green * 0.22 + 0.04,
                                    color.blue * 0.48 + 0.15,
                                    color.alpha,
                                )
                            } else if d.elite {
                                Color::linear_rgba(
                                    color.red * 0.44 + 0.14,
                                    color.green * 0.19 + 0.025,
                                    color.blue * 0.15 + 0.025,
                                    color.alpha,
                                )
                            } else {
                                Color::linear_rgba(
                                    color.red * 0.36 + 0.33,
                                    color.green * 0.35 + 0.29,
                                    color.blue * 0.28 + 0.22,
                                    color.alpha,
                                )
                            }
                        } else if arena.duel.mage {
                            Color::linear_rgba(
                                color.red * 0.42 + 0.09,
                                color.green * 0.22 + 0.015,
                                color.blue * 0.60 + 0.16,
                                color.alpha,
                            )
                        } else if arena.duel.shield {
                            Color::linear_rgba(
                                color.red * 0.50 + 0.16,
                                color.green * 0.44 + 0.07,
                                color.blue * 0.19 + 0.025,
                                color.alpha,
                            )
                        } else if arena.duel.elite {
                            Color::linear_rgba(
                                color.red * 0.76 + 0.055,
                                color.green * 0.49 + 0.02,
                                color.blue * 0.42,
                                color.alpha,
                            )
                        } else {
                            Color::linear_rgba(
                                color.red * 0.38,
                                color.green * 0.76,
                                color.blue * 0.94,
                                color.alpha,
                            )
                        };
                        materials.add(tint)
                    });
                    commands
                        .entity(entity)
                        .insert(MeshMaterial3d(replacement.clone()));
                }
            }
        }

        if sculpt.is_none() && data.actor == Actor::Target && arena.duel.mage && !arena.duel.mini {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if name.starts_with("Samurai_Blade") {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            if name == "hand_r" {
                let orb = meshes.add(Sphere::new(0.10));
                let material = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.68, 0.30, 1.0),
                    emissive: Color::srgb(0.7, 0.24, 1.0).to_linear(),
                    ..default()
                });
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Ash mage orb"),
                        Mesh3d(orb),
                        MeshMaterial3d(material),
                        Transform::from_xyz(0.0, 0.10, 0.0),
                    ));
                });
                info!("Ash mage focus mounted");
            }
        }
        if data.actor == Actor::Target
            && arena.duel.shield
            && names.get(entity).is_ok_and(|n| n.as_str() == "lowerarm_l")
        {
            let brass = materials.add(StandardMaterial {
                base_color: Color::srgb(0.61, 0.40, 0.18),
                metallic: 0.62,
                perceptual_roughness: 0.36,
                ..default()
            });
            let iron = materials.add(StandardMaterial {
                base_color: Color::srgb(0.24, 0.29, 0.31),
                metallic: 0.75,
                perceptual_roughness: 0.4,
                ..default()
            });
            let large = arena.duel.mini;
            let radius = if large { 0.40 } else { 0.31 };
            let rim = meshes.add(Cylinder::new(radius, 0.055));
            let face = meshes.add(Cylinder::new(radius - 0.04, 0.065));
            let stud = meshes.add(Sphere::new(0.022));
            let boss = meshes.add(Sphere::new(0.075));
            let rot = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            commands.entity(entity).with_children(|c| {
                c.spawn((
                    Name::new("Shield rim"),
                    Mesh3d(rim),
                    MeshMaterial3d(brass.clone()),
                    Transform::from_xyz(0.0, 0.11, 0.11).with_rotation(rot),
                ));
                c.spawn((
                    Name::new("Shield face"),
                    Mesh3d(face),
                    MeshMaterial3d(iron),
                    Transform::from_xyz(0.0, 0.11, 0.14).with_rotation(rot),
                ));
                c.spawn((
                    Name::new("Shield boss"),
                    Mesh3d(boss),
                    MeshMaterial3d(brass.clone()),
                    Transform::from_xyz(0.0, 0.11, 0.19),
                ));
                if large {
                    for i in 0..8 {
                        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
                        c.spawn((
                            Name::new("Shield rim rivet"),
                            Mesh3d(stud.clone()),
                            MeshMaterial3d(brass.clone()),
                            Transform::from_xyz(
                                sin * (radius - 0.025),
                                0.11 + cos * (radius - 0.025),
                                0.16,
                            ),
                        ));
                    }
                }
            });
            info!("Bulwark shield mounted to animated left forearm");
        }
        if data.actor == Actor::Player && arena.duel.class == super::duel::FighterClass::Mage {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if name.starts_with("Samurai_Blade")
                || name.starts_with("SamuraiArmor_Head") && arena.duel.kit.head == SetPiece::Plain
            {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            if name.starts_with("Ranger_Body")
                || name.starts_with("Ranger_Legs")
                || name.starts_with("SamuraiArmor_spine")
            {
                if let Ok(mesh) = materials_on_mesh.get(entity) {
                    if let Some(mut tint) = materials.get(&mesh.0).cloned() {
                        tint.base_color = Color::srgb(0.38, 0.24, 0.58);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(materials.add(tint)));
                    }
                }
            }
            // The GLB has both a Head animation node and a Head render
            // primitive. Only the former owns the mage hood; the latter
            // has a mesh-local origin at the feet.
            if name == "Head"
                && arena.duel.kit.head == SetPiece::Plain
                && rig_joints.contains(entity)
            {
                let cloth = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.24, 0.12, 0.34),
                    cull_mode: None,
                    perceptual_roughness: 0.91,
                    ..default()
                });
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage open hood"),
                        Mesh3d(meshes.add(mage_hood_mesh())),
                        MeshMaterial3d(cloth),
                        Transform::IDENTITY,
                    ));
                });
                info!("Mage open hood mounted on animated Head (normal)");
            }
            if matches!(name, "thigh_l" | "thigh_r") {
                let cloth = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.32, 0.18, 0.44),
                    cull_mode: None,
                    perceptual_roughness: 0.91,
                    ..default()
                });
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage split robe panel"),
                        Mesh3d(meshes.add(mage_cloth_panel())),
                        MeshMaterial3d(cloth),
                        Transform::from_xyz(0.0, 0.0, 0.087),
                    ));
                });
            }
            if name == "hand_r" {
                let grip = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.30, 0.19, 0.11),
                    ..default()
                });
                let gem = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.67, 0.36, 1.0),
                    emissive: Color::srgb(0.64, 0.31, 1.0).to_linear(),
                    ..default()
                });
                let focus = arena.duel.weapon == Weapon::Orb;
                let shaft = meshes.add(Cuboid::new(0.045, 0.045, if focus { 0.35 } else { 0.96 }));
                let orb = meshes.add(Sphere::new(if focus { 0.125 } else { 0.085 }));
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage staff"),
                        Mesh3d(shaft),
                        MeshMaterial3d(grip),
                        Transform::from_xyz(0.0, 0.04, if focus { 0.12 } else { 0.40 }),
                    ));
                    c.spawn((
                        Name::new("Mage focus gem"),
                        Mesh3d(orb),
                        MeshMaterial3d(gem),
                        Transform::from_xyz(0.0, 0.04, if focus { 0.32 } else { 0.92 }),
                    ));
                });
                info!(
                    "Player magic focus mounted: {}",
                    if focus { "orb" } else { "staff" }
                );
            }
        }
        if data.actor == Actor::Player && arena.duel.class == super::duel::FighterClass::Barbarian {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if name.starts_with("Samurai_Blade")
                || name.starts_with("SamuraiArmor_Head") && arena.duel.kit.head == SetPiece::Plain
                || name.starts_with("SamuraiArmor_spine") && arena.duel.armor == Armor::Ronin
                || name.starts_with("SamuraiArmor_upperarm") && arena.duel.armor == Armor::Ronin
            {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            if name.starts_with("Ranger_Body")
                || name.starts_with("Ranger_Legs")
                || name.starts_with("Ranger_Bracers")
            {
                if let Ok(mesh) = materials_on_mesh.get(entity) {
                    if let Some(mut tint) = materials.get(&mesh.0).cloned() {
                        tint.base_color = Color::srgb(0.58, 0.40, 0.24);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(materials.add(tint)));
                    }
                }
            }
            if name == "hand_r" {
                mount_barbarian_weapon(
                    &mut commands,
                    entity,
                    arena.duel.weapon,
                    &mut meshes,
                    &mut materials,
                );
            }
        }
        if data.actor == Actor::Player {
            let name = names.get(entity).map(|name| name.as_str()).unwrap_or("");
            let storm = arena.duel.weapon == Weapon::Storm
                && matches!(name, "Samurai_Blade.0" | "Samurai_Blade.1");
            let archer = arena.duel.class == super::duel::FighterClass::Archer;
            let longbow_color = longbow_limb_tint(arena.duel.class, arena.duel.weapon, name);
            let longbow = longbow_color.is_some();
            // The alternate weapons must change shape, not just hue. The
            // bow is a rigid hand_l child with its grip around local origin;
            // extend its limbs along the measured GLB local Y axis. Blade
            // primitives extend along local +Z; keep the actual hilt intact.
            let longbow_scale = longbow_node_scale(arena.duel.class, arena.duel.weapon, name);
            if longbow_scale.is_some() || storm {
                if let Ok(local) = local_transforms.get(entity) {
                    let mut shape = *local;
                    if let Some(scale) = longbow_scale {
                        shape.scale *= scale;
                        info!("Equipped longbow geometry: extended limbs at original grip");
                    } else {
                        shape.scale *= Vec3::new(1.0, 1.0, 1.15);
                    }
                    commands.entity(entity).insert(shape);
                }
            }
            let guard = arena.duel.armor == Armor::Guard
                && (name.starts_with("SamuraiArmor_") && !name.starts_with("SamuraiArmor_Head")
                    || archer
                        && (name.starts_with("Ranger_Body")
                            || name.starts_with("Ranger_Pauldron")));

            if storm || guard || longbow {
                if let Ok(mesh) = materials_on_mesh.get(entity) {
                    if let Some(mut tint) = materials.get(&mesh.0).cloned() {
                        let color = tint.base_color.to_linear();
                        tint.base_color = if let Some(color) = longbow_color {
                            color
                        } else if storm {
                            Color::srgb(0.37, 0.78, 0.98)
                        } else {
                            Color::linear_rgba(
                                color.red * 0.30 + 0.035,
                                color.green * 0.55 + 0.09,
                                color.blue * 0.70 + 0.13,
                                color.alpha,
                            )
                        };
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(materials.add(tint)));
                        storm_parts += usize::from(storm);
                        guard_parts += usize::from(guard);
                    }
                }
            }
        }

        if data.actor == Actor::Player {
            let name = names.get(entity).map(|name| name.as_str()).unwrap_or("");
            let piece = equipment_piece_for_node(arena.duel.armor, arena.duel.kit, name);
            if piece != SetPiece::Plain {
                if let Ok(mesh) = materials_on_mesh.get(entity) {
                    if let Some(mut tint) = materials.get(&mesh.0).cloned() {
                        tint.base_color = equipment_piece_tint(piece, tint.base_color);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(materials.add(tint)));
                        info!("Equipment set visible: {:?} {}", piece, name);
                    }
                }
            }
        }
        if data.actor == Actor::Player
            && arena.duel.gear != Gear::Standard
            && names
                .get(entity)
                .is_ok_and(|name| name.as_str() == "spine_03")
        {
            attach_talisman(
                &mut commands,
                entity,
                arena.duel.gear,
                &mut meshes,
                &mut materials,
            );
        }

        if names
            .get(entity)
            .is_ok_and(|name| name.as_str() == "hand_r")
        {
            commands
                .entity(entity)
                .insert(super::effects::CombatWeaponJoint(data.actor));
            if data.actor == Actor::Player {
                commands.entity(entity).insert(PlayerSwordJoint);
            }
        }

        if data.actor == Actor::Player
            && names
                .get(entity)
                .is_ok_and(|name| name.as_str() == "pelvis")
        {
            commands.entity(entity).insert(PlayerPelvisJoint);
        }
        let Ok(mut player) = players.get_mut(entity) else {
            continue;
        };
        player.stop_all();
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, data.clips.choose(Move::Idle).1, Duration::ZERO)
            .repeat();
        commands.entity(entity).insert((
            AnimationGraphHandle(data.clips.graph.clone()),
            transitions,
            FighterAnimation {
                actor: data.actor,
                root: data.root,
                run_gait: run_gait::RunGait::default(),
                run_diagnostics: data.actor == Actor::Player
                    && super::web::duel_telemetry_enabled(),
                clips: data.clips.clone(),
                current: Move::Idle,
                current_clip: "Idle",
                seen: HashSet::new(),
            },
        ));
        count += 1;
    }
    if data.actor == Actor::Player && (storm_parts > 0 || guard_parts > 0) {
        info!("Equipped visuals: {storm_parts} blade primitives, {guard_parts} armor primitives");
    }
    if count == 0 {
        error!("Samurai glTF has no animation player");
        arena.model_problem = true;
        return;
    }
    arena.model_ready[usize::from(data.actor == Actor::Target)] = true;
    commands.entity(scene).insert(Visibility::Inherited);
    if let Ok(parts) = children.get(data.root) {
        for &piece in parts.iter() {
            if silhouettes.contains(piece) {
                commands.entity(piece).insert(Visibility::Hidden);
            }
        }
    }
    info!(
        "Samurai rig ready: {} ({count} player)",
        if data.actor == Actor::Player {
            "player"
        } else {
            "target"
        }
    );
}

fn attach_talisman(
    commands: &mut Commands,
    spine: Entity,
    gear: Gear,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
    let (mesh, tint, rotation) = match gear {
        Gear::Seal => (
            Mesh::from(Cylinder::new(0.055, 0.024)),
            Color::srgb(0.42, 0.90, 1.0),
            Quat::from_rotation_x(FRAC_PI_2),
        ),
        Gear::Fang => (
            Mesh::from(Capsule3d::new(0.021, 0.078)),
            Color::srgb(0.98, 0.94, 0.74),
            Quat::from_rotation_z(-0.57),
        ),
        Gear::Amber => (
            Mesh::from(Cuboid::new(0.072, 0.072, 0.035)),
            Color::srgb(1.0, 0.69, 0.16),
            Quat::from_rotation_z(FRAC_PI_4),
        ),
        Gear::Scout => (
            Mesh::from(Cuboid::new(0.067, 0.105, 0.025)),
            Color::srgb(0.49, 1.0, 0.61),
            Quat::from_rotation_z(-0.25),
        ),
        Gear::Ash => (
            Mesh::from(Cuboid::new(0.083, 0.083, 0.032)),
            Color::srgb(0.91, 0.38, 0.16),
            Quat::from_rotation_z(FRAC_PI_4),
        ),
        Gear::Execution => (
            Mesh::from(Cuboid::new(0.075, 0.11, 0.04)),
            Color::srgb(1.0, 0.31, 0.18),
            Quat::from_rotation_z(FRAC_PI_4),
        ),
        Gear::Mirror => (
            Mesh::from(Cylinder::new(0.065, 0.025)),
            Color::srgb(0.65, 0.91, 1.0),
            Quat::from_rotation_x(FRAC_PI_2),
        ),
        Gear::Bastion => (
            Mesh::from(Cuboid::new(0.095, 0.095, 0.035)),
            Color::srgb(1.0, 0.73, 0.20),
            Quat::IDENTITY,
        ),
        Gear::Oath => (
            Mesh::from(Cuboid::new(0.06, 0.12, 0.04)),
            Color::srgb(0.72, 0.29, 1.0),
            Quat::from_rotation_z(-0.2),
        ),
        Gear::Standard => return,
    };
    let token = meshes.add(mesh);
    let rim = meshes.add(Cylinder::new(0.069, 0.021));
    let dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.11, 0.09),
        metallic: 0.38,
        ..default()
    });
    let light = materials.add(StandardMaterial {
        base_color: tint,
        emissive: tint.to_linear(),
        ..default()
    });
    commands.entity(spine).with_children(|mount| {
        // Authored glTF torso is bounded by roughly +0.175/-0.195m in rest pose.
        // Mount both faces of the badge to the actual animated upper-spine joint.
        for (face, x, y, z) in [("front", 0.073, 0.02, 0.211), ("back", 0.073, 0.03, -0.219)] {
            mount
                .spawn((
                    Name::new(format!("Talisman {} {face}", gear.id())),
                    Transform::from_xyz(x, y, z),
                    Visibility::Inherited,
                ))
                .with_children(|mark| {
                    mark.spawn((
                        Mesh3d(rim.clone()),
                        MeshMaterial3d(dark.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                    ));
                    mark.spawn((
                        Mesh3d(token.clone()),
                        MeshMaterial3d(light.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.024 * z.signum()).with_rotation(rotation),
                    ));
                });
        }
    });
    info!("Samurai talisman attached to spine_03: {}", gear.id());
}

// A continuous sample clock through a repeated authored loaded/release
// gesture. Every real wave lands precisely on the original contact frame.
fn repeated_q_phase(t: f32, first: f32, last: f32, waves: u8, end: f32, hit: f32) -> f32 {
    if t <= first {
        return (t / first.max(0.001)).clamp(0., 1.) * hit;
    }
    if t >= last {
        return hit + (1. - hit) * ((t - last) / (end - last).max(0.001)).clamp(0., 1.);
    }
    let interval = (last - first) / f32::from(waves.saturating_sub(1).max(1));
    let local = (t - first).rem_euclid(interval) / interval;
    sample(local, &[(0., hit), (0.25, 0.86), (0.58, 0.38), (1., hit)])
}

#[cfg(test)]
#[test]
fn repeated_q_clock_hits_every_authored_release() {
    for (first, last, waves, hit) in [
        (0.36, 1.00, 3, 0.671),
        (0.54, 0.88, 2, 0.74),
        (0.30, 0.64, 2, 0.671),
    ] {
        let end = last + 0.28;
        for i in 0..waves {
            let at = first + (last - first) * f32::from(i) / f32::from(waves - 1);
            assert!((repeated_q_phase(at, first, last, waves, end, hit) - hit).abs() < 0.0001);
        }
        assert!((repeated_q_phase(end, first, last, waves, end, hit) - 1.).abs() < 0.0001);
        for i in 1..1000 {
            let t = end * i as f32 / 1000.;
            let value = repeated_q_phase(t, first, last, waves, end, hit);
            let prev = repeated_q_phase(t - end / 1000., first, last, waves, end, hit);
            assert!((0.0..=1.0).contains(&value) && (value - prev).abs() < 0.04);
        }
    }
}

// Retimed existing full-body authored actions. Contact fractions come
// from tools/author_combat_clips.py and remain tied to the real 0.59s hit.
fn alternate_heavy_clip(technique: super::duel::Technique) -> Option<(&'static str, f32)> {
    use super::duel::Technique::{ForwardFracture, LunarCleave, SnareStar, VoidNova};
    match technique {
        LunarCleave => Some(("ObsidianCleave", 0.63)),
        ForwardFracture => Some(("CoffinChop", 0.60)),
        VoidNova => Some(("QueenNova", 0.64)),
        SnareStar => Some(("SnareStarCast", 0.66)),
        _ => None,
    }
}

pub(super) fn animate(
    arena: Res<Arena>,
    clips: Res<Assets<AnimationClip>>,
    roots: Query<&Transform, With<Actor>>,
    mut animated: Query<(
        &mut FighterAnimation,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    for (mut actor, mut animation, mut transitions) in &mut animated {
        let action = if actor.actor == Actor::Player {
            arena.duel.player
        } else {
            arena.duel.target
        };
        let travel = if actor.actor == Actor::Player {
            roots.get(actor.root).ok().and_then(|root| {
                actor
                    .run_gait
                    .observe([root.translation.x, root.translation.z])
            })
        } else {
            None
        };
        let guard_contact = match action.pose {
            Move::Lunge => Some(LUNGE_CONTACT),
            Move::CloseSlash(1) => Some(CLOSE_CONTACT_1),
            Move::CloseSlash(_) => Some(CLOSE_CONTACT_2),
            Move::Windup => Some(0.57),
            Move::AreaWindup => Some(ENEMY_AREA_CONTACT),
            _ => action.pose.boss_warning().map(|(_, t)| t),
        };
        // Preserve the actual strike pose when contact is imminent; whole-body
        // skin displacement still shows any received hit (emphasize_pose).
        let knife_contact =
            guard_contact.is_some_and(|t| ((t - 0.19)..=(t + 0.09)).contains(&action.elapsed));
        let target = actor.actor == Actor::Target;
        let king = target && arena.duel.is_king();
        let queen = target && arena.duel.queen;
        let bastion = target && arena.duel.shield;
        let ash_eater = target && arena.duel.mini && arena.duel.mage;
        let hunter = target && arena.duel.mini && arena.duel.stalker;
        let form = target
            .then(|| boss_model::Form::for_duel(&arena.duel))
            .flatten();
        let stuck_bastion =
            actor.actor == Actor::Target && arena.duel.bastion_stuck && action.pose == Move::Open;
        let broken_posture = target && arena.duel.posture_broken();
        let committed_boss = actor.actor == Actor::Target
            && (arena.duel.boss || arena.duel.mini)
            && (guard_contact.is_some()
                || action.pose.is_cast()
                || stuck_bastion
                || broken_posture
                || (bastion && action.pose == Move::Guard));
        let flinch = arena.flinches[actor.actor.index()].filter(|_| {
            !knife_contact
                && !committed_boss
                && !matches!(action.pose, Move::Down | Move::Dodge | Move::Backstep)
                && (actor.actor == Actor::Target || action.pose == Move::Hit)
        });
        let blocked_run = actor.actor == Actor::Player
            && action.pose == Move::Run
            && run_gait::RunGait::blocked(travel);
        let pose = if flinch.is_some() {
            Move::Hit
        } else if blocked_run {
            // Visual-only: the actual movement/action/collision state is unchanged.
            if actor.run_diagnostics
                && actor.current == Move::Run
                && actor.seen.insert("RunZeroTravel")
            {
                info!("Player Run: zero root travel, blending visually to Idle");
            }
            Move::Idle
        } else {
            action.pose
        };
        let player_class = if actor.actor == Actor::Player {
            Some(arena.duel.class)
        } else {
            None
        };
        let mage = player_class == Some(super::duel::FighterClass::Mage)
            || actor.actor == Actor::Target && (arena.duel.mage || arena.duel.queen);
        let axe = player_class == Some(super::duel::FighterClass::Barbarian)
            || actor.actor == Actor::Target
                && arena.duel.mini
                && !arena.duel.stalker
                && !arena.duel.mage;
        let reveal = arena.victory_reveal.phase();
        let authored = match pose {
            _ if reveal.is_some() => Some(if target {
                "BossCollapse"
            } else {
                "BladeVictory"
            }),
            Move::Countered if broken_posture => Some("PostureBreak"),
            Move::Guard if bastion => Some("BastionBrace"),
            Move::Lunge if bastion => Some("BastionCharge"),
            Move::Windup | Move::AreaWindup if bastion => Some("BastionSlam"),
            Move::Cleave if bastion => Some("BastionSweep"),
            Move::Open if stuck_bastion => Some("BastionStuck"),
            Move::Cast if queen => Some("QueenSeal"),
            Move::EchoCast if queen => Some("QueenEcho"),
            Move::Nova | Move::AreaWindup if queen => Some("QueenNova"),
            Move::MeteorRain if queen => Some("QueenMeteor"),
            Move::Lunge if queen => Some("QueenLunge"),
            Move::Open if queen => Some("QueenOpen"),
            Move::Cast | Move::EchoCast | Move::Nova if ash_eater => Some("EaterRitual"),
            Move::MeteorRain if ash_eater => Some("EaterMeteor"),
            Move::Lunge if hunter => Some("HunterPounce"),
            Move::Windup | Move::AreaWindup if form == Some(boss_model::Form::CoffinGuard) => {
                Some("CoffinChop")
            }
            Move::Cleave | Move::AreaWindup if form == Some(boss_model::Form::ObsidianKnight) => {
                Some("ObsidianCleave")
            }
            Move::Windup | Move::Cleave | Move::CloseSlash(1)
                if form == Some(boss_model::Form::BoneExecutioner) =>
            {
                Some("ExecutionerSweep")
            }
            Move::Open if king && arena.duel.king_core => Some("AxeSlam"),
            Move::AreaWindup if king => Some("AxeSlam"),
            Move::Cleave if king => Some("AxeSlash3"),
            Move::CloseSlash(1) if king => Some("AxeSlash1"),
            Move::CloseSlash(2) if king => Some("AxeSlash2"),
            Move::Ultimate(class) => Some(match class {
                super::duel::FighterClass::Samurai => "UltimateMoon",
                super::duel::FighterClass::Barbarian => "UltimateQuake",
                super::duel::FighterClass::Archer => "UltimateRain",
                super::duel::FighterClass::Mage => "UltimateStar",
            }),
            Move::Dodge => Some(match player_class {
                Some(super::duel::FighterClass::Samurai) => "BladeRoll",
                Some(super::duel::FighterClass::Barbarian) => "AxeRoll",
                Some(super::duel::FighterClass::Mage) => "MageRoll",
                _ => "CombatRoll",
            }),
            Move::Hit if flinch.is_some_and(|f| f.intensity >= 0.76) => Some("HeavyRecoil"),
            Move::Parry if player_class == Some(super::duel::FighterClass::Samurai) => {
                Some("BladeGuard")
            }
            Move::Parry if player_class == Some(super::duel::FighterClass::Barbarian) => {
                Some("AxeGuard")
            }
            Move::Light(1) if axe => Some("AxeSlash1"),
            Move::Light(2) if axe => Some("AxeSlash2"),
            Move::Light(_) if axe => Some("AxeSlash3"),
            Move::Light(1) if action.linked => Some("LinkSlash"),
            Move::Light(1) | Move::Windup | Move::CloseSlash(1) => Some("CombatSlash1"),
            Move::Light(2) | Move::CloseSlash(_) => Some("CombatSlash2"),
            Move::Light(_) => Some("CombatSlash3"),
            Move::Dash if player_class.is_some() && !action.q_moves() => match arena.duel.q_skill {
                super::duel::QSkill::MoonCrescent => Some("CombatSlash2"),
                super::duel::QSkill::GroundSmash => Some("BastionSlam"),
                _ => Some("CombatDash"),
            },
            Move::Dash | Move::Lunge => Some("CombatDash"),
            Move::Heavy
                if player_class.is_some()
                    && alternate_heavy_clip(arena.duel.technique).is_some() =>
            {
                alternate_heavy_clip(arena.duel.technique).map(|(name, _)| name)
            }
            Move::Heavy | Move::AreaWindup | Move::Cleave if axe => Some("AxeSlam"),
            Move::Heavy | Move::Nova if mage => Some("MageArea"),
            Move::Heavy | Move::AreaWindup | Move::Cleave | Move::Nova => Some("CombatSweep"),
            Move::Cast | Move::EchoCast => Some("MagePower"),
            Move::MeteorRain if king && arena.duel.elite_phase() == 3 => Some("UltimateQuake"),
            Move::MeteorRain => Some("MageArea"),
            Move::Shoot(super::duel::Shot::Normal) if mage => Some("MageQuick"),
            Move::Shoot(_) if mage => Some("MagePower"),
            Move::Shoot(shot)
                if player_class == Some(super::duel::FighterClass::Archer)
                    && arena.duel.weapon == Weapon::ArcanePistol =>
            {
                Some(match shot {
                    super::duel::Shot::Normal => "MageQuick",
                    super::duel::Shot::Pierce => "MagePower",
                    super::duel::Shot::Volley => "MageArea",
                })
            }
            Move::Shoot(shot)
                if player_class == Some(super::duel::FighterClass::Archer)
                    && arena.archer_strafe =>
            {
                Some(match shot {
                    super::duel::Shot::Normal => "BowStrafe",
                    super::duel::Shot::Pierce => "BowStrafePierce",
                    super::duel::Shot::Volley => "BowStrafeVolley",
                })
            }
            Move::Shoot(super::duel::Shot::Pierce) => Some("BowPierce"),
            Move::Shoot(super::duel::Shot::Volley) => Some("BowVolley"),
            Move::Shoot(_) => Some("BowFocus"),
            Move::Parry if mage => Some("MageWard"),
            Move::Backstep => Some("CombatBackstep"),
            _ => None,
        };
        let (name, node, asset) = actor.clips.choose_authored(pose, authored);
        let duration = clips.get(asset).map(AnimationClip::duration).unwrap_or(1.0);
        let looping = reveal.is_none()
            && (matches!(pose, Move::Idle | Move::Walk | Move::Run | Move::Retreat)
                || name == "Idle");
        // Only the measured player Run clip uses this distance clock. The
        // authored attack/dodge/hit frames and enemy gait stay untouched.
        let distance_clocked = actor.actor == Actor::Player && pose == Move::Run && name == "Run";
        let run_seek = actor.run_gait.seek(distance_clocked, travel, duration);
        if actor.current != pose || actor.current_clip != name {
            if (authored.is_some() || pose == Move::Hit) && actor.seen.insert(name) {
                info!(
                    "Playing authored clip {name} ({})",
                    if actor.actor == Actor::Player {
                        "player"
                    } else {
                        "enemy"
                    }
                );
            }
            // Blend from the real previous skin pose; never hard-snap between strikes.
            let blend_ms = match pose {
                Move::Dodge | Move::Hit | Move::Dash => 45,
                Move::Idle | Move::Run | Move::Walk => 100,
                Move::Down => 90,
                _ => 65,
            };
            let next = transitions
                .play(&mut animation, node, Duration::from_millis(blend_ms))
                .set_weight(1.0);
            if looping {
                next.repeat().set_speed(if distance_clocked {
                    0.0
                } else if king && pose == Move::Walk {
                    arena.duel.king_stride_scale()
                } else if pose == Move::Run {
                    1.15
                } else {
                    1.0
                });
            } else {
                next.set_repeat(RepeatAnimation::Never).set_speed(0.0);
            }
            actor.current = pose;
            actor.current_clip = name;
        }
        if let Some(seek) = run_seek {
            if let Some(active) = animation.animation_mut(node) {
                active.set_seek_time(seek);
                if actor.run_diagnostics
                    && travel.is_some_and(|metres| metres >= 0.001)
                    && actor.seen.insert("RunDistanceClock")
                {
                    info!(
                        "Player Run distance clock: actual step {:.4} m, clip seek {:.4} s, play speed {:.1}",
                        travel.unwrap_or(0.0), active.seek_time(), active.speed()
                    );
                }
            }
        }
        if !looping {
            let t = action.elapsed;
            // Keep the loaded pose, the blade's contact pose and the visible
            // follow-through on screen longer without changing attack timing.
            let strike_phase = |contact, windup, impact| {
                sample(
                    t,
                    &[
                        (0.0, 0.0),
                        (contact * 0.46, windup),
                        (contact * 0.70, windup + 0.035),
                        (contact, impact),
                        (
                            (contact + 0.10).min(action.duration() - 0.025),
                            impact + 0.085,
                        ),
                        (action.duration(), 0.999),
                    ],
                )
            };
            let phase = if let Some(phase) = reveal {
                phase
            } else if broken_posture {
                sample(
                    t,
                    &[
                        (0., 0.),
                        (0.25, 0.10),
                        (0.50, 0.22),
                        (1.6, 0.66),
                        (2.0, 0.80),
                        (2.4, 0.999),
                    ],
                )
            } else if stuck_bastion {
                sample(t, &[(0.0, 0.0), (0.25, 0.12), (2.10, 0.70), (2.80, 0.999)])
            } else if let Some(hit) = flinch {
                sample(
                    hit.elapsed,
                    &[
                        (0.0, 0.12),
                        (0.095, 0.37),
                        (0.24, 0.51),
                        (FLINCH_DURATION, 0.92),
                    ],
                )
            } else if pose == Move::Dodge {
                // All game rolls use the same timed invulnerability and full rotation.
                sample(
                    t,
                    &[
                        (0., 0.),
                        (0.15, 0.19),
                        (0.43, 0.72),
                        (action.duration(), 0.999),
                    ],
                )
            } else if pose == Move::Shoot(super::duel::Shot::Pierce)
                && player_class.is_some()
                && action.shot_wave_count(super::duel::Shot::Pierce) > 1
            {
                let shot = super::duel::Shot::Pierce;
                // Repeat the actual full-body authored draw/cast gesture for
                // each paid wave; no third bow shot or extra fake mage burst.
                let at = action.shot_contact(shot);
                let last = action.last_shot_contact(shot);
                let fraction = if mage || arena.duel.weapon == Weapon::ArcanePistol {
                    0.671
                } else {
                    0.74
                };
                repeated_q_phase(
                    t,
                    at,
                    last,
                    action.shot_wave_count(shot),
                    action.duration(),
                    fraction,
                )
            } else if matches!(pose, Move::Shoot(super::duel::Shot::Volley))
                && player_class == Some(super::duel::FighterClass::Archer)
                && action.last_shot_contact(super::duel::Shot::Volley)
                    > action.shot_contact(super::duel::Shot::Volley)
            {
                let at = action.shot_contact(super::duel::Shot::Volley);
                let last = action.last_shot_contact(super::duel::Shot::Volley);
                sample(
                    t,
                    &[
                        (0.0, 0.0),
                        (at, 0.422),
                        ((at + last) * 0.5, 0.625),
                        (last, 0.828),
                        (action.duration(), 0.999),
                    ],
                )
            } else if authored.is_some() {
                let contact = match (name, pose) {
                    ("CombatSlash2", Move::Dash) if player_class.is_some() && !action.q_moves() => {
                        Some((action.q_contact(), 0.391))
                    }
                    ("BastionSlam", Move::Dash) if player_class.is_some() && !action.q_moves() => {
                        Some((action.q_contact(), 0.60))
                    }
                    ("BastionCharge", _) => Some((LUNGE_CONTACT, 0.68)),
                    ("BastionSlam", Move::Windup) => Some((0.57, 0.60)),
                    ("BastionSlam", _) => Some((ENEMY_AREA_CONTACT, 0.60)),
                    ("BastionSweep", _) => Some((super::duel::CLEAVE_CONTACT, 0.62)),
                    ("QueenSeal" | "EaterRitual", Move::Cast) => {
                        Some((super::duel::CAST_CONTACT, 0.66))
                    }
                    ("QueenEcho" | "EaterRitual", Move::EchoCast) => {
                        Some((super::duel::ECHO_CONTACT, 0.66))
                    }
                    ("QueenNova", Move::AreaWindup) => Some((ENEMY_AREA_CONTACT, 0.64)),
                    ("QueenNova", Move::Nova) => Some((super::duel::NOVA_CONTACT, 0.64)),
                    ("EaterRitual", Move::Nova) => Some((super::duel::NOVA_CONTACT, 0.66)),
                    ("QueenLunge" | "HunterPounce", _) => Some((LUNGE_CONTACT, 0.58)),
                    (
                        "ObsidianCleave" | "CoffinChop" | "QueenNova" | "SnareStarCast",
                        Move::Heavy,
                    ) if player_class.is_some() => alternate_heavy_clip(arena.duel.technique)
                        .map(|(_, fraction)| (HEAVY_CONTACT, fraction)),
                    ("CoffinChop", Move::Windup) => Some((0.57, 0.60)),
                    ("CoffinChop", Move::AreaWindup) => Some((ENEMY_AREA_CONTACT, 0.60)),
                    ("ObsidianCleave", Move::AreaWindup) => Some((ENEMY_AREA_CONTACT, 0.63)),
                    ("ExecutionerSweep" | "ObsidianCleave", Move::Cleave) => {
                        Some((super::duel::CLEAVE_CONTACT, 0.63))
                    }
                    ("ExecutionerSweep", Move::Windup) => Some((0.57, 0.63)),
                    ("ExecutionerSweep", Move::CloseSlash(1)) => Some((CLOSE_CONTACT_1, 0.63)),
                    ("AxeSlash3", Move::Cleave) => Some((super::duel::CLEAVE_CONTACT, 0.347)),
                    _ => match pose {
                        Move::Light(_) => Some((
                            LIGHT_CONTACT,
                            if name == "LinkSlash" {
                                0.41
                            } else if pose == Move::Light(1) {
                                0.41
                            } else if pose == Move::Light(2) {
                                0.391
                            } else {
                                0.347
                            },
                        )),
                        Move::Dash => Some((action.q_contact(), 0.56)),
                        Move::Heavy => Some((HEAVY_CONTACT, 0.596)),
                        Move::Windup => Some((0.57, 0.41)),
                        Move::CloseSlash(1) => Some((CLOSE_CONTACT_1, 0.41)),
                        Move::CloseSlash(_) => Some((CLOSE_CONTACT_2, 0.391)),
                        Move::AreaWindup => Some((ENEMY_AREA_CONTACT, 0.596)),
                        Move::Lunge => Some((LUNGE_CONTACT, 0.56)),
                        Move::Cast => Some((super::duel::CAST_CONTACT, 0.671)),
                        Move::Cleave => Some((super::duel::CLEAVE_CONTACT, 0.596)),
                        Move::Nova => Some((super::duel::NOVA_CONTACT, 0.596)),
                        Move::MeteorRain if king && arena.duel.elite_phase() == 3 => {
                            Some((super::duel::METEOR_FALL, 0.581))
                        }
                        Move::EchoCast => Some((super::duel::ECHO_CONTACT, 0.671)),
                        Move::Shoot(shot)
                            if mage
                                || (player_class == Some(super::duel::FighterClass::Archer)
                                    && arena.duel.weapon == Weapon::ArcanePistol) =>
                        {
                            Some((
                                action.shot_contact(shot),
                                if shot == super::duel::Shot::Normal {
                                    0.563
                                } else {
                                    0.671
                                },
                            ))
                        }
                        Move::Shoot(shot) => Some((action.shot_contact(shot), 0.74)),
                        _ => None,
                    },
                };
                if let Some((at, fraction)) = contact {
                    // Piecewise linear clock: the skin's authored contact frame
                    // matches the simulation's actual damage/release time.
                    if t <= at {
                        t / at * fraction
                    } else {
                        fraction + (t - at) / (action.duration() - at).max(0.001) * (1.0 - fraction)
                    }
                } else {
                    t / action.duration()
                }
            } else {
                match pose {
                    Move::Down => 0.88,
                    Move::Light(1) => strike_phase(LIGHT_CONTACT, 0.28, 0.57),
                    Move::Light(2) => strike_phase(LIGHT_CONTACT, 0.31, 0.63),
                    Move::Light(_) => strike_phase(LIGHT_CONTACT, 0.18, 0.34),
                    Move::Heavy => strike_phase(HEAVY_CONTACT, 0.24, 0.54),
                    Move::AreaWindup => strike_phase(ENEMY_AREA_CONTACT, 0.24, 0.54),
                    Move::Cleave => strike_phase(super::duel::CLEAVE_CONTACT, 0.20, 0.54),
                    Move::Nova => strike_phase(super::duel::NOVA_CONTACT, 0.32, 0.65),
                    Move::EchoCast => strike_phase(super::duel::ECHO_CONTACT, 0.24, 0.54),
                    Move::Dodge => sample(
                        t,
                        &[
                            (0., 0.),
                            (0.15, 0.19),
                            (0.43, 0.72),
                            (action.duration(), 0.999),
                        ],
                    ),
                    Move::Windup => strike_phase(0.57, 0.28, 0.57),
                    Move::Dash => strike_phase(action.q_contact(), 0.18, 0.53),
                    Move::Lunge => strike_phase(LUNGE_CONTACT, 0.20, 0.53),
                    Move::CloseSlash(1) => strike_phase(CLOSE_CONTACT_1, 0.28, 0.57),
                    Move::CloseSlash(_) => strike_phase(CLOSE_CONTACT_2, 0.31, 0.63),
                    Move::Open => {
                        sample(t, &[(0., 0.07), (0.18, 0.42), (0.60, 0.48), (0.93, 0.91)])
                    }
                    Move::Parry => sample(
                        t,
                        &[
                            (0., 0.),
                            (0.05, 0.22),
                            (0.25, 0.34),
                            (action.duration(), 0.999),
                        ],
                    ),
                    _ => t / action.duration(),
                }
            };
            if let Some(active) = animation.animation_mut(node) {
                active.set_seek_time(phase.clamp(0.0, 0.999) * duration);
            }
        }
    }
}

fn sample(time: f32, points: &[(f32, f32)]) -> f32 {
    for pair in points.windows(2) {
        let ((begin, value), (end, next)) = (pair[0], pair[1]);
        if time <= end {
            let t = ((time - begin) / (end - begin)).clamp(0.0, 1.0);
            return value + (next - value) * t * t * (3.0 - 2.0 * t);
        }
    }
    points.last().map_or(0.0, |p| p.1)
}

// This affects the scene holding the actual skin and arms, not game collision.
// The animated skeleton still supplies foot, torso and blade movement.
pub(super) fn emphasize_pose(
    arena: Res<Arena>,
    roots: Query<&Transform, (With<Actor>, Without<PendingScene>)>,
    mut visual: Query<(&PendingScene, &mut Transform), Without<Actor>>,
) {
    for (scene, mut tr) in &mut visual {
        let action = if scene.actor == Actor::Player {
            arena.duel.player
        } else {
            arena.duel.target
        };
        let t = action.elapsed;
        let mut pose = Transform::IDENTITY;
        if arena.victory_reveal.phase().is_some() {
            // The authored collapse is already grounded; do not add the old
            // Down tilt or frozen strike reach. Retain the boss scale below.
        } else if let Some(flinch) = arena.flinches[scene.actor.index()].filter(|_| {
            !matches!(action.pose, Move::Down | Move::Dodge | Move::Backstep)
                && (scene.actor == Actor::Target || action.pose == Move::Hit)
        }) {
            let recoil = sample(
                flinch.elapsed,
                &[
                    (0.0, 0.20),
                    (0.10, 1.0),
                    (0.24, 0.66),
                    (FLINCH_DURATION, 0.0),
                ],
            ) * flinch.intensity
                * if scene.actor == Actor::Target && (arena.duel.mini || arena.duel.boss) {
                    0.72
                } else {
                    1.0
                };
            let local = roots
                .get(scene.root)
                .map_or(Vec3::NEG_Z, |owner| owner.rotation.inverse() * flinch.away);
            let away = if local.length_squared() < 0.1 {
                Vec3::NEG_Z
            } else {
                local
            };
            pose.translation = away * (0.37 * recoil) + Vec3::NEG_Y * (0.07 * recoil);
            pose.rotation = Quat::from_euler(
                EulerRot::YXZ,
                0.15 * recoil,
                away.z * 0.23 * recoil,
                -away.x * 0.24 * recoil,
            );
        } else if matches!(
            action.pose,
            Move::Light(_)
                | Move::Heavy
                | Move::AreaWindup
                | Move::Cleave
                | Move::Nova
                | Move::Windup
                | Move::Dash
                | Move::Lunge
                | Move::CloseSlash(_)
        ) {
            let contact = match action.pose {
                Move::Heavy => HEAVY_CONTACT,
                Move::AreaWindup => ENEMY_AREA_CONTACT,
                Move::Cleave => super::duel::CLEAVE_CONTACT,
                Move::Nova => super::duel::NOVA_CONTACT,
                Move::Windup => 0.57,
                Move::Dash => action.q_contact(),
                Move::Lunge => LUNGE_CONTACT,
                Move::CloseSlash(1) => CLOSE_CONTACT_1,
                Move::CloseSlash(_) => CLOSE_CONTACT_2,
                _ => LIGHT_CONTACT,
            };
            let sign = if matches!(action.pose, Move::Light(2) | Move::CloseSlash(2)) {
                -1.0
            } else {
                1.0
            };
            let reach = sample(
                t,
                &[
                    (0., 0.),
                    (contact * 0.58, -0.16),
                    (contact, 0.39),
                    (contact + 0.07, 0.45),
                    (action.duration(), 0.),
                ],
            );
            let twist = sample(
                t,
                &[
                    (0., 0.),
                    (contact * 0.55, 0.52),
                    (contact, -0.58),
                    (contact + 0.075, -0.64),
                    (action.duration(), 0.),
                ],
            );
            pose.translation =
                Vec3::new(twist * -0.035 * sign, -reach.max(0.0) * 0.07, reach * 0.25);
            pose.rotation = Quat::from_euler(
                EulerRot::YXZ,
                twist * sign * 0.14,
                reach * 0.12,
                -twist * sign * 0.05,
            );
        } else if action.pose == Move::Down {
            pose.translation.y = -0.12;
            pose.rotation = Quat::from_rotation_z(0.75);
        }
        if scene.actor == Actor::Target && arena.duel.boss {
            pose.scale = if arena.duel.queen {
                Vec3::splat(1.10)
            } else {
                Vec3::new(1.34, 1.23, 1.29)
            };
            if arena.duel.is_king() && arena.duel.king_core {
                pose.translation.y -= 0.18;
                pose.rotation *= Quat::from_rotation_x(0.24);
            } else if arena.duel.is_king() && action.pose == Move::Walk {
                let step = (arena.duel.combat_time * 7.0).sin();
                pose.rotation *= Quat::from_rotation_z(step * 0.045);
            }
        } else if scene.actor == Actor::Target && arena.duel.mini {
            let d = &arena.duel;
            pose.scale = if d.stalker {
                Vec3::new(0.92, 1.02, 0.92)
            } else if d.mage {
                Vec3::new(0.95, 1.14, 0.95)
            } else if d.shield {
                Vec3::new(1.20, 1.13, 1.20)
            } else {
                Vec3::new(1.12, 1.20, 1.12)
            };
        }
        *tr = pose;
    }
}

/// Read the mesh's sword-hand joint only after Bevy evaluates its skin pose.
/// A one-time browser diagnostic proves the strike isn't merely a UI event.
pub(super) fn observe_swing(
    arena: Res<Arena>,
    joint: Query<&Transform, With<PlayerSwordJoint>>,
    mut idle_rotation: Local<Option<Quat>>,
    mut reported: Local<bool>,
) {
    if *reported {
        return;
    }
    let Ok(hand) = joint.get_single() else {
        return;
    };
    if arena.duel.player.pose == Move::Idle {
        *idle_rotation = Some(hand.rotation);
    } else if matches!(arena.duel.player.pose, Move::Light(_)) {
        if let Some(idle) = *idle_rotation {
            let degrees = idle.angle_between(hand.rotation).to_degrees();
            if degrees > 15.0 {
                info!("Samurai sword-hand actual pose: {degrees:.1}° from idle");
                *reported = true;
            }
        }
    }
}

pub(super) fn observe_roll(
    arena: Res<Arena>,
    joint: Query<&Transform, With<PlayerPelvisJoint>>,
    mut rest: Local<Option<Quat>>,
    mut reported: Local<bool>,
) {
    if *reported {
        return;
    }
    let Ok(t) = joint.get_single() else {
        return;
    };
    if arena.duel.player.free() {
        *rest = Some(t.rotation);
    } else if arena.duel.player.pose == Move::Dodge {
        if let Some(base) = *rest {
            let angle = base.angle_between(t.rotation).to_degrees();
            if angle > 100.0 {
                info!("Actual pelvis rotates during combat roll: {angle:.0} degrees");
                *reported = true;
            }
        }
    }
}

pub(super) fn update_king_core(
    arena: Res<Arena>,
    mut core: Query<&mut Visibility, With<boss_model::KingCoreVisual>>,
) {
    for mut visibility in &mut core {
        *visibility = if arena.duel.king_core && !arena.duel.won && !arena.duel.lost {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod alternate_e_clip_tests {
    use super::*;
    #[test]
    fn alternate_e_full_body_clips_are_registered_with_actual_authored_contact() {
        use super::super::duel::Technique;
        for (technique, expected, authored_contact) in [
            (Technique::LunarCleave, "ObsidianCleave", 0.63),
            (Technique::ForwardFracture, "CoffinChop", 0.60),
            (Technique::VoidNova, "QueenNova", 0.64),
            (Technique::SnareStar, "SnareStarCast", 0.66),
        ] {
            assert!(AUTHORED.contains(&expected));
            assert_eq!(
                alternate_heavy_clip(technique),
                Some((expected, authored_contact))
            );
        }
        assert!(alternate_heavy_clip(Technique::None).is_none());
    }
}
