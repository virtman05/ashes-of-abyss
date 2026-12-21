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
use super::{Locomotion, PlayerCharacter};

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

const CHARACTER_ASSET: &str = "models/characters/archer/eirin.glb";

#[derive(Component)]
struct PendingCharacter(Handle<Gltf>);

#[derive(Component)]
struct CharacterVisual {
    root: Entity,
    clips: CharacterClips,
}

#[derive(Component)]
struct RevealAfterPose {
    skip_first: bool,
}

fn spawn_character(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Name::new("Эйрин Вейл"),
        PlayerCharacter,
        Locomotion::Idle,
        Transform::from_xyz(0.0, 0.25, 4.2).with_rotation(Quat::from_rotation_y(PI)),
        Visibility::Inherited,
        PendingCharacter(assets.load(CHARACTER_ASSET)),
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
        match assets.get_load_states(pending.0.id()) {
            Some((LoadState::Failed(problem), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(problem))) => {
                commands.entity(root).remove::<PendingCharacter>();
                load_error(&mut commands, root, &problem.to_string());
                continue;
            }
            _ if !assets.is_loaded_with_dependencies(pending.0.id()) => continue,
            _ => {}
        }
        let Some(gltf) = gltfs.get(&pending.0) else {
            continue;
        };
        commands.entity(root).remove::<PendingCharacter>();
        let Some(scene) = gltf.default_scene.as_ref().or_else(|| gltf.scenes.first()) else {
            load_error(&mut commands, root, "в файле нет сцены");
            continue;
        };
        let clips = match CharacterClips::load(gltf, &mut graphs) {
            Ok(clips) => clips,
            Err(problem) => {
                load_error(&mut commands, root, &problem);
                continue;
            }
        };
        let visual = commands
            .spawn((
                Name::new("Eirin rigged visual"),
                CharacterVisual { root, clips },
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
        load_error(&mut commands, visual.root, "у сцены нет AnimationPlayer");
        return;
    }
    let sockets = prepare_sockets(&mut commands, &entities, &names, &skins, &parents);
    commands
        .entity(scene)
        .insert(RevealAfterPose { skip_first: true });
    info!("Eirin rig ready: Idle, Walk, Run; {bound} player(s), {sockets}/5 equipment sockets");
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

fn load_error(commands: &mut Commands, root: Entity, details: &str) {
    error!("Eirin asset failed ({CHARACTER_ASSET}): {details}");
    commands.entity(root).remove::<PendingCharacter>();
    commands.spawn((
        Text::new("Не удалось загрузить модель Эйрин."),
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
