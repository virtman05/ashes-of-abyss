use std::time::Duration;

use bevy::animation::{graph::AnimationNodeIndex, AnimationPlayer};
use bevy::gltf::Gltf;
use bevy::prelude::*;

use super::{profile::MotionProfile, Locomotion};
use crate::player_control::RollState;

#[derive(Clone, Debug)]
pub(super) struct CharacterClips {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    run: AnimationNodeIndex,
    dodge: AnimationNodeIndex,
    motion: MotionProfile,
}

impl CharacterClips {
    pub(super) fn load(
        gltf: &Gltf,
        motion: MotionProfile,
        graphs: &mut Assets<AnimationGraph>,
    ) -> Result<Self, String> {
        let extract = |name| {
            gltf.named_animations
                .get(name)
                .cloned()
                .ok_or_else(|| format!("в модели не найдена анимация {name}"))
        };
        let clips = [
            extract(motion.idle)?,
            extract(motion.walk)?,
            extract(motion.run)?,
            extract(motion.dodge)?,
        ];
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        Ok(Self {
            graph: graphs.add(graph),
            idle: nodes[0],
            walk: nodes[1],
            run: nodes[2],
            dodge: nodes[3],
            motion,
        })
    }

    fn node(&self, locomotion: Locomotion) -> AnimationNodeIndex {
        match locomotion {
            Locomotion::Idle => self.idle,
            Locomotion::Walk => self.walk,
            Locomotion::Run => self.run,
            Locomotion::Dodge => self.dodge,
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
    roll: Res<RollState>,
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
            let blend = match state {
                Locomotion::Dodge => 35,
                Locomotion::Run => 65,
                _ => 110,
            };
            let clip = transitions.play(&mut player, node, Duration::from_millis(blend));
            if state == Locomotion::Dodge {
                clip.pause();
            } else {
                clip.repeat().resume();
            }
            animator.current = state;
            info!("Player locomotion: {state:?}");
        }
        // Match the authored in-place gait to actual accepted world movement.
        let reference_speed = match state {
            Locomotion::Idle => continue,
            Locomotion::Dodge => {
                if let Some(animation) = player.animation_mut(node) {
                    // Authored roll is 44 frames at 30 Hz; simulation controls its phase.
                    animation.set_seek_time(roll.progress() * (44.0 / 30.0));
                }
                continue;
            }
            Locomotion::Walk => animator.clips.motion.walk_reference_mps,
            Locomotion::Run => animator.clips.motion.run_reference_mps,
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
