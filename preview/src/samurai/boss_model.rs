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

/// A bearded axe: narrow haft neck, long curved cutting edge and a low
/// beard projecting toward the grip. Dimensions are local metres, shaft +Z.
/// Work the steel bevel into the mesh itself so the cutting edge stays bright
/// despite the dark hammered cheek. A single flat-shaded tinted art mesh.
fn executioner_blade() -> Mesh {
    // yz silhouette ordered around the perimeter; x is thickness. The outer
    // cutting arc is specifically vertices 3..7; the thin neck is near y=0.
    let perimeter = [
        (0.00, -0.13),
        (0.16, -0.17),
        (0.31, -0.31),
        (0.49, -0.36),
        (0.56, -0.26),
        (0.61, -0.08),
        (0.58, 0.13),
        (0.50, 0.30),
        (0.30, 0.20),
        (0.10, 0.13),
        (0.00, 0.10),
    ];
    let center = Vec3::new(0.0, 0.27, -0.015);
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, tint: [f32; 4]| {
        if (b - a).cross(c - a).dot(out) < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
            colors.push(tint);
        }
    };
    let p = |i: usize, sign: f32, inner: bool| {
        let (y, z) = perimeter[i];
        let v = Vec3::new(0.0, y, z);
        let v = if inner {
            center + (v - center) * 0.83
        } else {
            v
        };
        Vec3::new(sign * if inner { 0.040 } else { 0.007 }, v.y, v.z)
    };
    for k in 0..perimeter.len() {
        let j = (k + 1) % perimeter.len();
        let cutting = (3..7).contains(&k);
        let cheek = [0.34 + (k % 3) as f32 * 0.035, 0.36, 0.39, 1.];
        let bevel = if cutting {
            [1., 0.96, 0.87, 1.]
        } else {
            [0.49, 0.42, 0.35, 1.]
        };
        for sign in [-1.0, 1.0] {
            let a = p(k, sign, true);
            let b = p(j, sign, true);
            let c = p(j, sign, false);
            let d = p(k, sign, false);
            let face = Vec3::X * sign;
            tri(
                Vec3::new(sign * 0.040, center.y, center.z),
                a,
                b,
                face,
                cheek,
            );
            tri(a, b, c, face, bevel);
            tri(a, c, d, face, bevel);
        }
        let a = p(k, -1.0, false);
        let b = p(j, -1.0, false);
        let c = p(j, 1.0, false);
        let d = p(k, 1.0, false);
        let v = (a + b + c + d) * 0.25 - center;
        let out = Vec3::new(0.0, v.y, v.z);
        tri(a, b, c, out, bevel);
        tri(a, c, d, out, bevel);
    }
    debug_assert_eq!(positions.len(), perimeter.len() * 8 * 3);
    let uv: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.36) / 0.66, p[1] / 0.61])
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Small pleated, ragged cloth panel (12 triangles). It has a real torn
/// hem silhouette rather than a stack of armor rectangles, and is rigidly
/// attached to the animated pelvis. Front and back share double-sided cloth.
fn executioner_rag() -> Mesh {
    let rows = [
        [
            Vec3::new(-0.45, 0., 0.),
            Vec3::new(-0.16, 0., 0.07),
            Vec3::new(0.16, 0., -0.045),
            Vec3::new(0.45, 0., 0.),
        ],
        [
            Vec3::new(-0.51, -0.46, 0.03),
            Vec3::new(-0.20, -0.51, 0.12),
            Vec3::new(0.18, -0.45, -0.07),
            Vec3::new(0.53, -0.49, 0.03),
        ],
        [
            Vec3::new(-0.54, -0.86, 0.10),
            Vec3::new(-0.22, -1.00, 0.16),
            Vec3::new(0.20, -0.67, -0.05),
            Vec3::new(0.50, -0.92, 0.10),
        ],
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uv = Vec::new();
    let mut colors = Vec::new();
    for r in 0..2 {
        for k in 0..3 {
            let a = rows[r][k];
            let b = rows[r][k + 1];
            let c = rows[r + 1][k + 1];
            let d = rows[r + 1][k];
            for tri in [[a, c, b], [a, d, c]] {
                let n = (tri[1] - tri[0])
                    .cross(tri[2] - tri[0])
                    .normalize_or_zero()
                    .to_array();
                for p in tri {
                    positions.push(p.to_array());
                    normals.push(n);
                    uv.push([(p.x + 0.54) / 1.07, -p.y]);
                    let t = 0.66 + 0.32 * (-p.y);
                    colors.push([t, (t * 0.93), t * 0.84, 1.]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Queen-specific garment shell. Elliptical folded cloth with an optional
/// open front, no capped cylinders or rigid robot plates. Each of the few
/// rings is authored in joint-local coordinates; the existing joint animates
/// the complete panel. Last-ring hem scalloping is intentionally bounded.
fn queen_shell(rows: &[[f32; 4]], opening: f32, segments: usize, pleats: f32, hem: f32) -> Mesh {
    let point = |r: usize, k: usize| {
        let [y, rx, rz, shift] = rows[r];
        let angle = opening + (TAU - 2. * opening) * k as f32 / segments as f32;
        let fold = 1. + pleats * (angle * 5.).cos() * (r as f32 / (rows.len() - 1) as f32);
        Vec3::new(
            rx * fold * angle.sin(),
            y + if r == rows.len() - 1 {
                hem * (angle * 3.).cos()
            } else {
                0.
            },
            shift + rz * fold * angle.cos(),
        )
    };
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uv = Vec::new();
    let mut colors = Vec::new();
    for r in 0..rows.len() - 1 {
        for k in 0..segments {
            let a = point(r, k);
            let b = point(r, k + 1);
            let c = point(r + 1, k + 1);
            let d = point(r + 1, k);
            let tint = 0.76 + 0.22 * ((k as f32 * TAU / segments as f32) * 5.).cos().abs();
            for mut tri in [
                [(a, r, k), (b, r, k + 1), (c, r + 1, k + 1)],
                [(a, r, k), (c, r + 1, k + 1), (d, r + 1, k)],
            ] {
                let v = (a + b + c + d) * 0.25;
                let out = Vec3::new(v.x, 0., v.z - (rows[r][3] + rows[r + 1][3]) * 0.5);
                if (tri[1].0 - tri[0].0).cross(tri[2].0 - tri[0].0).dot(out) < 0. {
                    tri.swap(1, 2);
                }
                let n = (tri[1].0 - tri[0].0)
                    .cross(tri[2].0 - tri[0].0)
                    .normalize_or_zero()
                    .to_array();
                for (p, r, k) in tri {
                    positions.push(p.to_array());
                    normals.push(n);
                    uv.push([
                        k as f32 / segments as f32,
                        r as f32 / (rows.len() - 1) as f32,
                    ]);
                    colors.push([tint, tint, tint, 1.]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Hollow scalloped metal circlet. Tall central fleur-like crest, two side
/// points and a lower rear, rather than a helmet with three straight spikes.
fn queen_crown() -> Mesh {
    let n = 20;
    let point = |k: usize, inner: bool, top: bool| {
        let k = k % n;
        let a = TAU * k as f32 / n as f32;
        let front = a.cos().max(0.);
        let y = if top {
            0.235
                + 0.045 * front
                + if k == 0 {
                    0.15
                } else if k == 3 || k == n - 3 {
                    0.103
                } else if k == 6 || k == n - 6 {
                    0.075
                } else {
                    0.0
                }
        } else {
            0.165
        };
        let radius = if inner { 0.87 } else { 1.0 };
        let (rx, rz) = if top { (0.225, 0.190) } else { (0.180, 0.160) };
        Vec3::new(radius * rx * a.sin(), y, radius * rz * a.cos() - 0.012)
    };
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    for k in 0..n {
        let j = k + 1;
        let [a, b, c, d] = [
            point(k, false, false),
            point(j, false, false),
            point(j, false, true),
            point(k, false, true),
        ];
        let [e, f, g, h] = [
            point(k, true, false),
            point(j, true, false),
            point(j, true, true),
            point(k, true, true),
        ];
        for (quad, tint) in [
            ([a, b, c, d], 0.80),
            ([e, h, g, f], 0.60),
            ([d, c, g, h], 1.),
            ([a, e, f, b], 0.62),
        ] {
            for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let norm = (tri[1] - tri[0])
                    .cross(tri[2] - tri[0])
                    .normalize_or_zero()
                    .to_array();
                for p in tri {
                    positions.push(p.to_array());
                    normals.push(norm);
                    colors.push([tint, tint, tint * 0.94, 1.]);
                }
            }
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

/// Open, eight-point scepter frame: focal crystal remains separate and in
/// precisely the original socket center. Thin gold rays frame it; there is
/// no opaque disk that could conceal the charged jewel.
fn queen_scepter() -> Mesh {
    let n = 16;
    let point = |k: usize, inner: bool, front: bool| {
        let k = k % n;
        let a = TAU * k as f32 / n as f32;
        let r = if inner {
            0.135
        } else if k % 4 == 0 {
            0.245
        } else if k % 2 == 0 {
            0.188
        } else {
            0.163
        };
        Vec3::new(
            r * a.sin(),
            1.15 * r * a.cos(),
            if front { 0.028 } else { -0.028 },
        )
    };
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for k in 0..n {
        let j = k + 1;
        let [a, b, c, d] = [
            point(k, false, true),
            point(j, false, true),
            point(j, true, true),
            point(k, true, true),
        ];
        let [e, f, g, h] = [
            point(k, false, false),
            point(j, false, false),
            point(j, true, false),
            point(k, true, false),
        ];
        for quad in [[a, d, c, b], [e, f, g, h], [a, b, f, e], [d, h, g, c]] {
            for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let norm = (tri[1] - tri[0])
                    .cross(tri[2] - tri[0])
                    .normalize_or_zero()
                    .to_array();
                for p in tri {
                    positions.push(p.to_array());
                    normals.push(norm);
                }
            }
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

/// Octahedral magic jewel, used at the staff and crown; crisp facets keep
/// the focal point visible in the distant isometric combat camera.
fn queen_crystal() -> Mesh {
    let equator = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for i in 0..4 {
        for mut tri in [
            [Vec3::Y, equator[i], equator[(i + 1) % 4]],
            [Vec3::NEG_Y, equator[(i + 1) % 4], equator[i]],
        ] {
            let out = tri[0] + tri[1] + tri[2];
            if (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(out) < 0. {
                tri.swap(1, 2);
            }
            let n = (tri[1] - tri[0])
                .cross(tri[2] - tri[0])
                .normalize_or_zero()
                .to_array();
            for p in tri {
                positions.push(p.to_array());
                normals.push(n);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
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
    rot_roots(&paths, [0.107, 0.071, 0.038, 0.004])
}

fn rot_roots(paths: &[[Vec3; 4]], radii: [f32; 4]) -> Mesh {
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

/// Split, asymmetric root crown; open to the front, not a helmet cylinder.
fn rot_crown() -> Mesh {
    let v = Vec3::new;
    rot_roots(
        &[
            [
                v(-0.15, 0.10, -0.01),
                v(-0.23, 0.26, -0.02),
                v(-0.30, 0.38, 0.015),
                v(-0.23, 0.49, 0.05),
            ],
            [
                v(0.15, 0.10, -0.02),
                v(0.22, 0.24, -0.05),
                v(0.31, 0.32, -0.09),
                v(0.27, 0.46, -0.08),
            ],
            [
                v(-0.055, 0.18, -0.10),
                v(-0.10, 0.32, -0.17),
                v(-0.07, 0.46, -0.20),
                v(0.026, 0.57, -0.15),
            ],
            [
                v(0.06, 0.18, -0.10),
                v(0.14, 0.30, -0.20),
                v(0.13, 0.40, -0.27),
                v(0.09, 0.47, -0.29),
            ],
            [
                v(-0.10, 0.13, 0.10),
                v(-0.18, 0.26, 0.14),
                v(-0.17, 0.35, 0.16),
                v(-0.10, 0.40, 0.12),
            ],
        ],
        [0.066, 0.046, 0.025, 0.003],
    )
}

/// Serrated, ridged piece of bark, local +Y length and +Z ridgeline.
fn rot_bark() -> Mesh {
    let outline = [
        (-0.31, -0.49),
        (-0.42, -0.19),
        (-0.34, 0.08),
        (-0.47, 0.24),
        (-0.20, 0.48),
        (0.10, 0.41),
        (0.31, 0.53),
        (0.44, 0.16),
        (0.32, -0.08),
        (0.43, -0.28),
        (0.12, -0.43),
        (-0.05, -0.35),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, shade: f32| {
        if (b - a).cross(c - a).dot(out) < 0. {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
            colors.push([shade, shade * 0.88, shade * 0.65, 1.]);
        }
    };
    for i in 0..outline.len() {
        let j = (i + 1) % outline.len();
        let p = |k: usize, z: f32| Vec3::new(outline[k].0, outline[k].1, z);
        let a = p(i, 0.0);
        let b = p(j, 0.0);
        let c = p(j, -0.16);
        let d = p(i, -0.16);
        let shade = 0.63 + ((i * 5) % 7) as f32 * 0.05;
        tri(a, b, Vec3::new(-0.08, 0.04, 0.5), Vec3::Z, shade);
        tri(c, d, Vec3::new(0., 0., -0.16), Vec3::NEG_Z, 0.62);
        let out = (a + b) * 0.5;
        tri(a, c, b, out, shade * 0.80);
        tri(a, d, c, out, shade * 0.80);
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

/// Chipped two-edged rootblade. Shaft remains +Z; tip reaches the original
/// greatblade's 1.44m socket extent, broad faces cut from a single mesh.
fn rot_blade() -> Mesh {
    let outline = [
        (-0.105, 0.30),
        (-0.18, 0.46),
        (-0.145, 0.67),
        (-0.20, 0.83),
        (-0.14, 1.10),
        (-0.17, 1.23),
        (0., 1.43),
        (0.13, 1.23),
        (0.17, 1.06),
        (0.12, 0.90),
        (0.19, 0.67),
        (0.13, 0.43),
        (0.10, 0.30),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, tint: [f32; 4]| {
        if (b - a).cross(c - a).dot(out) < 0. {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
            colors.push(tint);
        }
    };
    let mid = Vec3::new(0., 0., 0.79);
    for sign in [-1., 1.] {
        for i in 0..outline.len() {
            let j = (i + 1) % outline.len();
            let point = |k: usize, edge: bool| {
                let v = Vec3::new(0., outline[k].0, outline[k].1);
                if edge {
                    v + Vec3::X * sign * 0.010
                } else {
                    mid + (v - mid) * 0.79 + Vec3::X * sign * 0.059
                }
            };
            let a = point(i, true);
            let b = point(j, true);
            let c = point(j, false);
            let d = point(i, false);
            let edge = [0.78, 0.83, 0.68, 1.];
            tri(a, b, c, Vec3::X * sign, edge);
            tri(a, c, d, Vec3::X * sign, edge);
            tri(
                d,
                c,
                mid + Vec3::X * sign * 0.074,
                Vec3::X * sign,
                [0.37, 0.44, 0.28, 1.],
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
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

struct RotGear {
    mantle: Handle<Mesh>,
    crown: Handle<Mesh>,
    bark: Handle<Mesh>,
    blade: Handle<Mesh>,
    heart: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
}

/// Wedge muzzle with long snout, broad cheek and narrow nose; +Z is forward.
fn hunter_muzzle() -> Mesh {
    let rows = [
        (0.025, 0.12, 0.105, 0.035),
        (0.14, 0.112, 0.083, 0.014),
        (0.25, 0.080, 0.056, -0.010),
        (0.31, 0.048, 0.036, -0.018),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let point = |i: usize, k: usize| {
        let (z, rx, ry, shift) = rows[i];
        let angle = TAU * k as f32 / 8.;
        Vec3::new(rx * angle.cos(), shift + ry * angle.sin(), z)
    };
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3| {
        if (b - a).cross(c - a).dot(out) < 0. {
            std::mem::swap(&mut b, &mut c);
        }
        let n = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(n);
        }
    };
    for r in 0..rows.len() - 1 {
        for k in 0..8 {
            let j = (k + 1) % 8;
            let a = point(r, k);
            let b = point(r, j);
            let c = point(r + 1, j);
            let d = point(r + 1, k);
            let out = (a + b + c + d) * 0.25
                - Vec3::new(
                    0.,
                    (rows[r].3 + rows[r + 1].3) * 0.5,
                    (rows[r].0 + rows[r + 1].0) * 0.5,
                );
            tri(a, b, c, out);
            tri(a, c, d, out);
        }
    }
    for k in 0..8 {
        tri(
            Vec3::new(0., rows[3].3, rows[3].0),
            point(3, k),
            point(3, (k + 1) % 8),
            Vec3::Z,
        );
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
fn hunter_claw() -> Mesh {
    // Same +Z socket extent as original straight cone (0.315m).
    rot_roots(
        &[[
            Vec3::new(0., 0., 0.035),
            Vec3::new(0., 0.013, 0.16),
            Vec3::new(0., -0.007, 0.25),
            Vec3::new(0., -0.047, 0.313),
        ]],
        [0.026, 0.021, 0.013, 0.002],
    )
}
fn hunter_antlers() -> Mesh {
    let v = Vec3::new;
    rot_roots(
        &[
            [
                v(-0.09, 0.13, -0.04),
                v(-0.19, 0.26, -0.08),
                v(-0.25, 0.38, -0.12),
                v(-0.19, 0.47, -0.14),
            ],
            [
                v(-0.19, 0.26, -0.08),
                v(-0.25, 0.29, -0.03),
                v(-0.31, 0.34, 0.02),
                v(-0.37, 0.39, 0.03),
            ],
            [
                v(0.10, 0.14, -0.04),
                v(0.18, 0.27, -0.09),
                v(0.25, 0.34, -0.14),
                v(0.34, 0.40, -0.11),
            ],
        ],
        [0.038, 0.030, 0.018, 0.003],
    )
}
struct HunterGear {
    muzzle: Handle<Mesh>,
    rough: Handle<Mesh>,
    claw: Handle<Mesh>,
    antlers: Handle<Mesh>,
    fur: Handle<StandardMaterial>,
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

struct BoneGear {
    blade: Handle<Mesh>,
    rag: Handle<Mesh>,
    iron: Handle<StandardMaterial>,
    edge: Handle<StandardMaterial>,
    cloth: Handle<StandardMaterial>,
}

struct QueenGear {
    hood: Handle<Mesh>,
    crown: Handle<Mesh>,
    bodice: Handle<Mesh>,
    mantle: Handle<Mesh>,
    robe: Handle<Mesh>,
    sleeve: Handle<Mesh>,
    scepter: Handle<Mesh>,
    crystal: Handle<Mesh>,
    cloth: Handle<StandardMaterial>,
    velvet: Handle<StandardMaterial>,
    silk: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
}

// The ritual sorcerer uses worn cloth and broken steel, not the
// Queen's symmetrical gilded mantle. The geometry is decorative only.
struct AshGear {
    hood: Handle<Mesh>,
    robe: Handle<Mesh>,
    rag: Handle<Mesh>,
    crystal: Handle<Mesh>,
    cloth: Handle<StandardMaterial>,
    leather: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
}
pub(super) struct Sculpt {
    f: Form,
    box_mesh: Handle<Mesh>,
    skull: Handle<Mesh>,
    bone_gear: Option<BoneGear>,
    queen_gear: Option<QueenGear>,
    ash_gear: Option<AshGear>,
    hunter_gear: Option<HunterGear>,
    rot_gear: Option<RotGear>,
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
                [0.17, 0.23, 0.12],
                [0.37, 0.43, 0.22],
                [0.53, 0.40, 0.21],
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
                [0.12, 0.12, 0.18],
                [0.24, 0.22, 0.33],
                [0.47, 0.47, 0.61],
                [0.56, 0.67, 1.0],
            ),
            Form::GreyHunter => (
                [0.27, 0.29, 0.26],
                [0.40, 0.42, 0.37],
                [0.75, 0.71, 0.60],
                [0.86, 0.92, 0.42],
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
        let body = mat(body, 0.05, false);
        let armor = mat(armor, 0.25, false);
        let trim = mat(trim, 0.50, false);
        let eyes = mat(glow, 0., true);
        let hollow = mat([0.025, 0.022, 0.028], 0., false);
        drop(mat);
        let bone_gear = (f == Form::BoneExecutioner).then(|| {
            let iron_tex = assets.load::<Image>("textures/arena/enemy-iron.jpg");
            let cloth_tex = assets.load::<Image>("textures/arena/enemy-cloth.jpg");
            let iron = mats.add(StandardMaterial {
                base_color: Color::srgb(0.27, 0.26, 0.24),
                base_color_texture: Some(iron_tex.clone()),
                metallic: 0.66,
                perceptual_roughness: 0.68,
                ..default()
            });
            let edge = mats.add(StandardMaterial {
                base_color: Color::srgb(0.65, 0.66, 0.65),
                base_color_texture: Some(iron_tex),
                metallic: 0.64,
                perceptual_roughness: 0.45,
                ..default()
            });
            let cloth = mats.add(StandardMaterial {
                base_color: Color::srgb(0.30, 0.13, 0.12),
                base_color_texture: Some(cloth_tex),
                metallic: 0.,
                perceptual_roughness: 0.96,
                cull_mode: None,
                ..default()
            });
            BoneGear {
                blade: meshes.add(executioner_blade()),
                rag: meshes.add(executioner_rag()),
                iron,
                edge,
                cloth,
            }
        });
        let queen_gear = (f == Form::AshQueen).then(|| {
            let cloth_tex = assets.load::<Image>("textures/arena/enemy-cloth.jpg");
            let iron_tex = assets.load::<Image>("textures/arena/enemy-iron.jpg");
            let mut fabric = |c: Color| {
                mats.add(StandardMaterial {
                    base_color: c,
                    base_color_texture: Some(cloth_tex.clone()),
                    perceptual_roughness: 0.92,
                    cull_mode: None,
                    ..default()
                })
            };
            let cloth = fabric(Color::srgb(0.26, 0.12, 0.32));
            let velvet = fabric(Color::srgb(0.14, 0.07, 0.22));
            let silk = fabric(Color::srgb(0.44, 0.25, 0.52));
            drop(fabric);
            let gold = mats.add(StandardMaterial {
                base_color: Color::srgb(0.77, 0.60, 0.32),
                base_color_texture: Some(iron_tex),
                metallic: 0.61,
                perceptual_roughness: 0.48,
                cull_mode: None,
                ..default()
            });
            QueenGear {
                hood: meshes.add(queen_shell(
                    &[
                        [-0.105, 0.18, 0.16, -0.01],
                        [0.06, 0.185, 0.19, -0.018],
                        [0.178, 0.135, 0.145, -0.025],
                        [0.255, 0.045, 0.055, -0.045],
                    ],
                    0.78,
                    14,
                    0.035,
                    0.0,
                )),
                crown: meshes.add(queen_crown()),
                bodice: meshes.add(queen_shell(
                    &[
                        [-0.235, 0.145, 0.115, 0.],
                        [-0.105, 0.16, 0.13, 0.008],
                        [0.05, 0.225, 0.16, 0.014],
                        [0.18, 0.225, 0.14, 0.],
                    ],
                    0.,
                    16,
                    0.035,
                    0.,
                )),
                mantle: meshes.add(queen_shell(
                    &[
                        [0.215, 0.18, 0.16, -0.01],
                        [0.15, 0.31, 0.23, -0.025],
                        [0.025, 0.37, 0.27, -0.035],
                        [-0.19, 0.28, 0.23, -0.09],
                    ],
                    0.86,
                    16,
                    0.08,
                    0.05,
                )),
                // Front open with flared, uneven hem. Lowest y is -.68,
                // bounded relative to pelvis height; skirt remains art only.
                robe: meshes.add(queen_shell(
                    &[
                        [0.035, 0.20, 0.15, 0.],
                        [-0.18, 0.27, 0.20, -0.015],
                        [-0.41, 0.35, 0.24, -0.04],
                        [-0.64, 0.43, 0.30, -0.065],
                    ],
                    0.43,
                    18,
                    0.085,
                    0.035,
                )),
                sleeve: meshes.add(queen_shell(
                    &[
                        [-0.018, 0.137, 0.13, 0.],
                        [0.08, 0.15, 0.13, 0.],
                        [0.22, 0.16, 0.15, 0.],
                    ],
                    0.,
                    12,
                    0.08,
                    0.024,
                )),
                scepter: meshes.add(queen_scepter()),
                crystal: meshes.add(queen_crystal()),
                cloth,
                velvet,
                silk,
                gold,
            }
        });
        let ash_gear = (f == Form::AshEater).then(|| {
            let ct = assets.load::<Image>("textures/arena/enemy-cloth.jpg");
            let it = assets.load::<Image>("textures/arena/enemy-iron.jpg");
            let mut fabric = |color| {
                mats.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(ct.clone()),
                    perceptual_roughness: 0.94,
                    cull_mode: None,
                    ..default()
                })
            };
            let cloth = fabric(Color::srgb(0.19, 0.17, 0.24));
            let leather = fabric(Color::srgb(0.28, 0.23, 0.28));
            drop(fabric);
            let iron = mats.add(StandardMaterial {
                base_color: Color::srgb(0.47, 0.46, 0.53),
                base_color_texture: Some(it),
                metallic: 0.56,
                perceptual_roughness: 0.76,
                ..default()
            });
            AshGear {
                hood: meshes.add(queen_shell(
                    &[
                        [-0.115, 0.19, 0.16, -0.01],
                        [0.06, 0.18, 0.195, -0.015],
                        [0.20, 0.14, 0.155, -0.035],
                        [0.34, 0.035, 0.06, -0.09],
                    ],
                    0.77,
                    14,
                    0.075,
                    0.045,
                )),
                robe: meshes.add(queen_shell(
                    &[
                        [0.035, 0.19, 0.145, 0.],
                        [-0.13, 0.23, 0.19, 0.],
                        [-0.36, 0.29, 0.22, -0.03],
                        [-0.50, 0.34, 0.27, -0.06],
                    ],
                    0.52,
                    16,
                    0.16,
                    0.078,
                )),
                rag: meshes.add(executioner_rag()),
                crystal: meshes.add(queen_crystal()),
                cloth,
                leather,
                iron,
            }
        });
        let hunter_gear = (f == Form::GreyHunter).then(|| HunterGear {
            muzzle: meshes.add(hunter_muzzle()),
            rough: meshes.add(queen_shell(
                &[
                    [0.17, 0.12, 0.13, 0.],
                    [0.06, 0.20, 0.18, 0.],
                    [-0.06, 0.25, 0.22, -0.015],
                    [-0.20, 0.22, 0.19, -0.035],
                ],
                0.,
                14,
                0.24,
                0.11,
            )),
            claw: meshes.add(hunter_claw()),
            antlers: meshes.add(hunter_antlers()),
            fur: mats.add(StandardMaterial {
                base_color: Color::srgb(0.30, 0.33, 0.29),
                base_color_texture: Some(assets.load("textures/arena/enemy-cloth.jpg")),
                perceptual_roughness: 0.99,
                cull_mode: None,
                ..default()
            }),
        });
        Self {
            f,
            box_mesh: meshes.add(armor_block()),
            skull: meshes.add(skull_mesh()),
            bone_gear,
            queen_gear,
            ash_gear,
            hunter_gear,
            rot_gear: (f == Form::RotKing).then(|| RotGear {
                mantle: meshes.add(rot_mantle_mesh()),
                crown: meshes.add(rot_crown()),
                bark: meshes.add(rot_bark()),
                blade: meshes.add(rot_blade()),
                heart: meshes.add(queen_crystal()),
                steel: mats.add(StandardMaterial {
                    base_color: Color::srgb(0.72, 0.73, 0.59),
                    metallic: 0.54,
                    perceptual_roughness: 0.65,
                    ..default()
                }),
            }),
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
            body,
            armor,
            trim,
            eyes,
            hollow,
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
                Transform::from_translation(p + Vec3::Z * 0.082)
                    .with_scale(Vec3::splat(0.46))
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
            0.84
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
                    if bone {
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
                            if let Some(gear) = &self.bone_gear {
                                // Broken execution helm, visibly open skull and eyes.
                                add(
                                    "Battered skull cap",
                                    b,
                                    &gear.iron,
                                    v(0., 0.183, -0.004),
                                    v(0.29, 0.090, 0.25),
                                    Quat::from_rotation_z(-0.09),
                                );
                                add(
                                    "Broken brow strip",
                                    b,
                                    &gear.edge,
                                    v(-0.025, 0.140, 0.121),
                                    v(0.21, 0.029, 0.047),
                                    Quat::from_rotation_z(-0.12),
                                );
                                add(
                                    "Asymmetric temple plate",
                                    b,
                                    &gear.iron,
                                    v(-0.128, 0.094, -0.013),
                                    v(0.062, 0.19, 0.19),
                                    Quat::from_rotation_z(-0.16),
                                );
                            }
                            add(
                                "Fractured jaw seam",
                                b,
                                dark,
                                v(0., -0.052, 0.151),
                                v(0.11, 0.012, 0.019),
                                id,
                            );
                        }
                    } else if let Some(g) = &self.hunter_gear {
                        add(
                            "Beast hide cranium",
                            &self.skull,
                            skin,
                            v(0., 0.07, -0.02),
                            v(0.32, 0.30, 0.30),
                            id,
                        );
                        add(
                            "Long hunter muzzle",
                            &g.muzzle,
                            plate,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Wolf nose",
                            b,
                            dark,
                            v(0., -0.018, 0.302),
                            v(0.112, 0.066, 0.045),
                            id,
                        );
                        add(
                            "Open jaw seam",
                            b,
                            dark,
                            v(0., -0.067, 0.22),
                            v(0.12, 0.025, 0.17),
                            id,
                        );
                        for sign in [-1., 1.] {
                            add(
                                "Lower canine",
                                t,
                                trim,
                                v(sign * 0.071, -0.071, 0.232),
                                v(0.030, 0.067, 0.030),
                                id,
                            );
                            add(
                                "Upper fang",
                                t,
                                trim,
                                v(sign * 0.076, -0.063, 0.196),
                                v(0.034, 0.081, 0.034),
                                Quat::from_rotation_x(std::f32::consts::PI),
                            );
                            add(
                                "Predatory eye hollow",
                                o,
                                dark,
                                v(sign * 0.087, 0.102, 0.129),
                                v(0.116, 0.068, 0.064),
                                id,
                            );
                            add(
                                "Hunter's eye",
                                b,
                                glow,
                                v(sign * 0.087, 0.104, 0.164),
                                v(0.048, 0.019, 0.021),
                                Quat::from_rotation_z(sign * 0.21),
                            );
                            add(
                                "Pointed wolf ear",
                                t,
                                &g.fur,
                                v(sign * 0.105, 0.186, -0.055),
                                v(0.115, 0.22, 0.12),
                                Quat::from_rotation_z(-sign * 0.29),
                            );
                        }
                        add(
                            "Broken branching antlers",
                            &g.antlers,
                            trim,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Ragged neck pelt",
                            &g.rough,
                            &g.fur,
                            v(0., -0.015, -0.045),
                            v(0.73, 0.66, 0.79),
                            id,
                        );
                    } else if let Some(q) = &self.queen_gear {
                        add(
                            "Royal open silk hood",
                            &q.hood,
                            &q.velvet,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Shadowed veiled face",
                            o,
                            dark,
                            v(0., 0.055, 0.09),
                            v(0.22, 0.25, 0.13),
                            id,
                        );
                        add(
                            "Queen faceted forehead ember",
                            &q.crystal,
                            glow,
                            v(0., 0.093, 0.174),
                            v(0.032, 0.068, 0.026),
                            id,
                        );
                        add(
                            "Open gilt crown circlet",
                            &q.crown,
                            &q.gold,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Royal crown jewel",
                            &q.crystal,
                            glow,
                            v(0., 0.28, 0.196),
                            v(0.034, 0.050, 0.026),
                            id,
                        );
                        for s in [-1., 1.] {
                            add(
                                "Ceremonial veil side fold",
                                &q.sleeve,
                                &q.silk,
                                v(s * 0.149, -0.035, -0.025),
                                v(0.48, 0.77, 0.31),
                                Quat::from_rotation_z(s * 0.45),
                            );
                        }
                    } else if let Some(g) = &self.ash_gear {
                        add(
                            "Deep pointed ritual hood",
                            &g.hood,
                            &g.cloth,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Hollow ritualist face",
                            o,
                            dark,
                            v(0., 0.055, 0.125),
                            v(0.24, 0.27, 0.10),
                            id,
                        );
                        add(
                            "Ritualist iron brow",
                            b,
                            &g.iron,
                            v(0., 0.125, 0.182),
                            v(0.22, 0.046, 0.04),
                            Quat::from_rotation_z(-0.15),
                        );
                        for sign in [-1., 1.] {
                            add(
                                "Cold luminous eye",
                                b,
                                glow,
                                v(sign * 0.056, 0.088, 0.184),
                                v(0.040, 0.017, 0.02),
                                Quat::from_rotation_z(sign * 0.18),
                            );
                        }
                        add(
                            "Suspended central face sigil",
                            &g.crystal,
                            glow,
                            v(0., 0.01, 0.187),
                            v(0.040, 0.071, 0.024),
                            id,
                        );
                        add(
                            "Weathered hood clasp",
                            b,
                            &g.iron,
                            v(-0.135, -0.075, 0.106),
                            v(0.065, 0.13, 0.042),
                            Quat::from_rotation_z(-0.25),
                        );
                    } else if let Some(g) = &self.rot_gear {
                        add(
                            "Rotten royal skull",
                            &self.skull,
                            trim,
                            v(0., 0.075, 0.02),
                            v(0.32, 0.31, 0.31),
                            id,
                        );
                        add(
                            "Split root crown",
                            &g.crown,
                            trim,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        for sign in [-1., 1.] {
                            add(
                                "Hollowed eye",
                                o,
                                dark,
                                v(sign * 0.067, 0.083, 0.149),
                                v(0.112, 0.082, 0.058),
                                id,
                            );
                            add(
                                "Rot eye",
                                b,
                                glow,
                                v(sign * 0.067, 0.085, 0.183),
                                v(0.055, 0.022, 0.018),
                                Quat::from_rotation_z(sign * 0.18),
                            );
                            add(
                                "Splintered cheek",
                                &g.bark,
                                plate,
                                v(sign * 0.116, -0.012, 0.105),
                                v(0.12, 0.19, 0.12),
                                Quat::from_rotation_z(sign * 0.26),
                            );
                        }
                        add(
                            "Root split mouth",
                            b,
                            dark,
                            v(0., -0.048, 0.167),
                            v(0.145, 0.036, 0.025),
                            id,
                        );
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
                                v(0.45 - i as f32 * 0.028, 0.22, 0.29),
                                id,
                            );
                        }
                        if let Some(gear) = &self.bone_gear {
                            add(
                                "Open iron spinal collar",
                                b,
                                &gear.iron,
                                v(0., 0.20, -0.075),
                                v(0.35, 0.105, 0.19),
                                id,
                            );
                            add(
                                "Rusted diagonal execution harness",
                                b,
                                &gear.iron,
                                v(-0.025, 0.03, 0.135),
                                v(0.062, 0.36, 0.043),
                                Quat::from_rotation_z(-0.54),
                            );
                            add(
                                "Harness clasp",
                                b,
                                &gear.edge,
                                v(-0.07, 0.086, 0.165),
                                v(0.10, 0.075, 0.037),
                                Quat::from_rotation_z(-0.54),
                            );
                        }
                    } else if let Some(q) = &self.queen_gear {
                        add(
                            "Fitted royal velvet bodice",
                            &q.bodice,
                            &q.cloth,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Layered open shoulder mantle",
                            &q.mantle,
                            &q.silk,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Dark mantle lower fold",
                            &q.mantle,
                            &q.velvet,
                            v(0., -0.09, -0.025),
                            v(0.92, 1.18, 0.96),
                            id,
                        );
                        // Open front of mantle; jewel directly visible between
                        // shoulders, not buried under a broad closed chest plate.
                        add(
                            "Gilt royal throat collar",
                            ring,
                            &q.gold,
                            v(0., 0.184, 0.),
                            v(0.43, 0.17, 0.34),
                            id,
                        );
                        add(
                            "Central clasp diamond",
                            b,
                            &q.gold,
                            v(0., 0.045, 0.183),
                            v(0.12, 0.12, 0.055),
                            Quat::from_rotation_z(FRAC_PI_4),
                        );
                        add(
                            "Queen chest focus",
                            &q.crystal,
                            glow,
                            v(0., 0.045, 0.221),
                            v(0.043, 0.061, 0.034),
                            id,
                        );
                        for s in [-1., 1.] {
                            add(
                                "Mantle fastening",
                                b,
                                &q.gold,
                                v(s * 0.18, 0.14, 0.144),
                                v(0.048, 0.09, 0.033),
                                Quat::from_rotation_z(s * 0.41),
                            );
                        }
                    } else if let Some(g) = &self.hunter_gear {
                        add(
                            "Broad hunched hunter chest",
                            o,
                            skin,
                            v(0., 0.065, -0.01),
                            v(0.65, 0.47, 0.37),
                            id,
                        );
                        add(
                            "Heavy shaggy neck ruff",
                            &g.rough,
                            &g.fur,
                            v(0., 0.04, -0.01),
                            v(1.33, 1.10, 1.06),
                            id,
                        );
                        add(
                            "Raised dorsal pelt",
                            &g.rough,
                            &g.fur,
                            v(0., 0.08, -0.17),
                            v(1.0, 0.94, 0.53),
                            Quat::from_rotation_x(0.45),
                        );
                        add(
                            "Broken leather chest strap",
                            b,
                            skin,
                            v(-0.025, -0.02, 0.205),
                            v(0.068, 0.39, 0.04),
                            Quat::from_rotation_z(-0.56),
                        );
                    } else if let Some(g) = &self.rot_gear {
                        add(
                            "Hollow ancient trunk",
                            o,
                            skin,
                            v(0., 0.025, -0.035),
                            v(0.61, 0.49, 0.32),
                            id,
                        );
                        add(
                            "Rot heart cavity",
                            o,
                            dark,
                            v(0., 0.04, 0.184),
                            v(0.29, 0.32, 0.11),
                            id,
                        );
                        for sign in [-1., 1.] {
                            add(
                                "Riven bark rib",
                                &g.bark,
                                plate,
                                v(sign * 0.21, 0.075, 0.132),
                                v(0.25, 0.38, 0.15),
                                Quat::from_rotation_z(sign * 0.34),
                            );
                            add(
                                "Root heart claw",
                                &g.bark,
                                trim,
                                v(sign * 0.145, -0.105, 0.19),
                                v(0.15, 0.20, 0.13),
                                Quat::from_rotation_z(-sign * 0.58),
                            );
                        }
                        add(
                            "Chest seal",
                            &g.heart,
                            glow,
                            v(0., 0.04, 0.248),
                            v(0.077, 0.112, 0.057),
                            id,
                        );
                        add(
                            "Ancient root mantle",
                            &g.mantle,
                            trim,
                            v(0., 0.03, 0.),
                            Vec3::ONE,
                            id,
                        );
                    } else {
                        add(
                            "Chest body",
                            o,
                            skin,
                            v(0., 0.025, 0.),
                            v(0.52 * w, 0.43, 0.29 * w),
                            id,
                        );
                        if let Some(g) = &self.ash_gear {
                            // Cloth trails stay above knees, with a split silhouette.
                            for sign in [-1., 1.] {
                                add(
                                    "Torn rear ritual cloth",
                                    &g.rag,
                                    &g.cloth,
                                    v(sign * 0.142, 0.15, -0.174),
                                    v(0.30, if sign < 0. { 0.64 } else { 0.51 }, 0.12),
                                    Quat::from_rotation_y(std::f32::consts::PI)
                                        * Quat::from_rotation_z(sign * 0.19),
                                );
                            }
                            add(
                                "Ritual sash",
                                b,
                                &g.leather,
                                v(-0.035, 0.025, 0.137),
                                v(0.10, 0.41, 0.055),
                                Quat::from_rotation_z(-0.51),
                            );
                            add(
                                "Broken left ritual pauldron",
                                b,
                                &g.iron,
                                v(-0.20, 0.155, -0.01),
                                v(0.27, 0.16, 0.30),
                                Quat::from_rotation_z(0.31),
                            );
                            add(
                                "Left ritual shard",
                                t,
                                &g.iron,
                                v(-0.27, 0.235, -0.05),
                                v(0.10, 0.31, 0.12),
                                Quat::from_rotation_z(0.51),
                            );
                            add(
                                "Right cloth shoulder flap",
                                &g.rag,
                                &g.leather,
                                v(0.17, 0.20, 0.01),
                                v(0.28, 0.29, 0.17),
                                Quat::from_rotation_z(-0.68),
                            );
                            add(
                                "Iron-bound ritual focus",
                                b,
                                &g.iron,
                                v(0., 0.075, 0.174),
                                v(0.15, 0.15, 0.055),
                                Quat::from_rotation_z(FRAC_PI_4),
                            );
                            add(
                                "Cold obsidian heart",
                                &g.crystal,
                                glow,
                                v(0., 0.075, 0.218),
                                v(0.049, 0.075, 0.035),
                                id,
                            );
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
                    if let Some(q) = &self.queen_gear {
                        add(
                            "Long split royal overrobe",
                            &q.robe,
                            &q.velvet,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        // A shorter reversed inner cloth panel closes the front
                        // above the knees, while the long side/back hem flows
                        // around the moving legs.
                        add(
                            "Layered violet underdress",
                            &q.robe,
                            &q.silk,
                            v(0., -0.015, 0.018),
                            v(0.84, 0.79, 0.86),
                            Quat::from_rotation_y(std::f32::consts::PI),
                        );
                        add(
                            "Short overskirt pleats",
                            &q.robe,
                            &q.cloth,
                            v(0., 0.005, 0.),
                            v(1.05, 0.53, 1.0),
                            id,
                        );
                        add(
                            "Royal gilt sash",
                            y,
                            &q.gold,
                            v(0., 0.034, 0.),
                            v(0.40, 0.075, 0.31),
                            id,
                        );
                        add(
                            "Sash central seal",
                            b,
                            &q.gold,
                            v(0., 0.034, 0.153),
                            v(0.10, 0.085, 0.036),
                            Quat::from_rotation_z(FRAC_PI_4),
                        );
                    } else {
                        add(
                            "Pelvic armor",
                            y,
                            plate,
                            v(0., -0.015, 0.),
                            v(0.38 * w, 0.24, 0.28 * w),
                            id,
                        );
                        if let Some(gear) = &self.bone_gear {
                            add(
                                "Iron execution belt",
                                y,
                                &gear.iron,
                                v(0., 0.015, 0.),
                                v(0.42, 0.115, 0.31),
                                id,
                            );
                            add(
                                "Battered belt buckle",
                                b,
                                &gear.edge,
                                v(0., 0.025, 0.15),
                                v(0.14, 0.10, 0.052),
                                Quat::from_rotation_z(0.13),
                            );
                            add(
                                "Right hanging torn apron",
                                &gear.rag,
                                &gear.cloth,
                                v(-0.11, -0.075, 0.18),
                                v(0.24, 0.45, 0.20),
                                Quat::from_rotation_y(-0.17) * Quat::from_rotation_z(-0.14),
                            );
                            add(
                                "Left hanging apron remnant",
                                &gear.rag,
                                &gear.cloth,
                                v(0.10, -0.075, 0.17),
                                v(0.22, 0.33, 0.19),
                                Quat::from_rotation_y(0.15) * Quat::from_rotation_z(0.10),
                            );
                            add(
                                "Back split ragged mantle",
                                &gear.rag,
                                &gear.cloth,
                                v(0.0, -0.07, -0.18),
                                v(0.39, 0.53, 0.20),
                                Quat::from_rotation_y(std::f32::consts::PI),
                            );
                            for s in [-1., 1.] {
                                add(
                                    "Hip armor shard",
                                    b,
                                    &gear.iron,
                                    v(s * 0.18, -0.11, 0.0),
                                    v(0.16, 0.27, 0.24),
                                    Quat::from_rotation_z(s * 0.18),
                                );
                            }
                        }
                        if let Some(g) = &self.hunter_gear {
                            add(
                                "Torn waist pelt",
                                &g.rough,
                                &g.fur,
                                v(0., -0.08, 0.),
                                v(0.96, 0.68, 0.8),
                                id,
                            );
                        }
                        if let Some(g) = &self.rot_gear {
                            for sign in [-1., 1.] {
                                add(
                                    "Broken root hip plate",
                                    &g.bark,
                                    plate,
                                    v(sign * 0.19, -0.19, 0.07),
                                    v(0.24, 0.43, 0.12),
                                    Quat::from_rotation_z(sign * 0.19),
                                );
                                add(
                                    "Ragged trailing bark",
                                    &g.bark,
                                    trim,
                                    v(sign * 0.13, -0.26, -0.16),
                                    v(0.32, 0.49, 0.09),
                                    Quat::from_rotation_y(std::f32::consts::PI)
                                        * Quat::from_rotation_z(sign * 0.17),
                                );
                            }
                        }
                        if let Some(g) = &self.ash_gear {
                            add(
                                "Tattered split sorcerer robe",
                                &g.robe,
                                &g.cloth,
                                Vec3::ZERO,
                                Vec3::ONE,
                                id,
                            );
                            add(
                                "Short torn apron",
                                &g.rag,
                                &g.leather,
                                v(0., -0.01, 0.169),
                                v(0.27, 0.35, 0.1),
                                Quat::from_rotation_z(0.13),
                            );
                            add(
                                "Iron ritual belt",
                                y,
                                &g.iron,
                                v(0., 0.045, 0.),
                                v(0.38, 0.066, 0.28),
                                id,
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
                    if let Some(gear) = &self.bone_gear {
                        let broad = if name == "upperarm_l" { 0.34 } else { 0.25 };
                        let outward = -side;
                        add(
                            "Executioner broken pauldron",
                            b,
                            &gear.iron,
                            v(outward * 0.075, 0.005, 0.),
                            v(broad, 0.23, 0.29),
                            Quat::from_rotation_z(-0.18 * outward),
                        );
                        add(
                            "Overlapping shoulder armor lames",
                            b,
                            &gear.iron,
                            v(outward * 0.080, 0.105, 0.),
                            v(broad * 0.87, 0.12, 0.25),
                            Quat::from_rotation_z(-0.16 * outward),
                        );
                        add(
                            "Pauldron worn edge",
                            b,
                            &gear.edge,
                            v(outward * 0.12, 0.056, 0.108),
                            v(broad * 0.76, 0.036, 0.054),
                            Quat::from_rotation_z(-0.18 * outward),
                        );
                        if name == "upperarm_l" {
                            add(
                                "Fractured shoulder spur",
                                t,
                                &gear.iron,
                                v(outward * 0.17, -0.09, -0.07),
                                v(0.11, 0.23, 0.12),
                                Quat::from_rotation_z(-0.46 * outward)
                                    * Quat::from_rotation_x(std::f32::consts::PI),
                            );
                        }
                    }
                    if let Some(g) = &self.hunter_gear {
                        add(
                            "Heavy beast shoulder",
                            o,
                            plate,
                            v(0., 0.07, 0.),
                            v(0.29, 0.32, 0.28),
                            id,
                        );
                        add(
                            "Trailing shoulder fur",
                            &g.rough,
                            &g.fur,
                            v(0., 0.15, -0.005),
                            v(0.71, 0.83, 0.72),
                            Quat::from_rotation_x(std::f32::consts::PI),
                        );
                    } else if let Some(g) = &self.rot_gear {
                        let broad = if name == "upperarm_l" { 0.37 } else { 0.29 };
                        for i in 0..2 {
                            add(
                                "Layered root pauldron",
                                &g.bark,
                                if i == 0 { plate } else { trim },
                                v(-side * 0.07, 0.045 + i as f32 * 0.10, -0.01),
                                v(broad - i as f32 * 0.07, 0.28, 0.32),
                                Quat::from_rotation_x(-0.45) * Quat::from_rotation_z(side * 0.31),
                            );
                        }
                    } else if heavy {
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
                    } else if let Some(q) = &self.queen_gear {
                        add(
                            "Flared pleated silk sleeve",
                            &q.sleeve,
                            &q.silk,
                            Vec3::ZERO,
                            Vec3::ONE,
                            id,
                        );
                        add(
                            "Sleeve embroidery edge",
                            y,
                            &q.gold,
                            v(0., 0.195, 0.),
                            v(0.285, 0.027, 0.25),
                            id,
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
                    if let Some(gear) = &self.bone_gear {
                        add(
                            "Execution bracer",
                            b,
                            &gear.iron,
                            v(0., 0.13, 0.),
                            v(0.15, 0.19, 0.17),
                            id,
                        );
                        add(
                            "Bracer worn fastening",
                            b,
                            &gear.edge,
                            v(0., 0.18, 0.065),
                            v(0.12, 0.036, 0.052),
                            id,
                        );
                    }
                    if let Some(q) = &self.queen_gear {
                        add(
                            "Fitted velvet glove",
                            y,
                            &q.velvet,
                            v(0., 0.13, 0.),
                            v(0.14, 0.23, 0.14),
                            id,
                        );
                        add(
                            "Twin gilded wrist cuffs",
                            y,
                            &q.gold,
                            v(0., 0.205, 0.),
                            v(0.18, 0.055, 0.18),
                            id,
                        );
                    } else if let Some(g) = &self.hunter_gear {
                        add(
                            "Massive sinewed forearm",
                            o,
                            plate,
                            v(0., 0.13, 0.),
                            v(0.21, 0.27, 0.22),
                            id,
                        );
                        add(
                            "Forearm fur collar",
                            &g.rough,
                            &g.fur,
                            v(0., 0.12, -0.025),
                            v(0.51, 0.48, 0.52),
                            Quat::from_rotation_x(std::f32::consts::PI),
                        );
                    } else if let Some(g) = &self.rot_gear {
                        add(
                            "Splintered root bracer",
                            &g.bark,
                            plate,
                            v(0., 0.14, 0.043),
                            v(0.24, 0.26, 0.14),
                            Quat::from_rotation_z(side * 0.11),
                        );
                    } else if heavy || caster {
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
                    if name == "hand_l" && self.ash_gear.is_some() {
                        let g = self.ash_gear.as_ref().unwrap();
                        add(
                            "Ritual binding on casting hand",
                            b,
                            &g.iron,
                            v(0., 0.055, 0.048),
                            v(0.12, 0.105, 0.04),
                            id,
                        );
                        add(
                            "Telekinetic hand focus",
                            &g.crystal,
                            glow,
                            v(0., 0.065, 0.077),
                            v(0.047, 0.050, 0.023),
                            id,
                        );
                    }
                    if let Some(g) = &self.hunter_gear {
                        add(
                            "Broad hunter paw",
                            o,
                            plate,
                            v(0., 0.065, 0.029),
                            v(0.16, 0.17, 0.16),
                            id,
                        );
                        for i in [-1., 0., 1.] {
                            add(
                                "Curved beast talon",
                                &g.claw,
                                trim,
                                v(0.053 * i, 0.095, 0.0),
                                v(1., 1., if i == 0. { 1.0 } else { 0.87 }),
                                Quat::from_rotation_y(i * 0.10),
                            );
                        }
                    } else if name == "hand_r" {
                        let rot = Quat::from_rotation_x(FRAC_PI_2);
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
                            if bone { trim } else { dark },
                            v(0., 0.045, length * 0.36),
                            v(0.075, length, 0.075),
                            rot,
                        );
                        if let Some(q) = &self.queen_gear {
                            let focus = v(0., 0.04, length * 0.88);
                            add(
                                "Open starburst royal sceptre",
                                &q.scepter,
                                &q.gold,
                                focus,
                                Vec3::ONE,
                                id,
                            );
                            add(
                                "Floating violet sceptre crystal",
                                &q.crystal,
                                glow,
                                focus,
                                v(0.10, 0.15, 0.10),
                                id,
                            );
                            add(
                                "Sceptre gold ferrule",
                                y,
                                &q.gold,
                                v(0., 0.045, length * 0.68),
                                v(0.10, 0.17, 0.10),
                                rot,
                            );
                            add(
                                "Sceptre pommel",
                                o,
                                &q.gold,
                                v(0., 0.045, -0.13),
                                v(0.13, 0.13, 0.13),
                                id,
                            );
                        } else if let Some(g) = &self.ash_gear {
                            let focus = v(0., 0.04, length * 0.88);
                            add(
                                "Cold telekinetic staff crystal",
                                &g.crystal,
                                glow,
                                focus,
                                v(0.092, 0.092, 0.127),
                                id,
                            );
                            for i in 0..3 {
                                let angle = i as f32 * TAU / 3.;
                                let turn = Quat::from_rotation_z(angle);
                                add(
                                    "Broken trident cage shard",
                                    b,
                                    &g.iron,
                                    focus + turn * v(0., 0.146, -0.035),
                                    v(0.070, 0.075, 0.245),
                                    turn * Quat::from_rotation_x(-0.19),
                                );
                                add(
                                    "Inward trident tooth",
                                    t,
                                    &g.iron,
                                    focus + turn * v(0., 0.13, 0.114),
                                    v(0.073, 0.14, 0.073),
                                    turn * Quat::from_rotation_x(FRAC_PI_2 - 0.35),
                                );
                            }
                            add(
                                "Staff cold ferrule",
                                y,
                                &g.iron,
                                v(0., 0.045, length * 0.69),
                                v(0.095, 0.12, 0.095),
                                rot,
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
                        } else if let Some(g) = &self.rot_gear {
                            add(
                                "Chipped glade greatsword",
                                &g.blade,
                                &g.steel,
                                v(0., 0.04, 0.),
                                Vec3::ONE,
                                id,
                            );
                            add(
                                "Rootblade luminous fissure",
                                b,
                                glow,
                                v(0.076, 0.04, 0.78),
                                v(0.012, 0.025, 0.65),
                                id,
                            );
                            add(
                                "Rootblade thorn crossguard",
                                &g.bark,
                                trim,
                                v(0., 0.04, 0.245),
                                v(0.12, 0.49, 0.13),
                                id,
                            );
                            add(
                                "Rootblade pommel",
                                &g.heart,
                                trim,
                                v(0., 0.04, -0.17),
                                v(0.074, 0.074, 0.09),
                                id,
                            );
                        } else if f == Form::ObsidianKnight {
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
                        } else if let Some(gear) = &self.bone_gear {
                            // Keep haft along the exact authored +Z socket.
                            // Quarter-turn the head about that axis: blade
                            // extends outboard (+local X -> enemy's right),
                            // rather than the old nearly edge-on shield oval.
                            add(
                                "Bearded execution axe",
                                &gear.blade,
                                &gear.edge,
                                v(0.02, 0.045, length * 0.81),
                                Vec3::ONE,
                                Quat::from_rotation_z(-FRAC_PI_2),
                            );
                            add(
                                "Axe eye and ferrule",
                                y,
                                &gear.iron,
                                v(0., 0.045, length * 0.80),
                                v(0.12, 0.22, 0.12),
                                rot,
                            );
                            add(
                                "Axe bright neck band",
                                y,
                                &gear.edge,
                                v(0., 0.045, length * 0.68),
                                v(0.105, 0.04, 0.105),
                                rot,
                            );
                            add(
                                "Axe leather grip",
                                y,
                                &gear.cloth,
                                v(0., 0.045, 0.02),
                                v(0.098, 0.23, 0.098),
                                rot,
                            );
                            add(
                                "Axe heel cap",
                                b,
                                &gear.iron,
                                v(0., 0.045, -0.14),
                                v(0.095, 0.092, 0.10),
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
                    if let Some(g) = &self.rot_gear {
                        add(
                            "Riven thigh bark",
                            &g.bark,
                            plate,
                            v(0., 0.19, 0.045),
                            v(0.24, 0.32, 0.17),
                            Quat::from_rotation_z(side * 0.13),
                        );
                    } else if heavy {
                        add(
                            "Leg plate",
                            y,
                            plate,
                            v(0., 0.17, 0.),
                            v(0.20 * w, 0.27, 0.20 * w),
                            id,
                        );
                    }
                    if let Some(q) = &self.queen_gear {
                        add(
                            "Silk leg underlayer",
                            &q.sleeve,
                            &q.velvet,
                            v(0., 0.035, 0.),
                            v(0.73, 1.55, 0.74),
                            id,
                        );
                    } else if let Some(g) = &self.ash_gear {
                        add(
                            "Short hanging thigh cloth",
                            &g.rag,
                            &g.leather,
                            v(side * 0.035, 0.04, 0.085),
                            v(0.19, 0.29, 0.075),
                            Quat::from_rotation_x(std::f32::consts::PI),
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
                    if let Some(gear) = &self.bone_gear {
                        add(
                            "Chipped iron greave",
                            b,
                            &gear.iron,
                            v(0., 0.21, -0.048),
                            v(0.15, 0.31, 0.095),
                            id,
                        );
                        add(
                            "Greave worn top edge",
                            b,
                            &gear.edge,
                            v(0., 0.085, -0.077),
                            v(0.14, 0.038, 0.055),
                            id,
                        );
                    }
                    if let Some(q) = &self.queen_gear {
                        add(
                            "Queen dark tall boot",
                            y,
                            &q.velvet,
                            v(0., 0.23, 0.),
                            v(0.132, 0.39, 0.14),
                            id,
                        );
                        add(
                            "Queen boot gold band",
                            y,
                            &q.gold,
                            v(0., 0.07, 0.),
                            v(0.15, 0.042, 0.16),
                            id,
                        );
                    } else if let Some(g) = &self.rot_gear {
                        add(
                            "Twisted shin bark",
                            &g.bark,
                            trim,
                            v(0., 0.20, 0.052),
                            v(0.23, 0.39, 0.14),
                            Quat::from_rotation_z(-side * 0.13),
                        );
                    } else if heavy || caster {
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
