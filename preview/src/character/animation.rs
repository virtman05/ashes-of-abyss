use std::time::Duration;

use bevy::animation::{graph::AnimationNodeIndex, AnimationPlayer};
use bevy::gltf::Gltf;
use bevy::prelude::*;

use super::Locomotion;

#[derive(Clone, Debug)]
pub(super) struct CharacterClips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    run: AnimationNodeIndex,
}

impl CharacterClips {
    pub(super) fn load(gltf: &Gltf, graphs: &mut Assets<AnimationGraph>) -> Result<Self, String> {
        let extract = |name| {
            gltf.named_animations
                .get(name)
                .cloned()
                .ok_or_else(|| format!("в модели не найдена анимация {name}"))
        };
        let clips = [extract("Idle")?, extract("Walk")?, extract("Run")?];
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        Ok(Self {
            graph: graphs.add(graph),
            idle: nodes[0],
            walk: nodes[1],
            run: nodes[2],
        })
    }

    fn node(&self, locomotion: Locomotion) -> AnimationNodeIndex {
        match locomotion {
            Locomotion::Idle => self.idle,
            Locomotion::Walk => self.walk,
            Locomotion::Run => self.run,
        }
    }

    pub(super) fn start(
        &self,
        root: Entity,
        position: Vec3,
        locomotion: Locomotion,
        player: &mut AnimationPlayer,
    ) -> (
        AnimationGraphHandle,
        AnimationTransitions,
        CharacterAnimator,
    ) {
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(player, self.node(locomotion), Duration::ZERO)
            .repeat();
        (
            AnimationGraphHandle(self.graph.clone()),
            transitions,
            CharacterAnimator {
                root,
                clips: self.clone(),
                current: locomotion,
                previous_position: position,
            },
        )
    }
}

#[derive(Component)]
pub(super) struct CharacterAnimator {
    root: Entity,
    clips: CharacterClips,
    current: Locomotion,
    previous_position: Vec3,
}

pub(super) fn update_locomotion(
    time: Res<Time>,
    roots: Query<(&Locomotion, &Transform)>,
    mut animated: Query<(
        &mut CharacterAnimator,
        &mut AnimationTransitions,
        &mut AnimationPlayer,
    )>,
) {
    for (mut animator, mut transitions, mut player) in &mut animated {
        let Ok((&state, root_transform)) = roots.get(animator.root) else {
            continue;
        };
        let ground_delta = (root_transform.translation - animator.previous_position).xz();
        animator.previous_position = root_transform.translation;
        let node = animator.clips.node(state);
        if state != animator.current {
            transitions
                .play(&mut player, node, Duration::from_millis(170))
                .repeat();
            animator.current = state;
            info!("Eirin locomotion: {state:?}");
        }
        // In-place clips: at 1x, the planted toe moves backward by about
        // 0.99 m/s (Walk) or 5.92 m/s (Run) in the source rig at gameplay scale.
        // Match accepted world displacement, including partially blocked motion.
        let reference_speed = match state {
            Locomotion::Idle => continue,
            Locomotion::Walk => 0.99,
            Locomotion::Run => 5.92,
        };
        let dt = time.delta_secs();
        if dt > 0.0 {
            if let Some(animation) = player.animation_mut(node) {
                let ground_speed = ground_delta.length() / dt;
                animation.set_speed((ground_speed / reference_speed).clamp(0.25, 2.4));
            }
        }
    }
}
