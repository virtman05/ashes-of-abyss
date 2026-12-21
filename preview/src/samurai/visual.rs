use std::collections::HashMap;

use bevy::{
    animation::graph::AnimationNodeIndex,
    asset::{LoadState, RecursiveDependencyLoadState},
    gltf::Gltf,
    prelude::*,
    scene::SceneInstanceReady,
};

use super::{
    duel::{Move, HEAVY_CONTACT, LIGHT_CONTACT},
    Actor, Arena,
};

const MODEL: &str = "models/characters/samurai/samurai.glb";
const NAMES: [&str; 13] = [
    "Idle",
    "Walk",
    "Run",
    "Dodge",
    "Light1",
    "Light2",
    "Light3",
    "Parry",
    "Dash",
    "HeavyCombo",
    "Hit",
    "Death",
    "LightCombo",
];

#[derive(Resource)]
pub(super) struct SamuraiModel(Handle<Gltf>);

#[derive(Component)]
pub(super) struct Fallback;

#[derive(Component)]
pub(super) struct PlayerSwordJoint;

#[derive(Clone)]
struct Clips {
    graph: Handle<AnimationGraph>,
    indices: HashMap<&'static str, (AnimationNodeIndex, Handle<AnimationClip>)>,
}

impl Clips {
    fn choose(&self, pose: Move) -> (&'static str, AnimationNodeIndex, &Handle<AnimationClip>) {
        let preferred = match pose {
            Move::Idle => "Idle",
            Move::Walk => "Walk",
            Move::Run => "Run",
            Move::Dodge => "Dodge",
            Move::Heavy => "HeavyCombo",
            Move::Light(1) | Move::Windup => "Light1",
            Move::Light(2) => "Light2",
            Move::Light(_) => "Light3",
            Move::Parry => "Parry",
            Move::Dash => "Dash",
            Move::Hit | Move::Countered => "Hit",
            Move::Down => "Death",
        };
        let name = if self.indices.contains_key(preferred) {
            preferred
        } else {
            match preferred {
                "Run" if self.indices.contains_key("Walk") => "Walk",
                "HeavyCombo" if self.indices.contains_key("Light3") => "Light3",
                "Light2" | "Light3" | "Dash" if self.indices.contains_key("Light1") => "Light1",
                "Death" if self.indices.contains_key("Hit") => "Hit",
                _ => "Idle",
            }
        };
        let &(index, ref clip) = self
            .indices
            .get(name)
            .expect("Idle is checked during loading");
        (name, index, clip)
    }
}

#[derive(Component)]
struct PendingScene {
    actor: Actor,
    root: Entity,
    clips: Clips,
}

#[derive(Component)]
pub(super) struct FighterAnimation {
    actor: Actor,
    clips: Clips,
    current: Move,
}

pub(super) fn load_model(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(SamuraiModel(assets.load(MODEL)));
}

pub(super) fn resolve_model(
    mut commands: Commands,
    pending: Option<Res<SamuraiModel>>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    roots: Query<(Entity, &Actor)>,
    mut arena: ResMut<Arena>,
) {
    let Some(pending) = pending else {
        return;
    };
    match assets.get_load_states(pending.0.id()) {
        Some((LoadState::Failed(problem), _, _))
        | Some((_, _, RecursiveDependencyLoadState::Failed(problem))) => {
            error!("Samurai model unavailable: {problem}");
            arena.model_problem = true;
            commands.remove_resource::<SamuraiModel>();
            return;
        }
        _ if !assets.is_loaded_with_dependencies(pending.0.id()) => return,
        _ => {}
    }
    let Some(gltf) = gltfs.get(&pending.0) else {
        return;
    };
    let Some(scene) = gltf.default_scene.as_ref().or_else(|| gltf.scenes.first()) else {
        arena.model_problem = true;
        commands.remove_resource::<SamuraiModel>();
        return;
    };
    if !gltf.named_animations.contains_key("Idle") || !gltf.named_animations.contains_key("Walk") {
        error!("Samurai glTF requires named Idle and Walk clips");
        arena.model_problem = true;
        commands.remove_resource::<SamuraiModel>();
        return;
    }
    let named: Vec<_> = NAMES
        .into_iter()
        .filter_map(|name| gltf.named_animations.get(name).map(|h| (name, h.clone())))
        .collect();
    let (graph, nodes) = AnimationGraph::from_clips(named.iter().map(|(_, clip)| clip.clone()));
    let indices = named
        .into_iter()
        .zip(nodes)
        .map(|((name, clip), node)| (name, (node, clip)))
        .collect();
    let binding = Clips {
        graph: graphs.add(graph),
        indices,
    };
    info!(
        "Samurai animation clips: {:?}",
        binding.indices.keys().collect::<Vec<_>>()
    );

    for (root, &actor) in &roots {
        let child = commands
            .spawn((
                PendingScene {
                    actor,
                    root,
                    clips: binding.clone(),
                },
                SceneRoot(scene.clone()),
                Visibility::Hidden,
            ))
            .observe(scene_ready)
            .id();
        commands.entity(root).add_child(child);
    }
    commands.remove_resource::<SamuraiModel>();
}

fn scene_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    pending: Query<&PendingScene>,
    children: Query<&Children>,
    silhouettes: Query<(), With<Fallback>>,
    scene_spawner: Res<SceneSpawner>,
    mut players: Query<&mut AnimationPlayer>,
    names: Query<&Name>,
    mut arena: ResMut<Arena>,
) {
    let scene = trigger.entity();
    let Ok(data) = pending.get(scene) else {
        return;
    };
    let mut count = 0;
    for entity in scene_spawner.iter_instance_entities(trigger.event().instance_id) {
        if data.actor == Actor::Player
            && names
                .get(entity)
                .is_ok_and(|name| name.as_str() == "hand_r")
        {
            commands.entity(entity).insert(PlayerSwordJoint);
        }

        let Ok(mut player) = players.get_mut(entity) else {
            continue;
        };
        player
            .stop_all()
            .start(data.clips.choose(Move::Idle).1)
            .repeat();
        commands.entity(entity).insert((
            AnimationGraphHandle(data.clips.graph.clone()),
            FighterAnimation {
                actor: data.actor,
                clips: data.clips.clone(),
                current: Move::Idle,
            },
        ));
        count += 1;
    }
    if count == 0 {
        error!("Samurai glTF has no animation player");
        arena.model_problem = true;
        return;
    }
    arena.model_ready[usize::from(data.actor == Actor::Target)] = true;
    commands.entity(scene).insert(Visibility::Inherited);
    if let Ok(parts) = children.get(data.root) {
        for &piece in parts.iter() {
            if silhouettes.contains(piece) {
                commands.entity(piece).insert(Visibility::Hidden);
            }
        }
    }
    info!(
        "Samurai rig ready: {} ({count} player)",
        if data.actor == Actor::Player {
            "player"
        } else {
            "target"
        }
    );
}

pub(super) fn animate(
    arena: Res<Arena>,
    clips: Res<Assets<AnimationClip>>,
    mut animated: Query<(&mut FighterAnimation, &mut AnimationPlayer)>,
) {
    for (mut actor, mut animation) in &mut animated {
        let action = if actor.actor == Actor::Player {
            arena.duel.player
        } else {
            arena.duel.target
        };
        let (name, node, asset) = actor.clips.choose(action.pose);
        let duration = clips.get(asset).map(AnimationClip::duration).unwrap_or(1.0);
        let looping = action.free() || name == "Idle";
        if actor.current != action.pose {
            // Actions exclusively own the real rig: no idle or outgoing clip
            // remains active to dilute a strike. Speed zero lets the game clock
            // sample poses without Bevy advancing a paused/recovered clip.
            let next = animation.stop_all().start(node).set_weight(1.0);
            if looping {
                next.repeat();
                if action.pose == Move::Run {
                    next.set_speed(1.15);
                }
            } else {
                next.set_speed(0.0);
            }
            actor.current = action.pose;
        }
        if !looping {
            let phase_at = |impact: f32, authored: f32| {
                if action.elapsed <= impact {
                    action.elapsed / impact * authored
                } else {
                    authored
                        + (action.elapsed - impact) / (action.duration() - impact)
                            * (1.0 - authored)
                }
            };
            // Align the contact event with measured blade phase in the real clip,
            // not with arbitrary percentages of its longer authored recovery.
            let phase = match action.pose {
                Move::Down => 1.0,
                Move::Light(1) => phase_at(LIGHT_CONTACT, 0.57),
                Move::Light(2) => phase_at(LIGHT_CONTACT, 0.63),
                Move::Light(_) => phase_at(LIGHT_CONTACT, 0.34),
                Move::Heavy => phase_at(HEAVY_CONTACT, 0.54),
                Move::Dodge => phase_at(0.25, 0.62),
                Move::Windup => phase_at(0.57, 0.57),
                Move::Dash => phase_at(0.235, 0.53),
                Move::Parry if action.elapsed <= 0.05 => action.elapsed / 0.05 * 0.22,
                Move::Parry if action.elapsed <= 0.25 => 0.22 + (action.elapsed - 0.05) * 0.6,
                Move::Parry => 0.34 + (action.elapsed - 0.25) / 0.24 * 0.66,
                _ => action.elapsed / action.duration(),
            };
            if let Some(active) = animation.animation_mut(node) {
                active.set_seek_time(phase.clamp(0.0, 0.999) * duration);
            }
        }
    }
}

/// Read the mesh's sword-hand joint only after Bevy evaluates its skin pose.
/// A one-time browser diagnostic proves the strike isn't merely a UI event.
pub(super) fn observe_swing(
    arena: Res<Arena>,
    joint: Query<&Transform, With<PlayerSwordJoint>>,
    mut idle_rotation: Local<Option<Quat>>,
    mut reported: Local<bool>,
) {
    if *reported {
        return;
    }
    let Ok(hand) = joint.get_single() else {
        return;
    };
    if arena.duel.player.pose == Move::Idle {
        *idle_rotation = Some(hand.rotation);
    } else if matches!(arena.duel.player.pose, Move::Light(_)) {
        if let Some(idle) = *idle_rotation {
            let degrees = idle.angle_between(hand.rotation).to_degrees();
            if degrees > 15.0 {
                info!("Samurai sword-hand actual pose: {degrees:.1}° from idle");
                *reported = true;
            }
        }
    }
}
