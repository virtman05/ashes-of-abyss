use std::f32::consts::PI;

use bevy::app::Animation;
use bevy::asset::{LoadState, RecursiveDependencyLoadState};
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::render::mesh::skinning::SkinnedMesh;
use bevy::render::view::VisibilitySystems;
use bevy::scene::SceneInstanceReady;

use super::animation::CharacterClips;
use super::equipment::prepare_sockets;
use super::{
    profile::{Appearance, ARCHER, EIRIN},
    Locomotion, PlayerCharacter,
};

pub(super) fn configure(app: &mut App) {
    app.add_systems(Startup, spawn_character)
        .add_systems(Update, load_visual)
        .add_systems(
            PostUpdate,
            reveal_visual
                .after(Animation)
                .before(VisibilitySystems::VisibilityPropagate),
        );
}

#[derive(Component)]
struct PendingCharacter {
    model: Handle<Gltf>,
    appearance: &'static Appearance,
}

#[derive(Component)]
struct CharacterVisual {
    root: Entity,
    clips: CharacterClips,
    appearance: &'static Appearance,
}

#[derive(Component)]
struct RevealAfterPose {
    skip_first: bool,
}

fn spawn_character(
    mut commands: Commands,
    assets: Res<AssetServer>,
    level: Res<crate::level::LevelGeometry>,
) {
    let spawn = if level.portal {
        Vec3::new(0.0, 0.25, 4.2)
    } else {
        let p = crate::ruins::SPAWN_XZ;
        Vec3::new(p.x, level.ground(p), p.y)
    };
    let appearance = &EIRIN;
    commands.spawn((
        Name::new(appearance.display_name),
        PlayerCharacter,
        ARCHER,
        Locomotion::Idle,
        Transform::from_translation(spawn).with_rotation(Quat::from_rotation_y(PI)),
        Visibility::Inherited,
        PendingCharacter {
            model: assets.load(appearance.asset),
            appearance,
        },
    ));
}

fn load_visual(
    mut commands: Commands,
    waiting: Query<(Entity, &PendingCharacter)>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    for (root, pending) in &waiting {
        match assets.get_load_states(pending.model.id()) {
            Some((LoadState::Failed(problem), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(problem))) => {
                commands.entity(root).remove::<PendingCharacter>();
                load_error(
                    &mut commands,
                    root,
                    pending.appearance,
                    &problem.to_string(),
                );
                continue;
            }
            _ if !assets.is_loaded_with_dependencies(pending.model.id()) => continue,
            _ => {}
        }
        let Some(gltf) = gltfs.get(&pending.model) else {
            continue;
        };
        commands.entity(root).remove::<PendingCharacter>();
        let Some(scene) = gltf.default_scene.as_ref().or_else(|| gltf.scenes.first()) else {
            load_error(&mut commands, root, pending.appearance, "в файле нет сцены");
            continue;
        };
        let clips = match CharacterClips::load(gltf, pending.appearance.motion, &mut graphs) {
            Ok(clips) => clips,
            Err(problem) => {
                load_error(&mut commands, root, pending.appearance, &problem);
                continue;
            }
        };
        let visual = commands
            .spawn((
                Name::new(pending.appearance.display_name),
                CharacterVisual {
                    root,
                    clips,
                    appearance: pending.appearance,
                },
                SceneRoot(scene.clone()),
                Visibility::Hidden,
            ))
            .observe(bind_scene)
            .id();
        commands.entity(root).add_child(visual);
    }
}

fn bind_scene(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    visuals: Query<&CharacterVisual>,
    scene_spawner: Res<SceneSpawner>,
    locomotion: Query<(&Locomotion, &Transform)>,
    mut players: Query<&mut AnimationPlayer>,
    names: Query<&Name>,
    skins: Query<&SkinnedMesh>,
    parents: Query<&Parent>,
) {
    let scene = trigger.entity();
    let Ok(visual) = visuals.get(scene) else {
        return;
    };
    let entities: Vec<_> = scene_spawner
        .iter_instance_entities(trigger.event().instance_id)
        .collect();
    // The animation targets in a glTF scene point at its own player. Never bind
    // unrelated animation players or guess a node by traversal order.
    let mut bound = 0;
    for &entity in &entities {
        if let Ok(mut player) = players.get_mut(entity) {
            let Ok((&state, transform)) = locomotion.get(visual.root) else {
                return;
            };
            commands.entity(entity).insert(visual.clips.start(
                visual.root,
                transform.translation,
                state,
                &mut player,
            ));
            bound += 1;
        }
    }
    if bound == 0 {
        load_error(
            &mut commands,
            visual.root,
            visual.appearance,
            "у сцены нет AnimationPlayer",
        );
        return;
    }
    let sockets = prepare_sockets(
        &mut commands,
        &entities,
        &names,
        &skins,
        &parents,
        visual.appearance,
    );
    commands
        .entity(scene)
        .insert(RevealAfterPose { skip_first: true });
    info!(
        "Character rig ready: {}; {bound} player(s), {sockets}/{} equipment sockets",
        visual.appearance.display_name,
        visual.appearance.sockets.len()
    );
}

fn reveal_visual(
    mut commands: Commands,
    mut visuals: Query<(Entity, &mut Visibility, &mut RevealAfterPose)>,
) {
    for (entity, mut visibility, mut pending) in &mut visuals {
        // Assets<AnimationGraph> emits its Added event during Last, after the
        // PostUpdate in which we constructed it. Give Bevy one extra pose pass.
        if pending.skip_first {
            pending.skip_first = false;
            continue;
        }
        // This system runs after the animation pose and before visibility
        // propagation, so there is no visible bind-pose frame.
        *visibility = Visibility::Inherited;
        commands.entity(entity).remove::<RevealAfterPose>();
    }
}

fn load_error(commands: &mut Commands, root: Entity, appearance: &Appearance, details: &str) {
    error!("Character asset failed ({}): {details}", appearance.asset);
    commands.entity(root).remove::<PendingCharacter>();
    commands.spawn((
        Text::new(format!(
            "Не удалось загрузить модель: {}",
            appearance.display_name
        )),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.72, 0.61)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(18.0),
            left: Val::Px(18.0),
            ..default()
        },
    ));
}
