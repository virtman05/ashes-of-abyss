use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

use crate::{
    atmosphere031::Quality,
    forest031::{forest_obstacles, forest_plan, spawn_forest},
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
        app.add_systems(Startup, setup_ruins.run_if(in_ruins));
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
            ground_height(self.at.x, self.at.y) - self.sink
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
        prop(Fence, 0.0, -34.65, 4.6, 4.0, 0.58, 0.0),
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
