#[path = "configured.rs"]
mod configured;
pub use configured::{EncounterConfig, PlayerLoadout};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Move {
    #[default]
    Idle,
    Walk,
    Run,
    Dodge,
    Heavy,
    Ultimate(FighterClass),
    Light(u8),
    Parry,
    Guard,
    Cast,
    Dash,
    Shoot(Shot),
    Backstep,
    Hit,
    Windup,
    AreaWindup,
    Cleave,
    Nova,
    EchoCast,
    MeteorRain,
    Lunge,
    CloseSlash(u8),
    Open,
    Retreat,
    Countered,
    Down,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Cue {
    #[default]
    Ready,
    Windup,
    AreaWindup,
    CleaveWarning,
    NovaWarning,
    EchoWarning,
    MeteorWarning,
    LungeWarning,
    LungeMiss,
    CloseWarning(u8),
    StalkerOpen,
    EliteOpen,
    ElitePhase,
    StanceBreak,
    StanceFinisher(u8),
    Miss,
    Light(u8, u8),
    Dash(u8),
    Arrow(Shot, u8),
    Heavy(u8),
    UltimateWindup(FighterClass),
    UltimateImpact(FighterClass, u8),
    Dodge,
    DodgeAvoided,
    AreaBlast,
    NoStamina,
    NoMana,
    Parry,
    Block(u8),
    ShieldRaise,
    ShieldBlock,
    ShieldBreak,
    CastWarning,
    CastMiss,
    CastInterrupted,
    Hurt(u8),
    Win,
    Loss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Shot {
    Normal,
    Pierce,
    Volley,
}
impl Shot {
    pub const fn contact(self) -> f32 {
        match self {
            Self::Normal => 0.36,
            Self::Pierce => 0.57,
            Self::Volley => 0.64,
        }
    }
}
/// A held telekinetic arrow has a longer visible preparation than a
/// physical shield reflection. Travel speed, contact and damage are equal.
pub const fn reflected_launch_delay(magic: bool) -> f32 {
    if magic {
        0.55
    } else {
        0.32
    }
}

/// Swept point vs circle in the arena plane; no teleporting through a target at low FPS.
pub fn arrow_intersects(from: [f32; 2], to: [f32; 2], target: [f32; 2], radius: f32) -> bool {
    let v = [to[0] - from[0], to[1] - from[1]];
    let w = [target[0] - from[0], target[1] - from[1]];
    let t =
        ((v[0] * w[0] + v[1] * w[1]) / (v[0] * v[0] + v[1] * v[1]).max(0.000001)).clamp(0.0, 1.0);
    (w[0] - v[0] * t).powi(2) + (w[1] - v[1] * t).powi(2) <= radius * radius
}

/// A consumed player contact, independent of any particular target. The
/// single-target Duel and later group routing share this descriptor.
#[derive(Clone, Copy, Debug)]
pub struct PlayerContact {
    pub reach: f32,
    pub arc: f32,
    pub damage: u8,
    pub cue: Cue,
}
impl PlayerContact {
    pub fn hits(self, distance: f32, facing: f32) -> bool {
        distance <= self.reach && facing >= self.arc
    }
}

#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub light: bool,
    pub parry: bool,
    pub dash: bool,
    pub dodge: bool,
    pub heavy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Link {
    Light,
    Q,
    E,
    Backstep,
}

impl Link {
    fn keys(self) -> Keys {
        Keys {
            light: self == Self::Light,
            dash: self == Self::Q,
            heavy: self == Self::E,
            parry: self == Self::Backstep,
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Action {
    pub pose: Move,
    pub elapsed: f32,
    contact_done: bool,
    pub linked: bool,
    pub archery: bool,
    talent_recover: bool,
    pub arrow_fan: u8,
    pub volley_waves: u8,
    quick_draw: bool,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default)
    )]
    heavy_draw: bool,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "RangedCadence::is_bow")
    )]
    ranged_cadence: RangedCadence,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "QSkill::is_dash")
    )]
    q_skill: QSkill,
}

/// Abstract animation/release rhythm for the fantasy archer kits. Existing
/// bows keep their original packed action and legacy checkpoint bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
enum RangedCadence {
    #[default]
    Bow,
    Crossbow,
    ArcanePistol,
}
impl RangedCadence {
    #[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
    fn is_bow(&self) -> bool {
        *self == Self::Bow
    }
    fn for_weapon(weapon: Weapon) -> Self {
        match weapon {
            Weapon::Crossbow => Self::Crossbow,
            Weapon::ArcanePistol => Self::ArcanePistol,
            _ => Self::Bow,
        }
    }
    const fn contact(self, shot: Shot) -> f32 {
        match (self, shot) {
            (Self::Bow, Shot::Normal) => 0.24,
            (Self::Bow, Shot::Pierce) => 0.62,
            (Self::Bow, Shot::Volley) => 0.54,
            (Self::Crossbow, Shot::Normal) => 0.48,
            (Self::Crossbow, Shot::Pierce) => 0.82,
            (Self::Crossbow, Shot::Volley) => 0.72,
            (Self::ArcanePistol, Shot::Normal) => 0.16,
            (Self::ArcanePistol, Shot::Pierce) => 0.38,
            (Self::ArcanePistol, Shot::Volley) => 0.31,
        }
    }
    const fn interval(self) -> f32 {
        match self {
            Self::Bow => 0.26,
            Self::Crossbow => 0.34,
            Self::ArcanePistol => 0.16,
        }
    }
    const fn recovery(self) -> f32 {
        match self {
            Self::Bow => 0.22,
            Self::Crossbow => 0.36,
            Self::ArcanePistol => 0.16,
        }
    }
}

impl Action {
    fn new(pose: Move) -> Self {
        Self {
            pose,
            elapsed: 0.0,
            contact_done: false,
            linked: false,
            archery: false,
            talent_recover: false,
            arrow_fan: 0,
            volley_waves: 0,
            quick_draw: false,
            heavy_draw: false,
            ranged_cadence: RangedCadence::Bow,
            q_skill: QSkill::Dash,
        }
    }

    pub const fn q_contact(self) -> f32 {
        if matches!(self.pose, Move::Shoot(Shot::Pierce)) {
            self.shot_contact(Shot::Pierce)
        } else {
            self.q_skill.contact()
        }
    }

    pub const fn q_moves(self) -> bool {
        matches!(self.q_skill, QSkill::Dash)
    }

    pub const fn shot_contact(self, shot: Shot) -> f32 {
        if matches!(shot, Shot::Pierce) && matches!(self.q_skill, QSkill::StarCharges) {
            return 0.36;
        }
        if self.archery {
            let time = self.ranged_cadence.contact(shot);
            let time = time + if self.heavy_draw { 0.10 } else { 0.0 };
            let time = time
                - if matches!(shot, Shot::Pierce) && matches!(self.q_skill, QSkill::MoonThread) {
                    0.08
                } else {
                    0.0
                };
            if self.quick_draw {
                time - 0.10
            } else {
                time
            }
        } else {
            shot.contact()
        }
    }

    pub const fn shot_wave_count(self, shot: Shot) -> u8 {
        match (shot, self.q_skill) {
            (Shot::Pierce, QSkill::StarCharges) => 3,
            (Shot::Pierce, QSkill::MoonThread) => 2,
            (Shot::Volley, _) if self.archery => 3,
            _ => 1,
        }
    }

    const fn shot_wave_interval(self, shot: Shot) -> f32 {
        match (shot, self.q_skill) {
            (Shot::Pierce, QSkill::StarCharges) => 0.32,
            (Shot::Pierce, QSkill::MoonThread) => 0.34,
            (Shot::Volley, _) if self.archery => self.ranged_cadence.interval(),
            _ => 0.0,
        }
    }

    /// The scene passes its pre-tick Action, so the count is how many waves
    /// already left before this release. Each new wave has its own identity.
    pub fn shot_followup(self, shot: Shot) -> bool {
        self.shot_wave_count(shot) > 1 && self.volley_waves > 0
    }

    pub const fn last_shot_contact(self, shot: Shot) -> f32 {
        self.shot_contact(shot)
            + self.shot_wave_interval(shot) * (self.shot_wave_count(shot) - 1) as f32
    }

    pub fn next_shot_contact(self, shot: Shot) -> f32 {
        self.shot_contact(shot)
            + self.shot_wave_interval(shot)
                * f32::from(self.volley_waves.min(self.shot_wave_count(shot) - 1))
    }

    pub fn projectile_angles(self, shot: Shot) -> &'static [f32] {
        // Every angle belongs to the same actual wave/group, whose
        // physical impact identity permits only one damage event per victim.
        if shot == Shot::Pierce && self.q_skill == QSkill::MoonThread {
            return if self.volley_waves == 0 {
                &[-0.48, 0.0, 0.48]
            } else {
                &[0.0]
            };
        }
        match (self.ranged_cadence, self.arrow_fan, shot) {
            (RangedCadence::Crossbow, 5, Shot::Volley) => return &[-0.28, -0.14, 0.0, 0.14, 0.28],
            (RangedCadence::Crossbow, _, Shot::Volley) => return &[0.0],
            (RangedCadence::ArcanePistol, _, Shot::Pierce) => return &[-0.15, 0.0, 0.15],
            (RangedCadence::ArcanePistol, 5, Shot::Volley) => {
                return &[-0.72, -0.36, 0.0, 0.36, 0.72]
            }
            (RangedCadence::ArcanePistol, _, Shot::Volley) => return &[-0.44, 0.0, 0.44],
            _ => {}
        }
        match (self.arrow_fan, shot) {
            (5, Shot::Volley) => &[-0.48, -0.24, 0.0, 0.24, 0.48],
            (3, Shot::Normal) => &[-0.22, 0.0, 0.22],
            (_, Shot::Volley) => &[-0.28, 0.0, 0.28],
            _ => &[0.0],
        }
    }

    pub const fn duration(self) -> f32 {
        match self.pose {
            Move::Light(1) => 0.61,
            Move::Light(2) => 0.64,
            Move::Light(_) => 0.72,
            Move::Parry => 0.49,
            Move::Guard => 1.30,
            Move::Cast => 1.42,
            Move::Dash => self.q_skill.duration(),
            Move::Shoot(shot) => {
                self.last_shot_contact(shot)
                    + if self.archery {
                        self.ranged_cadence.recovery() + if self.heavy_draw { 0.04 } else { 0.0 }
                    } else {
                        0.28
                    }
            }
            Move::Backstep => 0.44,
            Move::Dodge => 0.72,
            Move::Heavy => 0.99,
            Move::Ultimate(class) => class.ultimate_duration(),
            Move::Hit => 0.31,
            Move::Windup => 0.67,
            Move::AreaWindup => 1.23,
            Move::Cleave => 1.72,
            Move::Nova => 1.67,
            Move::EchoCast => 1.12,
            Move::MeteorRain => METEOR_END,
            Move::Lunge => 0.81,
            Move::CloseSlash(1) => 0.56,
            Move::CloseSlash(_) => 0.77,
            Move::Open => 0.93,
            Move::Retreat => 0.57,
            Move::Countered => 0.84,
            _ => 1.0,
        }
    }

    fn contact_at(&mut self, time: f32) -> bool {
        if self.contact_done || self.elapsed < time {
            return false;
        }
        self.contact_done = true;
        true
    }

    fn link_contact(self) -> Option<(Link, f32, f32)> {
        match self.pose {
            Move::Light(_) => Some((Link::Light, LIGHT_CONTACT, 0.12)),
            Move::Dash => Some((Link::Q, self.q_contact(), 0.10)),
            Move::Heavy => Some((Link::E, HEAVY_CONTACT, 0.20)),
            Move::Shoot(shot) => Some((
                match shot {
                    Shot::Normal => Link::Light,
                    Shot::Pierce => Link::Q,
                    Shot::Volley => Link::E,
                },
                self.last_shot_contact(shot),
                if self.archery { 0.09 } else { 0.10 },
            )),
            Move::Backstep if self.archery => Some((Link::Backstep, 0.32, 0.0)),
            Move::Dodge if self.talent_recover => Some((Link::Backstep, DODGE_MOVEMENT, 0.0)),
            Move::Parry if self.talent_recover => Some((Link::Backstep, 0.0, 0.0)),
            _ => None,
        }
    }

    pub fn can_link(self, link: Link) -> bool {
        self.link_contact().is_some_and(|(current, contact, _)| {
            (current != link || self.archery && link == Link::Light)
                && self.elapsed
                    >= if self.archery {
                        if link == Link::Light {
                            0.05
                        } else {
                            0.0
                        }
                    } else {
                        (contact - 0.12).max(0.0)
                    }
        })
    }

    pub fn free(self) -> bool {
        matches!(self.pose, Move::Idle | Move::Walk | Move::Run)
    }
    /// Abandon a normal attack to defend. The abandoned contact never happens,
    /// the spent skill remains spent, and existing projectiles continue flying.
    /// A committed ultimate, hit-stun, roll/backstep or defense is not cancellable.
    pub fn can_defensive_cancel(self) -> bool {
        matches!(
            self.pose,
            Move::Light(_) | Move::Dash | Move::Heavy | Move::Shoot(_)
        )
    }
    pub fn can_dodge(self) -> bool {
        self.free() || self.can_defensive_cancel()
    }
}

/// Playable combat arena bounds in world metres. Keep these shared by
/// actor collision, projectile expiry and stage geometry (not the run map).
pub const ARENA_HALF_WIDTH: f32 = 6.95;
pub const ARENA_Z_MIN: f32 = -7.75;
pub const ARENA_Z_MAX: f32 = 6.85;
pub const ARENA_EDGE_PAD: f32 = 0.12;

/// Two shallow floor grates, rendered at the same world coordinates in
/// stage.rs. They are not walls or damage zones: only an anchored Bastion
/// phase-II slam whose marked center overlaps one can snag its weapon.
pub const BASTION_BRACE_CENTERS: [[f32; 2]; 2] = [[-2.8, 2.0], [2.8, 2.0]];
pub const BASTION_BRACE_RADIUS: f32 = 0.9;

pub fn bastion_brace_contains([x, z]: [f32; 2]) -> bool {
    BASTION_BRACE_CENTERS
        .iter()
        .any(|&[cx, cz]| (x - cx).powi(2) + (z - cz).powi(2) <= BASTION_BRACE_RADIUS.powi(2))
}

pub fn clamp_arena(x: f32, z: f32) -> [f32; 2] {
    [
        x.clamp(-ARENA_HALF_WIDTH, ARENA_HALF_WIDTH),
        z.clamp(ARENA_Z_MIN, ARENA_Z_MAX),
    ]
}

pub fn projectile_in_arena(x: f32, z: f32) -> bool {
    x.abs() <= ARENA_HALF_WIDTH + ARENA_EDGE_PAD
        && z >= ARENA_Z_MIN - ARENA_EDGE_PAD
        && z <= ARENA_Z_MAX + ARENA_EDGE_PAD
}

/// Slight far-range catch-up prevents the wider room from turning into
/// an endless kite loop. Near attack range, the original walking speed
/// and all attack/recovery timings remain identical.
pub fn pursuit_speed(distance: f32, caster: bool) -> f32 {
    if caster {
        1.65 + (distance - 5.2).clamp(0.0, 3.0) * 0.12
    } else {
        1.8 + (distance - 4.5).clamp(0.0, 3.0) * 0.18
    }
}

pub const MAX_PLAYER_HP: u8 = 100;
pub const MAX_TARGET_HP: u16 = 96;
pub const STALKER_HP: u16 = 78;
pub const SHIELD_HP: u16 = 112;
pub const MAGE_HP: u16 = 82;
pub const CAST_RADIUS: f32 = 1.65;
pub const CLEAVE_CONTACT: f32 = 1.22;
pub const CLEAVE_REACH: f32 = 3.65;
pub const CLEAVE_HALF_WIDTH: f32 = 1.10;
pub const NOVA_CONTACT: f32 = 1.32;
pub const NOVA_OUTER: f32 = 4.8;
pub const NOVA_INNER: f32 = NOVA_OUTER * 0.35;
pub const ECHO_CONTACT: f32 = 0.78;
/// Three separately locked ground targets, each shown for a full 1.15s before impact.
pub const METEOR_RADIUS: f32 = 1.25;
/// King phase II: a warned patch lasts long enough to influence the next move.
/// Damage pulses never interrupt locomotion, and overlapping patches do not stack.
pub const ROT_RADIUS: f32 = 1.45;
pub const ROT_DURATION: f32 = 5.2;
pub const ROT_PULSE: f32 = 0.65;
pub const KING_CORE_WINDOW: f32 = 2.45;
// bit 0 = actual III Rain armed, bits 1..3 = safe impacts, bits 4..6
// = geometrical stripe exits among them. Zero is inactive/failed/legacy.
#[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
fn king_rift_path_inactive(path: &u8) -> bool {
    *path == 0
}
const QUEEN_ALIGNMENT_WINDOW: f32 = 2.45;
#[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
fn queen_alignment_inactive(state: &u8) -> bool {
    *state == 0
}
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct RotPool {
    pub center: [f32; 2],
    pub left: f32,
}
pub const RIFT_HALF_LENGTH: f32 = 5.2;
pub const RIFT_HALF_WIDTH: f32 = 0.72;
pub const ORBIT_INNER: f32 = 0.85;
pub const ORBIT_OUTER: f32 = 2.45;
pub const ORBIT_CORE_RADIUS: f32 = 1.50;
pub fn rift_angle(index: usize) -> f32 {
    [
        0.0,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_4,
    ][index]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundHazard {
    Meteor,
    Rot,
    Rift,
    Orbit,
}
impl GroundHazard {
    pub fn contains(self, index: usize, delta: [f32; 2]) -> bool {
        let [x, z] = delta;
        match self {
            Self::Meteor => x * x + z * z <= METEOR_RADIUS.powi(2),
            Self::Rot => x * x + z * z <= ROT_RADIUS.powi(2),
            Self::Orbit if index == 1 => x * x + z * z <= ORBIT_CORE_RADIUS.powi(2),
            Self::Orbit => (ORBIT_INNER.powi(2)..=ORBIT_OUTER.powi(2)).contains(&(x * x + z * z)),
            Self::Rift => {
                let (sin, cos) = rift_angle(index).sin_cos();
                let along = x * sin + z * cos;
                let across = x * cos - z * sin;
                along.abs() <= RIFT_HALF_LENGTH && across.abs() <= RIFT_HALF_WIDTH
            }
        }
    }
}
pub const METEOR_WARN: [f32; 3] = [0.0, 0.60, 1.20];
pub const METEOR_FALL: f32 = 1.15;
pub const METEOR_END: f32 = METEOR_WARN[2] + METEOR_FALL + 0.38;
pub fn meteor_progress(index: usize, elapsed: f32) -> f32 {
    ((elapsed - METEOR_WARN[index]) / METEOR_FALL).clamp(0.0, 1.0)
}
impl Move {
    pub fn is_cast(self) -> bool {
        matches!(self, Self::Cast | Self::EchoCast)
    }
    pub fn boss_warning(self) -> Option<(Cue, f32)> {
        match self {
            Self::Cleave => Some((Cue::CleaveWarning, CLEAVE_CONTACT)),
            Self::Nova => Some((Cue::NovaWarning, NOVA_CONTACT)),
            Self::EchoCast => Some((Cue::EchoWarning, ECHO_CONTACT)),
            Self::MeteorRain => Some((Cue::MeteorWarning, METEOR_WARN[2] + METEOR_FALL)),
            _ => None,
        }
    }
}
pub const CAST_CONTACT: f32 = 0.96;
pub const ELITE_HP: u16 = 144;
pub const BOSS_HP: u16 = 14400;
pub const QUEEN_HP: u16 = 14800;
pub const MINIBOSS_HP_BONUS: u16 = 7100;
pub const BOSS_NG_HP: u16 = 1200;
pub const MINI_NG_HP: u16 = 600;
#[cfg(test)]
const ELITE_PHASE_TWO_HP: u16 = ELITE_HP / 2;
pub const MAX_NG: u8 = 4;
pub const LUNGE_BEGIN: f32 = 0.40;
pub const LUNGE_CONTACT: f32 = 0.68;
pub const CLOSE_CONTACT_1: f32 = 0.31;
pub const CLOSE_CONTACT_2: f32 = 0.53;
const CLOSE_DISTANCE: f32 = 1.63;
pub const DASH_RECHARGE: f32 = 5.0;
pub const HEAVY_RECHARGE: f32 = 8.0;
pub const DODGE_COST: f32 = 26.0;
pub const DODGE_RECHARGE: f32 = 1.8;
// Rear sector ±60° around the actual target's local -Z direction.
// This is an attack bearing gate, not an anatomical/extra hitbox.
pub const BONE_WEAK_BEARING: f32 = -0.5;
pub const BONE_WEAK_POSTURE: u8 = 20;
pub const LIGHT_CONTACT: f32 = 0.25;
pub const HEAVY_CONTACT: f32 = 0.59;
pub const HEAVY_RADIUS: f32 = 3.20;
pub const HEAVY_DAMAGE: u8 = 15;
pub const ENEMY_AREA_CONTACT: f32 = 0.93;
pub const ENEMY_AREA_RADIUS: f32 = 2.65;
pub const DODGE_IFRAME_START: f32 = 0.15;
pub const DODGE_IFRAME_END: f32 = 0.43;
pub const DODGE_MOVEMENT: f32 = 0.62;
pub const DODGE_DISTANCE: f32 = 3.2;

/// Directional input always wins. A neutral dodge retreats away from the
/// opponent instead of rolling into their collision capsule.
pub fn dodge_heading(walk: [f32; 2], enemy: [f32; 2], facing: [f32; 2]) -> [f32; 2] {
    if walk != [0.0, 0.0] {
        walk
    } else if enemy != [0.0, 0.0] {
        [-enemy[0], -enemy[1]]
    } else {
        [-facing[0], -facing[1]]
    }
}

pub fn roll_distance(seconds: f32) -> f32 {
    let t = (seconds / DODGE_MOVEMENT).clamp(0.0, 1.0);
    DODGE_DISTANCE * t * t * (3.0 - 2.0 * t)
}

const PARRY_RECHARGE: f32 = 0.66;
const PARRY_BEGIN: f32 = 0.05;
const PARRY_END: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Gear {
    #[default]
    Standard,
    Seal,
    Fang,
    Amber,
    Scout,
    Ash,
    Execution,
    Mirror,
    Bastion,
    Oath,
}

impl Gear {
    pub fn from_query(id: &str) -> Self {
        match id {
            "seal" => Self::Seal,
            "fang" => Self::Fang,
            "amber" => Self::Amber,
            "scout" => Self::Scout,
            "ash" => Self::Ash,
            "execution" => Self::Execution,
            "mirror" => Self::Mirror,
            "bastion" => Self::Bastion,
            "oath" => Self::Oath,
            _ => Self::Standard,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Standard => "",
            Self::Seal => "seal",
            Self::Fang => "fang",
            Self::Amber => "amber",
            Self::Scout => "scout",
            Self::Ash => "ash",
            Self::Execution => "execution",
            Self::Mirror => "mirror",
            Self::Bastion => "bastion",
            Self::Oath => "oath",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Standard => "Без талисмана",
            Self::Seal => "Печать дуэлянта · +20 к здоровью",
            Self::Fang => "Клык следопыта · +4 к урону обычного удара",
            Self::Amber => "Осколок янтаря · кувырок тратит 19 выносливости",
            Self::Scout => "Знак следопыта · восстановление 40 выносливости/с",
            Self::Ash => "Печать пепла · E 6,5 с, Q 6,5 с",
            Self::Execution => "Клеймо палача · три попадания → усиленный Q",
            Self::Mirror => "Осколок зеркала · точный уворот → усиленное E",
            Self::Bastion => "Сердце бастиона · попадание E создаёт щит",
            Self::Oath => "Чёрный обет · сильнее по открытому врагу",
        }
    }

    pub const fn max_hp(self) -> u8 {
        MAX_PLAYER_HP + if matches!(self, Self::Seal) { 20 } else { 0 }
    }
    pub const fn dodge_cost(self) -> f32 {
        if matches!(self, Self::Amber) {
            19.0
        } else {
            DODGE_COST
        }
    }
    const fn regen(self) -> f32 {
        if matches!(self, Self::Scout) {
            40.0
        } else {
            29.0
        }
    }
    const fn light_bonus(self) -> u8 {
        if matches!(self, Self::Fang) {
            4
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Technique {
    #[default]
    None,
    Riposte,
    FollowThrough,
    WindStep,
    CrimsonMark,
    Berserk,
    EagleEye,
    ArrowChain,
    Resonance,
    AshCircle,
    LunarCleave,
    ForwardFracture,
    VoidNova,
    SnareStar,
}

/// Independent active Q choice. The alternate magical strikes reuse the
/// existing committed/contact/link transaction, but have no dash movement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum QSkill {
    #[default]
    Dash,
    MoonCrescent,
    GroundSmash,
    StarCharges,
    MoonThread,
}
impl QSkill {
    #[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
    fn is_dash(&self) -> bool {
        *self == Self::Dash
    }
    pub fn from_query(id: &str) -> Self {
        match id {
            "moon-crescent" => Self::MoonCrescent,
            "ground-smash" => Self::GroundSmash,
            "star-charges" => Self::StarCharges,
            "moon-thread" => Self::MoonThread,
            _ => Self::Dash,
        }
    }
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dash => "Рывок",
            Self::MoonCrescent => "Лунный серп",
            Self::GroundSmash => "Сотрясение",
            Self::StarCharges => "Три звёздных заряда",
            Self::MoonThread => "Нить луны",
        }
    }
    fn for_class(self, class: FighterClass) -> Self {
        match (self, class) {
            (Self::MoonCrescent, FighterClass::Samurai)
            | (Self::GroundSmash, FighterClass::Barbarian)
            | (Self::StarCharges, FighterClass::Mage)
            | (Self::MoonThread, FighterClass::Archer) => self,
            _ => Self::Dash,
        }
    }
    const fn contact(self) -> f32 {
        match self {
            Self::Dash => 0.235,
            Self::MoonCrescent => 0.38,
            Self::GroundSmash => 0.43,
            Self::StarCharges => 0.36,
            Self::MoonThread => 0.54,
        }
    }
    const fn duration(self) -> f32 {
        match self {
            Self::Dash => 0.42,
            Self::MoonCrescent => 0.68,
            Self::GroundSmash => 0.82,
            Self::StarCharges => 1.28,
            Self::MoonThread => 1.10,
        }
    }
}

impl Technique {
    pub fn from_query(value: &str) -> Self {
        match value {
            "riposte" => Self::Riposte,
            "follow-through" => Self::FollowThrough,
            "wind-step" => Self::WindStep,
            "crimson-mark" => Self::CrimsonMark,
            "berserk" => Self::Berserk,
            "eagle-eye" => Self::EagleEye,
            "arrow-chain" => Self::ArrowChain,
            "resonance" => Self::Resonance,
            "ash-circle" => Self::AshCircle,
            "lunar-cleave" => Self::LunarCleave,
            "forward-fracture" => Self::ForwardFracture,
            "void-nova" => Self::VoidNova,
            "snare-star" => Self::SnareStar,
            _ => Self::None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Riposte => "Ответ клинка",
            Self::FollowThrough => "Цепь стали",
            Self::WindStep => "Шаг ветра",
            Self::CrimsonMark => "Багровая метка",
            Self::Berserk => "Ярость стража",
            Self::EagleEye => "Глаз сокола",
            Self::ArrowChain => "Ливень стрел",
            Self::Resonance => "Резонанс",
            Self::AshCircle => "Круг пепла",
            Self::LunarCleave => "Лунная дуга",
            Self::ForwardFracture => "Разлом земли",
            Self::VoidNova => "Пульс пустоты",
            Self::SnareStar => "Ловчая звезда",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Weapon {
    #[default]
    Katana,
    Storm,
    Axe,
    Maul,
    Recurve,
    Longbow,
    Crossbow,
    ArcanePistol,
    RuneStaff,
    Orb,
}
impl Weapon {
    pub fn from_query(id: &str) -> Self {
        match id {
            "storm" => Self::Storm,
            "axe" => Self::Axe,
            "maul" => Self::Maul,
            "recurve" => Self::Recurve,
            "longbow" => Self::Longbow,
            "crossbow" => Self::Crossbow,
            "arcane-pistol" => Self::ArcanePistol,
            "staff" => Self::RuneStaff,
            "orb" => Self::Orb,
            _ => Self::Katana,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Armor {
    #[default]
    Ronin,
    Guard,
    Wind,
}
impl Armor {
    pub fn from_query(id: &str) -> Self {
        match id {
            "guard" => Self::Guard,
            "wind" => Self::Wind,
            _ => Self::Ronin,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum SetPiece {
    #[default]
    Plain,
    Guard,
    Wind,
}
impl SetPiece {
    pub fn from_query(id: &str) -> Self {
        match id {
            "guard" => Self::Guard,
            "wind" => Self::Wind,
            _ => Self::Plain,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Kit {
    pub head: SetPiece,
    pub hands: SetPiece,
    pub feet: SetPiece,
}
impl Kit {
    pub fn count(self, armor: Armor, piece: SetPiece) -> u8 {
        [
            self.head,
            self.hands,
            self.feet,
            match armor {
                Armor::Guard => SetPiece::Guard,
                Armor::Wind => SetPiece::Wind,
                Armor::Ronin => SetPiece::Plain,
            },
        ]
        .iter()
        .filter(|&&p| p == piece)
        .count() as u8
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum FighterClass {
    #[default]
    Samurai,
    Barbarian,
    Archer,
    Mage,
}
impl FighterClass {
    /// Independent, authored ultimate timings. Every impact is a real spatial check.
    pub const fn ultimate_times(self) -> &'static [(f32, u8)] {
        match self {
            Self::Samurai => &[(0.42, 42), (0.73, 52), (1.04, 75)],
            Self::Barbarian => &[(0.86, 172)],
            Self::Archer => &[(0.79, 40), (1.12, 40), (1.45, 40), (1.78, 65)],
            Self::Mage => &[(0.78, 35), (1.34, 140)],
        }
    }
    pub const fn ultimate_duration(self) -> f32 {
        match self {
            Self::Samurai => 1.42,
            Self::Barbarian => 1.48,
            Self::Archer => 2.14,
            Self::Mage => 1.88,
        }
    }
    pub const fn ultimate_range(self) -> f32 {
        match self {
            Self::Samurai => 2.45,
            Self::Barbarian => 3.85,
            Self::Archer => 2.8,
            Self::Mage => 2.80,
        }
    }
    pub const fn ultimate_name(self) -> &'static str {
        match self {
            Self::Samurai => "Лунный разлом",
            Self::Barbarian => "Раскол земли",
            Self::Archer => "Небесный ливень",
            Self::Mage => "Падение звезды",
        }
    }

    pub fn from_query(id: &str) -> Self {
        match id {
            "barbarian" => Self::Barbarian,
            "archer" => Self::Archer,
            "mage" => Self::Mage,
            _ => Self::Samurai,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Barbarian => "Варвар",
            Self::Archer => "Эйрин",
            Self::Mage => "Маг",
            Self::Samurai => "Самурай",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Cards(u8);
impl Cards {
    const EDGE: u8 = 1;
    const ECHO: u8 = 2;
    const FOCUS: u8 = 4;
    const AFTERSHOCK: u8 = 8;
    const BREATH: u8 = 16;
    const SHELL: u8 = 32;
    pub fn from_query(query: &str) -> Self {
        let mut bits = 0_u8;
        for id in query.split(',') {
            if bits.count_ones() >= 3 {
                break;
            }
            bits |= match id {
                "edge" => Self::EDGE,
                "echo" => Self::ECHO,
                "focus" => Self::FOCUS,
                "aftershock" => Self::AFTERSHOCK,
                "breath" => Self::BREATH,
                "shell" => Self::SHELL,
                _ => 0,
            };
        }
        Self(bits)
    }
    fn has(self, bit: u8) -> bool {
        self.0 & bit != 0
    }
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum BossRelic {
    #[default]
    None,
    Crown,
    Eclipse,
}
impl BossRelic {
    pub fn from_query(id: &str) -> Self {
        match id {
            "crown" => Self::Crown,
            "eclipse" => Self::Eclipse,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum Rune {
    #[default]
    None,
    Blood,
    Ember,
    Frost,
    Venom,
}
impl Rune {
    pub fn from_query(id: &str) -> Self {
        match id {
            "blood" => Self::Blood,
            "ember" => Self::Ember,
            "frost" => Self::Frost,
            "venom" => Self::Venom,
            _ => Self::None,
        }
    }
}

/// Fourteen class-local nodes, paired prerequisites, two exclusive stances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Talents(u16);
impl Talents {
    pub fn from_query(query: &str) -> Self {
        let mask = query.parse::<u16>().unwrap_or(0);
        let mut valid = 0u16;
        for i in 0..16 {
            if mask & (1 << i) != 0
                && valid.count_ones() < 10
                && !(i == 8 && valid & (1 << 6) != 0)
                && !(i == 15 && valid & (1 << 14) != 0)
                && (i >= 14 || i % 2 == 0 || valid & (1 << (i - 1)) != 0)
            {
                valid |= 1 << i;
            }
        }
        Self(valid)
    }
    pub const fn has(self, index: u8) -> bool {
        self.0 & (1 << index) != 0
    }
}

/// Effects attached to a single victim, not a second player. The equipped
/// Rune is supplied by the owning attack; stance is the actual victim's open
/// window at contact. Neither helper knows about HP, armor or the player clock.
/// Legacy Duel checkpoints retain their flat rune fields via the adapter below.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct RuneTargetState {
    stacks: u8,
    left: f32,
    ticks: u8,
    flash: bool,
}
impl RuneTargetState {
    fn frost_walk_scale(self, rune: Rune) -> f32 {
        if rune == Rune::Frost && self.left > 0.0 {
            0.65
        } else {
            1.0
        }
    }

    fn hit(&mut self, rune: Rune, cue: Cue, open: bool) -> u8 {
        let normal = matches!(cue, Cue::Light(..) | Cue::Arrow(Shot::Normal, _));
        let q = matches!(cue, Cue::Dash(_) | Cue::Arrow(Shot::Pierce, _));
        let e = matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Volley, _));
        match rune {
            Rune::Blood if normal && self.ticks == 0 => {
                if self.left <= 0.0 {
                    self.stacks = 0;
                }
                self.stacks += 1;
                self.left = 5.0;
                if self.stacks == 3 {
                    self.stacks = 0;
                    self.ticks = 3;
                    self.left = 1.0;
                    self.flash = true;
                }
                0
            }
            Rune::Venom if normal && self.ticks == 0 => {
                self.ticks = 4;
                self.left = 1.0;
                self.flash = true;
                0
            }
            Rune::Ember if q && self.ticks == 0 => {
                self.ticks = 3;
                self.left = 1.0;
                self.flash = true;
                0
            }
            Rune::Ember if e && self.ticks > 0 => {
                self.flash = true;
                let bonus = self.ticks * 5 + 3;
                self.ticks = 0;
                self.left = 0.0;
                bonus
            }
            Rune::Frost if e && self.left <= 0.0 => {
                self.left = 5.0;
                self.flash = true;
                0
            }
            Rune::Frost if normal && self.left > 0.0 && open => {
                self.left = 0.0;
                self.flash = true;
                18
            }
            _ => 0,
        }
    }

    fn tick_damage(&mut self, rune: Rune, dt: f32) -> u8 {
        self.left -= dt;
        if self.ticks == 0 {
            if self.left <= 0.0 {
                self.left = 0.0;
                self.stacks = 0;
            }
            return 0;
        }
        let mut damage = 0;
        while self.ticks > 0 && self.left <= 0.0 {
            self.ticks -= 1;
            self.left += 1.0;
            damage += match rune {
                Rune::Blood => 4,
                Rune::Venom => 2,
                _ => 5,
            };
        }
        if self.ticks == 0 {
            self.left = 0.0;
        }
        damage
    }
}

/// Mark timers attached to one victim. The player's combo sequence,
/// archer Focus and Bastion counter remain shared player state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct TargetMarks {
    crimson_left: f32,
    archer_left: f32,
}
impl TargetMarks {
    fn advance_crimson(&mut self, dt: f32) {
        self.crimson_left = (self.crimson_left - dt).max(0.0);
    }
    fn advance_archer(&mut self, dt: f32) {
        self.archer_left = (self.archer_left - dt).max(0.0);
    }
    fn crimson_marked(self) -> bool {
        self.crimson_left > 0.0
    }
}

#[derive(Clone, Copy, Debug)]
struct UltimatePulse {
    class: FighterClass,
    index: usize,
    base_damage: u8,
}

/// Actual victim's damage-reduction context, independent of player state.
/// A non-armored ordinary enemy never acquires boss stance from the Duel
/// compatibility sentinel. The group resolver supplies its own real context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TargetArmorContext {
    armored: bool,
    open_percent: Option<u16>,
    guard_or_cast: bool,
}
impl TargetArmorContext {
    fn ordinary() -> Self {
        Self {
            armored: false,
            open_percent: None,
            guard_or_cast: false,
        }
    }
}

#[derive(Clone, Copy)]
enum DamageKind {
    Physical,
    Magic,
    Fire,
}

/// Earned pressure on an individual opponent, never shared between fights.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct Posture {
    strain: u8,
    rest: f32,
    // 0 inactive, 1 actual Bone recovery armed, 2 directional hit spent.
    // Older ordinary/legacy saves omit this field and do not manufacture one.
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "Posture::weakpoint_inactive")
    )]
    bone_weakpoint: u8,
}
impl Posture {
    fn is_empty(&self) -> bool {
        self.strain == 0 && self.rest == 0.0 && self.bone_weakpoint == 0
    }
    #[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
    fn weakpoint_inactive(state: &u8) -> bool {
        *state == 0
    }
}

/// Solo boss pilot: an actual contact chain, not the input-flow counter.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct ClassChain {
    step: u8,
    left: f32,
    flash: f32,
}
impl ClassChain {
    fn is_empty(&self) -> bool {
        self.step == 0 && self.left == 0.0 && self.flash == 0.0
    }
}

/// Hunter remembers only recent confirmed leading hits. Not input spam,
/// misses, followup arrows, or a predictive read of the next dodge.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct HunterRead {
    normals: u8,
    left: f32,
    reactive_sweep: bool,
}
impl HunterRead {
    fn is_empty(&self) -> bool {
        self.normals == 0 && self.left == 0. && !self.reactive_sweep
    }
}

/// Obsidian Knight remembers at most two early, unsuccessful accepted rolls.
/// An accepted roll is provisional until it ends without avoiding a contact.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct KnightRead {
    early_rolls: u8,
    left: f32,
    pending: bool,
    reactive_cleave: bool,
}
impl KnightRead {
    fn is_empty(&self) -> bool {
        self.early_rolls == 0 && self.left == 0. && !self.pending && !self.reactive_cleave
    }
}
const KNIGHT_READ_WINDOW: f32 = 6.0;

#[derive(Clone)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Duel {
    pub gear: Gear,
    pub boss_relic: BossRelic,
    pub rune: Rune,
    pub talents: Talents,
    talent_guard_left: f32,
    pub crit_flash: f32,
    crit_hits: u8,
    talent_combo_left: f32,
    talent_evade_left: f32,
    rune_stacks: u8,
    rune_left: f32,
    rune_ticks: u8,
    pub rune_flash: bool,
    pub periodic_damage: u8,
    boss_relic_left: f32,
    boss_last_skill: u8,
    pub cards: Cards,
    pub class: FighterClass,
    pub rage: u8,
    pub mana: f32,
    #[cfg_attr(any(target_arch = "wasm32", feature = "checkpoint-codec"), serde(skip))]
    pub player_spell_distance: f32,
    pub released_shot: Option<Shot>,
    pub ranged_hit: Option<(Shot, f32)>,
    pub ranged_linked: bool,
    pub ranged_followup: bool,
    archer_focus_hits: u8,
    archer_focus_left: f32,
    archer_mark_left: f32,
    pub reflection_left: f32,
    pub reflection_magic: bool,
    pub ranged_missed: bool,
    pub rage_surge: bool,
    pub technique: Technique,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "QSkill::is_dash")
    )]
    pub q_skill: QSkill,
    pub weapon: Weapon,
    pub armor: Armor,
    pub forge_weapon: u8,
    pub forge_armor: u8,
    pub kit: Kit,
    pub cycle: u8,
    riposte_left: f32,
    pub wind_left: f32,
    pub mark_left: f32,
    combo_hits: u8,
    pub player_hp: u8,
    pub target_hp: u16,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "Posture::is_empty")
    )]
    posture: Posture,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "ClassChain::is_empty")
    )]
    class_chain: ClassChain,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "HunterRead::is_empty")
    )]
    hunter_read: HunterRead,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "KnightRead::is_empty")
    )]
    knight_read: KnightRead,
    pub practice_phase: u8,
    pub combat_time: f32,
    pub stalker: bool,
    pub shield: bool,
    pub mage: bool,
    #[cfg_attr(any(target_arch = "wasm32", feature = "checkpoint-codec"), serde(skip))]
    pub hazard_distance: f32,
    pub player_location: [f32; 2],
    pub target_location: [f32; 2],
    // Bastion remembers the location at the beginning of his charge.
    pub bastion_anchor: Option<[f32; 2]>,
    pub bastion_stuck: bool,
    pub bastion_impact: bool,
    backstep_origin: [f32; 2],
    bastion_counter_left: f32,
    pub ultimate_available: bool,
    pub ultimate_requested: bool,
    pub ultimate_used: bool,
    pub ultimate_center: [f32; 2],
    pub ultimate_impacts: u8,
    ultimate_landed: u8,
    pub meteor_centers: [Option<[f32; 2]>; 3],
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default)
    )]
    pub rot_pools: [RotPool; 3],
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default)
    )]
    rot_pulse_left: f32,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default)
    )]
    pub king_core: bool,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "king_rift_path_inactive")
    )]
    king_rift_path: u8,
    // Prefix of the three exact geometric contacts, armed only at actual
    // phase-III Rain entry. 1/3/7/15 = 0/1/2/3 successful positions;
    // 16 = the earned recovery. Old checkpoints omit the optional field.
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "queen_alignment_inactive")
    )]
    queen_alignment: u8,
    pub meteor_impacts: u8,
    meteor_landed: u8,
    shield_pattern: u8,
    pub elite: bool,
    pub boss: bool,
    pub chapter2: bool,
    pub queen: bool,
    pub mini: bool,
    pub relic_hits: u8,
    pub relic_ready: bool,
    pub relic_barrier_left: f32,
    boss_phase: u8,
    start_hp: u8,
    elite_phase_two: bool,
    elite_pattern: usize,
    pub target_bearing: f32,
    pub player: Action,
    pub target: Action,
    pub cue: Cue,
    pub cue_left: f32,
    pub dash_left: f32,
    pub dodge_left: f32,
    pub heavy_left: f32,
    pub stamina: f32,
    stamina_delay: f32,
    pub parry_left: f32,
    pub target_wait: f32,
    pub won: bool,
    pub lost: bool,
    buffered: bool,
    queued_link: Option<Link>,
    flow_count: u8,
    flow_left: f32,
    next_area: bool,
    target_missed: bool,
}

impl Default for Duel {
    fn default() -> Self {
        Self {
            gear: Gear::Standard,
            boss_relic: BossRelic::None,
            rune: Rune::None,
            talents: Talents::default(),
            talent_guard_left: 0.0,
            crit_flash: 0.0,
            crit_hits: 0,
            talent_combo_left: 0.0,
            talent_evade_left: 0.0,
            rune_stacks: 0,
            rune_left: 0.0,
            rune_ticks: 0,
            rune_flash: false,
            periodic_damage: 0,
            boss_relic_left: 0.0,
            boss_last_skill: 0,
            cards: Cards::default(),
            class: FighterClass::Samurai,
            rage: 0,
            mana: 100.0,
            player_spell_distance: f32::INFINITY,
            released_shot: None,
            ranged_hit: None,
            ranged_linked: false,
            ranged_followup: false,
            archer_focus_hits: 0,
            archer_focus_left: 0.0,
            archer_mark_left: 0.0,
            reflection_left: 0.0,
            reflection_magic: false,
            ranged_missed: false,
            rage_surge: false,
            technique: Technique::None,
            q_skill: QSkill::Dash,
            weapon: Weapon::Katana,
            armor: Armor::Ronin,
            forge_weapon: 0,
            forge_armor: 0,
            kit: Kit::default(),
            cycle: 0,
            riposte_left: 0.0,
            wind_left: 0.0,
            mark_left: 0.0,
            combo_hits: 0,
            player_hp: MAX_PLAYER_HP,
            target_hp: MAX_TARGET_HP,
            posture: Posture::default(),
            class_chain: ClassChain::default(),
            hunter_read: HunterRead::default(),
            knight_read: KnightRead::default(),
            practice_phase: 1,
            combat_time: 0.0,
            stalker: false,
            shield: false,
            mage: false,
            hazard_distance: f32::INFINITY,
            player_location: [0.0; 2],
            target_location: [0.0; 2],
            bastion_anchor: None,
            bastion_stuck: false,
            bastion_impact: false,
            backstep_origin: [0.0; 2],
            bastion_counter_left: 0.0,
            ultimate_available: true,
            ultimate_requested: false,
            ultimate_used: false,
            ultimate_center: [0.0; 2],
            ultimate_impacts: 0,
            ultimate_landed: 0,
            meteor_centers: [None; 3],
            rot_pools: [RotPool::default(); 3],
            rot_pulse_left: 0.0,
            king_core: false,
            king_rift_path: 0,
            queen_alignment: 0,
            meteor_impacts: 0,
            meteor_landed: 0,
            shield_pattern: 0,
            elite: false,
            boss: false,
            chapter2: false,
            queen: false,
            mini: false,
            relic_hits: 0,
            relic_ready: false,
            relic_barrier_left: 0.0,
            boss_phase: 1,
            start_hp: MAX_PLAYER_HP,
            elite_phase_two: false,
            elite_pattern: 0,
            target_bearing: 1.0,
            player: Action::default(),
            target: Action::default(),
            cue: Cue::Ready,
            cue_left: 0.0,
            dash_left: 0.0,
            dodge_left: 0.0,
            heavy_left: 0.0,
            stamina: 100.0,
            stamina_delay: 0.0,
            parry_left: 0.0,
            target_wait: 0.7,
            won: false,
            lost: false,
            buffered: false,
            queued_link: None,
            flow_count: 0,
            flow_left: 0.0,
            next_area: false,
            target_missed: false,
        }
    }
}

impl Duel {
    #[cfg(test)]
    pub fn new(stalker: bool) -> Self {
        Self::equipped(stalker, Gear::Standard)
    }

    pub fn equipped(stalker: bool, gear: Gear) -> Self {
        Self {
            gear,
            player_hp: gear.max_hp(),
            start_hp: gear.max_hp(),
            stalker,
            target_hp: if stalker { STALKER_HP } else { MAX_TARGET_HP },
            ..Self::default()
        }
    }

    pub fn with_elite_guard(mut self, elite: bool) -> Self {
        self.elite = elite && !self.stalker && !self.shield && !self.mage;
        if self.elite {
            self.target_hp = ELITE_HP;
        }
        self
    }

    pub fn with_shield(mut self, shield: bool) -> Self {
        self.shield = shield && !self.stalker && !self.elite && !self.mage;
        if self.shield {
            self.target_hp = SHIELD_HP;
        }
        self
    }

    pub fn with_mage(mut self, mage: bool) -> Self {
        self.mage = mage && !self.stalker && !self.elite && !self.shield;
        if self.mage {
            self.target_hp = MAGE_HP;
        }
        self
    }

    pub fn with_boss(mut self, boss: bool) -> Self {
        self.boss = boss && self.elite;
        if self.boss {
            self.target_hp = BOSS_HP;
        }
        self
    }

    pub fn with_chapter2(mut self, flag: bool, queen: bool) -> Self {
        self.chapter2 = flag;
        self.queen = flag && queen && self.boss;
        self.target_hp = self.enemy_hp_max();
        self
    }
    pub fn with_mini(mut self, mini: bool) -> Self {
        self.mini = mini && !self.boss;
        self.target_hp = self.enemy_hp_max();
        self
    }
    pub fn mini_name(&self) -> &'static str {
        if self.stalker {
            "Серый охотник"
        } else if self.mage {
            "Пожиратель пепла"
        } else if self.shield {
            "Железный бастион"
        } else if self.elite && self.chapter2 {
            "Обсидиановый рыцарь"
        } else if self.elite {
            "Гробовой страж"
        } else {
            "Костяной палач"
        }
    }
    /// Short player-facing lesson for each distinct encounter. The actual
    /// pose warning always supersedes it when a threat is committed.
    pub fn mini_phase_hint(&self) -> &'static str {
        let hints = if self.stalker {
            [
                "Двойной удар вблизи, выпад издали",
                "После окна отходит — догоняй Q",
                "Уходи поперёк взмаха, лови отход Q",
            ]
        } else if self.shield {
            [
                "Пробей защиту или зайди сбоку",
                "Заманивай удар на решётку, уходи из круга",
                "Дождись застрявшего щита",
            ]
        } else if self.mage {
            [
                "Прерывай печать, не стой в кольце",
                "Две печати и три метеора",
                "Меняй позицию между заклинаниями",
            ]
        } else if self.elite && self.chapter2 {
            [
                "Связка двух ударов",
                "Стойку не сбить — точная защита",
                "Выпад и размашистый второй удар",
            ]
        } else if self.elite {
            [
                "Выйди за круг, возвращайся после удара",
                "Круг расширился — следи за краем",
                "Широкий круг и удар по полосе",
            ]
        } else {
            [
                "Долгий замах: выходи вбок",
                "Прерви первый удар или уйди от связки",
                "После выпада жди тяжёлый клинок",
            ]
        };
        hints[usize::from(self.boss_phase.clamp(1, 3) - 1)]
    }

    pub fn enemy_area_radius(&self) -> f32 {
        if self.bastion_anchor.is_some() && self.target.pose == Move::AreaWindup {
            if self.boss_phase == 3 {
                2.0
            } else {
                1.65
            }
        } else if self.boss && self.boss_phase >= 2 {
            if self.boss_phase == 3 {
                4.6
            } else {
                4.0
            }
        } else if self.mini && self.elite && !self.chapter2 {
            match self.boss_phase {
                2 => 2.95,
                3 => 3.2,
                _ => ENEMY_AREA_RADIUS,
            }
        } else {
            ENEMY_AREA_RADIUS
        }
    }

    pub fn with_start_hp(mut self, query: &str) -> Self {
        let max = self.max_hp();
        let digits = query.strip_prefix(['+', '-']).unwrap_or(query);
        // Accumulate with saturation, treating invalid/missing values as full HP.
        let hp = if !digits.is_empty() && digits.bytes().all(|d| d.is_ascii_digit()) {
            if query.starts_with('-') {
                1
            } else {
                digits
                    .bytes()
                    .fold(0_u8, |n, d| n.saturating_mul(10).saturating_add(d - b'0'))
                    .clamp(1, max)
            }
        } else {
            max
        };
        self.start_hp = hp;
        self.player_hp = hp;
        self
    }

    pub fn elite_phase(&self) -> u8 {
        if self.boss || self.mini {
            self.boss_phase
        } else if self.elite_phase_two {
            2
        } else {
            1
        }
    }

    pub fn with_cycle(mut self, cycle: u8) -> Self {
        self.cycle = cycle.min(MAX_NG);
        self.target_hp = self.enemy_hp_max();
        self
    }

    pub fn with_practice_phase(mut self, phase: &str) -> Self {
        if !(self.mini || self.boss) {
            return self;
        }
        let phase = phase
            .parse::<u8>()
            .ok()
            .filter(|n| (1..=3).contains(n))
            .unwrap_or(1);
        self.practice_phase = phase;
        self.boss_phase = phase;
        self.elite_phase_two = phase > 1;
        self.elite_pattern = 0;
        self.target_hp = match phase {
            2 => self.enemy_hp_max() * 2 / 3,
            3 => self.enemy_hp_max() / 3,
            _ => self.enemy_hp_max(),
        };
        self
    }

    /// The marked slam already has one authoritative world anchor. Reuse
    /// that saved value and the existing stuck/Open state; no extra timer or
    /// collectible can be reset by changing position after the marker locks.
    pub fn bastion_brace_armed(&self) -> bool {
        self.mini
            && self.shield
            && self.boss_phase == 2
            && self.bastion_anchor.is_some_and(bastion_brace_contains)
    }

    pub fn is_king(&self) -> bool {
        self.boss && !self.queen
    }

    /// Read-only presentation cue. The King's third-phase first slash is
    /// committed to a delayed cleave even after its own contact or miss.
    /// Keep the warning authoritative until that pose actually ends.
    pub fn active_boss_warning(&self) -> Option<Cue> {
        if self.won || self.lost {
            return None;
        }
        if (self.is_king() && self.boss_phase == 3
            || self.mini && self.stalker
            || self.obsidian_knight() && self.boss_phase == 3)
            && self.target.pose == Move::CloseSlash(1)
        {
            return Some(Cue::CloseWarning(1));
        }
        self.target
            .pose
            .boss_warning()
            .filter(|(_, t)| self.target.elapsed < *t)
            .map(|(warning, _)| warning)
    }

    /// The two-part King tell is tied to actual enemy pose entry, not the
    /// transient outcome cue (which can be replaced by a simultaneous hit).
    pub fn king_chain_sound(&self, previous: Move) -> Option<&'static str> {
        if self.won
            || self.lost
            || !self.is_king()
            || self.boss_phase != 3
            || previous == self.target.pose
        {
            return None;
        }
        match self.target.pose {
            Move::CloseSlash(1) => Some("king-feint"),
            Move::Cleave => Some("king-cleave"),
            _ => None,
        }
    }

    pub fn king_stride_scale(&self) -> f32 {
        if self.is_king() {
            match self.boss_phase {
                1 => 0.88,
                2 => 0.94,
                _ => 1.08,
            }
        } else {
            1.0
        }
    }

    fn king_rift_safe_bits(&self) -> u8 {
        (self.king_rift_path >> 1) & 7
    }
    fn king_rift_geometry_bits(&self) -> u8 {
        (self.king_rift_path >> 4) & 7
    }
    fn king_rift_earned(&self) -> bool {
        self.king_rift_path & 1 != 0
            && self.king_rift_safe_bits() == 7
            && self.king_rift_geometry_bits().count_ones() >= 2
    }

    /// The actual next warned stripe and how many geometric exits succeeded.
    /// The final flag indicates the core is still achievable; survival by
    /// any existing legal defense stays useful even if the core is lost.
    pub fn king_rift_progress(&self) -> Option<(u8, u8, bool)> {
        (self.is_king()
            && self.boss_phase == 3
            && self.target.pose == Move::MeteorRain
            && !self.won
            && !self.lost)
            .then(|| {
                let landed = self.meteor_landed.count_ones() as u8;
                let geometric = self.king_rift_geometry_bits().count_ones() as u8;
                (
                    landed,
                    geometric,
                    self.king_rift_path & 1 != 0 && geometric + (3 - landed) >= 2,
                )
            })
    }

    fn valid_king_rift_path(&self) -> bool {
        if self.king_rift_path == 0 {
            // Historical checkpoints may already contain the old active
            // core. Preserve that existing recovery, never award a new one
            // from an unarmed legacy mid-rain packet.
            return true;
        }
        let safe = self.king_rift_safe_bits();
        let geometry = self.king_rift_geometry_bits();
        if self.king_rift_path & 0x81 != 1
            || geometry & !safe != 0
            || !self.is_king()
            || self.boss_phase != 3
            || self.elite_pattern != 1
            || self.won
            || self.lost
        {
            return false;
        }
        if self.target.pose == Move::MeteorRain {
            !self.king_core
                && safe == self.meteor_landed
                && matches!(safe, 0 | 1 | 3 | 7)
                && self.meteor_centers[0].is_some()
                && METEOR_WARN.iter().enumerate().all(|(i, &warn)| {
                    safe & (1 << i) == 0
                        || (self.meteor_centers[i].is_some()
                            && self.target.elapsed >= warn + METEOR_FALL)
                })
        } else {
            // The complete proof follows the one earned recovery, survives
            // the next tick clearing old meteors, and is discarded on exit.
            self.target.pose == Move::Open
                && self.king_core
                && self.king_rift_earned()
                && !self.target.contact_done
                && (self.meteor_landed == 0
                    || self.meteor_landed == 7 && self.meteor_centers.iter().all(Option::is_some))
        }
    }

    fn valid_queen_alignment(&self) -> bool {
        if self.queen_alignment == 0 {
            return true;
        }
        // The first scheduled phase-III action is Rain: only its actual
        // next sequence slot can own alignment. A phase-transition Open
        // (slot 0) or ordinary seal/ring/area recovery cannot claim it.
        if !self.queen
            || !self.boss
            || self.boss_phase != 3
            || self.won
            || self.lost
            || self.elite_pattern != 1
        {
            return false;
        }
        match self.queen_alignment {
            16 => {
                self.target.pose == Move::Open
                    && !self.target.contact_done
                    && (self.meteor_landed == 0
                        || self.meteor_landed == 7
                            && self.meteor_centers.iter().all(Option::is_some))
            }
            state @ (1 | 3 | 7 | 15) => {
                let landed = state >> 1;
                self.target.pose == Move::MeteorRain
                    && self.meteor_landed == landed
                    && self.meteor_centers[0].is_some()
                    && METEOR_WARN.iter().enumerate().all(|(i, &warn)| {
                        landed & (1 << i) == 0
                            || (self.meteor_centers[i].is_some()
                                && self.target.elapsed >= warn + METEOR_FALL)
                    })
            }
            _ => false,
        }
    }

    pub fn queen_alignment_remaining(&self) -> Option<f32> {
        (self.queen
            && self.boss_phase == 3
            && self.target.pose == Move::Open
            && self.queen_alignment == 16
            && !self.won
            && !self.lost)
            .then(|| (QUEEN_ALIGNMENT_WINDOW - self.target.elapsed).max(0.0))
    }

    /// The displayed step is the next actual impact, not a cosmetic timer.
    /// The prefix is zero after a missed position, including iframe-only
    /// avoidance; basic safe movement remains a valid defense.
    pub fn queen_alignment_step(&self) -> Option<(u8, bool)> {
        (self.queen
            && self.boss_phase == 3
            && self.target.pose == Move::MeteorRain
            && !self.won
            && !self.lost)
            .then(|| {
                (
                    self.meteor_landed.count_ones() as u8,
                    self.queen_alignment != 0,
                )
            })
    }

    /// Actual completed impact count, independent of the warning clock.
    /// Phase two has normal safe geometry, not the phase-three alignment bonus.
    pub fn queen_orbit_step(&self) -> Option<u8> {
        (self.queen
            && self.boss_phase == 2
            && self.target.pose == Move::MeteorRain
            && !self.won
            && !self.lost)
            .then(|| self.meteor_landed.count_ones() as u8)
    }

    pub fn ground_hazard(&self) -> GroundHazard {
        if self.boss {
            if self.queen {
                GroundHazard::Orbit
            } else if self.boss_phase == 2 {
                GroundHazard::Rot
            } else {
                GroundHazard::Rift
            }
        } else {
            GroundHazard::Meteor
        }
    }

    pub fn enemy_hp_max(&self) -> u16 {
        let (base, step) = if self.boss {
            (if self.queen { QUEEN_HP } else { BOSS_HP }, BOSS_NG_HP)
        } else if self.elite {
            (ELITE_HP, 16)
        } else if self.mage {
            (MAGE_HP, 12)
        } else if self.shield {
            (SHIELD_HP, 14)
        } else if self.stalker {
            (STALKER_HP, 12)
        } else {
            (MAX_TARGET_HP, 12)
        };
        let cycle = u16::from(self.cycle);
        base + step * cycle
            + if self.chapter2 && !self.boss {
                if self.mini {
                    300
                } else {
                    8
                }
            } else {
                0
            }
            + if self.mini {
                MINIBOSS_HP_BONUS + MINI_NG_HP * cycle
            } else {
                0
            }
    }

    /// Ash Eater chooses at a real attack boundary, using only the player's
    /// visible distance and the existing phase/cast index. The selected pose
    /// then owns its normal warning, geometry and contact clock; no retarget.
    fn ash_eater_next(&self, distance: f32) -> (Move, Cue, f32) {
        let slot = self.elite_pattern % 3;
        let in_ring = (NOVA_INNER..=NOVA_OUTER).contains(&distance);
        // Phase II opens every cycle with the existing three locked meteors.
        // The last phase pressures players staying beyond the ring with an
        // extra meteor, but always retains a seal slot that can be interrupted.
        if self.boss_phase >= 2 && slot == 0
            || self.boss_phase == 3 && slot == 2 && distance > NOVA_OUTER
        {
            (Move::MeteorRain, Cue::MeteorWarning, 6.0)
        } else if in_ring && slot == 1 {
            // Threaten the annulus, not a player who is ALREADY in its safe
            // center. The tell gives time to step inside or leave the rim.
            (Move::Nova, Cue::NovaWarning, NOVA_OUTER)
        } else {
            (Move::Cast, Cue::CastWarning, 6.0)
        }
    }

    /// Ash Eater retreats to a nearer casting position against melee, while
    /// ordinary mages, the Queen and all ranged opponents retain 3.1m.
    pub fn mage_retreat_distance(&self) -> f32 {
        if self.mini
            && self.mage
            && matches!(self.class, FighterClass::Samurai | FighterClass::Barbarian)
        {
            2.2
        } else {
            3.1
        }
    }

    pub fn ash_eater_tactic(&self, cue: Cue) -> Option<&'static str> {
        if !self.mini || !self.mage {
            return None;
        }
        let seal = match self.class {
            FighterClass::Samurai | FighterClass::Barbarian => {
                "Печать · выйди из круга или прерви E"
            }
            FighterClass::Archer => "Печать · выйди из круга или пробей Q",
            FighterClass::Mage => "Печать · выйди из круга или прерви Q/E",
        };
        let echo = match self.class {
            FighterClass::Samurai | FighterClass::Barbarian => {
                "Вторая печать · новый круг, прерви Q/E"
            }
            FighterClass::Archer => "Вторая печать · новый круг, пробей Q",
            FighterClass::Mage => "Вторая печать · новый круг, прерви Q/E",
        };
        match cue {
            Cue::Ready | Cue::ElitePhase => Some(match self.boss_phase {
                1 => "I · Печати и огненное кольцо",
                2 => "II · Двойная печать и три метеора",
                _ => "III · Метеоры преследуют дальнюю цель",
            }),
            Cue::CastWarning => Some(seal),
            Cue::EchoWarning => Some(echo),
            Cue::NovaWarning => Some("Огненное кольцо · безопасны центр и край снаружи"),
            Cue::MeteorWarning => Some("Три метеора · каждый отмечает новую позицию"),
            Cue::CastInterrupted => Some("Печать сорвана · окно контратаки"),
            _ => None,
        }
    }

    fn mini_next(&self) -> (Move, Cue, f32) {
        use Move::*;
        let late = self.elite_phase_two;
        let sequence = if self.boss_phase == 3 {
            if self.mage {
                [MeteorRain, Nova, Cast]
            } else if self.shield {
                [Lunge, Guard, Cleave]
            } else if self.stalker {
                [Lunge, Cleave, CloseSlash(1)]
            } else if self.elite {
                [Lunge, Cleave, AreaWindup]
            } else {
                [Cleave, Lunge, CloseSlash(1)]
            }
        } else if self.mage {
            if late {
                [MeteorRain, Cast, Nova]
            } else {
                [Cast, Nova, Cast]
            }
        } else if self.shield {
            if late {
                [Guard, Lunge, Cleave]
            } else {
                [Guard, Windup, AreaWindup]
            }
        } else if self.stalker {
            [Lunge, CloseSlash(1), Lunge]
        } else if self.elite {
            [if late { Cleave } else { AreaWindup }, Lunge, CloseSlash(1)]
        } else {
            [
                Cleave,
                if late { CloseSlash(1) } else { Windup },
                AreaWindup,
            ]
        };
        match sequence[self.elite_pattern % sequence.len()] {
            Cast => (Cast, Cue::CastWarning, 6.0),
            MeteorRain => (MeteorRain, Cue::MeteorWarning, 6.0),
            Nova => (Nova, Cue::NovaWarning, 5.4),
            Guard => (
                Guard,
                Cue::ShieldRaise,
                if self.class == FighterClass::Archer {
                    4.5
                } else {
                    2.5
                },
            ),
            Cleave => (Cleave, Cue::CleaveWarning, 3.2),
            Windup => (Windup, Cue::Windup, 1.9),
            AreaWindup => (AreaWindup, Cue::AreaWindup, 2.25),
            Lunge => (
                Lunge,
                Cue::LungeWarning,
                if self.shield { 4.0 } else { 3.3 },
            ),
            _ => (CloseSlash(1), Cue::CloseWarning(1), 1.73),
        }
    }

    /// The Hunter responds to the actual fighting distance, not just the
    /// next slot in a fixed cycle. Every third committed step in later
    /// phases can be a lane sweep; the close chain and leap remain distinct
    /// threats, with their original visible hit geometry.
    fn hunter_read_enabled(&self) -> bool {
        self.mini && self.stalker && self.boss_phase >= 2
    }
    fn hunter_observe_contact(&mut self, cue: Cue) {
        if !self.hunter_read_enabled() {
            return;
        }
        if matches!(cue, Cue::Light(..) | Cue::Arrow(Shot::Normal, _)) {
            self.hunter_read.normals = self.hunter_read.normals.saturating_add(1).min(3);
            self.hunter_read.left = 4.0;
        } else {
            self.hunter_read.normals = 0;
            self.hunter_read.left = 0.;
        }
    }
    fn hunter_tick_read(&mut self, dt: f32) {
        self.hunter_read.left = (self.hunter_read.left - dt).max(0.);
        if self.hunter_read.left == 0. {
            self.hunter_read.normals = 0;
        }
    }
    fn hunter_scheduled_sweep(&self) -> bool {
        self.boss_phase >= 2 && self.elite_pattern == 1
            || self.boss_phase == 3 && self.elite_pattern == 2
    }
    fn hunter_reactive_sweep(&self, distance: f32) -> bool {
        self.hunter_read_enabled()
            && self.hunter_read.normals == 3
            && self.hunter_read.left > 0.
            && distance <= 3.2
            && !self.hunter_scheduled_sweep()
    }
    pub fn hunter_reading_attack(&self) -> bool {
        self.hunter_read.reactive_sweep && self.target.pose == Move::Cleave
    }
    fn hunter_next(&self, distance: f32) -> Option<(Move, Cue, bool)> {
        if distance > 3.3 {
            return None;
        }
        let sweep = self.hunter_scheduled_sweep() || self.hunter_reactive_sweep(distance);
        let (pose, cue) = if sweep && distance <= 3.2 {
            (Move::Cleave, Cue::CleaveWarning)
        } else if distance <= 1.73 {
            (Move::CloseSlash(1), Cue::CloseWarning(1))
        } else {
            (Move::Lunge, Cue::LungeWarning)
        };
        Some((pose, cue, false))
    }

    pub fn executioner(&self) -> bool {
        self.mini && !self.elite && !self.stalker && !self.shield && !self.mage
    }

    pub fn obsidian_knight(&self) -> bool {
        self.mini && self.elite && self.chapter2
    }

    // Use the same committed attack clock as the authoritative contact.
    // The 120ms margin deliberately errs against labeling a near-timed
    // dodge early. Unknown/inactive attacks do not become hidden threats.
    fn knight_roll_candidate(&self) -> bool {
        if !self.obsidian_knight() {
            return false;
        }
        let contact = match self.target.pose {
            Move::Windup => Some(0.57),
            Move::AreaWindup => Some(ENEMY_AREA_CONTACT),
            Move::Cleave => Some(CLEAVE_CONTACT),
            Move::Lunge => Some(LUNGE_CONTACT),
            Move::CloseSlash(1) => Some(CLOSE_CONTACT_1),
            Move::CloseSlash(_) => Some(CLOSE_CONTACT_2),
            _ => None,
        };
        if self.target.contact_done {
            return true;
        }
        contact.map_or(true, |at| {
            (at - self.target.elapsed) / self.enemy_action_rate() > DODGE_IFRAME_END + 0.12
        })
    }

    fn knight_tick_read(&mut self, dt: f32) {
        self.knight_read.left = (self.knight_read.left - dt).max(0.);
        if self.knight_read.left == 0. {
            self.knight_read.early_rolls = 0;
        }
    }

    // Only after the accepted roll has actually finished (or been hit).
    // A real i-frame or geometrical avoidance clears the candidate first.
    fn knight_finish_roll(&mut self) {
        if self.knight_read.pending && self.player.pose != Move::Dodge {
            self.knight_read.pending = false;
            self.knight_read.early_rolls = self.knight_read.early_rolls.saturating_add(1).min(2);
            self.knight_read.left = KNIGHT_READ_WINDOW;
        }
    }

    fn knight_reactive_cleave(&self, distance: f32, ordinary: Move) -> bool {
        self.obsidian_knight()
            && self.knight_read.early_rolls == 2
            && self.knight_read.left > 0.
            && distance <= 2.25
            && matches!(ordinary, Move::Windup | Move::Lunge | Move::CloseSlash(1))
    }

    pub fn knight_reading_attack(&self) -> bool {
        self.knight_read.reactive_cleave && self.target.pose == Move::Cleave
    }

    fn tactical_melee_mini(&self) -> bool {
        self.mini && !self.stalker && !self.shield && !self.mage
    }

    // Different threats at the same distance. The counter advances only
    // when an actual attack is committed, so walking never eats a slot.
    fn tactical_melee_next(&self, distance: f32) -> Option<(Move, Cue, bool)> {
        use Move::*;
        let phase = self.boss_phase;
        let n = self.elite_pattern % 3;
        let pose = if self.executioner()
            && n == 1
            && distance <= 1.9
            && matches!(self.player.pose, Move::Light(3))
        {
            // Astra PR#2: warn and punish the committed third light,
            // never change a windup already in progress.
            Cleave
        } else if distance <= 1.73 {
            let cycle = if self.executioner() {
                match phase {
                    1 => [Cleave, Windup, AreaWindup],
                    2 => [Windup, Cleave, AreaWindup],
                    _ => [CloseSlash(1), Cleave, Windup],
                }
            } else if self.obsidian_knight() {
                match phase {
                    1 => [CloseSlash(1), Windup, Cleave],
                    2 => [Windup, CloseSlash(1), Cleave],
                    _ => [CloseSlash(1), AreaWindup, Cleave],
                }
            } else {
                match phase {
                    1 => [AreaWindup, Windup, CloseSlash(1)],
                    2 => [AreaWindup, CloseSlash(1), Cleave],
                    _ => [Cleave, CloseSlash(1), AreaWindup],
                }
            };
            cycle[n]
        } else if distance <= 2.25 {
            let cycle = if self.executioner() {
                match phase {
                    1 => [Cleave, AreaWindup, Lunge],
                    2 => [Cleave, AreaWindup, Cleave],
                    _ => [Lunge, Cleave, AreaWindup],
                }
            } else if self.obsidian_knight() {
                match phase {
                    1 => [Lunge, Lunge, Cleave],
                    2 => [Lunge, Cleave, Lunge],
                    _ => [Cleave, Lunge, AreaWindup],
                }
            } else {
                match phase {
                    1 => [AreaWindup, Lunge, AreaWindup],
                    2 => [AreaWindup, Cleave, Lunge],
                    _ => [Lunge, AreaWindup, Cleave],
                }
            };
            cycle[n]
        } else if distance <= 3.2 {
            let cycle = if self.executioner() {
                if phase == 3 {
                    [Lunge, Cleave, Lunge]
                } else {
                    [Cleave, Lunge, Cleave]
                }
            } else if self.obsidian_knight() {
                if phase == 3 {
                    [Cleave, Lunge, Cleave]
                } else {
                    [Lunge, Cleave, Lunge]
                }
            } else if phase == 1 {
                [Lunge, Cleave, Lunge]
            } else if distance <= self.enemy_area_radius() {
                [AreaWindup, Cleave, Lunge]
            } else {
                [Cleave, Lunge, Lunge]
            };
            cycle[n]
        } else if distance <= 3.3 {
            Lunge
        } else {
            return None;
        };
        let cue = match pose {
            Cleave => Cue::CleaveWarning,
            Windup => Cue::Windup,
            AreaWindup => Cue::AreaWindup,
            Lunge => Cue::LungeWarning,
            CloseSlash(1) => Cue::CloseWarning(1),
            _ => unreachable!(),
        };
        Some((pose, cue, false))
    }

    fn elite_next(&self) -> (Move, Cue, f32) {
        const EARLY: [(Move, Cue, f32); 3] = [
            (Move::AreaWindup, Cue::AreaWindup, 2.25),
            (Move::Windup, Cue::Windup, 1.9),
            (Move::Lunge, Cue::LungeWarning, 2.85),
        ];
        const LATE: [(Move, Cue, f32); 3] = [
            (Move::CloseSlash(1), Cue::CloseWarning(1), 1.73),
            (Move::Lunge, Cue::LungeWarning, 2.85),
            (Move::AreaWindup, Cue::AreaWindup, 2.25),
        ];
        // A different moveset for each boss, with phase-specific sequences.
        // Lock the delayed cleave heading; the Queen instead threatens space with spells.
        const KING_ONE: [(Move, Cue, f32); 4] = [
            (Move::AreaWindup, Cue::AreaWindup, 2.25),
            (Move::Cleave, Cue::CleaveWarning, 3.2),
            (Move::CloseSlash(1), Cue::CloseWarning(1), 1.73),
            (Move::Lunge, Cue::LungeWarning, 2.85),
        ];
        const KING_TWO: [(Move, Cue, f32); 4] = [
            (Move::MeteorRain, Cue::MeteorWarning, 7.5),
            (Move::CloseSlash(1), Cue::CloseWarning(1), 1.73),
            (Move::AreaWindup, Cue::AreaWindup, 3.65),
            (Move::Lunge, Cue::LungeWarning, 2.85),
        ];
        const KING_THREE: [(Move, Cue, f32); 4] = [
            (Move::MeteorRain, Cue::MeteorWarning, 7.5),
            (Move::CloseSlash(1), Cue::CloseWarning(1), 1.73),
            (Move::AreaWindup, Cue::AreaWindup, 4.2),
            (Move::Cleave, Cue::CleaveWarning, 3.2),
        ];
        const QUEEN_ONE: [(Move, Cue, f32); 4] = [
            (Move::Cast, Cue::CastWarning, 6.0),
            (Move::Nova, Cue::NovaWarning, 4.6),
            (Move::Lunge, Cue::LungeWarning, 2.85),
            (Move::AreaWindup, Cue::AreaWindup, 2.25),
        ];
        const QUEEN_TWO: [(Move, Cue, f32); 4] = [
            (Move::MeteorRain, Cue::MeteorWarning, 7.5),
            (Move::Nova, Cue::NovaWarning, 4.6),
            (Move::Lunge, Cue::LungeWarning, 2.85),
            (Move::Cast, Cue::CastWarning, 6.0),
        ];
        const QUEEN_THREE: [(Move, Cue, f32); 4] = [
            (Move::MeteorRain, Cue::MeteorWarning, 7.5),
            (Move::Cast, Cue::CastWarning, 6.0),
            (Move::AreaWindup, Cue::AreaWindup, 4.2),
            (Move::Nova, Cue::NovaWarning, 4.6),
        ];
        if self.boss {
            let pattern = match (self.queen, self.boss_phase) {
                (true, 1) => QUEEN_ONE,
                (true, 2) => QUEEN_TWO,
                (true, _) => QUEEN_THREE,
                (false, 1) => KING_ONE,
                (false, 2) => KING_TWO,
                (false, _) => KING_THREE,
            };
            return pattern[self.elite_pattern % pattern.len()];
        }
        (if self.elite_phase_two { LATE } else { EARLY })[self.elite_pattern % 3]
    }

    /// Never stall Bastion's pattern on an out-of-range melee windup while
    /// a ranged fighter is firing. A fallback is a real, visible attack;
    /// neither its contact reach nor damage is extended.
    fn bastion_pressure(
        &self,
        preferred: (Move, Cue, f32),
        distance: f32,
    ) -> Option<(Move, Cue, bool)> {
        if distance <= preferred.2 {
            return Some((preferred.0, preferred.1, false));
        }
        if !(self.mini
            && self.shield
            && matches!(self.class, FighterClass::Archer | FighterClass::Mage))
        {
            return None;
        }
        if distance <= 4.2 {
            Some((Move::Lunge, Cue::LungeWarning, false))
        } else if distance <= 7.0 {
            Some((Move::AreaWindup, Cue::AreaWindup, true))
        } else {
            None
        }
    }

    pub fn with_class(mut self, class: FighterClass) -> Self {
        self.class = class;
        self.q_skill = self.q_skill.for_class(class);
        self.player_hp = self.max_hp();
        self.start_hp = self.max_hp();
        self.weapon = match class {
            FighterClass::Barbarian => Weapon::Axe,
            FighterClass::Archer => Weapon::Recurve,
            FighterClass::Mage => Weapon::RuneStaff,
            _ => Weapon::Katana,
        };
        self
    }

    pub fn max_hp(&self) -> u8 {
        match self.class {
            FighterClass::Barbarian => self.gear.max_hp() + 20,
            FighterClass::Archer => self.gear.max_hp() - 10,
            FighterClass::Mage => self.gear.max_hp() - 15,
            _ => self.gear.max_hp(),
        }
    }

    pub fn with_technique(mut self, technique: Technique) -> Self {
        self.technique = match (self.class, technique) {
            (FighterClass::Barbarian, Technique::Riposte)
            | (FighterClass::Samurai, Technique::Berserk)
            | (
                FighterClass::Barbarian | FighterClass::Archer | FighterClass::Mage,
                Technique::LunarCleave,
            )
            | (
                FighterClass::Samurai | FighterClass::Archer | FighterClass::Mage,
                Technique::ForwardFracture,
            )
            | (
                FighterClass::Samurai | FighterClass::Barbarian | FighterClass::Archer,
                Technique::VoidNova,
            )
            | (
                FighterClass::Archer | FighterClass::Mage,
                Technique::Riposte
                | Technique::Berserk
                | Technique::FollowThrough
                | Technique::WindStep
                | Technique::CrimsonMark,
            )
            | (
                FighterClass::Samurai | FighterClass::Barbarian | FighterClass::Mage,
                Technique::EagleEye | Technique::ArrowChain | Technique::SnareStar,
            )
            | (
                FighterClass::Samurai | FighterClass::Barbarian | FighterClass::Archer,
                Technique::Resonance | Technique::AshCircle,
            ) => Technique::None,
            _ => technique,
        };
        self
    }

    pub fn with_q_skill(mut self, skill: QSkill) -> Self {
        self.q_skill = skill.for_class(self.class);
        self
    }

    pub fn with_equipment(mut self, weapon: Weapon, armor: Armor) -> Self {
        self.weapon = match (self.class, weapon) {
            (FighterClass::Barbarian, Weapon::Axe | Weapon::Maul)
            | (FighterClass::Samurai, Weapon::Katana | Weapon::Storm) => weapon,
            (
                FighterClass::Archer,
                Weapon::Recurve | Weapon::Longbow | Weapon::Crossbow | Weapon::ArcanePistol,
            ) => weapon,
            (FighterClass::Archer, _) => Weapon::Recurve,
            (FighterClass::Mage, Weapon::RuneStaff | Weapon::Orb) => weapon,
            (FighterClass::Mage, _) => Weapon::RuneStaff,
            (FighterClass::Barbarian, _) => Weapon::Axe,
            _ => Weapon::Katana,
        };
        self.armor = armor;
        self
    }

    pub fn with_forge(mut self, weapon: &str, armor: &str) -> Self {
        let rank = |s: &str| s.parse::<u8>().ok().filter(|n| *n <= 3).unwrap_or(0);
        self.forge_weapon = rank(weapon);
        self.forge_armor = rank(armor);
        self
    }

    pub fn with_talents(mut self, talents: Talents) -> Self {
        self.talents = talents;
        self
    }

    pub fn with_rune(mut self, rune: Rune) -> Self {
        self.rune = rune;
        self
    }

    fn rune_target_state(&self) -> RuneTargetState {
        RuneTargetState {
            stacks: self.rune_stacks,
            left: self.rune_left,
            ticks: self.rune_ticks,
            flash: self.rune_flash,
        }
    }

    fn set_rune_target_state(&mut self, state: RuneTargetState) {
        self.rune_stacks = state.stacks;
        self.rune_left = state.left;
        self.rune_ticks = state.ticks;
        self.rune_flash = state.flash;
    }

    pub fn frost_walk_scale(&self) -> f32 {
        self.rune_target_state().frost_walk_scale(self.rune)
    }

    fn rune_hit(&mut self, cue: Cue) -> u8 {
        let mut state = self.rune_target_state();
        let bonus = state.hit(
            self.rune,
            cue,
            matches!(self.target.pose, Move::Open | Move::Countered),
        );
        self.set_rune_target_state(state);
        bonus
    }

    fn rune_tick_damage(&mut self, dt: f32) -> u8 {
        let mut state = self.rune_target_state();
        let damage = state.tick_damage(self.rune, dt);
        self.set_rune_target_state(state);
        damage
    }

    pub fn rune_status(&self) -> String {
        match self.rune {
            Rune::None => String::new(),
            Rune::Blood if self.rune_ticks > 0 => {
                format!("Кровотечение · {}×4 HP", self.rune_ticks)
            }
            Rune::Blood => format!("Кровь · {}/3 попаданий", self.rune_stacks),
            Rune::Ember if self.rune_ticks > 0 => {
                format!("Горение · {}×5 HP · E взрыв", self.rune_ticks)
            }
            Rune::Ember => "Пламя · попадание Q".into(),
            Rune::Frost if self.rune_left > 0.0 => {
                format!("Холод · {:.0} с · контрудар +18", self.rune_left.ceil())
            }
            Rune::Frost => "Иней · попадание E".into(),
            Rune::Venom if self.rune_ticks > 0 => format!("Яд · {}×2 HP", self.rune_ticks),
            Rune::Venom => "Яд · обычное попадание".into(),
        }
    }

    pub fn with_boss_relic(mut self, relic: BossRelic) -> Self {
        self.boss_relic = relic;
        self
    }

    fn boss_defense(&mut self) {
        self.boss_defense_for(self.mini || self.boss);
    }

    /// The caller identifies the actual attacker, not an inert group target.
    fn boss_defense_for(&mut self, boss_like: bool) {
        if self.class == FighterClass::Barbarian && boss_like {
            self.riposte_left = 4.0;
        }
        if self.boss_relic == BossRelic::Crown {
            self.boss_relic_left = 5.0;
        }
    }

    // Only actual landed hits reach this method; misses and shield blocks cannot proc it.
    fn boss_hit_bonus(&mut self, cue: Cue) -> u8 {
        match self.boss_relic {
            BossRelic::Crown
                if self.boss_relic_left > 0.0
                    && matches!(cue, Cue::Light(..) | Cue::Arrow(Shot::Normal, _)) =>
            {
                self.boss_relic_left = 0.0;
                self.dash_left = (self.dash_left - 2.0).max(0.0);
                self.heavy_left = (self.heavy_left - 2.0).max(0.0);
                10
            }
            BossRelic::Eclipse => {
                let skill = match cue {
                    Cue::Dash(_) | Cue::Arrow(Shot::Pierce, _) => 1,
                    Cue::Heavy(_) | Cue::Arrow(Shot::Volley, _) => 2,
                    _ => return 0,
                };
                if self.boss_relic_left > 0.0 && self.boss_last_skill == skill {
                    return 0; // Subsequent arrows in the same volley do not refresh this window.
                }
                let bonus = if self.boss_relic_left > 0.0 && self.boss_last_skill != skill {
                    14
                } else {
                    0
                };
                self.boss_last_skill = skill;
                self.boss_relic_left = 10.0;
                bonus
            }
            _ => 0,
        }
    }

    pub fn counter_status(&self) -> String {
        if self.class == FighterClass::Barbarian
            && self.riposte_left > 0.0
            && !self.won
            && !self.lost
        {
            format!(
                "Ответный раскол · следующий Q/E +25 и пробитие стойки · {:.0} с",
                self.riposte_left.ceil()
            )
        } else {
            String::new()
        }
    }

    pub fn boss_status(&self) -> String {
        match self.boss_relic {
            BossRelic::None => String::new(),
            BossRelic::Crown if self.boss_relic_left > 0.0 => format!(
                "Корона · контрудар +10 · {:.0} с",
                self.boss_relic_left.ceil()
            ),
            BossRelic::Crown => "Корона · точный уворот/парирование".into(),
            BossRelic::Eclipse if self.boss_relic_left > 0.0 => format!(
                "Затмение · {} +14 · {:.0} с",
                if self.boss_last_skill == 1 { "E" } else { "Q" },
                self.boss_relic_left.ceil()
            ),
            BossRelic::Eclipse => "Затмение · чередуй Q и E".into(),
        }
    }

    pub fn with_cards(mut self, cards: Cards) -> Self {
        self.cards = cards;
        self
    }
    pub fn with_kit(mut self, kit: Kit) -> Self {
        self.kit = kit;
        self
    }
    pub fn set_count(&self, piece: SetPiece) -> u8 {
        self.kit.count(self.armor, piece)
    }
    fn direct_reduction(&self) -> u8 {
        (if self.armor == Armor::Guard { 3 } else { 0 })
            + (if self.kit.head == SetPiece::Guard {
                1
            } else {
                0
            })
            + (if self.set_count(SetPiece::Guard) >= 2 {
                2
            } else {
                0
            })
            + if self.cards.has(Cards::SHELL) { 2 } else { 0 }
            + self.forge_armor
    }
    fn normal_bonus(&self) -> u8 {
        self.gear.light_bonus()
            + if self.kit.hands == SetPiece::Guard {
                2
            } else {
                0
            }
    }
    fn regen(&self) -> f32 {
        self.gear.regen()
            + if self.kit.head == SetPiece::Wind {
                5.0
            } else {
                0.0
            }
            + if self.set_count(SetPiece::Wind) >= 2 {
                7.0
            } else {
                0.0
            }
    }
    pub fn can_cancel_parry(&self) -> bool {
        !self.won
            && !self.lost
            && self.parry_left <= 0.0
            && self.player.can_defensive_cancel()
            && match self.class {
                FighterClass::Samurai | FighterClass::Barbarian => self.stamina >= 12.0,
                FighterClass::Mage => self.mana >= self.mana_cost_ward(),
                FighterClass::Archer => true,
            }
    }

    fn defense_recharge(&self) -> f32 {
        match self.class {
            FighterClass::Samurai if self.talents.has(15) => PARRY_RECHARGE + 0.55,
            FighterClass::Archer if self.talents.has(14) => 6.0,
            FighterClass::Archer => 4.0,
            FighterClass::Mage => 5.0,
            _ => PARRY_RECHARGE,
        }
    }

    pub fn dodge_cost(&self) -> f32 {
        self.gear.dodge_cost()
            + match self.armor {
                Armor::Guard => 6.0,
                Armor::Wind => -2.0,
                _ => 0.0,
            }
            - match self.kit.feet {
                SetPiece::Guard => 2.0,
                SetPiece::Wind => 5.0,
                _ => 0.0,
            }
            + if self.cards.has(Cards::SHELL) {
                4.0
            } else {
                0.0
            }
            + if self.talents.has(14) {
                match self.class {
                    FighterClass::Samurai => 8.0,
                    FighterClass::Barbarian => 10.0,
                    _ => 0.0,
                }
            } else {
                0.0
            }
    }

    fn basic_card_damage(&self, damage: u8) -> u8 {
        damage
            .saturating_sub(if self.cards.has(Cards::FOCUS) { 2 } else { 0 })
            .max(1)
    }
    fn q_card_damage(&self, damage: u8) -> u8 {
        damage
            + if self.cards.has(Cards::EDGE) { 7 } else { 0 }
            + if self.gear == Gear::Execution && self.relic_ready {
                18
            } else {
                0
            }
    }
    fn e_card_damage(&self, damage: u8) -> u8 {
        (damage
            + if self.gear == Gear::Mirror && self.relic_ready {
                12
            } else {
                0
            })
        .saturating_sub(if self.cards.has(Cards::ECHO) { 3 } else { 0 })
        .max(1)
    }
    fn q_card_cooldown(&self, seconds: f32) -> f32 {
        seconds
            + if self.cards.has(Cards::EDGE) {
                1.5
            } else {
                0.0
            }
    }
    pub fn shot_range(&self) -> f32 {
        let base = match self.weapon {
            Weapon::Longbow => 9.0,
            Weapon::Crossbow => 8.5,
            Weapon::ArcanePistol => 4.8,
            Weapon::RuneStaff => 8.0,
            _ => 7.0,
        };
        base - if self.class == FighterClass::Archer && self.talents.has(15) {
            1.5
        } else {
            0.0
        }
    }
    /// The selectable Q spell trades range independently of ordinary X/E.
    pub fn shot_range_for(&self, shot: Shot) -> f32 {
        self.shot_range()
            - match (shot, self.q_skill) {
                (Shot::Pierce, QSkill::StarCharges) => 1.0,
                (Shot::Pierce, QSkill::MoonThread) => 0.75,
                _ => 0.0,
            }
    }

    /// The immutable equipped ability determines whether a restored real
    /// flight may be a secondary wave, even during a later action.
    fn validates_ranged_q_progress(&self) -> bool {
        let a = self.player;
        if !matches!(a.q_skill, QSkill::StarCharges | QSkill::MoonThread) {
            return true;
        }
        let count = a.shot_wave_count(Shot::Pierce);
        a.pose == Move::Shoot(Shot::Pierce)
            && a.volley_waves <= count
            && a.contact_done == (a.volley_waves == count)
            && (a.volley_waves == 0
                || a.elapsed + 0.0001
                    >= a.shot_contact(Shot::Pierce)
                        + a.shot_wave_interval(Shot::Pierce) * f32::from(a.volley_waves - 1))
    }

    pub fn shot_has_followup(&self, shot: Shot) -> bool {
        matches!(
            (self.class, shot, self.q_skill),
            (FighterClass::Archer, Shot::Volley, _)
                | (FighterClass::Mage, Shot::Pierce, QSkill::StarCharges)
                | (FighterClass::Archer, Shot::Pierce, QSkill::MoonThread)
        )
    }

    fn q_wave_damage(&self, followup: bool) -> u8 {
        match (self.q_skill, self.weapon, followup) {
            (QSkill::StarCharges, Weapon::Orb, false) => 15,
            (QSkill::StarCharges, Weapon::Orb, true) => 10,
            (QSkill::StarCharges, _, false) => 18,
            (QSkill::StarCharges, _, true) => 12,
            (QSkill::MoonThread, Weapon::Longbow, false) => 31,
            (QSkill::MoonThread, Weapon::Longbow, true) => 26,
            (QSkill::MoonThread, Weapon::Crossbow, false) => 35,
            (QSkill::MoonThread, Weapon::Crossbow, true) => 30,
            (QSkill::MoonThread, Weapon::ArcanePistol, false) => 22,
            (QSkill::MoonThread, Weapon::ArcanePistol, true) => 19,
            (QSkill::MoonThread, _, false) => 28,
            (QSkill::MoonThread, _, true) => 24,
            _ => 0,
        }
    }

    fn shot_damage(&self, shot: Shot) -> u8 {
        if shot == Shot::Pierce && self.shot_has_followup(shot) {
            return self.q_card_damage(self.q_wave_damage(false));
        }
        if self.class == FighterClass::Mage {
            return match shot {
                Shot::Normal => self.basic_card_damage(13 + self.normal_bonus()),
                Shot::Pierce => {
                    self.q_card_damage(if self.weapon == Weapon::Orb { 29 } else { 34 })
                }
                Shot::Volley => 0,
            };
        }
        match shot {
            Shot::Normal => self.basic_card_damage(
                (match self.weapon {
                    Weapon::Longbow => 12,
                    Weapon::Crossbow => 17,
                    Weapon::ArcanePistol => 6,
                    _ => 9,
                }) + self.normal_bonus(),
            ),
            Shot::Pierce => self.q_card_damage(match self.weapon {
                Weapon::Longbow => 48,
                Weapon::Crossbow => 54,
                Weapon::ArcanePistol => 34,
                _ => 43,
            }),
            Shot::Volley => self.e_card_damage(self.archer_volley_base()),
        }
    }
    fn archer_volley_base(&self) -> u8 {
        match self.weapon {
            Weapon::Crossbow => 23,
            Weapon::ArcanePistol => 7,
            _ => 14,
        }
    }
    /// Alternative active E occupies the same Technique slot as the
    /// existing passives. Geometry is authoritative at contact and exposed
    /// for the matching real arena marker; it is not a visual-only skin.
    pub fn q_arc(&self) -> f32 {
        match self.q_skill {
            QSkill::Dash => 0.12,
            QSkill::MoonCrescent => 0.82,
            QSkill::GroundSmash => 0.25,
            QSkill::StarCharges | QSkill::MoonThread => -1.01,
        }
    }

    pub fn q_reach(&self) -> f32 {
        self.q_reach_after_timers(0.0)
    }

    /// The arena renders contact after tick, which advances talent timers
    /// before the physical hit. This predicts that exact dynamic reach.
    pub fn q_reach_after_timers(&self, dt: f32) -> f32 {
        let base = match self.q_skill {
            QSkill::Dash => 1.95,
            QSkill::MoonCrescent => 4.8,
            QSkill::GroundSmash => 3.3,
            QSkill::StarCharges | QSkill::MoonThread => self.shot_range_for(Shot::Pierce),
        };
        base + if self.class == FighterClass::Samurai && self.talent_evade_left > dt {
            0.6
        } else {
            0.0
        }
    }

    pub fn heavy_arc(&self) -> f32 {
        match self.technique {
            Technique::LunarCleave => 0.65,
            Technique::ForwardFracture => 0.25,
            _ => -1.01,
        }
    }

    pub fn heavy_targets_area(&self) -> bool {
        (self.class == FighterClass::Mage && self.technique != Technique::VoidNova)
            || self.snare_star()
    }

    pub fn snare_star(&self) -> bool {
        self.class == FighterClass::Archer && self.technique == Technique::SnareStar
    }

    /// Maximum distance from caster to the committed ground center.
    pub fn snare_star_range(&self) -> f32 {
        self.shot_range()
    }

    /// Use the same planar anchor for the actual renderer and diagnostic.
    pub fn snare_star_center(&self, caster: [f32; 2], target: [f32; 2]) -> [f32; 2] {
        let delta = [target[0] - caster[0], target[1] - caster[1]];
        let distance = delta[0].hypot(delta[1]);
        let scale = if distance > self.snare_star_range() {
            self.snare_star_range() / distance
        } else {
            1.0
        };
        [caster[0] + delta[0] * scale, caster[1] + delta[1] * scale]
    }

    pub fn heavy_radius(&self) -> f32 {
        self.heavy_radius_at(self.talent_combo_left)
    }

    /// Visual contact sample uses the same timer decay as the imminent tick.
    pub fn heavy_contact_radius_after_timers(&self, dt: f32) -> f32 {
        self.heavy_radius_at((self.talent_combo_left - dt).max(0.0))
    }

    fn heavy_radius_at(&self, combo_left: f32) -> f32 {
        let radius = match self.weapon {
            _ if self.snare_star() => 1.65,
            Weapon::Storm => 3.8,
            Weapon::Axe => 3.5,
            Weapon::Maul => 4.1,
            Weapon::RuneStaff => 3.2,
            Weapon::Orb => 4.0,
            _ => HEAVY_RADIUS,
        };
        let expanded = self.talents.has(2)
            && (matches!(self.class, FighterClass::Samurai | FighterClass::Mage)
                && combo_left > 0.0
                || self.class == FighterClass::Barbarian && self.rage_surge);
        radius
            + match self.technique {
                Technique::LunarCleave => 1.4,
                Technique::ForwardFracture => 1.35,
                Technique::VoidNova => 0.6,
                _ => 0.0,
            }
            + if self.class == FighterClass::Mage && self.talents.has(15) && combo_left > 0.0 {
                0.9 // replaces the ordinary +0.8 expansion, not additive
            } else if expanded {
                0.8
            } else {
                0.0
            }
            + if self.gear == Gear::Mirror && self.relic_ready {
                0.8
            } else {
                0.0
            }
    }

    pub fn heavy_damage(&self) -> u8 {
        let base = match self.weapon {
            Weapon::Storm => 12,
            Weapon::Axe => 18,
            Weapon::Maul => 16,
            Weapon::RuneStaff => 17,
            Weapon::Orb => 13,
            _ => HEAVY_DAMAGE,
        };
        match self.technique {
            Technique::LunarCleave => base + 8,
            Technique::ForwardFracture => base + 5,
            Technique::VoidNova => base.saturating_sub(4),
            Technique::SnareStar => 32,
            _ => base,
        }
    }

    /// Compute the Heavy base for the actual victim before forge/Oath,
    /// rune/critical scaling and armor; ECHO/Mirror remain inside this base.
    fn heavy_contact_damage(&self, crimson_marked: bool) -> u8 {
        self.e_card_damage(
            self.heavy_damage()
                + if crimson_marked { 8 } else { 0 }
                + if self.rage_surge { 10 } else { 0 },
        )
    }

    fn target_marks(&self) -> TargetMarks {
        TargetMarks {
            crimson_left: self.mark_left,
            archer_left: self.archer_mark_left,
        }
    }

    fn set_target_marks(&mut self, marks: TargetMarks) {
        self.mark_left = marks.crimson_left;
        self.archer_mark_left = marks.archer_left;
    }

    /// The caller must pass the confirmed victim only, after its damage is
    /// computed. Successful X sequencing remains one player-wide transaction.
    /// E consumes an actual hit victim's mark, not a miss or an untouched foe.
    fn confirmed_crimson_contact_on(&mut self, cue: Cue, marks: &mut TargetMarks) {
        match (self.technique, cue) {
            (Technique::CrimsonMark, Cue::Light(n, _)) => {
                if self.combo_hits + 1 == n {
                    self.combo_hits = n;
                    if n == 3 {
                        marks.crimson_left = 6.0;
                    }
                } else {
                    self.combo_hits = 0;
                }
            }
            (Technique::CrimsonMark, Cue::Heavy(_)) => marks.crimson_left = 0.0,
            _ => {}
        }
    }

    fn confirmed_crimson_contact(&mut self, cue: Cue) {
        let mut marks = self.target_marks();
        self.confirmed_crimson_contact_on(cue, &mut marks);
        self.set_target_marks(marks);
    }

    pub fn technique_status(&self) -> String {
        if !self.won && !self.lost {
            match self.gear {
                Gear::Execution => {
                    return if self.relic_ready {
                        "Клеймо заряжено · Q +18".into()
                    } else {
                        format!("Клеймо: {}/3 попаданий", self.relic_hits)
                    }
                }
                Gear::Mirror if self.relic_ready => return "Зеркало заряжено · E +12".into(),
                Gear::Bastion if self.relic_barrier_left > 0.0 => {
                    return format!("Щит бастиона · {:.0} с", self.relic_barrier_left.ceil())
                }
                _ => {}
            }
            if self.riposte_left > 0.0 && self.class == FighterClass::Samurai {
                return format!(
                    "Ответ клинка готов: обычный удар · {:.0} с",
                    self.riposte_left.ceil()
                );
            }
            if self.wind_left > 0.0 {
                return format!("Шаг ветра: Q +10 урона · {:.0} с", self.wind_left.ceil());
            }
            if self.mark_left > 0.0 {
                return format!(
                    "Багровая метка: E +8 урона · {:.0} с",
                    self.mark_left.ceil()
                );
            }
        }
        let guard = self.set_count(SetPiece::Guard);
        let wind = self.set_count(SetPiece::Wind);
        let mut name = self.technique.name().to_owned();
        if guard >= 2 {
            if !name.is_empty() {
                name.push_str(" · ")
            }
            name.push_str(&format!("Страж {guard}/4"));
        }
        if wind >= 2 {
            if !name.is_empty() {
                name.push_str(" · ")
            }
            name.push_str(&format!("Ветер {wind}/4"));
        }
        name
    }

    pub fn restart(&mut self) {
        let hp = self.start_hp;
        let phase = self.practice_phase;
        *self = Self::equipped(self.stalker, self.gear)
            .with_elite_guard(self.elite)
            .with_boss(self.boss)
            .with_shield(self.shield)
            .with_mage(self.mage)
            .with_chapter2(self.chapter2, self.queen)
            .with_mini(self.mini)
            .with_cycle(self.cycle)
            .with_class(self.class)
            .with_technique(self.technique)
            .with_q_skill(self.q_skill)
            .with_equipment(self.weapon, self.armor)
            .with_kit(self.kit)
            .with_cards(self.cards)
            .with_boss_relic(self.boss_relic)
            .with_rune(self.rune)
            .with_talents(self.talents)
            .with_forge(
                &self.forge_weapon.to_string(),
                &self.forge_armor.to_string(),
            )
            .with_practice_phase(&phase.to_string());
        self.start_hp = hp;
        self.player_hp = hp;
    }

    fn typed_damage(&self, damage: u8, kind: DamageKind) -> u8 {
        let physical = matches!(kind, DamageKind::Physical);
        let factor = if self.talents.has(6) {
            match (physical, self.talents.has(7)) {
                (true, false) => 80,
                (true, true) => 65,
                (false, false) => 125,
                (false, true) => 145,
            }
        } else if self.talents.has(8) {
            match (physical, self.talents.has(9)) {
                (false, false) => 80,
                (false, true) => 65,
                (true, false) => 125,
                (true, true) => 145,
            }
        } else {
            100
        };
        ((u16::from(damage) * factor / 100).clamp(1, 255)) as u8
    }

    /// Advance the same animation/contact/telegraph clock faster, not damage
    /// independently of the visible swing. Keep meteor warning time intact.
    pub fn enemy_action_rate(&self) -> f32 {
        if !(self.mini || self.boss) {
            return 1.0;
        }
        let rate = match self.boss_phase {
            1 => 1.20,
            2 => 1.30,
            _ => 1.40,
        };
        match self.target.pose {
            Move::AreaWindup
                if self.bastion_anchor.is_some() || self.is_king() && self.boss_phase == 1 =>
            {
                1.0
            }
            Move::Cleave if self.executioner() => match self.boss_phase {
                1 => 1.0,
                2 => 0.92,
                _ => 1.08,
            },
            Move::Windup | Move::AreaWindup | Move::Cleave | Move::Lunge | Move::CloseSlash(_) => {
                rate
            }
            // The Ash Eater's second seal starts at a newly locked position.
            // Its full readable reaction window is preserved even in phase III;
            // the first seal and Nova still gain their existing phase tempo.
            Move::EchoCast if self.mini && self.mage => 1.0,
            Move::Cast | Move::Nova | Move::EchoCast => 1.0 + (rate - 1.0) * 0.5,
            // Recovery is the counter window; meteors have deliberately slow warnings.
            _ => 1.0,
        }
    }

    pub fn boss_open(&self) -> bool {
        matches!(self.target.pose, Move::Open | Move::Countered)
    }

    /// Melee must finish the evasive movement, close distance, then land a
    /// contact after actually avoiding a committed boss attack. Ranged can
    /// already attack from the dodge endpoint. Ordinary openings remain short,
    /// including when the boss landed its hit or changed phase.
    fn melee_boss(&self) -> bool {
        (self.boss || self.mini)
            && matches!(self.class, FighterClass::Samurai | FighterClass::Barbarian)
    }

    pub fn melee_recovery_remaining(&self) -> Option<f32> {
        (self.target.pose == Move::Open
            && self.target_missed
            && self.melee_boss()
            && !self.king_core
            && self.queen_alignment != 16
            && !self.bastion_stuck)
            .then(|| (self.target_action_duration() - self.target.elapsed).max(0.0))
    }

    /// Only a genuinely interrupted, not-yet-landed Ash seal earns this
    /// longer Countered window. No extra serialized state or dodge label.
    pub fn ash_interrupt_remaining(&self) -> Option<f32> {
        (self.mini && self.mage && self.target.pose == Move::Countered)
            .then(|| (self.target_action_duration() - self.target.elapsed).max(0.0))
    }

    /// Pilot for Bone Executioner and Grave Warden; ordinary enemies,
    /// other boss identities and the group sentinel retain existing rules.
    pub fn posture_enabled(&self) -> bool {
        self.executioner() || self.mini && self.elite && !self.chapter2
    }
    /// One directional leading contact can exploit a real Bone recovery.
    /// A stance-finisher or phase-transition Open is NOT an armed recovery.
    pub fn bone_weakpoint_available(&self) -> bool {
        self.executioner()
            && self.target.pose == Move::Open
            && self.posture.bone_weakpoint == 1
            && !self.won
            && !self.lost
    }
    pub fn bone_weakpoint_remaining(&self) -> Option<f32> {
        self.bone_weakpoint_available()
            .then(|| (self.target_action_duration() - self.target.elapsed).max(0.0))
    }
    pub fn bone_weakpoint_spent(&self) -> bool {
        self.executioner()
            && self.target.pose == Move::Open
            && self.posture.bone_weakpoint == 2
            && !self.won
            && !self.lost
    }
    fn bone_weakpoint_contact(
        &self,
        cue: Cue,
        incoming: Option<(Shot, f32)>,
        followup: bool,
    ) -> bool {
        if !self.bone_weakpoint_available() || followup {
            return false;
        }
        let bearing = match (cue, incoming) {
            (Cue::Light(..) | Cue::Dash(_), None) => self.target_bearing,
            (
                Cue::Arrow(Shot::Normal | Shot::Pierce, _),
                Some((Shot::Normal | Shot::Pierce, bearing)),
            ) => bearing,
            _ => return false,
        };
        bearing <= BONE_WEAK_BEARING
    }
    pub fn posture_value(&self) -> u8 {
        self.posture.strain
    }
    pub fn posture_broken(&self) -> bool {
        self.posture.strain == 100 && self.target.pose == Move::Countered
    }
    pub fn posture_remaining(&self) -> Option<f32> {
        self.posture_broken()
            .then(|| (2.4 - self.target.elapsed).max(0.0))
    }
    fn posture_skill(cue: Cue) -> bool {
        matches!(
            cue,
            Cue::Dash(_) | Cue::Heavy(_) | Cue::Arrow(Shot::Pierce | Shot::Volley, _)
        )
    }
    fn tick_posture(&mut self, dt: f32) {
        if self.posture.strain == 0 || self.posture_broken() {
            return;
        }
        self.posture.rest = (self.posture.rest - dt).max(0.0);
        if self.posture.rest == 0.0 {
            self.posture.strain = self.posture.strain.saturating_sub(3);
            if self.posture.strain > 0 {
                self.posture.rest = 0.30;
            }
        }
    }
    fn earn_posture(&mut self, gain: u8) -> bool {
        if !self.posture_enabled() || gain == 0 || self.won || self.lost || self.posture_broken() {
            return false;
        }
        self.posture.strain = self.posture.strain.saturating_add(gain).min(100);
        self.posture.rest = 4.0;
        if self.posture.strain == 100 {
            self.posture.rest = 0.0;
            self.target = Action::new(Move::Countered);
            self.target_wait = 0.40;
            self.target_missed = false;
            return true;
        }
        false
    }

    fn target_action_duration(&self) -> f32 {
        if self.posture_broken() {
            return 2.4;
        }
        if self.mini
            && (self.mage || self.elite && !self.chapter2)
            && self.target.pose == Move::Countered
        {
            return 1.8;
        }
        if self.target.pose == Move::Open {
            if self.king_core {
                return KING_CORE_WINDOW;
            }
            if self.queen_alignment_remaining().is_some() {
                return QUEEN_ALIGNMENT_WINDOW;
            }
            if self.bastion_stuck {
                return 2.8;
            }
            if self.target_missed && self.melee_boss() {
                return 1.8;
            }
        }
        self.target.duration()
    }

    pub fn boss_armor_percent(&self) -> u16 {
        match self.class {
            FighterClass::Samurai => 45,
            FighterClass::Barbarian => 30,
            FighterClass::Archer => 35,
            FighterClass::Mage => 100,
        }
    }

    pub fn boss_open_percent(&self) -> u16 {
        if self.is_king() && self.king_core {
            150
        } else if self.class == FighterClass::Barbarian {
            110
        } else if self.is_king() {
            115
        } else {
            125
        }
    }

    fn armored_damage(&self, damage: u8) -> u8 {
        self.armored_contact_damage(damage, Cue::Ready)
    }

    fn target_armor_context(&self) -> TargetArmorContext {
        if !(self.mini || self.boss) {
            return TargetArmorContext::ordinary();
        }
        TargetArmorContext {
            armored: true,
            open_percent: self.boss_open().then(|| self.boss_open_percent()),
            guard_or_cast: self.target.pose == Move::Guard || self.target.pose.is_cast(),
        }
    }

    fn armored_contact_damage(&self, damage: u8, cue: Cue) -> u8 {
        self.armored_contact_damage_for(damage, cue, self.target_armor_context())
    }

    /// The target context is explicit. Only class and the player's shared
    /// pending counter are consulted; the caller must consume that counter
    /// after all real qualified contact damage is resolved.
    fn armored_contact_damage_for(&self, damage: u8, cue: Cue, context: TargetArmorContext) -> u8 {
        if !context.armored || damage == 0 {
            return damage;
        }
        let factor = if let Some(percent) = context.open_percent {
            percent
        } else if self.class == FighterClass::Barbarian
            && self.riposte_left > 0.0
            && matches!(cue, Cue::Dash(_) | Cue::Heavy(_))
        {
            100
        } else if self.class == FighterClass::Archer {
            match cue {
                Cue::Arrow(Shot::Pierce, _) if context.guard_or_cast => 65,
                Cue::Arrow(Shot::Pierce, _) => 45,
                Cue::Arrow(Shot::Volley, _) => 42,
                Cue::Heavy(_) if self.snare_star() => 42,
                _ => self.boss_armor_percent(),
            }
        } else {
            self.boss_armor_percent()
        };
        (u16::from(damage) * factor / 100).clamp(1, 255) as u8
    }

    /// The forge modifies only a leading confirmed contact, before target
    /// stance. Followup volley waves deliberately do not use this.
    fn forged_leading_damage(&self, damage: u8) -> u8 {
        damage.saturating_add(2 * self.forge_weapon)
    }

    /// Oath scales only a confirmed leading contact, after forge and before
    /// target rune, shared critical and armor. Caller supplies actual stance.
    fn oath_contact_damage(&self, damage: u8, open: bool) -> u8 {
        if self.gear != Gear::Oath {
            damage
        } else if open {
            damage + damage / 2
        } else {
            (damage * 4 / 5).max(1)
        }
    }

    /// Consume one player's critical opportunity for a confirmed leading
    /// contact. An absent talent is distinct from a scaling multiplier:
    /// even a zero base damage must remain zero in the no-talent case.
    fn take_critical_multiplier(&mut self, cue: Cue) -> Option<u16> {
        if !self.talents.has(10) {
            return None;
        }
        let upgraded = self.talents.has(11);
        let period = if upgraded { 3 } else { 4 };
        self.crit_hits += 1;
        let multiplier = if self.crit_hits >= period {
            self.crit_hits = 0;
            self.crit_flash = 0.85;
            if upgraded
                && matches!(
                    cue,
                    Cue::Dash(_) | Cue::Heavy(_) | Cue::Arrow(Shot::Pierce | Shot::Volley, _)
                )
            {
                200
            } else {
                175
            }
        } else if upgraded {
            80
        } else {
            90
        };
        Some(multiplier)
    }

    /// Apply a previously captured critical result without advancing its
    /// opportunity again. Target-specific damage still precedes this stage.
    fn scale_critical_damage(damage: u8, multiplier: Option<u16>) -> u8 {
        multiplier.map_or(damage, |m| {
            ((u16::from(damage) * m / 100).clamp(1, 255)) as u8
        })
    }

    fn talent_critical(&mut self, damage: u8, cue: Cue) -> u8 {
        Self::scale_critical_damage(damage, self.take_critical_multiplier(cue))
    }

    pub fn ultimate_radius(&self, index: usize) -> f32 {
        let base = if self.class == FighterClass::Mage && index == 0 {
            1.55
        } else {
            self.class.ultimate_range()
        };
        if !self.talents.has(12) {
            return base;
        }
        let first = match self.class {
            FighterClass::Samurai => 0.65,
            FighterClass::Barbarian => 1.0,
            FighterClass::Archer => 0.85,
            FighterClass::Mage => 0.9,
        };
        let second = if self.talents.has(13) {
            match self.class {
                FighterClass::Barbarian => 1.25,
                FighterClass::Archer if index == 3 => 1.4,
                FighterClass::Mage if index == 0 => 1.4,
                _ => 0.0,
            }
        } else {
            0.0
        };
        base + first + second
    }

    fn talent_guard(&mut self) {
        if self.talents.has(0) && self.class != FighterClass::Archer {
            self.player.talent_recover = true;
            self.player.contact_done = true;
            if self.talents.has(1) {
                self.talent_guard_left = 3.0;
            }
        }
    }

    fn talent_dodge(&mut self) {
        if !self.talents.has(5) {
            return;
        }
        match self.class {
            FighterClass::Samurai | FighterClass::Archer => self.talent_evade_left = 3.0,
            FighterClass::Barbarian => self.rage = (self.rage + 25).min(100),
            FighterClass::Mage => self.mana = (self.mana + 18.0).min(100.0),
        }
    }

    pub fn mana_cost_q(&self) -> f32 {
        let base = if self.class == FighterClass::Mage && self.talent_guard_left > 0.0 {
            10.0
        } else {
            30.0
        };
        base + if self.q_skill == QSkill::StarCharges {
            14.0
        } else {
            0.0
        } + if self.class == FighterClass::Mage && self.talents.has(14) {
            10.0
        } else {
            0.0
        }
    }

    pub fn mana_cost_ward(&self) -> f32 {
        if self.class != FighterClass::Mage {
            return 20.0;
        }
        if self.talents.has(14) {
            10.0
        } else if self.talents.has(15) {
            30.0
        } else {
            20.0
        }
    }

    pub fn mana_cost_e(&self) -> f32 {
        let discounted = self.class == FighterClass::Mage
            && self.talents.has(15)
            && self.talent_combo_left > 0.0;
        match (self.technique, discounted) {
            (Technique::VoidNova, true) => 22.0,
            (Technique::VoidNova, false) => 32.0,
            (_, true) => 30.0,
            (_, false) => 42.0,
        }
    }

    fn talent_hit(&mut self, cue: Cue) {
        let q = matches!(cue, Cue::Dash(_) | Cue::Arrow(Shot::Pierce, _));
        let e = matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Volley, _));
        match self.class {
            FighterClass::Samurai => {
                if q && self.talent_guard_left > 0.0 {
                    self.talent_guard_left = 0.0;
                    self.heavy_left = (self.heavy_left - 2.5).max(0.0);
                }
                if q && self.talents.has(2) {
                    self.talent_combo_left = 4.0;
                }
                if q {
                    self.talent_evade_left = 0.0;
                }
                if e && self.talent_combo_left > 0.0 {
                    self.talent_combo_left = 0.0;
                    if self.talents.has(3) {
                        self.dash_left = (self.dash_left - 2.5).max(0.0);
                    }
                }
            }
            FighterClass::Barbarian => {
                if q {
                    self.talent_combo_left = 0.0;
                }
                if e && self.rage_surge && self.talents.has(3) {
                    self.talent_combo_left = 4.0;
                }
            }
            FighterClass::Mage => {
                if q && (self.talents.has(2) || self.talents.has(15)) {
                    self.talent_combo_left = 4.0;
                }
                if e && self.talent_combo_left > 0.0 {
                    self.talent_combo_left = 0.0;
                    if self.talents.has(3) {
                        self.mana = (self.mana + 20.0).min(100.0);
                    }
                }
            }
            _ => {}
        }
    }
    pub fn talent_status(&self) -> &'static str {
        if self.crit_flash > 0.0 {
            return "КРИТИЧЕСКИЙ УДАР";
        }
        if self.talent_evade_left > 0.0 {
            return if self.class == FighterClass::Archer {
                "Тетива заряжена"
            } else {
                "Скользящий клинок"
            };
        }
        if self.talent_combo_left > 0.0 {
            return if self.class == FighterClass::Barbarian {
                "Пробой щита Q"
            } else if self.class == FighterClass::Mage && self.talents.has(15) {
                "Печать разлома: E 30 маны"
            } else {
                "Расширенное E"
            };
        }
        if self.talent_guard_left > 0.0 {
            return match self.class {
                FighterClass::Samurai => "Ответ клинка Q",
                FighterClass::Barbarian => "Раскол: 45 ярости",
                FighterClass::Mage if self.talents.has(14) => "Копьё: 20 маны",
                FighterClass::Mage => "Копьё: 10 маны",
                _ => "",
            };
        }
        ""
    }

    fn link_ready(&self, link: Link) -> bool {
        match link {
            Link::Light => true,
            Link::Backstep => self.class == FighterClass::Archer && self.parry_left <= 0.0,
            Link::Q => {
                self.dash_left <= 0.0
                    && (self.class != FighterClass::Mage || self.mana >= self.mana_cost_q())
            }
            Link::E => {
                self.heavy_left <= 0.0
                    && (self.class != FighterClass::Mage || self.mana >= self.mana_cost_e())
            }
        }
    }

    fn archer_combo_hit(&mut self, cue: Cue, linked: bool) -> u8 {
        let mut marks = self.target_marks();
        let bonus = self.archer_combo_hit_on(cue, linked, &mut marks);
        self.set_target_marks(marks);
        bonus
    }

    /// One actual leading projectile contact with its chosen victim.
    /// Focus and Bastion counter are shared; only the struck victim's mark
    /// is placed/consumed. A consumed wave cannot enter this twice, and
    /// followup volley waves never enter (even if they hit a different victim).
    fn archer_combo_hit_on(&mut self, cue: Cue, linked: bool, marks: &mut TargetMarks) -> u8 {
        if self.class != FighterClass::Archer {
            return 0;
        }
        // A genuine well-timed backstep earns a single enhanced volley, not a buff on C press.
        let snare = self.snare_star() && matches!(cue, Cue::Heavy(_));
        if (matches!(cue, Cue::Arrow(Shot::Volley, _)) || snare) && self.bastion_counter_left > 0.0
        {
            self.bastion_counter_left = 0.0;
            return 22;
        }
        match cue {
            Cue::Arrow(Shot::Normal, _) => {
                self.archer_focus_hits = (self.archer_focus_hits + 1).min(2);
                self.archer_focus_left = 3.0;
                0
            }
            Cue::Arrow(Shot::Pierce, _)
                if linked || self.talents.has(0) && self.archer_focus_hits >= 2 =>
            {
                let bonus = if self.archer_focus_hits >= 2 { 14 } else { 0 };
                self.archer_focus_hits = 0;
                self.archer_focus_left = 0.0;
                marks.archer_left = 4.0;
                bonus
            }
            Cue::Arrow(Shot::Volley, _) | Cue::Heavy(_)
                if (matches!(cue, Cue::Arrow(Shot::Volley, _)) || snare)
                    && marks.archer_left > 0.0
                    && (linked || self.talents.has(1)) =>
            {
                marks.archer_left = 0.0;
                if self.talents.has(1) {
                    self.dash_left = (self.dash_left - 2.0).max(0.0);
                }
                if self.talents.has(14) {
                    self.dash_left = (self.dash_left - 2.5).max(0.0);
                }
                18
            }
            _ => 0,
        }
    }

    pub fn telekinetic_guard(&self) -> bool {
        self.class == FighterClass::Archer
            && self.mage
            && self.mini
            && self.target.pose == Move::Cast
            && (0.18..0.80).contains(&self.target.elapsed)
    }

    pub fn reflects_arrow(&self, shot: Shot, bearing: f32) -> bool {
        self.class == FighterClass::Archer
            && self.mini
            && shot != Shot::Pierce
            && (self.telekinetic_guard()
                || (self.shield && self.target.pose == Move::Guard && bearing >= 0.25))
    }

    pub fn precise_backstep(&self) -> bool {
        self.class == FighterClass::Archer
            && self.player.pose == Move::Backstep
            && (0.10..=0.25).contains(&self.player.elapsed)
    }

    fn archer_defensive_gear(&mut self) {
        if self.class != FighterClass::Archer {
            return;
        }
        if self.armor == Armor::Guard {
            self.stamina = (self.stamina + 16.0).min(100.0);
        }
        if self.set_count(SetPiece::Guard) == 4 {
            self.stamina = (self.stamina + 12.0).min(100.0);
        }
    }

    /// Full rewards for a real incoming contact avoided by a legal
    /// i-frame/backstep. Geometric misses, reflected projectiles, rot pools
    /// and the special Bastion escape keep their existing separate subsets.
    /// Caller consumes the enemy's contact token before calling once.
    fn apply_confirmed_evade(&mut self) {
        if self.talents.has(15) {
            match self.class {
                FighterClass::Samurai => {
                    self.dash_left = (self.dash_left - 1.5).max(0.0);
                    self.heavy_left = (self.heavy_left - 1.5).max(0.0);
                }
                FighterClass::Barbarian => self.rage = (self.rage + 35).min(100),
                _ => {}
            }
        }
        if self.gear == Gear::Mirror {
            self.relic_ready = true;
        }
        if self.technique == Technique::WindStep {
            self.wind_left = 4.0;
            self.dash_left = (self.dash_left - 2.0).max(0.0);
        }
        if self.cards.has(Cards::BREATH) {
            self.stamina = (self.stamina + 14.0).min(100.0);
        }
        if self.set_count(SetPiece::Wind) == 4 {
            self.heavy_left = (self.heavy_left - 2.5).max(0.0);
        }
        self.archer_defensive_gear();
        self.boss_defense();
        self.talent_dodge();
    }

    /// One actual, frontal, correctly timed sword parry. Geometry and
    /// target recovery belong to the caller; only player rewards live here.
    fn apply_confirmed_samurai_parry(&mut self, boss_like: bool) {
        if self.talents.has(14) {
            self.dash_left = (self.dash_left - 2.0).max(0.0);
            self.heavy_left = (self.heavy_left - 2.0).max(0.0);
        }
        if self.technique == Technique::Riposte {
            self.riposte_left = 3.0;
        }
        if self.armor == Armor::Guard {
            self.stamina = (self.stamina + 16.0).min(100.0);
        }
        self.boss_defense_for(boss_like);
        self.talent_guard();
    }

    /// Resolve a real barbarian direct block after the caller calculates the
    /// attacker's base damage, NG scaling and player's direct armor reduction.
    /// No target state or attack-token logic is accessed here.
    fn resolve_confirmed_barbarian_block(&mut self, direct: u8, boss_like: bool) -> Cue {
        let chip = if self.talents.has(14) {
            20
        } else if self.talents.has(15) {
            50
        } else {
            35
        };
        let damage = ((u16::from(direct) * chip / 100) as u8).max(1);
        let damage = self.absorb_relic(self.typed_damage(damage, DamageKind::Physical));
        self.talent_guard();
        self.boss_defense_for(boss_like);
        self.player_hp = self.player_hp.saturating_sub(damage);
        self.rage = (self.rage
            + if self.technique == Technique::Berserk {
                40
            } else {
                25
            })
        .min(100);
        if self.armor == Armor::Guard {
            self.stamina = (self.stamina + 16.0).min(100.0);
        }
        if self.set_count(SetPiece::Guard) == 4 {
            self.stamina = (self.stamina + 12.0).min(100.0);
        }
        self.lost = self.player_hp == 0;
        if self.lost {
            self.player = Action::new(Move::Down);
            Cue::Loss
        } else {
            Cue::Block(damage)
        }
    }

    /// One actual ordinary incoming hit, after the caller calculates the
    /// attacker's base and direct armor reduction. Ward effects precede
    /// typed damage here; meteor/ground/reflection keep separate ordering.
    /// The direct and boss_like flags describe the actual attacker/contact.
    fn resolve_confirmed_incoming(
        &mut self,
        damage: u8,
        kind: DamageKind,
        direct: bool,
        ward: bool,
        boss_like: bool,
    ) -> Cue {
        let damage = if ward { (damage / 2).max(1) } else { damage };
        if ward {
            self.talent_guard();
            self.boss_defense_for(boss_like);
        }
        let damage = self.absorb_relic(self.typed_damage(damage, kind));
        if direct && self.set_count(SetPiece::Guard) == 4 {
            self.stamina = (self.stamina + 12.0).min(100.0);
        }
        self.player_hp = self.player_hp.saturating_sub(damage);
        if self.class == FighterClass::Barbarian {
            self.rage = (self.rage + 10).min(100);
        }
        if !ward || self.player_hp == 0 {
            self.player = Action::new(if self.player_hp == 0 {
                Move::Down
            } else {
                Move::Hit
            });
        }
        self.buffered = false;
        self.break_flow();
        self.archer_focus_hits = 0;
        self.lost = self.player_hp == 0;
        if self.lost {
            Cue::Loss
        } else if ward {
            Cue::Block(damage)
        } else {
            Cue::Hurt(damage)
        }
    }

    pub fn reflected_impact(&mut self) -> Option<Cue> {
        if self.won || self.lost {
            return None;
        }
        let cue = if self.precise_backstep()
            || self.player.pose == Move::Dodge
                && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.elapsed)
        {
            if self.gear == Gear::Mirror {
                self.relic_ready = true;
            }
            if self.cards.has(Cards::BREATH) {
                self.stamina = (self.stamina + 14.0).min(100.0);
            }
            self.archer_defensive_gear();
            self.boss_defense();
            self.talent_dodge();
            self.chain_defense(FighterClass::Archer);
            Cue::DodgeAvoided
        } else {
            self.chain_reset_progress();
            let damage = self.typed_damage(
                (12 + 2 * self.cycle)
                    .saturating_sub(self.direct_reduction())
                    .max(1),
                DamageKind::Physical,
            );
            let damage = self.absorb_relic(damage);
            self.player_hp = self.player_hp.saturating_sub(damage);
            self.lost = self.player_hp == 0;
            self.player = Action::new(if self.lost { Move::Down } else { Move::Hit });
            self.buffered = false;
            self.break_flow();
            self.archer_focus_hits = 0;
            if self.lost {
                Cue::Loss
            } else {
                Cue::Hurt(damage)
            }
        };
        if self.lost {
            self.class_chain = ClassChain::default();
        }
        self.signal(cue);
        Some(cue)
    }

    pub fn archer_status(&self) -> String {
        if self.class != FighterClass::Archer || self.won || self.lost {
            return String::new();
        }
        if self.reflection_left > 0.0 {
            return if self.reflection_magic {
                "Телекинез! Вернувшаяся стрела — уйди в сторону".into()
            } else {
                "Отражённая стрела! Уйди в сторону".into()
            };
        }
        if self.telekinetic_guard() {
            return "Телекинез · Q прерывает заклинание".into();
        }
        if self.mage && self.mini && self.target.pose == Move::Cast && self.target.elapsed < 0.18 {
            return "Маг готовит телекинез · не выпускай X/E".into();
        }
        if self.bastion_counter_left > 0.0 {
            return format!("Контратака · E +22 · {:.1} с", self.bastion_counter_left);
        }
        if self.archer_mark_left > 0.0 {
            return format!("Метка · {:.0} с · E +18", self.archer_mark_left.ceil());
        }
        if self.archer_focus_hits > 0 {
            return format!("Темп {}/2 · связка Q +14", self.archer_focus_hits);
        }
        String::new()
    }

    pub fn class_chain_enabled(&self) -> bool {
        self.mini || self.boss
    }

    fn chain_reset_progress(&mut self) {
        self.class_chain.step = 0;
        self.class_chain.left = 0.0;
    }

    // Only the confirmed defense branches call this; input C/Space never does.
    fn chain_defense(&mut self, class: FighterClass) {
        if self.class_chain_enabled() && self.class == class && !self.won && !self.lost {
            self.class_chain.step = 1;
            self.class_chain.left = 4.0;
        }
    }

    /// The caller invokes this once for a confirmed leading attack contact.
    /// No damage or cooldown alteration. Return only Samurai's bonus posture,
    /// accumulated through the usual phase-safe target transaction.
    fn chain_contact(&mut self, cue: Cue) -> u8 {
        if !self.class_chain_enabled() {
            return 0;
        }
        let step = self.class_chain.step;
        let next = match (self.class, step, cue) {
            (FighterClass::Samurai, _, Cue::Light(1, _)) => 1,
            (FighterClass::Samurai, 1, Cue::Light(2, _)) => 2,
            (FighterClass::Samurai, 2, Cue::Heavy(_)) => 3,
            (FighterClass::Barbarian, 1, Cue::Dash(_)) => 2,
            (FighterClass::Barbarian, 2, Cue::Heavy(_)) => 3,
            (FighterClass::Archer, 1, Cue::Arrow(Shot::Normal, _)) => 2,
            (FighterClass::Archer, 2, Cue::Arrow(Shot::Pierce, _)) => 3,
            (FighterClass::Mage, 1, Cue::Arrow(Shot::Normal, _)) => 2,
            (FighterClass::Mage, 2, Cue::Heavy(_)) => 3,
            _ => 0,
        };
        if next == 3 {
            self.chain_reset_progress();
            self.class_chain.flash = 2.0;
            match self.class {
                FighterClass::Samurai if self.posture_enabled() && !self.posture_broken() => 12,
                FighterClass::Mage => {
                    self.mana = (self.mana + 10.0).min(100.0);
                    0
                }
                _ => {
                    self.stamina = (self.stamina + 10.0).min(100.0);
                    0
                }
            }
        } else if next > 0 {
            self.class_chain.step = next;
            self.class_chain.left = 4.0;
            0
        } else {
            self.chain_reset_progress();
            0
        }
    }

    pub fn class_chain_status(&self) -> String {
        if !self.class_chain_enabled() || self.won || self.lost {
            return String::new();
        }
        if self.class_chain.flash > 0.0 && self.class_chain.step == 0 {
            return match self.class {
                FighterClass::Samurai if self.posture_enabled() => "Связка клинка завершена",
                FighterClass::Mage => "Связка печатей завершена",
                _ => "Связка завершена",
            }
            .into();
        }
        let hint = match (self.class, self.class_chain.step) {
            (FighterClass::Samurai, 1) => "Попади вторым X",
            (FighterClass::Samurai, 2) => "Попади E",
            (FighterClass::Barbarian, 1) => "Попади Q",
            (FighterClass::Barbarian, 2) => "Попади E",
            (FighterClass::Archer, 1) => "Попади X",
            (FighterClass::Archer, 2) => "Попади Q",
            (FighterClass::Mage, 1) => "Попади X",
            (FighterClass::Mage, 2) => "Попади E",
            _ => return String::new(),
        };
        format!("Связка: {} · {:.0} с", hint, self.class_chain.left.ceil())
    }

    pub fn flow_status(&self) -> String {
        if self.won || self.lost {
            return String::new();
        }
        if let Some(link) = self.queued_link {
            return format!(
                "Связка: {} в очереди",
                match link {
                    Link::Light => "удар",
                    Link::Q => "Q",
                    Link::E => "E",
                    Link::Backstep => "отскок",
                }
            );
        }
        if self.flow_left > 0.0 && self.flow_count > 0 {
            return format!("Цепь приёмов ×{}", self.flow_count + 1);
        }
        String::new()
    }

    fn break_flow(&mut self) {
        self.queued_link = None;
        self.flow_count = 0;
        self.flow_left = 0.0;
    }

    fn begin_action(&mut self, pose: Move, linked: bool) {
        let previous = self.player.pose;
        if pose == Move::Backstep {
            self.backstep_origin = self.player_location;
        }
        self.player = Action::new(pose);
        self.player.linked = linked;
        if matches!(pose, Move::Dash | Move::Shoot(Shot::Pierce)) {
            self.player.q_skill = self.q_skill;
        }
        self.player.archery = self.class == FighterClass::Archer;
        if self.player.archery && matches!(pose, Move::Shoot(_)) {
            self.player.heavy_draw = self.weapon == Weapon::Longbow;
            self.player.ranged_cadence = RangedCadence::for_weapon(self.weapon);
            if linked && previous == Move::Backstep {
                self.player.arrow_fan = match pose {
                    Move::Shoot(Shot::Normal) if self.talents.has(2) => 3,
                    Move::Shoot(Shot::Volley) if self.talents.has(3) => 5,
                    _ => 0,
                };
            }
            if pose == Move::Shoot(Shot::Volley) && self.gear == Gear::Mirror && self.relic_ready {
                self.player.arrow_fan = 5;
            }
            if self.talent_evade_left > 0.0 || self.talents.has(15) {
                self.player.quick_draw = true;
                self.talent_evade_left = 0.0;
            }
        }
        if linked {
            self.buffered = false;
            self.flow_count = self.flow_count.saturating_add(1).min(9);
            self.flow_left = 1.5;
        } else {
            self.break_flow();
        }
    }

    pub fn input(&mut self, mut keys: Keys) {
        if self.won || self.lost {
            return;
        }
        if keys.dodge && self.dodge_left <= 0.0 && self.player.can_dodge() {
            if self.stamina < self.dodge_cost() {
                self.signal(Cue::NoStamina);
                return;
            }
            self.ultimate_requested = false;
            self.stamina -= self.dodge_cost();
            self.dodge_left = DODGE_RECHARGE;
            self.stamina_delay = 0.72;
            self.knight_read.pending = self.knight_roll_candidate();
            self.player = Action::new(Move::Dodge);
            self.rage_surge = false;
            self.player.talent_recover = self.talents.has(4);
            self.break_flow();
            self.buffered = false;
            self.signal(Cue::Dodge);
            return;
        }
        // A timely defensive input owns priority over a normal attack or held X.
        // Unlike a free cancel into damage, the discarded attack keeps its spent
        // cooldown, mana or rage. Melee emergency C costs 12 stamina; mage pays
        // the existing ward mana cost; Eirin's approved defense is unchanged.
        if keys.parry && self.parry_left <= 0.0 && self.player.can_defensive_cancel() {
            match self.class {
                FighterClass::Samurai | FighterClass::Barbarian => {
                    const CANCEL_STAMINA: f32 = 12.0;
                    if self.stamina < CANCEL_STAMINA {
                        self.signal(Cue::NoStamina);
                        return;
                    }
                    self.stamina -= CANCEL_STAMINA;
                    self.stamina_delay = self.stamina_delay.max(0.35);
                    self.ultimate_requested = false;
                    self.begin_action(Move::Parry, false);
                    self.parry_left = self.defense_recharge();
                }
                FighterClass::Mage => {
                    let cost = self.mana_cost_ward();
                    if self.mana < cost {
                        self.signal(Cue::NoMana);
                        return;
                    }
                    self.mana -= cost;
                    self.ultimate_requested = false;
                    self.begin_action(Move::Parry, false);
                    self.parry_left = self.defense_recharge();
                }
                FighterClass::Archer => {
                    self.ultimate_requested = false;
                    self.begin_action(Move::Backstep, false);
                    self.parry_left = self.defense_recharge();
                }
            }
            self.rage_surge = false;
            self.buffered = false;
            return;
        }
        if self.ultimate_requested {
            return;
        }
        if keys.light && matches!(self.player.pose, Move::Light(1 | 2)) {
            self.buffered = true;
        }
        let mut linked = false;
        if !self.player.free() {
            let requested = if keys.parry && self.class == FighterClass::Archer {
                Some(Link::Backstep)
            } else if keys.heavy {
                Some(Link::E)
            } else if keys.dash {
                Some(Link::Q)
            } else if keys.light {
                Some(Link::Light)
            } else {
                None
            };
            if let Some(link) = requested.filter(|&l| self.player.can_link(l) && self.link_ready(l))
            {
                if self.queued_link.is_none()
                    || self.class == FighterClass::Archer
                        && self.queued_link == Some(Link::Light)
                        && link != Link::Light
                {
                    self.queued_link = Some(link);
                }
            }
            if let Some(link) = self.queued_link {
                if self
                    .player
                    .link_contact()
                    .is_some_and(|(_, contact, follow)| {
                        (self.player.contact_done
                            || matches!(self.player.pose, Move::Backstep | Move::Dodge))
                            && self.player.elapsed >= contact + follow
                    })
                    && self.link_ready(link)
                {
                    self.queued_link = None;
                    keys = link.keys();
                    linked = true;
                }
            }
            if !linked {
                return;
            }
        }
        if self.class == FighterClass::Mage {
            let (action, cost) = if keys.heavy && self.heavy_left <= 0.0 {
                (Move::Heavy, self.mana_cost_e())
            } else if keys.parry && self.parry_left <= 0.0 {
                (Move::Parry, self.mana_cost_ward())
            } else if keys.dash && self.dash_left <= 0.0 {
                (Move::Shoot(Shot::Pierce), self.mana_cost_q())
            } else if keys.light {
                (Move::Shoot(Shot::Normal), 0.0)
            } else {
                return;
            };
            if self.mana < cost {
                self.signal(Cue::NoMana);
                return;
            }
            self.mana -= cost;
            if action == Move::Shoot(Shot::Pierce) {
                self.talent_guard_left = 0.0;
            }
            self.begin_action(action, linked);
            match action {
                Move::Heavy => self.heavy_left = if self.gear == Gear::Ash { 6.5 } else { 9.0 },
                Move::Parry => self.parry_left = self.defense_recharge(),
                Move::Shoot(Shot::Pierce) => {
                    let base = if self.q_skill == QSkill::StarCharges {
                        9.0
                    } else {
                        7.0
                    };
                    self.dash_left =
                        self.q_card_cooldown(base + if self.gear == Gear::Ash { 1.5 } else { 0.0 });
                }
                _ => {}
            }
            return;
        }
        if self.class == FighterClass::Archer {
            if keys.heavy && self.heavy_left <= 0.0 {
                let snare = self.snare_star();
                self.begin_action(
                    if snare {
                        Move::Heavy
                    } else {
                        Move::Shoot(Shot::Volley)
                    },
                    linked,
                );
                let base = match self.weapon {
                    _ if snare => 9.0,
                    Weapon::Crossbow => 10.0,
                    Weapon::ArcanePistol => 6.5,
                    _ => 8.0,
                };
                self.heavy_left = base - if self.gear == Gear::Ash { 1.5 } else { 0.0 };
            } else if keys.parry && self.parry_left <= 0.0 {
                self.begin_action(Move::Backstep, linked);
                self.parry_left = self.defense_recharge();
            } else if keys.dash && self.dash_left <= 0.0 {
                self.begin_action(Move::Shoot(Shot::Pierce), linked);
                let base = match self.weapon {
                    Weapon::Crossbow => 8.5,
                    Weapon::ArcanePistol => 5.0,
                    _ => 6.5,
                };
                let base = base
                    + if self.q_skill == QSkill::MoonThread {
                        1.25
                    } else {
                        0.0
                    };
                self.dash_left =
                    self.q_card_cooldown(base + if self.gear == Gear::Ash { 1.5 } else { 0.0 });
            } else if keys.light {
                self.begin_action(Move::Shoot(Shot::Normal), linked);
            }
            return;
        }
        if keys.heavy && self.heavy_left <= 0.0 {
            self.begin_action(Move::Heavy, linked);
            let cost = if self.class == FighterClass::Barbarian && self.talent_guard_left > 0.0 {
                45
            } else {
                60
            };
            self.rage_surge = self.class == FighterClass::Barbarian && self.rage >= cost;
            if self.rage_surge {
                self.rage -= cost;
                self.talent_guard_left = 0.0;
            }
            let base = if self.gear == Gear::Ash {
                6.5
            } else {
                HEAVY_RECHARGE
            };
            self.heavy_left = base
                + match self.technique {
                    Technique::LunarCleave => 1.5,
                    Technique::ForwardFracture => 1.0,
                    _ => 0.0,
                };
        } else if keys.parry && self.parry_left <= 0.0 {
            self.begin_action(Move::Parry, linked);
            self.parry_left = self.defense_recharge();
        } else if keys.dash && self.dash_left <= 0.0 {
            self.begin_action(Move::Dash, linked);
            let base = match self.q_skill {
                QSkill::Dash => DASH_RECHARGE,
                QSkill::MoonCrescent => 6.5,
                QSkill::GroundSmash => 6.8,
                QSkill::StarCharges | QSkill::MoonThread => DASH_RECHARGE,
            };
            self.dash_left =
                self.q_card_cooldown(base + if self.gear == Gear::Ash { 1.5 } else { 0.0 });
        } else if keys.light {
            self.begin_action(Move::Light(1), linked);
            self.combo_hits = 0;
            self.buffered = false;
        }
    }

    pub fn with_ultimate_available(mut self, available: bool) -> Self {
        self.ultimate_available = available;
        self
    }

    pub fn request_ultimate(&mut self) {
        if self.ultimate_available && !self.ultimate_used && !self.won && !self.lost {
            self.ultimate_requested = true;
            self.break_flow();
            self.buffered = false;
        }
    }

    /// Charge is spent at commitment, even if the enemy interrupts or the attack misses.
    pub fn activate_ultimate(&mut self, target: [f32; 2]) -> bool {
        if self.won
            || self.lost
            || !self.player.free()
            || !self.ultimate_available
            || self.ultimate_used
        {
            return false;
        }
        self.ultimate_requested = false;
        self.ultimate_used = true;
        self.ultimate_available = false;
        self.ultimate_landed = 0;
        self.ultimate_center = target;
        self.break_flow();
        self.buffered = false;
        self.player = Action::new(Move::Ultimate(self.class));
        self.signal(Cue::UltimateWindup(self.class));
        true
    }

    /// Consume exactly one due pulse before spatial resolution, including a
    /// miss. Do not fetch later pulses eagerly: a terminal hit can stop them.
    fn take_ultimate_pulse(&mut self, index: usize) -> Option<UltimatePulse> {
        let Move::Ultimate(class) = self.player.pose else {
            return None;
        };
        if self.won || self.lost {
            return None;
        }
        let &(at, base_damage) = class.ultimate_times().get(index)?;
        let bit = 1 << index;
        if self.player.elapsed < at || self.ultimate_landed & bit != 0 {
            return None;
        }
        self.ultimate_landed |= bit;
        self.ultimate_impacts |= bit;
        Some(UltimatePulse {
            class,
            index,
            base_damage,
        })
    }

    /// The caller supplies real victim geometry and stance; no mutable target
    /// information or charge consumption is hidden inside the spatial test.
    fn ultimate_pulse_hits(
        &self,
        pulse: UltimatePulse,
        distance: f32,
        facing: f32,
        target: [f32; 2],
        frontal_guard: bool,
    ) -> bool {
        let radius = self.ultimate_radius(pulse.index);
        let in_range = match pulse.class {
            FighterClass::Samurai => {
                distance <= radius && facing >= if self.talents.has(13) { -0.5 } else { 0.18 }
            }
            FighterClass::Barbarian => distance <= radius,
            FighterClass::Archer | FighterClass::Mage => {
                let dx = target[0] - self.ultimate_center[0];
                let dz = target[1] - self.ultimate_center[1];
                dx * dx + dz * dz <= radius * radius
            }
        };
        // Frontal shield can stop sword cuts, never a quake or overhead hit.
        in_range
            && !(pulse.class == FighterClass::Samurai && frontal_guard && !self.talents.has(13))
    }

    fn ultimate_pulse_damage(&self, pulse: UltimatePulse) -> u8 {
        if self.talents.has(13) {
            (u16::from(pulse.base_damage) * 7 / 10) as u8
        } else if self.talents.has(12) {
            (u16::from(pulse.base_damage) * 8 / 10) as u8
        } else {
            pulse.base_damage
        }
    }

    fn ultimate_tick(&mut self, distance: f32, facing: f32) -> Option<Cue> {
        let Move::Ultimate(class) = self.player.pose else {
            return None;
        };
        if self.won || self.lost {
            return None;
        }
        let mut outcome = None;
        for i in 0..class.ultimate_times().len() {
            let Some(pulse) = self.take_ultimate_pulse(i) else {
                continue;
            };
            let frontal_guard =
                self.shield && self.target.pose == Move::Guard && self.target_bearing >= 0.25;
            if !self.ultimate_pulse_hits(
                pulse,
                distance,
                facing,
                self.target_location,
                frontal_guard,
            ) {
                outcome = Some(Cue::UltimateImpact(class, 0));
                continue;
            }
            let damage = self.ultimate_pulse_damage(pulse);
            // Once per two fights: all four ultimates pierce ordinary boss stance.
            // Front shield remains a real exception for Samurai unless talent upgrades it.
            let damage =
                if (self.boss || self.mini) && self.boss_open() && class != FighterClass::Archer {
                    (u16::from(damage) * self.boss_open_percent() / 100).min(255) as u8
                } else {
                    damage
                };
            outcome = Some(Cue::UltimateImpact(class, damage));
            if let Some(result) = self.damage_target(damage) {
                outcome = Some(result);
                if self.won {
                    break;
                }
            }
        }
        outcome
    }

    fn damage_target(&mut self, damage: u8) -> Option<Cue> {
        self.target_hp = self.target_hp.saturating_sub(u16::from(damage));
        if self.target_hp == 0 {
            self.posture = Posture::default();
            self.hunter_read = HunterRead::default();
            self.knight_read = KnightRead::default();
            self.won = true;
            self.king_core = false;
            self.king_rift_path = 0;
            self.queen_alignment = 0;
            self.rot_pools = [RotPool::default(); 3];
            self.rot_pulse_left = 0.0;
            self.target = Action::new(Move::Down);
            return Some(Cue::Win);
        }
        if (self.elite || self.mini)
            && ((self.boss || self.mini)
                && (self.boss_phase == 1
                    && u32::from(self.target_hp) <= u32::from(self.enemy_hp_max()) * 2 / 3
                    || self.boss_phase == 2 && self.target_hp <= self.enemy_hp_max() / 3)
                || !self.boss
                    && !self.mini
                    && !self.elite_phase_two
                    && self.target_hp <= self.enemy_hp_max() / 2)
        {
            if self.boss || self.mini {
                self.boss_phase += 1;
            }
            self.elite_phase_two = true;
            self.elite_pattern = 0;
            self.posture = Posture::default();
            self.hunter_read = HunterRead::default();
            self.knight_read = KnightRead::default();
            if self.mini || self.boss {
                self.player_hp = self
                    .player_hp
                    .saturating_add(self.max_hp() / 6)
                    .min(self.start_hp);
            }
            self.target = Action::new(Move::Open);
            self.target_wait = 0.50;
            self.bastion_anchor = None;
            self.bastion_stuck = false;
            self.king_core = false;
            self.king_rift_path = 0;
            self.queen_alignment = 0;
            self.rot_pools = [RotPool::default(); 3];
            self.rot_pulse_left = 0.0;
            self.target_missed = false;
            return Some(Cue::ElitePhase);
        }
        None
    }

    fn absorb_relic(&mut self, damage: u8) -> u8 {
        if self.gear == Gear::Bastion && self.relic_barrier_left > 0.0 {
            self.relic_barrier_left = 0.0;
            (damage / 2).max(1)
        } else {
            damage
        }
    }

    fn signal(&mut self, cue: Cue) {
        self.cue = cue;
        self.cue_left = 0.8;
    }

    fn clear_meteors(&mut self) {
        self.meteor_centers = [None; 3];
        self.meteor_landed = 0;
        if !self.king_core || self.target.pose != Move::Open {
            self.king_rift_path = 0;
        }
        if self.queen_alignment != 16 || self.target.pose != Move::Open {
            self.queen_alignment = 0;
        }
    }

    fn king_rift_contact(&mut self, index: usize, geometric: bool) {
        if !self.is_king() || self.boss_phase != 3 || self.king_rift_path & 1 == 0 {
            return;
        }
        let bit = 1 << index;
        // The authoritative meteor_landed bit is set once before this call.
        // Old, abandoned or out-of-sequence state cannot regain progress.
        if self.king_rift_safe_bits() != self.meteor_landed & !bit {
            self.king_rift_path = 0;
            return;
        }
        self.king_rift_path |= bit << 1;
        if geometric {
            self.king_rift_path |= bit << 4;
        }
    }

    fn queen_alignment_contact(&mut self, index: usize, delta: [f32; 2]) {
        if !self.queen || self.boss_phase != 3 || self.queen_alignment == 0 {
            return;
        }
        let [x, z] = delta;
        let radius_sq = x * x + z * z;
        let correct = if index == 1 {
            radius_sq > ORBIT_CORE_RADIUS.powi(2)
        } else {
            radius_sq < ORBIT_INNER.powi(2)
        };
        let expected = [1, 3, 7][index];
        self.queen_alignment = if correct && self.queen_alignment == expected {
            expected * 2 + 1
        } else {
            0
        };
    }

    fn meteor_rain(&mut self) -> Option<Cue> {
        if self.target.pose != Move::MeteorRain || self.won || self.lost {
            return None;
        }
        let elapsed = self.target.elapsed;
        let mut outcome = None;
        for (index, warning) in METEOR_WARN.iter().copied().enumerate() {
            if elapsed >= warning && self.meteor_centers[index].is_none() {
                self.meteor_centers[index] = Some(self.player_location);
            }
            let bit = 1 << index;
            if elapsed < warning + METEOR_FALL || self.meteor_landed & bit != 0 {
                continue;
            }
            self.meteor_landed |= bit;
            self.meteor_impacts |= bit;
            let center = self.meteor_centers[index].expect("meteor warning preceded impact");
            if self.ground_hazard() == GroundHazard::Rot {
                self.rot_pools[index] = RotPool {
                    center,
                    left: ROT_DURATION,
                };
                if self.rot_pulse_left <= 0.0 {
                    self.rot_pulse_left = ROT_PULSE;
                }
                continue; // impact starts the warned pool; damage follows rhythmic contact
            }
            let dx = self.player_location[0] - center[0];
            let dz = self.player_location[1] - center[1];
            // Only geometric safe positions earn the optional alignment.
            // A successful dodge inside a damaging region still avoids damage
            // under the original rules but does not advance this sequence.
            self.queen_alignment_contact(index, [dx, dz]);
            if !self.ground_hazard().contains(index, [dx, dz]) {
                self.king_rift_contact(index, true);
                outcome.get_or_insert(Cue::CastMiss);
                continue;
            }
            if self.player.pose == Move::Dodge
                && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.elapsed)
            {
                self.king_rift_contact(index, false);
                self.apply_confirmed_evade();
                outcome = Some(Cue::DodgeAvoided);
                continue;
            }
            self.king_rift_path = 0;
            // Meteors are area damage: sword parries and the barbarian's block
            // cannot deflect falling rocks. Mage ward and Bastion still mitigate.
            let ward = self.class == FighterClass::Mage
                && self.player.pose == Move::Parry
                && (0.05..=0.40).contains(&self.player.elapsed);
            let (base, kind) = match self.ground_hazard() {
                GroundHazard::Meteor => (13, DamageKind::Fire),
                GroundHazard::Rot => unreachable!("pool contact uses independent clock"),
                GroundHazard::Rift => (17, DamageKind::Physical),
                GroundHazard::Orbit => (16, DamageKind::Magic),
            };
            let damage = base + 2 * self.cycle + if self.chapter2 { 2 } else { 0 };
            let damage = self.typed_damage(if ward { (damage / 2).max(1) } else { damage }, kind);
            let damage = self.absorb_relic(damage);
            if ward {
                self.talent_guard();
            }
            self.player_hp = self.player_hp.saturating_sub(damage);
            if self.class == FighterClass::Barbarian {
                self.rage = (self.rage + 10).min(100);
            }
            self.lost = self.player_hp == 0;
            if !ward || self.lost {
                self.player = Action::new(if self.lost { Move::Down } else { Move::Hit });
            }
            self.buffered = false;
            self.break_flow();
            self.archer_focus_hits = 0;
            outcome = Some(if self.lost {
                Cue::Loss
            } else if ward {
                Cue::Block(damage)
            } else {
                Cue::Hurt(damage)
            });
            if self.lost {
                break;
            }
        }
        outcome
    }

    fn tick_rot_pools(&mut self, dt: f32) -> Option<Cue> {
        if !self.is_king() || self.boss_phase != 2 || self.won || self.lost {
            return None;
        }
        for pool in &mut self.rot_pools {
            pool.left = (pool.left - dt).max(0.0);
        }
        if !self.rot_pools.iter().any(|pool| pool.left > 0.0) {
            self.rot_pulse_left = 0.0;
            return None;
        }
        self.rot_pulse_left = (self.rot_pulse_left - dt).max(0.0);
        if self.rot_pulse_left > 0.0 {
            return None;
        }
        self.rot_pulse_left = ROT_PULSE;
        let inside = self.rot_pools.iter().any(|pool| {
            pool.left > 0.0
                && GroundHazard::Rot.contains(
                    0,
                    [
                        self.player_location[0] - pool.center[0],
                        self.player_location[1] - pool.center[1],
                    ],
                )
        });
        if !inside {
            return None;
        }
        if self.player.pose == Move::Dodge
            && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.elapsed)
        {
            return Some(Cue::DodgeAvoided);
        }
        let damage = self.absorb_relic(self.typed_damage(6 + self.cycle, DamageKind::Magic));
        self.player_hp = self.player_hp.saturating_sub(damage);
        self.lost = self.player_hp == 0;
        if self.lost {
            self.player = Action::new(Move::Down);
            return Some(Cue::Loss);
        }
        // Do not stagger, reset the dodge or trap the player inside the patch.
        Some(Cue::Hurt(damage))
    }

    /// One authoritative advancement regardless of enemy count.
    fn tick_player_timers(&mut self, dt: f32) {
        self.combat_time += dt;
        self.class_chain.flash = (self.class_chain.flash - dt).max(0.0);
        self.class_chain.left = (self.class_chain.left - dt).max(0.0);
        if self.class_chain.left == 0.0 {
            self.class_chain.step = 0;
        }
        self.cue_left = (self.cue_left - dt).max(0.0);
        self.reflection_left = (self.reflection_left - dt).max(0.0);
        self.talent_guard_left = (self.talent_guard_left - dt).max(0.0);
        self.talent_combo_left = (self.talent_combo_left - dt).max(0.0);
        self.talent_evade_left = (self.talent_evade_left - dt).max(0.0);
        self.archer_focus_left = (self.archer_focus_left - dt).max(0.0);
        if self.archer_focus_left == 0.0 {
            self.archer_focus_hits = 0;
        }
        let mut marks = self.target_marks();
        marks.advance_archer(dt);
        self.set_target_marks(marks);
        self.bastion_counter_left = (self.bastion_counter_left - dt).max(0.0);
        self.flow_left = (self.flow_left - dt).max(0.0);
        if self.flow_left == 0.0 {
            self.flow_count = 0;
        }
        self.relic_barrier_left = (self.relic_barrier_left - dt).max(0.0);
        self.boss_relic_left = (self.boss_relic_left - dt).max(0.0);
        if self.class == FighterClass::Mage {
            self.mana = (self.mana + 12.0 * dt).min(100.0);
        }
        self.riposte_left = (self.riposte_left - dt).max(0.0);
        self.wind_left = (self.wind_left - dt).max(0.0);
        let mut marks = self.target_marks();
        marks.advance_crimson(dt);
        self.set_target_marks(marks);
        self.dash_left = (self.dash_left - dt).max(0.0);
        self.dodge_left = (self.dodge_left - dt).max(0.0);
        self.heavy_left = (self.heavy_left - dt).max(0.0);
        self.stamina_delay = (self.stamina_delay - dt).max(0.0);
        if self.stamina_delay == 0.0 {
            self.stamina = (self.stamina + self.regen() * dt).min(100.0);
        }
        self.parry_left = (self.parry_left - dt).max(0.0);
    }

    fn advance_player_action(&mut self, dt: f32) {
        self.player.elapsed += dt;
        if let Move::Shoot(shot) = self.player.pose {
            let waves = if self.class == FighterClass::Archer && shot == Shot::Volley {
                3
            } else {
                self.player.shot_wave_count(shot)
            };
            if waves > 1 {
                if self.player.volley_waves < waves
                    && self.player.elapsed >= self.player.next_shot_contact(shot)
                {
                    self.player.volley_waves += 1;
                    self.released_shot = Some(shot);
                    self.player.contact_done = self.player.volley_waves == waves;
                }
            } else if self.player.contact_at(self.player.shot_contact(shot)) {
                self.released_shot = Some(shot);
            }
        }
    }

    fn take_player_contact(
        &mut self,
        incoming: Option<(Shot, f32)>,
        ranged_followup: bool,
    ) -> Option<PlayerContact> {
        let attack = if let Some((shot, _)) = incoming {
            let damage = if ranged_followup && shot == Shot::Volley {
                self.archer_volley_base()
                    .saturating_sub(if self.cards.has(Cards::ECHO) { 3 } else { 0 })
            } else if ranged_followup && shot == Shot::Pierce && self.shot_has_followup(shot) {
                // Raw secondary damage only. EDGE/Execution and all contact
                // procs belong to the leading wave, not every projectile.
                self.q_wave_damage(true)
            } else {
                self.shot_damage(shot)
            };
            Some((f32::INFINITY, -1.01, damage, Cue::Arrow(shot, damage)))
        } else {
            match self.player.pose {
                Move::Light(i) => self.player.contact_at(LIGHT_CONTACT).then(|| {
                    let base = if self.class == FighterClass::Barbarian {
                        [22, 24, 38]
                    } else {
                        [16, 20, 32]
                    };
                    let damage = self.basic_card_damage(
                        base[i.saturating_sub(1).min(2) as usize]
                            + self.normal_bonus()
                            + if self.riposte_left > 0.0 && self.class == FighterClass::Samurai {
                                12
                            } else {
                                0
                            },
                    );
                    (1.72, 0.37, damage, Cue::Light(i, damage))
                }),
                Move::Dash => self.player.contact_at(self.player.q_contact()).then(|| {
                    let base = match self.q_skill {
                        QSkill::MoonCrescent => 27,
                        QSkill::GroundSmash => 34,
                        QSkill::Dash if self.class == FighterClass::Barbarian => 27,
                        QSkill::Dash => 31,
                        QSkill::StarCharges | QSkill::MoonThread => 31,
                    };
                    let damage =
                        self.q_card_damage(base + if self.wind_left > 0.0 { 10 } else { 0 });
                    (self.q_reach(), self.q_arc(), damage, Cue::Dash(damage))
                }),
                Move::Heavy => self.player.contact_at(HEAVY_CONTACT).then(|| {
                    let damage = self.heavy_contact_damage(self.target_marks().crimson_marked());
                    (
                        self.heavy_radius(),
                        self.heavy_arc(),
                        damage,
                        Cue::Heavy(damage),
                    )
                }),
                _ => None,
            }
        };
        attack.map(|(reach, arc, damage, cue)| PlayerContact {
            reach,
            arc,
            damage,
            cue,
        })
    }

    fn finish_player_action(&mut self) {
        if !self.player.free() && self.player.elapsed >= self.player.duration() {
            let next = match self.player.pose {
                Move::Light(i) if i < 3 && self.buffered => Move::Light(i + 1),
                _ => Move::Idle,
            };
            self.buffered = false;
            self.queued_link = None;
            self.player = Action::new(next);
        }
    }

    /// One actual, unblocked leading contact. This is the player-only half
    /// after damage computation; no target state is inspected or mutated.
    /// Caller consumes the cast's contact budget and calls this once, even
    /// if several victims are hit. Never call for missed/blocked/followup
    /// waves, periodic damage or ultimate pulses. Damage bonuses, target
    /// marks, runes, armor and stagger still belong to separate resolution.
    fn apply_confirmed_player_contact(&mut self, cue: Cue) {
        match (self.technique, cue) {
            (Technique::Resonance, Cue::Arrow(Shot::Pierce, _)) => {
                self.mana = (self.mana + 10.0).min(100.0)
            }
            (Technique::AshCircle, Cue::Heavy(_)) => {
                self.dash_left = (self.dash_left - 2.0).max(0.0)
            }
            (Technique::EagleEye, Cue::Arrow(Shot::Normal, _)) => {
                self.dash_left = (self.dash_left - 0.8).max(0.0)
            }
            (Technique::ArrowChain, Cue::Arrow(Shot::Pierce, _)) => {
                self.heavy_left = (self.heavy_left - 3.0).max(0.0)
            }
            (Technique::Riposte, Cue::Light(..)) => self.riposte_left = 0.0,
            (Technique::FollowThrough, Cue::Dash(_)) => {
                self.heavy_left = (self.heavy_left - 3.0).max(0.0);
            }
            (Technique::WindStep, Cue::Dash(_)) => self.wind_left = 0.0,
            _ => {}
        }
        let normal = matches!(cue, Cue::Light(..) | Cue::Arrow(Shot::Normal, _));
        let q = matches!(cue, Cue::Dash(_) | Cue::Arrow(Shot::Pierce, _));
        let e = matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Volley, _));
        if self.gear == Gear::Execution {
            if q && self.relic_ready {
                self.relic_ready = false;
                self.relic_hits = 0;
            }
            if normal && !self.relic_ready {
                self.relic_hits += 1;
                self.relic_ready = self.relic_hits >= 3;
            }
        }
        if self.gear == Gear::Mirror && e {
            self.relic_ready = false;
        }
        if self.gear == Gear::Bastion && e {
            self.relic_barrier_left = 6.0;
        }
        if normal && self.cards.has(Cards::FOCUS) {
            self.heavy_left = (self.heavy_left - 0.65).max(0.0);
        }
        if q && self.cards.has(Cards::AFTERSHOCK) {
            self.heavy_left = (self.heavy_left - 1.5).max(0.0);
        }
        if e && self.cards.has(Cards::ECHO) {
            self.dash_left = (self.dash_left - 1.5).max(0.0);
        }
        if self.kit.hands == SetPiece::Wind
            && matches!(cue, Cue::Light(..) | Cue::Arrow(Shot::Normal, _))
        {
            self.heavy_left = (self.heavy_left - 0.35).max(0.0);
        }
        if self.class == FighterClass::Barbarian && matches!(cue, Cue::Light(..)) {
            self.rage = (self.rage + 15).min(100);
        }
        if matches!(self.weapon, Weapon::Storm | Weapon::Maul) && matches!(cue, Cue::Heavy(_)) {
            self.dash_left = (self.dash_left - 2.0).max(0.0);
        }
        if self.rage_surge && self.technique == Technique::Berserk && matches!(cue, Cue::Heavy(_)) {
            self.dash_left = (self.dash_left - 2.0).max(0.0);
        }
        self.talent_hit(cue);
    }

    pub fn tick(&mut self, dt: f32, distance: f32, facing: f32) -> Option<Cue> {
        self.meteor_impacts = 0;
        self.ultimate_impacts = 0;
        self.bastion_impact = false;
        self.crit_flash = (self.crit_flash - dt).max(0.0);
        if self.target.pose != Move::MeteorRain {
            self.clear_meteors();
        }
        self.rune_flash = false;
        self.periodic_damage = 0;
        if self.won || self.lost {
            return None;
        }
        self.tick_player_timers(dt);
        self.tick_posture(dt);
        self.hunter_tick_read(dt);
        self.knight_tick_read(dt);
        let phase_before = self.boss_phase;
        let mut posture_gain = 0_u8;
        let recovery_rate = if (self.boss || self.mini) && self.target.free() {
            1.25
        } else {
            1.0
        };
        self.target_wait = (self.target_wait - dt * recovery_rate).max(0.0);
        let periodic_damage = self.rune_tick_damage(dt);
        self.advance_player_action(dt);
        self.target.elapsed += dt * self.enemy_action_rate();
        let incoming = self.ranged_hit.take();
        let ranged_linked = std::mem::take(&mut self.ranged_linked);
        let ranged_followup = std::mem::take(&mut self.ranged_followup);
        let attack = self.take_player_contact(incoming, ranged_followup);
        let mut outcome = std::mem::take(&mut self.ranged_missed).then_some(Cue::Miss);
        if outcome.is_some() {
            self.chain_reset_progress();
        }
        if let Some(contact) = attack {
            let PlayerContact {
                reach: _,
                arc: _,
                damage,
                cue,
            } = contact;
            let reach_distance = if self.heavy_targets_area() && matches!(cue, Cue::Heavy(_)) {
                self.player_spell_distance
            } else {
                distance
            };
            if contact.hits(reach_distance, facing) {
                let casting = (self.mage || self.queen) && self.target.pose.is_cast();
                let hunter_caught = self.mini
                    && self.stalker
                    && self.target.pose == Move::Retreat
                    && matches!(cue, Cue::Dash(_) | Cue::Arrow(Shot::Pierce, _));
                let guarded = self.shield
                    && self.target.pose == Move::Guard
                    && incoming.map_or(self.target_bearing, |(_, bearing)| bearing) >= 0.25;
                let interrupts = (self.mini
                    && self.mage
                    && self.target.pose == Move::EchoCast
                    && matches!(cue, Cue::Dash(_)))
                    || matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Pierce, _))
                    || (guarded
                        && self.class == FighterClass::Barbarian
                        && self.talent_combo_left > 0.0
                        && matches!(cue, Cue::Dash(_)));
                if guarded && !interrupts {
                    if !ranged_followup {
                        self.chain_reset_progress();
                    }
                    if matches!(cue, Cue::Light(..)) {
                        self.combo_hits = 0;
                    }
                    outcome = Some(Cue::ShieldBlock);
                } else if ranged_followup
                    && (matches!(cue, Cue::Arrow(Shot::Volley, _))
                        || matches!(cue, Cue::Arrow(Shot::Pierce, _) if self.shot_has_followup(Shot::Pierce)))
                {
                    // Each wave can hit, miss or reflect separately. Only the leading
                    // wave activates cooldown/rune/critical/relic effects for this cast.
                    let damage = self.armored_contact_damage(damage, cue);
                    let Cue::Arrow(shot, _) = cue else {
                        unreachable!("confirmed secondary shot")
                    };
                    outcome = Some(
                        self.damage_target(damage)
                            .unwrap_or(Cue::Arrow(shot, damage)),
                    );
                } else {
                    let damage = self.forged_leading_damage(damage);
                    let damage = self.oath_contact_damage(
                        damage,
                        matches!(self.target.pose, Move::Open | Move::Countered),
                    );
                    let damage = damage
                        .saturating_add(self.boss_hit_bonus(cue))
                        .saturating_add(self.rune_hit(cue))
                        .saturating_add(self.archer_combo_hit(
                            cue,
                            ranged_linked
                                || self.snare_star()
                                    && matches!(cue, Cue::Heavy(_))
                                    && self.player.linked,
                        ));
                    let damage = self.talent_critical(damage, cue);
                    let counter = self.class == FighterClass::Barbarian
                        && self.riposte_left > 0.0
                        && matches!(cue, Cue::Dash(_) | Cue::Heavy(_));
                    let damage = self.armored_contact_damage(
                        if counter {
                            damage.saturating_add(25)
                        } else {
                            damage
                        },
                        cue,
                    );
                    if counter {
                        self.riposte_left = 0.0;
                    }
                    // Only this actual, unblocked leading contact can earn
                    // the directional weakpoint. Read pose/bearing BEFORE
                    // phase changes, damage or finisher mutate the target.
                    let rear_weakpoint =
                        self.bone_weakpoint_contact(cue, incoming, ranged_followup);
                    let finisher = self.posture_broken() && Self::posture_skill(cue);
                    let damage = if finisher {
                        (u16::from(damage) * 3 / 2).min(255) as u8
                    } else {
                        damage
                    };
                    let cue = match cue {
                        Cue::Light(n, _) => Cue::Light(n, damage),
                        Cue::Dash(_) => Cue::Dash(damage),
                        Cue::Heavy(_) => Cue::Heavy(damage),
                        Cue::Arrow(shot, _) => Cue::Arrow(shot, damage),
                        _ => cue,
                    };
                    self.confirmed_crimson_contact(cue);
                    self.apply_confirmed_player_contact(cue);
                    let chain_posture = self.chain_contact(cue);
                    self.hunter_observe_contact(cue);
                    if let Some(result) = self.damage_target(damage) {
                        outcome = Some(result);
                    } else if finisher {
                        // One actual Q/E hit spends the earned window. Use the
                        // existing authored skill; a unique execution clip is
                        // a later visual milestone, not fabricated here.
                        self.posture = Posture::default();
                        self.target = Action::new(Move::Open);
                        self.target_wait = 0.40;
                        self.target_missed = false;
                        outcome = Some(Cue::StanceFinisher(damage));
                    } else {
                        if rear_weakpoint {
                            self.posture.bone_weakpoint = 2;
                            posture_gain = posture_gain.saturating_add(BONE_WEAK_POSTURE);
                        }
                        posture_gain = posture_gain.saturating_add(chain_posture);
                        if Self::posture_skill(cue) {
                            posture_gain = posture_gain.saturating_add(
                                if matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Volley, _)) {
                                    12
                                } else {
                                    7
                                },
                            );
                        }
                        // King's stance absorbs ordinary stagger; the player must respect attacks.
                        // Phase transitions, parries, and a timed heavy interrupt remain real openings.
                        if (!(self.boss || self.mini)
                            && !matches!(cue, Cue::Arrow(..))
                            && !matches!(
                                self.target.pose,
                                Move::Windup
                                    | Move::AreaWindup
                                    | Move::Cast
                                    | Move::EchoCast
                                    | Move::Cleave
                                    | Move::Nova
                                    | Move::Lunge
                                    | Move::CloseSlash(_)
                            ))
                            || self.target.pose == Move::Windup
                                && interrupts
                                && !self.obsidian_knight()
                        {
                            self.target = Action::new(Move::Hit);
                            self.target_wait = if matches!(cue, Cue::Light(1 | 2, _)) {
                                0.74
                            } else {
                                0.45
                            };
                        }
                        if casting && interrupts {
                            // Only a genuinely interrupted pre-contact Ash seal
                            // grants a longer recovery; late interrupts remain brief.
                            let earned = self.mini && self.mage && !self.target.contact_done;
                            self.target =
                                Action::new(if earned { Move::Countered } else { Move::Open });
                            self.target_wait = 0.60;
                            outcome = Some(Cue::CastInterrupted);
                        } else if hunter_caught {
                            // Only a confirmed pursuit skill can stop the retreat.
                            // This is a regular opening: no free damage or evade reward.
                            self.target = Action::new(Move::Open);
                            self.target_wait = 0.60;
                            self.target_missed = false;
                            outcome = Some(Cue::StalkerOpen);
                        } else if guarded {
                            self.target = Action::new(Move::Open);
                            self.target_wait = 0.60;
                            outcome = Some(Cue::ShieldBreak);
                        } else {
                            outcome = Some(cue);
                        }
                    }
                }
            } else {
                if !ranged_followup {
                    self.chain_reset_progress();
                }
                if matches!(cue, Cue::Light(..)) {
                    self.combo_hits = 0;
                }
                outcome = Some(Cue::Miss);
            }
        }
        // A periodic tick must not discard a projectile that landed in the same frame.
        if periodic_damage > 0 && !self.won {
            self.rune_flash = true;
            let periodic_damage = self.armored_damage(periodic_damage);
            self.periodic_damage = u16::from(periodic_damage).min(self.target_hp) as u8;
            if let Some(result) = self.damage_target(periodic_damage) {
                outcome = Some(result);
            }
        }
        let spell = self.target.pose.is_cast();
        let cleave = self.target.pose == Move::Cleave;
        let nova = self.target.pose == Move::Nova;
        let echo = self.target.pose == Move::EchoCast;
        let area = self.target.pose == Move::AreaWindup;
        let lunge = self.target.pose == Move::Lunge;
        let close = if let Move::CloseSlash(n) = self.target.pose {
            n
        } else {
            0
        };
        let attack_contact = if cleave {
            CLEAVE_CONTACT
        } else if nova {
            NOVA_CONTACT
        } else if echo {
            ECHO_CONTACT
        } else if spell {
            CAST_CONTACT
        } else if area {
            ENEMY_AREA_CONTACT
        } else if lunge {
            LUNGE_CONTACT
        } else if close == 1 {
            CLOSE_CONTACT_1
        } else if close == 2 {
            CLOSE_CONTACT_2
        } else {
            0.57
        };
        if !self.won
            && matches!(
                self.target.pose,
                Move::Windup
                    | Move::AreaWindup
                    | Move::Cast
                    | Move::EchoCast
                    | Move::Cleave
                    | Move::Nova
                    | Move::Lunge
                    | Move::CloseSlash(_)
            )
            && self.target.contact_at(attack_contact)
        {
            self.bastion_impact = area && self.bastion_anchor.is_some();
            let reach = if cleave {
                f32::INFINITY
            } else if nova {
                NOVA_OUTER
            } else if spell {
                CAST_RADIUS
            } else if area {
                self.enemy_area_radius()
            } else if lunge {
                1.72
            } else if close != 0 {
                1.79
            } else {
                2.04
            };
            let bearing = self.target_bearing.clamp(-1.0, 1.0);
            let across = distance * (1.0 - bearing * bearing).sqrt();
            let hit_distance = if area {
                self.bastion_anchor.map_or(distance, |[x, z]| {
                    (self.player_location[0] - x).hypot(self.player_location[1] - z)
                })
            } else if spell {
                self.hazard_distance
            } else {
                distance
            };
            let hit_player = hit_distance <= reach
                && (!cleave
                    || bearing > 0.0
                        && distance * bearing <= CLEAVE_REACH
                        && across <= CLEAVE_HALF_WIDTH)
                && (!nova || distance >= NOVA_INNER)
                && (!lunge || bearing > 0.0 && across <= 0.56)
                && (close == 0 || bearing >= 0.35);
            if !hit_player && self.player.pose == Move::Dodge {
                // Be conservative: a roll that spans a real geometric miss
                // is not an unproductive early-roll sample.
                self.knight_read.pending = false;
            }
            if hit_player {
                if (!area && !spell && !nova && !cleave && self.precise_backstep())
                    || self.player.pose == Move::Dodge
                        && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.elapsed)
                {
                    if lunge && self.mini && self.shield && self.precise_backstep() {
                        self.bastion_counter_left = 4.0;
                        self.heavy_left = (self.heavy_left - 3.0).max(0.0);
                    }
                    // Invulnerability defeats this hit, not the next swing.
                    // Geometric escapes and parries still end the close chain.
                    self.target_missed = (self.stalker || self.elite || self.mini) && close != 1;
                    self.knight_read.pending = false;
                    self.apply_confirmed_evade();
                    self.chain_defense(FighterClass::Archer);
                    posture_gain = posture_gain.saturating_add(20);
                    outcome = Some(Cue::DodgeAvoided);
                } else if self.class == FighterClass::Barbarian
                    && !area
                    && !spell
                    && !nova
                    && !cleave
                    && self.player.pose == Move::Parry
                    && (0.05..=0.40).contains(&self.player.elapsed)
                    && facing > 0.05
                {
                    let direct: u8 = if lunge {
                        21
                    } else if close == 1 {
                        10
                    } else if close == 2 {
                        13
                    } else {
                        24
                    };
                    let direct = (direct + 2 * self.cycle + if self.chapter2 { 2 } else { 0 })
                        .saturating_sub(self.direct_reduction())
                        .max(1);
                    outcome = Some(
                        self.resolve_confirmed_barbarian_block(direct, self.mini || self.boss),
                    );
                    if !self.lost {
                        self.chain_defense(FighterClass::Barbarian);
                        posture_gain = posture_gain.saturating_add(25);
                    }
                    if self.mini && self.elite && !self.chapter2 && !self.lost {
                        self.target = Action::new(Move::Countered);
                        self.target_wait = 0.30;
                    }
                } else if self.class == FighterClass::Samurai
                    && !area
                    && !spell
                    && !nova
                    && !cleave
                    && self.player.pose == Move::Parry
                    && (PARRY_BEGIN..=PARRY_END).contains(&self.player.elapsed)
                    && facing > 0.05
                {
                    self.target = Action::new(Move::Countered);
                    self.target_wait = 0.30;
                    self.apply_confirmed_samurai_parry(self.mini || self.boss);
                    posture_gain = posture_gain.saturating_add(30);
                    outcome = Some(Cue::Parry);
                } else {
                    let damage = if cleave {
                        if self.mini {
                            24
                        } else {
                            32
                        }
                    } else if nova {
                        16
                    } else if echo {
                        13
                    } else if spell {
                        18
                    } else if area {
                        if self.boss && self.boss_phase >= 2 {
                            12
                        } else {
                            19
                        }
                    } else if lunge {
                        21
                    } else if close == 1 {
                        10
                    } else if close == 2 {
                        13
                    } else {
                        24
                    };
                    let damage = damage + 2 * self.cycle + if self.chapter2 { 2 } else { 0 };
                    let damage = if !area && !spell && !nova && !cleave {
                        damage.saturating_sub(self.direct_reduction()).max(1)
                    } else {
                        damage
                    };
                    let ward = self.class == FighterClass::Mage
                        && self.player.pose == Move::Parry
                        && (0.05..=0.40).contains(&self.player.elapsed);
                    let kind = if spell || nova || (area && self.boss) {
                        DamageKind::Magic
                    } else if area && self.queen {
                        DamageKind::Fire
                    } else {
                        DamageKind::Physical
                    };
                    outcome = Some(self.resolve_confirmed_incoming(
                        damage,
                        kind,
                        !area && !spell && !nova && !cleave,
                        ward,
                        self.mini || self.boss,
                    ));
                    if ward && !self.lost {
                        self.chain_defense(FighterClass::Mage);
                        posture_gain = posture_gain.saturating_add(16);
                    } else {
                        self.chain_reset_progress();
                    }
                }
            } else if lunge || close != 0 {
                self.target_missed = true;
                // If the leap put the original hold position inside the strike
                // but an actual precisely-timed C moved Eirin clear, count it.
                let [x, z] = self.backstep_origin;
                let [tx, tz] = self.target_location;
                if lunge
                    && self.mini
                    && self.shield
                    && self.precise_backstep()
                    && bearing > 0.0
                    && across <= 0.56
                    && (x - tx).hypot(z - tz) <= 1.72
                {
                    self.bastion_counter_left = 4.0;
                    self.heavy_left = (self.heavy_left - 3.0).max(0.0);
                    self.archer_defensive_gear();
                    self.boss_defense();
                    self.talent_dodge();
                    self.chain_defense(FighterClass::Archer);
                    outcome = Some(Cue::DodgeAvoided);
                } else {
                    outcome = Some(Cue::LungeMiss);
                }
            } else if spell {
                self.target_missed = self.melee_boss();
                outcome = Some(Cue::CastMiss);
            } else if self.executioner() && self.target.pose == Move::Windup {
                self.target_missed = true;
                outcome = Some(Cue::LungeMiss);
            } else if area || nova || cleave {
                // Astra PR#2: a safe side escape within the marked blade's
                // reach rewards pursuit, but neither a distant whiff nor a
                // hit in its actual lane can refresh Q.
                if cleave
                    && self.executioner()
                    && self.melee_boss()
                    && bearing >= 0.0
                    && distance <= CLEAVE_REACH
                    && across > CLEAVE_HALF_WIDTH
                {
                    self.dash_left = 0.0;
                    posture_gain = posture_gain.saturating_add(22);
                } else if area
                    && self.mini
                    && self.elite
                    && !self.chapter2
                    && hit_distance > reach
                    && hit_distance <= reach + 0.30
                {
                    // A measured edge escape is a positional counter.
                    posture_gain = posture_gain.saturating_add(18);
                }
                self.target_missed = self.melee_boss();
                outcome = Some(Cue::AreaBlast);
            }
        }
        if let Some(ultimate) = self.ultimate_tick(distance, facing) {
            outcome = Some(ultimate);
        }
        if let Some(rot) = self.tick_rot_pools(dt) {
            outcome = Some(rot);
        }
        if let Some(meteor) = self.meteor_rain() {
            outcome = Some(meteor);
        }
        if !self.won && !self.lost {
            self.finish_player_action();
            self.knight_finish_roll();
            let target_duration = self.target_action_duration();
            if !self.target.free() && self.target.elapsed >= target_duration {
                if matches!(self.target.pose, Move::Windup | Move::AreaWindup) {
                    self.target_wait = if self.elite_phase_two { 0.60 } else { 0.88 };
                }
                let state = self.target.pose;
                if self.posture_broken() {
                    self.posture = Posture::default();
                }
                if state == Move::Retreat || state == Move::Open {
                    self.target_wait = if (self.boss || self.mini) && self.boss_phase == 3 {
                        0.20
                    } else {
                        0.40
                    };
                }
                if state == Move::Cast {
                    self.target_wait = 0.90;
                }
                if state == Move::Guard {
                    self.target_wait = 0.26;
                }
                let next = if self.mini
                    && self.shield
                    && self.boss_phase >= 2
                    && state == Move::Lunge
                    && self.bastion_anchor.is_some()
                {
                    outcome.get_or_insert(Cue::AreaWindup);
                    Move::AreaWindup
                } else if self.mini
                    && self.shield
                    && state == Move::AreaWindup
                    && self.bastion_anchor.is_some()
                {
                    // The impact has already resolved its normal hurt/evade
                    // contact. A phase-II grate changes recovery only; phase
                    // III still gets its original guaranteed stuck window.
                    let brace = self.target.contact_done && self.bastion_brace_armed();
                    self.bastion_anchor = None;
                    self.bastion_stuck = self.boss_phase == 3 || brace;
                    outcome.get_or_insert(Cue::EliteOpen);
                    Move::Open
                } else if (self.queen && self.boss_phase >= 2
                    || self.mini && self.mage && self.elite_phase_two)
                    && state == Move::Cast
                {
                    // The second seal anchors to the new player position, not the first circle.
                    outcome.get_or_insert(Cue::EchoWarning);
                    Move::EchoCast
                } else if self.mini
                    && self.stalker
                    && self.elite_phase_two
                    && state == Move::Lunge
                    && !self.target_missed
                    && distance <= 1.90
                {
                    outcome.get_or_insert(Cue::CloseWarning(2));
                    Move::CloseSlash(2)
                } else if self.mini
                    && self.shield
                    && self.boss_phase >= 2
                    && state == Move::Guard
                    && distance <= 2.5
                {
                    // The shield is a threat, not downtime: it opens into a committed sweep.
                    outcome.get_or_insert(Cue::CleaveWarning);
                    Move::Cleave
                } else if self.executioner()
                    && self.boss_phase >= 2
                    && ((state == Move::Windup && distance <= 3.2)
                        || (self.boss_phase == 3 && state == Move::Lunge && distance <= 2.0))
                    && !self.target_missed
                {
                    outcome.get_or_insert(Cue::CleaveWarning);
                    Move::Cleave
                } else if self.obsidian_knight()
                    && self.boss_phase == 3
                    && state == Move::CloseSlash(1)
                    && !self.target_missed
                    && distance <= 1.9
                    && self.target_bearing >= 0.2
                {
                    outcome.get_or_insert(Cue::CleaveWarning);
                    Move::Cleave
                } else if self.obsidian_knight()
                    && self.boss_phase == 2
                    && state == Move::Lunge
                    && !self.target_missed
                    && distance <= 1.9
                {
                    outcome.get_or_insert(Cue::CloseWarning(2));
                    Move::CloseSlash(2)
                } else if self.mini
                    && self.elite
                    && self.boss_phase == 3
                    && state == Move::Lunge
                    && !self.target_missed
                    && distance <= 2.0
                {
                    outcome.get_or_insert(Cue::CleaveWarning);
                    Move::Cleave
                } else if self.queen
                    && self.boss_phase == 3
                    && state == Move::MeteorRain
                    && self.queen_alignment == 15
                    && self.meteor_landed == 7
                {
                    self.queen_alignment = 16;
                    outcome.get_or_insert(Cue::EliteOpen);
                    Move::Open
                } else if self.is_king()
                    && self.boss_phase == 3
                    && state == Move::MeteorRain
                    && self.king_rift_earned()
                    && self.meteor_landed == 7
                {
                    self.king_core = true;
                    outcome.get_or_insert(Cue::EliteOpen);
                    Move::Open
                } else if (self.boss || self.mini)
                    && matches!(
                        state,
                        Move::Cleave
                            | Move::Nova
                            | Move::EchoCast
                            | Move::MeteorRain
                            | Move::Cast
                            | Move::AreaWindup
                            | Move::Lunge
                            | Move::CloseSlash(2)
                            | Move::Windup
                    )
                {
                    // Guaranteed recovery after a committed attack, even if it landed.
                    // Phase III has shorter recovery but never immediately attacks again.
                    outcome.get_or_insert(Cue::EliteOpen);
                    Move::Open
                } else if self.boss
                    && !self.queen
                    && self.boss_phase == 3
                    && state == Move::CloseSlash(1)
                {
                    outcome.get_or_insert(Cue::CleaveWarning);
                    Move::Cleave
                } else if (self.stalker || self.elite || self.mini)
                    && matches!(state, Move::Lunge | Move::CloseSlash(_))
                {
                    if self.target_missed
                        || state == Move::CloseSlash(1)
                            && (distance > 1.90 || self.target_bearing < 0.2)
                    {
                        outcome.get_or_insert(if self.elite {
                            Cue::EliteOpen
                        } else {
                            Cue::StalkerOpen
                        });
                        Move::Open
                    } else if state == Move::CloseSlash(1) {
                        outcome.get_or_insert(Cue::CloseWarning(2));
                        Move::CloseSlash(2)
                    } else if self.elite {
                        self.target_wait = 0.60;
                        Move::Idle
                    } else {
                        Move::Retreat
                    }
                } else if self.mini && self.stalker && state == Move::Countered {
                    // A frontal parry is a real opportunity before the Hunter can withdraw.
                    self.target_wait = 0.40;
                    outcome.get_or_insert(Cue::StalkerOpen);
                    Move::Open
                } else if self.mini && self.stalker && state == Move::Open && self.boss_phase >= 2 {
                    // Give the full prior counter window, then change the space.
                    // Ordinary attacks do not pin the retreat: catch it with Q.
                    Move::Retreat
                } else if self.elite && state == Move::Countered {
                    self.target_wait = 0.60;
                    Move::Idle
                } else if self.stalker && state == Move::Countered {
                    Move::Retreat
                } else {
                    Move::Idle
                };
                if state == Move::Open {
                    self.king_core = false;
                    self.king_rift_path = 0;
                    self.queen_alignment = 0;
                    self.bastion_stuck = false;
                }
                // Carry the actual avoided-contact flag through this recovery
                // (not another attack or an ordinary phase transition).
                self.target_missed = next == Move::Open && self.target_missed && self.melee_boss();
                // Arm at a completed enemy attack -> real recovery only.
                // Countered, phase changes and finisher-generated Open do not
                // reset/refresh this one opportunity.
                self.posture.bone_weakpoint = u8::from(
                    self.executioner()
                        && next == Move::Open
                        && matches!(
                            state,
                            Move::Cleave
                                | Move::Windup
                                | Move::AreaWindup
                                | Move::Lunge
                                | Move::CloseSlash(_)
                        ),
                );
                self.target = Action::new(next);
            }
            if self.target.free() && self.mini && self.target_wait <= 0.0 {
                let intent = if self.stalker {
                    self.hunter_next(distance)
                } else if self.tactical_melee_mini() {
                    self.tactical_melee_next(distance)
                } else if self.mage {
                    self.bastion_pressure(self.ash_eater_next(distance), distance)
                } else {
                    self.bastion_pressure(self.mini_next(), distance)
                };
                if let Some((mut pose, mut cue, anchor)) = intent {
                    if self.knight_reactive_cleave(distance, pose) {
                        // Consume once at the decision boundary. Existing
                        // Cleave receives its own entire original warning,
                        // geometry, contact clock, damage and recovery.
                        self.knight_read = KnightRead {
                            reactive_cleave: true,
                            ..Default::default()
                        };
                        pose = Move::Cleave;
                        cue = Cue::CleaveWarning;
                    }
                    // Read a repeated pattern only at the next attack decision;
                    // a previously committed warning cannot be replaced.
                    if self.hunter_reactive_sweep(distance) && pose == Move::Cleave {
                        self.hunter_read = HunterRead {
                            reactive_sweep: true,
                            ..Default::default()
                        };
                    }
                    self.elite_pattern = (self.elite_pattern + 1) % 3;
                    self.target_missed = false;
                    self.target = Action::new(pose);
                    if self.shield && ((pose == Move::Lunge && self.boss_phase >= 2) || anchor) {
                        self.bastion_anchor = Some(self.player_location);
                    }
                    if pose == Move::MeteorRain {
                        self.clear_meteors();
                        self.meteor_centers[0] = Some(self.player_location);
                    }
                    outcome.get_or_insert(cue);
                }
            } else if self.target.free()
                && self.stalker
                && distance <= 2.85
                && self.target_wait <= 0.0
            {
                self.target_missed = false;
                let (pose, cue) = if distance <= CLOSE_DISTANCE {
                    (Move::CloseSlash(1), Cue::CloseWarning(1))
                } else {
                    (Move::Lunge, Cue::LungeWarning)
                };
                self.target = Action::new(pose);
                outcome.get_or_insert(cue);
            } else if self.target.free() && self.elite && self.target_wait <= 0.0 {
                let (pose, cue, reach) = self.elite_next();
                if distance <= reach {
                    self.elite_pattern = (self.elite_pattern + 1) % if self.boss { 4 } else { 3 };
                    self.target_missed = false;
                    self.target = Action::new(pose);
                    if pose == Move::MeteorRain {
                        self.clear_meteors();
                        self.meteor_centers[0] = Some(self.player_location);
                        if self.queen && self.boss_phase == 3 {
                            self.queen_alignment = 1;
                        } else if self.is_king() && self.boss_phase == 3 {
                            self.king_rift_path = 1;
                        }
                    }
                    outcome.get_or_insert(cue);
                }
            } else if self.target.free() && self.mage && distance <= 6.0 && self.target_wait <= 0.0
            {
                self.target = Action::new(Move::Cast);
                outcome.get_or_insert(Cue::CastWarning);
            } else if self.target.free()
                && self.shield
                && (distance <= 2.15
                    || (self.mini
                        && self.class == FighterClass::Archer
                        && self.shield_pattern % 3 == 0
                        && distance <= 5.5))
                && self.target_wait <= 0.0
            {
                let (pose, cue) = match self.shield_pattern % 3 {
                    0 => (Move::Guard, Cue::ShieldRaise),
                    1 => (Move::Windup, Cue::Windup),
                    _ => (Move::AreaWindup, Cue::AreaWindup),
                };
                self.shield_pattern = (self.shield_pattern + 1) % 3;
                self.target = Action::new(pose);
                outcome.get_or_insert(cue);
            } else if self.target.free()
                && !self.stalker
                && !self.elite
                && !self.shield
                && !self.mage
                && distance <= 1.9
                && self.target_wait <= 0.0
            {
                let pose = if self.next_area {
                    Move::AreaWindup
                } else {
                    Move::Windup
                };
                self.next_area = !self.next_area;
                self.target = Action::new(pose);
                if outcome.is_none() {
                    outcome = Some(if pose == Move::AreaWindup {
                        Cue::AreaWindup
                    } else {
                        Cue::Windup
                    });
                }
            }
        }
        if self.target.pose != Move::Cleave {
            self.hunter_read.reactive_sweep = false;
            self.knight_read.reactive_cleave = false;
        }
        if self.won || self.lost {
            self.posture = Posture::default();
            self.hunter_read = HunterRead::default();
            self.knight_read = KnightRead::default();
            self.class_chain = ClassChain::default();
        } else {
            if self.boss_phase != phase_before {
                self.class_chain = ClassChain::default();
            }
            if matches!(outcome, Some(Cue::Hurt(_))) {
                self.chain_reset_progress();
            }
        }
        if !self.won
            && !self.lost
            && self.boss_phase == phase_before
            && self.earn_posture(posture_gain)
        {
            outcome = Some(Cue::StanceBreak);
        }
        if self.target.pose != Move::Open
            || self.boss_phase != phase_before
            || self.won
            || self.lost
        {
            self.posture.bone_weakpoint = 0;
        }
        if self.won
            || self.lost
            || self.boss_phase != phase_before
            || !matches!(self.target.pose, Move::Open | Move::MeteorRain)
            || (self.target.pose == Move::Open && self.queen_alignment != 16)
            || (self.target.pose == Move::MeteorRain && self.queen_alignment == 16)
        {
            self.queen_alignment = 0;
        }
        if self.won || self.lost || self.boss_phase != phase_before {
            self.king_core = false;
            self.king_rift_path = 0;
        } else if self.target.pose != Move::MeteorRain
            && !(self.king_core && self.target.pose == Move::Open)
        {
            self.king_rift_path = 0;
        }
        if self.player.pose != Move::Heavy {
            self.rage_surge = false;
        }
        if let Some(cue) = outcome {
            self.signal(cue);
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn neutral_roll_retreats_directional_roll_keeps_input() {
        assert_eq!(dodge_heading([0., 0.], [0., -1.], [0., -1.]), [-0., 1.]);
        assert_eq!(dodge_heading([1., 0.], [0., -1.], [0., -1.]), [1., 0.]);
        assert_eq!(dodge_heading([0., 0.], [0., 0.], [1., 0.]), [-1., -0.]);
    }

    #[test]
    fn roll_covers_3_2_meters_with_the_same_eased_timing() {
        assert_eq!(roll_distance(0.0), 0.0);
        assert!((roll_distance(DODGE_MOVEMENT * 0.5) - 1.6).abs() < 0.00001);
        assert!((roll_distance(DODGE_MOVEMENT) - 3.2).abs() < 0.00001);
        assert_eq!(roll_distance(1.0), roll_distance(DODGE_MOVEMENT));
        let times = [0.0, 0.013, 0.063, 0.20, 0.37, 0.619, 0.667, 0.72];
        let steps: Vec<_> = times
            .windows(2)
            .map(|pair| roll_distance(pair[1]) - roll_distance(pair[0]))
            .collect();
        assert!(steps.iter().all(|step| *step >= 0.0));
        assert!((steps.iter().sum::<f32>() - 3.2).abs() < 0.00001);
    }

    use super::*;
    fn run(d: &mut Duel, frames: usize, range: f32, facing: f32) {
        for _ in 0..frames {
            d.tick(0.01, range, facing);
        }
    }
    const LIGHT: Keys = Keys {
        light: true,
        parry: false,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const PARRY: Keys = Keys {
        light: false,
        parry: true,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const DASH: Keys = Keys {
        light: false,
        parry: false,
        dash: true,
        dodge: false,
        heavy: false,
    };

    #[test]
    fn riposte_requires_parry_and_boosts_only_one_landed_hit() {
        let start = || {
            let mut duel = Duel::equipped(false, Gear::Fang).with_technique(Technique::Riposte);
            duel.target = Action::new(Move::Windup);
            duel.target.elapsed = 0.43;
            duel.input(PARRY);
            run(&mut duel, 16, 1.3, 1.0);
            assert_eq!(duel.cue, Cue::Parry);
            assert!(duel.riposte_left > 2.9);
            run(&mut duel, 36, 1.3, 1.0);
            duel
        };
        let mut duel = start();
        duel.input(LIGHT);
        run(&mut duel, 63, 2.1, 1.0); // A miss must not spend the bonus.
        assert!(duel.riposte_left > 0.0);
        duel.input(LIGHT);
        run(&mut duel, 27, 1.3, 1.0);
        assert_eq!(duel.cue, Cue::Light(1, 32)); // 16 + 4 talisman + 12 technique.
        assert_eq!(duel.riposte_left, 0.0);
        duel.target = Action::default();
        duel.target_wait = 5.0;
        duel.input(LIGHT);
        run(&mut duel, 63, 1.3, 1.0);
        assert_eq!(duel.target_hp, MAX_TARGET_HP - 32 - 24);

        let mut expired = start();
        run(&mut expired, 300, 2.4, 1.0);
        expired.input(LIGHT);
        run(&mut expired, 27, 1.3, 1.0);
        assert_eq!(expired.cue, Cue::Light(1, 20));

        let mut restarted = start();
        restarted.restart();
        assert_eq!(restarted.technique, Technique::Riposte);
        assert_eq!(restarted.gear, Gear::Fang);
        assert_eq!(restarted.riposte_left, 0.0);
    }

    #[test]
    fn chain_cuts_active_heavy_cooldown_only_when_dash_connects() {
        let simulate = |technique, dash_distance| {
            let mut duel = Duel::new(false).with_technique(technique);
            duel.target_wait = 5.0;
            duel.input(Keys {
                heavy: true,
                ..Default::default()
            });
            run(&mut duel, 100, 2.6, 1.0);
            assert_eq!(duel.target_hp, MAX_TARGET_HP - u16::from(HEAVY_DAMAGE));
            duel.input(DASH);
            run(&mut duel, 28, dash_distance, 1.0);
            duel
        };
        let baseline = simulate(Technique::Riposte, 1.3);
        let hit = simulate(Technique::FollowThrough, 1.3);
        let miss = simulate(Technique::FollowThrough, 2.1);
        assert_eq!(hit.target_hp, baseline.target_hp);
        assert!((baseline.heavy_left - hit.heavy_left - 3.0).abs() < 0.01);
        assert_eq!(miss.heavy_left, baseline.heavy_left);
        assert_eq!(hit.dash_left, baseline.dash_left);

        let mut ready = Duel::new(false).with_technique(Technique::FollowThrough);
        ready.input(DASH);
        run(&mut ready, 44, 1.3, 1.0);
        assert_eq!(ready.heavy_left, 0.0);
        ready.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(ready.heavy_left, HEAVY_RECHARGE);
        assert_eq!(Technique::from_query("constructor"), Technique::None);
    }

    #[test]
    fn one_press_lands_once_and_combo_needs_buffered_presses() {
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 29, 1.2, 1.0);
        assert_eq!(d.target_hp, 80);
        d.input(LIGHT);
        run(&mut d, 61, 1.2, 1.0);
        assert_eq!(d.target_hp, 60);
        d.input(LIGHT);
        run(&mut d, 67, 1.2, 1.0);
        assert_eq!(d.target_hp, 28);
        run(&mut d, 67, 1.2, 1.0);
        assert_eq!(d.target_hp, 28);
    }

    #[test]
    fn out_of_range_or_turned_away_misses_and_dash_has_cooldown() {
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 65, 2.7, 1.0);
        assert_eq!(d.cue, Cue::Miss);
        d.input(LIGHT);
        run(&mut d, 65, 1.4, -1.0);
        assert_eq!(d.target_hp, 96);
        d.input(DASH);
        run(&mut d, 43, 1.85, 1.0);
        assert_eq!(d.target_hp, 65);
        d.input(DASH);
        assert_ne!(d.player.pose, Move::Dash);
    }

    #[test]
    fn parry_disables_telegraphed_hit_only_in_active_window() {
        let mut on_time = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut on_time, 42, 1.4, 1.0);
        on_time.input(PARRY);
        run(&mut on_time, 20, 1.4, 1.0);
        assert_eq!(on_time.cue, Cue::Parry);
        assert_eq!(on_time.player_hp, 100);
        assert_eq!(on_time.target.pose, Move::Countered);
        let mut early = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        early.input(PARRY);
        run(&mut early, 64, 1.4, 1.0);
        assert_eq!(early.player_hp, 76);
        assert_eq!(early.cue, Cue::Hurt(24));
    }

    #[test]
    fn dodge_has_timed_immunity_and_real_stamina_cost() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let mut d = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut d, 34, 1.4, 1.0);
        d.input(dodge);
        assert_eq!(d.stamina, 74.0);
        run(&mut d, 27, 1.4, 1.0);
        assert_eq!(d.cue, Cue::DodgeAvoided);
        assert_eq!(d.player_hp, 100);
        run(&mut d, 175, 3.0, 1.0);
        assert!(d.stamina > 74.0);
        d.stamina = 10.0;
        d.input(dodge);
        assert_eq!(d.cue, Cue::NoStamina);
        assert!(d.player.free());
        let mut late = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut late, 9, 1.4, 1.0);
        late.input(dodge);
        run(&mut late, 55, 1.4, 1.0);
        assert_eq!(late.player_hp, 76);
    }

    #[test]
    fn emergency_roll_cancels_normal_attack_before_or_after_contact_without_refund() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 8, 1.4, 1.0);
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Dodge);
        assert_eq!(d.stamina, 74.0);
        assert_eq!(d.dodge_left, DODGE_RECHARGE);
        run(&mut d, 75, 1.4, 1.0);
        assert!(d.player.free());
        assert_eq!(
            d.target_hp, 96,
            "discarded pre-contact attack must never hit"
        );
        // Wait for the real cooldown, then allow one normal contact and discard its combo.
        run(&mut d, 110, 1.4, 1.0);
        d.input(LIGHT);
        d.input(LIGHT);
        run(&mut d, 34, 1.4, 1.0);
        assert_eq!(d.target_hp, 80);
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Dodge);
        run(&mut d, 75, 1.4, 1.0);
        assert_eq!(
            d.target_hp, 80,
            "landed attack must not duplicate and queued combo is gone"
        );
        run(&mut d, 110, 3.0, 1.0);
        d.input(DASH);
        let dash_cd = d.dash_left;
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Dodge);
        assert_eq!(d.dash_left, dash_cd, "roll never refunds Q");
        assert_eq!(d.target_hp, 80);
    }

    #[test]
    fn emergency_c_has_class_cost_and_cancels_only_normal_attacks() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Mage,
            FighterClass::Archer,
        ] {
            let mut d = Duel::default().with_class(class);
            d.target_wait = 5.0;
            if class == FighterClass::Barbarian {
                d.rage = 60;
            }
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            assert!(d.can_cancel_parry());
            let skill_cd = d.heavy_left;
            let rage = d.rage;
            let mana = d.mana;
            d.input(Keys {
                parry: true,
                light: true,
                ..Default::default()
            });
            assert_eq!(d.heavy_left, skill_cd);
            assert_eq!(d.rage, rage, "spent rage remains spent");
            match class {
                FighterClass::Samurai | FighterClass::Barbarian => {
                    assert_eq!(d.player.pose, Move::Parry);
                    assert_eq!(d.stamina, 88.0);
                    assert_eq!(d.parry_left, PARRY_RECHARGE);
                }
                FighterClass::Mage => {
                    assert_eq!(d.player.pose, Move::Parry);
                    assert_eq!(d.mana, mana - 20.0);
                    assert_eq!(d.parry_left, 5.0);
                }
                FighterClass::Archer => {
                    assert_eq!(d.player.pose, Move::Backstep);
                    assert_eq!(d.stamina, 100.0);
                    assert_eq!(d.parry_left, 4.0);
                }
            }
            // Holding C through the action cannot restart its timer, spend
            // resources again, or extend the defense window.
            let (stamina, mana, cooldown, pose) = (d.stamina, d.mana, d.parry_left, d.player.pose);
            for _ in 0..10 {
                d.input(Keys {
                    light: true,
                    parry: true,
                    ..Default::default()
                });
            }
            assert_eq!(
                (d.stamina, d.mana, d.parry_left, d.player.pose),
                (stamina, mana, cooldown, pose)
            );
            assert!(!d.can_cancel_parry());
            run(&mut d, 65, 1.4, 1.0);
            assert_eq!(d.target_hp, MAX_TARGET_HP);
            assert!(d.released_shot.is_none());
            assert!(d.player.free());
            assert!(d.activate_ultimate([0.0, 0.0]));
            d.input(Keys {
                dodge: true,
                parry: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Ultimate(class));
        }
        let mut d = Duel::default().with_class(FighterClass::Samurai);
        d.stamina = 11.0;
        d.input(LIGHT);
        assert!(!d.can_cancel_parry());
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Light(1));
        assert_eq!(d.stamina, 11.0);
        assert_eq!(d.cue, Cue::NoStamina);
    }

    #[test]
    fn heavy_sweep_is_radial_slower_and_breaks_windup() {
        let heavy = Keys {
            heavy: true,
            ..Default::default()
        };
        let mut d = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        d.input(heavy);
        assert_eq!(d.stamina, 100.0);
        run(&mut d, 53, 3.10, -1.0);
        assert_eq!(d.target_hp, 96);
        run(&mut d, 10, 3.10, -1.0);
        assert_eq!(d.target_hp, 81);
        assert_eq!(d.target.pose, Move::Hit);
        assert_eq!(d.cue, Cue::Heavy(HEAVY_DAMAGE));
        run(&mut d, 43, 3.0, -1.0);
        d.input(heavy);
        assert_ne!(d.player.pose, Move::Heavy);
    }

    #[test]
    fn ground_skill_allows_both_timed_and_geometric_dodges_but_not_parry() {
        let area = || Duel {
            target: Action::new(Move::AreaWindup),
            ..Default::default()
        };
        let mut timed = area();
        run(&mut timed, 70, 2.3, 1.0);
        timed.input(Keys {
            dodge: true,
            ..Default::default()
        });
        run(&mut timed, 27, 2.3, 1.0);
        assert_eq!(timed.cue, Cue::DodgeAvoided);
        assert_eq!(timed.player_hp, 100);

        let mut outside = area();
        run(&mut outside, 96, ENEMY_AREA_RADIUS + 0.1, 1.0);
        assert_eq!(outside.cue, Cue::AreaBlast);
        assert_eq!(outside.player_hp, 100);

        let mut guarding = area();
        run(&mut guarding, 77, 2.3, 1.0);
        guarding.input(PARRY);
        run(&mut guarding, 20, 2.3, 1.0);
        assert_eq!(guarding.cue, Cue::Hurt(19));
        assert_eq!(guarding.player_hp, 81);
    }

    #[test]
    fn stalker_has_its_own_lunge_parry_sidestepping_and_retreat() {
        let start = || Duel {
            target_wait: 0.0,
            ..Duel::new(true)
        };
        let mut d = start();
        assert_eq!(d.target_hp, STALKER_HP);
        run(&mut d, 1, 2.5, 1.0);
        assert_eq!(d.cue, Cue::LungeWarning);
        run(&mut d, 51, 1.3, 1.0);
        d.input(PARRY);
        run(&mut d, 20, 1.3, 1.0);
        assert_eq!(d.cue, Cue::Parry);
        run(&mut d, 88, 2.2, 1.0);
        assert_eq!(d.target.pose, Move::Retreat);

        let mut sidestep = start();
        run(&mut sidestep, 1, 2.5, 1.0);
        sidestep.target_bearing = 0.65;
        run(&mut sidestep, 70, 1.3, 1.0);
        assert_eq!(sidestep.cue, Cue::LungeMiss);
        assert_eq!(sidestep.player_hp, 100);
        run(&mut sidestep, 16, 1.3, 1.0);
        assert_eq!(sidestep.target.pose, Move::Open);
        sidestep.target_hp = 14;
        sidestep.input(DASH);
        run(&mut sidestep, 28, 1.3, 1.0);
        assert!(sidestep.won);
    }

    #[test]
    fn both_cooldowns_start_on_use_and_cannot_be_spammed_even_after_a_miss() {
        let heavy = Keys {
            heavy: true,
            ..Default::default()
        };
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        for (keys, skill, seconds) in [(DASH, Move::Dash, 5), (heavy, Move::Heavy, 8)] {
            let mut duel = Duel {
                target_wait: 99.0,
                ..Default::default()
            };
            duel.input(keys);
            assert_eq!(duel.player.pose, skill);
            let remaining = |d: &Duel| {
                if skill == Move::Dash {
                    d.dash_left
                } else {
                    d.heavy_left
                }
            };
            assert_eq!(remaining(&duel), seconds as f32);
            for frame in 1..=seconds * 8 {
                duel.tick(0.125, 10.0, 1.0);
                if frame == 8 {
                    assert_eq!(duel.cue, Cue::Miss);
                    duel.input(LIGHT);
                    assert_eq!(duel.player.pose, Move::Light(1));
                } else if frame == 14 {
                    duel.input(dodge);
                    assert_eq!(duel.player.pose, Move::Dodge);
                } else if frame >= 16 && frame < seconds * 8 {
                    let before = duel.player.pose;
                    duel.input(keys);
                    assert_eq!(duel.player.pose, before);
                }
                assert_eq!(remaining(&duel), seconds as f32 - frame as f32 * 0.125);
                assert_eq!(duel.target_hp, MAX_TARGET_HP);
            }
            assert!(
                duel.player.free(),
                "rejected presses must not queue a following skill"
            );
            duel.input(keys);
            assert_eq!(duel.player.pose, skill);
            assert_eq!(remaining(&duel), seconds as f32);
        }
    }

    #[test]
    fn stalker_range_selects_two_light_hits_or_a_vulnerable_whiff() {
        let start = || Duel {
            target_wait: 0.0,
            ..Duel::new(true)
        };
        let mut close = start();
        run(&mut close, 1, 1.4, 1.0);
        assert_eq!(close.cue, Cue::CloseWarning(1));
        run(&mut close, 58, 1.4, 1.0);
        assert_eq!(close.player_hp, 90);
        assert_eq!(close.target.pose, Move::CloseSlash(2));
        assert_eq!(close.cue, Cue::CloseWarning(2));
        run(&mut close, 54, 1.4, 1.0);
        assert_eq!(close.player_hp, 77);
        let mut missed = start();
        run(&mut missed, 1, 1.4, 1.0);
        run(&mut missed, 59, 2.4, 1.0);
        assert_eq!(missed.target.pose, Move::Open);
        assert_eq!(missed.cue, Cue::StalkerOpen);
        assert_eq!(missed.player_hp, 100);
        missed.input(LIGHT);
        run(&mut missed, 28, 1.4, 1.0);
        assert_eq!(missed.target_hp, STALKER_HP - 16);
        assert_eq!(missed.target.pose, Move::Hit);
    }

    #[test]
    fn seal_sets_starting_and_max_health_and_survives_restart() {
        let mut d = Duel::equipped(true, Gear::Seal);
        assert_eq!(
            (d.player_hp, d.gear.max_hp(), d.target_hp),
            (120, 120, STALKER_HP)
        );
        d.player_hp = 43;
        d.stamina = 18.0;
        d.input(DASH);
        d.restart();
        assert_eq!(d.gear, Gear::Seal);
        assert!(d.stalker);
        assert_eq!(
            (d.player_hp, d.target_hp, d.dash_left, d.stamina),
            (120, STALKER_HP, 0.0, 100.0)
        );
    }

    #[test]
    fn fang_only_improves_each_light_hit() {
        let mut d = Duel {
            target_wait: 99.0,
            ..Duel::equipped(false, Gear::Fang)
        };
        d.input(LIGHT);
        run(&mut d, 29, 1.2, 1.0);
        assert_eq!(d.target_hp, 76);
        d.input(LIGHT);
        run(&mut d, 61, 1.2, 1.0);
        assert_eq!(d.target_hp, 52);
        d.input(LIGHT);
        run(&mut d, 67, 1.2, 1.0);
        assert_eq!(d.target_hp, 16);
        let mut skill = Duel::equipped(false, Gear::Fang);
        skill.input(DASH);
        run(&mut skill, 28, 1.2, 1.0);
        assert_eq!(skill.target_hp, 65);
        skill.restart();
        skill.input(Keys {
            heavy: true,
            ..Default::default()
        });
        run(&mut skill, 62, 3.10, 1.0);
        assert_eq!(skill.target_hp, MAX_TARGET_HP - u16::from(HEAVY_DAMAGE));
    }

    #[test]
    fn amber_roll_cost_and_scout_regeneration_are_independent() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let mut amber = Duel::equipped(false, Gear::Amber);
        amber.stamina = 20.0;
        amber.input(dodge);
        assert_eq!(amber.player.pose, Move::Dodge);
        assert_eq!(amber.stamina, 1.0);
        let mut scout = Duel::equipped(false, Gear::Scout);
        scout.input(dodge);
        assert_eq!(scout.stamina, 74.0);
        scout.stamina_delay = 0.0;
        scout.tick(0.5, 5.0, 1.0);
        assert_eq!(scout.stamina, 94.0);
        amber.stamina_delay = 0.0;
        amber.tick(0.5, 5.0, 1.0);
        assert_eq!(amber.stamina, 15.5);
    }

    #[test]
    fn only_known_gear_ids_apply_and_standard_keeps_old_rules() {
        for (id, gear) in [
            ("seal", Gear::Seal),
            ("fang", Gear::Fang),
            ("amber", Gear::Amber),
            ("scout", Gear::Scout),
        ] {
            assert_eq!(Gear::from_query(id), gear);
            assert_eq!(gear.id(), id);
        }
        for id in ["", "undefined", "SEAL", "seal&fang", "other"] {
            assert_eq!(Gear::from_query(id), Gear::Standard);
        }
        let d = Duel::new(false);
        assert_eq!(
            (d.gear, d.player_hp, d.gear.dodge_cost(), d.gear.regen()),
            (Gear::Standard, 100, 26.0, 29.0)
        );
    }

    #[test]
    fn dodge_cooldown_is_exact_and_amber_only_changes_cost() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        for gear in [Gear::Standard, Gear::Amber] {
            let mut duel = Duel {
                target_wait: 99.0,
                ..Duel::equipped(false, gear)
            };
            duel.input(dodge);
            assert_eq!(duel.dodge_left, DODGE_RECHARGE);
            assert_eq!(duel.player.pose, Move::Dodge);
            assert_eq!(duel.stamina, 100.0 - gear.dodge_cost());
            // Exactly half the lifetime has elapsed; take no second action.
            duel.tick(0.9, 10.0, 1.0);
            let stamina = duel.stamina;
            assert_eq!(duel.dodge_left, 0.9);
            for _ in 0..10 {
                duel.input(dodge);
            }
            assert!(duel.player.free());
            assert_eq!(duel.dodge_left, 0.9);
            assert_eq!(duel.stamina, stamina);
            duel.input(LIGHT);
            assert_eq!(duel.player.pose, Move::Light(1));
            duel.tick(0.9, 10.0, 1.0);
            assert!(
                duel.player.free(),
                "blocked rolls must not queue themselves"
            );
            assert_eq!(duel.dodge_left, 0.0);
            duel.input(dodge);
            assert_eq!(duel.player.pose, Move::Dodge);
            assert_eq!(duel.dodge_left, DODGE_RECHARGE);
            duel.restart();
            assert_eq!(duel.dodge_left, 0.0);
            assert_eq!(duel.gear, gear);
        }
    }

    #[test]
    fn dodging_first_in_place_does_not_cancel_delayed_followup() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let prepare = || {
            let mut duel = Duel::new(true);
            duel.target = Action::new(Move::CloseSlash(1));
            run(&mut duel, 10, 1.4, 1.0);
            duel.input(dodge);
            run(&mut duel, 23, 1.4, 1.0);
            assert_eq!(duel.cue, Cue::DodgeAvoided);
            assert_eq!(duel.player_hp, 100);
            duel
        };

        let mut stayed = prepare();
        run(&mut stayed, 26, 1.4, 1.0);
        assert_eq!(stayed.target.pose, Move::CloseSlash(2));
        run(&mut stayed, 35, 1.4, 1.0);
        assert_eq!(stayed.player_hp, 100, "second contact is delayed");
        stayed.input(dodge);
        assert!(stayed.player.free(), "re-rolling before cooldown must fail");
        run(&mut stayed, 20, 1.4, 1.0);
        assert_eq!(stayed.player_hp, 87);

        let mut parried = prepare();
        run(&mut parried, 61, 1.4, 1.0);
        parried.input(PARRY);
        run(&mut parried, 20, 1.4, 1.0);
        assert_eq!(parried.cue, Cue::Parry);
        assert_eq!(parried.target.pose, Move::Countered);
        assert_eq!(parried.player_hp, 100);

        let mut escaped = prepare();
        run(&mut escaped, 26, 2.40, 1.0);
        assert_eq!(escaped.target.pose, Move::Open);
        assert_eq!(escaped.player_hp, 100);

        let mut final_miss = prepare();
        run(&mut final_miss, 26, 1.4, 1.0);
        run(&mut final_miss, 76, 2.2, 1.0);
        assert_eq!(final_miss.target.pose, Move::Open);
        assert!(final_miss.target.duration() - final_miss.target.elapsed > 0.85);
        final_miss.input(LIGHT);
        run(&mut final_miss, 30, 1.4, 1.0);
        assert_eq!(final_miss.target_hp, STALKER_HP - 16);
    }

    #[test]
    fn win_and_loss_are_terminal_until_reset() {
        let mut win = Duel {
            target_hp: 10,
            ..Default::default()
        };
        win.input(LIGHT);
        run(&mut win, 30, 1.2, 1.0);
        assert!(win.won);
        assert_eq!(win.cue, Cue::Win);
        assert_eq!(win.tick(0.2, 1.0, 1.0), None);
        let mut loss = Duel {
            player_hp: 10,
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut loss, 65, 1.2, 1.0);
        assert!(loss.lost);
        assert_eq!(loss.cue, Cue::Loss);
    }

    #[test]
    fn king_cannot_be_stunlocked_by_ordinary_hits() {
        let mut king = Duel::new(false).with_elite_guard(true).with_boss(true);
        king.target_wait = 0.3;
        king.input(LIGHT);
        run(&mut king, 40, 1.4, 1.0);
        assert!(king.target_hp < BOSS_HP);
        assert_eq!(king.target.pose, Move::AreaWindup);
        run(&mut king, 100, 1.4, 1.0);
        assert!(king.player_hp < MAX_PLAYER_HP);
    }

    #[test]
    fn king_has_three_phases_and_wide_but_low_damage_avoidable_waves() {
        let start = || Duel::new(false).with_elite_guard(true).with_boss(true);
        let mut king = start();
        assert_eq!(king.enemy_hp_max(), BOSS_HP);
        assert_eq!(king.elite_phase(), 1);
        assert_eq!(king.enemy_area_radius(), ENEMY_AREA_RADIUS);
        for (hp, phase, radius) in [(BOSS_HP * 2 / 3 + 4, 2, 4.0), (BOSS_HP / 3 + 4, 3, 4.6)] {
            king.target_hp = hp;
            king.target = Action::new(Move::AreaWindup);
            king.target.elapsed = ENEMY_AREA_CONTACT - LIGHT_CONTACT;
            king.player = Action::new(Move::Light(1));
            king.tick(LIGHT_CONTACT + 0.015, 1.4, 1.0);
            assert_eq!(king.cue, Cue::ElitePhase);
            assert_eq!(king.elite_phase(), phase);
            assert_eq!(king.enemy_area_radius(), radius);
            assert_eq!(king.player_hp, 100, "transition cancels an incoming strike");
        }
        let wave = |distance: f32, dodging: bool| {
            let mut duel = start();
            duel.boss_phase = 3;
            duel.elite_phase_two = true;
            duel.target = Action::new(Move::AreaWindup);
            duel.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
            if dodging {
                duel.player = Action::new(Move::Dodge);
                duel.player.elapsed = 0.2;
            }
            duel.tick(0.02, distance, 1.0);
            duel
        };
        assert_eq!(wave(4.4, false).player_hp, 88);
        assert_eq!(wave(4.7, false).player_hp, 100);
        assert_eq!(wave(4.4, true).cue, Cue::DodgeAvoided);
        king.restart();
        assert!(king.boss);
        assert_eq!(king.elite_phase(), 1);
        assert_eq!(king.target_hp, BOSS_HP);
    }

    #[test]
    fn elite_uses_two_distinct_deterministic_patterns() {
        let start = || Duel {
            target_wait: 0.0,
            ..Duel::new(false).with_elite_guard(true)
        };
        let cues = |mut duel: Duel| {
            let mut list = Vec::new();
            for _ in 0..800 {
                // Step out during a warning and approach again between attacks.
                let distance = if duel.target.free() { 1.58 } else { 3.2 };
                if let Some(
                    cue
                    @ (Cue::Windup | Cue::AreaWindup | Cue::LungeWarning | Cue::CloseWarning(1)),
                ) = duel.tick(0.01, distance, 1.0)
                {
                    list.push(cue);
                }
                if list.len() == 3 {
                    break;
                }
            }
            assert_eq!(duel.player_hp, 100, "visible attacks must permit retreat");
            list
        };
        assert_eq!(start().enemy_hp_max(), ELITE_HP);
        assert!(ELITE_HP > MAX_TARGET_HP);
        assert_eq!(
            cues(start()),
            [Cue::AreaWindup, Cue::Windup, Cue::LungeWarning]
        );
        let mut late = start();
        late.elite_phase_two = true;
        assert_eq!(
            cues(late),
            [Cue::CloseWarning(1), Cue::LungeWarning, Cue::AreaWindup]
        );
        assert!(
            !Duel::new(true).with_elite_guard(true).elite,
            "stalker flag takes precedence"
        );
    }

    #[test]
    fn elite_transition_interrupts_contact_and_then_gives_a_fresh_warning() {
        let mut duel = Duel {
            target_hp: ELITE_PHASE_TWO_HP + 4,
            target: Action::new(Move::AreaWindup),
            ..Duel::new(false).with_elite_guard(true)
        };
        duel.target.elapsed = ENEMY_AREA_CONTACT - 0.007;
        duel.input(LIGHT);
        duel.player.elapsed = LIGHT_CONTACT - 0.005;
        assert_eq!(duel.tick(0.01, 1.35, 1.0), Some(Cue::ElitePhase));
        assert_eq!(duel.player_hp, 100);
        assert_eq!(duel.elite_phase(), 2);
        assert_eq!(duel.target.pose, Move::Open);
        run(&mut duel, 140, 1.35, 1.0);
        assert_eq!(duel.player_hp, 100);
        assert_eq!(duel.cue, Cue::CloseWarning(1));
        assert!(duel.target.elapsed < CLOSE_CONTACT_1);
        run(&mut duel, 108, CLOSE_DISTANCE + 1.0, 1.0);
        assert_eq!(duel.player_hp, 100);
    }

    #[test]
    fn hp_query_clamps_and_standalone_reset_keeps_configuration() {
        for (text, expected) in [
            ("", 120),
            ("junk", 120),
            ("7.8", 120),
            ("-900", 1),
            ("0", 1),
            ("001", 1),
            ("57", 57),
            ("+90", 90),
            ("121", 120),
            ("99999999999999999999999", 120),
        ] {
            let mut d = Duel::equipped(false, Gear::Seal)
                .with_elite_guard(true)
                .with_technique(Technique::Riposte)
                .with_start_hp(text);
            assert_eq!((d.player_hp, d.gear.max_hp()), (expected, 120), "{text}");
            d.player_hp = 0;
            d.elite_phase_two = true;
            d.lost = true;
            d.restart();
            assert_eq!((d.player_hp, d.target_hp), (expected, ELITE_HP));
            assert_eq!(d.technique, Technique::Riposte);
            assert_eq!(d.gear, Gear::Seal);
            assert_eq!(d.elite_phase(), 1);
            assert!(!d.lost);
        }
    }

    #[test]
    fn elite_victory_keeps_remnant_hp_and_defeat_emits_only_once() {
        let mut win = Duel {
            target_hp: 8,
            ..Duel::new(false).with_elite_guard(true).with_start_hp("63")
        };
        win.input(LIGHT);
        assert_eq!(win.tick(0.27, 1.2, 1.0), Some(Cue::Win));
        assert_eq!(win.player_hp, 63);
        assert_eq!(win.tick(1.0, 1.2, 1.0), None);
        let mut loss = Duel {
            target: Action::new(Move::AreaWindup),
            ..Duel::new(false).with_elite_guard(true).with_start_hp("11")
        };
        assert_eq!(loss.tick(1.0, 1.2, 1.0), Some(Cue::Loss));
        assert_eq!(loss.player_hp, 0);
        assert_eq!(loss.tick(1.0, 1.2, 1.0), None);
    }
}

#[cfg(test)]
mod equipment_tests {
    use super::*;
    fn tick(d: &mut Duel, frames: usize, distance: f32) {
        for _ in 0..frames {
            d.tick(0.01, distance, 1.0);
        }
    }
    #[test]
    fn storm_sweep_extends_reach_and_rewards_connected_hits_only() {
        let sweep = |weapon, distance| {
            let mut d = Duel::new(false)
                .with_technique(Technique::FollowThrough)
                .with_equipment(weapon, Armor::Ronin);
            d.target_wait = 10.0;
            d.dash_left = 4.0;
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            tick(&mut d, 62, distance);
            d
        };
        let plain = sweep(Weapon::Katana, 3.5);
        let storm = sweep(Weapon::Storm, 3.5);
        let miss = sweep(Weapon::Storm, 3.9);
        assert_eq!(plain.target_hp, MAX_TARGET_HP);
        assert_eq!(storm.target_hp, MAX_TARGET_HP - 12);
        assert_eq!(miss.target_hp, MAX_TARGET_HP);
        assert!((miss.dash_left - storm.dash_left - 2.0).abs() < 0.01);
        assert_eq!(storm.heavy_left, miss.heavy_left);
        let mut d = storm;
        tick(&mut d, 150, 2.0);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        let before = d.heavy_left;
        tick(&mut d, 26, 1.6);
        assert_eq!(d.cue, Cue::Dash(31));
        assert!((before - d.heavy_left - 3.26).abs() < 0.02);
        d.restart();
        assert_eq!(d.weapon, Weapon::Storm);
        assert_eq!(d.technique, Technique::FollowThrough);
    }
    #[test]
    fn guard_armor_changes_direct_damage_stamina_and_parry_not_area() {
        let mut d = Duel::equipped(false, Gear::Amber).with_equipment(Weapon::Katana, Armor::Guard);
        d.target_wait = 10.0;
        d.input(Keys {
            dodge: true,
            ..Default::default()
        });
        assert_eq!(d.stamina, 75.0);
        assert_eq!(d.dodge_left, DODGE_RECHARGE);
        tick(&mut d, 75, 4.0);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.43;
        d.stamina = 50.0;
        d.stamina_delay = 1.0;
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        tick(&mut d, 16, 1.3);
        assert_eq!(d.cue, Cue::Parry);
        assert_eq!(d.stamina, 66.0);
        tick(&mut d, 100, 4.0);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        tick(&mut d, 2, 1.3);
        assert_eq!(d.cue, Cue::Hurt(21));
        tick(&mut d, 50, 4.0);
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = 0.92;
        tick(&mut d, 2, 1.3);
        assert_eq!(d.cue, Cue::Hurt(19));
        assert_eq!(d.player_hp, 60);
        d.restart();
        assert_eq!(d.armor, Armor::Guard);
        assert_eq!(Armor::from_query("constructor"), Armor::Ronin);
        assert_eq!(Weapon::from_query("unknown"), Weapon::Katana);
    }
}

#[cfg(test)]
mod ng_tests {
    use super::*;
    #[test]
    fn ng_scales_enemies_and_preserves_old_combat() {
        for cycle in 0..=MAX_NG {
            let guard = Duel::new(false).with_cycle(cycle);
            let stalker = Duel::new(true).with_cycle(cycle);
            let elite = Duel::new(false).with_elite_guard(true).with_cycle(cycle);
            let king = Duel::new(false)
                .with_elite_guard(true)
                .with_boss(true)
                .with_cycle(cycle);
            assert_eq!(guard.target_hp, 96 + 12 * u16::from(cycle));
            assert_eq!(stalker.target_hp, 78 + 12 * u16::from(cycle));
            assert_eq!(elite.target_hp, 144 + 16 * u16::from(cycle));
            assert_eq!(king.target_hp, BOSS_HP + BOSS_NG_HP * u16::from(cycle));
            assert_eq!(king.enemy_hp_max(), king.target_hp);
            assert_eq!(king.player_hp, 100);
        }
        let mut d = Duel::new(false).with_cycle(3);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.tick(0.02, 1.3, 1.0);
        assert_eq!(d.cue, Cue::Hurt(30));
        d.restart();
        assert_eq!(d.cycle, 3);
        assert_eq!(d.target_hp, 132);
        assert_eq!(
            Duel::new(false)
                .with_elite_guard(true)
                .with_boss(true)
                .with_cycle(255)
                .target_hp,
            BOSS_HP + BOSS_NG_HP * 4
        );
    }

    #[test]
    fn ng_boss_and_elite_thresholds_scale_with_maximum_health() {
        let mut king = Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_cycle(4);
        for (hp, phase, radius) in [
            (king.enemy_hp_max() * 2 / 3 + 4, 2, 4.0),
            (king.enemy_hp_max() / 3 + 4, 3, 4.6),
        ] {
            king.target_hp = hp;
            king.target = Action::new(Move::AreaWindup);
            king.target.elapsed = ENEMY_AREA_CONTACT - LIGHT_CONTACT;
            king.player = Action::new(Move::Light(1));
            king.tick(LIGHT_CONTACT + 0.015, 1.4, 1.0);
            assert_eq!(king.cue, Cue::ElitePhase);
            assert_eq!(king.elite_phase(), phase);
            assert_eq!(king.enemy_area_radius(), radius);
        }
        let mut elite = Duel::new(false).with_elite_guard(true).with_cycle(4);
        elite.target_hp = 115;
        elite.player = Action::new(Move::Light(1));
        elite.tick(LIGHT_CONTACT + 0.01, 1.3, 1.0);
        assert_eq!(elite.elite_phase(), 2);
    }
}

#[cfg(test)]
mod new_technique_tests {
    use super::*;
    fn run(d: &mut Duel, frames: usize, distance: f32) {
        for _ in 0..frames {
            d.tick(0.01, distance, 1.0);
        }
    }
    fn dodge_test(technique: Technique, distance: f32) -> Duel {
        let mut d = Duel::new(false).with_technique(technique);
        d.target_wait = 10.0;
        d.dash_left = 4.0;
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.36;
        d.input(Keys {
            dodge: true,
            ..Default::default()
        });
        run(&mut d, 23, distance);
        d
    }
    #[test]
    fn wind_step_needs_iframe_and_boosts_one_landed_dash() {
        let mut hit = dodge_test(Technique::WindStep, 1.3);
        let miss = dodge_test(Technique::WindStep, 3.0);
        let plain = dodge_test(Technique::None, 1.3);
        assert_eq!(hit.cue, Cue::DodgeAvoided);
        assert!(hit.wind_left > 3.9);
        assert!((plain.dash_left - hit.dash_left - 2.0).abs() < 0.01);
        assert_eq!(miss.wind_left, 0.0);
        assert_eq!(plain.wind_left, 0.0);
        assert_eq!(hit.dodge_left, plain.dodge_left);
        run(&mut hit, 190, 2.4);
        hit.target_wait = 10.0;
        assert!(hit.wind_left > 0.0 && hit.dash_left <= 0.0);
        hit.input(Keys {
            dash: true,
            ..Default::default()
        });
        run(&mut hit, 26, 1.3);
        assert_eq!(hit.cue, Cue::Dash(41));
        assert_eq!(hit.wind_left, 0.0);
        let mut expiry = dodge_test(Technique::WindStep, 1.3);
        run(&mut expiry, 420, 4.0);
        assert_eq!(expiry.wind_left, 0.0);
        expiry.restart();
        assert_eq!(expiry.technique, Technique::WindStep);
    }
    #[test]
    fn crimson_mark_target_context_preserves_player_sequence_and_independent_victims() {
        let mut d = Duel::new(false)
            .with_technique(Technique::CrimsonMark)
            .with_equipment(Weapon::Storm, Armor::Ronin)
            .with_cards(Cards::from_query("echo"));
        let mut a = TargetMarks::default();
        let mut b = a;
        // A connected player sequence still counts once per successful X;
        // the mark is assigned to the actual recipient of the third hit.
        d.confirmed_crimson_contact_on(Cue::Light(1, 16), &mut a);
        d.confirmed_crimson_contact_on(Cue::Light(2, 20), &mut b);
        d.confirmed_crimson_contact_on(Cue::Light(3, 32), &mut b);
        assert_eq!(d.combo_hits, 3);
        assert!(!a.crimson_marked());
        assert_eq!(b.crimson_left, 6.);
        assert_eq!(d.heavy_contact_damage(a.crimson_marked()), 9);
        assert_eq!(d.heavy_contact_damage(b.crimson_marked()), 17);
        // Hitting A cannot clear B's mark, which independently expires.
        d.confirmed_crimson_contact_on(Cue::Heavy(9), &mut a);
        b.advance_crimson(0.5);
        assert_eq!(b.crimson_left, 5.5);
        d.confirmed_crimson_contact_on(Cue::Heavy(17), &mut b);
        assert!(!b.crimson_marked());
        assert_eq!(d.heavy_contact_damage(b.crimson_marked()), 9);
        // Existing flat Duel state was never mutated by other targets.
        assert_eq!(d.mark_left, 0.);
    }

    #[test]
    fn crimson_heavy_base_precedes_card_forge_and_critical_and_miss_does_not_consume() {
        let mut d = Duel::new(false)
            .with_technique(Technique::CrimsonMark)
            .with_equipment(Weapon::Storm, Armor::Ronin)
            .with_cards(Cards::from_query("echo"))
            .with_forge("3", "0")
            .with_talents(Talents::from_query("3072"));
        d.target_wait = 10.;
        d.mark_left = 5.;
        d.crit_hits = 2;
        d.player = Action::new(Move::Heavy);
        d.player.elapsed = HEAVY_CONTACT - 0.01;
        assert_eq!(d.tick(0.02, 6., 1.), Some(Cue::Miss));
        assert!(d.mark_left > 0.);
        assert_eq!(d.crit_hits, 2);
        d.player = Action::new(Move::Heavy);
        d.player.elapsed = HEAVY_CONTACT - 0.01;
        // Storm 12 + mark 8 - Echo 3 + forge 6; critical skill ×2.
        assert_eq!(d.tick(0.02, 1.5, 1.), Some(Cue::Heavy(46)));
        assert_eq!(d.crit_hits, 0);
        assert_eq!(d.mark_left, 0.);
    }

    #[test]
    fn crimson_mark_requires_three_connected_hits_and_detonates_once() {
        let combo = |middle_reach| {
            let mut d = Duel::new(false)
                .with_technique(Technique::CrimsonMark)
                .with_equipment(Weapon::Storm, Armor::Ronin);
            d.target_wait = 10.0;
            d.target_hp = 200;
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            run(&mut d, 30, 1.3);
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            run(&mut d, 33, 1.3);
            assert_eq!(d.player.pose, Move::Light(2));
            run(&mut d, 30, middle_reach);
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            run(&mut d, 36, middle_reach);
            assert_eq!(d.player.pose, Move::Light(3));
            run(&mut d, 28, 1.3);
            d
        };
        let mut d = combo(1.3);
        assert!(d.mark_left > 5.9);
        assert_eq!(d.target_hp, 132);
        assert_eq!(combo(3.0).mark_left, 0.0);
        run(&mut d, 50, 2.6);
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        run(&mut d, 61, 3.5);
        assert_eq!(d.cue, Cue::Heavy(20));
        assert_eq!(d.mark_left, 0.0);
        assert_eq!(d.target_hp, 112);
        assert!(d.heavy_left > 7.0);
        let mut miss = combo(1.3);
        run(&mut miss, 50, 4.5);
        miss.input(Keys {
            heavy: true,
            ..Default::default()
        });
        run(&mut miss, 61, 4.5);
        assert_eq!(miss.cue, Cue::Miss);
        assert!(miss.mark_left > 0.0);
        assert!(miss.heavy_left > 7.0);
        run(&mut miss, 600, 4.5);
        assert_eq!(miss.mark_left, 0.0);
        miss.restart();
        assert_eq!(miss.mark_left, 0.0);
        assert_eq!(miss.combo_hits, 0);
    }
}

#[cfg(test)]
mod shield_event_tests {
    use super::*;
    fn tick(d: &mut Duel, frames: usize, distance: f32) {
        for _ in 0..frames {
            d.tick(0.01, distance, 1.0);
        }
    }
    fn shield() -> Duel {
        let mut d = Duel::new(false).with_shield(true);
        d.target = Action::new(Move::Guard);
        d.target_wait = 10.0;
        d
    }
    #[test]
    fn shield_blocks_front_but_not_sweep_or_flank() {
        let mut d = shield().with_technique(Technique::FollowThrough);
        d.heavy_left = 4.0;
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        tick(&mut d, 26, 1.3);
        assert_eq!(d.target_hp, SHIELD_HP);
        assert_eq!(d.cue, Cue::ShieldBlock);
        assert!(d.dash_left > 4.5);
        assert!(
            d.heavy_left > 3.5,
            "blocked Q cannot trigger follow-through"
        );
        let mut light = shield().with_technique(Technique::CrimsonMark);
        light.input(Keys {
            light: true,
            ..Default::default()
        });
        tick(&mut light, 26, 1.3);
        assert_eq!(light.cue, Cue::ShieldBlock);
        assert_eq!(light.combo_hits, 0);
        let mut heavy = shield();
        heavy.input(Keys {
            heavy: true,
            ..Default::default()
        });
        tick(&mut heavy, 61, 1.3);
        assert_eq!(heavy.target_hp, SHIELD_HP - 15);
        assert_eq!(heavy.cue, Cue::ShieldBreak);
        assert_eq!(heavy.target.pose, Move::Open);
        let mut flank = shield();
        flank.target_bearing = -1.0;
        flank.input(Keys {
            light: true,
            ..Default::default()
        });
        tick(&mut flank, 26, 1.3);
        assert_eq!(flank.target_hp, SHIELD_HP - 16);
        let mut ng = shield().with_cycle(4);
        assert_eq!(ng.target_hp, 168);
        ng.restart();
        assert!(ng.shield);
        assert_eq!(ng.target_hp, 168);
    }
    #[test]
    fn shield_has_guard_then_slash_then_area_pattern() {
        let mut d = Duel::new(false).with_shield(true);
        d.target_wait = 0.0;
        d.tick(0.01, 1.7, 1.0);
        assert_eq!(d.target.pose, Move::Guard);
        tick(&mut d, 160, 1.7);
        assert_eq!(d.target.pose, Move::Windup);
        tick(&mut d, 155, 1.7);
        assert_eq!(d.target.pose, Move::AreaWindup);
    }
    #[test]
    fn ash_trades_dash_for_faster_sweep_without_changing_damage_or_roll() {
        let mut d = Duel::equipped(false, Gear::from_query("ash"));
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.heavy_left, 6.5);
        assert_eq!(d.heavy_damage(), 15);
        tick(&mut d, 100, 4.0);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.dash_left, 6.5);
        assert_eq!(d.dodge_cost(), 26.0);
        d.restart();
        assert_eq!(d.gear, Gear::Ash);
    }
}

#[cfg(test)]
mod mage_tests {
    use super::*;
    fn mage() -> Duel {
        let mut d = Duel::new(false).with_mage(true);
        d.target_wait = 10.0;
        d.target = Action::new(Move::Cast);
        d.target.elapsed = CAST_CONTACT - 0.01;
        d
    }
    #[test]
    fn mage_spell_uses_anchored_circle_not_distance_to_caster() {
        let mut hit = mage();
        hit.hazard_distance = 1.3;
        hit.tick(0.02, 5.0, 1.0);
        assert_eq!(hit.player_hp, 82);
        assert_eq!(hit.cue, Cue::Hurt(18));
        let mut miss = mage();
        miss.hazard_distance = 1.66;
        miss.tick(0.02, 1.2, 1.0);
        assert_eq!(miss.player_hp, 100);
        assert_eq!(miss.cue, Cue::CastMiss);
        let mut parry = mage();
        parry.hazard_distance = 0.0;
        parry.player = Action::new(Move::Parry);
        parry.player.elapsed = 0.1;
        parry.tick(0.02, 4.0, 1.0);
        assert_eq!(parry.player_hp, 82);
        let mut dodge = mage();
        dodge.hazard_distance = 0.8;
        dodge.player = Action::new(Move::Dodge);
        dodge.player.elapsed = 0.2;
        dodge.technique = Technique::WindStep;
        dodge.tick(0.02, 4.0, 1.0);
        assert_eq!(dodge.player_hp, 100);
        assert_eq!(dodge.cue, Cue::DodgeAvoided);
        assert!(dodge.wind_left > 3.9);
    }
    #[test]
    fn mage_casts_at_range_and_sweep_interrupts_but_light_does_not() {
        let mut d = Duel::new(false).with_mage(true);
        d.target_wait = 0.0;
        d.tick(0.01, 5.0, 1.0);
        assert_eq!(d.target.pose, Move::Cast);
        assert_eq!(d.cue, Cue::CastWarning);
        d.target.elapsed = 0.70;
        d.player = Action::new(Move::Heavy);
        d.player.elapsed = HEAVY_CONTACT - 0.01;
        d.hazard_distance = 0.0;
        d.tick(0.02, 2.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert_eq!(d.cue, Cue::CastInterrupted);
        assert_eq!(d.target_hp, MAGE_HP - 15);
        let mut light = mage();
        light.target.elapsed = 0.40;
        light.player = Action::new(Move::Light(1));
        light.player.elapsed = LIGHT_CONTACT - 0.01;
        light.tick(0.02, 1.3, 1.0);
        assert_eq!(light.target.pose, Move::Cast);
        let mut ng = Duel::new(false).with_mage(true).with_cycle(4);
        assert_eq!(ng.target_hp, 130);
        ng.restart();
        assert!(ng.mage);
        assert_eq!(ng.target_hp, 130);
    }
}

#[cfg(test)]
mod barbarian_tests {
    use super::*;
    fn tick(d: &mut Duel, frames: usize, distance: f32) {
        for _ in 0..frames {
            d.tick(0.01, distance, 1.0);
        }
    }
    #[test]
    fn barbarian_is_a_distinct_class_with_sanitized_weapons_and_hp() {
        let mut d = Duel::equipped(false, Gear::Seal)
            .with_class(FighterClass::Barbarian)
            .with_equipment(Weapon::Storm, Armor::Guard)
            .with_technique(Technique::Riposte)
            .with_start_hp("139");
        assert_eq!(d.max_hp(), 140);
        assert_eq!(d.player_hp, 139);
        assert_eq!(d.weapon, Weapon::Axe);
        assert_eq!(d.technique, Technique::None);
        d.target_wait = 10.0;
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        tick(&mut d, 26, 1.3);
        assert_eq!(d.cue, Cue::Light(1, 22));
        assert_eq!(d.rage, 15);
        d.restart();
        assert_eq!(d.class, FighterClass::Barbarian);
        assert_eq!(d.player_hp, 139);
        assert_eq!(d.rage, 0);
        let sam = Duel::new(false)
            .with_class(FighterClass::Samurai)
            .with_equipment(Weapon::Maul, Armor::Ronin)
            .with_technique(Technique::Berserk);
        assert_eq!(sam.weapon, Weapon::Katana);
        assert_eq!(sam.technique, Technique::None);
        assert_eq!(sam.max_hp(), 100);
    }
    #[test]
    fn block_mitigates_but_does_not_parry_and_rage_surge_spends_on_use() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Barbarian)
            .with_technique(Technique::Berserk);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.43;
        d.target_wait = 10.0;
        d.rage = 25;
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        tick(&mut d, 16, 1.3);
        assert_eq!(d.cue, Cue::Block(8));
        assert_eq!(d.player_hp, 112);
        assert_eq!(d.rage, 65);
        assert_eq!(d.target.pose, Move::Windup);
        tick(&mut d, 40, 4.0);
        d.target_wait = 10.0;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.rage, 5);
        assert!(d.rage_surge);
        tick(&mut d, 61, 3.0);
        assert_eq!(d.cue, Cue::Heavy(28));
        assert_eq!(d.target_hp, 68);
        let mut miss = Duel::new(false).with_class(FighterClass::Barbarian);
        miss.rage = 60;
        miss.target_wait = 10.0;
        miss.input(Keys {
            heavy: true,
            ..Default::default()
        });
        tick(&mut miss, 100, 6.0);
        assert_eq!(miss.rage, 0);
        assert!(!miss.rage_surge);
        assert_eq!(miss.target_hp, 96);
        assert!(miss.heavy_left > 6.9);
        let mut area = Duel::new(false).with_class(FighterClass::Barbarian);
        area.target = Action::new(Move::AreaWindup);
        area.target.elapsed = ENEMY_AREA_CONTACT - 0.1;
        area.input(Keys {
            parry: true,
            ..Default::default()
        });
        tick(&mut area, 12, 1.3);
        assert_eq!(area.cue, Cue::Hurt(19));
        assert_eq!(area.rage, 10);
    }
}

#[cfg(test)]
mod archer_tests {
    use super::*;
    fn archer() -> Duel {
        Duel::equipped(false, Gear::Standard).with_class(FighterClass::Archer)
    }
    #[test]
    fn projectiles_have_swept_collision_and_miss_off_axis() {
        assert!(arrow_intersects([0., 0.], [8., 0.], [4., 0.25], 0.44));
        assert!(!arrow_intersects([0., 0.], [8., 0.], [4., 0.75], 0.44));
        assert!(!arrow_intersects([0., 0.], [3., 0.], [4., 0.], 0.44));
    }
    #[test]
    fn bow_release_is_not_damage_until_a_projectile_connects() {
        let mut d = archer()
            .with_technique(Technique::EagleEye)
            .with_equipment(Weapon::Longbow, Armor::Ronin);
        assert_eq!(d.max_hp(), 90);
        assert_eq!(d.shot_range(), 9.0);
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        d.tick(0.20, 4., 1.);
        assert_eq!(d.released_shot, None);
        d.tick(0.05, 4., 1.);
        assert_eq!(
            d.released_shot, None,
            "Longbow trades a longer draw for reach and damage"
        );
        assert!((d.player.shot_contact(Shot::Normal) - 0.34).abs() < 0.001);
        d.tick(0.10, 4., 1.);
        assert_eq!(d.released_shot.take(), Some(Shot::Normal));
        assert_eq!(d.target_hp, MAX_TARGET_HP);
        d.dash_left = 6.0;
        d.ranged_hit = Some((Shot::Normal, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Normal, 12)));
        assert_eq!(d.target_hp, MAX_TARGET_HP - 12);
        assert!(d.dash_left < 5.2);
        d.tick(0.05, 4., 1.);
        assert_eq!(d.released_shot, None);
        assert_eq!(d.target_hp, MAX_TARGET_HP - 12);
    }
    #[test]
    fn piercing_breaks_shield_but_normal_and_volley_do_not() {
        let mut d = archer()
            .with_shield(true)
            .with_technique(Technique::ArrowChain);
        d.target = Action::new(Move::Guard);
        d.ranged_hit = Some((Shot::Normal, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::ShieldBlock));
        d.ranged_hit = Some((Shot::Volley, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::ShieldBlock));
        assert_eq!(d.target_hp, SHIELD_HP);
        d.heavy_left = 8.;
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::ShieldBreak));
        assert_eq!(d.target_hp, SHIELD_HP - 43);
        assert!(d.heavy_left < 5.);
    }
    #[test]
    fn shots_and_backstep_have_real_cooldowns_and_class_restrictions() {
        let mut d = archer()
            .with_equipment(Weapon::Axe, Armor::Ronin)
            .with_technique(Technique::Berserk);
        assert_eq!(d.weapon, Weapon::Recurve);
        assert_eq!(d.technique, Technique::None);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
        assert_eq!(d.dash_left, 6.5);
        d.tick(1.0, 6., 1.);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert!(d.player.free());
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Backstep);
        assert_eq!(d.parry_left, 4.);
        d.tick(0.5, 6., 1.);
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        assert!(d.player.free());
    }
}

#[cfg(test)]
mod set_tests {
    use super::*;
    fn kit(piece: SetPiece) -> Kit {
        Kit {
            head: piece,
            hands: piece,
            feet: piece,
        }
    }
    #[test]
    fn guard_set_reduces_direct_damage_and_returns_stamina() {
        let mut d = Duel::new(false)
            .with_equipment(Weapon::Katana, Armor::Guard)
            .with_kit(kit(SetPiece::Guard));
        assert_eq!(d.set_count(SetPiece::Guard), 4);
        assert_eq!(d.direct_reduction(), 6);
        assert_eq!(d.normal_bonus(), 2);
        assert_eq!(d.dodge_cost(), 30.0);
        d.target = Action::new(Move::Windup);
        d.stamina = 50.0;
        d.stamina_delay = 1.5;
        assert_eq!(d.tick(0.58, 1.4, 1.0), Some(Cue::Hurt(18)));
        assert_eq!(d.stamina, 62.0);
        assert_eq!(d.player_hp, 82);
        d.restart();
        assert_eq!(d.kit, kit(SetPiece::Guard));
    }
    #[test]
    fn wind_set_rewards_timed_dodge_not_cooldown_spam() {
        let mut d = Duel::new(false)
            .with_equipment(Weapon::Katana, Armor::Wind)
            .with_kit(kit(SetPiece::Wind));
        assert_eq!(d.set_count(SetPiece::Wind), 4);
        assert_eq!(d.regen(), 41.0);
        assert_eq!(d.dodge_cost(), 19.0);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.34;
        d.heavy_left = 5.0;
        d.input(Keys {
            dodge: true,
            ..Default::default()
        });
        assert_eq!(d.dodge_left, DODGE_RECHARGE);
        assert_eq!(d.tick(0.24, 1.4, 1.0), Some(Cue::DodgeAvoided));
        assert_eq!(d.player_hp, 100);
        assert!((d.heavy_left - 2.26).abs() < 0.001);
        assert!((d.dodge_left - 1.56).abs() < 0.001);
        let mut miss = Duel::new(false)
            .with_equipment(Weapon::Katana, Armor::Wind)
            .with_kit(kit(SetPiece::Wind));
        miss.heavy_left = 5.0;
        miss.input(Keys {
            dodge: true,
            ..Default::default()
        });
        miss.tick(0.24, 5.0, 1.0);
        assert!((miss.heavy_left - 4.76).abs() < 0.001);
    }
    #[test]
    fn wind_bracers_reward_only_actual_hits() {
        let mut d = Duel::new(false).with_kit(Kit {
            hands: SetPiece::Wind,
            ..Default::default()
        });
        d.target_wait = 10.0;
        d.heavy_left = 5.0;
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        d.tick(0.26, 1.5, 1.0);
        assert!((d.heavy_left - 4.39).abs() < 0.001);
        let mut miss = Duel::new(false).with_kit(Kit {
            hands: SetPiece::Wind,
            ..Default::default()
        });
        miss.heavy_left = 5.0;
        miss.input(Keys {
            light: true,
            ..Default::default()
        });
        miss.tick(0.26, 4.0, 1.0);
        assert!((miss.heavy_left - 4.74).abs() < 0.001);
    }
}

#[cfg(test)]
mod confirmed_player_contact_tests {
    use super::*;

    fn assert_procs_equal(a: &Duel, b: &Duel) {
        assert_eq!(
            (
                a.heavy_left,
                a.dash_left,
                a.mana,
                a.rage,
                a.riposte_left,
                a.wind_left
            ),
            (
                b.heavy_left,
                b.dash_left,
                b.mana,
                b.rage,
                b.riposte_left,
                b.wind_left
            ),
        );
        assert_eq!(
            (
                a.relic_ready,
                a.relic_hits,
                a.relic_barrier_left,
                a.talent_guard_left,
                a.talent_combo_left,
                a.talent_evade_left
            ),
            (
                b.relic_ready,
                b.relic_hits,
                b.relic_barrier_left,
                b.talent_guard_left,
                b.talent_combo_left,
                b.talent_evade_left
            ),
        );
    }

    fn fixture(class: FighterClass, technique: Technique, gear: Gear) -> Duel {
        let weapon = match class {
            FighterClass::Samurai => Weapon::Storm,
            FighterClass::Barbarian => Weapon::Maul,
            FighterClass::Archer => Weapon::Longbow,
            FighterClass::Mage => Weapon::RuneStaff,
        };
        let mut d = Duel::equipped(false, gear)
            .with_class(class)
            .with_technique(technique)
            .with_equipment(weapon, Armor::Ronin)
            .with_cards(Cards::from_query("focus,aftershock,echo"))
            .with_kit(Kit {
                hands: SetPiece::Wind,
                ..Default::default()
            })
            .with_talents(Talents::from_query("63"));
        d.target_wait = 10.;
        d.heavy_left = 7.;
        d.dash_left = 6.;
        d.mana = 55.;
        d.rage = 60;
        d.rage_surge = class == FighterClass::Barbarian;
        d.riposte_left = if class == FighterClass::Samurai {
            3.
        } else {
            0.
        };
        d.wind_left = 2.;
        d.talent_guard_left = 3.;
        d.talent_combo_left = 4.;
        d.talent_evade_left = 3.;
        d.relic_hits = 2;
        d.relic_ready = gear != Gear::Execution;
        d
    }

    // Install an already-committed action at its real contact boundary,
    // or an actual projectile-contact message from the ranged adapter.
    fn stage(d: &mut Duel, skill: u8) {
        if (d.class == FighterClass::Archer) || (d.class == FighterClass::Mage && skill != 2) {
            let shot = [Shot::Normal, Shot::Pierce, Shot::Volley][skill as usize];
            d.ranged_hit = Some((shot, 1.));
        } else {
            let (pose, contact) = [
                (Move::Light(1), LIGHT_CONTACT),
                (Move::Dash, 0.235),
                (Move::Heavy, HEAVY_CONTACT),
            ][skill as usize];
            d.player = Action::new(pose);
            d.player.elapsed = contact - 0.005;
            d.player_spell_distance = 1.;
        }
    }

    #[test]
    fn actual_duel_contact_and_one_player_only_transaction_match_for_all_class_procs() {
        for (class, techniques) in [
            (
                FighterClass::Samurai,
                &[
                    Technique::Riposte,
                    Technique::FollowThrough,
                    Technique::WindStep,
                ][..],
            ),
            (
                FighterClass::Barbarian,
                &[Technique::Berserk, Technique::FollowThrough][..],
            ),
            (
                FighterClass::Archer,
                &[Technique::EagleEye, Technique::ArrowChain][..],
            ),
            (
                FighterClass::Mage,
                &[Technique::Resonance, Technique::AshCircle][..],
            ),
        ] {
            for &technique in techniques {
                for gear in [Gear::Standard, Gear::Execution, Gear::Mirror, Gear::Bastion] {
                    for skill in 0..3 {
                        let mut normal = fixture(class, technique, gear);
                        stage(&mut normal, skill);
                        let mut isolated = normal.clone();
                        let hp = normal.target_hp;
                        let actual = normal.tick(0.01, 1., 1.).expect("contact");
                        assert!(
                            normal.target_hp < hp,
                            "{:?} {:?} {}",
                            class,
                            technique,
                            skill
                        );
                        isolated.tick_player_timers(0.01);
                        // No target mark/rune/stagger/damage side effect in the
                        // player transaction, even if caller resolves several victims.
                        let target_hp = isolated.target_hp;
                        let target_pose = isolated.target.pose;
                        isolated.rune_left = 3.;
                        isolated.rune_ticks = 2;
                        isolated.mark_left = 5.;
                        isolated.combo_hits = 2;
                        isolated.archer_mark_left = 4.;
                        isolated.apply_confirmed_player_contact(actual);
                        assert_procs_equal(&normal, &isolated);
                        assert_eq!(isolated.target_hp, target_hp);
                        assert_eq!(isolated.target.pose, target_pose);
                        assert_eq!(
                            (
                                isolated.rune_left,
                                isolated.rune_ticks,
                                isolated.mark_left,
                                isolated.combo_hits,
                                isolated.archer_mark_left
                            ),
                            (3., 2, 5., 2, 4.)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn missed_blocked_and_followup_contacts_do_not_apply_player_transaction() {
        let mut missed = fixture(
            FighterClass::Samurai,
            Technique::FollowThrough,
            Gear::Execution,
        );
        stage(&mut missed, 1);
        let mut no_contact = missed.clone();
        no_contact.tick_player_timers(0.01);
        assert_eq!(missed.tick(0.01, 20., 1.), Some(Cue::Miss));
        assert_procs_equal(&missed, &no_contact);

        let mut blocked = fixture(FighterClass::Samurai, Technique::Riposte, Gear::Execution);
        blocked.shield = true;
        blocked.target = Action::new(Move::Guard);
        blocked.target_bearing = 1.;
        stage(&mut blocked, 0);
        let mut no_contact = blocked.clone();
        no_contact.tick_player_timers(0.01);
        assert_eq!(blocked.tick(0.01, 1., 1.), Some(Cue::ShieldBlock));
        assert_procs_equal(&blocked, &no_contact);

        let mut follow = fixture(FighterClass::Archer, Technique::ArrowChain, Gear::Mirror);
        stage(&mut follow, 2);
        follow.ranged_followup = true;
        let mut no_contact = follow.clone();
        no_contact.tick_player_timers(0.01);
        let hp = follow.target_hp;
        assert!(matches!(
            follow.tick(0.01, 4., 1.),
            Some(Cue::Arrow(Shot::Volley, _))
        ));
        assert!(follow.target_hp < hp, "followup deals its own real damage");
        assert_procs_equal(&follow, &no_contact);
    }
}

#[cfg(test)]
mod card_tests {
    use super::*;
    #[test]
    fn cards_validate_and_cap_selection() {
        let c = Cards::from_query("unknown,edge,edge,echo,focus,breath");
        assert_eq!(c.count(), 3);
        assert!(c.has(Cards::EDGE) && c.has(Cards::ECHO) && c.has(Cards::FOCUS));
        assert!(!c.has(Cards::BREATH));
    }
    #[test]
    fn chained_cards_reward_hits_and_charge_edge_on_use() {
        let mut d = Duel::new(false).with_cards(Cards::from_query("edge,echo,aftershock"));
        d.target_wait = 10.0;
        d.heavy_left = 6.0;
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.dash_left, 6.5);
        assert_eq!(d.tick(0.24, 1.4, 1.0), Some(Cue::Dash(38)));
        assert!((d.heavy_left - 4.26).abs() < 0.001);
        d.player = Action::new(Move::Idle);
        d.heavy_left = 0.0;
        let before = d.dash_left;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.tick(0.6, 2., 1.0), Some(Cue::Heavy(12)));
        assert!((before - d.dash_left - 2.1).abs() < 0.001);
        let mut miss = Duel::new(false).with_cards(Cards::from_query("edge,aftershock"));
        miss.heavy_left = 6.0;
        miss.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(miss.tick(0.24, 5.0, 1.0), Some(Cue::Miss));
        assert!((miss.heavy_left - 5.76).abs() < 0.001);
        assert!((miss.dash_left - 6.26).abs() < 0.001);
    }
    #[test]
    fn archer_cards_change_projectile_damage_and_defensive_tradeoffs() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_cards(Cards::from_query("focus,shell,breath"));
        assert_eq!(d.shot_damage(Shot::Normal), 7);
        assert_eq!(d.direct_reduction(), 2);
        assert_eq!(d.dodge_cost(), 30.0);
        d.heavy_left = 5.0;
        d.ranged_hit = Some((Shot::Normal, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Normal, 7)));
        assert!((d.heavy_left - 4.34).abs() < 0.001);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.34;
        d.input(Keys {
            dodge: true,
            ..Default::default()
        });
        assert_eq!(d.stamina, 70.0);
        assert_eq!(d.tick(0.24, 1.4, 1.0), Some(Cue::DodgeAvoided));
        assert_eq!(d.stamina, 84.0);
        assert!((d.dodge_left - 1.56).abs() < 0.001);
        d.restart();
        assert_eq!(d.cards.count(), 3);
    }
}

#[cfg(test)]
mod playable_mage_tests {
    use super::*;
    fn mage() -> Duel {
        Duel::new(false).with_class(FighterClass::Mage)
    }
    #[test]
    fn mage_spells_cost_mana_and_cooldowns_start_on_use() {
        let mut d = mage().with_technique(Technique::Resonance);
        assert_eq!(d.max_hp(), 85);
        assert_eq!(d.weapon, Weapon::RuneStaff);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.mana, 70.0);
        assert_eq!(d.dash_left, 7.0);
        d.tick(0.58, 4., 1.);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        assert_eq!(d.target_hp, MAX_TARGET_HP);
        let before = d.mana;
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Pierce, 34)));
        assert!(d.mana > before + 9.9);
        d.player = Action::new(Move::Idle);
        d.mana = 15.0;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.cue, Cue::NoMana);
        assert_eq!(d.heavy_left, 0.);
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Shoot(Shot::Normal));
        assert_eq!(d.mana, 15.0);
    }
    #[test]
    fn mage_area_is_anchored_and_weapon_changes_radius() {
        let mut d = mage()
            .with_equipment(Weapon::Orb, Armor::Ronin)
            .with_technique(Technique::AshCircle);
        d.dash_left = 6.0;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.mana, 58.0);
        assert_eq!(d.heavy_left, 9.0);
        d.player_spell_distance = 3.9;
        assert_eq!(d.tick(0.60, 6.0, 1.0), Some(Cue::Heavy(13)));
        assert!((d.dash_left - 3.4).abs() < 0.001);
        let mut miss = mage();
        miss.input(Keys {
            heavy: true,
            ..Default::default()
        });
        miss.player_spell_distance = 3.9;
        assert_eq!(miss.tick(0.60, 1.5, 1.0), Some(Cue::Miss));
        assert_eq!(miss.target_hp, MAX_TARGET_HP);
    }
    #[test]
    fn timed_ward_half_damage_without_stagger_or_parry() {
        let mut d = mage();
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.4;
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.mana, 80.0);
        assert_eq!(d.parry_left, 5.0);
        assert_eq!(d.tick(0.18, 1.5, 1.0), Some(Cue::Block(12)));
        assert_eq!(d.player_hp, 73);
        assert_eq!(d.player.pose, Move::Parry);
        assert_ne!(d.target.pose, Move::Countered);
        d.restart();
        assert_eq!(d.mana, 100.0);
        assert_eq!(d.class, FighterClass::Mage);
    }
}

#[cfg(test)]
mod citadel_tests {
    use super::*;
    #[test]
    fn queen_uses_anchored_casts_and_three_scaled_phases() {
        let mut d = Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_chapter2(true, true)
            .with_cycle(4);
        assert!(d.queen);
        assert_eq!(d.target_hp, QUEEN_HP + BOSS_NG_HP * 4);
        d.target_wait = 0.;
        assert_eq!(d.tick(0.01, 5.0, 1.0), Some(Cue::CastWarning));
        assert_eq!(d.target.pose, Move::Cast);
        d.hazard_distance = 0.5;
        assert_eq!(d.tick(0.97, 5.0, 1.0), Some(Cue::Hurt(28)));
        d.player = Action::new(Move::Idle);
        d.target_hp = d.enemy_hp_max() * 2 / 3 + 5;
        d.target = Action::new(Move::Idle);
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.tick(0.24, 1.4, 1.0), Some(Cue::ElitePhase));
        assert_eq!(d.elite_phase(), 2);
        d.player = Action::new(Move::Idle);
        d.target_hp = d.enemy_hp_max() / 3 + 5;
        d.target = Action::new(Move::Idle);
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        assert_eq!(d.tick(0.26, 1.4, 1.0), Some(Cue::ElitePhase));
        assert_eq!(d.elite_phase(), 3);
        d.restart();
        assert_eq!(d.elite_phase(), 1);
        assert!(d.queen && d.chapter2);
        assert_eq!(d.target_hp, QUEEN_HP + BOSS_NG_HP * 4);
    }
    #[test]
    fn citadel_enemies_tougher_and_queen_cast_interruptible() {
        let mut guard = Duel::new(false).with_chapter2(true, false).with_cycle(0);
        assert_eq!(guard.target_hp, 104);
        guard.target = Action::new(Move::Windup);
        assert_eq!(guard.tick(0.58, 1.4, 1.0), Some(Cue::Hurt(26)));
        let mut queen = Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_chapter2(true, true);
        queen.target = Action::new(Move::Cast);
        queen.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(queen.tick(0.60, 2., 1.0), Some(Cue::CastInterrupted));
        assert_eq!(queen.target.pose, Move::Open);
    }
}

#[cfg(test)]
mod boss_moveset_tests {
    use super::*;
    fn boss(queen: bool) -> Duel {
        Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_chapter2(queen, queen)
    }
    #[test]
    fn king_delayed_cleave_locks_a_lane_is_not_parryable_and_has_recovery() {
        let strike = |distance: f32, bearing: f32, defense: Move, elapsed: f32| {
            let mut d = boss(false);
            d.target = Action::new(Move::Cleave);
            d.target.elapsed = CLEAVE_CONTACT - 0.03;
            d.target_bearing = bearing;
            d.player = Action::new(defense);
            d.player.elapsed = elapsed;
            d.tick(0.01, distance, 1.0);
            assert_eq!(d.player_hp, 100, "not yet at contact");
            d.tick(0.03, distance, 1.0);
            d
        };
        assert_eq!(strike(3.0, 1.0, Move::Idle, 0.).player_hp, 68);
        assert_eq!(strike(3.0, 0.8, Move::Idle, 0.).player_hp, 100);
        assert_eq!(strike(2.0, -1.0, Move::Idle, 0.).player_hp, 100);
        assert_eq!(strike(3.8, 1.0, Move::Idle, 0.).player_hp, 100);
        assert_eq!(strike(2.0, 1.0, Move::Parry, 0.12).player_hp, 68);
        assert_eq!(strike(2.0, 1.0, Move::Dodge, 0.20).cue, Cue::DodgeAvoided);
        let mut d = strike(2.0, 1.0, Move::Idle, 0.);
        d.tick(0.55, 2.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert_eq!(d.player_hp, 68, "no double contact");
    }

    #[test]
    fn queen_ring_has_two_safe_zones_and_one_damaging_annulus() {
        let nova = |distance: f32| {
            let mut d = boss(true);
            d.target = Action::new(Move::Nova);
            d.target.elapsed = NOVA_CONTACT;
            d.tick(0.01, distance, 1.0);
            d.player_hp
        };
        assert_eq!(nova(NOVA_INNER - 0.01), 100);
        assert_eq!(nova(NOVA_INNER + 0.01), 82);
        assert_eq!(nova(NOVA_OUTER - 0.01), 82);
        assert_eq!(nova(NOVA_OUTER + 0.01), 100);
    }

    #[test]
    fn queen_double_seal_requires_new_escape_and_cast_can_be_interrupted() {
        let mut d = boss(true);
        d.boss_phase = 2;
        d.target = Action::new(Move::Cast);
        d.hazard_distance = 3.0;
        d.tick(CAST_CONTACT + 0.01, 4.0, 1.0);
        assert_eq!(d.player_hp, 100);
        assert_eq!(d.tick(0.50, 4.0, 1.0), Some(Cue::EchoWarning));
        assert_eq!(d.target.pose, Move::EchoCast);
        d.hazard_distance = 0.1; // new anchor, standing still is dangerous
        d.tick(ECHO_CONTACT + 0.01, 4.0, 1.0);
        assert_eq!(d.player_hp, 85);
        d.tick(0.35, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);

        d.player = Action::new(Move::Idle);
        d.target = Action::new(Move::EchoCast);
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(
            d.tick(HEAVY_CONTACT + 0.01, 2.0, 1.0),
            Some(Cue::CastInterrupted)
        );
        assert_eq!(d.target.pose, Move::Open);
    }

    #[test]
    fn phase_three_king_followup_is_a_different_attack_and_queen_never_cleaves() {
        let mut king = boss(false);
        king.boss_phase = 3;
        king.target = Action::new(Move::CloseSlash(1));
        king.target.elapsed = 0.55;
        king.target.contact_done = true;
        king.tick(0.02, 2.0, 1.0);
        assert_eq!(king.target.pose, Move::Cleave);
        for phase in 1..=3 {
            let mut q = boss(true);
            q.boss_phase = phase;
            let mut seen = Vec::new();
            for i in 0..4 {
                q.elite_pattern = i;
                seen.push(q.elite_next().0);
            }
            assert!(seen.contains(&Move::Nova));
            assert!(seen.contains(&Move::Cast));
            assert!(!seen.contains(&Move::Cleave));
        }
    }
}

#[cfg(test)]
mod relic_miniboss_tests {
    use super::*;
    fn hit(d: &mut Duel, action: Move, distance: f32, target: Move) -> Option<Cue> {
        d.target_wait = 100.0;
        d.target = Action::new(target);
        d.player = Action::new(action);
        let contact = match action {
            Move::Dash => 0.235,
            Move::Heavy => HEAVY_CONTACT,
            _ => LIGHT_CONTACT,
        };
        d.tick(contact + 0.01, distance, 1.0)
    }
    #[test]
    fn execution_mark_requires_three_landed_normals_then_spends_on_landed_q() {
        let mut d = Duel::equipped(false, Gear::Execution);
        d.target_hp = 240;
        hit(&mut d, Move::Light(1), 5.0, Move::Idle);
        assert_eq!(d.relic_hits, 0);
        for n in 1..=3 {
            hit(&mut d, Move::Light(1), 1.3, Move::Idle);
            assert_eq!(d.relic_hits, n);
        }
        assert!(d.relic_ready);
        hit(&mut d, Move::Dash, 5.0, Move::Idle);
        assert!(d.relic_ready);
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(49))
        );
        assert!(!d.relic_ready);
        assert_eq!(d.relic_hits, 0);
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(31))
        );
    }
    #[test]
    fn mirror_requires_timed_dodge_then_increases_e_radius_and_damage() {
        let mut d = Duel::equipped(false, Gear::Mirror);
        d.target_hp = 240;
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.23;
        assert_eq!(d.tick(0.02, 4.0, 1.0), Some(Cue::AreaBlast));
        assert!(!d.relic_ready);
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.23;
        assert_eq!(d.tick(0.02, 2.0, 1.0), Some(Cue::DodgeAvoided));
        assert!(d.relic_ready);
        assert!((d.heavy_radius() - 4.0).abs() < 0.001);
        assert_eq!(hit(&mut d, Move::Heavy, 5.0, Move::Idle), Some(Cue::Miss));
        assert!(d.relic_ready);
        assert_eq!(
            hit(&mut d, Move::Heavy, 3.8, Move::Idle),
            Some(Cue::Heavy(27))
        );
        assert!(!d.relic_ready);
        assert!((d.heavy_radius() - 3.2).abs() < 0.001);
    }
    #[test]
    fn bastion_absorbs_only_one_actual_incoming_hit_and_expires() {
        let mut d = Duel::equipped(false, Gear::Bastion);
        d.target_hp = 240;
        hit(&mut d, Move::Heavy, 1.5, Move::Idle);
        assert_eq!(d.relic_barrier_left, 6.0);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.player = Action::new(Move::Idle);
        d.tick(0.02, 1.3, 1.0);
        assert_eq!(d.player_hp, 88);
        assert_eq!(d.relic_barrier_left, 0.0);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.player = Action::new(Move::Idle);
        d.tick(0.02, 1.3, 1.0);
        assert_eq!(d.player_hp, 64);
        hit(&mut d, Move::Heavy, 1.5, Move::Idle);
        d.target = Action::new(Move::Idle);
        d.tick(6.01, 5.0, 1.0);
        assert_eq!(d.relic_barrier_left, 0.0);
    }
    #[test]
    fn oath_rewards_recovery_not_attack_spam() {
        let mut d = Duel::equipped(false, Gear::Oath);
        d.target_hp = 240;
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Idle),
            Some(Cue::Light(1, 12))
        );
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Open),
            Some(Cue::Light(1, 24))
        );
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Countered),
            Some(Cue::Dash(46))
        );
    }
    #[test]
    fn hunter_selects_real_attack_by_range_and_phase() {
        for (phase, pattern, distance, expected) in [
            ("1", 0, 1.4, Some(Move::CloseSlash(1))),
            ("1", 1, 2.8, Some(Move::Lunge)),
            ("1", 2, 4.0, None),
            ("2", 0, 1.4, Some(Move::CloseSlash(1))),
            ("2", 1, 2.8, Some(Move::Cleave)),
            ("2", 1, 3.25, Some(Move::Lunge)),
            ("3", 2, 1.4, Some(Move::Cleave)),
            ("3", 0, 3.0, Some(Move::Lunge)),
        ] {
            let mut d = Duel::new(true).with_mini(true).with_practice_phase(phase);
            d.elite_pattern = pattern;
            d.target_wait = 0.0;
            let hp = d.player_hp;
            let boss_hp = d.target_hp;
            d.tick(0.01, distance, 1.0);
            assert_eq!(d.target.pose, expected.unwrap_or(Move::Idle));
            assert_eq!(
                d.elite_pattern,
                if expected.is_some() {
                    (pattern + 1) % 3
                } else {
                    pattern
                }
            );
            assert_eq!(
                (d.player_hp, d.target_hp),
                (hp, boss_hp),
                "a tell is not an attack contact"
            );
        }
    }

    #[test]
    fn hunter_phase_two_repositions_only_after_a_full_recovery_and_q_catches_it() {
        // Controlled native fixture enters phase two through the real damage
        // transition, not the training-only phase query (never checkpointable).
        let start = || {
            let mut d = Duel::new(true).with_mini(true);
            while d.boss_phase == 1 {
                d.damage_target(255);
            }
            d
        };
        let mut d = start();
        d.target = Action::new(Move::Open);
        d.target_missed = true;
        d.target.elapsed = 1.78;
        let hp = d.player_hp;
        d.tick(0.01, 1.5, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        d.tick(0.02, 1.5, 1.0);
        assert_eq!(d.target.pose, Move::Retreat);
        assert_eq!(d.player_hp, hp);
        assert!(!d.target_missed);
        let saved = d.checkpoint_copy();
        assert!(
            saved.validates_checkpoint(&Duel::new(true).with_mini(true)),
            "retreat checkpoint remains compatible"
        );
        let mut restored = saved.clone();
        let mut uninterrupted = d.clone();
        for _ in 0..15 {
            uninterrupted.tick(0.02, 2.0, 1.0);
            restored.tick(0.02, 2.0, 1.0);
        }
        assert_eq!(restored.target.pose, uninterrupted.target.pose);
        assert_eq!(restored.target.elapsed, uninterrupted.target.elapsed);
        assert_eq!(restored.elite_pattern, uninterrupted.elite_pattern);
        assert_eq!(restored.target_hp, uninterrupted.target_hp);
        assert_eq!(restored.player_hp, uninterrupted.player_hp);

        let mut held = d.clone();
        held.player = Action::new(Move::Light(1));
        held.player.elapsed = LIGHT_CONTACT - 0.01;
        let before = held.target_hp;
        held.tick(0.02, 1.5, 1.0);
        assert!(held.target_hp < before, "ordinary hits still count");
        assert_eq!(
            held.target.pose,
            Move::Retreat,
            "spam does not stop the movement"
        );
        d.player = Action::new(Move::Dash);
        d.player.elapsed = 0.225;
        let before = d.target_hp;
        d.tick(0.02, 1.5, 1.0);
        assert!(d.target_hp < before);
        assert_eq!(
            d.target.pose,
            Move::Open,
            "confirmed pursuit skill catches Hunter"
        );
        assert!(
            !d.target_missed,
            "do not claim a dodge or refund its resources"
        );
        assert_eq!(d.target_action_duration(), d.target.duration());

        let mut missed = start();
        missed.target = Action::new(Move::Retreat);
        missed.player = Action::new(Move::Dash);
        missed.player.elapsed = 0.225;
        let before = missed.target_hp;
        missed.tick(0.02, 3.4, 1.0);
        assert_eq!(missed.target_hp, before);
        assert_eq!(
            missed.target.pose,
            Move::Retreat,
            "out-of-range Q cannot open it"
        );
        let mut phase1 = Duel::new(true).with_mini(true);
        phase1.target = Action::new(Move::Open);
        phase1.target.elapsed = phase1.target.duration();
        phase1.tick(0.01, 1.5, 1.0);
        assert_ne!(phase1.target.pose, Move::Retreat);
    }

    #[test]
    fn hunter_chained_warning_remains_after_contact_and_parry_earns_recovery() {
        let mut d = Duel::new(true).with_mini(true).with_practice_phase("2");
        d.target = Action::new(Move::CloseSlash(1));
        d.target.elapsed = CLOSE_CONTACT_1 - 0.01;
        d.tick(0.02, 1.4, 1.0);
        assert!(d.target.contact_done);
        assert_eq!(d.active_boss_warning(), Some(Cue::CloseWarning(1)));
        assert!(d.player_hp < d.max_hp());
        d.target.elapsed = d.target.duration();
        d.tick(0.01, 1.4, 1.0);
        assert_eq!(d.target.pose, Move::CloseSlash(2));

        let mut parried = Duel::new(true).with_mini(true);
        parried.target = Action::new(Move::CloseSlash(1));
        parried.target.elapsed = CLOSE_CONTACT_1 - 0.01;
        parried.player = Action::new(Move::Parry);
        parried.player.elapsed = 0.12;
        let hp = parried.player_hp;
        assert_eq!(parried.tick(0.02, 1.4, 1.0), Some(Cue::Parry));
        assert_eq!(parried.target.pose, Move::Countered);
        parried.target.elapsed = parried.target.duration();
        parried.tick(0.01, 1.4, 1.0);
        assert_eq!(parried.target.pose, Move::Open);
        assert_eq!(parried.player_hp, hp);
    }

    #[test]
    fn miniboss_variants_have_different_patterns_and_phase_transition() {
        let mut executioner = Duel::new(false).with_mini(true);
        assert_eq!(executioner.target_hp, MAX_TARGET_HP + MINIBOSS_HP_BONUS);
        assert_eq!(executioner.mini_next().0, Move::Cleave);
        let hunter = Duel::new(true).with_mini(true);
        assert_eq!(hunter.mini_next().0, Move::Lunge);
        let shield = Duel::new(false).with_shield(true).with_mini(true);
        assert_eq!(shield.mini_next().0, Move::Guard);
        let mut mage = Duel::new(false).with_mage(true).with_mini(true);
        assert_eq!(mage.mini_next().0, Move::Cast);
        mage.elite_pattern = 1;
        assert_eq!(mage.mini_next().0, Move::Nova);
        executioner.target_hp = executioner.enemy_hp_max() * 2 / 3 + 3;
        assert_eq!(
            hit(&mut executioner, Move::Light(1), 1.3, Move::Cleave),
            Some(Cue::ElitePhase)
        );
        assert_eq!(executioner.elite_phase(), 2);
        executioner.elite_pattern = 1;
        assert_eq!(executioner.mini_next().0, Move::CloseSlash(1));
        executioner.restart();
        assert_eq!(executioner.target_hp, MAX_TARGET_HP + MINIBOSS_HP_BONUS);
        assert!(executioner.mini);
        assert_eq!(executioner.elite_phase(), 1);
    }
}

#[cfg(test)]
mod boss_relic_tests {
    use super::*;
    fn hit(d: &mut Duel, action: Move, distance: f32, target: Move) -> Option<Cue> {
        d.target_wait = 100.0;
        d.target = Action::new(target);
        d.player = Action::new(action);
        let contact = match action {
            Move::Dash => 0.235,
            Move::Heavy => HEAVY_CONTACT,
            _ => LIGHT_CONTACT,
        };
        d.tick(contact + 0.01, distance, 1.0)
    }
    #[test]
    fn crown_real_evade_arms_once_and_stacks_with_talisman() {
        let mut d = Duel::equipped(false, Gear::Fang).with_boss_relic(BossRelic::Crown);
        d.target_hp = 240;
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.23;
        assert_eq!(d.tick(0.02, 4.0, 1.0), Some(Cue::AreaBlast));
        assert_eq!(d.boss_relic_left, 0.0);
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.23;
        assert_eq!(d.tick(0.02, 2.0, 1.0), Some(Cue::DodgeAvoided));
        d.dash_left = 5.0;
        d.heavy_left = 8.0;
        assert_eq!(
            hit(&mut d, Move::Light(1), 5.0, Move::Idle),
            Some(Cue::Miss)
        );
        assert!(d.boss_relic_left > 0.0);
        let q = d.dash_left;
        let e = d.heavy_left;
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Idle),
            Some(Cue::Light(1, 30))
        );
        assert!(d.dash_left < q - 2.0);
        assert!(d.heavy_left < e - 2.0);
        assert_eq!(d.boss_relic_left, 0.0);
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Idle),
            Some(Cue::Light(1, 20))
        );
    }
    #[test]
    fn eclipse_alternates_only_actual_skill_hits_and_expires() {
        let mut d = Duel::equipped(false, Gear::Fang).with_boss_relic(BossRelic::Eclipse);
        d.target_hp = 240;
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(31))
        );
        let first = d.boss_relic_left;
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(31))
        );
        assert!(d.boss_relic_left < first);
        assert_eq!(hit(&mut d, Move::Heavy, 5.0, Move::Idle), Some(Cue::Miss));
        assert_eq!(d.boss_last_skill, 1);
        assert_eq!(
            hit(&mut d, Move::Heavy, 1.3, Move::Idle),
            Some(Cue::Heavy(29))
        );
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(45))
        );
        d.boss_relic_left = 0.01;
        assert_eq!(
            hit(&mut d, Move::Heavy, 1.3, Move::Idle),
            Some(Cue::Heavy(15))
        );
        d.restart();
        assert_eq!(d.boss_relic, BossRelic::Eclipse);
        assert_eq!(d.boss_relic_left, 0.0);
    }
    #[test]
    fn eclipse_ranged_volley_cannot_repeat_proc() {
        let mut d = Duel::equipped(false, Gear::Standard)
            .with_class(FighterClass::Archer)
            .with_boss_relic(BossRelic::Eclipse);
        d.target_hp = 240;
        d.target_wait = 100.0;
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Pierce, 43)));
        d.ranged_hit = Some((Shot::Volley, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Volley, 28)));
        d.ranged_hit = Some((Shot::Volley, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Volley, 14)));
    }
}

#[cfg(test)]
mod explicit_target_armor_tests {
    use super::*;
    #[test]
    fn actual_target_context_is_independent_of_unrelated_duel_target_stance() {
        let ordinary = TargetArmorContext::ordinary();
        let armored = TargetArmorContext {
            armored: true,
            open_percent: None,
            guard_or_cast: false,
        };
        let guarding = TargetArmorContext {
            guard_or_cast: true,
            ..armored
        };
        let open = TargetArmorContext {
            open_percent: Some(125),
            ..armored
        };
        for (class, base) in [
            (FighterClass::Samurai, 45),
            (FighterClass::Barbarian, 30),
            (FighterClass::Archer, 35),
            (FighterClass::Mage, 100),
        ] {
            let mut d = Duel::new(false)
                .with_class(class)
                .with_elite_guard(true)
                .with_boss(true);
            // Deliberately unrelated sentinel stance; explicit victims
            // must retain distinct damage, not read this current target.
            d.target.pose = Move::Open;
            assert_eq!(
                d.armored_contact_damage_for(100, Cue::Light(1, 100), ordinary),
                100
            );
            assert_eq!(
                d.armored_contact_damage_for(100, Cue::Light(1, 100), armored),
                base
            );
            assert_eq!(
                d.armored_contact_damage_for(100, Cue::Light(1, 100), open),
                125
            );
            assert_eq!(d.armored_contact_damage_for(0, Cue::Heavy(0), armored), 0);
            assert_eq!(d.armored_contact_damage_for(1, Cue::Heavy(1), armored), 1);
            assert_eq!(
                d.armored_contact_damage_for(255, Cue::Heavy(255), open),
                255
            );
            if class == FighterClass::Archer {
                assert_eq!(
                    d.armored_contact_damage_for(100, Cue::Arrow(Shot::Pierce, 100), armored),
                    45
                );
                assert_eq!(
                    d.armored_contact_damage_for(100, Cue::Arrow(Shot::Pierce, 100), guarding),
                    65
                );
                assert_eq!(
                    d.armored_contact_damage_for(100, Cue::Arrow(Shot::Volley, 100), guarding),
                    42
                );
            }
            if class == FighterClass::Barbarian {
                d.riposte_left = 3.;
                assert_eq!(
                    d.armored_contact_damage_for(100, Cue::Dash(100), armored),
                    100
                );
                assert_eq!(d.armored_contact_damage_for(100, Cue::Dash(100), open), 125);
                assert_eq!(
                    d.armored_contact_damage_for(100, Cue::Light(1, 100), armored),
                    30
                );
                assert_eq!(d.riposte_left, 3.);
            }
        }
        let mut king = Duel::new(false).with_elite_guard(true).with_boss(true);
        king.target.pose = Move::Open;
        king.king_core = true;
        assert_eq!(king.target_armor_context().open_percent, Some(150));
        assert_eq!(king.armored_contact_damage(200, Cue::Heavy(200)), 255);
    }

    #[test]
    fn legacy_armor_wrapper_constructs_exact_context_from_each_actual_stance() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            for mode in 0..3 {
                let mut d = Duel::new(false).with_class(class);
                if mode == 1 {
                    d = d.with_mini(true);
                }
                if mode == 2 {
                    d = d.with_elite_guard(true).with_boss(true);
                }
                for pose in [
                    Move::Idle,
                    Move::Guard,
                    Move::Cast,
                    Move::Open,
                    Move::Countered,
                ] {
                    d.target.pose = pose;
                    for counter in [0., 3.] {
                        d.riposte_left = counter;
                        let ctx = d.target_armor_context();
                        for cue in [
                            Cue::Ready,
                            Cue::Light(1, 100),
                            Cue::Dash(100),
                            Cue::Heavy(100),
                            Cue::Arrow(Shot::Pierce, 100),
                            Cue::Arrow(Shot::Volley, 100),
                        ] {
                            assert_eq!(
                                d.armored_contact_damage(100, cue),
                                d.armored_contact_damage_for(100, cue, ctx)
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod rune_tests {
    #[test]
    fn each_actual_victim_owns_its_rune_clock_and_contact_stance() {
        let mut a = RuneTargetState::default();
        let mut b = a;
        let x = Cue::Light(1, 16);
        let q = Cue::Dash(31);
        let e = Cue::Heavy(15);

        // Blood on two different targets must not share stacking.
        a.hit(Rune::Blood, x, false);
        a.hit(Rune::Blood, x, false);
        b.hit(Rune::Blood, x, false);
        assert_eq!((a.stacks, b.stacks), (2, 1));
        a.hit(Rune::Blood, x, false);
        assert_eq!((a.ticks, b.ticks), (3, 0));
        assert_eq!(a.tick_damage(Rune::Blood, 1.), 4);
        assert_eq!(b.tick_damage(Rune::Blood, 1.), 0);
        assert_eq!((a.ticks, b.stacks), (2, 1));

        // Ember detonates only the marked victim; separate clocks are
        // independent and a consumed burn cannot be reused.
        let mut a = RuneTargetState::default();
        let mut b = a;
        a.hit(Rune::Ember, q, false);
        b.hit(Rune::Ember, q, false);
        assert_eq!(a.tick_damage(Rune::Ember, 1.), 5);
        assert_eq!(a.hit(Rune::Ember, e, false), 13);
        assert_eq!(a.hit(Rune::Ember, e, false), 0);
        assert_eq!(b.hit(Rune::Ember, e, false), 18);

        let mut a = RuneTargetState::default();
        let mut b = a;
        a.hit(Rune::Frost, e, false);
        b.hit(Rune::Frost, e, false);
        assert_eq!(a.hit(Rune::Frost, x, false), 0);
        assert_eq!(b.hit(Rune::Frost, x, true), 18);
        assert_eq!(a.frost_walk_scale(Rune::Frost), 0.65);
        assert_eq!(b.frost_walk_scale(Rune::Frost), 1.);
        assert_eq!(b.hit(Rune::Frost, x, true), 0);
        assert_eq!(a.hit(Rune::Frost, x, true), 18);

        let mut a = RuneTargetState::default();
        let mut b = a;
        a.hit(Rune::Venom, x, false);
        assert_eq!(a.tick_damage(Rune::Venom, 2.), 4);
        assert_eq!(b.tick_damage(Rune::Venom, 2.), 0);
        assert_eq!((a.ticks, b.ticks), (2, 0));
    }

    #[test]
    fn flat_duel_rune_adapter_matches_target_context_and_keeps_stance_explicit() {
        for rune in [
            Rune::None,
            Rune::Blood,
            Rune::Venom,
            Rune::Ember,
            Rune::Frost,
        ] {
            for pose in [Move::Idle, Move::Open, Move::Countered, Move::Guard] {
                let mut d = Duel::new(false).with_rune(rune);
                let mut r = RuneTargetState::default();
                d.target = Action::new(pose);
                for (cue, dt) in [
                    (Cue::Light(1, 16), 0.1),
                    (Cue::Light(2, 20), 0.2),
                    (Cue::Light(3, 32), 1.0),
                    (Cue::Dash(31), 0.3),
                    (Cue::Heavy(15), 0.4),
                    (Cue::Light(1, 16), 2.0),
                    (Cue::Arrow(Shot::Normal, 9), 5.0),
                ] {
                    let before = d.target.pose;
                    assert_eq!(
                        d.rune_hit(cue),
                        r.hit(rune, cue, matches!(pose, Move::Open | Move::Countered))
                    );
                    assert_eq!(d.rune_target_state(), r);
                    assert_eq!(d.rune_tick_damage(dt), r.tick_damage(rune, dt));
                    assert_eq!(d.rune_target_state(), r);
                    assert_eq!(d.frost_walk_scale(), r.frost_walk_scale(rune));
                    assert_eq!(d.target.pose, before);
                }
            }
        }
    }

    use super::*;
    fn hit(d: &mut Duel, action: Move, distance: f32, target: Move) -> Option<Cue> {
        d.target_wait = 100.0;
        d.target = Action::new(target);
        d.player = Action::new(action);
        let contact = match action {
            Move::Dash => 0.235,
            Move::Heavy => HEAVY_CONTACT,
            _ => LIGHT_CONTACT,
        };
        d.tick(contact + 0.01, distance, 1.0)
    }
    #[test]
    fn blood_requires_hits_and_expires_then_ticks_exactly_three_times() {
        let mut d = Duel::new(false).with_rune(Rune::Blood);
        d.target_hp = 240;
        hit(&mut d, Move::Light(1), 6.0, Move::Idle);
        assert_eq!(d.rune_stacks, 0);
        hit(&mut d, Move::Light(1), 1.3, Move::Idle);
        assert_eq!(d.rune_stacks, 1);
        d.target = Action::new(Move::Idle);
        d.player = Action::new(Move::Idle);
        d.tick(5.1, 5.0, 1.0);
        assert_eq!(d.rune_stacks, 0);
        for _ in 0..3 {
            hit(&mut d, Move::Light(1), 1.3, Move::Idle);
        }
        assert_eq!(d.rune_ticks, 3);
        assert!(d.rune_flash);
        d.target = Action::new(Move::Idle);
        d.player = Action::new(Move::Idle);
        let hp = d.target_hp;
        for i in 1..=3 {
            d.tick(1.0, 6.0, 1.0);
            assert_eq!(d.target_hp, hp - i * 4);
        }
        d.tick(2.0, 6.0, 1.0);
        assert_eq!(d.target_hp, hp - 12);
    }
    #[test]
    fn burn_detonation_uses_remaining_ticks_and_combines_with_boss_relic() {
        let mut d = Duel::new(false)
            .with_rune(Rune::Ember)
            .with_boss_relic(BossRelic::Eclipse);
        d.target_hp = 240;
        hit(&mut d, Move::Dash, 6.0, Move::Idle);
        assert_eq!(d.rune_ticks, 0);
        assert_eq!(
            hit(&mut d, Move::Dash, 1.3, Move::Idle),
            Some(Cue::Dash(31))
        );
        assert_eq!(d.rune_ticks, 3);
        assert_eq!(
            hit(&mut d, Move::Heavy, 1.3, Move::Idle),
            Some(Cue::Heavy(47))
        );
        assert_eq!(d.rune_ticks, 0);
        assert_eq!(
            hit(&mut d, Move::Heavy, 1.3, Move::Idle),
            Some(Cue::Heavy(15))
        );
        d.restart();
        assert_eq!(d.rune, Rune::Ember);
        assert_eq!(d.rune_ticks, 0);
    }
    #[test]
    fn frost_slow_is_limited_and_shatters_only_in_recovery() {
        let mut d = Duel::new(false).with_rune(Rune::Frost);
        d.target_hp = 240;
        assert_eq!(d.frost_walk_scale(), 1.0);
        hit(&mut d, Move::Heavy, 5.0, Move::Idle);
        assert_eq!(d.frost_walk_scale(), 1.0);
        hit(&mut d, Move::Heavy, 1.3, Move::Idle);
        assert_eq!(d.frost_walk_scale(), 0.65);
        let time = d.rune_left;
        hit(&mut d, Move::Heavy, 1.3, Move::Idle);
        assert!(d.rune_left < time);
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Idle),
            Some(Cue::Light(1, 16))
        );
        assert_eq!(
            hit(&mut d, Move::Light(1), 1.3, Move::Countered),
            Some(Cue::Light(1, 34))
        );
        assert_eq!(d.frost_walk_scale(), 1.0);
    }
    #[test]
    fn periodic_damage_obeys_boss_phases_and_can_win_without_staggering() {
        let mut d = Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_rune(Rune::Ember);
        d.target_hp = d.enemy_hp_max() * 2 / 3 + 2;
        d.rune_ticks = 3;
        d.rune_left = 0.1;
        d.target = Action::new(Move::Cleave);
        assert_eq!(d.tick(0.2, 6.0, 1.0), Some(Cue::ElitePhase));
        assert_eq!(d.boss_phase, 2);
        assert_eq!(d.target.pose, Move::Open);
        d.target_hp = 1;
        assert_eq!(d.tick(1.0, 6.0, 1.0), Some(Cue::Win));
        assert!(d.won);
        assert_eq!(d.target.pose, Move::Down);
        assert_eq!(d.tick(1.0, 6.0, 1.0), None);
    }
    #[test]
    fn ranged_runes_respect_actual_projectile_and_shield_contact() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_rune(Rune::Blood)
            .with_shield(true);
        d.target_hp = 240;
        d.target_wait = 100.0;
        d.target = Action::new(Move::Guard);
        d.ranged_hit = Some((Shot::Normal, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::ShieldBlock));
        assert_eq!(d.rune_stacks, 0);
        d.target = Action::new(Move::Idle);
        d.ranged_hit = Some((Shot::Normal, 1.0));
        d.tick(0.01, 4.0, 1.0);
        assert_eq!(d.rune_stacks, 1);
    }
}

#[cfg(test)]
mod combat_flow_tests {
    use super::*;
    fn run(d: &mut Duel, frames: usize) {
        for _ in 0..frames {
            d.input(Keys::default());
            d.tick(0.01, 1.4, 1.0);
        }
    }
    const ATTACK: Keys = Keys {
        light: true,
        dash: false,
        dodge: false,
        heavy: false,
        parry: false,
    };
    const Q: Keys = Keys {
        dash: true,
        light: false,
        dodge: false,
        heavy: false,
        parry: false,
    };
    const E: Keys = Keys {
        heavy: true,
        light: false,
        dash: false,
        dodge: false,
        parry: false,
    };
    const DODGE: Keys = Keys {
        dodge: true,
        light: false,
        dash: false,
        heavy: false,
        parry: false,
    };

    #[test]
    fn actual_three_skill_chain_respects_contacts_and_cooldowns() {
        let mut d = Duel {
            target_wait: 20.0,
            target_hp: 200,
            ..Default::default()
        };
        d.input(ATTACK);
        d.input(Q); // too early: no buffering or cooldown.
        assert!(d.queued_link.is_none());
        run(&mut d, 19);
        d.input(Q);
        assert_eq!(d.queued_link, Some(Link::Q));
        assert_eq!(d.player.pose, Move::Light(1));
        assert_eq!(d.dash_left, 0.0);
        run(&mut d, 22);
        assert_eq!(d.player.pose, Move::Dash);
        assert!(d.player.linked);
        assert!(d.dash_left > 4.8);
        assert_eq!(d.target_hp, 184);
        run(&mut d, 15);
        d.input(E);
        run(&mut d, 23);
        assert_eq!(d.player.pose, Move::Heavy);
        assert!(d.player.linked);
        assert!(d.heavy_left > 6.0);
        assert_eq!(d.target_hp, 153);
        run(&mut d, 60);
        assert_eq!(d.target_hp, 153 - u16::from(HEAVY_DAMAGE));
        assert!(d.flow_status().contains("×3"));
        d.input(Q);
        assert!(d.queued_link.is_none()); // cooldown remains active.
    }

    #[test]
    fn dodge_cancels_the_queued_skill_without_spending_its_cooldown() {
        let mut d = Duel {
            target_wait: 20.0,
            ..Default::default()
        };
        d.input(ATTACK);
        run(&mut d, 18);
        d.input(Q);
        assert_eq!(d.queued_link, Some(Link::Q));
        // No frames processing input between contact and dodge.
        for _ in 0..15 {
            d.tick(0.01, 1.4, 1.0);
        }
        d.input(DODGE);
        assert_eq!(d.player.pose, Move::Dodge);
        assert_eq!(d.queued_link, None);
        assert_eq!(d.dash_left, 0.0);
        run(&mut d, 100);
        assert!(d.player.free());
        assert_eq!(d.stamina < 100.0, true);
    }

    #[test]
    fn mage_link_keeps_mana_cost_and_released_projectile() {
        let mut d = Duel {
            target_wait: 20.0,
            ..Default::default()
        }
        .with_class(FighterClass::Mage);
        d.input(ATTACK);
        run(&mut d, 28);
        d.input(Q);
        run(&mut d, 21);
        assert_eq!(d.released_shot, Some(Shot::Normal));
        assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
        assert!(d.player.linked);
        assert!(d.mana < 80.0 && d.dash_left > 0.0);
        d.mana = 0.0;
        run(&mut d, 55);
        d.input(E);
        assert!(d.queued_link.is_none());
        assert_eq!(d.heavy_left, 0.0);
    }
}

#[cfg(test)]
mod archer_mobile_tests {
    use super::*;
    const LIGHT: Keys = Keys {
        light: true,
        parry: false,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const BACK: Keys = Keys {
        light: false,
        parry: true,
        dash: false,
        dodge: false,
        heavy: false,
    };
    fn archer() -> Duel {
        let mut d = Duel::new(false).with_class(FighterClass::Archer);
        d.target_wait = 20.0;
        d
    }
    #[test]
    fn held_light_releases_multiple_arrows_without_early_damage_or_cast_spam() {
        let mut d = archer();
        let mut releases = 0;
        for _ in 0..105 {
            d.input(LIGHT);
            d.tick(0.01, 4.0, 1.0);
            if d.released_shot.take() == Some(Shot::Normal) {
                releases += 1;
            }
        }
        assert_eq!(releases, 3);
        assert_eq!(d.target_hp, MAX_TARGET_HP);
        assert!(d.flow_status().contains("×"));
        assert_eq!(d.dash_left, 0.);
        assert_eq!(d.heavy_left, 0.);
    }
    #[test]
    fn arrow_recovery_links_backstep_and_next_shot_with_real_cooldown() {
        let mut d = archer();
        d.input(LIGHT);
        for _ in 0..16 {
            d.tick(0.01, 4., 1.);
        }
        d.input(BACK);
        assert_eq!(d.player.pose, Move::Backstep);
        assert_eq!(d.queued_link, None);
        assert_eq!(d.parry_left, 4.0);
        for _ in 0..20 {
            d.input(Keys::default());
            d.tick(0.01, 4., 1.);
        }
        assert_eq!(d.player.pose, Move::Backstep);
        assert!(d.released_shot.is_none());
        assert!(d.parry_left > 3.7);
        d.input(LIGHT);
        for _ in 0..38 {
            d.input(LIGHT);
            d.tick(0.01, 4., 1.);
        }
        assert_eq!(d.player.pose, Move::Shoot(Shot::Normal));
        assert!(d.player.linked);
        assert!(d.parry_left > 3.0);
    }
    #[test]
    fn archer_focus_and_bastion_are_shared_but_mark_belongs_to_the_hit_victim() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_talents(Talents::from_query("3"));
        let mut a = TargetMarks::default();
        let mut b = a;
        let x = Cue::Arrow(Shot::Normal, 9);
        let q = Cue::Arrow(Shot::Pierce, 43);
        let e = Cue::Arrow(Shot::Volley, 14);
        assert_eq!(d.archer_combo_hit_on(x, false, &mut a), 0);
        assert_eq!(d.archer_combo_hit_on(x, false, &mut b), 0);
        assert_eq!(d.archer_focus_hits, 2);
        // Talent0 can spend both shared Focus charges even without a link.
        assert_eq!(d.archer_combo_hit_on(q, false, &mut b), 14);
        assert_eq!(d.archer_focus_hits, 0);
        assert_eq!(a.archer_left, 0.);
        assert_eq!(b.archer_left, 4.);
        d.dash_left = 6.;
        assert_eq!(d.archer_combo_hit_on(e, true, &mut a), 0);
        assert_eq!(d.dash_left, 6.);
        // Bastion wins priority even on an already-marked victim; only the
        // subsequent leading volley can consume that mark and refund Q.
        d.bastion_counter_left = 4.;
        assert_eq!(d.archer_combo_hit_on(e, true, &mut b), 22);
        assert_eq!(d.bastion_counter_left, 0.);
        assert_eq!(b.archer_left, 4.);
        assert_eq!(d.dash_left, 6.);
        assert_eq!(d.archer_combo_hit_on(e, false, &mut b), 18);
        assert_eq!(b.archer_left, 0.);
        assert_eq!(d.dash_left, 4.);
        assert_eq!(d.archer_combo_hit_on(e, true, &mut b), 0);
        // Linked Q still marks without Focus; the second victim timer can
        // expire independently, and flat Duel marks were not touched.
        assert_eq!(d.archer_combo_hit_on(q, true, &mut a), 0);
        assert_eq!(d.archer_combo_hit_on(q, true, &mut b), 0);
        a.advance_archer(4.);
        assert_eq!(a.archer_left, 0.);
        assert_eq!(b.archer_left, 4.);
        assert_eq!(d.archer_mark_left, 0.);
        assert_eq!(d.mark_left, 0.);
    }

    #[test]
    fn archer_mark_survives_followup_and_bastion_priority_in_actual_duel() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_talents(Talents::from_query("3"));
        d.target_wait = 10.;
        d.target_hp = 200;
        d.archer_mark_left = 4.;
        d.bastion_counter_left = 4.;
        d.dash_left = 6.;
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.ranged_followup = true;
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 14)));
        assert!(d.archer_mark_left > 3.);
        assert!(d.bastion_counter_left > 3.);
        let before = d.dash_left;
        d.ranged_hit = Some((Shot::Volley, 1.));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 36)));
        assert_eq!(d.bastion_counter_left, 0.);
        assert!(d.archer_mark_left > 3.);
        assert!((before - d.dash_left - 0.01).abs() < 0.001);
        d.ranged_hit = Some((Shot::Volley, 1.));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 32)));
        assert_eq!(d.archer_mark_left, 0.);
        assert!((before - d.dash_left - 2.02).abs() < 0.001);
        // Expiration occurs before actual hit, not after detonation.
        d.archer_mark_left = 0.005;
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.ranged_linked = true;
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 14)));
    }

    #[test]
    fn landed_shots_charge_focus_then_q_and_volley_consume_bonuses_once() {
        let mut d = archer();
        d.target_hp = 200;
        for _ in 0..2 {
            d.ranged_hit = Some((Shot::Normal, 1.));
            d.tick(0.01, 4., 1.);
        }
        assert_eq!(d.target_hp, 182);
        assert_eq!(d.archer_focus_hits, 2);
        d.ranged_hit = Some((Shot::Pierce, 1.));
        d.ranged_linked = true;
        d.tick(0.01, 4., 1.);
        assert_eq!(d.target_hp, 125);
        assert!(d.archer_mark_left > 0.);
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.ranged_linked = true;
        d.tick(0.01, 4., 1.);
        assert_eq!(d.target_hp, 93);
        assert_eq!(d.archer_mark_left, 0.);
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.ranged_linked = true;
        d.tick(0.01, 4., 1.);
        assert_eq!(d.target_hp, 79);
    }
    #[test]
    fn shield_miniboss_reflects_only_ordinary_frontal_arrows_during_guard() {
        let mut d = archer().with_shield(true).with_mini(true);
        assert!(!d.reflects_arrow(Shot::Normal, 1.));
        d.target = Action::new(Move::Guard);
        assert!(d.reflects_arrow(Shot::Normal, 1.));
        assert!(d.reflects_arrow(Shot::Volley, 1.));
        assert!(!d.reflects_arrow(Shot::Pierce, 1.));
        assert!(!d.reflects_arrow(Shot::Normal, -1.));
        let hp = d.player_hp;
        assert_eq!(d.reflected_impact(), Some(Cue::Hurt(12)));
        assert_eq!(d.player_hp, hp - 12);
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.25;
        assert_eq!(d.reflected_impact(), Some(Cue::DodgeAvoided));
        assert_eq!(d.player_hp, hp - 12);
    }
    #[test]
    fn necromancer_telekinesis_has_a_window_and_piercing_can_interrupt() {
        let mut d = archer().with_mage(true).with_mini(true);
        d.target = Action::new(Move::Cast);
        d.target.elapsed = 0.1;
        assert!(!d.reflects_arrow(Shot::Normal, 1.));
        d.target.elapsed = 0.40;
        assert!(d.reflects_arrow(Shot::Normal, -1.));
        assert!(d.reflects_arrow(Shot::Volley, 1.));
        assert!(!d.reflects_arrow(Shot::Pierce, 1.));
        let hp = d.target_hp;
        d.ranged_hit = Some((Shot::Pierce, 1.));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::CastInterrupted));
        assert_eq!(d.target_hp, hp - 27);
        assert!(!d.reflects_arrow(Shot::Normal, 1.));
        d.target = Action::new(Move::Cast);
        d.target.elapsed = 0.81;
        assert!(!d.reflects_arrow(Shot::Normal, 1.));
    }

    #[test]
    fn venom_applies_on_actual_hit_and_cannot_refresh_or_stack() {
        let mut d = archer().with_rune(Rune::Venom);
        d.ranged_hit = Some((Shot::Normal, 1.));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.rune_ticks, 4);
        d.tick(1.0, 4., 1.);
        assert_eq!(d.rune_ticks, 3);
        assert_eq!(d.periodic_damage, 2);
        d.ranged_hit = Some((Shot::Normal, 1.));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.rune_ticks, 3);
        d.tick(3.0, 4., 1.);
        assert_eq!(d.periodic_damage, 6);
        assert_eq!(d.rune_ticks, 0);
    }
}

#[cfg(test)]
mod meteor_rain_tests {
    use super::*;

    fn ash_eater() -> Duel {
        let mut d = Duel::new(false).with_mage(true).with_mini(true);
        d.target_hp = d.enemy_hp_max() * 2 / 3 + 10;
        assert_eq!(d.damage_target(10), Some(Cue::ElitePhase));
        assert_eq!(d.elite_phase(), 2);
        // Real transition: after the phase-change recovery the new phase's first
        // attack must be the meteor rain, not the normal single seal.
        d.tick(1.0, 4.0, 1.0);
        d.tick(0.5, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::MeteorRain);
        assert_eq!(d.meteor_centers[0], Some([0.0, 0.0]));
        d
    }

    #[test]
    fn three_markers_lock_separately_and_only_hit_inside_at_contact() {
        let mut d = ash_eater();
        assert_eq!(d.player_hp, 100);
        assert_eq!(d.meteor_centers[1], None);
        d.player_location = [2.4, 0.0];
        d.tick(0.62, 4.0, 1.0);
        assert_eq!(d.meteor_centers, [Some([0.0, 0.0]), Some([2.4, 0.0]), None]);
        assert_eq!(d.meteor_impacts, 0);
        d.tick(0.54, 4.0, 1.0); // first falls, player is outside its circle
        assert_eq!(d.meteor_impacts, 0b001);
        assert_eq!(d.player_hp, 100);
        d.player_location = [4.8, 0.0];
        d.tick(0.08, 4.0, 1.0);
        assert_eq!(d.meteor_centers[2], Some([4.8, 0.0]));
        d.player_location = [2.4, 0.0];
        d.tick(0.52, 4.0, 1.0); // second lands exactly on player
        assert_eq!(d.meteor_impacts, 0b010);
        assert_eq!(d.player_hp, 87);
        d.tick(0.2, 4.0, 1.0);
        assert_eq!(d.meteor_impacts, 0);
        assert_eq!(d.player_hp, 87); // no repeated damage from the same rock
        d.tick(0.40, 4.0, 1.0);
        assert_eq!(d.meteor_impacts, 0b100);
        assert_eq!(d.player_hp, 87); // third misses
        d.tick(0.5, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);
    }

    #[test]
    fn timed_roll_avoids_meteor_but_parry_does_not() {
        let mut d = ash_eater();
        d.target.elapsed = METEOR_FALL - 0.01;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.22;
        assert_eq!(d.tick(0.02, 4.0, 1.0), Some(Cue::DodgeAvoided));
        assert_eq!(d.player_hp, 100);
        d.target.elapsed = METEOR_WARN[1] + METEOR_FALL - 0.01;
        d.player = Action::new(Move::Parry);
        d.player.elapsed = PARRY_BEGIN;
        assert_eq!(d.tick(0.02, 4.0, 1.0), Some(Cue::Hurt(13)));
        assert_eq!(d.player_hp, 87);
    }

    #[test]
    fn meteor_rain_stops_on_death_and_never_uses_blanket_damage() {
        let mut d = ash_eater();
        d.target_hp = 1;
        d.damage_target(1);
        d.tick(3.0, 4.0, 1.0);
        assert_eq!(d.meteor_impacts, 0);
        assert_eq!(d.player_hp, 100);
        assert!(d.won);
        assert_eq!(meteor_progress(0, 0.0), 0.0);
        assert!((meteor_progress(1, METEOR_WARN[1] + METEOR_FALL / 2.0) - 0.5).abs() < 0.001);
        assert_eq!(meteor_progress(2, 3.0), 1.0);
    }
}

#[cfg(test)]
mod talent_tree_tests {
    use super::*;
    const Q: Keys = Keys {
        light: false,
        parry: false,
        dash: true,
        dodge: false,
        heavy: false,
    };
    const E: Keys = Keys {
        light: false,
        parry: false,
        dash: false,
        dodge: false,
        heavy: true,
    };
    const X: Keys = Keys {
        light: true,
        parry: false,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const C: Keys = Keys {
        light: false,
        parry: true,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const DODGE: Keys = Keys {
        light: false,
        parry: false,
        dash: false,
        dodge: true,
        heavy: false,
    };
    fn fighter(class: FighterClass, mask: &str) -> Duel {
        let mut d = Duel::new(false)
            .with_class(class)
            .with_talents(Talents::from_query(mask));
        d.target_wait = 100.0;
        d.target_hp = 220;
        d
    }
    fn windup(d: &mut Duel, defense: Move) {
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.55;
        d.player = Action::new(defense);
        d.player.elapsed = 0.22;
    }
    #[test]
    fn masks_enforce_prerequisites_and_budget() {
        assert_eq!(Talents::from_query("2"), Talents::default());
        assert_eq!(Talents::from_query("8"), Talents::default());
        assert_eq!(Talents::from_query("32"), Talents::default());
        assert_eq!(Talents::from_query("65536"), Talents::default());
        assert_eq!(Talents::from_query("bad"), Talents::default());
        assert_eq!(Talents::from_query("63").0, 63);
        assert_eq!(Talents::from_query("51").0, 51);
    }
    #[test]
    fn samurai_parry_chain_and_q_recharge_require_contact() {
        let mut d = fighter(FighterClass::Samurai, "3");
        windup(&mut d, Move::Parry);
        assert_eq!(d.tick(0.025, 1.5, 1.0), Some(Cue::Parry));
        d.heavy_left = 5.;
        d.input(Q);
        assert_eq!(d.player.pose, Move::Dash);
        assert!(d.player.linked);
        d.tick(0.24, 1.5, 1.);
        assert!(d.heavy_left < 2.5);
        assert_eq!(d.talent_guard_left, 0.);
        let mut d = fighter(FighterClass::Samurai, "3");
        windup(&mut d, Move::Parry);
        d.tick(0.025, 1.5, 1.);
        d.heavy_left = 5.;
        d.input(Q);
        d.tick(0.24, 4., 1.);
        assert!(d.heavy_left > 4.7);
        assert!(d.talent_guard_left > 0.);
    }
    #[test]
    fn samurai_q_opens_a_real_larger_e_and_e_refunds_q() {
        let mut d = fighter(FighterClass::Samurai, "12");
        let base = d.heavy_radius();
        d.input(Q);
        d.tick(0.24, 1.5, 1.);
        assert!(d.talent_combo_left > 0.0);
        assert!((d.heavy_radius() - base - 0.8).abs() < 0.01);
        d.player = Action::new(Move::Heavy);
        d.dash_left = 6.;
        let hp = d.target_hp;
        d.tick(HEAVY_CONTACT + 0.01, base + 0.5, 0.);
        assert!(d.target_hp < hp);
        assert_eq!(d.talent_combo_left, 0.0);
        assert!(d.dash_left < 4.);
    }
    #[test]
    fn each_class_can_link_only_after_roll_movement_finishes() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut d = fighter(class, "16");
            d.input(DODGE);
            d.tick(0.53, 5., 1.);
            d.input(Q);
            assert_eq!(d.player.pose, Move::Dodge);
            assert_eq!(d.queued_link, Some(Link::Q));
            d.tick(0.10, 5., 1.);
            d.input(Keys::default());
            assert!(d.player.linked);
            assert!(d.dodge_left > 0.);
            let mut baseline = fighter(class, "0");
            baseline.input(DODGE);
            baseline.tick(0.63, 5., 1.);
            baseline.input(Q);
            assert_eq!(baseline.player.pose, Move::Dodge);
        }
    }
    #[test]
    fn exact_roll_has_class_specific_reward_and_no_geometric_miss_reward() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut d = fighter(class, "48");
            d.mana = 20.;
            windup(&mut d, Move::Dodge);
            assert_eq!(d.tick(0.025, 1.5, 1.), Some(Cue::DodgeAvoided));
            match class {
                FighterClass::Samurai => {
                    d.player = Action::new(Move::Dash);
                    let hp = d.target_hp;
                    d.tick(0.24, 2.45, 1.);
                    assert!(d.target_hp < hp);
                    assert_eq!(d.talent_evade_left, 0.);
                }
                FighterClass::Barbarian => assert_eq!(d.rage, 25),
                FighterClass::Archer => {
                    d.player = Action::new(Move::Idle);
                    d.input(X);
                    assert!((d.player.shot_contact(Shot::Normal) - 0.14).abs() < 0.001);
                    assert_eq!(d.talent_evade_left, 0.);
                }
                FighterClass::Mage => assert!(d.mana > 38.0),
            }
        }
        let mut d = fighter(FighterClass::Barbarian, "48");
        windup(&mut d, Move::Dodge);
        d.tick(0.025, 5., 1.);
        assert_eq!(d.rage, 0);
    }
    #[test]
    fn barbarian_block_reduces_the_rage_spend_on_real_e_chain() {
        let mut d = fighter(FighterClass::Barbarian, "3");
        windup(&mut d, Move::Parry);
        assert!(matches!(d.tick(0.025, 1.5, 1.), Some(Cue::Block(_))));
        d.rage = 45;
        d.input(E);
        assert_eq!(d.player.pose, Move::Heavy);
        assert!(d.player.linked);
        assert!(d.rage_surge);
        assert_eq!(d.rage, 0);
    }
    #[test]
    fn barbarian_raging_e_expands_and_charges_a_shield_break() {
        let mut d = fighter(FighterClass::Barbarian, "12");
        d.rage = 60;
        let base = d.heavy_radius();
        d.input(E);
        assert!(d.rage_surge);
        assert!((d.heavy_radius() - base - 0.8).abs() < 0.01);
        d.tick(HEAVY_CONTACT + 0.02, base + 0.5, 1.);
        assert!(d.talent_combo_left > 0.);
        d.shield = true;
        d.target = Action::new(Move::Guard);
        d.player = Action::new(Move::Idle);
        d.input(Q);
        assert_eq!(d.tick(0.24, 1.5, 1.), Some(Cue::ShieldBreak));
        assert_eq!(d.talent_combo_left, 0.);
    }
    #[test]
    fn archer_mark_only_needs_normal_hits_and_e_consumes_once() {
        let mut d = fighter(FighterClass::Archer, "3");
        for _ in 0..2 {
            d.ranged_hit = Some((Shot::Normal, 1.0));
            d.tick(0.01, 4., 1.);
        }
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Pierce, 57)));
        assert!(d.archer_mark_left > 0.);
        d.dash_left = 6.;
        d.ranged_hit = Some((Shot::Volley, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 32)));
        assert!(d.dash_left < 4.0);
        assert_eq!(d.archer_mark_left, 0.);
        d.ranged_hit = Some((Shot::Volley, 1.0));
        assert_eq!(d.tick(0.01, 4., 1.), Some(Cue::Arrow(Shot::Volley, 14)));
    }
    #[test]
    fn archer_backstep_talents_release_real_fans() {
        for (keys, shot, count) in [(X, Shot::Normal, 3), (E, Shot::Volley, 5)] {
            let mut d = fighter(FighterClass::Archer, "12");
            d.input(C);
            d.tick(0.20, 4., 1.);
            d.input(keys);
            d.tick(0.13, 4., 1.);
            d.input(Keys::default());
            assert_eq!(d.player.pose, Move::Shoot(shot));
            assert!(d.player.linked);
            assert_eq!(d.player.projectile_angles(shot).len(), count);
        }
        let mut d = fighter(FighterClass::Archer, "12");
        d.input(X);
        assert_eq!(d.player.projectile_angles(Shot::Normal).len(), 1);
    }
    #[test]
    fn mage_successful_ward_allows_discounted_linked_q() {
        let mut d = fighter(FighterClass::Mage, "3");
        windup(&mut d, Move::Parry);
        assert!(matches!(d.tick(0.025, 1.5, 1.), Some(Cue::Block(_))));
        assert_eq!(d.mana_cost_q(), 10.0);
        d.mana = 13.;
        d.input(Q);
        assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
        assert!(d.player.linked);
        assert_eq!(d.mana, 3.);
        assert_eq!(d.mana_cost_q(), 30.);
    }
    #[test]
    fn mage_q_opens_larger_area_then_e_restores_mana_only_on_hit() {
        let mut d = fighter(FighterClass::Mage, "12");
        let base = d.heavy_radius();
        d.ranged_hit = Some((Shot::Pierce, 1.));
        d.tick(0.01, 4., 1.);
        assert!(d.heavy_radius() > base + 0.7);
        d.player = Action::new(Move::Heavy);
        d.player_spell_distance = base + 0.5;
        d.mana = 10.;
        let hp = d.target_hp;
        d.tick(HEAVY_CONTACT + 0.01, 5., 1.);
        assert!(d.target_hp < hp);
        assert_eq!(d.talent_combo_left, 0.);
        assert!(d.mana >= 30.);
    }
}

#[cfg(test)]
mod ultimate_tests {
    use super::*;
    fn ready(class: FighterClass) -> Duel {
        let mut d = Duel::default().with_class(class);
        d.target_wait = 20.0;
        d.target_hp = 180;
        d
    }
    #[test]
    fn ultimate_pulse_token_is_lazy_one_use_and_reuses_only_spatial_test() {
        let mut d = ready(FighterClass::Samurai);
        assert!(d.activate_ultimate([0., 0.]));
        assert!(d.take_ultimate_pulse(0).is_none());
        d.player.elapsed = 1.1;
        let pulse = d.take_ultimate_pulse(0).unwrap();
        assert_eq!(d.ultimate_landed, 1);
        assert_eq!(d.ultimate_impacts, 1);
        assert!(d.take_ultimate_pulse(0).is_none());
        assert!(d.ultimate_pulse_hits(pulse, 1., 1., [0., 0.], false));
        assert!(!d.ultimate_pulse_hits(pulse, 1., -1., [0., 0.], false));
        assert!(!d.ultimate_pulse_hits(pulse, 1., 1., [0., 0.], true));
        assert_eq!(d.ultimate_pulse_damage(pulse), 42);
        assert_eq!(
            d.ultimate_landed, 1,
            "multiple victims cannot consume another pulse"
        );

        let mut terminal = ready(FighterClass::Samurai);
        terminal.target_hp = 1;
        assert!(terminal.activate_ultimate([0., 0.]));
        terminal.tick(1.1, 1., 1.);
        assert!(terminal.won);
        assert_eq!(
            terminal.ultimate_landed, 1,
            "early lethal pulse must not consume later due bits"
        );
        assert_eq!(terminal.ultimate_impacts, 1);
    }

    #[test]
    fn four_ultimates_have_real_distinct_timed_hits_and_one_charge() {
        for (class, damage, impacts) in [
            (FighterClass::Samurai, 169, 3),
            (FighterClass::Barbarian, 172, 1),
            (FighterClass::Archer, 185, 4),
            (FighterClass::Mage, 175, 2),
        ] {
            let mut d = ready(class);
            d.target_hp = 240;
            assert!(d.activate_ultimate([0.0, 0.0]));
            assert!(!d.activate_ultimate([0.0, 0.0]));
            assert_eq!(d.target_hp, 240);
            assert!(!d.player.can_dodge());
            let mut observed = 0;
            for _ in 0..50 {
                d.tick(0.05, 1.0, 1.0);
                observed += d.ultimate_impacts.count_ones();
            }
            assert_eq!(d.target_hp, 240 - damage);
            assert_eq!(observed, impacts);
            assert!(d.ultimate_used);
            assert!(!d.ultimate_available);
            assert!(!d.activate_ultimate([0.0, 0.0]));
        }
    }
    #[test]
    fn locked_next_fight_and_spatial_misses_do_not_damage() {
        let mut locked = ready(FighterClass::Samurai).with_ultimate_available(false);
        assert!(!locked.activate_ultimate([0.0, 0.0]));
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut d = ready(class);
            d.target_location = [8.0, 0.0];
            assert!(d.activate_ultimate([0.0, 0.0]));
            for _ in 0..50 {
                d.tick(0.05, 7.0, -1.0);
            }
            assert_eq!(d.target_hp, 180);
            assert!(d.ultimate_used);
        }
    }
    #[test]
    fn interruption_and_frontal_guard_respected_and_training_restart_restores() {
        let mut d = ready(FighterClass::Mage);
        assert!(d.activate_ultimate([0.0, 0.0]));
        d.player = Action::new(Move::Hit);
        d.tick(2.0, 2.0, 1.0);
        assert_eq!(d.target_hp, 180);
        assert!(d.ultimate_used);
        d.restart();
        assert!(d.ultimate_available && !d.ultimate_used);
        let mut s = ready(FighterClass::Samurai).with_shield(true);
        s.target_hp = 180;
        s.target = Action::new(Move::Guard);
        s.target_wait = 20.0;
        assert!(s.activate_ultimate([0.0, 0.0]));
        s.tick(1.05, 1.0, 1.0);
        assert_eq!(s.target_hp, 180);
    }
}

#[cfg(test)]
mod expanded_tree_tests {
    use super::*;
    fn ready(class: FighterClass, mask: &str) -> Duel {
        let mut d = Duel::new(false)
            .with_class(class)
            .with_talents(Talents::from_query(mask));
        d.target_wait = 100.0;
        d.target_hp = 240;
        d
    }
    #[test]
    fn exclusive_defences_and_ten_point_budget() {
        let t = Talents::from_query("16383");
        assert_eq!(t.0.count_ones(), 10);
        assert!(t.has(7));
        assert!(!t.has(8) && !t.has(9));
        assert_eq!(Talents::from_query("8192"), Talents::default());
        assert_eq!(Talents::from_query("12288").0, 12288);
    }
    #[test]
    fn physical_and_magic_stances_trade_resistance_for_weakness() {
        for (mask, physical, magic) in [
            ("64", 80, 125),
            ("192", 65, 145),
            ("256", 125, 80),
            ("768", 145, 65),
        ] {
            let d = ready(FighterClass::Samurai, mask);
            assert_eq!(d.typed_damage(100, DamageKind::Physical), physical);
            assert_eq!(d.typed_damage(100, DamageKind::Magic), magic);
            assert_eq!(d.typed_damage(100, DamageKind::Fire), magic);
        }
    }
    #[test]
    fn resistance_hits_actual_reflections_and_meteors() {
        for (mask, arrow, meteor) in [("192", 7, 18), ("768", 17, 8)] {
            let mut d = ready(FighterClass::Archer, mask);
            d.reflected_impact();
            assert_eq!(d.player_hp, d.max_hp() - arrow);
            let mut d = ready(FighterClass::Samurai, mask);
            d.target = Action::new(Move::MeteorRain);
            d.target.elapsed = METEOR_FALL - 0.01;
            d.meteor_centers[0] = Some([0., 0.]);
            d.tick(0.02, 4., 1.);
            assert_eq!(d.player_hp, d.max_hp() - meteor);
        }
    }
    #[test]
    fn actual_magic_and_melee_have_distinct_incoming_types() {
        for (mask, physical, magic) in [("192", 15, 26), ("768", 34, 11)] {
            let mut d = ready(FighterClass::Samurai, mask);
            d.target = Action::new(Move::Windup);
            d.target.elapsed = 0.57 - 0.01;
            d.tick(0.02, 1.0, 1.0);
            assert_eq!(d.player_hp, d.max_hp() - physical);
            let mut d = ready(FighterClass::Samurai, mask);
            d.target = Action::new(Move::Cast);
            d.target.elapsed = CAST_CONTACT - 0.01;
            d.hazard_distance = 0.;
            d.tick(0.02, 1.0, 1.0);
            assert_eq!(d.player_hp, d.max_hp() - magic);
        }
    }
    #[test]
    fn one_critical_result_can_scale_different_damage_without_advancing_twice() {
        for mask in ["0", "1024", "3072"] {
            for prior in 0..3 {
                for cue in [
                    Cue::Light(1, 20),
                    Cue::Dash(20),
                    Cue::Heavy(20),
                    Cue::Arrow(Shot::Normal, 20),
                    Cue::Arrow(Shot::Pierce, 20),
                    Cue::Arrow(Shot::Volley, 20),
                ] {
                    let mut shared = Duel::new(false).with_talents(Talents::from_query(mask));
                    shared.crit_hits = prior;
                    let independent = shared.clone();
                    let multiplier = shared.take_critical_multiplier(cue);
                    let expected = match mask {
                        "0" => None,
                        "1024" if prior < 3 => Some(90),
                        "3072" if prior < 2 => Some(80),
                        "3072"
                            if matches!(
                                cue,
                                Cue::Dash(_)
                                    | Cue::Heavy(_)
                                    | Cue::Arrow(Shot::Pierce | Shot::Volley, _)
                            ) =>
                        {
                            Some(200)
                        }
                        _ => Some(175),
                    };
                    assert_eq!(multiplier, expected);
                    let count = shared.crit_hits;
                    let flash = shared.crit_flash;
                    // Independent real target damage may differ due to rune,
                    // stance or armor; only one player-wide proc was consumed.
                    for damage in 0..=u8::MAX {
                        let mut normal = independent.clone();
                        let normal_damage = normal.talent_critical(damage, cue);
                        let actual = Duel::scale_critical_damage(damage, multiplier);
                        assert_eq!(actual, normal_damage);
                        assert_eq!(normal.crit_hits, count);
                        assert_eq!(normal.crit_flash, flash);
                        assert_eq!(shared.crit_hits, count);
                    }
                }
            }
        }
        let mut d = Duel::new(false).with_talents(Talents::from_query("1024"));
        d.crit_hits = 3;
        assert_eq!(d.take_critical_multiplier(Cue::Heavy(20)), Some(175));
        assert_eq!(d.crit_hits, 0);
        assert_eq!(d.crit_flash, 0.85);
        let d = Duel::new(false).with_forge("3", "0");
        assert_eq!(d.forged_leading_damage(20), 26);
        assert_eq!(d.forged_leading_damage(255), 255);
    }

    #[test]
    fn critical_hits_count_actual_landed_attacks_and_reduce_other_hits() {
        let mut d = ready(FighterClass::Archer, "1024");
        for (i, damage) in [8, 8, 8, 15].iter().copied().enumerate() {
            let hp = d.target_hp;
            d.ranged_hit = Some((Shot::Normal, 1.0));
            d.tick(0.01, 4., 1.);
            assert_eq!(hp - d.target_hp, damage, "hit {i}");
        }
        let mut d = ready(FighterClass::Samurai, "3072");
        assert_eq!(d.talent_critical(20, Cue::Light(1, 20)), 16);
        assert_eq!(d.talent_critical(20, Cue::Light(2, 20)), 16);
        assert_eq!(d.talent_critical(20, Cue::Heavy(20)), 40);
        assert!(d.crit_flash > 0.);
        assert_eq!(d.talent_status(), "КРИТИЧЕСКИЙ УДАР");
    }
    #[test]
    fn ultimate_capstones_change_distinct_real_spatial_checks() {
        for (class, distance, facing, target_hp) in [
            (FighterClass::Samurai, 3.0, -0.25, 123),
            (FighterClass::Barbarian, 5.7, 1.0, 120),
            (FighterClass::Archer, 4.0, 1.0, 195),
            (FighterClass::Mage, 3.8, 1.0, 216),
        ] {
            let mut d = ready(class, "12288");
            d.target_location = [distance, 0.];
            assert!(d.activate_ultimate([0., 0.]));
            for _ in 0..50 {
                d.tick(0.05, distance, facing);
            }
            assert_eq!(d.target_hp, target_hp);
            assert!(d.ultimate_used);
            let mut tier1 = ready(class, "4096");
            tier1.target_location = [distance, 0.];
            tier1.activate_ultimate([0., 0.]);
            for _ in 0..50 {
                tier1.tick(0.05, distance, facing);
            }
            assert_eq!(tier1.target_hp, 240);
        }
    }

    #[test]
    fn critical_never_counts_a_miss_or_blocked_arrow() {
        let mut d = ready(FighterClass::Archer, "1024");
        d.ranged_missed = true;
        d.tick(0.01, 5., 1.);
        assert_eq!(d.crit_hits, 0);
        d.shield = true;
        d.target.pose = Move::Guard;
        d.target.elapsed = 0.1;
        d.ranged_hit = Some((Shot::Normal, 1.0));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.crit_hits, 0);
    }

    #[test]
    fn ultimate_evolutions_expand_actual_hit_geometry_at_lower_damage() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut d = ready(class, "12288");
            let distance = class.ultimate_range() + 0.5;
            d.target_location = [distance, 0.];
            assert!(d.activate_ultimate([0., 0.]));
            for _ in 0..50 {
                d.tick(0.05, distance, 1.0);
            }
            assert!(d.target_hp < 240);
            assert!(!d.activate_ultimate([0., 0.]));
            let mut close = ready(class, "12288");
            close.activate_ultimate([0., 0.]);
            for _ in 0..50 {
                close.tick(0.05, 1., 1.);
            }
            let mut base = ready(class, "0");
            base.activate_ultimate([0., 0.]);
            for _ in 0..50 {
                base.tick(0.05, 1., 1.);
            }
            assert!(close.target_hp > base.target_hp);
        }
    }
}

#[cfg(test)]
mod roomier_arena_tests {
    use super::*;

    #[test]
    fn expanded_bounds_add_space_without_scaling_combat_distances() {
        let width_ratio = ARENA_HALF_WIDTH * 2.0 / 11.30;
        let length_ratio = (ARENA_Z_MAX - ARENA_Z_MIN) / 11.85;
        assert!((1.20..=1.25).contains(&width_ratio));
        assert!((1.20..=1.25).contains(&length_ratio));
        assert_eq!(clamp_arena(6.6, 6.4), [6.6, 6.4]);
        assert_eq!(clamp_arena(-6.6, -7.3), [-6.6, -7.3]);
        assert_eq!(clamp_arena(99.0, -99.0), [ARENA_HALF_WIDTH, ARENA_Z_MIN]);
        assert_eq!(clamp_arena(-99.0, 99.0), [-ARENA_HALF_WIDTH, ARENA_Z_MAX]);
        assert_eq!(clamp_arena(0.0, 3.8), [0.0, 3.8]);
        assert_eq!(clamp_arena(0.0, -0.5), [0.0, -0.5]);
        assert_eq!(DODGE_DISTANCE, 3.2);
        assert_eq!(METEOR_RADIUS, 1.25);
        assert_eq!(HEAVY_RADIUS, 3.20);
    }

    #[test]
    fn projectiles_are_not_discarded_at_old_edges() {
        for [x, z] in [[6.7, 0.0], [-6.7, 0.0], [0.0, 6.6], [0.0, -7.5]] {
            assert!(projectile_in_arena(x, z));
        }
        let pad = ARENA_EDGE_PAD;
        assert!(projectile_in_arena(
            ARENA_HALF_WIDTH + pad * 0.5,
            ARENA_Z_MIN - pad * 0.5
        ));
        assert!(!projectile_in_arena(ARENA_HALF_WIDTH + pad + 0.01, 0.0));
        assert!(!projectile_in_arena(0.0, ARENA_Z_MAX + pad + 0.01));
        assert!(!projectile_in_arena(0.0, ARENA_Z_MIN - pad - 0.01));
    }

    #[test]
    fn distant_pursuit_catchup_is_bounded_and_close_combat_unchanged() {
        assert_eq!(pursuit_speed(2.0, false), 1.8);
        assert_eq!(pursuit_speed(4.5, false), 1.8);
        assert_eq!(pursuit_speed(5.2, true), 1.65);
        assert!(pursuit_speed(6.0, false) > 1.8);
        assert!(pursuit_speed(7.0, true) > 1.65);
        assert!((pursuit_speed(20.0, false) - 2.34).abs() < 0.001);
        assert!((pursuit_speed(20.0, true) - 2.01).abs() < 0.001);
        assert!(pursuit_speed(20.0, false) < 4.65);
    }
}

#[cfg(test)]
mod endurance_balance_tests {
    use super::*;
    #[test]
    fn boss_armor_rewards_recovery_and_phase_heal_cannot_exceed_entry_hp() {
        let mut d = Duel::new(false).with_mini(true).with_start_hp("70");
        assert_eq!(d.armored_damage(20), 9);
        d.target = Action::new(Move::Open);
        assert_eq!(d.armored_damage(20), 25);
        d.player_hp = 25;
        d.target_hp = d.enemy_hp_max() * 2 / 3 + 1;
        assert_eq!(d.damage_target(1), Some(Cue::ElitePhase));
        assert_eq!(d.elite_phase(), 2);
        assert_eq!(d.player_hp, 41);
        assert_eq!(d.damage_target(1), None);
        assert_eq!(d.player_hp, 41);
        d.player_hp = 65;
        d.target_hp = d.enemy_hp_max() / 3 + 1;
        assert_eq!(d.damage_target(1), Some(Cue::ElitePhase));
        assert_eq!(d.elite_phase(), 3);
        assert_eq!(d.player_hp, 70);
        assert_eq!(Duel::new(false).armored_damage(20), 20);
    }

    #[test]
    fn melee_can_roll_return_and_land_heavy_during_boss_recovery() {
        // A phase III training attack fixture, then real input/tick and the
        // same eased roll/run distance used by the 3D controller. No HP refill.
        for class in [FighterClass::Samurai, FighterClass::Barbarian] {
            for king in [false, true] {
                let mut d = Duel::new(false)
                    .with_class(class)
                    .with_elite_guard(king)
                    .with_boss(king)
                    .with_shield(!king)
                    .with_mini(!king)
                    .with_practice_phase("3");
                d.target = Action::new(Move::Cleave);
                d.target.elapsed = CLEAVE_CONTACT - 0.20 * d.enemy_action_rate();
                d.target_bearing = 1.0;
                let hp = d.player_hp;
                let target_hp = d.target_hp;
                let mut distance = 1.53_f32;
                let dt = 0.01_f32;
                let mut roll = 0.0;
                let mut attacked = false;
                let mut landed_during_open = false;
                let stamina = d.stamina;
                let cost = d.dodge_cost();
                d.input(Keys {
                    dodge: true,
                    ..Default::default()
                });
                assert_eq!(d.player.pose, Move::Dodge);
                assert_eq!(d.stamina, stamina - cost);
                for _ in 0..300 {
                    if d.player.pose == Move::Dodge {
                        let step =
                            roll_distance(d.player.elapsed + dt) - roll_distance(d.player.elapsed);
                        distance += step;
                        roll += step;
                    } else if d.player.free() && distance > 1.61 {
                        distance -= (4.65 * dt).min(distance - 1.61);
                    } else if d.player.free() && !attacked {
                        d.input(Keys {
                            heavy: true,
                            ..Default::default()
                        });
                        attacked = true;
                    }
                    let was_open = d.boss_open();
                    d.tick(dt, distance, 1.0);
                    if d.target_hp < target_hp {
                        landed_during_open = was_open;
                        break;
                    }
                }
                assert!(
                    (roll - 3.2).abs() < 0.005,
                    "{class:?} king={king} roll={roll}"
                );
                assert!(
                    attacked && landed_during_open,
                    "{class:?} king={king} hp={}/{} pose={:?}",
                    d.target_hp,
                    target_hp,
                    d.target.pose
                );
                assert_eq!(d.player_hp, hp);
            }
        }
        for class in [FighterClass::Archer, FighterClass::Mage] {
            let mut ranged = Duel::new(false).with_class(class).with_mini(true);
            ranged.target = Action::new(Move::Open);
            assert_eq!(ranged.target_action_duration(), ranged.target.duration());
        }
        let mut melee = Duel::new(false).with_mini(true);
        melee.target = Action::new(Move::Open);
        assert_eq!(melee.target_action_duration(), melee.target.duration());
        melee.target_missed = true;
        assert_eq!(melee.target_action_duration(), 1.8);
        melee.bastion_stuck = true;
        assert_eq!(melee.target_action_duration(), 2.8);
        melee.bastion_stuck = false;
        melee.king_core = true;
        assert_eq!(melee.target_action_duration(), KING_CORE_WINDOW);
    }

    #[test]
    fn barbarian_counter_requires_real_defense_and_one_landed_skill() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Barbarian)
            .with_mini(true);
        assert!(d.counter_status().is_empty());
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.player = Action::new(Move::Parry);
        d.player.elapsed = 0.14;
        assert!(matches!(d.tick(0.02, 1.4, 1.0), Some(Cue::Block(_))));
        assert!(d.riposte_left >= 3.9);
        let mut ordinary = d.clone();
        ordinary.riposte_left = 0.0;
        d.target = Action::new(Move::Idle);
        ordinary.target = d.target;
        for fighter in [&mut d, &mut ordinary] {
            fighter.player = Action::new(Move::Dash);
            fighter.tick(0.25, 1.5, 1.0);
        }
        assert!(
            d.target_hp < ordinary.target_hp,
            "defense counter must improve real skill contact"
        );
        assert_eq!(d.riposte_left, 0.0);
        let mut miss = Duel::new(false)
            .with_class(FighterClass::Barbarian)
            .with_mini(true);
        miss.target = Action::new(Move::Windup);
        miss.target.elapsed = 0.56;
        miss.player = Action::new(Move::Parry);
        miss.player.elapsed = 0.14;
        miss.tick(0.02, 1.4, 1.0);
        miss.player = Action::new(Move::Dash);
        let before = miss.target_hp;
        miss.tick(0.25, 12.0, 1.0);
        assert_eq!(miss.target_hp, before);
        assert!(miss.riposte_left > 0.0);
    }

    #[test]
    fn archer_skill_specific_armor_and_guard_break() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_mini(true)
            .with_shield(true);
        assert_eq!(
            d.armored_contact_damage(100, Cue::Arrow(Shot::Normal, 100)),
            35
        );
        assert_eq!(
            d.armored_contact_damage(100, Cue::Arrow(Shot::Pierce, 100)),
            45
        );
        assert_eq!(
            d.armored_contact_damage(100, Cue::Arrow(Shot::Volley, 100)),
            42
        );
        d.target = Action::new(Move::Guard);
        assert_eq!(
            d.armored_contact_damage(100, Cue::Arrow(Shot::Pierce, 100)),
            65
        );
        d.target = Action::new(Move::Open);
        assert_eq!(
            d.armored_contact_damage(100, Cue::Arrow(Shot::Normal, 100)),
            125
        );
    }

    #[test]
    fn bastion_out_of_range_windup_selects_real_telegraphed_pressure() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true);
        d.elite_pattern = 1;
        assert_eq!(d.mini_next().0, Move::Windup);
        assert_eq!(
            d.bastion_pressure(d.mini_next(), 3.0),
            Some((Move::Lunge, Cue::LungeWarning, false))
        );
        assert_eq!(
            d.bastion_pressure(d.mini_next(), 6.0),
            Some((Move::AreaWindup, Cue::AreaWindup, true))
        );
        assert_eq!(
            d.bastion_pressure(d.mini_next(), 1.4),
            Some((Move::Windup, Cue::Windup, false))
        );
        d.target_wait = 0.0;
        d.player_location = [3.0, 0.0];
        let hp = d.player_hp;
        assert_eq!(d.tick(0.01, 3.0, 1.0), Some(Cue::LungeWarning));
        assert_eq!(d.target.pose, Move::Lunge);
        assert_eq!(d.elite_pattern, 2);
        assert_eq!(d.player_hp, hp);
        let mut far = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true);
        far.elite_pattern = 1;
        far.target_wait = 0.0;
        far.player_location = [6.0, 0.0];
        assert_eq!(far.tick(0.01, 6.0, 1.0), Some(Cue::AreaWindup));
        assert_eq!(far.bastion_anchor, Some([6.0, 0.0]));
        far.player_location = [3.9, 0.0];
        let hp = far.player_hp;
        far.tick(ENEMY_AREA_CONTACT, 2.1, 1.0);
        assert_eq!(far.player_hp, hp, "leaving locked mark keeps player safe");
    }

    #[test]
    fn boss_swing_contact_accelerates_by_phase_without_shortening_meteor_or_opening() {
        for phase in 1..=3 {
            let mut d = Duel::new(false).with_elite_guard(true).with_mini(true);
            d.boss_phase = phase;
            d.target = Action::new(Move::Cleave);
            let rate = d.enemy_action_rate();
            assert!((rate - (1.1 + f32::from(phase) * 0.1)).abs() < 0.001);
            let contact = CLEAVE_CONTACT / rate;
            d.tick(contact - 0.02, 1.4, 1.0);
            assert_eq!(d.player_hp, 100);
            d.tick(0.03, 1.4, 1.0);
            assert_eq!(d.player_hp, 76);
            d.target = Action::new(Move::Open);
            assert_eq!(d.enemy_action_rate(), 1.0);
            d.target = Action::new(Move::MeteorRain);
            assert_eq!(d.enemy_action_rate(), 1.0);
        }
        let mut d = Duel::new(false);
        d.target = Action::new(Move::Windup);
        assert_eq!(d.enemy_action_rate(), 1.0);
    }

    #[test]
    fn held_shooting_cannot_starve_requested_ultimate() {
        let mut d = Duel::new(false).with_class(FighterClass::Archer);
        d.target_wait = 100.0;
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        d.tick(0.1, 4.0, 1.0);
        d.request_ultimate();
        assert!(d.ultimate_requested && d.ultimate_available);
        assert!(!d.activate_ultimate([0.0, 0.0]));
        for _ in 0..50 {
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            d.tick(0.01, 4.0, 1.0);
            if d.activate_ultimate([0.0, 0.0]) {
                break;
            }
        }
        assert!(d.ultimate_used && !d.ultimate_requested && !d.ultimate_available);
        assert!(matches!(
            d.player.pose,
            Move::Ultimate(FighterClass::Archer)
        ));
    }

    #[test]
    fn archer_volley_has_three_separate_contacts_and_no_repeated_cooldown_proc() {
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_cards(Cards::from_query("echo"));
        d.target_wait = 100.0;
        d.target_hp = 500;
        d.dash_left = 5.0;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        let mut waves = 0;
        for i in 0..135 {
            d.tick(0.01, 4.0, 1.0);
            if let Some(Shot::Volley) = d.released_shot.take() {
                waves += 1;
                d.ranged_hit = Some((Shot::Volley, 1.0));
                d.ranged_followup = waves > 1;
                assert!(((i + 1) as f32 * 0.01 - (0.54 + (waves - 1) as f32 * 0.26)).abs() < 0.03);
            }
        }
        assert_eq!(waves, 3);
        assert_eq!(d.target_hp, 500 - 3 * 11);
        assert!(
            (d.dash_left - 2.15).abs() < 0.03,
            "E cooldown proc should occur once"
        );
        assert!(d.heavy_left > 6.5);
    }

    #[test]
    fn archer_skilled_fire_outdamages_continuous_normals() {
        let trial = |skills| {
            let mut d = Duel::new(false).with_class(FighterClass::Archer);
            d.target_hp = 3000;
            d.target_wait = 100.0;
            for _ in 0..2000 {
                d.input(Keys {
                    light: true,
                    dash: skills && d.dash_left <= 0.0,
                    heavy: skills && d.heavy_left <= 0.0,
                    ..Default::default()
                });
                d.tick(0.01, 4.0, 1.0);
                if let Some(shot) = d.released_shot.take() {
                    d.ranged_hit = Some((shot, 1.0));
                    d.ranged_linked = d.player.linked;
                    d.ranged_followup = shot == Shot::Volley && d.player.volley_waves > 1;
                }
            }
            3000 - d.target_hp
        };
        let basic = trial(false);
        let combo = trial(true);
        println!("Archer 20s continuous normals={basic}, alternating skills={combo}");
        assert!(u32::from(combo) * 100 >= u32::from(basic) * 115);
    }

    #[test]
    fn archer_precise_backstep_triggers_defensive_relics_but_not_ordinary_spam() {
        let make = || {
            Duel::equipped(false, Gear::Mirror)
                .with_class(FighterClass::Archer)
                .with_equipment(Weapon::Recurve, Armor::Guard)
                .with_boss_relic(BossRelic::Crown)
        };
        let mut d = make();
        d.stamina = 40.0;
        d.stamina_delay = 1.0;
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.player = Action::new(Move::Backstep);
        d.player.elapsed = 0.14;
        assert_eq!(d.tick(0.02, 1.4, 1.0), Some(Cue::DodgeAvoided));
        assert_eq!(d.player_hp, 90);
        assert_eq!(d.stamina, 56.0);
        assert!(d.relic_ready && d.boss_relic_left > 4.9);
        let mut too_late = make();
        too_late.target = Action::new(Move::Windup);
        too_late.target.elapsed = 0.56;
        too_late.player = Action::new(Move::Backstep);
        too_late.player.elapsed = 0.33;
        assert!(matches!(too_late.tick(0.02, 1.4, 1.0), Some(Cue::Hurt(_))));
        assert!(!too_late.relic_ready);
        let mut area = make();
        area.target = Action::new(Move::AreaWindup);
        area.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        area.player = Action::new(Move::Backstep);
        area.player.elapsed = 0.14;
        assert!(matches!(area.tick(0.02, 1.4, 1.0), Some(Cue::Hurt(_))));
    }

    // Accelerated combat-rules exercise: actual action timers, linking, phase and
    // armor rules. Every released projectile is assumed to connect immediately;
    // incoming wounds are forgiven to measure sustained output, not survivability.
    #[test]
    fn sustained_damage_benchmark() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            for boss in [false, true] {
                let mut d = Duel::new(false)
                    .with_class(class)
                    .with_elite_guard(boss)
                    .with_boss(boss)
                    .with_mini(!boss);
                let mut time = 0.0;
                let mut phase_changes = 0;
                let mut last_phase = 1;
                let range = if matches!(class, FighterClass::Archer | FighterClass::Mage) {
                    4.0
                } else {
                    1.4
                };
                while time < 1800.0 && !d.won {
                    let keys = Keys {
                        light: true,
                        dash: d.dash_left <= 0.0,
                        heavy: d.heavy_left <= 0.0,
                        ..Default::default()
                    };
                    d.input(keys);
                    d.player_spell_distance = 0.0;
                    d.tick(0.02, range, 1.0);
                    if let Some(shot) = d.released_shot.take() {
                        d.ranged_hit = Some((shot, 1.0));
                        d.ranged_linked = d.player.linked;
                    }
                    // Measure offensive duration without dying from this stationary test.
                    d.player_hp = d.max_hp();
                    d.lost = false;
                    if d.player.pose == Move::Down {
                        d.player = Action::new(Move::Idle);
                    }
                    if last_phase != d.elite_phase() {
                        phase_changes += 1;
                        last_phase = d.elite_phase();
                    }
                    time += 0.02;
                }
                println!(
                    "{class:?} boss={boss}: {time:.1}s, phase transitions={phase_changes}, HP={}",
                    d.target_hp
                );
                assert!(d.won, "test must finish");
                assert!(
                    time >= if boss { 600.0 } else { 300.0 },
                    "baseline sustained damage defeats boss too fast"
                );
                assert_eq!(phase_changes, 2);
            }
        }
    }
}

#[cfg(test)]
mod smith_tests {
    use super::*;
    #[test]
    fn smith_ranks_validate_and_persist_through_restart() {
        let bad = Duel::new(false).with_forge("4", "-1");
        assert_eq!((bad.forge_weapon, bad.forge_armor), (0, 0));
        let mut d = Duel::new(false).with_forge("3", "2");
        assert_eq!((d.forge_weapon, d.forge_armor), (3, 2));
        d.restart();
        assert_eq!((d.forge_weapon, d.forge_armor), (3, 2));
    }

    #[test]
    fn forge_damage_only_on_real_hit_and_armor_reduces_direct_contact() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let attack = |rank: &str| {
                let mut d = Duel::new(false).with_class(class).with_forge(rank, "0");
                d.target_wait = 100.;
                d.target_hp = 240;
                if matches!(class, FighterClass::Mage | FighterClass::Archer) {
                    d.ranged_hit = Some((Shot::Normal, 1.0));
                    d.tick(0.01, 4., 1.);
                } else {
                    d.player = Action::new(Move::Light(1));
                    d.tick(LIGHT_CONTACT + 0.01, 1., 1.);
                }
                240 - d.target_hp
            };
            assert_eq!(attack("3"), attack("0") + 6);
        }
        let mut d = Duel::new(false).with_forge("3", "2");
        d.target_wait = 100.;
        d.player = Action::new(Move::Light(1));
        d.tick(LIGHT_CONTACT + 0.01, 6., 1.);
        assert_eq!(d.target_hp, MAX_TARGET_HP);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.56;
        d.player = Action::new(Move::Idle);
        d.tick(0.02, 1., 1.);
        assert_eq!(d.player_hp, 78);
    }
}

#[cfg(test)]
mod new_boss_hazard_tests {
    use super::*;
    fn boss(queen: bool, phase: &str) -> Duel {
        Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_chapter2(queen, queen)
            .with_practice_phase(phase)
    }
    #[test]
    fn king_rifts_lock_independently_and_use_real_rectangular_hit_zones() {
        let mut d = boss(false, "3");
        assert_eq!(d.elite_phase(), 3);
        d.target_wait = 0.0;
        d.player_location = [1.0, 2.0];
        d.tick(0.01, 5.0, 1.0);
        assert_eq!(d.target.pose, Move::MeteorRain);
        assert_eq!(d.meteor_centers[0], Some([1.0, 2.0]));
        d.player_location = [2.5, 2.0];
        d.tick(0.62, 5.0, 1.0);
        assert_eq!(d.meteor_centers[1], Some([2.5, 2.0]));
        // First stripe is vertical; an actual sideways step leaves that locked strip.
        d.tick(0.55, 5.0, 1.0);
        assert_eq!(d.player_hp, 100);
        assert_eq!(d.meteor_impacts & 1, 1);
        d.player_location = [3.5, 2.1];
        d.tick(0.61, 5.0, 1.0);
        assert_eq!(
            d.player_hp, 83,
            "second stripe is horizontal and still hits along its length"
        );
        assert!(GroundHazard::Rift.contains(2, [1., 1.]));
        assert!(!GroundHazard::Rift.contains(2, [1., -1.]));
        assert!(!GroundHazard::Rift.contains(0, [0., 6.0]));
    }

    #[test]
    fn queen_alternates_safe_center_with_dangerous_core() {
        let mut d = boss(true, "3");
        d.target_wait = 0.0;
        d.tick(0.01, 5.0, 1.0);
        assert_eq!(d.target.pose, Move::MeteorRain);
        d.tick(1.16, 5.0, 1.0); // safe center of first ring
        assert_eq!(d.player_hp, 100);
        d.tick(0.6, 5.0, 1.0); // second wave hits core of locked circle
        assert_eq!(d.player_hp, 82);
        assert!(GroundHazard::Orbit.contains(0, [1.2, 0.]));
        assert!(!GroundHazard::Orbit.contains(0, [0., 0.]));
        assert!(!GroundHazard::Orbit.contains(0, [3., 0.]));
        assert!(GroundHazard::Orbit.contains(1, [0., 0.]));
        assert!(!GroundHazard::Orbit.contains(1, [2., 0.]));
    }

    #[test]
    fn training_phase_limits_and_restart_preserve_phase_not_campaign_progress() {
        let mut king = boss(false, "3");
        let hp = king.enemy_hp_max() / 3;
        assert_eq!(king.target_hp, hp);
        assert_eq!(king.player_hp, king.max_hp());
        king.target_hp -= 10;
        king.restart();
        assert_eq!(king.elite_phase(), 3);
        assert_eq!(king.target_hp, hp);
        assert_eq!(boss(false, "4").elite_phase(), 1);
        assert_eq!(Duel::new(false).with_practice_phase("3").elite_phase(), 1);
        assert_eq!(boss(false, "1").elite_next().0, Move::AreaWindup);
    }

    #[test]
    fn shield_and_knight_have_actual_phase_specific_followups() {
        for (mut d, state) in [
            (
                Duel::new(false)
                    .with_shield(true)
                    .with_mini(true)
                    .with_practice_phase("2"),
                Move::Guard,
            ),
            (
                Duel::new(false)
                    .with_elite_guard(true)
                    .with_mini(true)
                    .with_practice_phase("3"),
                Move::Lunge,
            ),
        ] {
            d.target = Action::new(state);
            d.target.elapsed = d.target.duration();
            d.target.contact_done = true;
            d.tick(0.01, 1.5, 1.0);
            assert_eq!(d.target.pose, Move::Cleave);
        }
    }
}

#[cfg(test)]
mod bastion_phase_tests {
    use super::*;
    fn bastion(phase: &str) -> Duel {
        Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true)
            .with_practice_phase(phase)
    }

    #[test]
    fn charge_locks_old_position_and_its_followup_has_exact_radius() {
        let mut d = bastion("2");
        d.elite_pattern = 1;
        d.target_wait = 0.0;
        d.player_location = [2.0, 3.0];
        d.tick(0.01, 3.0, 1.0);
        assert_eq!(d.target.pose, Move::Lunge);
        assert_eq!(d.bastion_anchor, Some([2.0, 3.0]));
        d.player_location = [4.0, 3.0];
        d.target.elapsed = d.target.duration();
        d.target.contact_done = true;
        d.tick(0.01, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::AreaWindup);
        assert_eq!(d.bastion_anchor, Some([2.0, 3.0]));
        assert_eq!(d.enemy_action_rate(), 1.0);
        let hp = d.player_hp;
        d.player_location = [3.66, 3.0];
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.tick(0.02, 0.1, 1.0);
        assert!(d.bastion_impact);
        assert_eq!(
            d.player_hp, hp,
            "standing outside old mark is safe even if near boss"
        );
        d.target.contact_done = false;
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.player_location = [3.64, 3.0];
        d.tick(0.02, 6.0, 1.0);
        assert!(
            d.player_hp < hp,
            "inside old mark is hit even far from boss"
        );
    }

    #[test]
    fn precise_backstep_earns_one_volley_after_real_threat() {
        let mut d = bastion("2");
        d.target = Action::new(Move::Lunge);
        d.target.elapsed = LUNGE_CONTACT - 0.02;
        d.bastion_anchor = Some([0., 0.]);
        d.player = Action::new(Move::Backstep);
        d.player.elapsed = 0.15;
        d.heavy_left = 5.;
        let hp = d.player_hp;
        assert_eq!(d.tick(0.02, 1.5, 1.0), Some(Cue::DodgeAvoided));
        assert_eq!(d.player_hp, hp);
        assert!(d.heavy_left < 2.1);
        assert_eq!(d.archer_combo_hit(Cue::Arrow(Shot::Volley, 14), false), 22);
        assert_eq!(d.archer_combo_hit(Cue::Arrow(Shot::Volley, 14), false), 0);
        let mut d = bastion("2");
        d.input(Keys {
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.bastion_counter_left, 0.);
    }

    #[test]
    fn phase_two_floor_grate_is_position_not_collision_or_free_damage() {
        let [cx, cz] = BASTION_BRACE_CENTERS[0];
        assert!(bastion_brace_contains([cx, cz]));
        assert!(bastion_brace_contains([
            cx + BASTION_BRACE_RADIUS - 0.01,
            cz
        ]));
        assert!(!bastion_brace_contains([
            cx + BASTION_BRACE_RADIUS + 0.01,
            cz
        ]));
        assert!(!bastion_brace_contains([0.0, 0.0]));
        assert!(!bastion_brace_contains([f32::NAN, cz]));
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            for inside_hit in [false, true] {
                let mut outcomes = Vec::new();
                for anchor in [[cx, cz], [0.0, 0.0]] {
                    let mut d = bastion("2").with_class(class);
                    d.bastion_anchor = Some(anchor);
                    assert_eq!(d.bastion_brace_armed(), bastion_brace_contains(anchor));
                    d.target = Action::new(Move::AreaWindup);
                    d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
                    d.player_location = [anchor[0] + if inside_hit { 0.0 } else { 2.5 }, anchor[1]];
                    let hp = d.player_hp;
                    let enemy = d.target_hp;
                    d.tick(0.02, 4.0, 1.0);
                    assert!(d.bastion_impact);
                    assert_eq!(d.player_hp < hp, inside_hit);
                    assert_eq!(d.target_hp, enemy);
                    let actual_damage = hp - d.player_hp;
                    d.target.elapsed = d.target.duration();
                    d.tick(0.01, 4.0, 1.0);
                    assert_eq!(d.target.pose, Move::Open);
                    assert_eq!(d.bastion_stuck, bastion_brace_contains(anchor));
                    assert!(d.bastion_anchor.is_none());
                    assert_eq!(d.target_hp, enemy);
                    outcomes.push((actual_damage, d.target_action_duration()));
                }
                assert_eq!(
                    outcomes[0].0, outcomes[1].0,
                    "grate never changes hit damage"
                );
                assert_eq!(outcomes[0].1, 2.8);
                assert!(outcomes[1].1 < 2.8);
            }
        }
        for phase in ["1", "3"] {
            let mut d = bastion(phase);
            d.bastion_anchor = Some([cx, cz]);
            assert!(!d.bastion_brace_armed());
        }
        let mut other = Duel::new(true).with_mini(true).with_practice_phase("2");
        other.bastion_anchor = Some([cx, cz]);
        assert!(!other.bastion_brace_armed());
    }

    #[test]
    fn floor_grate_anchor_and_stuck_window_survive_checkpoint_copy() {
        let base = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true);
        let mut d = base.clone();
        while d.boss_phase == 1 {
            d.damage_target(255);
        }
        let [cx, cz] = BASTION_BRACE_CENTERS[1];
        d.bastion_anchor = Some([cx, cz]);
        d.player_location = [cx - 2.5, cz];
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        let mut restored = d.checkpoint_copy();
        assert!(restored.validates_checkpoint(&base));
        for scenario in [&mut d, &mut restored] {
            assert!(scenario.bastion_brace_armed());
            scenario.tick(0.02, 4.0, 1.0);
            scenario.target.elapsed = scenario.target.duration();
            scenario.tick(0.01, 4.0, 1.0);
            assert!(scenario.bastion_stuck && scenario.boss_open());
        }
        assert_eq!(restored.target_hp, d.target_hp);
        assert_eq!(restored.player_hp, d.player_hp);
        let mut frozen = restored.checkpoint_copy();
        assert!(frozen.validates_checkpoint(&base));
        frozen.target.elapsed = 2.70;
        frozen.tick(0.01, 4.0, 1.0);
        assert!(frozen.bastion_stuck && frozen.boss_open());
        frozen.target.elapsed = 2.80;
        frozen.tick(0.01, 4.0, 1.0);
        assert!(!frozen.bastion_stuck && !frozen.boss_open());
    }

    #[test]
    fn final_shield_impact_has_finite_recovery_without_requiring_ultimate() {
        let mut d = bastion("3").with_ultimate_available(false);
        d.target = Action::new(Move::AreaWindup);
        d.target.elapsed = d.target.duration();
        d.target.contact_done = true;
        d.bastion_anchor = Some([0., 0.]);
        d.tick(0.01, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert!(d.bastion_stuck && d.bastion_anchor.is_none());
        d.target.elapsed = 2.70;
        d.tick(0.01, 4.0, 1.0);
        assert!(d.bastion_stuck && d.boss_open());
        d.target.elapsed = 2.80;
        d.tick(0.01, 4.0, 1.0);
        assert!(!d.bastion_stuck);
        assert!(!d.boss_open());
    }
}

#[cfg(test)]
mod archer_defensive_cancel_tests {
    use super::*;
    #[test]
    fn held_shooting_can_roll_during_all_draws_without_free_arrow_or_cooldown_reset() {
        for shot in [Shot::Normal, Shot::Pierce, Shot::Volley] {
            let mut d = Duel::new(false).with_class(FighterClass::Archer);
            d.begin_action(Move::Shoot(shot), false);
            d.player.elapsed = 0.04;
            assert!(d.player.can_dodge());
            d.input(Keys {
                light: true,
                dodge: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Dodge);
            assert_eq!(d.stamina, 100.0 - DODGE_COST);
            assert_eq!(d.dodge_left, DODGE_RECHARGE);
            assert!(d.queued_link.is_none());
            d.tick(0.10, 4., 1.);
            assert!(d.released_shot.is_none());
            let stamina = d.stamina;
            d.input(Keys {
                light: true,
                dodge: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Dodge);
            assert_eq!(d.stamina, stamina);
            d.tick(0.64, 4., 1.);
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Shoot(Shot::Normal));
            assert!(d.dodge_left > 0.);
        }
    }

    #[test]
    fn precise_backstep_has_priority_over_held_draw_and_uses_its_own_cooldown() {
        let mut d = Duel::new(false).with_class(FighterClass::Archer);
        d.begin_action(Move::Shoot(Shot::Pierce), false);
        d.player.elapsed = 0.04;
        d.input(Keys {
            light: true,
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Backstep);
        assert_eq!(d.parry_left, 4.);
        assert_eq!(d.stamina, 100.);
        d.tick(0.44, 4., 1.);
        d.input(Keys {
            light: true,
            parry: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Shoot(Shot::Normal));
        assert!(d.parry_left > 0.);
    }
}
#[cfg(test)]
mod archer_link_input_tests {
    use super::*;
    #[test]
    fn one_skill_press_at_start_of_held_normal_is_buffered_once() {
        for (key, link, shot) in [
            (
                Keys {
                    light: true,
                    dash: true,
                    ..Default::default()
                },
                Link::Q,
                Shot::Pierce,
            ),
            (
                Keys {
                    light: true,
                    heavy: true,
                    ..Default::default()
                },
                Link::E,
                Shot::Volley,
            ),
        ] {
            let mut d = Duel::new(false).with_class(FighterClass::Archer);
            d.target_wait = 10.;
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            d.input(key); // real single edge, during the very first frame of drawing
            assert_eq!(d.queued_link, Some(link));
            for _ in 0..36 {
                d.tick(0.01, 4., 1.);
                d.input(Keys {
                    light: true,
                    ..Default::default()
                });
            }
            assert_eq!(d.player.pose, Move::Shoot(shot));
            assert!(d.player.linked);
            assert!(if shot == Shot::Pierce {
                d.dash_left > 0.
            } else {
                d.heavy_left > 0.
            });
        }
    }
}

impl Duel {
    /// Reject mismatched encounter/loadout and impossible state instead of
    /// reconstructing a convenient fresh fight. Local saves are not a server
    /// anti-cheat system; this is structural, range and consistency validation.
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn validates_checkpoint(&self, base: &Self) -> bool {
        let immutable = self.gear == base.gear
            && self.boss_relic == base.boss_relic
            && self.rune == base.rune
            && self.talents == base.talents
            && self.cards == base.cards
            && self.class == base.class
            && self.technique == base.technique
            && self.q_skill == base.q_skill
            && self.q_skill == self.q_skill.for_class(self.class)
            && self.weapon == base.weapon
            && self.armor == base.armor
            && self.forge_weapon == base.forge_weapon
            && self.forge_armor == base.forge_armor
            && self.kit == base.kit
            && self.cycle == base.cycle
            && self.start_hp == base.start_hp
            && self.stalker == base.stalker
            && self.shield == base.shield
            && self.mage == base.mage
            && self.elite == base.elite
            && self.boss == base.boss
            && self.chapter2 == base.chapter2
            && self.queen == base.queen
            && self.mini == base.mini
            && self.practice_phase == 1;
        if !immutable
            || self.player_hp > base.start_hp
            || self.target_hp > base.enemy_hp_max()
            || self.won != (self.target_hp == 0)
            || self.lost != (self.player_hp == 0)
            || (self.won && self.lost)
            || !(0.0..=172800.0).contains(&self.combat_time)
            || !(1..=3).contains(&self.boss_phase)
            || self.elite_pattern > 3
            || self.class_chain.step > 2
            || !(0.0..=4.0).contains(&self.class_chain.left)
            || !(0.0..=2.0).contains(&self.class_chain.flash)
            || (self.class_chain.step == 0) != (self.class_chain.left == 0.0)
            || ((!self.class_chain_enabled() || self.won || self.lost)
                && !self.class_chain.is_empty())
            || self.hunter_read.normals > 3
            || !(0.0..=4.0).contains(&self.hunter_read.left)
            || ((self.hunter_read.normals == 0) != (self.hunter_read.left == 0.))
            || (!self.hunter_read_enabled() && !self.hunter_read.is_empty())
            || (self.hunter_read.reactive_sweep && self.target.pose != Move::Cleave)
            || ((self.won || self.lost) && !self.hunter_read.is_empty())
            || self.knight_read.early_rolls > 2
            || !(0.0..=KNIGHT_READ_WINDOW).contains(&self.knight_read.left)
            || ((self.knight_read.early_rolls == 0) != (self.knight_read.left == 0.))
            || (!self.obsidian_knight() && !self.knight_read.is_empty())
            || (self.knight_read.pending && self.player.pose != Move::Dodge)
            || (self.knight_read.reactive_cleave && self.target.pose != Move::Cleave)
            || ((self.won || self.lost) && !self.knight_read.is_empty())
            || self.posture.bone_weakpoint > 2
            || (self.posture.bone_weakpoint != 0
                && (!self.executioner() || self.target.pose != Move::Open))
            || (self.posture.bone_weakpoint == 2 && self.posture.strain < BONE_WEAK_POSTURE)
            || self.posture.strain > 100
            || !(0.0..=4.0).contains(&self.posture.rest)
            || (!self.posture_enabled() && !self.posture.is_empty())
            || (self.posture.strain == 100 && (!self.posture_broken() || self.posture.rest != 0.0))
            || (self.posture.strain == 0 && self.posture.rest != 0.0)
            || ((self.won || self.lost) && !self.posture.is_empty())
            || self.shield_pattern > 2
            || self.rage > 100
            || !(0.0..=100.0).contains(&self.mana)
            || !(0.0..=100.0).contains(&self.stamina)
            || self.rune_stacks > 3
            || self.rune_ticks > 4
            || self.crit_hits > 3
            || self.relic_hits > 3
            || self.archer_focus_hits > 2
            || self.combo_hits > 3
            || self.flow_count > 9
            || self.boss_last_skill > 2
            || !(-1.001..=1.001).contains(&self.target_bearing)
            || self.meteor_landed > 7
            || !self.valid_queen_alignment()
            || !self.valid_king_rift_path()
            || self.ultimate_landed >= (1 << self.class.ultimate_times().len())
        {
            return false;
        }
        if self.ultimate_available != (base.ultimate_available && !self.ultimate_used)
            || (self.ultimate_used && !base.ultimate_available)
            || (self.ultimate_requested && !self.ultimate_available)
            || (!self.ultimate_used && self.ultimate_landed != 0)
            || (matches!(self.player.pose, Move::Ultimate(_)) && !self.ultimate_used)
        {
            return false;
        }
        if !(self.boss || self.mini) && self.boss_phase != 1 {
            return false;
        }
        if self.boss || self.mini {
            let maximum = u32::from(base.enemy_hp_max());
            let expected = if u32::from(self.target_hp) <= maximum / 3 {
                3
            } else if u32::from(self.target_hp) <= maximum * 2 / 3 {
                2
            } else {
                1
            };
            if !self.won && self.boss_phase != expected {
                return false;
            }
        }
        let timers = [
            self.talent_guard_left,
            self.crit_flash,
            self.talent_combo_left,
            self.talent_evade_left,
            self.rune_left,
            self.boss_relic_left,
            self.archer_focus_left,
            self.archer_mark_left,
            self.reflection_left,
            self.riposte_left,
            self.wind_left,
            self.mark_left,
            self.bastion_counter_left,
            self.relic_barrier_left,
            self.cue_left,
            self.dash_left,
            self.dodge_left,
            self.heavy_left,
            self.stamina_delay,
            self.parry_left,
            self.target_wait,
            self.flow_left,
            self.rot_pulse_left,
        ];
        if timers.iter().any(|&v| !(0.0..=20.0).contains(&v)) {
            return false;
        }
        let point = |[x, z]: [f32; 2]| {
            (-ARENA_HALF_WIDTH - 0.01..=ARENA_HALF_WIDTH + 0.01).contains(&x)
                && (ARENA_Z_MIN - 0.01..=ARENA_Z_MAX + 0.01).contains(&z)
        };
        if !(0.0..=ROT_PULSE).contains(&self.rot_pulse_left)
            || self
                .rot_pools
                .iter()
                .any(|pool| !(0.0..=ROT_DURATION).contains(&pool.left) || !point(pool.center))
            || self.rot_pools.iter().any(|pool| pool.left > 0.0)
                && (!self.is_king() || self.boss_phase != 2)
            || self.king_core
                && (!self.is_king()
                    || self.boss_phase != 3
                    || self.target.pose != Move::Open
                    || self.elite_pattern != 1
                    || self.won
                    || self.lost
                    || self.target.contact_done)
            || !point(self.player_location)
            || !point(self.target_location)
            || !point(self.backstep_origin)
            || !point(self.ultimate_center)
            || self.meteor_centers.iter().flatten().any(|&p| !point(p))
            || self.bastion_anchor.is_some_and(|p| !point(p))
        {
            return false;
        }
        let action = |a: Action, player: bool| {
            let pose = if player {
                match a.pose {
                    Move::Light(n) => (1..=3).contains(&n),
                    Move::Ultimate(c) => c == self.class,
                    Move::Shoot(shot) => {
                        matches!(self.class, FighterClass::Archer | FighterClass::Mage)
                            && (self.class == FighterClass::Archer || shot != Shot::Volley)
                    }
                    Move::Backstep => self.class == FighterClass::Archer,
                    Move::Idle
                    | Move::Walk
                    | Move::Run
                    | Move::Dodge
                    | Move::Heavy
                    | Move::Parry
                    | Move::Dash
                    | Move::Hit
                    | Move::Down => true,
                    _ => false,
                }
            } else {
                match a.pose {
                    Move::CloseSlash(n) => (1..=2).contains(&n),
                    Move::Idle
                    | Move::Walk
                    | Move::Run
                    | Move::Guard
                    | Move::Cast
                    | Move::Hit
                    | Move::Windup
                    | Move::AreaWindup
                    | Move::Cleave
                    | Move::Nova
                    | Move::EchoCast
                    | Move::MeteorRain
                    | Move::Lunge
                    | Move::Open
                    | Move::Retreat
                    | Move::Countered
                    | Move::Down => true,
                    _ => false,
                }
            };
            let limit = if a.free() || matches!(a.pose, Move::Down) {
                self.combat_time + 1.0
            } else if !player {
                self.target_action_duration() + 0.1
            } else {
                a.duration() + 0.1
            };
            pose && (0.0..=limit).contains(&a.elapsed)
                && matches!(a.arrow_fan, 0 | 3 | 5)
                && a.volley_waves <= 3
        };
        let expected_cadence =
            if self.class == FighterClass::Archer && matches!(self.player.pose, Move::Shoot(_)) {
                RangedCadence::for_weapon(self.weapon)
            } else {
                RangedCadence::Bow
            };
        action(self.player, true)
            && (!self.snare_star() || self.player.pose != Move::Shoot(Shot::Volley))
            && (self.player.pose != Move::Heavy
                || self.class != FighterClass::Archer
                || self.snare_star()
                    && self.player.archery
                    && self.player.contact_done == (self.player.elapsed >= HEAVY_CONTACT)
                    && self.player.volley_waves == 0
                    && self.player.arrow_fan == 0)
            && action(self.target, false)
            && self.target.ranged_cadence == RangedCadence::Bow
            && self.player.ranged_cadence == expected_cadence
            && self.target.q_skill == QSkill::Dash
            && self.player.q_skill
                == if matches!(self.player.pose, Move::Dash | Move::Shoot(Shot::Pierce)) {
                    self.q_skill
                } else {
                    QSkill::Dash
                }
            && self.validates_ranged_q_progress()
            && (expected_cadence == RangedCadence::Bow
                || self.player.archery && !self.player.heavy_draw)
    }

    /// End-of-frame snapshots already applied contacts and emitted flight groups.
    /// Drop only derived/transient display fields, not timers or contact flags.
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn checkpoint_copy(&self) -> Self {
        let mut d = self.clone();
        d.released_shot = None;
        d.ranged_hit = None;
        d.ranged_linked = false;
        d.ranged_followup = false;
        d.ranged_missed = false;
        d.ultimate_impacts = 0;
        d.meteor_impacts = 0;
        d.bastion_impact = false;
        d.rune_flash = false;
        d.periodic_damage = 0;
        d
    }
}

#[cfg(test)]
mod checkpoint_tests {
    use super::*;
    #[test]
    fn restores_committed_ultimate_without_repeating_contacts_or_charge() {
        let base = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true);
        let mut d = base.clone();
        d.player_hp = 43;
        d.target_location = [0., 0.];
        assert!(d.activate_ultimate([0., 0.]));
        d.tick(0.8, 2., 1.);
        let first = d.target_hp;
        assert!(d.ultimate_landed > 0);
        let mut resumed = d.checkpoint_copy();
        assert!(resumed.validates_checkpoint(&base));
        assert_eq!(resumed.player_hp, d.player_hp);
        assert!(resumed.ultimate_used && !resumed.ultimate_available);
        assert_eq!(resumed.target_hp, first);
        assert_eq!(resumed.ultimate_impacts, 0);
        assert!(!resumed.activate_ultimate([0., 0.]));
        resumed.tick(0.01, 2., 1.);
        assert_eq!(
            resumed.target_hp, first,
            "already-landed first ultimate impact cannot replay"
        );
    }
    #[test]
    fn validates_phase_hp_and_rejects_bad_config_or_nonfinite_state() {
        let base = Duel::new(false).with_shield(true).with_mini(true);
        let mut d = base.clone();
        d.damage_target(30);
        d.combat_time = 500.;
        d.target_hp = base.enemy_hp_max() / 2;
        d.boss_phase = 2;
        d.elite_phase_two = true;
        d.player_hp = 34;
        d.stamina = 44.;
        d.dodge_left = 0.77;
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.3;
        assert!(d.validates_checkpoint(&base));
        let copy = d.checkpoint_copy();
        assert_eq!(copy.dodge_left, 0.77);
        assert_eq!(copy.stamina, 44.);
        assert_eq!(copy.player.elapsed, 0.3);
        d.boss_phase = 1;
        assert!(!d.validates_checkpoint(&base));
        d.boss_phase = 2;
        d.forge_weapon = 99;
        assert!(!d.validates_checkpoint(&base));
        d.forge_weapon = base.forge_weapon;
        d.dodge_left = f32::NAN;
        assert!(!d.validates_checkpoint(&base));
    }
    #[test]
    fn restores_each_boss_phase_and_preserves_already_landed_hazard_masks() {
        let base = Duel::new(false).with_elite_guard(true).with_boss(true);
        for phase in 1..=3 {
            let mut d = base.clone();
            d.target_hp = match phase {
                1 => base.enemy_hp_max(),
                2 => base.enemy_hp_max() / 2,
                _ => base.enemy_hp_max() / 4,
            };
            d.boss_phase = phase;
            d.elite_phase_two = phase > 1;
            d.combat_time = 600.;
            d.player_hp = 72;
            if phase > 1 {
                d.target = Action::new(Move::MeteorRain);
                d.target.elapsed = METEOR_FALL + 0.02;
                d.meteor_centers = [Some([0., 0.]), None, None];
                d.meteor_landed = 1;
                d.player_location = [0., 0.];
            }
            assert!(d.validates_checkpoint(&base));
            let mut restored = d.checkpoint_copy();
            #[cfg(feature = "checkpoint-codec")]
            {
                let wire = serde_json::to_string(&restored).unwrap();
                restored = serde_json::from_str::<Duel>(&wire).unwrap();
                assert!(restored.validates_checkpoint(&base));
            }
            assert_eq!(restored.boss_phase, phase);
            assert_eq!(restored.target_hp, d.target_hp);
            assert_eq!(restored.player_hp, d.player_hp);
            assert_eq!(restored.target.elapsed, d.target.elapsed);
            if phase > 1 {
                restored.tick(0.01, 2., 1.);
                assert_eq!(
                    restored.player_hp, d.player_hp,
                    "already landed hazard cannot hit again"
                );
                assert_eq!(restored.meteor_impacts, 0);
            }
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn longbow_draw_marker_roundtrips_and_legacy_action_defaults() {
        let base = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_equipment(Weapon::Longbow, Armor::Ronin);
        let mut d = base.clone();
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        d.tick(0.20, 4.0, 1.0);
        let encoded = serde_json::to_value(d.checkpoint_copy()).unwrap();
        let mut resumed: Duel = serde_json::from_value(encoded.clone()).unwrap();
        assert!(resumed.validates_checkpoint(&base));
        assert!(resumed.player.heavy_draw);
        resumed.tick(0.10, 4.0, 1.0);
        assert!(resumed.released_shot.is_none());
        resumed.tick(0.05, 4.0, 1.0);
        assert_eq!(resumed.released_shot, Some(Shot::Normal));
        let mut legacy = encoded;
        legacy["player"]
            .as_object_mut()
            .unwrap()
            .remove("heavy_draw");
        legacy["target"]
            .as_object_mut()
            .unwrap()
            .remove("heavy_draw");
        let older: Duel = serde_json::from_value(legacy).unwrap();
        assert!(older.validates_checkpoint(&base));
        assert!(!older.player.heavy_draw);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn actual_json_round_trip_preserves_cooldowns_and_contact_flags() {
        let base = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_shield(true)
            .with_mini(true);
        let mut d = base.clone();
        assert!(d.activate_ultimate([0., 0.]));
        d.tick(0.8, 2., 1.);
        d.dodge_left = 0.76;
        d.heavy_left = 1.5;
        d.player_hp = 40;
        d.stamina = 74.;
        let original = d.checkpoint_copy();
        let blob = serde_json::to_string(&original).unwrap();
        let mut restored: Duel = serde_json::from_str(&blob).unwrap();
        assert!(restored.validates_checkpoint(&base));
        assert_eq!(restored.ultimate_landed, original.ultimate_landed);
        assert_eq!(restored.dodge_left, 0.76);
        assert_eq!(restored.heavy_left, 1.5);
        assert_eq!(restored.player_hp, 40);
        assert_eq!(restored.stamina, 74.);
        assert_eq!(restored.target_hp, original.target_hp);
        restored.tick(0.02, 2., 1.);
        assert_eq!(restored.target_hp, original.target_hp);
    }
}

#[cfg(test)]
mod king_corruption_tests {
    use super::*;
    fn king(phase: &str) -> Duel {
        Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_practice_phase(phase)
    }
    #[test]
    fn king_combo_warning_survives_first_contact_miss_and_hurt_until_cleave() {
        let mut d = king("3");
        d.target = Action::new(Move::CloseSlash(1));
        d.target.elapsed = CLOSE_CONTACT_1 - 0.01;
        assert_eq!(d.active_boss_warning(), Some(Cue::CloseWarning(1)));

        // A missed or landed first contact must not suggest recovery:
        // the deterministic second attack still follows.
        d.target.elapsed = CLOSE_CONTACT_1 + 0.01;
        for outcome in [Cue::LungeMiss, Cue::Hurt(10), Cue::Arrow(Shot::Normal, 4)] {
            d.cue = outcome;
            d.cue_left = 0.8;
            assert_eq!(d.active_boss_warning(), Some(Cue::CloseWarning(1)));
        }

        // Test the actual pose transition, not just a synthetic Cleave label.
        d.target.elapsed = d.target.duration() - 0.01;
        d.target.contact_done = true;
        d.tick(0.02, 4., 1.);
        assert_eq!(d.target.pose, Move::Cleave);
        assert_eq!(d.active_boss_warning(), Some(Cue::CleaveWarning));
        d.target.elapsed = CLEAVE_CONTACT + 0.01;
        assert_eq!(d.active_boss_warning(), None);

        // A standalone heavy cleave has the same normal lane warning.
        let mut standalone = king("3");
        standalone.target = Action::new(Move::Cleave);
        assert_eq!(standalone.active_boss_warning(), Some(Cue::CleaveWarning));
        for phase in ["1", "2"] {
            let mut earlier = king(phase);
            earlier.target = Action::new(Move::CloseSlash(1));
            earlier.target.elapsed = CLOSE_CONTACT_1 + 0.01;
            earlier.cue = Cue::LungeMiss;
            assert_eq!(earlier.active_boss_warning(), None);
        }
        let mut queen = king("3");
        queen.queen = true;
        queen.target = Action::new(Move::CloseSlash(1));
        assert_eq!(queen.active_boss_warning(), None);

        d.target = Action::new(Move::CloseSlash(1));
        d.lost = true;
        assert_eq!(d.active_boss_warning(), None);
        d.lost = false;
        d.won = true;
        assert_eq!(d.active_boss_warning(), None);
    }
    #[test]
    fn king_chain_sound_follows_actual_pose_transition_not_transient_hit() {
        let mut d = king("3");
        d.target = Action::new(Move::CloseSlash(1));
        for cue in [
            Cue::CloseWarning(1),
            Cue::Arrow(Shot::Normal, 4),
            Cue::Hurt(10),
        ] {
            d.cue = cue;
            assert_eq!(d.king_chain_sound(Move::Walk), Some("king-feint"));
            assert_eq!(d.king_chain_sound(Move::CloseSlash(1)), None);
        }

        // Real first attack transitions to Cleave without an opening.
        d.target.elapsed = d.target.duration() - 0.01;
        d.target.contact_done = true;
        d.tick(0.02, 4., 1.);
        assert_eq!(d.target.pose, Move::Cleave);
        for cue in [
            Cue::CleaveWarning,
            Cue::Arrow(Shot::Pierce, 12),
            Cue::Hurt(10),
        ] {
            d.cue = cue;
            assert_eq!(d.king_chain_sound(Move::CloseSlash(1)), Some("king-cleave"));
            assert_eq!(d.king_chain_sound(Move::Cleave), None);
        }
        assert_eq!(d.king_chain_sound(Move::Walk), Some("king-cleave"));
        d.target = Action::new(Move::Open);
        assert_eq!(d.king_chain_sound(Move::Cleave), None);

        for phase in ["1", "2"] {
            let mut other = king(phase);
            other.target = Action::new(Move::Cleave);
            assert_eq!(other.king_chain_sound(Move::CloseSlash(1)), None);
        }
        d.target = Action::new(Move::Cleave);
        d.queen = true;
        assert_eq!(d.king_chain_sound(Move::Walk), None);
        d.queen = false;
        d.lost = true;
        assert_eq!(d.king_chain_sound(Move::Walk), None);
        d.lost = false;
        d.won = true;
        assert_eq!(d.king_chain_sound(Move::Walk), None);
    }
    #[test]
    fn king_roots_fix_warning_clock_and_respect_ground_exit() {
        let mut d = king("1");
        d.target = Action::new(Move::AreaWindup);
        assert_eq!(d.enemy_action_rate(), 1.0);
        d.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        d.tick(0.003, 2.60, 1.0);
        assert_eq!(d.player_hp, 100);
        d.tick(0.01, 2.70, 1.0);
        assert_eq!(d.player_hp, 100);
        let mut inside = king("1");
        inside.target = Action::new(Move::AreaWindup);
        inside.target.elapsed = ENEMY_AREA_CONTACT - 0.01;
        inside.tick(0.02, 2.60, 1.0);
        assert!(inside.player_hp < 100);
    }
    #[test]
    fn pools_are_locked_nonstacking_nonstaggering_and_persist_into_recovery() {
        let mut d = king("2");
        d.target_wait = 0.0;
        d.player_location = [1.0, 2.0];
        d.tick(0.01, 5.0, 1.0);
        d.tick(1.16, 5.0, 1.0);
        assert_eq!(d.rot_pools[0].center, [1.0, 2.0]);
        assert_eq!(d.rot_pools[0].left, ROT_DURATION);
        assert_eq!(d.player_hp, 100); // full warning then a pulse gap
        d.player_location = [3.0, 2.0];
        d.tick(0.66, 5.0, 1.0);
        assert_eq!(d.player_hp, 100); // exited exact pool
        d.target = Action::new(Move::Open);
        d.rot_pools[0] = RotPool {
            center: [1.0, 2.0],
            left: 3.0,
        };
        d.rot_pools[1] = d.rot_pools[0]; // overlap is one hazard, not double
        d.rot_pulse_left = 0.01;
        d.player_location = [1.0, 2.0];
        d.player = Action::new(Move::Run);
        d.tick(0.02, 5.0, 1.0);
        assert_eq!(d.player_hp, 94);
        assert_eq!(d.player.pose, Move::Run);
        assert!(d.rot_pools[0].left > 0.0);
        d.player = Action::new(Move::Dodge);
        d.player.elapsed = 0.2;
        d.rot_pulse_left = 0.01;
        d.tick(0.02, 5.0, 1.0);
        assert_eq!(d.player_hp, 94);
        d.player_location = [4.0, 2.0];
        d.tick(0.66, 5.0, 1.0);
        assert_eq!(d.player_hp, 94);
        assert!(GroundHazard::Rot.contains(0, [1.44, 0.0]));
        assert!(!GroundHazard::Rot.contains(0, [1.46, 0.0]));
    }
    #[test]
    fn unarmed_old_rifts_end_in_generic_recovery_without_new_core() {
        let mut d = king("3");
        d.target = Action::new(Move::MeteorRain);
        d.target.elapsed = METEOR_END - 0.01;
        d.meteor_centers = [Some([0.0, 0.0]); 3];
        d.meteor_landed = 7;
        d.tick(0.02, 5.0, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert!(!d.king_core);
        assert_ne!(d.armored_damage(20), 30);
        assert_eq!(d.target_action_duration(), 0.93);
        d.tick(0.95, 5.0, 1.0);
        assert_ne!(d.target.pose, Move::Open);
    }
    #[test]
    #[cfg(feature = "checkpoint-codec")]
    fn pool_checkpoint_roundtrip_validates_geometry_and_remaining_pulse() {
        let base = king("1");
        let mut d = base.clone();
        d.boss_phase = 2;
        d.elite_phase_two = true;
        d.target_hp = d.enemy_hp_max() * 2 / 3;
        d.rot_pools[0] = RotPool {
            center: [1.0, 2.0],
            left: 4.2,
        };
        d.rot_pulse_left = 0.35;
        let json = serde_json::to_string(&d.checkpoint_copy()).unwrap();
        let mut restored: Duel = serde_json::from_str(&json).unwrap();
        assert!(restored.validates_checkpoint(&base));
        assert_eq!(restored.rot_pools[0].left, 4.2);
        assert_eq!(restored.rot_pulse_left, 0.35);
        restored.rot_pools[0].center = [999.0, 0.0];
        assert!(!restored.validates_checkpoint(&base));
    }
    #[test]
    fn finishing_core_clears_vulnerability_flag_before_terminal_checkpoint() {
        let base = king("1");
        let mut d = base.clone();
        d.boss_phase = 3;
        d.elite_phase_two = true;
        d.target_hp = 1;
        d.target = Action::new(Move::Open);
        d.king_core = true;
        assert_eq!(d.damage_target(1), Some(Cue::Win));
        assert!(!d.king_core);
        assert!(d.validates_checkpoint(&base));
    }
}

#[cfg(any(test, feature = "group-core"))]
#[path = "group_core.rs"]
pub mod group_core;

#[cfg(test)]
mod tactical_armored_miniboss_tests {
    use super::*;
    fn bone() -> Duel {
        Duel::new(false).with_mini(true)
    }
    fn coffin() -> Duel {
        Duel::new(false).with_elite_guard(true).with_mini(true)
    }
    fn knight() -> Duel {
        coffin().with_chapter2(true, false)
    }
    fn phase(d: &mut Duel, p: u8) {
        while d.boss_phase < p {
            d.damage_target(255);
        }
        d.target = Action::new(Move::Idle);
        d.target_wait = 0.0;
    }
    fn start(d: &mut Duel, dist: f32, want: Move) {
        d.target_wait = 0.0;
        let hp = d.player_hp;
        d.tick(0.01, dist, 1.0);
        assert_eq!(d.target.pose, want);
        assert_eq!(d.target.elapsed, 0.0);
        assert_eq!(d.player_hp, hp);
    }
    #[test]
    fn distinct_miniboss_identity_range_and_phase() {
        for (ctor, close, mid, p2, p3) in [
            (
                bone as fn() -> Duel,
                Move::Cleave,
                Move::Cleave,
                Move::Windup,
                Move::CloseSlash(1),
            ),
            (
                coffin as fn() -> Duel,
                Move::AreaWindup,
                Move::AreaWindup,
                Move::AreaWindup,
                Move::Cleave,
            ),
            (
                knight as fn() -> Duel,
                Move::CloseSlash(1),
                Move::Lunge,
                Move::Windup,
                Move::CloseSlash(1),
            ),
        ] {
            let mut d = ctor();
            start(&mut d, 1.4, close);
            let mut m = ctor();
            start(&mut m, 2.1, mid);
            let mut p = ctor();
            phase(&mut p, 2);
            start(&mut p, 1.4, p2);
            let mut p = ctor();
            phase(&mut p, 3);
            start(&mut p, 1.4, p3);
            let mut far = ctor();
            far.target_wait = 0.0;
            far.tick(0.01, 6.0, 1.0);
            assert!(far.target.free());
            assert_eq!(far.elite_pattern, 0);
            start(&mut far, 3.25, Move::Lunge);
        }
    }

    #[test]
    fn bone_second_tell_and_geometric_escape_gets_melee_window() {
        let mut d = bone();
        phase(&mut d, 2);
        start(&mut d, 1.4, Move::Windup);
        let rate = d.enemy_action_rate();
        d.tick(0.57 / rate + 0.01, 1.4, 1.0);
        assert!(d.player_hp < 100);
        let hp = d.player_hp;
        d.tick(0.15, 1.4, 1.0);
        assert_eq!(d.target.pose, Move::Cleave);
        assert_eq!(d.target.elapsed, 0.0);
        assert_eq!(d.player_hp, hp);
        let delayed = CLEAVE_CONTACT / d.enemy_action_rate();
        d.tick(delayed - 0.02, 1.4, 1.0);
        assert_eq!(d.player_hp, hp);
        d.target_bearing = 0.;
        d.tick(0.03, 1.4, 1.0);
        assert_eq!(d.player_hp, hp);
        d.tick(0.7, 1.4, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert_eq!(d.target_action_duration(), 1.8);
        let mut miss = bone();
        phase(&mut miss, 2);
        start(&mut miss, 1.4, Move::Windup);
        let rate = miss.enemy_action_rate();
        miss.tick(0.57 / rate + 0.01, 2.8, 1.0);
        miss.tick(0.15, 2.8, 1.0);
        assert_eq!(miss.player_hp, 100);
        assert_eq!(miss.target.pose, Move::Open);
        assert_eq!(miss.target_action_duration(), 1.8);
    }

    #[test]
    fn coffin_guard_circle_growth_uses_exact_visible_radius() {
        let mut d = coffin();
        assert_eq!(d.enemy_area_radius(), ENEMY_AREA_RADIUS);
        phase(&mut d, 2);
        start(&mut d, 2.8, Move::AreaWindup);
        assert_eq!(d.enemy_area_radius(), 2.95);
        phase(&mut d, 3);
        start(&mut d, 3.0, Move::AreaWindup);
        assert_eq!(d.enemy_area_radius(), 3.2);
        let mut inside = d.clone();
        let rate = d.enemy_action_rate();
        inside.tick(ENEMY_AREA_CONTACT / rate + 0.01, 3.19, 1.0);
        assert!(inside.player_hp < 100);
        d.tick(ENEMY_AREA_CONTACT / rate + 0.01, 3.21, 1.0);
        assert_eq!(d.player_hp, 100);
        assert!(d.target_missed);
        d.tick(1.0, 3.21, 1.0);
        assert_eq!(d.target.pose, Move::Open);
        assert_eq!(d.target_action_duration(), 1.8);
    }

    #[test]
    fn knight_poise_and_second_contact_are_real() {
        let mut d = knight();
        phase(&mut d, 2);
        start(&mut d, 1.4, Move::Windup);
        d.player = Action::new(Move::Heavy);
        d.player.elapsed = HEAVY_CONTACT - 0.01;
        let hp = d.target_hp;
        d.tick(0.02, 1.4, 1.0);
        assert!(d.target_hp < hp);
        assert_eq!(
            d.target.pose,
            Move::Windup,
            "poise absorbs ordinary heavy stun, not damage"
        );
        let mut k = knight();
        phase(&mut k, 2);
        start(&mut k, 2.1, Move::Lunge);
        let rate = k.enemy_action_rate();
        k.tick(LUNGE_CONTACT / rate + 0.01, 1.4, 1.0);
        let hp = k.player_hp;
        assert!(hp < 100);
        k.tick(0.2, 1.4, 1.0);
        assert_eq!(k.target.pose, Move::CloseSlash(2));
        assert_eq!(k.target.elapsed, 0.0);
        assert_eq!(k.player_hp, hp);
        let rate = k.enemy_action_rate();
        k.tick(CLOSE_CONTACT_2 / rate - 0.02, 1.4, 1.0);
        assert_eq!(k.player_hp, hp);
        k.tick(0.03, 1.4, 1.0);
        assert!(k.player_hp < hp);
    }

    #[test]
    fn resumed_delayed_contact_neither_replayed_nor_skipped() {
        let base = bone();
        let mut d = base.clone();
        phase(&mut d, 2);
        d.combat_time = 15.;
        d.target = Action::new(Move::Cleave);
        d.target.elapsed = CLEAVE_CONTACT - 0.08;
        let mut r = d.checkpoint_copy();
        assert!(r.validates_checkpoint(&base));
        #[cfg(feature = "checkpoint-codec")]
        {
            r = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
            assert!(r.validates_checkpoint(&base));
        }
        d.tick(0.20, 1.4, 1.0);
        r.tick(0.20, 1.4, 1.0);
        assert_eq!(r.player_hp, d.player_hp);
        assert!(r.player_hp < 100);
        assert!(r.target.contact_done);
        let hp = r.player_hp;
        let mut r = r.checkpoint_copy();
        assert!(r.validates_checkpoint(&base));
        r.tick(0.02, 1.4, 1.0);
        assert_eq!(r.player_hp, hp);
    }
}

#[cfg(test)]
mod adaptive_ash_eater_tests {
    use super::*;
    fn ash(phase: &str, class: FighterClass) -> Duel {
        Duel::new(false)
            .with_mage(true)
            .with_mini(true)
            .with_class(class)
            .with_practice_phase(phase)
    }
    fn select(phase: &str, slot: usize, distance: f32) -> Duel {
        let mut d = ash(phase, FighterClass::Samurai);
        d.target_wait = 0.0;
        d.elite_pattern = slot;
        d.player_location = [0.0, distance];
        let hp = d.player_hp;
        d.tick(0.01, distance, 1.0);
        assert_eq!(d.player_hp, hp, "tell never inflicts immediate damage");
        d
    }
    #[test]
    fn phase_and_visible_range_choose_actual_telegraphed_actions() {
        for (phase, slot, range, pose, cue) in [
            ("1", 0, 3.0, Move::Cast, Cue::CastWarning),
            ("1", 1, 3.0, Move::Nova, Cue::NovaWarning),
            ("1", 1, 1.3, Move::Cast, Cue::CastWarning),
            ("1", 1, 5.4, Move::Cast, Cue::CastWarning),
            ("2", 0, 3.0, Move::MeteorRain, Cue::MeteorWarning),
            ("2", 1, 3.0, Move::Nova, Cue::NovaWarning),
            ("2", 1, 1.3, Move::Cast, Cue::CastWarning),
            ("2", 2, 5.4, Move::Cast, Cue::CastWarning),
            ("3", 0, 3.0, Move::MeteorRain, Cue::MeteorWarning),
            ("3", 1, 3.0, Move::Nova, Cue::NovaWarning),
            ("3", 1, 5.4, Move::Cast, Cue::CastWarning),
            ("3", 2, 3.0, Move::Cast, Cue::CastWarning),
            ("3", 2, 5.4, Move::MeteorRain, Cue::MeteorWarning),
        ] {
            let d = select(phase, slot, range);
            assert_eq!(
                d.target.pose, pose,
                "phase {phase}, slot {slot}, range {range}"
            );
            assert_eq!(d.cue, cue);
            assert_eq!(d.elite_pattern, (slot + 1) % 3);
            assert!(d.ash_eater_tactic(cue).is_some());
            if pose == Move::MeteorRain {
                assert_eq!(d.meteor_centers, [Some([0., range]), None, None]);
            }
        }
        let d = select("3", 2, 6.1);
        assert!(d.target.free());
        assert_eq!(d.elite_pattern, 2);
    }
    #[test]
    fn ring_invites_real_inside_step_and_cast_echo_keep_interrupt_counterplay() {
        let mut ring = select("1", 1, 3.0);
        let hp = ring.player_hp;
        // Enter the safe center after a committed warning. The same Nova
        // cannot become a seal mid-cast when player changes range.
        ring.tick(NOVA_CONTACT, 1.3, 1.0);
        assert_eq!(ring.player_hp, hp);
        assert_eq!(ring.target.pose, Move::Nova);
        let mut exposed = select("1", 1, 3.0);
        exposed.tick(NOVA_CONTACT, 3.0, 1.0);
        assert!(exposed.player_hp < hp);
        let mut cast = select("2", 1, 1.3);
        cast.hazard_distance = 3.0;
        cast.tick(CAST_CONTACT, 1.3, 1.0);
        assert_eq!(cast.player_hp, hp);
        cast.tick(0.50, 1.3, 1.0);
        assert_eq!(cast.target.pose, Move::EchoCast);
        assert_eq!(cast.enemy_action_rate(), 1.0);
        // Heavy attacks genuinely interrupt a newly committed second seal.
        cast.input(Keys {
            heavy: true,
            ..Default::default()
        });
        cast.hazard_distance = 0.0;
        assert_eq!(
            cast.tick(HEAVY_CONTACT + 0.01, 1.3, 1.0),
            Some(Cue::CastInterrupted)
        );
        assert_eq!(cast.target.pose, Move::Countered);
        assert_eq!(cast.ash_interrupt_remaining(), Some(1.8));
        assert_eq!(cast.player_hp, hp);
        cast.tick(1.0, 1.3, 1.0);
        assert_eq!(cast.target.pose, Move::Countered);
        assert!(cast.ash_interrupt_remaining().unwrap() > 0.7);
        assert_eq!(
            cast.player_hp, hp,
            "interrupted second seal must not hit later"
        );
    }
    #[test]
    fn early_piercing_interrupt_earns_recovery_but_late_hit_does_not() {
        let mut d = ash("1", FighterClass::Archer);
        d.target_wait = 0.0;
        d.tick(0.01, 4.0, 1.0);
        assert_eq!(d.target.pose, Move::Cast);
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::CastInterrupted));
        assert_eq!(d.target.pose, Move::Countered);
        assert_eq!(d.ash_interrupt_remaining(), Some(1.8));
        assert!(d.melee_recovery_remaining().is_none());
        // A confirmed contact after the actual first seal has already hit
        // must never claim a second, extended interrupt reward.
        let mut late = ash("1", FighterClass::Archer);
        late.target_wait = 0.0;
        late.tick(0.01, 4.0, 1.0);
        late.hazard_distance = 0.0;
        late.tick(CAST_CONTACT, 4.0, 1.0);
        assert!(late.target.contact_done);
        assert!(late.player_hp < 90);
        late.ranged_hit = Some((Shot::Pierce, 1.0));
        assert_eq!(late.tick(0.01, 4.0, 1.0), Some(Cue::CastInterrupted));
        assert_eq!(late.target.pose, Move::Open);
        assert_eq!(late.ash_interrupt_remaining(), None);
        assert_eq!(late.target_action_duration(), late.target.duration());
    }
    #[test]
    fn only_ash_eater_melee_spacing_changes_and_hud_names_real_interrupt() {
        for c in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let d = ash("1", c);
            assert_eq!(
                d.mage_retreat_distance(),
                if matches!(c, FighterClass::Samurai | FighterClass::Barbarian) {
                    2.2
                } else {
                    3.1
                }
            );
            assert_eq!(
                Duel::new(false)
                    .with_mage(true)
                    .with_class(c)
                    .mage_retreat_distance(),
                3.1
            );
            let text = d.ash_eater_tactic(Cue::CastWarning).unwrap();
            assert_eq!(
                text.contains("Q"),
                matches!(c, FighterClass::Archer | FighterClass::Mage)
            );
            assert_eq!(
                text.contains(" E") || text.contains("/E"),
                c != FighterClass::Archer
            );
        }
        assert_eq!(
            Duel::new(false)
                .with_mini(true)
                .ash_eater_tactic(Cue::NovaWarning),
            None
        );
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn actual_adaptive_ash_pose_and_index_roundtrip_without_reselection() {
        // Preserve the actual committed phase, pose, warning/contact state,
        // and original next index. Old schema unchanged; no new state fields.
        for (phase, slot, range) in [("1", 1, 3.0), ("2", 1, 1.3), ("3", 2, 5.4)] {
            let base = ash("1", FighterClass::Samurai);
            let mut d = base.clone();
            // Arrange threshold HP only in the native fixture, then execute
            // the real phase transition and recovery. Campaign snapshots
            // never admit a practicePhase2/3 constructor.
            let want: u8 = phase.parse().unwrap();
            while d.boss_phase < want {
                d.target_hp = if d.boss_phase == 1 {
                    d.enemy_hp_max() * 2 / 3 + 1
                } else {
                    d.enemy_hp_max() / 3 + 1
                };
                assert_eq!(d.damage_target(1), Some(Cue::ElitePhase));
                d.tick(1.0, 6.1, 1.0);
                d.tick(1.0, 6.1, 1.0);
            }
            d.elite_pattern = slot;
            d.target_wait = 0.0;
            d.player_location = [0., range];
            d.tick(0.01, range, 1.0);
            d.hazard_distance = 3.0;
            d.tick(0.1, range, 1.0);
            assert!(d.validates_checkpoint(&base));
            let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
            let mut resumed: Duel = serde_json::from_str(&raw).unwrap();
            assert!(resumed.validates_checkpoint(&base));
            assert_eq!(resumed.target.pose, d.target.pose);
            assert_eq!(resumed.elite_pattern, d.elite_pattern);
            for _ in 0..50 {
                d.player_location = [0., 1.3];
                resumed.player_location = [0., 1.3];
                d.hazard_distance = 3.0;
                resumed.hazard_distance = 3.0;
                assert_eq!(d.tick(0.05, 1.3, 1.0), resumed.tick(0.05, 1.3, 1.0));
                assert_eq!(
                    serde_json::to_string(&d.checkpoint_copy()).unwrap(),
                    serde_json::to_string(&resumed.checkpoint_copy()).unwrap()
                );
            }
        }
        let base = ash("1", FighterClass::Archer);
        let mut d = base.clone();
        d.target_wait = 0.0;
        d.tick(0.01, 4.0, 1.0);
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        d.tick(0.01, 4.0, 1.0);
        d.tick(0.95, 4.0, 1.0);
        assert!(d.validates_checkpoint(&base));
        let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
        let mut resumed: Duel = serde_json::from_str(&raw).unwrap();
        assert!(resumed.validates_checkpoint(&base));
        assert_eq!(
            resumed.ash_interrupt_remaining(),
            d.ash_interrupt_remaining()
        );
        d.tick(0.6, 4.0, 1.0);
        resumed.tick(0.6, 4.0, 1.0);
        assert_eq!(
            serde_json::to_string(&resumed.checkpoint_copy()).unwrap(),
            serde_json::to_string(&d.checkpoint_copy()).unwrap()
        );
    }
}

#[cfg(test)]
mod astra_pr2_complement_tests {
    use super::*;
    #[test]
    fn executioner_reads_third_light_and_refunds_only_close_side_escape() {
        let mut d = Duel::new(false).with_mini(true);
        d.elite_pattern = 1;
        d.target_wait = 0.0;
        d.player = Action::new(Move::Light(3));
        d.tick(0.01, 1.4, 1.0);
        assert_eq!(d.target.pose, Move::Cleave);
        for (distance, bearing, refund) in [
            (2.0, 0.0, true),
            (5.0, 0.0, false),
            (2.0, 1.0, false),
            (2.0, -0.5, false),
        ] {
            let mut x = Duel::new(false).with_mini(true);
            x.dash_left = 4.0;
            x.target_bearing = bearing;
            x.target = Action::new(Move::Cleave);
            x.target.elapsed = CLEAVE_CONTACT - 0.005;
            x.tick(0.01, distance, 1.0);
            assert_eq!(x.dash_left == 0., refund);
        }
    }
    #[test]
    fn coffin_real_block_and_parry_reward_long_opening_not_other_guards() {
        for c in [FighterClass::Samurai, FighterClass::Barbarian] {
            let mut d = Duel::new(false)
                .with_elite_guard(true)
                .with_mini(true)
                .with_class(c);
            d.target = Action::new(Move::Windup);
            d.target.elapsed = 0.565;
            d.player = Action::new(Move::Parry);
            d.player.elapsed = 0.12;
            let cue = d.tick(0.01, 1.4, 1.0);
            assert!(matches!(cue, Some(Cue::Block(_) | Cue::Parry)));
            assert_eq!(d.target.pose, Move::Countered);
            assert_eq!(d.target_action_duration(), 1.8);
        }
        let mut ordinary = Duel::new(false).with_elite_guard(true);
        ordinary.target = Action::new(Move::Countered);
        assert_eq!(
            ordinary.target_action_duration(),
            ordinary.target.duration()
        );
    }
    #[test]
    fn melee_q_only_interrupts_ash_second_seal() {
        for pose in [Move::Cast, Move::EchoCast] {
            let mut d = Duel::new(false).with_mage(true).with_mini(true);
            d.target = Action::new(pose);
            d.player = Action::new(Move::Dash);
            d.player.elapsed = 0.23;
            let cue = d.tick(0.01, 1.2, 1.0);
            assert_eq!(cue == Some(Cue::CastInterrupted), pose == Move::EchoCast);
            assert_eq!(d.target.pose == Move::Countered, pose == Move::EchoCast);
            if pose == Move::EchoCast {
                assert_eq!(d.target_action_duration(), 1.8);
            }
        }
    }
    #[test]
    fn obsidian_phase_three_close_chain_has_delayed_second_warning() {
        let mut k = Duel::new(false)
            .with_elite_guard(true)
            .with_chapter2(true, false)
            .with_mini(true)
            .with_practice_phase("3");
        k.target = Action::new(Move::CloseSlash(1));
        k.target.elapsed = k.target.duration();
        k.target.contact_done = true;
        let hp = k.player_hp;
        k.tick(0.01, 1.3, 1.0);
        assert_eq!(k.target.pose, Move::Cleave);
        assert_eq!(k.target.elapsed, 0.0);
        assert_eq!(k.player_hp, hp);
        assert_eq!(k.active_boss_warning(), Some(Cue::CleaveWarning));
    }
}

#[cfg(test)]
mod posture_tests {
    use super::*;
    fn bone() -> Duel {
        let mut d = Duel::new(false).with_mini(true);
        assert!(d.posture_enabled());
        d.target_wait = 100.;
        d
    }
    fn contact(d: &mut Duel, pose: Move, t: f32, distance: f32) -> Option<Cue> {
        d.player = Action::new(pose);
        d.player.elapsed = t - 0.005;
        d.tick(0.01, distance, 1.)
    }
    #[test]
    fn only_confirmed_skill_and_defense_build_posture() {
        let mut d = bone();
        contact(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        assert_eq!(d.posture_value(), 0);
        contact(&mut d, Move::Heavy, HEAVY_CONTACT, 9.0);
        assert_eq!(d.posture_value(), 0);
        contact(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.posture_value(), 12);
        contact(&mut d, Move::Dash, 0.235, 1.3);
        assert_eq!(d.posture_value(), 19);
        let mut coffin = Duel::new(false).with_elite_guard(true).with_mini(true);
        coffin.target = Action::new(Move::Windup);
        coffin.target.elapsed = 0.565;
        coffin.player = Action::new(Move::Parry);
        coffin.player.elapsed = 0.12;
        assert_eq!(coffin.tick(0.01, 1.4, 1.), Some(Cue::Parry));
        assert_eq!(coffin.posture_value(), 30);
        assert!(!Duel::new(false).posture_enabled());
    }
    #[test]
    fn break_is_earned_and_miss_does_not_spend_finisher() {
        let mut d = bone();
        for _ in 0..8 {
            contact(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        }
        assert_eq!(d.posture_value(), 96);
        assert_eq!(
            contact(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3),
            Some(Cue::StanceBreak)
        );
        assert!(d.posture_broken());
        assert_eq!(d.posture_remaining(), Some(2.4));
        assert_eq!(contact(&mut d, Move::Dash, 0.235, 9.), Some(Cue::Miss));
        assert!(d.posture_broken());
        let mut normal = d.clone();
        normal.posture = Posture::default();
        let hp = d.target_hp;
        contact(&mut normal, Move::Dash, 0.235, 1.3);
        let normal_damage = hp - normal.target_hp;
        let cue = contact(&mut d, Move::Dash, 0.235, 1.3);
        assert!(matches!(cue, Some(Cue::StanceFinisher(_))));
        assert_eq!(hp - d.target_hp, normal_damage * 3 / 2);
        assert_eq!(d.posture_value(), 0);
        assert!(!d.posture_broken());
    }
    #[test]
    fn projectile_ordinary_and_secondary_volley_do_not_stack_posture() {
        let mut d = bone().with_class(FighterClass::Archer);
        d.ranged_hit = Some((Shot::Normal, 1.));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.posture_value(), 0);
        d.ranged_hit = Some((Shot::Pierce, 1.));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.posture_value(), 7);
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.tick(0.01, 4., 1.);
        assert_eq!(d.posture_value(), 19);
        d.ranged_hit = Some((Shot::Volley, 1.));
        d.ranged_followup = true;
        d.tick(0.01, 4., 1.);
        assert_eq!(d.posture_value(), 19);
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn broken_posture_roundtrip_and_legacy_zero_are_valid() {
        let base = Duel::new(false).with_mini(true);
        let mut d = base.clone();
        let legacy = serde_json::to_value(d.checkpoint_copy()).unwrap();
        assert!(legacy.get("posture").is_none());
        assert!(serde_json::from_value::<Duel>(legacy)
            .unwrap()
            .validates_checkpoint(&base));
        d.earn_posture(100);
        for _ in 0..15 {
            d.tick(0.1, 4., 1.);
        }
        assert!(d.posture_broken());
        assert!(d.validates_checkpoint(&base));
        let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
        let mut restored: Duel = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_checkpoint(&base));
        assert_eq!(restored.posture_remaining(), d.posture_remaining());
        for _ in 0..12 {
            assert_eq!(restored.tick(0.1, 4., 1.), d.tick(0.1, 4., 1.));
        }
        assert_eq!(restored.posture_value(), 0);
        assert!(restored.validates_checkpoint(&base));
    }
    #[test]
    fn posture_decays_and_expired_window_cannot_be_spent() {
        let mut d = bone();
        d.earn_posture(25);
        d.tick(4.1, 10., 1.);
        assert_eq!(d.posture_value(), 22);
        d.earn_posture(100);
        d.tick(2.41, 10., 1.);
        assert_eq!(d.posture_value(), 0);
        assert!(!d.posture_broken());
    }
}

#[cfg(test)]
mod confirmed_class_chain_tests {
    use super::*;
    fn boss(class: FighterClass) -> Duel {
        let mut d = Duel::new(false).with_mini(true).with_class(class);
        d.target_wait = 100.0;
        d
    }
    fn hit(d: &mut Duel, pose: Move, t: f32, distance: f32) -> Option<Cue> {
        d.player = Action::new(pose);
        d.player.elapsed = t - 0.005;
        d.tick(0.01, distance, 1.0)
    }
    fn ranged(d: &mut Duel, shot: Shot, followup: bool) {
        d.ranged_hit = Some((shot, 1.0));
        d.ranged_followup = followup;
        d.tick(0.01, 1.3, 1.0);
    }
    fn defense(d: &mut Duel, pose: Move, elapsed: f32) -> Option<Cue> {
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.565;
        d.player = Action::new(pose);
        d.player.elapsed = elapsed;
        d.tick(0.01, 1.3, 1.0)
    }
    #[test]
    fn samurai_two_landed_lights_and_heavy_earn_posture_not_bonus_hp_damage() {
        let mut d = boss(FighterClass::Samurai);
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        assert_eq!(d.class_chain.step, 1);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        assert_eq!(d.class_chain.step, 2);
        let mut control = d.clone();
        control.chain_reset_progress();
        d.heavy_left = 4.0;
        control.heavy_left = 4.0;
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        hit(&mut control, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.target_hp, control.target_hp);
        assert_eq!(d.posture_value(), control.posture_value() + 12);
        assert_eq!(d.heavy_left, control.heavy_left);
        assert_eq!(d.class_chain.step, 0);
        assert!(d.class_chain.flash > 0.0);
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.posture_value(), 36);
    }
    #[test]
    fn samurai_existing_break_completion_returns_stamina_not_phantom_posture() {
        let mut d = boss(FighterClass::Samurai);
        assert!(d.earn_posture(100));
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        d.stamina = 30.0;
        d.stamina_delay = 1.0;
        assert!(matches!(
            hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3),
            Some(Cue::StanceFinisher(_))
        ));
        assert_eq!(d.stamina, 40.0);
        assert_eq!(d.posture_value(), 0);
        assert_eq!(d.class_chain_status(), "Связка клинка завершена");
    }
    #[test]
    fn new_phase_drops_target_chain_and_no_false_completion_flash() {
        let mut d = boss(FighterClass::Samurai);
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        d.target_hp = (u32::from(d.enemy_hp_max()) * 2 / 3 + 1) as u16;
        assert_eq!(
            hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3),
            Some(Cue::ElitePhase)
        );
        assert_eq!(d.boss_phase, 2);
        assert_eq!(d.posture_value(), 0);
        assert!(d.class_chain.is_empty());
    }
    #[test]
    fn missed_middle_contact_or_repeat_wrong_hit_breaks_sequence() {
        let mut d = boss(FighterClass::Samurai);
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 9.0);
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.posture_value(), 12);
        assert_eq!(d.class_chain.flash, 0.0);
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        d.tick(4.1, 9.0, 1.0);
        assert_eq!(d.class_chain.step, 0);
        assert_eq!(d.class_chain.left, 0.0);
    }
    #[test]
    fn barbarian_actual_block_then_q_e_returns_stamina_once() {
        let mut d = boss(FighterClass::Barbarian);
        assert!(matches!(
            defense(&mut d, Move::Parry, 0.1),
            Some(Cue::Block(_))
        ));
        assert_eq!(d.class_chain.step, 1);
        d.target = Action::new(Move::Idle);
        d.target_wait = 100.0;
        hit(&mut d, Move::Dash, 0.235, 1.3);
        assert_eq!(d.class_chain.step, 2);
        d.stamina = 30.0;
        d.stamina_delay = 1.0;
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.stamina, 40.0);
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.stamina, 40.0);
        let mut bad = boss(FighterClass::Barbarian);
        assert!(matches!(
            defense(&mut bad, Move::Parry, 0.5),
            Some(Cue::Hurt(_))
        ));
        assert_eq!(bad.class_chain.step, 0);
    }
    #[test]
    fn archer_confirmed_evade_normal_pierce_only_not_volley_waves_or_empty_roll() {
        let mut d = boss(FighterClass::Archer);
        d.player = Action::new(Move::Dodge);
        d.tick(0.1, 1.3, 1.0);
        assert_eq!(d.class_chain.step, 0);
        assert_eq!(defense(&mut d, Move::Dodge, 0.30), Some(Cue::DodgeAvoided));
        assert_eq!(d.class_chain.step, 1);
        d.target = Action::new(Move::Idle);
        d.target_wait = 100.0;
        ranged(&mut d, Shot::Volley, true);
        assert_eq!(d.class_chain.step, 1);
        ranged(&mut d, Shot::Normal, false);
        assert_eq!(d.class_chain.step, 2);
        d.stamina = 30.0;
        d.stamina_delay = 1.0;
        ranged(&mut d, Shot::Pierce, false);
        assert_eq!(d.stamina, 40.0);
        ranged(&mut d, Shot::Pierce, false);
        assert_eq!(d.stamina, 40.0);
        d.chain_defense(FighterClass::Archer);
        ranged(&mut d, Shot::Normal, false);
        d.ranged_missed = true;
        d.tick(0.01, 1.3, 1.0);
        assert_eq!(d.class_chain.step, 0);
    }
    #[test]
    fn mage_requires_ward_contact_then_spark_and_paid_storm() {
        let mut d = boss(FighterClass::Mage);
        assert!(matches!(
            defense(&mut d, Move::Parry, 0.1),
            Some(Cue::Block(_))
        ));
        assert_eq!(d.class_chain.step, 1);
        d.target = Action::new(Move::Idle);
        d.target_wait = 100.0;
        ranged(&mut d, Shot::Normal, false);
        assert_eq!(d.class_chain.step, 2);
        d.player = Action::new(Move::Idle);
        d.mana = 70.0;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.mana, 28.0);
        assert!(d.heavy_left > 0.0);
        d.player.elapsed = HEAVY_CONTACT - 0.005;
        d.player_spell_distance = 1.3;
        let mut control = d.clone();
        control.chain_reset_progress();
        d.tick(0.01, 1.3, 1.0);
        control.tick(0.01, 1.3, 1.0);
        assert!((d.mana - control.mana - 10.0).abs() < 0.001);
        assert_eq!(d.target_hp, control.target_hp);
        assert_eq!(d.heavy_left, control.heavy_left);
    }
    #[test]
    fn group_sentinel_never_accrues_chain() {
        let mut d = Duel::new(false);
        assert!(!d.class_chain_enabled());
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        assert!(d.class_chain.is_empty());
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn legacy_checkpoint_and_mid_chain_roundtrip_preserve_single_completion() {
        let mut base = boss(FighterClass::Samurai);
        base.target_wait = 10.0;
        let legacy = serde_json::to_value(base.checkpoint_copy()).unwrap();
        assert!(legacy.get("class_chain").is_none());
        assert!(serde_json::from_value::<Duel>(legacy)
            .unwrap()
            .class_chain
            .is_empty());
        let mut d = base.clone();
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        let mut resumed: Duel =
            serde_json::from_str(&serde_json::to_string(&d.checkpoint_copy()).unwrap()).unwrap();
        assert!(resumed.validates_checkpoint(&base));
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        hit(&mut resumed, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(resumed.posture_value(), d.posture_value());
        assert_eq!(resumed.target_hp, d.target_hp);
        assert_eq!(resumed.class_chain.step, 0);
        assert!(resumed.class_chain.flash > 0.0);
        resumed.class_chain.step = 3;
        assert!(!resumed.validates_checkpoint(&base));
    }
}

#[cfg(test)]
mod hunter_read_tests {
    use super::*;
    fn hunter() -> Duel {
        let mut d = Duel::new(true).with_mini(true).with_practice_phase("2");
        d.elite_pattern = 0;
        d.target_wait = 100.;
        d
    }
    fn hit(d: &mut Duel, p: Move, t: f32, distance: f32) {
        d.player = Action::new(p);
        d.player.elapsed = t - 0.005;
        d.tick(0.01, distance, 1.);
    }
    #[test]
    fn hunter_reacts_only_after_three_recent_confirmed_normals_on_next_attack() {
        let mut d = hunter();
        assert_eq!(d.hunter_next(1.3).unwrap().0, Move::CloseSlash(1));
        hit(&mut d, Move::Light(1), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 8.);
        assert_eq!(d.hunter_read.normals, 1);
        hit(&mut d, Move::Light(2), LIGHT_CONTACT, 1.3);
        hit(&mut d, Move::Light(3), LIGHT_CONTACT, 1.3);
        assert!(d.hunter_reactive_sweep(1.3));
        assert_eq!(d.hunter_next(1.3).unwrap().0, Move::Cleave);
        assert_eq!(d.hunter_next(3.25).unwrap().0, Move::Lunge);
        d.target = Action::new(Move::CloseSlash(1));
        d.target.elapsed = 0.1;
        d.target_wait = 0.;
        d.tick(0.01, 1.3, 1.);
        assert_eq!(d.target.pose, Move::CloseSlash(1));
        assert!(!d.hunter_reading_attack());
        d.target = Action::new(Move::Idle);
        d.tick(0.01, 1.3, 1.);
        assert_eq!(d.target.pose, Move::Cleave);
        assert!(d.hunter_reading_attack());
        assert_eq!(d.hunter_read.normals, 0);
        assert_eq!(d.target.elapsed, 0.);
        assert_eq!(d.active_boss_warning(), Some(Cue::CleaveWarning));
    }
    #[test]
    fn hunter_varied_attack_and_expiry_prevent_read() {
        let mut d = hunter();
        for n in 1..=3 {
            hit(&mut d, Move::Light(n), LIGHT_CONTACT, 1.3);
        }
        hit(&mut d, Move::Heavy, HEAVY_CONTACT, 1.3);
        assert_eq!(d.hunter_read.normals, 0);
        for n in 1..=3 {
            hit(&mut d, Move::Light(n), LIGHT_CONTACT, 1.3);
        }
        d.tick(4.1, 10., 1.);
        assert_eq!(d.hunter_read.normals, 0);
        let mut ordinary = Duel::new(true);
        hit(&mut ordinary, Move::Light(1), LIGHT_CONTACT, 1.3);
        assert!(ordinary.hunter_read.is_empty());
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn hunter_reactive_sweep_checkpoint_does_not_repeat_or_lose_tell() {
        let base = Duel::new(true).with_mini(true);
        let mut d = base.clone();
        while d.boss_phase == 1 {
            d.damage_target(255);
        }
        d.target = Action::new(Move::Idle);
        d.target_wait = 1.;
        d.elite_pattern = 0;
        for n in 1..=3 {
            hit(&mut d, Move::Light(n), LIGHT_CONTACT, 1.3);
        }
        d.target_wait = 0.;
        d.tick(0.01, 1.3, 1.);
        assert!(d.hunter_reading_attack());
        assert!(d.validates_checkpoint(&base));
        let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
        let mut restored: Duel = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_checkpoint(&base));
        assert!(restored.hunter_reading_attack());
        for _ in 0..15 {
            assert_eq!(d.tick(0.1, 4., 1.), restored.tick(0.1, 4., 1.));
        }
        assert_eq!(
            serde_json::to_string(&d.checkpoint_copy()).unwrap(),
            serde_json::to_string(&restored.checkpoint_copy()).unwrap()
        );
        assert!(serde_json::to_value(base)
            .unwrap()
            .get("hunter_read")
            .is_none());
    }
    #[test]
    fn archer_confirmed_normal_reads_but_secondary_and_special_do_not() {
        let mut d = hunter().with_class(FighterClass::Archer);
        for _ in 0..3 {
            d.ranged_hit = Some((Shot::Normal, 1.));
            d.tick(0.01, 2.1, 1.);
        }
        assert_eq!(d.hunter_next(2.1).unwrap().0, Move::Cleave);
        d.ranged_hit = Some((Shot::Pierce, 1.));
        d.tick(0.01, 2.1, 1.);
        assert_eq!(d.hunter_read.normals, 0);
        assert_eq!(d.hunter_next(2.1).unwrap().0, Move::Lunge);
    }
}

#[cfg(test)]
mod telekinetic_tell_tests {
    use super::*;
    #[test]
    fn longer_telekinetic_tell_does_not_change_guard_or_shield_delay() {
        assert_eq!(reflected_launch_delay(false), 0.32);
        assert_eq!(reflected_launch_delay(true), 0.55);
        let mut d = Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_mage(true)
            .with_mini(true);
        d.target = Action::new(Move::Cast);
        assert!(d.archer_status().contains("готовит телекинез"));
        assert!(!d.reflects_arrow(Shot::Normal, 1.));
        d.target.elapsed = 0.2;
        assert!(d.reflects_arrow(Shot::Normal, 1.));
        assert!(!d.reflects_arrow(Shot::Pierce, 1.));
        assert_eq!(d.reflected_impact(), Some(Cue::Hurt(12)));
    }
}

#[cfg(test)]
mod bone_weakpoint_tests {
    use super::*;
    fn bone(class: FighterClass) -> Duel {
        Duel::new(false).with_mini(true).with_class(class)
    }
    fn real_recovery(class: FighterClass) -> Duel {
        let mut d = bone(class);
        d.target_wait = 0.;
        d.tick(0.01, 1.3, 1.);
        assert_eq!(d.target.pose, Move::Cleave);
        for _ in 0..100 {
            d.tick(0.02, 4.0, 1.);
            if d.bone_weakpoint_available() {
                return d;
            }
        }
        panic!("real committed Bone attack never recovered");
    }
    fn melee_hit(d: &mut Duel, bearing: f32, distance: f32, facing: f32, keys: Keys, contact: f32) {
        d.target_bearing = bearing;
        d.input(keys);
        d.tick(contact + 0.01, distance, facing);
    }
    #[test]
    fn actual_bone_rear_light_uses_geometry_without_damage_bonus_and_once_per_open() {
        let seed = real_recovery(FighterClass::Samurai);
        let before = seed.posture_value();
        let light = Keys {
            light: true,
            ..Default::default()
        };
        let mut front = seed.clone();
        melee_hit(&mut front, -0.49, 1.3, 1., light, LIGHT_CONTACT);
        let mut rear = seed.clone();
        melee_hit(&mut rear, -0.5, 1.3, 1., light, LIGHT_CONTACT);
        assert_eq!(rear.target_hp, front.target_hp, "no direct HP bonus");
        assert!(rear.target_hp < seed.target_hp);
        assert_eq!(
            rear.posture_value(),
            front.posture_value() + BONE_WEAK_POSTURE
        );
        assert!(front.bone_weakpoint_available());
        assert!(rear.bone_weakpoint_spent());
        assert!(rear.posture_value() >= before + BONE_WEAK_POSTURE);
        // Next actual directional contact in the same recovery cannot refresh.
        rear.tick(0.45, 1.3, 1.);
        front.tick(0.45, 1.3, 1.);
        let diff = rear.posture_value() - front.posture_value();
        melee_hit(&mut rear, -1., 1.3, 1., light, LIGHT_CONTACT);
        melee_hit(&mut front, 1., 1.3, 1., light, LIGHT_CONTACT);
        assert_eq!(rear.posture_value() - front.posture_value(), diff);
        for _ in 0..140 {
            rear.tick(0.02, 4., 1.);
            if rear.target.pose != Move::Open {
                break;
            }
        }
        assert!(!rear.bone_weakpoint_available() && !rear.bone_weakpoint_spent());
        // Next actual committed attack, not a key press or marker timer,
        // rearms the opportunity only after its true recovery.
        for _ in 0..100 {
            rear.tick(0.02, 1.3, 1.);
            if !rear.target.free() {
                break;
            }
        }
        assert!(!rear.target.free());
        assert!(!rear.bone_weakpoint_available());
        for _ in 0..150 {
            rear.tick(0.02, 4.0, 1.);
            if rear.bone_weakpoint_available() {
                break;
            }
        }
        assert!(rear.bone_weakpoint_available());
        melee_hit(&mut rear, -1., 1.3, 1., light, LIGHT_CONTACT);
        assert!(rear.bone_weakpoint_spent() || rear.posture_broken());
    }
    #[test]
    fn actual_q_and_real_projectile_bearing_qualify_but_miss_radial_secondary_do_not() {
        let seed = real_recovery(FighterClass::Barbarian);
        let mut q = seed.clone();
        let mut qfront = seed.clone();
        let dash = Keys {
            dash: true,
            ..Default::default()
        };
        melee_hit(&mut q, -1., 1.3, 1., dash, 0.235);
        melee_hit(&mut qfront, 1., 1.3, 1., dash, 0.235);
        assert_eq!(q.target_hp, qfront.target_hp);
        assert_eq!(
            q.posture_value(),
            qfront.posture_value() + BONE_WEAK_POSTURE
        );
        assert!(q.bone_weakpoint_spent());
        for (distance, facing) in [(7., 1.), (1.3, -1.)] {
            let mut d = seed.clone();
            melee_hit(
                &mut d,
                -1.,
                distance,
                facing,
                Keys {
                    light: true,
                    ..Default::default()
                },
                LIGHT_CONTACT,
            );
            assert_eq!(d.target_hp, seed.target_hp);
            assert!(d.bone_weakpoint_available());
        }
        let mut area = seed.clone();
        melee_hit(
            &mut area,
            -1.,
            1.3,
            1.,
            Keys {
                heavy: true,
                ..Default::default()
            },
            HEAVY_CONTACT,
        );
        assert!(area.target_hp < seed.target_hp);
        assert!(area.bone_weakpoint_available());
        for class in [FighterClass::Archer, FighterClass::Mage] {
            let seed = real_recovery(class);
            for shot in [Shot::Normal, Shot::Pierce] {
                let mut a = seed.clone();
                let mut b = seed.clone();
                a.target_bearing = 1.;
                b.target_bearing = -1.;
                a.ranged_hit = Some((shot, -0.5));
                b.ranged_hit = Some((shot, -0.49));
                a.tick(0.01, 2.4, 1.);
                b.tick(0.01, 2.4, 1.);
                assert_eq!(a.target_hp, b.target_hp);
                assert!(a.target_hp < seed.target_hp);
                assert_eq!(a.posture_value(), b.posture_value() + BONE_WEAK_POSTURE);
                assert!(a.bone_weakpoint_spent());
                assert!(b.bone_weakpoint_available());
            }
            // No contact-bearing qualification from current player position,
            // secondary wave or Venom's real periodic damage.
            let mut b = seed.clone();
            b.target_bearing = -1.;
            b.ranged_hit = Some((Shot::Volley, -1.));
            b.ranged_followup = true;
            b.tick(0.01, 2.4, 1.);
            assert!(b.bone_weakpoint_available());
            let mut b = bone(class).with_rune(Rune::Venom);
            b.target_wait = 0.;
            b.tick(0.01, 1.3, 1.);
            b.tick(0.8, 4.0, 1.0); // genuine warning progress before Venom hit
            b.ranged_hit = Some((Shot::Normal, 1.));
            b.tick(0.01, 4., 1.);
            assert_eq!(b.rune_ticks, 4);
            let mut ticked = false;
            for _ in 0..100 {
                let hp = b.target_hp;
                let prior = b.posture_value();
                b.tick(0.02, 4., 1.);
                if b.periodic_damage > 0 && b.bone_weakpoint_available() {
                    assert!(b.target_hp < hp);
                    assert_eq!(b.posture_value(), prior);
                    ticked = true;
                    break;
                }
            }
            assert!(ticked, "actual periodic tick during armed recovery");
        }
    }
    #[test]
    fn phase_and_finisher_open_never_arm_and_break_clears_actual_recovery() {
        let mut d = real_recovery(FighterClass::Samurai);
        d.posture.strain = 90;
        d.posture.rest = 4.;
        melee_hit(
            &mut d,
            -1.,
            1.3,
            1.,
            Keys {
                light: true,
                ..Default::default()
            },
            LIGHT_CONTACT,
        );
        assert!(d.posture_broken());
        assert_eq!(d.posture.bone_weakpoint, 0);
        // Wait for the actual light recovery, then spend the broken posture.
        d.tick(0.5, 1.3, 1.);
        assert!(d.player.free());
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert!(matches!(
            d.tick(HEAVY_CONTACT + 0.01, 1.3, 1.),
            Some(Cue::StanceFinisher(_))
        ));
        assert_eq!(d.target.pose, Move::Open);
        assert!(!d.posture_broken());
        assert!(!d.bone_weakpoint_available() && !d.bone_weakpoint_spent());
        let mut d = real_recovery(FighterClass::Samurai);
        d.target_hp = d.enemy_hp_max() * 2 / 3 + 1;
        melee_hit(
            &mut d,
            -1.,
            1.3,
            1.,
            Keys {
                light: true,
                ..Default::default()
            },
            LIGHT_CONTACT,
        );
        assert_eq!(d.boss_phase, 2);
        assert_eq!(d.target.pose, Move::Open);
        assert_eq!(d.posture.bone_weakpoint, 0);
        let mut d = real_recovery(FighterClass::Samurai);
        d.target_hp = 1;
        melee_hit(
            &mut d,
            -1.,
            1.3,
            1.,
            Keys {
                light: true,
                ..Default::default()
            },
            LIGHT_CONTACT,
        );
        assert!(d.won);
        assert_eq!(d.posture.bone_weakpoint, 0);
    }
    #[test]
    fn actual_ultimate_and_coffin_recovery_do_not_earn_bone_point() {
        let mut d = real_recovery(FighterClass::Samurai);
        d.target_bearing = -1.;
        assert!(d.activate_ultimate([0., 0.]));
        let hp = d.target_hp;
        for _ in 0..30 {
            d.tick(0.02, 1.3, 1.);
            if d.target_hp < hp {
                break;
            }
        }
        assert!(d.target_hp < hp);
        assert!(d.bone_weakpoint_available());
        let mut coffin = Duel::new(false).with_elite_guard(true).with_mini(true);
        coffin.target_wait = 0.;
        coffin.tick(0.01, 1.3, 1.);
        for _ in 0..100 {
            coffin.tick(0.02, 4., 1.);
            if coffin.target.pose == Move::Open {
                break;
            }
        }
        assert_eq!(coffin.target.pose, Move::Open);
        assert!(coffin.posture_enabled());
        assert!(!coffin.bone_weakpoint_available());
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn armed_and_spent_exact_checkpoint_no_replay_and_legacy_omission() {
        let base = bone(FighterClass::Archer);
        let mut d = real_recovery(FighterClass::Archer);
        assert!(d.validates_checkpoint(&base));
        let raw = serde_json::to_value(d.checkpoint_copy()).unwrap();
        assert_eq!(raw["posture"]["bone_weakpoint"], 1);
        let mut resumed: Duel = serde_json::from_value(raw).unwrap();
        assert!(resumed.validates_checkpoint(&base));
        for q in [&mut d, &mut resumed] {
            q.ranged_hit = Some((Shot::Pierce, -1.));
            q.tick(0.01, 2.2, 1.);
        }
        assert!(d.bone_weakpoint_spent());
        assert_eq!(
            serde_json::to_value(d.checkpoint_copy()).unwrap(),
            serde_json::to_value(resumed.checkpoint_copy()).unwrap()
        );
        let mut wire = serde_json::to_value(d.checkpoint_copy()).unwrap();
        assert_eq!(wire["posture"]["bone_weakpoint"], 2);
        let mut again: Duel = serde_json::from_value(wire.clone()).unwrap();
        assert!(again.validates_checkpoint(&base));
        let before = again.posture_value();
        again.ranged_hit = Some((Shot::Normal, -1.));
        again.tick(0.01, 2.2, 1.);
        assert!(again.posture_value() < before + BONE_WEAK_POSTURE);
        wire["target"]["pose"] = serde_json::json!("Idle");
        let bad: Duel = serde_json::from_value(wire).unwrap();
        assert!(!bad.validates_checkpoint(&base));
        assert!(serde_json::to_value(&base)
            .unwrap()
            .get("posture")
            .is_none());
        let mut legacy = serde_json::to_value(d.checkpoint_copy()).unwrap();
        legacy["posture"]
            .as_object_mut()
            .unwrap()
            .remove("bone_weakpoint");
        let old: Duel = serde_json::from_value(legacy).unwrap();
        assert!(old.validates_checkpoint(&base));
        assert!(!old.bone_weakpoint_available());
    }
}

#[cfg(test)]
mod knight_roll_read_tests {
    use super::*;
    const ROLL: Keys = Keys {
        dodge: true,
        light: false,
        dash: false,
        heavy: false,
        parry: false,
    };
    fn knight() -> Duel {
        let mut d = Duel::new(false)
            .with_elite_guard(true)
            .with_chapter2(true, false)
            .with_mini(true);
        assert!(d.obsidian_knight());
        d.target_wait = 10.0;
        d.target_bearing = 1.0;
        d
    }
    fn accepted_idle_roll(d: &mut Duel) {
        d.input(ROLL);
        assert_eq!(d.player.pose, Move::Dodge);
        assert!(d.knight_read.pending);
        d.tick(0.8, 8.0, 1.0);
        assert_ne!(d.player.pose, Move::Dodge);
        assert!(!d.knight_read.pending);
        d.tick(1.0, 8.0, 1.0);
    }
    #[test]
    fn only_accepted_unproductive_rolls_count_and_threshold_is_spent_once() {
        let mut d = knight();
        d.input(ROLL);
        assert!(d.knight_read.pending);
        assert_eq!(d.knight_read.early_rolls, 0);
        for _ in 0..5 {
            d.input(ROLL);
        }
        assert_eq!(d.knight_read.early_rolls, 0);
        d.tick(0.8, 8.0, 1.);
        assert_eq!(d.knight_read.early_rolls, 1);
        d.input(ROLL); // cooldown rejection; not a new accepted roll
        assert!(!d.knight_read.pending);
        assert_eq!(d.knight_read.early_rolls, 1);
        d.tick(1.01, 8.0, 1.);
        assert_eq!(d.dodge_left, 0.);
        d.stamina = 0.0;
        d.input(ROLL); // stamina rejection
        assert!(!d.knight_read.pending);
        assert_eq!(d.knight_read.early_rolls, 1);
        d.stamina = 100.0;
        accepted_idle_roll(&mut d);
        assert_eq!(d.knight_read.early_rolls, 2);
        // Existing scheduled Cleave must not consume the read.
        d.elite_pattern = 2;
        d.target_wait = 0.0;
        assert_eq!(d.tick(0.01, 1.3, 1.), Some(Cue::CleaveWarning));
        assert_eq!(d.target.pose, Move::Cleave);
        assert!(!d.knight_reading_attack());
        assert_eq!(d.knight_read.early_rolls, 2);
        // It cannot silently replace an already committed short warning.
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.1;
        d.tick(0.01, 1.3, 1.);
        assert_eq!(d.target.pose, Move::Windup);
        assert_eq!(d.knight_read.early_rolls, 2);
        // Only a new legal attack decision at close/mid range consumes it.
        d.target = Action::new(Move::Idle);
        d.elite_pattern = 0;
        d.target_wait = 0.;
        assert_eq!(d.tactical_melee_next(1.3).unwrap().0, Move::CloseSlash(1));
        assert!(!d.knight_reactive_cleave(2.8, Move::Lunge));
        assert_eq!(d.tick(0.01, 1.3, 1.), Some(Cue::CleaveWarning));
        assert!(d.knight_reading_attack());
        assert_eq!(d.knight_read.early_rolls, 0);
        assert_eq!(d.target.elapsed, 0.);
        assert_eq!(d.active_boss_warning(), Some(Cue::CleaveWarning));
        assert!(!d.knight_reactive_cleave(1.3, Move::Windup));
        // Identical existing contact and geometry, with full tell.
        let mut side = d.clone();
        let hp = d.player_hp;
        let pre_contact = (CLEAVE_CONTACT - 0.01) / d.enemy_action_rate();
        d.tick(pre_contact, 1.3, 1.);
        assert_eq!(d.player_hp, hp);
        assert!(matches!(d.tick(0.02, 1.3, 1.), Some(Cue::Hurt(_))));
        assert!(d.player_hp < hp);
        side.target_bearing = 0.;
        side.tick(pre_contact, 1.3, 1.);
        side.tick(0.02, 1.3, 1.);
        assert_eq!(side.player_hp, hp);
    }
    #[test]
    fn proper_timed_roll_and_new_threat_evade_are_not_read() {
        let mut d = knight();
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.57 - 0.25 * d.enemy_action_rate();
        d.input(ROLL);
        assert!(!d.knight_read.pending);
        assert_eq!(d.tick(0.26, 1.3, 1.), Some(Cue::DodgeAvoided));
        d.tick(0.6, 8., 1.);
        assert_eq!(d.knight_read.early_rolls, 0);
        // No threat at acceptance, but a real attack starts on the next
        // tick and is properly avoided, so the provisional sample clears.
        let mut e = knight();
        e.target_wait = 0.;
        e.elite_pattern = 0;
        e.input(ROLL);
        assert!(e.knight_read.pending);
        e.tick(0.01, 1.3, 1.);
        assert_eq!(e.target.pose, Move::CloseSlash(1));
        assert_eq!(e.tick(0.27, 1.3, 1.), Some(Cue::DodgeAvoided));
        assert!(!e.knight_read.pending);
        e.tick(0.6, 8., 1.);
        assert_eq!(e.knight_read.early_rolls, 0);
    }
    #[test]
    fn geometric_escape_during_early_roll_is_not_an_unproductive_sample() {
        let mut d = knight();
        d.target = Action::new(Move::Cleave);
        d.target.elapsed = CLEAVE_CONTACT - 0.60 * d.enemy_action_rate();
        d.input(ROLL);
        assert!(d.knight_read.pending);
        d.target_bearing = 0.;
        let hp = d.player_hp;
        d.tick(0.61, 2.0, 1.);
        assert_eq!(d.player_hp, hp);
        assert!(!d.knight_read.pending);
        d.tick(0.2, 8., 1.);
        assert_eq!(d.knight_read.early_rolls, 0);
    }
    #[test]
    fn expiry_phase_transition_and_other_enemies_clear_or_ignore_read() {
        let mut d = knight();
        accepted_idle_roll(&mut d);
        assert_eq!(d.knight_read.early_rolls, 1);
        d.tick(KNIGHT_READ_WINDOW + 0.1, 8., 1.);
        assert!(d.knight_read.is_empty());
        accepted_idle_roll(&mut d);
        d.target_hp = (u32::from(d.enemy_hp_max()) * 2 / 3 + 1) as u16;
        assert_eq!(d.damage_target(2), Some(Cue::ElitePhase));
        assert!(d.knight_read.is_empty());
        let mut ordinary = Duel::new(false).with_mini(true);
        ordinary.input(ROLL);
        ordinary.tick(0.8, 8., 1.);
        assert!(ordinary.knight_read.is_empty());
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn pending_and_reactive_checkpoint_resume_once_and_legacy_empty_validates() {
        let base = knight();
        let legacy = serde_json::to_value(base.checkpoint_copy()).unwrap();
        assert!(legacy.get("knight_read").is_none());
        assert!(serde_json::from_value::<Duel>(legacy)
            .unwrap()
            .validates_checkpoint(&base));
        let mut d = base.clone();
        d.input(ROLL);
        assert!(d.knight_read.pending);
        let mut r: Duel =
            serde_json::from_str(&serde_json::to_string(&d.checkpoint_copy()).unwrap()).unwrap();
        assert!(r.validates_checkpoint(&base));
        for v in [&mut d, &mut r] {
            v.tick(0.8, 8., 1.);
            assert_eq!(v.knight_read.early_rolls, 1);
            v.tick(1.01, 8., 1.);
            accepted_idle_roll(v);
            v.target_wait = 0.;
            v.elite_pattern = 0;
            v.tick(0.01, 1.3, 1.);
            assert!(v.knight_reading_attack());
            assert!(v.validates_checkpoint(&base));
        }
        let mut r: Duel =
            serde_json::from_str(&serde_json::to_string(&r.checkpoint_copy()).unwrap()).unwrap();
        assert!(r.knight_reading_attack());
        assert_eq!(r.knight_read.early_rolls, 0);
        assert!(r.validates_checkpoint(&base));
        for _ in 0..15 {
            assert_eq!(r.tick(0.1, 4., 1.), d.tick(0.1, 4., 1.));
        }
        assert_eq!(
            serde_json::to_string(&r.checkpoint_copy()).unwrap(),
            serde_json::to_string(&d.checkpoint_copy()).unwrap()
        );
        r.knight_read.pending = true;
        assert!(!r.validates_checkpoint(&base));
    }
}

#[cfg(test)]
mod queen_alignment_tests {
    use super::*;
    fn base(class: FighterClass) -> Duel {
        Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_chapter2(true, true)
            .with_class(class)
    }
    fn begin(class: FighterClass, phase: u8) -> (Duel, Duel) {
        let trusted = base(class);
        let mut d = trusted.clone();
        while d.boss_phase < phase {
            d.damage_target(255);
        }
        // Fixture ends the transition Open; actual enemy decision and all
        // subsequent warnings/contacts use the production tick.
        d.target = Action::new(Move::Idle);
        d.target_wait = 0.0;
        d.player_location = [0.0, 2.0];
        d.target_location = [0.0, 0.0];
        d.tick(0.01, 2.0, 1.0);
        assert_eq!(d.target.pose, Move::MeteorRain);
        (trusted, d)
    }
    fn run(d: &mut Duel, outer_first: bool, until: u8) {
        let speed = if d.class == FighterClass::Archer {
            5.3f32
        } else {
            4.65f32
        };
        let dt = 0.01f32;
        for _ in 0..400 {
            if d.target.pose != Move::MeteorRain || d.meteor_landed & until == until {
                break;
            }
            // Same maximum world-space movement as the scene. The first
            // center and second core are already locked at x=0, z=2. Wait
            // for the third lock, then step out (>1.5) and return (<0.85).
            let goal = if outer_first && d.meteor_landed == 0 {
                2.65
            } else if d.meteor_landed & 2 != 0 {
                d.meteor_centers[2].unwrap()[0]
            } else if d.meteor_centers[2].is_some() {
                1.80
            } else {
                0.0
            };
            d.player_location[0] += (goal - d.player_location[0]).clamp(-speed * dt, speed * dt);
            d.tick(dt, (d.player_location[0].powi(2) + 4.0).sqrt(), 1.0);
        }
    }
    fn finish(d: &mut Duel) {
        for _ in 0..100 {
            if d.target.pose != Move::MeteorRain {
                break;
            }
            d.tick(0.01, 2.0, 1.0);
        }
        assert_eq!(d.target.pose, Move::Open);
    }
    #[test]
    fn all_four_classes_can_walk_the_real_center_out_center_sequence() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let (base, mut d) = begin(class, 3);
            let hp = d.player_hp;
            assert_eq!(d.queen_alignment_step(), Some((0, true)));
            run(&mut d, false, 1);
            assert_eq!(d.queen_alignment_step(), Some((1, true)));
            assert_eq!(d.queen_alignment, 3);
            assert!(d.validates_checkpoint(&base));
            run(&mut d, false, 3);
            assert_eq!(d.queen_alignment_step(), Some((2, true)));
            assert_eq!(d.queen_alignment, 7);
            assert!(d.validates_checkpoint(&base));
            run(&mut d, false, 7);
            assert_eq!(d.queen_alignment, 15);
            assert_eq!(d.player_hp, hp);
            assert!(d.validates_checkpoint(&base));
            finish(&mut d);
            assert_eq!(d.queen_alignment, 16);
            assert_eq!(d.target_action_duration(), QUEEN_ALIGNMENT_WINDOW);
            assert_eq!(
                d.boss_open_percent(),
                base.boss_open_percent(),
                "no damage buff"
            );
            assert!(d.validates_checkpoint(&base));
            d.tick(1.0, 2.0, 1.0);
            assert_eq!(d.target.pose, Move::Open);
            assert!(d.queen_alignment_remaining().unwrap() > 1.4);
            d.tick(1.50, 2.0, 1.0);
            assert_eq!(d.queen_alignment, 0);
            assert_eq!(d.queen_alignment_remaining(), None);
        }
    }
    #[test]
    fn outer_ring_and_iframe_are_safe_but_do_not_earn_alignment() {
        let (_, mut outside) = begin(FighterClass::Archer, 3);
        let hp = outside.player_hp;
        run(&mut outside, true, 1);
        assert_eq!(outside.player_hp, hp);
        assert_eq!(outside.queen_alignment, 0);
        assert_eq!(outside.queen_alignment_step(), Some((1, false)));
        // At first ring impact exactly inside its damaging annulus, with
        // genuine dodge active; original iframe saves HP, no alignment.
        let (_, mut dodge) = begin(FighterClass::Archer, 3);
        for _ in 0..100 {
            dodge.tick(0.01, 2.0, 1.0);
            if dodge.target.elapsed >= 0.95 {
                break;
            }
        }
        dodge.input(Keys {
            dodge: true,
            ..Default::default()
        });
        dodge.player_location = [1.2, 2.0];
        while dodge.meteor_landed == 0 {
            dodge.tick(0.01, 2.0, 1.0);
        }
        assert_eq!(dodge.player_hp, hp);
        assert_eq!(dodge.queen_alignment, 0);
        assert_eq!(dodge.cue, Cue::DodgeAvoided);
        // No later correct position can rearm a failed first contact.
        run(&mut dodge, false, 7);
        finish(&mut dodge);
        assert_eq!(dodge.queen_alignment_remaining(), None);
    }
    #[test]
    fn phase_two_queen_and_king_do_not_receive_alignment() {
        let (_, mut q) = begin(FighterClass::Samurai, 2);
        run(&mut q, false, 7);
        finish(&mut q);
        assert_eq!(q.queen_alignment, 0);
        assert_eq!(q.queen_alignment_remaining(), None);
        let mut k = Duel::new(false)
            .with_elite_guard(true)
            .with_boss(true)
            .with_practice_phase("3");
        k.target_wait = 0.0;
        k.tick(0.01, 2.0, 1.0);
        assert_eq!(k.queen_alignment, 0);
        assert_eq!(k.queen_alignment_step(), None);
    }
    #[test]
    fn earned_recovery_accepts_real_late_melee_contact_and_clears_on_terminal() {
        let (_, mut d) = begin(FighterClass::Samurai, 3);
        run(&mut d, false, 7);
        finish(&mut d);
        d.tick(1.0, 1.4, 1.0);
        let hp = d.target_hp;
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        d.tick(LIGHT_CONTACT + 0.01, 1.4, 1.0);
        assert!(d.target_hp < hp);
        assert_eq!(d.target.pose, Move::Open);
        // Terminal victory clears earned alignment immediately.
        while !d.won {
            d.damage_target(255);
        }
        assert_eq!(d.queen_alignment, 0);
        assert_eq!(d.queen_alignment_remaining(), None);
        // A genuine failed first-position damage can terminate combat.
        let (_, mut lost) = begin(FighterClass::Mage, 3);
        lost.player_hp = 1;
        lost.player_location = [1.2, 2.0];
        while !lost.lost {
            lost.tick(0.01, 2.0, 1.0);
        }
        assert_eq!(lost.queen_alignment, 0);
        lost.restart();
        assert_eq!(lost.queen_alignment, 0);
        let mut transition = base(FighterClass::Mage);
        while transition.boss_phase < 3 {
            transition.damage_target(255);
        }
        assert_eq!(transition.target.pose, Move::Open);
        assert_eq!(transition.queen_alignment, 0);
        assert_eq!(transition.queen_alignment_remaining(), None);
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn serde_exact_resume_legacy_fail_closed_and_invalid_states() {
        let (base, mut d) = begin(FighterClass::Archer, 3);
        run(&mut d, false, 1);
        let saved = serde_json::to_value(d.checkpoint_copy()).unwrap();
        assert_eq!(saved["queen_alignment"], 3);
        let mut restored: Duel = serde_json::from_value(saved.clone()).unwrap();
        assert!(restored.validates_checkpoint(&base));
        for invalid in [2, 7, 15, 16, 255] {
            let mut raw = saved.clone();
            raw["queen_alignment"] = serde_json::json!(invalid);
            let candidate: Duel = serde_json::from_value(raw).unwrap();
            assert!(!candidate.validates_checkpoint(&base));
        }
        let mut old = saved.clone();
        old.as_object_mut().unwrap().remove("queen_alignment");
        let mut legacy: Duel = serde_json::from_value(old).unwrap();
        assert!(legacy.validates_checkpoint(&base));
        run(&mut d, false, 7);
        run(&mut restored, false, 7);
        run(&mut legacy, false, 7);
        finish(&mut d);
        finish(&mut restored);
        finish(&mut legacy);
        assert_eq!(d.queen_alignment, 16);
        assert_eq!(legacy.queen_alignment, 0);
        assert_eq!(
            serde_json::to_value(d.checkpoint_copy()).unwrap(),
            serde_json::to_value(restored.checkpoint_copy()).unwrap()
        );
        let open = serde_json::to_value(d.checkpoint_copy()).unwrap();
        let mut again: Duel = serde_json::from_value(open.clone()).unwrap();
        assert!(again.validates_checkpoint(&base));
        again.tick(0.5, 2.0, 1.0);
        assert!(again.queen_alignment_remaining().unwrap() > 1.9);
        let mut invalid = open;
        invalid["target"]["pose"] = serde_json::json!("Idle");
        assert!(!serde_json::from_value::<Duel>(invalid)
            .unwrap()
            .validates_checkpoint(&base));
        assert!(serde_json::to_value(base)
            .unwrap()
            .get("queen_alignment")
            .is_none());
    }
}

#[cfg(test)]
mod class_oath_tests {
    use super::*;
    const A: u16 = 1 << 14;
    const B: u16 = 1 << 15;
    fn oath(class: FighterClass, mask: u16) -> Duel {
        Duel::new(false)
            .with_class(class)
            .with_talents(Talents::from_query(&mask.to_string()))
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.02, "{a} vs {b}");
    }

    #[test]
    fn old_masks_exact_and_oaths_exclusive_independent() {
        for mask in 0u16..16384 {
            let mut old = 0u16;
            for i in 0..14 {
                if mask & (1 << i) != 0
                    && old.count_ones() < 10
                    && !(i == 8 && old & (1 << 6) != 0)
                    && (i % 2 == 0 || old & (1 << (i - 1)) != 0)
                {
                    old |= 1 << i;
                }
            }
            assert_eq!(Talents::from_query(&mask.to_string()).0, old);
        }
        assert_eq!(Talents::from_query(&A.to_string()).0, A);
        assert_eq!(Talents::from_query(&B.to_string()).0, B);
        assert_eq!(Talents::from_query(&(A | B).to_string()).0, A);
        assert_eq!(Talents::from_query("65536").0, 0);
        assert_eq!(Talents::from_query("65535").0.count_ones(), 10);
    }

    fn actual_direct(
        class: FighterClass,
        mask: u16,
        evade: bool,
        distance: f32,
    ) -> (Duel, Option<Cue>) {
        let mut d = oath(class, mask);
        d.target = Action::new(Move::Windup);
        d.target.elapsed = 0.36;
        d.dash_left = 5.0;
        d.heavy_left = 7.0;
        d.input(Keys {
            dodge: evade,
            parry: !evade,
            ..Default::default()
        });
        // No reward at input. Timing and actual geometry decide the contact.
        near(d.dash_left, 5.0);
        near(d.heavy_left, 7.0);
        assert_eq!(d.rage, 0);
        let hit = d.tick(0.22, distance, 1.0);
        (d, hit)
    }
    #[test]
    fn samurai_parry_or_evade_tradeoffs_require_actual_contact() {
        let (parry, hit) = actual_direct(FighterClass::Samurai, A, false, 1.4);
        assert_eq!(hit, Some(Cue::Parry));
        near(parry.dash_left, 2.78);
        near(parry.heavy_left, 4.78);
        near(parry.dodge_cost(), 34.0);
        let (miss, _) = actual_direct(FighterClass::Samurai, A, false, 5.);
        near(miss.dash_left, 4.78);
        near(miss.heavy_left, 6.78);
        let (evade, hit) = actual_direct(FighterClass::Samurai, B, true, 1.4);
        assert_eq!(hit, Some(Cue::DodgeAvoided));
        near(evade.dash_left, 3.28);
        near(evade.heavy_left, 5.28);
        let (miss, _) = actual_direct(FighterClass::Samurai, B, true, 5.);
        near(miss.dash_left, 4.78);
        near(miss.heavy_left, 6.78);
        let mut slow = oath(FighterClass::Samurai, B);
        slow.input(Keys {
            parry: true,
            ..Default::default()
        });
        near(slow.parry_left, 1.21);
        near(slow.dodge_cost(), 26.);
        let mut cancel = oath(FighterClass::Samurai, B);
        cancel.input(Keys {
            light: true,
            ..Default::default()
        });
        cancel.input(Keys {
            parry: true,
            ..Default::default()
        });
        near(cancel.parry_left, 1.21);
    }
    #[test]
    fn barbarian_block_chip_and_real_evade_rage_tradeoffs() {
        for (mask, expected_chip, roll) in [(0, 8, 26.), (A, 4, 36.), (B, 12, 26.)] {
            let (d, hit) = actual_direct(FighterClass::Barbarian, mask, false, 1.4);
            assert_eq!(hit, Some(Cue::Block(expected_chip)));
            assert_eq!(d.player_hp, 120 - expected_chip);
            near(d.dodge_cost(), roll);
        }
        let (d, cue) = actual_direct(FighterClass::Barbarian, B, true, 1.4);
        assert_eq!(cue, Some(Cue::DodgeAvoided));
        assert_eq!(d.rage, 35);
        let (d, _) = actual_direct(FighterClass::Barbarian, B, true, 5.);
        assert_eq!(d.rage, 0);
        let (d, _) = actual_direct(FighterClass::Barbarian, B | 48, true, 1.4);
        assert_eq!(d.rage, 60);
    }
    #[test]
    fn archer_actual_mark_consumption_and_quick_draw_range() {
        let mut d = oath(FighterClass::Archer, A | 3);
        d.target_wait = 10.;
        // The native Duel's real projectile contact entry, not injected damage.
        // Two normals prepare focus, Q marks, E consumes; only contact triggers.
        for shot in [Shot::Normal, Shot::Normal, Shot::Pierce] {
            d.ranged_hit = Some((shot, 1.0));
            d.tick(0.01, 2., 1.);
        }
        assert!(d.archer_mark_left > 0.);
        d.dash_left = 6.;
        let before = d.target_hp;
        d.ranged_hit = Some((Shot::Volley, 1.0));
        d.tick(0.01, 2., 1.);
        assert!(d.target_hp < before);
        near(d.dash_left, 1.49);
        assert_eq!(d.archer_mark_left, 0.);
        let mut back = oath(FighterClass::Archer, A);
        back.input(Keys {
            parry: true,
            ..Default::default()
        });
        near(back.parry_left, 6.);
        let mut mobile = oath(FighterClass::Archer, B);
        mobile.input(Keys {
            light: true,
            ..Default::default()
        });
        near(mobile.shot_range(), 5.5);
        near(mobile.player.shot_contact(Shot::Normal), 0.14);
        mobile.tick(0.13, 3., 1.);
        assert_eq!(mobile.released_shot.take(), None);
        mobile.tick(0.02, 3., 1.);
        assert_eq!(mobile.released_shot.take(), Some(Shot::Normal));
    }
    #[test]
    fn mage_authoritative_mana_paths_and_charged_radius() {
        let mut ward = oath(FighterClass::Mage, A);
        ward.input(Keys {
            parry: true,
            ..Default::default()
        });
        near(ward.mana, 90.);
        near(ward.mana_cost_q(), 40.);
        let mut cancel = oath(FighterClass::Mage, A);
        cancel.input(Keys {
            light: true,
            ..Default::default()
        });
        cancel.input(Keys {
            parry: true,
            ..Default::default()
        });
        near(cancel.mana, 90.);
        let mut seal = oath(FighterClass::Mage, B | 12);
        near(seal.mana_cost_ward(), 30.);
        near(seal.mana_cost_e(), 42.);
        near(seal.heavy_radius(), 3.2);
        // Legal Q release and actual collision entry earn the charge.
        seal.target_wait = 10.;
        seal.ranged_hit = Some((Shot::Pierce, 1.0));
        seal.tick(0.01, 2., 1.);
        near(seal.heavy_radius(), 4.1);
        near(seal.mana_cost_e(), 30.);
        let mut linked = seal.clone();
        linked.mana = 31.0;
        assert!(linked.link_ready(Link::E));
        linked.talent_combo_left = 0.0;
        assert!(!linked.link_ready(Link::E));
        seal.input(Keys {
            heavy: true,
            ..Default::default()
        });
        near(seal.mana, 70.);
        seal.player_spell_distance = 3.9;
        let before = seal.target_hp;
        seal.tick(0.60, 3.9, 1.);
        assert!(seal.target_hp < before);
        near(seal.heavy_radius(), 3.2);
        near(seal.mana_cost_e(), 42.);
    }
}

#[cfg(test)]
mod fantasy_ranged_kit_tests {
    use super::*;
    fn kit(weapon: Weapon) -> Duel {
        Duel::new(false)
            .with_class(FighterClass::Archer)
            .with_equipment(weapon, Armor::Ronin)
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.025, "{a} != {b}", a = a, b = b);
    }
    #[test]
    fn fantasy_kit_queries_are_class_valid_and_distinct() {
        for (id, weapon, range) in [
            ("crossbow", Weapon::Crossbow, 8.5),
            ("arcane-pistol", Weapon::ArcanePistol, 4.8),
        ] {
            assert_eq!(Weapon::from_query(id), weapon);
            let d = kit(weapon);
            assert_eq!(d.weapon, weapon);
            near(d.shot_range(), range);
            assert_eq!(
                Duel::new(false)
                    .with_class(FighterClass::Mage)
                    .with_equipment(weapon, Armor::Ronin)
                    .weapon,
                Weapon::RuneStaff
            );
            // Real swept range gate: each game projectile is limited to the
            // selected kit range, not a cosmetic stat or damage-on-input.
            assert!(arrow_intersects(
                [0., 0.],
                [range, 0.],
                [range - 0.1, 0.],
                0.44
            ));
            assert!(!arrow_intersects(
                [0., 0.],
                [range, 0.],
                [range + 0.6, 0.],
                0.44
            ));
        }
    }
    #[test]
    fn actual_x_q_release_contact_and_unique_fan_per_committed_action() {
        for (weapon, x, q, xc, qc, qcd, qfan) in [
            (Weapon::Recurve, 9, 43, 0.24, 0.62, 6.5, 1),
            (Weapon::Longbow, 12, 48, 0.34, 0.72, 6.5, 1),
            (Weapon::Crossbow, 17, 54, 0.48, 0.82, 8.5, 1),
            (Weapon::ArcanePistol, 6, 34, 0.16, 0.38, 5.0, 3),
        ] {
            for (shot, contact, damage, fan) in
                [(Shot::Normal, xc, x, 1), (Shot::Pierce, qc, q, qfan)]
            {
                let mut d = kit(weapon);
                let hp = d.target_hp;
                d.target_wait = 100.0;
                let keys = Keys {
                    light: shot == Shot::Normal,
                    dash: shot == Shot::Pierce,
                    ..Default::default()
                };
                d.input(keys);
                assert_eq!(d.player.pose, Move::Shoot(shot));
                near(d.player.shot_contact(shot), contact);
                assert_eq!(d.player.projectile_angles(shot).len(), fan);
                if shot == Shot::Pierce {
                    near(d.dash_left, qcd);
                }
                d.tick(contact - 0.03, 4.0, 1.0);
                assert_eq!(d.released_shot, None);
                d.tick(0.04, 4.0, 1.0);
                assert_eq!(d.released_shot.take(), Some(shot));
                assert_eq!(d.target_hp, hp, "release alone never damages");
                // The scene submits exactly one accepted swept contact for
                // a wave, regardless of how many rays intersect its victim.
                d.ranged_hit = Some((shot, 1.0));
                assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(shot, damage)));
                assert_eq!(d.target_hp, hp - u16::from(damage));
                d.tick(0.04, 4.0, 1.0);
                assert_eq!(d.released_shot, None);
                assert_eq!(d.target_hp, hp - u16::from(damage));
            }
        }
    }
    #[test]
    fn actual_e_waves_different_patterns_intervals_damage_and_one_proc() {
        for (weapon, base, first, interval, cd, fan) in [
            (Weapon::Recurve, 14, 0.54, 0.26, 8.0, 3),
            (Weapon::Crossbow, 23, 0.72, 0.34, 10.0, 1),
            (Weapon::ArcanePistol, 7, 0.31, 0.16, 6.5, 3),
        ] {
            let mut d = kit(weapon).with_cards(Cards::from_query("echo"));
            d.target_wait = 100.0;
            d.target_hp = 500;
            d.dash_left = 6.0;
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            near(d.heavy_left, cd);
            let a = d.player;
            assert_eq!(a.projectile_angles(Shot::Volley).len(), fan);
            if weapon == Weapon::ArcanePistol {
                assert_eq!(a.projectile_angles(Shot::Volley), &[-0.44, 0.0, 0.44]);
            }
            if weapon == Weapon::Crossbow {
                assert_eq!(a.projectile_angles(Shot::Volley), &[0.0]);
            }
            let mut wave = 0;
            for i in 0..200 {
                d.tick(0.01, 4.0, 1.0);
                if d.released_shot.take() == Some(Shot::Volley) {
                    near((i + 1) as f32 * 0.01, first + wave as f32 * interval);
                    wave += 1;
                    d.ranged_hit = Some((Shot::Volley, 1.0));
                    d.ranged_followup = wave > 1;
                }
            }
            assert_eq!(wave, 3);
            assert_eq!(d.target_hp, 500 - 3 * u16::from(base - 3u8));
            // Echo's actual leading contact cooldown refund once, identical
            // to the old bow. Each E wave is real but no repeated proc.
            near(d.dash_left, 2.5);
            near(d.heavy_left, cd - 2.0);
        }
    }
    #[test]
    fn fantasy_kit_misses_still_consume_cooldowns_and_mirror_has_real_fan() {
        for (weapon, qcd, ecd, fan) in [
            (
                Weapon::Crossbow,
                10.0,
                8.5,
                &[-0.28, -0.14, 0.0, 0.14, 0.28][..],
            ),
            (
                Weapon::ArcanePistol,
                6.5,
                5.0,
                &[-0.72, -0.36, 0.0, 0.36, 0.72][..],
            ),
        ] {
            let mut q = kit(weapon).with_cards(Cards::from_query("edge"));
            q.gear = Gear::Ash;
            q.input(Keys {
                dash: true,
                ..Default::default()
            });
            near(q.dash_left, qcd + 1.5);
            for _ in 0..200 {
                q.tick(0.01, 5.0, 1.0);
                q.released_shot.take();
            }
            assert_eq!(q.target_hp, MAX_TARGET_HP);
            q.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert!(q.player.free());
            let mut e = kit(weapon);
            e.gear = Gear::Ash;
            e.input(Keys {
                heavy: true,
                ..Default::default()
            });
            near(e.heavy_left, ecd);
            let mut mirror = kit(weapon);
            mirror.gear = Gear::Mirror;
            mirror.relic_ready = true;
            mirror.input(Keys {
                heavy: true,
                ..Default::default()
            });
            assert_eq!(mirror.player.projectile_angles(Shot::Volley), fan);
        }
    }
    #[test]
    fn selected_skills_outperform_normal_spam_for_each_new_kit() {
        let trial = |weapon: Weapon, skills: bool| {
            let mut d = kit(weapon);
            d.target_hp = 3000;
            d.target_wait = 100.0;
            for _ in 0..2000 {
                d.input(Keys {
                    light: true,
                    dash: skills && d.dash_left <= 0.0,
                    heavy: skills && d.heavy_left <= 0.0,
                    ..Default::default()
                });
                d.tick(0.01, 4.0, 1.0);
                if let Some(shot) = d.released_shot.take() {
                    d.ranged_hit = Some((shot, 1.0));
                    d.ranged_linked = d.player.linked;
                    d.ranged_followup = shot == Shot::Volley && d.player.volley_waves > 1;
                }
            }
            3000 - d.target_hp
        };
        for weapon in [Weapon::Crossbow, Weapon::ArcanePistol] {
            let normals = trial(weapon, false);
            let skills = trial(weapon, true);
            assert!(
                skills > normals,
                "{:?}: skills {} vs normals {}",
                weapon,
                skills,
                normals
            );
            println!("{:?}: skills {} vs normals {}", weapon, skills, normals);
        }
    }
    #[test]
    fn group_entry_rejects_new_kit_without_silent_bow_downgrade() {
        for weapon in [Weapon::Crossbow, Weapon::ArcanePistol] {
            let mut loadout = PlayerLoadout::standard(FighterClass::Archer, 90);
            loadout.weapon = weapon;
            assert_eq!(
                Duel::configured(loadout, EncounterConfig::default()).weapon,
                weapon
            );
            let mut loadout = PlayerLoadout::standard(FighterClass::Archer, 90);
            loadout.weapon = weapon;
            assert!(matches!(
                group_core::ConfiguredGroupEntry::new(loadout, 0),
                Err(group_core::ConfiguredGroupError::IncompatibleLoadout)
            ));
        }
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn new_action_cadence_restores_exactly_and_rejects_missing_or_bow_markers() {
        for (weapon, cadence) in [
            (Weapon::Crossbow, "Crossbow"),
            (Weapon::ArcanePistol, "ArcanePistol"),
        ] {
            let base = kit(weapon);
            let mut d = base.clone();
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            d.tick(0.1, 4.0, 1.0);
            let saved = serde_json::to_value(d.checkpoint_copy()).unwrap();
            assert_eq!(saved["player"]["ranged_cadence"], cadence);
            let mut restored: Duel = serde_json::from_value(saved.clone()).unwrap();
            assert!(restored.validates_checkpoint(&base));
            for _ in 0..90 {
                d.tick(0.01, 4.0, 1.0);
                restored.tick(0.01, 4.0, 1.0);
                assert_eq!(d.released_shot.take(), restored.released_shot.take());
                assert_eq!(
                    serde_json::to_value(d.checkpoint_copy()).unwrap(),
                    serde_json::to_value(restored.checkpoint_copy()).unwrap()
                );
            }
            let mut missing = saved.clone();
            missing["player"]
                .as_object_mut()
                .unwrap()
                .remove("ranged_cadence");
            assert!(!serde_json::from_value::<Duel>(missing)
                .unwrap()
                .validates_checkpoint(&base));
            let mut forged = saved;
            forged["player"]["ranged_cadence"] = serde_json::json!("Bow");
            assert!(!serde_json::from_value::<Duel>(forged)
                .unwrap()
                .validates_checkpoint(&base));
        }
        let mut bow = kit(Weapon::Recurve);
        bow.input(Keys {
            light: true,
            ..Default::default()
        });
        assert!(serde_json::to_value(bow).unwrap()["player"]
            .get("ranged_cadence")
            .is_none());
    }
}

#[cfg(test)]
mod alternate_active_skill_tests {
    use super::*;
    fn build(class: FighterClass, technique: Technique, weapon: Weapon) -> Duel {
        Duel::new(false)
            .with_class(class)
            .with_technique(technique)
            .with_equipment(weapon, Armor::Ronin)
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.025, "{} != {}", a, b);
    }
    fn strike(
        mut d: Duel,
        distance: f32,
        facing: f32,
        locked_distance: f32,
    ) -> (Duel, Option<Cue>) {
        d.target_wait = 100.0;
        d.player_spell_distance = locked_distance;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Heavy);
        let hp = d.target_hp;
        d.tick(HEAVY_CONTACT - 0.03, distance, facing);
        assert_eq!(d.target_hp, hp, "no damage before actual contact");
        let cue = d.tick(0.04, distance, facing);
        (d, cue)
    }
    #[test]
    fn class_valid_queries_and_exact_sector_sizes_follow_real_weapon() {
        for (id, class, tech, weapon, radius, damage, arc) in [
            (
                "lunar-cleave",
                FighterClass::Samurai,
                Technique::LunarCleave,
                Weapon::Katana,
                4.6,
                23,
                0.65,
            ),
            (
                "lunar-cleave",
                FighterClass::Samurai,
                Technique::LunarCleave,
                Weapon::Storm,
                5.2,
                20,
                0.65,
            ),
            (
                "forward-fracture",
                FighterClass::Barbarian,
                Technique::ForwardFracture,
                Weapon::Axe,
                4.85,
                23,
                0.25,
            ),
            (
                "forward-fracture",
                FighterClass::Barbarian,
                Technique::ForwardFracture,
                Weapon::Maul,
                5.45,
                21,
                0.25,
            ),
            (
                "void-nova",
                FighterClass::Mage,
                Technique::VoidNova,
                Weapon::RuneStaff,
                3.8,
                13,
                -1.01,
            ),
            (
                "void-nova",
                FighterClass::Mage,
                Technique::VoidNova,
                Weapon::Orb,
                4.6,
                9,
                -1.01,
            ),
        ] {
            assert_eq!(Technique::from_query(id), tech);
            let d = build(class, tech, weapon);
            assert_eq!(d.technique, tech);
            near(d.heavy_radius(), radius);
            near(d.heavy_arc(), arc);
            assert_eq!(d.heavy_damage(), damage);
            assert!(!d.heavy_targets_area());
            for other in [
                FighterClass::Samurai,
                FighterClass::Barbarian,
                FighterClass::Archer,
                FighterClass::Mage,
            ]
            .iter()
            .copied()
            .filter(|&c| c != class)
            {
                assert_eq!(
                    Duel::new(false)
                        .with_class(other)
                        .with_technique(tech)
                        .technique,
                    Technique::None
                );
            }
        }
        let d = build(FighterClass::Mage, Technique::None, Weapon::RuneStaff);
        assert!(d.heavy_targets_area());
        near(d.heavy_radius(), 3.2);
        near(d.heavy_arc(), -1.01);
    }
    #[test]
    fn melee_directional_e_contact_uses_real_reach_and_bearing_and_miss_costs_cd() {
        for (class, tech, weapon, old_radius, arc, damage, cd) in [
            (
                FighterClass::Samurai,
                Technique::LunarCleave,
                Weapon::Katana,
                3.2,
                0.65,
                23,
                9.5,
            ),
            (
                FighterClass::Barbarian,
                Technique::ForwardFracture,
                Weapon::Axe,
                3.5,
                0.25,
                23,
                9.0,
            ),
        ] {
            let b = build(class, tech, weapon);
            let radius = b.heavy_radius();
            let hp = b.target_hp;
            let (mut front, cue) = strike(b.clone(), radius - 0.01, arc + 0.01, 0.0);
            assert_eq!(cue, Some(Cue::Heavy(damage)));
            assert_eq!(front.target_hp, hp - u16::from(damage));
            near(front.heavy_left, cd - (HEAVY_CONTACT + 0.01));
            // No double contact while animation recovery is still active.
            front.tick(0.05, 1.0, 1.0);
            assert_eq!(front.target_hp, hp - u16::from(damage));
            for (dist, bearing) in [
                (radius + 0.01, 1.0),
                (old_radius - 0.1, arc - 0.01),
                (1.2, -1.0),
            ] {
                let (mut missed, cue) = strike(b.clone(), dist, bearing, 0.0);
                assert_eq!(cue, Some(Cue::Miss));
                assert_eq!(missed.target_hp, hp);
                near(missed.heavy_left, cd - (HEAVY_CONTACT + 0.01));
                missed.tick(0.5, dist, bearing);
                missed.input(Keys {
                    heavy: true,
                    ..Default::default()
                });
                assert!(missed.player.free(), "miss does not reset cooldown");
            }
            // The previous radial skill is intentionally a different choice:
            // shorter range, but still works behind the actor.
            let plain = build(class, Technique::None, weapon);
            assert!(matches!(
                strike(plain.clone(), 1.2, -1.0, 0.0).1,
                Some(Cue::Heavy(_))
            ));
            assert_eq!(strike(plain, radius - 0.01, 1.0, 0.0).1, Some(Cue::Miss));
            let mut ash = b;
            ash.gear = Gear::Ash;
            ash.input(Keys {
                heavy: true,
                ..Default::default()
            });
            near(ash.heavy_left, cd - 1.5);
        }
    }
    #[test]
    fn mage_void_nova_is_caster_centered_not_target_locked_and_spends_real_mana() {
        let novo = build(FighterClass::Mage, Technique::VoidNova, Weapon::RuneStaff);
        let old = build(FighterClass::Mage, Technique::None, Weapon::RuneStaff);
        let radius = novo.heavy_radius();
        let hp = novo.target_hp;
        let (hit, cue) = strike(novo.clone(), radius - 0.01, -1.0, 9.0);
        assert_eq!(cue, Some(Cue::Heavy(13)));
        assert_eq!(hit.target_hp, hp - 13);
        assert_eq!(
            strike(novo.clone(), radius + 0.01, 1.0, 0.0).1,
            Some(Cue::Miss)
        );
        assert!(matches!(
            strike(old.clone(), 9.0, 1.0, 0.0).1,
            Some(Cue::Heavy(_))
        ));
        assert_eq!(strike(old.clone(), 1.0, 1.0, 9.0).1, Some(Cue::Miss));
        let mut d = novo;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        near(d.mana, 68.0);
        near(d.heavy_left, 9.0);
        assert_eq!(
            d.player.can_dodge(),
            Action::new(Move::Heavy).can_dodge(),
            "existing Heavy cancel rules are preserved"
        );
        let mut no_mana = build(FighterClass::Mage, Technique::VoidNova, Weapon::RuneStaff);
        no_mana.mana = 31.0;
        no_mana.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(no_mana.cue, Cue::NoMana);
        assert!(no_mana.player.free());
        near(no_mana.heavy_left, 0.0);
        let mut d = old;
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        near(d.mana, 58.0);
    }
    #[test]
    fn group_new_technique_fail_closed_and_ordinary_config_keeps_it() {
        for (class, tech, hp) in [
            (FighterClass::Samurai, Technique::LunarCleave, 100),
            (FighterClass::Barbarian, Technique::ForwardFracture, 120),
            (FighterClass::Mage, Technique::VoidNova, 85),
        ] {
            let mut l = PlayerLoadout::standard(class, hp);
            l.technique = tech;
            assert_eq!(
                Duel::configured(l, EncounterConfig::default()).technique,
                tech
            );
            let mut l = PlayerLoadout::standard(class, hp);
            l.technique = tech;
            assert!(matches!(
                group_core::ConfiguredGroupEntry::new(l, 0),
                Err(group_core::ConfiguredGroupError::IncompatibleLoadout)
            ));
        }
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn actual_committed_active_skills_restore_exact_and_wrong_technique_rejected() {
        for (class, tech, weapon, distance, facing) in [
            (
                FighterClass::Samurai,
                Technique::LunarCleave,
                Weapon::Katana,
                4.0,
                0.9,
            ),
            (
                FighterClass::Barbarian,
                Technique::ForwardFracture,
                Weapon::Axe,
                4.5,
                0.4,
            ),
            (
                FighterClass::Mage,
                Technique::VoidNova,
                Weapon::Orb,
                4.0,
                -0.9,
            ),
        ] {
            let base = build(class, tech, weapon);
            let mut d = base.clone();
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            d.tick(0.2, distance, facing);
            let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
            let mut restored: Duel = serde_json::from_str(&raw).unwrap();
            assert!(restored.validates_checkpoint(&base));
            assert!(!restored.validates_checkpoint(&build(class, Technique::None, weapon)));
            for _ in 0..22 {
                d.tick(0.02, distance, facing);
                restored.tick(0.02, distance, facing);
                assert_eq!(
                    serde_json::to_value(d.checkpoint_copy()).unwrap(),
                    serde_json::to_value(restored.checkpoint_copy()).unwrap()
                );
            }
            assert!(d.target_hp < base.target_hp);
            assert_eq!(restored.target_hp, d.target_hp);
            let mut changed = serde_json::to_value(d.checkpoint_copy()).unwrap();
            changed["technique"] = serde_json::json!("None");
            assert!(!serde_json::from_value::<Duel>(changed)
                .unwrap()
                .validates_checkpoint(&base));
        }
    }
}

#[cfg(test)]
#[test]
fn actual_heavy_radius_sample_matches_expiring_talent_contact() {
    let mut d = Duel::default();
    d.class = FighterClass::Mage;
    d.weapon = Weapon::RuneStaff;
    d.technique = Technique::VoidNova;
    d.talents = Talents::from_query("32768");
    d.talent_combo_left = 0.01;
    let before = d.heavy_radius();
    let sampled = d.heavy_contact_radius_after_timers(0.02);
    d.tick_player_timers(0.02);
    assert!(before > sampled);
    assert!((sampled - d.heavy_radius()).abs() < 0.001);
}

#[cfg(test)]
mod independent_q_skill_tests {
    use super::*;
    fn build(class: FighterClass, q: QSkill, technique: Technique) -> Duel {
        Duel::new(false)
            .with_class(class)
            .with_technique(technique)
            .with_q_skill(q)
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.025, "{} != {}", a, b);
    }
    #[test]
    fn alternate_q_real_commit_contact_delay_sector_cooldown_and_no_dash_flag() {
        for (id, class, skill, reach, arc, damage, contact, duration, cd) in [
            (
                "moon-crescent",
                FighterClass::Samurai,
                QSkill::MoonCrescent,
                4.8,
                0.82,
                27,
                0.38,
                0.68,
                6.5,
            ),
            (
                "ground-smash",
                FighterClass::Barbarian,
                QSkill::GroundSmash,
                3.3,
                0.25,
                34,
                0.43,
                0.82,
                6.8,
            ),
        ] {
            assert_eq!(QSkill::from_query(id), skill);
            for other in [
                FighterClass::Samurai,
                FighterClass::Barbarian,
                FighterClass::Archer,
                FighterClass::Mage,
            ]
            .iter()
            .copied()
            .filter(|&c| c != class)
            {
                assert_eq!(build(other, skill, Technique::None).q_skill, QSkill::Dash);
            }
            let mut initial = build(class, skill, Technique::None);
            initial.target_wait = 100.0;
            let hp = initial.target_hp;
            near(initial.q_reach(), reach);
            near(initial.q_arc(), arc);
            let mut hit = initial.clone();
            hit.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert_eq!(hit.player.pose, Move::Dash);
            assert!(!hit.player.q_moves());
            near(hit.player.q_contact(), contact);
            near(hit.player.duration(), duration);
            near(hit.dash_left, cd);
            assert_eq!(
                hit.stamina, 100.0,
                "same Q resource rule, no fake stamina cost"
            );
            hit.tick(contact - 0.03, reach - 0.01, arc + 0.01);
            assert_eq!(hit.target_hp, hp);
            assert_eq!(
                hit.tick(0.04, reach - 0.01, arc + 0.01),
                Some(Cue::Dash(damage))
            );
            assert_eq!(hit.target_hp, hp - u16::from(damage));
            hit.tick(0.04, 1.0, 1.0);
            assert_eq!(hit.target_hp, hp - u16::from(damage));
            for (dist, bearing) in [(reach + 0.02, 1.0), (1.2, arc - 0.01), (1.2, -1.0)] {
                let mut m = initial.clone();
                m.input(Keys {
                    dash: true,
                    ..Default::default()
                });
                assert_eq!(m.tick(contact + 0.01, dist, bearing), Some(Cue::Miss));
                near(m.dash_left, cd - contact - 0.01);
                assert_eq!(m.target_hp, hp);
                m.tick(0.5, dist, bearing);
                m.input(Keys {
                    dash: true,
                    ..Default::default()
                });
                assert!(m.player.free(), "miss does not reset Q cooldown");
            }
            let mut ash = initial;
            ash.gear = Gear::Ash;
            ash.cards = Cards::from_query("edge");
            ash.input(Keys {
                dash: true,
                ..Default::default()
            });
            near(ash.dash_left, cd + 3.0);
            ash.restart();
            assert_eq!(ash.q_skill, skill);
            near(ash.q_reach(), reach);
            assert_eq!(
                ash.player.q_skill,
                QSkill::Dash,
                "idle action marker is default"
            );
            let mut original = build(class, QSkill::Dash, Technique::None);
            original.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert!(original.player.q_moves());
            near(original.player.q_contact(), 0.235);
            near(original.player.duration(), 0.42);
            near(original.q_reach(), 1.95);
            near(original.q_arc(), 0.12);
            near(original.dash_left, 5.0);
        }
    }
    #[test]
    fn independent_q_and_e_choices_both_apply_to_actual_consecutive_casts() {
        for (class, q, tech, q_damage, e_damage, q_time, q_range, e_range) in [
            (
                FighterClass::Samurai,
                QSkill::MoonCrescent,
                Technique::LunarCleave,
                27,
                23,
                0.38,
                4.6,
                4.5,
            ),
            (
                FighterClass::Barbarian,
                QSkill::GroundSmash,
                Technique::ForwardFracture,
                34,
                23,
                0.43,
                3.2,
                4.8,
            ),
        ] {
            let mut d = build(class, q, tech);
            d.target_wait = 100.0;
            let hp = d.target_hp;
            d.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert_eq!(
                d.tick(q_time + 0.01, q_range, 1.0),
                Some(Cue::Dash(q_damage))
            );
            d.tick(0.12, q_range, 1.0);
            // Real Q->E combo uses the alternate Q's longer committed windup.
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            if d.player.pose != Move::Heavy {
                d.tick(0.4, q_range, 1.0);
                d.input(Keys {
                    heavy: true,
                    ..Default::default()
                });
            }
            assert_eq!(d.player.pose, Move::Heavy);
            assert_eq!(d.player.q_skill, QSkill::Dash);
            assert_eq!(
                d.tick(HEAVY_CONTACT + 0.01, e_range, 1.0),
                Some(Cue::Heavy(e_damage))
            );
            assert_eq!(d.target_hp, hp - u16::from(q_damage) - u16::from(e_damage));
            assert_eq!(d.q_skill, q);
            assert_eq!(d.technique, tech);
            d.restart();
            assert_eq!(d.q_skill, q);
            assert_eq!(d.technique, tech);
        }
    }
    #[test]
    fn exact_evade_timer_reach_prediction_matches_confirmed_contact() {
        let mut d = build(FighterClass::Samurai, QSkill::MoonCrescent, Technique::None);
        d.target_wait = 100.;
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        d.tick(0.36, 5.2, 1.0);
        d.talent_evade_left = 0.01;
        near(d.q_reach(), 5.4);
        near(d.q_reach_after_timers(0.03), 4.8);
        let mut active = d.clone();
        active.talent_evade_left = 0.06;
        near(active.q_reach_after_timers(0.03), 5.4);
        assert_eq!(d.tick(0.03, 5.2, 1.0), Some(Cue::Miss));
        assert!(matches!(active.tick(0.03, 5.2, 1.0), Some(Cue::Dash(_))));
    }
    #[test]
    fn configured_normal_accepts_independent_q_but_group_rejects_it() {
        for (class, q, hp) in [
            (FighterClass::Samurai, QSkill::MoonCrescent, 100),
            (FighterClass::Barbarian, QSkill::GroundSmash, 120),
        ] {
            let mut l = PlayerLoadout::standard(class, hp);
            l.q_skill = q;
            assert_eq!(Duel::configured(l, EncounterConfig::default()).q_skill, q);
            let mut l = PlayerLoadout::standard(class, hp);
            l.q_skill = q;
            assert!(matches!(
                group_core::ConfiguredGroupEntry::new(l, 0),
                Err(group_core::ConfiguredGroupError::IncompatibleLoadout)
            ));
        }
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn committed_q_checkpoint_exact_restore_and_missing_forged_marker_rejected() {
        for (class, q, tech, name, distance) in [
            (
                FighterClass::Samurai,
                QSkill::MoonCrescent,
                Technique::LunarCleave,
                "MoonCrescent",
                4.4,
            ),
            (
                FighterClass::Barbarian,
                QSkill::GroundSmash,
                Technique::ForwardFracture,
                "GroundSmash",
                3.1,
            ),
        ] {
            let base = build(class, q, tech);
            let mut d = base.clone();
            d.input(Keys {
                dash: true,
                ..Default::default()
            });
            d.tick(0.1, distance, 1.0);
            let raw = serde_json::to_value(d.checkpoint_copy()).unwrap();
            assert_eq!(raw["q_skill"], name);
            assert_eq!(raw["player"]["q_skill"], name);
            let mut restored: Duel = serde_json::from_value(raw.clone()).unwrap();
            assert!(restored.validates_checkpoint(&base));
            assert!(!restored.validates_checkpoint(&build(class, QSkill::Dash, tech)));
            let mut forged = raw.clone();
            forged["player"].as_object_mut().unwrap().remove("q_skill");
            assert!(!serde_json::from_value::<Duel>(forged)
                .unwrap()
                .validates_checkpoint(&base));
            let mut forged = raw.clone();
            forged.as_object_mut().unwrap().remove("q_skill");
            assert!(!serde_json::from_value::<Duel>(forged)
                .unwrap()
                .validates_checkpoint(&base));
            let mut forged = raw;
            forged["target"]["q_skill"] = serde_json::json!(name);
            assert!(!serde_json::from_value::<Duel>(forged)
                .unwrap()
                .validates_checkpoint(&base));
            for _ in 0..40 {
                d.tick(0.01, distance, 1.0);
                restored.tick(0.01, distance, 1.0);
                assert_eq!(
                    serde_json::to_value(d.checkpoint_copy()).unwrap(),
                    serde_json::to_value(restored.checkpoint_copy()).unwrap()
                );
            }
            assert!(d.target_hp < base.target_hp);
        }
        let mut ordinary = build(FighterClass::Samurai, QSkill::Dash, Technique::None);
        ordinary.input(Keys {
            dash: true,
            ..Default::default()
        });
        let old = serde_json::to_value(ordinary).unwrap();
        assert!(old.get("q_skill").is_none());
        assert!(old["player"].get("q_skill").is_none());
    }
}

#[cfg(test)]
mod ranged_q_variant_tests {
    use super::*;
    fn build(class: FighterClass, weapon: Weapon, q: QSkill) -> Duel {
        Duel::new(false)
            .with_class(class)
            .with_equipment(weapon, Armor::Ronin)
            .with_q_skill(q)
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.025, "{} != {}", a, b);
    }
    #[test]
    fn actual_ranged_q_waves_preserve_kit_timing_damage_range_cooldown_and_no_early_hit() {
        for (class, weapon, q, first, interval, count, lead, secondary, range, cd) in [
            (
                FighterClass::Mage,
                Weapon::RuneStaff,
                QSkill::StarCharges,
                0.36,
                0.32,
                3,
                18,
                12,
                7.0,
                9.0,
            ),
            (
                FighterClass::Mage,
                Weapon::Orb,
                QSkill::StarCharges,
                0.36,
                0.32,
                3,
                15,
                10,
                6.0,
                9.0,
            ),
            (
                FighterClass::Archer,
                Weapon::Recurve,
                QSkill::MoonThread,
                0.54,
                0.34,
                2,
                28,
                24,
                6.25,
                7.75,
            ),
            (
                FighterClass::Archer,
                Weapon::Longbow,
                QSkill::MoonThread,
                0.64,
                0.34,
                2,
                31,
                26,
                8.25,
                7.75,
            ),
            (
                FighterClass::Archer,
                Weapon::Crossbow,
                QSkill::MoonThread,
                0.74,
                0.34,
                2,
                35,
                30,
                7.75,
                9.75,
            ),
            (
                FighterClass::Archer,
                Weapon::ArcanePistol,
                QSkill::MoonThread,
                0.30,
                0.34,
                2,
                22,
                19,
                4.05,
                6.25,
            ),
        ] {
            let plain = build(class, weapon, QSkill::Dash);
            let mut d = build(class, weapon, q);
            assert_eq!(d.q_skill, q);
            assert_eq!(d.shot_range_for(Shot::Normal), plain.shot_range());
            assert_eq!(d.shot_range_for(Shot::Volley), plain.shot_range());
            near(d.shot_range_for(Shot::Pierce), range);
            assert!(d.shot_has_followup(Shot::Pierce));
            assert!(!d.shot_has_followup(Shot::Normal));
            d.target_wait = 100.0;
            d.target_hp = 500;
            d.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
            near(d.dash_left, cd);
            near(d.player.shot_contact(Shot::Pierce), first);
            near(
                d.player.last_shot_contact(Shot::Pierce),
                first + (count - 1) as f32 * interval,
            );
            assert_eq!(d.player.shot_wave_count(Shot::Pierce), count);
            if class == FighterClass::Mage {
                near(d.mana, 56.0);
            }
            let mut waves = 0u8;
            let mut expected_hp = 500u16;
            for i in 0..180 {
                let action = d.player;
                d.tick(0.01, 4.0, 1.0);
                if d.released_shot.take() == Some(Shot::Pierce) {
                    near((i + 1) as f32 * 0.01, first + f32::from(waves) * interval);
                    assert_eq!(action.shot_followup(Shot::Pierce), waves > 0);
                    if q == QSkill::MoonThread && waves == 0 {
                        assert_eq!(action.projectile_angles(Shot::Pierce), &[-0.48, 0.0, 0.48]);
                    } else {
                        assert_eq!(action.projectile_angles(Shot::Pierce), &[0.0]);
                    }
                    assert_eq!(
                        d.target_hp, expected_hp,
                        "release without a physical contact cannot damage"
                    );
                    d.ranged_hit = Some((Shot::Pierce, 1.0));
                    d.ranged_followup = action.shot_followup(Shot::Pierce);
                    expected_hp -= if waves == 0 { lead } else { secondary } as u16;
                    waves += 1;
                }
            }
            assert_eq!(waves, count);
            assert_eq!(d.target_hp, expected_hp);
            assert_eq!(
                d.target_hp,
                500 - lead as u16 - secondary as u16 * u16::from(count - 1)
            );
        }
    }
    #[test]
    fn leading_only_mark_rune_execution_and_cooldown_secondary_still_real_damage() {
        let q = QSkill::MoonThread;
        let mut d = build(FighterClass::Archer, Weapon::Crossbow, q)
            .with_cards(Cards::from_query("aftershock"))
            .with_rune(Rune::Ember);
        d.gear = Gear::Execution;
        d.relic_ready = true;
        d.relic_hits = 3;
        d.archer_focus_hits = 2;
        d.archer_focus_left = 3.0;
        d.heavy_left = 8.0;
        d.target_wait = 100.0;
        d.target_hp = 500;
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        let first = d.player.shot_contact(Shot::Pierce);
        d.tick(first + 0.001, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        d.ranged_linked = true;
        d.ranged_followup = false;
        d.tick(0.01, 4.0, 1.0);
        assert!(!d.relic_ready);
        assert_eq!(d.relic_hits, 0);
        assert_eq!(d.archer_focus_hits, 0);
        assert!(d.archer_mark_left > 3.9);
        let mark = d.archer_mark_left;
        let old_e = d.heavy_left;
        let old_hp = d.target_hp;
        let rune_state = d.rune_target_state();
        let pre = d.player;
        assert!(pre.shot_followup(Shot::Pierce));
        d.tick(0.34, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        d.ranged_linked = true;
        d.ranged_followup = true;
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Pierce, 30)));
        assert_eq!(d.target_hp, old_hp - 30);
        near(d.heavy_left, old_e - 0.35);
        near(d.archer_mark_left, mark - 0.35);
        assert!(!d.relic_ready);
        assert_eq!(d.relic_hits, 0);
        assert_eq!(
            d.rune_target_state().stacks,
            rune_state.stacks,
            "secondary must not activate rune"
        );
    }
    #[test]
    fn side_fan_geometry_and_a_missed_leading_wave_does_not_promote_followup() {
        let mut d = build(
            FighterClass::Archer,
            Weapon::ArcanePistol,
            QSkill::MoonThread,
        );
        d.target_wait = 100.0;
        d.target_hp = 500;
        d.heavy_left = 8.0;
        d.cards = Cards::from_query("aftershock");
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        // Fixed game projectile world geometry: a target displaced to a
        // side ray cannot be struck by the later focused center ray.
        let a = d.player;
        let target = [3.0 * 0.48_f32.cos(), 3.0 * 0.48_f32.sin()];
        let endpoints = a.projectile_angles(Shot::Pierce).iter().map(|angle| {
            [
                angle.cos() * d.shot_range_for(Shot::Pierce),
                angle.sin() * d.shot_range_for(Shot::Pierce),
            ]
        });
        assert!(endpoints
            .into_iter()
            .any(|tip| arrow_intersects([0., 0.], tip, target, 0.44)));
        d.tick(0.31, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        d.ranged_missed = true; // scene confirmed the first wave expired
        d.tick(0.01, 4.0, 1.0);
        assert_eq!(d.target_hp, 500);
        let a = d.player;
        assert!(a.shot_followup(Shot::Pierce));
        let ray = a.projectile_angles(Shot::Pierce)[0];
        let tip = [
            ray.cos() * d.shot_range_for(Shot::Pierce),
            ray.sin() * d.shot_range_for(Shot::Pierce),
        ];
        assert!(!arrow_intersects([0., 0.], tip, target, 0.44));
        d.tick(0.34, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        let before = d.heavy_left;
        // A physically accepted contact on the second wave after the leading
        // miss still damages, but is not promoted to a new leading cast.
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        d.ranged_followup = true;
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::Arrow(Shot::Pierce, 19)));
        assert_eq!(d.target_hp, 481);
        near(d.heavy_left, before - 0.01);
        assert_eq!(d.archer_mark_left, 0.0);
        assert!(d.dash_left > 5.0);
    }
    #[test]
    fn exact_mana_guard_discount_ash_edge_and_group_gates() {
        assert_eq!(QSkill::from_query("star-charges"), QSkill::StarCharges);
        assert_eq!(QSkill::from_query("moon-thread"), QSkill::MoonThread);
        let mut mage = build(FighterClass::Mage, Weapon::RuneStaff, QSkill::StarCharges);
        near(mage.mana_cost_q(), 44.0);
        mage.talent_guard_left = 1.0;
        near(mage.mana_cost_q(), 24.0);
        mage.talents = Talents::from_query("16384");
        // Oath mask validity may require the branch path; use the actual bit
        // fixture (no change to trusted loadout parsing).
        mage.talents.0 |= 1 << 14;
        near(mage.mana_cost_q(), 34.0);
        mage.gear = Gear::Ash;
        mage.cards = Cards::from_query("edge");
        mage.input(Keys {
            dash: true,
            ..Default::default()
        });
        near(mage.mana, 66.0);
        near(mage.dash_left, 12.0);
        for (class, q, hp) in [
            (FighterClass::Mage, QSkill::StarCharges, 85),
            (FighterClass::Archer, QSkill::MoonThread, 90),
        ] {
            let mut l = PlayerLoadout::standard(class, hp);
            l.q_skill = q;
            assert!(matches!(
                group_core::ConfiguredGroupEntry::new(l, 0),
                Err(group_core::ConfiguredGroupError::IncompatibleLoadout)
            ));
        }
        let mut blocked = build(FighterClass::Mage, Weapon::RuneStaff, QSkill::StarCharges);
        blocked.mana = 43.0;
        blocked.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(blocked.cue, Cue::NoMana);
        assert!(blocked.player.free());
        near(blocked.dash_left, 0.0);
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn midwave_checkpoint_restores_exact_remaining_releases_and_rejects_bad_progress() {
        for (class, weapon, q, count) in [
            (FighterClass::Mage, Weapon::Orb, QSkill::StarCharges, 3),
            (
                FighterClass::Archer,
                Weapon::Crossbow,
                QSkill::MoonThread,
                2,
            ),
        ] {
            let base = build(class, weapon, q);
            let mut d = base.clone();
            d.input(Keys {
                dash: true,
                ..Default::default()
            });
            let time = d.player.shot_contact(Shot::Pierce);
            d.tick(time + 0.001, 4.0, 1.0);
            assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
            assert_eq!(d.player.volley_waves, 1);
            let raw = serde_json::to_value(d.checkpoint_copy()).unwrap();
            let mut resumed: Duel = serde_json::from_value(raw.clone()).unwrap();
            assert!(resumed.validates_checkpoint(&base));
            for (wave, done) in [(count + 1, false), (0, true), (count, true)] {
                let mut bad = raw.clone();
                bad["player"]["volley_waves"] = serde_json::json!(wave);
                bad["player"]["contact_done"] = serde_json::json!(done);
                assert!(!serde_json::from_value::<Duel>(bad)
                    .unwrap()
                    .validates_checkpoint(&base));
            }
            let mut missing = raw;
            missing["player"].as_object_mut().unwrap().remove("q_skill");
            assert!(!serde_json::from_value::<Duel>(missing)
                .unwrap()
                .validates_checkpoint(&base));
            let mut releases = 0;
            for _ in 0..100 {
                let a = d.player;
                let b = resumed.player;
                d.tick(0.01, 4.0, 1.0);
                resumed.tick(0.01, 4.0, 1.0);
                let x = d.released_shot.take();
                assert_eq!(x, resumed.released_shot.take());
                if x.is_some() {
                    releases += 1;
                    assert!(a.shot_followup(Shot::Pierce));
                    assert_eq!(
                        a.projectile_angles(Shot::Pierce),
                        b.projectile_angles(Shot::Pierce)
                    );
                    d.ranged_hit = Some((Shot::Pierce, 1.0));
                    d.ranged_followup = true;
                    resumed.ranged_hit = Some((Shot::Pierce, 1.0));
                    resumed.ranged_followup = true;
                }
                assert_eq!(
                    serde_json::to_value(d.checkpoint_copy()).unwrap(),
                    serde_json::to_value(resumed.checkpoint_copy()).unwrap()
                );
            }
            assert_eq!(releases, count - 1);
        }
    }
}

#[cfg(test)]
mod earned_king_rift_tests {
    use super::*;
    fn begin(class: FighterClass) -> (Duel, Duel) {
        let base = Duel::new(false)
            .with_class(class)
            .with_elite_guard(true)
            .with_boss(true);
        let mut d = base.clone();
        while d.boss_phase < 3 {
            d.damage_target(255);
        }
        d.target = Action::new(Move::Idle);
        d.target_wait = 0.0;
        d.player_location = [0.0, 2.0];
        d.tick(0.01, 5.0, 1.0);
        assert_eq!(d.target.pose, Move::MeteorRain);
        assert_eq!(d.king_rift_progress(), Some((0, 0, true)));
        (base, d)
    }
    // Real locked rectangles and ordinary permitted movement speed. The
    // scene moves in 3D, this native test advances the same planar positions.
    fn walk(d: &mut Duel, until: u8, fail_first: bool) {
        let dt = 0.01f32;
        let speed = if d.class == FighterClass::Archer {
            5.3f32
        } else {
            4.65f32
        };
        for _ in 0..400 {
            if d.target.pose != Move::MeteorRain || d.meteor_landed & until == until {
                break;
            }
            let mut goal = d.player_location;
            if d.meteor_centers[1].is_some() && (!fail_first || d.meteor_landed & 1 != 0) {
                goal[0] = 1.60;
            }
            if d.meteor_centers[2].is_some() {
                goal[1] = 3.60;
            }
            let delta = [
                goal[0] - d.player_location[0],
                goal[1] - d.player_location[1],
            ];
            let length = delta[0].hypot(delta[1]);
            if length > 0.0 {
                let step = length.min(speed * dt) / length;
                d.player_location = [
                    d.player_location[0] + delta[0] * step,
                    d.player_location[1] + delta[1] * step,
                ];
            }
            d.tick(dt, 5.0, 1.0);
        }
    }
    fn finish(d: &mut Duel) {
        for _ in 0..100 {
            if d.target.pose != Move::MeteorRain {
                break;
            }
            d.tick(0.01, 5.0, 1.0);
        }
        assert_eq!(d.target.pose, Move::Open);
    }
    #[test]
    fn actual_three_locked_stripe_exits_earn_core_for_all_four_classes() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let (base, mut d) = begin(class);
            let hp = d.player_hp;
            walk(&mut d, 1, false);
            assert_eq!(d.king_rift_progress(), Some((1, 1, true)));
            assert_eq!(d.player_hp, hp);
            assert!(d.validates_checkpoint(&base));
            walk(&mut d, 3, false);
            assert_eq!(d.king_rift_progress(), Some((2, 2, true)));
            assert_eq!(d.player_hp, hp);
            walk(&mut d, 7, false);
            assert_eq!(d.king_rift_progress(), Some((3, 3, true)));
            assert_eq!(d.player_hp, hp);
            finish(&mut d);
            assert!(d.king_core);
            assert_eq!(d.target_action_duration(), KING_CORE_WINDOW);
            assert_eq!(d.boss_open_percent(), 150);
            assert!(d.validates_checkpoint(&base));
            assert_eq!(d.king_rift_progress(), None);
            d.tick(1.0, 1.4, 1.0);
            assert!(d.king_core);
            assert!(d.validates_checkpoint(&base));
            d.tick(1.50, 5.0, 1.0);
            assert!(!d.king_core);
            assert_eq!(d.king_rift_path, 0);
        }
    }
    #[test]
    fn one_actual_timed_iframe_and_two_geometric_exits_can_earn_but_no_false_credit() {
        let (_, mut d) = begin(FighterClass::Samurai);
        let hp = d.player_hp;
        while d.target.elapsed < 0.95 {
            d.tick(0.01, 5.0, 1.0);
        }
        d.input(Keys {
            dodge: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Dodge);
        // Roll along the vertical stripe, not out of it. Actual immunity is
        // timed; the existing eased movement propagates along the lane.
        while d.meteor_landed != 7 {
            if d.player.pose == Move::Dodge {
                d.player_location[1] +=
                    roll_distance(d.player.elapsed + 0.01) - roll_distance(d.player.elapsed);
            }
            d.tick(0.01, 5.0, 1.0);
            if d.meteor_landed == 1 {
                assert_eq!(d.king_rift_progress(), Some((1, 0, true)));
            }
        }
        assert_eq!(d.player_hp, hp);
        assert_eq!(d.king_rift_progress(), Some((3, 2, true)));
        finish(&mut d);
        assert!(d.king_core);
        // Adversarial proof-mask fixture: two iframe-credit bits are not an
        // earned core, independent of how a malformed packet arose.
        let (_, mut invalid) = begin(FighterClass::Mage);
        invalid.king_rift_path = 1 | (7 << 1) | (1 << 4);
        assert!(!invalid.king_rift_earned());
    }
    #[test]
    fn damage_fails_closed_even_after_later_safe_exits_and_clears_on_terminal() {
        let (_, mut d) = begin(FighterClass::Archer);
        let hp = d.player_hp;
        walk(&mut d, 1, true);
        assert_eq!(d.player_hp, hp - 17);
        assert_eq!(d.king_rift_progress(), Some((1, 0, false)));
        walk(&mut d, 7, true);
        assert_eq!(d.king_rift_path, 0);
        finish(&mut d);
        assert!(!d.king_core);
        assert_eq!(d.target_action_duration(), 0.93);
        assert_ne!(d.boss_open_percent(), 150);
        let (_, mut earned) = begin(FighterClass::Samurai);
        walk(&mut earned, 7, false);
        finish(&mut earned);
        earned.tick(1.0, 1.4, 1.0);
        let before = earned.target_hp;
        earned.input(Keys {
            light: true,
            ..Default::default()
        });
        earned.tick(LIGHT_CONTACT + 0.01, 1.4, 1.0);
        assert!(earned.target_hp < before && earned.king_core);
        while !earned.won {
            earned.damage_target(255);
        }
        assert!(!earned.king_core);
        assert_eq!(earned.king_rift_path, 0);
        earned.restart();
        assert_eq!(earned.king_rift_path, 0);
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn exact_midrain_restore_no_replay_legacy_fail_closed_and_earned_open_compatibility() {
        let (base, mut d) = begin(FighterClass::Archer);
        walk(&mut d, 1, false);
        let raw = serde_json::to_value(d.checkpoint_copy()).unwrap();
        assert_eq!(raw["king_rift_path"], 19);
        let mut restored: Duel = serde_json::from_value(raw.clone()).unwrap();
        assert!(restored.validates_checkpoint(&base));
        for state in [0x80u8, 3 | 32, 1 | (7 << 1) | (7 << 4), 2] {
            let mut bad = raw.clone();
            bad["king_rift_path"] = serde_json::json!(state);
            assert!(!serde_json::from_value::<Duel>(bad)
                .unwrap()
                .validates_checkpoint(&base));
        }
        let mut old = raw.clone();
        old.as_object_mut().unwrap().remove("king_rift_path");
        let mut legacy: Duel = serde_json::from_value(old).unwrap();
        assert!(legacy.validates_checkpoint(&base));
        walk(&mut d, 7, false);
        walk(&mut restored, 7, false);
        walk(&mut legacy, 7, false);
        finish(&mut d);
        finish(&mut restored);
        finish(&mut legacy);
        assert!(d.king_core);
        assert!(!legacy.king_core);
        assert_eq!(
            serde_json::to_value(d.checkpoint_copy()).unwrap(),
            serde_json::to_value(restored.checkpoint_copy()).unwrap()
        );
        let complete = serde_json::to_value(d.checkpoint_copy()).unwrap();
        let mut open: Duel = serde_json::from_value(complete.clone()).unwrap();
        assert!(open.validates_checkpoint(&base));
        open.tick(0.5, 5.0, 1.0);
        assert!(open.king_core && open.validates_checkpoint(&base));
        let mut old_open = complete.clone();
        old_open.as_object_mut().unwrap().remove("king_rift_path");
        let mut historical: Duel = serde_json::from_value(old_open).unwrap();
        assert!(historical.validates_checkpoint(&base));
        historical.tick(2.5, 5.0, 1.0);
        assert!(!historical.king_core);
        let mut invalid = complete;
        invalid["elite_pattern"] = serde_json::json!(0);
        assert!(!serde_json::from_value::<Duel>(invalid)
            .unwrap()
            .validates_checkpoint(&base));
        assert!(serde_json::to_value(base)
            .unwrap()
            .get("king_rift_path")
            .is_none());
    }
}

#[cfg(test)]
#[test]
fn queen_two_hud_uses_actual_landed_bits_and_only_phase_two() {
    let mut d = Duel::new(false)
        .with_elite_guard(true)
        .with_boss(true)
        .with_chapter2(true, true)
        .with_practice_phase("2");
    d.target = Action::new(Move::MeteorRain);
    for (bits, expected) in [(0, 0), (1, 1), (3, 2), (7, 3)] {
        d.meteor_landed = bits;
        assert_eq!(d.queen_orbit_step(), Some(expected));
    }
    d.target = Action::new(Move::Cast);
    assert_eq!(d.queen_orbit_step(), None);
    d.target = Action::new(Move::MeteorRain);
    d.boss_phase = 3;
    assert_eq!(d.queen_orbit_step(), None);
    d.boss_phase = 2;
    d.lost = true;
    assert_eq!(d.queen_orbit_step(), None);
}

#[cfg(test)]
mod snare_star_tests {
    use super::*;
    fn archer(weapon: Weapon, gear: Gear) -> Duel {
        let mut d = Duel::equipped(false, gear)
            .with_class(FighterClass::Archer)
            .with_technique(Technique::SnareStar)
            .with_equipment(weapon, Armor::Ronin);
        d.target_wait = 10.0;
        d
    }
    fn begin(d: &mut Duel) {
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Heavy);
    }
    #[test]
    fn actual_ground_skill_all_kits_has_one_delayed_contact_and_range_limited_anchor() {
        for (weapon, range) in [
            (Weapon::Recurve, 7.0),
            (Weapon::Longbow, 9.0),
            (Weapon::Crossbow, 8.5),
            (Weapon::ArcanePistol, 4.8),
        ] {
            let mut d = archer(weapon, Gear::Standard);
            assert!(d.snare_star() && d.heavy_targets_area());
            assert_eq!(d.snare_star_range(), range);
            assert_eq!(d.snare_star_center([0., 0.], [0., 12.]), [0., range]);
            assert_eq!(d.snare_star_center([1., 2.], [1., 2.]), [1., 2.]);
            assert_eq!(d.heavy_radius(), 1.65);
            begin(&mut d);
            assert_eq!(d.heavy_left, 9.);
            d.player_spell_distance = 1.64;
            let hp = d.target_hp;
            assert_eq!(d.tick(HEAVY_CONTACT - 0.02, range, -1.0), None);
            assert_eq!(d.target_hp, hp);
            assert!(d.released_shot.is_none());
            assert_eq!(d.tick(0.03, range, -1.0), Some(Cue::Heavy(32)));
            assert_eq!(d.target_hp, hp - 32);
            assert!(d.released_shot.is_none());
            assert_eq!(d.tick(0.1, range, -1.0), None);
            assert_eq!(d.target_hp, hp - 32);
            let mut miss = archer(weapon, Gear::Standard);
            begin(&mut miss);
            miss.player_spell_distance = 1.66;
            assert_eq!(miss.tick(HEAVY_CONTACT + 0.01, 0.5, 1.0), Some(Cue::Miss));
            assert!(miss.heavy_left > 8.);
            let mut default = archer(weapon, Gear::Standard).with_technique(Technique::None);
            default.input(Keys {
                heavy: true,
                ..Default::default()
            });
            assert_eq!(default.player.pose, Move::Shoot(Shot::Volley));
        }
    }
    #[test]
    fn actual_miss_does_not_spend_mirror_but_one_contact_does() {
        let mut d = archer(Weapon::Recurve, Gear::Mirror);
        d.relic_ready = true;
        begin(&mut d);
        assert!((d.heavy_radius() - 2.45).abs() < 0.001);
        d.player_spell_distance = 2.44;
        assert_eq!(d.tick(HEAVY_CONTACT + 0.01, 5., 1.), Some(Cue::Heavy(44)));
        assert!(!d.relic_ready);
        assert_eq!(d.heavy_radius(), 1.65);
        let mut miss = archer(Weapon::Recurve, Gear::Mirror);
        miss.relic_ready = true;
        begin(&mut miss);
        miss.player_spell_distance = 2.46;
        assert_eq!(miss.tick(HEAVY_CONTACT + 0.01, 5., 1.), Some(Cue::Miss));
        assert!(miss.relic_ready);
        let mut ash = archer(Weapon::ArcanePistol, Gear::Ash);
        begin(&mut ash);
        assert_eq!(ash.heavy_left, 7.5);
    }
    #[test]
    fn actual_linked_q_mark_is_consumed_on_ground_contact_not_miss() {
        for hit in [true, false] {
            let mut d = archer(Weapon::Recurve, Gear::Standard);
            d.target_hp = 200;
            d.input(Keys {
                light: true,
                ..Default::default()
            });
            let normal = d.player.shot_contact(Shot::Normal);
            d.tick(normal + 0.01, 4., 1.);
            assert_eq!(d.released_shot.take(), Some(Shot::Normal));
            d.ranged_hit = Some((Shot::Normal, 1.));
            d.tick(0.10, 4., 1.);
            d.input(Keys {
                dash: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
            assert!(d.player.linked);
            let q = d.player.shot_contact(Shot::Pierce);
            d.tick(q + 0.01, 4., 1.);
            assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
            d.ranged_hit = Some((Shot::Pierce, 1.));
            d.ranged_linked = true;
            d.tick(0.10, 4., 1.);
            assert!(d.archer_mark_left > 0.);
            d.input(Keys {
                heavy: true,
                ..Default::default()
            });
            assert_eq!(d.player.pose, Move::Heavy);
            assert!(d.player.linked);
            let anchor = d.snare_star_center([0., 0.], [0., 4.]);
            let current: [f32; 2] = if hit { [1., 4.] } else { [1.8, 4.] };
            d.player_spell_distance = (current[0] - anchor[0]).hypot(current[1] - anchor[1]);
            let cue = d.tick(HEAVY_CONTACT + 0.01, 6., 1.);
            assert_eq!(cue, Some(if hit { Cue::Heavy(50) } else { Cue::Miss }));
            assert_eq!(d.archer_mark_left == 0., hit);
        }
    }
    #[test]
    fn actual_ash_eater_accepts_linked_x_q_e_moon_thread_snare_sequence() {
        let mut d = archer(Weapon::Crossbow, Gear::Standard)
            .with_q_skill(QSkill::MoonThread)
            .with_mage(true)
            .with_mini(true);
        let start_hp = d.enemy_hp_max();
        d.target_hp = start_hp;

        // X: a real Crossbow release, then a confirmed contact.
        d.input(Keys {
            light: true,
            ..Default::default()
        });
        let x = d.player.shot_contact(Shot::Normal);
        d.tick(x + 0.01, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Normal));
        d.ranged_hit = Some((Shot::Normal, 1.0));
        d.tick(0.01, 4.0, 1.0);
        assert!(d.target_hp < start_hp);

        // Ash Eater commits its visible seal. Q interrupts the real cast;
        // the confirmed linked hit creates the mark used by the final E.
        d.target = Action::new(Move::Cast);
        d.target.elapsed = 0.05;
        d.tick(0.10, 4.0, 1.0); // finish X's link window; Q still lands inside the tell
        d.input(Keys {
            dash: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Shoot(Shot::Pierce));
        assert!(d.player.linked);
        let q = d.player.shot_contact(Shot::Pierce);
        d.tick(q + 0.01, 4.0, 1.0);
        assert_eq!(d.released_shot.take(), Some(Shot::Pierce));
        d.ranged_hit = Some((Shot::Pierce, 1.0));
        d.ranged_linked = true;
        assert_eq!(d.tick(0.01, 4.0, 1.0), Some(Cue::CastInterrupted));
        assert!(d.archer_mark_left > 0.0);
        d.tick(0.45, 4.0, 1.0); // MoonThread has a second wave; wait through its full link window

        // E: the selected Snare Star lands once on its real marked area.
        d.input(Keys {
            heavy: true,
            ..Default::default()
        });
        assert_eq!(d.player.pose, Move::Heavy);
        assert!(d.player.linked);
        d.player_spell_distance = 1.0;
        let before = d.target_hp;
        assert_eq!(d.tick(HEAVY_CONTACT + 0.01, 4.0, 1.0), Some(Cue::Heavy(62)));
        assert_eq!(d.target_hp, before - 62);
        assert_eq!(d.archer_mark_left, 0.0);
    }
    #[test]
    fn invalid_classes_cannot_select_snare() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Mage,
        ] {
            assert_eq!(
                Duel::new(false)
                    .with_class(class)
                    .with_technique(Technique::SnareStar)
                    .technique,
                Technique::None
            );
        }
        assert_eq!(Technique::from_query("snare-star"), Technique::SnareStar);
    }
    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn committed_ground_contact_checkpoint_roundtrip_and_forged_contact_reject() {
        let base = archer(Weapon::Crossbow, Gear::Standard);
        let mut d = base.clone();
        begin(&mut d);
        d.tick(0.30, 5., 1.);
        let raw = serde_json::to_string(&d.checkpoint_copy()).unwrap();
        let mut restored: Duel = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_checkpoint(&base));
        d.player_spell_distance = 1.0;
        restored.player_spell_distance = 1.0;
        assert_eq!(d.tick(0.31, 5., 1.), restored.tick(0.31, 5., 1.));
        assert_eq!(
            serde_json::to_string(&d.checkpoint_copy()).unwrap(),
            serde_json::to_string(&restored.checkpoint_copy()).unwrap()
        );
        let hp = restored.target_hp;
        let mut resumed: Duel =
            serde_json::from_str(&serde_json::to_string(&restored.checkpoint_copy()).unwrap())
                .unwrap();
        assert!(resumed.validates_checkpoint(&base));
        resumed.player_spell_distance = 0.;
        resumed.tick(0.10, 5., 1.);
        assert_eq!(hp, resumed.target_hp);
        let mut forged = restored;
        forged.player.contact_done = false;
        assert!(!forged.validates_checkpoint(&base));
        assert!(!d.validates_checkpoint(&base.clone().with_technique(Technique::None)));
    }
}
