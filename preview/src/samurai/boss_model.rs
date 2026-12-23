//! Original low-poly enemy bodies built around the existing animated skeleton.
//! No player meshes are reused: each encounter has its own silhouette and attachments.
use super::super::duel::Duel;
use bevy::{
    prelude::*,
    render::{render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Stable planar projection for the small authored flat-shaded meshes.
fn sculpture_uv(positions: &[[f32; 3]], normals: &[[f32; 3]]) -> Vec<[f32; 2]> {
    positions
        .iter()
        .zip(normals)
        .map(|(p, n)| {
            let n = Vec3::from_array(*n).abs();
            let uv = if n.x >= n.y && n.x >= n.z {
                [p[2], p[1]]
            } else if n.y >= n.z {
                [p[0], p[2]]
            } else {
                [p[0], p[1]]
            };
            [(uv[0] + 0.5).clamp(0.0, 1.0), (uv[1] + 0.5).clamp(0.0, 1.0)]
        })
        .collect()
}

/// A single reusable chamfered unit block for armor, jaw and weapon pieces.
/// 44 flat-shaded triangles, no extra entities, no gameplay/collider changes.
/// Face orientation is checked against the actual outward direction.
fn armor_block() -> Mesh {
    let outer = 0.5;
    let inner = 0.415;
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut poly = |mut points: Vec<Vec3>, outward: Vec3| {
        if (points[1] - points[0])
            .cross(points[2] - points[0])
            .dot(outward)
            < 0.0
        {
            points.reverse();
        }
        let n = outward.normalize_or_zero().to_array();
        for j in 1..points.len() - 1 {
            for p in [points[0], points[j], points[j + 1]] {
                positions.push(p.to_array());
                normals.push(n);
            }
        }
    };
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let signs = [-1.0, 1.0];
    for a in 0..3 {
        let b = (a + 1) % 3;
        let c = (a + 2) % 3;
        for sign in signs {
            let face = axes[a] * sign;
            let center = face * outer;
            poly(
                vec![
                    center - axes[b] * inner - axes[c] * inner,
                    center + axes[b] * inner - axes[c] * inner,
                    center + axes[b] * inner + axes[c] * inner,
                    center - axes[b] * inner + axes[c] * inner,
                ],
                face,
            );
        }
    }
    for a in 0..3 {
        for b in a + 1..3 {
            let c = 3 - a - b;
            for sa in signs {
                for sb in signs {
                    let va = axes[a] * sa;
                    let vb = axes[b] * sb;
                    let p = va * outer + vb * inner;
                    let q = va * inner + vb * outer;
                    poly(
                        vec![
                            p - axes[c] * inner,
                            q - axes[c] * inner,
                            q + axes[c] * inner,
                            p + axes[c] * inner,
                        ],
                        va + vb,
                    );
                }
            }
        }
    }
    for x in signs {
        for y in signs {
            for z in signs {
                poly(
                    vec![
                        Vec3::new(x * outer, y * inner, z * inner),
                        Vec3::new(x * inner, y * outer, z * inner),
                        Vec3::new(x * inner, y * inner, z * outer),
                    ],
                    Vec3::new(x, y, z),
                );
            }
        }
    }
    debug_assert_eq!(positions.len(), 44 * 3);
    let uv = sculpture_uv(&positions, &normals);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// Stylized bone head with a broad brow, narrow cheek and squared rear.
/// Rigidly skinned by the existing head joint; this is art, not a hitbox.
fn skull_mesh() -> Mesh {
    let profiles = [
        (-0.48, 0.26, 0.30, 0.09),
        (-0.27, 0.40, 0.40, 0.06),
        (0.03, 0.48, 0.43, 0.02),
        (0.31, 0.44, 0.44, -0.02),
        (0.49, 0.23, 0.29, -0.05),
    ];
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let point = |ring: usize, k: usize| {
        let (y, rx, rz, shift) = profiles[ring];
        let a = TAU * k as f32 / 10.0;
        Vec3::new(rx * a.sin(), y, shift + rz * a.cos())
    };
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, outward: Vec3| {
        if (b - a).cross(c - a).dot(outward) < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
        }
    };
    for r in 0..profiles.len() - 1 {
        for k in 0..10 {
            let a = point(r, k);
            let b = point(r, (k + 1) % 10);
            let c = point(r + 1, (k + 1) % 10);
            let d = point(r + 1, k);
            let v = (a + b + c + d) * 0.25;
            let out = Vec3::new(v.x, 0.0, v.z);
            tri(a, b, c, out);
            tri(a, c, d, out);
        }
    }
    for k in 0..10 {
        for (r, out) in [(0, Vec3::NEG_Y), (profiles.len() - 1, Vec3::Y)] {
            tri(
                Vec3::new(0.0, profiles[r].0, profiles[r].3),
                point(r, k),
                point(r, (k + 1) % 10),
                out,
            );
        }
    }
    let uv = sculpture_uv(&positions, &normals);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// Original broad-bearded executioner's axe, a single low-poly art mesh.
/// The perimeter wraps halfway around the haft; the blade fills a distinct
/// silhouette instead of reading as another plain rectangular sword.
fn executioner_blade() -> Mesh {
    // yz silhouette ordered around the perimeter; x is thickness.
    let perimeter = [
        (-0.25, -0.43),
        (-0.02, -0.35),
        (0.14, -0.25),
        (0.39, -0.48),
        (0.48, -0.30),
        (0.53, 0.02),
        (0.48, 0.34),
        (0.30, 0.49),
        (0.07, 0.35),
        (-0.22, 0.23),
        (-0.24, 0.02),
    ];
    let center = Vec3::new(0.0, 0.10, 0.0);
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3| {
        if (b - a).cross(c - a).dot(out) < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
        }
    };
    let p = |i: usize, sign: f32, inner: bool| {
        let (y, z) = perimeter[i];
        let v = Vec3::new(0.0, y, z);
        let v = if inner {
            center + (v - center) * 0.77
        } else {
            v
        };
        Vec3::new(sign * if inner { 0.5 } else { 0.12 }, v.y, v.z)
    };
    for k in 0..perimeter.len() {
        let j = (k + 1) % perimeter.len();
        for sign in [-1.0, 1.0] {
            let a = p(k, sign, true);
            let b = p(j, sign, true);
            let c = p(j, sign, false);
            let d = p(k, sign, false);
            let face = Vec3::X * sign;
            tri(Vec3::new(sign * 0.5, center.y, center.z), a, b, face);
            tri(a, b, c, face);
            tri(a, c, d, face);
        }
        let a = p(k, -1.0, false);
        let b = p(j, -1.0, false);
        let c = p(j, 1.0, false);
        let d = p(k, 1.0, false);
        let v = (a + b + c + d) * 0.25 - center;
        let out = Vec3::new(0.0, v.y, v.z);
        tri(a, b, c, out);
        tri(a, c, d, out);
    }
    let uv = sculpture_uv(&positions, &normals);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// Organic root mantle of the Rot King: fused tapered growths, one mesh,
/// joint-local and decorative only. The chest's exposed combat core remains
/// unobstructed. Irregular silhouettes distinguish this boss from a knight.
fn rot_mantle_mesh() -> Mesh {
    let paths = [
        [
            Vec3::new(-0.15, 0.10, -0.15),
            Vec3::new(-0.29, 0.25, -0.22),
            Vec3::new(-0.40, 0.44, -0.22),
            Vec3::new(-0.50, 0.59, -0.09),
        ],
        [
            Vec3::new(0.13, 0.05, -0.17),
            Vec3::new(0.33, 0.10, -0.20),
            Vec3::new(0.45, 0.32, -0.28),
            Vec3::new(0.55, 0.53, -0.31),
        ],
        [
            Vec3::new(-0.03, 0.11, -0.18),
            Vec3::new(-0.12, 0.38, -0.27),
            Vec3::new(-0.20, 0.56, -0.35),
            Vec3::new(-0.06, 0.72, -0.28),
        ],
        [
            Vec3::new(0.02, 0.09, -0.15),
            Vec3::new(0.15, 0.33, -0.31),
            Vec3::new(0.29, 0.43, -0.30),
            Vec3::new(0.35, 0.64, -0.15),
        ],
        [
            Vec3::new(-0.23, 0.06, -0.12),
            Vec3::new(-0.36, -0.18, -0.20),
            Vec3::new(-0.42, -0.36, -0.22),
            Vec3::new(-0.51, -0.50, -0.09),
        ],
        [
            Vec3::new(0.18, -0.06, -0.17),
            Vec3::new(0.40, -0.17, -0.24),
            Vec3::new(0.41, -0.43, -0.29),
            Vec3::new(0.32, -0.64, -0.32),
        ],
    ];
    let radii = [0.107_f32, 0.071, 0.038, 0.004];
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    for (pi, path) in paths.iter().enumerate() {
        let point = |r: usize, k: usize| {
            let axis = (path[(r + 1).min(3)] - path[r.saturating_sub(1)]).normalize_or_zero();
            let u = axis.cross(Vec3::Z).normalize_or_zero();
            let v = axis.cross(u);
            let a = TAU * k as f32 / 7.0 + (r as f32) * 0.20;
            let radius = radii[r] * (1.0 + 0.12 * ((k * 3 + pi) % 5) as f32 / 5.0);
            path[r] + (u * a.sin() + v * a.cos()) * radius
        };
        let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, tint: f32| {
            if (b - a).cross(c - a).dot(out) < 0.0 {
                std::mem::swap(&mut b, &mut c);
            }
            let n = (b - a).cross(c - a).normalize_or_zero().to_array();
            for p in [a, b, c] {
                positions.push(p.to_array());
                normals.push(n);
                colors.push([tint, tint * 0.94, tint * 0.72, 1.0]);
            }
        };
        for r in 0..3 {
            for k in 0..7 {
                let j = (k + 1) % 7;
                let a = point(r, k);
                let b = point(r, j);
                let c = point(r + 1, j);
                let d = point(r + 1, k);
                let out = (a + b + c + d) * 0.25 - (path[r] + path[r + 1]) * 0.5;
                let tint = 0.56 + ((k + pi * 3 + r * 5) % 7) as f32 * 0.062;
                tri(a, b, c, out, tint);
                tri(a, c, d, out, tint * 0.94);
            }
        }
        let cap_axis = (path[3] - path[2]).normalize_or_zero();
        for k in 0..7 {
            tri(path[3], point(3, k), point(3, (k + 1) % 7), cap_axis, 0.69);
        }
    }
    let uv = sculpture_uv(&positions, &normals);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    RotKing,
    AshQueen,
    BoneExecutioner,
    CoffinGuard,
    ObsidianKnight,
    IronBastion,
    AshEater,
    GreyHunter,
}
impl Form {
    pub(super) fn for_duel(d: &Duel) -> Option<Self> {
        if d.boss {
            Some(if d.queen {
                Self::AshQueen
            } else {
                Self::RotKing
            })
        } else if d.mini {
            Some(if d.stalker {
                Self::GreyHunter
            } else if d.mage {
                Self::AshEater
            } else if d.shield {
                Self::IronBastion
            } else if d.elite && d.chapter2 {
                Self::ObsidianKnight
            } else if d.elite {
                Self::CoffinGuard
            } else {
                Self::BoneExecutioner
            })
        } else {
            None
        }
    }
}

pub(super) struct Sculpt {
    f: Form,
    box_mesh: Handle<Mesh>,
    skull: Handle<Mesh>,
    executioner: Handle<Mesh>,
    rot_mantle: Option<Handle<Mesh>>,
    ball: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    cone: Handle<Mesh>,
    ring: Handle<Mesh>,
    body: Handle<StandardMaterial>,
    armor: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
    hollow: Handle<StandardMaterial>,
}
impl Sculpt {
    pub(super) fn new(
        f: Form,
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<StandardMaterial>,
        assets: &AssetServer,
    ) -> Self {
        let (body, armor, trim, glow) = match f {
            Form::RotKing => (
                [0.21, 0.30, 0.12],
                [0.31, 0.40, 0.18],
                [0.52, 0.47, 0.23],
                [0.53, 0.98, 0.18],
            ),
            Form::AshQueen => (
                [0.20, 0.09, 0.28],
                [0.39, 0.18, 0.52],
                [0.86, 0.64, 0.34],
                [0.85, 0.38, 1.0],
            ),
            Form::BoneExecutioner => (
                [0.66, 0.61, 0.48],
                [0.84, 0.79, 0.66],
                [0.31, 0.22, 0.16],
                [1.0, 0.38, 0.10],
            ),
            Form::CoffinGuard => (
                [0.25, 0.10, 0.09],
                [0.48, 0.22, 0.15],
                [0.68, 0.45, 0.24],
                [1.0, 0.31, 0.12],
            ),
            Form::ObsidianKnight => (
                [0.08, 0.11, 0.19],
                [0.20, 0.30, 0.46],
                [0.38, 0.62, 0.79],
                [0.35, 0.82, 1.0],
            ),
            Form::IronBastion => (
                [0.22, 0.21, 0.18],
                [0.43, 0.42, 0.34],
                [0.78, 0.57, 0.27],
                [1.0, 0.68, 0.19],
            ),
            Form::AshEater => (
                [0.18, 0.12, 0.25],
                [0.35, 0.20, 0.54],
                [0.65, 0.52, 0.84],
                [0.75, 0.32, 1.0],
            ),
            Form::GreyHunter => (
                [0.31, 0.36, 0.29],
                [0.49, 0.54, 0.41],
                [0.80, 0.79, 0.65],
                [0.76, 1.0, 0.34],
            ),
        };
        let surface = assets.load::<Image>(match f {
            Form::RotKing => "textures/arena/enemy-rot.jpg",
            Form::BoneExecutioner | Form::GreyHunter => "textures/arena/enemy-bone.jpg",
            Form::AshQueen | Form::AshEater => "textures/arena/enemy-cloth.jpg",
            _ => "textures/arena/enemy-iron.jpg",
        });
        let mut mat = |c: [f32; 3], metallic: f32, emissive: bool| {
            mats.add(StandardMaterial {
                base_color: Color::srgb(c[0], c[1], c[2]),
                base_color_texture: (!emissive && c[0] > 0.035).then(|| surface.clone()),
                metallic,
                perceptual_roughness: if metallic > 0.2 { 0.56 } else { 0.80 },
                emissive: if emissive {
                    Color::srgb(c[0], c[1], c[2]).to_linear() * 1.4
                } else {
                    LinearRgba::BLACK
                },
                ..default()
            })
        };
        Self {
            f,
            box_mesh: meshes.add(armor_block()),
            skull: meshes.add(skull_mesh()),
            executioner: meshes.add(executioner_blade()),
            rot_mantle: (f == Form::RotKing).then(|| meshes.add(rot_mantle_mesh())),
            ball: meshes.add(Sphere::new(0.5).mesh().uv(10, 6)),
            cylinder: meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(8)),
            cone: meshes.add(
                Cone {
                    radius: 0.5,
                    height: 1.,
                }
                .mesh()
                .resolution(6),
            ),
            ring: meshes.add(Torus::new(0.38, 0.5)),
            body: mat(body, 0.05, false),
            armor: mat(armor, 0.25, false),
            trim: mat(trim, 0.50, false),
            eyes: mat(glow, 0., true),
            hollow: mat([0.025, 0.022, 0.028], 0., false),
        }
    }
    fn add(
        &self,
        c: &mut ChildBuilder,
        name: &str,
        m: &Handle<Mesh>,
        mat: &Handle<StandardMaterial>,
        p: Vec3,
        s: Vec3,
        r: Quat,
    ) {
        c.spawn((
            Name::new(name.to_owned()),
            Mesh3d(m.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(p)
                .with_scale(s)
                .with_rotation(r),
        ));
        if self.f == Form::RotKing && name == "Chest seal" {
            c.spawn((
                Name::new("Exposed rot heart on animated chest"),
                KingCoreVisual,
                Mesh3d(self.ring.clone()),
                MeshMaterial3d(self.eyes.clone()),
                Transform::from_translation(p + Vec3::Z * 0.045)
                    .with_scale(Vec3::splat(0.39))
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                Visibility::Hidden,
            ));
        }
    }
    pub(super) fn mount(&self, commands: &mut Commands, joint: Entity, name: &str) {
        let f = self.f;
        let bone = f == Form::BoneExecutioner;
        let caster = matches!(f, Form::AshQueen | Form::AshEater);
        let heavy = matches!(
            f,
            Form::RotKing | Form::IronBastion | Form::CoffinGuard | Form::ObsidianKnight
        );
        let w = if f == Form::IronBastion {
            1.38
        } else if f == Form::RotKing {
            1.24
        } else if heavy {
            1.12
        } else if bone {
            0.72
        } else {
            0.9
        };
        let side = if name.ends_with("_l") { 1. } else { -1. };
        let id = Quat::IDENTITY;
        let v = Vec3::new;
        commands.entity(joint).with_children(|c| {
            let mut add = |n, m, mat, p, s, r| self.add(c, n, m, mat, p, s, r);
            let b = &self.box_mesh;
            let o = &self.ball;
            let y = &self.cylinder;
            let t = &self.cone;
            let ring = &self.ring;
            let skin = &self.body;
            let plate = &self.armor;
            let trim = &self.trim;
            let glow = &self.eyes;
            let dark = &self.hollow;
            let bone_surface = if bone { plate } else { trim };
            match name {
                "Head" => {
                    if bone || f == Form::GreyHunter {
                        add(
                            "Skull cranium",
                            &self.skull,
                            bone_surface,
                            v(0., 0.07, 0.015),
                            v(0.26, 0.25, 0.23),
                            id,
                        );
                        add(
                            "Skull jaw",
                            b,
                            bone_surface,
                            v(0., -0.045, 0.075),
                            v(0.15, 0.095, 0.15),
                            id,
                        );
                        for s in [-1., 1.] {
                            add(
                                "Hollow eye socket",
                                o,
                                dark,
                                v(s * 0.058, 0.069, 0.116),
                                v(0.09, 0.07, 0.045),
                                id,
                            );
                            add(
                                "Undead eye",
                                o,
                                glow,
                                v(s * 0.058, 0.07, 0.14),
                                v(0.026, 0.027, 0.025),
                                id,
                            );
                        }
                        if bone {
                            add(
                                "Nasal aperture",
                                t,
                                dark,
                                v(0., 0.014, 0.126),
                                v(0.041, 0.055, 0.027),
                                Quat::from_rotation_z(std::f32::consts::PI),
                            );
                            add(
                                "Fractured jaw seam",
                                b,
                                dark,
                                v(0., -0.052, 0.151),
                                v(0.11, 0.012, 0.019),
                                id,
                            );
                        }
                        if f == Form::GreyHunter {
                            add(
                                "Beast muzzle",
                                t,
                                trim,
                                v(0., -0.005, 0.16),
                                v(0.17, 0.21, 0.17),
                                Quat::from_rotation_x(FRAC_PI_2),
                            );
                            for s in [-1., 1.] {
                                add(
                                    "Hunter's swept antler",
                                    t,
                                    trim,
                                    v(s * 0.13, 0.23, -0.01),
                                    v(0.1, 0.30, 0.1),
                                    Quat::from_rotation_z(-0.45 * s),
                                );
                            }
                        }
                    } else if caster {
                        add(
                            "Hollow hood",
                            o,
                            plate,
                            v(0., 0.065, 0.),
                            v(0.36, 0.35, 0.34),
                            id,
                        );
                        add(
                            "Faceless shadow",
                            o,
                            dark,
                            v(0., 0.055, 0.132),
                            v(0.23, 0.23, 0.08),
                            id,
                        );
                        add(
                            "Arcane face crystal",
                            o,
                            glow,
                            v(0., 0.06, 0.185),
                            v(0.064, 0.14, 0.045),
                            id,
                        );
                        if f == Form::AshQueen {
                            for s in [-1., 1.] {
                                add(
                                    "Queen fan crown",
                                    t,
                                    trim,
                                    v(s * 0.19, 0.25, -0.025),
                                    v(0.11, 0.4, 0.09),
                                    Quat::from_rotation_z(-0.6 * s),
                                );
                            }
                            add(
                                "Queen crown spear",
                                t,
                                trim,
                                v(0., 0.27, -0.02),
                                v(0.14, 0.4, 0.09),
                                id,
                            );
                        } else {
                            add(
                                "Ash eater halo",
                                ring,
                                trim,
                                v(0., 0.20, -0.10),
                                v(0.62, 0.9, 0.62),
                                Quat::from_rotation_x(FRAC_PI_2),
                            );
                        }
                    } else {
                        let (x, h) = if f == Form::IronBastion {
                            (0.38, 0.28)
                        } else {
                            (0.29, 0.32)
                        };
                        add(
                            "Forged helmet",
                            y,
                            plate,
                            v(0., 0.09, 0.),
                            v(x, h, x * 0.86),
                            id,
                        );
                        add(
                            "Visor opening",
                            b,
                            dark,
                            v(0., 0.07, x * 0.42),
                            v(x * 0.76, 0.065, 0.06),
                            id,
                        );
                        add(
                            "Visor slit",
                            b,
                            glow,
                            v(0., 0.07, x * 0.46),
                            v(x * 0.61, 0.024, 0.018),
                            id,
                        );
                        if f == Form::RotKing {
                            add(
                                "Corroded crown",
                                y,
                                trim,
                                v(0., 0.23, 0.),
                                v(0.37, 0.08, 0.35),
                                id,
                            );
                            for i in 0..5 {
                                let a = i as f32 * TAU / 5.;
                                add(
                                    "Crown tooth",
                                    t,
                                    trim,
                                    v(a.cos() * 0.16, 0.32, a.sin() * 0.16),
                                    v(0.12, 0.22, 0.11),
                                    Quat::from_rotation_z(0.12 * a.cos()),
                                );
                            }
                        }
                        if f == Form::CoffinGuard {
                            add(
                                "Coffin hood crest",
                                t,
                                trim,
                                v(0., 0.25, -0.02),
                                v(0.22, 0.36, 0.24),
                                id,
                            );
                        }
                        if f == Form::ObsidianKnight {
                            for s in [-1., 1.] {
                                add(
                                    "Obsidian horns",
                                    t,
                                    trim,
                                    v(s * 0.15, 0.20, -0.03),
                                    v(0.085, 0.28, 0.09),
                                    Quat::from_rotation_z(-0.48 * s),
                                );
                            }
                        }
                        if f == Form::IronBastion {
                            add(
                                "Bastion face grille",
                                b,
                                trim,
                                v(0., -0.015, 0.16),
                                v(0.22, 0.10, 0.04),
                                id,
                            );
                        }
                    }
                }
                "spine_03" => {
                    if bone {
                        add(
                            "Sternum",
                            b,
                            trim,
                            v(0., 0.055, 0.095),
                            v(0.075, 0.31, 0.08),
                            id,
                        );
                        for i in 0..4 {
                            add(
                                "Skeleton rib arch",
                                ring,
                                plate,
                                v(0., 0.14 - i as f32 * 0.072, 0.),
                                v(0.40 - i as f32 * 0.025, 0.22, 0.26),
                                id,
                            );
                        }
                    } else {
                        add(
                            "Chest body",
                            o,
                            skin,
                            v(0., 0.025, 0.),
                            v(0.52 * w, 0.43, 0.29 * w),
                            id,
                        );
                        if caster {
                            for side in [-1., 1.] {
                                add(
                                    "Frayed rear cloak",
                                    b,
                                    skin,
                                    v(side * 0.15, -0.23, -0.18),
                                    v(0.30, 0.74, 0.055),
                                    Quat::from_rotation_z(side * 0.13),
                                );
                                add(
                                    "Cloak pointed hem",
                                    t,
                                    plate,
                                    v(side * 0.20, -0.64, -0.18),
                                    v(0.24, 0.27, 0.055),
                                    Quat::from_rotation_z(std::f32::consts::PI - side * 0.13),
                                );
                            }
                            add(
                                "Sorcerer collar",
                                ring,
                                trim,
                                v(0., 0.17, 0.),
                                v(0.60, 0.30, 0.40),
                                id,
                            );
                            add(
                                "Obsidian heart",
                                o,
                                glow,
                                v(0., 0.075, 0.14),
                                v(0.10, 0.14, 0.065),
                                id,
                            );
                            for s in [-1., 1.] {
                                add(
                                    "High mantle wing",
                                    t,
                                    plate,
                                    v(s * 0.22, 0.17, -0.03),
                                    v(0.18, 0.42, 0.18),
                                    Quat::from_rotation_z(-0.56 * s),
                                );
                            }
                        } else {
                            add(
                                "Forged cuirass",
                                y,
                                plate,
                                v(0., 0.025, 0.),
                                v(0.55 * w, 0.36, 0.31 * w),
                                id,
                            );
                            add(
                                "Chest heraldry",
                                b,
                                trim,
                                v(0., 0.04, 0.155 * w),
                                v(0.16 * w, 0.16, 0.065),
                                Quat::from_rotation_z(FRAC_PI_4),
                            );
                            add(
                                "Chest seal",
                                o,
                                glow,
                                v(0., 0.04, 0.20 * w),
                                v(0.085, 0.085, 0.04),
                                id,
                            );
                            if let Some(mantle) = &self.rot_mantle {
                                add(
                                    "Ancient root mantle",
                                    mantle,
                                    trim,
                                    v(0., 0.03, 0.),
                                    Vec3::ONE,
                                    id,
                                );
                                for s in [-1., 1.] {
                                    add(
                                        "Rot spike",
                                        t,
                                        trim,
                                        v(s * 0.22, 0.18, -0.11),
                                        v(0.12, 0.31, 0.12),
                                        Quat::from_rotation_z(-0.4 * s),
                                    );
                                }
                            }
                        }
                    }
                }
                "neck_01" => add(
                    "Neck",
                    y,
                    if bone { plate } else { skin },
                    v(0., 0.035, 0.),
                    v(0.13 * w, 0.16, 0.13 * w),
                    id,
                ),
                "spine_01" => add(
                    "Waist",
                    y,
                    if bone { plate } else { skin },
                    v(0., 0.035, 0.),
                    v(if bone { 0.12 } else { 0.29 * w }, 0.22, 0.22 * w),
                    id,
                ),
                "spine_02" => add(
                    "Abdomen",
                    y,
                    if bone { plate } else { skin },
                    v(0., 0.035, 0.),
                    v(0.30 * w, 0.23, 0.23 * w),
                    id,
                ),
                "pelvis" => {
                    add(
                        "Pelvic armor",
                        y,
                        plate,
                        v(0., -0.015, 0.),
                        v(0.38 * w, 0.24, 0.28 * w),
                        id,
                    );
                    if caster || f == Form::RotKing {
                        for s in [-1., 1.] {
                            add(
                                "Hanging mantle panel",
                                b,
                                plate,
                                v(s * 0.16, -0.26, -0.1),
                                v(0.24, 0.50, 0.08),
                                Quat::from_rotation_z(0.16 * s),
                            );
                        }
                    }
                }
                "upperarm_l" | "upperarm_r" => {
                    add(
                        "Upper arm",
                        y,
                        if bone { plate } else { skin },
                        v(0., 0.12, 0.),
                        v(0.12 * w, 0.25, 0.12 * w),
                        id,
                    );
                    if heavy {
                        add(
                            "Massive shoulder plate",
                            o,
                            plate,
                            v(0., 0.025, 0.),
                            v(0.38 * w, 0.31, 0.38 * w),
                            id,
                        );
                        add(
                            "Shoulder spike",
                            t,
                            trim,
                            v(0., -0.12, 0.),
                            v(0.16, 0.28, 0.16),
                            Quat::from_rotation_x(std::f32::consts::PI),
                        );
                    } else if caster {
                        add(
                            "Mantle sleeve",
                            t,
                            plate,
                            v(0., 0.10, 0.),
                            v(0.24, 0.33, 0.24),
                            Quat::from_rotation_x(std::f32::consts::PI),
                        );
                    }
                }
                "lowerarm_l" | "lowerarm_r" => {
                    add(
                        "Forearm",
                        y,
                        if bone { plate } else { skin },
                        v(0., 0.124, 0.),
                        v(0.12 * w, 0.24, 0.12 * w),
                        id,
                    );
                    if heavy || caster {
                        add(
                            "Forearm gauntlet",
                            y,
                            plate,
                            v(0., 0.15, 0.),
                            v(0.18 * w, 0.19, 0.18 * w),
                            id,
                        );
                        add(
                            "Cuff band",
                            y,
                            trim,
                            v(0., 0.225, 0.),
                            v(0.20 * w, 0.040, 0.20 * w),
                            id,
                        );
                    }
                }
                "hand_l" | "hand_r" => {
                    add(
                        "Clasped hand",
                        o,
                        plate,
                        v(0., 0.055, 0.),
                        v(0.12 * w, 0.15, 0.11 * w),
                        id,
                    );
                    if f == Form::GreyHunter {
                        for i in [-1., 0., 1.] {
                            add(
                                "Beast claws",
                                t,
                                trim,
                                v(0.045 * i, 0.095, 0.17),
                                v(0.045, 0.29, 0.045),
                                Quat::from_rotation_x(FRAC_PI_2),
                            );
                        }
                    } else if name == "hand_r" {
                        let rot = Quat::from_rotation_x(FRAC_PI_2);
                        let staff = caster;
                        let length = if f == Form::RotKing {
                            1.30
                        } else if f == Form::IronBastion {
                            0.68
                        } else {
                            1.02
                        };
                        add(
                            "Weapon shaft",
                            y,
                            dark,
                            v(0., 0.045, length * 0.36),
                            v(0.075, length, 0.075),
                            rot,
                        );
                        if staff {
                            add(
                                "Staff head ring",
                                ring,
                                trim,
                                v(0., 0.04, length * 0.88),
                                v(0.35, 0.5, 0.35),
                                rot,
                            );
                            add(
                                "Staff floating core",
                                o,
                                glow,
                                v(0., 0.04, length * 0.88),
                                v(0.22, 0.22, 0.22),
                                id,
                            );
                        } else if f == Form::IronBastion {
                            add(
                                "Iron maul head",
                                y,
                                plate,
                                v(0., 0.04, length * 0.82),
                                v(0.32, 0.30, 0.32),
                                rot,
                            );
                            add(
                                "Hammer stud",
                                o,
                                trim,
                                v(0., 0.04, length),
                                v(0.14, 0.14, 0.14),
                                id,
                            );
                        } else if f == Form::RotKing || f == Form::ObsidianKnight {
                            add(
                                "Broad greatblade",
                                b,
                                plate,
                                v(0., 0.04, length * 0.64),
                                v(0.10, 0.30, length * 0.64),
                                id,
                            );
                            add(
                                "Greatblade tip",
                                t,
                                trim,
                                v(0., 0.04, length * 0.99),
                                v(0.10, 0.29, 0.30),
                                rot,
                            );
                            add(
                                "Blade glowing spine",
                                b,
                                glow,
                                v(0.056, 0.04, length * 0.62),
                                v(0.014, 0.05, length * 0.60),
                                id,
                            );
                            add(
                                "Greatblade crossguard",
                                b,
                                trim,
                                v(0., 0.04, 0.23),
                                v(0.14, 0.48, 0.085),
                                id,
                            );
                        } else if bone {
                            add(
                                "Curved executioner blade",
                                &self.executioner,
                                trim,
                                v(0., 0.18, length * 0.81),
                                v(0.12, 0.80, 0.59),
                                id,
                            );
                        } else {
                            add(
                                "Executioner axe cheek",
                                b,
                                plate,
                                v(0., 0.19, length * 0.82),
                                v(0.10, 0.49, 0.33),
                                id,
                            );
                            add(
                                "Axe cutting edge",
                                b,
                                trim,
                                v(0., 0.40, length * 0.82),
                                v(0.11, 0.065, 0.38),
                                id,
                            );
                        }
                    }
                }
                "thigh_l" | "thigh_r" => {
                    add(
                        "Thigh",
                        y,
                        if bone { plate } else { skin },
                        v(0., 0.19, 0.),
                        v(0.15 * w, 0.39, 0.16 * w),
                        id,
                    );
                    if heavy {
                        add(
                            "Leg plate",
                            y,
                            plate,
                            v(0., 0.17, 0.),
                            v(0.20 * w, 0.27, 0.20 * w),
                            id,
                        );
                    }
                    if caster {
                        add(
                            "Split robe panel",
                            b,
                            plate,
                            v(side * 0.035, 0.18, 0.07),
                            v(0.20, 0.43, 0.07),
                            id,
                        );
                    }
                }
                "calf_l" | "calf_r" => {
                    add(
                        "Shin",
                        y,
                        if bone { plate } else { skin },
                        v(0., 0.22, 0.),
                        v(0.12 * w, 0.47, 0.12 * w),
                        id,
                    );
                    if heavy || caster {
                        add(
                            "Greave",
                            y,
                            plate,
                            v(0., 0.20, 0.),
                            v(0.17 * w, 0.33, 0.18 * w),
                            id,
                        );
                    }
                }
                "foot_l" | "foot_r" => add(
                    "Boot",
                    o,
                    plate,
                    v(0., 0.08, 0.),
                    v(0.15 * w, 0.25, 0.15 * w),
                    id,
                ),
                _ => {}
            }
        });
    }
}

#[derive(Component)]
pub(in super::super) struct KingCoreVisual;
