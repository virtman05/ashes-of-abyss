//! Two-enemy migration core, not a shipped arena. No second player/Duel is
//! created. The one standard fighter uses the existing input, contact and
//! cooldown clock; separate enemy records own only their own geometry/HP/AI.
//! This feature stays out of normal builds and is not connected to rewards,
//! the map, equipment, talents or campaign saves. Versioned core snapshots
//! support all four standard training classes; no production persistence.
#![cfg_attr(not(test), allow(dead_code))]
use super::*;
#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
#[path = "group_descriptor.rs"]
mod group_descriptor;
#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
pub(crate) use group_descriptor::{FrozenDuelBridge, FrozenGroupBridge};

const VERSION: u8 = 4;
const ARMORED_VERSION: u8 = 5;
const CYCLE_VERSION: u8 = 6;
const SHIELD_GUARD_TIME: f32 = 1.60;
const SHIELD_OPEN_TIME: f32 = 0.60;
const PARRY_RECOVERY: f32 = 1.15;
const MAX_FLIGHTS: usize = 8;
const HANDOFF_GRACE: f32 = 0.60;
const BODY_SEPARATION: f32 = 1.05;
const STAGGER_TIME: f32 = 0.38;
const PLAYER_GAP: f32 = 0.88;

type Point = [f32; 2];

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: Point, scale: f32) -> Point {
    [a[0] * scale, a[1] * scale]
}
fn length(a: Point) -> f32 {
    a[0].hypot(a[1])
}
fn unit(a: Point) -> Point {
    let len = length(a);
    if len > 0.0001 && len.is_finite() {
        mul(a, 1.0 / len)
    } else {
        [0.0, 0.0]
    }
}
fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn point_valid(p: Point) -> bool {
    (-ARENA_HALF_WIDTH..=ARENA_HALF_WIDTH).contains(&p[0])
        && (ARENA_Z_MIN..=ARENA_Z_MAX).contains(&p[1])
}
fn unit_valid(p: Point) -> bool {
    (0.999..=1.001).contains(&length(p))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum EnemyKind {
    Guard,
    Sweeper,
    /// Separate armored development body; no public constructor selects it.
    ShieldBearer,
}
impl EnemyKind {
    pub fn max_hp(self) -> u16 {
        match self {
            Self::Guard => 96,
            Self::Sweeper => 112,
            Self::ShieldBearer => 124,
        }
    }
    // Guard is a narrower, parryable thrust. Sweeper is an actual radial
    // attack with a longer tell, and cannot be sword-parried.
    pub fn warning(self) -> f32 {
        match self {
            Self::Guard | Self::ShieldBearer => 0.62,
            Self::Sweeper => ENEMY_AREA_CONTACT,
        }
    }
    pub fn recovery(self) -> f32 {
        match self {
            Self::Guard | Self::ShieldBearer => 0.82,
            Self::Sweeper => 1.05,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::Guard | Self::ShieldBearer => 1.92,
            Self::Sweeper => ENEMY_AREA_RADIUS,
        }
    }
    pub fn base_damage(self) -> u8 {
        match self {
            Self::Guard | Self::ShieldBearer => 18,
            Self::Sweeper => 14,
        }
    }
    fn is_thrust(self) -> bool {
        matches!(self, Self::Guard | Self::ShieldBearer)
    }
    pub fn hits(self, origin: Point, heading: Point, player: Point) -> bool {
        let d = sub(player, origin);
        length(d) <= self.radius() && (self == Self::Sweeper || dot(heading, unit(d)) >= 0.35)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum EnemyPose {
    Approach,
    Windup,
    Recovery,
    Stagger,
    Down,
}

/// Independent defense pose. Holding/open bodies do not approach or
/// claim an attack token; their heading remains the actual locked heading.
/// Only the explicitly gated armored renderer receives ShieldBearer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub enum ShieldStance {
    #[default]
    Absent,
    Neutral,
    Guard(f32),
    Open(f32),
}
impl ShieldStance {
    #[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
    fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
    fn is_active(self) -> bool {
        matches!(self, Self::Guard(_) | Self::Open(_))
    }

    fn tick(&mut self, dt: f32) {
        match self {
            Self::Absent | Self::Neutral => {}
            Self::Guard(left) | Self::Open(left) => {
                *left = (*left - dt).max(0.0);
                if *left == 0.0 {
                    *self = Self::Neutral;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GuardContact {
    Hit,
    Block,
    Break,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: u16,
    pub position: Point,
    /// Locks when a windup begins. The warning renderer must use this value,
    /// never realign an already committed strike to the player.
    pub heading: Point,
    pub pose: EnemyPose,
    pub elapsed: f32,
    recovery_for: f32,
    pub recovery_contacted: bool,
    marks: TargetMarks,
    rune: RuneTargetState,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "ShieldStance::is_absent")
    )]
    shield: ShieldStance,
}
impl Enemy {
    fn new(kind: EnemyKind, position: Point) -> Self {
        Self {
            kind,
            hp: kind.max_hp(),
            position,
            heading: [0.0, 1.0],
            pose: EnemyPose::Approach,
            elapsed: 0.0,
            recovery_for: 0.0,
            recovery_contacted: false,
            marks: TargetMarks::default(),
            rune: RuneTargetState::default(),
            shield: if kind == EnemyKind::ShieldBearer {
                ShieldStance::Neutral
            } else {
                ShieldStance::Absent
            },
        }
    }
    fn enter(&mut self, pose: EnemyPose) {
        self.pose = pose;
        self.elapsed = 0.0;
        self.recovery_contacted = false;
        if pose == EnemyPose::Down {
            self.marks = TargetMarks::default();
            self.rune = RuneTargetState::default();
            self.shield = if self.kind == EnemyKind::ShieldBearer {
                ShieldStance::Neutral
            } else {
                ShieldStance::Absent
            };
        }
    }
    fn recover(&mut self, duration: f32, contacted: bool) {
        self.enter(EnemyPose::Recovery);
        self.recovery_for = duration;
        self.recovery_contacted = contacted;
    }
    pub fn recovery_for(self) -> f32 {
        self.recovery_for
    }
    pub fn shield_stance(self) -> ShieldStance {
        self.shield
    }

    fn start_shield_guard(&mut self, player: Point) {
        assert_eq!(self.kind, EnemyKind::ShieldBearer);
        assert!(self.alive());
        self.enter(EnemyPose::Approach);
        let direction = unit(sub(player, self.position));
        if direction != [0., 0.] {
            self.heading = direction;
        }
        self.shield = ShieldStance::Guard(SHIELD_GUARD_TIME);
    }

    fn break_shield_guard(&mut self) {
        if self.alive() && matches!(self.shield, ShieldStance::Guard(_)) {
            self.enter(EnemyPose::Approach);
            self.shield = ShieldStance::Open(SHIELD_OPEN_TIME);
        }
    }

    fn open_for_contact(self) -> bool {
        matches!(self.shield, ShieldStance::Open(_))
            || self.pose == EnemyPose::Recovery && !self.recovery_contacted
    }

    // Normal Oath recognizes Open/Countered, not ordinary recovery or
    // generic hit stagger. The existing distinct 1.15s sword-parry recovery
    // is the Countered analogue; an interrupted ordinary windup is not.
    fn oath_open(self) -> bool {
        matches!(self.shield, ShieldStance::Open(_))
            || self.kind.is_thrust()
                && self.pose == EnemyPose::Recovery
                && !self.recovery_contacted
                && self.recovery_for == PARRY_RECOVERY
    }

    fn armor_context(self, class: FighterClass) -> TargetArmorContext {
        match self.kind {
            // Existing ordinary bodies never acquire this armor profile.
            EnemyKind::Guard | EnemyKind::Sweeper => TargetArmorContext::ordinary(),
            EnemyKind::ShieldBearer => TargetArmorContext {
                armored: true,
                open_percent: self.open_for_contact().then_some(
                    if class == FighterClass::Barbarian {
                        110
                    } else {
                        125
                    },
                ),
                guard_or_cast: matches!(self.shield, ShieldStance::Guard(_)),
            },
        }
    }

    pub fn alive(self) -> bool {
        self.hp > 0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct EnemyContact {
    pub index: usize,
    pub cue: Cue,
}

#[derive(Default, Debug)]
pub struct FrameEvents {
    /// Actual damage, capped at remaining HP, independently for each enemy.
    pub hits: [u16; 2],
    /// Damage from victim-local timed effects, included in hits above.
    pub periodic_hits: [u16; 2],
    pub player_contact: Option<PlayerContact>,
    pub incoming: Option<EnemyContact>,
    pub warning: Option<usize>,
    pub release: Option<(u64, Shot)>,
    pub impacts: Vec<(u64, usize, u16)>,
    pub missed_waves: u8,
    /// Actual geometric shield contacts, not misses or confirmed damage.
    pub shield_blocks: [u8; 2],
    pub shield_breaks: [u8; 2],
    pub blocked_waves: Vec<(u64, usize)>,
    pub release_missing: bool,
    /// Real timed Mage E contact center, even on a whiff.
    pub spell_impact: Option<(Point, f32)>,
    pub spell_hits: [u16; 2],
    /// Timed F pulse bits, including misses; damage is capped per live victim.
    pub ultimate_pulses: u8,
    pub ultimate_hits: [u16; 2],
}

/// One rendered arrow. Siblings in a wave share a single damage budget.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct ArrowFlight {
    pub index: u8,
    pub position: Point,
    pub heading: Point,
    pub remaining: f32,
}
/// Immutable geometry selected by the real production action at release.
/// Legacy standard 1/3-arrow patterns omit the field. A Mirror E retains
/// its five-angle pattern after spending its charge; a linked talent X keeps
/// its three-angle backstep release even after returning to ordinary actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
enum WavePattern {
    #[default]
    Standard,
    WideVolley,
    BackstepNormal,
    BackstepVolley,
}
impl WavePattern {
    fn from_action(action: Action, shot: Shot, player: &Duel) -> Self {
        match (action.arrow_fan, shot) {
            (5, Shot::Volley)
                if player.gear != Gear::Mirror && action.linked && player.talents.has(3) =>
            {
                Self::BackstepVolley
            }
            (5, Shot::Volley) => Self::WideVolley,
            (3, Shot::Normal) => Self::BackstepNormal,
            _ => Self::Standard,
        }
    }
    #[cfg(any(target_arch = "wasm32", feature = "checkpoint-codec"))]
    fn is_standard(&self) -> bool {
        *self == Self::Standard
    }
    fn angles(self, shot: Shot) -> &'static [f32] {
        let mut action = Action::new(Move::Shoot(shot));
        action.arrow_fan = match self {
            Self::Standard => 0,
            Self::WideVolley | Self::BackstepVolley => 5,
            Self::BackstepNormal => 3,
        };
        action.projectile_angles(shot)
    }
    #[cfg(any(target_arch = "wasm32", test))]
    fn supported(self, shot: Shot, linked: bool, expected: &Duel) -> bool {
        match self {
            Self::Standard => true,
            Self::WideVolley => {
                expected.class == FighterClass::Archer
                    && shot == Shot::Volley
                    && expected.gear == Gear::Mirror
            }
            // The production Action sets arrow_fan=3 only when X commits
            // from Backstep with talent 2. At release this immutable type
            // is captured along with linked; never infer it from siblings.
            Self::BackstepNormal => {
                expected.class == FighterClass::Archer
                    && shot == Shot::Normal
                    && linked
                    && expected.talents.has(2)
            }
            // Mirror and BackstepVolley have equal angles but different
            // actual action-commit provenance. Combined builds preserve
            // which source won at commit even after the leading charge is spent.
            Self::BackstepVolley => {
                expected.class == FighterClass::Archer
                    && shot == Shot::Volley
                    && linked
                    && expected.talents.has(3)
            }
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct ArrowWave {
    pub id: u64,
    pub origin: Point,
    pub release_height: f32,
    pub direction: Point,
    pub shot: Shot,
    pub linked: bool,
    pub followup: bool,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "WavePattern::is_standard")
    )]
    pattern: WavePattern,
    pub arrows: Vec<ArrowFlight>,
}

fn rotate_heading(dir: Point, angle: f32) -> Point {
    let (sin, cos) = angle.sin_cos();
    [dir[0] * cos + dir[1] * sin, dir[1] * cos - dir[0] * sin]
}
/// Exact earliest entry along a swept segment that has already intersected the
/// shared production circle predicate. The start-inside case is zero.
fn entry_distance(from: Point, to: Point, center: Point, radius: f32) -> Option<f32> {
    if !arrow_intersects(from, to, center, radius) {
        return None;
    }
    let d = sub(center, from);
    if length(d) <= radius {
        return Some(0.);
    }
    let heading = unit(sub(to, from));
    let along = dot(d, heading);
    let cross_sq = (dot(d, d) - along * along).max(0.);
    Some((along - (radius * radius - cross_sq).max(0.).sqrt()).max(0.))
}
/// Independent group scaling, never stored in the inert Duel target. Ordinary
/// encounters use the normal NG increments (+12 HP, +2 damage per cycle) on
/// each actual enemy body. Chapter, elite, boss phase and speed are unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
struct GroupCycle(u8);
impl GroupCycle {
    fn new(cycle: u8) -> Option<Self> {
        (cycle <= MAX_NG).then_some(Self(cycle))
    }
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
    fn max_hp(self, kind: EnemyKind) -> u16 {
        kind.max_hp() + 12 * u16::from(self.0)
    }
    fn damage(self, kind: EnemyKind) -> u8 {
        kind.base_damage() + 2 * self.0
    }
}

/// Training-only, pure simulation. The Duel subobject is the existing player
/// engine adapter, never ticked as an autonomous duel. Its legacy target
/// remains an inert compatibility sentinel (not one of these two enemies).
/// Future migration should split the PlayerCombat state structurally from Duel
/// before enabling gear/runes/projectiles or attaching the renderer.
#[derive(Clone)]
#[cfg_attr(
    any(target_arch = "wasm32", feature = "checkpoint-codec"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct GroupTraining {
    version: u8,
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "GroupCycle::is_zero")
    )]
    cycle: GroupCycle,
    player: Duel,
    facing: Point,
    enemies: [Enemy; 2],
    active: Option<usize>,
    next_attacker: usize,
    grace: f32,
    // A live wave owns one remaining contact budget; it is removed entirely on
    // impact or expiry. next_wave is the monotonic high-water mark, not a cursor.
    flights: Vec<ArrowWave>,
    next_wave: u64,
    cast_center: Option<Point>,
    // Only the combined Mirror+talent profile can be ambiguous: its active
    // five-arrow E stores the source chosen at actual action commitment.
    // Old profiles and every standard/legacy snapshot omit this field.
    #[cfg_attr(
        any(target_arch = "wasm32", feature = "checkpoint-codec"),
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    combined_volley: Option<WavePattern>,
}
/// Trusted cycle-zero, ordinary pair, standard equipment entry. Only the
/// selected class and exact positive entry HP vary. No query parsing, arbitrary
/// gear, shield profile, NG, ultimate or campaign route is enabled by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandardGroupEntry {
    class: FighterClass,
    start_hp: u8,
}

impl StandardGroupEntry {
    pub fn new(class: FighterClass, start_hp: u8) -> Option<Self> {
        let entry = Self { class, start_hp };
        entry.player().map(|_| entry)
    }

    fn player(self) -> Option<Duel> {
        let player = Duel::configured(
            PlayerLoadout::standard(self.class, self.start_hp),
            EncounterConfig::default(),
        );
        // Unlike the normal query adapter, a trusted entry is never quietly
        // clamped or healed. Reject an incompatible persisted HP.
        (self.start_hp > 0 && player.start_hp == self.start_hp).then_some(player)
    }
}

/// Trusted ordinary pair for fixed DEV entries. A nonzero cycle can only
/// be constructed via the fixed full-health NG+2 profile outside native tests.
/// No arbitrary loadout, armored cycle, F or campaign admission.
#[derive(Clone, Copy)]
pub struct ScaledGroupEntry {
    entry: StandardGroupEntry,
    cycle: GroupCycle,
}
impl ScaledGroupEntry {
    pub fn from_standard(entry: StandardGroupEntry) -> Self {
        Self {
            entry,
            cycle: GroupCycle::default(),
        }
    }
    pub fn entry_hp(self) -> u8 {
        self.entry.start_hp
    }
    pub fn ng2_full(class: FighterClass) -> Option<Self> {
        let max = GroupTraining::base_player().with_class(class).max_hp();
        Some(Self {
            entry: StandardGroupEntry::new(class, max)?,
            cycle: GroupCycle(2),
        })
    }
    #[cfg(test)]
    fn new(class: FighterClass, start_hp: u8, cycle: u8) -> Option<Self> {
        Some(Self {
            entry: StandardGroupEntry::new(class, start_hp)?,
            cycle: GroupCycle::new(cycle)?,
        })
    }
}

/// New envelope family for an eventual ordinary campaign visit. The nested
/// physical state retains its V4/V6 codec, and never enables a legacy packet
/// as a campaign packet. No route parser or storage/reward authority lives here.
#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
const CONFIGURED_CAMPAIGN_VERSION: u8 = 7;

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfiguredCampaignPacket {
    kind: String,
    version: u8,
    visit: String,
    lease: String,
    // Fixed historical V7 packets omit this field and remain byte-identical.
    // Generalized frozen descriptor packets require its exact full value,
    // including route version and ordered cards/path, not just physical mask.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "non_null_frozen_entry"
    )]
    entry: Option<serde_json::Value>,
    state: GroupTraining,
}

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
fn non_null_frozen_entry<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    let value = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
    if !value.is_object() {
        return Err(serde::de::Error::custom("frozen entry must be an object"));
    }
    Ok(Some(value))
}

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
fn valid_campaign_token(token: &str) -> bool {
    token.len() == 32
        && token
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// This summary comes only from a successfully decoded, complete V7 packet.
/// A parent adapter must attach its original validated frozen descriptor
/// (including route/path/order), not reconstruct it from this physical state.
#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfiguredCampaignSummary {
    pub kind: &'static str,
    pub version: u8,
    pub visit: String,
    pub lease: String,
    pub player_hp: u8,
    pub ultimate_used: bool,
    pub enemies: [ConfiguredCampaignEnemy; 2],
}

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
#[derive(Debug, PartialEq, serde::Serialize)]
pub(crate) struct ConfiguredCampaignEnemy {
    pub id: u8,
    pub kind: EnemyKind,
    pub hp: u16,
    pub pose: EnemyPose,
}

/// Fixed V7 test profile only: wounded Mage (85-19 HP), ordinary pair,
/// standard weapon/armor/kit/cards/rune, one actual F available. No caller
/// supplied build, HP/NG or charge. This is not a map route.
#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
pub(crate) struct FixedV7MageBridge;

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
#[derive(serde::Serialize)]
struct FixedV7Rebound {
    raw: String,
    summary: ConfiguredCampaignSummary,
}

#[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
impl FixedV7MageBridge {
    pub(crate) fn entry() -> ConfiguredGroupEntry {
        let mut loadout = PlayerLoadout::standard(FighterClass::Mage, 66);
        loadout.ultimate_available = true;
        ConfiguredGroupEntry::new(loadout, 0).expect("fixed wounded Mage V7 DEV profile")
    }
    pub(crate) fn fresh() -> GroupTraining {
        GroupTraining::from_configured_entry(&Self::entry())
    }
    pub(crate) fn encode(group: &GroupTraining, visit: &str, lease: &str) -> Option<String> {
        group.encode_campaign_checkpoint_v7(&Self::entry(), visit, lease)
    }
    pub(crate) fn decode(
        raw: &str,
        visit: &str,
        lease: &str,
    ) -> Option<(GroupTraining, ConfiguredCampaignSummary)> {
        GroupTraining::decode_campaign_checkpoint_v7(raw, &Self::entry(), visit, lease)
    }
    pub(crate) fn validate_json(raw: &str, visit: &str, lease: &str) -> Option<String> {
        let (_, summary) = Self::decode(raw, visit, lease)?;
        serde_json::to_string(&summary).ok()
    }
    /// Pure rebind: verify OLD packet against old lease, then re-encode
    /// unchanged physical state for proposed new lease. No owner/storage writes;
    /// parent must compare exact old raw and commit under its lock.
    pub(crate) fn rebind_json(raw: &str, visit: &str, old: &str, new: &str) -> Option<String> {
        if old == new {
            return None;
        }
        let (group, _) = Self::decode(raw, visit, old)?;
        let raw = Self::encode(&group, visit, new)?;
        let (_, summary) = Self::decode(&raw, visit, new)?;
        serde_json::to_string(&FixedV7Rebound { raw, summary }).ok()
    }
}

/// Internal ordinary-pair admission for a fully specified, already authorized
/// normal loadout. This is not a request parser or campaign/renderer gate.
/// Keep the initialized expected player private; every restore compares all
/// immutable normal fields against it, not data inferred from a checkpoint.
#[derive(Clone)]
pub(crate) struct ConfiguredGroupEntry {
    expected: Duel,
    cycle: GroupCycle,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfiguredGroupError {
    InvalidCycle,
    InvalidEntryHp,
    InvalidForgeRank,
    InvalidCards,
    InvalidTalents,
    IncompatibleLoadout,
}
impl ConfiguredGroupEntry {
    /// One exact visual-test loadout: full standard Eirin with Longbow,
    /// no arbitrary query equipment, NG, F, or campaign reward.
    pub(crate) fn longbow_dev() -> Self {
        let mut loadout = PlayerLoadout::standard(
            FighterClass::Archer,
            GroupTraining::base_player()
                .with_class(FighterClass::Archer)
                .max_hp(),
        );
        loadout.weapon = Weapon::Longbow;
        Self::new(loadout, 0).expect("fixed Longbow DEV loadout")
    }
    /// One exact visual-test Maul loadout. No arbitrary query equipment,
    /// saved training slot, ultimate, or campaign reward.
    pub(crate) fn maul_dev() -> Self {
        let mut loadout = PlayerLoadout::standard(
            FighterClass::Barbarian,
            GroupTraining::base_player()
                .with_class(FighterClass::Barbarian)
                .max_hp(),
        );
        loadout.weapon = Weapon::Maul;
        Self::new(loadout, 0).expect("fixed Maul DEV loadout")
    }
    pub(crate) fn new(loadout: PlayerLoadout, cycle: u8) -> Result<Self, ConfiguredGroupError> {
        use self::ConfiguredGroupError::*;
        let cycle = GroupCycle::new(cycle).ok_or(InvalidCycle)?;
        // New fantasy archer kits have real normal-duel patterns but not
        // yet the typed multi-target wave codec/renderer. Do not silently
        // substitute a bow or trust an unsupported group checkpoint.
        if loadout.q_skill != QSkill::Dash
            || matches!(loadout.weapon, Weapon::Crossbow | Weapon::ArcanePistol)
            || matches!(
                loadout.technique,
                Technique::LunarCleave
                    | Technique::ForwardFracture
                    | Technique::VoidNova
                    | Technique::SnareStar
            )
        {
            return Err(IncompatibleLoadout);
        }
        let rank = |value: &str| {
            value
                .parse::<u8>()
                .ok()
                .filter(|&v| v <= 3)
                .ok_or(InvalidForgeRank)
        };
        let forge_weapon = rank(&loadout.forge_weapon)?;
        let forge_armor = rank(&loadout.forge_armor)?;
        let start_hp = loadout
            .start_hp
            .parse::<u8>()
            .ok()
            .filter(|&hp| hp > 0)
            .ok_or(InvalidEntryHp)?;
        if loadout.cards.0 & !0b11_1111 != 0 || loadout.cards.count() > 3 {
            return Err(InvalidCards);
        }
        if Talents::from_query(&loadout.talents.0.to_string()) != loadout.talents {
            return Err(InvalidTalents);
        }
        let (class, gear, technique, weapon, armor, kit, cards, boss_relic, rune, talents, f) = (
            loadout.class,
            loadout.gear,
            loadout.technique,
            loadout.weapon,
            loadout.armor,
            loadout.kit,
            loadout.cards,
            loadout.boss_relic,
            loadout.rune,
            loadout.talents,
            loadout.ultimate_available,
        );
        // Use the real normal initialization order but never put group NG,
        // armor profile or boss flags into the compatibility sentinel Duel.
        let expected = Duel::configured(loadout, EncounterConfig::default());
        if expected.start_hp != start_hp || expected.player_hp != start_hp {
            return Err(InvalidEntryHp);
        }
        if expected.class != class
            || expected.gear != gear
            || expected.technique != technique
            || expected.weapon != weapon
            || expected.armor != armor
            || expected.kit != kit
            || expected.cards != cards
            || expected.boss_relic != boss_relic
            || expected.rune != rune
            || expected.talents != talents
            || expected.forge_weapon != forge_weapon
            || expected.forge_armor != forge_armor
            || expected.ultimate_available != f
        {
            return Err(IncompatibleLoadout);
        }
        // Class-compatible alternate weapons now keep the same core action,
        // draw/range/damage/radius values as the normal Duel. This internal
        // entry is not a renderer gate: actual alternate weapon rigs/sockets
        // must be separately admitted, never shown as a default weapon.
        Ok(Self { expected, cycle })
    }
}

/// Trusted development choices, not arbitrary campaign equipment. Keeping
/// this list typed prevents an unvalidated Oath/boss relic/target stance,
/// technique, class weapon, talent fan or NG stat from entering silently.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
enum CuratedGroupBuild {
    Amber(FighterClass),
    ExecutionFocusSamurai,
    ExecutionFocusBarbarian,
    CrimsonSamurai,
    OathSamurai,
    OathArcher,
    OathMage,
    CrownSamurai,
    EclipseSamurai,
    EclipseArcher,
    MirrorArcher,
    BackstepArcher,
    BackstepVolleyArcher,
    MirrorBackstepArcher,
    ArcherElemental(Rune),
}

#[cfg(test)]
impl CuratedGroupBuild {
    fn player(self, start_hp: Option<u8>) -> Option<Duel> {
        let (class, gear, cards, forge, rune) = match self {
            Self::Amber(class) => (class, Gear::Amber, Cards::default(), "0", Rune::None),
            Self::ExecutionFocusSamurai | Self::CrimsonSamurai => (
                FighterClass::Samurai,
                Gear::Execution,
                Cards::from_query("focus,echo,aftershock"),
                "2",
                Rune::None,
            ),
            Self::CrownSamurai | Self::EclipseSamurai => (
                FighterClass::Samurai,
                Gear::Fang,
                Cards::default(),
                "0",
                Rune::None,
            ),
            Self::BackstepVolleyArcher => (
                FighterClass::Archer,
                Gear::Standard,
                Cards::from_query("echo"),
                "2",
                Rune::None,
            ),
            Self::BackstepArcher => (
                FighterClass::Archer,
                Gear::Standard,
                Cards::from_query("focus"),
                "2",
                Rune::None,
            ),
            Self::MirrorArcher | Self::MirrorBackstepArcher => (
                FighterClass::Archer,
                Gear::Mirror,
                Cards::from_query("echo"),
                "2",
                Rune::None,
            ),
            Self::EclipseArcher => (
                FighterClass::Archer,
                Gear::Standard,
                Cards::default(),
                "0",
                Rune::None,
            ),
            Self::OathSamurai | Self::OathArcher | Self::OathMage => (
                match self {
                    Self::OathSamurai => FighterClass::Samurai,
                    Self::OathArcher => FighterClass::Archer,
                    _ => FighterClass::Mage,
                },
                Gear::Oath,
                Cards::from_query("focus,echo,aftershock"),
                "2",
                Rune::None,
            ),
            Self::ExecutionFocusBarbarian => (
                FighterClass::Barbarian,
                Gear::Execution,
                Cards::from_query("focus,echo,aftershock"),
                "2",
                Rune::None,
            ),
            Self::ArcherElemental(rune) if rune != Rune::None => (
                FighterClass::Archer,
                Gear::Standard,
                Cards::default(),
                "0",
                rune,
            ),
            Self::ArcherElemental(_) => return None,
        };
        let weapon = match class {
            FighterClass::Samurai => Weapon::Katana,
            FighterClass::Barbarian => Weapon::Axe,
            FighterClass::Archer => Weapon::Recurve,
            FighterClass::Mage => Weapon::RuneStaff,
        };
        let player = Duel::configured(
            PlayerLoadout {
                class,
                gear,
                technique: if matches!(self, Self::CrimsonSamurai) {
                    Technique::CrimsonMark
                } else {
                    Technique::None
                },
                q_skill: QSkill::Dash,
                weapon,
                armor: Armor::Ronin,
                kit: Kit::default(),
                cards,
                boss_relic: match self {
                    Self::CrownSamurai => BossRelic::Crown,
                    Self::EclipseSamurai | Self::EclipseArcher => BossRelic::Eclipse,
                    _ => BossRelic::None,
                },
                rune,
                talents: match self {
                    Self::BackstepArcher => Talents::from_query("4"),
                    Self::BackstepVolleyArcher | Self::MirrorBackstepArcher => {
                        Talents::from_query("12")
                    }
                    _ => Talents::default(),
                },
                forge_weapon: forge.into(),
                forge_armor: "0".into(),
                start_hp: start_hp.map(|hp| hp.to_string()).unwrap_or_default(),
                ultimate_available: false,
            },
            EncounterConfig::default(),
        );
        // Public normal factory clamps arbitrary query values; this trusted
        // typed group constructor instead rejects invalid entry HP.
        if start_hp.is_some_and(|hp| hp == 0 || hp != player.start_hp) {
            return None;
        }
        Some(player)
    }
}

/// Native-only explicit armored F fixture, never selected by a renderer or
/// saved campaign profile. Other class F geometry and Samurai piercing talent
/// are tested against the actual ShieldBearer without setting boss/mini flags.
#[cfg(test)]
#[derive(Clone, Copy)]
enum ArmoredUltimateBuild {
    Standard(FighterClass),
    SamuraiPierce,
}
#[cfg(test)]
impl ArmoredUltimateBuild {
    fn player(self) -> Duel {
        let class = match self {
            Self::Standard(class) => class,
            Self::SamuraiPierce => FighterClass::Samurai,
        };
        let mut p = GroupTraining::base_player()
            .with_class(class)
            .with_ultimate_available(true);
        if matches!(self, Self::SamuraiPierce) {
            p = p.with_talents(Talents::from_query("12288"));
        }
        p
    }
    fn group(self) -> GroupTraining {
        let mut g = GroupTraining::armored_dev_core();
        let mut p = self.player();
        p.player_location = g.player.player_location;
        g.player = p;
        g
    }
    fn validates(self, g: &GroupTraining) -> bool {
        g.validates_snapshot_against_kinds(
            &self.player(),
            [EnemyKind::ShieldBearer, EnemyKind::Sweeper],
        )
    }
}

impl Default for GroupTraining {
    fn default() -> Self {
        Self::new()
    }
}
impl GroupTraining {
    fn base_player() -> Duel {
        Duel::equipped(false, Gear::Standard).with_ultimate_available(false)
    }

    #[cfg(test)]
    fn curated(build: CuratedGroupBuild, start_hp: Option<u8>) -> Option<Self> {
        let mut player = build.player(start_hp)?;
        let mut group = Self::new_class(player.class);
        player.player_location = group.player.player_location;
        group.player = player;
        Some(group)
    }

    #[cfg(test)]
    fn validates_curated_snapshot(&self, build: CuratedGroupBuild, start_hp: Option<u8>) -> bool {
        build
            .player(start_hp)
            .is_some_and(|expected| self.validates_snapshot_against(&expected))
    }

    #[cfg(test)]
    fn armored_curated(build: CuratedGroupBuild, start_hp: Option<u8>) -> Option<Self> {
        let mut group = Self::curated(build, start_hp)?;
        let mut shield = Enemy::new(EnemyKind::ShieldBearer, group.enemies[0].position);
        shield.start_shield_guard(group.player.player_location);
        group.enemies[0] = shield;
        group.version = ARMORED_VERSION;
        Some(group)
    }

    #[cfg(test)]
    fn validates_armored_snapshot(&self, build: CuratedGroupBuild, start_hp: Option<u8>) -> bool {
        build.player(start_hp).is_some_and(|expected| {
            self.validates_snapshot_against_kinds(
                &expected,
                [EnemyKind::ShieldBearer, EnemyKind::Sweeper],
            )
        })
    }

    /// One exact class and standard loadout only, no campaign/ultimate/save.
    pub fn armored_dev_core() -> Self {
        let mut group = Self::new();
        let mut shield = Enemy::new(EnemyKind::ShieldBearer, group.enemies[0].position);
        shield.start_shield_guard(group.player.player_location);
        group.enemies[0] = shield;
        group.version = ARMORED_VERSION;
        group
    }

    /// Same actual base pair and one configured player, potentially wounded.
    /// No public renderer calls this yet; the legacy DEV training is unchanged.
    pub fn from_standard_entry(entry: StandardGroupEntry) -> Option<Self> {
        let mut player = entry.player()?;
        let mut group = Self::new_class(entry.class);
        player.player_location = group.player.player_location;
        group.player = player;
        Some(group)
    }

    pub fn from_scaled_entry(entry: ScaledGroupEntry) -> Option<Self> {
        Some(Self::from_standard_entry(entry.entry)?.with_entry_cycle(entry.cycle))
    }

    fn with_entry_cycle(mut self, cycle: GroupCycle) -> Self {
        self.cycle = cycle;
        if !cycle.is_zero() {
            self.version = CYCLE_VERSION;
        }
        for enemy in &mut self.enemies {
            enemy.hp = cycle.max_hp(enemy.kind);
        }
        self
    }

    /// Construct exactly the validated configured ordinary player. No public
    /// query/scene/map currently calls this internal admission primitive.
    pub(crate) fn from_configured_entry(entry: &ConfiguredGroupEntry) -> Self {
        let mut group = Self::new_class(entry.expected.class);
        let location = group.player.player_location;
        group.player = entry.expected.clone();
        group.player.player_location = location;
        group.with_entry_cycle(entry.cycle)
    }

    pub fn new() -> Self {
        Self::with_class(FighterClass::Samurai).unwrap()
    }

    pub fn with_class(class: FighterClass) -> Option<Self> {
        if !matches!(class, FighterClass::Samurai | FighterClass::Barbarian) {
            return None;
        }
        Some(Self::new_class(class))
    }

    /// Standard Archer: gated renderer uses this; no save entry.
    pub fn archer_core() -> Self {
        Self::new_class(FighterClass::Archer)
    }

    /// Mage simulation development only. No renderer or save entry.
    pub fn mage_core() -> Self {
        Self::new_class(FighterClass::Mage)
    }

    fn new_class(class: FighterClass) -> Self {
        let mut player = Self::base_player().with_class(class);
        player.player_location = [0.0, 3.8];
        Self {
            version: VERSION,
            cycle: GroupCycle::default(),
            player,
            facing: [0., -1.],
            enemies: [
                Enemy::new(EnemyKind::Guard, [-1.2, -0.5]),
                Enemy::new(EnemyKind::Sweeper, [1.2, -1.0]),
            ],
            active: None,
            next_attacker: 0,
            grace: 0.45,
            flights: Vec::new(),
            next_wave: 0,
            cast_center: None,
            combined_volley: None,
        }
    }

    #[cfg(test)]
    fn with_test_rune(mut self, rune: Rune) -> Self {
        self.player.rune = rune;
        self
    }

    /// Limited dev fixture, never a production entry. No Oath/gear stance,
    /// boss relic, arbitrary technique or general loadout activation here.
    #[cfg(test)]
    fn with_test_offense(mut self, gear: Gear, cards: Cards, forge: u8, crit: Talents) -> Self {
        assert!(forge <= 3);
        assert!(matches!(
            gear,
            Gear::Standard | Gear::Execution | Gear::Mirror | Gear::Bastion
        ));
        assert!(gear != Gear::Mirror || self.player.class != FighterClass::Archer);
        assert_eq!(
            cards.0 & !(Cards::FOCUS | Cards::AFTERSHOCK | Cards::ECHO),
            0
        );
        assert_eq!(crit.0 & !((1 << 10) | (1 << 11)), 0);
        let mut player = Duel::equipped(false, gear)
            .with_class(self.player.class)
            .with_ultimate_available(false)
            .with_cards(cards)
            .with_forge(&forge.to_string(), "0")
            .with_talents(crit)
            .with_rune(self.player.rune);
        player.player_location = self.player.player_location;
        self.player = player;
        self
    }

    #[cfg(any(test, feature = "group-core"))]
    pub fn with_test_ultimate(mut self) -> Self {
        self.player.ultimate_available = true;
        self
    }

    /// Dev-only commitment using the existing one-charge player action.
    /// Only the explicit gated DEV scene may call this; normal group has no charge.
    #[cfg(any(test, feature = "group-core"))]
    pub fn activate_test_ultimate(&mut self) -> bool {
        if self.won() || self.lost() {
            return false;
        }
        let p = self.player.player_location;
        let Some(target) = self
            .enemies
            .iter()
            .filter(|e| e.alive())
            .min_by(|a, b| length(sub(a.position, p)).total_cmp(&length(sub(b.position, p))))
            .map(|e| e.position)
        else {
            return false;
        };
        let delta = sub(target, p);
        let direction = unit(delta);
        let center = add(p, mul(direction, length(delta).min(7.5)));
        if !self.player.activate_ultimate(center) {
            return false;
        }
        if direction != [0., 0.] {
            self.facing = direction;
        }
        true
    }

    pub fn player(&self) -> &Duel {
        &self.player
    }
    pub fn flights(&self) -> &[ArrowWave] {
        &self.flights
    }
    /// Locked E center only while the Mage cast is active.
    pub fn spell_center(&self) -> Option<Point> {
        (self.player.class == FighterClass::Mage && self.player.player.pose == Move::Heavy)
            .then_some(self.cast_center)
            .flatten()
    }
    pub fn enemy_max_hp(&self, index: usize) -> u16 {
        self.cycle.max_hp(self.enemies[index].kind)
    }
    pub fn enemies(&self) -> &[Enemy; 2] {
        &self.enemies
    }
    pub fn active(&self) -> Option<usize> {
        self.active
    }
    pub fn won(&self) -> bool {
        self.enemies.iter().all(|e| !e.alive())
    }
    pub fn lost(&self) -> bool {
        self.player.lost
    }

    pub fn facing(&self) -> Point {
        self.facing
    }

    /// The Bevy adapter selects walking/run state before action input, exactly
    /// as the existing normal-duel controller does. Only a free actor can
    /// change locomotion; committed attacks keep their authoritative pose.
    pub fn locomotion(&mut self, moving: bool) {
        if self.player.player.free() && !self.won() && !self.lost() {
            self.player.player.pose = if moving { Move::Run } else { Move::Idle };
        }
    }

    fn combined_volley_profile(player: &Duel) -> bool {
        player.class == FighterClass::Archer && player.gear == Gear::Mirror && player.talents.has(3)
    }
    fn wide_action(a: Action) -> bool {
        a.pose == Move::Shoot(Shot::Volley) && a.arrow_fan == 5
    }

    /// Input is committed before the existing movement adapter computes its
    /// actual dash/roll displacement. No timer is advanced here.
    pub fn begin_input(&mut self, keys: Keys, heading: Point) -> bool {
        if self.won() || self.lost() || heading.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let old = self.player.player;
        let mirror_ready = self.player.relic_ready;
        self.player.input(keys);
        let current = self.player.player;
        if !Self::combined_volley_profile(&self.player) || !Self::wide_action(current) {
            self.combined_volley = None;
        } else if old.pose != current.pose
            || current.elapsed < old.elapsed
            || old.arrow_fan != current.arrow_fan
        {
            // Mirrors the exact Duel::begin_action precedence: linked
            // Backstep talent picks 5, then a charged Mirror overwrites
            // with the same 5-angle shape. The source must not be inferred
            // from mutable relic_ready when subsequent waves release.
            self.combined_volley = if mirror_ready {
                Some(WavePattern::WideVolley)
            } else if old.pose == Move::Backstep && current.linked {
                Some(WavePattern::BackstepVolley)
            } else {
                None
            };
        }
        if self.player.class == FighterClass::Mage {
            if old.pose != Move::Heavy && self.player.player.pose == Move::Heavy {
                self.cast_center = self
                    .enemies
                    .iter()
                    .filter(|e| e.alive())
                    .min_by(|a, b| {
                        length(sub(a.position, self.player.player_location))
                            .total_cmp(&length(sub(b.position, self.player.player_location)))
                    })
                    .map(|e| e.position);
            } else if self.player.player.pose != Move::Heavy {
                self.cast_center = None;
            }
        }
        if old.free() || old.pose != self.player.player.pose {
            let aim = unit(heading);
            if aim != [0., 0.] {
                self.facing = aim;
            }
        }
        true
    }

    /// Same Samurai metric movement/action timing as the normal arena.
    /// Both living enemy capsules constrain the single player root.
    /// Call after begin_input and before resolve_after_move exactly once.
    pub fn controller_position(&self, walk: Point, dt: f32) -> Point {
        let p = self.player.player_location;
        if !dt.is_finite() || dt <= 0.0 {
            return p;
        }
        let dt = dt.min(0.05);
        let walk = unit(walk);
        let a = self.player.player;
        let dir = self.facing;
        let step = match a.pose {
            Move::Idle | Move::Walk | Move::Run => mul(
                walk,
                (if self.player.class == FighterClass::Archer {
                    5.3
                } else {
                    4.65
                }) * dt,
            ),
            Move::Shoot(shot) if self.player.class == FighterClass::Archer => mul(
                walk,
                match shot {
                    Shot::Normal => 3.9,
                    Shot::Pierce => 2.7,
                    Shot::Volley => 3.2,
                } * dt,
            ),
            Move::Backstep if a.elapsed < 0.32 => mul(dir, -2.1 / 0.32 * dt.min(0.32 - a.elapsed)),
            Move::Dodge if a.elapsed < DODGE_MOVEMENT => mul(
                dir,
                roll_distance(a.elapsed + dt) - roll_distance(a.elapsed),
            ),
            Move::Dash if a.elapsed < 0.24 => mul(dir, 10.4 * dt.min(0.24 - a.elapsed)),
            Move::Light(_) if a.elapsed < 0.12 => mul(dir, 1.35 * dt.min(0.12 - a.elapsed)),
            Move::Ultimate(FighterClass::Samurai) if a.elapsed < 0.30 => {
                mul(dir, 4.8 * dt.min(0.30 - a.elapsed))
            }
            _ => [0., 0.],
        };
        let next = add(p, step);
        let next = clamp_arena(next[0], next[1]);
        if self.enemies.iter().all(|e| {
            !e.alive() || {
                let from = length(sub(p, e.position));
                let to = length(sub(next, e.position));
                to >= 0.84 || to > from
            }
        }) {
            next
        } else {
            p
        }
    }

    /// The position/facing come from the single existing movement/controller
    /// adapter (this pure layer doesn't invent another movement model).
    /// Same max 50 ms combat step as Bevy's production Duel.
    pub fn step(&mut self, dt: f32, keys: Keys, position: Point, heading: Point) -> FrameEvents {
        if self.won() || self.lost() || !dt.is_finite() || dt <= 0.0 || !point_valid(position) {
            return FrameEvents::default();
        }
        self.player.player_location = position;
        if !self.begin_input(keys, heading) {
            return FrameEvents::default();
        }
        self.resolve_after_move(dt, position)
    }

    /// One authoritative clock/contact update after the real controller has
    /// moved the player root. The adapter calls begin_input then this once.
    pub fn resolve_after_move(&mut self, dt: f32, position: Point) -> FrameEvents {
        self.resolve_after_move_with_release(dt, position, None)
    }

    /// Renderer supplies the actual nock or staff muzzle projected to arena
    /// XZ on release frames. Missing socket never creates a projectile.
    pub fn resolve_after_move_with_release(
        &mut self,
        dt: f32,
        position: Point,
        nock: Option<Point>,
    ) -> FrameEvents {
        self.resolve_after_move_with_socket(dt, position, nock.map(|p| (p, 0.0)))
    }

    /// The height is presentation-only but belongs to each wave, not the last
    /// release in the scene. The core-only planar caller supplies zero above.
    pub fn resolve_after_move_with_socket(
        &mut self,
        dt: f32,
        position: Point,
        nock: Option<(Point, f32)>,
    ) -> FrameEvents {
        let mut events = FrameEvents::default();
        self.player.ultimate_impacts = 0;
        if self.won() || self.lost() || !dt.is_finite() || dt <= 0.0 || !point_valid(position) {
            return events;
        }
        let dt = dt.min(0.05);
        self.player.player_location = position;
        self.player.crit_flash = (self.player.crit_flash - dt).max(0.0);
        self.player.tick_player_timers(dt);
        // Advance each victim's periodic clock once. Damage is applied after
        // actual direct contacts, just as in Duel. A dead victim drops its
        // queued tick, and a fresh contact cannot repeat the old tick.
        let mut periodic_due = [0; 2];
        for (i, enemy) in self
            .enemies
            .iter_mut()
            .enumerate()
            .filter(|(_, e)| e.alive())
        {
            enemy.rune.flash = false;
            periodic_due[i] = enemy.rune.tick_damage(self.player.rune, dt);
        }
        // Each live victim owns its mark clock. The sentinel Duel never
        // receives a target mark, and its player clocks run only once.
        for enemy in self.enemies.iter_mut().filter(|e| e.alive()) {
            if self.player.class == FighterClass::Archer {
                enemy.marks.advance_archer(dt);
            }
            if self.player.technique == Technique::CrimsonMark {
                enemy.marks.advance_crimson(dt);
            }
        }
        self.player.advance_player_action(dt);
        let release_action = self.player.player;
        self.grace = (self.grace - dt).max(0.0);
        self.advance_approach(dt);
        if matches!(self.player.class, FighterClass::Archer | FighterClass::Mage) {
            self.advance_flights(dt, &mut events);
        }

        // Standard enemies have no armor. Oath is resolved per actual
        // confirmed melee victim. Boss relic bonus is shared per confirmed cast;
        // actual boss-like attacker and counter damage still require their own
        // transaction before such a nonstandard campaign loadout is allowed.
        // A single call consumes the real ContactDone bit. X and Q choose one
        // qualified opponent; E checks all actual positions independently.
        // Never iterate whole player input/timers/on-contact state per target.
        if let Some(contact) = self.player.take_player_contact(None, false) {
            events.player_contact = Some(contact);
            let area = matches!(contact.cue, Cue::Heavy(_));
            let mage_area = area && self.player.class == FighterClass::Mage;
            let center = if mage_area {
                self.cast_center
            } else {
                Some(position)
            };
            if mage_area {
                events.spell_impact = center.map(|c| (c, contact.reach));
            }
            let mut candidates = [None; 2];
            for (i, e) in self.enemies.iter().enumerate() {
                let Some(center) = center else {
                    continue;
                };
                let delta = sub(e.position, center);
                let distance = length(delta);
                let bearing = dot(self.facing, unit(delta));
                if e.alive() && contact.hits(distance, bearing) {
                    candidates[i] = Some(distance);
                }
            }
            // X/Q choose one nearest actual candidate; E hits each eligible
            // victim. Shared offense is captured once, before any target
            // mutates it. Rune bonuses still precede critical scaling.
            let selected = if area {
                candidates.map(|d| d.is_some())
            } else {
                let pick = candidates
                    .iter()
                    .enumerate()
                    .filter_map(|(i, d)| d.map(|d| (i, d)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i);
                [pick == Some(0), pick == Some(1)]
            };
            let mut accepted = [false; 2];
            let mut breaks = [false; 2];
            let mut blocked = false;
            let mut broke = false;
            for (i, &hit) in selected.iter().enumerate() {
                if !hit {
                    continue;
                }
                let victim = self.enemies[i];
                let bearing = dot(victim.heading, unit(sub(position, victim.position)));
                match self.guard_contact(i, contact.cue, bearing) {
                    GuardContact::Hit => accepted[i] = true,
                    GuardContact::Break => {
                        accepted[i] = true;
                        breaks[i] = true;
                    }
                    GuardContact::Block => {
                        blocked = true;
                        events.shield_blocks[i] = events.shield_blocks[i].saturating_add(1);
                        if matches!(contact.cue, Cue::Light(..)) {
                            self.player.combo_hits = 0;
                        }
                    }
                }
            }
            let mut melee_hits = [0u16; 2];
            if accepted.iter().any(|&hit| hit) {
                // Consume shared Crown/Eclipse at most once, then apply its
                // single result to every confirmed victim, after their local
                // pure forge/Oath base and before rune/critical/armor.
                let relic_bonus = self.player.boss_hit_bonus(contact.cue);
                let critical = self.player.take_critical_multiplier(contact.cue);
                for (i, &hit) in accepted.iter().enumerate() {
                    if hit {
                        let mut forged = contact;
                        let base = if area && self.player.technique == Technique::CrimsonMark {
                            self.player
                                .heavy_contact_damage(self.enemies[i].marks.crimson_marked())
                        } else {
                            contact.damage
                        };
                        // Forge is a pure leading damage modifier; each eligible victim
                        // gets its own base, but critical and all resources are shared.
                        forged.damage = self
                            .player
                            .oath_contact_damage(
                                self.player.forged_leading_damage(base),
                                self.enemies[i].oath_open(),
                            )
                            .saturating_add(relic_bonus);
                        let mut resolved = self.with_enemy_rune(i, forged);
                        resolved.damage = Duel::scale_critical_damage(resolved.damage, critical);
                        resolved.damage = self.player.armored_contact_damage_for(
                            resolved.damage,
                            resolved.cue,
                            self.enemies[i].armor_context(self.player.class),
                        );
                        // X selects one victim, so this advances its shared combo
                        // once. E consumes only the actual victim's mark. Apply
                        // before HP resolution, which clears marks on death.
                        self.player
                            .confirmed_crimson_contact_on(resolved.cue, &mut self.enemies[i].marks);
                        melee_hits[i] = self.damage_enemy(i, resolved);
                        events.hits[i] = events.hits[i].saturating_add(melee_hits[i]);
                        if breaks[i] && self.enemies[i].alive() {
                            self.enemies[i].break_shield_guard();
                            broke = true;
                            events.shield_breaks[i] = events.shield_breaks[i].saturating_add(1);
                        }
                    }
                }
                // One leading contact transaction, not one charge/refund per
                // enemy. This includes the existing Barbarian X rage gain.
                if melee_hits != [0, 0] {
                    self.player.apply_confirmed_player_contact(contact.cue);
                }
            }
            if melee_hits == [0, 0] && matches!(contact.cue, Cue::Light(..)) {
                self.player.combo_hits = 0;
            }
            if mage_area {
                events.spell_hits = melee_hits;
            }
            self.player.signal(if broke {
                Cue::ShieldBreak
            } else if melee_hits != [0, 0] {
                contact.cue
            } else if blocked {
                Cue::ShieldBlock
            } else {
                Cue::Miss
            });
        }

        for (i, due) in periodic_due.iter().copied().enumerate() {
            if due > 0 && self.enemies[i].alive() {
                self.enemies[i].rune.flash = true;
                let damage = self.player.armored_contact_damage_for(
                    due,
                    Cue::Ready,
                    self.enemies[i].armor_context(self.player.class),
                );
                events.periodic_hits[i] = self.damage_enemy_hp(i, damage);
                events.hits[i] = events.hits[i].saturating_add(events.periodic_hits[i]);
            }
        }

        // Defeating/interruption happens before the enemy contact in the same
        // simulation frame, consistent with the production Duel.
        if !self.won() {
            if let Some(i) = self.active {
                self.advance_active(i, dt, &mut events);
            }
            // Just like normal Duel, an incoming contact can interrupt a
            // committed F before a pulse in the same frame.
            self.advance_ultimate(&mut events);
            if !self.won() && self.active.is_none() && self.grace == 0.0 && !self.lost() {
                self.begin_warning(&mut events);
            }
        }
        if !self.won() && !self.lost() {
            if let Some(shot) = self.player.released_shot.take() {
                if matches!(self.player.class, FighterClass::Archer | FighterClass::Mage) {
                    self.launch_wave(shot, release_action, nock, &mut events);
                }
            }
            self.player.finish_player_action();
        }
        if self.player.player.pose != Move::Heavy {
            self.cast_center = None;
        }
        if !Self::wide_action(self.player.player) {
            self.combined_volley = None;
        }
        if self.won() || self.lost() {
            self.flights.clear();
            self.player.released_shot = None;
            self.cast_center = None;
        }
        events
    }

    fn advance_ultimate(&mut self, events: &mut FrameEvents) {
        let Move::Ultimate(class) = self.player.player.pose else {
            return;
        };
        if self.won() || self.lost() {
            return;
        }
        for i in 0..class.ultimate_times().len() {
            let Some(pulse) = self.player.take_ultimate_pulse(i) else {
                continue;
            };
            events.ultimate_pulses |= 1 << i;
            let damage = self.player.ultimate_pulse_damage(pulse);
            let mut contacted = false;
            for index in 0..2 {
                let enemy = self.enemies[index];
                let delta = sub(enemy.position, self.player.player_location);
                // Only an actual active frontal shield can stop the sword F.
                // The ordinary pair has ShieldStance::Absent; no enemy here
                // is a boss/mini, and F does not use ordinary armor scaling.
                let frontal_guard = matches!(enemy.shield, ShieldStance::Guard(_))
                    && dot(enemy.heading, unit(mul(delta, -1.))) >= 0.25;
                if enemy.alive()
                    && self.player.ultimate_pulse_hits(
                        pulse,
                        length(delta),
                        dot(self.facing, unit(delta)),
                        enemy.position,
                        frontal_guard,
                    )
                {
                    let actual = self.damage_enemy_hp(index, damage);
                    events.ultimate_hits[index] =
                        events.ultimate_hits[index].saturating_add(actual);
                    events.hits[index] = events.hits[index].saturating_add(actual);
                    contacted |= actual > 0;
                }
            }
            self.player.signal(Cue::UltimateImpact(
                class,
                if contacted { damage } else { 0 },
            ));
            if self.won() {
                break;
            }
        }
    }

    fn launch_wave(
        &mut self,
        shot: Shot,
        action: Action,
        nock: Option<(Point, f32)>,
        events: &mut FrameEvents,
    ) {
        let Some((nock, height)) = nock.filter(|(p, height)| {
            projectile_in_arena(p[0], p[1])
                && (-1.0..=4.0).contains(height)
                && length(sub(*p, self.player.player_location))
                    <= if self.player.class == FighterClass::Mage {
                        2.0
                    } else {
                        1.5
                    }
        }) else {
            // Real asset not ready or no socket: consume release, do not fake a hit.
            events.release_missing = true;
            return;
        };
        let direction = if self.player.class == FighterClass::Mage {
            // Staff socket can move laterally by over a metre during animated
            // casting. A parallel ray along the root heading would miss a foe
            // directly ahead, depending on sampling cadence. Aim once from
            // the actual muzzle toward a living target in the committed cone.
            // No target behind the player and no homing after release.
            let root = self.player.player_location;
            self.enemies
                .iter()
                .filter(|e| e.alive() && dot(self.facing, unit(sub(e.position, root))) > 0.25)
                .min_by(|a, b| {
                    length(sub(a.position, root)).total_cmp(&length(sub(b.position, root)))
                })
                .map(|e| unit(sub(e.position, nock)))
                .filter(|dir| *dir != [0., 0.])
                .unwrap_or(self.facing)
        } else {
            self.enemies
                .iter()
                .filter(|e| e.alive())
                .min_by(|a, b| {
                    length(sub(a.position, nock)).total_cmp(&length(sub(b.position, nock)))
                })
                .map(|e| unit(sub(e.position, nock)))
                .unwrap_or(self.facing)
        };
        if direction == [0., 0.] {
            events.release_missing = true;
            return;
        }
        self.next_wave += 1;
        let id = self.next_wave;
        let pattern = self
            .combined_volley
            .unwrap_or_else(|| WavePattern::from_action(action, shot, &self.player));
        self.flights.push(ArrowWave {
            id,
            origin: nock,
            release_height: height,
            direction,
            shot,
            linked: action.linked,
            followup: shot == Shot::Volley && action.volley_waves > 1,
            pattern,
            arrows: pattern
                .angles(shot)
                .iter()
                .enumerate()
                .map(|(index, &angle)| ArrowFlight {
                    index: index as u8,
                    position: nock,
                    heading: rotate_heading(direction, angle),
                    remaining: self.player.shot_range(),
                })
                .collect(),
        });
        events.release = Some((id, shot));
    }

    fn advance_flights(&mut self, dt: f32, events: &mut FrameEvents) {
        // Each wave can hit one nearest actual body; never damage per sibling.
        // Process stable launch order even if several waves contact this frame.
        let (speed, radius) = if self.player.class == FighterClass::Mage {
            (13., 0.52)
        } else {
            (22., 0.44)
        };
        for mut wave in std::mem::take(&mut self.flights) {
            let mut first: Option<(f32, usize, usize)> = None;
            for (j, a) in wave.arrows.iter_mut().enumerate() {
                let travel = (speed * dt).min(a.remaining);
                let next = add(a.position, mul(a.heading, travel));
                for (i, e) in self.enemies.iter().enumerate().filter(|(_, e)| e.alive()) {
                    if let Some(at) = entry_distance(a.position, next, e.position, radius) {
                        let candidate = (at, j, i);
                        if first.is_none_or(|old| candidate < old) {
                            first = Some(candidate);
                        }
                    }
                }
                a.position = next;
                a.remaining -= travel;
            }
            if let Some((_, j, i)) = first {
                let bearing = dot(self.enemies[i].heading, mul(wave.arrows[j].heading, -1.));
                let mut contact = self
                    .player
                    .take_player_contact(Some((wave.shot, bearing)), wave.followup)
                    .unwrap();
                let guard = self.guard_contact(i, contact.cue, bearing);
                if guard == GuardContact::Block {
                    events.shield_blocks[i] = events.shield_blocks[i].saturating_add(1);
                    events.blocked_waves.push((wave.id, i));
                    events.player_contact = Some(contact);
                    self.player.signal(Cue::ShieldBlock);
                    continue;
                }
                if !wave.followup {
                    contact.damage = self
                        .player
                        .oath_contact_damage(
                            self.player.forged_leading_damage(contact.damage),
                            self.enemies[i].oath_open(),
                        )
                        .saturating_add(self.player.boss_hit_bonus(contact.cue));
                    contact = self.with_enemy_rune(i, contact);
                    contact.damage =
                        contact
                            .damage
                            .saturating_add(self.player.archer_combo_hit_on(
                                contact.cue,
                                wave.linked,
                                &mut self.enemies[i].marks,
                            ));
                    // Normal ordering: actual victim rune and Archer mark
                    // before one critical opportunity and shared player proc.
                    let critical = self.player.take_critical_multiplier(contact.cue);
                    contact.damage = Duel::scale_critical_damage(contact.damage, critical);
                }
                contact.damage = self.player.armored_contact_damage_for(
                    contact.damage,
                    contact.cue,
                    self.enemies[i].armor_context(self.player.class),
                );
                contact.cue = Cue::Arrow(wave.shot, contact.damage);
                if !wave.followup {
                    self.player.apply_confirmed_player_contact(contact.cue);
                }
                let damage = self.damage_enemy(i, contact);
                events.hits[i] = events.hits[i].saturating_add(damage);
                events.impacts.push((wave.id, i, damage));
                events.player_contact = Some(contact);
                if guard == GuardContact::Break && self.enemies[i].alive() {
                    self.enemies[i].break_shield_guard();
                    events.shield_breaks[i] = events.shield_breaks[i].saturating_add(1);
                    self.player.signal(Cue::ShieldBreak);
                } else {
                    self.player.signal(contact.cue);
                }
            } else {
                wave.arrows.retain(|a| {
                    a.remaining > 0. && projectile_in_arena(a.position[0], a.position[1])
                });
                if wave.arrows.is_empty() {
                    events.missed_waves = events.missed_waves.saturating_add(1);
                    self.player.signal(Cue::Miss);
                } else {
                    self.flights.push(wave);
                }
            }
        }
    }

    fn release_token(&mut self) {
        self.active = None;
        self.grace = self.grace.max(HANDOFF_GRACE);
    }

    /// The caller has already selected a real geometric contact. A blocked
    /// nearest target cannot be skipped to damage a farther one.
    fn guard_contact(&self, index: usize, cue: Cue, bearing: f32) -> GuardContact {
        let enemy = self.enemies[index];
        if !matches!(enemy.shield, ShieldStance::Guard(_)) || !(bearing >= 0.25) {
            return GuardContact::Hit;
        }
        let interrupt = matches!(cue, Cue::Heavy(_) | Cue::Arrow(Shot::Pierce, _))
            || self.player.class == FighterClass::Barbarian
                && self.player.talent_combo_left > 0.0
                && matches!(cue, Cue::Dash(_));
        if interrupt {
            GuardContact::Break
        } else {
            GuardContact::Block
        }
    }

    fn with_enemy_rune(&mut self, index: usize, mut contact: PlayerContact) -> PlayerContact {
        let enemy = &mut self.enemies[index];
        // The group model's interrupted/parried recovery is its real
        // counter window. A completed ordinary strike is not open.
        let open = enemy.open_for_contact();
        contact.damage =
            contact
                .damage
                .saturating_add(enemy.rune.hit(self.player.rune, contact.cue, open));
        contact
    }

    /// HP/contact death only. Periodic damage must not produce a stagger,
    /// interrupt an enemy warning or trigger any player's contact resources.
    fn damage_enemy_hp(&mut self, index: usize, damage: u8) -> u16 {
        let e = &mut self.enemies[index];
        let damage = u16::from(damage).min(e.hp);
        e.hp -= damage;
        let token = self.active == Some(index);
        if e.hp == 0 {
            e.enter(EnemyPose::Down);
            if token {
                self.release_token();
            }
        }
        damage
    }

    fn damage_enemy(&mut self, index: usize, contact: PlayerContact) -> u16 {
        let damage = self.damage_enemy_hp(index, contact.damage);
        let e = &mut self.enemies[index];
        if !e.alive() || e.shield.is_active() {
            return damage;
        }
        if e.pose == EnemyPose::Windup
            && matches!(contact.cue, Cue::Heavy(_) | Cue::Arrow(Shot::Pierce, _))
        {
            // A committed ordinary jab is not stunlocked by repeated X.
            // A correctly timed E interrupts the warning but still enforces
            // the encounter recovery window before any other enemy attacks.
            e.recover(e.kind.recovery(), false);
        } else if e.pose == EnemyPose::Approach || e.pose == EnemyPose::Stagger {
            e.enter(EnemyPose::Stagger);
        }
        damage
    }

    fn advance_approach(&mut self, dt: f32) {
        let p = self.player.player_location;
        for i in 0..2 {
            let other = self.enemies[1 - i];
            let e = &mut self.enemies[i];
            e.shield.tick(dt);
            if e.shield.is_active() {
                continue;
            }
            if e.pose == EnemyPose::Stagger {
                e.elapsed += dt;
                if e.elapsed >= STAGGER_TIME {
                    e.enter(EnemyPose::Approach);
                }
            }
            if e.pose != EnemyPose::Approach {
                continue;
            }
            let delta = sub(p, e.position);
            let dist = length(delta);
            let dir = unit(delta);
            if dir == [0., 0.] {
                continue;
            }
            e.heading = dir;
            // Keep space between bodies rather than creating a duplicate
            // visual enemy on the same spot. One can approach while the
            // other is committed, but only the attack token allows harm.
            let stop = if e.kind.is_thrust() { 1.38 } else { 1.82 };
            let speed_scale = e.rune.frost_walk_scale(self.player.rune);
            let advance =
                (pursuit_speed(dist, false) * dt * speed_scale).min((dist - stop).max(0.0));
            let mut next = add(e.position, mul(dir, advance));
            if other.alive() && length(sub(next, other.position)) < BODY_SEPARATION {
                let side = if i == 0 { -1.0 } else { 1.0 };
                let flank = [-dir[1] * side, dir[0] * side];
                next = add(e.position, mul(flank, 1.65 * dt * speed_scale));
            }
            let next = clamp_arena(next[0], next[1]);
            if length(sub(next, p)) >= PLAYER_GAP
                && (!other.alive()
                    || length(sub(next, other.position))
                        >= length(sub(e.position, other.position)).min(BODY_SEPARATION) - 0.0001)
            {
                e.position = next;
            }
        }
    }

    fn begin_warning(&mut self, events: &mut FrameEvents) {
        for offset in 0..2 {
            let i = (self.next_attacker + offset) % 2;
            let e = &mut self.enemies[i];
            let delta = sub(self.player.player_location, e.position);
            if e.pose == EnemyPose::Approach
                && !e.shield.is_active()
                && length(delta) <= e.kind.radius()
            {
                let aim = unit(delta);
                if aim != [0., 0.] {
                    e.heading = aim;
                }
                e.enter(EnemyPose::Windup);
                self.active = Some(i);
                self.next_attacker = 1 - i;
                events.warning = Some(i);
                break;
            }
        }
    }

    fn advance_active(&mut self, i: usize, dt: f32, events: &mut FrameEvents) {
        let e = &mut self.enemies[i];
        e.elapsed += dt;
        if e.pose == EnemyPose::Windup && e.elapsed >= e.kind.warning() {
            // Contact once: transition to Recovery immediately, even on miss.
            let kind = e.kind;
            let origin = e.position;
            let heading = e.heading;
            e.recover(kind.recovery(), true);
            let p = self.player.player_location;
            let cue = if !kind.hits(origin, heading, p) {
                Cue::AreaBlast
            } else if (kind.is_thrust() && self.player.precise_backstep())
                || (self.player.player.pose == Move::Dodge
                    && (DODGE_IFRAME_START..=DODGE_IFRAME_END)
                        .contains(&self.player.player.elapsed))
            {
                self.player.apply_confirmed_evade();
                Cue::DodgeAvoided
            } else if kind.is_thrust()
                && self.player.class == FighterClass::Barbarian
                && self.player.player.pose == Move::Parry
                && (0.05..=0.40).contains(&self.player.player.elapsed)
                && dot(self.facing, unit(sub(origin, p))) > 0.05
            {
                let direct = self
                    .cycle
                    .damage(kind)
                    .saturating_sub(self.player.direct_reduction())
                    .max(1);
                self.player.resolve_confirmed_barbarian_block(direct, false)
            } else if kind.is_thrust()
                && self.player.class == FighterClass::Samurai
                && self.player.player.pose == Move::Parry
                && (PARRY_BEGIN..=PARRY_END).contains(&self.player.player.elapsed)
                && dot(self.facing, unit(sub(origin, p))) > 0.05
            {
                e.recover(PARRY_RECOVERY, false);
                self.player.apply_confirmed_samurai_parry(false);
                Cue::Parry
            } else {
                let damage = self.cycle.damage(kind);
                let damage = if kind.is_thrust() {
                    damage.saturating_sub(self.player.direct_reduction()).max(1)
                } else {
                    damage
                };
                let ward = self.player.class == FighterClass::Mage
                    && self.player.player.pose == Move::Parry
                    && (0.05..=0.40).contains(&self.player.player.elapsed);
                self.player.resolve_confirmed_incoming(
                    damage,
                    DamageKind::Physical,
                    kind.is_thrust(),
                    ward,
                    false,
                )
            };
            self.player.signal(cue);
            events.incoming = Some(EnemyContact { index: i, cue });
        } else if e.pose == EnemyPose::Recovery && e.elapsed >= e.recovery_for {
            e.enter(EnemyPose::Approach);
            self.release_token();
        }
    }

    /// A structural serializer exercise for the *unexposed* training core.
    /// No map visit ID, save slot, campaign result message or reload hook exists.
    /// Do not route campaign storage through this until its own schema/lease
    /// and all enemy-local status effects are wired.
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn validates_training_snapshot(&self) -> bool {
        matches!(
            self.player.class,
            FighterClass::Samurai | FighterClass::Barbarian
        ) && self.validates_full_training_snapshot()
    }

    /// Standard V4 stays compatible with old snapshots without shield data.
    /// Explicit armored training uses separate V5, never a public route.
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn validates_full_training_snapshot(&self) -> bool {
        self.validates_snapshot_for(Rune::None)
    }

    /// Legacy DEV full-health profile remains byte-compatible. A wounded
    /// standard entry has its own explicit trusted class/HP descriptor, not
    /// an inferred start_hp from untrusted JSON.
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn dev_profile(class: FighterClass, armored: bool) -> Option<(Duel, [EnemyKind; 2])> {
        if armored && class != FighterClass::Samurai {
            return None;
        }
        let base = Self::base_player().with_class(class);
        let kinds = if armored {
            [EnemyKind::ShieldBearer, EnemyKind::Sweeper]
        } else {
            [EnemyKind::Guard, EnemyKind::Sweeper]
        };
        Some((base, kinds))
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn encode_profile(&self, expected: &Duel, kinds: [EnemyKind; 2]) -> Option<String> {
        self.encode_profile_cycle(expected, kinds, GroupCycle::default())
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn encode_profile_cycle(
        &self,
        expected: &Duel,
        kinds: [EnemyKind; 2],
        cycle: GroupCycle,
    ) -> Option<String> {
        let mut copy = self.clone();
        copy.player = copy.player.checkpoint_copy();
        if !copy.validates_snapshot_cycle(expected, kinds, cycle) {
            return None;
        }
        let raw = serde_json::to_string(&copy).ok()?;
        (raw.len() <= 65536).then_some(raw)
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn decode_profile(raw: &str, expected: &Duel, kinds: [EnemyKind; 2]) -> Option<Self> {
        Self::decode_profile_cycle(raw, expected, kinds, GroupCycle::default())
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn decode_profile_cycle(
        raw: &str,
        expected: &Duel,
        kinds: [EnemyKind; 2],
        cycle: GroupCycle,
    ) -> Option<Self> {
        if raw.len() > 65536 {
            return None;
        }
        let mut group: Self = serde_json::from_str(raw).ok()?;
        if !group.validates_snapshot_cycle(expected, kinds, cycle) {
            return None;
        }
        group.player = group.player.checkpoint_copy();
        Some(group)
    }

    /// Keep V4/V5 core serialization exactly as before. No map/run/lease or
    /// rewards. The separate DEV storage slot belongs to a fixed profile.
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn encode_dev_checkpoint(&self, class: FighterClass, armored: bool) -> Option<String> {
        let (expected, kinds) = Self::dev_profile(class, armored)?;
        self.encode_profile(&expected, kinds)
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn decode_dev_checkpoint(raw: &str, class: FighterClass, armored: bool) -> Option<Self> {
        let (expected, kinds) = Self::dev_profile(class, armored)?;
        Self::decode_profile(raw, &expected, kinds)
    }

    /// Typed wounded-standard entry only. Same V4 structural schema; caller
    /// must keep the original trusted entry with the visit and use it for all
    /// future writes/restores. The old full-HP DEV decoder remains unchanged.
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn encode_standard_entry_checkpoint(&self, entry: StandardGroupEntry) -> Option<String> {
        self.encode_profile(&entry.player()?, [EnemyKind::Guard, EnemyKind::Sweeper])
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn decode_standard_entry_checkpoint(raw: &str, entry: StandardGroupEntry) -> Option<Self> {
        Self::decode_profile(
            raw,
            &entry.player()?,
            [EnemyKind::Guard, EnemyKind::Sweeper],
        )
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn encode_scaled_checkpoint(&self, entry: ScaledGroupEntry) -> Option<String> {
        self.encode_profile_cycle(
            &entry.entry.player()?,
            [EnemyKind::Guard, EnemyKind::Sweeper],
            entry.cycle,
        )
    }
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub fn decode_scaled_checkpoint(raw: &str, entry: ScaledGroupEntry) -> Option<Self> {
        Self::decode_profile_cycle(
            raw,
            &entry.entry.player()?,
            [EnemyKind::Guard, EnemyKind::Sweeper],
            entry.cycle,
        )
    }

    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub(crate) fn encode_configured_checkpoint(
        &self,
        entry: &ConfiguredGroupEntry,
    ) -> Option<String> {
        self.encode_profile_cycle(
            &entry.expected,
            [EnemyKind::Guard, EnemyKind::Sweeper],
            entry.cycle,
        )
    }
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub(crate) fn decode_configured_checkpoint(
        raw: &str,
        entry: &ConfiguredGroupEntry,
    ) -> Option<Self> {
        Self::decode_profile_cycle(
            raw,
            &entry.expected,
            [EnemyKind::Guard, EnemyKind::Sweeper],
            entry.cycle,
        )
    }

    /// New native/codec-only V7 boundary. The caller must independently own
    /// the original frozen descriptor and lease. Snapshot fields never choose
    /// the expected build. V4/V5/V6 DEV methods above stay byte-identical.
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub(crate) fn encode_campaign_checkpoint_v7(
        &self,
        entry: &ConfiguredGroupEntry,
        visit: &str,
        lease: &str,
    ) -> Option<String> {
        self.encode_campaign_checkpoint_bound(entry, visit, lease, None)
    }
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn encode_campaign_checkpoint_bound(
        &self,
        entry: &ConfiguredGroupEntry,
        visit: &str,
        lease: &str,
        frozen: Option<serde_json::Value>,
    ) -> Option<String> {
        if !valid_campaign_token(visit) || !valid_campaign_token(lease) {
            return None;
        }
        let mut state = self.clone();
        state.player = state.player.checkpoint_copy();
        if !state.validates_snapshot_cycle(
            &entry.expected,
            [EnemyKind::Guard, EnemyKind::Sweeper],
            entry.cycle,
        ) {
            return None;
        }
        let raw = serde_json::to_string(&ConfiguredCampaignPacket {
            kind: "ordinary-group".into(),
            version: CONFIGURED_CAMPAIGN_VERSION,
            visit: visit.into(),
            lease: lease.into(),
            entry: frozen,
            state,
        })
        .ok()?;
        (raw.len() <= 65536).then_some(raw)
    }

    /// Requires trusted persisted packet lease, not an incoming query lease.
    /// A future owner may rotate the lease only after this decode and under
    /// serialized parent ownership; there is no automatic lease migration.
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    pub(crate) fn decode_campaign_checkpoint_v7(
        raw: &str,
        entry: &ConfiguredGroupEntry,
        visit: &str,
        lease: &str,
    ) -> Option<(Self, ConfiguredCampaignSummary)> {
        Self::decode_campaign_checkpoint_bound(raw, entry, visit, lease, None)
    }
    #[cfg(any(target_arch = "wasm32", all(test, feature = "checkpoint-codec")))]
    fn decode_campaign_checkpoint_bound(
        raw: &str,
        entry: &ConfiguredGroupEntry,
        visit: &str,
        lease: &str,
        frozen: Option<serde_json::Value>,
    ) -> Option<(Self, ConfiguredCampaignSummary)> {
        if raw.len() > 65536 || !valid_campaign_token(visit) || !valid_campaign_token(lease) {
            return None;
        }
        let packet: ConfiguredCampaignPacket = serde_json::from_str(raw).ok()?;
        if packet.kind != "ordinary-group"
            || packet.version != CONFIGURED_CAMPAIGN_VERSION
            || packet.visit != visit
            || packet.lease != lease
            || packet.entry != frozen
            || !packet.state.validates_snapshot_cycle(
                &entry.expected,
                [EnemyKind::Guard, EnemyKind::Sweeper],
                entry.cycle,
            )
        {
            return None;
        }
        let mut state = packet.state;
        state.player = state.player.checkpoint_copy();
        let enemy = |i: usize| ConfiguredCampaignEnemy {
            id: i as u8,
            kind: state.enemies[i].kind,
            hp: state.enemies[i].hp,
            pose: state.enemies[i].pose,
        };
        let summary = ConfiguredCampaignSummary {
            kind: "ordinary-group",
            version: CONFIGURED_CAMPAIGN_VERSION,
            visit: packet.visit,
            lease: packet.lease,
            player_hp: state.player.player_hp,
            ultimate_used: state.player.ultimate_used,
            enemies: [enemy(0), enemy(1)],
        };
        Some((state, summary))
    }

    /// Expected rune belongs to trusted configuration, not the snapshot.
    /// The public training gate only ever accepts standard Rune::None.
    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_snapshot_for(&self, rune: Rune) -> bool {
        self.validates_snapshot_config(rune, false)
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_snapshot_config(&self, rune: Rune, ultimate: bool) -> bool {
        let expected = Self::base_player()
            .with_class(self.player.class)
            .with_rune(rune)
            .with_ultimate_available(ultimate);
        self.validates_snapshot_against(&expected)
    }

    /// Curated callers construct the expected player from trusted build and
    /// entry health. The legacy standard-training class gate is unchanged.
    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_snapshot_against(&self, expected: &Duel) -> bool {
        self.validates_snapshot_against_kinds(expected, [EnemyKind::Guard, EnemyKind::Sweeper])
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_snapshot_against_kinds(&self, expected: &Duel, kinds: [EnemyKind; 2]) -> bool {
        self.validates_snapshot_cycle(expected, kinds, GroupCycle::default())
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_snapshot_cycle(
        &self,
        expected: &Duel,
        kinds: [EnemyKind; 2],
        cycle: GroupCycle,
    ) -> bool {
        if cycle.0 > MAX_NG
            || self.cycle != cycle
            || (!cycle.is_zero() && kinds != [EnemyKind::Guard, EnemyKind::Sweeper])
        {
            return false;
        }
        let rune = expected.rune;
        let version = if !cycle.is_zero() {
            CYCLE_VERSION
        } else if kinds.contains(&EnemyKind::ShieldBearer) {
            ARMORED_VERSION
        } else {
            VERSION
        };
        if self.version != version
            || self.next_attacker >= 2
            || !(0.0..=HANDOFF_GRACE).contains(&self.grace)
            || !unit_valid(self.facing)
            || self
                .active
                .is_some_and(|i| i >= 2 || self.next_attacker != 1 - i || self.grace != 0.0)
            || self.enemies.iter().all(|e| e.alive())
                && length(sub(self.enemies[0].position, self.enemies[1].position))
                    < BODY_SEPARATION - 0.01
            || self.player.won
            || self.player.target_hp != MAX_TARGET_HP
            || self.player.target.pose != Move::Idle
            || self.player.archer_mark_left != 0.0
            || self.player.mark_left != 0.0
            || self.player.rune_target_state() != RuneTargetState::default()
            || self.player.periodic_damage != 0
            || self.player.released_shot.is_some()
            || !self.validates_ultimate_state()
            || self.won() && self.lost()
            || (self.won() || self.lost())
                && (!self.flights.is_empty() || self.cast_center.is_some())
            || self.cast_center.is_some_and(|p| !point_valid(p))
            || self.cast_center.is_some()
                != (!self.won()
                    && !self.lost()
                    && self.player.class == FighterClass::Mage
                    && self.player.player.pose == Move::Heavy)
            || !self.validates_flights(expected)
            || !self.validates_action_pattern(expected)
            || !self.validates_boss_relic_state(expected.boss_relic)
            || !self.player.validates_checkpoint(expected)
        {
            return false;
        }
        for (i, e) in self.enemies.iter().enumerate() {
            let kind = kinds[i];
            let valid_stance = match (kind, e.shield) {
                (EnemyKind::ShieldBearer, ShieldStance::Neutral) => true,
                (EnemyKind::ShieldBearer, ShieldStance::Guard(left)) => {
                    left > 0.
                        && left <= SHIELD_GUARD_TIME
                        && left.is_finite()
                        && e.alive()
                        && e.pose == EnemyPose::Approach
                        && self.active != Some(i)
                }
                (EnemyKind::ShieldBearer, ShieldStance::Open(left)) => {
                    left > 0.
                        && left <= SHIELD_OPEN_TIME
                        && left.is_finite()
                        && e.alive()
                        && e.pose == EnemyPose::Approach
                        && self.active != Some(i)
                }
                (EnemyKind::Guard | EnemyKind::Sweeper, ShieldStance::Absent) => true,
                _ => false,
            };
            if e.kind != kind
                || !valid_stance
                || e.hp > cycle.max_hp(kind)
                || !point_valid(e.position)
                || !unit_valid(e.heading)
                || (e.hp == 0) != (e.pose == EnemyPose::Down)
                || !(0.0..=1.15).contains(&e.recovery_for)
                || e.pose == EnemyPose::Recovery && e.recovery_for < kind.recovery()
                || e.recovery_contacted && e.pose != EnemyPose::Recovery
                || expected.gear == Gear::Oath
                    && e.pose == EnemyPose::Recovery
                    && e.recovery_for != kind.recovery()
                    && !(kind.is_thrust()
                        && !e.recovery_contacted
                        && e.recovery_for == PARRY_RECOVERY)
                || !(0.0..=6.0).contains(&e.marks.crimson_left)
                || (!e.alive() || expected.technique != Technique::CrimsonMark)
                    && e.marks.crimson_left != 0.0
                || !valid_rune_state(e.rune, if e.alive() { rune } else { Rune::None })
                || !(0.0..=4.0).contains(&e.marks.archer_left)
                || (!e.alive() || self.player.class != FighterClass::Archer)
                    && e.marks.archer_left != 0.0
                || matches!(e.pose, EnemyPose::Windup | EnemyPose::Recovery)
                    != (self.active == Some(i))
            {
                return false;
            }
            let limit = match e.pose {
                EnemyPose::Windup => kind.warning(),
                EnemyPose::Recovery => e.recovery_for,
                EnemyPose::Stagger => STAGGER_TIME,
                EnemyPose::Approach | EnemyPose::Down => 0.0,
            };
            if !(0.0..=limit).contains(&e.elapsed) {
                return false;
            }
        }
        true
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_boss_relic_state(&self, relic: BossRelic) -> bool {
        let left = self.player.boss_relic_left;
        let skill = self.player.boss_last_skill;
        match relic {
            BossRelic::None => left == 0. && skill == 0,
            BossRelic::Crown => (0.0..=5.0).contains(&left) && skill == 0,
            BossRelic::Eclipse => {
                (0.0..=10.0).contains(&left) && skill <= 2 && (left == 0. || skill != 0)
            }
        }
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_ultimate_state(&self) -> bool {
        let landed = self.player.ultimate_landed;
        if self.player.ultimate_requested
            || self.player.ultimate_impacts & !landed != 0
            || landed & landed.wrapping_add(1) != 0
        {
            return false;
        }
        if let Move::Ultimate(class) = self.player.player.pose {
            if !self.won() && !self.lost() {
                let due =
                    class
                        .ultimate_times()
                        .iter()
                        .enumerate()
                        .fold(0u8, |bits, (i, (at, _))| {
                            if self.player.player.elapsed >= *at {
                                bits | (1 << i)
                            } else {
                                bits
                            }
                        });
                // An end-of-frame active cast must have consumed every due
                // pulse; interrupted/terminal casts may finish a prefix only.
                return landed == due;
            }
        }
        true
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_action_pattern(&self, expected: &Duel) -> bool {
        let a = self.player.player;
        // Longbow draw is committed by the production action. Existing normal
        // Duel accepts historical missing markers; this new configured group
        // profile cannot restore a Longbow shot at a Recurve's shorter draw.
        if matches!(a.pose, Move::Shoot(_))
            && (a.heavy_draw
                != (expected.class == FighterClass::Archer && expected.weapon == Weapon::Longbow)
                || expected.weapon == Weapon::Longbow && !a.archery)
        {
            return false;
        }
        if Self::combined_volley_profile(expected) && Self::wide_action(a) {
            // Exact source is captured at commitment, evaluated against
            // trusted loadout and (before release) actual charge status.
            return a.archery
                && match self.combined_volley {
                    Some(WavePattern::WideVolley) => {
                        WavePattern::WideVolley.supported(Shot::Volley, a.linked, expected)
                            && (a.volley_waves > 0 || self.player.relic_ready)
                    }
                    Some(WavePattern::BackstepVolley) => {
                        WavePattern::BackstepVolley.supported(Shot::Volley, a.linked, expected)
                            && !self.player.relic_ready
                    }
                    _ => false,
                };
        }
        if self.combined_volley.is_some() {
            return false;
        }
        if a.arrow_fan == 0 {
            return !(expected.gear == Gear::Mirror
                && expected.class == FighterClass::Archer
                && a.pose == Move::Shoot(Shot::Volley)
                && a.volley_waves == 0
                && self.player.relic_ready);
        }
        match a.pose {
            Move::Shoot(shot) if a.arrow_fan == 5 && shot == Shot::Volley => {
                a.archery
                    && (WavePattern::BackstepVolley.supported(shot, a.linked, expected)
                        || WavePattern::WideVolley.supported(shot, a.linked, expected)
                            && (a.volley_waves > 0 || self.player.relic_ready))
            }
            Move::Shoot(shot) if a.arrow_fan == 3 && shot == Shot::Normal => {
                a.archery && WavePattern::BackstepNormal.supported(shot, a.linked, expected)
            }
            _ => false,
        }
    }

    #[cfg(any(target_arch = "wasm32", test))]
    fn validates_flights(&self, expected: &Duel) -> bool {
        if !matches!(self.player.class, FighterClass::Archer | FighterClass::Mage) {
            return self.flights.is_empty() && self.next_wave == 0;
        }
        // Validate the immutable release geometry against trusted loadout,
        // never infer the pattern from the number of surviving siblings.
        if self.flights.len() > MAX_FLIGHTS || self.next_wave > 2_000_000 {
            return false;
        }
        let mut previous = 0;
        let range = self.player.shot_range();
        for w in &self.flights {
            if w.id <= previous
                || w.id > self.next_wave
                || !projectile_in_arena(w.origin[0], w.origin[1])
                || !(-1.0..=4.0).contains(&w.release_height)
                || !unit_valid(w.direction)
                || self.player.class == FighterClass::Mage && w.shot == Shot::Volley
                || w.followup && w.shot != Shot::Volley
                || !w.pattern.supported(w.shot, w.linked, expected)
                || self
                    .combined_volley
                    .is_some_and(|pattern| w.shot == Shot::Volley && pattern != w.pattern)
            {
                return false;
            }
            previous = w.id;
            let angles = w.pattern.angles(w.shot);
            if w.arrows.is_empty() || w.arrows.len() > angles.len() {
                return false;
            }
            let mut last_index = None;
            let remaining = w.arrows[0].remaining;
            for a in &w.arrows {
                let Some(angle) = angles.get(a.index as usize) else {
                    return false;
                };
                if last_index.is_some_and(|i| a.index <= i)
                    || !(0.0..=range).contains(&a.remaining)
                    || a.remaining == 0.0
                    || (a.remaining - remaining).abs() > 0.001
                    || !projectile_in_arena(a.position[0], a.position[1])
                    || !unit_valid(a.heading)
                    || length(sub(a.heading, rotate_heading(w.direction, *angle))) > 0.001
                    || length(sub(
                        a.position,
                        add(w.origin, mul(a.heading, range - a.remaining)),
                    )) > 0.003
                {
                    return false;
                }
                last_index = Some(a.index);
            }
            // A whole wave is consumed on first hit; a surviving wave can
            // only lose a sibling at the arena boundary. Reject deleted
            // in-arena nonstandard fan siblings. Allow existing float geometry
            // tolerance near the boundary (incremental travel arithmetic).
            if w.pattern != WavePattern::Standard {
                for (i, &angle) in angles.iter().enumerate() {
                    if w.arrows.iter().any(|a| usize::from(a.index) == i) {
                        continue;
                    }
                    let p = add(
                        w.origin,
                        mul(rotate_heading(w.direction, angle), range - remaining),
                    );
                    const EPS: f32 = 0.003;
                    if p[0].abs() < ARENA_HALF_WIDTH + ARENA_EDGE_PAD - EPS
                        && p[1] > ARENA_Z_MIN - ARENA_EDGE_PAD + EPS
                        && p[1] < ARENA_Z_MAX + ARENA_EDGE_PAD - EPS
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn valid_rune_state(s: RuneTargetState, rune: Rune) -> bool {
    if !s.left.is_finite() {
        return false;
    }
    let periodic = |max| {
        s.stacks == 0
            && s.ticks <= max
            && if s.ticks == 0 {
                s.left == 0.0
            } else {
                s.left > 0.0 && s.left <= 1.0
            }
    };
    match rune {
        Rune::None => s == RuneTargetState::default(),
        Rune::Blood if s.ticks > 0 => periodic(3),
        Rune::Blood => {
            s.stacks <= 2
                && if s.stacks == 0 {
                    s.left == 0.0
                } else {
                    s.left > 0.0 && s.left <= 5.0
                }
        }
        Rune::Venom => periodic(4),
        Rune::Ember => periodic(3),
        Rune::Frost => s.stacks == 0 && s.ticks == 0 && (0.0..=5.0).contains(&s.left),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 0.05;
    const P: Point = [0., 0.];
    const FORWARD: Point = [0., -1.];
    fn fixture() -> GroupTraining {
        let mut g = GroupTraining::new();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        g.grace = HANDOFF_GRACE;
        g
    }
    fn attack(g: &mut GroupTraining, keys: Keys, heading: Point) -> FrameEvents {
        let mut result = g.step(DT, keys, P, heading);
        for _ in 0..15 {
            if result.player_contact.is_some() {
                return result;
            }
            result = g.step(DT, Keys::default(), P, heading);
        }
        panic!("no actual contact frame");
    }
    fn idle(g: &mut GroupTraining, n: usize) {
        for _ in 0..n {
            g.step(DT, Keys::default(), P, FORWARD);
        }
    }

    fn archer_fixture() -> GroupTraining {
        let mut g = GroupTraining::archer_core();
        g.player.player_location = P;
        g.enemies[0].position = [0., -5.0];
        g.enemies[1].position = [4., -6.0];
        g.grace = HANDOFF_GRACE;
        g
    }
    fn ranged_frame(g: &mut GroupTraining, keys: Keys, nock: Option<Point>) -> FrameEvents {
        g.begin_input(keys, FORWARD);
        g.resolve_after_move_with_release(DT, P, nock)
    }
    fn mage_fixture() -> GroupTraining {
        let mut g = archer_fixture();
        g.player = GroupTraining::mage_core().player;
        g.player.player_location = P;
        g
    }

    #[test]
    fn mage_staff_lateral_socket_aims_in_committed_cone_once() {
        // Observed real animated staff release of 35b4b90: root (0,3.8),
        // muzzle x=-1.014,z=2.946 (occasional frame cadence). Its parallel
        // root ray misses; actual muzzle->front-enemy aim must still fly/hit.
        let mut g = GroupTraining::mage_core();
        let root = g.player.player_location;
        let muzzle = [-1.014, 2.946];
        let facing = unit(sub(g.enemies[0].position, root));
        assert!(g.begin_input(
            Keys {
                light: true,
                ..Default::default()
            },
            facing
        ));
        let mut released = false;
        let mut hits = 0;
        for _ in 0..28 {
            let e = g.resolve_after_move_with_socket(DT, root, Some((muzzle, 1.458)));
            if e.release.is_some() {
                released = true;
                assert_eq!(e.hits, [0, 0]);
                assert_eq!(g.flights()[0].origin, muzzle);
                assert!((g.flights()[0].release_height - 1.458).abs() < 0.001);
                assert!(
                    length(sub(
                        g.flights()[0].direction,
                        unit(sub(g.enemies[0].position, muzzle))
                    )) < 0.001
                );
                assert!(g.validates_full_training_snapshot());
            }
            hits += e.hits[0];
        }
        assert!(released);
        assert_eq!(hits, 13);
        assert_eq!(g.enemies[1].hp, 112);
        // No target in facing cone: projectile follows original heading,
        // misses/expiries, never switches toward a target behind caster.
        let mut g = GroupTraining::mage_core();
        let root = g.player.player_location;
        let facing = [0., 1.];
        assert!(g.begin_input(
            Keys {
                light: true,
                ..Default::default()
            },
            facing
        ));
        let mut misses = 0;
        for _ in 0..40 {
            let e = g.resolve_after_move_with_socket(DT, root, Some(([0.8, root[1]], 1.2)));
            if e.release.is_some() {
                assert_eq!(g.flights()[0].direction, facing);
                assert_eq!(e.hits, [0, 0]);
            }
            assert_eq!(e.hits, [0, 0]);
            misses += e.missed_waves;
        }
        assert_eq!(misses, 1);
        assert!(g.flights().is_empty());
    }

    #[test]
    fn mage_projectiles_release_once_at_13m_s_and_spend_single_mana_cost() {
        for (shot, damage, cost) in [(Shot::Normal, 13, 0.), (Shot::Pierce, 34, 30.)] {
            let mut g = mage_fixture();
            assert_eq!(g.player.max_hp(), 85);
            assert_eq!(g.player.weapon, Weapon::RuneStaff);
            assert!(!g.validates_training_snapshot());
            let keys = Keys {
                light: shot == Shot::Normal,
                dash: shot == Shot::Pierce,
                ..Default::default()
            };
            g.begin_input(keys, FORWARD);
            assert_eq!(g.player.mana, 100. - cost);
            let mut released = None;
            let mut hits = 0;
            for _ in 0..28 {
                let prior = g.flights().first().map(|w| w.arrows[0].position);
                let e = g.resolve_after_move_with_release(DT, P, Some(P));
                if let Some((id, s)) = e.release {
                    assert_eq!(s, shot);
                    assert_eq!(e.hits, [0, 0]);
                    assert_eq!(g.flights()[0].arrows.len(), 1);
                    assert!(released.is_none());
                    released = Some(id);
                }
                if let (Some(prior), Some(w)) = (prior, g.flights().first()) {
                    assert!((length(sub(w.arrows[0].position, prior)) - 0.65).abs() < 0.001);
                }
                hits += e.hits[0];
            }
            assert!(released.is_some());
            assert_eq!(hits, damage);
            assert_eq!(g.enemies[1].hp, 112);
            assert!((g.player.mana - (100. - cost + 28. * 12. * DT).min(100.)).abs() < 0.001);
            if shot == Shot::Pierce {
                assert!(g.player.dash_left > 5.5);
            }
        }
    }

    #[test]
    fn mage_e_locks_actual_target_center_and_can_hit_both_or_miss() {
        for (move_away, expected) in [(0, [17, 17]), (1, [0, 17]), (2, [0, 0])] {
            let mut g = mage_fixture();
            g.enemies[1].position = [1.6, -5.];
            g.begin_input(
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                FORWARD,
            );
            assert_eq!(g.player.mana, 58.);
            assert_eq!(g.spell_center(), Some([0., -5.]));
            if move_away >= 1 {
                g.enemies[0].position = [5., -6.];
            }
            if move_away >= 2 {
                g.enemies[1].position = [-5., -6.];
            }
            let mut impacts = 0;
            for _ in 0..15 {
                let e = g.resolve_after_move_with_release(DT, P, Some(P));
                if let Some((center, radius)) = e.spell_impact {
                    impacts += 1;
                    assert_eq!(center, [0., -5.]);
                    assert!((radius - 3.2).abs() < 0.001);
                    assert_eq!(e.spell_hits, expected);
                } else {
                    assert_eq!(e.hits, [0, 0]);
                }
            }
            assert_eq!(impacts, 1);
            assert_eq!(g.enemies[0].hp, 96 - expected[0]);
            assert_eq!(g.enemies[1].hp, 112 - expected[1]);
            assert!(g.player.heavy_left > 8.);
        }
    }

    #[test]
    fn mage_ward_half_damage_both_attack_types_no_parry_or_mana_duplication() {
        for (i, expected) in [(0, 9), (1, 7)] {
            let mut g = fixture();
            g.player = GroupTraining::mage_core().player;
            g.player.player_location = P;
            g.grace = 0.;
            g.next_attacker = i;
            let face = [1., 0.]; // ward deliberately not directional, same as Duel
            assert_eq!(g.step(DT, Keys::default(), P, face).warning, Some(i));
            let mut blocked = false;
            for _ in 0..40 {
                let timely = g.enemies[i].elapsed >= g.enemies[i].kind.warning() - 0.20;
                let should_press = timely && g.player.parry_left == 0.;
                let e = g.step(
                    DT,
                    Keys {
                        parry: should_press,
                        ..Default::default()
                    },
                    P,
                    face,
                );
                if should_press {
                    assert!((g.player.mana - 80.6).abs() < 0.001);
                }
                if let Some(c) = e.incoming {
                    assert_eq!(c.cue, Cue::Block(expected));
                    assert_eq!(g.player.player_hp, 85 - expected);
                    assert_eq!(g.player.player.pose, Move::Parry);
                    assert!(g.player.parry_left > 4.5);
                    assert_eq!(g.enemies[i].recovery_for(), g.enemies[i].kind.recovery());
                    blocked = true;
                    break;
                }
            }
            assert!(blocked);
        }
    }

    #[test]
    fn mage_insufficient_mana_rejects_and_cancelled_area_stays_paid() {
        for keys in [
            Keys {
                dash: true,
                ..Default::default()
            },
            Keys {
                heavy: true,
                ..Default::default()
            },
            Keys {
                parry: true,
                ..Default::default()
            },
        ] {
            let mut g = mage_fixture();
            g.player.mana = 10.;
            g.begin_input(keys, FORWARD);
            assert!(g.player.player.free());
            assert_eq!(g.player.mana, 10.);
            assert!(g.spell_center().is_none());
            assert_eq!(g.player.cue, Cue::NoMana);
        }
        let mut g = mage_fixture();
        g.begin_input(
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        g.resolve_after_move_with_release(DT, P, Some(P));
        g.begin_input(
            Keys {
                dodge: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(g.player.player.pose, Move::Dodge);
        assert!(g.spell_center().is_none());
        assert!(g.player.mana < 60.);
        for _ in 0..14 {
            let e = g.resolve_after_move_with_release(DT, P, Some(P));
            assert!(e.spell_impact.is_none());
            assert_eq!(e.hits, [0, 0]);
        }
        assert!(g.player.heavy_left > 8.);
    }

    /// Authoritative action fixture: begin a genuine linked shot with the
    /// existing action engine. Advance real release timing and swept geometry
    /// at the supplied controller root, rather than injecting contact damage.
    fn marked_shot(g: &mut GroupTraining, shot: Shot, p: Point) -> (usize, u16) {
        g.player.player_location = p;
        g.player.begin_action(Move::Shoot(shot), true);
        let mut wave = None;
        for _ in 0..35 {
            let frame = g.resolve_after_move_with_release(DT, p, Some(p));
            if let Some((id, s)) = frame.release {
                assert_eq!(s, shot);
                if wave.is_none() {
                    wave = Some(id);
                }
            }
            if let Some(&(_, i, damage)) = frame.impacts.iter().find(|(id, _, _)| Some(*id) == wave)
            {
                return (i, damage);
            }
        }
        panic!("no actual leading impact");
    }

    fn archer_mark_fixture() -> GroupTraining {
        let mut g = archer_fixture();
        g.enemies[0].position = [0., -3.];
        g.enemies[1].position = [4., -4.];
        // Real two hits build Focus once each, then linked Q impacts A and
        // marks only A. No fabricated mark or fake per-enemy Duel.
        assert_eq!(marked_shot(&mut g, Shot::Normal, P), (0, 9));
        assert_eq!(marked_shot(&mut g, Shot::Normal, P), (0, 9));
        assert_eq!(g.player.archer_focus_hits, 2);
        assert_eq!(marked_shot(&mut g, Shot::Pierce, P), (0, 57));
        assert_eq!(g.player.archer_focus_hits, 0);
        assert_eq!(g.player.archer_mark_left, 0.);
        assert_eq!(g.enemies[0].marks.archer_left, 4.);
        assert_eq!(g.enemies[1].marks.archer_left, 0.);
        g
    }

    #[test]
    fn oath_mage_real_q_flight_charges_e_radius_and_two_contacts() {
        let mut g = mage_fixture();
        g.player.talents = Talents::from_query("32768");
        g.enemies[0].position = [0., -3.];
        assert_eq!(marked_shot(&mut g, Shot::Pierce, P).0, 0);
        assert!(g.player.talent_combo_left > 0.);
        assert!((g.player.heavy_radius() - 4.1).abs() < 0.001);
        assert_eq!(g.player.mana_cost_e(), 30.);
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            idle(&mut g, 1);
        }
        assert!(g.player.player.free());
        g.grace = HANDOFF_GRACE;
        let positions = [[0., -1.3], [0., 2.6]];
        for i in 0..20 {
            for (e, p) in g.enemies.iter_mut().zip(positions) {
                e.position = p;
            }
            let frame = g.step(
                DT,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some((_, radius)) = frame.spell_impact {
                assert!((radius - 4.1).abs() < 0.001);
                assert!(frame.spell_hits.iter().all(|&x| x > 0));
                assert_eq!(g.player.talent_combo_left, 0.);
                assert_eq!(g.player.mana_cost_e(), 42.);
                return;
            }
        }
        panic!("no actual charged E");
    }

    #[test]
    fn oath_mark_cooldown_is_target_local_and_real_swept_hit() {
        let mut g = archer_mark_fixture();
        g.player.talents = Talents::from_query("16384");
        g.player.dash_left = 6.;
        let mut other = g.clone();
        let start = g.player.combat_time;
        assert_eq!(marked_shot(&mut g, Shot::Volley, P).0, 0);
        let elapsed = g.player.combat_time - start;
        assert!((g.player.dash_left - (6. - elapsed - 2.5)).abs() < 0.001);
        assert!(g.enemies[0].marks.archer_left == 0.);
        let start = other.player.combat_time;
        assert_eq!(marked_shot(&mut other, Shot::Volley, [4., -2.]), (1, 14));
        assert!((other.player.dash_left - (6. - (other.player.combat_time - start))).abs() < 0.001);
        assert!(other.enemies[0].marks.archer_left > 0.);
    }

    #[test]
    fn actual_archer_group_q_marks_a_not_b_and_e_consumes_only_struck_mark() {
        let mut g = archer_mark_fixture();
        let mut other = g.clone();
        let hp = g.enemies[0].hp;
        let (target, damage) = marked_shot(&mut g, Shot::Volley, P);
        assert_eq!(target, 0);
        // A has 21 HP after real X/X/Q, so its boosted leading hit is capped.
        assert_eq!(damage, hp);
        assert_eq!(g.enemies[0].pose, EnemyPose::Down);
        assert_eq!(g.enemies[0].marks.archer_left, 0.);
        assert!(!g.won());
        // The controller can move to B; committed Q already hit A. Nearest
        // geometry changes target, not the original victim's mark.
        let p = [4., -2.];
        let before = other.player.combat_time;
        let (target, damage) = marked_shot(&mut other, Shot::Volley, p);
        assert_eq!((target, damage), (1, 14));
        assert!(
            (other.enemies[0].marks.archer_left - (4. - (other.player.combat_time - before))).abs()
                < 0.0001
        );
        assert_eq!(other.enemies[1].marks.archer_left, 0.);
        assert_eq!(other.player.archer_mark_left, 0.);
        assert_eq!(other.enemies[0].hp, hp);
        assert!(other.validates_full_training_snapshot());
        let mark = other.enemies[0].marks.archer_left;
        let before = other.player.combat_time;
        let mut followups = Vec::new();
        for _ in 0..15 {
            let frame = other.resolve_after_move_with_release(DT, p, Some(p));
            followups.extend(frame.impacts);
        }
        assert_eq!(followups.len(), 2);
        assert!(followups.iter().all(|(_, _, d)| *d == 14));
        assert!(
            (other.enemies[0].marks.archer_left - (mark - (other.player.combat_time - before)))
                .abs()
                < 0.0001
        );
        assert_eq!(other.player.archer_mark_left, 0.);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn v4_archer_group_preserves_independent_mark_and_never_uses_sentinel() {
        let g = archer_mark_fixture();
        assert!(g.validates_full_training_snapshot());
        let serialized = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&serialized).unwrap();
        assert!(restored.validates_full_training_snapshot());
        assert_eq!(restored.enemies[0].marks.archer_left, 4.);
        assert_eq!(restored.enemies[1].marks.archer_left, 0.);
        let p = [4., -2.];
        let mut baseline = g.clone();
        assert_eq!(
            marked_shot(&mut restored, Shot::Volley, p),
            marked_shot(&mut baseline, Shot::Volley, p)
        );
        assert_eq!(
            serde_json::to_value(&restored).unwrap(),
            serde_json::to_value(&baseline).unwrap()
        );
        // Explicitly reject V2, a marked sentinel, malformed target timers,
        // and a mark assigned to a non-Archer class.
        let mut bad = g.clone();
        bad.version = 2;
        assert!(!bad.validates_full_training_snapshot());
        let mut bad = g.clone();
        bad.player.archer_mark_left = 4.;
        assert!(!bad.validates_full_training_snapshot());
        let mut bad = g.clone();
        bad.enemies[0].marks.archer_left = 4.01;
        assert!(!bad.validates_full_training_snapshot());
        let mut bad = g.clone();
        bad.enemies[0].marks.archer_left = f32::NAN;
        assert!(!bad.validates_full_training_snapshot());
        let mut bad = GroupTraining::mage_core();
        bad.enemies[0].marks.archer_left = 4.;
        assert!(!bad.validates_full_training_snapshot());
        let mut bad = g.clone();
        bad.enemies[0].marks.crimson_left = 1.;
        assert!(!bad.validates_full_training_snapshot());
    }

    fn ultimate_fixture(class: FighterClass) -> GroupTraining {
        let mut g = GroupTraining::new_class(class).with_test_ultimate();
        g.player.player_location = P;
        g.enemies[0].position = [-0.7, -1.7];
        g.enemies[1].position = [0.7, -1.7];
        // Real active recovery fixture delays the next hostile strike long
        // enough to observe the authored F contacts; no synthetic damage.
        g.enemies[0].recover(1.15, false);
        g.active = Some(0);
        g.next_attacker = 1;
        g.grace = 0.;
        g
    }

    fn ultimate_frame(g: &mut GroupTraining) -> FrameEvents {
        assert!(g.begin_input(Keys::default(), [0., 1.]));
        let p = g.controller_position([0., 0.], DT);
        g.resolve_after_move_with_release(DT, p, Some(p))
    }

    fn armored_f_fixture(build: ArmoredUltimateBuild) -> GroupTraining {
        let mut g = build.group();
        g.player.player_location = P;
        g.enemies[0].position = [-0.7, -1.7];
        g.enemies[1].position = [0.7, -1.7];
        g.enemies[0].start_shield_guard(P);
        // Ordinary completed Sweeper recovery gives a real interval for F;
        // neither body is marked as a boss, mini, or special parry state.
        g.enemies[1].recover(g.enemies[1].kind.recovery(), true);
        g.active = Some(1);
        g.next_attacker = 0;
        g.grace = 0.;
        assert!(build.validates(&g));
        g
    }

    fn first_armored_f_pulse(g: &mut GroupTraining) -> FrameEvents {
        for _ in 0..45 {
            let f = ultimate_frame(g);
            if f.ultimate_pulses != 0 {
                return f;
            }
        }
        panic!("real armored F pulse never emitted");
    }

    #[test]
    fn armored_samurai_f_front_block_side_and_open_hit_no_armor_multiplier() {
        let build = ArmoredUltimateBuild::Standard(FighterClass::Samurai);
        let mut g = armored_f_fixture(build);
        assert!(g.activate_test_ultimate());
        assert!(!g.activate_test_ultimate());
        let first = first_armored_f_pulse(&mut g);
        assert_eq!(first.ultimate_pulses, 1);
        assert_eq!(first.ultimate_hits, [0, 42]);
        assert_eq!(g.enemies[0].hp, 124);
        assert_eq!(g.enemies[1].hp, 70);
        assert!(matches!(g.enemies[0].shield, ShieldStance::Guard(_)));
        let mut seen = 1;
        for _ in 0..30 {
            let f = ultimate_frame(&mut g);
            assert_eq!(seen & f.ultimate_pulses, 0);
            seen |= f.ultimate_pulses;
            assert_eq!(f.ultimate_hits[0], 0);
            if g.player.player.free() {
                break;
            }
        }
        assert_eq!(seen, 0b111);
        assert_eq!(g.enemies[0].hp, 124);
        assert_eq!(g.enemies[1].hp, 0);
        assert!(!g.won());
        assert!(g.player.ultimate_used);
        assert!(!g.player.ultimate_available);
        assert!(!g.activate_test_ultimate());
        assert!(build.validates(&g));
        let mut side = armored_f_fixture(build);
        // Model the player having walked around the genuinely locked Guard
        // heading. Its stance remains active, but actual bearing is rear.
        side.enemies[0].heading = mul(side.enemies[0].heading, -1.);
        assert!(side.activate_test_ultimate());
        let first = first_armored_f_pulse(&mut side);
        assert_eq!(first.ultimate_hits, [42, 42]);
        assert!(matches!(side.enemies[0].shield, ShieldStance::Guard(_)));
        let mut open = armored_f_fixture(build);
        // Exact existing guard-break transition, then a real F pulse while
        // its local Open timer is still active. No fake boss +25% damage.
        open.enemies[0].break_shield_guard();
        assert!(open.activate_test_ultimate());
        let first = first_armored_f_pulse(&mut open);
        assert_eq!(first.ultimate_hits, [42, 42]);
        assert!(matches!(open.enemies[0].shield, ShieldStance::Open(_)));
        assert!(build.validates(&open));
    }

    #[test]
    fn armored_f_talent_and_quake_overhead_exception_use_actual_geometry() {
        for (build, damage) in [
            (ArmoredUltimateBuild::SamuraiPierce, 29),
            (ArmoredUltimateBuild::Standard(FighterClass::Barbarian), 124),
            (ArmoredUltimateBuild::Standard(FighterClass::Archer), 40),
            (ArmoredUltimateBuild::Standard(FighterClass::Mage), 35),
        ] {
            let mut g = armored_f_fixture(build);
            assert!(g.activate_test_ultimate());
            // All classes have actual spatial checks; the frontal shield is
            // ignored by the piercing talent, quake and overhead casts.
            let first = first_armored_f_pulse(&mut g);
            assert_eq!(first.ultimate_pulses, 1);
            assert_eq!(first.ultimate_hits[0], damage);
            assert!(first.ultimate_hits[1] > 0);
            assert!(g.player.ultimate_used);
            assert!(build.validates(&g));
        }
    }

    #[test]
    fn armored_f_real_incoming_interruption_spends_charge_no_pulse() {
        let build = ArmoredUltimateBuild::Standard(FighterClass::Samurai);
        let mut g = armored_f_fixture(build);
        g.enemies[1].enter(EnemyPose::Windup);
        g.enemies[1].elapsed = g.enemies[1].kind.warning() - 0.20;
        assert!(g.activate_test_ultimate());
        let mut incoming = None;
        for _ in 0..8 {
            let f = ultimate_frame(&mut g);
            assert_eq!(f.ultimate_pulses, 0);
            assert_eq!(f.ultimate_hits, [0, 0]);
            if let Some(c) = f.incoming {
                incoming = Some(c.cue);
                break;
            }
        }
        assert!(matches!(incoming, Some(Cue::Hurt(_))));
        assert_eq!(g.player.ultimate_landed, 0);
        assert_eq!(g.enemies.map(|e| e.hp), [124, 112]);
        assert!(g.player.ultimate_used);
        assert!(!g.activate_test_ultimate());
        assert!(build.validates(&g));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn armored_f_front_blocked_pulse_restore_no_replay_and_strict_profile() {
        let build = ArmoredUltimateBuild::Standard(FighterClass::Samurai);
        let mut g = armored_f_fixture(build);
        assert!(g.activate_test_ultimate());
        assert_eq!(first_armored_f_pulse(&mut g).ultimate_hits, [0, 42]);
        let raw = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
        assert!(build.validates(&restored));
        assert!(!ArmoredUltimateBuild::SamuraiPierce.validates(&restored));
        assert!(!restored.validates_snapshot_config(Rune::None, true));
        assert!(GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Samurai, true).is_none());
        assert!(!restored.activate_test_ultimate());
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.player.ultimate_landed = 0;
        assert!(!build.validates(&bad));
        let mut seen = 1;
        for _ in 0..30 {
            let a = ultimate_frame(&mut g);
            let b = ultimate_frame(&mut restored);
            assert_eq!(a.ultimate_pulses, b.ultimate_pulses);
            assert_eq!(a.ultimate_hits, b.ultimate_hits);
            assert_eq!(seen & b.ultimate_pulses, 0);
            seen |= b.ultimate_pulses;
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
            assert!(build.validates(&restored));
            if restored.player.player.free() {
                break;
            }
        }
        assert_eq!(seen, 0b111);
        assert_eq!(restored.enemies.map(|e| e.hp), [124, 0]);
        assert!(!restored.won());
    }

    #[test]
    fn actual_group_f_all_classes_reach_both_and_consume_one_charge_at_timed_pulses() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut g = ultimate_fixture(class);
            assert!(g.activate_test_ultimate());
            assert!(!g.activate_test_ultimate());
            let center = g.player.ultimate_center;
            let heading = g.facing;
            let mut hit_frames = Vec::new();
            assert_eq!(g.enemies[0].hp, 96);
            assert_eq!(g.enemies[1].hp, 112);
            assert!(g.player.ultimate_used);
            assert!(!g.player.ultimate_available);
            assert!(g.validates_snapshot_config(Rune::None, true));
            assert!(!g.validates_full_training_snapshot());
            for _ in 0..50 {
                let f = ultimate_frame(&mut g);
                assert_eq!(g.player.ultimate_center, center);
                if matches!(g.player.player.pose, Move::Ultimate(_)) {
                    assert_eq!(g.facing, heading);
                }
                if f.ultimate_pulses != 0 {
                    for (i, (at, _)) in class.ultimate_times().iter().enumerate() {
                        if f.ultimate_pulses & (1 << i) != 0 {
                            assert!(g.player.combat_time >= *at);
                            assert!(g.player.combat_time < *at + DT + 0.001);
                        }
                    }
                    hit_frames.push((g.player.combat_time, f.ultimate_pulses, f.ultimate_hits));
                } else {
                    assert_eq!(f.ultimate_hits, [0, 0]);
                }
                if g.won() {
                    break;
                }
            }
            assert!(g.won(), "{:?} {:?}", class, hit_frames);
            assert!(hit_frames[0].0 >= class.ultimate_times()[0].0);
            let total = hit_frames
                .iter()
                .fold([0u16, 0], |a, (_, _, h)| [a[0] + h[0], a[1] + h[1]]);
            assert_eq!(total, [96, 112], "{class:?} {hit_frames:?}");
            assert_eq!(g.player.target_hp, MAX_TARGET_HP);
            assert!(!g.activate_test_ultimate());
            assert!(g.validates_snapshot_config(Rune::None, true));
            if class == FighterClass::Samurai {
                assert!(length(g.player.player_location) > 0.1, "actual F lunge");
            }
        }
    }

    #[test]
    fn actual_group_f_spatial_misses_and_incoming_interrupt_never_refund_charge() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut g = ultimate_fixture(class);
            // B is committed far away, or behind the actual Samurai cone.
            g.enemies[0].enter(EnemyPose::Approach);
            g.enemies[1].position = if class == FighterClass::Samurai {
                [0., 2.]
            } else {
                [6.7, -7.]
            };
            g.enemies[1].recover(1.15, false);
            g.active = Some(1);
            g.next_attacker = 0;
            assert!(g.activate_test_ultimate());
            for _ in 0..45 {
                ultimate_frame(&mut g);
            }
            assert_eq!(g.enemies[1].hp, 112, "{class:?} outside actual geometry");
            assert!(g.player.ultimate_used);
            assert!(!g.player.ultimate_available);
        }
        // Locked ground center must not track either victim after cast.
        let mut miss = ultimate_fixture(FighterClass::Archer);
        assert!(miss.activate_test_ultimate());
        let center = miss.player.ultimate_center;
        miss.enemies[0].position = [6.7, -7.];
        miss.enemies[1].position = [-6.7, -7.];
        let mut missed_pulses = 0u8;
        for _ in 0..45 {
            let frame = ultimate_frame(&mut miss);
            missed_pulses |= frame.ultimate_pulses;
            assert_eq!(frame.ultimate_hits, [0, 0]);
        }
        assert_eq!(missed_pulses, 0b1111);
        assert_eq!(miss.player.ultimate_center, center);
        assert_eq!(miss.enemies[0].hp, 96);
        assert_eq!(miss.enemies[1].hp, 112);
        assert!(miss.player.ultimate_used);

        let mut g = ultimate_fixture(FighterClass::Samurai);
        g.enemies[0].position = [0., -1.3];
        g.enemies[0].heading = [0., 1.];
        g.enemies[0].enter(EnemyPose::Windup);
        g.enemies[0].elapsed = g.enemies[0].kind.warning() - 0.02;
        assert!(g.activate_test_ultimate());
        // Both actual incoming thrust and our first pulse become due this
        // frame. The real enemy contact wins and cancels F.
        g.player.player.elapsed = 0.41;
        let frame = ultimate_frame(&mut g);
        assert!(matches!(frame.incoming.map(|c| c.cue), Some(Cue::Hurt(_))));
        assert_eq!(frame.ultimate_pulses, 0);
        assert_eq!(frame.ultimate_hits, [0, 0]);
        assert_eq!(g.player.ultimate_landed, 0);
        assert!(g.player.ultimate_used);
        assert!(!g.activate_test_ultimate());
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn v4_group_active_ultimate_restore_does_not_repeat_pulse_or_charge() {
        let mut g = ultimate_fixture(FighterClass::Archer);
        assert!(g.activate_test_ultimate());
        while g.player.ultimate_landed == 0 {
            ultimate_frame(&mut g);
        }
        assert_eq!(g.player.ultimate_landed, 1);
        assert!(g.validates_snapshot_config(Rune::None, true));
        let snapshot = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&snapshot).unwrap();
        assert!(restored.validates_snapshot_config(Rune::None, true));
        assert!(!restored.activate_test_ultimate());
        let mut seen = 1;
        for _ in 0..40 {
            let a = ultimate_frame(&mut g);
            let b = ultimate_frame(&mut restored);
            assert_eq!(a.ultimate_pulses, b.ultimate_pulses);
            assert_eq!(a.ultimate_hits, b.ultimate_hits);
            assert_eq!(seen & b.ultimate_pulses, 0);
            seen |= b.ultimate_pulses;
            assert_eq!(
                serde_json::to_value(&g).unwrap(),
                serde_json::to_value(&restored).unwrap()
            );
            assert!(restored.validates_snapshot_config(Rune::None, true));
            if g.won() {
                break;
            }
        }
        assert!(restored.won());
        let good: GroupTraining = serde_json::from_str(&snapshot).unwrap();
        let mut bad = good.clone();
        bad.player.ultimate_landed = 2;
        assert!(!bad.validates_snapshot_config(Rune::None, true));
        let mut bad = good.clone();
        bad.player.ultimate_landed = 0;
        assert!(!bad.validates_snapshot_config(Rune::None, true));
        let mut bad = good.clone();
        bad.player.ultimate_used = false;
        assert!(!bad.validates_snapshot_config(Rune::None, true));
        let mut bad = good.clone();
        bad.player.ultimate_available = true;
        assert!(!bad.validates_snapshot_config(Rune::None, true));
        assert!(!good.validates_snapshot_config(Rune::None, false));
    }

    #[test]
    fn curated_amber_uses_shared_factory_class_health_and_actual_dodge_cost() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let build = CuratedGroupBuild::Amber(class);
            let full = GroupTraining::curated(build, None).unwrap();
            let expected_hp = match class {
                FighterClass::Samurai => 100,
                FighterClass::Barbarian => 120,
                FighterClass::Archer => 90,
                FighterClass::Mage => 85,
            };
            assert_eq!(full.player.start_hp, expected_hp);
            assert_eq!(full.player.player_hp, expected_hp);
            let entry = Some(expected_hp - 11);
            let mut g = GroupTraining::curated(build, entry).unwrap();
            let mut normal = build.player(entry).unwrap();
            assert_eq!(g.player.start_hp, expected_hp - 11);
            assert_eq!(g.player.player_hp, expected_hp - 11);
            assert!(g.validates_curated_snapshot(build, entry));
            assert!(!g.validates_curated_snapshot(build, None));
            assert!(!g.validates_full_training_snapshot());
            assert!(GroupTraining::curated(build, Some(0)).is_none());
            assert!(GroupTraining::curated(build, Some(expected_hp + 1)).is_none());
            let keys = Keys {
                dodge: true,
                ..Default::default()
            };
            normal.input(keys);
            assert!(g.begin_input(keys, FORWARD));
            assert_eq!(g.player.stamina, 81.);
            assert_eq!(g.player.stamina, normal.stamina);
            assert_eq!(g.player.dodge_left, normal.dodge_left);
            let p = g.controller_position([0., 0.], DT);
            let frame = g.resolve_after_move(DT, p);
            assert_eq!(frame.hits, [0, 0]);
            normal.tick(DT, 5., 1.);
            assert_eq!(g.player.stamina, normal.stamina);
            assert_eq!(g.player.dodge_left, normal.dodge_left);
            assert!(g.validates_curated_snapshot(build, entry));
        }
    }

    fn curated_melee_fixture(build: CuratedGroupBuild) -> GroupTraining {
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        g.grace = HANDOFF_GRACE;
        g
    }

    // Actual buffered input and committed contact frames with controlled
    // target geometry. Neither combo progress nor mark timers are injected.
    fn crimson_chain(g: &mut GroupTraining, miss_middle: bool, block_middle: bool) -> [u16; 2] {
        let mut hits = [0; 2];
        let mut contacts = 0;
        for _ in 0..80 {
            let third = matches!(g.player.player.pose, Move::Light(3));
            let middle = matches!(g.player.player.pose, Move::Light(2));
            let (front, back) = if third { (1, 0) } else { (0, 1) };
            g.enemies[front].position = if middle && miss_middle {
                [0., -5.]
            } else {
                [0., -1.22]
            };
            g.enemies[back].position = [0., 1.35];
            if block_middle && middle {
                g.enemies[0].start_shield_guard(P);
            }
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            let f = g.step(
                DT,
                Keys {
                    light: true,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            for i in 0..2 {
                hits[i] += f.hits[i];
            }
            if let Some(PlayerContact {
                cue: Cue::Light(n, _),
                ..
            }) = f.player_contact
            {
                contacts += 1;
                if n == 1 {
                    assert!(f.hits[0] > 0);
                }
                if n == 2 && block_middle {
                    assert_eq!(f.shield_blocks, [1, 0]);
                    assert_eq!(f.hits, [0, 0]);
                }
                if n == 2 && miss_middle {
                    assert_eq!(f.hits, [0, 0]);
                    assert_eq!(f.shield_blocks, [0, 0]);
                }
                if n == 3 {
                    assert_eq!(contacts, 3);
                    return hits;
                }
            }
        }
        panic!("actual three-contact combo not reached");
    }

    #[test]
    fn crimson_actual_group_chain_marks_finishing_victim_and_e_consumes_only_local_mark() {
        let build = CuratedGroupBuild::CrimsonSamurai;
        let mut g = curated_melee_fixture(build);
        assert_eq!(crimson_chain(&mut g, false, false), [40, 34]);
        assert_eq!(g.player.combo_hits, 3);
        assert_eq!(g.enemies[0].marks.crimson_left, 0.);
        assert_eq!(g.enemies[1].marks.crimson_left, 6.);
        assert!(g.validates_curated_snapshot(build, Some(71)));
        assert!(!g.validates_full_training_snapshot());
        // After the combo, a real E hits both; Forge2 and Echo each apply
        // to the proper base, and the shared Q refund is applied only once.
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            g.enemies[0].position = [0., -1.22];
            g.enemies[1].position = [0., 1.35];
            g.grace = HANDOFF_GRACE;
            idle(&mut g, 1);
        }
        g.player.dash_left = 6.;
        let time = g.player.combat_time;
        let e = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(e.hits, [16, 24]);
        assert_eq!(g.enemies[1].marks.crimson_left, 0.);
        assert_eq!(g.player.mark_left, 0.);
        assert!((6. - g.player.dash_left - (g.player.combat_time - time) - 1.5).abs() < 0.001);
        assert!(g.validates_curated_snapshot(build, Some(71)));
    }

    #[test]
    fn crimson_actual_missed_or_blocked_light_breaks_combo_and_heavy_miss_preserves_mark() {
        let build = CuratedGroupBuild::CrimsonSamurai;
        let mut missed = curated_melee_fixture(build);
        crimson_chain(&mut missed, true, false);
        assert_eq!(missed.enemies[1].marks.crimson_left, 0.);
        assert_eq!(missed.player.combo_hits, 0);
        let mut blocked = armored_melee_fixture(build);
        // Start open so X1 connects; X2 gets the explicit front guard.
        blocked.enemies[0].shield = ShieldStance::Neutral;
        crimson_chain(&mut blocked, false, true);
        assert_eq!(blocked.enemies[1].marks.crimson_left, 0.);
        assert_eq!(blocked.player.combo_hits, 0);
        let mut g = curated_melee_fixture(build);
        crimson_chain(&mut g, false, false);
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            g.grace = HANDOFF_GRACE;
            idle(&mut g, 1);
        }
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 5.5];
        g.grace = HANDOFF_GRACE;
        let e = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(e.hits, [16, 0]);
        assert!(g.enemies[1].marks.crimson_left > 0.);
        for _ in 0..130 {
            g.enemies[0].position = [0., -5.5];
            g.enemies[1].position = [0., 5.5];
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            idle(&mut g, 1);
        }
        assert_eq!(g.enemies[1].marks.crimson_left, 0.);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn crimson_marked_roundtrip_trusted_profile_only() {
        let build = CuratedGroupBuild::CrimsonSamurai;
        let mut g = curated_melee_fixture(build);
        crimson_chain(&mut g, false, false);
        let mut restored: GroupTraining =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert!(!restored
            .validates_curated_snapshot(CuratedGroupBuild::ExecutionFocusSamurai, Some(71)));
        for _ in 0..4 {
            idle(&mut g, 1);
            idle(&mut restored, 1);
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
        }
        let mut bad: GroupTraining =
            serde_json::from_str(&serde_json::to_string(&restored).unwrap()).unwrap();
        bad.enemies[1].marks.crimson_left = 6.01;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            for v in [&mut g, &mut restored] {
                v.enemies[0].position = [0., -1.22];
                v.enemies[1].position = [0., 1.35];
                v.grace = HANDOFF_GRACE;
                idle(v, 1);
            }
        }
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        assert_eq!(attack(&mut g, keys, FORWARD).hits, [16, 24]);
        assert_eq!(attack(&mut restored, keys, FORWARD).hits, [16, 24]);
        assert_eq!(
            serde_json::to_string(&g).unwrap(),
            serde_json::to_string(&restored).unwrap()
        );
        assert!(restored.validates_curated_snapshot(build, Some(71)));
    }

    fn oath_parried_fixture() -> GroupTraining {
        let mut g = curated_melee_fixture(CuratedGroupBuild::OathSamurai);
        g.active = Some(0);
        g.next_attacker = 1;
        g.grace = 0.;
        g.enemies[0].heading = [0., 1.];
        g.enemies[0].enter(EnemyPose::Windup);
        g.enemies[0].elapsed = g.enemies[0].kind.warning() - 0.20;
        let mut incoming = None;
        for i in 0..6 {
            let f = g.step(
                DT,
                Keys {
                    parry: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(c) = f.incoming {
                incoming = Some(c.cue);
                break;
            }
        }
        assert_eq!(incoming, Some(Cue::Parry));
        assert!(g.enemies[0].oath_open());
        assert!(!g.enemies[1].oath_open());
        assert!(g.validates_curated_snapshot(CuratedGroupBuild::OathSamurai, Some(71)));
        g
    }

    fn oath_e_after_parry(g: &mut GroupTraining) -> FrameEvents {
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            idle(g, 1);
        }
        assert!(g.enemies[0].oath_open());
        let time = g.player.combat_time;
        g.player.dash_left = 6.;
        let e = attack(
            g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert!((6. - g.player.dash_left - (g.player.combat_time - time) - 1.5).abs() < 0.001);
        e
    }

    #[test]
    fn oath_real_parry_opens_only_actual_victim_and_e_uses_one_refund() {
        let mut g = oath_parried_fixture();
        // Same base15-Echo3+forge4=16; parried A x1.5, closed B x0.8.
        assert_eq!(oath_e_after_parry(&mut g).hits, [24, 12]);
        assert_eq!(g.player.target.pose, Move::Idle);
        assert!(g.validates_curated_snapshot(CuratedGroupBuild::OathSamurai, Some(71)));
        assert!(!g.validates_full_training_snapshot());
        // A genuine ordinary interruption/attack recovery is not Countered.
        for contacted in [false, true] {
            let mut enemy = Enemy::new(EnemyKind::Guard, [0., -1.22]);
            enemy.recover(enemy.kind.recovery(), contacted);
            assert!(!enemy.oath_open());
        }
    }

    #[test]
    fn oath_actual_front_block_and_miss_do_not_refund_and_breaking_e_is_closed() {
        let build = CuratedGroupBuild::OathSamurai;
        let mut g = armored_melee_fixture(build);
        g.player.heavy_left = 6.;
        let time = g.player.combat_time;
        let x = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(x.hits, [0, 0]);
        assert_eq!(x.shield_blocks, [1, 0]);
        assert!((6. - g.player.heavy_left - (g.player.combat_time - time)).abs() < 0.001);
        let mut m = curated_melee_fixture(build);
        m.enemies[0].position = [0., -5.5];
        m.enemies[1].position = [0., 5.5];
        m.player.dash_left = 6.;
        let e = attack(
            &mut m,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(e.hits, [0, 0]);
        assert!((6. - m.player.dash_left - m.player.combat_time).abs() < 0.001);
        let mut g = armored_melee_fixture(build);
        let e = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        // The break is after the damage; it cannot retroactively buff E.
        assert_eq!(e.hits, [5, 12]);
        assert_eq!(e.shield_breaks, [1, 0]);
        assert!(g.enemies[0].oath_open());
        assert!(!g.enemies[1].oath_open());
        assert!(g.validates_armored_snapshot(build, Some(71)));
        let x = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(x.hits, [33, 0]);
        assert_eq!(x.shield_blocks, [0, 0]);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn oath_parried_actual_snapshot_roundtrip_rejects_wrong_profile_and_impossible_recovery() {
        let build = CuratedGroupBuild::OathSamurai;
        let mut g = oath_parried_fixture();
        let raw = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert!(!restored
            .validates_curated_snapshot(CuratedGroupBuild::ExecutionFocusSamurai, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.enemies[0].recovery_for = 1.14;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        assert_eq!(oath_e_after_parry(&mut g).hits, [24, 12]);
        assert_eq!(oath_e_after_parry(&mut restored).hits, [24, 12]);
        assert_eq!(
            serde_json::to_string(&g).unwrap(),
            serde_json::to_string(&restored).unwrap()
        );
    }

    fn relic_evade_fixture(armored: bool) -> GroupTraining {
        let build = CuratedGroupBuild::CrownSamurai;
        let mut g = if armored {
            armored_melee_fixture(build)
        } else {
            curated_melee_fixture(build)
        };
        g.active = Some(1);
        g.next_attacker = 0;
        g.grace = 0.;
        g.enemies[1].enter(EnemyPose::Windup);
        g.enemies[1].heading = [0., -1.];
        g.enemies[1].elapsed = g.enemies[1].kind.warning() - 0.20;
        let mut incoming = None;
        for i in 0..6 {
            let f = g.step(
                DT,
                Keys {
                    dodge: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(c) = f.incoming {
                incoming = Some(c.cue);
                break;
            }
        }
        assert_eq!(incoming, Some(Cue::DodgeAvoided));
        assert_eq!(g.player.boss_relic_left, 5.);
        assert_eq!(g.player.player_hp, 71);
        g
    }

    // Keep deterministic fixture geometry while the actual action/cooldown
    // clock advances. No state/cast/mark/cooldown injection during the wait.
    fn relic_wait(g: &mut GroupTraining, ready: impl Fn(&GroupTraining) -> bool, far: bool) {
        for _ in 0..260 {
            if ready(g) {
                return;
            }
            g.enemies[0].position = if far { [0., -5.5] } else { [0., -1.22] };
            g.enemies[1].position = if far { [0., 5.5] } else { [0., 1.35] };
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            idle(g, 1);
        }
        panic!("real relic timer/action did not reach expected state");
    }

    #[test]
    fn crown_real_group_evade_arms_once_missed_and_blocked_x_do_not_consume() {
        let build = CuratedGroupBuild::CrownSamurai;
        let mut g = relic_evade_fixture(false);
        relic_wait(&mut g, |v| v.player.player.free(), false);
        g.enemies[0].position = [0., -5.5];
        g.enemies[1].position = [0., 5.5];
        let miss = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(miss.hits, [0, 0]);
        assert!(g.player.boss_relic_left > 0.);
        relic_wait(&mut g, |v| v.player.player.free(), true);
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        g.player.dash_left = 6.;
        g.player.heavy_left = 7.;
        let time = g.player.combat_time;
        let x = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(x.hits, [30, 0]);
        assert_eq!(g.player.boss_relic_left, 0.);
        let elapsed = g.player.combat_time - time;
        assert!((6. - g.player.dash_left - elapsed - 2.).abs() < 0.001);
        assert!((7. - g.player.heavy_left - elapsed - 2.).abs() < 0.001);
        relic_wait(&mut g, |v| v.player.player.free(), false);
        let x = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            [0., 1.],
        );
        assert_eq!(x.hits, [0, 20]);
        assert_eq!(g.player.boss_relic_left, 0.);
        assert!(g.validates_curated_snapshot(build, Some(71)));
        let mut blocked = relic_evade_fixture(true);
        relic_wait(&mut blocked, |v| v.player.player.free(), false);
        let x = attack(
            &mut blocked,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(x.shield_blocks, [1, 0]);
        assert_eq!(x.hits, [0, 0]);
        assert!(blocked.player.boss_relic_left > 0.);
        assert!(blocked.validates_armored_snapshot(build, Some(71)));
    }

    fn eclipse_q_fixture() -> GroupTraining {
        let mut g = curated_melee_fixture(CuratedGroupBuild::EclipseSamurai);
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    dash: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [31, 0]
        );
        assert_eq!(g.player.boss_last_skill, 1);
        assert_eq!(g.player.boss_relic_left, 10.);
        g
    }

    #[test]
    fn eclipse_real_q_e_two_targets_share_bonus_and_same_skill_never_refreshes() {
        let build = CuratedGroupBuild::EclipseSamurai;
        let mut g = eclipse_q_fixture();
        relic_wait(
            &mut g,
            |v| v.player.player.free() && v.player.dash_left <= 0.,
            true,
        );
        let left = g.player.boss_relic_left;
        assert!(left > 0.);
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    dash: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [31, 0]
        );
        assert!(g.player.boss_relic_left < left);
        assert_eq!(g.player.boss_last_skill, 1);
        relic_wait(&mut g, |v| v.player.player.free(), false);
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [29, 29]
        );
        assert_eq!(g.player.boss_last_skill, 2);
        assert_eq!(g.player.boss_relic_left, 10.);
        assert!(g.validates_curated_snapshot(build, Some(71)));
        let next = g.step(DT, Keys::default(), P, FORWARD);
        assert_eq!(next.hits, [0, 0]);
        assert!(g.player.boss_relic_left < 10.);
        let mut g = eclipse_q_fixture();
        relic_wait(&mut g, |v| v.player.player.free(), true);
        let miss = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(miss.hits, [0, 0]);
        assert_eq!(g.player.boss_last_skill, 1);
        assert!(g.player.boss_relic_left < 10.);
        relic_wait(
            &mut g,
            |v| {
                v.player.player.free()
                    && v.player.heavy_left <= 0.
                    && v.player.boss_relic_left == 0.
            },
            true,
        );
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [15, 15]
        );
        assert_eq!(g.player.boss_last_skill, 2);
        assert_eq!(g.player.boss_relic_left, 10.);
    }

    #[test]
    fn eclipse_actual_archer_leading_volley_then_followups_have_no_extra_bonus() {
        let build = CuratedGroupBuild::EclipseArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -5.0];
        g.enemies[1].position = [4., -6.0];
        g.grace = HANDOFF_GRACE;
        let mut q = Vec::new();
        for i in 0..30 {
            q.extend(
                ranged_frame(
                    &mut g,
                    Keys {
                        dash: i == 0,
                        ..Default::default()
                    },
                    Some(P),
                )
                .impacts,
            );
        }
        assert_eq!(q.len(), 1);
        assert_eq!((q[0].1, q[0].2), (0, 43));
        assert_eq!(g.player.boss_last_skill, 1);
        assert!(g.player.boss_relic_left > 0.);
        relic_wait(&mut g, |v| v.player.player.free(), true);
        g.enemies[0].position = [4., -6.];
        g.enemies[1].position = [0., -5.];
        g.grace = HANDOFF_GRACE;
        let mut hits = Vec::new();
        for i in 0..45 {
            let before = g.player.boss_relic_left;
            let f = ranged_frame(
                &mut g,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if !f.impacts.is_empty() {
                if hits.is_empty() {
                    assert_eq!(g.player.boss_relic_left, 10.);
                } else {
                    assert!(g.player.boss_relic_left < before);
                }
                hits.extend(f.impacts);
            }
        }
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(1, 28), (1, 14), (1, 14)]
        );
        assert_eq!(g.player.boss_last_skill, 2);
        assert!(g.player.boss_relic_left < 10.);
        assert!(g.validates_curated_snapshot(build, Some(71)));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn boss_relic_actual_earned_windows_roundtrip_trusted_only() {
        for (build, g) in [
            (CuratedGroupBuild::CrownSamurai, relic_evade_fixture(false)),
            (CuratedGroupBuild::EclipseSamurai, eclipse_q_fixture()),
        ] {
            let raw = serde_json::to_string(&g).unwrap();
            let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
            assert!(restored.validates_curated_snapshot(build, Some(71)));
            let wrong = if matches!(build, CuratedGroupBuild::CrownSamurai) {
                CuratedGroupBuild::EclipseSamurai
            } else {
                CuratedGroupBuild::CrownSamurai
            };
            assert!(!restored.validates_curated_snapshot(wrong, Some(71)));
            let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
            bad.player.boss_relic_left = 11.;
            assert!(!bad.validates_curated_snapshot(build, Some(71)));
            let mut real = g;
            for v in [&mut real, &mut restored] {
                relic_wait(v, |v| v.player.player.free(), false);
            }
            let keys = if matches!(build, CuratedGroupBuild::CrownSamurai) {
                Keys {
                    light: true,
                    ..Default::default()
                }
            } else {
                Keys {
                    heavy: true,
                    ..Default::default()
                }
            };
            let a = attack(&mut real, keys, FORWARD);
            let b = attack(&mut restored, keys, FORWARD);
            assert_eq!(a.hits, b.hits);
            assert!(a.hits.iter().any(|&v| v > 0));
            assert_eq!(
                serde_json::to_string(&real).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(71)));
        }
    }

    // Actual charged Mirror E, with a muzzle near the arena boundary. Side
    // siblings leave the padded arena before the central ray can reach a foe;
    // this is a genuine partially surviving wave, not a fabricated snapshot.
    fn mirror_partial_wave() -> GroupTraining {
        let build = CuratedGroupBuild::MirrorArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        g.active = Some(1);
        g.next_attacker = 0;
        g.grace = 0.;
        g.enemies[1].heading = [0., -1.];
        g.enemies[1].enter(EnemyPose::Windup);
        g.enemies[1].elapsed = g.enemies[1].kind.warning() - 0.20;
        let mut incoming = None;
        for i in 0..6 {
            let f = g.step(
                DT,
                Keys {
                    dodge: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(c) = f.incoming {
                incoming = Some(c.cue);
                break;
            }
        }
        assert_eq!(incoming, Some(Cue::DodgeAvoided));
        assert!(g.player.relic_ready);
        let p = [ARENA_HALF_WIDTH - 0.15, 3.8];
        let place = |g: &mut GroupTraining| {
            g.enemies[0].position = [p[0], -2.0];
            g.enemies[1].position = [2.5, -4.0];
        };
        for _ in 0..20 {
            if g.player.player.free() {
                break;
            }
            place(&mut g);
            g.step(DT, Keys::default(), p, FORWARD);
        }
        g.player.player_location = p;
        place(&mut g);
        g.player.dash_left = 6.;
        let mut released = false;
        for i in 0..45 {
            place(&mut g);
            g.begin_input(
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                FORWARD,
            );
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            if f.release.is_some() {
                assert_eq!(f.release, Some((1, Shot::Volley)));
                assert_eq!(g.flights[0].pattern, WavePattern::WideVolley);
                assert_eq!(g.flights[0].arrows.len(), 5);
                released = true;
            }
            assert!(f.impacts.is_empty());
            if let Some(w) = g.flights.first() {
                if w.arrows.len() < 5 {
                    assert!(released && w.arrows.len() > 0);
                    assert!(g.player.relic_ready);
                    assert!(g.validates_curated_snapshot(build, Some(71)));
                    return g;
                }
            }
        }
        panic!("never obtained actual partial five-arrow wave");
    }

    #[test]
    fn mirror_actual_partial_wide_wave_preserves_angle_indices_and_spends_one_leading_proc() {
        let build = CuratedGroupBuild::MirrorArcher;
        let mut g = mirror_partial_wave();
        let w = &g.flights[0];
        assert_eq!(w.pattern, WavePattern::WideVolley);
        assert!(w.arrows.len() < 5);
        let p = g.player.player_location;
        let time = g.player.combat_time;
        let left = g.player.dash_left;
        let mut hits = Vec::new();
        for _ in 0..45 {
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            hits.extend(f.impacts);
            if hits.len() == 3 {
                break;
            }
        }
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(0, 27), (0, 11), (0, 11)]
        );
        assert!(!g.player.relic_ready);
        assert!((left - g.player.dash_left - (g.player.combat_time - time) - 1.5).abs() < 0.001);
        assert_eq!(g.enemies[0].hp, 96 - 49);
        assert_eq!(g.enemies[1].hp, 112);
        assert!(g.validates_curated_snapshot(build, Some(71)));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn mirror_wide_partial_and_spent_charge_followup_checkpoint_restore_exactly() {
        let build = CuratedGroupBuild::MirrorArcher;
        let mut g = mirror_partial_wave();
        let raw = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert!(!restored.validates_curated_snapshot(CuratedGroupBuild::EclipseArcher, Some(71)));
        for pattern in [WavePattern::Standard, WavePattern::BackstepNormal] {
            let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
            bad.flights[0].pattern = pattern;
            assert!(!bad.validates_curated_snapshot(build, Some(71)));
        }
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        let count = bad.flights[0].arrows.len();
        bad.flights[0].arrows.retain(|a| a.index != 2);
        assert_eq!(bad.flights[0].arrows.len(), count - 1);
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].arrows[0].index = 5;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].arrows[0].heading = [1., 0.];
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].shot = Shot::Normal;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let p = g.player.player_location;
        let mut spent_followup = false;
        let mut hits = Vec::new();
        for _ in 0..45 {
            let a = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            let b = restored.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            assert_eq!(a.impacts, b.impacts);
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(71)));
            hits.extend(b.impacts);
            if !spent_followup
                && !restored.player.relic_ready
                && restored
                    .flights
                    .iter()
                    .any(|w| w.followup && w.pattern == WavePattern::WideVolley)
            {
                // The original charge is already spent; later wide waves
                // must still restore their immutable release geometry.
                let again = serde_json::to_string(&restored).unwrap();
                restored = serde_json::from_str(&again).unwrap();
                assert!(restored.validates_curated_snapshot(build, Some(71)));
                spent_followup = true;
            }
            if hits.len() == 3 {
                break;
            }
        }
        assert!(spent_followup);
        assert_eq!(
            hits.iter().map(|(_, _, d)| *d).collect::<Vec<_>>(),
            vec![27, 11, 11]
        );
    }

    // Actual C -> buffered X using the real movement/action/release engine.
    // Near the padded boundary one side arrow exits before contact; the
    // immutable three-angle release must survive with two genuine siblings.
    fn backstep_partial_wave() -> GroupTraining {
        let build = CuratedGroupBuild::BackstepArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        let x = ARENA_HALF_WIDTH - 0.15;
        let mut p = [x, 1.0];
        g.player.player_location = p;
        let place = |g: &mut GroupTraining| {
            g.enemies[0].position = [x, -2.7];
            g.enemies[1].position = [x - 1.15, -2.7];
        };
        place(&mut g);
        g.grace = HANDOFF_GRACE;
        g.player.heavy_left = 6.;
        let mut requested = false;
        let mut released = false;
        let mut linked = false;
        for i in 0..50 {
            place(&mut g);
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            let light = !requested
                && g.player.player.pose == Move::Backstep
                && g.player.player.elapsed >= 0.20;
            if light {
                requested = true;
            }
            assert!(g.begin_input(
                Keys {
                    parry: i == 0,
                    light,
                    ..Default::default()
                },
                FORWARD
            ));
            if g.player.player.pose == Move::Shoot(Shot::Normal) {
                assert!(g.player.player.linked);
                assert_eq!(g.player.player.arrow_fan, 3);
                linked = true;
            }
            p = g.controller_position([0., 0.], DT);
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            if f.release.is_some() {
                assert_eq!(f.release, Some((1, Shot::Normal)));
                assert!(linked && requested);
                assert_eq!(g.flights[0].pattern, WavePattern::BackstepNormal);
                assert_eq!(g.flights[0].arrows.len(), 3);
                assert!(g.flights[0].linked);
                assert!(p[1] > 2.5, "actual backstep moved the root");
                released = true;
            }
            assert!(f.impacts.is_empty());
            if let Some(w) = g.flights.first() {
                if w.arrows.len() < 3 {
                    assert!(released && w.arrows.len() == 2);
                    assert!(g.validates_curated_snapshot(build, Some(71)));
                    return g;
                }
            }
        }
        panic!("real backstep talent X did not produce partial fan");
    }

    #[test]
    fn backstep_talent_actual_three_arrow_release_one_contact_and_shared_focus_once() {
        let build = CuratedGroupBuild::BackstepArcher;
        let mut g = backstep_partial_wave();
        assert_eq!(g.player.archer_focus_hits, 0);
        let time = g.player.combat_time;
        let left = g.player.heavy_left;
        let p = g.player.player_location;
        let mut hits = Vec::new();
        for _ in 0..24 {
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            hits.extend(f.impacts);
        }
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].2, 11);
        let victim = hits[0].1;
        let other = 1 - victim;
        assert_eq!(g.enemies[victim].hp, g.enemies[victim].kind.max_hp() - 11);
        assert_eq!(g.enemies[other].hp, g.enemies[other].kind.max_hp());
        assert_eq!(g.player.archer_focus_hits, 1);
        assert!((left - g.player.heavy_left - (g.player.combat_time - time) - 0.65).abs() < 0.001);
        assert!(g.flights.is_empty());
        assert!(g.validates_curated_snapshot(build, Some(71)));
        // Talent-equipped ordinary X (not linked from C) still releases one.
        let mut plain = GroupTraining::curated(build, Some(71)).unwrap();
        plain.player.player_location = P;
        plain.enemies[0].position = [0., -5.0];
        plain.enemies[1].position = [4., -6.0];
        plain.grace = HANDOFF_GRACE;
        let mut emitted = false;
        for i in 0..30 {
            let f = ranged_frame(
                &mut plain,
                Keys {
                    light: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if f.release.is_some() {
                assert_eq!(plain.flights[0].pattern, WavePattern::Standard);
                assert_eq!(plain.flights[0].arrows.len(), 1);
                emitted = true;
                break;
            }
        }
        assert!(emitted);
        assert!(plain.validates_curated_snapshot(build, Some(71)));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn backstep_fan_partial_restore_requires_link_talent_and_exact_surviving_geometry() {
        let build = CuratedGroupBuild::BackstepArcher;
        let mut g = backstep_partial_wave();
        let raw = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert_eq!(restored.player.player.arrow_fan, 3);
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.player.player.linked = false;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        assert!(!restored.validates_curated_snapshot(CuratedGroupBuild::EclipseArcher, Some(71)));
        for pattern in [WavePattern::Standard, WavePattern::WideVolley] {
            let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
            bad.flights[0].pattern = pattern;
            assert!(!bad.validates_curated_snapshot(build, Some(71)));
        }
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].linked = false;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].shot = Shot::Pierce;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].arrows[0].index = 3;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].arrows.retain(|a| a.index != 1);
        assert_eq!(bad.flights[0].arrows.len(), 1);
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let p = g.player.player_location;
        let mut hits = Vec::new();
        for _ in 0..24 {
            let a = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            let b = restored.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            assert_eq!(a.impacts, b.impacts);
            hits.extend(b.impacts);
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(71)));
        }
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].2, 11);
        assert_eq!(restored.player.archer_focus_hits, 1);
    }

    fn talent_volley_partial_wave() -> GroupTraining {
        let build = CuratedGroupBuild::BackstepVolleyArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -3.];
        g.enemies[1].position = [4., -4.];
        g.grace = HANDOFF_GRACE;
        // Real X -> Q input link and actual swept arrow impact on A. The
        // mark is earned by the linked contact, never injected into a target.
        let mut requested = false;
        let mut linked = false;
        let mut marked = false;
        for i in 0..50 {
            let dash = !requested
                && g.player.player.pose == Move::Shoot(Shot::Normal)
                && g.player.player.elapsed >= 0.10;
            if dash {
                requested = true;
            }
            assert!(g.begin_input(
                Keys {
                    light: i == 0,
                    dash,
                    ..Default::default()
                },
                FORWARD
            ));
            if g.player.player.pose == Move::Shoot(Shot::Pierce) {
                assert!(g.player.player.linked);
                linked = true;
            }
            let f = g.resolve_after_move_with_socket(DT, P, Some((P, 1.2)));
            if g.enemies[0].marks.archer_left > 0. {
                assert!(requested && linked);
                assert!(f.impacts.iter().any(|(_, i, _)| *i == 0));
                marked = true;
                break;
            }
        }
        assert!(marked);
        assert_eq!(g.enemies[1].marks.archer_left, 0.);
        assert!(g.player.dash_left > 0.);
        // Retreat to controlled fixture geometry for the actual C -> E. A
        // stays marked far out of the volley; B is the unmarked real target.
        let x = ARENA_HALF_WIDTH - 0.15;
        let mut p = [x, 1.0];
        let place = |g: &mut GroupTraining| {
            g.enemies[0].position = [-5.5, -4.];
            g.enemies[1].position = [x, -2.7];
        };
        for _ in 0..20 {
            if g.player.player.free() {
                break;
            }
            place(&mut g);
            g.step(DT, Keys::default(), p, FORWARD);
        }
        g.player.player_location = p;
        place(&mut g);
        g.grace = HANDOFF_GRACE;
        let a_hp = g.enemies[0].hp;
        let mut requested = false;
        let mut released = false;
        let mut linked = false;
        for i in 0..60 {
            place(&mut g);
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            let heavy = !requested
                && g.player.player.pose == Move::Backstep
                && g.player.player.elapsed >= 0.20;
            if heavy {
                requested = true;
            }
            assert!(g.begin_input(
                Keys {
                    parry: i == 0,
                    heavy,
                    ..Default::default()
                },
                FORWARD
            ));
            if g.player.player.pose == Move::Shoot(Shot::Volley) {
                assert!(g.player.player.linked);
                assert_eq!(g.player.player.arrow_fan, 5);
                linked = true;
            }
            p = g.controller_position([0., 0.], DT);
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            if f.release.is_some() {
                assert_eq!(f.release.unwrap().1, Shot::Volley);
                assert!(linked && requested);
                assert_eq!(
                    g.flights.last().unwrap().pattern,
                    WavePattern::BackstepVolley
                );
                assert_eq!(g.flights.last().unwrap().arrows.len(), 5);
                assert!(g.flights.last().unwrap().linked);
                assert!(p[1] > 2.5, "actual backstep moved before E");
                released = true;
            }
            assert!(f.impacts.is_empty());
            if let Some(w) = g.flights.first() {
                if w.arrows.len() < 5 {
                    assert!(released && w.arrows.len() > 0);
                    assert_eq!(g.enemies[0].hp, a_hp);
                    assert!(g.enemies[0].marks.archer_left > 0.);
                    assert!(g.validates_curated_snapshot(build, Some(71)));
                    return g;
                }
            }
        }
        panic!("real backstep talent E did not produce partial fan");
    }

    #[test]
    fn backstep_talent_actual_e_five_arrows_leading_target_mark_not_transferred() {
        let build = CuratedGroupBuild::BackstepVolleyArcher;
        let mut g = talent_volley_partial_wave();
        let p = g.player.player_location;
        let time = g.player.combat_time;
        let left = g.player.dash_left;
        let a_hp = g.enemies[0].hp;
        let mut hits = Vec::new();
        for _ in 0..45 {
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            hits.extend(f.impacts);
            if hits.len() == 3 {
                break;
            }
        }
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(1, 15), (1, 11), (1, 11)]
        );
        assert_eq!(g.enemies[0].hp, a_hp);
        assert!(g.enemies[0].marks.archer_left > 0.);
        assert_eq!(g.enemies[1].marks.archer_left, 0.);
        assert!((left - g.player.dash_left - (g.player.combat_time - time) - 1.5).abs() < 0.001);
        assert!(g.validates_curated_snapshot(build, Some(71)));
        // Equipped talent alone never widens unlinked E.
        let mut plain = GroupTraining::curated(build, Some(71)).unwrap();
        plain.player.player_location = P;
        plain.enemies[0].position = [0., -5.];
        plain.enemies[1].position = [4., -6.];
        plain.grace = HANDOFF_GRACE;
        let mut release = false;
        for i in 0..30 {
            let f = ranged_frame(
                &mut plain,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if f.release.is_some() {
                assert_eq!(plain.flights[0].pattern, WavePattern::Standard);
                assert_eq!(plain.flights[0].arrows.len(), 3);
                release = true;
                break;
            }
        }
        assert!(release);
        assert!(plain.validates_curated_snapshot(build, Some(71)));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn backstep_volley_partial_restore_distinct_from_mirror_and_requires_talent_link() {
        let build = CuratedGroupBuild::BackstepVolleyArcher;
        let mut g = talent_volley_partial_wave();
        let raw = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert!(!restored.validates_curated_snapshot(CuratedGroupBuild::BackstepArcher, Some(71)));
        assert!(!restored.validates_curated_snapshot(CuratedGroupBuild::MirrorArcher, Some(71)));
        for pattern in [
            WavePattern::Standard,
            WavePattern::WideVolley,
            WavePattern::BackstepNormal,
        ] {
            let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
            bad.flights[0].pattern = pattern;
            assert!(!bad.validates_curated_snapshot(build, Some(71)));
        }
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].linked = false;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].shot = Shot::Normal;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.flights[0].arrows[0].index = 5;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        let n = bad.flights[0].arrows.len();
        bad.flights[0].arrows.retain(|a| a.index != 2);
        assert_eq!(bad.flights[0].arrows.len(), n - 1);
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        assert_eq!(restored.player.player.arrow_fan, 5);
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.player.player.linked = false;
        assert!(!bad.validates_curated_snapshot(build, Some(71)));
        let p = g.player.player_location;
        let mut hits = Vec::new();
        for _ in 0..45 {
            let a = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            let b = restored.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            assert_eq!(a.impacts, b.impacts);
            hits.extend(b.impacts);
            assert_eq!(
                serde_json::to_string(&g).unwrap(),
                serde_json::to_string(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(71)));
            if hits.len() == 3 {
                break;
            }
        }
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(1, 15), (1, 11), (1, 11)]
        );
        assert!(restored.enemies[0].marks.archer_left > 0.);
    }

    fn oath_ranged_armored_fixture(build: CuratedGroupBuild) -> GroupTraining {
        let mut g = GroupTraining::armored_curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.6];
        g.enemies[1].position = [4., -4.];
        g.enemies[0].start_shield_guard(P);
        g.grace = HANDOFF_GRACE;
        g
    }

    fn oath_actual_shot(g: &mut GroupTraining, keys: Keys) -> FrameEvents {
        for i in 0..45 {
            let f = ranged_frame(g, if i == 0 { keys } else { Keys::default() }, Some(P));
            if !f.impacts.is_empty() || !f.blocked_waves.is_empty() {
                return f;
            }
        }
        panic!("real ranged contact not reached");
    }

    fn oath_actual_guard_break(build: CuratedGroupBuild) -> GroupTraining {
        let mut g = oath_ranged_armored_fixture(build);
        g.player.heavy_left = 6.;
        let t = g.player.combat_time;
        let x = oath_actual_shot(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
        );
        assert_eq!(x.hits, [0, 0]);
        assert_eq!(x.shield_blocks, [1, 0]);
        assert!(x.impacts.is_empty());
        assert!((6. - g.player.heavy_left - (g.player.combat_time - t)).abs() < 0.001);
        assert_eq!(g.player.archer_focus_hits, 0);
        let t = g.player.combat_time;
        let left = g.player.heavy_left;
        let q = oath_actual_shot(
            &mut g,
            Keys {
                dash: true,
                ..Default::default()
            },
        );
        // Q is still a closed stance at contact: Archer (43+forge4)*4/5*65%=24;
        // Mage (34+forge4)*4/5*100%=30. No retroactive open bonus.
        let expected = if g.player.class == FighterClass::Archer {
            24
        } else {
            30
        };
        assert_eq!(q.hits, [expected, 0]);
        assert_eq!(q.shield_breaks, [1, 0]);
        assert!((left - g.player.heavy_left - (g.player.combat_time - t) - 1.5).abs() < 0.001);
        assert_eq!(g.enemies[0].shield, ShieldStance::Open(SHIELD_OPEN_TIME));
        assert!(g.validates_armored_snapshot(build, Some(71)));
        g
    }

    #[test]
    fn ranged_oath_actual_front_block_pierce_break_and_only_actual_open_victim_gets_bonus() {
        for build in [CuratedGroupBuild::OathArcher, CuratedGroupBuild::OathMage] {
            let mut g = oath_actual_guard_break(build);
            let mut other = g.clone();
            let t = g.player.combat_time;
            let left = g.player.heavy_left;
            let x = oath_actual_shot(
                &mut g,
                Keys {
                    light: true,
                    ..Default::default()
                },
            );
            let expected = if g.player.class == FighterClass::Archer {
                20
            } else {
                27
            };
            assert_eq!(x.hits, [expected, 0]);
            assert_eq!(x.shield_blocks, [0, 0]);
            assert!(matches!(g.enemies[0].shield, ShieldStance::Open(_)));
            assert!((left - g.player.heavy_left - (g.player.combat_time - t) - 0.65).abs() < 0.001);
            assert!(g.validates_armored_snapshot(build, Some(71)));
            // Same actual open shield, but a different, closed body takes the
            // next real projectile. Never apply the open stance across targets.
            other.enemies[0].position = [4., -4.];
            other.enemies[1].position = [0., -1.6];
            let x = oath_actual_shot(
                &mut other,
                Keys {
                    light: true,
                    ..Default::default()
                },
            );
            let closed = if other.player.class == FighterClass::Archer {
                8
            } else {
                12
            };
            assert_eq!(x.hits, [0, closed]);
            assert!(matches!(other.enemies[0].shield, ShieldStance::Open(_)));
            assert!(other.validates_armored_snapshot(build, Some(71)));
        }
    }

    #[test]
    fn ranged_oath_actual_volley_followups_no_second_oath_or_echo() {
        let build = CuratedGroupBuild::OathArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -5.];
        g.enemies[1].position = [4., -6.];
        g.grace = HANDOFF_GRACE;
        g.player.dash_left = 6.;
        let mut hits = Vec::new();
        for i in 0..45 {
            hits.extend(
                ranged_frame(
                    &mut g,
                    Keys {
                        heavy: i == 0,
                        ..Default::default()
                    },
                    Some(P),
                )
                .impacts,
            );
        }
        // First E14-Echo3+forge4=15; closed Oath12. Followups E14-Echo3
        // only, exactly as normal Duel: no second forge/Oath/crit/resource.
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(0, 12), (0, 11), (0, 11)]
        );
        assert!((6. - g.player.dash_left - g.player.combat_time - 1.5).abs() < 0.001);
        assert_eq!(g.enemies[1].hp, 112);
        assert!(g.validates_curated_snapshot(build, Some(71)));
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn ranged_oath_open_shield_live_shot_restore_is_exact() {
        for build in [CuratedGroupBuild::OathArcher, CuratedGroupBuild::OathMage] {
            let mut g = oath_actual_guard_break(build);
            let mut released = false;
            for i in 0..30 {
                let f = ranged_frame(
                    &mut g,
                    Keys {
                        light: i == 0,
                        ..Default::default()
                    },
                    Some(P),
                );
                assert!(f.impacts.is_empty());
                if f.release.is_some() {
                    released = true;
                    break;
                }
            }
            assert!(released && !g.flights.is_empty());
            assert!(matches!(g.enemies[0].shield, ShieldStance::Open(_)));
            let raw = serde_json::to_string(&g).unwrap();
            let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
            assert!(restored.validates_armored_snapshot(build, Some(71)));
            assert!(!restored.validates_armored_snapshot(
                CuratedGroupBuild::Amber(restored.player.class),
                Some(71)
            ));
            let mut hits = Vec::new();
            for _ in 0..20 {
                let a = ranged_frame(&mut g, Keys::default(), Some(P));
                let b = ranged_frame(&mut restored, Keys::default(), Some(P));
                assert_eq!(a.impacts, b.impacts);
                hits.extend(b.impacts);
                assert_eq!(
                    serde_json::to_string(&g).unwrap(),
                    serde_json::to_string(&restored).unwrap()
                );
                assert!(restored.validates_armored_snapshot(build, Some(71)));
                if !hits.is_empty() {
                    break;
                }
            }
            let expected = if restored.player.class == FighterClass::Archer {
                20
            } else {
                27
            };
            assert_eq!(
                hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
                vec![(0, expected)]
            );
        }
    }

    // Actual configured combined profile. Charge (if requested) is earned
    // by a real incoming Sweeper contact avoided in a legal roll window.
    // Real C then buffered E commits the same five-angle action in both
    // cases; Mirror's production precedence is captured at commitment.
    fn combined_fan_fixture(charged: bool) -> (GroupTraining, GroupTraining) {
        let build = CuratedGroupBuild::MirrorBackstepArcher;
        let mut g = GroupTraining::curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        if charged {
            g.active = Some(1);
            g.next_attacker = 0;
            g.grace = 0.;
            g.enemies[1].heading = [0., -1.];
            g.enemies[1].enter(EnemyPose::Windup);
            g.enemies[1].elapsed = g.enemies[1].kind.warning() - 0.20;
            let mut incoming = None;
            for i in 0..6 {
                let f = g.step(
                    DT,
                    Keys {
                        dodge: i == 0,
                        ..Default::default()
                    },
                    P,
                    FORWARD,
                );
                if let Some(c) = f.incoming {
                    incoming = Some(c.cue);
                    break;
                }
            }
            assert_eq!(incoming, Some(Cue::DodgeAvoided));
            assert!(g.player.relic_ready);
        }
        let x = ARENA_HALF_WIDTH - 0.15;
        let mut p = [x, 1.0];
        let place = |g: &mut GroupTraining| {
            g.enemies[0].position = [x, -2.7];
            g.enemies[1].position = [2.5, -4.];
        };
        for _ in 0..20 {
            if g.player.player.free() {
                break;
            }
            place(&mut g);
            g.step(DT, Keys::default(), p, FORWARD);
        }
        assert_eq!(g.player.relic_ready, charged);
        g.player.player_location = p;
        place(&mut g);
        g.player.dash_left = 6.;
        let pattern = if charged {
            WavePattern::WideVolley
        } else {
            WavePattern::BackstepVolley
        };
        let mut requested = false;
        let mut released = false;
        let mut pre = None;
        for i in 0..60 {
            place(&mut g);
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            let heavy = !requested
                && g.player.player.pose == Move::Backstep
                && g.player.player.elapsed >= 0.20;
            if heavy {
                requested = true;
            }
            assert!(g.begin_input(
                Keys {
                    parry: i == 0,
                    heavy,
                    ..Default::default()
                },
                FORWARD
            ));
            p = g.controller_position([0., 0.], DT);
            let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
            if g.player.player.pose == Move::Shoot(Shot::Volley) {
                assert!(g.player.player.linked);
                assert_eq!(g.player.player.arrow_fan, 5);
                assert_eq!(g.combined_volley, Some(pattern));
                if pre.is_none() {
                    assert!(f.release.is_none());
                    assert_eq!(g.player.relic_ready, charged);
                    assert!(g.validates_curated_snapshot(build, Some(71)));
                    pre = Some(g.clone());
                }
            }
            if f.release.is_some() {
                assert!(requested);
                assert_eq!(g.flights.last().unwrap().pattern, pattern);
                assert_eq!(g.flights.last().unwrap().arrows.len(), 5);
                released = true;
            }
            assert!(f.impacts.is_empty());
            if let Some(w) = g.flights.first() {
                if w.arrows.len() < 5 {
                    assert!(released && w.arrows.len() > 0);
                    assert!(g.validates_curated_snapshot(build, Some(71)));
                    return (pre.unwrap(), g);
                }
            }
        }
        panic!("real combined C/E partial volley never emitted");
    }

    #[test]
    fn combined_mirror_backstep_actual_charge_wins_precedence_or_uncharged_talent_wide() {
        let build = CuratedGroupBuild::MirrorBackstepArcher;
        for charged in [false, true] {
            let (_, mut g) = combined_fan_fixture(charged);
            let p = g.player.player_location;
            let t = g.player.combat_time;
            let left = g.player.dash_left;
            let pattern = g.combined_volley.unwrap();
            let mut hits = Vec::new();
            let mut followups_after_spent = 0;
            for _ in 0..45 {
                let f = g.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
                assert!(g.flights.iter().all(|w| w.pattern == pattern));
                if !g.player.relic_ready && g.flights.iter().any(|w| w.followup) {
                    followups_after_spent += 1;
                }
                hits.extend(f.impacts);
                if hits.len() == 3 && g.player.player.free() {
                    break;
                }
            }
            let first = if charged { 27 } else { 15 };
            assert_eq!(
                hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
                vec![(0, first), (0, 11), (0, 11)]
            );
            assert!(followups_after_spent > 0);
            assert!(!g.player.relic_ready);
            assert!((left - g.player.dash_left - (g.player.combat_time - t) - 1.5).abs() < 0.001);
            assert_eq!(g.enemies[0].hp, 96 - first - 22);
            assert_eq!(g.enemies[1].hp, 112);
            assert_eq!(g.combined_volley, None);
            assert!(g.validates_curated_snapshot(build, Some(71)));
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn combined_fan_pre_release_partial_and_spent_charge_restore_keeps_exact_source() {
        let build = CuratedGroupBuild::MirrorBackstepArcher;
        for charged in [false, true] {
            let (pre, partial) = combined_fan_fixture(charged);
            let source = pre.combined_volley.unwrap();
            let other = if charged {
                WavePattern::BackstepVolley
            } else {
                WavePattern::WideVolley
            };
            let mut pre_bad = pre.clone();
            pre_bad.combined_volley = Some(other);
            assert!(!pre_bad.validates_curated_snapshot(build, Some(71)));
            let mut missing = pre.clone();
            missing.combined_volley = None;
            assert!(!missing.validates_curated_snapshot(build, Some(71)));
            let mut bad = partial.clone();
            bad.flights[0].pattern = other;
            assert!(!bad.validates_curated_snapshot(build, Some(71)));
            for mut original in [pre, partial] {
                let raw = serde_json::to_string(&original).unwrap();
                let mut restored: GroupTraining = serde_json::from_str(&raw).unwrap();
                assert!(restored.validates_curated_snapshot(build, Some(71)));
                assert!(
                    !restored.validates_curated_snapshot(CuratedGroupBuild::MirrorArcher, Some(71))
                );
                assert!(!restored
                    .validates_curated_snapshot(CuratedGroupBuild::BackstepVolleyArcher, Some(71)));
                let p = original.player.player_location;
                let mut hits = Vec::new();
                let mut spent_restored = false;
                for _ in 0..50 {
                    let a = original.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
                    let b = restored.resolve_after_move_with_socket(DT, p, Some((p, 1.2)));
                    assert_eq!(a.impacts, b.impacts);
                    hits.extend(b.impacts);
                    assert_eq!(
                        serde_json::to_string(&original).unwrap(),
                        serde_json::to_string(&restored).unwrap()
                    );
                    assert!(restored.validates_curated_snapshot(build, Some(71)));
                    assert!(restored.flights.iter().all(|w| w.pattern == source));
                    if !spent_restored
                        && !restored.player.relic_ready
                        && restored.flights.iter().any(|w| w.followup)
                    {
                        let state = serde_json::to_string(&restored).unwrap();
                        restored = serde_json::from_str(&state).unwrap();
                        assert!(restored.validates_curated_snapshot(build, Some(71)));
                        spent_restored = true;
                    }
                    if hits.len() == 3 && restored.player.player.free() {
                        break;
                    }
                }
                assert!(spent_restored);
                assert_eq!(restored.combined_volley, None);
                assert_eq!(
                    hits.iter().map(|(_, _, d)| *d).collect::<Vec<_>>(),
                    vec![if charged { 27 } else { 15 }, 11, 11]
                );
            }
        }
    }

    #[test]
    fn curated_execution_forge_and_echo_affect_two_real_targets_once() {
        for (build, normal_e) in [
            (CuratedGroupBuild::ExecutionFocusSamurai, 15),
            (CuratedGroupBuild::ExecutionFocusBarbarian, 18),
        ] {
            let mut g = curated_melee_fixture(build);
            let mut normal = build.player(Some(71)).unwrap();
            g.player.dash_left = 6.;
            normal.dash_left = 6.;
            normal.target_wait = 10.;
            let keys = Keys {
                heavy: true,
                ..Default::default()
            };
            normal.input(keys);
            let e = attack(&mut g, keys, FORWARD);
            for _ in 0..(g.player.combat_time / DT).round() as usize {
                normal.tick(DT, 1.3, 1.);
            }
            // Default class E, Echo -3, forge2 +4. One echo refund.
            let expected = normal_e + 1;
            assert_eq!(e.hits, [expected, expected]);
            assert_eq!(normal.target_hp, MAX_TARGET_HP - expected);
            assert_eq!(g.player.dash_left, normal.dash_left);
            assert!((6. - g.player.dash_left - g.player.combat_time - 1.5).abs() < 0.001);
            assert_eq!(g.player.stamina, normal.stamina);
            assert_eq!(g.player.heavy_left, normal.heavy_left);
            assert_eq!(g.player.relic_hits, 0);
            assert_eq!(g.player.start_hp, 71);
            assert!(g.validates_curated_snapshot(build, Some(71)));
            assert!(!g.validates_full_training_snapshot());
        }
    }

    #[test]
    fn curated_archer_elemental_whitelist_uses_actual_factory_and_valid_runes() {
        for rune in [Rune::Blood, Rune::Venom, Rune::Ember, Rune::Frost] {
            let build = CuratedGroupBuild::ArcherElemental(rune);
            let mut g = GroupTraining::curated(build, Some(73)).unwrap();
            assert_eq!(g.player.class, FighterClass::Archer);
            assert_eq!(g.player.weapon, Weapon::Recurve);
            assert_eq!(g.player.rune, rune);
            assert_eq!(g.player.start_hp, 73);
            assert!(g.validates_curated_snapshot(build, Some(73)));
            g.player.player_location = P;
            g.enemies[0].position = [0., -3.];
            g.enemies[1].position = [4., -4.];
            assert_eq!(marked_shot(&mut g, Shot::Normal, P), (0, 9));
            assert_eq!(g.enemies[1].rune, RuneTargetState::default());
            assert!(g.validates_curated_snapshot(build, Some(73)));
            if rune == Rune::Blood {
                assert_eq!(g.enemies[0].rune.stacks, 1);
            }
            if rune == Rune::Venom {
                assert_eq!(g.enemies[0].rune.ticks, 4);
            }
        }
        assert!(
            GroupTraining::curated(CuratedGroupBuild::ArcherElemental(Rune::None), None).is_none()
        );
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn curated_two_target_e_restore_keeps_exact_same_cast_budget() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let mut g = curated_melee_fixture(build);
        g.player.dash_left = 6.;
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        g.step(DT, keys, P, FORWARD);
        for _ in 0..4 {
            let e = g.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(e.hits, [0, 0]);
        }
        assert!(g.validates_curated_snapshot(build, Some(71)));
        let mut restored: GroupTraining =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        let mut damage = [0u16; 2];
        for _ in 0..20 {
            let a = g.step(DT, Keys::default(), P, FORWARD);
            let b = restored.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(a.hits, b.hits);
            assert_eq!(
                serde_json::to_value(&g).unwrap(),
                serde_json::to_value(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(71)));
            for (i, d) in damage.iter_mut().enumerate() {
                *d += b.hits[i];
            }
        }
        assert_eq!(damage, [16, 16]);
        assert!((6. - restored.player.dash_left - restored.player.combat_time - 1.5).abs() < 0.001);
        assert_eq!(restored.player.start_hp, 71);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn curated_expected_factory_identity_rejects_all_altered_immutable_fields() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let g = curated_melee_fixture(build);
        let snap = serde_json::to_string(&g).unwrap();
        let restored: GroupTraining = serde_json::from_str(&snap).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(71)));
        assert!(!restored.validates_curated_snapshot(build, Some(72)));
        assert!(!restored
            .validates_curated_snapshot(CuratedGroupBuild::ExecutionFocusBarbarian, Some(71)));
        assert!(!restored
            .validates_curated_snapshot(CuratedGroupBuild::Amber(FighterClass::Samurai), Some(71)));
        let v = serde_json::to_value(&g).unwrap();
        for (field, replacement) in [
            ("gear", serde_json::json!("Oath")),
            ("class", serde_json::json!("Archer")),
            ("technique", serde_json::json!("CrimsonMark")),
            ("weapon", serde_json::json!("Storm")),
            ("armor", serde_json::json!("Guard")),
            (
                "kit",
                serde_json::json!({"head":"Guard","hands":"Plain","feet":"Plain"}),
            ),
            ("cards", serde_json::json!(0)),
            ("boss_relic", serde_json::json!("Crown")),
            ("rune", serde_json::json!("Frost")),
            ("talents", serde_json::json!(3072)),
            ("forge_weapon", serde_json::json!(3)),
            ("forge_armor", serde_json::json!(1)),
            ("start_hp", serde_json::json!(72)),
            ("cycle", serde_json::json!(1)),
            ("practice_phase", serde_json::json!(2)),
            ("stalker", serde_json::json!(true)),
            ("elite", serde_json::json!(true)),
            ("boss", serde_json::json!(true)),
            ("shield", serde_json::json!(true)),
            ("mage", serde_json::json!(true)),
            ("chapter2", serde_json::json!(true)),
            ("queen", serde_json::json!(true)),
            ("mini", serde_json::json!(true)),
            ("ultimate_available", serde_json::json!(true)),
        ] {
            let mut bad = v.clone();
            bad["player"][field] = replacement;
            let bad: GroupTraining = serde_json::from_value(bad).unwrap();
            assert!(
                !bad.validates_curated_snapshot(build, Some(71)),
                "accepted changed {}",
                field
            );
        }
        let mut bad = v.clone();
        bad["player"]["player_hp"] = serde_json::json!(72);
        assert!(!serde_json::from_value::<GroupTraining>(bad)
            .unwrap()
            .validates_curated_snapshot(build, Some(71)));
        assert!(
            GroupTraining::curated(CuratedGroupBuild::ArcherElemental(Rune::None), None).is_none()
        );
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn curated_archer_actual_mark_ember_and_wave_restore_do_not_transfer_or_reset_loadout() {
        let build = CuratedGroupBuild::ArcherElemental(Rune::Ember);
        let mut g = GroupTraining::curated(build, Some(73)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -3.];
        g.enemies[1].position = [4., -4.];
        g.grace = HANDOFF_GRACE;
        assert_eq!(marked_shot(&mut g, Shot::Normal, P), (0, 9));
        assert_eq!(marked_shot(&mut g, Shot::Normal, P), (0, 9));
        assert_eq!(marked_shot(&mut g, Shot::Pierce, P), (0, 57));
        assert_eq!(g.enemies[0].marks.archer_left, 4.);
        assert_eq!(g.enemies[0].rune.ticks, 3);
        assert_eq!(g.enemies[1].marks.archer_left, 0.);
        assert_eq!(g.enemies[1].rune, RuneTargetState::default());
        let p = [4., -2.];
        // Real linked E fixture: wait for actual release, then restore while
        // the leading wave and both independent target effects are live.
        g.player.player_location = p;
        g.player.begin_action(Move::Shoot(Shot::Volley), true);
        let mut released = false;
        for _ in 0..35 {
            let frame = g.resolve_after_move_with_release(DT, p, Some(p));
            if frame.release.is_some() {
                released = true;
                break;
            }
        }
        assert!(released && !g.flights.is_empty());
        assert!(g.validates_curated_snapshot(build, Some(73)));
        assert!(!g.validates_full_training_snapshot());
        let mut restored: GroupTraining =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert!(restored.validates_curated_snapshot(build, Some(73)));
        assert!(!restored
            .validates_curated_snapshot(CuratedGroupBuild::ArcherElemental(Rune::Venom), Some(73)));
        let mut impacts = Vec::new();
        for _ in 0..20 {
            let a = g.resolve_after_move_with_release(DT, p, Some(p));
            let b = restored.resolve_after_move_with_release(DT, p, Some(p));
            assert_eq!(a.impacts, b.impacts);
            assert_eq!(a.periodic_hits, b.periodic_hits);
            assert_eq!(a.hits, b.hits);
            assert_eq!(
                serde_json::to_value(&g).unwrap(),
                serde_json::to_value(&restored).unwrap()
            );
            assert!(restored.validates_curated_snapshot(build, Some(73)));
            impacts.extend(b.impacts);
        }
        assert_eq!(impacts.len(), 3);
        assert!(impacts.iter().all(|(_, i, d)| *i == 1 && *d == 14));
        assert_eq!(restored.enemies[1].marks.archer_left, 0.);
        assert_eq!(restored.enemies[1].rune, RuneTargetState::default());
        assert!(restored.enemies[0].marks.archer_left > 0.);
        assert!(restored.enemies[0].rune.ticks < 3);
        assert_eq!(restored.player.start_hp, 73);
    }

    fn rich_normal_loadout(class: FighterClass, available: bool) -> PlayerLoadout {
        let mut l = PlayerLoadout::standard(class, 71);
        l.gear = match class {
            FighterClass::Samurai => Gear::Seal,
            FighterClass::Barbarian => Gear::Execution,
            FighterClass::Archer => Gear::Mirror,
            FighterClass::Mage => Gear::Oath,
        };
        l.technique = match class {
            FighterClass::Samurai => Technique::CrimsonMark,
            FighterClass::Barbarian => Technique::Berserk,
            FighterClass::Archer => Technique::ArrowChain,
            FighterClass::Mage => Technique::Resonance,
        };
        l.armor = if class == FighterClass::Archer {
            Armor::Wind
        } else {
            Armor::Guard
        };
        l.kit = Kit {
            head: SetPiece::Guard,
            hands: SetPiece::Wind,
            feet: SetPiece::Guard,
        };
        l.cards = Cards::from_query("focus,echo,aftershock");
        l.boss_relic = if class == FighterClass::Samurai {
            BossRelic::Crown
        } else {
            BossRelic::Eclipse
        };
        l.rune = match class {
            FighterClass::Samurai => Rune::Frost,
            FighterClass::Barbarian => Rune::Ember,
            FighterClass::Archer => Rune::Venom,
            FighterClass::Mage => Rune::Blood,
        };
        l.talents = Talents::from_query("12300"); // class talent 2/3 and F 12/13
        l.forge_weapon = "2".into();
        l.forge_armor = "1".into();
        l.ultimate_available = available;
        l
    }

    fn weapon_entry(class: FighterClass, weapon: Weapon) -> ConfiguredGroupEntry {
        let mut l = PlayerLoadout::standard(class, 71);
        l.weapon = weapon;
        ConfiguredGroupEntry::new(l, 0).unwrap()
    }

    fn socket_weapon_setup(
        entry: &ConfiguredGroupEntry,
        distance: f32,
    ) -> (GroupTraining, Point, Point) {
        let mut g = GroupTraining::from_configured_entry(entry);
        let p = [0., 3.8];
        let target = [0., 3.8 - distance];
        g.player.player_location = p;
        g.enemies[0].position = target;
        g.enemies[1].position = [6.5, -6.5];
        g.grace = HANDOFF_GRACE;
        (g, p, target)
    }

    // Real group input/release/socket and swept collision; feed only its
    // actual impact back through the normal single-target resolver as a
    // parity oracle. No group damage or release is injected.
    fn actual_weapon_shot(
        class: FighterClass,
        weapon: Weapon,
        shot: Shot,
        distance: f32,
    ) -> (Vec<u16>, u8) {
        let entry = weapon_entry(class, weapon);
        let (mut g, p, target) = socket_weapon_setup(&entry, distance);
        let mut normal = entry.expected.clone();
        normal.target_wait = 10.;
        let keys = match shot {
            Shot::Normal => Keys {
                light: true,
                ..Default::default()
            },
            Shot::Pierce => Keys {
                dash: true,
                ..Default::default()
            },
            Shot::Volley => Keys {
                heavy: true,
                ..Default::default()
            },
        };
        normal.input(keys);
        let muzzle = [p[0] + 0.12, p[1] - 0.08];
        let mut actual = Vec::new();
        let mut missed = 0;
        let mut releases = 0;
        for i in 0..80 {
            g.enemies[0].position = target;
            g.enemies[1].position = [6.5, -6.5];
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            assert!(g.begin_input(if i == 0 { keys } else { Keys::default() }, FORWARD));
            let f = g.resolve_after_move_with_socket(DT, p, Some((muzzle, 1.35)));
            let before = normal.target_hp;
            if let Some(&(id, victim, damage)) = f.impacts.first() {
                assert_eq!(victim, 0);
                assert_eq!(f.impacts.len(), 1);
                normal.ranged_hit = Some((shot, 1.));
                normal.ranged_followup = shot == Shot::Volley && id > 1;
                actual.push(damage);
            }
            normal.tick(DT, distance, 1.);
            if let Some((id, s)) = f.release {
                releases += 1;
                assert_eq!(s, shot);
                let w = g.flights.iter().find(|w| w.id == id).unwrap();
                assert_eq!(w.origin, muzzle);
                assert_eq!(w.release_height, 1.35);
                assert_eq!(w.arrows[0].remaining, entry.expected.shot_range());
            }
            assert_eq!(f.release.map(|(_, s)| s), normal.released_shot.take());
            assert_eq!(before - normal.target_hp, f.hits[0]);
            assert_eq!(f.hits[1], 0);
            missed += f.missed_waves;
            assert!(g.validates_snapshot_cycle(
                &entry.expected,
                [EnemyKind::Guard, EnemyKind::Sweeper],
                entry.cycle
            ));
        }
        assert_eq!(releases, if shot == Shot::Volley { 3 } else { 1 });
        assert_eq!(g.enemies[1].hp, 112);
        (actual, missed)
    }

    #[test]
    fn fixed_longbow_visual_profile_exact_and_restart_has_no_arbitrary_loadout() {
        let entry = ConfiguredGroupEntry::longbow_dev();
        let mut g = GroupTraining::from_configured_entry(&entry);
        assert_eq!(
            (g.player.class, g.player.weapon, g.player.gear),
            (FighterClass::Archer, Weapon::Longbow, Gear::Standard)
        );
        assert_eq!(g.player.start_hp, 90);
        assert_eq!(g.player.player_hp, 90);
        assert_eq!(g.player.shot_range(), 9.);
        assert_eq!(g.player.kit, Kit::default());
        assert_eq!(g.player.cards, Cards::default());
        assert_eq!(g.player.talents, Talents::default());
        assert_eq!(g.player.rune, Rune::None);
        assert_eq!(g.player.boss_relic, BossRelic::None);
        assert_eq!(g.player.technique, Technique::None);
        assert_eq!(g.player.forge_weapon, 0);
        assert_eq!(g.player.forge_armor, 0);
        assert!(!g.player.ultimate_available);
        assert_eq!(g.cycle, GroupCycle::default());
        assert!(!g.activate_test_ultimate());
        let fresh = GroupTraining::from_configured_entry(&ConfiguredGroupEntry::longbow_dev());
        assert_eq!(fresh.player.weapon, Weapon::Longbow);
        assert_eq!(fresh.player.player_hp, 90);
        #[cfg(feature = "checkpoint-codec")]
        {
            let raw = fresh.encode_configured_checkpoint(&entry).unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(
                &raw,
                &ConfiguredGroupEntry::longbow_dev()
            )
            .is_some());
            assert!(
                GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Archer, false).is_none()
            );
            let wrong =
                ConfiguredGroupEntry::new(PlayerLoadout::standard(FighterClass::Archer, 90), 0)
                    .unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(&raw, &wrong).is_none());
            let mut l = PlayerLoadout::standard(FighterClass::Archer, 89);
            l.weapon = Weapon::Longbow;
            let wrong = ConfiguredGroupEntry::new(l, 0).unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(&raw, &wrong).is_none());
        }
    }

    #[test]
    fn longbow_actual_normal_q_e_draw_range_socket_damage_and_motion_match_normal() {
        let class = FighterClass::Archer;
        for (shot, expected) in [
            (Shot::Normal, vec![12]),
            (Shot::Pierce, vec![48]),
            (Shot::Volley, vec![14, 14, 14]),
        ] {
            assert_eq!(
                actual_weapon_shot(class, Weapon::Longbow, shot, 8.4),
                (expected, 0)
            );
            let (hits, misses) = actual_weapon_shot(class, Weapon::Recurve, shot, 8.4);
            assert!(hits.is_empty());
            assert_eq!(misses, if shot == Shot::Volley { 3 } else { 1 });
        }
        for (shot, keys, speed) in [
            (
                Shot::Normal,
                Keys {
                    light: true,
                    ..Default::default()
                },
                3.9,
            ),
            (
                Shot::Pierce,
                Keys {
                    dash: true,
                    ..Default::default()
                },
                2.7,
            ),
            (
                Shot::Volley,
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                3.2,
            ),
        ] {
            let e = weapon_entry(class, Weapon::Longbow);
            let (mut g, p, _) = socket_weapon_setup(&e, 8.4);
            assert!(g.begin_input(keys, FORWARD));
            assert_eq!(g.player.player.pose, Move::Shoot(shot));
            assert!(g.player.player.heavy_draw);
            let moved = g.controller_position([1., 0.], DT);
            assert!((moved[0] - p[0] - speed * DT).abs() < 0.0001);
            assert_eq!(moved[1], p[1]);
        }
    }

    #[test]
    fn orb_actual_staff_socket_shot_range_and_damage_match_normal() {
        let class = FighterClass::Mage;
        assert_eq!(
            actual_weapon_shot(class, Weapon::Orb, Shot::Pierce, 4.),
            (vec![29], 0)
        );
        assert_eq!(
            actual_weapon_shot(class, Weapon::RuneStaff, Shot::Pierce, 4.),
            (vec![34], 0)
        );
        assert_eq!(
            actual_weapon_shot(class, Weapon::Orb, Shot::Pierce, 8.2),
            (vec![], 1)
        );
        assert_eq!(
            actual_weapon_shot(class, Weapon::RuneStaff, Shot::Pierce, 8.2),
            (vec![34], 0)
        );
        assert_eq!(
            actual_weapon_shot(class, Weapon::Orb, Shot::Normal, 4.),
            (vec![13], 0)
        );
    }

    fn alternate_e_contact(
        class: FighterClass,
        weapon: Weapon,
        positions: [Point; 2],
    ) -> (GroupTraining, FrameEvents) {
        let entry = weapon_entry(class, weapon);
        let mut g = GroupTraining::from_configured_entry(&entry);
        g.player.player_location = P;
        g.grace = HANDOFF_GRACE;
        for i in 0..30 {
            for (e, p) in g.enemies.iter_mut().zip(positions.iter().copied()) {
                e.position = p;
            }
            if g.active.is_none() {
                g.grace = HANDOFF_GRACE;
            }
            let f = g.step(
                DT,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if f.player_contact.is_some() {
                assert!(g.validates_snapshot_cycle(
                    &entry.expected,
                    [EnemyKind::Guard, EnemyKind::Sweeper],
                    entry.cycle
                ));
                return (g, f);
            }
        }
        panic!("real alternate weapon E contact not reached");
    }

    #[test]
    fn storm_maul_orb_actual_e_radius_and_damage_are_not_default_weapon() {
        for (class, alternate, default, positions, damage, normal_damage) in [
            (
                FighterClass::Samurai,
                Weapon::Storm,
                Weapon::Katana,
                [[0., -1.3], [0., 3.65]],
                12,
                15,
            ),
            (
                FighterClass::Barbarian,
                Weapon::Maul,
                Weapon::Axe,
                [[0., -1.3], [0., 3.95]],
                16,
                18,
            ),
            (
                FighterClass::Mage,
                Weapon::Orb,
                Weapon::RuneStaff,
                [[0., -1.3], [0., 2.4]],
                13,
                17,
            ),
        ] {
            let (g, a) = alternate_e_contact(class, alternate, positions);
            let (_, b) = alternate_e_contact(class, default, positions);
            assert_eq!(a.hits, [damage, damage]);
            assert_eq!(b.hits, [normal_damage, 0]);
            assert_eq!(g.player.weapon, alternate);
            assert_eq!(g.player.heavy_damage(), damage as u8);
            let normal = weapon_entry(class, alternate).expected;
            assert_eq!(g.player.heavy_radius(), normal.heavy_radius());
            if class == FighterClass::Mage {
                assert_eq!(a.spell_hits, [13, 13]);
                assert_eq!(a.spell_impact.unwrap().1, 4.0);
                assert_eq!(b.spell_impact.unwrap().1, 3.2);
            }
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn longbow_actual_predraw_and_live_socket_flight_restore_strict_weapon_marker() {
        let entry = weapon_entry(FighterClass::Archer, Weapon::Longbow);
        let (mut g, p, target) = socket_weapon_setup(&entry, 8.4);
        let socket = [p[0] + 0.12, p[1] - 0.08];
        for i in 0..4 {
            g.enemies[0].position = target;
            g.begin_input(
                Keys {
                    light: i == 0,
                    ..Default::default()
                },
                FORWARD,
            );
            let f = g.resolve_after_move_with_socket(DT, p, Some((socket, 1.35)));
            assert!(f.release.is_none());
        }
        assert!(g.player.player.heavy_draw);
        assert!(g.flights.is_empty());
        let raw = g.encode_configured_checkpoint(&entry).unwrap();
        let mut restored = GroupTraining::decode_configured_checkpoint(&raw, &entry).unwrap();
        let mut bad: GroupTraining = serde_json::from_str(&raw).unwrap();
        bad.player.player.heavy_draw = false;
        assert!(bad.encode_configured_checkpoint(&entry).is_none());
        assert!(GroupTraining::decode_configured_checkpoint(
            &raw,
            &weapon_entry(FighterClass::Archer, Weapon::Recurve)
        )
        .is_none());
        let mut live_restored = false;
        let mut hits = Vec::new();
        for _ in 0..45 {
            for v in [&mut g, &mut restored] {
                v.enemies[0].position = target;
                if v.active.is_none() {
                    v.grace = HANDOFF_GRACE;
                }
            }
            let a = g.resolve_after_move_with_socket(DT, p, Some((socket, 1.35)));
            let b = restored.resolve_after_move_with_socket(DT, p, Some((socket, 1.35)));
            assert_eq!(a.release, b.release);
            assert_eq!(a.impacts, b.impacts);
            hits.extend(b.impacts);
            assert_eq!(
                g.encode_configured_checkpoint(&entry).unwrap(),
                restored.encode_configured_checkpoint(&entry).unwrap()
            );
            if !live_restored && !restored.flights.is_empty() {
                let live = restored.encode_configured_checkpoint(&entry).unwrap();
                let mut bad: GroupTraining = serde_json::from_str(&live).unwrap();
                bad.flights[0].arrows[0].remaining = 9.01;
                assert!(bad.encode_configured_checkpoint(&entry).is_none());
                restored = GroupTraining::decode_configured_checkpoint(&live, &entry).unwrap();
                assert_eq!(restored.flights[0].origin, socket);
                live_restored = true;
            }
            if !hits.is_empty() {
                break;
            }
        }
        assert!(live_restored);
        assert_eq!(
            hits.iter().map(|(_, i, d)| (*i, *d)).collect::<Vec<_>>(),
            vec![(0, 12)]
        );
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn alternate_melee_and_orb_configured_e_restore_before_contact_matches_exactly() {
        for (class, weapon) in [
            (FighterClass::Samurai, Weapon::Storm),
            (FighterClass::Barbarian, Weapon::Maul),
            (FighterClass::Mage, Weapon::Orb),
        ] {
            let entry = weapon_entry(class, weapon);
            let mut g = GroupTraining::from_configured_entry(&entry);
            g.player.player_location = P;
            g.enemies[0].position = [0., -1.3];
            g.enemies[1].position = [0., 2.4];
            g.grace = HANDOFF_GRACE;
            let f = g.step(
                DT,
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            assert_eq!(f.hits, [0, 0]);
            let raw = g.encode_configured_checkpoint(&entry).unwrap();
            let mut restored = GroupTraining::decode_configured_checkpoint(&raw, &entry).unwrap();
            let default = ConfiguredGroupEntry::new(PlayerLoadout::standard(class, 71), 0).unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(&raw, &default).is_none());
            let mut hits = [0, 0];
            for _ in 0..25 {
                let a = g.step(DT, Keys::default(), P, FORWARD);
                let b = restored.step(DT, Keys::default(), P, FORWARD);
                assert_eq!(a.hits, b.hits);
                for j in 0..2 {
                    hits[j] += b.hits[j];
                }
                assert_eq!(
                    g.encode_configured_checkpoint(&entry).unwrap(),
                    restored.encode_configured_checkpoint(&entry).unwrap()
                );
            }
            assert!(hits.iter().any(|&v| v > 0));
            assert_eq!(restored.player.weapon, weapon);
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn fixed_v7_mage_bridge_actual_f_restore_and_rebind() {
        const V: &str = "0123456789abcdef0123456789abcdef";
        const L: &str = "fedcba9876543210fedcba9876543210";
        const N: &str = "abcdef0123456789abcdef0123456789";
        let mut g = FixedV7MageBridge::fresh();
        assert_eq!(
            (
                g.player.class,
                g.player.player_hp,
                g.player.max_hp(),
                g.player.weapon
            ),
            (FighterClass::Mage, 66, 85, Weapon::RuneStaff)
        );
        assert!(g.player.ultimate_available);
        let fresh = FixedV7MageBridge::encode(&g, V, L).unwrap();
        let summary = FixedV7MageBridge::validate_json(&fresh, V, L).unwrap();
        let summary: serde_json::Value = serde_json::from_str(&summary).unwrap();
        assert_eq!(summary["playerHp"], 66);
        assert_eq!(summary["ultimateUsed"], false);
        // Actual committed F, target is the nearest actual group enemy.
        // Set deterministic physical native test geometry (not render claim).
        g.player.player_location = P;
        g.enemies[0].position = [-0.7, -1.7];
        g.enemies[1].position = [0.7, -1.7];
        g.enemies[0].recover(g.enemies[0].kind.recovery(), true);
        g.active = Some(0);
        g.next_attacker = 1;
        g.grace = 0.;
        assert!(g.activate_test_ultimate());
        let first = first_armored_f_pulse(&mut g);
        assert!(first.ultimate_pulses > 0 && first.ultimate_hits.iter().any(|&h| h > 0));
        let raw = FixedV7MageBridge::encode(&g, V, L).unwrap();
        assert!(FixedV7MageBridge::rebind_json(&raw, V, N, L).is_none());
        assert!(FixedV7MageBridge::rebind_json(&raw, V, L, L).is_none());
        assert!(FixedV7MageBridge::rebind_json(&raw, V, L, "wrong").is_none());
        let rebound: serde_json::Value =
            serde_json::from_str(&FixedV7MageBridge::rebind_json(&raw, V, L, N).unwrap()).unwrap();
        assert_eq!(rebound["summary"]["lease"], N);
        assert_eq!(rebound["summary"]["ultimateUsed"], true);
        let new_raw = rebound["raw"].as_str().unwrap();
        assert!(FixedV7MageBridge::decode(new_raw, V, L).is_none());
        let (mut restored, summary) = FixedV7MageBridge::decode(new_raw, V, N).unwrap();
        assert!(summary.ultimate_used);
        assert!(!restored.activate_test_ultimate());
        assert_eq!(
            g.encode_campaign_checkpoint_v7(&FixedV7MageBridge::entry(), V, N)
                .unwrap(),
            new_raw
        );
        let mut seen = first.ultimate_pulses;
        for _ in 0..45 {
            let a = ultimate_frame(&mut g);
            let b = ultimate_frame(&mut restored);
            assert_eq!(a.ultimate_hits, b.ultimate_hits);
            assert_eq!(a.ultimate_pulses, b.ultimate_pulses);
            assert_eq!(seen & b.ultimate_pulses, 0);
            seen |= b.ultimate_pulses;
            assert_eq!(
                FixedV7MageBridge::encode(&g, V, N),
                FixedV7MageBridge::encode(&restored, V, N)
            );
            if g.won() || g.player.player.free() {
                break;
            }
        }
        assert!(restored.player.ultimate_used);
        assert!(!restored.player.ultimate_available);
        assert!(FixedV7MageBridge::validate_json(
            &g.encode_configured_checkpoint(&FixedV7MageBridge::entry())
                .unwrap(),
            V,
            L
        )
        .is_none());
        let wrong =
            ConfiguredGroupEntry::new(PlayerLoadout::standard(FighterClass::Mage, 66), 0).unwrap();
        let bad = GroupTraining::from_configured_entry(&wrong)
            .encode_campaign_checkpoint_v7(&wrong, V, L)
            .unwrap();
        assert!(FixedV7MageBridge::validate_json(&bad, V, L).is_none());
    }

    #[test]
    fn configured_ordinary_entry_preserves_actual_normal_build_all_fields_and_real_contacts() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let normal =
                Duel::configured(rich_normal_loadout(class, true), EncounterConfig::default());
            let entry = ConfiguredGroupEntry::new(rich_normal_loadout(class, true), 3).unwrap();
            let mut g = GroupTraining::from_configured_entry(&entry);
            let d = &g.player;
            assert_eq!(
                (d.class, d.gear, d.technique, d.weapon, d.armor, d.kit),
                (
                    normal.class,
                    normal.gear,
                    normal.technique,
                    normal.weapon,
                    normal.armor,
                    normal.kit
                )
            );
            assert_eq!(
                (
                    d.cards,
                    d.boss_relic,
                    d.rune,
                    d.talents,
                    d.forge_weapon,
                    d.forge_armor
                ),
                (
                    normal.cards,
                    normal.boss_relic,
                    normal.rune,
                    normal.talents,
                    normal.forge_weapon,
                    normal.forge_armor
                )
            );
            assert_eq!(
                (
                    d.start_hp,
                    d.player_hp,
                    d.ultimate_available,
                    d.cycle,
                    d.target_hp
                ),
                (71, 71, true, 0, 96)
            );
            assert_eq!(g.enemies.map(|e| e.hp), [132, 148]);
            assert_eq!(g.version, CYCLE_VERSION);
            assert!(g.validates_snapshot_cycle(
                &entry.expected,
                [EnemyKind::Guard, EnemyKind::Sweeper],
                entry.cycle
            ));
            // Actual contact with configured cards/rune/forge and local geometry,
            // never a fabricated damage or modified HP fixture.
            g.player.player_location = P;
            g.enemies[0].position = [-0.7, -1.7];
            g.enemies[1].position = [0.7, -1.7];
            g.grace = HANDOFF_GRACE;
            let hits = if class == FighterClass::Archer {
                let mut h = [0, 0];
                for i in 0..45 {
                    let f = ranged_frame(
                        &mut g,
                        Keys {
                            heavy: i == 0,
                            ..Default::default()
                        },
                        Some(P),
                    );
                    for j in 0..2 {
                        h[j] += f.hits[j];
                    }
                }
                h
            } else {
                attack(
                    &mut g,
                    Keys {
                        heavy: true,
                        ..Default::default()
                    },
                    FORWARD,
                )
                .hits
            };
            assert!(
                hits.iter().any(|&v| v > 0),
                "{:?} actual configured E contact",
                class
            );
            assert!(g.validates_snapshot_cycle(
                &entry.expected,
                [EnemyKind::Guard, EnemyKind::Sweeper],
                entry.cycle
            ));
            assert_eq!(g.player.target_hp, 96);
            assert_eq!(g.player.cycle, 0);
            assert!(g.player.ultimate_available);
            // Separate fresh configured F activation, one charge, real pulse.
            let mut f = GroupTraining::from_configured_entry(&entry);
            f.player.player_location = P;
            f.enemies[0].position = [-0.7, -1.7];
            f.enemies[1].position = [0.7, -1.7];
            f.enemies[0].recover(f.enemies[0].kind.recovery(), true);
            f.active = Some(0);
            f.next_attacker = 1;
            f.grace = 0.;
            assert!(f.activate_test_ultimate());
            assert!(!f.activate_test_ultimate());
            let pulse = first_armored_f_pulse(&mut f);
            assert_eq!(pulse.ultimate_pulses, 1);
            assert!(pulse.ultimate_hits.iter().any(|&v| v > 0));
            assert!(f.player.ultimate_used);
            assert!(f.validates_snapshot_cycle(
                &entry.expected,
                [EnemyKind::Guard, EnemyKind::Sweeper],
                entry.cycle
            ));
            let blocked = ConfiguredGroupEntry::new(rich_normal_loadout(class, false), 3).unwrap();
            let mut fresh = GroupTraining::from_configured_entry(&blocked);
            assert!(!fresh.activate_test_ultimate());
        }
    }

    #[test]
    fn configured_group_explicitly_rejects_normal_coercion() {
        use self::ConfiguredGroupError::*;
        let class = FighterClass::Samurai;
        let make = || PlayerLoadout::standard(class, 71);
        assert_eq!(
            ConfiguredGroupEntry::new(make(), MAX_NG + 1).err(),
            Some(InvalidCycle)
        );
        for hp in ["0", "101", "bad", ""] {
            let mut l = make();
            l.start_hp = hp.into();
            assert_eq!(ConfiguredGroupEntry::new(l, 0).err(), Some(InvalidEntryHp));
        }
        for rank in ["4", "99", "bad", ""] {
            let mut l = make();
            l.forge_weapon = rank.into();
            assert_eq!(
                ConfiguredGroupEntry::new(l, 0).err(),
                Some(InvalidForgeRank)
            );
            let mut l = make();
            l.forge_armor = rank.into();
            assert_eq!(
                ConfiguredGroupEntry::new(l, 0).err(),
                Some(InvalidForgeRank)
            );
        }
        let mut l = make();
        l.cards = Cards(0b1111);
        assert_eq!(ConfiguredGroupEntry::new(l, 0).err(), Some(InvalidCards));
        let mut l = make();
        l.cards = Cards(128);
        assert_eq!(ConfiguredGroupEntry::new(l, 0).err(), Some(InvalidCards));
        let mut l = make();
        l.talents = Talents(8);
        assert_eq!(ConfiguredGroupEntry::new(l, 0).err(), Some(InvalidTalents));
        let mut l = make();
        l.talents = Talents(65535);
        assert_eq!(ConfiguredGroupEntry::new(l, 0).err(), Some(InvalidTalents));
        let mut l = make();
        l.technique = Technique::ArrowChain;
        assert_eq!(
            ConfiguredGroupEntry::new(l, 0).err(),
            Some(IncompatibleLoadout)
        );
        let mut l = PlayerLoadout::standard(FighterClass::Archer, 71);
        l.technique = Technique::SnareStar;
        assert_eq!(
            ConfiguredGroupEntry::new(l, 0).err(),
            Some(IncompatibleLoadout)
        );
        let mut l = make();
        l.weapon = Weapon::Axe;
        assert_eq!(
            ConfiguredGroupEntry::new(l, 0).err(),
            Some(IncompatibleLoadout)
        );
        for (c, w) in [
            (FighterClass::Samurai, Weapon::Storm),
            (FighterClass::Barbarian, Weapon::Maul),
            (FighterClass::Archer, Weapon::Longbow),
            (FighterClass::Mage, Weapon::Orb),
        ] {
            let mut l = PlayerLoadout::standard(c, 71);
            l.weapon = w;
            let entry = ConfiguredGroupEntry::new(l, 0).unwrap();
            assert_eq!(entry.expected.weapon, w);
            assert_eq!(
                GroupTraining::from_configured_entry(&entry).player.weapon,
                w
            );
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn configured_entry_checkpoint_exact_frozen_loadout_cycle_and_f_availability() {
        const VISIT: &str = "0123456789abcdef0123456789abcdef";
        const LEASE: &str = "fedcba9876543210fedcba9876543210";
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let entry = ConfiguredGroupEntry::new(rich_normal_loadout(class, true), 3).unwrap();
            let mut g = GroupTraining::from_configured_entry(&entry);
            let mut normal =
                Duel::configured(rich_normal_loadout(class, true), EncounterConfig::default());
            normal.player_location = g.player.player_location;
            assert_eq!(
                serde_json::to_string(&g.player).unwrap(),
                serde_json::to_string(&normal).unwrap()
            );
            let initial = g.encode_configured_checkpoint(&entry).unwrap();
            let campaign = g
                .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                .unwrap();
            let (_, summary) =
                GroupTraining::decode_campaign_checkpoint_v7(&campaign, &entry, VISIT, LEASE)
                    .unwrap();
            assert_eq!(summary.player_hp, 71);
            assert!(!summary.ultimate_used);
            assert!(GroupTraining::decode_configured_checkpoint(&initial, &entry).is_some());
            assert!(GroupTraining::decode_dev_checkpoint(&initial, class, false).is_none());
            // Every immutable field and original F entitlement must match the
            // trusted external descriptor, not the snapshot's claimed values.
            let other = ConfiguredGroupEntry::new(rich_normal_loadout(class, false), 3).unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(&initial, &other).is_none());
            assert!(
                GroupTraining::decode_campaign_checkpoint_v7(&campaign, &other, VISIT, LEASE)
                    .is_none()
            );
            let other = ConfiguredGroupEntry::new(rich_normal_loadout(class, true), 2).unwrap();
            assert!(GroupTraining::decode_configured_checkpoint(&initial, &other).is_none());
            assert!(
                GroupTraining::decode_campaign_checkpoint_v7(&campaign, &other, VISIT, LEASE)
                    .is_none()
            );
            for i in 0..12 {
                let mut l = rich_normal_loadout(class, true);
                match i {
                    0 => l.gear = Gear::Amber,
                    1 => l.technique = Technique::None,
                    2 => l.armor = Armor::Ronin,
                    3 => l.kit = Kit::default(),
                    4 => l.cards = Cards::default(),
                    5 => l.boss_relic = BossRelic::None,
                    6 => l.rune = Rune::None,
                    7 => l.talents = Talents::default(),
                    8 => l.forge_weapon = "1".into(),
                    9 => l.forge_armor = "0".into(),
                    10 => l.start_hp = "72".into(),
                    _ => l.ultimate_available = false,
                }
                let wrong = ConfiguredGroupEntry::new(l, 3).unwrap();
                assert!(
                    GroupTraining::decode_configured_checkpoint(&initial, &wrong).is_none(),
                    "{class:?} changed field {i}"
                );
                assert!(GroupTraining::decode_campaign_checkpoint_v7(
                    &campaign, &wrong, VISIT, LEASE
                )
                .is_none());
            }
            // Real F with this exact build, restore after first pulse, then
            // every frame/remaining pulse and actual damage must match.
            g.player.player_location = P;
            g.enemies[0].position = [-0.7, -1.7];
            g.enemies[1].position = [0.7, -1.7];
            g.enemies[0].recover(g.enemies[0].kind.recovery(), true);
            g.active = Some(0);
            g.next_attacker = 1;
            g.grace = 0.;
            assert!(g.activate_test_ultimate());
            let first = first_armored_f_pulse(&mut g);
            assert_eq!(first.ultimate_pulses, 1);
            let raw = g.encode_configured_checkpoint(&entry).unwrap();
            let campaign = g
                .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                .unwrap();
            let (mut restored, summary) =
                GroupTraining::decode_campaign_checkpoint_v7(&campaign, &entry, VISIT, LEASE)
                    .unwrap();
            assert_eq!(summary.player_hp, g.player.player_hp);
            assert!(summary.ultimate_used);
            assert_eq!(summary.enemies.map(|e| e.hp), g.enemies.map(|e| e.hp));
            assert_eq!(restored.encode_configured_checkpoint(&entry).unwrap(), raw);
            assert!(!restored.activate_test_ultimate());
            let mut seen = 1;
            for _ in 0..45 {
                let a = ultimate_frame(&mut g);
                let b = ultimate_frame(&mut restored);
                assert_eq!(a.ultimate_pulses, b.ultimate_pulses);
                assert_eq!(a.ultimate_hits, b.ultimate_hits);
                assert_eq!(seen & b.ultimate_pulses, 0);
                seen |= b.ultimate_pulses;
                assert_eq!(
                    g.encode_configured_checkpoint(&entry).unwrap(),
                    restored.encode_configured_checkpoint(&entry).unwrap()
                );
                let packet = restored
                    .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                    .unwrap();
                let (decoded, summary) =
                    GroupTraining::decode_campaign_checkpoint_v7(&packet, &entry, VISIT, LEASE)
                        .unwrap();
                assert!(summary.ultimate_used);
                assert_eq!(summary.enemies.map(|e| e.hp), g.enemies.map(|e| e.hp));
                assert_eq!(
                    g.encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                        .unwrap(),
                    packet
                );
                restored = decoded;
                if g.won() || g.player.player.free() {
                    break;
                }
            }
            assert!(restored.player.ultimate_used);
            assert!(!restored.player.ultimate_available);
        }
        let class = FighterClass::Samurai;
        let entry = ConfiguredGroupEntry::new(PlayerLoadout::standard(class, 81), 0).unwrap();
        let standard = StandardGroupEntry::new(class, 81).unwrap();
        assert_eq!(
            GroupTraining::from_configured_entry(&entry)
                .encode_configured_checkpoint(&entry)
                .unwrap(),
            GroupTraining::from_standard_entry(standard)
                .unwrap()
                .encode_standard_entry_checkpoint(standard)
                .unwrap()
        );
    }

    #[test]
    fn actual_scaled_group_bodies_receive_ng_hp_and_damage_not_the_sentinel() {
        let class = FighterClass::Samurai;
        assert!(ScaledGroupEntry::new(class, 81, MAX_NG + 1).is_none());
        assert!(ScaledGroupEntry::new(class, 0, 1).is_none());
        assert!(ScaledGroupEntry::new(class, 101, 1).is_none());
        for cycle in 0..=MAX_NG {
            let entry = ScaledGroupEntry::new(class, 81, cycle).unwrap();
            let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
            let expected = entry.entry.player().unwrap();
            let kinds = [EnemyKind::Guard, EnemyKind::Sweeper];
            let max0 = Duel::new(false).with_cycle(cycle).enemy_hp_max();
            assert_eq!(max0, 96 + 12 * u16::from(cycle));
            assert_eq!(g.enemies.map(|e| e.hp), [max0, max0 + 16]);
            assert_eq!(g.player.target_hp, MAX_TARGET_HP);
            assert_eq!(g.player.cycle, 0);
            assert_eq!(g.player.player_hp, 81);
            assert_eq!(g.version, if cycle == 0 { VERSION } else { CYCLE_VERSION });
            assert!(g.validates_snapshot_cycle(&expected, kinds, entry.cycle));
            if cycle > 0 {
                assert!(!g.validates_snapshot_against_kinds(&expected, kinds));
            }
            // Actual incoming contact from both independently ticking enemies.
            // No target HP/timer or player damage injected.
            let p = g.player.player_location;
            let mut first = [None, None];
            for _ in 0..600 {
                let hp = g.player.player_hp;
                let f = g.step(DT, Keys::default(), p, FORWARD);
                if let Some(incoming) = f.incoming {
                    if let Cue::Hurt(d) = incoming.cue {
                        assert_eq!(hp - g.player.player_hp, d);
                        first[incoming.index] = Some(d);
                    }
                }
                if first.iter().all(Option::is_some) {
                    break;
                }
            }
            assert_eq!(first, [Some(18 + 2 * cycle), Some(14 + 2 * cycle)]);
            assert!(g.player.player_hp > 0);
            assert!(g.validates_snapshot_cycle(&expected, kinds, entry.cycle));
            // Actual E uses the same class attack, but both scaled enemies
            // retain the increased HP; only their progression is affected.
            let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
            g.player.player_location = P;
            g.enemies[0].position = [0., -1.22];
            g.enemies[1].position = [0., 1.35];
            g.grace = HANDOFF_GRACE;
            assert_eq!(
                attack(
                    &mut g,
                    Keys {
                        heavy: true,
                        ..Default::default()
                    },
                    FORWARD
                )
                .hits,
                [15, 15]
            );
            assert_eq!(g.enemies.map(|e| e.hp), [max0 - 15, max0 + 16 - 15]);
            assert_eq!(g.player.target_hp, MAX_TARGET_HP);
            assert_eq!(g.player.cycle, 0);
            assert!(g.validates_snapshot_cycle(&expected, kinds, entry.cycle));
        }
    }

    #[test]
    fn actual_scaled_group_direct_block_scales_before_mitigation() {
        for cycle in 0..=MAX_NG {
            let entry = ScaledGroupEntry::new(FighterClass::Barbarian, 101, cycle).unwrap();
            let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
            // Real timed input against a committed Guard contact.
            g.player.player_location = P;
            g.enemies[0].position = [0., -1.22];
            g.enemies[1].position = [0., 1.35];
            g.active = Some(0);
            g.next_attacker = 1;
            g.grace = 0.;
            g.enemies[0].heading = [0., 1.];
            g.enemies[0].enter(EnemyPose::Windup);
            g.enemies[0].elapsed = g.enemies[0].kind.warning() - 0.20;
            let mut incoming = None;
            for i in 0..6 {
                let f = g.step(
                    DT,
                    Keys {
                        parry: i == 0,
                        ..Default::default()
                    },
                    P,
                    FORWARD,
                );
                if let Some(c) = f.incoming {
                    incoming = Some(c.cue);
                    break;
                }
            }
            let expected = ((18 + 2 * u16::from(cycle)) * 35 / 100) as u8;
            assert_eq!(incoming, Some(Cue::Block(expected)));
            assert_eq!(g.player.player_hp, 101 - expected);
            assert_eq!(g.player.riposte_left, 0.);
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn scaled_cycle_checkpoint_v6_requires_exact_trusted_descriptor_and_no_sentinel_scaling() {
        let class = FighterClass::Samurai;
        let zero = ScaledGroupEntry::new(class, 81, 0).unwrap();
        let old = GroupTraining::from_standard_entry(zero.entry).unwrap();
        assert_eq!(
            GroupTraining::from_scaled_entry(zero)
                .unwrap()
                .encode_scaled_checkpoint(zero),
            old.encode_standard_entry_checkpoint(zero.entry)
        );
        for cycle in 1..=MAX_NG {
            let entry = ScaledGroupEntry::new(class, 81, cycle).unwrap();
            let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
            g.player.player_location = P;
            g.enemies[0].position = [0., -1.22];
            g.enemies[1].position = [0., 1.35];
            g.grace = HANDOFF_GRACE;
            assert_eq!(
                attack(
                    &mut g,
                    Keys {
                        heavy: true,
                        ..Default::default()
                    },
                    FORWARD
                )
                .hits,
                [15, 15]
            );
            let raw = g.encode_scaled_checkpoint(entry).unwrap();
            let mut restored = GroupTraining::decode_scaled_checkpoint(&raw, entry).unwrap();
            assert_eq!(restored.encode_scaled_checkpoint(entry).unwrap(), raw);
            assert!(GroupTraining::decode_standard_entry_checkpoint(&raw, entry.entry).is_none());
            assert!(GroupTraining::decode_dev_checkpoint(&raw, class, false).is_none());
            assert!(GroupTraining::decode_scaled_checkpoint(&raw, zero).is_none());
            assert!(GroupTraining::decode_scaled_checkpoint(
                &raw,
                ScaledGroupEntry::new(class, 82, cycle).unwrap()
            )
            .is_none());
            assert!(GroupTraining::decode_scaled_checkpoint(
                &raw,
                ScaledGroupEntry::new(FighterClass::Barbarian, 81, cycle).unwrap()
            )
            .is_none());
            for (field, val) in [
                ("cycle", serde_json::json!(MAX_NG + 1)),
                ("version", serde_json::json!(VERSION)),
            ] {
                let mut bad: serde_json::Value = serde_json::from_str(&raw).unwrap();
                bad[field] = val;
                assert!(GroupTraining::decode_scaled_checkpoint(&bad.to_string(), entry).is_none());
            }
            let mut bad: serde_json::Value = serde_json::from_str(&raw).unwrap();
            bad["enemies"][1]["hp"] = serde_json::json!(113 + 12 * u16::from(cycle));
            assert!(GroupTraining::decode_scaled_checkpoint(&bad.to_string(), entry).is_none());
            let mut bad: serde_json::Value = serde_json::from_str(&raw).unwrap();
            bad["player"]["cycle"] = serde_json::json!(cycle);
            assert!(GroupTraining::decode_scaled_checkpoint(&bad.to_string(), entry).is_none());
            let mut bad: serde_json::Value = serde_json::from_str(&raw).unwrap();
            bad.as_object_mut().unwrap().remove("cycle");
            assert!(GroupTraining::decode_scaled_checkpoint(&bad.to_string(), entry).is_none());
            for _ in 0..30 {
                let a = g.step(DT, Keys::default(), P, FORWARD);
                let b = restored.step(DT, Keys::default(), P, FORWARD);
                assert_eq!(a.hits, b.hits);
                assert_eq!(
                    a.incoming.map(|c| (c.index, c.cue)),
                    b.incoming.map(|c| (c.index, c.cue))
                );
                assert_eq!(
                    g.encode_scaled_checkpoint(entry).unwrap(),
                    restored.encode_scaled_checkpoint(entry).unwrap()
                );
            }
        }
    }

    #[test]
    fn wounded_standard_entry_exact_initial_hp_and_real_incoming_contact() {
        for (class, max) in [
            (FighterClass::Samurai, 100),
            (FighterClass::Barbarian, 120),
            (FighterClass::Archer, 90),
            (FighterClass::Mage, 85),
        ] {
            assert!(StandardGroupEntry::new(class, 0).is_none());
            assert!(StandardGroupEntry::new(class, max + 1).is_none());
            let full = StandardGroupEntry::new(class, max).unwrap();
            let legacy = GroupTraining::new_class(class);
            let fresh = GroupTraining::from_standard_entry(full).unwrap();
            assert_eq!(fresh.player.start_hp, legacy.player.start_hp);
            assert_eq!(fresh.player.player_hp, legacy.player.player_hp);
            let entry = StandardGroupEntry::new(class, max - 19).unwrap();
            let mut g = GroupTraining::from_standard_entry(entry).unwrap();
            assert_eq!(g.player.start_hp, max - 19);
            assert_eq!(g.player.player_hp, max - 19);
            assert_eq!(g.player.target_hp, MAX_TARGET_HP);
            assert_eq!(g.enemies.map(|e| e.hp), [96, 112]);
            let initial = g.player.player_hp;
            let position = g.player.player_location;
            let mut contact = false;
            for _ in 0..600 {
                let frame = g.step(0.05, Keys::default(), position, [0., -1.]);
                if frame.incoming.is_some() && g.player.player_hp < initial {
                    contact = true;
                    break;
                }
            }
            assert!(contact);
            assert_eq!(g.player.start_hp, initial);
            assert!(g.validates_snapshot_against(&entry.player().unwrap()));
            assert!(!g.validates_full_training_snapshot());
            #[cfg(feature = "checkpoint-codec")]
            {
                let full_raw = fresh.encode_standard_entry_checkpoint(full).unwrap();
                assert_eq!(
                    legacy.encode_dev_checkpoint(class, false).unwrap(),
                    full_raw
                );
                let raw = g.encode_standard_entry_checkpoint(entry).unwrap();
                let mut restored =
                    GroupTraining::decode_standard_entry_checkpoint(&raw, entry).unwrap();
                assert_eq!(restored.player.player_hp, g.player.player_hp);
                assert_eq!(
                    restored.encode_standard_entry_checkpoint(entry).unwrap(),
                    raw
                );
                assert!(GroupTraining::decode_dev_checkpoint(&raw, class, false).is_none());
                assert!(GroupTraining::decode_standard_entry_checkpoint(&raw, full).is_none());
                assert!(g.encode_standard_entry_checkpoint(full).is_none());
                let wrong = if class == FighterClass::Samurai {
                    FighterClass::Archer
                } else {
                    FighterClass::Samurai
                };
                assert!(GroupTraining::decode_standard_entry_checkpoint(
                    &raw,
                    StandardGroupEntry::new(wrong, 60).unwrap()
                )
                .is_none());
                let mut forged: serde_json::Value = serde_json::from_str(&raw).unwrap();
                forged["player"]["player_hp"] = (initial + 1).into();
                assert!(GroupTraining::decode_standard_entry_checkpoint(
                    &forged.to_string(),
                    entry
                )
                .is_none());
                for _ in 0..20 {
                    let a = g.step(0.05, Keys::default(), position, [0., -1.]);
                    let b = restored.step(0.05, Keys::default(), position, [0., -1.]);
                    assert_eq!(
                        a.incoming.map(|c| (c.index, c.cue)),
                        b.incoming.map(|c| (c.index, c.cue))
                    );
                    assert_eq!(
                        g.encode_standard_entry_checkpoint(entry),
                        restored.encode_standard_entry_checkpoint(entry)
                    );
                }
            }
        }
    }

    #[test]
    #[cfg(feature = "checkpoint-codec")]
    fn dev_checkpoint_validates_explicit_profile_not_json_class_or_gear() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let group = GroupTraining::new_class(class);
            let raw = group.encode_dev_checkpoint(class, false).unwrap();
            let restored = GroupTraining::decode_dev_checkpoint(&raw, class, false).unwrap();
            assert_eq!(restored.encode_dev_checkpoint(class, false).unwrap(), raw);
            assert!(GroupTraining::decode_dev_checkpoint(&raw, class, true).is_none());
            let wrong = if class == FighterClass::Samurai {
                FighterClass::Archer
            } else {
                FighterClass::Samurai
            };
            assert!(GroupTraining::decode_dev_checkpoint(&raw, wrong, false).is_none());
            assert!(group
                .with_test_ultimate()
                .encode_dev_checkpoint(class, false)
                .is_none());
        }
        let group = GroupTraining::armored_dev_core();
        let raw = group
            .encode_dev_checkpoint(FighterClass::Samurai, true)
            .unwrap();
        assert!(GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Samurai, false).is_none());
        assert!(GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Archer, true).is_none());
        assert!(GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Samurai, true).is_some());
        assert!(GroupTraining::decode_dev_checkpoint(
            &"x".repeat(65537),
            FighterClass::Samurai,
            true
        )
        .is_none());
        assert!(
            GroupTraining::decode_dev_checkpoint("broken", FighterClass::Samurai, true).is_none()
        );
    }

    #[test]
    fn armored_dev_real_controller_reaches_guard_window_and_breaks_it() {
        for heavy in [false, true] {
            let mut g = GroupTraining::armored_dev_core();
            let mut pressed = false;
            let mut confirmed = false;
            for _ in 0..96 {
                let delta = sub(g.enemies[0].position, g.player.player_location);
                let dist = length(delta);
                let aim = unit(delta);
                let walk = if dist > 1.3 && !pressed {
                    aim
                } else {
                    [0., 0.]
                };
                let keys = if !pressed && walk == [0., 0.] {
                    pressed = true;
                    Keys {
                        light: !heavy,
                        heavy,
                        ..Default::default()
                    }
                } else {
                    Keys::default()
                };
                g.locomotion(walk != [0., 0.]);
                g.begin_input(keys, aim);
                let p = g.controller_position(walk, DT);
                let ev = g.resolve_after_move(DT, p);
                if heavy && ev.shield_breaks[0] > 0 {
                    assert!(ev.hits[0] > 0);
                    #[cfg(feature = "checkpoint-codec")]
                    {
                        let raw = g
                            .encode_dev_checkpoint(FighterClass::Samurai, true)
                            .unwrap();
                        let mut restored =
                            GroupTraining::decode_dev_checkpoint(&raw, FighterClass::Samurai, true)
                                .unwrap();
                        for _ in 0..20 {
                            let a = g.resolve_after_move(DT, p);
                            let b = restored.resolve_after_move(DT, p);
                            assert_eq!(a.shield_breaks, b.shield_breaks);
                            assert_eq!(a.hits, b.hits);
                            assert_eq!(
                                g.encode_dev_checkpoint(FighterClass::Samurai, true),
                                restored.encode_dev_checkpoint(FighterClass::Samurai, true)
                            );
                        }
                    }
                    confirmed = true;
                    break;
                }
                if !heavy && ev.shield_blocks[0] > 0 {
                    assert_eq!(ev.hits[0], 0);
                    assert_eq!(g.enemies[0].hp, 124);
                    confirmed = true;
                    break;
                }
            }
            assert!(
                confirmed,
                "real movement from initial spawn did not reach guarded contact; heavy={}",
                heavy
            );
            assert!(!g.player.ultimate_available);
            assert!(!g.validates_full_training_snapshot());
        }
    }

    fn armored_melee_fixture(build: CuratedGroupBuild) -> GroupTraining {
        let mut g = GroupTraining::armored_curated(build, Some(71)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -1.22];
        g.enemies[1].position = [0., 1.35];
        g.enemies[0].start_shield_guard(P);
        g.grace = HANDOFF_GRACE;
        g
    }

    #[test]
    fn actual_armored_front_block_no_proc_then_two_target_e_break_uses_one_refund() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let mut g = armored_melee_fixture(build);
        assert!(g.validates_armored_snapshot(build, Some(71)));
        assert!(!g.validates_curated_snapshot(build, Some(71)));
        assert!(!g.validates_full_training_snapshot());
        let heading = g.enemies[0].heading;
        g.player.heavy_left = 0.;
        g.player.dash_left = 6.;
        let x = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(x.hits, [0, 0]);
        assert_eq!(x.shield_blocks, [1, 0]);
        assert_eq!(g.player.cue, Cue::ShieldBlock);
        assert_eq!(g.player.relic_hits, 0);
        assert_eq!(g.player.archer_focus_hits, 0);
        assert_eq!(g.player.crit_hits, 0);
        assert_eq!(g.enemies[0].hp, 124);
        assert_eq!(g.enemies[1].hp, 112);
        assert_eq!(g.enemies[0].heading, heading);
        for _ in 0..15 {
            if g.player.player.free() {
                break;
            }
            let f = g.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(f.shield_blocks, [0, 0]);
        }
        let e = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        // Same one-cast base16, actual armored target floor45%=7,
        // other ordinary body remains16. Guard opens after its damage.
        assert_eq!(e.hits, [7, 16]);
        assert_eq!(e.shield_breaks, [1, 0]);
        assert_eq!(g.player.cue, Cue::ShieldBreak);
        assert_eq!(g.enemies[0].shield, ShieldStance::Open(SHIELD_OPEN_TIME));
        assert_eq!(g.enemies[1].shield, ShieldStance::Absent);
        assert!((6. - g.player.dash_left - g.player.combat_time - 1.5).abs() < 0.001);
        assert_eq!(g.player.relic_hits, 0);
        assert!(g.validates_armored_snapshot(build, Some(71)));
    }

    #[test]
    fn actual_fully_blocked_x_does_not_consume_crit_focus_execution_or_rune() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let mut g = armored_melee_fixture(build);
        // Controlled pre-earned offense state for the real blocked X.
        // This is deliberately not a publicly accepted configured build.
        g.player.talents = Talents::from_query("3072");
        g.player.crit_hits = 2;
        g.player.rune = Rune::Venom;
        g.player.relic_hits = 2;
        g.player.heavy_left = 6.;
        let f = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(f.shield_blocks, [1, 0]);
        assert_eq!(f.hits, [0, 0]);
        assert_eq!(g.player.crit_hits, 2);
        assert_eq!(g.player.crit_flash, 0.);
        assert_eq!(g.player.relic_hits, 2);
        assert!(!g.player.relic_ready);
        assert!((6. - g.player.heavy_left - g.player.combat_time).abs() < 0.001);
        assert_eq!(g.enemies[0].rune, RuneTargetState::default());
        assert_eq!(g.enemies[1].rune, RuneTargetState::default());
        assert!(!g.validates_armored_snapshot(build, Some(71)));
    }

    #[test]
    fn actual_armored_rear_x_and_barbarian_talent_q_are_geometry_and_class_specific() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let mut rear = armored_melee_fixture(build);
        // Guard is genuinely locked toward the old player side (+Z).
        rear.enemies[0].position = [0., 1.3];
        rear.enemies[0].start_shield_guard([0., 3.]);
        rear.enemies[1].position = [4., -4.];
        let x = attack(
            &mut rear,
            Keys {
                light: true,
                ..Default::default()
            },
            [0., 1.],
        );
        // Normal X16-focus2+forge4=18 ×45%=8, now actual confirmed pip.
        assert_eq!(x.hits, [8, 0]);
        assert_eq!(x.shield_blocks, [0, 0]);
        assert_eq!(rear.player.relic_hits, 1);
        assert!(matches!(rear.enemies[0].shield, ShieldStance::Guard(_)));
        assert!(rear.validates_armored_snapshot(build, Some(71)));

        let build = CuratedGroupBuild::ExecutionFocusBarbarian;
        let mut unqualified = armored_melee_fixture(build);
        unqualified.player.heavy_left = 6.;
        let q = attack(
            &mut unqualified,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(q.hits, [0, 0]);
        assert_eq!(q.shield_blocks, [1, 0]);
        assert!(
            (6. - unqualified.player.heavy_left - unqualified.player.combat_time).abs() < 0.001
        );
        // Controlled pre-earned Barbarian E talent window; actual Q contact
        // still uses real input, reach, shield heading and one proc.
        let mut qualified = armored_melee_fixture(build);
        qualified.player.talents = Talents::from_query("12");
        qualified.player.talent_combo_left = 3.;
        qualified.player.heavy_left = 6.;
        let q = attack(
            &mut qualified,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(q.hits, [9, 0]); // 27+forge4, Barb stance30%
        assert_eq!(q.shield_breaks, [1, 0]);
        assert_eq!(qualified.player.talent_combo_left, 0.);
        assert!(
            (6. - qualified.player.heavy_left - qualified.player.combat_time - 1.5).abs() < 0.001
        );
        assert_eq!(
            qualified.enemies[0].shield,
            ShieldStance::Open(SHIELD_OPEN_TIME)
        );
        // The extra talent fixture is never accepted as a curated build.
        assert!(!qualified.validates_armored_snapshot(build, Some(71)));
    }

    fn armored_archer_fixture() -> GroupTraining {
        let build = CuratedGroupBuild::ArcherElemental(Rune::Venom);
        let mut g = GroupTraining::armored_curated(build, Some(73)).unwrap();
        g.player.player_location = P;
        g.enemies[0].position = [0., -3.];
        g.enemies[1].position = [4., -4.];
        g.enemies[0].start_shield_guard(P);
        g.grace = HANDOFF_GRACE;
        g
    }

    #[test]
    fn actual_armored_arrow_block_consumes_wave_without_focus_rune_then_pierce_breaks() {
        let mut g = armored_archer_fixture();
        g.player.begin_action(Move::Shoot(Shot::Normal), true);
        let mut released = None;
        let mut blocked = false;
        for _ in 0..25 {
            let frame = g.resolve_after_move_with_release(DT, P, Some(P));
            if let Some((id, _)) = frame.release {
                released = Some(id);
            }
            if !frame.blocked_waves.is_empty() {
                assert_eq!(frame.blocked_waves, vec![(released.unwrap(), 0)]);
                assert_eq!(frame.shield_blocks, [1, 0]);
                assert_eq!(frame.hits, [0, 0]);
                assert!(frame.impacts.is_empty());
                blocked = true;
                break;
            }
        }
        assert!(blocked);
        assert!(g.flights.is_empty());
        assert_eq!(g.player.archer_focus_hits, 0);
        assert_eq!(g.enemies[0].rune, RuneTargetState::default());
        // Linked Q with empty focus still marks the actual struck victim;
        // Pierce armor65% on guard, no shield reflect implemented yet.
        let (victim, damage) = marked_shot(&mut g, Shot::Pierce, P);
        assert_eq!((victim, damage), (0, 27));
        assert_eq!(g.enemies[0].shield, ShieldStance::Open(SHIELD_OPEN_TIME));
        assert_eq!(g.enemies[0].marks.archer_left, 4.);
        assert_eq!(g.enemies[1].marks.archer_left, 0.);
        assert_eq!(g.player.archer_mark_left, 0.);
        assert!(
            g.validates_armored_snapshot(CuratedGroupBuild::ArcherElemental(Rune::Venom), Some(73))
        );
    }

    #[test]
    fn actual_armored_front_volley_blocks_every_wave_without_fake_damage_or_focus() {
        let mut g = armored_archer_fixture();
        g.player.begin_action(Move::Shoot(Shot::Volley), true);
        let mut blocks = Vec::new();
        let mut hits = Vec::new();
        for _ in 0..30 {
            let frame = g.resolve_after_move_with_release(DT, P, Some(P));
            blocks.extend(frame.blocked_waves);
            hits.extend(frame.impacts);
        }
        assert_eq!(blocks, vec![(1, 0), (2, 0), (3, 0)]);
        assert!(hits.is_empty());
        assert_eq!(g.enemies[0].hp, 124);
        assert_eq!(g.enemies[1].hp, 112);
        assert_eq!(g.player.archer_focus_hits, 0);
        assert_eq!(g.enemies[0].rune, RuneTargetState::default());
        assert!(g.flights.is_empty());
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn armored_v5_restores_guard_and_open_and_old_v4_without_shield_still_validates() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let mut g = armored_melee_fixture(build);
        g.enemies[1].hp = 1;
        let old_guard = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&old_guard).unwrap();
        assert_eq!(restored.version, ARMORED_VERSION);
        assert!(restored.validates_armored_snapshot(build, Some(71)));
        assert_eq!(restored.enemies[0].heading, g.enemies[0].heading);
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        let a = attack(&mut g, keys, FORWARD);
        let b = attack(&mut restored, keys, FORWARD);
        assert_eq!(a.hits, b.hits);
        assert_eq!(a.shield_breaks, b.shield_breaks);
        assert_eq!(b.hits, [7, 1]);
        assert!(!restored.won());
        assert_eq!(restored.enemies[1].pose, EnemyPose::Down);
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            serde_json::to_value(&restored).unwrap()
        );
        assert!(restored.validates_armored_snapshot(build, Some(71)));
        assert_eq!(
            restored.enemies[0].shield,
            ShieldStance::Open(SHIELD_OPEN_TIME)
        );
        let snap = serde_json::to_string(&restored).unwrap();
        let mut open: GroupTraining = serde_json::from_str(&snap).unwrap();
        for _ in 0..15 {
            let a = restored.step(DT, Keys::default(), P, FORWARD);
            let b = open.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(a.hits, b.hits);
            assert_eq!(a.shield_breaks, b.shield_breaks);
            assert_eq!(
                serde_json::to_value(&restored).unwrap(),
                serde_json::to_value(&open).unwrap()
            );
            assert!(open.validates_armored_snapshot(build, Some(71)));
        }
        // Old ordinary V4 had no shield field; decoding does not create an
        // armored target and does not require migrating any saved data.
        let mut old = serde_json::to_value(&fixture()).unwrap();
        assert_eq!(old["version"], VERSION);
        for e in old["enemies"].as_array_mut().unwrap() {
            e.as_object_mut().unwrap().remove("shield");
        }
        let ordinary: GroupTraining = serde_json::from_value(old.clone()).unwrap();
        assert!(ordinary.validates_full_training_snapshot());
        assert_eq!(serde_json::to_value(&ordinary).unwrap(), old);
        assert_eq!(ordinary.enemies[0].shield, ShieldStance::Absent);
        assert_eq!(ordinary.enemies[1].shield, ShieldStance::Absent);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn armored_v5_rejects_malformed_profile_timer_and_attack_token() {
        let build = CuratedGroupBuild::ExecutionFocusSamurai;
        let good = armored_melee_fixture(build);
        let mut bad = good.clone();
        bad.version = VERSION;
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[0].kind = EnemyKind::Guard;
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[0].shield = ShieldStance::Absent;
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[0].shield = ShieldStance::Guard(1.61);
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[0].shield = ShieldStance::Open(f32::NAN);
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[0].heading = [0., 0.];
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.active = Some(0);
        bad.next_attacker = 1;
        bad.grace = 0.;
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut bad = good.clone();
        bad.enemies[1].shield = ShieldStance::Guard(1.);
        assert!(!bad.validates_armored_snapshot(build, Some(71)));
        let mut v = serde_json::to_value(&good).unwrap();
        v["enemies"][0].as_object_mut().unwrap().remove("shield");
        assert!(!serde_json::from_value::<GroupTraining>(v)
            .unwrap()
            .validates_armored_snapshot(build, Some(71)));
        assert!(!good.validates_full_training_snapshot());
    }

    #[test]
    fn actual_group_ordinary_enemies_are_explicitly_unarmored_and_keep_real_contact_damage() {
        let mut g = fixture();
        assert_eq!(
            g.enemies[0].armor_context(g.player.class),
            TargetArmorContext::ordinary()
        );
        assert_eq!(
            g.enemies[1].armor_context(g.player.class),
            TargetArmorContext::ordinary()
        );
        let hit = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [15, 15]);
        assert_eq!(g.enemies[0].hp, 81);
        assert_eq!(g.enemies[1].hp, 97);
        assert_eq!(g.player.target_hp, MAX_TARGET_HP);
    }

    #[test]
    fn actual_group_e_uses_one_shared_critical_and_echo_refund_for_both_hits() {
        let mut g = fixture().with_test_offense(
            Gear::Bastion,
            Cards::from_query("echo"),
            3,
            Talents::from_query("3072"),
        );
        g.player.crit_hits = 2;
        g.player.dash_left = 6.;
        let mut normal = g.player.clone();
        normal.target_wait = 10.;
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        normal.input(keys);
        let result = attack(&mut g, keys, FORWARD);
        for _ in 0..(g.player.combat_time / DT).round() as usize {
            normal.tick(DT, 1.3, 1.);
        }
        // E15 - Echo3 + forge6 = 18, one ×2 critical result for both.
        assert_eq!(result.hits, [36, 36]);
        assert_eq!(normal.target_hp, MAX_TARGET_HP - 36);
        assert_eq!(g.player.crit_hits, 0);
        assert_eq!(g.player.crit_hits, normal.crit_hits);
        assert_eq!(g.player.crit_flash, normal.crit_flash);
        assert_eq!(g.player.dash_left, normal.dash_left);
        assert!((6. - g.player.dash_left - g.player.combat_time - 1.5).abs() < 0.001);
        assert_eq!(g.player.heavy_left, normal.heavy_left);
        assert_eq!(g.player.stamina, normal.stamina);
        assert_eq!(g.player.relic_barrier_left, 6.);
        assert_eq!(g.player.relic_barrier_left, normal.relic_barrier_left);
        let flash = g.player.crit_flash;
        g.step(DT, Keys::default(), P, FORWARD);
        normal.tick(DT, 1.3, 1.);
        assert_eq!(g.player.crit_flash, normal.crit_flash);
        assert!((flash - g.player.crit_flash - DT).abs() < 0.001);
        assert!(g.player.rune_target_state() == RuneTargetState::default());
        assert!(!g.validates_full_training_snapshot(), "dev gear not public");

        let mut miss = fixture().with_test_offense(
            Gear::Bastion,
            Cards::from_query("echo"),
            3,
            Talents::from_query("3072"),
        );
        miss.player.crit_hits = 2;
        miss.player.dash_left = 6.;
        miss.enemies[0].position = [6.7, -7.];
        miss.enemies[1].position = [-6.7, -7.];
        assert_eq!(attack(&mut miss, keys, FORWARD).hits, [0, 0]);
        assert_eq!(miss.player.crit_hits, 2);
        assert_eq!(miss.player.relic_barrier_left, 0.);
        assert!((6. - miss.player.dash_left - miss.player.combat_time).abs() < 0.001);
    }

    #[test]
    fn actual_group_e_scales_each_target_rune_bonus_and_spends_mirror_only_on_contact() {
        let mut g = fixture().with_test_rune(Rune::Ember).with_test_offense(
            Gear::Standard,
            Cards::from_query("echo"),
            1,
            Talents::from_query("3072"),
        );
        let q = attack(
            &mut g,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(q.hits, [26, 0]);
        assert_eq!(g.enemies[0].rune.ticks, 3);
        for _ in 0..8 {
            if g.player.player.free() {
                break;
            }
            g.step(DT, Keys::default(), P, FORWARD);
        }
        // Seed the last crit pip as a dev fixture, then real E must scale
        // each victim's own damage after its independent Ember detonation.
        g.player.crit_hits = 2;
        let e = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(e.hits, [64, 28]);
        assert_eq!(g.player.crit_hits, 0);
        assert_eq!(g.enemies[0].rune.ticks, 0);
        assert_eq!(g.enemies[1].rune.ticks, 0);

        let mut mirror =
            fixture().with_test_offense(Gear::Mirror, Cards::default(), 0, Talents::default());
        // Pre-earned defensive relic charge fixture, not a new group reward.
        mirror.player.relic_ready = true;
        let mut miss = mirror.clone();
        miss.enemies[0].position = [6.7, -7.];
        miss.enemies[1].position = [-6.7, -7.];
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        assert_eq!(attack(&mut miss, keys, FORWARD).hits, [0, 0]);
        assert!(miss.player.relic_ready);
        assert_eq!(attack(&mut mirror, keys, FORWARD).hits, [27, 27]);
        assert!(!mirror.player.relic_ready);
    }

    #[test]
    fn actual_group_execution_and_barbarian_rage_charge_once_per_x_and_consume_on_q() {
        let mut g = fixture();
        g.player = GroupTraining::with_class(FighterClass::Barbarian)
            .unwrap()
            .player;
        g = g.with_test_offense(
            Gear::Execution,
            Cards::from_query("focus,aftershock"),
            0,
            Talents::default(),
        );
        let keys = Keys {
            light: true,
            ..Default::default()
        };
        for i in 1..=3 {
            // Isolate offensive pips from incoming Barbarian rage in this
            // fixture; the real X geometry and contact clock are unchanged.
            g.active = None;
            g.grace = HANDOFF_GRACE;
            for enemy in &mut g.enemies {
                enemy.enter(EnemyPose::Approach);
            }
            let frame = attack(&mut g, keys, FORWARD);
            assert_eq!(frame.hits, [20, 0]);
            assert_eq!(g.player.rage, i * 15);
            assert_eq!(g.player.relic_hits, i);
            assert_eq!(g.player.relic_ready, i == 3);
            // Real recovery and next input.
            for _ in 0..16 {
                if g.player.player.free() {
                    break;
                }
                g.step(DT, Keys::default(), P, FORWARD);
            }
        }
        g.active = None;
        g.grace = HANDOFF_GRACE;
        for enemy in &mut g.enemies {
            enemy.enter(EnemyPose::Approach);
        }
        let hp = g.enemies[0].hp;
        let mut miss = g.clone();
        miss.enemies[0].position = [6.7, -7.];
        miss.enemies[1].position = [-6.7, -7.];
        assert_eq!(
            attack(
                &mut miss,
                Keys {
                    dash: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [0, 0]
        );
        assert!(miss.player.relic_ready);
        assert_eq!(miss.player.relic_hits, 3);
        let q = attack(
            &mut g,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(q.hits, [hp, 0]);
        assert_eq!(g.player.rage, 45);
        assert!(!g.player.relic_ready);
        assert_eq!(g.player.relic_hits, 0);
    }

    #[test]
    fn actual_archer_group_followup_keeps_only_base_damage_and_no_echo_or_crit_proc() {
        let mut g = archer_fixture().with_test_offense(
            Gear::Standard,
            Cards::from_query("echo"),
            3,
            Talents::from_query("3072"),
        );
        g.player.crit_hits = 2;
        g.player.dash_left = 6.;
        let mut hits = Vec::new();
        for i in 0..45 {
            let frame = ranged_frame(
                &mut g,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            hits.extend(frame.impacts);
        }
        // First E14 - Echo3 + forge6 =17, ×2. Followups E14-Echo3 only.
        assert_eq!(
            hits.iter().map(|(_, _, d)| *d).collect::<Vec<_>>(),
            vec![34, 11, 11]
        );
        assert_eq!(g.player.crit_hits, 0);
        assert!((6. - g.player.dash_left - g.player.combat_time - 1.5).abs() < 0.001);
    }

    #[test]
    fn actual_group_e_independently_applies_frost_and_spends_one_shared_cast() {
        let mut g = fixture().with_test_rune(Rune::Frost);
        let mut plain = fixture();
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        let frost_hit = attack(&mut g, keys, FORWARD);
        let plain_hit = attack(&mut plain, keys, FORWARD);
        assert_eq!(frost_hit.hits, [15, 15]);
        assert_eq!(frost_hit.hits, plain_hit.hits);
        assert_eq!(g.player.stamina, plain.player.stamina);
        assert_eq!(g.player.heavy_left, plain.player.heavy_left);
        assert_eq!(g.player.combat_time, plain.player.combat_time);
        assert_eq!(g.enemies[0].rune.left, 5.);
        assert_eq!(g.enemies[1].rune.left, 5.);
        assert_eq!(g.player.rune_target_state(), RuneTargetState::default());
        assert!(g.validates_snapshot_for(Rune::Frost));
        assert!(!g.validates_full_training_snapshot());
        // A subsequent frame cannot apply the same E twice.
        let next = g.step(DT, Keys::default(), P, FORWARD);
        assert_eq!(next.hits, [0, 0]);
        assert!((g.enemies[0].rune.left - 4.95).abs() < 0.0001);
        assert_eq!(g.enemies[0].rune.left, g.enemies[1].rune.left);
    }

    #[test]
    fn actual_group_ember_q_then_e_detonates_only_marked_victim() {
        let mut g = fixture().with_test_rune(Rune::Ember);
        let q = attack(
            &mut g,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(q.hits, [31, 0]);
        assert_eq!(g.enemies[0].rune.ticks, 3);
        assert_eq!(g.enemies[1].rune.ticks, 0);
        // Wait just until the real Q recovery ends, then a confirmed E.
        for _ in 0..8 {
            if g.player.player.free() {
                break;
            }
            g.step(DT, Keys::default(), P, FORWARD);
        }
        let mut plain = g.clone();
        plain.player.rune = Rune::None;
        plain
            .enemies
            .iter_mut()
            .for_each(|e| e.rune = RuneTargetState::default());
        let keys = Keys {
            heavy: true,
            ..Default::default()
        };
        let e = attack(&mut g, keys, FORWARD);
        let baseline = attack(&mut plain, keys, FORWARD);
        assert_eq!(e.hits, [33, 15]);
        assert_eq!(baseline.hits, [15, 15]);
        assert_eq!(g.enemies[0].rune.ticks, 0);
        assert_eq!(g.enemies[1].rune.ticks, 0);
        assert_eq!(g.player.stamina, plain.player.stamina);
        assert_eq!(g.player.heavy_left, plain.player.heavy_left);
        assert_eq!(g.player.combat_time, plain.player.combat_time);
        assert_eq!(g.player.rune_target_state(), RuneTargetState::default());
    }

    fn venom_fixture() -> GroupTraining {
        let mut g = fixture().with_test_rune(Rune::Venom);
        // Actual X leaves one HP. A later real poison tick must kill A
        // without applying A's pending ticks to the healthy B.
        g.enemies[0].hp = 17;
        let hit = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [16, 0]);
        assert_eq!(g.enemies[0].hp, 1);
        assert_eq!(g.enemies[0].rune.ticks, 4);
        assert_eq!(g.enemies[1].rune, RuneTargetState::default());
        g
    }

    #[test]
    fn actual_group_dot_kills_only_its_victim_without_transfer_or_repeat() {
        let mut g = venom_fixture();
        let hp = g.enemies[1].hp;
        let mut dots = [0u16; 2];
        for _ in 0..30 {
            let frame = g.step(DT, Keys::default(), P, FORWARD);
            for (i, d) in dots.iter_mut().enumerate() {
                *d += frame.periodic_hits[i];
            }
        }
        assert_eq!(dots, [1, 0]);
        assert_eq!(g.enemies[0].pose, EnemyPose::Down);
        assert_eq!(g.enemies[0].rune, RuneTargetState::default());
        assert_eq!(g.enemies[1].hp, hp);
        assert_eq!(g.enemies[1].rune, RuneTargetState::default());
        assert_eq!(g.player.rune_target_state(), RuneTargetState::default());
        assert!(!g.won());
        assert!(g.validates_snapshot_for(Rune::Venom));
    }

    #[test]
    fn group_followup_real_arrows_cannot_apply_runes_to_another_victim() {
        let mut g = archer_fixture().with_test_rune(Rune::Frost);
        g.enemies[0].position = [0., -3.];
        g.enemies[1].position = [4., -4.];
        assert_eq!(marked_shot(&mut g, Shot::Volley, P), (0, 14));
        assert_eq!(g.enemies[0].rune.left, 5.);
        assert_eq!(g.enemies[1].rune.left, 0.);
        let p = [4., -2.];
        let mut impacts = Vec::new();
        for _ in 0..18 {
            impacts.extend(g.resolve_after_move_with_release(DT, p, Some(p)).impacts);
        }
        assert_eq!(impacts.len(), 2);
        assert!(impacts.iter().any(|(_, i, _)| *i == 1));
        assert!(impacts.iter().all(|(_, _, d)| *d == 14));
        assert!(g.enemies[0].rune.left > 0.);
        assert_eq!(g.enemies[1].rune.left, 0.);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn v4_group_dot_snapshot_resumes_exactly_once_and_validates_rune_bounds() {
        let mut g = venom_fixture();
        assert!(g.validates_snapshot_for(Rune::Venom));
        assert!(!g.validates_full_training_snapshot());
        // Snapshot immediately before the scheduled tick, then compare the
        // post-tick terminal victim and each successive complete state.
        while g.enemies[0].rune.left > DT {
            let frame = g.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(frame.periodic_hits, [0, 0]);
        }
        let mut restored: GroupTraining =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert!(restored.validates_snapshot_for(Rune::Venom));
        let mut dots = [0u16; 2];
        for _ in 0..25 {
            let a = g.step(DT, Keys::default(), P, FORWARD);
            let b = restored.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(a.periodic_hits, b.periodic_hits);
            assert_eq!(a.hits, b.hits);
            assert_eq!(
                serde_json::to_value(&g).unwrap(),
                serde_json::to_value(&restored).unwrap()
            );
            assert!(restored.validates_snapshot_for(Rune::Venom));
            for (i, d) in dots.iter_mut().enumerate() {
                *d += b.periodic_hits[i];
            }
        }
        assert_eq!(dots, [1, 0]);

        let good = venom_fixture();
        let mut bad = good.clone();
        bad.version = 3;
        assert!(!bad.validates_snapshot_for(Rune::Venom));
        let mut bad = good.clone();
        bad.enemies[0].rune.ticks = 5;
        assert!(!bad.validates_snapshot_for(Rune::Venom));
        let mut bad = good.clone();
        bad.enemies[0].rune.left = f32::NAN;
        assert!(!bad.validates_snapshot_for(Rune::Venom));
        let mut bad = good.clone();
        bad.enemies[0].rune.stacks = 1;
        assert!(!bad.validates_snapshot_for(Rune::Venom));
        let mut bad = good.clone();
        bad.player.rune_ticks = 1;
        assert!(!bad.validates_snapshot_for(Rune::Venom));
        assert!(!good.validates_snapshot_for(Rune::Frost));
    }

    #[test]
    fn archer_actual_release_then_swept_hit_not_instant_and_cancel() {
        let mut g = archer_fixture();
        assert_eq!(g.player.max_hp(), 90);
        assert!(!g.validates_training_snapshot()); // intentionally gated off
        let mut release = 0;
        for i in 0..10 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    light: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if e.release.is_some() {
                release += 1;
                assert_eq!(e.hits, [0, 0]);
                assert_eq!(g.flights.len(), 1);
                assert_eq!(g.flights[0].arrows[0].position, P);
            }
            if release == 0 {
                assert_eq!(e.hits, [0, 0]);
            }
        }
        assert_eq!(release, 1);
        assert_eq!(g.enemies[0].hp, 87);
        assert_eq!(g.enemies[1].hp, 112);
        assert_eq!(g.player.archer_focus_hits, 1);
        let mut g = archer_fixture();
        ranged_frame(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            Some(P),
        );
        for _ in 0..8 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    light: true,
                    dodge: true,
                    ..Default::default()
                },
                Some(P),
            );
            assert!(e.release.is_none());
            assert_eq!(e.hits, [0, 0]);
        }
        assert!(g.flights.is_empty());
        assert_eq!(g.player.dodge_left > 0., true);
    }

    #[test]
    fn archer_q_and_c_use_actual_costs_release_and_movement() {
        let mut g = archer_fixture();
        let mut first_release = None;
        let mut hits = 0;
        for i in 0..28 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    dash: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if let Some((_, shot)) = e.release {
                assert_eq!(shot, Shot::Pierce);
                assert_eq!(e.hits, [0, 0]);
                first_release = Some(g.player.combat_time);
            }
            hits += e.hits[0];
        }
        let release = first_release.unwrap();
        assert!((0.62..=0.67).contains(&release));
        assert_eq!(hits, 43);
        assert!(g.player.dash_left > 5.);
        let mut g = archer_fixture();
        assert!(g.begin_input(
            Keys {
                parry: true,
                ..Default::default()
            },
            FORWARD
        ));
        assert_eq!(g.player.player.pose, Move::Backstep);
        assert_eq!(g.player.parry_left, 4.);
        for _ in 0..8 {
            let next = g.controller_position([0., 0.], DT);
            g.resolve_after_move_with_release(DT, next, Some(next));
        }
        assert!((g.player.player_location[1] - 2.1).abs() < 0.001);
        assert!(g.player.parry_left > 3.5);
    }

    #[test]
    fn archer_three_real_volley_waves_each_have_one_hit_budget() {
        let mut g = archer_fixture();
        let mut ids = Vec::new();
        let mut impacts = Vec::new();
        for i in 0..45 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if let Some((id, shot)) = e.release {
                assert_eq!(shot, Shot::Volley);
                assert_eq!(g.flights.last().unwrap().arrows.len(), 3);
                ids.push(id);
            }
            impacts.extend(e.impacts);
        }
        assert_eq!(ids, vec![1, 2, 3]);
        assert_eq!(impacts.len(), 3);
        assert!(impacts.iter().all(|(_, _, d)| *d == 14));
        assert_eq!(g.enemies.iter().map(|e| e.hp).sum::<u16>(), 166);
        assert!(g.player.heavy_left > 5.);
    }

    #[test]
    fn archer_missing_nock_no_phantom_arrow_and_miss_expires() {
        let mut g = archer_fixture();
        let mut missing = 0;
        for i in 0..15 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    light: i == 0,
                    ..Default::default()
                },
                None,
            );
            missing += usize::from(e.release_missing);
            assert!(e.release.is_none() && e.impacts.is_empty());
        }
        assert_eq!(missing, 1);
        assert_eq!(g.enemies[0].hp, 96);
        // Geometric unit fixture: enemy has crossed out of the committed line
        // after release. Locked heading must not follow it.
        let mut g = archer_fixture();
        for i in 0..15 {
            let e = ranged_frame(
                &mut g,
                Keys {
                    light: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if e.release.is_some() {
                break;
            }
        }
        g.enemies[0].position = [-4., -5.];
        g.enemies[1].position = [4., -6.];
        let mut misses = 0;
        for _ in 0..8 {
            let e = ranged_frame(&mut g, Keys::default(), Some(P));
            misses += e.missed_waves;
            assert!(e.impacts.is_empty());
        }
        assert_eq!(misses, 1);
        assert!(g.flights.is_empty());
    }

    #[test]
    fn group_arrow_first_circle_entry_not_index_or_duplicate_siblings() {
        assert!((entry_distance(P, [0., -6.], [0., -3.], 0.44).unwrap() - 2.56).abs() < 0.001);
        assert!(entry_distance(P, [0., -6.], [0.6, -3.], 0.44).is_none());
        let mut g = archer_fixture();
        // Sweep across two collinear enemies: nearer stable ID 1, not ID 0.
        g.enemies[0].position = [0., -4.0];
        g.enemies[1].position = [0., -2.6];
        let a = ArrowFlight {
            index: 0,
            position: [0., -1.6],
            heading: FORWARD,
            remaining: 7.,
        };
        g.flights.push(ArrowWave {
            id: 1,
            origin: a.position,
            release_height: 0.,
            direction: FORWARD,
            shot: Shot::Volley,
            linked: false,
            followup: false,
            pattern: WavePattern::Standard,
            arrows: vec![a, a, a],
        });
        let mut e = FrameEvents::default();
        g.advance_flights(DT, &mut e);
        assert_eq!(e.impacts, vec![(1, 1, 14)]);
        assert_eq!(e.hits, [0, 14]);
        assert!(g.flights.is_empty());
    }

    #[test]
    fn barbarian_uses_one_standard_melee_player_and_real_contacts() {
        let barb = GroupTraining::with_class(FighterClass::Barbarian).unwrap();
        assert_eq!(barb.player.max_hp(), 120);
        assert_eq!(barb.player.weapon, Weapon::Axe);
        assert!(barb.validates_training_snapshot());
        assert!(GroupTraining::with_class(FighterClass::Mage).is_none());
        assert!(GroupTraining::with_class(FighterClass::Archer).is_none());
        let mut g = fixture();
        g.player = barb.player.clone();
        let hit = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [22, 0]);
        assert_eq!(g.player.rage, 15);
        let mut g = fixture();
        g.player = barb.player.clone();
        let hit = attack(
            &mut g,
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [27, 0]);
        assert_eq!(g.player.rage, 0);
        let mut g = fixture();
        g.player = barb.player.clone();
        g.player.rage = 60; // unit fixture, not runtime input
        let hit = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [28, 28]);
        assert_eq!(g.player.rage, 0);
        assert!(g.player.rage_surge);
        assert!(g.player.heavy_left > 7.0);
    }

    #[test]
    fn barbarian_guard_is_directional_partial_damage_and_area_is_unblockable() {
        for (i, face, expected, hp, rage) in [
            (0, FORWARD, Cue::Block(6), 114, 25),
            (0, [0., 1.], Cue::Hurt(18), 102, 10),
            (1, [0., 1.], Cue::Hurt(14), 106, 10),
        ] {
            let mut g = fixture();
            g.player = GroupTraining::with_class(FighterClass::Barbarian)
                .unwrap()
                .player;
            g.grace = 0.;
            g.next_attacker = i;
            assert_eq!(g.step(DT, Keys::default(), P, face).warning, Some(i));
            let mut actual = None;
            for _ in 0..40 {
                let timely = g.enemies[i].elapsed >= g.enemies[i].kind.warning() - 0.20;
                let e = g.step(
                    DT,
                    Keys {
                        parry: timely,
                        ..Default::default()
                    },
                    P,
                    face,
                );
                if let Some(c) = e.incoming {
                    actual = Some(c.cue);
                    break;
                }
            }
            assert_eq!(actual, Some(expected));
            assert_eq!(g.player.player_hp, hp);
            assert_eq!(g.player.rage, rage);
            assert_eq!(g.enemies[i].recovery_for(), g.enemies[i].kind.recovery());
        }
    }

    #[test]
    fn actual_controller_moves_one_player_after_input_then_contacts_and_respects_both_bodies() {
        let mut g = fixture();
        g.enemies[0].position = [0.0, -2.62];
        // Freeze the guard's position in a genuine committed warning while Q
        // moves into reach (X from original position would not reach).
        g.enemies[0].enter(EnemyPose::Windup);
        g.active = Some(0);
        let time = g.player.combat_time;
        assert!(g.begin_input(
            Keys {
                dash: true,
                ..Default::default()
            },
            FORWARD
        ));
        assert_eq!(
            g.player.combat_time, time,
            "input must not double-tick timers"
        );
        assert_eq!(g.player.player.pose, Move::Dash);
        let mut total = 0;
        for _ in 0..5 {
            let p = g.controller_position([0., 0.], DT);
            let e = g.resolve_after_move(DT, p);
            total += e.hits[0];
        }
        assert_eq!(total, 31);
        assert!(
            g.player.player_location[1] < -1.0,
            "actual Q displacement occurred before contact"
        );
        assert_eq!(g.enemies[0].hp, 65);
        assert_eq!(g.enemies[1].hp, 112);
        // Roll towards either living actor: player cannot overlap the capsule.
        for index in 0..2 {
            let mut g = fixture();
            let enemy_pos = g.enemies[index].position;
            let dir = unit(enemy_pos);
            g.begin_input(
                Keys {
                    dodge: true,
                    ..Default::default()
                },
                dir,
            );
            for _ in 0..14 {
                let p = g.controller_position([0., 0.], DT);
                let before = g.enemies[index].position;
                assert!(length(sub(p, before)) >= 0.84 - 0.001);
                g.resolve_after_move(DT, p);
            }
            assert!(g.player.stamina < 100.);
        }
    }

    #[test]
    fn actual_x_q_e_contacts_use_same_clock_damage_and_cooldowns_as_duel() {
        for (keys, expected) in [
            (
                Keys {
                    light: true,
                    ..Default::default()
                },
                [16, 0],
            ),
            (
                Keys {
                    dash: true,
                    ..Default::default()
                },
                [31, 0],
            ),
            (
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                [15, 15],
            ),
        ] {
            let mut g = fixture();
            let original = [g.enemies[0].hp, g.enemies[1].hp];
            let events = attack(&mut g, keys, FORWARD);
            assert_eq!(events.hits, expected);
            assert_eq!(g.enemies[0].hp, original[0] - expected[0]);
            assert_eq!(g.enemies[1].hp, original[1] - expected[1]);
            // Compare single-target current production path against one group
            // call per frame, through the actual shared input/action engine.
            let mut baseline = GroupTraining::base_player();
            baseline.target_wait = 10.0;
            baseline.input(keys);
            for _ in 0..((g.player.combat_time / DT).round() as usize) {
                baseline.tick(DT, 1.22, 1.0);
            }
            assert_eq!(baseline.target_hp, MAX_TARGET_HP - expected[0]);
            assert_eq!(g.player.dash_left, baseline.dash_left);
            assert_eq!(g.player.heavy_left, baseline.heavy_left);
            assert_eq!(g.player.stamina, baseline.stamina);
            assert_eq!(g.player.player.pose, baseline.player.pose);
            // The same swing must not apply twice on any following frame.
            let next = g.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(next.hits, [0, 0]);
            assert!(next.player_contact.is_none());
            assert_eq!(
                g.player.target_hp, MAX_TARGET_HP,
                "legacy target sentinel is never damaged"
            );
        }
    }

    #[test]
    fn directional_contacts_only_select_one_reachable_facing_target_and_lock_aim() {
        for keys in [
            Keys {
                light: true,
                ..Default::default()
            },
            Keys {
                dash: true,
                ..Default::default()
            },
        ] {
            let mut g = fixture();
            g.enemies[1].position = [1.0, -1.3];
            let events = attack(&mut g, keys, FORWARD);
            assert!(events.hits[0] > 0);
            assert_eq!(events.hits[1], 0, "X/Q aren't duplicate contacts");
        }
        // The actual Q contact has a wider arc and longer reach than X.
        // Lock the tested target in a windup so its movement cannot move
        // inside the shorter melee range before the contact frame.
        for position in [[1.60, -0.35], [0., -1.88]] {
            let mut x = fixture();
            x.enemies[0].position = position;
            x.enemies[0].enter(EnemyPose::Windup);
            x.active = Some(0);
            let mut q = x.clone();
            assert_eq!(
                attack(
                    &mut x,
                    Keys {
                        light: true,
                        ..Default::default()
                    },
                    FORWARD
                )
                .hits,
                [0, 0]
            );
            assert_eq!(
                attack(
                    &mut q,
                    Keys {
                        dash: true,
                        ..Default::default()
                    },
                    FORWARD
                )
                .hits,
                [31, 0],
                "Q should hit wider/longer contact {position:?}"
            );
        }
        let mut g = fixture();
        g.step(
            DT,
            Keys {
                light: true,
                ..Default::default()
            },
            P,
            FORWARD,
        );
        let mut contact = None;
        for _ in 0..8 {
            let e = g.step(DT, Keys::default(), P, [0., 1.]);
            if e.player_contact.is_some() {
                contact = Some(e);
                break;
            }
        }
        assert_eq!(
            contact.unwrap().hits,
            [16, 0],
            "late facing cannot retarget committed X"
        );
        let mut g = fixture();
        g.enemies[0].position = [6.7, -7.0];
        g.enemies[1].position = [-6.7, -7.0];
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    heavy: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [0, 0]
        );
    }

    #[test]
    fn dodge_and_cooldowns_advance_once_regardless_of_two_live_enemies() {
        let mut g = fixture();
        let mut baseline = GroupTraining::base_player();
        baseline.target_wait = 10.0;
        let keys = Keys {
            dodge: true,
            light: true,
            ..Default::default()
        };
        g.step(DT, keys, P, FORWARD);
        baseline.input(keys);
        baseline.tick(DT, 5.0, 1.0);
        assert_eq!(g.player.player.pose, Move::Dodge);
        assert_eq!(g.player.stamina, 100.0 - DODGE_COST);
        for _ in 0..7 {
            g.step(DT, Keys::default(), P, FORWARD);
            baseline.tick(DT, 5.0, 1.0);
        }
        assert_eq!(g.player.stamina, baseline.stamina);
        assert_eq!(g.player.dodge_left, baseline.dodge_left);
        assert_eq!(g.player.combat_time, baseline.combat_time);
        assert_eq!(g.player.player.elapsed, baseline.player.elapsed);
    }

    #[test]
    fn each_enemy_dies_independently_and_victory_requires_both() {
        let mut g = fixture();
        g.enemies[0].hp = 10;
        let hp = g.enemies[1].hp;
        let hit = attack(
            &mut g,
            Keys {
                light: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [10, 0]);
        assert_eq!(g.enemies[0].pose, EnemyPose::Down);
        assert_eq!(g.enemies[1].hp, hp);
        assert!(!g.won());
        idle(&mut g, 10);
        g.enemies[1].hp = 9;
        let hit = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [0, 9]);
        assert!(g.won());
        assert_eq!(g.enemies[1].pose, EnemyPose::Down);
        assert!(g.validates_full_training_snapshot());
        let time = g.player.combat_time;
        g.step(
            DT,
            Keys {
                light: true,
                ..Default::default()
            },
            P,
            FORWARD,
        );
        assert_eq!(
            g.player.combat_time, time,
            "terminal event cannot be re-advanced"
        );
    }

    /// Dev-only defensive loadout fixture. This is not a curated route
    /// or visible training build; only the real evade transaction is tested.
    fn defensive_proc_fixture(class: FighterClass) -> GroupTraining {
        let mut g = fixture();
        let mut player = Duel::equipped(false, Gear::Mirror)
            .with_class(class)
            .with_ultimate_available(false)
            .with_technique(Technique::WindStep)
            .with_cards(Cards::from_query("breath"))
            .with_equipment(
                match class {
                    FighterClass::Samurai => Weapon::Katana,
                    FighterClass::Barbarian => Weapon::Axe,
                    FighterClass::Archer => Weapon::Recurve,
                    FighterClass::Mage => Weapon::RuneStaff,
                },
                Armor::Wind,
            )
            .with_kit(Kit {
                head: SetPiece::Wind,
                hands: SetPiece::Wind,
                feet: SetPiece::Wind,
            })
            .with_talents(Talents::from_query("48"));
        player.player_location = P;
        player.stamina = 70.;
        player.mana = 45.;
        player.rage = 30;
        player.dash_left = 6.;
        player.heavy_left = 7.;
        g.player = player;
        g.active = Some(0);
        g.next_attacker = 1;
        g.grace = 0.;
        let e = &mut g.enemies[0];
        e.position = [0., -1.3];
        e.heading = [0., 1.];
        e.enter(EnemyPose::Windup);
        e.elapsed = e.kind.warning() - 0.20;
        g
    }

    /// Explicit nonpublic fixture for the confirmed guard transaction.
    fn guard_proc_fixture(class: FighterClass) -> GroupTraining {
        let mut g = fixture();
        let mut player = Duel::equipped(false, Gear::Bastion)
            .with_class(class)
            .with_ultimate_available(false)
            .with_technique(if class == FighterClass::Samurai {
                Technique::Riposte
            } else {
                Technique::Berserk
            })
            .with_cards(Cards::from_query("shell"))
            .with_equipment(
                if class == FighterClass::Samurai {
                    Weapon::Katana
                } else {
                    Weapon::Axe
                },
                Armor::Guard,
            )
            .with_kit(Kit {
                head: SetPiece::Guard,
                hands: SetPiece::Guard,
                feet: SetPiece::Guard,
            })
            .with_talents(Talents::from_query("3"));
        player.player_location = P;
        player.stamina = 35.;
        player.rage = 20;
        // Pre-earned Bastion charge, not a new group reward.
        player.relic_barrier_left = 6.;
        g.player = player;
        g.active = Some(0);
        g.next_attacker = 1;
        g.grace = 0.;
        let e = &mut g.enemies[0];
        e.position = [0., -1.3];
        e.heading = [0., 1.];
        e.enter(EnemyPose::Windup);
        e.elapsed = e.kind.warning() - 0.20;
        g
    }

    #[test]
    fn actual_group_samurai_parry_matches_normal_player_rewards_and_its_own_enemy_recovery() {
        let mut g = guard_proc_fixture(FighterClass::Samurai);
        let mut normal = g.player.clone();
        normal.target = Action::new(Move::Windup);
        normal.target.elapsed = 0.57 - 0.20;
        normal.target_wait = 10.;
        let mut hit = None;
        for i in 0..6 {
            let keys = Keys {
                parry: i == 0,
                ..Default::default()
            };
            if i == 0 {
                normal.input(keys);
            }
            let frame = g.step(DT, keys, P, FORWARD);
            let cue = normal.tick(DT, 1.3, 1.);
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                assert_eq!(cue, Some(Cue::Parry));
                break;
            }
        }
        assert_eq!(hit, Some(Cue::Parry));
        assert_eq!(g.player.player_hp, normal.player_hp);
        assert_eq!(g.player.stamina, normal.stamina);
        assert_eq!(g.player.riposte_left, 3.);
        assert_eq!(g.player.riposte_left, normal.riposte_left);
        assert_eq!(g.player.talent_guard_left, 3.);
        assert!(g.player.player.contact_done && g.player.player.talent_recover);
        assert_eq!(g.player.player.contact_done, normal.player.contact_done);
        assert_eq!(g.player.relic_barrier_left, normal.relic_barrier_left);
        assert_eq!(g.enemies[0].pose, EnemyPose::Recovery);
        assert!(!g.enemies[0].recovery_contacted);
        assert_eq!(g.active, Some(0));
        assert_eq!(g.player.target.pose, Move::Idle);
        let next = g.step(DT, Keys::default(), P, FORWARD);
        assert!(next.incoming.is_none());
        assert!(g.player.riposte_left < 3.);
    }

    #[test]
    fn actual_group_barbarian_block_matches_normal_player_rewards_but_actual_attacker_damage() {
        let mut g = guard_proc_fixture(FighterClass::Barbarian);
        let mut normal = g.player.clone();
        normal.target = Action::new(Move::Windup);
        normal.target.elapsed = 0.57 - 0.20;
        normal.target_wait = 10.;
        let start = g.player.player_hp;
        let mut hit = None;
        let mut normal_hit = None;
        for i in 0..6 {
            let keys = Keys {
                parry: i == 0,
                ..Default::default()
            };
            if i == 0 {
                normal.input(keys);
            }
            let frame = g.step(DT, keys, P, FORWARD);
            let cue = normal.tick(DT, 1.3, 1.);
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                normal_hit = cue;
                break;
            }
        }
        // Group Guard 18 minus direct reduction 8, 35% =>3, Bastion /2=>1.
        // Normal enemy base24 is not silently copied into the group.
        assert_eq!(hit, Some(Cue::Block(1)));
        assert_eq!(normal_hit, Some(Cue::Block(2)));
        assert_eq!(g.player.player_hp, start - 1);
        assert_eq!(normal.player_hp, start - 2);
        assert_eq!(g.player.stamina, normal.stamina);
        assert_eq!(g.player.rage, 60);
        assert_eq!(g.player.rage, normal.rage);
        assert_eq!(g.player.relic_barrier_left, 0.);
        assert_eq!(g.player.talent_guard_left, 3.);
        assert_eq!(g.player.talent_guard_left, normal.talent_guard_left);
        assert!(g.player.player.contact_done && g.player.player.talent_recover);
        assert_eq!(
            g.player.riposte_left, 0.,
            "ordinary enemy is not a boss counter window"
        );
        assert_eq!(g.enemies[0].pose, EnemyPose::Recovery);
        let next = g.step(DT, Keys::default(), P, FORWARD);
        assert!(next.incoming.is_none());
        assert_eq!(g.player.rage, 60);
    }

    #[test]
    fn group_late_or_wrong_facing_parry_does_not_grant_talent_or_counter_rewards() {
        for class in [FighterClass::Samurai, FighterClass::Barbarian] {
            let mut g = guard_proc_fixture(class);
            let mut hit = None;
            for i in 0..6 {
                let frame = g.step(
                    DT,
                    Keys {
                        parry: i == 0,
                        ..Default::default()
                    },
                    P,
                    [0., 1.],
                );
                if let Some(incoming) = frame.incoming {
                    hit = Some(incoming.cue);
                    break;
                }
            }
            assert!(matches!(hit, Some(Cue::Hurt(_))));
            assert_eq!(g.player.talent_guard_left, 0.);
            assert_eq!(g.player.riposte_left, 0.);
            if class == FighterClass::Barbarian {
                assert_eq!(g.player.rage, 30);
            }
            // Real attacker contact after the already committed parry
            // window elapsed must hurt, even when facing the right way.
            let mut late = guard_proc_fixture(class);
            late.player.player = Action::new(Move::Parry);
            late.player.player.elapsed = 0.41;
            late.enemies[0].elapsed = late.enemies[0].kind.warning() - 0.02;
            let frame = late.step(DT, Keys::default(), P, FORWARD);
            assert!(matches!(frame.incoming.map(|c| c.cue), Some(Cue::Hurt(_))));
            assert_eq!(late.player.talent_guard_left, 0.);
            assert_eq!(late.player.riposte_left, 0.);
        }
        let mut lethal = guard_proc_fixture(FighterClass::Barbarian);
        lethal.player.player_hp = 1;
        let mut hit = None;
        for i in 0..6 {
            let frame = lethal.step(
                DT,
                Keys {
                    parry: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                break;
            }
        }
        assert_eq!(hit, Some(Cue::Loss));
        assert!(lethal.lost());
        assert_eq!(lethal.player.player.pose, Move::Down);
    }

    #[test]
    fn actual_group_mage_ward_matches_normal_player_rewards_with_actual_direct_or_area_damage() {
        for kind in [EnemyKind::Guard, EnemyKind::Sweeper] {
            let mut g = guard_proc_fixture(FighterClass::Mage);
            let index = if kind == EnemyKind::Guard { 0 } else { 1 };
            if index == 1 {
                g.enemies[0].enter(EnemyPose::Approach);
                g.enemies[1].position = [0., -1.6];
                g.enemies[0].position = [0., 1.35];
                g.enemies[1].heading = [0., 1.];
                g.enemies[1].enter(EnemyPose::Windup);
                g.enemies[1].elapsed = kind.warning() - 0.20;
                g.active = Some(1);
                g.next_attacker = 0;
            }
            let mut normal = g.player.clone();
            let contact = if kind == EnemyKind::Guard {
                0.57
            } else {
                ENEMY_AREA_CONTACT
            };
            normal.target = Action::new(if kind == EnemyKind::Guard {
                Move::Windup
            } else {
                Move::AreaWindup
            });
            normal.target.elapsed = contact - 0.20;
            normal.target_wait = 10.;
            let start = g.player.player_hp;
            let mut hit = None;
            let mut normal_hit = None;
            for i in 0..6 {
                let keys = Keys {
                    parry: i == 0,
                    ..Default::default()
                };
                if i == 0 {
                    normal.input(keys);
                }
                let frame = g.step(DT, keys, P, FORWARD);
                let cue = normal.tick(DT, 1.3, 1.);
                if let Some(incoming) = frame.incoming {
                    hit = Some(incoming.cue);
                    normal_hit = cue;
                    break;
                }
            }
            // Direct Guard 18-8 armor=10 /2 Ward /2 Bastion=2.
            // Sweeper 14 area ignores direct armor /2 /2 =>3.
            let expected = if kind == EnemyKind::Guard { 2 } else { 3 };
            assert_eq!(hit, Some(Cue::Block(expected)));
            assert_eq!(normal_hit, Some(Cue::Block(4)));
            assert_eq!(g.player.player_hp, start - expected);
            assert_eq!(g.player.stamina, normal.stamina);
            let direct_bonus = if kind == EnemyKind::Guard { 12. } else { 0. };
            assert!(
                (g.player.stamina - 35. - g.player.combat_time * 29. - direct_bonus).abs() < 0.001
            );
            assert_eq!(g.player.mana, normal.mana);
            assert!(g.player.mana > 80. && g.player.mana < 85.);
            assert_eq!(g.player.relic_barrier_left, 0.);
            assert_eq!(g.player.talent_guard_left, 3.);
            assert_eq!(g.player.talent_guard_left, normal.talent_guard_left);
            assert!(g.player.player.contact_done && g.player.player.talent_recover);
            assert_eq!(g.player.player.pose, Move::Parry);
            assert_eq!(g.player.mana_cost_q(), 10.);
            assert_eq!(g.player.target.pose, Move::Idle);
            assert_eq!(g.enemies[index].pose, EnemyPose::Recovery);
            let next = g.step(DT, Keys::default(), P, FORWARD);
            assert!(next.incoming.is_none());
            assert!(g.player.talent_guard_left < 3.);
        }
    }

    #[test]
    fn actual_group_unblocked_hit_clears_player_flow_and_focus_and_only_direct_grants_guard_set() {
        for class in [FighterClass::Archer, FighterClass::Barbarian] {
            let mut g = guard_proc_fixture(class);
            g.player.archer_focus_hits = 2;
            g.player.archer_focus_left = 3.;
            g.player.buffered = true;
            g.player.queued_link = Some(Link::E);
            g.player.flow_count = 2;
            g.player.flow_left = 1.5;
            let mut normal = g.player.clone();
            normal.target = Action::new(Move::Windup);
            normal.target.elapsed = 0.57 - 0.20;
            normal.target_wait = 10.;
            let start = g.player.player_hp;
            let mut hit = None;
            let mut normal_hit = None;
            for _ in 0..6 {
                let frame = g.step(DT, Keys::default(), P, FORWARD);
                let cue = normal.tick(DT, 1.3, 1.);
                if let Some(incoming) = frame.incoming {
                    hit = Some(incoming.cue);
                    normal_hit = cue;
                    break;
                }
            }
            assert_eq!(hit, Some(Cue::Hurt(5)));
            assert_eq!(normal_hit, Some(Cue::Hurt(8)));
            assert_eq!(g.player.player_hp, start - 5);
            assert_eq!(g.player.stamina, normal.stamina);
            assert_eq!(g.player.rage, normal.rage);
            assert_eq!(g.player.relic_barrier_left, 0.);
            assert_eq!(g.player.player.pose, Move::Hit);
            assert_eq!(g.player.archer_focus_hits, 0);
            assert!(!g.player.buffered);
            assert!(g.player.queued_link.is_none());
            assert_eq!(g.player.flow_count, 0);
            assert_eq!(g.player.talent_guard_left, 0.);
        }
    }

    #[test]
    fn group_ward_spends_mana_but_no_confirmed_reward_on_geometry_miss_or_late_ward() {
        let mut missed = guard_proc_fixture(FighterClass::Mage);
        let mut hit = None;
        for i in 0..6 {
            let frame = missed.step(
                DT,
                Keys {
                    parry: i == 0,
                    ..Default::default()
                },
                [3., 0.],
                FORWARD,
            );
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                break;
            }
        }
        assert_eq!(hit, Some(Cue::AreaBlast));
        assert!(missed.player.mana < 85.);
        assert_eq!(missed.player.talent_guard_left, 0.);
        assert!(missed.player.relic_barrier_left > 5.);
        assert!(!missed.player.player.talent_recover);

        let mut late = guard_proc_fixture(FighterClass::Mage);
        late.player.player = Action::new(Move::Parry);
        late.player.player.elapsed = 0.42;
        late.enemies[0].elapsed = late.enemies[0].kind.warning() - 0.02;
        let f = late.step(DT, Keys::default(), P, FORWARD);
        assert!(matches!(f.incoming.map(|c| c.cue), Some(Cue::Hurt(_))));
        assert_eq!(late.player.talent_guard_left, 0.);
        assert_eq!(late.player.player.pose, Move::Hit);

        let mut lethal = guard_proc_fixture(FighterClass::Mage);
        lethal.player.player_hp = 1;
        let mut hit = None;
        for i in 0..6 {
            let frame = lethal.step(
                DT,
                Keys {
                    parry: i == 0,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                break;
            }
        }
        assert_eq!(hit, Some(Cue::Loss));
        assert!(lethal.lost());
        assert_eq!(lethal.player.player.pose, Move::Down);
    }

    #[test]
    fn actual_group_evade_uses_one_shared_player_transaction_matching_normal_duel() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let mut g = defensive_proc_fixture(class);
            let mut normal = g.player.clone();
            normal.target = Action::new(Move::Windup);
            normal.target.elapsed = 0.57 - 0.20;
            normal.target_wait = 10.;
            let mut hit = None;
            let mut before_stamina = 0.;
            for i in 0..6 {
                let keys = Keys {
                    dodge: i == 0,
                    ..Default::default()
                };
                if i == 0 {
                    normal.input(keys);
                    before_stamina = normal.stamina;
                }
                let frame = g.step(DT, keys, P, FORWARD);
                let cue = normal.tick(DT, 1.3, 1.);
                if let Some(incoming) = frame.incoming {
                    hit = Some(incoming.cue);
                    assert_eq!(cue, Some(Cue::DodgeAvoided));
                    break;
                }
            }
            assert_eq!(hit, Some(Cue::DodgeAvoided));
            assert_eq!(g.player.player_hp, normal.player_hp);
            assert!(g.player.relic_ready);
            assert_eq!(g.player.relic_ready, normal.relic_ready);
            assert_eq!(g.player.stamina, normal.stamina);
            assert_eq!(before_stamina + 14., g.player.stamina);
            assert_eq!(g.player.dash_left, normal.dash_left);
            assert_eq!(g.player.heavy_left, normal.heavy_left);
            assert_eq!(g.player.wind_left, normal.wind_left);
            assert_eq!(g.player.talent_evade_left, normal.talent_evade_left);
            assert_eq!(g.player.rage, normal.rage);
            assert_eq!(g.player.mana, normal.mana);
            // Recovery does not repeat the confirmed token or the refund.
            let stamina = g.player.stamina;
            let next = g.step(DT, Keys::default(), P, FORWARD);
            assert!(next.incoming.is_none());
            assert_eq!(g.player.stamina, stamina);
        }
    }

    #[test]
    fn actual_archer_backstep_uses_defensive_armor_and_set_once_on_real_contact() {
        let mut g = defensive_proc_fixture(FighterClass::Archer);
        g.player.armor = Armor::Guard;
        g.player.kit = Kit {
            head: SetPiece::Guard,
            hands: SetPiece::Guard,
            feet: SetPiece::Guard,
        };
        g.player.stamina = 35.;
        let mut normal = g.player.clone();
        normal.target = Action::new(Move::Windup);
        normal.target.elapsed = 0.57 - 0.20;
        normal.target_wait = 10.;
        let mut hit = None;
        for i in 0..6 {
            let keys = Keys {
                parry: i == 0,
                ..Default::default()
            };
            if i == 0 {
                normal.input(keys);
            }
            let frame = g.step(DT, keys, P, FORWARD);
            let cue = normal.tick(DT, 1.3, 1.);
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                assert_eq!(cue, Some(Cue::DodgeAvoided));
                break;
            }
        }
        assert_eq!(hit, Some(Cue::DodgeAvoided));
        assert_eq!(g.player.stamina, normal.stamina);
        assert!(g.player.stamina > 35. + 14. + 16. + 12.);
        assert!(g.player.relic_ready);
        assert_eq!(g.player.talent_evade_left, 3.);
        assert_eq!(g.player.heavy_left, normal.heavy_left);
        let before = g.player.stamina;
        let next = g.step(DT, Keys::default(), P, FORWARD);
        assert!(next.incoming.is_none());
        assert!((g.player.stamina - before - 29. * DT).abs() < 0.001);
    }

    #[test]
    fn group_geometric_miss_does_not_grant_confirmed_evade_reward() {
        let mut g = defensive_proc_fixture(FighterClass::Samurai);
        let mut hit = None;
        for i in 0..6 {
            let frame = g.step(
                DT,
                Keys {
                    dodge: i == 0,
                    ..Default::default()
                },
                [3., 0.],
                FORWARD,
            );
            if let Some(incoming) = frame.incoming {
                hit = Some(incoming.cue);
                break;
            }
        }
        assert_eq!(hit, Some(Cue::AreaBlast));
        assert!(!g.player.relic_ready);
        assert_eq!(g.player.wind_left, 0.);
        assert_eq!(g.player.talent_evade_left, 0.);
        assert_eq!(g.player.stamina, 70. - g.player.dodge_cost());
    }

    #[test]
    fn committed_attacks_alternate_with_real_dodgeable_contacts_and_grace() {
        let mut g = fixture();
        g.grace = 0.0;
        let mut warnings = Vec::new();
        let mut incoming = Vec::new();
        for _ in 0..260 {
            let near_contact = g.active.is_some_and(|i| {
                let e = g.enemies[i];
                e.pose == EnemyPose::Windup && e.elapsed >= e.kind.warning() - 0.25
            });
            let e = g.step(
                DT,
                Keys {
                    dodge: near_contact,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            let active_count = g
                .enemies
                .iter()
                .filter(|e| matches!(e.pose, EnemyPose::Windup | EnemyPose::Recovery))
                .count();
            assert!(active_count <= 1, "never two committed threats");
            if let Some(i) = e.warning {
                warnings.push((i, g.player.combat_time));
            }
            if let Some(c) = e.incoming {
                assert_eq!(
                    c.cue,
                    Cue::DodgeAvoided,
                    "one legal dodge per separated threat"
                );
                incoming.push((c.index, g.player.combat_time));
            }
        }
        assert!(warnings.len() >= 4);
        assert_eq!(
            &warnings.iter().take(4).map(|p| p.0).collect::<Vec<_>>(),
            &[0, 1, 0, 1]
        );
        assert!(incoming.len() >= 4);
        for ((i, impact), (_, next_warning)) in incoming.iter().zip(warnings.iter().skip(1)) {
            assert!(next_warning - impact >= g.enemies[*i].kind.recovery() + HANDOFF_GRACE - 0.051);
        }
        assert_eq!(g.player.player_hp, 100);
    }

    #[test]
    fn locked_directional_warning_has_real_safe_side_and_sweep_radial_exit() {
        let guard = EnemyKind::Guard;
        assert!(guard.hits(P, [0., 1.], [0., 1.9]));
        assert!(!guard.hits(P, [0., 1.], [1.9, 0.]));
        assert!(!guard.hits(P, [0., 1.], [0., 2.01]));
        let sweeper = EnemyKind::Sweeper;
        assert!(sweeper.hits(P, [0., 1.], [2.60, 0.]));
        assert!(!sweeper.hits(P, [0., 1.], [2.70, 0.]));
        let mut g = fixture();
        g.grace = 0.0;
        let first = g.step(DT, Keys::default(), P, FORWARD);
        assert_eq!(first.warning, Some(0));
        let origin = g.enemies[0].position;
        let heading = g.enemies[0].heading;
        // Pure geometry fixture models the result of a movement adapter
        // stepping to the flank; the enemy remains locked to old heading.
        let safe = add(origin, [1.70, 0.]);
        let mut contact = None;
        for _ in 0..15 {
            let e = g.step(DT, Keys::default(), safe, FORWARD);
            if e.incoming.is_some() {
                contact = e.incoming;
                break;
            }
        }
        assert_eq!(contact.unwrap().cue, Cue::AreaBlast);
        assert_eq!(g.player.player_hp, 100);
        assert_eq!(g.enemies[0].position, origin);
        assert_eq!(g.enemies[0].heading, heading);
    }

    #[test]
    fn e_interrupt_still_enforces_recovery_and_guard_can_be_parried() {
        let mut g = fixture();
        g.enemies[0].enter(EnemyPose::Windup);
        g.active = Some(0);
        let hit = attack(
            &mut g,
            Keys {
                heavy: true,
                ..Default::default()
            },
            FORWARD,
        );
        assert_eq!(hit.hits, [15, 15]);
        assert!(hit.incoming.is_none());
        assert_eq!(g.enemies[0].pose, EnemyPose::Recovery);
        assert_eq!(g.active, Some(0));
        assert_eq!(g.player.player_hp, 100);

        let mut g = fixture();
        g.grace = 0.0;
        let mut parried = false;
        for _ in 0..18 {
            let timely = g.active == Some(0)
                && g.enemies[0].pose == EnemyPose::Windup
                && g.enemies[0].elapsed >= EnemyKind::Guard.warning() - 0.20;
            let e = g.step(
                DT,
                Keys {
                    parry: timely,
                    ..Default::default()
                },
                P,
                FORWARD,
            );
            if let Some(c) = e.incoming {
                assert_eq!(c.cue, Cue::Parry);
                parried = true;
                break;
            }
        }
        assert!(parried);
        assert_eq!(g.player.player_hp, 100);
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn v4_restores_actual_ranged_contacts_and_locked_mage_e_without_replay() {
        for class in [FighterClass::Archer, FighterClass::Mage] {
            for keys in [
                Keys {
                    light: true,
                    ..Default::default()
                },
                Keys {
                    dash: true,
                    ..Default::default()
                },
                Keys {
                    heavy: true,
                    ..Default::default()
                },
            ] {
                let mut g = if class == FighterClass::Archer {
                    archer_fixture()
                } else {
                    mage_fixture()
                };
                // Both targets still real; Mage E locks the closest and hits only valid geometry.
                let mut saw_flight = false;
                let mut saw_cast = false;
                let mut saw_contact = false;
                let mut seen_ids = std::collections::BTreeSet::new();
                for i in 0..55 {
                    let keys = if i == 0 { keys } else { Keys::default() };
                    let snapshot = serde_json::to_string(&g).unwrap();
                    let mut restore: GroupTraining = serde_json::from_str(&snapshot).unwrap();
                    let raw = g.encode_dev_checkpoint(class, false).unwrap();
                    let mut dev = GroupTraining::decode_dev_checkpoint(&raw, class, false).unwrap();
                    assert!(
                        restore.validates_full_training_snapshot(),
                        "{class:?} {i}: {snapshot}"
                    );
                    assert!(g.validates_full_training_snapshot());
                    let socket = Some((P, 1.2 + i as f32 * 0.01));
                    g.begin_input(keys, FORWARD);
                    restore.begin_input(keys, FORWARD);
                    dev.begin_input(keys, FORWARD);
                    let a = g.resolve_after_move_with_socket(DT, P, socket);
                    let b = restore.resolve_after_move_with_socket(DT, P, socket);
                    let c = dev.resolve_after_move_with_socket(DT, P, socket);
                    assert_eq!(a.impacts, c.impacts);
                    assert_eq!(a.hits, c.hits);
                    assert_eq!(a.release, c.release);
                    assert_eq!(a.spell_impact, c.spell_impact);
                    assert_eq!(
                        g.encode_dev_checkpoint(class, false),
                        dev.encode_dev_checkpoint(class, false)
                    );
                    assert_eq!(a.release, b.release);
                    assert_eq!(a.impacts, b.impacts);
                    assert_eq!(a.hits, b.hits);
                    assert_eq!(a.spell_impact, b.spell_impact);
                    assert_eq!(a.spell_hits, b.spell_hits);
                    assert_eq!(
                        a.incoming.map(|c| (c.index, c.cue)),
                        b.incoming.map(|c| (c.index, c.cue))
                    );
                    assert_eq!(
                        serde_json::to_value(&g).unwrap(),
                        serde_json::to_value(&restore).unwrap()
                    );
                    for (id, _, _) in a.impacts {
                        assert!(seen_ids.insert(id), "same wave budget consumed twice");
                    }
                    saw_flight |= !g.flights.is_empty();
                    saw_cast |= g.cast_center.is_some();
                    saw_contact |= a.hits != [0, 0];
                    // Continue from the restored state on every frame.
                    g = restore;
                }
                if class == FighterClass::Mage && keys.heavy {
                    assert!(saw_cast);
                } else {
                    assert!(saw_flight);
                }
                assert!(saw_contact);
            }
        }
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn v4_rejects_bad_wave_geometry_ids_budget_and_legacy_ranged_state() {
        let mut g = archer_fixture();
        for i in 0..30 {
            ranged_frame(
                &mut g,
                Keys {
                    heavy: i == 0,
                    ..Default::default()
                },
                Some(P),
            );
            if !g.flights.is_empty() {
                break;
            }
        }
        assert!(g.validates_full_training_snapshot());
        let mut cases = Vec::new();
        let mut bad = g.clone();
        bad.version = 1;
        cases.push(bad);
        let mut bad = g.clone();
        bad.next_wave = 0;
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights.push(bad.flights[0].clone());
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].arrows.clear();
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].arrows[0].remaining = -1.;
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].arrows[0].heading = [0., 0.];
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].arrows[0].position[0] += 0.5;
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].release_height = f32::NAN;
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].arrows[0].index = 127;
        cases.push(bad);
        let mut bad = g.clone();
        bad.flights[0].direction = [f32::INFINITY, 0.];
        cases.push(bad);
        let mut bad = g.clone();
        bad.enemies.swap(0, 1);
        cases.push(bad);
        let mut bad = g.clone();
        bad.cast_center = Some(P);
        cases.push(bad);
        let mut bad = g.clone();
        bad.enemies.iter_mut().for_each(|e| {
            e.hp = 0;
            e.enter(EnemyPose::Down);
        });
        cases.push(bad);
        for bad in cases {
            assert!(!bad.validates_full_training_snapshot());
        }
        let mut v = serde_json::to_value(&g).unwrap();
        v.as_object_mut().unwrap().remove("flights");
        assert!(serde_json::from_value::<GroupTraining>(v).is_err());
    }

    #[cfg(feature = "checkpoint-codec")]
    #[test]
    fn training_snapshot_roundtrip_retains_both_hp_token_pose_and_one_shared_clock() {
        let mut g = fixture();
        assert_eq!(
            attack(
                &mut g,
                Keys {
                    dash: true,
                    ..Default::default()
                },
                FORWARD
            )
            .hits,
            [31, 0]
        );
        idle(&mut g, 8);
        assert!(g.player.dash_left > 0.0);
        assert!(g.active.is_some());
        assert!(g.validates_training_snapshot());
        let serialized = serde_json::to_string(&g).unwrap();
        let mut restored: GroupTraining = serde_json::from_str(&serialized).unwrap();
        assert!(restored.validates_training_snapshot());
        assert_eq!(restored.enemies[0].hp, 65);
        assert_eq!(restored.enemies[1].hp, 112);
        assert_eq!(restored.active, g.active);
        assert_eq!(restored.player.dash_left, g.player.dash_left);
        assert_eq!(restored.player.combat_time, g.player.combat_time);
        assert_eq!(
            restored.enemies[restored.active.unwrap()].heading,
            g.enemies[g.active.unwrap()].heading
        );
        for _ in 0..12 {
            let a = g.step(DT, Keys::default(), P, FORWARD);
            let b = restored.step(DT, Keys::default(), P, FORWARD);
            assert_eq!(a.hits, b.hits);
            assert_eq!(
                a.incoming.map(|c| (c.index, c.cue)),
                b.incoming.map(|c| (c.index, c.cue))
            );
        }
        assert_eq!(g.player.player_hp, restored.player.player_hp);
        // Snapshot after already-landed incoming hit cannot re-trigger it on
        // the next frame because the committed enemy is in Recovery.
        let now = serde_json::to_string(&restored).unwrap();
        let mut after: GroupTraining = serde_json::from_str(&now).unwrap();
        assert!(after.validates_training_snapshot());
        assert!(after
            .step(DT, Keys::default(), P, FORWARD)
            .incoming
            .is_none());

        // Corrupt/out-of-scope states never become a valid resumable fixture.
        restored.enemies[0].hp = 999;
        assert!(!restored.validates_training_snapshot());
        let mut bad: GroupTraining = serde_json::from_str(&serialized).unwrap();
        bad.enemies[1].position = [500., 0.];
        assert!(!bad.validates_training_snapshot());
        let mut bad: GroupTraining = serde_json::from_str(&serialized).unwrap();
        bad.enemies[0].pose = EnemyPose::Windup;
        bad.enemies[1].pose = EnemyPose::Windup;
        assert!(!bad.validates_training_snapshot());
        let mut bad: GroupTraining = serde_json::from_str(&serialized).unwrap();
        bad.player.target_hp = 1;
        assert!(!bad.validates_training_snapshot());
        let mut bad: GroupTraining = serde_json::from_str(&serialized).unwrap();
        bad.grace = 0.55;
        assert!(!bad.validates_training_snapshot());
        let mut bad: GroupTraining = serde_json::from_str(&serialized).unwrap();
        bad.enemies[1].position = bad.enemies[0].position;
        assert!(!bad.validates_training_snapshot());
    }
}
