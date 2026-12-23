//! Original rigid, low-poly crown, forearm and shin accessories. The exact Samurai
//! and Eirin GLBs share these unit-scale joints and existing bracer/boot shells.
//! This is equipment presentation only, not a new collision or hit zone.
use bevy::{
    prelude::*,
    render::{render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};

use super::super::duel::{Kit, SetPiece};

// glTF loader assigns AnimationTarget to actual animated nodes and creates
// separate named Mesh3d primitive children (both can be named "Head").
// Only mount equipment onto the animation target, never a render primitive.
pub(in crate::samurai) type RigJointFilter =
    (With<bevy::animation::AnimationTarget>, Without<Mesh3d>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    Head,
    Hands,
    Feet,
}

impl Slot {
    fn socket(name: &str) -> Option<Self> {
        match name {
            "Head" => Some(Self::Head),
            "lowerarm_l" | "lowerarm_r" => Some(Self::Hands),
            "calf_l" | "calf_r" => Some(Self::Feet),
            _ => None,
        }
    }
}

struct Accessory {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    piece: SetPiece,
}

pub(in crate::samurai) struct VisualKit {
    head: Option<Accessory>,
    hands: Option<Accessory>,
    feet: Option<Accessory>,
}

impl VisualKit {
    pub(in crate::samurai) fn new(
        kit: Kit,
        head_is_hood: bool,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        // A shared material per set, shared mesh for the left/right pair.
        // Plain slots allocate nothing.
        let mut material = |piece: SetPiece| {
            (kit.head == piece || kit.hands == piece || kit.feet == piece).then(|| {
                materials.add(StandardMaterial {
                    base_color: match piece {
                        SetPiece::Guard => Color::srgb(0.52, 0.69, 0.76),
                        SetPiece::Wind => Color::srgb(0.55, 0.76, 0.43),
                        SetPiece::Plain => unreachable!(),
                    },
                    metallic: match piece {
                        SetPiece::Guard => 0.64,
                        SetPiece::Wind => 0.28,
                        SetPiece::Plain => unreachable!(),
                    },
                    perceptual_roughness: 0.54,
                    // Thin decorative plate shells have both visible faces.
                    cull_mode: None,
                    ..default()
                })
            })
        };
        let guard = material(SetPiece::Guard);
        let wind = material(SetPiece::Wind);
        let mut accessory = |slot, piece| {
            let material = match piece {
                SetPiece::Guard => guard.as_ref(),
                SetPiece::Wind => wind.as_ref(),
                SetPiece::Plain => None,
            }?;
            Some(Accessory {
                mesh: meshes.add(if slot == Slot::Head {
                    crown_mesh(piece, head_is_hood)
                } else {
                    plate_mesh(slot, piece)
                }),
                material: material.clone(),
                piece,
            })
        };
        Self {
            head: accessory(Slot::Head, kit.head),
            hands: accessory(Slot::Hands, kit.hands),
            feet: accessory(Slot::Feet, kit.feet),
        }
    }

    /// True only when a real selected accessory was spawned on this joint.
    /// The group renderer uses this to verify every expected paired socket.
    pub(in crate::samurai) fn mount(
        &self,
        commands: &mut Commands,
        joint: Entity,
        name: &str,
    ) -> bool {
        let Some(slot) = Slot::socket(name) else {
            return false;
        };
        let Some(part) = (match slot {
            Slot::Head => &self.head,
            Slot::Hands => &self.hands,
            Slot::Feet => &self.feet,
        }) else {
            return false;
        };
        commands.entity(joint).with_children(|c| {
            c.spawn((
                Name::new(format!("Kit {:?} {:?} at {name}", part.piece, slot)),
                Mesh3d(part.mesh.clone()),
                MeshMaterial3d(part.material.clone()),
                Transform::IDENTITY,
            ));
        });
        info!(
            "Equipped geometry: {:?} {:?} on animated {name}",
            part.piece, slot
        );
        true
    }
}

// Measured bind coordinates in metres (both rigs):
// lowerarm → hand +Y .2493, existing bracers +Z ≤ .078;
// calf → foot +Y .4661, front is -Z, existing boot front -Z ≈ .10.
// Shafts stay clear of elbow/wrist and knee/ankle. The plate edge seats
// inside the existing rigid/skinned shell; its shallow ridge is outside.
// Guard is a broad faceted plate; Wind is two slim swept leaves, not a
// recolour of the same mesh. No pointed projections beyond the shaft.
type Ring = (f32, f32, f32, f32); // local y, half width, edge depth, ridge depth

fn plate_mesh(slot: Slot, piece: SetPiece) -> Mesh {
    let sign = if slot == Slot::Hands { 1.0 } else { -1.0 };
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();

    let mut append = |offset: f32, rings: &[Ring], shade: f32| {
        let point = |ring: usize, side: usize| {
            let (y, width, edge, ridge) = rings[ring];
            let x = [-width, 0.0, width][side] + offset;
            Vec3::new(x, y, sign * if side == 1 { ridge } else { edge })
        };
        let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3| {
            if sign < 0.0 {
                std::mem::swap(&mut b, &mut c);
            }
            let n = (b - a).cross(c - a).normalize_or_zero().to_array();
            for p in [a, b, c] {
                positions.push(p.to_array());
                normals.push(n);
                let ridge = (p.x - offset).abs() < 0.001;
                let lit = if ridge { shade } else { shade * 0.68 };
                colors.push([lit, lit, lit, 1.0]);
            }
        };
        for r in 0..rings.len() - 1 {
            for side in 0..2 {
                let a = point(r, side);
                let b = point(r, side + 1);
                let c = point(r + 1, side + 1);
                let d = point(r + 1, side);
                tri(a, b, c);
                tri(a, c, d);
            }
        }
    };

    match (slot, piece) {
        (Slot::Hands, SetPiece::Guard) => append(
            0.0,
            &[
                (0.055, 0.038, 0.046, 0.071),
                (0.082, 0.060, 0.054, 0.099),
                (0.158, 0.055, 0.052, 0.105),
                (0.210, 0.040, 0.045, 0.078),
            ],
            1.0,
        ),
        (Slot::Feet, SetPiece::Guard) => append(
            0.0,
            &[
                (0.110, 0.046, 0.067, 0.110),
                (0.155, 0.073, 0.067, 0.134),
                (0.279, 0.064, 0.061, 0.125),
                (0.363, 0.041, 0.059, 0.106),
            ],
            1.0,
        ),
        (Slot::Hands, SetPiece::Wind) => {
            append(
                -0.027,
                &[
                    (0.065, 0.008, 0.045, 0.065),
                    (0.094, 0.025, 0.046, 0.086),
                    (0.166, 0.024, 0.049, 0.085),
                    (0.205, 0.005, 0.042, 0.067),
                ],
                1.0,
            );
            append(
                0.023,
                &[
                    (0.086, 0.005, 0.045, 0.064),
                    (0.113, 0.020, 0.049, 0.086),
                    (0.175, 0.021, 0.045, 0.085),
                    (0.218, 0.004, 0.043, 0.067),
                ],
                0.86,
            );
        }
        (Slot::Feet, SetPiece::Wind) => {
            append(
                -0.030,
                &[
                    (0.126, 0.009, 0.062, 0.090),
                    (0.165, 0.028, 0.064, 0.114),
                    (0.260, 0.023, 0.062, 0.112),
                    (0.330, 0.006, 0.058, 0.096),
                ],
                1.0,
            );
            append(
                0.028,
                &[
                    (0.150, 0.006, 0.061, 0.089),
                    (0.193, 0.025, 0.064, 0.113),
                    (0.281, 0.023, 0.062, 0.110),
                    (0.344, 0.005, 0.058, 0.096),
                ],
                0.86,
            );
        }
        (_, SetPiece::Plain) | (Slot::Head, _) => {
            unreachable!("shaft mesh requires an equipped limb")
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

// Central roof triangle ray audit of exact GLBs (metres). Samurai's hat
// is a rigid Head child; Eirin's hood roof is skinned. Eirin uses only its
// front, strongly Head-weighted region (0.924..0.967). Its edge seats into
// the hood by 0.015..0.020 m rather than using the more deformable rear.
fn crown_mesh(piece: SetPiece, hood: bool) -> Mesh {
    // z, half width, edge y (seated below the roof), ridge y.
    // Broad low steel crown vs narrow swept leaf crest; no visor or horns.
    let rings = match (hood, piece) {
        (false, SetPiece::Guard) => [
            (-0.070, 0.032, 0.252, 0.274),
            (-0.025, 0.062, 0.253, 0.313),
            (0.040, 0.060, 0.248, 0.304),
            (0.095, 0.038, 0.232, 0.256),
        ],
        (false, SetPiece::Wind) => [
            (-0.080, 0.014, 0.250, 0.270),
            (-0.035, 0.026, 0.257, 0.326),
            (0.035, 0.023, 0.254, 0.304),
            (0.106, 0.009, 0.229, 0.248),
        ],
        (true, SetPiece::Guard) => [
            (0.010, 0.035, 0.215, 0.247),
            (0.036, 0.061, 0.199, 0.277),
            (0.068, 0.052, 0.196, 0.265),
            (0.106, 0.025, 0.191, 0.225),
        ],
        (true, SetPiece::Wind) => [
            (0.006, 0.008, 0.223, 0.247),
            (0.031, 0.021, 0.216, 0.289),
            (0.067, 0.023, 0.205, 0.264),
            (0.112, 0.005, 0.197, 0.222),
        ],
        (_, SetPiece::Plain) => unreachable!("plain head has no crest"),
    };
    let point = |ring: usize, side: usize| {
        let (z, width, edge, ridge) = rings[ring];
        Vec3::new(
            [-width, 0.0, width][side],
            if side == 1 { ridge } else { edge },
            z,
        )
    };
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut tri = |a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
            let tint = if p.x.abs() < 0.001 { 1.0 } else { 0.72 };
            colors.push([tint, tint, tint, 1.0]);
        }
    };
    for r in 0..rings.len() - 1 {
        for side in 0..2 {
            let a = point(r, side);
            let b = point(r, side + 1);
            let c = point(r + 1, side + 1);
            let d = point(r + 1, side);
            // Upward face winding: +Z along roof, +X across.
            tri(a, c, b);
            tri(a, d, c);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    #[test]
    fn actual_animation_joint_filter_excludes_duplicate_head_mesh_names() {
        use bevy::animation::{AnimationTarget, AnimationTargetId};
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let target = |name: &str| AnimationTarget {
            id: AnimationTargetId::from_name(&Name::new(name.to_owned())),
            player,
        };
        let head = world.spawn((Name::new("Head"), target("Head"))).id();
        world.spawn((Name::new("Head"), Mesh3d(Handle::default())));
        world.spawn((Name::new("Head"), target("Head"), Mesh3d(Handle::default())));
        world.spawn(Name::new("Head"));
        let calf = world.spawn((Name::new("calf_l"), target("calf_l"))).id();
        let mut query = world.query_filtered::<(Entity, &Name), RigJointFilter>();
        let eligible = query
            .iter(&world)
            .filter_map(|(entity, name)| Slot::socket(name.as_str()).map(|slot| (entity, slot)))
            .collect::<Vec<_>>();
        assert_eq!(eligible.len(), 2);
        assert!(eligible.contains(&(head, Slot::Head)));
        assert!(eligible.contains(&(calf, Slot::Feet)));
    }

    #[test]
    fn only_audited_joints_match() {
        assert_eq!(Slot::socket("Head"), Some(Slot::Head));
        for name in ["lowerarm_l", "lowerarm_r"] {
            assert_eq!(Slot::socket(name), Some(Slot::Hands));
        }
        for name in ["calf_l", "calf_r"] {
            assert_eq!(Slot::socket(name), Some(Slot::Feet));
        }
        for name in [
            "hand_l",
            "hand_r",
            "foot_l",
            "foot_r",
            "Root",
            "SamuraiArmor_lowerarm_l",
            "Socket_Head",
            "SamuraiArmor_Head",
            "spine_03",
        ] {
            assert_eq!(Slot::socket(name), None);
        }
    }

    #[test]
    fn plain_head_allocates_nothing_and_sets_share_existing_material() {
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let plain = VisualKit::new(Kit::default(), true, &mut meshes, &mut materials);
        assert!(plain.head.is_none() && plain.hands.is_none() && plain.feet.is_none());
        assert_eq!(meshes.len(), 0);
        assert_eq!(materials.len(), 0);
        let selected = VisualKit::new(
            Kit {
                head: SetPiece::Guard,
                hands: SetPiece::Guard,
                feet: SetPiece::Plain,
            },
            true,
            &mut meshes,
            &mut materials,
        );
        assert!(selected.head.is_some() && selected.hands.is_some() && selected.feet.is_none());
        assert_eq!(meshes.len(), 2);
        assert_eq!(materials.len(), 1);
    }

    #[test]
    fn crown_profiles_use_seated_roof_bounds_and_different_widths() {
        for hood in [false, true] {
            let mut widths = Vec::new();
            for piece in [SetPiece::Guard, SetPiece::Wind] {
                let mesh = crown_mesh(piece, hood);
                assert_eq!(mesh.count_vertices(), 36);
                let Some(VertexAttributeValues::Float32x3(points)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing positions")
                };
                let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("missing normals")
                };
                widths.push(points.iter().map(|p| p[0].abs()).fold(0.0_f32, f32::max));
                for p in points {
                    assert!(p.iter().all(|v| v.is_finite()));
                    assert!(
                        p[0].abs() < 0.065
                            && p[1] > 0.18
                            && p[1] < 0.335
                            && p[2] > -0.09
                            && p[2] < 0.12
                    );
                    if hood {
                        assert!(p[1] < 0.30 && p[2] > 0.0);
                    }
                }
                assert!(normals
                    .iter()
                    .all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 0.001 && n[1] > 0.0));
            }
            assert!(widths[0] > widths[1] * 2.0);
        }
    }

    #[test]
    fn geometry_is_distinct_small_and_inside_measured_shaft_span() {
        for slot in [Slot::Hands, Slot::Feet] {
            let guard = plate_mesh(slot, SetPiece::Guard);
            let wind = plate_mesh(slot, SetPiece::Wind);
            assert_eq!(guard.count_vertices(), 36);
            assert_eq!(wind.count_vertices(), 72);
            for mesh in [&guard, &wind] {
                let Some(VertexAttributeValues::Float32x3(points)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing positions")
                };
                let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("missing normals")
                };
                assert_eq!(points.len(), normals.len());
                for p in points {
                    assert!(p.iter().all(|v| v.is_finite()));
                    if slot == Slot::Hands {
                        assert!(
                            p[1] > 0.04
                                && p[1] < 0.225
                                && p[0].abs() < 0.075
                                && p[2] > 0.0
                                && p[2] < 0.11
                        );
                    } else {
                        assert!(
                            p[1] > 0.10
                                && p[1] < 0.40
                                && p[0].abs() < 0.085
                                && p[2] < 0.0
                                && p[2] > -0.14
                        );
                    }
                }
                assert!(normals
                    .iter()
                    .all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 0.001));
            }
        }
    }
}
