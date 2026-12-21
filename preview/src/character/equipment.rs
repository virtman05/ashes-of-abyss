use std::collections::HashSet;

use bevy::prelude::*;
use bevy::render::mesh::skinning::SkinnedMesh;

/// Attach a replaceable rigid prop as a child of a socket. Skinned armor must
/// instead reuse this rig's joint map / inverse bind poses.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub enum EquipmentSocket {
    LeftHand,
    RightHand,
    Back,
    Head,
    Waist,
}

const SOCKETS: [(EquipmentSocket, &str, &str); 5] = [
    (EquipmentSocket::LeftHand, "hand_l", "Socket_LeftHand"),
    (EquipmentSocket::RightHand, "hand_r", "Socket_RightHand"),
    (EquipmentSocket::Back, "spine_03", "Socket_Back"),
    (EquipmentSocket::Head, "Head", "Socket_Head"),
    (EquipmentSocket::Waist, "pelvis", "Socket_Waist"),
];

const STARTER_PROPS: [(EquipmentSocket, &str); 3] = [
    (EquipmentSocket::LeftHand, "Eirin_Recurve_Bow"),
    (EquipmentSocket::Back, "Eirin_Quiver"),
    (EquipmentSocket::Back, "Eirin_Quiver_Harness"),
];

pub(super) fn prepare_sockets(
    commands: &mut Commands,
    entities: &[Entity],
    names: &Query<&Name>,
    skins: &Query<&SkinnedMesh>,
    parents: &Query<&Parent>,
) -> usize {
    let joints: HashSet<_> = entities
        .iter()
        .filter_map(|&entity| skins.get(entity).ok())
        .flat_map(|skin| skin.joints.iter().copied())
        .collect();
    let mut created = 0;
    for (slot, bone_name, socket_name) in SOCKETS {
        // Restrict to actual skin joints: the GLB can also have a mesh named Head.
        let mut matches = joints.iter().copied().filter(|&joint| {
            names
                .get(joint)
                .is_ok_and(|name| name.as_str() == bone_name)
        });
        let Some(joint) = matches.next() else {
            warn!("Eirin equipment socket {slot:?}: missing joint {bone_name}");
            continue;
        };
        if matches.next().is_some() {
            warn!("Eirin equipment socket {slot:?}: ambiguous joint {bone_name}");
            continue;
        }
        let child_by_name = |child_name| {
            entities.iter().copied().find(|&entity| {
                names
                    .get(entity)
                    .is_ok_and(|name| name.as_str() == child_name)
                    && parents
                        .get(entity)
                        .is_ok_and(|parent| parent.get() == joint)
            })
        };
        let socket = if let Some(authored) = child_by_name(socket_name) {
            commands.entity(authored).insert(slot);
            authored
        } else {
            let socket = commands
                .spawn((
                    Name::new(socket_name),
                    slot,
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ))
                .id();
            commands.entity(joint).add_child(socket);
            socket
        };
        // Keep the artist-authored local transform: the socket is identity
        // under the very same joint. A future swap can replace these children.
        for (_, prop_name) in STARTER_PROPS.iter().filter(|(kind, _)| *kind == slot) {
            if let Some(prop) = child_by_name(*prop_name) {
                commands.entity(socket).add_child(prop);
            }
        }
        created += 1;
    }
    created
}
