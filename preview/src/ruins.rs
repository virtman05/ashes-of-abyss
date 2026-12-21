use bevy::gltf::GltfAssetLabel;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::{
    mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology,
};

use crate::{
    atmosphere031::Quality,
    forest031::{cull_cover, forest_obstacles, forest_plan, spawn_forest},
    level::{LevelGeometry, Obstacle, Surface},
    terrain031::{spawn_terrain, terrain_height},
};

pub const SPAWN_XZ: Vec2 = Vec2::new(0.0, 34.0);
pub const TRAINING_LINE_XZ: Vec2 = Vec2::new(-8.0, 15.0);
const BRIDGE: Vec2 = Vec2::new(-2.9, -19.9);
const BRIDGE_DECK_Y: f32 = -0.035;
pub const CAMP: Vec2 = Vec2::new(-3.9, 29.0);
const HOLD: Vec2 = Vec2::new(13.2, -26.0);

pub struct RuinsPlugin;
impl Plugin for RuinsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ruins.run_if(in_ruins))
            .add_systems(Update, cull_cover.run_if(in_ruins));
    }
}

fn in_ruins(level: Res<LevelGeometry>) -> bool {
    !level.portal
}

/// The same height function drives the walking/arrow floor and terrain mesh.
/// Camp, approach road and training lane are nearly flat; off-road rises stay gradual.
pub fn ground_height(x: f32, z: f32) -> f32 {
    let terrain = terrain_height(x, z);
    if (x - BRIDGE.x).abs() <= 2.65 && (z - BRIDGE.y).abs() <= 3.05 {
        terrain.max(BRIDGE_DECK_Y)
    } else {
        terrain
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rock,
    Wall,
    Arch,
    Pillar,
    Fence,
    Cart,
    Barrel,
    Fire,
    Crate,
    Bridge,
    CampLogs,
    Shelter,
    Pack,
    Chest,
}
impl Kind {
    fn asset(self) -> &'static str {
        match self {
            Self::Rock => "rock.glb",
            Self::Wall => "wall.glb",
            Self::Arch => "arch.glb",
            Self::Pillar => "pillar.glb",
            Self::Fence => "fence.glb",
            Self::Cart => "cart.glb",
            Self::Barrel => "barrel.glb",
            Self::Fire => "fire.glb",
            Self::Crate => "crate.glb",
            Self::Bridge => "bridge.glb",
            Self::CampLogs => "camp-logs.glb",
            Self::Shelter => "lean_to.glb",
            Self::Pack => "pack.glb",
            Self::Chest => "chest.glb",
        }
    }

    fn obstacle_ratio(self) -> Option<(Vec3, Surface)> {
        let v = match self {
            Self::Rock => (Vec3::new(0.76, 0.78, 0.76), Surface::Stone),
            Self::Wall | Self::Pillar => (Vec3::new(0.94, 0.88, 0.86), Surface::Stone),
            Self::Fence => (Vec3::new(0.98, 0.85, 0.73), Surface::Wood),
            Self::Cart => (Vec3::new(0.83, 0.73, 0.89), Surface::Wood),
            Self::Barrel | Self::Crate | Self::Chest => (Vec3::splat(0.9), Surface::Wood),
            // Arches have openings. The adjacent stone walls and gate use explicit colliders.
            Self::Arch
            | Self::Fire
            | Self::Bridge
            | Self::CampLogs
            | Self::Pack
            | Self::Shelter => return None,
        };
        Some(v)
    }
}

#[derive(Clone, Copy)]
struct Prop {
    kind: Kind,
    at: Vec2,
    scale: Vec3,
    yaw: f32,
    sink: f32,
}
impl Prop {
    fn position(self) -> Vec3 {
        let y = if self.kind == Kind::Bridge {
            BRIDGE_DECK_Y - self.scale.y
        } else {
            // The broad contact area of a crate, cart or ruin must meet the
            // ground on a slope. Upright props remain upright; their bases
            // embed instead of floating above the downhill side.
            let rotation = Mat2::from_angle(-self.yaw);
            [
                Vec2::ZERO,
                Vec2::new(-0.4, -0.4),
                Vec2::new(-0.4, 0.4),
                Vec2::new(0.4, -0.4),
                Vec2::new(0.4, 0.4),
            ]
            .into_iter()
            .map(|corner| {
                let p = self.at + rotation * (corner * Vec2::new(self.scale.x, self.scale.z));
                ground_height(p.x, p.y)
            })
            .fold(f32::INFINITY, f32::min)
                - self.sink
        };
        Vec3::new(self.at.x, y, self.at.y)
    }

    fn collider(self) -> Option<Obstacle> {
        let (ratio, surface) = self.kind.obstacle_ratio()?;
        let half = self.scale * ratio * 0.5;
        let (s, c) = self.yaw.sin_cos();
        let half = Vec3::new(
            c.abs() * half.x + s.abs() * half.z,
            half.y,
            s.abs() * half.x + c.abs() * half.z,
        );
        Some(Obstacle {
            center: self.position() + Vec3::Y * half.y,
            half,
            surface,
        })
    }
}

fn prop(kind: Kind, x: f32, z: f32, sx: f32, sy: f32, sz: f32, yaw: f32) -> Prop {
    Prop {
        kind,
        at: Vec2::new(x, z),
        scale: Vec3::new(sx, sy, sz),
        yaw,
        sink: 0.02,
    }
}

fn placements() -> Vec<Prop> {
    use Kind::*;
    vec![
        prop(CampLogs, CAMP.x, CAMP.y, 1.70, 0.62, 1.61, 0.92),
        prop(Shelter, -6.3, 26.65, 3.35, 1.69, 2.85, 0.67),
        prop(Pack, -5.35, 28.38, 0.94, 0.53, 0.54, 0.19),
        prop(Chest, -5.35, 26.68, 0.93, 0.67, 0.70, 0.65),
        prop(Rock, -2.94, 29.5, 0.64, 0.19, 0.48, 0.42),
        prop(Rock, -3.69, 30.0, 0.55, 0.30, 0.47, 0.14),
        prop(Rock, -4.67, 29.75, 0.52, 0.22, 0.39, 1.84),
        prop(Rock, -5.08, 29.0, 1.42, 0.75, 1.05, 0.20),
        prop(Rock, -4.92, 30.7, 0.80, 0.38, 0.60, 0.60),
        prop(Crate, -2.05, 29.0, 0.68, 0.62, 0.68, -0.37),
        prop(Barrel, -3.08, 27.1, 0.70, 0.87, 0.70, 0.52),
        prop(Crate, -4.6, 27.3, 0.69, 0.57, 0.66, 0.32),
        prop(Cart, 4.65, 20.1, 2.60, 1.96, 3.00, -0.27),
        prop(Barrel, 3.8, 22.05, 0.74, 0.9, 0.70, 0.5),
        prop(Crate, 4.55, 22.32, 1.0, 0.52, 0.76, 0.90),
        prop(Fence, -11.9, 16.0, 3.55, 0.76, 0.34, 0.30),
        prop(Fence, -13.1, 12.60, 3.30, 0.88, 0.33, 1.52),
        prop(Rock, -12.66, -3.65, 1.32, 1.93, 0.91, 0.22),
        prop(Fence, -3.62, -11.65, 2.65, 1.26, 0.42, -0.14),
        prop(Rock, -14.1, 7.3, 3.40, 1.62, 2.20, -0.09),
        prop(Rock, -15.5, -0.8, 2.23, 1.85, 2.15, 0.90),
        prop(Pillar, 5.0, 12.2, 1.25, 2.44, 1.15, 0.31),
        prop(Pillar, 6.50, 10.35, 1.28, 1.15, 1.06, -0.38),
        prop(Wall, 7.85, 8.0, 4.1, 2.02, 0.85, 0.13),
        prop(Wall, 13.55, 0.9, 4.9, 2.6, 0.91, 1.56),
        prop(Wall, 13.55, -4.8, 4.7, 1.8, 0.96, 1.57),
        prop(Pillar, 13.4, -7.65, 1.35, 3.8, 1.34, 0.14),
        prop(Arch, 10.0, -9.0, 5.12, 4.2, 1.12, 0.04),
        prop(Wall, 13.3, -9.05, 2.45, 2.42, 0.85, 0.04),
        prop(Rock, -8.7, -15.9, 3.1, 1.35, 2.4, -0.28),
        prop(Bridge, -2.9, -19.9, 5.30, 0.56, 6.10, 0.0),
        prop(Wall, -6.17, -17.45, 2.94, 0.73, 0.52, 1.60),
        prop(Wall, 0.36, -22.45, 2.9, 0.68, 0.50, 1.57),
        prop(Arch, -13.85, -22.2, 6.8, 7.6, 2.10, 0.24),
        prop(Wall, -17.30, -24.0, 6.53, 5.28, 1.75, 1.56),
        prop(Wall, -12.8, -29.8, 8.50, 4.85, 1.40, -0.19),
        prop(Pillar, -17.1, -28.35, 1.65, 5.3, 1.6, 0.78),
        prop(Pillar, -8.8, -27.8, 1.50, 3.72, 1.55, 0.18),
        prop(Fire, HOLD.x, HOLD.y, 1.24, 1.20, 1.15, -0.10),
        prop(Crate, 12.6, -23.7, 1.20, 0.79, 0.91, 0.23),
        prop(Barrel, 14.8, -24.47, 0.74, 0.9, 0.7, 0.87),
        prop(Fence, 16.15, -25.6, 3.57, 1.05, 0.42, 1.56),
        prop(Wall, 9.05, -30.4, 5.2, 3.2, 1.1, -0.24),
        prop(Wall, -6.6, -33.0, 6.5, 4.12, 1.03, 0.19),
        prop(Wall, 6.65, -33.0, 5.92, 3.36, 1.15, -0.19),
        prop(Arch, 0.0, -34.42, 7.86, 6.65, 1.88, 0.0),
        // Grounded steps and low-sided bridge abutments; its walkable top stays unchanged.
        prop(Rock, -5.95, -19.0, 1.7, 0.95, 1.65, 0.42),
        prop(Rock, 0.37, -20.4, 1.65, 0.88, 1.57, -0.23),
        prop(Rock, -6.0, -22.95, 2.1, 0.84, 1.45, 0.21),
        // The eastern ford and the zigzag overlook are separate from the main bridge.
        prop(Rock, 6.22, -17.9, 2.65, 2.28, 1.9, -0.42),
        prop(Rock, 12.21, -19.05, 2.12, 1.75, 2.67, 0.19),
        prop(Rock, 11.35, -12.8, 1.64, 1.27, 1.27, 0.31),
        prop(Rock, 17.65, -13.1, 4.62, 2.66, 4.20, -0.31),
        prop(Rock, 5.45, -12.0, 2.68, 2.31, 2.21, 0.62),
        // Ruined tower: a broken silhouette, a hollow accessible court,
        // and a side exit rather than a solid building placeholder.
        prop(Wall, -16.9, -21.2, 4.1, 6.35, 1.56, 1.46),
        prop(Wall, -12.3, -26.9, 6.3, 5.02, 1.41, 0.19),
        prop(Wall, -18.4, -27.75, 4.9, 3.42, 1.15, 0.43),
        prop(Pillar, -11.15, -23.2, 1.47, 5.51, 1.29, -0.19),
        prop(Pillar, -17.85, -22.0, 1.47, 6.02, 1.29, 0.06),
        prop(Rock, -17.65, -20.03, 1.45, 0.65, 1.28, 0.62),
        prop(Crate, -14.1, -25.6, 0.55, 0.48, 0.54, 0.50),
        prop(Chest, -15.0, -25.6, 0.95, 0.67, 0.69, -0.15),
        prop(Rock, -10.0, -22.8, 2.42, 1.45, 1.75, -0.68),
        // Dismantled watch camp: approaches from west and the ford to the north.
        prop(Shelter, 15.55, -28.15, 3.35, 2.1, 2.6, -0.83),
        prop(Shelter, 18.1, -24.0, 3.1, 1.88, 3.15, 0.32),
        prop(Fence, 16.9, -29.45, 3.8, 1.8, 0.54, 0.20),
        prop(Fence, 17.85, -20.95, 4.7, 1.7, 0.65, -0.32),
        prop(Barrel, 14.15, -27.46, 0.86, 1.13, 0.85, -0.28),
        prop(Crate, 11.76, -26.96, 1.37, 1.07, 0.93, 0.22),
        prop(Pack, 15.0, -25.65, 0.88, 0.53, 0.67, 0.12),
        prop(Crate, 17.3, -26.05, 0.78, 0.75, 0.81, -0.62),
        // Sheltered arch approach and an inhabited, then abandoned, gate court.
        prop(Wall, -7.65, -36.1, 5.65, 3.3, 1.3, 0.17),
        prop(Wall, 7.72, -36.85, 6.4, 4.02, 1.65, -0.09),
        prop(Pillar, -4.4, -30.4, 1.04, 2.65, 1.04, 0.17),
        prop(Pillar, 4.46, -31.4, 1.24, 1.83, 1.18, -0.14),
        prop(Rock, -4.8, -31.55, 1.32, 0.64, 1.26, 0.87),
        prop(Rock, 7.62, -31.82, 2.12, 0.90, 1.72, -0.19),
        prop(Crate, 3.15, -33.2, 0.78, 0.63, 0.56, 0.49),
        // Fallen ruins and outcrops break up the road's view without closing it.
        prop(Arch, 4.65, -4.30, 4.75, 3.82, 1.15, 0.46),
        prop(Wall, 1.98, 0.01, 2.83, 1.75, 0.78, 0.32),
        prop(Wall, 6.1, 1.2, 2.16, 1.38, 0.75, -0.15),
        prop(Rock, 6.48, 16.7, 2.76, 1.54, 1.78, 0.29),
        prop(Rock, 13.95, 18.27, 3.26, 1.93, 2.93, 0.20),
        prop(Rock, -11.1, 22.2, 3.22, 1.58, 2.6, -0.33),
        prop(Pillar, -4.5, -35.6, 1.35, 5.20, 1.31, 0.20),
        prop(Pillar, 4.5, -35.6, 1.35, 5.20, 1.31, 0.05),
    ]
}

fn arch_obstacles(p: Prop) -> [Obstacle; 3] {
    let (sin, cos) = p.yaw.sin_cos();
    let rotation = Quat::from_rotation_y(p.yaw);
    let at = p.position();
    [
        (Vec3::new(-0.385, 0.36, 0.), Vec3::new(0.113, 0.36, 0.42)),
        (Vec3::new(0.385, 0.36, 0.), Vec3::new(0.113, 0.36, 0.42)),
        (Vec3::new(0., 0.875, 0.), Vec3::new(0.46, 0.125, 0.32)),
    ]
    .map(|(center, half)| {
        let h = half * p.scale;
        Obstacle {
            center: at + rotation * (center * p.scale),
            half: Vec3::new(
                cos.abs() * h.x + sin.abs() * h.z,
                h.y,
                sin.abs() * h.x + cos.abs() * h.z,
            ),
            surface: Surface::Stone,
        }
    })
}

fn prop_obstacles() -> Vec<Obstacle> {
    let mut obstacles = Vec::new();
    for p in placements()
        .into_iter()
        .filter(|p| p.at.x.abs() < 31.0 && p.at.y.abs() < 41.0)
    {
        if p.kind == Kind::Arch {
            obstacles.extend(arch_obstacles(p));
        } else {
            obstacles.extend(p.collider());
        }
    }
    for b in landmark_blocks().into_iter().filter(|b| b.solid) {
        let half = b.size * 0.5;
        obstacles.push(Obstacle {
            center: b.center,
            half,
            surface: if b.material == 0 {
                Surface::Stone
            } else {
                Surface::Wood
            },
        });
    }
    obstacles
}

pub fn build_geometry() -> LevelGeometry {
    let mut obstacles = prop_obstacles();
    let plan = forest_plan(&obstacles);
    obstacles.extend(forest_obstacles(&plan));
    LevelGeometry {
        portal: false,
        half_size: Vec2::new(30.0, 40.0),
        floor: ground_height,
        obstacles,
    }
}

fn setup_ruins(
    mut commands: Commands,
    assets: Res<AssetServer>,
    quality: Res<Quality>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    spawn_terrain(&mut commands, &assets, &mut meshes, &mut materials);
    spawn_landmarks(&mut commands, &mut meshes, &mut materials);
    for item in placements() {
        let path = format!("models/environment/{}", item.kind.asset());
        commands.spawn((
            Name::new(item.kind.asset()),
            SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_translation(item.position())
                .with_scale(item.scale)
                .with_rotation(Quat::from_rotation_y(item.yaw)),
        ));
    }
    spawn_forest(
        &mut commands,
        &assets,
        &forest_plan(&prop_obstacles()),
        quality.0,
    );
}

// The set pieces use the exact same boxes for collision and rendering.
// Only cover, the closed gate and above-ground structural parts are solid.
#[derive(Clone, Copy)]
struct LandmarkBlock {
    center: Vec3,
    size: Vec3,
    material: usize,
    solid: bool,
}
fn landmark_blocks() -> Vec<LandmarkBlock> {
    let mut blocks = Vec::new();
    let mut add = |x: f32, z: f32, y: f32, w: f32, h: f32, d: f32, material, solid| {
        let base = ground_height(x, z);
        blocks.push(LandmarkBlock {
            center: Vec3::new(x, base + y + h * 0.5, z),
            size: Vec3::new(w, h, d),
            material,
            solid,
        });
    };
    // Weathered paving remnants and the shallow approach to the enclosed court.
    for row in 0..5 {
        for col in 0..8 {
            if (row * 5 + col * 3) % 11 < 3 {
                continue;
            }
            let x = -2.05 + col as f32 * 0.59 + (row % 2) as f32 * 0.10;
            let z = -31.0 - row as f32 * 0.58;
            let w = 0.41 + ((row + col * 3) % 4) as f32 * 0.033;
            let gray = 0.045 + ((row * 2 + col) % 3) as f32 * 0.013;
            add(
                x,
                z,
                -0.037,
                w,
                gray,
                0.38,
                if (row + col) % 5 == 0 { 4 } else { 0 },
                false,
            );
        }
    }
    // Leaves gaps in the woods but not through the locked doors.
    for plank in 0..12 {
        let x = (plank as f32 - 5.5) * 0.38;
        let h = 3.93 + (1.0 - (x.abs() / 2.25).powi(2)) * 0.40;
        add(x, -34.75, -0.16, 0.376, h, 0.32, 1, false);
    }
    add(0.0, -34.83, -0.19, 4.56, 3.96, 0.21, 1, true);
    for y in [0.62, 2.12, 3.52] {
        add(0.0, -34.53, y, 4.58, 0.13, 0.15, 2, false);
    }
    add(0., -34.52, 1.55, 0.23, 0.52, 0.21, 2, false);
    for side in [-1., 1.] {
        let xt = -12.2 + side * 0.95;
        add(xt, -24.0, -0.07, 0.70, 0.51, 1.06, 0, true);
        add(-14.35 + side * 1.54, -24.1, 3.14, 0.10, 0.9, 0.13, 2, false);
        add(
            -14.35 + side * 1.54,
            -24.01,
            2.27,
            0.78,
            1.56,
            0.04,
            3,
            false,
        );
        add(side * 3.7, -33.1, 2.94, 0.11, 0.76, 0.11, 2, false);
        add(side * 3.7, -33.02, 2.28, 0.70, 1.38, 0.039, 3, false);
    }
    // Camp barricades and a low rack. They are actual arrow/movement cover.
    for i in 0..8 {
        if i == 3 || i == 6 {
            continue;
        }
        let x = 12.42 + i as f32 * 0.36;
        add(
            x,
            -29.85,
            -0.05,
            0.34,
            1.1 + (i % 3) as f32 * 0.14,
            0.33,
            1,
            true,
        );
    }
    add(13.65, -29.86, 0.27, 2.70, 0.18, 0.42, 1, true);
    for x in [15.10, 16.14] {
        add(x, -24.25, -0.06, 0.13, 1.31, 0.19, 1, true);
    }
    add(15.62, -24.25, 1.04, 1.23, 0.12, 0.17, 1, true);
    // Wreck debris is visual only: the existing cart body supplies collision.
    for (x, z, w, d) in [
        (3.11, 19.24, 0.21, 0.96),
        (3.28, 19.83, 0.76, 0.17),
        (4.72, 18.65, 0.21, 0.52),
        (5.79, 19.18, 0.89, 0.16),
    ] {
        add(x, z, -0.035, w, 0.10, d, 1, false);
    }
    // Fragments of a broken blade and a battered red shield left by the rack.
    add(15.56, -23.76, 0.04, 0.66, 0.06, 0.12, 2, false);
    add(15.01, -23.81, 0.03, 0.24, 0.09, 0.15, 5, false);
    for row in 0..5 {
        let w = [0.24, 0.43, 0.53, 0.51, 0.39][row];
        add(
            15.45,
            -24.10,
            0.12 + row as f32 * 0.09,
            w,
            0.089,
            0.09,
            3,
            false,
        );
    }
    add(15.45, -24.04, 0.34, 0.11, 0.12, 0.08, 2, false);
    // Altered, non-religious boundary stones with a dim silver inlay.
    for (x, z) in [(7.6, 13.4), (7.13, -13.), (-8.8, -28.25)] {
        add(x, z, -0.06, 0.53, 0.78, 0.38, 0, true);
        add(x, z + 0.20, 0.27, 0.20, 0.021, 0.027, 5, false);
        add(x, z + 0.20, 0.17, 0.027, 0.23, 0.027, 5, false);
    }
    blocks
}

fn spawn_landmarks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let palette = [
        Color::srgb(0.30, 0.30, 0.32),
        Color::srgb(0.18, 0.125, 0.093),
        Color::srgb(0.24, 0.25, 0.257),
        Color::srgb(0.37, 0.18, 0.14),
        Color::srgb(0.22, 0.27, 0.20),
        Color::srgb(0.48, 0.53, 0.53),
    ]
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.91,
            ..default()
        })
    });
    let blocks = landmark_blocks();
    for region in 0..3 {
        for (mat, material) in palette.iter().enumerate() {
            let group = blocks.iter().filter(|p| {
                p.material == mat
                    && if region == 0 {
                        p.center.z < -30.0
                    } else if region == 1 {
                        p.center.z >= -30.0 && p.center.z < -20.0
                    } else {
                        p.center.z >= -20.0
                    }
            });
            let mut positions = Vec::new();
            let mut normals = Vec::new();
            let mut indices = Vec::new();
            for p in group {
                for (n, u, v) in [
                    (Vec3::X, Vec3::Y, Vec3::Z),
                    (Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z),
                    (Vec3::Y, Vec3::Z, Vec3::X),
                    (Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X),
                    (Vec3::Z, Vec3::X, Vec3::Y),
                    (Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y),
                ] {
                    let begin = positions.len() as u32;
                    for k in [-u - v, u - v, u + v, -u + v] {
                        positions.push((p.center + (n + k) * p.size * 0.5).to_array());
                        normals.push(n.to_array());
                    }
                    indices.extend([begin, begin + 1, begin + 2, begin, begin + 2, begin + 3]);
                }
            }
            if positions.is_empty() {
                continue;
            }
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(indices));
            let mut e = commands.spawn((
                Name::new("Эльдрайн · кладка и следы королевства"),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
            ));
            if mat >= 2 {
                e.insert(NotShadowCaster);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    fn route(g: &LevelGeometry, from: Vec2, to: Vec2, allow: impl Fn(Vec2) -> bool) -> bool {
        let grid = |p: Vec2| ((p.x * 2.0) as i32, (p.y * 2.0) as i32);
        let mut seen = HashSet::new();
        let mut queued = VecDeque::new();
        queued.push_back(grid(from));
        seen.insert(grid(from));
        while let Some((x, z)) = queued.pop_front() {
            if (x, z) == grid(to) {
                return true;
            }
            let p = Vec2::new(x as f32 * 0.5, z as f32 * 0.5);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let key = (x + dx, z + dz);
                let d = Vec2::new(dx as f32 * 0.5, dz as f32 * 0.5);
                let end = p + d;
                if allow(end)
                    && !seen.contains(&key)
                    && g.slide(p, d, 0.34).distance_squared(end) < 0.00001
                {
                    seen.insert(key);
                    queued.push_back(key);
                }
            }
        }
        false
    }

    #[test]
    fn both_gate_approaches_are_walkable_and_separate_at_the_valley() {
        let g = build_geometry();
        let court = Vec2::new(0.0, -32.0);
        let west = |p: Vec2| p.y > -17.5 || p.y < -23.0 || (-4.65..-1.10).contains(&p.x);
        let east = |p: Vec2| p.y > -17.5 || p.y < -23.0 || (6.45..17.75).contains(&p.x);
        assert!(route(&g, SPAWN_XZ, court, west), "old bridge route");
        assert!(route(&g, SPAWN_XZ, court, east), "east ford route");
        let p = Vec3::new(court.x, g.ground(court) + 1.58, court.y);
        assert!(
            matches!(
                g.cast(p, p + Vec3::NEG_Z * 6., 0.),
                Some((_, Surface::Wood))
            ),
            "arrows stop at closed gate"
        );
        let stop = g.slide(court, Vec2::NEG_Y * 5., 0.34);
        assert!(stop.y > -34.6, "closed gate blocks walking: {stop:?}");
        assert!(g.visible_distance(p, Vec3::NEG_Z, 5., 0.18) < 3.2);
    }

    #[test]
    fn landmarks_and_range_remain_reachable() {
        let g = build_geometry();
        let eye = Vec3::new(
            TRAINING_LINE_XZ.x,
            g.ground(TRAINING_LINE_XZ) + 1.58,
            TRAINING_LINE_XZ.y,
        );
        assert!(route(&g, SPAWN_XZ, TRAINING_LINE_XZ, |_| true));
        for z in [10., 5., -5., -15.] {
            assert!(g
                .cast(
                    eye,
                    Vec3::new(-8., g.ground(Vec2::new(-8., z)) + 1.45, z),
                    0.
                )
                .is_none());
        }
        assert!(
            route(&g, SPAWN_XZ, Vec2::new(13.0, -25.5), |_| true),
            "camp access"
        );
        assert!(
            route(&g, SPAWN_XZ, Vec2::new(-14.0, -24.5), |_| true),
            "tower access"
        );
        for prop in placements() {
            assert!(
                prop.position().y <= ground_height(prop.at.x, prop.at.y) + 0.001
                    || prop.kind == Kind::Bridge
            );
        }
    }
}
