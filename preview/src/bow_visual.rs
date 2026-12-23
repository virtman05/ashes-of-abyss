use std::f32::consts::TAU;

use bevy::app::Animation;
use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::render::{
    mesh::{Indices, PrimitiveTopology},
    render_asset::RenderAssetUsages,
};
use bevy::transform::{helper::TransformHelper, TransformSystem};

use crate::character::PlayerCharacter;

pub struct BowVisualPlugin;

impl Plugin for BowVisualPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BowVisualInput>()
            .init_resource::<BowVisualPose>()
            .add_systems(Startup, prepare_visuals)
            .add_systems(Update, bind_eirin_rig)
            .add_systems(
                PostUpdate,
                pose_bow
                    .after(Animation)
                    .before(TransformSystem::TransformPropagate),
            );
    }
}

/// Presentation kits only. No weapon, timing or collision rules live here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RangedVisualKit {
    #[default]
    Bow,
    Crossbow,
    ArcaneFocus,
}
impl RangedVisualKit {
    fn alternate_index(self) -> Option<usize> {
        match self {
            Self::Bow => None,
            Self::Crossbow => Some(0),
            Self::ArcaneFocus => Some(1),
        }
    }
}

#[derive(Resource, Default)]
pub struct BowVisualInput {
    pub kit: RangedVisualKit,
    pub aiming: bool,
    pub nocked: bool,
    /// Visual draw, 0 to 1. This module never triggers a shot.
    pub tension: f32,
    pub aim_point: Option<Vec3>,
}

#[derive(Clone, Copy, Debug)]
pub struct BowReleasePose {
    /// World-space origin of the rendered arrow nock, not a character-center fallback.
    pub position: Vec3,
    /// The local +Z axis of the arrow is its flight-facing direction.
    pub orientation: Quat,
}

#[derive(Resource, Default)]
pub struct BowVisualPose {
    pub release: Option<BowReleasePose>,
}

#[derive(Resource)]
pub struct BowVisualAssets {
    pub arrow_mesh: Handle<Mesh>,
    pub arrow_material: Handle<StandardMaterial>,
    alternate_projectiles: [Handle<Mesh>; 2],
    alternate_material: Handle<StandardMaterial>,
}
impl BowVisualAssets {
    /// Same visual asset for newly released and restored authoritative flights.
    pub fn alternate_projectile(
        &self,
        kit: RangedVisualKit,
    ) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
        kit.alternate_index().map(|i| {
            (
                self.alternate_projectiles[i].clone(),
                self.alternate_material.clone(),
            )
        })
    }
}

#[derive(Resource)]
struct VisualEntities {
    arrow: Entity,
    cord: [Entity; 2],
    kit_props: [Entity; 2],
}

#[derive(Clone, Copy)]
struct Arm {
    parent: Entity,
    shoulder: Entity,
    elbow: Entity,
    wrist: Entity,
}

#[derive(Resource)]
struct EirinBow {
    player: Entity,
    bow: Entity,
    static_cord: Entity,
    left: Arm,
    right: Arm,
}

type VisualTransforms<'w, 's> = ParamSet<
    'w,
    's,
    (
        TransformHelper<'static, 'static>,
        Query<'static, 'static, &'static mut Transform>,
    ),
>;

// Measured directly in the Pale cord primitive of Eirin_Recurve_Bow,
// in the GLB model's local coordinate space, plus an eyelet for nocking.
const TIP_LOWER: Vec3 = Vec3::new(0.12101904, 0.44777092, -0.33363336);
const TIP_UPPER: Vec3 = Vec3::new(-0.02525462, -0.550357, 0.15141018);
pub const VISUAL_ARROW_LENGTH: f32 = 0.78;

fn prepare_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let arrow_mesh = meshes.add(arrow_model());
    let arrow_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.54,
        metallic: 0.08,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let arrow = commands
        .spawn((
            Name::new("Nocked arrow"),
            Mesh3d(arrow_mesh.clone()),
            MeshMaterial3d(arrow_material.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id();
    let cord_mesh = meshes.add(Cylinder::new(0.0027, 1.0));
    let cord_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.73, 0.66, 0.45),
        perceptual_roughness: 0.82,
        ..default()
    });
    let cord = std::array::from_fn(|_| {
        commands
            .spawn((
                Name::new("Animated bowstring"),
                Mesh3d(cord_mesh.clone()),
                MeshMaterial3d(cord_material.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id()
    });
    let art_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let kits = [RangedVisualKit::Crossbow, RangedVisualKit::ArcaneFocus];
    let kit_props = kits.map(|kit| {
        let mesh = meshes.add(kit_art(kit, false));
        commands
            .spawn((
                Name::new(match kit {
                    RangedVisualKit::Crossbow => "Eirin fantasy crossbow ornament",
                    _ => "Eirin arcane hand-focus ornament",
                }),
                Mesh3d(mesh),
                MeshMaterial3d(art_material.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id()
    });
    let alternate_projectiles = kits.map(|kit| meshes.add(kit_art(kit, true)));
    commands.insert_resource(BowVisualAssets {
        arrow_mesh,
        arrow_material,
        alternate_projectiles,
        alternate_material: art_material,
    });
    commands.insert_resource(VisualEntities {
        arrow,
        cord,
        kit_props,
    });
}

fn bind_eirin_rig(
    mut commands: Commands,
    bound: Option<Res<EirinBow>>,
    players: Query<Entity, With<PlayerCharacter>>,
    named: Query<&Name>,
    parents: Query<&Parent>,
    children: Query<&Children>,
    materials: Query<&GltfMaterialName>,
) {
    if bound.is_some() {
        return;
    }
    let Ok(player) = players.get_single() else {
        return;
    };
    let by_name = |name| {
        children
            .iter_descendants(player)
            .find(|&e| named.get(e).is_ok_and(|n| n.as_str() == name))
    };
    let arm = |shoulder, elbow, wrist| {
        let shoulder = by_name(shoulder)?;
        Some(Arm {
            parent: parents.get(shoulder).ok()?.get(),
            shoulder,
            elbow: by_name(elbow)?,
            wrist: by_name(wrist)?,
        })
    };
    let Some(bow) = by_name("Eirin_Recurve_Bow") else {
        return;
    };
    let Some(static_cord) = children
        .iter_descendants(bow)
        .find(|&e| materials.get(e).is_ok_and(|m| m.0 == "Pale cord"))
    else {
        return;
    };
    let (Some(left), Some(right)) = (
        arm("upperarm_l", "lowerarm_l", "hand_l"),
        arm("upperarm_r", "lowerarm_r", "hand_r"),
    ) else {
        return;
    };
    commands.insert_resource(EirinBow {
        player,
        bow,
        static_cord,
        left,
        right,
    });
}

fn pose_bow(
    time: Res<Time>,
    input: Res<BowVisualInput>,
    mut pose: ResMut<BowVisualPose>,
    visual: Res<VisualEntities>,
    rig: Option<Res<EirinBow>>,
    mut transforms: VisualTransforms,
    mut visibility: Query<&mut Visibility>,
    mut blend: Local<f32>,
) {
    pose.release = None;
    let Some(rig) = rig else { return };
    let goal = if input.aiming { 1.0 } else { 0.0 };
    *blend += (goal - *blend) * (1.0 - (-time.delta_secs() * 22.0).exp());
    if !input.aiming && *blend < 0.015 {
        *blend = 0.0;
    }
    let nocked = input.aiming && input.nocked;
    let tension = if nocked && input.tension.is_finite() {
        input.tension.clamp(0.0, 1.0)
    } else {
        0.0
    };
    set_visibility(&mut visibility, visual.arrow, false);
    for &cord in &visual.cord {
        set_visibility(&mut visibility, cord, false);
    }
    set_visibility(
        &mut visibility,
        rig.static_cord,
        input.kit == RangedVisualKit::Bow,
    );
    set_visibility(&mut visibility, rig.bow, input.kit == RangedVisualKit::Bow);
    for (i, &prop) in visual.kit_props.iter().enumerate() {
        set_visibility(
            &mut visibility,
            prop,
            input.kit.alternate_index() == Some(i),
        );
    }
    if let Some(i) = input.kit.alternate_index() {
        pose_alternate(
            &input,
            &mut pose,
            &rig,
            visual.kit_props[i],
            &mut transforms,
            *blend,
            tension,
        );
        return;
    }

    if *blend > 0.0 {
        let (actor, shoulder, bow, left_hand) = {
            let helper = transforms.p0();
            let Ok(actor) = helper.compute_global_transform(rig.player) else {
                return;
            };
            let Ok(shoulder) = helper.compute_global_transform(rig.left.shoulder) else {
                return;
            };
            let Ok(bow) = helper.compute_global_transform(rig.bow) else {
                return;
            };
            let Ok(hand) = helper.compute_global_transform(rig.left.wrist) else {
                return;
            };
            (
                actor.compute_transform(),
                shoulder.translation(),
                bow.compute_transform(),
                hand.compute_transform(),
            )
        };
        let actor_forward = actor.rotation * Vec3::Z;
        let aim = direction_to(input.aim_point, shoulder, actor_forward);
        let side = actor.rotation * Vec3::X;
        let grip_target = shoulder + aim * 0.49 - Vec3::Y * 0.04 + side * 0.06;
        let bow_rotation = model_rotation(aim);
        let wrist_rotation = bow_rotation * bow.rotation.inverse() * left_hand.rotation;
        let grip_offset = left_hand.rotation.inverse() * (bow.translation - left_hand.translation);
        solve_arm(
            &mut transforms,
            rig.left,
            grip_target - wrist_rotation * grip_offset,
            wrist_rotation,
            -Vec3::Y + side * 0.26,
            *blend,
        );
        let bow = {
            let helper = transforms.p0();
            let Ok(bow) = helper.compute_global_transform(rig.bow) else {
                return;
            };
            bow
        };
        let guide = bow.transform_point(model_up() * 0.055);
        let arrow_dir = direction_to(input.aim_point, guide, aim);
        let cord_top = bow.transform_point(TIP_UPPER);
        let cord_bottom = bow.transform_point(TIP_LOWER);
        let undrawn = cord_top.lerp(cord_bottom, 0.44);
        let back = guide - arrow_dir * (0.117 + tension * 0.37);
        let draw = undrawn.lerp(back, *blend);
        if nocked {
            let right_rotation = {
                let helper = transforms.p0();
                let Ok(hand) = helper.compute_global_transform(rig.right.wrist) else {
                    return;
                };
                let ref_rot = hand.compute_transform().rotation;
                // Reorient current wrist toward the drawn nock rather than replacing
                // finger posing; the animation itself still poses those joints.
                let wrist_axis = ref_rot * Vec3::Y;
                Quat::from_rotation_arc(wrist_axis, arrow_dir) * ref_rot
            };
            solve_arm(
                &mut transforms,
                rig.right,
                draw - right_rotation * Vec3::Y * 0.094,
                right_rotation,
                side * -1.0 - aim * 0.56 + Vec3::Y * 0.25,
                *blend,
            );
        }
        let orientation = aim_rotation(arrow_dir);
        let mut local = transforms.p1();
        if let Ok(mut x) = local.get_mut(visual.arrow) {
            x.translation = draw;
            x.rotation = orientation;
        }
        for (&cord, tip) in visual.cord.iter().zip([cord_top, cord_bottom]) {
            if let Ok(mut x) = local.get_mut(cord) {
                *x = cord_segment(tip, draw);
            }
            set_visibility(&mut visibility, cord, true);
        }
        set_visibility(&mut visibility, rig.static_cord, false);
        if nocked {
            set_visibility(&mut visibility, visual.arrow, true);
            pose.release = Some(BowReleasePose {
                position: draw,
                orientation,
            });
        }
    }
}

/// Procedural upper-body presentation layered on the existing animated rig:
/// the ornate crossbow is visibly braced with two hands; the arcane focus uses
/// a one-handed casting posture with a free offhand. No bow/string is drawn.
fn pose_alternate(
    input: &BowVisualInput,
    pose: &mut BowVisualPose,
    rig: &EirinBow,
    prop: Entity,
    transforms: &mut VisualTransforms,
    blend: f32,
    tension: f32,
) {
    let (actor, right_shoulder, left_shoulder, right_hand, left_hand) = {
        let h = transforms.p0();
        let data = [
            rig.player,
            rig.right.shoulder,
            rig.left.shoulder,
            rig.right.wrist,
            rig.left.wrist,
        ]
        .map(|e| h.compute_global_transform(e).map(|t| t.compute_transform()));
        let [Ok(actor), Ok(rs), Ok(ls), Ok(rh), Ok(lh)] = data else {
            return;
        };
        (actor, rs.translation, ls.translation, rh, lh)
    };
    let forward = actor.rotation * Vec3::Z;
    let side = actor.rotation * Vec3::X;
    let aim = direction_to(input.aim_point, right_shoulder, forward);
    let crossbow = input.kit == RangedVisualKit::Crossbow;
    if blend > 0.0 {
        // A brief artistic recoil and repose, synchronized with the real
        // pre-release draw and recovery rather than simulating a mechanism.
        let reach = if crossbow {
            0.30 + 0.10 * tension - if input.nocked { 0.0 } else { 0.09 }
        } else {
            0.44 + 0.04 * tension - if input.nocked { 0.0 } else { 0.15 }
        };
        let right_target =
            right_shoulder + aim * reach - Vec3::Y * if crossbow { 0.10 } else { 0.05 };
        let rr = Quat::from_rotation_arc(right_hand.rotation * Vec3::Y, aim) * right_hand.rotation;
        solve_arm(
            transforms,
            rig.right,
            right_target,
            rr,
            -Vec3::Y - side * 0.24,
            blend,
        );
        let (left_target, left_axis) = if crossbow {
            (
                right_target + aim * 0.22 + side * 0.12 - Vec3::Y * 0.08,
                aim,
            )
        } else {
            (
                left_shoulder + aim * (0.13 + 0.10 * tension) - Vec3::Y * 0.28 + side * 0.13,
                (aim * 0.25 - Vec3::Y).normalize(),
            )
        };
        let lr =
            Quat::from_rotation_arc(left_hand.rotation * Vec3::Y, left_axis) * left_hand.rotation;
        solve_arm(
            transforms,
            rig.left,
            left_target,
            lr,
            -Vec3::Y + side * 0.34,
            blend,
        );
    }
    let wrist = {
        let h = transforms.p0();
        let Ok(wrist) = h.compute_global_transform(rig.right.wrist) else {
            return;
        };
        wrist.translation()
    };
    let relaxed = (forward - Vec3::Y * 0.85).normalize();
    let dir = direction_to(input.aim_point, wrist, forward);
    let shown = relaxed.lerp(dir, blend).normalize_or_zero();
    let shown = if shown == Vec3::ZERO { forward } else { shown };
    let orientation = aim_rotation(shown);
    let center = wrist + shown * 0.065;
    if let Ok(mut tr) = transforms.p1().get_mut(prop) {
        tr.translation = center;
        tr.rotation = orientation;
    }
    if input.aiming && input.nocked {
        // The visible magical crest at the tip of this decorative prop is
        // the exact gameplay Flight origin. No invisible fallback.
        let crest_local = if crossbow {
            Vec3::new(0.0, 0.03, 0.54)
        } else {
            Vec3::new(0.0, 0.04, 0.39)
        };
        let crest = center + orientation * crest_local;
        pose.release = Some(BowReleasePose {
            position: crest,
            orientation: aim_rotation(direction_to(input.aim_point, crest, shown)),
        });
    }
}

fn set_visibility(query: &mut Query<&mut Visibility>, e: Entity, shown: bool) {
    if let Ok(mut visibility) = query.get_mut(e) {
        let wanted = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

fn direction_to(target: Option<Vec3>, origin: Vec3, fallback: Vec3) -> Vec3 {
    target
        .filter(|target| target.is_finite())
        .and_then(|target| (target - origin).try_normalize())
        .unwrap_or(fallback)
}

fn model_up() -> Vec3 {
    (TIP_UPPER - TIP_LOWER).normalize()
}

fn model_rotation(aim: Vec3) -> Quat {
    let up = model_up();
    let backward = (TIP_UPPER + TIP_LOWER).normalize();
    let forward = up.cross(backward.cross(up)).normalize() * -1.0;
    let right = up.cross(forward).normalize();
    let local = Quat::from_mat3(&Mat3::from_cols(right, up, forward));
    aim_rotation(aim) * local.inverse()
}

fn aim_rotation(direction: Vec3) -> Quat {
    let side = Vec3::Y.cross(direction).try_normalize().unwrap_or(Vec3::X);
    let up = direction.cross(side).normalize();
    Quat::from_mat3(&Mat3::from_cols(side, up, direction))
}

fn cord_segment(tip: Vec3, nock: Vec3) -> Transform {
    let line = nock - tip;
    let axis = line.try_normalize().unwrap_or(Vec3::Y);
    Transform {
        translation: (tip + nock) * 0.5,
        rotation: Quat::from_rotation_arc(Vec3::Y, axis),
        scale: Vec3::new(1.0, line.length(), 1.0),
    }
}

/// A temporary upper-body-only two-bone pose. Walking/running still animate
/// lower body and fingers; no dependencies, assets, or gameplay physics here.
fn solve_arm(
    transforms: &mut VisualTransforms,
    arm: Arm,
    target: Vec3,
    wrist_rotation: Quat,
    bend_hint: Vec3,
    blend: f32,
) {
    let snapshot = {
        let helper = transforms.p0();
        [arm.parent, arm.shoulder, arm.elbow, arm.wrist].map(|entity| {
            helper
                .compute_global_transform(entity)
                .map(|t| t.compute_transform())
        })
    };
    let [Ok(parent), Ok(shoulder), Ok(elbow), Ok(wrist)] = snapshot else {
        return;
    };
    let upper = elbow.translation - shoulder.translation;
    let lower = wrist.translation - elbow.translation;
    let (upper_len, lower_len) = (upper.length(), lower.length());
    let Some((new_elbow, end)) = two_bone(
        shoulder.translation,
        target,
        upper_len,
        lower_len,
        bend_hint,
    ) else {
        return;
    };
    let upper_world = Quat::from_rotation_arc(
        upper / upper_len,
        (new_elbow - shoulder.translation).normalize(),
    ) * shoulder.rotation;
    let lower_world =
        Quat::from_rotation_arc(lower / lower_len, (end - new_elbow).normalize()) * elbow.rotation;
    let mut local = transforms.p1();
    for (entity, desired) in [
        (arm.shoulder, parent.rotation.inverse() * upper_world),
        (arm.elbow, upper_world.inverse() * lower_world),
        (arm.wrist, lower_world.inverse() * wrist_rotation),
    ] {
        if let Ok(mut joint) = local.get_mut(entity) {
            joint.rotation = joint.rotation.slerp(desired.normalize(), blend);
        }
    }
}

fn two_bone(origin: Vec3, target: Vec3, a: f32, b: f32, hint: Vec3) -> Option<(Vec3, Vec3)> {
    if a.min(b) < 0.001 {
        return None;
    }
    let delta = target - origin;
    let axis = delta.try_normalize()?;
    let t = delta.length().clamp((a - b).abs() + 0.001, a + b - 0.001);
    let mid = (a * a + t * t - b * b) / (2.0 * t);
    let projected_hint = hint - axis * hint.dot(axis);
    let bend = projected_hint
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let elbow = origin + axis * mid + bend * (a * a - mid * mid).max(0.0).sqrt();
    Some((elbow, origin + axis * t))
}

/// UV-less original fantasy ornament; all coordinates are cosmetic mesh
/// vertices, not a functional weapon design. Deliberately simple faceted
/// shapes and luminous gems read at the game's normal camera distance.
fn kit_art(kit: RangedVisualKit, projectile: bool) -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();
    let mut triangle = |a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]| {
        let n = (b - a).cross(c - a).normalize_or_zero();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n.to_array());
            colors.push(color);
        }
    };
    let dark = [0.19, 0.16, 0.23, 1.0];
    let brass = [0.91, 0.64, 0.28, 1.0];
    let teal = [0.23, 0.91, 0.77, 1.0];
    let violet = [0.75, 0.43, 1.0, 1.0];
    let white = [1.0, 0.94, 0.86, 1.0];
    // Faceted closed gem: broad sparkling silhouette rather than a real
    // mechanical part. The decorative props share this low-poly vocabulary.
    let mut gem = |center: Vec3, radii: Vec3, color: [f32; 4]| {
        let axis = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
        let top = center + Vec3::Y * radii.y;
        let bottom = center - Vec3::Y * radii.y;
        for i in 0..4 {
            let a = center + axis[i] * radii;
            let b = center + axis[(i + 1) % 4] * radii;
            triangle(top, a, b, color);
            triangle(bottom, b, a, color);
        }
    };
    if projectile {
        match kit {
            RangedVisualKit::Crossbow => {
                gem(
                    Vec3::new(0.0, 0.0, 0.03),
                    Vec3::new(0.055, 0.055, 0.51),
                    brass,
                );
                gem(Vec3::new(0.0, 0.0, 0.33), Vec3::new(0.08, 0.08, 0.19), teal);
                gem(
                    Vec3::new(0.0, 0.0, -0.39),
                    Vec3::new(0.10, 0.035, 0.18),
                    teal,
                );
            }
            RangedVisualKit::ArcaneFocus => {
                gem(Vec3::ZERO, Vec3::new(0.105, 0.105, 0.22), violet);
                gem(
                    Vec3::new(0.0, 0.0, 0.10),
                    Vec3::new(0.06, 0.06, 0.20),
                    white,
                );
                gem(
                    Vec3::new(0.0, 0.0, -0.23),
                    Vec3::new(0.047, 0.047, 0.27),
                    violet,
                );
            }
            _ => {}
        }
    } else {
        match kit {
            RangedVisualKit::Crossbow => {
                // Dark crest, broad gilded crescent and floating teal seals.
                gem(Vec3::new(0.0, 0.0, 0.10), Vec3::new(0.11, 0.09, 0.35), dark);
                gem(
                    Vec3::new(0.0, -0.035, 0.18),
                    Vec3::new(0.08, 0.055, 0.30),
                    brass,
                );
                for sign in [-1.0, 1.0] {
                    gem(
                        Vec3::new(sign * 0.23, 0.0, 0.27),
                        Vec3::new(0.29, 0.07, 0.15),
                        brass,
                    );
                    gem(
                        Vec3::new(sign * 0.43, 0.0, 0.20),
                        Vec3::new(0.15, 0.08, 0.12),
                        teal,
                    );
                }
                gem(
                    Vec3::new(0.0, 0.03, 0.44),
                    Vec3::new(0.095, 0.09, 0.10),
                    teal,
                );
            }
            RangedVisualKit::ArcaneFocus => {
                // Compact one-handed arcane talisman. No realistic moving
                // parts, just a violet crystal inside an ornate hand crest.
                gem(
                    Vec3::new(0.0, -0.09, 0.015),
                    Vec3::new(0.085, 0.19, 0.11),
                    dark,
                );
                gem(
                    Vec3::new(0.0, 0.025, 0.13),
                    Vec3::new(0.13, 0.11, 0.21),
                    brass,
                );
                for sign in [-1.0, 1.0] {
                    gem(
                        Vec3::new(sign * 0.139, 0.035, 0.18),
                        Vec3::new(0.083, 0.165, 0.13),
                        violet,
                    );
                }
                gem(
                    Vec3::new(0.0, 0.04, 0.30),
                    Vec3::new(0.13, 0.13, 0.09),
                    white,
                );
            }
            _ => {}
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

fn arrow_model() -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    // UV-less procedural game prop with vertex colors; no external assets.
    let mut face = |poly: &[Vec3], color: [f32; 4]| {
        let normal = (poly[1] - poly[0]).cross(poly[2] - poly[0]).normalize();
        let base = positions.len() as u32;
        for &p in poly {
            positions.push(p.to_array());
            normals.push(normal.to_array());
            colors.push(color);
        }
        for i in 1..poly.len() - 1 {
            indices.extend([base, base + i as u32, base + i as u32 + 1]);
        }
    };
    let ring = |i, z, radius| {
        let theta = i as f32 * TAU / 8.0;
        Vec3::new(theta.cos() * radius, theta.sin() * radius, z)
    };
    let wood = [0.31, 0.11, 0.036, 1.0];
    let silver = [0.5, 0.55, 0.57, 1.0];
    let fletch = [0.16, 0.26, 0.13, 1.0];
    for i in 0..8 {
        face(
            &[
                ring(i, 0.0, 0.0045),
                ring(i + 1, 0.0, 0.0045),
                ring(i + 1, 0.705, 0.0045),
                ring(i, 0.705, 0.0045),
            ],
            wood,
        );
    }
    for i in 0..4 {
        face(
            &[
                ring(i * 2, 0.702, 0.014),
                ring((i + 1) * 2, 0.702, 0.014),
                Vec3::new(0.0, 0.0, VISUAL_ARROW_LENGTH),
            ],
            silver,
        );
    }
    for i in 0..3 {
        let theta = i as f32 * TAU / 3.0;
        let radial = Vec3::new(theta.cos(), theta.sin(), 0.0);
        face(
            &[
                Vec3::Z * 0.042,
                radial * 0.025 + Vec3::Z * 0.062,
                radial * 0.016 + Vec3::Z * 0.151,
                Vec3::Z * 0.16,
            ],
            fletch,
        );
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fantasy_kit_meshes_are_distinct_bounded_and_finite() {
        use bevy::render::mesh::VertexAttributeValues;
        let bounds = |kit, projectile| {
            let mesh = kit_art(kit, projectile);
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("positions")
            };
            assert!(!vertices.is_empty() && vertices.len() <= 7 * 8 * 3);
            assert!(vertices
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() < 0.75));
            let x = vertices.iter().map(|v| v[0].abs()).fold(0., f32::max);
            let z = vertices.iter().map(|v| v[2].abs()).fold(0., f32::max);
            (x, z)
        };
        let crossbow = bounds(RangedVisualKit::Crossbow, false);
        let focus = bounds(RangedVisualKit::ArcaneFocus, false);
        let dart = bounds(RangedVisualKit::Crossbow, true);
        let bolt = bounds(RangedVisualKit::ArcaneFocus, true);
        assert!(crossbow.0 > focus.0 * 2.0);
        assert!(dart.1 > bolt.1);
        assert_ne!(dart, bolt);
        assert_eq!(RangedVisualKit::Bow.alternate_index(), None);
    }
    #[test]
    fn procedural_pose_keeps_arm_segments_and_limits_reach() {
        let (elbow, wrist) = two_bone(Vec3::ZERO, Vec3::Z * 2.0, 0.29, 0.25, -Vec3::Y).unwrap();
        assert!((elbow.length() - 0.29).abs() < 0.0001);
        assert!(((elbow - wrist).length() - 0.25).abs() < 0.0001);
        assert!(wrist.length() < 0.54);
        assert!(elbow.y < 0.0);
    }
    #[test]
    fn arrow_and_cord_share_the_nock_frame() {
        let a = Vec3::new(0.1, 1.0, 0.3);
        let b = Vec3::new(0.7, 0.4, 0.3);
        let segment = cord_segment(a, b);
        assert!((segment.transform_point(Vec3::Y * 0.5) - b).length() < 0.0001);
        assert!((aim_rotation(Vec3::X) * Vec3::Z - Vec3::X).length() < 0.0001);
        assert!(model_rotation(Vec3::new(0.01, 1.0, 0.01).normalize()).is_finite());
    }
}
