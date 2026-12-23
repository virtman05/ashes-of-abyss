//! Batched worn stone slabs. The collider remains the existing flat arena.
//! Only one material/entity is required for the detailed floor surface.
use bevy::{
    prelude::*,
    render::{mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};

pub(super) fn slab_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut normal = Vec::new();
    let mut uv = Vec::new();
    let mut indices = Vec::new();
    // Five surfaces per slab, each with a separate normal for the bevel.
    let mut quad = |points: [[f32; 3]; 4], mapping: [[f32; 2]; 4]| {
        let v = points.map(Vec3::from_array);
        let n = (v[1] - v[0])
            .cross(v[2] - v[0])
            .normalize_or_zero()
            .to_array();
        let k = pos.len() as u32;
        pos.extend(points);
        normal.extend([n; 4]);
        uv.extend(mapping);
        indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    };
    // Stagger courses and vary block width: masonry rather than a square
    // checkerboard. Row pitch is fixed; every row covers the same outer bounds.
    for z in -5i32..=5 {
        let start = -7.92;
        let width = 15.84;
        let cols = if z.rem_euclid(2) == 0 { 11 } else { 12 };
        let mut left = start;
        for x in 0..cols {
            let seed = (x * 131 + z * 79 + 961).rem_euclid(997);
            let variant = seed.rem_euclid(16);
            let end = if x == cols - 1 {
                start + width
            } else {
                start
                    + width * (x + 1) as f32 / cols as f32
                    + (seed.rem_euclid(17) as f32 - 8.0) * 0.036
            };
            let edge_x = (end - left) * 0.5 - 0.012 - seed.rem_euclid(3) as f32 * 0.003;
            let edge_z = 0.72 - 0.013 - seed.rem_euclid(4) as f32 * 0.002;
            let bevel = 0.012 + seed.rem_euclid(4) as f32 * 0.005;
            let center = Vec3::new((left + end) * 0.5, 0.0, z as f32 * 1.44 - 0.62);
            left = end;
            let corners = |ex: f32, ez: f32, y: f32| {
                [
                    (center + Vec3::new(-ex, y, -ez)).to_array(),
                    (center + Vec3::new(-ex, y, ez)).to_array(),
                    (center + Vec3::new(ex, y, ez)).to_array(),
                    (center + Vec3::new(ex, y, -ez)).to_array(),
                ]
            };
            let outer = corners(edge_x, edge_z, -0.021);
            let inner = corners(edge_x - bevel, edge_z - bevel, 0.0);
            let u = (variant % 4) as f32 * 0.25;
            let v = (variant / 4) as f32 * 0.25;
            let inset = 0.005;
            let mapping = [
                [u + inset, v + inset],
                [u + inset, v + 0.25 - inset],
                [u + 0.25 - inset, v + 0.25 - inset],
                [u + 0.25 - inset, v + inset],
            ];
            quad(inner, mapping);
            // Sloped edges give each slab readable thickness, avoiding a flat checkerboard.
            for i in 0..4 {
                let j = (i + 1) % 4;
                quad(
                    [outer[i], outer[j], inner[j], inner[i]],
                    [mapping[i], mapping[j], mapping[j], mapping[i]],
                );
            }
        }
    }
    // Baked broad occlusion under the surrounding masonry, interpolated
    // over the existing vertices. One opaque draw, no shadowmap, no extra
    // geometry, and no dark gameplay indicator on the walkable plane.
    let colors: Vec<[f32; 4]> = pos
        .iter()
        .map(|p| {
            let edge = (p[0].abs() / 7.92).max((p[2] + 0.62).abs() / 7.92);
            let t = ((edge - 0.48) / 0.52).clamp(0.0, 1.0);
            let shade = 1.0 - 0.30 * t * t * (3.0 - 2.0 * t);
            [shade, shade, shade, 1.0]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Mobile-friendly contact shadow. One shared 96-triangle feathered mesh,
/// no texture fetch, shadow map, or interaction with game collision.
pub(super) fn contact_shadow_mesh() -> Mesh {
    let n = 32u32;
    let mut positions = vec![[0.0, 0.0, 0.0]];
    let mut colors = vec![[0.018, 0.015, 0.012, 0.52]];
    let mut indices = Vec::new();
    for (radius, alpha) in [(0.52, 0.34), (1.0, 0.0)] {
        for i in 0..n {
            let angle = std::f32::consts::TAU * i as f32 / n as f32;
            positions.push([radius * angle.cos(), 0.0, radius * angle.sin()]);
            colors.push([0.018, 0.015, 0.012, alpha]);
        }
    }
    for i in 0..n {
        let a = 1 + i;
        let b = 1 + (i + 1) % n;
        indices.extend([0, b, a, a, b, n + b, a, n + b, n + a]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// A single faceted citadel crystal mesh, six sides and two pointed tips.
/// Shared by existing decorative crystals; no additional entities or lights.
pub(super) fn crystal_mesh() -> Mesh {
    let n = 6;
    let mut positions = Vec::<[f32; 3]>::new();
    let mut normals = Vec::<[f32; 3]>::new();
    let mut colors = Vec::<[f32; 4]>::new();
    let point = |i: usize, y: f32| {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        Vec3::new(0.5 * a.cos(), y, 0.5 * a.sin())
    };
    let mut tri = |a: Vec3, mut b: Vec3, mut c: Vec3, out: Vec3, tint: f32| {
        if (b - a).cross(c - a).dot(out) < 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        let normal = (b - a).cross(c - a).normalize_or_zero().to_array();
        for p in [a, b, c] {
            positions.push(p.to_array());
            normals.push(normal);
            colors.push([tint, tint, tint, 1.0]);
        }
    };
    for i in 0..n {
        let j = (i + 1) % n;
        let a = point(i, -0.23);
        let b = point(j, -0.23);
        let c = point(j, 0.18);
        let d = point(i, 0.18);
        let out = (a + b + c + d).with_y(0.0);
        let tint = 0.56 + (i % 3) as f32 * 0.18;
        tri(a, b, c, out, tint);
        tri(a, c, d, out, tint);
        tri(d, c, Vec3::new(0.0, 0.50, 0.0), out + Vec3::Y, tint * 1.04);
        tri(a, b, Vec3::new(0.0, -0.50, 0.0), out - Vec3::Y, tint * 0.8);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}
