//! Versioned end-of-frame campaign checkpoints. Visual entities are rebuilt
//! from the authoritative flight geometry rather than serializing Bevy IDs.
use super::*;
use serde::{Deserialize, Serialize};

const VERSION: u8 = 1;
const MAX_CHECKPOINT_BYTES: usize = 32768;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedFlight {
    pos: [f32; 3],
    direction: [f32; 3],
    remaining: f32,
    shot: Shot,
    group: u32,
    linked: bool,
    followup: bool,
    reflected: bool,
    delay: f32,
}
impl SavedFlight {
    fn capture(a: &Flight) -> Self {
        Self {
            pos: a.pos.to_array(),
            direction: a.direction.to_array(),
            remaining: a.remaining,
            shot: a.shot,
            group: a.group,
            linked: a.linked,
            followup: a.followup,
            reflected: a.reflected,
            delay: a.delay,
        }
    }
    fn valid(&self, d: &Duel) -> bool {
        let p = Vec3::from_array(self.pos);
        let direction = Vec3::from_array(self.direction);
        matches!(d.class, FighterClass::Archer | FighterClass::Mage)
            && p.is_finite()
            && p.x.abs() <= duel::ARENA_HALF_WIDTH + 1.5
            && (duel::ARENA_Z_MIN - 1.5..=duel::ARENA_Z_MAX + 1.5).contains(&p.z)
            && (-2.0..=4.0).contains(&p.y)
            && (0.95..=1.05).contains(&direction.length())
            && (0.0..=9.01).contains(&self.remaining)
            && (0.0..=if self.reflected && d.mage && d.mini {
                duel::reflected_launch_delay(true) + 0.01
            } else {
                0.33
            })
                .contains(&self.delay)
            && (!self.reflected || (d.class == FighterClass::Archer && self.shot == Shot::Normal))
            && (!self.followup || d.shot_has_followup(self.shot))
            // The new Q kits have a deliberately limited actual flight.
            // Legacy flight geometry and reflected normal shots are unchanged.
            && !(self.shot == Shot::Pierce && d.shot_has_followup(self.shot)
                && self.remaining > d.shot_range_for(self.shot) + 0.01)
    }
    fn spawn(
        self,
        commands: &mut Commands,
        d: &Duel,
        effects: &effects::Effects,
        assets: &crate::bow_visual::BowVisualAssets,
        magic: &MagicAssets,
    ) -> Flight {
        let pos = Vec3::from_array(self.pos);
        let direction = Vec3::from_array(self.direction);
        let kit = super::ranged_visual_kit(d.weapon);
        let alternate = assets.alternate_projectile(kit);
        let (mesh, material, scale) = if self.reflected {
            (
                alternate
                    .as_ref()
                    .map(|(mesh, _)| mesh.clone())
                    .unwrap_or_else(|| assets.arrow_mesh.clone()),
                effects::reflected_arrow(effects, d.mage),
                Vec3::splat(1.25),
            )
        } else if let Some((mesh, material)) = alternate {
            (mesh, material, super::ranged_kit_scale(kit, self.shot))
        } else if let Some((mesh, material)) =
            effects::skill_projectile(effects, d.class, self.shot)
        {
            (
                mesh,
                material,
                effects::projectile_visual_scale(d.class, self.shot),
            )
        } else if d.class == FighterClass::Mage {
            (magic.mesh.clone(), magic.material.clone(), Vec3::ONE)
        } else {
            (
                assets.arrow_mesh.clone(),
                effects::rune_arrow(effects, d.rune)
                    .unwrap_or_else(|| assets.arrow_material.clone()),
                effects::projectile_visual_scale(d.class, self.shot),
            )
        };
        let entity = commands
            .spawn((
                Name::new("Restored combat projectile"),
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, direction))
                    .with_scale(scale),
            ))
            .id();
        Flight {
            entity,
            pos,
            direction,
            remaining: self.remaining,
            shot: self.shot,
            group: self.group,
            linked: self.linked,
            followup: self.followup,
            reflected: self.reflected,
            delay: self.delay,
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    duel: Duel,
    started: bool,
    player: [f32; 3],
    target: [f32; 3],
    facing: [f32; 3],
    direction: [f32; 3],
    player_rotation: [f32; 4],
    target_rotation: [f32; 4],
    cast_center: [f32; 3],
    player_cast_center: [f32; 3],
    flights: Vec<SavedFlight>,
    shot_group: u32,
    footstep_distance: f32,
    roll_start: Option<[f32; 3]>,
    reached_edges: u8,
}
impl Snapshot {
    fn capture(arena: &Arena, player: &Transform, target: &Transform) -> Self {
        Self {
            version: VERSION,
            duel: arena.duel.checkpoint_copy(),
            started: arena.started,
            player: player.translation.to_array(),
            target: target.translation.to_array(),
            facing: arena.facing.to_array(),
            direction: arena.direction.to_array(),
            player_rotation: player.rotation.to_array(),
            target_rotation: target.rotation.to_array(),
            cast_center: arena.cast_center.to_array(),
            player_cast_center: arena.player_cast_center.to_array(),
            flights: arena.arrows.iter().map(SavedFlight::capture).collect(),
            shot_group: arena.shot_group,
            footstep_distance: arena.footstep_distance,
            roll_start: arena.roll_start.map(|p| p.to_array()),
            reached_edges: arena.reached_edges,
        }
    }
    fn validates(&self, base: &Duel) -> bool {
        let point = |p: [f32; 3]| {
            let p = Vec3::from_array(p);
            p.is_finite() && (-0.01..=0.01).contains(&p.y) && inside(p).distance(p) < 0.02
        };
        let direction = |p: [f32; 3]| {
            let p = Vec3::from_array(p);
            p.is_finite()
                && p.y.abs() < 0.01
                && ((0.95..=1.05).contains(&p.length()) || p == Vec3::ZERO)
        };
        let rotation = |q: [f32; 4]| (0.95..=1.05).contains(&Quat::from_array(q).length());
        self.version == VERSION
            && self.duel.validates_checkpoint(base)
            && (self.started || self.duel.combat_time == 0.0 && !self.duel.won && !self.duel.lost)
            && point(self.player)
            && point(self.target)
            && direction(self.facing)
            && direction(self.direction)
            && rotation(self.player_rotation)
            && rotation(self.target_rotation)
            && point(self.cast_center)
            && point(self.player_cast_center)
            && self.flights.len() <= 128
            && self.flights.iter().all(|a| a.valid(&self.duel))
            && (0.0..=2.0).contains(&self.footstep_distance)
            && self.roll_start.is_none_or(point)
            && self.reached_edges < 16
    }
}
pub(super) fn write(arena: &Arena, player: &Transform, target: &Transform, force: bool) -> bool {
    serde_json::to_string(&Snapshot::capture(arena, player, target))
        .ok()
        .filter(|s| s.len() <= MAX_CHECKPOINT_BYTES)
        .is_some_and(|s| web::duel_checkpoint_write(&s, force))
}
pub(super) fn initialize(
    arena: &mut Arena,
    player: &mut Transform,
    target: &mut Transform,
    commands: &mut Commands,
    effects: &effects::Effects,
    assets: &crate::bow_visual::BowVisualAssets,
    magic: &MagicAssets,
) -> bool {
    if web::duel_checkpoint_resume() {
        let raw = web::duel_checkpoint_read();
        let parsed = if raw.len() <= MAX_CHECKPOINT_BYTES {
            serde_json::from_str::<Snapshot>(&raw).ok()
        } else {
            None
        };
        let Some(s) = parsed.filter(|s| s.validates(&arena.duel)) else {
            web::duel_checkpoint_invalid();
            return false;
        };
        // The parent records spending immediately. A stale snapshot cannot
        // restore a charge already committed in that same visit.
        if web::duel_checkpoint_ultimate_spent() && !s.duel.ultimate_used {
            web::duel_checkpoint_invalid();
            return false;
        }
        player.translation = Vec3::from_array(s.player);
        target.translation = Vec3::from_array(s.target);
        player.rotation = Quat::from_array(s.player_rotation).normalize();
        target.rotation = Quat::from_array(s.target_rotation).normalize();
        arena.duel = s.duel.checkpoint_copy();
        arena.started = s.started;
        arena.facing = Vec3::from_array(s.facing);
        arena.direction = Vec3::from_array(s.direction);
        arena.cast_center = Vec3::from_array(s.cast_center);
        arena.player_cast_center = Vec3::from_array(s.player_cast_center);
        arena.arrows = s
            .flights
            .into_iter()
            .map(|a| a.spawn(commands, &arena.duel, effects, assets, magic))
            .collect();
        arena.shot_group = s.shot_group;
        arena.footstep_distance = s.footstep_distance;
        arena.roll_start = s.roll_start.map(Vec3::from_array);
        arena.reached_edges = s.reached_edges;
        if !arena.duel.won && !arena.duel.lost {
            web::duel_checkpoint_pause();
        }
    }
    write(arena, player, target, true)
}

// Reserved gated V3 ordinary V1 transport. This reuses the actual full
// Snapshot validator above, not a JS-shaped HP-only result. No renderer or
// normal checkpoint storage change, no reward writer.
#[cfg(feature = "group-core")]
mod v3_duel {
    use super::*;
    use crate::samurai::duel::group_core::FrozenDuelBridge;
    use wasm_bindgen::prelude::*;
    const MAX_PACKET: usize = 65536;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Authority {
        entry: serde_json::Value,
        #[serde(rename = "ultimateUsed")]
        ultimate_used: bool,
        started: bool,
        // A Value requires the field to be present even when JSON null.
        #[serde(rename = "pendingLease")]
        pending_lease: serde_json::Value,
    }
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Packet {
        kind: String,
        version: u8,
        visit: String,
        lease: String,
        entry: serde_json::Value,
        // Preserve the actual V1 snapshot bytes when rebinding lease.
        state: String,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Summary<'a> {
        kind: &'static str,
        version: u8,
        visit: &'a str,
        lease: &'a str,
        entry: &'a serde_json::Value,
        player_hp: u8,
        target_hp: u16,
        ultimate_used: bool,
        won: bool,
        lost: bool,
        combat_time: f32,
    }
    #[derive(Serialize)]
    struct Rebound<'a> {
        raw: String,
        summary: Summary<'a>,
    }
    fn token(v: &str) -> bool {
        v.len() == 32
            && v.bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    }
    fn parse_authority(raw: &str, lease: &str, new_lease: &str) -> Option<Authority> {
        let authority: Authority = serde_json::from_str(raw).ok()?;
        if authority.ultimate_used && !authority.started {
            return None;
        }
        let pending = match &authority.pending_lease {
            serde_json::Value::Null => None,
            serde_json::Value::String(p) if authority.started && token(p) && p != lease => {
                Some(p.as_str())
            }
            _ => return None,
        };
        // Old-lease validation is also used during rotation, but rebind itself
        // requires the exact persisted proposal for an already started duel.
        if !new_lease.is_empty() && pending != Some(new_lease) {
            return None;
        }
        Some(authority)
    }
    fn decode(raw: &str, visit: &str, lease: &str, new_lease: &str) -> Option<(Packet, Snapshot)> {
        if raw.len() > MAX_PACKET || !token(visit) || !token(lease) {
            return None;
        }
        let authority = parse_authority(
            &web::route_v3_duel_descriptor_read(visit, lease, new_lease),
            lease,
            new_lease,
        )?;
        let bridge = FrozenDuelBridge::parse_route_v3(
            &serde_json::to_string(&authority.entry).ok()?,
            visit,
        )?;
        let packet: Packet = serde_json::from_str(raw).ok()?;
        if packet.kind != "duel-v1-dev"
            || packet.version != VERSION
            || packet.visit != visit
            || packet.lease != lease
            || packet.entry != bridge.entry_value()?
            || packet.state.len() > MAX_CHECKPOINT_BYTES
        {
            return None;
        }
        let state: Snapshot = serde_json::from_str(&packet.state).ok()?;
        if !state.validates(bridge.expected())
            || authority.ultimate_used && !state.duel.ultimate_used
        {
            return None;
        }
        Some((packet, state))
    }
    fn summary<'a>(p: &'a Packet, s: &Snapshot) -> Summary<'a> {
        Summary {
            kind: "duel-v1-dev",
            version: VERSION,
            visit: &p.visit,
            lease: &p.lease,
            entry: &p.entry,
            player_hp: s.duel.player_hp,
            target_hp: s.duel.target_hp,
            ultimate_used: s.duel.ultimate_used,
            won: s.duel.won,
            lost: s.duel.lost,
            combat_time: s.duel.combat_time,
        }
    }
    #[wasm_bindgen]
    pub fn validate_route_v3_duel(raw: &str, visit: &str, lease: &str) -> String {
        decode(raw, visit, lease, "")
            .and_then(|(p, s)| serde_json::to_string(&summary(&p, &s)).ok())
            .unwrap_or_default()
    }
    #[wasm_bindgen]
    pub fn rebind_route_v3_duel(raw: &str, visit: &str, old: &str, new: &str) -> String {
        if !token(new) || old == new {
            return String::new();
        }
        decode(raw, visit, old, new)
            .and_then(|(mut p, s)| {
                p.lease = new.to_owned();
                let raw = serde_json::to_string(&p)
                    .ok()
                    .filter(|x| x.len() <= MAX_PACKET)?;
                serde_json::to_string(&Rebound {
                    raw,
                    summary: summary(&p, &s),
                })
                .ok()
            })
            .unwrap_or_default()
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use serde_json::json;

        #[test]
        fn authority_matches_exact_child_wire_and_rotation_proposal() {
            let lease = "11111111111111111111111111111111";
            let next = "22222222222222222222222222222222";
            let mut wire =
                json!({"entry":{},"ultimateUsed":false,"started":false,"pendingLease":null});
            assert!(parse_authority(&wire.to_string(), lease, "").is_some());
            assert!(parse_authority(&wire.to_string(), lease, next).is_none());
            wire["started"] = json!(true);
            wire["pendingLease"] = json!(next);
            wire["ultimateUsed"] = json!(true);
            assert!(parse_authority(&wire.to_string(), lease, "").is_some());
            assert!(parse_authority(&wire.to_string(), lease, next).is_some());
            assert!(
                parse_authority(&wire.to_string(), lease, "33333333333333333333333333333333")
                    .is_none()
            );
            for bad in [json!(false), json!(lease), json!("bad")] {
                let mut wrong = wire.clone();
                wrong["pendingLease"] = bad;
                assert!(parse_authority(&wrong.to_string(), lease, "").is_none());
            }
            let mut wrong = wire.clone();
            wrong["started"] = json!(false);
            assert!(parse_authority(&wrong.to_string(), lease, "").is_none());
            for key in ["started", "pendingLease"] {
                let mut wrong = wire.clone();
                wrong.as_object_mut().unwrap().remove(key);
                assert!(parse_authority(&wrong.to_string(), lease, "").is_none());
            }
            wire["unknown"] = json!(1);
            assert!(parse_authority(&wire.to_string(), lease, "").is_none());
        }
    }
}
