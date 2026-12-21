use bevy::prelude::*;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::core_pipeline::tonemapping::Tonemapping;
use std::f32::consts::{PI, TAU};

#[derive(Component)]
struct PortalRing {
    speed: f32,
}

#[derive(Component)]
struct Crystal {
    base_height: f32,
    offset: f32,
}

#[derive(Component)]
struct PortalLight;

#[derive(Component)]
struct CameraController {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

fn main() {
    App::new()
        .insert_resource(ClearColor(
            Color::srgb(0.025, 0.035, 0.075),
        ))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.55, 0.65, 1.0),
            brightness: 180.0,
            ..default()
        })
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Пепел Бездны — Перерождение"
                        .to_string(),

                    resolution: (1280.0, 720.0).into(),

                    fit_canvas_to_parent: true,

                    ..default()
                }),

                ..default()
            }),
        )
        .add_systems(Startup, setup_world)
        .add_systems(
            Update,
            (
                animate_portal,
                animate_crystals,
                animate_light,
                camera_control,
            ),
        )
        .run();
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Камера

    commands.spawn((
        Camera3d::default(),

        Tonemapping::None,

        Transform::from_xyz(0.0, 5.0, 12.0)
            .looking_at(
                Vec3::new(0.0, 2.0, 0.0),
                Vec3::Y,
            ),

        CameraController {
            yaw: 0.0,
            pitch: 0.28,
            distance: 12.0,
        },
    ));

    // Лунное освещение

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.65, 0.76, 1.0),
            illuminance: 4500.0,
            shadows_enabled: true,
            ..default()
        },

        Transform::from_rotation(
            Quat::from_euler(
                EulerRot::XYZ,
                -1.0,
                -0.65,
                0.0,
            ),
        ),
    ));

    // Материал земли

    let ground_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.09,
                0.105,
                0.13,
            ),

            perceptual_roughness: 0.95,

            ..default()
        });

    // Камень

    let stone_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.27,
                0.29,
                0.35,
            ),

            metallic: 0.08,

            perceptual_roughness: 0.85,

            ..default()
        });

    // Древний тёмный металл

    let metal_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.17,
                0.13,
                0.22,
            ),

            metallic: 0.85,

            perceptual_roughness: 0.32,

            ..default()
        });

    // Золото

    let gold_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.9,
                0.58,
                0.18,
            ),

            metallic: 0.88,

            perceptual_roughness: 0.25,

            ..default()
        });

    // Фиолетовая энергия

    let magic_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.45,
                0.08,
                0.95,
            ),

            emissive: LinearRgba::rgb(
                2.5,
                0.15,
                6.0,
            ),

            metallic: 0.15,

            perceptual_roughness: 0.2,

            ..default()
        });

    // Голубая энергия

    let blue_material =
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.1,
                0.65,
                1.0,
            ),

            emissive: LinearRgba::rgb(
                0.1,
                1.5,
                4.0,
            ),

            ..default()
        });

    // Земля

    commands.spawn((
        Mesh3d(meshes.add(
            Plane3d::default()
                .mesh()
                .size(100.0, 100.0),
        )),

        MeshMaterial3d(ground_material),

        Transform::from_xyz(
            0.0,
            -0.25,
            0.0,
        ),
    ));

    // Центральная каменная площадка

    let platform_mesh = meshes.add(
        Cylinder::new(8.0, 0.5),
    );

    commands.spawn((
        Mesh3d(platform_mesh),

        MeshMaterial3d(
            stone_material.clone(),
        ),

        Transform::from_xyz(
            0.0,
            0.0,
            0.0,
        ),
    ));

    // Декоративные окружности на земле

    for radius in [3.0, 5.5, 7.5] {
        let ring_mesh = meshes.add(
            Torus::new(
                radius - 0.035,
                radius + 0.035,
            ),
        );

        commands.spawn((
            Mesh3d(ring_mesh),

            MeshMaterial3d(
                gold_material.clone(),
            ),

            Transform::from_xyz(
                0.0,
                0.27,
                0.0,
            ),
        ));
    }

    // Древние колонны

    let column_mesh = meshes.add(
        Cylinder::new(0.38, 5.0),
    );

    let column_base_mesh = meshes.add(
        Cylinder::new(0.65, 0.35),
    );

    let column_cap_mesh = meshes.add(
        Cylinder::new(0.58, 0.25),
    );

    for i in 0..16 {
        let angle =
            i as f32 * TAU / 16.0;

        let x = angle.cos() * 9.0;
        let z = angle.sin() * 9.0;

        // Оставляем проход

        if z > 6.0 && x.abs() < 4.0 {
            continue;
        }

        let height =
            0.75 + (i % 4) as f32 * 0.1;

        commands.spawn((
            Mesh3d(column_mesh.clone()),

            MeshMaterial3d(
                stone_material.clone(),
            ),

            Transform::from_xyz(
                x,
                2.5 * height,
                z,
            )
            .with_scale(
                Vec3::new(
                    1.0,
                    height,
                    1.0,
                ),
            ),
        ));

        // Основание колонны

        commands.spawn((
            Mesh3d(column_base_mesh.clone()),

            MeshMaterial3d(
                metal_material.clone(),
            ),

            Transform::from_xyz(
                x,
                0.1,
                z,
            ),
        ));

        // Верхушка колонны

        commands.spawn((
            Mesh3d(column_cap_mesh.clone()),

            MeshMaterial3d(
                gold_material.clone(),
            ),

            Transform::from_xyz(
                x,
                5.0 * height,
                z,
            ),
        ));
    }

    // Основание портала

    commands.spawn((
        Mesh3d(meshes.add(
            Cylinder::new(2.8, 0.4),
        )),

        MeshMaterial3d(
            metal_material.clone(),
        ),

        Transform::from_xyz(
            0.0,
            0.45,
            -1.5,
        ),
    ));

    // Внешнее кольцо портала

    commands.spawn((
        Mesh3d(meshes.add(
            Torus::new(2.15, 2.45),
        )),

        MeshMaterial3d(
            metal_material.clone(),
        ),

        Transform::from_xyz(
            0.0,
            3.0,
            -1.5,
        )
        .with_rotation(
            Quat::from_rotation_x(PI * 0.5),
        ),
    ));

    // Внутреннее кольцо энергии

    commands.spawn((
        Mesh3d(meshes.add(
            Torus::new(1.96, 2.04),
        )),

        MeshMaterial3d(
            magic_material.clone(),
        ),

        Transform::from_xyz(
            0.0,
            3.0,
            -1.5,
        )
        .with_rotation(
            Quat::from_rotation_x(PI * 0.5),
        ),

        PortalRing {
            speed: 0.22,
        },
    ));

    // Вращающиеся магические кольца

    for i in 0..3 {
        let radius =
            1.55 + i as f32 * 0.14;

        let rotation =
            Quat::from_euler(
                EulerRot::XYZ,
                PI * 0.5,
                i as f32 * 0.4,
                i as f32 * 0.35,
            );

        commands.spawn((
            Mesh3d(meshes.add(
                Torus::new(
                    radius - 0.025,
                    radius + 0.025,
                ),
            )),

            MeshMaterial3d(
                if i % 2 == 0 {
                    magic_material.clone()
                } else {
                    blue_material.clone()
                },
            ),

            Transform::from_xyz(
                0.0,
                3.0,
                -1.5,
            )
            .with_rotation(rotation),

            PortalRing {
                speed: if i % 2 == 0 {
                    0.45
                } else {
                    -0.65
                },
            },
        ));
    }

    // Парящие кристаллы

    let crystal_mesh = meshes.add(
        Sphere::new(0.22)
            .mesh()
            .ico(1)
            .unwrap(),
    );

    for i in 0..12 {
        let angle =
            i as f32 * TAU / 12.0;

        let radius = 5.8;

        let x = angle.cos() * radius;
        let z = angle.sin() * radius;

        let height =
            1.25 + (i % 3) as f32 * 0.3;

        commands.spawn((
            Mesh3d(crystal_mesh.clone()),

            MeshMaterial3d(
                if i % 2 == 0 {
                    magic_material.clone()
                } else {
                    blue_material.clone()
                },
            ),

            Transform::from_xyz(
                x,
                height,
                z,
            )
            .with_scale(
                Vec3::new(0.7, 1.8, 0.7),
            ),

            Crystal {
                base_height: height,
                offset: angle,
            },
        ));
    }

    // Источник света портала

    commands.spawn((
        PointLight {
            color: Color::srgb(
                0.55,
                0.15,
                1.0,
            ),

            intensity: 75000.0,

            range: 14.0,

            shadows_enabled: false,

            ..default()
        },

        Transform::from_xyz(
            0.0,
            3.0,
            -0.5,
        ),

        PortalLight,
    ));

    // Дополнительные источники освещения

    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            PointLight {
                color: Color::srgb(
                    0.15,
                    0.55,
                    1.0,
                ),

                intensity: 18000.0,

                range: 9.0,

                shadows_enabled: false,

                ..default()
            },

            Transform::from_xyz(
                side * 5.0,
                2.5,
                1.0,
            ),
        ));
    }
}

fn animate_portal(
    time: Res<Time>,
    mut rings: Query<(
        &PortalRing,
        &mut Transform,
    )>,
) {
    for (ring, mut transform) in &mut rings {
        transform.rotate_y(
            ring.speed * time.delta_secs(),
        );

        transform.rotate_local_x(
            ring.speed
                * 0.25
                * time.delta_secs(),
        );
    }
}

fn animate_crystals(
    time: Res<Time>,
    mut crystals: Query<(
        &Crystal,
        &mut Transform,
    )>,
) {
    let elapsed = time.elapsed_secs();

    for (crystal, mut transform) in &mut crystals {
        transform.translation.y =
            crystal.base_height
                + (
                    elapsed * 1.6
                        + crystal.offset
                ).sin() * 0.25;

        transform.rotate_y(
            time.delta_secs() * 0.9,
        );
    }
}

fn animate_light(
    time: Res<Time>,
    mut lights: Query<
        &mut PointLight,
        With<PortalLight>,
    >,
) {
    for mut light in &mut lights {
        light.intensity =
            75000.0
                + (
                    time.elapsed_secs() * 2.0
                ).sin() * 12000.0;
    }
}

fn camera_control(
    mut motion: EventReader<MouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    buttons: Res<ButtonInput<MouseButton>>,

    mut cameras: Query<(
        &mut CameraController,
        &mut Transform,
    )>,
) {
    let mut delta = Vec2::ZERO;

    for event in motion.read() {
        delta += event.delta;
    }

    let mut zoom = 0.0;

    for event in wheel.read() {
        zoom += event.y;
    }

    for (mut controller, mut transform) in
        &mut cameras
    {
        if buttons.pressed(MouseButton::Left) {
            controller.yaw -=
                delta.x * 0.005;

            controller.pitch +=
                delta.y * 0.004;

            controller.pitch =
                controller.pitch.clamp(
                    0.08,
                    1.35,
                );
        }

        controller.distance =
            (
                controller.distance
                    - zoom * 0.7
            ).clamp(4.0, 25.0);

        let target =
            Vec3::new(0.0, 2.0, 0.0);

        let horizontal =
            controller.distance
                * controller.pitch.cos();

        let position = Vec3::new(
            controller.yaw.sin()
                * horizontal,

            controller.distance
                * controller.pitch.sin(),

            controller.yaw.cos()
                * horizontal,
        );

        transform.translation =
            target + position;

        transform.look_at(
            target,
            Vec3::Y,
        );
    }
}
