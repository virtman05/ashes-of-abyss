//! Deterministic diagnostic, not Bevy/native rendering or browser acceptance.
//! Build with `rustc --edition 2021 -O tests/combat-matrix.rs -o /tmp/ashes-combat-matrix`.
//! Imports the actual game rules unchanged. See combat-matrix.md for model limitations.
#![allow(dead_code, unexpected_cfgs)]
mod duel {
    // Include unchanged production code; these child-module diagnostics only read
    // private action flags, and never write combat state or replace damage rules.
    include!("../src/samurai/duel.rs");
    impl Duel {
        pub fn diagnostic_melee_attempt(&self, dt: f32) -> Option<&'static str> {
            if self.ranged_hit.is_some() || self.player.contact_done {
                return None;
            }
            let (source, contact) = match self.player.pose {
                Move::Light(_) => ("X", LIGHT_CONTACT),
                Move::Dash => ("Q", self.player.q_contact()),
                Move::Heavy => ("E", HEAVY_CONTACT),
                _ => return None,
            };
            (self.player.elapsed + dt >= contact).then_some(source)
        }
        // Forecast using the real action constructor on a throwaway clone.
        // This consumes no resources or timers in the actual simulated duel.
        pub fn diagnostic_q_contact(&self) -> f32 {
            let mut probe = self.clone();
            probe.begin_action(
                if matches!(probe.class, FighterClass::Mage | FighterClass::Archer) {
                    Move::Shoot(Shot::Pierce)
                } else {
                    Move::Dash
                },
                false,
            );
            probe.player.q_contact()
        }
        pub fn diagnostic_rot_due(&self, dt: f32) -> bool {
            self.is_king()
                && self.elite_phase() == 2
                && self.rot_pulse_left <= dt
                && self.rot_pools.iter().any(|pool| {
                    pool.left > dt
                        && GroundHazard::Rot.contains(
                            0,
                            [
                                self.player_location[0] - pool.center[0],
                                self.player_location[1] - pool.center[1],
                            ],
                        )
                })
        }
    }
}
use duel::*;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, Mul, Neg, Sub};

const DT: f32 = 1.0 / 60.0;
const MAX_SECONDS: u32 = 900;
const PLAYER_START: V = V(0., 3.8);
const TARGET_START: V = V(0., -0.5);

#[derive(Clone, Copy, Debug, Default)]
struct V(f32, f32);
impl V {
    fn arr(self) -> [f32; 2] {
        [self.0, self.1]
    }
    fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1
    }
    fn unit(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self * (1. / l)
        } else {
            Self(0., 0.)
        }
    }
    fn limit(self, m: f32) -> Self {
        if self.len() > m {
            self.unit() * m
        } else {
            self
        }
    }
    fn inside(self) -> Self {
        let [x, z] = clamp_arena(self.0, self.1);
        Self(x, z)
    }
    fn dist(self, b: Self) -> f32 {
        (self - b).len()
    }
    fn perp(self) -> Self {
        Self(self.1, -self.0)
    }
    fn rotate(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self(self.0 * c + self.1 * s, self.1 * c - self.0 * s)
    }
    fn zero(self) -> bool {
        self.len() < 1e-6
    }
}
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        V(-self.0, -self.1)
    }
}

#[derive(Clone, Copy, Debug)]
enum Encounter {
    Bastion,
    King,
    Queen,
    Hunter,
    Executioner,
    CoffinGuard,
    ObsidianKnight,
    AshEater,
}
#[derive(Clone, Copy, Debug)]
enum Tier {
    Starter,
    Synergy,
    Forged,
    Active,
    ActiveAlt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tactic {
    Basic,
    Rotation,
    Spam,
}
#[derive(Clone, Copy, Debug)]
enum Controller {
    Initial,
    Revised,
}
#[derive(Clone, Copy, Debug)]
struct Build {
    gear: Gear,
    weapon: Weapon,
    armor: Armor,
    kit: Kit,
    technique: Technique,
    q_skill: QSkill,
    talents: u16,
    rune: Rune,
    cards: &'static str,
    fw: &'static str,
    fa: &'static str,
}
fn build(c: FighterClass, t: Tier) -> Build {
    use FighterClass::*;
    let (base, alt, tech, mask) = match c {
        Samurai => (Weapon::Katana, Weapon::Storm, Technique::FollowThrough, 12),
        Barbarian => (Weapon::Axe, Weapon::Maul, Technique::Berserk, 12),
        Archer => (Weapon::Recurve, Weapon::Longbow, Technique::ArrowChain, 3),
        Mage => (Weapon::RuneStaff, Weapon::Orb, Technique::AshCircle, 12),
    };
    let active = matches!(t, Tier::Active | Tier::ActiveAlt);
    let synergy = matches!(t, Tier::Synergy | Tier::Forged | Tier::ActiveAlt);
    let forged = matches!(t, Tier::Forged);
    let (active_tech, q_skill) = if active {
        match c {
            Samurai => (Technique::LunarCleave, QSkill::MoonCrescent),
            Barbarian => (Technique::ForwardFracture, QSkill::GroundSmash),
            Archer if matches!(t, Tier::Active) => (Technique::SnareStar, QSkill::MoonThread),
            Archer => (Technique::ArrowChain, QSkill::MoonThread),
            Mage => (Technique::VoidNova, QSkill::StarCharges),
        }
    } else {
        (Technique::None, QSkill::Dash)
    };
    Build {
        gear: if synergy { Gear::Seal } else { Gear::Standard },
        weapon: if active && c == Archer {
            if synergy {
                Weapon::ArcanePistol
            } else {
                Weapon::Crossbow
            }
        } else if synergy {
            alt
        } else {
            base
        },
        armor: if synergy { Armor::Guard } else { Armor::Ronin },
        kit: if synergy {
            Kit {
                head: SetPiece::Guard,
                hands: SetPiece::Guard,
                feet: SetPiece::Plain,
            }
        } else {
            Kit::default()
        },
        technique: if active {
            active_tech
        } else if synergy {
            tech
        } else {
            Technique::None
        },
        q_skill,
        talents: if synergy { mask } else { 0 },
        rune: if synergy { Rune::Ember } else { Rune::None },
        cards: if synergy { "aftershock" } else { "" },
        fw: if forged { "1" } else { "0" },
        fa: if forged { "1" } else { "0" },
    }
}
impl Build {
    fn create(self, c: FighterClass, e: Encounter) -> Duel {
        Duel::equipped(matches!(e, Encounter::Hunter), self.gear)
            .with_class(c)
            .with_technique(self.technique)
            .with_q_skill(self.q_skill)
            .with_equipment(self.weapon, self.armor)
            .with_kit(self.kit)
            .with_cards(Cards::from_query(self.cards))
            .with_rune(self.rune)
            .with_talents(Talents::from_query(&self.talents.to_string()))
            .with_forge(self.fw, self.fa)
            .with_elite_guard(matches!(
                e,
                Encounter::King
                    | Encounter::Queen
                    | Encounter::CoffinGuard
                    | Encounter::ObsidianKnight
            ))
            .with_boss(matches!(e, Encounter::King | Encounter::Queen))
            .with_shield(matches!(e, Encounter::Bastion))
            .with_mage(matches!(e, Encounter::AshEater))
            .with_chapter2(
                matches!(e, Encounter::ObsidianKnight | Encounter::Queen),
                matches!(e, Encounter::Queen),
            )
            .with_mini(!matches!(e, Encounter::King | Encounter::Queen))
            .with_cycle(0)
            .with_start_hp("")
            .with_ultimate_available(true)
    }
}

#[derive(Clone, Copy)]
struct Flight {
    pos: V,
    direction: V,
    remaining: f32,
    shot: Shot,
    group: u32,
    linked: bool,
    followup: bool,
    reflected: bool,
    delay: f32,
}
#[derive(Default)]
struct Counts {
    damage: BTreeMap<&'static str, u32>,
    damaging_contacts: BTreeMap<&'static str, u32>,
    released: [u32; 3],
    groups_hit: u32,
    groups_missed: u32,
    reflected: u32,
    returns_hit: u32,
    returns_missed: u32,
    cue_miss: u32,
    blocked: u32,
    evade_cue: u32,
    parry_cue: u32,
    defensive_block: u32,
    melee_attempts: u32,
    melee_damaging: u32,
    melee_no_damage: u32,
    melee_miss_cues: u32,
    melee_block_cues: u32,
    q: u32,
    e: u32,
    f: u32,
    ult_impacts: u32,
    ult_misses: u32,
    dodge: u32,
    c: u32,
    meteor_impacts: u32,
    player_loss_net: u32,
    incoming_direct: u32,
    incoming_area: u32,
    incoming_cleave: u32,
    incoming_rot_or_coincident: u32,
    incoming_other: u32,
    incoming_returned: u32,
    death_pose: String,
    player_heal_net: u32,
    min_stamina: f32,
    min_mana: f32,
    stamina_spent_input: f32,
    mana_spent_input: f32,
    rage_spent_input: u32,
    move_distance: f32,
    enemy_move_distance: f32,
    phase: [f32; 3],
    frames: u32,
    sample10: Option<(u32, u8)>,
    sample20: Option<(u32, u8)>,
    open_seconds: f32,
    open_damage: u32,
    guard_damage: u32,
}
impl Counts {
    fn new() -> Self {
        Self {
            min_stamina: 100.,
            min_mana: 100.,
            ..Self::default()
        }
    }
    fn damage(&mut self, source: &'static str, amt: u32) {
        if amt > 0 {
            *self.damage.entry(source).or_default() += amt;
            *self.damaging_contacts.entry(source).or_default() += 1;
        }
    }
    fn get(&self, source: &str) -> u32 {
        *self.damage.get(source).unwrap_or(&0)
    }
}
struct Arena {
    d: Duel,
    p: V,
    enemy: V,
    facing: V,
    direction: V,
    enemy_heading: V,
    cast_center: V,
    player_cast_center: V,
    arrows: Vec<Flight>,
    group: u32,
    stats: Counts,
    // Reaction controller makes only one defense request per enemy pose instance.
    defense_for: Option<(Move, u32)>,
    pose_instance: u32,
    last_pose: Move,
    tactic: Tactic,
    controller: Controller,
    trace: bool,
}
fn shot_index(s: Shot) -> usize {
    match s {
        Shot::Normal => 0,
        Shot::Pierce => 1,
        Shot::Volley => 2,
    }
}
fn shot_source(s: Shot) -> &'static str {
    match s {
        Shot::Normal => "X",
        Shot::Pierce => "Q",
        Shot::Volley => "E",
    }
}
fn q_policy_range(d: &Duel, ranged: bool, margin: f32) -> f32 {
    if ranged {
        d.shot_range_for(Shot::Pierce) - margin
    } else if d.q_skill == QSkill::Dash {
        3.4
    } else {
        d.q_reach() - 0.15
    }
}
fn e_policy_range(d: &Duel, archer: bool, mage: bool, margin: f32) -> f32 {
    if d.snare_star() {
        d.snare_star_range() - margin
    } else if archer {
        d.shot_range_for(Shot::Volley) - margin
    } else if mage && d.heavy_targets_area() {
        6.0
    } else {
        d.heavy_radius() - 0.15
    }
}
fn ready(action: Action, link: Link) -> bool {
    action.free() || action.can_link(link)
}
impl Arena {
    fn new(d: Duel, tactic: Tactic, controller: Controller) -> Self {
        Self {
            d,
            p: PLAYER_START,
            enemy: TARGET_START,
            facing: V(0., -1.),
            direction: V(0., -1.),
            enemy_heading: V(0., 1.),
            cast_center: PLAYER_START,
            player_cast_center: TARGET_START,
            arrows: vec![],
            group: 0,
            stats: Counts::new(),
            defense_for: None,
            pose_instance: 0,
            last_pose: Move::Idle,
            tactic,
            controller,
            trace: false,
        }
    }
    // Same deterministic steering/defense policy for both attack tactics. It sees
    // exact simulation position, phase, pose, and elapsed telegraph, not future damage.
    // Melee approaches until in range. Ranged circles at 3.4m; Mage stops to aim.
    fn controls_initial(&mut self) -> (V, Keys, bool) {
        let d = &self.d;
        let delta = self.enemy - self.p;
        let dist = delta.len();
        let toward = delta.unit();
        let ranged = matches!(d.class, FighterClass::Archer | FighterClass::Mage);
        let archer = d.class == FighterClass::Archer;
        let mage = d.class == FighterClass::Mage;
        let pose = d.target.pose;
        if pose != self.last_pose {
            self.pose_instance = self.pose_instance.wrapping_add(1);
            self.last_pose = pose;
        }
        let tangent = toward.perp();
        let safe_tangent = if (self.p + tangent * 1.6).inside().dist(self.p)
            < (self.p - tangent * 1.6).inside().dist(self.p)
        {
            -tangent
        } else {
            tangent
        };
        let orbit = if ranged {
            let radial = (dist - 3.4).clamp(-1.0, 1.0);
            (safe_tangent * 0.85 + toward * radial).unit()
        } else {
            safe_tangent
        };
        let aim_stop = if ranged {
            dist <= d.shot_range() - 0.7
        } else {
            dist <= 1.55
        };
        let mut walk = if archer {
            orbit
        } else if aim_stop {
            V(0., 0.)
        } else {
            toward
        };
        // Step away during broad melee area and the anchored follow-up. For both
        // tactics this is identical; contact remains decided by Duel::tick.
        let direct = matches!(pose, Move::Windup | Move::Lunge | Move::CloseSlash(_));
        let aoe = matches!(
            pose,
            Move::AreaWindup
                | Move::Cleave
                | Move::Nova
                | Move::Cast
                | Move::EchoCast
                | Move::MeteorRain
        );
        let contact = match pose {
            Move::Windup => Some(0.57),
            Move::Lunge => Some(LUNGE_CONTACT),
            Move::CloseSlash(1) => Some(CLOSE_CONTACT_1),
            Move::CloseSlash(_) => Some(CLOSE_CONTACT_2),
            Move::AreaWindup => Some(ENEMY_AREA_CONTACT),
            Move::Cleave => Some(CLEAVE_CONTACT),
            Move::Nova => Some(NOVA_CONTACT),
            Move::Cast => Some(CAST_CONTACT),
            Move::EchoCast => Some(ECHO_CONTACT),
            Move::MeteorRain => METEOR_WARN
                .iter()
                .map(|t| t + METEOR_FALL)
                .find(|at| *at >= d.target.elapsed),
            _ => None,
        };
        let remaining = contact
            .map(|at| (at - d.target.elapsed) / d.enemy_action_rate())
            .unwrap_or(f32::INFINITY);
        if aoe && remaining > 0.0 && remaining < 0.7 {
            walk = if matches!(pose, Move::Cleave) {
                safe_tangent
            } else if pose == Move::MeteorRain || d.bastion_anchor.is_some() {
                orbit
            } else {
                -toward
            };
        }
        if d.reflection_left > 0. && archer {
            walk = orbit;
        }
        let mut keys = Keys {
            light: if archer {
                dist <= d.shot_range() - 0.2
            } else if mage {
                aim_stop && walk.zero()
            } else {
                aim_stop && walk.zero()
            },
            ..Keys::default()
        };
        // Dodge request is confined to the actual legal window and cooldown;
        // same timing for both tactics. C is class-specific direct defense.
        let new_defense = self.defense_for != Some((pose, self.pose_instance));
        let danger = if pose == Move::Cleave {
            dist <= CLEAVE_REACH + 0.4
        } else if pose == Move::MeteorRain {
            true
        } else if aoe {
            dist <= d.enemy_area_radius() + 0.7 || d.bastion_anchor.is_some()
        } else {
            dist <= 2.45 || pose == Move::Lunge && dist < 3.2
        };
        if new_defense && danger && remaining > 0.0 && remaining <= 0.23 {
            if direct
                && d.parry_left <= 0.0
                && (d.player.free() || archer && matches!(d.player.pose, Move::Shoot(_)))
            {
                keys.parry = true;
                keys.light = false;
                walk = if archer { walk } else { V(0., 0.) };
                self.defense_for = Some((pose, self.pose_instance));
            } else if d.dodge_left <= 0.0 && d.stamina >= d.dodge_cost() && d.player.can_dodge() {
                keys.dodge = true;
                keys.light = false;
                walk = if pose == Move::Cleave {
                    safe_tangent
                } else if aoe {
                    -toward
                } else {
                    safe_tangent
                };
                self.defense_for = Some((pose, self.pose_instance));
            }
        }
        // A telegraph gets priority over damage: don't start an uninterruptible
        // action immediately before known contact. This applies to both tactics.
        if !keys.parry && !keys.dodge && danger && remaining > 0. && remaining < 0.38 {
            keys.light = false;
        }
        let mut ultimate = false;
        let safe = !(danger && remaining > 0. && remaining < 0.60);
        if self.tactic == Tactic::Rotation && safe && !keys.dodge && !keys.parry {
            let open = d.boss_open();
            let shield = pose == Move::Guard && d.shield;
            let qready = d.dash_left <= 0.
                && ready(d.player, Link::Q)
                && (!mage || d.mana >= d.mana_cost_q());
            let eready = d.heavy_left <= 0.
                && ready(d.player, Link::E)
                && (!mage || d.mana >= d.mana_cost_e());
            // F is scarce and committed only in an opening; no other mode gets F.
            if d.ultimate_available
                && !d.ultimate_used
                && !d.ultimate_requested
                && open
                && dist
                    <= if ranged {
                        6.5
                    } else {
                        d.class.ultimate_range() - 0.2
                    }
                && d.player.free()
            {
                ultimate = true;
                walk = V(0., 0.);
                keys.light = false;
            } else if eready
                && (open
                    || shield && !archer
                    || d.class == FighterClass::Barbarian && d.rage >= 60
                    || d.class == FighterClass::Archer && d.archer_status().contains("Метка"))
                && dist <= e_policy_range(d, archer, mage, 0.5)
            {
                keys.heavy = true;
                keys.light = false;
                if !archer {
                    walk = V(0., 0.);
                }
            } else if qready && dist <= q_policy_range(d, ranged, 0.5) && !(shield && !archer) {
                keys.dash = true;
                keys.light = false;
                if !archer {
                    walk = V(0., 0.);
                }
            }
        }
        // Do not keep running into a shield when the ranged class must stop to aim.
        if mage && (keys.light || keys.dash || keys.heavy || keys.parry) {
            walk = V(0., 0.);
        }
        // Actual Bevy keyboard inputs are axis directions; the analog steering
        // here represents a normalized stick rather than impossible velocity.
        (walk.unit(), keys, ultimate)
    }
    // Current-position geometry with a small navigation margin. This is a
    // deterministic input policy, NOT the damage rule; Duel still determines contact.
    fn pool_contains(&self, pos: V) -> bool {
        self.d.rot_pools.iter().any(|pool| {
            pool.left > 0.
                && GroundHazard::Rot.contains(0, (pos - V(pool.center[0], pool.center[1])).arr())
        })
    }
    fn pool_on_path(&self, start: V, dir: V, distance: f32) -> bool {
        (1..=5).any(|n| self.pool_contains((start + dir * (distance * n as f32 / 5.)).inside()))
    }
    fn steer_clear_of_pools(&self, walk: V) -> V {
        if walk.zero() || self.pool_contains(self.p) || !self.pool_on_path(self.p, walk, 0.8) {
            return walk;
        }
        [0.785, -0.785, 1.57, -1.57, 2.35, -2.35, 3.14]
            .into_iter()
            .map(|angle| walk.rotate(angle))
            .find(|&dir| {
                !self.pool_on_path(self.p, dir, 0.8)
                    && (self.p + dir * 0.8).inside().dist(self.p) > 0.25
            })
            .unwrap_or(V(0., 0.))
    }
    fn danger_at(&self, pos: V, pose: Move) -> bool {
        let d = &self.d;
        let v = pos - self.enemy;
        let distance = v.len();
        let bearing = self.enemy_heading.dot(v.unit());
        let across = distance * (1. - bearing.clamp(-1., 1.).powi(2)).max(0.).sqrt();
        if d.rot_pools.iter().any(|pool| {
            pool.left > 0.
                && GroundHazard::Rot.contains(0, (pos - V(pool.center[0], pool.center[1])).arr())
        }) {
            return true;
        }
        match pose {
            Move::Windup => distance <= 2.14,
            Move::Lunge => distance <= 1.9 && bearing >= -0.1 && across <= 0.7,
            Move::CloseSlash(_) => distance <= 1.9 && bearing >= 0.25,
            Move::Cleave => {
                bearing > 0.
                    && distance * bearing <= CLEAVE_REACH + 0.12
                    && across <= CLEAVE_HALF_WIDTH + 0.12
            }
            Move::AreaWindup => {
                pos.dist(d.bastion_anchor.map(|[x, z]| V(x, z)).unwrap_or(self.enemy))
                    <= d.enemy_area_radius() + 0.12
            }
            Move::Cast | Move::EchoCast => pos.dist(self.cast_center) <= CAST_RADIUS + 0.12,
            Move::Nova => distance >= NOVA_INNER - 0.12 && distance <= NOVA_OUTER + 0.12,
            Move::MeteorRain => d.meteor_centers.iter().enumerate().any(|(i, c)| {
                c.is_some_and(|[x, z]| {
                    d.target.elapsed <= METEOR_WARN[i] + METEOR_FALL + 0.02
                        && d.ground_hazard().contains(i, (pos - V(x, z)).arr())
                })
            }),
            _ => false,
        }
    }
    fn escape(&self, pose: Move, step: f32) -> V {
        let toward = (self.enemy - self.p).unit();
        let side = toward.perp();
        let away = -toward;
        let options = [
            away,
            side,
            -side,
            (away + side).unit(),
            (away - side).unit(),
            toward,
            (toward + side).unit(),
            (toward - side).unit(),
        ];
        let mut best = away;
        let mut best_score = f32::NEG_INFINITY;
        for dir in options {
            let end = (self.p + dir * step).inside();
            let moved = end.dist(self.p);
            let safe = !self.danger_at(end, pose);
            let middle = (self.p + dir * step * 0.5).inside();
            let middle_safe = !self.danger_at(middle, pose);
            let dist = end.dist(self.enemy);
            // Avoid walls, prefer usable movement and distance; geometry earns
            // the large weight, never a hard-coded immunity or future outcome.
            let score = if safe { 10. } else { 0. }
                + if middle_safe { 2. } else { 0. }
                + moved * 1.1
                + dist * 0.25;
            if score > best_score {
                best_score = score;
                best = dir;
            }
        }
        best
    }
    // Queen's visible Orbit sequence is not an ordinary meteor circle.
    // Read only already-locked centers and the upcoming real contact.
    // Aim for the next exact safe pocket, do not continuously run out of
    // all circles (which enters the next annulus).
    fn queen_path_clear(&self, point: V) -> bool {
        // The real arena will stop movement at the enemy body. Test the
        // actual straight segment, not just an endpoint beyond the Queen.
        // If already touching the body, do not forbid a tangential exit.
        let min_radius = self.p.dist(self.enemy).min(0.88) - 0.005;
        !arrow_intersects(self.p.arr(), point.arr(), self.enemy.arr(), min_radius)
    }
    fn queen_outside_point(&self, center: V, radius: f32, return_center: Option<V>) -> V {
        let radial = (self.p - center).unit();
        let base = if radial.zero() {
            (self.enemy - self.p).unit().perp()
        } else {
            radial
        };
        let base = if base.zero() { V(1., 0.) } else { base };
        let mut best = None;
        for i in 0..16 {
            let ideal = center + base.rotate(i as f32 * std::f32::consts::TAU / 16.0) * radius;
            let point = ideal.inside();
            if point.dist(center) < radius - 0.05
                || point.dist(self.enemy) < 0.90
                || !self.queen_path_clear(point)
            {
                continue;
            }
            let score = point.dist(self.p) + return_center.map_or(0.0, |c| point.dist(c) * 0.20);
            if best.is_none_or(|(_, s)| score < s) {
                best = Some((point, score));
            }
        }
        best.map_or(self.p, |(p, _)| p)
    }
    fn queen_channel_controls(&mut self) -> Option<(V, Keys, bool)> {
        let d = &self.d;
        let pose = d.target.pose;
        if !d.queen
            || !matches!(
                pose,
                Move::MeteorRain | Move::Cast | Move::EchoCast | Move::Nova
            )
        {
            return None;
        }
        let dist = self.p.dist(self.enemy);
        let archer = d.class == FighterClass::Archer;
        let mage = d.class == FighterClass::Mage;
        let ranged = archer || mage;
        let speed = if archer { 5.3 } else { 4.65 };
        let now = d.target.elapsed;
        let index = if pose == Move::MeteorRain {
            METEOR_WARN.iter().position(|t| *t + METEOR_FALL >= now)
        } else {
            None
        };
        let contact = match pose {
            Move::MeteorRain => index.map(|i| METEOR_WARN[i] + METEOR_FALL),
            Move::Cast => Some(CAST_CONTACT),
            Move::EchoCast => Some(ECHO_CONTACT),
            Move::Nova => Some(NOVA_CONTACT),
            _ => None,
        };
        let remaining = contact.map_or(0.0, |t| (t - now) / d.enemy_action_rate());
        let event_key = self
            .pose_instance
            .wrapping_mul(4)
            .wrapping_add(index.map_or(0, |i| i as u32 + 1));
        let mut goal = self.p;
        let mut danger = false;
        if let Some(i) = index {
            if let Some([x, z]) = d.meteor_centers[i] {
                let center = V(x, z);
                let r = self.p.dist(center);
                danger = d.ground_hazard().contains(i, (self.p - center).arr());
                if i == 1 {
                    // The third center becomes visible just after the first
                    // ring. Waiting for that lock permits a short out-and-back
                    // rather than guessing a future center.
                    if d.meteor_centers[2].is_some() && r < ORBIT_CORE_RADIUS + 0.16 {
                        let return_center = d.meteor_centers[2].map(|[x, z]| V(x, z));
                        goal = self.queen_outside_point(
                            center,
                            ORBIT_CORE_RADIUS + 0.24,
                            return_center,
                        );
                    }
                } else {
                    let center_reachable = center.dist(self.enemy) >= 0.90
                        && self.queen_path_clear(center)
                        && (r - ORBIT_INNER + 0.15).max(0.0) <= speed * remaining.max(0.0);
                    if r < ORBIT_INNER - 0.16 {
                        goal = self.p;
                    } else if center_reachable {
                        goal = center;
                    } else if r <= ORBIT_OUTER + 0.15 {
                        goal = self.queen_outside_point(center, ORBIT_OUTER + 0.25, None);
                    }
                }
            }
        } else if pose.is_cast() {
            let r = self.p.dist(self.cast_center);
            danger = r <= CAST_RADIUS;
            if r < CAST_RADIUS + 0.18 {
                goal = self.queen_outside_point(self.cast_center, CAST_RADIUS + 0.28, None);
            }
            // Pre-contact interrupt is an explicit alternate tactic, only
            // if the legal action can really complete before the warning.
            // No assumption that the resulting flight or hit will connect.
            if remaining > 0.0 && d.player.free() && self.tactic == Tactic::Rotation {
                let can_q = d.dash_left <= 0.0 && (!mage || d.mana >= d.mana_cost_q());
                let can_e = d.heavy_left <= 0.0 && (!mage || d.mana >= d.mana_cost_e());
                let qtime =
                    d.diagnostic_q_contact() + if archer { dist / 22.0 } else { dist / 13.0 };
                if ranged
                    && can_q
                    && remaining > qtime + 0.12
                    && dist < q_policy_range(d, true, 0.35)
                {
                    return Some((
                        V(0., 0.),
                        Keys {
                            dash: true,
                            ..Default::default()
                        },
                        false,
                    ));
                }
                if !archer
                    && can_e
                    && remaining > HEAVY_CONTACT + 0.12
                    && dist <= e_policy_range(d, archer, mage, 0.15)
                {
                    return Some((
                        V(0., 0.),
                        Keys {
                            heavy: true,
                            ..Default::default()
                        },
                        false,
                    ));
                }
            }
        } else if pose == Move::Nova {
            danger = dist >= NOVA_INNER && dist <= NOVA_OUTER;
            if dist >= NOVA_INNER - 0.10 && dist <= NOVA_OUTER + 0.10 {
                let inward = (dist - NOVA_INNER + 0.25).max(0.0);
                let outward = (NOVA_OUTER - dist + 0.25).max(0.0);
                goal = if inward <= outward {
                    self.enemy + (self.p - self.enemy).unit() * (NOVA_INNER - 0.28)
                } else {
                    self.queen_outside_point(self.enemy, NOVA_OUTER + 0.25, None)
                };
            }
        }
        let travel = goal.dist(self.p);
        let mut walk = if travel > 0.08 {
            (goal - self.p).unit()
        } else {
            V(0., 0.)
        };
        let mut keys = Keys::default();
        // Keep ordinary movement if it can reach the pocket before danger.
        // On a truly late/locked threat, spend the actual roll, or Mage
        // ward only when no legal roll is available; no invulnerability
        // outside the normal rules and no reset of a missed defense.
        let locked = !d.player.free();
        if self.defense_for != Some((pose, event_key))
            && danger
            && remaining > 0.0
            && remaining <= 0.22
            && (locked || travel > speed * remaining * 0.85 || walk.zero())
        {
            if d.player.can_dodge() && d.dodge_left <= 0.0 && d.stamina >= d.dodge_cost() {
                keys.dodge = true;
                if walk.zero() {
                    walk = self.escape(pose, DODGE_DISTANCE);
                }
                self.defense_for = Some((pose, event_key));
            } else if mage
                && d.parry_left <= 0.0
                && d.mana >= d.mana_cost_ward()
                && (d.player.free() || d.can_cancel_parry())
            {
                keys.parry = true;
                walk = V(0., 0.);
            }
        }
        Some((walk, keys, false))
    }
    // Ash is a separate three-meteor/double-seal encounter, not an
    // ordinary area warning to flee in a straight line. Choose a safe
    // endpoint that is actually reachable around the enemy collision body.
    fn ash_safe_point(&self, center: V, radius: f32, preferred: f32, travel_budget: f32) -> V {
        let start = (self.p - center).unit();
        let base = if start.zero() { V(1., 0.) } else { start };
        let mut best = None;
        for i in 0..=24 {
            let ideal = if i == 24 {
                self.p
            } else {
                center + base.rotate(i as f32 * std::f32::consts::TAU / 24.) * (radius + 0.24)
            };
            let point = ideal.inside();
            if point.dist(center) < radius + 0.12
                || point.dist(self.enemy) < 0.90
                || !self.queen_path_clear(point)
            {
                continue;
            }
            let travel = point.dist(self.p);
            let shortfall = (travel - travel_budget).max(0.);
            let score =
                shortfall * 10. + travel * 0.45 + (point.dist(self.enemy) - preferred).abs() * 0.8;
            if best.is_none_or(|(_, s)| score < s) {
                best = Some((point, score));
            }
        }
        best.map_or(self.p, |(p, _)| p)
    }
    fn ash_channel_controls(&mut self) -> Option<(V, Keys, bool)> {
        let d = &self.d;
        let pose = d.target.pose;
        if !d.mini || !d.mage || d.class == FighterClass::Archer || !matches!(pose,Move::Cast|Move::EchoCast|Move::MeteorRain|Move::Nova)
            // Keep the original Archer reflection/retreat controller.
            || self.arrows.iter().any(|a| a.reflected)
        {
            return None;
        }
        let archer = false;
        let mage = d.class == FighterClass::Mage;
        let ranged = mage;
        let dist = self.p.dist(self.enemy);
        let toward = (self.enemy - self.p).unit();
        let preferred = if ranged { 3.6 } else { 1.48 };
        let speed = 4.65;
        let now = d.target.elapsed;
        let index = if pose == Move::MeteorRain {
            METEOR_WARN.iter().position(|t| *t + METEOR_FALL >= now)
        } else {
            None
        };
        let contact = match pose {
            Move::MeteorRain => index.map(|i| METEOR_WARN[i] + METEOR_FALL),
            Move::Cast => Some(CAST_CONTACT),
            Move::EchoCast => Some(ECHO_CONTACT),
            Move::Nova => Some(NOVA_CONTACT),
            _ => None,
        };
        let remaining = contact.map_or(0., |t| (t - now) / d.enemy_action_rate());
        let event_key = self
            .pose_instance
            .wrapping_mul(4)
            .wrapping_add(index.map_or(0, |i| i as u32 + 1));
        let mut danger = false;
        let mut goal = self.p;
        if remaining <= 0.0 {
            // The currently committed impact has already resolved. Prepare
            // the next actual seal/recovery while it is safe to move.
            if dist > preferred + 0.12 {
                goal = self.enemy - toward * preferred;
            } else if ranged && dist < preferred - 0.2 {
                goal = (self.enemy - toward * preferred).inside();
            }
        } else if let Some(i) = index {
            if let Some([x, z]) = d.meteor_centers[i] {
                let center = V(x, z);
                danger = d.ground_hazard().contains(i, (self.p - center).arr());
                goal =
                    self.ash_safe_point(center, METEOR_RADIUS, preferred, speed * remaining * 0.88);
            }
        } else if pose.is_cast() {
            let center = self.cast_center;
            danger = self.p.dist(center) <= CAST_RADIUS;
            goal = self.ash_safe_point(center, CAST_RADIUS, preferred, speed * remaining * 0.88);
            if self.tactic == Tactic::Rotation && d.player.free() {
                let can_q = d.dash_left <= 0. && (!mage || d.mana >= d.mana_cost_q());
                let can_e = d.heavy_left <= 0. && (!mage || d.mana >= d.mana_cost_e());
                let qtime = d.diagnostic_q_contact() + if mage { dist / 13. } else { 0. };
                if can_q
                    && (ranged || pose == Move::EchoCast)
                    && remaining > qtime + 0.09
                    && dist < q_policy_range(d, ranged, 0.35)
                {
                    return Some((
                        V(0., 0.),
                        Keys {
                            dash: true,
                            ..Default::default()
                        },
                        false,
                    ));
                }
                if can_e
                    && remaining > HEAVY_CONTACT + 0.10
                    && dist <= e_policy_range(d, archer, mage, 0.15)
                {
                    return Some((
                        V(0., 0.),
                        Keys {
                            heavy: true,
                            ..Default::default()
                        },
                        false,
                    ));
                }
            }
        } else if pose == Move::Nova {
            danger = (NOVA_INNER..=NOVA_OUTER).contains(&dist);
            let inward = (dist - NOVA_INNER + 0.22).max(0.);
            let outward = (NOVA_OUTER - dist + 0.22).max(0.);
            if dist >= NOVA_INNER - 0.10 && dist <= NOVA_OUTER + 0.10 {
                goal = if !ranged && inward <= speed * remaining * 0.88 || inward <= outward {
                    self.enemy - toward * (NOVA_INNER - 0.22)
                } else {
                    self.ash_safe_point(self.enemy, NOVA_OUTER, preferred, speed * remaining * 0.88)
                };
            }
        }
        let travel = goal.dist(self.p);
        let mut walk = if travel > 0.08 && self.queen_path_clear(goal) {
            (goal - self.p).unit()
        } else {
            V(0., 0.)
        };
        let mut keys = Keys::default();
        if self.defense_for != Some((pose, event_key))
            && danger
            && remaining > 0.
            && remaining <= 0.22
            && (!d.player.free() || travel > speed * remaining * 0.85 || walk.zero())
        {
            if d.player.can_dodge() && d.dodge_left <= 0. && d.stamina >= d.dodge_cost() {
                keys.dodge = true;
                if walk.zero() {
                    walk = self.escape(pose, DODGE_DISTANCE);
                }
                self.defense_for = Some((pose, event_key));
            } else if mage
                && d.parry_left <= 0.
                && d.mana >= d.mana_cost_ward()
                && (d.player.free() || d.can_cancel_parry())
            {
                keys.parry = true;
                walk = V(0., 0.);
            }
        }
        Some((walk, keys, false))
    }
    fn controls_revised(&mut self) -> (V, Keys, bool) {
        let pose = self.d.target.pose;
        if pose != self.last_pose {
            self.pose_instance = self.pose_instance.wrapping_add(1);
            self.last_pose = pose;
        }
        if let Some(control) = self.queen_channel_controls() {
            return control;
        }
        if let Some(control) = self.ash_channel_controls() {
            return control;
        }
        let d = &self.d;
        let delta = self.enemy - self.p;
        let dist = delta.len();
        let toward = delta.unit();
        let archer = d.class == FighterClass::Archer;
        let mage = d.class == FighterClass::Mage;
        let ranged = archer || mage;
        let pose = d.target.pose;
        if pose != self.last_pose {
            self.pose_instance = self.pose_instance.wrapping_add(1);
            self.last_pose = pose;
        }
        let side = toward.perp();
        let tangent = if (self.p + side * 1.5).inside().dist(self.p)
            > (self.p - side * 1.5).inside().dist(self.p)
        {
            side
        } else {
            -side
        };
        let direct = matches!(pose, Move::Windup | Move::Lunge | Move::CloseSlash(_));
        let aoe = matches!(
            pose,
            Move::AreaWindup
                | Move::Cleave
                | Move::Nova
                | Move::Cast
                | Move::EchoCast
                | Move::MeteorRain
        );
        let contact = match pose {
            Move::Windup => Some(0.57),
            Move::Lunge => Some(LUNGE_CONTACT),
            Move::CloseSlash(1) => Some(CLOSE_CONTACT_1),
            Move::CloseSlash(_) => Some(CLOSE_CONTACT_2),
            Move::AreaWindup => Some(ENEMY_AREA_CONTACT),
            Move::Cleave => Some(CLEAVE_CONTACT),
            Move::Nova => Some(NOVA_CONTACT),
            Move::Cast => Some(CAST_CONTACT),
            Move::EchoCast => Some(ECHO_CONTACT),
            Move::MeteorRain => METEOR_WARN
                .iter()
                .map(|t| t + METEOR_FALL)
                .find(|at| *at >= d.target.elapsed),
            _ => None,
        };
        let remaining = contact
            .map(|at| (at - d.target.elapsed) / d.enemy_action_rate())
            .unwrap_or(f32::INFINITY);
        let warning = (direct || aoe) && remaining >= 0.0 && remaining.is_finite();
        let front_guard =
            d.shield && pose == Move::Guard && self.enemy_heading.dot(-toward) >= 0.25;
        // Shared steering: melee approaches, sidesteps a frontal shield, and
        // retreats from area warnings. Archer orbits; Mage creates space then
        // stops to aim rather than firing a straight projectile while running.
        let mut walk = if archer {
            (tangent * 0.9 + toward * (dist - 3.8).clamp(-1., 1.)).unit()
        } else if mage {
            if dist < 3.2 {
                -toward
            } else if dist > 5.0 {
                toward
            } else {
                V(0., 0.)
            }
        } else if front_guard && dist < 2.1 {
            (tangent + toward * (dist - 1.6).clamp(-0.45, 0.45)).unit()
        } else if dist > 1.52 {
            toward
        } else {
            V(0., 0.)
        };
        let meteor_index = if pose == Move::MeteorRain {
            METEOR_WARN
                .iter()
                .position(|at| *at + METEOR_FALL >= d.target.elapsed)
        } else {
            None
        };
        let event_key = self
            .pose_instance
            .wrapping_mul(4)
            .wrapping_add(meteor_index.map(|i| i as u32 + 1).unwrap_or(0));
        let danger = if let Some(i) = meteor_index {
            d.meteor_centers[i]
                .is_some_and(|[x, z]| d.ground_hazard().contains(i, (self.p - V(x, z)).arr()))
        } else {
            self.danger_at(self.p, pose) || direct && pose == Move::Lunge && dist < 3.3
        };
        let pool_danger = self.pool_contains(self.p);
        // Ash Eater's separate marks require staying mobile across the
        // entire channel, rather than stepping out of the first marker
        // then running back into the last one. Only the diagnostic policy
        // changes here; game rules and hit timing remain authoritative.
        let ash_channel =
            d.mini && d.mage && matches!(pose, Move::Cast | Move::EchoCast | Move::MeteorRain);
        let escape = if danger || aoe && warning || ash_channel {
            self.escape(pose, 1.8)
        } else {
            walk
        };
        // Don't begin an attack with a visible threat pending. The exact
        // elapsed time is known to the diagnostic controller, unlike a human.
        let threat = pool_danger
            || ash_channel
            || mage && pose == Move::MeteorRain
            || warning
                && (danger
                    || aoe && dist < d.enemy_area_radius() + 0.6
                    || pose == Move::Cleave && dist < CLEAVE_REACH + 0.3);
        if threat {
            walk = escape;
        }
        let reflecting = archer && (front_guard || d.telekinetic_guard());
        // Detect the currently visible returning arrow's lane, not hidden RNG.
        // Steer laterally to clear it; if the next contact is near, use a legal
        // defensive action rather than holding bow release in that direction.
        let return_flight = if archer {
            self.arrows
                .iter()
                .filter(|a| a.reflected)
                .filter_map(|a| {
                    let v = self.p - a.pos;
                    let along = v.dot(a.direction);
                    let side = (v - a.direction * along).len();
                    (along >= 0.0 && side < 0.7 && along < a.remaining + 0.5)
                        .then_some((a, a.delay + along / 11.0))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        } else {
            None
        };
        if let Some((a, _)) = return_flight {
            let side = V(-a.direction.1, a.direction.0);
            let d1 = (self.p + side * 1.6).inside().dist(self.p);
            let d2 = (self.p - side * 1.6).inside().dist(self.p);
            walk = if d1 > d2 { side } else { -side };
        } else if archer && d.reflection_left > 0. {
            walk = (tangent + toward * (dist - 3.8).clamp(-0.6, 0.6)).unit();
        }
        if !pool_danger {
            walk = self.steer_clear_of_pools(walk);
        }
        let able_to_attack = if archer {
            dist <= d.shot_range() - 0.35
        } else if mage {
            dist <= d.shot_range() - 0.5 && walk.zero()
        } else {
            dist <= 1.65 && walk.zero()
        };
        let mut keys = Keys {
            light: able_to_attack && !threat && !reflecting && return_flight.is_none(),
            ..Keys::default()
        };
        let new_defense = self.defense_for != Some((pose, event_key));
        if new_defense && danger && warning && remaining <= 0.23 {
            // Press dodge for actual pending danger, not merely on cooldown.
            // Retain melee parry / barbarian block / mage ward for direct close
            // threats; backstep is immediately interruptible for archer.
            // Query legal action options, not a fictional C command while locked.
            // Baseline knows only its existing Archer exception, candidate also exposes general cancel.
            #[cfg(not(balance_cancel))]
            let can_c_pose = d.player.free() || archer && matches!(d.player.pose, Move::Shoot(_));
            #[cfg(balance_cancel)]
            let can_c_pose = d.player.free() || d.can_cancel_parry();
            let can_c = (direct || mage && aoe) && d.parry_left <= 0. && can_c_pose;
            if can_c
                && (!mage || d.mana >= 20.)
                && (archer || d.class == FighterClass::Samurai || d.dodge_left > 0.)
            {
                keys.parry = true;
                keys.light = false;
                walk = V(0., 0.);
                // Record only actual C/roll activation after Duel::input; a rejected request is not a defense.
            } else if d.dodge_left <= 0. && d.stamina >= d.dodge_cost() && d.player.can_dodge() {
                keys.dodge = true;
                keys.light = false;
                walk = self.escape(pose, DODGE_DISTANCE);
                self.defense_for = Some((pose, event_key));
            }
        }
        // Corruption can persist into otherwise safe openings. Do not repeatedly
        // rush back through an active patch, and abandon a locked attack to exit.
        if pool_danger
            && !d.player.free()
            && d.player.can_dodge()
            && d.dodge_left <= 0.
            && d.stamina >= d.dodge_cost()
        {
            keys.dodge = true;
            keys.parry = false;
            keys.light = false;
            walk = self.escape(pose, DODGE_DISTANCE);
        }
        if let Some((_, arrival)) = return_flight {
            if arrival <= 0.20
                && d.player.can_dodge()
                && d.dodge_left <= 0.0
                && d.stamina >= d.dodge_cost()
            {
                keys.dodge = true;
                keys.parry = false;
                keys.light = false;
            } else if arrival <= 0.15
                && d.parry_left <= 0.0
                && (d.player.free() || d.can_cancel_parry())
            {
                keys.parry = true;
                keys.dodge = false;
                keys.light = false;
            }
        }
        // A deliberate early interrupt is an explicit Ash counter, distinct
        // from standing in the seal while holding X. If insufficient time
        // remains, keep moving and let the existing defensive checks win.
        if d.mini
            && d.mage
            && pose.is_cast()
            && self.tactic == Tactic::Rotation
            && return_flight.is_none()
            && !keys.parry
            && !keys.dodge
        {
            let can_q = d.dash_left <= 0.0
                && ready(d.player, Link::Q)
                && (!mage || d.mana >= d.mana_cost_q());
            let can_e = d.heavy_left <= 0.0
                && ready(d.player, Link::E)
                && (!mage || d.mana >= d.mana_cost_e());
            let qtime = d.diagnostic_q_contact() + if archer { dist / 22.0 } else { dist / 13.0 };
            if ranged && can_q && remaining > qtime + 0.03 && dist < q_policy_range(d, true, 0.35) {
                keys.dash = true;
                keys.light = false;
                walk = V(0., 0.);
            } else if !archer
                && can_e
                && remaining > HEAVY_CONTACT + 0.05
                && dist <= e_policy_range(d, archer, mage, 0.15)
            {
                keys.heavy = true;
                keys.light = false;
                walk = V(0., 0.);
            }
        }
        // Enemy threat owns priority even if the current action cannot cancel.
        let mut ultimate = false;
        if !threat
            && return_flight.is_none()
            && !keys.parry
            && !keys.dodge
            && self.tactic == Tactic::Rotation
        {
            let open = d.boss_open();
            let qready = d.dash_left <= 0.
                && ready(d.player, Link::Q)
                && (!mage || d.mana >= d.mana_cost_q());
            let eready = d.heavy_left <= 0.
                && ready(d.player, Link::E)
                && (!mage || d.mana >= d.mana_cost_e());
            let marked = archer
                && (d.archer_status().contains("Метка")
                    || d.archer_status().contains("Контратака"));
            if d.ultimate_available
                && !d.ultimate_used
                && !d.ultimate_requested
                && open
                && dist
                    <= if ranged {
                        6.5
                    } else {
                        d.class.ultimate_range() - 0.2
                    }
                && d.player.free()
            {
                ultimate = true;
                walk = V(0., 0.);
                keys.light = false;
            } else if eready
                && !reflecting
                && (open
                    || front_guard && !archer
                    || marked
                    || d.class == FighterClass::Barbarian && d.rage >= 60)
                && dist <= e_policy_range(d, archer, mage, 0.45)
            {
                keys.heavy = true;
                keys.light = false;
                if !archer {
                    walk = V(0., 0.);
                }
            } else if qready
                && (!front_guard || archer)
                && (ranged || d.q_skill != QSkill::Dash || !self.pool_on_path(self.p, toward, 2.5))
                && dist <= q_policy_range(d, ranged, 0.45)
            {
                keys.dash = true;
                keys.light = false;
                if !archer {
                    walk = V(0., 0.);
                }
            }
        }
        (walk.unit(), keys, ultimate)
    }
    /// Negative control: follow the enemy just enough to sustain X,
    /// never read a tell or activate a defensive/skill/ultimate input.
    fn controls_spam(&self) -> (V, Keys, bool) {
        let delta = self.enemy - self.p;
        let dist = delta.len();
        let ranged = matches!(self.d.class, FighterClass::Archer | FighterClass::Mage);
        let range = if ranged {
            self.d.shot_range() - 0.35
        } else {
            1.65
        };
        let walk = if dist > range {
            delta.unit()
        } else {
            V(0., 0.)
        };
        (
            walk,
            Keys {
                light: dist <= range,
                ..Keys::default()
            },
            false,
        )
    }
    fn controls(&mut self) -> (V, Keys, bool) {
        if self.tactic == Tactic::Spam {
            return self.controls_spam();
        }
        match self.controller {
            Controller::Initial => self.controls_initial(),
            Controller::Revised => self.controls_revised(),
        }
    }
    fn step(&mut self) {
        if self.d.won || self.d.lost {
            return;
        }
        let (walk, keys, ult) = self.controls();
        let old_player = self.p;
        let old_enemy = self.enemy;
        let archer = self.d.class == FighterClass::Archer;
        let mage = self.d.class == FighterClass::Mage;
        let ranged = archer || mage;
        let delta = self.enemy - self.p;
        let enemy_dir = delta.unit();
        let [dx, dz] = dodge_heading(walk.arr(), enemy_dir.arr(), self.facing.arr());
        let dodge_dir = V(dx, dz);
        // Transliteration of the production update_duel movement, without Bevy transforms.
        if self.d.player.free() {
            let d = if keys.dodge && self.d.dodge_left <= 0. {
                dodge_dir
            } else if keys.light || keys.parry || keys.dash || ranged && keys.heavy {
                if archer && !enemy_dir.zero() {
                    enemy_dir
                } else if !walk.zero() {
                    walk
                } else if (ranged || delta.len() < 4.65) && !enemy_dir.zero() {
                    enemy_dir
                } else {
                    self.facing
                }
            } else if !walk.zero() {
                walk
            } else {
                self.facing
            };
            self.facing = d;
            self.direction = d;
            self.d.player.pose = if walk.zero() { Move::Idle } else { Move::Run };
        }
        if !self.d.player.free()
            && keys.dodge
            && self.d.dodge_left <= 0.
            && self.d.player.can_dodge()
            && self.d.stamina >= self.d.dodge_cost()
        {
            self.facing = dodge_dir;
            self.direction = dodge_dir;
        }
        #[cfg(balance_facing)]
        if !archer && keys.parry && self.d.can_cancel_parry() && !keys.dodge {
            let heading = if !walk.zero() {
                walk
            } else if delta.len() < 4.65 && !enemy_dir.zero() {
                enemy_dir
            } else {
                self.facing
            };
            self.facing = heading;
            self.direction = heading;
        }
        let previous = self.d.player.pose;
        let (stam, mana, rage) = (self.d.stamina, self.d.mana, self.d.rage);
        let (qcd, ecd, ccd) = (self.d.dash_left, self.d.heavy_left, self.d.parry_left);
        if ult && !keys.dodge {
            self.d.request_ultimate();
        }
        let ultimate_started = if self.d.ultimate_requested && !keys.dodge {
            self.d
                .activate_ultimate((self.p + (self.enemy - self.p).limit(7.5)).arr())
        } else {
            false
        };
        if ultimate_started {
            self.stats.f += 1;
            if !enemy_dir.zero() {
                self.direction = enemy_dir;
                self.facing = enemy_dir;
            }
        } else {
            self.d.input(keys);
        }
        if self.d.dash_left > qcd + 0.01 {
            self.stats.q += 1;
        }
        if self.d.heavy_left > ecd + 0.01 {
            self.stats.e += 1;
        }
        if self.d.parry_left > ccd + 0.01 {
            self.stats.c += 1;
            let event_key = if matches!(self.controller, Controller::Revised) {
                let i = if self.d.target.pose == Move::MeteorRain {
                    METEOR_WARN
                        .iter()
                        .position(|at| *at + METEOR_FALL >= self.d.target.elapsed)
                } else {
                    None
                };
                self.pose_instance
                    .wrapping_mul(4)
                    .wrapping_add(i.map(|i| i as u32 + 1).unwrap_or(0))
            } else {
                self.pose_instance
            };
            self.defense_for = Some((self.d.target.pose, event_key));
        }
        if self.d.player.pose == Move::Dodge && previous != Move::Dodge {
            self.stats.dodge += 1;
        }
        self.stats.stamina_spent_input += (stam - self.d.stamina).max(0.);
        self.stats.mana_spent_input += (mana - self.d.mana).max(0.);
        self.stats.rage_spent_input += u32::from(rage.saturating_sub(self.d.rage));
        if self.d.player.linked && self.d.player.pose != previous {
            let heading = if archer && !enemy_dir.zero() && self.d.player.pose != Move::Dodge {
                enemy_dir
            } else if !walk.zero() {
                walk
            } else if (ranged || delta.len() < 4.65) && !enemy_dir.zero() {
                enemy_dir
            } else {
                self.facing
            };
            self.direction = heading;
            self.facing = heading;
        }
        // Mirrors current production committed-heading logic: no turning
        // a running skill; only neutral new directional casts acquire a
        // nearby target, movement direction wins for the alternate sectors.
        let just_started = self.d.player.pose != previous || self.d.player.elapsed == 0.0;
        if !ranged
            && just_started
            && matches!(self.d.player.pose, Move::Light(_) | Move::Dash)
            && delta.len() < 4.65
            && !enemy_dir.zero()
        {
            self.direction = enemy_dir;
            self.facing = enemy_dir;
        }
        if self.d.player.pose == Move::Heavy && previous != Move::Heavy {
            if self.d.snare_star() {
                let [x, z] = self
                    .d
                    .snare_star_center([self.p.0, self.p.1], [self.enemy.0, self.enemy.1]);
                self.player_cast_center = V(x, z);
                let heading = (self.player_cast_center - self.p).unit();
                if !heading.zero() {
                    self.direction = heading;
                    self.facing = heading;
                }
            } else if mage {
                self.player_cast_center = if self.d.heavy_targets_area() {
                    self.enemy
                } else {
                    self.p
                };
            }
            if self.d.heavy_arc() > -1.0 {
                let heading = if !walk.zero() {
                    walk.unit()
                } else if delta.len() <= self.d.heavy_radius() && !enemy_dir.zero() {
                    enemy_dir
                } else {
                    self.facing
                };
                self.direction = heading;
                self.facing = heading;
            }
        }
        if self.d.player.pose == Move::Dash && just_started && !self.d.player.q_moves() {
            let heading = if !walk.zero() {
                walk.unit()
            } else if delta.len() <= self.d.q_reach() && !enemy_dir.zero() {
                enemy_dir
            } else {
                self.facing
            };
            self.direction = heading;
            self.facing = heading;
        }
        let a = self.d.player;
        if archer && matches!(a.pose, Move::Shoot(_) | Move::Backstep) && !enemy_dir.zero() {
            self.facing = enemy_dir;
            if a.pose != Move::Backstep || a.elapsed == 0. {
                self.direction = enemy_dir;
            }
        }
        let step = match a.pose {
            Move::Idle | Move::Walk | Move::Run => walk * (if archer { 5.3 } else { 4.65 } * DT),
            Move::Shoot(shot) if archer => {
                walk * (match shot {
                    Shot::Normal => 3.9,
                    Shot::Pierce => 2.7,
                    Shot::Volley => 3.2,
                } * DT)
            }
            Move::Dodge if a.elapsed < DODGE_MOVEMENT => {
                self.direction * (roll_distance(a.elapsed + DT) - roll_distance(a.elapsed))
            }
            Move::Backstep if a.elapsed < 0.32 => {
                -self.direction * (2.1 / 0.32 * DT.min(0.32 - a.elapsed))
            }
            Move::Dash if a.q_moves() && a.elapsed < 0.24 => self.direction * (10.4 * DT),
            Move::Light(_) if a.elapsed < 0.12 => self.direction * (1.35 * DT),
            Move::Ultimate(FighterClass::Samurai) if a.elapsed < 0.30 => {
                self.direction * (4.8 * DT.min(0.30 - a.elapsed))
            }
            _ => V(0., 0.),
        };
        let next = (self.p + step).inside();
        if next.dist(self.enemy) >= 0.84 || next.dist(self.enemy) > delta.len() {
            self.p = next;
        }
        let back = self.p - self.enemy;
        let pursuit = back.unit();
        let walk_dt = DT * self.d.frost_walk_scale();
        if self.d.target.free() {
            if !pursuit.zero() {
                self.enemy_heading = pursuit;
            }
            let dist = back.len();
            if self.d.mage {
                let retreat_distance = self.d.mage_retreat_distance();
                if dist < retreat_distance {
                    self.enemy = (self.enemy
                        - pursuit * (1.45 * walk_dt).min(retreat_distance - dist))
                    .inside();
                    self.d.target.pose = Move::Walk;
                } else if dist > 5.2 {
                    self.enemy = (self.enemy
                        + pursuit * (pursuit_speed(dist, true) * walk_dt).min(dist - 5.2))
                    .inside();
                    self.d.target.pose = Move::Walk;
                } else {
                    self.d.target.pose = Move::Idle;
                }
            } else if dist > if self.d.queen && ranged { 1.95 } else { 1.53 } {
                let approach = if self.d.queen && ranged { 1.95 } else { 1.53 };
                let bonus = if (self.d.mini || self.d.boss) && ranged && dist > 3.2 {
                    if self.d.shield && self.d.elite_phase() == 3 {
                        2.4
                    } else {
                        1.8
                    }
                } else {
                    0.
                };
                self.enemy = (self.enemy
                    + pursuit
                        * ((pursuit_speed(dist, false) + bonus)
                            * walk_dt
                            * self.d.king_stride_scale())
                        .min(dist - approach))
                .inside();
                self.d.target.pose = Move::Walk;
            } else {
                self.d.target.pose = Move::Idle;
            }
        }
        if self.d.stalker || self.d.elite || self.d.mini {
            let en = self.d.target;
            let forward = self.enemy_heading;
            if (matches!(en.pose, Move::CloseSlash(_)) && en.elapsed < 0.15
                || en.pose == Move::Lunge && en.elapsed < LUNGE_BEGIN)
                && !pursuit.zero()
            {
                self.enemy_heading = pursuit;
            } else if en.pose == Move::Lunge && en.elapsed < LUNGE_CONTACT {
                let advance =
                    5.65 * (DT * self.d.enemy_action_rate()).min(LUNGE_CONTACT - en.elapsed);
                let next = (self.enemy + forward * advance).inside();
                if next.dist(self.p) >= 0.88 {
                    self.enemy = next;
                }
            } else if en.pose == Move::Retreat && !pursuit.zero() {
                self.enemy =
                    (self.enemy + (-pursuit + pursuit.perp() * 0.62).unit() * (3.25 * DT)).inside();
                self.enemy_heading = pursuit;
            }
        }
        let delta = self.enemy - self.p;
        let facing = self.facing.dot(delta.unit());
        self.d.target_bearing = self.enemy_heading.dot(-delta.unit());
        let mut returned_hit = false;
        if ranged {
            returned_hit = self.flights(mage);
        }
        let pre_pose = self.d.target.pose;
        let was_open = self.d.boss_open();
        let phase = self.d.elite_phase();
        let hp = self.d.player_hp;
        let ehp = self.d.target_hp;
        let before_target_elapsed = self.d.target.elapsed;
        let before_pose_elapsed = self.d.player.elapsed;
        let before_c_cd = self.d.parry_left;
        let before_roll_cd = self.d.dodge_left;
        let incoming = self.d.ranged_hit.map(|(s, _)| s);
        self.d.hazard_distance = self.p.dist(self.cast_center);
        self.d.player_location = self.p.arr();
        self.d.target_location = self.enemy.arr();
        self.d.player_spell_distance = self.enemy.dist(self.player_cast_center);
        let melee_attempt = self.d.diagnostic_melee_attempt(DT);
        let rot_due = self.d.diagnostic_rot_due(DT);
        let mut cue = self.d.tick(DT, delta.len(), facing);
        let attack_cue = cue;
        let before_return = self.d.player_hp;
        if self.trace
            && self.d.mini
            && self.d.mage
            && phase == 3
            && (matches!(
                attack_cue,
                Some(Cue::CastMiss | Cue::CastInterrupted | Cue::EchoWarning)
            ) || (pre_pose == Move::Countered && self.d.target_hp < ehp))
        {
            eprintln!("ASH_III t={:.3} pose={:?}@{:.3} action={:?} gap={:.3} seal_gap={:.3} hp={}→{} enemy_hp={}→{} cue={:?} target_after={:?} counter={:.3}",
                self.d.combat_time, pre_pose, before_target_elapsed, a.pose, delta.len(),
                self.p.dist(self.cast_center), hp, before_return, ehp, self.d.target_hp,
                attack_cue, self.d.target.pose, self.d.ash_interrupt_remaining().unwrap_or(0.));
        }
        let loss = u32::from(hp.saturating_sub(before_return));
        if self.trace && loss > 0 {
            eprintln!("HURT t={:.3} phase={} enemy={:?}@{:.3} player={:?}@{:.3} dist={:.3} face={:.3} bearing={:.3} hp={}→{} cue={:?} Ccd={:.3} rollcd={:.3} stamina={:.1} keys=({},{},{},{},{}) rot={}",self.d.combat_time,phase,pre_pose,before_target_elapsed,a.pose,before_pose_elapsed,delta.len(),facing,self.d.target_bearing,hp,before_return,attack_cue,before_c_cd,before_roll_cd,self.d.stamina,keys.light,keys.parry,keys.dodge,keys.dash,keys.heavy,rot_due);
        }
        if rot_due {
            self.stats.incoming_rot_or_coincident += loss;
        } else {
            match pre_pose {
                Move::Windup | Move::Lunge | Move::CloseSlash(_) => {
                    self.stats.incoming_direct += loss
                }
                Move::Cleave => self.stats.incoming_cleave += loss,
                Move::AreaWindup | Move::MeteorRain | Move::Cast | Move::Nova | Move::EchoCast => {
                    self.stats.incoming_area += loss
                }
                _ => self.stats.incoming_other += loss,
            }
        }
        if self.d.lost {
            self.stats.death_pose = if rot_due {
                "rot-or-coincident".to_owned()
            } else {
                format!("{pre_pose:?}")
            };
        }
        if returned_hit {
            cue = self.d.reflected_impact().or(cue);
            self.stats.incoming_returned +=
                u32::from(before_return.saturating_sub(self.d.player_hp));
            if self.d.lost && before_return > 0 {
                self.stats.death_pose = "returned-arrow".to_owned();
            }
        }
        let ndmg = u32::from(ehp.saturating_sub(self.d.target_hp));
        let periodic = u32::from(self.d.periodic_damage).min(ndmg);
        self.stats.damage("rune-periodic", periodic);
        let source = if self.d.ultimate_impacts != 0 && incoming.is_some() {
            "coincident"
        } else if self.d.ultimate_impacts != 0 {
            "F"
        } else if let Some(s) = incoming {
            shot_source(s)
        } else {
            match a.pose {
                Move::Light(_) => "X",
                Move::Heavy => "E",
                Move::Dash => "Q",
                _ => "unassigned",
            }
        };
        self.stats.damage(source, ndmg - periodic);
        if was_open {
            self.stats.open_seconds += DT;
            self.stats.open_damage += ndmg;
        }
        if pre_pose == Move::Guard {
            self.stats.guard_damage += ndmg;
        }
        if let Some(melee_source) = melee_attempt {
            self.stats.melee_attempts += 1;
            if source == melee_source && ndmg > periodic {
                self.stats.melee_damaging += 1;
            } else {
                self.stats.melee_no_damage += 1;
            }
            if matches!(attack_cue, Some(Cue::Miss)) {
                self.stats.melee_miss_cues += 1;
            }
            if matches!(attack_cue, Some(Cue::ShieldBlock)) {
                self.stats.melee_block_cues += 1;
            }
        }
        self.stats.ult_impacts += self.d.ultimate_impacts.count_ones();
        if self.d.ultimate_impacts != 0 && ndmg == periodic {
            self.stats.ult_misses += self.d.ultimate_impacts.count_ones();
        }
        self.stats.meteor_impacts += self.d.meteor_impacts.count_ones();
        match cue {
            Some(Cue::Miss) => self.stats.cue_miss += 1,
            Some(Cue::ShieldBlock) => self.stats.blocked += 1,
            Some(Cue::DodgeAvoided) => self.stats.evade_cue += 1,
            Some(Cue::Parry) => self.stats.parry_cue += 1,
            Some(Cue::Block(_)) => self.stats.defensive_block += 1,
            _ => (),
        }
        self.stats.player_loss_net += u32::from(hp.saturating_sub(self.d.player_hp));
        self.stats.player_heal_net += u32::from(self.d.player_hp.saturating_sub(hp));
        if ranged && !self.d.won && !self.d.lost {
            if let Some(s) = self.d.released_shot.take() {
                self.release(s, a, old_enemy, mage);
            }
        }
        if self.d.target.pose.is_cast() && pre_pose != self.d.target.pose {
            self.cast_center = self.p;
        }
        self.stats.min_stamina = self.stats.min_stamina.min(self.d.stamina);
        self.stats.min_mana = self.stats.min_mana.min(self.d.mana);
        self.stats.move_distance += self.p.dist(old_player);
        self.stats.enemy_move_distance += self.enemy.dist(old_enemy);
        self.stats.phase[(phase - 1) as usize] += DT;
        self.stats.frames += 1;
        let sample = (
            u32::from(self.d.enemy_hp_max() - self.d.target_hp),
            self.d.player_hp,
        );
        if self.stats.frames == 600 {
            self.stats.sample10 = Some(sample);
        }
        if self.stats.frames == 1200 {
            self.stats.sample20 = Some(sample);
        }
        assert!(self.d.player_hp <= self.d.max_hp() && self.d.target_hp <= self.d.enemy_hp_max());
        assert!(
            self.d.stamina >= -0.01
                && self.d.stamina <= 100.01
                && self.d.mana >= -0.01
                && self.d.mana <= 100.01
        );
    }
    fn flights(&mut self, mage: bool) -> bool {
        let mut hit_group = None;
        let mut hit = None;
        let mut hit_linked = false;
        let mut hit_followup = false;
        let mut reflection = None;
        let enabled = self.d.reflects_arrow(Shot::Normal, 1.);
        let tele = self.d.telekinetic_guard();
        let mut expired = BTreeSet::new();
        let mut returned_hit = false;
        let enemy = self.enemy;
        let forward = self.enemy_heading;
        let player = self.p;
        let mut count = 0;
        let mut returned = 0;
        let mut returned_missed = 0;
        self.arrows.retain_mut(|a| {
            if hit_group == Some(a.group) {
                return false;
            }
            if a.delay > 0. {
                a.delay = (a.delay - DT).max(0.);
                return true;
            }
            let travel = ((if a.reflected {
                11.
            } else if mage {
                13.
            } else {
                22.
            }) * DT)
                .min(a.remaining);
            let next = a.pos + a.direction * travel;
            if a.reflected {
                if arrow_intersects(a.pos.arr(), next.arr(), player.arr(), 0.42) {
                    returned_hit = true;
                    returned += 1;
                    return false;
                }
            } else if arrow_intersects(
                a.pos.arr(),
                next.arr(),
                enemy.arr(),
                if mage { 0.52 } else { 0.44 },
            ) {
                if hit_group.is_some() {
                    return true;
                }
                count += 1;
                hit_linked = a.linked;
                hit_followup = a.followup;
                let bearing = forward.dot(-a.direction);
                if enabled && (tele || bearing >= 0.25) && a.shot != Shot::Pierce {
                    let dir = (player - enemy).unit();
                    if !dir.zero() {
                        reflection = Some((enemy + dir * 0.48, dir, tele));
                    }
                }
                if reflection.is_none() || !tele {
                    hit = Some((a.shot, bearing));
                }
                hit_group = Some(a.group);
                return false;
            }
            a.remaining -= travel;
            if a.remaining <= 0. || !projectile_in_arena(next.0, next.1) {
                if a.reflected {
                    returned_missed += 1;
                } else {
                    expired.insert(a.group);
                }
                return false;
            }
            a.pos = next;
            true
        });
        if let Some(group) = hit_group {
            self.arrows.retain(|a| a.group != group);
            expired.remove(&group);
        }
        let missed = expired
            .iter()
            .filter(|g| !self.arrows.iter().any(|a| a.group == **g))
            .count();
        self.stats.groups_hit += count;
        self.stats.groups_missed += missed as u32;
        self.stats.returns_hit += returned;
        self.stats.returns_missed += returned_missed;
        self.d.ranged_missed = hit.is_none() && missed > 0;
        self.d.ranged_hit = hit;
        self.d.ranged_linked = hit_linked;
        self.d.ranged_followup = hit_followup;
        if let Some((pos, dir, magic)) = reflection {
            self.group = self.group.wrapping_add(1);
            self.arrows.push(Flight {
                pos,
                direction: dir,
                remaining: 9.,
                shot: Shot::Normal,
                group: self.group,
                linked: false,
                followup: false,
                reflected: true,
                delay: reflected_launch_delay(magic),
            });
            self.d.reflection_left = 1.4;
            self.d.reflection_magic = magic;
            self.stats.reflected += 1;
        }
        returned_hit
    }
    fn release(&mut self, s: Shot, action: Action, enemy_before: V, mage: bool) {
        // Approximate the animated nock in the horizontal plane. The renderer's
        // exact GLB joint position and vertical projection are not available here.
        let pos = self.p + self.direction * 0.35;
        let mut dir = if mage {
            self.direction
        } else {
            let lead =
                ((self.enemy - enemy_before) * (pos.dist(self.enemy) / 22. / DT)).limit(0.55);
            (self.enemy + lead - pos).unit()
        };
        if dir.zero() {
            dir = self.direction;
        }
        self.group = self.group.wrapping_add(1);
        self.stats.released[shot_index(s)] += 1;
        for &angle in action.projectile_angles(s) {
            self.arrows.push(Flight {
                pos,
                direction: dir.rotate(angle),
                remaining: self.d.shot_range_for(s),
                shot: s,
                group: self.group,
                linked: action.linked,
                followup: action.shot_followup(s),
                reflected: false,
                delay: 0.,
            });
        }
    }
}

fn run(
    c: FighterClass,
    t: Tier,
    e: Encounter,
    policy: Tactic,
    controller: Controller,
    limit: u32,
    report: bool,
) -> (u32, u32, bool, bool, f32) {
    let build = build(c, t);
    let mut a = Arena::new(build.create(c, e), policy, controller);
    a.trace = std::env::var("MATRIX_TRACE_CASE")
        .ok()
        .is_some_and(|s| s == format!("{c:?},{t:?},{e:?},{policy:?}"));
    let max_hp = a.d.max_hp();
    let hp_enemy = a.d.enemy_hp_max();
    // Fixed frame count prevents clock accumulation rounding from extending the deadline.
    for _ in 0..limit * 60 {
        if a.d.won || a.d.lost {
            break;
        }
        a.step();
    }
    let s = &a.stats;
    let d = &a.d;
    let sum = s.damage.values().copied().sum::<u32>();
    assert_eq!(sum, u32::from(hp_enemy - d.target_hp));
    let pending_groups = a
        .arrows
        .iter()
        .filter(|a| !a.reflected)
        .map(|a| a.group)
        .collect::<BTreeSet<_>>()
        .len() as u32;
    let pending_returns = a.arrows.iter().filter(|a| a.reflected).count() as u32;
    assert_eq!(
        s.released.iter().sum::<u32>(),
        s.groups_hit + s.groups_missed + pending_groups,
        "release accounting"
    );
    assert_eq!(
        s.reflected,
        s.returns_hit + s.returns_missed + pending_returns,
        "reflection accounting"
    );
    let outcome = if d.won {
        "win"
    } else if d.lost {
        "death"
    } else {
        "timeout"
    };
    if report {
        let mut columns = vec![
            format!("{c:?}"),
            format!("{t:?}"),
            format!("{e:?}"),
            format!("{policy:?}"),
            outcome.to_owned(),
            format!("{:.3}", d.combat_time),
        ];
        let ints = [
            u32::from(max_hp),
            u32::from(d.player_hp),
            u32::from(hp_enemy),
            u32::from(d.target_hp),
            sum,
            s.get("X"),
            s.get("Q"),
            s.get("E"),
            s.get("F"),
            s.get("rune-periodic"),
            s.get("coincident"),
            s.get("unassigned"),
            s.damaging_contacts.values().sum::<u32>(),
            s.released[0],
            s.released[1],
            s.released[2],
            s.groups_hit,
            s.groups_missed,
            s.reflected,
            s.returns_hit,
            s.returns_missed,
            s.cue_miss,
            s.blocked,
            s.melee_attempts,
            s.melee_damaging,
            s.melee_no_damage,
            s.melee_miss_cues,
            s.melee_block_cues,
            s.q,
            s.e,
            s.f,
            s.ult_impacts,
            s.ult_misses,
            s.dodge,
            s.c,
            s.evade_cue,
            s.parry_cue,
            s.defensive_block,
            s.meteor_impacts,
            pending_groups,
            pending_returns,
            s.open_damage,
            s.guard_damage,
        ];
        columns.extend(ints.iter().map(|n| n.to_string()));
        let floats = [
            s.min_stamina,
            s.min_mana,
            d.stamina,
            d.mana,
            f32::from(d.rage),
            s.stamina_spent_input,
            s.mana_spent_input,
            s.rage_spent_input as f32,
            s.move_distance,
            s.enemy_move_distance,
            s.phase[0],
            s.phase[1],
            s.phase[2],
            s.open_seconds,
        ];
        columns.extend(floats.iter().map(|n| format!("{n:.3}")));
        columns.extend([
            s.player_loss_net.to_string(),
            s.player_heal_net.to_string(),
            s.incoming_direct.to_string(),
            s.incoming_area.to_string(),
            s.incoming_cleave.to_string(),
            s.incoming_rot_or_coincident.to_string(),
            s.incoming_other.to_string(),
            s.incoming_returned.to_string(),
            s.death_pose.clone(),
        ]);
        for sample in [s.sample10, s.sample20] {
            if let Some((damage, hp)) = sample {
                columns.extend([damage.to_string(), hp.to_string()]);
            } else {
                columns.extend([String::new(), String::new()]);
            }
        }
        println!("{}", columns.join(","));
    }
    (sum, u32::from(d.player_hp), d.won, d.lost, d.combat_time)
}
fn main() {
    let limit = std::env::args()
        .nth(1)
        .map(|s| s.parse::<u32>().expect("seconds"))
        .unwrap_or(MAX_SECONDS);
    assert!((1..=3600).contains(&limit));
    let controller = match std::env::args().nth(2).as_deref() {
        None | Some("revised") => Controller::Revised,
        Some("initial") => Controller::Initial,
        Some(_) => panic!("controller must be initial or revised"),
    };
    let scope = std::env::args().nth(3);
    let minis = matches!(scope.as_deref(), Some("minis" | "spam"));
    let tactics: &[Tactic] = if scope.as_deref() == Some("spam") {
        &[Tactic::Spam]
    } else {
        &[Tactic::Basic, Tactic::Rotation]
    };
    let variants = scope.as_deref() == Some("variants");
    let bosses = scope.as_deref() == Some("bosses");
    let encounters: &[Encounter] = if variants {
        &[
            Encounter::Hunter,
            Encounter::Executioner,
            Encounter::CoffinGuard,
            Encounter::ObsidianKnight,
            Encounter::AshEater,
            Encounter::Bastion,
            Encounter::King,
            Encounter::Queen,
        ]
    } else if bosses {
        &[Encounter::Bastion, Encounter::King, Encounter::Queen]
    } else if minis {
        &[
            Encounter::Hunter,
            Encounter::Executioner,
            Encounter::CoffinGuard,
            Encounter::ObsidianKnight,
            Encounter::AshEater,
            Encounter::Bastion,
        ]
    } else {
        &[Encounter::Bastion, Encounter::King]
    };
    println!("class,tier,encounter,tactic,outcome,seconds,max_player_hp,player_hp,max_enemy_hp,enemy_hp,damage,X_damage,Q_damage,E_damage,F_damage,rune_periodic_damage,coincident_damage,unassigned_damage,damage_frames,X_releases,Q_releases,E_releases,projectile_groups_hit,projectile_groups_missed,reflections,returned_hits,returned_misses,miss_cues,shield_block_cues,melee_attempts,melee_damaging_attempts,melee_no_damage_attempts,melee_miss_cues,melee_block_cues,Q_casts,E_casts,F_casts,F_impacts,F_zero_damage_impacts,dodges,C_casts,evade_cues,parry_cues,defensive_block_cues,meteor_impacts,pending_projectile_groups,pending_reflections,open_damage,guard_damage,min_stamina,min_mana,final_stamina,final_mana,final_rage,stamina_spent_input,mana_spent_input,rage_spent_input,player_distance_m,enemy_distance_m,phase1_seconds,phase2_seconds,phase3_seconds,open_seconds,net_hp_lost,net_hp_healed,incoming_direct_net,incoming_area_net,incoming_cleave_net,incoming_rot_or_coincident_net,incoming_other_net,incoming_returned_net,death_pose,damage_10s,hp_10s,damage_20s,hp_20s");
    for c in [
        FighterClass::Samurai,
        FighterClass::Barbarian,
        FighterClass::Archer,
        FighterClass::Mage,
    ] {
        let tiers: &[Tier] = if variants {
            &[Tier::Active, Tier::ActiveAlt]
        } else {
            &[Tier::Starter, Tier::Synergy, Tier::Forged]
        };
        for &t in tiers {
            for &e in encounters {
                for &tactic in tactics {
                    run(c, t, e, tactic, controller, limit, true);
                }
            }
        }
    }
}

#[cfg(test)]
mod harness_tests {
    use super::*;
    #[test]
    fn ash_phase_three_first_seal_geometric_exit_retains_real_second_seal_counter() {
        for class in [FighterClass::Samurai, FighterClass::Barbarian] {
            for tier in [Tier::Starter, Tier::ActiveAlt] {
                // Legitimate practice-phase entry; same full start HP and
                // default spawn as the ordinary matrix, no reposition or
                // cooldown writes. Save Q/E until the visible second seal.
                let d = build(class, tier)
                    .create(class, Encounter::AshEater)
                    .with_practice_phase("3");
                let mut a = Arena::new(d, Tactic::Basic, Controller::Revised);
                let mut escaped_first = false;
                let mut armed = false;
                let mut interrupted = false;
                let mut late_contact = false;
                let mut start_counter_hp = 0;
                for _ in 0..60 * 90 {
                    let before = a.d.target.pose;
                    let elapsed = a.d.target.elapsed;
                    let hp = a.d.player_hp;
                    let ehp = a.d.target_hp;
                    // Holding the whole ordinary DPS rotation is not needed:
                    // deliberately reserve Q/E for the second visibly locked mark.
                    a.tactic = if before == Move::EchoCast && escaped_first {
                        Tactic::Rotation
                    } else {
                        Tactic::Basic
                    };
                    if before == Move::Cast && elapsed < CAST_CONTACT {
                        armed = true;
                    }
                    a.step();
                    if armed
                        && before == Move::Cast
                        && elapsed < CAST_CONTACT
                        && a.d.target.pose == Move::Cast
                        && a.d.target.elapsed >= CAST_CONTACT
                    {
                        escaped_first = a.p.dist(a.cast_center) > CAST_RADIUS
                            && hp == a.d.player_hp
                            && a.d.player.pose != Move::Dodge;
                        armed = false;
                    }
                    if before == Move::EchoCast
                        && escaped_first
                        && a.d.ash_interrupt_remaining().is_some()
                        && a.d.target_hp < ehp
                        && hp == a.d.player_hp
                    {
                        interrupted = true;
                        start_counter_hp = a.d.player_hp;
                        eprintln!("ASH PRACTICE {:?}/{:?} safe-first→second-interrupt t={:.3} gap={:.3} action={:?} player={} enemy_delta={} window={:.3}",
                            class,tier,a.d.combat_time,a.p.dist(a.enemy),a.d.player.pose,hp,ehp-a.d.target_hp,a.d.ash_interrupt_remaining().unwrap());
                    }
                    if interrupted
                        && before == Move::Countered
                        && elapsed > 0.93
                        && a.d.target_hp < ehp
                        && a.d.player_hp == start_counter_hp
                    {
                        late_contact = true;
                        eprintln!("ASH PRACTICE {:?}/{:?} late actual contact at counter {:.3} gap={:.3} damage={}",class,tier,elapsed,a.p.dist(a.enemy),ehp-a.d.target_hp);
                        break;
                    }
                    if before == Move::EchoCast && a.d.target.pose != Move::EchoCast {
                        escaped_first = false;
                    }
                    if a.d.lost || a.d.won {
                        break;
                    }
                }
                assert!(
                    interrupted && late_contact,
                    "{:?}/{:?} failed real phase III counter",
                    class,
                    tier
                );
            }
        }
    }
    #[test]
    fn no_forged_contact() {
        let mut a = Arena::new(
            build(FighterClass::Archer, Tier::Starter)
                .create(FighterClass::Archer, Encounter::Bastion),
            Tactic::Basic,
            Controller::Revised,
        );
        // Arrange deterministic flight geometry in isolated harness units only,
        // never change HP or positions during matrix runs.
        a.arrows.push(Flight {
            pos: V(2., 2.),
            direction: V(0., 1.),
            remaining: 0.01,
            shot: Shot::Normal,
            group: 1,
            linked: false,
            followup: false,
            reflected: false,
            delay: 0.,
        });
        assert!(!a.flights(false));
        assert!(a.d.ranged_hit.is_none());
        assert_eq!(a.stats.groups_missed, 1);
        a.arrows.push(Flight {
            pos: a.enemy + V(0., 0.5),
            direction: V(0., -1.),
            remaining: 1.,
            shot: Shot::Normal,
            group: 2,
            linked: false,
            followup: false,
            reflected: false,
            delay: 0.,
        });
        assert!(!a.flights(false));
        assert!(a.d.ranged_hit.is_some());
        assert_eq!(a.stats.groups_hit, 1);
    }
    #[test]
    fn deterministic_no_revive() {
        let a = run(
            FighterClass::Archer,
            Tier::Starter,
            Encounter::Bastion,
            Tactic::Basic,
            Controller::Revised,
            10,
            false,
        );
        let b = run(
            FighterClass::Archer,
            Tier::Starter,
            Encounter::Bastion,
            Tactic::Basic,
            Controller::Revised,
            10,
            false,
        );
        assert_eq!(a, b);
    }
    #[test]
    fn death_is_terminal_without_restoration() {
        let mut a = Arena::new(
            build(FighterClass::Archer, Tier::Starter)
                .create(FighterClass::Archer, Encounter::Bastion),
            Tactic::Basic,
            Controller::Initial,
        );
        // A stationary, unguarded opponent at melee range must actually die.
        // Do not assume a smarter diagnostic controller will still lose.
        for _ in 0..(60 * 90) {
            a.d.input(Keys::default());
            a.d.tick(DT, 1.4, 1.0);
            if a.d.lost {
                break;
            }
        }
        assert!(a.d.lost && !a.d.won);
        assert_eq!(a.d.player_hp, 0);
        let before = (a.d.combat_time, a.d.target_hp, a.stats.frames);
        for _ in 0..120 {
            a.step();
        }
        assert_eq!(a.d.player_hp, 0);
        assert_eq!((a.d.combat_time, a.d.target_hp, a.stats.frames), before);
    }
    #[test]
    fn queen_escape_does_not_choose_safe_endpoint_through_boss_body() {
        let mut a = Arena::new(
            build(FighterClass::Samurai, Tier::Starter)
                .create(FighterClass::Samurai, Encounter::Queen),
            Tactic::Rotation,
            Controller::Revised,
        );
        // Deliberate local navigation test fixture, not a matrix run.
        a.enemy = V(0., 0.);
        a.p = V(0., 0.9);
        assert!(!a.queen_path_clear(V(0., -1.0)));
        let destination = a.queen_outside_point(a.p, CAST_RADIUS + 0.28, None);
        assert!(a.queen_path_clear(destination));
        assert!(destination.dist(a.p) > CAST_RADIUS);
    }
    #[test]
    fn queen_near_and_ranged_rotation_diagnostic_win_with_no_revive() {
        for class in [FighterClass::Samurai, FighterClass::Archer] {
            let (damage, hp, won, lost, _seconds) = run(
                class,
                Tier::Starter,
                Encounter::Queen,
                Tactic::Rotation,
                Controller::Revised,
                1800,
                false,
            );
            assert!(won && !lost);
            assert_eq!(damage, u32::from(QUEEN_HP));
            assert!(hp > 0);
            // The stricter no-damage expectation belongs to the explicitly
            // idealized diagnostic configuration, not the default controller.
            if cfg!(all(balance_cancel, balance_facing)) {
                assert_eq!(
                    hp,
                    if class == FighterClass::Samurai {
                        100
                    } else {
                        90
                    }
                );
            }
        }
    }
    #[test]
    fn legal_loadouts() {
        for c in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            let b = build(c, Tier::Synergy);
            let d = b.create(c, Encounter::Bastion);
            assert_eq!(d.weapon, b.weapon);
            assert_eq!(d.technique, b.technique);
            assert_eq!(d.forge_weapon, 0);
            let f = build(c, Tier::Forged).create(c, Encounter::Bastion);
            assert_eq!(f.forge_weapon, 1);
            assert_eq!(f.forge_armor, 1);
        }
    }
}
