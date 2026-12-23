//! Two-enemy migration core, not a shipped arena. No second player/Duel is
//! created. The one standard melee fighter uses the exact existing input, contact and
//! cooldown clock; separate enemy records own only their own geometry/HP/AI.
//! This feature stays out of normal builds and is not connected to rewards,
//! the map, projectiles, equipment, talents or campaign saves.
// The feature is intentionally not called by Bevy until the migration is done.
#![cfg_attr(not(test), allow(dead_code))]
use super::*;

const VERSION: u8 = 1;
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
}
impl EnemyKind {
    pub fn max_hp(self) -> u16 {
        match self {
            Self::Guard => 96,
            Self::Sweeper => 112,
        }
    }
    // Guard is a narrower, parryable thrust. Sweeper is an actual radial
    // attack with a longer tell, and cannot be sword-parried.
    pub fn warning(self) -> f32 {
        match self {
            Self::Guard => 0.62,
            Self::Sweeper => ENEMY_AREA_CONTACT,
        }
    }
    pub fn recovery(self) -> f32 {
        match self {
            Self::Guard => 0.82,
            Self::Sweeper => 1.05,
        }
    }
    pub fn radius(self) -> f32 {
        match self {
            Self::Guard => 1.92,
            Self::Sweeper => ENEMY_AREA_RADIUS,
        }
    }
    pub fn base_damage(self) -> u8 {
        match self {
            Self::Guard => 18,
            Self::Sweeper => 14,
        }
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
        }
    }
    fn enter(&mut self, pose: EnemyPose) {
        self.pose = pose;
        self.elapsed = 0.0;
        self.recovery_contacted = false;
    }
    fn recover(&mut self, duration: f32, contacted: bool) {
        self.enter(EnemyPose::Recovery);
        self.recovery_for = duration;
        self.recovery_contacted = contacted;
    }
    pub fn recovery_for(self) -> f32 {
        self.recovery_for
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
    pub player_contact: Option<PlayerContact>,
    pub incoming: Option<EnemyContact>,
    pub warning: Option<usize>,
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
    player: Duel,
    facing: Point,
    enemies: [Enemy; 2],
    active: Option<usize>,
    next_attacker: usize,
    grace: f32,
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

    pub fn new() -> Self {
        Self::with_class(FighterClass::Samurai).unwrap()
    }

    pub fn with_class(class: FighterClass) -> Option<Self> {
        if !matches!(class, FighterClass::Samurai | FighterClass::Barbarian) {
            return None;
        }
        let mut player = Self::base_player().with_class(class);
        player.player_location = [0.0, 3.8];
        Some(Self {
            version: VERSION,
            player,
            facing: [0., -1.],
            enemies: [
                Enemy::new(EnemyKind::Guard, [-1.2, -0.5]),
                Enemy::new(EnemyKind::Sweeper, [1.2, -1.0]),
            ],
            active: None,
            next_attacker: 0,
            grace: 0.45,
        })
    }

    pub fn player(&self) -> &Duel {
        &self.player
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

    /// Input is committed before the existing movement adapter computes its
    /// actual dash/roll displacement. No timer is advanced here.
    pub fn begin_input(&mut self, keys: Keys, heading: Point) -> bool {
        if self.won() || self.lost() || heading.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let old = self.player.player;
        self.player.input(keys);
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
            Move::Idle | Move::Walk | Move::Run => mul(walk, 4.65 * dt),
            Move::Dodge if a.elapsed < DODGE_MOVEMENT => mul(
                dir,
                roll_distance(a.elapsed + dt) - roll_distance(a.elapsed),
            ),
            Move::Dash if a.elapsed < 0.24 => mul(dir, 10.4 * dt.min(0.24 - a.elapsed)),
            Move::Light(_) if a.elapsed < 0.12 => mul(dir, 1.35 * dt.min(0.12 - a.elapsed)),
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
        let mut events = FrameEvents::default();
        if self.won() || self.lost() || !dt.is_finite() || dt <= 0.0 || !point_valid(position) {
            return events;
        }
        let dt = dt.min(0.05);
        self.player.player_location = position;
        self.player.tick_player_timers(dt);
        self.player.advance_player_action(dt);
        self.grace = (self.grace - dt).max(0.0);
        self.advance_approach(dt);

        // A single call consumes the real ContactDone bit. X and Q choose one
        // qualified opponent; E checks all actual positions independently.
        // Never iterate whole player input/timers/on-contact state per target.
        if let Some(contact) = self.player.take_player_contact(None, false) {
            events.player_contact = Some(contact);
            let area = matches!(contact.cue, Cue::Heavy(_));
            let mut candidates = [None; 2];
            for (i, e) in self.enemies.iter().enumerate() {
                let delta = sub(e.position, position);
                let distance = length(delta);
                let bearing = dot(self.facing, unit(delta));
                if e.alive() && contact.hits(distance, bearing) {
                    candidates[i] = Some(distance);
                }
            }
            if area {
                for (i, eligible) in candidates.iter().enumerate() {
                    if eligible.is_some() {
                        events.hits[i] = self.damage_enemy(i, contact);
                    }
                }
            } else {
                // Nearest actual intersecting target; stable id is tie-break.
                let pick = candidates
                    .iter()
                    .enumerate()
                    .filter_map(|(i, d)| d.map(|d| (i, d)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i);
                if let Some(i) = pick {
                    events.hits[i] = self.damage_enemy(i, contact);
                }
            }
            if self.player.class == FighterClass::Barbarian
                && matches!(contact.cue, Cue::Light(..))
                && events.hits != [0, 0]
            {
                self.player.rage = (self.player.rage + 15).min(100);
            }
            self.player.signal(if events.hits == [0, 0] {
                Cue::Miss
            } else {
                contact.cue
            });
        }

        // Defeating/interruption happens before the enemy contact in the same
        // simulation frame, consistent with the production Duel.
        if !self.won() {
            if let Some(i) = self.active {
                self.advance_active(i, dt, &mut events);
            }
            if self.active.is_none() && self.grace == 0.0 && !self.lost() {
                self.begin_warning(&mut events);
            }
        }
        if !self.won() && !self.lost() {
            self.player.finish_player_action();
        }
        events
    }

    fn release_token(&mut self) {
        self.active = None;
        self.grace = self.grace.max(HANDOFF_GRACE);
    }

    fn damage_enemy(&mut self, index: usize, contact: PlayerContact) -> u16 {
        let e = &mut self.enemies[index];
        let damage = u16::from(contact.damage).min(e.hp);
        e.hp -= damage;
        let token = self.active == Some(index);
        if e.hp == 0 {
            e.enter(EnemyPose::Down);
            if token {
                self.release_token();
            }
        } else if e.pose == EnemyPose::Windup && matches!(contact.cue, Cue::Heavy(_)) {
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
            let stop = if e.kind == EnemyKind::Guard {
                1.38
            } else {
                1.82
            };
            let advance = (pursuit_speed(dist, false) * dt).min((dist - stop).max(0.0));
            let mut next = add(e.position, mul(dir, advance));
            if other.alive() && length(sub(next, other.position)) < BODY_SEPARATION {
                let side = if i == 0 { -1.0 } else { 1.0 };
                let flank = [-dir[1] * side, dir[0] * side];
                next = add(e.position, mul(flank, 1.65 * dt));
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
            if e.pose == EnemyPose::Approach && length(delta) <= e.kind.radius() {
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
            } else if self.player.player.pose == Move::Dodge
                && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.player.elapsed)
            {
                Cue::DodgeAvoided
            } else if kind == EnemyKind::Guard
                && self.player.class == FighterClass::Barbarian
                && self.player.player.pose == Move::Parry
                && (0.05..=0.40).contains(&self.player.player.elapsed)
                && dot(self.facing, unit(sub(origin, p))) > 0.05
            {
                let direct = kind
                    .base_damage()
                    .saturating_sub(self.player.direct_reduction())
                    .max(1);
                let damage = ((u16::from(direct) * 35 / 100) as u8).max(1);
                let damage = self
                    .player
                    .absorb_relic(self.player.typed_damage(damage, DamageKind::Physical));
                self.player.player_hp = self.player.player_hp.saturating_sub(damage);
                self.player.rage = (self.player.rage + 25).min(100);
                self.player.lost = self.player.player_hp == 0;
                if self.player.lost {
                    self.player.player = Action::new(Move::Down);
                    Cue::Loss
                } else {
                    Cue::Block(damage)
                }
            } else if kind == EnemyKind::Guard
                && self.player.class == FighterClass::Samurai
                && self.player.player.pose == Move::Parry
                && (PARRY_BEGIN..=PARRY_END).contains(&self.player.player.elapsed)
                && dot(self.facing, unit(sub(origin, p))) > 0.05
            {
                e.recover(1.15, false);
                Cue::Parry
            } else {
                let damage = kind.base_damage();
                let damage = if kind == EnemyKind::Guard {
                    damage.saturating_sub(self.player.direct_reduction()).max(1)
                } else {
                    damage
                };
                let damage = self
                    .player
                    .absorb_relic(self.player.typed_damage(damage, DamageKind::Physical));
                self.player.player_hp = self.player.player_hp.saturating_sub(damage);
                if self.player.class == FighterClass::Barbarian {
                    self.player.rage = (self.player.rage + 10).min(100);
                }
                self.player.lost = self.player.player_hp == 0;
                self.player.player = Action::new(if self.player.lost {
                    Move::Down
                } else {
                    Move::Hit
                });
                self.player.buffered = false;
                self.player.break_flow();
                if self.player.lost {
                    Cue::Loss
                } else {
                    Cue::Hurt(damage)
                }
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
        if self.version != VERSION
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
            || !matches!(
                self.player.class,
                FighterClass::Samurai | FighterClass::Barbarian
            )
            || !self
                .player
                .validates_checkpoint(&Self::base_player().with_class(self.player.class))
        {
            return false;
        }
        for (i, e) in self.enemies.iter().enumerate() {
            let kind = if i == 0 {
                EnemyKind::Guard
            } else {
                EnemyKind::Sweeper
            };
            if e.kind != kind
                || e.hp > kind.max_hp()
                || !point_valid(e.position)
                || !unit_valid(e.heading)
                || (e.hp == 0) != (e.pose == EnemyPose::Down)
                || !(0.0..=1.15).contains(&e.recovery_for)
                || e.pose == EnemyPose::Recovery && e.recovery_for < kind.recovery()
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
