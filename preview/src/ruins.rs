use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfAssetLabel;
use bevy::pbr::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::render::mesh::Indices;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::PrimitiveTopology;

use crate::level::{LevelGeometry, Obstacle, Surface};

pub const SPAWN_XZ: Vec2 = Vec2::new(0.0, 34.0);
pub const TRAINING_LINE_XZ: Vec2 = Vec2::new(-8.0, 15.0);
const BRIDGE: Vec2 = Vec2::new(-2.9, -19.9);
const BRIDGE_DECK_Y: f32 = -0.035;
const CAMP: Vec2 = Vec2::new(-3.9, 29.0);
const HOLD: Vec2 = Vec2::new(13.2, -26.0);
const FOG: Color = Color::srgb(0.29, 0.37, 0.41);

pub struct RuinsPlugin;
impl Plugin for RuinsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ruins.run_if(in_ruins))
            .add_systems(Update, (setup_fog, drift_embers).run_if(in_ruins));
    }
}

fn in_ruins(level: Res<LevelGeometry>) -> bool {
    !level.portal
}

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

fn trail_distance(x: f32, z: f32) -> f32 {
    (x - main_road(z))
        .abs()
        .min((x - branch_road(z)).abs() * 1.43)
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

fn terrain_height(x: f32, z: f32) -> f32 {
    let wooded = smoothstep(2.5, 12.0, trail_distance(x, z));
    let practice = smoothstep(5.2, 9.0, (x + 8.0).abs()) + smoothstep(18.0, 25.0, (z - 1.0).abs());
    let rough = wooded * practice.min(1.0);
    let wave = 0.14 * (z * 0.085).sin() + 0.10 * (x * 0.17 + z * 0.06).cos();
    let hill = 0.72 * (x * 0.16 + z * 0.045).sin().powi(2)
        + 0.64 * (z * 0.125 - x * 0.02).sin().powi(2)
        + 0.24 * (x * 0.37 - z * 0.24).sin();
    let creek = (1.0 - smoothstep(1.1, 3.8, (z + 20.0 + x * 0.035).abs()))
        * (0.66 + 0.34 * smoothstep(2.1, 5.2, (x - main_road(z)).abs()));
    wave + rough * hill - 0.68 * creek
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Pine,
    Oak,
    Dead,
    Fern,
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
}
impl Kind {
    fn asset(self) -> &'static str {
        match self {
            Self::Pine => "pine.glb",
            Self::Oak => "oak.glb",
            Self::Dead => "dead.glb",
            Self::Fern => "fern.glb",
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
        }
    }

    fn obstacle_ratio(self) -> Option<(Vec3, Surface)> {
        let v = match self {
            Self::Pine | Self::Oak | Self::Dead => (Vec3::new(0.13, 0.78, 0.13), Surface::Wood),
            Self::Rock => (Vec3::new(0.76, 0.78, 0.76), Surface::Stone),
            Self::Wall | Self::Pillar => (Vec3::new(0.94, 0.88, 0.86), Surface::Stone),
            Self::Fence => (Vec3::new(0.98, 0.85, 0.73), Surface::Wood),
            Self::Cart => (Vec3::new(0.83, 0.73, 0.89), Surface::Wood),
            Self::Barrel | Self::Crate => (Vec3::splat(0.9), Surface::Wood),
            // Arches have openings. The adjacent stone walls and gate use explicit colliders.
            Self::Arch | Self::Fire | Self::Fern | Self::Bridge => return None,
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

fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

fn placements() -> Vec<Prop> {
    use Kind::*;
    let mut list = vec![
        prop(Fire, CAMP.x, CAMP.y, 1.45, 1.30, 1.42, 0.92),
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
    ];
    // Curated pockets of forest leave the two trails and the firing line open.
    for i in 0..154_u32 {
        let x = -37.5 + (i % 14) as f32 * 5.85 + (hash(i * 19 + 11) - 0.5) * 3.58;
        let z = -44.0 + (i / 14) as f32 * 9.12 + (hash(i * 19 + 29) - 0.5) * 5.67;
        let in_practice = (-16.4..2.0).contains(&x) && (-16.6..18.5).contains(&z);
        let occupied = (x.abs() < 20.0 && z < -20.0)
            || Vec2::new(x, z).distance(CAMP) < 6.1
            || Vec2::new(x, z).distance(SPAWN_XZ) < 5.6
            || (x.abs() < 7.5 && (z + 20.0).abs() < 4.5);
        if in_practice || occupied || trail_distance(x, z) < 3.3 || hash(i * 7 + 4) < 0.09 {
            continue;
        }
        let k = hash(i * 137 + 11);
        let kind = if k < 0.17 {
            Dead
        } else if k < 0.40 {
            Oak
        } else {
            Pine
        };
        let h = 5.7 + 5.0 * hash(i * 91 + 7);
        let spread = match kind {
            Dead => 3.4,
            Oak => 4.9,
            _ => 3.58,
        } * (h / 7.5);
        list.push(prop(kind, x, z, spread, h, spread, hash(i + 1209) * 6.28));
    }
    for i in 0..92_u32 {
        let x = -28.5 + hash(i * 29 + 311) * 57.0;
        let z = -38.0 + hash(i * 47 + 841) * 74.0;
        if trail_distance(x, z) < 1.35
            || Vec2::new(x, z).distance(TRAINING_LINE_XZ) < 3.0
            || (x.abs() < 5.8 && (z + 20.0).abs() < 5.0)
        {
            continue;
        }
        let h = 0.23 + hash(i * 3 + 17) * 0.56;
        list.push(prop(
            Fern,
            x,
            z,
            h * 1.72,
            h,
            h * 1.60,
            hash(i + 367) * 6.28,
        ));
    }
    list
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

pub fn build_geometry() -> LevelGeometry {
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
    LevelGeometry {
        portal: false,
        half_size: Vec2::new(30.0, 40.0),
        floor: ground_height,
        obstacles,
    }
}

fn vertex_color(x: f32, z: f32) -> [f32; 4] {
    let noisy = (x * 0.95 + (z * 1.9).sin() * 0.40).sin() * (z * 0.74 + x * 0.42).cos();
    let forest = smoothstep(0.8, 2.75, trail_distance(x, z) + 0.34 * noisy);
    let courtyard = (1.0 - smoothstep(8.5, 12.0, x.abs())) * smoothstep(25.0, 35.0, -z);
    let colors = Vec3::new(0.127, 0.095, 0.070)
        .lerp(Vec3::new(0.060, 0.090, 0.064), forest)
        .lerp(Vec3::new(0.114, 0.136, 0.129), courtyard)
        * (1.0 + 0.22 * noisy + 0.14 * (x * 0.18 - z * 0.2).sin());
    [colors.x, colors.y, colors.z, 1.0]
}

fn terrain() -> Mesh {
    // One 1.0 m indexed grid, including a visual border beyond the playable area.
    const NX: usize = 83;
    const NZ: usize = 99;
    let mut points = Vec::with_capacity(NX * NZ);
    let mut normals = Vec::with_capacity(NX * NZ);
    let mut colors = Vec::with_capacity(NX * NZ);
    let mut uv = Vec::with_capacity(NX * NZ);
    let mut indices = Vec::with_capacity((NX - 1) * (NZ - 1) * 6);
    let step = 0.12;
    for z in 0..NZ {
        for x in 0..NX {
            let px = x as f32 - (NX / 2) as f32;
            let pz = z as f32 - (NZ / 2) as f32;
            points.push([px, terrain_height(px, pz), pz]);
            normals.push(
                Vec3::new(
                    terrain_height(px - step, pz) - terrain_height(px + step, pz),
                    2.0 * step,
                    terrain_height(px, pz - step) - terrain_height(px, pz + step),
                )
                .normalize()
                .to_array(),
            );
            colors.push(vertex_color(px, pz));
            uv.push([px * 0.56, pz * 0.56]);
            if x + 1 < NX && z + 1 < NZ {
                let k = (z * NX + x) as u32;
                indices.extend([
                    k,
                    k + NX as u32,
                    k + 1,
                    k + 1,
                    k + NX as u32,
                    k + NX as u32 + 1,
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
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[derive(Component)]
struct Ember {
    center: Vec3,
    phase: f32,
}
#[derive(Component)]
struct FireLight(f32);

fn setup_ruins(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(ClearColor(FOG));
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.75, 0.82, 1.0),
        brightness: 495.0,
        ..default()
    });
    commands.spawn((
        Name::new("Ruins — twilight key"),
        DirectionalLight {
            color: Color::srgb(0.80, 0.89, 1.0),
            illuminance: 9850.0,
            shadows_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 32.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(8.0, 11.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Name::new("Ruins — cool rim"),
        DirectionalLight {
            color: Color::srgb(0.50, 0.70, 0.75),
            illuminance: 2150.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-12.0, 4.0, -11.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    use bevy::image::{
        ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
    };
    let ground_image = assets.load_with_settings(
        "models/environment/forest-ground.jpg",
        |s: &mut ImageLoaderSettings| {
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        },
    );
    let ground = materials.add(StandardMaterial {
        base_color_texture: Some(ground_image),
        perceptual_roughness: 0.96,
        reflectance: 0.22,
        ..default()
    });
    commands.spawn((
        Name::new("Ruins terrain"),
        Mesh3d(meshes.add(terrain())),
        MeshMaterial3d(ground),
    ));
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
    let spark = meshes.add(Sphere::new(0.030).mesh().uv(5, 4));
    let spark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.99, 0.68, 0.24),
        emissive: LinearRgba::rgb(3.2, 0.92, 0.15),
        unlit: true,
        ..default()
    });
    for (index, place) in [CAMP, HOLD].into_iter().enumerate() {
        let center = Vec3::new(place.x, ground_height(place.x, place.y) + 0.81, place.y);
        commands.spawn((
            Name::new("Ruins bonfire light"),
            PointLight {
                color: Color::srgb(1.0, 0.61, 0.27),
                intensity: 32500.0,
                range: 9.5,
                radius: 0.36,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(center),
            FireLight(index as f32 * 2.7),
        ));
        for i in 0..6 {
            commands.spawn((
                Name::new("Floating ember"),
                Mesh3d(spark.clone()),
                MeshMaterial3d(spark_mat.clone()),
                Transform::from_translation(center),
                Ember {
                    center,
                    phase: index as f32 * 11.0 + i as f32 * 0.49,
                },
            ));
        }
    }
}

fn setup_fog(mut commands: Commands, cameras: Query<Entity, Added<Camera3d>>) {
    for entity in &cameras {
        commands.entity(entity).insert((
            Tonemapping::None,
            DistanceFog {
                color: FOG,
                falloff: FogFalloff::Linear {
                    start: 13.0,
                    end: 53.0,
                },
                ..default()
            },
        ));
    }
}

fn drift_embers(
    time: Res<Time>,
    mut sparks: Query<(&Ember, &mut Transform)>,
    mut lights: Query<(&FireLight, &mut PointLight)>,
) {
    let t = time.elapsed_secs();
    for (spark, mut pose) in &mut sparks {
        let f = (spark.phase + t * 0.35).fract();
        pose.translation = spark.center
            + Vec3::new(
                (f * 5.0 + spark.phase).sin() * (0.2 + f * 0.28),
                f * 2.3,
                (f * 4.8 - spark.phase).cos() * (0.20 + f * 0.31),
            );
        pose.scale = Vec3::splat((4.0 * f * (1.0 - f)).max(0.04));
    }
    for (phase, mut light) in &mut lights {
        light.intensity =
            32100.0 + 2190.0 * (t * 3.41 + phase.0).sin() + 1100.0 * (t * 9.42 - phase.0).cos();
    }
}
