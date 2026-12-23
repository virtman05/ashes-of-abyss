use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

use super::{
    duel::{
        Cue, Move, ARENA_HALF_WIDTH, ARENA_Z_MAX, ARENA_Z_MIN, BASTION_BRACE_CENTERS,
        BASTION_BRACE_RADIUS, CAST_CONTACT, CAST_RADIUS, ENEMY_AREA_CONTACT, HEAVY_CONTACT,
    },
    visual::Fallback,
    web, Actor, Arena, PLAYER_START, TARGET_START,
};

#[derive(Component)]
pub(super) struct RoomCamera;
#[derive(Component)]
pub(super) struct Feedback;

#[derive(Component)]
pub(super) struct AreaRing {
    enemy: bool,
    wave: bool,
    annulus: bool,
    bone_weakpoint: bool,
    q_sector: bool,
}
#[derive(Component)]
pub(super) enum Readout {
    Player,
    Target,
    Posture,
    Cue,
    EnemyLocator,
    #[cfg(not(target_arch = "wasm32"))]
    Skill,
}
#[derive(Component)]
pub(super) enum HealthBar {
    Player,
    Target,
    Posture,
}

#[derive(Component)]
pub(super) struct HudThreat {
    posture: bool,
    phases: u8,
}
#[derive(Component)]
pub(super) struct HudTarget {
    phases: u8,
}

#[derive(Component)]
pub(super) struct LungeMark;
#[derive(Component)]
pub(super) struct BuildRing(Actor);

pub(super) const STALKER_NAME: &str = "Лесной преследователь";

const GOLD: Color = Color::srgb(0.94, 0.77, 0.57);
// The geometry follows the playable bounds. Keep tiles, furniture and the
// characters at their original metre scale rather than scaling the room.
const FLOOR_CENTER_Z: f32 = -0.65;
const SIDE_WALL_X: f32 = ARENA_HALF_WIDTH + 0.83;
const BACK_WALL_Z: f32 = ARENA_Z_MIN - 0.75;
const ROOM_WIDTH: f32 = 2.0 * SIDE_WALL_X + 0.46;
const ROOM_LENGTH: f32 = ARENA_Z_MAX - ARENA_Z_MIN + 1.45;
const LAMP_Z: f32 = -5.15;

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut arena: ResMut<Arena>,
    assets: Res<AssetServer>,
) {
    commands.insert_resource(super::MagicAssets {
        mesh: meshes.add(Sphere::new(0.13)),
        material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.57, 0.42, 1.0),
            emissive: Color::srgb(0.72, 0.38, 1.0).to_linear(),
            unlit: true,
            ..default()
        }),
    });
    let duel = &arena.duel;
    let mut gear_label = if duel.gear == super::duel::Gear::Amber {
        format!(
            "Осколок янтаря · кувырок {:.0} выносливости",
            duel.dodge_cost()
        )
    } else {
        duel.gear.description().to_owned()
    };
    let named_weapon = match duel.weapon {
        super::duel::Weapon::Storm => "Клинок шквала",
        super::duel::Weapon::Crossbow => "Рунный арбалет",
        super::duel::Weapon::ArcanePistol => "Арканный пистолет",
        _ => "",
    };
    if !named_weapon.is_empty() {
        gear_label = format!("{named_weapon} · {gear_label}");
    }
    if duel.armor == super::duel::Armor::Guard {
        gear_label.push_str(" · Доспех стража");
    } else if duel.armor == super::duel::Armor::Wind {
        gear_label.push_str(" · Доспех ветра");
    }
    if duel.cards.count() > 0 {
        gear_label.push_str(&format!(" · Карты {}/3", duel.cards.count()));
    }
    let gear_id = if duel.gear == super::duel::Gear::Standard
        && (duel.weapon != super::duel::Weapon::Katana
            || duel.armor != super::duel::Armor::Ronin
            || duel.cards.count() > 0)
    {
        "equipment"
    } else {
        duel.gear.id()
    };
    arena.mobile = web::duel_controls(gear_id, &gear_label);
    commands.insert_resource(ClearColor(if arena.duel.chapter2 {
        Color::srgb(0.10, 0.07, 0.18)
    } else if arena.duel.boss {
        Color::srgb(0.055, 0.105, 0.07)
    } else if arena.duel.mage {
        Color::srgb(0.13, 0.10, 0.19)
    } else if arena.duel.stalker {
        Color::srgb(0.086, 0.145, 0.156)
    } else {
        Color::srgb(0.095, 0.10, 0.125)
    }));
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.73, 0.79, 0.92),
        brightness: 123.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 4_300.0,
            color: Color::srgb(0.94, 0.91, 0.84),
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-4., 8., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for x in [-SIDE_WALL_X, SIDE_WALL_X]
        .into_iter()
        .filter(|_| arena.duel.chapter2 || !arena.duel.stalker && !arena.duel.mage)
    {
        commands.spawn((
            PointLight {
                intensity: 360_000.0,
                range: 10.0,
                color: if arena.duel.chapter2 {
                    Color::srgb(0.53, 0.38, 1.0)
                } else if arena.duel.boss {
                    Color::srgb(0.60, 0.95, 0.38)
                } else {
                    Color::srgb(1.0, 0.57, 0.25)
                },
                shadows_enabled: false,
                ..default()
            },
            Transform::from_xyz(x, 2.45, LAMP_Z),
        ));
    }
    commands.spawn((
        RoomCamera,
        Camera3d::default(),
        Msaa::Off,
        Tonemapping::None,
        DistanceFog {
            color: if arena.duel.chapter2 {
                Color::srgb(0.105, 0.075, 0.16)
            } else {
                Color::srgb(0.075, 0.09, 0.085)
            },
            falloff: FogFalloff::Linear {
                start: 16.0,
                end: 34.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 5.8, 10.9).looking_at(Vec3::new(0.0, 0.65, 1.0), Vec3::Y),
    ));

    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let pillar = materials.add(if arena.duel.chapter2 {
        Color::srgb(0.23, 0.16, 0.36)
    } else {
        Color::srgb(0.29, 0.25, 0.25)
    });
    let wood = materials.add(Color::srgb(0.22, 0.123, 0.105));
    let red = materials.add(if arena.duel.chapter2 {
        Color::srgb(0.35, 0.15, 0.58)
    } else if arena.duel.boss {
        Color::srgb(0.22, 0.38, 0.14)
    } else {
        Color::srgb(0.53, 0.12, 0.15)
    });
    let dark = materials.add(Color::srgb(0.127, 0.138, 0.17));
    let masonry = materials.add(StandardMaterial {
        base_color: if arena.duel.chapter2 {
            Color::srgb(0.49, 0.43, 0.62)
        } else {
            Color::srgb(0.60, 0.58, 0.53)
        },
        base_color_texture: Some(assets.load("textures/arena/wall-masonry.jpg")),
        perceptual_roughness: 0.94,
        ..default()
    });
    let banner = materials.add(StandardMaterial {
        base_color: if arena.duel.chapter2 {
            Color::srgb(0.46, 0.25, 0.70)
        } else if arena.duel.boss {
            Color::srgb(0.30, 0.43, 0.18)
        } else {
            Color::srgb(0.68, 0.20, 0.19)
        },
        base_color_texture: Some(assets.load("textures/arena/banner-woven.jpg")),
        perceptual_roughness: 0.97,
        ..default()
    });
    let brass = materials.add(Color::srgb(0.49, 0.32, 0.18));
    let glow = materials.add(StandardMaterial {
        base_color: if arena.duel.chapter2 {
            Color::srgb(0.64, 0.42, 1.0)
        } else if arena.duel.boss {
            Color::srgb(0.49, 0.9, 0.3)
        } else {
            Color::srgb(1., 0.59, 0.27)
        },
        emissive: if arena.duel.chapter2 {
            LinearRgba::rgb(0.9, 0.4, 2.1)
        } else if arena.duel.boss {
            LinearRgba::rgb(0.4, 2.2, 0.12)
        } else {
            LinearRgba::rgb(3.0, 0.65, 0.19)
        },
        unlit: true,
        ..default()
    });
    let mut block = |m: &Handle<StandardMaterial>, position: Vec3, size: Vec3| {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(m.clone()),
            Transform::from_translation(position).with_scale(size),
        ));
    };
    if !arena.duel.chapter2 && (arena.duel.stalker || arena.duel.mage) {
        let turf = materials.add(StandardMaterial {
            base_color: if arena.duel.mage {
                Color::srgb(0.66, 0.57, 0.72)
            } else {
                Color::srgb(0.66, 0.72, 0.62)
            },
            base_color_texture: Some(assets.load("textures/terrain031/ground-0-0.jpg")),
            perceptual_roughness: 0.98,
            ..default()
        });
        block(
            &turf,
            Vec3::new(0.0, -0.22, -0.65),
            Vec3::new(30.0, 0.44, 31.0),
        );
        drop(block);
        for (i, (file, x, z, scale)) in [
            ("oak_broad.glb", -9.0, -8.7, 6.7),
            ("pine_wild.glb", 8.9, -9.1, 6.4),
            ("spruce.glb", 1.1, -10.0, 7.5),
            ("snag.glb", -4.2, -9.8, 5.2),
            ("pine_swept.glb", 10.1, -2.5, 6.1),
            ("spruce.glb", -10.0, -3.1, 5.5),
            ("shrub.glb", -8.3, -5.2, 1.9),
            ("fern.glb", -10.0, 2.9, 0.95),
            // The authored log is 3.88m long before scaling. At 2.2×
            // it crossed the playable edge and occluded the hero on real D input.
            ("log.glb", 11.2, -8.8, 1.15),
            ("fern.glb", 10.0, -6.0, 1.1),
            ("stump.glb", 3.2, -9.2, 1.4),
            ("shrub.glb", -0.1, -9.7, 2.4),
            ("fern.glb", -10.1, 7.0, 0.85),
            ("stump.glb", 10.1, 7.1, 0.85),
        ]
        .into_iter()
        .enumerate()
        {
            // Reserve the distant central backdrop for the sorcerer's
            // ruined sanctuary instead of putting a tree through its arch.
            if arena.duel.mage
                && (file == "spruce.glb" && x > 0.0 || file == "shrub.glb" && x > -1.0 && x < 1.0)
            {
                continue;
            }
            commands.spawn((
                SceneRoot(
                    assets
                        .load(GltfAssetLabel::Scene(0).from_asset(format!("models/forest/{file}"))),
                ),
                Transform::from_xyz(x, 0.0, z)
                    .with_scale(Vec3::splat(scale))
                    .with_rotation(Quat::from_rotation_y(i as f32 * 0.81)),
            ));
        }
        if arena.duel.mage {
            // Distinct corrupted woodland sanctuary: these are restrained
            // existing ruin props entirely behind the gameplay clamp.
            // No new colliders, projected shadows or point lights.
            for (file, x, z, sx, sy, sz, yaw) in [
                ("arch.glb", 0.0, -10.6, 3.6, 3.8, 0.70, 0.0),
                ("pillar.glb", -5.3, -9.7, 0.85, 3.0, 0.85, -0.15),
                ("pillar.glb", 5.3, -9.9, 0.80, 2.45, 0.80, 0.45),
            ] {
                commands.spawn((
                    Name::new("Ash woodland sanctuary"),
                    SceneRoot(assets.load(
                        GltfAssetLabel::Scene(0).from_asset(format!("models/environment/{file}")),
                    )),
                    Transform::from_xyz(x, 0.0, z)
                        .with_scale(Vec3::new(sx, sy, sz))
                        .with_rotation(Quat::from_rotation_y(yaw)),
                ));
            }
            let shard = meshes.add(super::floor_mesh::crystal_mesh());
            let ritual = materials.add(StandardMaterial {
                base_color: Color::srgb(0.55, 0.37, 0.82),
                unlit: true,
                emissive: Color::srgb(0.28, 0.16, 0.50).to_linear(),
                ..default()
            });
            for (x, z, height, size) in [(-5.3, -9.7, 3.12, 0.42), (5.3, -9.9, 2.52, 0.34)] {
                commands.spawn((
                    Name::new("Ash woodland ritual focus"),
                    Mesh3d(shard.clone()),
                    MeshMaterial3d(ritual.clone()),
                    Transform::from_xyz(x, height, z).with_scale(Vec3::splat(size)),
                ));
            }
        }
        let line = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.31, 0.12, 0.44),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            LungeMark,
            Mesh3d(cube.clone()),
            MeshMaterial3d(line),
            Transform::default(),
            Visibility::Hidden,
        ));
    } else {
        // A lower, non-playable stone apron fills the camera view beyond the
        // side walls without adding a collider or obscuring the hero.
        block(
            &masonry,
            Vec3::new(0., -0.45, FLOOR_CENTER_Z),
            Vec3::new(31.0, 0.60, 32.0),
        );
        block(
            &dark,
            Vec3::new(0., -0.22, FLOOR_CENTER_Z),
            Vec3::new(ROOM_WIDTH, 0.40, ROOM_LENGTH),
        );
        for x in [-SIDE_WALL_X, SIDE_WALL_X] {
            block(
                &masonry,
                Vec3::new(x, 0.54, FLOOR_CENTER_Z),
                Vec3::new(0.46, 1.1, ROOM_LENGTH),
            );
            block(
                &pillar,
                Vec3::new(x, 1.12, FLOOR_CENTER_Z),
                Vec3::new(0.56, 0.13, ROOM_LENGTH),
            );
            for z in [BACK_WALL_Z + 0.40, -4.25, -0.1, 4.65] {
                block(&pillar, Vec3::new(x, 1.24, z), Vec3::new(0.76, 2.55, 0.76));
                block(&wood, Vec3::new(x, 2.53, z), Vec3::new(0.94, 0.20, 0.94));
            }
            let lamp_x = x;
            block(
                &wood,
                Vec3::new(lamp_x, 0.64, LAMP_Z),
                Vec3::new(0.34, 1.28, 0.34),
            );
            block(
                &brass,
                Vec3::new(lamp_x, 1.37, LAMP_Z),
                Vec3::new(0.72, 0.18, 0.72),
            );
            block(
                &glow,
                Vec3::new(lamp_x, 1.66, LAMP_Z),
                Vec3::new(0.49, 0.54, 0.49),
            );
            block(
                &wood,
                Vec3::new(lamp_x, 2.0, LAMP_Z),
                Vec3::new(0.69, 0.17, 0.69),
            );
        }
        block(
            &masonry,
            Vec3::new(0., 1.54, BACK_WALL_Z),
            Vec3::new(ROOM_WIDTH, 3.24, 0.48),
        );
        block(
            &wood,
            Vec3::new(0., 2.99, BACK_WALL_Z + 0.37),
            Vec3::new(ROOM_WIDTH - 0.1, 0.22, 0.79),
        );
        for x in [-5.0, -2.05, 2.05, 5.0] {
            block(
                &banner,
                Vec3::new(x, 2.08, BACK_WALL_Z + 0.34),
                Vec3::new(1.36, 1.91, 0.035),
            );
            block(
                &brass,
                Vec3::new(x, 2.99, BACK_WALL_Z + 0.42),
                Vec3::new(1.52, 0.052, 0.09),
            );
        }
        block(
            &brass,
            Vec3::new(0., 2.43, BACK_WALL_Z + 0.41),
            Vec3::new(0.87, 0.87, 0.125),
        );
        block(
            &dark,
            Vec3::new(0., 2.43, BACK_WALL_Z + 0.50),
            Vec3::new(0.69, 0.69, 0.082),
        );
        if arena.duel.boss {
            // Ruined throne, beyond the player movement clamp.
            block(
                &pillar,
                Vec3::new(0., 0.55, BACK_WALL_Z + 0.03),
                Vec3::new(1.85, 1.05, 0.55),
            );
            block(
                &red,
                Vec3::new(0., 1.67, BACK_WALL_Z - 0.03),
                Vec3::new(1.58, 1.45, 0.32),
            );
            for x in [-0.9, 0.9] {
                block(
                    &brass,
                    Vec3::new(x, 1.08, BACK_WALL_Z + 0.03),
                    Vec3::new(0.22, 0.25, 0.55),
                );
            }
        }
        for x in [-6.2, 6.2] {
            block(
                &wood,
                Vec3::new(x, 0.23, BACK_WALL_Z),
                Vec3::new(1.0, 0.46, 0.67),
            );
        }
        // The faded inlay gives the duelling floor a readable centre without resembling a warning ring.
        block(
            &brass,
            Vec3::new(0.0, 0.008, ARENA_Z_MIN + 0.35),
            Vec3::new(2.0 * ARENA_HALF_WIDTH + 0.55, 0.012, 0.075),
        );
        block(
            &brass,
            Vec3::new(0.0, 0.008, ARENA_Z_MAX - 0.30),
            Vec3::new(2.0 * ARENA_HALF_WIDTH + 0.55, 0.012, 0.075),
        );
        for x in [-ARENA_HALF_WIDTH, ARENA_HALF_WIDTH] {
            block(
                &brass,
                Vec3::new(x, 0.008, (ARENA_Z_MAX + ARENA_Z_MIN) * 0.5),
                Vec3::new(0.055, 0.012, ARENA_Z_MAX - ARENA_Z_MIN),
            );
        }
        drop(block);
        let slab_material = materials.add(StandardMaterial {
            base_color: if arena.duel.chapter2 {
                Color::srgb(0.61, 0.56, 0.73)
            } else {
                Color::srgb(0.65, 0.63, 0.57)
            },
            base_color_texture: Some(assets.load("textures/arena/stone-slabs.jpg")),
            perceptual_roughness: 0.96,
            ..default()
        });
        commands.spawn((
            Name::new("Batched weathered arena slabs"),
            Mesh3d(meshes.add(super::floor_mesh::slab_mesh())),
            MeshMaterial3d(slab_material),
            Transform::IDENTITY,
        ));
        let inlay = materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.25, 0.18),
            perceptual_roughness: 0.85,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Torus::new(3.96, 4.0))),
            MeshMaterial3d(inlay),
            Transform::from_xyz(0.0, 0.025, -0.65).with_scale(Vec3::new(1.0, 0.26, 1.0)),
        ));
        // Reuse the game's textured ruin meshes. Decorative objects stay beyond the movement clamp.
        for (file, x, z, sx, sy, sz, rotation) in [
            // Place the carved arch in front of the solid backdrop, not
            // hidden behind it. The entire depth remains outside the arena.
            ("arch.glb", 0.0, BACK_WALL_Z + 0.37, 3.65, 3.55, 0.34, 0.0),
            (
                "pillar.glb",
                -7.1,
                BACK_WALL_Z - 0.12,
                0.92,
                4.10,
                0.92,
                0.15,
            ),
            (
                "pillar.glb",
                7.1,
                BACK_WALL_Z - 0.12,
                0.92,
                4.10,
                0.92,
                -0.12,
            ),
            ("wall.glb", -5.1, BACK_WALL_Z - 0.5, 3.0, 3.9, 0.82, 0.0),
            ("wall.glb", 5.1, BACK_WALL_Z - 0.5, 3.0, 3.5, 0.82, 0.0),
            ("rock.glb", -SIDE_WALL_X - 0.45, -6.0, 1.00, 0.64, 1.0, 0.38),
            ("rock.glb", SIDE_WALL_X + 0.45, -4.1, 1.10, 0.68, 1.0, -0.4),
        ] {
            commands.spawn((
                Name::new("Weathered arena architecture"),
                SceneRoot(assets.load(
                    GltfAssetLabel::Scene(0).from_asset(format!("models/environment/{file}")),
                )),
                Transform::from_xyz(x, 0.0, z)
                    .with_scale(Vec3::new(sx, sy, sz))
                    .with_rotation(Quat::from_rotation_y(rotation)),
            ));
        }
        if arena.duel.is_king() {
            // Ruined throne growth frames the backdrop, outside the
            // movement clamp. Shared authored forest model, only two roots.
            for (x, sx, y, angle) in [(-3.35, 1.55, 4.60, 0.0), (3.64, 1.25, 4.05, 0.0)] {
                commands.spawn((
                    Name::new("Dead trees behind the Rot King's throne"),
                    SceneRoot(
                        assets.load(GltfAssetLabel::Scene(0).from_asset("models/forest/snag.glb")),
                    ),
                    Transform::from_xyz(x, 0.0, BACK_WALL_Z + 0.19)
                        .with_scale(Vec3::new(sx, y, 0.26))
                        .with_rotation(Quat::from_rotation_y(angle)),
                ));
            }
        }
        if arena.duel.chapter2 {
            let crystal_mesh = meshes.add(super::floor_mesh::crystal_mesh());
            for (i, (x, z)) in [
                (-SIDE_WALL_X, -7.0),
                (SIDE_WALL_X, -7.0),
                (-SIDE_WALL_X, -0.7),
                (SIDE_WALL_X, -0.7),
                (-4.2, BACK_WALL_Z + 0.08),
                (4.2, BACK_WALL_Z + 0.08),
            ]
            .into_iter()
            .enumerate()
            {
                commands.spawn((
                    Name::new("Citadel shard"),
                    Mesh3d(crystal_mesh.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::from_xyz(x, 0.6 + (i % 3) as f32 * 0.16, z)
                        .with_scale(Vec3::new(0.28, 1.25, 0.28))
                        .with_rotation(Quat::from_euler(
                            EulerRot::XYZ,
                            0.15,
                            0.6,
                            if x < 0.0 { -0.21 } else { 0.21 },
                        )),
                ));
            }
        }
        if arena.duel.elite || arena.duel.stalker || arena.duel.mini {
            let line = materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.31, 0.12, 0.44),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            });
            commands.spawn((
                LungeMark,
                Mesh3d(cube.clone()),
                MeshMaterial3d(line),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    if arena.duel.mini && arena.duel.shield {
        // Static flat inlays, not new colliders or danger discs. The gold rim
        // is the exact radius of the phase-II anchored impact interaction.
        // Shared primitives/materials, eight small draws, no added lights.
        let grate = meshes.add(Cylinder::new(BASTION_BRACE_RADIUS - 0.06, 0.018));
        let rim = meshes.add(Torus::new(
            BASTION_BRACE_RADIUS - 0.055,
            BASTION_BRACE_RADIUS,
        ));
        let iron = materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.19, 0.20),
            perceptual_roughness: 0.87,
            ..default()
        });
        let brass_marker = materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.67, 0.32),
            unlit: true,
            ..default()
        });
        for [x, z] in BASTION_BRACE_CENTERS {
            commands.spawn((
                Name::new("Bastion arena grate"),
                Mesh3d(grate.clone()),
                MeshMaterial3d(iron.clone()),
                Transform::from_xyz(x, 0.024, z),
            ));
            commands.spawn((
                Name::new("Bastion grate exact radius"),
                Mesh3d(rim.clone()),
                MeshMaterial3d(brass_marker.clone()),
                Transform::from_xyz(x, 0.042, z).with_scale(Vec3::new(1.0, 0.22, 1.0)),
            ));
            for dz in [-0.24, 0.24] {
                commands.spawn((
                    Name::new("Bastion grate rail"),
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(brass_marker.clone()),
                    Transform::from_xyz(x, 0.044, z + dz).with_scale(Vec3::new(1.34, 0.018, 0.078)),
                ));
            }
        }
        info!(
            "Bastion arena grates: {:?}, exact radius {:.2}m",
            BASTION_BRACE_CENTERS, BASTION_BRACE_RADIUS
        );
    }
    let shadow_mesh = meshes.add(super::floor_mesh::contact_shadow_mesh());
    let shadow_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let ring = meshes.add(Torus::new(0.39, 0.47));
    let ring_mat = |c| StandardMaterial {
        base_color: c,
        unlit: true,
        ..default()
    };
    let p_ring = materials.add(ring_mat(Color::srgb(0.40, 0.84, 0.74)));
    let t_ring = materials.add(ring_mat(if arena.duel.stalker {
        Color::srgb(0.66, 0.48, 0.97)
    } else {
        Color::srgb(0.84, 0.23, 0.23)
    }));
    for (actor, pos, color, marker) in [
        (
            Actor::Player,
            PLAYER_START,
            Color::srgb(0.17, 0.41, 0.39),
            p_ring,
        ),
        (
            Actor::Target,
            TARGET_START,
            Color::srgb(0.47, 0.11, 0.16),
            t_ring,
        ),
    ] {
        let root = commands
            .spawn((
                actor,
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(
                    if actor == Actor::Player {
                        std::f32::consts::PI
                    } else {
                        0.0
                    },
                )),
                Visibility::Inherited,
            ))
            .id();
        if actor == Actor::Player && arena.duel.class == super::duel::FighterClass::Archer {
            commands
                .entity(root)
                .insert(crate::character::PlayerCharacter);
        }
        let large = actor == Actor::Target && (arena.duel.boss || arena.duel.mini);
        commands.entity(root).with_children(|c| {
            c.spawn((
                Name::new("Soft actor contact shadow"),
                Mesh3d(shadow_mesh.clone()),
                MeshMaterial3d(shadow_material.clone()),
                Transform::from_xyz(0.0, 0.037, 0.0).with_scale(if large {
                    Vec3::new(0.96, 1.0, 0.71)
                } else {
                    Vec3::new(0.71, 1.0, 0.48)
                }),
            ));
            c.spawn((
                BuildRing(actor),
                Mesh3d(ring.clone()),
                MeshMaterial3d(marker),
                Transform::from_xyz(0.0, 0.075, 0.0),
            ));
            // A simple training silhouette stays visible only while the scene loads.
            c.spawn((Fallback, Transform::default(), Visibility::Inherited))
                .with_children(|model| {
                    let body = materials.add(color);
                    model.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(body.clone()),
                        Transform::from_xyz(0., 1.02, 0.).with_scale(Vec3::new(0.55, 0.72, 0.32)),
                    ));
                    model.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(dark.clone()),
                        Transform::from_xyz(0., 1.55, 0.).with_scale(Vec3::new(0.42, 0.37, 0.39)),
                    ));
                    for x in [-0.16, 0.16] {
                        model.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(body.clone()),
                            Transform::from_xyz(x, 0.39, 0.)
                                .with_scale(Vec3::new(0.18, 0.74, 0.20)),
                        ));
                    }
                    model.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(brass.clone()),
                        Transform::from_xyz(-0.4, 0.85, 0.39)
                            .with_rotation(Quat::from_rotation_x(1.02))
                            .with_scale(Vec3::new(0.055, 0.90, 0.10)),
                    ));
                });
        });
    }

    commands.spawn((
        Feedback,
        Mesh3d(meshes.add(Torus::new(0.54, 0.62))),
        MeshMaterial3d(materials.add(ring_mat(Color::WHITE))),
        Transform::default(),
        Visibility::Hidden,
    ));
    let area_mesh = meshes.add(Torus::new(0.962, 1.0));
    // Both warning and moving wave use the actual E sector if selected.
    // Allocate once, not every frame, and keep every enemy/default ring unchanged.
    let directed_e = arena.duel.heavy_arc() > -1.0;
    let snare = arena.duel.snare_star();
    let player_area_mesh = if snare {
        meshes.add(super::effects::snare_star_mesh(true))
    } else if directed_e {
        meshes.add(super::effects::sector_outline_mesh(
            arena.duel.heavy_arc(),
            0.035,
            true,
        ))
    } else {
        area_mesh.clone()
    };
    for enemy in [false, true] {
        let color = if enemy {
            Color::srgb(1.0, 0.21, 0.14)
        } else if snare {
            Color::srgb(0.52, 0.94, 0.81)
        } else {
            Color::srgb(1.0, 0.76, 0.25)
        };
        let material = materials.add(if !enemy && (directed_e || snare) {
            StandardMaterial {
                cull_mode: None,
                ..ring_mat(color)
            }
        } else {
            ring_mat(color)
        });
        for wave in [false, true] {
            commands.spawn((
                AreaRing {
                    enemy,
                    wave,
                    annulus: false,
                    bone_weakpoint: false,
                    q_sector: false,
                },
                Mesh3d(if enemy {
                    area_mesh.clone()
                } else {
                    player_area_mesh.clone()
                }),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    if arena.duel.q_arc() > 0.12 {
        let mesh = meshes.add(super::effects::sector_outline_mesh(
            arena.duel.q_arc(),
            0.035,
            true,
        ));
        let material = materials.add(StandardMaterial {
            cull_mode: None,
            ..ring_mat(Color::srgb(0.48, 0.94, 0.75))
        });
        commands.spawn((
            AreaRing {
                enemy: false,
                wave: false,
                annulus: false,
                bone_weakpoint: false,
                q_sector: true,
            },
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    if arena.duel.queen || (arena.duel.mini && arena.duel.mage) {
        commands.spawn((
            AreaRing {
                enemy: true,
                wave: false,
                annulus: true,
                bone_weakpoint: false,
                q_sector: false,
            },
            Mesh3d(meshes.add(Torus::new(0.35, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.87, 0.27, 1.0, 0.55),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    if arena.duel.executioner() {
        commands.spawn((
            AreaRing {
                enemy: true,
                wave: false,
                annulus: false,
                bone_weakpoint: true,
                q_sector: false,
            },
            Mesh3d(meshes.add(bone_weakpoint_mesh())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.79, 0.32, 0.42),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    add_ui(
        &mut commands,
        arena.mobile,
        if arena.duel.boss || arena.duel.mini {
            3
        } else if arena.duel.elite {
            2
        } else {
            1
        },
        arena.duel.posture_enabled(),
        &assets.load("fonts/Carlito-Regular.ttf"),
    );
}

// A direction marker, not a fictional collider. Sector edges share the
// exact rear-contact dot threshold; actual X/Q reach still belongs to Duel.
fn bone_weakpoint_mesh() -> Mesh {
    use bevy::render::{
        mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology,
    };
    let half = (-super::duel::BONE_WEAK_BEARING).acos();
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    let segments = 16u32;
    for i in 0..=segments {
        let a = -half + 2.0 * half * i as f32 / segments as f32;
        for radius in [0.88, 2.75] {
            positions.push([a.sin() * radius, 0., -a.cos() * radius]);
        }
        if i < segments {
            let n = i * 2;
            indices.extend_from_slice(&[n, n + 1, n + 2, n + 1, n + 3, n + 2]);
        }
    }
    let count = positions.len();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0., 0.]; count]);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// Long boss names/phase HP wrap to two lines on narrower desktop and
// portrait screens. Keep the two-line tactical warning clear of the bar.
fn threat_top(mobile: bool, phases: u8, posture: bool) -> f32 {
    (if phases > 1 {
        96.
    } else if mobile {
        78.
    } else {
        68.
    }) + if posture { 26. } else { 0. }
}

#[cfg(test)]
#[test]
fn multi_phase_readout_leaves_room_for_health() {
    assert_eq!(threat_top(false, 1, false), 68.);
    assert_eq!(threat_top(true, 1, false), 78.);
    assert_eq!(threat_top(false, 3, false), 96.);
    assert_eq!(threat_top(true, 3, true), 122.);
}

fn add_ui(commands: &mut Commands, mobile: bool, phases: u8, posture: bool, font: &Handle<Font>) {
    let font_at = |font_size| TextFont {
        font: font.clone(),
        font_size,
        ..default()
    };
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(12.)),
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(2),
        ))
        .with_children(|row| {
            for left in [true, false] {
                let mut panel = row.spawn((
                    Node {
                        min_width: Val::Px(if mobile { 112. } else { 200. }),
                        width: if !left && phases > 1 {
                            Val::Percent(if mobile { 53. } else { 38. })
                        } else {
                            Val::Auto
                        },
                        max_width: Val::Percent(if mobile { 53.0 } else { 38.0 }),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.),
                        padding: UiRect::all(Val::Px(8.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.055, 0.05, 0.92)),
                    BorderColor(Color::srgb(0.50, 0.36, 0.22)),
                    BorderRadius::all(Val::Px(5.0)),
                ));
                if !left {
                    panel.insert(HudTarget { phases });
                }
                panel.with_children(|col| {
                    col.spawn((
                        if left {
                            Readout::Player
                        } else {
                            Readout::Target
                        },
                        Text::new(""),
                        font_at(if mobile { 13. } else { 17. }),
                        TextColor(GOLD),
                    ));
                    col.spawn((
                        Node {
                            width: Val::Percent(100.),
                            height: Val::Px(if !left && phases > 1 { 11. } else { 8. }),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.21, 0.18, 0.21)),
                    ))
                    .with_children(|back| {
                        back.spawn((
                            if left {
                                HealthBar::Player
                            } else {
                                HealthBar::Target
                            },
                            Node {
                                width: Val::Percent(100.),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(if left {
                                Color::srgb(0.80, 0.23, 0.21)
                            } else {
                                Color::srgb(0.85, 0.46, 0.22)
                            }),
                        ));
                        // Actual phase boundaries: two thirds and one third for
                        // bosses/minibosses, half for the ordinary elite.
                        // Overlay dark notches over the fill and empty track;
                        // they remain in place as HP changes.
                        if !left && phases > 1 {
                            for n in 1..phases {
                                back.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Percent(100. * f32::from(n) / f32::from(phases)),
                                        top: Val::Px(0.),
                                        width: Val::Px(2.),
                                        height: Val::Percent(100.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.09, 0.055, 0.04)),
                                ));
                            }
                        }
                    });
                    if !left && posture {
                        col.spawn((
                            Readout::Posture,
                            Text::new(""),
                            font_at(if mobile { 11. } else { 14. }),
                            TextColor(Color::srgb(0.90, 0.79, 0.42)),
                        ));
                        col.spawn((
                            Node {
                                width: Val::Percent(100.),
                                height: Val::Px(5.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.21, 0.18, 0.21)),
                        ))
                        .with_children(|back| {
                            back.spawn((
                                HealthBar::Posture,
                                Node {
                                    width: Val::Percent(0.),
                                    height: Val::Percent(100.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.98, 0.76, 0.27)),
                            ));
                        });
                    }
                });
            }
        });
    commands
        .spawn((
            HudThreat { posture, phases },
            Node {
                width: Val::Percent(100.),
                top: Val::Px(threat_top(mobile, phases, posture)),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.),
                ..default()
            },
            GlobalZIndex(2),
        ))
        .with_children(|column| {
            column.spawn((
                Readout::Cue,
                Text::new(""),
                font_at(if mobile { 15. } else { 24. }),
                TextColor(GOLD),
                BackgroundColor(Color::srgba(0.06, 0.045, 0.04, 0.92)),
                BorderColor(Color::srgb(0.49, 0.37, 0.24)),
                BorderRadius::all(Val::Px(4.0)),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    max_width: Val::Percent(96.0),
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::axes(Val::Px(11.), Val::Px(5.)),
                    ..default()
                },
            ));
            #[cfg(not(target_arch = "wasm32"))]
            column.spawn((
                Readout::Skill,
                Text::new(""),
                font_at(if mobile { 12. } else { 15. }),
                TextColor(GOLD),
                BackgroundColor(Color::srgba(0.05, 0.04, 0.08, 0.82)),
                Node {
                    padding: UiRect::axes(Val::Px(7.), Val::Px(4.)),
                    ..default()
                },
            ));
        });
    // Offscreen target hint: independent from the HP bars, threat text,
    // movement pad and cast controls; no layout shift when it disappears.
    commands.spawn((
        Readout::EnemyLocator,
        Text::new(""),
        font_at(if mobile { 12. } else { 15. }),
        TextColor(GOLD),
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(4.0)),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(8.),
            top: Val::Percent(44.),
            max_width: Val::Percent(42.),
            padding: UiRect::axes(Val::Px(5.), Val::Px(3.)),
            ..default()
        },
        GlobalZIndex(2),
    ));
}

/// On a touch landscape viewport the center gap between the two health
/// panels is free. Move warnings INTO that gap rather than over the enemy.
/// Re-evaluate only on orientation change, preserving portrait and desktop.
pub(super) fn responsive_hud(
    arena: Res<Arena>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut threats: Query<(&HudThreat, &mut Node), Without<HudTarget>>,
    mut targets: Query<(&HudTarget, &mut Node), Without<HudThreat>>,
    mut previous: Local<Option<bool>>,
) {
    if !arena.mobile {
        return;
    }
    let Ok(window) = windows.get_single() else {
        return;
    };
    let wide = window.width() >= 1.5 * window.height();
    if *previous == Some(wide) {
        return;
    }
    if threats.is_empty() || targets.is_empty() {
        return;
    }
    *previous = Some(wide);
    for (threat, mut node) in &mut threats {
        node.top = Val::Px(if wide {
            12.
        } else {
            threat_top(true, threat.phases, threat.posture)
        });
        node.left = Val::Percent(if wide { 26. } else { 0. });
        node.width = Val::Percent(if wide { 36. } else { 100. });
    }
    for (target, mut node) in &mut targets {
        node.max_width = Val::Percent(if wide { 36. } else { 53. });
        node.width = if target.phases > 1 {
            node.max_width
        } else {
            Val::Auto
        };
    }
}

fn alternate_q_label(skill: super::duel::QSkill) -> Option<&'static str> {
    use super::duel::QSkill;
    match skill {
        QSkill::MoonCrescent => Some("Лунный серп"),
        QSkill::GroundSmash => Some("Сотрясение"),
        QSkill::StarCharges => Some("Три звёздных заряда"),
        QSkill::MoonThread => Some("Нить луны"),
        _ => None,
    }
}

fn alternate_heavy_label(technique: super::duel::Technique) -> Option<&'static str> {
    use super::duel::Technique;
    match technique {
        Technique::LunarCleave => Some("Лунная дуга"),
        Technique::ForwardFracture => Some("Разлом земли"),
        Technique::VoidNova => Some("Пульс пустоты"),
        Technique::SnareStar => Some("Ловчая звезда"),
        _ => None,
    }
}

fn alternate_ranged_label(
    weapon: super::duel::Weapon,
    shot: super::duel::Shot,
) -> Option<&'static str> {
    use super::duel::{Shot, Weapon};
    match (weapon, shot) {
        (Weapon::Crossbow, Shot::Normal) => Some("Рунный болт"),
        (Weapon::Crossbow, Shot::Pierce) => Some("Печать пробоя"),
        (Weapon::Crossbow, Shot::Volley) => Some("Кристальный каскад"),
        (Weapon::ArcanePistol, Shot::Normal) => Some("Арканная искра"),
        (Weapon::ArcanePistol, Shot::Pierce) => Some("Импульс разлома"),
        (Weapon::ArcanePistol, Shot::Volley) => Some("Арканная россыпь"),
        _ => None,
    }
}

// These are actual completed contacts/geometry exits from Duel, not a
// wall-clock countdown. A dodge inside a strip can save HP but cannot earn
// the geometric exit. Eligibility can be lost without taking damage.
fn king_rift_readout(landed: u8, exits: u8, eligible: bool) -> String {
    if landed >= 3 {
        return if eligible && exits >= 2 {
            "Разломы пройдены · жди раскрытия сердца".to_owned()
        } else {
            "Разломы пройдены · сердце закрыто".to_owned()
        };
    }
    let direction = match landed {
        0 => "Вертикальная полоса",
        1 => "Горизонтальная полоса",
        _ => "Диагональная полоса",
    };
    if eligible {
        format!(
            "Разлом {}/3 · выходы {}/2\n{direction}: выйди без урона",
            landed + 1,
            exits.min(2)
        )
    } else {
        format!(
            "Разлом {}/3 · бонус сорван\n{direction}: выйди за край",
            landed + 1
        )
    }
}

#[cfg(test)]
#[test]
fn king_rift_hud_distinguishes_geometry_and_bonus_failure() {
    assert!(king_rift_readout(0, 0, true).contains("1/3 · выходы 0/2"));
    assert!(king_rift_readout(1, 0, true).contains("Горизонтальная"));
    assert!(king_rift_readout(2, 1, true).contains("3/3 · выходы 1/2"));
    assert!(king_rift_readout(2, 0, false).contains("бонус сорван"));
    assert!(king_rift_readout(2, 0, false).contains("Диагональная"));
    assert!(king_rift_readout(3, 3, false).contains("сердце закрыто"));
    assert!(king_rift_readout(3, 1, true).contains("сердце закрыто"));
    assert!(king_rift_readout(3, 2, true).contains("жди раскрытия"));
}

fn queen_orbit_readout(step: u8) -> &'static str {
    match step {
        0 => "Затмение 1/3 · кольцо\nЦентр или за внешним краем",
        1 => "Затмение 2/3 · ядро\nВыйди из круга",
        2 => "Затмение 3/3 · кольцо\nЦентр или за внешним краем",
        _ => "Затмение завершено · готовь контратаку",
    }
}

fn queen_seal_readout(second: bool, interrupt: Option<&str>) -> String {
    let step = if second { 2 } else { 1 };
    if let Some(key) = interrupt {
        format!("Печать {step}/2 · ранний {key} может сорвать\nИли выйди сбоку")
    } else {
        format!("Печать {step}/2 · выйди из круга\nОбойди Королеву сбоку")
    }
}

#[cfg(test)]
#[test]
fn queen_two_readout_names_real_safe_regions() {
    assert!(queen_orbit_readout(0).contains("Центр или за внешним краем"));
    assert!(queen_orbit_readout(1).contains("Выйди из круга"));
    assert!(queen_orbit_readout(2).contains("Центр или за внешним краем"));
    assert!(queen_orbit_readout(3).contains("завершено"));
    assert!(queen_seal_readout(false, None).contains("1/2"));
    assert!(queen_seal_readout(true, Some("E")).contains("2/2 · ранний E"));
}

// Show the real opportunity in the double-seal sequence, not a new
// recovery or guaranteed interruption. The current circle has already
// resolved when the first-cast tail starts.
fn ash_melee_readout(pose: Move, elapsed: f32, early_e: bool, ready: bool) -> Option<&'static str> {
    match pose {
        Move::Cast if elapsed < CAST_CONTACT => Some(if early_e {
            "Печать 1/2 · выйди сбоку\nИли прерви ранним E"
        } else {
            "Печать 1/2 · выйди сбоку\nСохрани Q/E на вторую"
        }),
        Move::Cast => Some("Печать прошла · приблизься сбоку\nQ/E на вторую"),
        Move::EchoCast if elapsed < super::duel::ECHO_CONTACT => Some(if ready {
            "Печать 2/2 · Q/E до удара\nИли выйди из круга"
        } else {
            "Печать 2/2 · выйди из круга"
        }),
        _ => None,
    }
}

#[cfg(test)]
#[test]
fn ash_melee_readout_follows_real_cast_and_recovery() {
    assert!(ash_melee_readout(Move::Cast, 0., true, true)
        .unwrap()
        .contains("ранним E"));
    assert!(
        ash_melee_readout(Move::Cast, CAST_CONTACT - 0.01, false, true)
            .unwrap()
            .contains("Сохрани")
    );
    assert!(ash_melee_readout(Move::Cast, CAST_CONTACT, false, true)
        .unwrap()
        .contains("приблизься"));
    assert!(ash_melee_readout(Move::EchoCast, 0., false, true)
        .unwrap()
        .contains("Q/E до удара"));
    assert!(ash_melee_readout(Move::EchoCast, 0., false, false)
        .unwrap()
        .contains("выйди из круга"));
    assert_eq!(
        ash_melee_readout(Move::EchoCast, super::duel::ECHO_CONTACT, false, true),
        None
    );
    assert_eq!(ash_melee_readout(Move::MeteorRain, 0., false, true), None);
}

fn cue_text(cue: Cue) -> (String, Color) {
    match cue {
        Cue::Ready => ("Зал клинков".to_owned(), GOLD),
        Cue::StanceBreak => (
            "Стойка сломана · Q/E".to_owned(),
            Color::srgb(1., 0.85, 0.35),
        ),
        Cue::StanceFinisher(hit) => (
            format!("Контрудар · −{hit} HP"),
            Color::srgb(1., 0.85, 0.35),
        ),
        Cue::Windup => (
            "Замах! Парируй у вспышки".to_owned(),
            Color::srgb(1.0, 0.72, 0.32),
        ),
        Cue::AreaWindup => (
            "Зона удара стража · выйди или кувырок".to_owned(),
            Color::srgb(1.0, 0.43, 0.28),
        ),
        Cue::CleaveWarning => (
            "Тяжёлый замах · уходи вбок, не парируй".to_owned(),
            Color::srgb(1.0, 0.35, 0.15),
        ),
        Cue::NovaWarning => (
            "Кольцо пепла · в центр или за край".to_owned(),
            Color::srgb(0.86, 0.42, 1.0),
        ),
        Cue::MeteorWarning => (
            "Метеоритный дождь · уходи из отмеченных кругов".to_owned(),
            Color::srgb(1.0, 0.37, 0.10),
        ),
        Cue::EchoWarning => (
            "Вторая печать · снова смени позицию".to_owned(),
            Color::srgb(0.86, 0.42, 1.0),
        ),
        Cue::LungeWarning => (
            "Преследователь готовит выпад".to_owned(),
            Color::srgb(1.0, 0.68, 0.36),
        ),
        Cue::LungeMiss => ("Преследователь промахнулся".to_owned(), GOLD),
        Cue::CloseWarning(1) => (
            "Ближняя связка · первый удар".to_owned(),
            Color::srgb(1.0, 0.60, 0.28),
        ),
        Cue::CloseWarning(_) => (
            "Ближняя связка · второй удар с задержкой".to_owned(),
            Color::srgb(1.0, 0.48, 0.29),
        ),
        Cue::ElitePhase => (
            "Фаза II · страж меняет стойку".to_owned(),
            Color::srgb(1.0, 0.55, 0.28),
        ),
        Cue::EliteOpen => (
            "Страж открыт · ответь ударом".to_owned(),
            Color::srgb(0.74, 0.96, 0.65),
        ),
        Cue::StalkerOpen => (
            "Преследователь открыт после промаха".to_owned(),
            Color::srgb(0.65, 0.94, 1.0),
        ),
        Cue::AreaBlast => ("Удар стража прошёл мимо".to_owned(), GOLD),
        Cue::Miss => ("Мимо".to_owned(), GOLD),
        Cue::Light(n, hit) => (
            format!("Связка {n}/3 · −{hit}"),
            Color::srgb(1., 0.76, 0.40),
        ),
        Cue::Dash(hit) => (
            format!("Рывок с ударом · −{hit}"),
            Color::srgb(0.54, 0.86, 1.),
        ),
        Cue::Heavy(hit) => (
            format!("Круговой взмах · −{hit}"),
            Color::srgb(0.99, 0.79, 0.32),
        ),
        Cue::Arrow(shot, hit) => (
            format!(
                "{} · -{hit} HP",
                match shot {
                    super::duel::Shot::Normal => "Стрела",
                    super::duel::Shot::Pierce => "Пробивная стрела",
                    super::duel::Shot::Volley => "Веер стрел",
                }
            ),
            GOLD,
        ),
        Cue::UltimateWindup(class) => (
            format!("{} · подготовка", class.ultimate_name()),
            Color::srgb(0.94, 0.82, 1.0),
        ),
        Cue::UltimateImpact(class, hit) => (
            if hit == 0 {
                format!("{} · мимо", class.ultimate_name())
            } else {
                format!("{} · −{} HP", class.ultimate_name(), hit)
            },
            Color::srgb(0.98, 0.82, 0.40),
        ),
        Cue::Dodge => ("Уворот".to_owned(), Color::srgb(0.46, 0.95, 0.8)),
        Cue::DodgeAvoided => (
            "Уворот! Удар не достиг цели".to_owned(),
            Color::srgb(0.46, 0.95, 0.8),
        ),
        Cue::NoMana => ("Не хватает маны".to_owned(), Color::srgb(0.64, 0.54, 1.0)),
        Cue::NoStamina => (
            "Не хватает выносливости".to_owned(),
            Color::srgb(1.0, 0.49, 0.42),
        ),
        Cue::CastWarning => (
            "Метка пепла · выйди из круга".to_owned(),
            Color::srgb(0.88, 0.55, 1.0),
        ),
        Cue::CastMiss => ("Заклинание прошло мимо".to_owned(), GOLD),
        Cue::CastInterrupted => ("Заклинание прервано".to_owned(), GOLD),
        Cue::ShieldRaise => (
            "Щит поднят · обойди или используй E".to_owned(),
            Color::srgb(0.74, 0.83, 0.96),
        ),
        Cue::ShieldBlock => (
            "Удар заблокирован щитом".to_owned(),
            Color::srgb(0.74, 0.83, 0.96),
        ),
        Cue::ShieldBreak => ("Защита пробита · атакуй".to_owned(), GOLD),
        Cue::Block(hit) => (
            format!("Блок · −{hit} HP, ярость +"),
            Color::srgb(1.0, 0.64, 0.30),
        ),
        Cue::Parry => (
            "Парирование! Страж открыт".to_owned(),
            Color::srgb(0.57, 0.93, 1.0),
        ),
        Cue::Hurt(hit) => (
            format!("Получен удар · −{hit}"),
            Color::srgb(1.0, 0.49, 0.42),
        ),
        Cue::Win => (
            "Победа · Страж повержен".to_owned(),
            Color::srgb(0.72, 1.0, 0.62),
        ),
        Cue::Loss => (
            "Поражение · начни заново".to_owned(),
            Color::srgb(1.0, 0.49, 0.42),
        ),
    }
}

/// Screen-space cue, not a directional input change. Bevy NDC +Y is up.
/// A target behind the camera projects backwards: derive a downwards
/// direction from camera-local X and depth instead of mirroring its NDC.
fn offscreen_target_arrow(ndc: Option<[f32; 3]>, camera_local: [f32; 3]) -> Option<&'static str> {
    let [cx, _, cz] = camera_local;
    let [dx, dy] = if cz >= 0.0 {
        [cx, -cz.max(0.1)]
    } else {
        let [x, y, z] = ndc?;
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }
        // No locator for a centre already onscreen.
        if (0.0..=1.0).contains(&z) && x.abs() <= 1.0 && y.abs() <= 1.0 {
            return None;
        }
        [x, y]
    };
    if !dx.is_finite() || !dy.is_finite() || dx * dx + dy * dy < 1e-8 {
        return None;
    }
    let x = dx.abs();
    let y = dy.abs();
    Some(if x > y * 2.414 {
        if dx > 0.0 {
            "→"
        } else {
            "←"
        }
    } else if y > x * 2.414 {
        if dy > 0.0 {
            "↑"
        } else {
            "↓"
        }
    } else {
        match (dx > 0.0, dy > 0.0) {
            (true, true) => "↗",
            (true, false) => "↘",
            (false, true) => "↖",
            (false, false) => "↙",
        }
    })
}

#[cfg(test)]
mod enemy_locator_tests {
    use super::*;
    #[test]
    fn locator_stays_hidden_for_visible_target_and_uses_actual_projection() {
        let facing = [0.0, 0.0, -5.0];
        assert_eq!(offscreen_target_arrow(Some([0.8, -0.5, 0.2]), facing), None);
        assert_eq!(
            offscreen_target_arrow(Some([1.2, 0.1, 0.2]), facing),
            Some("→")
        );
        assert_eq!(
            offscreen_target_arrow(Some([-1.3, -1.1, 0.2]), facing),
            Some("↙")
        );
        assert_eq!(
            offscreen_target_arrow(Some([0.0, 1.3, 0.2]), facing),
            Some("↑")
        );
        assert_eq!(
            offscreen_target_arrow(Some([0.0, 0.0, 0.2]), [0., 0., 3.]),
            Some("↓")
        );
        assert_eq!(
            offscreen_target_arrow(Some([-4.0, 4.0, 0.2]), [2., 0., 2.]),
            Some("↘")
        );
        assert_eq!(offscreen_target_arrow(None, facing), None);
        assert_eq!(
            offscreen_target_arrow(Some([f32::NAN, 0., 0.]), facing),
            None
        );
    }
}

/// Add a modest terminal-only oblique view along the existing inward side.
/// If the current side is nearly centred, choose the inward wall direction.
fn victory_side_offset(focus_x: f32, base_side: f32, mobile: bool) -> f32 {
    let direction = if base_side.abs() > 0.1 {
        base_side.signum()
    } else if focus_x > 0.0 {
        -1.0
    } else {
        1.0
    };
    base_side + direction * if mobile { 1.25 } else { 1.65 }
}

#[cfg(test)]
mod victory_camera_tests {
    use super::*;

    #[test]
    fn aligned_practice_pair_has_more_horizontal_separation() {
        // The e50 real win had both actor X=0 and Z difference 1.0575m.
        // Orthogonal horizontal projection grows with the oblique side angle.
        let depth: f32 = 6.7;
        let base: f32 = 2.08;
        let final_side = victory_side_offset(0., base, false);
        let across = |side: f32| 1.0575 * side.abs() / side.hypot(depth);
        assert!(across(final_side) > across(base) * 1.5);
    }

    #[test]
    fn final_view_keeps_existing_side_and_wall_clamp() {
        for mobile in [false, true] {
            for (x, base) in [
                (-ARENA_HALF_WIDTH, 2.8),
                (0.0, 2.0),
                (3.0, -0.5),
                (ARENA_HALF_WIDTH, -2.8),
            ] {
                let side = victory_side_offset(x, base, mobile);
                assert_eq!(side.signum(), base.signum());
                assert!(side.abs() > base.abs());
                let camera = (x + side).clamp(-ARENA_HALF_WIDTH + 0.48, ARENA_HALF_WIDTH - 0.48);
                assert!(camera.abs() <= ARENA_HALF_WIDTH - 0.48);
            }
            assert!(victory_side_offset(3.0, 0.0, mobile) < 0.0);
            assert!(victory_side_offset(-3.0, 0.0, mobile) > 0.0);
        }
    }
}

pub(super) fn update_view(
    time: Res<Time>,
    arena: Res<Arena>,
    actors: Query<
        (&Actor, &Transform),
        (
            Without<RoomCamera>,
            Without<Feedback>,
            Without<AreaRing>,
            Without<LungeMark>,
        ),
    >,
    mut camera: Query<
        (&Camera, &mut Transform),
        (With<RoomCamera>, Without<Feedback>, Without<AreaRing>),
    >,
    mut feedback: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        (
            With<Feedback>,
            Without<RoomCamera>,
            Without<AreaRing>,
            Without<LungeMark>,
        ),
    >,
    mut area_rings: Query<
        (&AreaRing, &mut Transform, &mut Visibility),
        (
            Without<Actor>,
            Without<Feedback>,
            Without<RoomCamera>,
            Without<LungeMark>,
        ),
    >,
    mut lunge_mark: Query<
        (&mut Transform, &mut Visibility),
        (
            With<LungeMark>,
            Without<Actor>,
            Without<Feedback>,
            Without<RoomCamera>,
            Without<AreaRing>,
        ),
    >,
    build_rings: Query<(&BuildRing, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut readouts: Query<(
        &Readout,
        &mut Text,
        &mut TextColor,
        Option<&mut BackgroundColor>,
    )>,
    mut bars: Query<(&HealthBar, &mut Node)>,
) {
    let duel = &arena.duel;
    for (ring, material) in &build_rings {
        let active = !duel.won && !duel.lost;
        let color = match ring.0 {
            Actor::Player if active && duel.relic_barrier_left > 0.0 => {
                Color::srgb(1.0, 0.72, 0.16)
            }
            Actor::Player if active && duel.relic_ready => Color::srgb(0.92, 0.60, 1.0),
            Actor::Player if active && duel.wind_left > 0.0 => Color::srgb(0.40, 0.72, 1.0),
            Actor::Target if active && duel.mark_left > 0.0 => Color::srgb(1.0, 0.22, 0.77),
            Actor::Player => Color::srgb(0.40, 0.84, 0.74),
            Actor::Target if duel.shield && duel.target.pose == Move::Guard => {
                Color::srgb(0.72, 0.83, 0.96)
            }
            Actor::Target if duel.stalker || duel.mage => Color::srgb(0.66, 0.48, 0.97),
            Actor::Target => Color::srgb(0.84, 0.23, 0.23),
        };
        if materials
            .get(&material.0)
            .is_some_and(|mat| mat.base_color != color)
        {
            if let Some(mat) = materials.get_mut(&material.0) {
                mat.base_color = color;
            }
        }
    }
    let player = actors
        .iter()
        .find(|(&a, _)| a == Actor::Player)
        .map(|(_, t)| t.translation)
        .unwrap_or(PLAYER_START);
    let enemy = actors
        .iter()
        .find(|(&a, _)| a == Actor::Target)
        .map(|(_, t)| t.translation)
        .unwrap_or(TARGET_START);
    let mut locator = String::new();
    if let Ok((camera_projection, mut cam)) = camera.get_single_mut() {
        let impact = arena
            .flinches
            .iter()
            .flatten()
            .map(|f| f.elapsed)
            .filter(|&t| t < 0.17)
            .reduce(f32::min);
        let motion_enabled = web::duel_shake_enabled();
        let victory_frame = arena.victory_reveal.phase().is_some() && motion_enabled;
        let shake = impact
            // Terminal combat flinches stop advancing; never preserve the
            // last impact shake as a permanent camera displacement.
            .filter(|_| motion_enabled && !duel.won && !duel.lost)
            .map_or(Vec3::ZERO, |t| {
                let fade = 1.0 - t / 0.17;
                let amplitude = if arena.mobile { 0.045 } else { 0.09 };
                Vec3::new((t * 45.0).sin(), (t * 32.0).cos() * 0.35, 0.0) * amplitude * fade
            });
        // Centre around the hero and the nearby opposing actor, not the
        // origin of the room. When approaching a side wall, smoothly move
        // the camera inward so pillars cannot sit in front of the hero.
        let separation = player.distance(enemy);
        let spread = ((separation - 4.3) / 8.0).clamp(0.0, 1.0);
        let toward = (enemy - player).clamp_length_max(6.0);
        // Keep the fixed world-facing controls, but when the enemy is
        // between the positive-Z camera and a hero near the distant edge,
        // frame the hero more closely and lift the view. This prevents a
        // huge foreground boss covering the controls/hero and eases back
        // through the existing smoothing rather than flipping the camera.
        let foreground = ((enemy.z - player.z - 1.2) / 3.2).clamp(0.0, 1.0);
        let base_focus = if arena.mobile { 0.17 } else { 0.32 };
        let focus = if victory_frame {
            // Both the standing hero and grounded enemy deserve space in the
            // final image, including when the enemy was previously foreground.
            player + toward * 0.5
        } else {
            player + toward * base_focus * (1.0 - foreground * 0.64)
        };
        let wall_blend = ((focus.x + 1.5) / 6.7).clamp(0.0, 1.0);
        let wall_blend = wall_blend * wall_blend * (3.0 - 2.0 * wall_blend);
        let side = (1.0 - 2.0 * wall_blend)
            * if arena.mobile { 1.8 } else { 2.8 }
            * (1.0 - foreground * 0.58);
        let side = if victory_frame {
            victory_side_offset(focus.x, side, arena.mobile)
        } else {
            side
        };
        // Lift and widen the view a little during the actual aerial
        // ultimate wind-up, so the star/rain is not cropped above the
        // target. Still keep the fighter and every ground threat in view.
        // This is purely camera presentation; the existing smoothing blends
        // in/out and the optional shake setting remains respected.
        let aerial = if matches!(
            duel.player.pose,
            Move::Ultimate(super::duel::FighterClass::Archer | super::duel::FighterClass::Mage)
        ) {
            (duel.player.elapsed / 0.30).clamp(0.0, 1.0) * (if arena.mobile { 0.52 } else { 1.0 })
        } else {
            0.0
        };
        let height = if arena.mobile { 4.85 } else { 4.55 };
        let depth = if arena.mobile { 7.1 } else { 6.7 };
        let position = Vec3::new(
            (focus.x + side).clamp(-ARENA_HALF_WIDTH + 0.48, ARENA_HALF_WIDTH - 0.48),
            height
                + spread * 1.35
                + aerial * 0.26
                + foreground * 1.35
                + if victory_frame { 0.80 } else { 0.0 },
            focus.z + depth + spread * 1.25 + aerial * 0.68,
        ) + shake;
        cam.translation = cam
            .translation
            .lerp(position, 1.0 - (-time.delta_secs().min(0.12) * 6.0).exp());
        let look = focus
            + Vec3::new(
                0.0,
                if victory_frame {
                    0.46
                } else {
                    0.68 + aerial * 0.42
                },
                0.0,
            );
        // Smooth both rotation and translation: rapid reversals at the clamp
        // cannot snap the camera orientation while target position is moving.
        let desired_rotation = Transform::from_translation(cam.translation)
            .looking_at(look, Vec3::Y)
            .rotation;
        cam.rotation = cam.rotation.slerp(
            desired_rotation,
            1.0 - (-time.delta_secs().min(0.1) * 8.0).exp(),
        );
        if !duel.won && !duel.lost && camera_projection.logical_viewport_size().is_some() {
            let enemy_center = enemy + Vec3::Y * 0.95;
            let local = cam.rotation.inverse() * (enemy_center - cam.translation);
            // Use this frame's smoothed transform, not the previous
            // propagation's GlobalTransform; the cue tracks the rendered view.
            let ndc = camera_projection.world_to_ndc(&GlobalTransform::from(*cam), enemy_center);
            if let Some(arrow) = offscreen_target_arrow(ndc.map(|p| p.to_array()), local.to_array())
            {
                let metres = Vec2::new(enemy.x - player.x, enemy.z - player.z).length();
                locator = format!("{arrow} Враг · {:.1} м", metres).replace('.', ",");
            }
        }
    }
    if let Ok((mut tr, mut visible, material)) = feedback.get_single_mut() {
        let flash = arena.flash.filter(|(cue, _, timer)| {
            *timer > 0.0
                && (web::duel_flashes_enabled()
                    || matches!(
                        cue,
                        Cue::AreaWindup
                            | Cue::LungeWarning
                            | Cue::Windup
                            | Cue::CleaveWarning
                            | Cue::NovaWarning
                            | Cue::MeteorWarning
                            | Cue::EchoWarning
                            | Cue::CloseWarning(_)
                            | Cue::CastWarning
                    ))
        });
        let danger = match duel.target.pose {
            Move::Windup => Some(0.57),
            Move::CloseSlash(1) => Some(super::duel::CLOSE_CONTACT_1),
            Move::CloseSlash(_) => Some(super::duel::CLOSE_CONTACT_2),
            _ => None,
        };
        let tint = if let Some(contact) = danger.filter(|_| !duel.lost) {
            let near = duel.target.elapsed > contact - 0.18;
            Some((
                enemy,
                if near {
                    Color::srgb(1.0, 0.22, 0.12)
                } else if duel.target.pose == Move::CloseSlash(2) {
                    Color::srgb(0.98, 0.46, 0.40)
                } else {
                    Color::srgb(0.97, 0.69, 0.22)
                },
                if near { 2.0 } else { 1.35 },
            ))
        } else if let Some((cue, pos, remaining)) = flash {
            let (_, tint) = cue_text(cue);
            Some((pos, tint, 1.0 + (0.48 - remaining) * 2.5))
        } else {
            None
        };
        if let Some((pos, tint, scale)) = tint {
            *visible = Visibility::Inherited;
            tr.translation = pos + Vec3::Y * 0.13;
            tr.scale = Vec3::new(scale, 0.80, scale);
            if let Some(mat) = materials.get_mut(&material.0) {
                mat.base_color = tint;
            }
        } else {
            *visible = Visibility::Hidden;
        }
    }

    // Visible exact collision radii, with separate expanding pulse for each area skill.
    for (ring, mut tr, mut visible) in &mut area_rings {
        if ring.bone_weakpoint {
            if duel.bone_weakpoint_available() {
                if let Some((_, target)) = actors.iter().find(|(&a, _)| a == Actor::Target) {
                    tr.translation = target.translation + Vec3::Y * 0.058;
                    tr.rotation = target.rotation;
                    tr.scale = Vec3::ONE;
                    *visible = Visibility::Inherited;
                } else {
                    *visible = Visibility::Hidden;
                }
            } else {
                *visible = Visibility::Hidden;
            }
            continue;
        }
        if ring.q_sector {
            let action = duel.player;
            let showing = action.pose == Move::Dash
                && !action.q_moves()
                && action.elapsed < action.q_contact()
                && !duel.won
                && !duel.lost;
            *visible = if showing {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if showing {
                let radius = duel.q_reach();
                tr.translation = player + Vec3::Y * 0.045;
                tr.rotation = Quat::from_rotation_y(arena.facing.x.atan2(arena.facing.z));
                tr.scale = Vec3::new(radius, 0.70, radius);
            }
            continue;
        }
        if ring.annulus {
            let showing = duel.target.pose == Move::Nova
                && !duel.won
                && !duel.lost
                && duel.target.elapsed < super::duel::NOVA_CONTACT + 0.10;
            *visible = if showing {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if showing {
                tr.translation = enemy + Vec3::Y * 0.092;
                tr.scale = Vec3::new(super::duel::NOVA_OUTER, 0.08, super::duel::NOVA_OUTER);
            }
            continue;
        }
        let (action, active, pos, radius, contact) = if ring.enemy && duel.target.pose.is_cast() {
            (
                duel.target,
                duel.target.pose,
                arena.cast_center,
                CAST_RADIUS,
                if duel.target.pose == Move::EchoCast {
                    super::duel::ECHO_CONTACT
                } else {
                    CAST_CONTACT
                },
            )
        } else if ring.enemy {
            (
                duel.target,
                Move::AreaWindup,
                duel.bastion_anchor
                    .map_or(enemy, |[x, z]| Vec3::new(x, 0.0, z)),
                duel.enemy_area_radius(),
                ENEMY_AREA_CONTACT,
            )
        } else {
            (
                duel.player,
                Move::Heavy,
                if duel.heavy_targets_area() {
                    arena.player_cast_center
                } else {
                    player
                },
                duel.heavy_radius(),
                HEAVY_CONTACT,
            )
        };
        let t = action.elapsed;
        let alternate_e = !ring.enemy
            && matches!(
                duel.technique,
                super::duel::Technique::LunarCleave
                    | super::duel::Technique::ForwardFracture
                    | super::duel::Technique::VoidNova
                    | super::duel::Technique::SnareStar
            );
        // Alternate contact FX use the actual pre-consumption contact radius.
        // Hide the charge marker after contact rather than shrinking it when
        // a radius proc was just consumed. Old visuals retain their behavior.
        if action.pose != active
            || duel.won
            || duel.lost
            || (alternate_e && t >= contact)
            || (!ring.enemy && ring.wave && duel.snare_star())
            || (!ring.wave && t > contact + 0.10)
        {
            *visible = Visibility::Hidden;
            continue;
        }
        let fraction = if !ring.wave {
            1.0
        } else if t < contact {
            (t / contact).clamp(0.04, 0.98)
        } else {
            0.16 + 0.84 * ((t - contact) / (action.duration() - contact)).clamp(0.0, 1.0)
        };
        *visible = Visibility::Inherited;
        tr.translation = pos + Vec3::Y * if ring.wave { 0.067 } else { 0.041 };
        // Same +Z authored heading as the real frontal contact. Circular
        // markers remain unrotated, including the default Mage target seal.
        tr.rotation = if !ring.enemy && duel.heavy_arc() > -1.0 {
            Quat::from_rotation_y(arena.facing.x.atan2(arena.facing.z))
        } else {
            Quat::IDENTITY
        };
        tr.scale = Vec3::new(radius * fraction, 0.70, radius * fraction);
    }

    if let Ok((mut mark, mut visibility)) = lunge_mark.get_single_mut() {
        let cleave = duel.target.pose == Move::Cleave;
        let showing = (cleave && duel.target.elapsed < super::duel::CLEAVE_CONTACT
            || duel.target.pose == Move::Lunge && duel.target.elapsed < super::duel::LUNGE_CONTACT)
            && !duel.won
            && !duel.lost;
        *visibility = if showing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if showing {
            if let Some((_, actor)) = actors.iter().find(|(&a, _)| a == Actor::Target) {
                mark.rotation = actor.rotation;
                let (length, width) = if cleave {
                    (
                        super::duel::CLEAVE_REACH,
                        super::duel::CLEAVE_HALF_WIDTH * 2.0,
                    )
                } else {
                    (2.72, 1.08)
                };
                mark.translation =
                    enemy + actor.rotation * Vec3::Z * (length / 2.0) + Vec3::Y * 0.021;
                mark.scale = Vec3::new(width, 0.027, length);
            }
        }
    }

    let ongoing = if duel.won {
        Cue::Win
    } else if duel.lost {
        Cue::Loss
    } else if duel.posture_broken() {
        Cue::StanceBreak
    } else if duel.cue_left > 0. && matches!(duel.cue, Cue::StanceFinisher(_)) {
        duel.cue
    } else if let Some(warning) = duel.active_boss_warning() {
        warning
    } else if duel.target.pose == Move::Open {
        if duel.mini || duel.boss {
            if duel.cue == Cue::ElitePhase {
                Cue::ElitePhase
            } else {
                Cue::EliteOpen
            }
        } else if duel.shield {
            Cue::ShieldBreak
        } else if duel.mage {
            Cue::CastInterrupted
        } else if duel.elite && duel.cue == Cue::ElitePhase {
            Cue::ElitePhase
        } else if duel.elite {
            Cue::EliteOpen
        } else {
            Cue::StalkerOpen
        }
    } else if matches!(duel.target.pose, Move::CloseSlash(1))
        && duel.target.elapsed < super::duel::CLOSE_CONTACT_1
    {
        Cue::CloseWarning(1)
    } else if matches!(duel.target.pose, Move::CloseSlash(2))
        && duel.target.elapsed < super::duel::CLOSE_CONTACT_2
    {
        Cue::CloseWarning(2)
    } else if duel.target.pose == Move::Lunge && duel.target.elapsed < super::duel::LUNGE_CONTACT {
        Cue::LungeWarning
    } else if duel.target.pose == Move::Cast && duel.target.elapsed < CAST_CONTACT {
        Cue::CastWarning
    } else if duel.target.pose == Move::AreaWindup && duel.target.elapsed < ENEMY_AREA_CONTACT {
        Cue::AreaWindup
    } else if duel.target.pose == Move::Guard && duel.cue_left <= 0.0 {
        Cue::ShieldRaise
    } else if duel.target.pose == Move::Windup {
        Cue::Windup
    } else if duel.cue_left > 0.0 {
        duel.cue
    } else {
        Cue::Ready
    };
    let (mut text, mut color) = cue_text(ongoing);
    if ongoing == Cue::ShieldRaise && duel.class == super::duel::FighterClass::Archer {
        text = if duel.mini {
            "Отражающий щит · пробой Q или обход"
        } else {
            "Щит поднят · пробой Q или обход"
        }
        .into();
    }
    if duel.class == super::duel::FighterClass::Barbarian {
        if ongoing == Cue::Windup {
            text = "Замах! Блокируй у вспышки".to_owned();
        } else if let Cue::Heavy(damage) = ongoing {
            text = format!(
                "{} · −{damage}",
                if duel.rage_surge {
                    "Раскол ярости"
                } else {
                    "Раскол"
                }
            );
        }
    }
    if duel.class == super::duel::FighterClass::Mage {
        text = match ongoing {
            Cue::Arrow(shot, damage) => format!(
                "{} · -{damage} HP",
                if shot == super::duel::Shot::Normal {
                    "Искра"
                } else {
                    "Копьё молнии"
                }
            ),
            Cue::Heavy(damage) => format!("Буря пепла · -{damage} HP"),
            Cue::Windup => "Замах! Барьер или уворот".to_owned(),
            Cue::Block(damage) => format!("Барьер · −{damage} HP"),
            _ => text,
        };
    }
    if let Cue::Dash(damage) = ongoing {
        if let Some(label) = alternate_q_label(duel.q_skill) {
            text = format!("{label} · -{damage} HP");
        }
    }
    if let Cue::Heavy(damage) = ongoing {
        if let Some(label) = alternate_heavy_label(duel.technique) {
            text = format!("{label} · -{damage} HP");
        }
    }
    if duel.class == super::duel::FighterClass::Archer {
        if let Cue::Arrow(shot, damage) = ongoing {
            if let Some(label) = alternate_ranged_label(duel.weapon, shot) {
                text = format!("{label} · -{damage} HP");
            }
        }
    }
    if let Cue::Arrow(super::duel::Shot::Pierce, damage) = ongoing {
        if let Some(label) = alternate_q_label(duel.q_skill) {
            text = format!("{label} · -{damage} HP");
        }
    }
    if duel.class == super::duel::FighterClass::Archer && ongoing == Cue::Windup {
        text = "Замах! Отступи или увернись".to_owned();
    }
    if ongoing == Cue::Windup && (0.42..0.57).contains(&duel.target.elapsed) {
        text = if duel.class == super::duel::FighterClass::Barbarian {
            "Блокируй сейчас"
        } else if duel.class == super::duel::FighterClass::Archer {
            "Увернись сейчас"
        } else if duel.class == super::duel::FighterClass::Mage {
            "Барьер или уворот сейчас"
        } else {
            "Парируй сейчас"
        }
        .to_owned();
        color = Color::srgb(1.0, 0.53, 0.40);
    }
    if duel.shield && ongoing == Cue::Ready {
        text = "Дозор щитоносца".to_owned();
    }
    if duel.mage && ongoing == Cue::Ready {
        text = "Пепельная роща".to_owned();
    }
    if duel.stalker && ongoing == Cue::Ready {
        text = "Сумрачная поляна".to_owned();
    }
    if duel.stalker && ongoing == Cue::Parry {
        text = "Парирование! Преследователь открыт".to_owned();
    }
    if duel.stalker && ongoing == Cue::Win {
        text = "Победа · Преследователь повержен".to_owned();
    }
    if duel.elite {
        match ongoing {
            Cue::Ready => text = "Финальная дуэль · Элитный страж".to_owned(),
            Cue::Win => text = "Победа · Элитный страж повержен".to_owned(),
            Cue::LungeMiss => text = "Элитный страж промахнулся".to_owned(),
            Cue::CloseWarning(1) => text = "Связка стража · первый удар".to_owned(),
            Cue::CloseWarning(_) => text = "Связка стража · второй удар".to_owned(),
            _ => {}
        }
    }
    if duel.mini {
        text = match ongoing {
            Cue::Ready => duel.mini_phase_hint().to_owned(),
            Cue::Win => format!("Победа · {} повержен", duel.mini_name()),
            Cue::ElitePhase => format!("Фаза {} · {}", duel.elite_phase(), duel.mini_phase_hint()),
            Cue::EliteOpen | Cue::StalkerOpen if duel.bastion_stuck && duel.elite_phase() == 2 => {
                "Щит застрял в решётке! Контратака Q / E / F".to_owned()
            }
            Cue::EliteOpen | Cue::StalkerOpen if duel.bastion_stuck => {
                "Щит застрял! Контратака Q / E / F".to_owned()
            }
            Cue::EliteOpen | Cue::StalkerOpen => "Мини-босс открыт · контратакуй".to_owned(),
            Cue::CloseWarning(1) if duel.stalker => {
                "Охотник: первый удар · следи за вторым".to_owned()
            }
            Cue::CloseWarning(2) if duel.stalker => {
                "Охотник: второй удар · парируй или уклонись".to_owned()
            }
            Cue::LungeWarning if duel.stalker => "Охотник · выпад по линии, шагни вбок".to_owned(),
            Cue::CleaveWarning if duel.stalker => {
                "Охотник · размашистый удар, уйди поперёк".to_owned()
            }
            Cue::LungeWarning if duel.bastion_brace_armed() => {
                "Рывок к решётке · уйди с линии".to_owned()
            }
            Cue::LungeWarning if duel.shield => {
                "Щитоносец готовит рывок · вбок или точный C".to_owned()
            }
            Cue::LungeMiss if duel.shield && duel.bastion_anchor.is_some() => {
                "Щитоносец промахнулся · готовься к повторному удару".to_owned()
            }
            Cue::LungeMiss if duel.shield => "Щитоносец промахнулся · контратакуй".to_owned(),
            Cue::AreaWindup if duel.bastion_brace_armed() => {
                "Удар по решётке · выйди из круга".to_owned()
            }
            Cue::AreaWindup if duel.shield && duel.bastion_anchor.is_some() => {
                "Удар по отмеченной позиции · выйди из круга".to_owned()
            }
            Cue::AreaWindup if duel.shield => "Удар щитом · покинь опасную зону".to_owned(),
            Cue::CleaveWarning if duel.executioner() => {
                "Палач держит замах · уходи вбок".to_owned()
            }
            Cue::Windup if duel.executioner() && duel.elite_phase() >= 2 => {
                "Быстрый замах · не дай начать тяжёлую связку".to_owned()
            }
            Cue::LungeMiss if duel.executioner() => "Палач промахнулся".to_owned(),
            Cue::CloseWarning(1) if duel.obsidian_knight() && duel.elite_phase() == 3 => {
                "Рыцарь: первый удар · если рядом, следом клинок".to_owned()
            }
            Cue::Windup if duel.obsidian_knight() => {
                "Стойка рыцаря · не сбить, уклонись или защищайся".to_owned()
            }
            Cue::LungeWarning if duel.obsidian_knight() && duel.elite_phase() == 2 => {
                "Выпад · останешься рядом — второй удар".to_owned()
            }
            Cue::AreaWindup if duel.elite && !duel.chapter2 => {
                format!(
                    "Страж · круг {:.1} м, выйди за край",
                    duel.enemy_area_radius()
                )
            }
            _ => text,
        }
    }
    if duel.mini && duel.stalker && duel.target.pose == Move::Retreat && !duel.won && !duel.lost {
        text = "Охотник отступает · догони точным Q".to_owned();
    }
    if duel.hunter_reading_attack() && ongoing == Cue::CleaveWarning {
        text = "Охотник предугадал повтор · уклонись вбок".to_owned();
    }
    if duel.knight_reading_attack() && ongoing == Cue::CleaveWarning {
        text = "Рыцарь читает кувырки · дождись удара".to_owned();
    }
    if let Some(tactic) = duel.ash_eater_tactic(ongoing) {
        text = tactic.to_owned();
    }
    if matches!(ongoing, Cue::Ready | Cue::CastInterrupted) {
        if let Some(remaining) = duel.ash_interrupt_remaining() {
            text = format!("Печать сорвана · контратака {:.1} с", remaining);
        }
    }
    if duel.mini
        && duel.elite
        && !duel.chapter2
        && duel.target.pose == Move::Countered
        && !duel.posture_broken()
    {
        text = format!(
            "Стойка стража раскрыта · {:.1} с",
            (1.8 - duel.target.elapsed).max(0.0)
        );
    }
    if duel.boss {
        match ongoing {
            Cue::Ready => {
                text = match duel.elite_phase() {
                    1 => "I · Корни трона",
                    2 => "II · Чума земли",
                    _ => "III · Сердце гнили",
                }
                .to_owned()
            }
            Cue::Win => text = "Победа · Король гнили повержен".to_owned(),
            Cue::LungeWarning => text = "Король гнили готовит выпад".to_owned(),
            Cue::MeteorWarning if duel.elite_phase() == 2 => {
                text = "Чума: жёлтый → зелёный. Выйди!".to_owned()
            }
            Cue::MeteorWarning => text = "Разломы · 3 полосы · шагни поперёк".to_owned(),
            Cue::LungeMiss => text = "Король гнили промахнулся".to_owned(),
            Cue::EliteOpen if duel.king_core => text = "Сердце открыто · урон ×1,5".to_owned(),
            Cue::EliteOpen if duel.elite_phase() == 3 => {
                text = "Король открыт · без бонуса сердца".to_owned()
            }
            Cue::EliteOpen => text = "Король открыт · ответь ударом".to_owned(),
            Cue::AreaBlast if duel.target.pose == Move::Cleave => {
                text = "Тяжёлый клинок прошёл мимо".to_owned()
            }
            Cue::ElitePhase => {
                text = match duel.elite_phase() {
                    2 => "Фаза II · Чума земли",
                    3 => "Фаза III · Сердце гнили",
                    _ => "Фаза I · Корни трона",
                }
                .to_owned()
            }
            Cue::AreaWindup if duel.elite_phase() == 1 => {
                text = "Корни трона · удар по кругу. Выйди!".to_owned()
            }
            Cue::CloseWarning(1) if duel.elite_phase() == 3 => {
                text = if duel.target.elapsed < super::duel::CLOSE_CONTACT_1 {
                    "Связка 1/2 · следом тяжёлый клинок".to_owned()
                } else {
                    "Связка 1/2 · не подходи!".to_owned()
                }
            }
            Cue::CleaveWarning if duel.elite_phase() == 3 => {
                text = "Тяжёлый клинок · уходи поперёк полосы".to_owned()
            }
            Cue::AreaWindup if duel.elite_phase() >= 2 => {
                text = "Волна гнили · покинь круг или увернись".to_owned()
            }
            _ => {}
        }
    }
    if duel.queen {
        text = match ongoing {
            Cue::Ready => "Королева пепла · Цитадель".to_owned(),
            Cue::Win => "Победа · Королева пепла повержена".to_owned(),
            Cue::LungeWarning => "Королева готовит выпад".to_owned(),
            Cue::LungeMiss => "Королева промахнулась".to_owned(),
            Cue::EliteOpen => "Королева открыта · контратакуй".to_owned(),
            Cue::ElitePhase => format!("Фаза {} · королева меняет стойку", duel.elite_phase()),
            Cue::CastWarning if duel.elite_phase() >= 2 => {
                "Двойная печать · не останавливайся после первой".to_owned()
            }
            Cue::CastWarning => "Печать королевы · выйди из круга".to_owned(),
            Cue::MeteorWarning => "Лунное затмение · кольцо → ядро → кольцо".to_owned(),
            Cue::CastMiss => "Печать рассеяна".to_owned(),
            Cue::AreaBlast if duel.target.pose == Move::Nova => {
                "Кольцо рассеялось · безопасная зона".to_owned()
            }
            Cue::AreaWindup => "Волна пепла · выйди или увернись".to_owned(),
            _ => text,
        };
    } else if duel.chapter2 && !duel.mini && ongoing == Cue::Ready {
        text = "Цитадель пепла".to_owned();
    }
    if ongoing == Cue::EliteOpen {
        if let Some(remaining) = duel.melee_recovery_remaining() {
            text = format!("Уворот успешен · контратака {:.1} с", remaining);
        }
    }
    if matches!(ongoing, Cue::Ready | Cue::EliteOpen | Cue::StalkerOpen) {
        if let Some(remaining) = duel.bone_weakpoint_remaining() {
            text = format!("Слабая точка: тыл X/Q · {:.1} с", remaining);
        }
    }
    if let Some(remaining) = duel.posture_remaining() {
        text = format!("Стойка сломана · Q/E {:.1} с", remaining);
    }
    if arena.campaign && ongoing == Cue::Loss {
        text = "Поражение · забег окончен".to_owned();
    }
    if !duel.won
        && !duel.lost
        && !matches!(
            ongoing,
            Cue::StanceBreak
                | Cue::StanceFinisher(_)
                | Cue::AreaWindup
                | Cue::CleaveWarning
                | Cue::NovaWarning
                | Cue::EchoWarning
                | Cue::MeteorWarning
                | Cue::LungeWarning
                | Cue::CloseWarning(_)
                | Cue::StalkerOpen
                | Cue::EliteOpen
                | Cue::ElitePhase
                | Cue::CastWarning
                | Cue::CastInterrupted
                | Cue::CastMiss
        )
        && !matches!(
            ongoing,
            Cue::Parry
                | Cue::DodgeAvoided
                | Cue::Block(_)
                | Cue::Hurt(_)
                | Cue::ShieldBlock
                | Cue::ShieldBreak
                | Cue::ShieldRaise
        )
    {
        match duel.player.pose {
            Move::Shoot(shot)
                if shot == super::duel::Shot::Pierce
                    && duel.player.shot_wave_count(shot) > 1
                    && duel.player.elapsed < duel.player.next_shot_contact(shot) =>
            {
                if let Some(label) = alternate_q_label(duel.q_skill) {
                    text = format!(
                        "{label} · {}/{}",
                        duel.player.volley_waves + 1,
                        duel.player.shot_wave_count(shot)
                    );
                    color = GOLD;
                }
            }
            Move::Shoot(shot) if duel.player.elapsed < duel.player.shot_contact(shot) => {
                text = if duel.class == super::duel::FighterClass::Mage {
                    if shot == super::duel::Shot::Normal {
                        "Искра · подготовка"
                    } else {
                        "Копьё молнии · подготовка"
                    }
                } else if let Some(label) = alternate_ranged_label(duel.weapon, shot) {
                    label
                } else {
                    match shot {
                        super::duel::Shot::Normal => "Натяжение",
                        super::duel::Shot::Pierce => "Пробивная стрела · натяжение",
                        super::duel::Shot::Volley => "Веер стрел · натяжение",
                    }
                }
                .to_owned();
                color = GOLD;
            }
            Move::Backstep => {
                text = "Отскок".to_owned();
                color = GOLD;
            }
            Move::Light(n)
                if duel.player.elapsed < super::duel::LIGHT_CONTACT + 0.075
                    && !matches!(duel.cue, Cue::Light(hit, _) if hit == n) =>
            {
                text = format!("Удар {n}/3 · взмах");
                color = GOLD;
            }
            Move::Dash
                if duel.player.elapsed < duel.player.q_contact() && !duel.player.q_moves() =>
            {
                if let Some(label) = alternate_q_label(duel.q_skill) {
                    text = format!("{label} · сектор {:.1} м", duel.q_reach());
                    color = GOLD;
                }
            }
            Move::Heavy if duel.player.elapsed < super::duel::HEAVY_CONTACT => {
                text = format!(
                    "{} · зона {:.1} м",
                    if let Some(label) = alternate_heavy_label(duel.technique) {
                        label
                    } else if duel.class == super::duel::FighterClass::Barbarian {
                        if duel.rage_surge {
                            "Раскол ярости"
                        } else {
                            "Раскол"
                        }
                    } else if duel.class == super::duel::FighterClass::Mage {
                        "Буря пепла"
                    } else {
                        "Круговой взмах"
                    },
                    duel.heavy_radius()
                )
                .replace('.', ",");
                color = GOLD;
            }
            Move::Dodge => {
                text = "Уворот".to_owned();
                color = Color::srgb(0.46, 0.95, 0.8);
            }
            _ => {}
        }
    }
    if duel.mini
        && duel.mage
        && duel.elite_phase() >= 2
        && !duel.won
        && !duel.lost
        && matches!(
            duel.class,
            super::duel::FighterClass::Samurai | super::duel::FighterClass::Barbarian
        )
    {
        if let Some(remaining) = duel.ash_interrupt_remaining() {
            text = format!("Печать сорвана · контратака {:.1} с", remaining).replace('.', ",");
            color = GOLD;
        } else if let Some(notice) = ash_melee_readout(
            duel.target.pose,
            duel.target.elapsed,
            duel.target.elapsed < CAST_CONTACT * 0.20
                && duel.heavy_left <= 0.0
                && duel.player.free()
                && player.xz().distance(enemy.xz()) <= duel.heavy_radius(),
            duel.target.elapsed < super::duel::ECHO_CONTACT * 0.25
                && duel.player.free()
                && (duel.dash_left <= 0.0 || duel.heavy_left <= 0.0),
        ) {
            text = notice.to_owned();
            color = Color::srgb(1.0, 0.62, 0.40);
        }
    }
    if let Some(step) = duel.queen_orbit_step() {
        // Phase II ordinary survival: both center and outside are legal in
        // a ring, unlike the special phase III alignment path.
        text = queen_orbit_readout(step).to_owned();
        color = if step < 3 {
            Color::srgb(1.0, 0.62, 0.40)
        } else {
            GOLD
        };
    } else if duel.queen && duel.elite_phase() == 2 && !duel.won && !duel.lost {
        let contact = match duel.target.pose {
            Move::Cast => Some(CAST_CONTACT),
            Move::EchoCast => Some(super::duel::ECHO_CONTACT),
            _ => None,
        };
        if let Some(at) = contact.filter(|&at| duel.target.elapsed < at) {
            // The ring is already anchored in arena.cast_center at pose
            // entry. Never suggest chasing the Queen through her collision
            // body. Optional interrupt hint is only early and off cooldown;
            // it still needs a real contact before the hit.
            let early = duel.target.elapsed < at * 0.20;
            let gap = player.xz().distance(enemy.xz());
            let interrupt = if early && duel.player.free() {
                match duel.class {
                    super::duel::FighterClass::Samurai | super::duel::FighterClass::Barbarian
                        if duel.heavy_left <= 0.0 && gap <= duel.heavy_radius() =>
                    {
                        Some("E")
                    }
                    super::duel::FighterClass::Archer
                        if duel.dash_left <= 0.0
                            && gap <= duel.shot_range_for(super::duel::Shot::Pierce) =>
                    {
                        Some("Q")
                    }
                    super::duel::FighterClass::Mage
                        if duel.heavy_left <= 0.0
                            && duel.mana >= duel.mana_cost_e()
                            && (duel.heavy_targets_area() || gap <= duel.heavy_radius()) =>
                    {
                        Some("E")
                    }
                    _ => None,
                }
            } else {
                None
            };
            text = queen_seal_readout(duel.target.pose == Move::EchoCast, interrupt);
            color = Color::srgb(1.0, 0.62, 0.40);
        }
    }
    if let Some((step, aligned)) = duel.queen_alignment_step() {
        let instruction = match step {
            0 => "1/3 · центр кольца",
            1 => "2/3 · выйди из ядра",
            2 => "3/3 · вернись в центр",
            _ => "Три импульса прошли",
        };
        text = if aligned {
            format!("Созвездие · {instruction}")
        } else {
            format!("Обычный выход · {instruction}")
        };
    }
    if let Some(remaining) = duel.queen_alignment_remaining() {
        text = format!("Созвездие собрано · контратака {:.1} с", remaining);
        color = GOLD;
    }
    if !duel.won && !duel.lost {
        if let Some((landed, exits, eligible)) = duel.king_rift_progress() {
            text = king_rift_readout(landed, exits, eligible);
            // Keep the hostile warning readable even if a player skill just
            // fired. The existing actual ground stripes remain authoritative.
            color = if landed >= 3 && eligible && exits >= 2 {
                GOLD
            } else {
                Color::srgb(1.0, 0.62, 0.40)
            };
        } else if duel.king_core && duel.target.pose == Move::Open {
            // The beacon is already rendered only from actual king_core.
            // Report the remaining real window, never a fixed promise.
            let left = (super::duel::KING_CORE_WINDOW - duel.target.elapsed).max(0.0);
            text = format!("Сердце открыто! Урон ×1,5 · {:.1} с", left).replace('.', ",");
            color = GOLD;
        }
    }
    if !arena.model_ready.iter().all(|&ready| ready) {
        if !arena.model_problem {
            text = "Загрузка модели бойца…".to_owned();
        } else if !arena.started {
            text = "Учебный силуэт · модель недоступна".to_owned();
        }
    }
    let enemy_name = if duel.mini {
        duel.mini_name()
    } else if duel.queen {
        "Королева пепла"
    } else if duel.boss {
        "Король гнили"
    } else if duel.elite {
        if duel.chapter2 {
            "Обсидиановый страж"
        } else {
            "Элитный страж"
        }
    } else if duel.mage {
        "Пепельный маг"
    } else if duel.shield {
        "Щитоносец"
    } else if duel.stalker {
        STALKER_NAME
    } else {
        "Страж"
    };
    if duel.cycle > 0 && duel.cue == Cue::Ready {
        text = format!("NG+{} · {text}", duel.cycle);
    }
    let enemy_hp_max = duel.enemy_hp_max();
    let phase = if duel.elite || duel.mini {
        match duel.elite_phase() {
            3 if duel.is_king() => " · III Сердце",
            2 if duel.is_king() => " · II Чума",
            _ if duel.is_king() => " · I Корни",
            3 => " · III",
            2 => " · II",
            _ => " · I",
        }
    } else {
        ""
    };
    let clock = if duel.boss || duel.mini {
        let seconds = duel.combat_time as u32;
        format!(" · {:02}:{:02}", seconds / 60, seconds % 60)
    } else {
        String::new()
    };
    for (kind, mut label, mut tint, background) in &mut readouts {
        let value = match kind {
            Readout::Player => format!(
                "{}  {}/{}",
                duel.class.name(),
                duel.player_hp,
                duel.max_hp()
            ),
            Readout::Target => format!("{enemy_name}{phase}  {}/{}", duel.target_hp, enemy_hp_max),
            Readout::Posture => {
                if duel.posture_broken() {
                    "Стойка сломана".to_owned()
                } else {
                    format!("Стойкость {}/100", duel.posture_value())
                }
            }
            Readout::Cue => {
                tint.0 = color;
                text.clone()
            }
            Readout::EnemyLocator => {
                if let Some(mut background) = background {
                    let desired = if locator.is_empty() {
                        Color::NONE
                    } else {
                        Color::srgba(0.06, 0.045, 0.04, 0.92)
                    };
                    if background.0 != desired {
                        background.0 = desired;
                    }
                }
                locator.clone()
            }
            #[cfg(not(target_arch = "wasm32"))]
            Readout::Skill => {
                if duel.won || duel.lost {
                    if arena.campaign {
                        "Забег окончен".to_owned()
                    } else {
                        "R — начать заново".to_owned()
                    }
                } else {
                    format!("WASD Бег • X Удар • C Парирование • Space Уворот • Q Рывок • E Взмах • {:.0}/100 ВЫН", duel.stamina)
                }
            }
        };
        if label.0 != value {
            label.0 = value;
        }
    }
    let available = |cooldown: f32, cost: f32, link: Option<super::duel::Link>| {
        if duel.won || duel.lost || duel.stamina < cost {
            -1.0
        } else if cooldown > 0.0 {
            cooldown
        } else if !duel.player.free() && !link.is_some_and(|l| duel.player.can_link(l)) {
            -2.0
        } else {
            0.0
        }
    };
    let mana_available = |cd: f32, cost: f32, link| {
        if duel.class == super::duel::FighterClass::Mage && duel.mana < cost && cd <= 0.0 {
            -1.0
        } else {
            available(cd, 0.0, link)
        }
    };
    web::duel_ultimate_hud(if matches!(duel.player.pose, Move::Ultimate(_)) {
        3
    } else if duel.ultimate_used {
        1
    } else if !duel.ultimate_available {
        2
    } else if duel.ultimate_requested {
        5
    } else if duel.player.free() && !duel.won && !duel.lost {
        0
    } else {
        4
    });
    web::duel_hud(
        duel.stamina / 100.0,
        if duel.dodge_left > 0.0 && !duel.won && !duel.lost {
            duel.dodge_left
        } else if !duel.won
            && !duel.lost
            && duel.player.can_dodge()
            && duel.stamina >= duel.dodge_cost()
        {
            0.0
        } else {
            -1.0
        },
        mana_available(
            duel.dash_left,
            duel.mana_cost_q(),
            Some(super::duel::Link::Q),
        ),
        mana_available(
            duel.heavy_left,
            duel.mana_cost_e(),
            Some(super::duel::Link::E),
        ),
        duel.rage,
        if duel.won || duel.lost {
            -1.0
        } else if duel.parry_left > 0.0 {
            duel.parry_left
        } else if duel.can_cancel_parry() {
            0.0
        } else if duel.player.free()
            && (duel.class != super::duel::FighterClass::Mage || duel.mana >= duel.mana_cost_ward())
        {
            0.0
        } else {
            -1.0
        },
        duel.mana,
    );
    let mut build = duel.rune_status();
    let boss = duel.boss_status();
    if build.is_empty() {
        build = boss;
    } else if !boss.is_empty() {
        build.push_str(" · ");
        build.push_str(&boss);
    }
    let technique = duel.technique_status();
    if build.is_empty() {
        build = technique;
    } else if !technique.is_empty() {
        build.push_str(" · ");
        build.push_str(&technique);
    }
    if duel.bone_weakpoint_available() || duel.bone_weakpoint_spent() {
        if !build.is_empty() {
            build.push_str(" · ");
        }
        build.push_str(if duel.bone_weakpoint_spent() {
            "Тыл: +20 стойкости получено"
        } else {
            match duel.class {
                super::duel::FighterClass::Samurai | super::duel::FighterClass::Barbarian => {
                    "Тыл: удар/рывок +20 стойкости"
                }
                super::duel::FighterClass::Archer => "Тыл: стрела/пробой +20 стойкости",
                super::duel::FighterClass::Mage => "Тыл: искра/копьё +20 стойкости",
            }
        });
    }
    let counter = duel.counter_status();
    if !counter.is_empty() {
        if !build.is_empty() {
            build.push_str(" · ");
        }
        build.push_str(&counter);
    }
    if duel.mini || duel.boss {
        if !build.is_empty() {
            build.push_str(" · ");
        }
        let armor_text = if duel.boss_open() {
            format!(
                "ОКНО УЯЗВИМОСТИ · урон +{}%",
                duel.boss_open_percent() - 100
            )
        } else if duel.class == super::duel::FighterClass::Archer {
            "Стойка: X −65% · Q −55% · E −58% · Q ломает защиту".into()
        } else {
            let reduction = 100 - duel.boss_armor_percent();
            if reduction == 0 {
                "Стойка босса · магия проходит".to_string()
            } else {
                format!("Стойка босса · урон −{reduction}%")
            }
        };
        build.push_str(&armor_text);
    }
    let archer = duel.archer_status();
    if !archer.is_empty() {
        if !build.is_empty() {
            build.push_str(" · ");
        }
        build.push_str(&archer);
    }
    let talent = duel.talent_status();
    if !talent.is_empty() {
        if !build.is_empty() {
            build.push_str(" · ");
        }
        build.push_str(talent);
    }
    let chain = duel.class_chain_status();
    if !chain.is_empty() {
        build = if build.is_empty() {
            chain
        } else {
            format!("{chain} · {build}")
        };
    } else {
        // The confirmed-contact prompt takes precedence over the old input-link
        // counter, rather than adding a second competing mobile prompt.
        let flow = duel.flow_status();
        if !flow.is_empty() {
            if !build.is_empty() {
                build.push_str(" · ");
            }
            build.push_str(&flow);
        }
    }
    web::duel_status(
        &format!(
            "{text} · {} {} · {enemy_name} {}{phase}{clock}",
            duel.class.name(),
            duel.player_hp,
            duel.target_hp
        ),
        &build,
    );
    for (kind, mut node) in &mut bars {
        let (hp, max) = match kind {
            HealthBar::Player => (u16::from(duel.player_hp), u16::from(duel.max_hp())),
            HealthBar::Target => (duel.target_hp, enemy_hp_max),
            HealthBar::Posture => (u16::from(duel.posture_value()), 100),
        };
        let width = Val::Percent(f32::from(hp) * 100. / f32::from(max));
        if node.width != width {
            node.width = width;
        }
    }
}
