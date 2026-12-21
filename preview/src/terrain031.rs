use std::sync::OnceLock;

use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::Indices;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{PrimitiveTopology, TextureFormat};

const TILES: usize = 4;
const TILE_WIDTH: usize = 21;
const TILE_DEPTH: usize = 25;
const TILE_PIXELS: f32 = 1024.0;
const GUTTER: f32 = 12.0;

pub struct TerrainPlugin;
impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainMipJobs>()
            .add_systems(Update, build_terrain_mips);
    }
}

#[derive(Resource, Default)]
struct TerrainMipJobs(Vec<Handle<Image>>);

fn smoothstep(a: f32, b: f32, t: f32) -> f32 {
    let n = ((t - a) / (b - a)).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

fn main_road(z: f32) -> f32 {
    (z * 0.095 + 0.15).sin() * 2.8 + (z * 0.037).sin() * 1.35
}

fn branch_road(z: f32) -> f32 {
    main_road(z) + 10.6 * (1.0 - ((z + 11.0) / 19.0).abs()).clamp(0.0, 1.0)
}

pub fn trail_distance(x: f32, z: f32) -> f32 {
    (x - main_road(z))
        .abs()
        .min((x - branch_road(z)).abs() * 1.43)
}

/// Game terrain height in meters, before the separate walkable wooden deck.
/// Keep the practice lane and spawn gentle and let terrain roll outside the path.
fn terrain_relief(x: f32, z: f32) -> f32 {
    // Smooth elliptical banks, cut by the road/training/bridge masks below.
    let mound = |cx, cz, rx, rz| {
        let u: f32 = (x - cx) / rx;
        let v: f32 = (z - cz) / rz;
        1.0 - smoothstep(0.0, 1.0, u * u + v * v)
    };
    let distance = trail_distance(x, z);
    let wooded = smoothstep(2.5, 12.0, distance);
    let practice = smoothstep(5.2, 9.0, (x + 8.0).abs()) + smoothstep(18.0, 25.0, (z - 1.0).abs());
    let rough = wooded * practice.min(1.0);
    let wave = 0.14 * (z * 0.085).sin() + 0.10 * (x * 0.17 + z * 0.06).cos();
    let hill = 0.72 * (x * 0.16 + z * 0.045).sin().powi(2)
        + 0.64 * (z * 0.125 - x * 0.02).sin().powi(2)
        + 0.24 * (x * 0.37 - z * 0.24).sin();
    let creek = (1.0 - smoothstep(1.1, 3.8, (z + 20.0 + x * 0.035).abs()))
        * (0.66 + 0.34 * smoothstep(2.1, 5.2, (x - main_road(z)).abs()));
    let edges = 0.15 * wooded * (z * 0.21 + x * 0.16).sin() * (x * 0.44 - z * 0.37).sin();
    let rut_edge = ((x - main_road(z)).abs() - 0.66).abs();
    let rut = (1.0 - smoothstep(0.08, 0.28, rut_edge))
        * smoothstep(-17.0, -13.0, z)
        * (1.0 - smoothstep(31.0, 36.0, z))
        * (0.024 + 0.011 * (z * 0.31).sin());
    let hills = (1.42 * mound(-23.0, 23.0, 11.0, 17.0)
        + 1.85 * mound(19.0, 22.0, 13.0, 17.0)
        + 1.65 * mound(-23.0, -3.0, 6.1, 15.0)
        + 1.80 * mound(22.0, -11.0, 10.0, 15.0)
        + 1.48 * mound(-20.0, -31.0, 12.0, 10.0)
        + 1.65 * mound(22.0, -35.0, 12.0, 12.0)
        - 0.46 * mound(14.0, 6.0, 6.5, 7.5)
        - 0.37 * mound(-18.0, -17.5, 7.0, 6.5))
        * smoothstep(3.2, 8.0, distance)
        * smoothstep(1.0, 4.0, (z + 20.0 + x * 0.035).abs())
        * practice.min(1.0);
    wave + rough * hill - 0.68 * creek + edges - rut + hills
}

const WORLD_WIDTH: usize = TILES * TILE_WIDTH;
const WORLD_DEPTH: usize = TILES * TILE_DEPTH;
const HALF_WIDTH: f32 = WORLD_WIDTH as f32 * 0.5;
const HALF_DEPTH: f32 = WORLD_DEPTH as f32 * 0.5;

fn ground_grid() -> &'static [f32] {
    static HEIGHTS: OnceLock<Vec<f32>> = OnceLock::new();
    HEIGHTS.get_or_init(|| {
        let mut points = Vec::with_capacity((WORLD_WIDTH + 1) * (WORLD_DEPTH + 1));
        for z in 0..=WORLD_DEPTH {
            for x in 0..=WORLD_WIDTH {
                points.push(terrain_relief(x as f32 - HALF_WIDTH, z as f32 - HALF_DEPTH));
            }
        }
        points
    })
}

/// Sample exactly the two rendered triangles of the 1m terrain cell. The
/// cache avoids repeated trigonometry for each movement/camera/arrow query.
pub fn terrain_height(x: f32, z: f32) -> f32 {
    let gx = x + HALF_WIDTH;
    let gz = z + HALF_DEPTH;
    if !(0.0..=WORLD_WIDTH as f32).contains(&gx) || !(0.0..=WORLD_DEPTH as f32).contains(&gz) {
        return terrain_relief(x, z);
    }
    let ix = (gx as usize).min(WORLD_WIDTH - 1);
    let iz = (gz as usize).min(WORLD_DEPTH - 1);
    let u = gx - ix as f32;
    let v = gz - iz as f32;
    let row = WORLD_WIDTH + 1;
    let grid = ground_grid();
    let at = iz * row + ix;
    if u + v <= 1.0 {
        grid[at] * (1.0 - u - v) + grid[at + 1] * u + grid[at + row] * v
    } else {
        grid[at + row + 1] * (u + v - 1.0) + grid[at + 1] * (1.0 - v) + grid[at + row] * (1.0 - u)
    }
}

fn terrain_chunk(tile_x: usize, tile_z: usize) -> Mesh {
    let nx = TILE_WIDTH + 1;
    let nz = TILE_DEPTH + 1;
    let origin_x = (tile_x * TILE_WIDTH) as f32 - (TILE_WIDTH * TILES) as f32 * 0.5;
    let origin_z = (tile_z * TILE_DEPTH) as f32 - (TILE_DEPTH * TILES) as f32 * 0.5;
    let mut points = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uv = Vec::with_capacity(nx * nz);
    let mut indices = Vec::with_capacity(TILE_WIDTH * TILE_DEPTH * 6);
    let step = 0.18;
    let inset = GUTTER / TILE_PIXELS;
    let uv_span = 1.0 - (2.0 * inset);
    for z in 0..nz {
        for x in 0..nx {
            let px = origin_x + x as f32;
            let pz = origin_z + z as f32;
            points.push([px, terrain_height(px, pz), pz]);
            normals.push(
                Vec3::new(
                    terrain_relief(px - step, pz) - terrain_relief(px + step, pz),
                    2.0 * step,
                    terrain_relief(px, pz - step) - terrain_relief(px, pz + step),
                )
                .normalize()
                .to_array(),
            );
            uv.push([
                inset + uv_span * x as f32 / TILE_WIDTH as f32,
                inset + uv_span * z as f32 / TILE_DEPTH as f32,
            ]);
            if x + 1 < nx && z + 1 < nz {
                let k = (z * nx + x) as u32;
                indices.extend([
                    k,
                    k + nx as u32,
                    k + 1,
                    k + 1,
                    k + nx as u32,
                    k + nx as u32 + 1,
                ]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn spawn_terrain(
    commands: &mut Commands,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut pending = Vec::with_capacity(TILES * TILES);
    for z in 0..TILES {
        for x in 0..TILES {
            let texture = assets.load_with_settings(
                format!("textures/terrain031/ground-{x}-{z}.jpg"),
                |s: &mut ImageLoaderSettings| {
                    // Stage JPEGs in the main world; send the finished mip chain to GPU only.
                    s.asset_usage = RenderAssetUsages::MAIN_WORLD;
                    s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                        address_mode_u: ImageAddressMode::ClampToEdge,
                        address_mode_v: ImageAddressMode::ClampToEdge,
                        // Linear mipmaps handle distance; anisotropy preserves detail
                        // at grazing angles. wgpu falls back to 1x if unsupported.
                        anisotropy_clamp: 8,
                        ..ImageSamplerDescriptor::linear()
                    });
                },
            );
            pending.push(texture.clone());
            let material = materials.add(StandardMaterial {
                base_color_texture: Some(texture),
                perceptual_roughness: 0.91,
                reflectance: 0.19,
                ..default()
            });
            commands.spawn((
                Name::new(format!("Forest ground {x}/{z}")),
                Mesh3d(meshes.add(terrain_chunk(x, z))),
                MeshMaterial3d(material),
            ));
        }
    }
    commands.insert_resource(TerrainMipJobs(pending));
}

fn to_linear_lut() -> [u32; 256] {
    std::array::from_fn(|i| {
        let v = i as f32 / 255.0;
        let linear = if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        (linear * 4095.0).round() as u32
    })
}
fn to_srgb_lut() -> [u8; 4096] {
    std::array::from_fn(|i| {
        let v = i as f32 / 4095.0;
        let srgb = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    })
}

/// Bevy loads one level for JPEGs. Add a gamma-correct mip pyramid for the
/// filtered landscape before the image's first GPU frame when it is ready.
/// Work on at most one tile per tick, instead of freezing the browser at load.
fn build_terrain_mips(
    server: Res<AssetServer>,
    mut jobs: ResMut<TerrainMipJobs>,
    mut images: ResMut<Assets<Image>>,
    mut tables: Local<Option<([u32; 256], [u8; 4096])>>,
) {
    if jobs.0.is_empty() {
        return;
    }
    jobs.0
        .retain(|handle| !server.load_state(handle).is_failed());
    let Some(index) = jobs.0.iter().position(|handle| images.contains(handle)) else {
        return;
    };
    let handle = jobs.0.swap_remove(index);
    let Some(image) = images.get_mut(&handle) else {
        return;
    };
    // Transfer ownership at extraction rather than retaining a CPU copy.
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let descriptor = &image.texture_descriptor;
    if descriptor.format != TextureFormat::Rgba8UnormSrgb
        || descriptor.mip_level_count != 1
        || descriptor.size.depth_or_array_layers != 1
    {
        return;
    }
    let mut width = descriptor.size.width as usize;
    let mut height = descriptor.size.height as usize;
    if width == 0 || height == 0 || image.data.len() != width * height * 4 {
        return;
    }
    let (to_linear, to_srgb) = tables.get_or_insert_with(|| (to_linear_lut(), to_srgb_lut()));
    let mut previous_offset = 0;
    let mut levels = 1;
    while width > 1 || height > 1 {
        let next_width = (width / 2).max(1);
        let next_height = (height / 2).max(1);
        let next_offset = image.data.len();
        image
            .data
            .resize(next_offset + next_width * next_height * 4, 255);
        for y in 0..next_height {
            for x in 0..next_width {
                let x0 = (x * 2).min(width - 1);
                let x1 = (x0 + 1).min(width - 1);
                let y0 = (y * 2).min(height - 1);
                let y1 = (y0 + 1).min(height - 1);
                let rgba = {
                    let at = |sx: usize, sy: usize, c: usize| {
                        to_linear[image.data[previous_offset + (sy * width + sx) * 4 + c] as usize]
                    };
                    let mut rgb = [255; 4];
                    for (c, byte) in rgb.iter_mut().take(3).enumerate() {
                        let mean =
                            ((at(x0, y0, c) + at(x1, y0, c) + at(x0, y1, c) + at(x1, y1, c) + 2)
                                / 4) as usize;
                        *byte = to_srgb[mean];
                    }
                    rgb
                };
                let k = next_offset + (y * next_width + x) * 4;
                image.data[k..k + 4].copy_from_slice(&rgba);
            }
        }
        levels += 1;
        previous_offset = next_offset;
        width = next_width;
        height = next_height;
    }
    image.texture_descriptor.mip_level_count = levels;
}
