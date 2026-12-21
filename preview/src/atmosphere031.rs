use crate::{
    level::LevelGeometry,
    player_control::FollowCamera,
    ruins::{ground_height, CAMP},
};
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    pbr::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
};

pub const HORIZON: Color = Color::srgb(0.272, 0.345, 0.393);
const FIRE_INTENSITY: f32 = 17_200.;

#[derive(Resource)]
pub struct Quality(pub u8);
impl Quality {
    pub fn from_launch() -> Self {
        #[cfg(target_arch = "wasm32")]
        let q = forest_quality();
        #[cfg(not(target_arch = "wasm32"))]
        let q = 1;
        Self(q.min(2))
    }
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function forest_quality(){
 const q=new URLSearchParams(location.search).get('quality');
 return q==='low'?0:q==='high'?2:1;
}
"#)]
extern "C" {
    fn forest_quality() -> u8;
}

pub struct ForestAtmosphere;
impl Plugin for ForestAtmosphere {
    fn build(&self, app: &mut App) {
        app.insert_resource(Quality::from_launch())
            .add_systems(Startup, create.run_if(in_forest))
            .add_systems(
                Update,
                (setup_fog, animate)
                    .after(crate::player_control::PlayerControlSet::Camera)
                    .run_if(in_forest),
            );
    }
}
fn in_forest(level: Res<LevelGeometry>) -> bool {
    !level.portal
}

#[derive(Component)]
struct WarmFire;
#[derive(Component)]
struct Sky;
#[derive(Component)]
struct Sprite {
    kind: u8,
    seed: f32,
    origin: Vec3,
}

fn twilight() -> Mesh {
    let (slices, stacks) = (100, 54);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let moon = Vec3::new(0.34, 0.23, -0.91).normalize();
    let linear =
        |r, g, b| Vec3::from_array(Color::srgb(r, g, b).to_linear().to_f32_array_no_alpha());
    for v in 0..=stacks {
        let lat = (v as f32 / stacks as f32 - 0.5) * std::f32::consts::PI;
        for u in 0..=slices {
            let a = u as f32 / slices as f32 * std::f32::consts::TAU;
            let unit = Vec3::new(a.sin() * lat.cos(), lat.sin(), a.cos() * lat.cos());
            let high = (unit.y.max(0.) * 2.35).min(1.).powf(0.72_f32);
            let horizon = Vec3::from_array(HORIZON.to_linear().to_f32_array_no_alpha());
            let mut color = horizon.lerp(linear(0.054, 0.086, 0.143), high);
            let direction = (unit.dot(moon).max(0.)).powf(10.);
            let veil = (unit.x * 13. + unit.y * 25. + (unit.z * 11.).sin()).sin()
                * (unit.x * 21. - unit.z * 13.).cos();
            color += linear(0.29, 0.30, 0.35) * direction * (0.34 + 0.12 * veil);
            // Low, soft bands keep the sky from reading as a flat colour behind the canopy.
            let band = (unit.y * 19. + (unit.x * 5. + unit.z * 4.).sin()).sin();
            color += linear(0.18, 0.20, 0.23) * band.max(0.) * (1. - high) * 0.08;
            positions.push((unit * 120.).to_array());
            normals.push((-unit).to_array());
            colors.push([color.x, color.y, color.z, 1.]);
            if u < slices && v < stacks {
                let i = v * (slices + 1) + u;
                let n = slices + 1;
                indices.extend([i, i + 1, i + n, i + 1, i + n + 1, i + n]);
            }
        }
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

fn create(
    mut commands: Commands,
    quality: Res<Quality>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(ClearColor(HORIZON));
    commands.insert_resource(AmbientLight {
        // Broad, near-neutral skylight preserves the green cloth inside tree shadows.
        color: Color::srgb(0.88, 0.93, 1.0),
        brightness: 515.,
        ..default()
    });
    commands.spawn((
        Name::new("Сумеречный свет между деревьями"),
        DirectionalLight {
            color: Color::srgb(0.81, 0.90, 1.0),
            illuminance: 8_100.,
            shadows_enabled: quality.0 > 0,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: if quality.0 == 2 { 40. } else { 24. },
            ..default()
        }
        .build(),
        Transform::from_xyz(9., 12., -12.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let sky = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Name::new("Градиент сумеречного неба"),
        Mesh3d(meshes.add(twilight())),
        MeshMaterial3d(sky),
        Sky,
        NotShadowCaster,
        NotShadowReceiver,
    ));
    let floor = Vec3::new(CAMP.x, ground_height(CAMP.x, CAMP.y), CAMP.y);
    commands.spawn((
        Name::new("Мягкий свет углей"),
        PointLight {
            color: Color::srgb(1., 0.66, 0.34),
            intensity: FIRE_INTENSITY,
            range: 8.5,
            radius: 0.46,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(floor + Vec3::Y * 0.52),
        WarmFire,
    ));
    let plane = meshes.add(Rectangle::new(1., 1.));
    let sprite = |name| StandardMaterial {
        base_color_texture: Some(assets.load(name)),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    };
    let flame = materials.add(sprite("textures/forest031/camp-flame.png"));
    let smoke = materials.add(StandardMaterial {
        base_color: Color::srgba(0.90, 0.93, 0.98, 0.72),
        ..sprite("textures/forest031/camp-smoke.png")
    });
    let dot = materials.add(sprite("textures/forest031/spark.png"));
    for (kind, num, mat) in [
        (0, 3, &flame),
        (1, [2, 5, 7][quality.0 as usize], &smoke),
        (2, [7, 14, 18][quality.0 as usize], &dot),
        (3, [0, 10, 20][quality.0 as usize], &dot),
    ] {
        for i in 0..num {
            let origin = if kind == 3 {
                Vec3::new(
                    (i as f32 * 2.34).cos() * 10.,
                    0.65,
                    26. + (i as f32 * 4.77).sin() * 12.,
                )
            } else {
                floor
            };
            commands.spawn((
                Name::new(match kind {
                    0 => "Пламя",
                    1 => "Дым",
                    2 => "Искра",
                    _ => "Пепел",
                }),
                Mesh3d(plane.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(origin),
                Sprite {
                    kind,
                    seed: i as f32,
                    origin,
                },
                NotShadowCaster,
                NotShadowReceiver,
            ));
        }
    }
}

fn setup_fog(mut commands: Commands, cameras: Query<Entity, Added<FollowCamera>>) {
    for entity in &cameras {
        commands.entity(entity).insert((
            // Keep the LDR WebGL2 path: exposure is balanced by the lights, not an HDR pass.
            Tonemapping::None,
            DistanceFog {
                color: HORIZON,
                falloff: FogFalloff::Linear {
                    start: 17.,
                    end: 81.,
                },
                ..default()
            },
        ));
    }
}

fn animate(
    time: Res<Time>,
    camera: Query<&Transform, (With<FollowCamera>, Without<Sky>, Without<Sprite>)>,
    mut sky: Query<&mut Transform, (With<Sky>, Without<Sprite>, Without<FollowCamera>)>,
    mut sprites: Query<(&Sprite, &mut Transform), (Without<Sky>, Without<FollowCamera>)>,
    mut light: Query<&mut PointLight, With<WarmFire>>,
) {
    let Ok(cam) = camera.get_single() else {
        return;
    };
    let t = time.elapsed_secs();
    if let Ok(mut s) = sky.get_single_mut() {
        s.translation = cam.translation;
    }
    for mut l in &mut light {
        l.intensity = FIRE_INTENSITY + 1000. * (t * 3.8).sin() + 480. * (t * 8.7).cos();
    }
    for (sprite, mut pose) in &mut sprites {
        let i = sprite.seed;
        let wobble = (i * 2.73 + t * 5.7).sin();
        let p = (i * 0.173 + t * 0.31).fract();
        let (offset, scale, tilt) = match sprite.kind {
            0 => (
                Vec3::new(
                    (i - 1.) * 0.16 + wobble * 0.04,
                    0.33 + 0.07 * wobble,
                    i * 0.066,
                ),
                Vec3::new(0.38 + 0.07 * wobble, 0.61 + 0.15 * wobble, 1.),
                0.07 * wobble,
            ),
            1 => (
                Vec3::new(
                    1.38 * p + 0.20 * (i + p * 5.).sin(),
                    0.55 + p * 2.13,
                    -0.6 * p,
                ),
                Vec3::splat((0.2 + 1.53 * p) * ((1. - p) * 8.).min(1.).max(0.04)),
                i + p * 2.,
            ),
            2 => (
                Vec3::new(
                    0.23 * (i + p * 7.).sin() + 0.54 * p,
                    0.38 + p * 1.7,
                    -0.28 * p + 0.21 * (i + p * 7.).cos(),
                ),
                Vec3::splat(0.071 * (1. - p) + 0.01),
                0.,
            ),
            _ => (
                Vec3::new(0.9 * p, (1. - p) * 2., p * 1.8),
                Vec3::splat(0.029 + 0.016 * wobble),
                0.,
            ),
        };
        pose.translation = sprite.origin + offset;
        pose.rotation = cam.rotation * Quat::from_rotation_z(tilt);
        pose.scale = scale;
    }
}
