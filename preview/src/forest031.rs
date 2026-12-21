use std::{collections::BTreeMap, f32::consts::TAU};

use bevy::gltf::GltfAssetLabel;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::{
    mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology,
};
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
    Root,
    Twig,
    Stone,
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
            Self::Log | Self::Root | Self::Twig => "models/forest/log.glb",
            Self::Stump => "models/forest/stump.glb",
            Self::Fern => "models/forest/fern.glb",
            Self::Shrub => "models/forest/shrub.glb",
            Self::Sedge => "models/forest/sedge.glb",
            Self::Grass => "models/forest/thatch.glb",
            Self::Mushrooms => "models/forest/mushroom.glb",
            Self::Pebble => "models/forest/pebble.glb",
            Self::Stone => "models/environment/rock.glb",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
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
            ground_height(self.location.x, self.location.y)
                - match self.kind {
                    Flora::Root => 0.085,
                    Flora::Log | Flora::Twig | Flora::Stump | Flora::Stone => 0.042,
                    Flora::Grass
                    | Flora::Sedge
                    | Flora::Fern
                    | Flora::Mushrooms
                    | Flora::Pebble
                    | Flora::Shrub => 0.016,
                    _ => 0.045,
                },
            self.location.y,
        )
    }

    fn obstacle(self) -> Option<Obstacle> {
        let local = self.solid?;
        let (s, c) = self.yaw.sin_cos();
        let half = Vec3::new(
            c.abs() * local.x + s.abs() * local.z,
            local.y
                + if self.kind == Flora::Log {
                    local.x * self.lean.y.sin().abs() * 0.5
                } else {
                    0.0
                },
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
            && self.scale.y > 4.5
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

// These world-space corridors intentionally reserve a little more than the centerline
// visible on the ground. Keep the two approaches open even through dense groves.
const MAIN_APPROACH: [Vec2; 4] = [
    Vec2::new(-2.9, -19.9),
    Vec2::new(-2.9, -25.0),
    Vec2::new(-1.0, -30.0),
    Vec2::new(0.0, -32.0),
];
const EAST_APPROACH: [Vec2; 7] = [
    Vec2::new(4.0, 8.0),
    Vec2::new(9.0, 3.0),
    Vec2::new(11.0, -7.0),
    Vec2::new(10.0, -14.0),
    Vec2::new(8.0, -21.0),
    Vec2::new(5.0, -28.0),
    Vec2::new(0.0, -32.0),
];

fn approach_distance(p: Vec2) -> f32 {
    [MAIN_APPROACH.as_slice(), EAST_APPROACH.as_slice()]
        .into_iter()
        .flat_map(|line| line.windows(2))
        .map(|pair| {
            let d = pair[1] - pair[0];
            p.distance(pair[0] + d * ((p - pair[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0))
        })
        .fold(f32::INFINITY, f32::min)
}

fn gentle_ground(p: Vec2, limit: f32) -> bool {
    let gradient = Vec2::new(
        ground_height(p.x + 0.5, p.y) - ground_height(p.x - 0.5, p.y),
        ground_height(p.x, p.y + 0.5) - ground_height(p.x, p.y - 0.5),
    );
    gradient.length_squared() <= limit * limit
}

fn clears_approach(p: Placement) -> bool {
    // Radial bound of the yawed collider is conservative, including log tips.
    let reserve = p
        .obstacle()
        .map_or(if p.scale.y > 0.54 { 0.32 } else { 0.0 }, |o| {
            Vec2::new(o.half.x, o.half.z).length()
        });
    approach_distance(p.location) >= 1.15 + reserve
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
        solid: (!distant).then_some(Vec3::new(
            radius.max(0.11),
            (h * 0.47).clamp(0.70, 1.65),
            (radius * 0.95).max(0.10),
        )),
    }
}

fn ground_prop(kind: Flora, location: Vec2, h: f32, yaw: f32, quality: u8) -> Placement {
    let solid = match kind {
        Flora::Log => Some(Vec3::new(1.79 * h, h * 0.43, h * 0.53)),
        Flora::Stump if h > 0.42 => Some(Vec3::new(h * 0.69, h * 0.43, h * 0.62)),
        _ => None,
    };
    let scale = match kind {
        Flora::Root => Vec3::new(h * 1.7, h, h * 0.54),
        Flora::Twig => Vec3::new(h * 1.2, h, h * 0.55),
        Flora::Stone => Vec3::new(h * 2.85, h, h * 2.0),
        _ => Vec3::splat(h),
    };
    let roll = if matches!(kind, Flora::Log | Flora::Root | Flora::Twig) {
        let span = (scale.x * 1.65).max(0.15);
        let direction = Vec2::new(yaw.cos(), -yaw.sin()) * span;
        let a = location - direction;
        let b = location + direction;
        ((ground_height(b.x, b.y) - ground_height(a.x, a.y)) / (2.0 * span)).atan()
    } else {
        0.0
    };
    Placement {
        kind,
        location,
        scale,
        yaw,
        lean: Vec2::new(0.0, roll),
        quality,
        solid,
    }
}

/// One deterministic plan for rendering, camera collision, and movement.
/// Supply only base architecture/prop obstacles, not previously returned trees.
pub fn forest_plan(base_obstacles: &[Obstacle]) -> Vec<Placement> {
    use Flora::*;
    let mut plan = Vec::with_capacity(320);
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
        (13.7, 31.1, 11.6, 10.1, 17),
        (-21.0, 15.0, 9.6, 11.3, 12),
        (17.7, 16.3, 9.5, 13.4, 18),
        (7.5, 23.7, 4.7, 6.7, 9),
        (-17.9, 22.8, 6.4, 9.0, 10),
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
                || !gentle_ground(at, 0.68)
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
            let plant = tree(kind, at, size, noise(seed + 679) * TAU, seed, distant);
            if clears_approach(plant) {
                plan.push(plant);
            }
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

    // Canopy light gaps support a taller understory, neither a uniform grid nor
    // isolated bushes. Use a fixed seed and link each young tree to a mature grove.
    let parents: Vec<_> = plan
        .iter()
        .copied()
        .filter(|p| {
            p.scale.y > 5.2
                && p.solid.is_some()
                && trail_distance(p.location.x, p.location.y) < 14.0
                && (-34.0..37.0).contains(&p.location.y)
        })
        .collect();
    let mut young = 0;
    for (i, p) in parents.iter().enumerate() {
        let s0 = 8463 + i as u32 * 197;
        if young >= 21 {
            break;
        }
        if noise(s0 + 109) > 0.88 {
            continue;
        }
        for attempt in 0..5u32 {
            let seed = s0 + attempt * 3929;
            let angle = noise(seed + 7) * TAU;
            let r = 1.8 + noise(seed + 39) * 2.8;
            let at = p.location + Vec2::new(angle.cos(), angle.sin()) * r;
            if at.x.abs() > 28.8
                || at.y.abs() > 39.0
                || trail_distance(at.x, at.y) < 2.68
                || in_battle_lane(at, 0.7)
                || reserved_plaza(at, 0.47)
                || !gentle_ground(at, 0.64)
                || !clear_of_structure(at, 0.80, base_obstacles)
                || plan
                    .iter()
                    .any(|q| q.solid.is_some() && q.location.distance_squared(at) < 2.4)
            {
                continue;
            }
            let kind = if noise(seed + 19) > 0.36 {
                Spruce
            } else {
                WildPine
            };
            let sapling = tree(
                kind,
                at,
                2.1 + noise(seed + 47) * 1.6,
                noise(seed + 31) * TAU,
                seed,
                false,
            );
            if clears_approach(sapling) {
                plan.push(sapling);
                young += 1;
                break;
            }
        }
    }

    // Tiered beds at selected tree feet. A clump is a single shared GLB,
    // never a draw entity per blade. Root and twig visuals reuse the mossy-log model.
    let acceptable = |at: Vec2, road_min: f32, padding: f32| {
        trail_distance(at.x, at.y) >= road_min
            && approach_distance(at) > 1.24
            && !in_battle_lane(at, 0.26)
            && !reserved_plaza(at, -0.75)
            && gentle_ground(at, 0.59)
            && clear_of_structure(at, padding, base_obstacles)
    };
    for (i, p) in parents.iter().enumerate() {
        let seed = 27941 + i as u32 * 751;
        if noise(seed + 14) > 0.82 {
            continue;
        }
        for (j, (kind, min, size)) in [
            (Root, 0.14, 0.19),
            (Fern, 0.33, 0.43),
            (Shrub, 0.35, 0.43),
            (Sedge, 0.29, 0.42),
            (Mushrooms, 0.12, 0.18),
            (Twig, 0.09, 0.10),
            (Pebble, 0.12, 0.15),
        ]
        .into_iter()
        .enumerate()
        {
            let j = j as u32;
            let pseed = seed + j * 89;
            let at = p.location
                + polar(
                    pseed + 1,
                    Vec2::splat(if kind == Root { 1.25 } else { 3.2 }),
                );
            if !acceptable(at, if kind == Shrub { 2.45 } else { 1.68 }, 0.32)
                || plan.iter().any(|q| q.location.distance_squared(at) < 0.20)
            {
                continue;
            }
            let tier = if p.location.y > 21.0 && j < 4 || j == 0 || j == 3 {
                0
            } else if j < 5 {
                1
            } else {
                2
            };
            let yaw = if kind == Root {
                let v = at - p.location;
                (-v.y).atan2(v.x)
            } else {
                noise(pseed + 18) * TAU
            };
            let plant = ground_prop(kind, at, min + noise(pseed + 31) * size, yaw, tier);
            if clears_approach(plant) {
                plan.push(plant);
            }
        }
    }

    // Punctuated shoulder bands, across both route shapes and beyond the spawn.
    // Patch rolls leave small bare gaps, unlike a continuous border.
    for i in 0..37u32 {
        let seed = 3787 + i * 127;
        let z = -35.6 + i as f32 * 2.02 + (noise(seed + 15) - 0.5) * 1.73;
        if i % 7 == 3 {
            continue;
        }
        // Sample the *mask*, not spawned points, to find suitable strips at
        // bends/junctions. Then grow each small patch from the sampled anchor.
        let mut candidates: Vec<(f32, Vec2)> = (-24..=40)
            .filter_map(|x| {
                let x = x as f32 * 0.49;
                let at = Vec2::new(x, z);
                let d = trail_distance(x, z).min(approach_distance(at));
                ((1.69..=4.05).contains(&d) && acceptable(at, 1.63, 0.33))
                    .then_some((noise(seed + (x * 120.0 + 3200.0) as u32), at))
            })
            .collect();
        candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let mut last_anchor = None::<Vec2>;
        let cap = if z > 21.0 || i % 3 == 0 { 2 } else { 1 };
        let mut accepted = 0;
        for (_, at) in candidates {
            if accepted >= cap {
                break;
            }
            if last_anchor.is_some_and(|p| p.distance_squared(at) < 7.3) {
                continue;
            }
            let mut placed_this = 0;
            let seed = seed + accepted * 717;
            for j in 0..6u32 {
                let nearby = if j == 0 {
                    at
                } else {
                    at + polar(seed + 14 + j * 173, Vec2::new(1.48, 1.22))
                };
                if !acceptable(nearby, 1.59, 0.25)
                    || plan
                        .iter()
                        .any(|q| q.location.distance_squared(nearby) < 0.20)
                {
                    continue;
                }
                let kind = match j {
                    0 => Sedge,
                    1 => Grass,
                    2 if noise(seed + 62) > 0.47 => Fern,
                    3 if noise(seed + 83) > 0.60 => Pebble,
                    4 if noise(seed + 130) > 0.62 => Stone,
                    5 if noise(seed + 160) > 0.74 => Mushrooms,
                    _ => Grass,
                };
                let h = match kind {
                    Stone => 0.22 + noise(seed + j) * 0.16,
                    Pebble => 0.13 + noise(seed + j) * 0.13,
                    Mushrooms => 0.10 + noise(seed + j) * 0.14,
                    _ => 0.17 + noise(seed + j) * 0.28,
                };
                let tier = if j < 3 || (z > 22.0 && j < 4) {
                    0
                } else if j < 5 {
                    1
                } else {
                    2
                };
                let plant = ground_prop(kind, nearby, h, noise(seed + j * 31) * TAU, tier);
                if clears_approach(plant) {
                    plan.push(plant);
                    placed_this += 1;
                }
            }
            if placed_this > 0 {
                last_anchor = Some(at);
                accepted += 1;
            }
        }
    }

    plan.retain(|p| clears_approach(*p));
    plan
}

pub fn forest_obstacles(plan: &[Placement]) -> Vec<Obstacle> {
    plan.iter()
        .copied()
        .filter_map(Placement::obstacle)
        .collect()
}

#[derive(Component)]
struct CoverRendering {
    casts_shadow: bool,
}

// Keep range selection on the CPU; the deferred/dither buffer binding
// produced by VisibilityRange is not supported on our WebGL2 pipeline.
#[derive(Component)]
pub(crate) struct CoverRadius {
    far: f32,
    center: Vec2,
}

pub(crate) fn cull_cover(
    players: Query<
        &Transform,
        (
            With<crate::character::PlayerCharacter>,
            Without<CoverRadius>,
        ),
    >,
    mut cover: Query<(&CoverRadius, &mut Visibility)>,
) {
    let Ok(player) = players.get_single() else {
        return;
    };
    let point = player.translation.xz();
    for (radius, mut visibility) in &mut cover {
        let hidden = *visibility == Visibility::Hidden;
        // A two-meter hysteresis avoids frequent popping while circling the cutoff.
        let cutoff = if hidden { radius.far - 2.0 } else { radius.far };
        let hide = point.distance_squared(radius.center) > cutoff * cutoff;
        if hide != hidden {
            *visibility = if hide {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
    }
}

fn cover_range(p: Placement, quality: u8) -> Option<CoverRadius> {
    let stop = match p.kind {
        Flora::Grass | Flora::Pebble | Flora::Mushrooms | Flora::Twig => 16.0,
        Flora::Root | Flora::Sedge => 21.0,
        Flora::Fern | Flora::Shrub | Flora::Stone => 28.0,
        // Large trunks, including every solid tree, never pop out of a playable lane.
        Flora::Spruce
        | Flora::WildPine
        | Flora::SweptPine
        | Flora::BroadOak
        | Flora::CrookedOak
        | Flora::Snag
            if p.solid.is_some() =>
        {
            return None
        }
        Flora::Log | Flora::Stump if p.solid.is_some() => return None,
        Flora::Log | Flora::Stump => 36.0,
        _ => 78.0,
    };
    Some(CoverRadius {
        far: stop + f32::from(quality) * 4.0,
        center: p.location,
    })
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
        let mut entity = commands.spawn((
            Name::new(format!("Forest — {:?}", placed.kind)),
            SceneRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(placed.kind.asset()))),
            Transform::from_translation(placed.position())
                .with_rotation(rotation)
                .with_scale(placed.scale),
            CoverRendering {
                casts_shadow: placed.replaces_shadow(quality),
            },
        ));
        entity.observe(configure_cover_meshes);
        if let Some(radius) = cover_range(placed, quality) {
            entity.insert(radius);
        }
    }
    spawn_litter(commands, plan, quality);
}

fn configure_cover_meshes(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    spawner: Res<SceneSpawner>,
    rendering: Query<&CoverRendering>,
    mesh: Query<(), With<Mesh3d>>,
) {
    let Ok(config) = rendering.get(trigger.entity()) else {
        return;
    };
    for entity in spawner.iter_instance_entities(trigger.event().instance_id) {
        if !config.casts_shadow && mesh.contains(entity) {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
}

#[derive(Default)]
struct LitterTile {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

fn spawn_litter(commands: &mut Commands, plan: &[Placement], quality: u8) {
    // Small creased leaf silhouettes are combined by 10 m terrain tile. At
    // most one local mesh per populated tile, one material for the whole layer.
    let mut tiles = BTreeMap::<(i32, i32), LitterTile>::new();
    for (i, p) in plan.iter().enumerate().filter(|(i, p)| {
        p.quality <= quality
            && matches!(p.kind, Flora::Fern | Flora::Grass | Flora::Root)
            && i % 3 == 0
    }) {
        let seed = 11889 + i as u32 * 89;
        for leaf in 0..5 + u32::from(quality) {
            let ss = seed + leaf * 127;
            let at = p.location + polar(ss, Vec2::splat(1.01));
            if trail_distance(at.x, at.y) < 1.17 || approach_distance(at) < 1.08 {
                continue;
            }
            let key = ((at.x / 10.0).floor() as i32, (at.y / 10.0).floor() as i32);
            let origin = Vec2::new(key.0 as f32, key.1 as f32) * 10.0;
            let t = tiles.entry(key).or_default();
            let base = t.positions.len() as u32;
            let rot = noise(ss + 17) * TAU;
            let along = Vec2::new(rot.cos(), rot.sin());
            let side = Vec2::new(-along.y, along.x);
            let l = 0.034 + noise(ss + 24) * 0.081;
            for (dx, dz, crease) in [
                (-1.0, 0.0, 0.0),
                (-0.2, 0.46, 0.0),
                (1.0, 0.0, 0.0),
                (0.14, -0.47, 0.0),
                (0.0, 0.0, 0.010),
            ] {
                let q = at + along * (dx * l) + side * (dz * l);
                t.positions.push([
                    q.x - origin.x,
                    ground_height(q.x, q.y) + 0.014 + crease,
                    q.y - origin.y,
                ]);
                let lum = 0.58 + noise(ss + 30) * 0.33 + crease * 5.2;
                t.colors.push([
                    0.24 * lum,
                    (0.125 + noise(ss + 9) * 0.04) * lum,
                    0.058 * lum,
                    1.0,
                ]);
            }
            t.indices.extend([
                base,
                base + 1,
                base + 4,
                base + 1,
                base + 2,
                base + 4,
                base + 2,
                base + 3,
                base + 4,
                base + 3,
                base,
                base + 4,
            ]);
        }
    }
    commands.queue(move |world: &mut World| {
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.94,
                cull_mode: None,
                double_sided: true,
                ..default()
            });
        for ((x, z), tile) in tiles {
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                vec![[0.0, 1.0, 0.0]; tile.positions.len()],
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, tile.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, tile.colors)
            .with_inserted_indices(Indices::U32(tile.indices));
            let handle = world.resource_mut::<Assets<Mesh>>().add(mesh);
            world.spawn((
                Name::new("Understory — leaf litter tile"),
                Mesh3d(handle),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(x as f32 * 10.0, 0.0, z as f32 * 10.0),
                NotShadowCaster,
                CoverRadius {
                    far: 26.0,
                    center: Vec2::new(x as f32 * 10.0 + 5.0, z as f32 * 10.0 + 5.0),
                },
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_seed_and_both_approaches_clear() {
        let plan = forest_plan(&[]);
        assert_eq!(plan, forest_plan(&[]));
        assert!(plan.iter().all(|p| clears_approach(*p)));
        assert!(plan
            .iter()
            .any(|p| matches!(p.kind, Flora::Root | Flora::Twig)));
        assert!(plan
            .iter()
            .any(|p| p.solid.is_some() && (2.1..3.7).contains(&p.scale.y)));
        let solids = forest_obstacles(&plan);
        let shape = crate::level::LevelGeometry {
            portal: false,
            half_size: Vec2::new(30.0, 40.0),
            floor: ground_height,
            obstacles: solids,
        };
        for route in [MAIN_APPROACH.as_slice(), EAST_APPROACH.as_slice()] {
            for pair in route.windows(2) {
                let velocity = (pair[1] - pair[0]) / 24.0;
                for check in 0..24 {
                    let p = pair[0] + velocity * check as f32;
                    let moved = shape.slide(p, velocity, 0.35);
                    assert!(
                        moved.distance(p + velocity) < 0.002,
                        "movement corridor {p:?}"
                    );
                    let start = Vec3::new(p.x, shape.ground(p) + 1.55, p.y);
                    let axis = Vec3::new(velocity.x, 0.0, velocity.y).normalize();
                    let distance = shape.visible_distance(start, -axis, 0.82, 0.27);
                    assert!(distance >= 0.815, "camera corridor {p:?}");
                }
            }
        }
    }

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
