use bevy::prelude::*;

use super::equipment::EquipmentSocket;

/// Gameplay tuning is shared across appearances of the same class.
/// Speeds are meters per second; the simulation stays in world meters.
#[derive(Component)]
pub struct CharacterClass {
    pub run_speed: f32,
    pub aim_speed: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct MotionProfile {
    pub idle: &'static str,
    pub walk: &'static str,
    pub run: &'static str,
    pub dodge: &'static str,
    pub walk_reference_mps: f32,
    pub run_reference_mps: f32,
}

pub(super) struct Appearance {
    pub asset: &'static str,
    pub display_name: &'static str,
    pub motion: MotionProfile,
    pub sockets: &'static [(EquipmentSocket, &'static str, &'static str)],
    pub props: &'static [(EquipmentSocket, &'static str)],
}

pub(super) const ARCHER: CharacterClass = CharacterClass {
    run_speed: 5.80,
    aim_speed: 1.07,
};

// Each look can use a different model, animation names, and rig mapping
// without changing ARCHER or its movement/input systems.
pub(super) static EIRIN: Appearance = Appearance {
    asset: "models/characters/archer/eirin.glb",
    display_name: "Эйрин Вейл",
    motion: MotionProfile {
        idle: "Idle",
        walk: "Walk",
        run: "Run",
        dodge: "Dodge",
        // Estimated stance velocities at the authored scale, meters/sec.
        walk_reference_mps: 0.99,
        run_reference_mps: 5.92,
    },
    sockets: &[
        (EquipmentSocket::LeftHand, "hand_l", "Socket_LeftHand"),
        (EquipmentSocket::RightHand, "hand_r", "Socket_RightHand"),
        (EquipmentSocket::Back, "spine_03", "Socket_Back"),
        (EquipmentSocket::Head, "Head", "Socket_Head"),
        (EquipmentSocket::Waist, "pelvis", "Socket_Waist"),
    ],
    props: &[
        (EquipmentSocket::LeftHand, "Eirin_Recurve_Bow"),
        (EquipmentSocket::Back, "Eirin_Quiver"),
        (EquipmentSocket::Back, "Eirin_Quiver_Harness"),
    ],
};
