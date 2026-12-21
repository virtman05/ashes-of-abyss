use std::f32::consts::TAU;

use bevy::gltf::GltfAssetLabel;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::scene::SceneInstanceReady;

use crate::{
    level::{Obstacle, Surface},
    ruins::ground_height,
    terrain031::trail_distance,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flora {
    Spruce,
    WildPine,
    SweptPine,
    BroadOak,
    CrookedOak,
    Snag,
    Log,
    Stump,
    Fern,
    Shrub,
    Sedge,
    Grass,
    Mushrooms,
    Pebble,
}

impl Flora {
    fn asset(self) -> &'static str {
        match self {
            Self::Spruce => "models/forest/spruce.glb",
            Self::WildPine => "models/forest/pine_wild.glb",
            Self::SweptPine => "models/forest/pine_swept.glb",
            Self::BroadOak => "models/forest/oak_broad.glb",
            Self::CrookedOak => "models/forest/twisted.glb",
            Self::Snag => "models/forest/snag.glb",
            Self::Log => "models/forest/log.glb",
            Self::Stump => "models/forest/stump.glb",
            Self::Fern => "models/forest/fern.glb",
            Self::Shrub => "models/forest/shrub.glb",
            Self::Sedge => "models/forest/sedge.glb",
            Self::Grass => "models/forest/thatch.glb",
            Self::Mushrooms => "models/forest/mushroom.glb",
            Self::Pebble => "models/forest/pebble.glb",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Placement {
    kind: Flora,
    location: Vec2,
    scale: Vec3,
    yaw: f32,
    lean: Vec2,
    /// Ground cover and visual-only distant silhouettes may vary by preset.
    quality: u8,
    /// Horizontal half-extents in world meters before the item's yaw rotation;
    /// only solid trunks, substantial logs and stumps are included.
    solid: Option<Vec3>,
}

impl Placement {
    fn position(self) -> Vec3 {
        Vec3::new(
            self.location.x,
            ground_height(self.location.x, self.location.y) - 0.045,
            self.location.y,
        )
    }

    fn obstacle(self) -> Option<Obstacle> {
        let local = self.solid?;
        let (s, c) = self.yaw.sin_cos();
        let half = Vec3::new(
            c.abs() * local.x + s.abs() * local.z,
            local.y,
            s.abs() * local.x + c.abs() * local.z,
        );
        Some(Obstacle {
            center: self.position() + Vec3::Y * half.y,
            half,
            surface: Surface::Wood,
        })
    }

    fn replaces_shadow(self, quality: u8) -> bool {
        // Keep only nearby substantial trunks/crowns in the expensive shadow pass.
        // Undergrowth, distant silhouettes and a subset of dense groves are omitted.
        let near_road = trail_distance(self.location.x, self.location.y) < 11.0
            && self.location.y > -31.0
            && self.location.y < 39.0;
        self.solid.is_some()
            && near_road
            && (quality > 0 || self.location.y > 19.0)
            && self.scale.y > 2.0
    }
}

fn noise(seed: u32) -> f32 {
    let n = seed ^ (seed >> 16);
    let n = n.wrapping_mul(0x7feb_352d);
    let n = n ^ (n >> 15);
    let n = n.wrapping_mul(0x846c_a68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

fn polar(seed: u32, radius: Vec2) -> Vec2 {
    let angle = noise(seed) * TAU;
    let r = noise(seed + 11).sqrt();
    Vec2::new(angle.cos(), angle.sin()) * radius * r
}

fn in_battle_lane(p: Vec2, border: f32) -> bool {
    (-16.4 - border..1.45 + border).contains(&p.x) && (-16.6 - border..18.5 + border).contains(&p.y)
}

fn reserved_plaza(p: Vec2, border: f32) -> bool {
    let b = Vec2::new(-2.9, -19.9);
    (p.x - b.x).abs() < 3.8 + border && (p.y - b.y).abs() < 4.4 + border
        || p.x.abs() < 8.0 + border && p.y < -29.0 && p.y > -37.5 - border
        || p.distance(Vec2::new(-3.9, 29.0)) < 4.6 + border
        || p.distance(Vec2::new(0.0, 34.0)) < 3.8 + border
        || p.distance(Vec2::new(13.2, -26.0)) < 3.6 + border
        || p.distance(Vec2::new(-13.85, -22.2)) < 3.5 + border
}

fn clear_of_structure(at: Vec2, padding: f32, base_obstacles: &[Obstacle]) -> bool {
    base_obstacles.iter().all(|o| {
        let relative = (at - Vec2::new(o.center.x, o.center.z)).abs();
        let half = Vec2::new(o.half.x, o.half.z) + Vec2::splat(padding);
        !relative.cmplt(half).all()
    })
}

fn tree(kind: Flora, location: Vec2, h: f32, yaw: f32, seed: u32, distant: bool) -> Placement {
    let widen = 0.86 + noise(seed + 29) * 0.25;
    // Per-tree uniform height with preserved source proportions and a slight width variation.
    let scale = Vec3::new(h * widen, h, h * (0.90 + noise(seed + 4) * 0.19));
    let radius = h * match kind {
        Flora::Spruce => 0.039,
        Flora::WildPine | Flora::SweptPine => 0.046,
        Flora::CrookedOak => 0.07,
        Flora::BroadOak => 0.047,
        Flora::Snag => 0.059,
        _ => 0.042,
    };
    Placement {
        kind,
        location,
        scale,
        yaw,
        lean: polar(seed + 79, Vec2::splat(0.049)),
        quality: if distant && noise(seed + 599) > 0.68 {
            1
        } else {
            0
        },
        solid: (!distant).then_some(Vec3::new(radius, 1.65, radius * 0.95)),
    }
}

fn ground_prop(kind: Flora, location: Vec2, h: f32, yaw: f32, quality: u8) -> Placement {
    let solid = match kind {
        Flora::Log => Some(Vec3::new(1.79 * h, h * 0.43, h * 0.53)),
        Flora::Stump if h > 0.42 => Some(Vec3::new(h * 0.69, h * 0.43, h * 0.62)),
        _ => None,
    };
    Placement {
        kind,
        location,
        scale: Vec3::splat(h),
        yaw,
        lean: Vec2::ZERO,
        quality,
        solid,
    }
}

/// One deterministic plan for rendering, camera collision, and movement.
/// Supply only base architecture/prop obstacles, not previously returned trees.
pub fn forest_plan(base_obstacles: &[Obstacle]) -> Vec<Placement> {
    use Flora::*;
    let mut plan = Vec::with_capacity(245);
    // Hand-composed foreground silhouettes frame the camp from the starting camera.
    // Less expensive trees supply depth behind this asymmetric pair.
    for (i, (kind, x, z, h, yaw)) in [
        (CrookedOak, 5.65, 29.6, 8.3, -0.73),
        (SweptPine, 8.4, 33.2, 10.9, 0.87),
        (BroadOak, -9.0, 31.7, 8.2, 0.63),
        (Snag, 7.8, 24.7, 7.4, -0.6),
        (CrookedOak, 5.8, 17.2, 7.3, 0.47),
        (SweptPine, -17.9, 14.8, 11.6, 1.18),
        (Snag, -7.5, -17.2, 7.9, -0.8),
        (BroadOak, 3.2, -15.1, 7.8, 3.5),
        (CrookedOak, 7.1, -22.9, 7.5, -0.16),
        (Snag, -6.5, -30.4, 8.1, 2.9),
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec2::new(x, z);
        if trail_distance(x, z) > 2.65
            && !in_battle_lane(at, 0.45)
            && !reserved_plaza(at, 0.25)
            && clear_of_structure(at, 0.95, base_obstacles)
        {
            plan.push(tree(kind, at, h, yaw, i as u32 + 13, false));
        }
    }

    // groves, rather than a grid: elliptical patches with breathing space between crowns
    let groves = [
        (-13.6, 34.4, 10.3, 10.6, 12),
        (14.0, 31.6, 12.1, 10.5, 15),
        (-21.0, 15.0, 9.6, 11.3, 12),
        (18.9, 15.3, 11.4, 14.4, 15),
        (-23.0, -2.0, 10.1, 11.1, 13),
        (23.0, -4.7, 8.1, 14.5, 12),
        (-20.7, -21.2, 11.4, 10.7, 12),
        (23.7, -26.7, 9.0, 12.3, 14),
        (-31.0, -37.8, 12.3, 11.6, 12),
        (20.6, -42.1, 26.0, 8.2, 16),
        (31.7, 2.4, 10.5, 35.8, 15),
        (-34.8, 1.4, 8.6, 37.5, 15),
    ];
    for (i, (x, z, rx, rz, trials)) in groves.into_iter().enumerate() {
        for j in 0..trials {
            let seed = 1201 + i as u32 * 2999 + j as u32 * 103;
            let at = Vec2::new(x, z) + polar(seed, Vec2::new(rx, rz));
            let distant = at.x.abs() >= 30.0 || at.y.abs() >= 40.0;
            if trail_distance(at.x, at.y) < 3.45
                || in_battle_lane(at, 1.75)
                || reserved_plaza(at, 1.2)
                || !clear_of_structure(at, 1.30, base_obstacles)
                || plan
                    .iter()
                    .any(|p| p.location.distance_squared(at) < if distant { 5.0 } else { 8.1 })
            {
                continue;
            }

            let variety = noise(seed + 19);
            let near_road = !distant && trail_distance(at.x, at.y) < 12.0;
            let kind = if variety < 0.09 && !distant {
                Snag
            } else if variety < 0.19 && near_road {
                SweptPine
            } else if variety < 0.33 && near_road {
                BroadOak
            } else if variety < 0.56 {
                WildPine
            } else {
                Spruce
            };
            let size = 6.7 + noise(seed + 227) * 5.0 + if distant { 0.75 } else { 0.0 };
            plan.push(tree(kind, at, size, noise(seed + 679) * TAU, seed, distant));
        }
    }

    // Chosen low story beats. Separate roots/moss/wood read close to ground.
    for (kind, x, z, scale, yaw) in [
        (Log, -6.7, 31.2, 0.52, -0.4),
        (Stump, 4.1, 28.7, 0.54, 0.91),
        (Mushrooms, 5.0, 29.3, 0.19, 0.38),
        (Sedge, 3.6, 31.1, 0.46, 1.1),
        (Fern, 4.8, 32.4, 0.46, 0.1),
        (Shrub, 5.1, 27.1, 0.57, 0.6),
        (Log, 5.6, 22.9, 0.95, 1.12),
        (Stump, 4.65, 24.1, 0.64, -0.16),
        (Log, -11.2, -19.6, 0.90, 2.8),
        (Stump, 12.5, -19.1, 0.53, 1.0),
    ] {
        let at = Vec2::new(x, z);
        if !in_battle_lane(at, 0.3)
            && trail_distance(x, z) > if kind == Log { 2.9 } else { 1.65 }
            && clear_of_structure(at, if kind == Log { 1.25 } else { 0.28 }, base_obstacles)
        {
            plan.push(ground_prop(kind, at, scale, yaw, 0));
        }
    }

    // Low cover follows the planted road shoulders and scattered micro-groves.
    // Do not put bush/fern mass in the firing lanes, path, camp or bridge deck.
    for i in 0..264u32 {
        let seed = 7_237 + i * 233;
        let z = -36.3 + noise(seed + 29) * 75.0;
        let x = -26.7 + noise(seed + 33) * 53.4;
        let at = Vec2::new(x, z);
        let road = trail_distance(x, z);
        if road < 1.6
            || in_battle_lane(at, 0.35)
            || reserved_plaza(at, -0.2)
            || !clear_of_structure(at, 0.35, base_obstacles)
            || (noise(seed + 4) < 0.36 && road > 8.2)
            || plan.iter().any(|p| p.location.distance_squared(at) < 0.34)
        {
            continue;
        }
        let v = noise(seed + 31);
        let (k, h) = if v < 0.13 {
            (Shrub, 0.36 + noise(seed + 5) * 0.40)
        } else if v < 0.27 {
            (Fern, 0.34 + noise(seed + 5) * 0.39)
        } else if v < 0.48 {
            (Sedge, 0.27 + noise(seed + 5) * 0.26)
        } else if v < 0.85 {
            (Grass, 0.16 + noise(seed + 5) * 0.25)
        } else if v < 0.91 {
            (Mushrooms, 0.10 + noise(seed + 5) * 0.17)
        } else {
            (Pebble, 0.075 + noise(seed + 5) * 0.13)
        };
        let tier = if noise(seed + 35) < 0.55 || road < 4.0 {
            0
        } else if noise(seed + 35) < 0.84 {
            1
        } else {
            2
        };
        plan.push(ground_prop(k, at, h, noise(seed + 44) * TAU, tier));
    }
    // Readable, uneven verge bands between the first two areas. The central trail and
    // practice lanes still stay clear; small tufts have no standalone collider/shadow.
    for i in 0..52u32 {
        let seed = 3787 + i * 41;
        let z = 17.8 + noise(seed + 15) * 18.5;
        let x = -7.0 + noise(seed + 2) * 16.0;
        let at = Vec2::new(x, z);
        let edge = trail_distance(x, z);
        if !(1.65..=3.55).contains(&edge)
            || in_battle_lane(at, 0.35)
            || reserved_plaza(at, -1.30)
            || !clear_of_structure(at, 0.27, base_obstacles)
        {
            continue;
        }
        let h = 0.20 + noise(seed + 3) * 0.23;
        plan.push(ground_prop(Sedge, at, h, noise(seed + 238) * TAU, 0));
        let near = at + polar(seed + 61, Vec2::splat(0.39));
        if trail_distance(near.x, near.y) >= 1.65 {
            plan.push(ground_prop(
                Grass,
                near,
                h * 0.74,
                noise(seed + 110) * TAU,
                0,
            ));
        }
    }
    plan
}

pub fn forest_obstacles(plan: &[Placement]) -> Vec<Obstacle> {
    plan.iter()
        .copied()
        .filter_map(Placement::obstacle)
        .collect()
}

pub fn spawn_forest(
    commands: &mut Commands,
    assets: &AssetServer,
    plan: &[Placement],
    quality: u8,
) {
    for placed in plan.iter().copied().filter(|p| p.quality <= quality) {
        let rotation = Quat::from_rotation_y(placed.yaw)
            * Quat::from_rotation_x(placed.lean.x)
            * Quat::from_rotation_z(placed.lean.y);
        let mut scene = commands.spawn((
            Name::new(format!("Forest — {:?}", placed.kind)),
            SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(placed.kind.asset()))),
            Transform::from_translation(placed.position())
                .with_rotation(rotation)
                .with_scale(placed.scale),
        ));
        if !placed.replaces_shadow(quality) {
            scene.observe(skip_shadow);
        }
    }
}

fn skip_shadow(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    spawner: Res<SceneSpawner>,
    mesh: Query<(), With<Mesh3d>>,
) {
    for entity in spawner.iter_instance_entities(trigger.event().instance_id) {
        if mesh.contains(entity) {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_props_stay_out_of_training_and_at_every_quality() {
        let plan = forest_plan(&[]);
        let solids: Vec<_> = plan.iter().filter(|p| p.solid.is_some()).collect();
        assert!(solids.len() > 35);
        assert!(solids
            .iter()
            .all(|p| p.quality == 0 && !in_battle_lane(p.location, 0.3)));
        assert!(solids.iter().any(|p| {
            p.kind == Flora::CrookedOak && p.location.distance(Vec2::new(0.0, 34.0)) < 8.0
        }));
        assert!(plan.iter().any(|p| p.quality == 2 && p.solid.is_none()));
    }
}
