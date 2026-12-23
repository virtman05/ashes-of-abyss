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
    for x in -5i32..=5 {
        for z in -5i32..=5 {
            // Fixed grid pitch, uneven bevels/edges within each cell. Nothing enters
            // the next cell, and all top faces meet the same gameplay plane.
            let seed = (x * 131 + z * 79 + 961).rem_euclid(997);
            let variant = seed.rem_euclid(16);
            let edge = 0.695 - (seed.rem_euclid(5) as f32) * 0.004;
            let bevel = 0.028 + (seed.rem_euclid(4) as f32) * 0.007;
            let center = Vec3::new(x as f32 * 1.44, 0.0, z as f32 * 1.44 - 0.62);
            let corners = |e: f32, y: f32| {
                [
                    (center + Vec3::new(-e, y, -e)).to_array(),
                    (center + Vec3::new(-e, y, e)).to_array(),
                    (center + Vec3::new(e, y, e)).to_array(),
                    (center + Vec3::new(e, y, -e)).to_array(),
                ]
            };
            let outer = corners(edge, -0.032);
            let inner = corners(edge - bevel, 0.0);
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
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices))
}
