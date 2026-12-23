#[cfg(target_arch = "wasm32")]
mod checkpoint;
mod duel;
mod effects;
mod floor_mesh;
#[cfg(feature = "group-core")]
mod group_scene;
mod impact_identity;
#[cfg(feature = "group-core")]
pub use group_scene::{requested as group_requested, GroupScenePlugin};
mod stage;
mod victory_reveal;
mod visual;
mod web;

use bevy::{app::Animation, prelude::*, transform::TransformSystem};
use duel::{
    roll_distance, Armor, BossRelic, Cards, Cue, Duel, EncounterConfig, FighterClass, Gear, Keys,
    Kit, Move, PlayerLoadout, Rune, SetPiece, Shot, Talents, Technique, Weapon, DODGE_MOVEMENT,
};

// Only the gated artifact can activate a V3 ordinary duel. Rust validates
// the exact frozen descriptor before enabling JS getters/transport.
pub fn is_samurai() -> bool {
    #[cfg(all(target_arch = "wasm32", feature = "group-core"))]
    if web::route_v3_duel_requested() {
        let raw = web::route_v3_duel_bootstrap();
        let parsed = serde_json::from_str::<serde_json::Value>(&raw).ok();
        let admitted = parsed
            .as_ref()
            .and_then(|v| {
                let entry = v.get("entry")?;
                let token = entry.get("visitToken")?.as_str()?;
                duel::group_core::FrozenDuelBridge::parse_route_v3(&entry.to_string(), token)
            })
            .is_some();
        if admitted && web::route_v3_duel_enable(&raw) {
            return true;
        }
        web::route_v3_duel_reject();
        return false;
    }
    web::is_samurai()
}

pub struct SamuraiPlugin;

impl Plugin for SamuraiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(crate::bow_visual::BowVisualPlugin)
            .init_resource::<Arena>()
            .add_systems(Startup, (stage::setup, visual::load_model, effects::setup))
            .add_systems(
                PostUpdate,
                (visual::observe_swing, visual::observe_roll).after(Animation),
            )
            .add_systems(
                PostUpdate,
                effects::weapon_ribbons.after(TransformSystem::TransformPropagate),
            )
            .add_systems(
                Update,
                (
                    effects::update_particles,
                    report_frame_timing,
                    stage::responsive_hud,
                ),
            )
            .add_systems(
                Update,
                (
                    update_duel,
                    effects::update_meteors,
                    effects::update_ultimates,
                    visual::resolve_model,
                    visual::animate,
                    visual::emphasize_pose,
                    visual::update_king_core,
                    stage::update_view,
                )
                    .chain(),
            );
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, match_mobile_ui_scale);
    }
}

// CSS overlays already follow CSS pixels. Bevy's physical UI layout uses
// the camera target's window scale factor, which can differ from the actual
// canvas pixel ratio (e.g. DPR3 emulation with a 1x WebGL drawing buffer).
// Keep the game camera/input/surface unchanged and correct only UiScale.
//
// Re-read DOM size on changed physical resolution or DPI, never every frame.
// A transient mismatched aspect ratio is retried at most four times a second.
#[cfg(target_arch = "wasm32")]
fn match_mobile_ui_scale(
    arena: Res<Arena>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut scale: ResMut<UiScale>,
    time: Res<Time<bevy::time::Real>>,
    mut previous: Local<(Option<(u32, u32, u32)>, f64)>,
) {
    if !arena.mobile {
        return;
    }
    let Ok(window) = windows.get_single() else {
        return;
    };
    let width = window.physical_width();
    let height = window.physical_height();
    let backend = window.scale_factor();
    let key = (width, height, backend.to_bits());
    if previous.0 == Some(key) || time.elapsed_secs_f64() < previous.1 {
        return;
    }
    let corrected = web::duel_canvas_ui_scale(width, height, backend);
    if !corrected.is_finite() || corrected <= 0.0 {
        previous.1 = time.elapsed_secs_f64() + 0.25;
        return;
    }
    previous.0 = Some(key);
    previous.1 = 0.0;
    if (scale.0 - corrected).abs() > 0.001 {
        scale.0 = corrected;
    }
    if web::duel_telemetry_enabled() {
        info!(
            "Mobile HUD CSS scale {:.3}, buffer {}x{}, backend {:.2}",
            corrected, width, height, backend
        );
    }
}

// Read real update intervals even before the first combat input. Never use capped simulation delta.
fn report_frame_timing(time: Res<Time<bevy::time::Real>>) {
    web::duel_frame_timing(time.delta_secs());
}

const PLAYER_START: Vec3 = Vec3::new(0.0, 0.0, 3.8);
const TARGET_START: Vec3 = Vec3::new(0.0, 0.0, -0.5);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Actor {
    Player,
    Target,
}

impl Actor {
    fn index(self) -> usize {
        usize::from(self == Self::Target)
    }
}

const FLINCH_DURATION: f32 = 0.49;

#[derive(Clone, Copy)]
struct Flinch {
    elapsed: f32,
    away: Vec3,
    intensity: f32,
}

#[derive(Resource)]
struct Arena {
    duel: Duel,
    facing: Vec3,
    direction: Vec3,
    flash: Option<(Cue, Vec3, f32)>,
    flinches: [Option<Flinch>; 2],
    result_posted: bool,
    victory_reveal: victory_reveal::VictoryReveal,
    #[cfg(target_arch = "wasm32")]
    checkpoint_loaded: bool,
    #[cfg(target_arch = "wasm32")]
    checkpoint_failed: bool,
    campaign: bool,
    started: bool,
    mobile: bool,
    model_ready: [bool; 2],
    model_problem: bool,
    cast_center: Vec3,
    player_cast_center: Vec3,
    arrows: Vec<Flight>,
    shot_group: u32,
    footstep_distance: f32,
    roll_start: Option<Vec3>,
    archer_strafe: bool,
    reached_edges: u8,
}

/// Parse the same real class, gear and entry state for future encounter
/// adapters. Only normal duels call this today; group training stays standard.
fn player_loadout_from_web() -> PlayerLoadout {
    PlayerLoadout {
        gear: Gear::from_query(&web::duel_gear()),
        class: FighterClass::from_query(&web::duel_class()),
        technique: Technique::from_query(&web::duel_technique()),
        q_skill: duel::QSkill::from_query(&web::duel_piece("qSkill")),
        weapon: Weapon::from_query(&web::duel_weapon()),
        armor: Armor::from_query(&web::duel_armor()),
        kit: Kit {
            head: SetPiece::from_query(&web::duel_piece("head")),
            hands: SetPiece::from_query(&web::duel_piece("hands")),
            feet: SetPiece::from_query(&web::duel_piece("feet")),
        },
        cards: Cards::from_query(&web::duel_cards()),
        boss_relic: BossRelic::from_query(&web::duel_piece("bossrelic")),
        rune: Rune::from_query(&web::duel_piece("rune")),
        talents: Talents::from_query(&web::duel_piece("talents")),
        forge_weapon: web::duel_piece("forgeWeapon"),
        forge_armor: web::duel_piece("forgeArmor"),
        start_hp: web::duel_hp(),
        ultimate_available: web::duel_ultimate_available(),
    }
}

fn configured_duel_from_web() -> Duel {
    #[cfg(all(target_arch = "wasm32", feature = "group-core"))]
    if web::route_v3_duel_requested() {
        // JS holds the immutable entry already admitted by Rust above. Do not
        // construct this gameplay state from query-derived class/HP/gear.
        let raw = web::route_v3_duel_frozen();
        let entry: serde_json::Value =
            serde_json::from_str(&raw).expect("admitted V3 duel descriptor");
        let token = entry
            .get("visitToken")
            .and_then(|v| v.as_str())
            .expect("admitted V3 visit");
        let bridge = duel::group_core::FrozenDuelBridge::parse_route_v3(&raw, token)
            .expect("admitted V3 duel build");
        return bridge.expected().checkpoint_copy();
    }
    let practice = if web::is_campaign() {
        String::new()
    } else {
        web::duel_piece("phase")
    };
    Duel::configured(
        player_loadout_from_web(),
        EncounterConfig {
            stalker: web::is_stalker(),
            elite: web::is_elite(),
            boss: web::is_boss(),
            shield: web::is_shield(),
            mage: web::is_mage(),
            chapter2: web::is_chapter2(),
            queen: web::is_queen(),
            mini: web::is_mini(),
            cycle: web::duel_ng(),
            practice_phase: practice,
        },
    )
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            duel: configured_duel_from_web(),
            facing: Vec3::NEG_Z,
            direction: Vec3::NEG_Z,
            flash: None,
            flinches: [None; 2],
            result_posted: false,
            victory_reveal: Default::default(),
            #[cfg(target_arch = "wasm32")]
            checkpoint_loaded: false,
            #[cfg(target_arch = "wasm32")]
            checkpoint_failed: false,
            campaign: web::is_campaign(),
            started: false,
            mobile: false,
            model_ready: [false; 2],
            model_problem: false,
            cast_center: PLAYER_START,
            player_cast_center: TARGET_START,
            arrows: Vec::new(),
            shot_group: 0,
            footstep_distance: 0.0,
            roll_start: None,
            archer_strafe: false,
            reached_edges: 0,
        }
    }
}

#[derive(Resource)]
struct MagicAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}
struct Flight {
    entity: Entity,
    pos: Vec3,
    direction: Vec3,
    remaining: f32,
    shot: Shot,
    group: u32,
    linked: bool,
    followup: bool,
    reflected: bool,
    delay: f32,
}
// Only a committed melee attack acquires nearby aim. Lock the heading at
// initiation (including a buffered combo); movement/dodge/parry and far aim
// retain their existing direction. Never rotate an ongoing attack to chase.
fn melee_attack_heading(
    class: FighterClass,
    pose: Move,
    just_started: bool,
    delta: Vec3,
) -> Option<Vec3> {
    if matches!(class, FighterClass::Samurai | FighterClass::Barbarian)
        && matches!(pose, Move::Light(_) | Move::Dash)
        && just_started
        && delta.length_squared() < 4.65 * 4.65
        && delta.length_squared() > 0.0
    {
        Some(delta.normalize())
    } else {
        None
    }
}

fn directed_heavy_heading(walk: Vec3, delta: Vec3, previous: Vec3, radius: f32) -> Vec3 {
    if walk != Vec3::ZERO {
        walk.normalize()
    } else if delta.length_squared() <= radius * radius && delta != Vec3::ZERO {
        delta.normalize()
    } else {
        previous
    }
}

fn encounter_approach(queen: bool, ranged: bool) -> f32 {
    if queen && ranged {
        1.95
    } else {
        1.53
    }
}

fn inside(pos: Vec3) -> Vec3 {
    let [x, z] = duel::clamp_arena(pos.x, pos.z);
    Vec3::new(x, 0.0, z)
}
fn rotate(tr: &mut Transform, facing: Vec3) {
    tr.rotation = Quat::from_rotation_y(facing.x.atan2(facing.z));
}

fn ranged_visual_kit(weapon: Weapon) -> crate::bow_visual::RangedVisualKit {
    use crate::bow_visual::RangedVisualKit::*;
    match weapon {
        Weapon::Crossbow => Crossbow,
        Weapon::ArcanePistol => ArcaneFocus,
        _ => Bow,
    }
}
fn ranged_kit_scale(kit: crate::bow_visual::RangedVisualKit, shot: Shot) -> Vec3 {
    use crate::bow_visual::RangedVisualKit::*;
    match (kit, shot) {
        (Crossbow, Shot::Pierce) => Vec3::new(1.35, 1.35, 1.40),
        (Crossbow, Shot::Volley) => Vec3::splat(0.9),
        (ArcaneFocus, Shot::Pierce) => Vec3::splat(1.25),
        (ArcaneFocus, Shot::Volley) => Vec3::splat(0.82),
        _ => Vec3::ONE,
    }
}
fn archer_bow(duel: &Duel, target: Vec3) -> crate::bow_visual::BowVisualInput {
    if duel.class != FighterClass::Archer {
        return Default::default();
    }
    let kit = ranged_visual_kit(duel.weapon);
    let action = duel.player;
    if let Move::Shoot(shot) = action.pose {
        let at = action.next_shot_contact(shot);
        let waves = action.shot_wave_count(shot);
        let start = if waves > 1 && action.volley_waves > 0 {
            at - (action.last_shot_contact(shot) - action.shot_contact(shot)) / f32::from(waves - 1)
        } else {
            0.0
        };
        crate::bow_visual::BowVisualInput {
            kit,
            aiming: true,
            nocked: action.elapsed < at && action.volley_waves < waves,
            tension: ((action.elapsed - start) / (at - start).max(0.01)).clamp(0.0, 1.0),
            aim_point: Some(target + Vec3::Y * 1.12),
        }
    } else if action.pose == Move::Ultimate(FighterClass::Archer) {
        let at = FighterClass::Archer
            .ultimate_times()
            .iter()
            .map(|(at, _)| *at)
            .find(|at| *at > action.elapsed);
        let windup = at
            .map(|at| ((action.elapsed - at + 0.32) / 0.32).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        crate::bow_visual::BowVisualInput {
            kit,
            aiming: true,
            nocked: at.is_some() && windup > 0.0,
            tension: windup,
            aim_point: Some(Vec3::new(
                duel.ultimate_center[0],
                4.7,
                duel.ultimate_center[1],
            )),
        }
    } else {
        crate::bow_visual::BowVisualInput {
            kit,
            ..Default::default()
        }
    }
}

fn update_duel(
    mut commands: Commands,
    time: Res<Time>,
    real_time: Res<Time<bevy::time::Real>>,
    effects: Res<effects::Effects>,
    mut bow: ResMut<crate::bow_visual::BowVisualInput>,
    release: Res<crate::bow_visual::BowVisualPose>,
    arrow_assets: Res<crate::bow_visual::BowVisualAssets>,
    magic_assets: Res<MagicAssets>,
    mut arrows: Query<&mut Transform, (Without<Actor>, Without<stage::RoomCamera>)>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut arena: ResMut<Arena>,
    mut actors: Query<(&Actor, &mut Transform)>,
    camera: Query<&Transform, (With<stage::RoomCamera>, Without<Actor>)>,
) {
    let touch = web::duel_read_controls();
    let has = |mask| touch & mask != 0u32;
    let input = |names: [KeyCode; 2], mask| keyboard.any_pressed(names) || has(mask);
    let walk = Vec3::new(
        i32::from(input([KeyCode::KeyD, KeyCode::ArrowRight], 8)) as f32
            - i32::from(input([KeyCode::KeyA, KeyCode::ArrowLeft], 4)) as f32,
        0.0,
        i32::from(input([KeyCode::KeyS, KeyCode::ArrowDown], 2)) as f32
            - i32::from(input([KeyCode::KeyW, KeyCode::ArrowUp], 1)) as f32,
    );
    let mut stick = Vec3::new(web::duel_move_x(), 0.0, web::duel_move_y());
    if stick != Vec3::ZERO {
        // The touch joystick follows what the player sees, instead of fixed world axes.
        if let Ok(camera) = camera.get_single() {
            let right = camera.right();
            let forward = camera.forward();
            let right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();
            let forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
            stick = right * stick.x - forward * stick.z;
        }
    }
    let walk = if stick != Vec3::ZERO { stick } else { walk }.normalize_or_zero();
    let ultimate_pressed = keyboard.just_pressed(KeyCode::KeyF) || has(1024);
    let keys = Keys {
        light: mouse.just_pressed(MouseButton::Left)
            || keyboard.just_pressed(KeyCode::KeyX)
            || arena.duel.class == FighterClass::Archer
                && (mouse.pressed(MouseButton::Left) || keyboard.pressed(KeyCode::KeyX))
            || has(16),
        parry: mouse.just_pressed(MouseButton::Right)
            || keyboard.just_pressed(KeyCode::KeyC)
            || has(32),
        dash: keyboard.just_pressed(KeyCode::KeyQ) || has(64),
        dodge: keyboard.just_pressed(KeyCode::Space) || has(256),
        heavy: keyboard.just_pressed(KeyCode::KeyE) || has(512),
    };
    let mut list = actors.iter_mut();
    let (Some((first, a)), Some((_, b))) = (list.next(), list.next()) else {
        return;
    };
    let (mut player, mut target) = if *first == Actor::Player {
        (a, b)
    } else {
        (b, a)
    };
    if !arena.campaign && (keyboard.just_pressed(KeyCode::KeyR) || has(128)) {
        arena.duel.restart();
        web::duel_music_state(0);
        for arrow in arena.arrows.drain(..) {
            commands.entity(arrow.entity).despawn();
        }
        *bow = crate::bow_visual::BowVisualInput {
            kit: ranged_visual_kit(arena.duel.weapon),
            ..Default::default()
        };
        arena.result_posted = false;
        arena.victory_reveal = Default::default();
        arena.flash = None;
        arena.footstep_distance = 0.0;
        arena.roll_start = None;
        arena.archer_strafe = false;
        arena.reached_edges = 0;
        arena.flinches = [None; 2];
        arena.started = false;
        arena.facing = Vec3::NEG_Z;
        arena.direction = Vec3::NEG_Z;
        player.translation = PLAYER_START;
        target.translation = TARGET_START;
        rotate(&mut player, Vec3::NEG_Z);
        rotate(&mut target, Vec3::Z);
        return;
    }
    if arena.duel.class == FighterClass::Archer {
        bow.kit = ranged_visual_kit(arena.duel.weapon);
    }
    if !arena.model_ready.iter().all(|&ready| ready) && !arena.model_problem {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if arena.campaign && web::duel_checkpoint_active() {
        if arena.checkpoint_failed {
            return;
        }
        if !arena.checkpoint_loaded {
            if !checkpoint::initialize(
                &mut arena,
                &mut player,
                &mut target,
                &mut commands,
                &effects,
                &arrow_assets,
                &magic_assets,
            ) {
                arena.checkpoint_failed = true;
                return;
            }
            arena.checkpoint_loaded = true;
            // Publish the restored pose before any possible resumed contact.
            *bow = archer_bow(&arena.duel, target.translation);
        }
    }
    if !web::duel_entry_ready() {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if arena.campaign && web::duel_checkpoint_active() {
        if !web::duel_checkpoint_can_run() {
            return;
        }
    }
    // Once terminal, never process another simulation/input frame. A restored
    // terminal checkpoint carries no presentation clock and settles directly.
    if arena.duel.won || arena.duel.lost {
        // Presentation timers may finish, but no combat clock or action does.
        if let Some((_, _, remaining)) = &mut arena.flash {
            *remaining -= time.delta_secs();
        }
        let already_posted = arena.result_posted;
        if arena
            .victory_reveal
            .result_due(real_time.delta_secs(), already_posted)
        {
            arena.result_posted = true;
            web::duel_result(
                arena.duel.won,
                arena.duel.player_hp,
                arena.duel.ultimate_used,
            );
        }
        return;
    }
    arena.started |= walk != Vec3::ZERO
        || keys.light
        || keys.parry
        || keys.dash
        || keys.dodge
        || keys.heavy
        || ultimate_pressed;
    if !arena.started {
        return;
    }
    let music_battle = arena.duel.boss || arena.duel.mini;
    let music_phase = arena.duel.elite_phase();
    if music_battle {
        web::duel_music_state(if arena.duel.won || arena.duel.lost {
            0
        } else {
            music_phase
        });
    }
    let dt = time.delta_secs().min(0.05);
    if let Some((_, _, ref mut remaining)) = arena.flash {
        *remaining -= dt;
    }
    for flinch in &mut arena.flinches {
        if let Some(active) = flinch {
            active.elapsed += dt;
            if active.elapsed >= FLINCH_DURATION {
                *flinch = None;
            }
        }
    }
    if arena.duel.won || arena.duel.lost {
        for arrow in arena.arrows.drain(..) {
            commands.entity(arrow.entity).despawn();
        }
        *bow = crate::bow_visual::BowVisualInput {
            kit: ranged_visual_kit(arena.duel.weapon),
            ..Default::default()
        };
        return;
    }

    let archer = arena.duel.class == FighterClass::Archer;
    let magician = arena.duel.class == FighterClass::Mage;
    let kit_art = ranged_visual_kit(arena.duel.weapon);
    let ranged = archer || magician;
    let target_before = target.translation;
    let delta = target.translation - player.translation;
    let enemy_dir = delta.normalize_or_zero();
    let dodge = duel::dodge_heading(
        [walk.x, walk.z],
        [enemy_dir.x, enemy_dir.z],
        [arena.facing.x, arena.facing.z],
    );
    let dodge_dir = Vec3::new(dodge[0], 0.0, dodge[1]);
    if arena.duel.player.free() {
        let d = if keys.dodge && arena.duel.dodge_left <= 0.0 {
            dodge_dir
        } else if keys.light || keys.parry || keys.dash || ranged && keys.heavy {
            if archer && enemy_dir != Vec3::ZERO {
                enemy_dir
            } else if walk != Vec3::ZERO {
                walk
            } else if (ranged || delta.length() < 4.65) && enemy_dir != Vec3::ZERO {
                enemy_dir
            } else {
                arena.facing
            }
        } else if walk != Vec3::ZERO {
            walk
        } else {
            arena.facing
        };
        arena.facing = d;
        arena.direction = d;
        rotate(&mut player, d);
        arena.duel.player.pose = if walk != Vec3::ZERO {
            Move::Run
        } else {
            Move::Idle
        };
    }
    if !arena.duel.player.free()
        && keys.dodge
        && arena.duel.dodge_left <= 0.0
        && arena.duel.player.can_dodge()
        && arena.duel.stamina >= arena.duel.dodge_cost()
    {
        arena.facing = dodge_dir;
        arena.direction = dodge_dir;
        rotate(&mut player, dodge_dir);
    }
    // A defensive cancel must face the direction intended at C press, not
    // inherit the now-abandoned attack's heading. Neutral input faces the
    // nearby opponent just as a free parry does; movement input still wins.
    if !archer && keys.parry && arena.duel.can_cancel_parry() && !keys.dodge {
        let heading = if walk != Vec3::ZERO {
            walk
        } else if delta.length() < 4.65 && enemy_dir != Vec3::ZERO {
            enemy_dir
        } else {
            arena.facing
        };
        arena.facing = heading;
        arena.direction = heading;
        rotate(&mut player, heading);
    }
    let before_action = arena.duel.player.pose;
    if ultimate_pressed && !keys.dodge {
        arena.duel.request_ultimate();
    }
    let ultimate_started = if arena.duel.ultimate_requested && !keys.dodge {
        let center =
            player.translation + (target.translation - player.translation).clamp_length_max(7.5);
        arena.duel.activate_ultimate([center.x, center.z])
    } else {
        false
    };
    if ultimate_started {
        if enemy_dir != Vec3::ZERO {
            arena.direction = enemy_dir;
            arena.facing = enemy_dir;
            rotate(&mut player, enemy_dir);
        }
        web::duel_ultimate_used();
        web::duel_sound(match arena.duel.class {
            FighterClass::Samurai => "ultimate-sword",
            FighterClass::Barbarian => "ultimate-quake",
            FighterClass::Archer => "ultimate-arrows",
            FighterClass::Mage => "ultimate-star",
        });
    } else {
        arena.duel.input(keys);
    }
    if arena.duel.player.linked && arena.duel.player.pose != before_action {
        let heading = if archer && enemy_dir != Vec3::ZERO && arena.duel.player.pose != Move::Dodge
        {
            enemy_dir
        } else if walk != Vec3::ZERO {
            walk
        } else if (ranged || delta.length() < 4.65) && enemy_dir != Vec3::ZERO {
            enemy_dir
        } else {
            arena.facing
        };
        arena.direction = heading;
        arena.facing = heading;
        rotate(&mut player, heading);
    }
    // This comes after input/linked heading selection, so a failed Q on
    // cooldown cannot override movement. A queued Light(2/3) may already
    // be at elapsed zero when this frame begins; it is a fresh swing too.
    if let Some(heading) = melee_attack_heading(
        arena.duel.class,
        arena.duel.player.pose,
        arena.duel.player.pose != before_action || arena.duel.player.elapsed == 0.0,
        delta,
    ) {
        arena.direction = heading;
        arena.facing = heading;
        rotate(&mut player, heading);
    }
    if arena.duel.player.pose == Move::Heavy && before_action != Move::Heavy {
        if arena.duel.snare_star() {
            let [x, z] = arena.duel.snare_star_center(
                [player.translation.x, player.translation.z],
                [target.translation.x, target.translation.z],
            );
            arena.player_cast_center = Vec3::new(x, target.translation.y, z);
            // A deliberate ground cast faces the paid anchor, not movement
            // input. The anchor stays frozen throughout the windup.
            let heading = (arena.player_cast_center - player.translation)
                .with_y(0.0)
                .normalize_or_zero();
            if heading != Vec3::ZERO {
                arena.facing = heading;
                arena.direction = heading;
                rotate(&mut player, heading);
            }
        } else if arena.duel.heavy_targets_area() {
            arena.player_cast_center = target.translation;
        } else if magician {
            // Void Nova is player-centered, not the old target-locked spell.
            arena.player_cast_center = player.translation;
        }
        // A directed E is committed once. Explicit movement selects its
        // heading; neutral input aims at a nearby, actual in-radius target.
        // Subsequent movement cannot turn a paid windup toward a new target.
        if arena.duel.heavy_arc() > -1.0 {
            let heading =
                directed_heavy_heading(walk, delta, arena.facing, arena.duel.heavy_radius());
            arena.direction = heading;
            arena.facing = heading;
            rotate(&mut player, heading);
        }
    }
    if arena.duel.player.pose == Move::Dash
        && (before_action != Move::Dash || arena.duel.player.elapsed == 0.0)
        && !arena.duel.player.q_moves()
    {
        let heading = directed_heavy_heading(walk, delta, arena.facing, arena.duel.q_reach());
        arena.direction = heading;
        arena.facing = heading;
        rotate(&mut player, heading);
    }
    let action = arena.duel.player;
    if archer
        && (matches!(action.pose, Move::Shoot(_)) || action.pose == Move::Backstep)
        && enemy_dir != Vec3::ZERO
    {
        // Aim independently of locomotion; a retreat keeps facing the target.
        arena.facing = enemy_dir;
        if action.pose != Move::Backstep || action.elapsed == 0.0 {
            arena.direction = enemy_dir;
        }
        rotate(&mut player, enemy_dir);
    }
    arena.archer_strafe = archer && matches!(action.pose, Move::Shoot(_)) && walk != Vec3::ZERO;
    if action.pose != before_action && action.pose == Move::Dodge {
        arena.roll_start = Some(player.translation);
    }
    if action.pose != before_action
        && (matches!(action.pose, Move::Dodge | Move::Backstep)
            || (action.pose == Move::Dash && action.q_moves()))
    {
        effects::dust(
            &mut commands,
            &effects,
            player.translation,
            -arena.direction * 0.65,
        );
    }
    let step = match action.pose {
        Move::Idle | Move::Walk | Move::Run => walk * (if archer { 5.3 } else { 4.65 } * dt),
        Move::Shoot(shot) if archer => {
            walk * (match shot {
                Shot::Normal => 3.9,
                Shot::Pierce => 2.7,
                Shot::Volley => 3.2,
            } * dt)
        }
        Move::Dodge if action.elapsed < DODGE_MOVEMENT => {
            arena.direction * (roll_distance(action.elapsed + dt) - roll_distance(action.elapsed))
        }
        Move::Backstep if action.elapsed < 0.32 => {
            -arena.direction * (2.1 / 0.32 * dt.min(0.32 - action.elapsed))
        }
        Move::Dash if action.q_moves() && action.elapsed < 0.24 => arena.direction * (10.4 * dt),
        Move::Light(_) if action.elapsed < 0.12 => arena.direction * (1.35 * dt),
        Move::Ultimate(FighterClass::Samurai) if action.elapsed < 0.30 => {
            arena.direction * (4.8 * dt.min(0.30 - action.elapsed))
        }
        _ => Vec3::ZERO,
    };
    let next = inside(player.translation + step);
    if next.distance(target.translation) >= 0.84
        || next.distance(target.translation) > delta.length()
    {
        if action.pose == Move::Run {
            arena.footstep_distance += player.translation.distance(next);
            if arena.footstep_distance >= 1.15 {
                arena.footstep_distance -= 1.15;
                web::duel_sound("step");
            }
        }
        player.translation = next;
        let edge = if next.x <= -duel::ARENA_HALF_WIDTH {
            1
        } else if next.x >= duel::ARENA_HALF_WIDTH {
            2
        } else if next.z <= duel::ARENA_Z_MIN {
            4
        } else if next.z >= duel::ARENA_Z_MAX {
            8
        } else {
            0
        };
        if edge != 0 && arena.reached_edges & edge == 0 {
            arena.reached_edges |= edge;
            info!("Arena edge reached at ({:.2}, {:.2}) m", next.x, next.z);
        }
    }
    if action.pose == Move::Dodge
        && action.elapsed < DODGE_MOVEMENT
        && action.elapsed + dt >= DODGE_MOVEMENT
    {
        if let Some(start) = arena.roll_start.take() {
            info!(
                "Actual combat roll displacement: {:.2} m",
                player.translation.distance(start)
            );
        }
    }
    let back = player.translation - target.translation;
    let pursuit = back.normalize_or_zero();
    let walk_dt = dt * arena.duel.frost_walk_scale();
    if arena.duel.target.free() {
        if pursuit != Vec3::ZERO {
            rotate(&mut target, pursuit);
        }
        if arena.duel.mage {
            let distance = back.length();
            let retreat_distance = arena.duel.mage_retreat_distance();
            if distance < retreat_distance {
                target.translation = inside(
                    target.translation
                        - pursuit * (1.45 * walk_dt).min(retreat_distance - distance),
                );
                arena.duel.target.pose = Move::Walk;
            } else if distance > 5.2 {
                target.translation = inside(
                    target.translation
                        + pursuit
                            * (duel::pursuit_speed(distance, true) * walk_dt).min(distance - 5.2),
                );
                arena.duel.target.pose = Move::Walk;
            } else {
                arena.duel.target.pose = Move::Idle;
            }
        } else if back.length() > encounter_approach(arena.duel.queen, ranged) {
            let approach = encounter_approach(arena.duel.queen, ranged);
            target.translation = inside(
                target.translation
                    + pursuit
                        * ((duel::pursuit_speed(back.length(), false)
                            + if (arena.duel.mini || arena.duel.boss)
                                && ranged
                                && back.length() > 3.2
                            {
                                if arena.duel.shield && arena.duel.elite_phase() == 3 {
                                    2.4
                                } else {
                                    1.8
                                }
                            } else {
                                0.0
                            })
                            * walk_dt
                            * arena.duel.king_stride_scale())
                        .min(back.length() - approach),
            );
            arena.duel.target.pose = Move::Walk;
        } else {
            arena.duel.target.pose = Move::Idle;
        }
    }
    if arena.duel.stalker || arena.duel.elite || arena.duel.mini {
        let enemy = arena.duel.target;
        let forward = target.rotation * Vec3::Z;
        if matches!(enemy.pose, Move::CloseSlash(_)) && enemy.elapsed < 0.15 {
            if pursuit != Vec3::ZERO {
                rotate(&mut target, pursuit);
            }
        } else if enemy.pose == Move::Lunge && enemy.elapsed < duel::LUNGE_BEGIN {
            if pursuit != Vec3::ZERO {
                rotate(&mut target, pursuit);
            }
        } else if enemy.pose == Move::Lunge && enemy.elapsed < duel::LUNGE_CONTACT {
            let advance = 5.65
                * (dt * arena.duel.enemy_action_rate()).min(duel::LUNGE_CONTACT - enemy.elapsed);
            let next = inside(target.translation + forward * advance);
            if next.distance(player.translation) >= 0.88 {
                target.translation = next;
            }
        } else if enemy.pose == Move::Retreat && pursuit != Vec3::ZERO {
            let flank = Vec3::new(pursuit.z, 0.0, -pursuit.x);
            target.translation = inside(
                target.translation + (-pursuit + flank * 0.62).normalize_or_zero() * 3.25 * dt,
            );
            rotate(&mut target, pursuit);
        }
    }
    let final_delta = target.translation - player.translation;
    let facing = arena.facing.dot(final_delta.normalize_or_zero());
    let hp = [u16::from(arena.duel.player_hp), arena.duel.target_hp];
    arena.duel.target_bearing = (target.rotation * Vec3::Z).dot(-final_delta.normalize_or_zero());
    let mut reflected_hit = false;
    let mut reflected_shot = false;
    let mut released_actual = None;
    let mut impact_direction = None;
    let mut impact_followup = false;
    if ranged {
        // Projectile meshes travel along a fixed heading. Position updates use the same swept segment as hit detection.
        let mut hit_group = None;
        let mut hit = None;
        let mut hit_linked = false;
        let mut hit_followup = false;
        let mut reflection = None;
        let reflection_enabled = arena.duel.reflects_arrow(Shot::Normal, 1.0);
        let telekinetic = arena.duel.telekinetic_guard();
        let mut expired = Vec::new();
        let enemy = target.translation;
        let forward = target.rotation * Vec3::Z;
        arena.arrows.retain_mut(|a| {
            if hit_group == Some(a.group) {
                commands.entity(a.entity).despawn();
                return false;
            }
            if a.delay > 0.0 {
                a.delay = (a.delay - dt).max(0.0);
                return true;
            }
            let travel = ((if a.reflected {
                11.0
            } else if magician {
                13.0
            } else {
                22.0
            }) * dt)
                .min(a.remaining);
            let next = a.pos + a.direction * travel;
            if a.reflected {
                if duel::arrow_intersects(
                    [a.pos.x, a.pos.z],
                    [next.x, next.z],
                    [player.translation.x, player.translation.z],
                    0.42,
                ) {
                    reflected_hit = true;
                    commands.entity(a.entity).despawn();
                    return false;
                }
            } else if duel::arrow_intersects(
                [a.pos.x, a.pos.z],
                [next.x, next.z],
                [enemy.x, enemy.z],
                if magician { 0.52 } else { 0.44 },
            ) {
                if hit_group.is_some() {
                    return true;
                }
                hit_linked = a.linked;
                hit_followup = a.followup;
                let bearing = forward.dot(-a.direction);
                if reflection_enabled && (telekinetic || bearing >= 0.25) && a.shot != Shot::Pierce
                {
                    let center = enemy + Vec3::Y * 1.12;
                    let dir = (player.translation + Vec3::Y * 1.12 - center).normalize_or_zero();
                    if dir != Vec3::ZERO {
                        reflection = Some((center + dir * 0.48, dir, telekinetic));
                    }
                }
                // Telekinesis catches the projectile before any on-hit effects.
                if reflection.is_none() || !telekinetic {
                    hit = Some((a.shot, bearing));
                    impact_direction = Some(a.direction);
                    impact_followup = a.followup;
                }
                hit_group = Some(a.group);
                commands.entity(a.entity).despawn();
                return false;
            }
            a.remaining -= travel;
            if a.remaining <= 0.0 || !duel::projectile_in_arena(next.x, next.z) {
                if !a.reflected {
                    expired.push(a.group);
                }
                commands.entity(a.entity).despawn();
                return false;
            }
            a.pos = next;
            if let Ok(mut tr) = arrows.get_mut(a.entity) {
                tr.translation = next;
            }
            true
        });
        if let Some(group) = hit_group {
            arena.arrows.retain(|a| {
                if a.group == group {
                    commands.entity(a.entity).despawn();
                    false
                } else {
                    true
                }
            });
        }
        arena.duel.ranged_missed = hit.is_none()
            && expired
                .into_iter()
                .any(|group| !arena.arrows.iter().any(|a| a.group == group));
        arena.duel.ranged_hit = hit;
        arena.duel.ranged_linked = hit_linked;
        arena.duel.ranged_followup = hit_followup;
        if let Some((pos, direction, magic)) = reflection {
            reflected_shot = true;
            arena.shot_group = arena.shot_group.wrapping_add(1);
            let group = arena.shot_group;
            let entity = commands
                .spawn((
                    Name::new(if magic {
                        "Telekinetic Eirin arrow"
                    } else {
                        "Reflected Eirin arrow"
                    }),
                    Mesh3d(
                        arrow_assets
                            .alternate_projectile(kit_art)
                            .map(|(mesh, _)| mesh)
                            .unwrap_or_else(|| arrow_assets.arrow_mesh.clone()),
                    ),
                    MeshMaterial3d(effects::reflected_arrow(&effects, magic)),
                    Transform::from_translation(pos)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Z, direction))
                        .with_scale(Vec3::splat(1.25)),
                ))
                .id();
            arena.arrows.push(Flight {
                entity,
                pos,
                direction,
                remaining: 9.0,
                shot: Shot::Normal,
                group,
                linked: false,
                followup: false,
                reflected: true,
                delay: duel::reflected_launch_delay(magic),
            });
            arena.duel.reflection_left = 1.4;
            arena.duel.reflection_magic = magic;
            web::duel_sound(if magic { "magic" } else { "parry" });
            info!(
                "{}",
                if magic {
                    "Ash eater returned an arrow by telekinesis"
                } else {
                    "Bastion reflected an arrow"
                }
            );
        }
    }
    let previous_target_pose = arena.duel.target.pose;
    arena.duel.hazard_distance = player.translation.distance(arena.cast_center);
    arena.duel.player_location = [player.translation.x, player.translation.z];
    arena.duel.target_location = [target.translation.x, target.translation.z];
    arena.duel.player_spell_distance = target.translation.distance(arena.player_cast_center);
    let heavy_contact = action.pose == Move::Heavy
        && action.elapsed < duel::HEAVY_CONTACT
        && action.elapsed + dt >= duel::HEAVY_CONTACT;
    let dash_contact = action.pose == Move::Dash
        && action.elapsed < action.q_contact()
        && action.elapsed + dt >= action.q_contact();
    let q_radius = arena.duel.q_reach_after_timers(dt);
    let effect_radius = arena.duel.heavy_contact_radius_after_timers(dt);
    let rich_fx = !arena.mobile && web::duel_flashes_enabled();
    let incoming = arena.duel.ranged_hit.map(|(shot, _)| shot);
    let missed = arena.duel.ranged_missed;
    let mut cue = arena.duel.tick(dt, final_delta.length(), facing);
    if arena.duel.bastion_impact {
        if let Some([x, z]) = arena.duel.bastion_anchor {
            effects::area_burst(
                &mut commands,
                &effects,
                Vec3::new(x, 0.06, z),
                arena.duel.enemy_area_radius(),
                false,
            );
            web::duel_sound("ground-impact");
        }
    }
    if arena.duel.ultimate_impacts != 0 {
        let class = arena.duel.class;
        let center = if matches!(class, FighterClass::Archer | FighterClass::Mage) {
            Vec3::new(
                arena.duel.ultimate_center[0],
                0.07,
                arena.duel.ultimate_center[1],
            )
        } else {
            player.translation
        };
        for i in 0..class.ultimate_times().len() {
            if arena.duel.ultimate_impacts & (1 << i) != 0 {
                if matches!(class, FighterClass::Barbarian | FighterClass::Mage) {
                    effects::skill_contact(
                        &mut commands,
                        &effects,
                        class,
                        Move::Ultimate(class),
                        center,
                        arena.facing,
                        arena.duel.ultimate_radius(i),
                        rich_fx,
                    );
                } else {
                    effects::area_burst(
                        &mut commands,
                        &effects,
                        center,
                        arena.duel.ultimate_radius(i),
                        false,
                    );
                }
            }
        }
        info!(
            "Ultimate {:?} impact bits {}, enemy HP {}",
            class, arena.duel.ultimate_impacts, arena.duel.target_hp
        );
        web::duel_sound(match arena.duel.class {
            FighterClass::Samurai => "ultimate-sword-hit",
            FighterClass::Barbarian => "ultimate-quake-hit",
            FighterClass::Archer if arena.duel.ultimate_impacts & 8 != 0 => "arrow-rain-final",
            FighterClass::Archer => "ultimate-arrows-hit",
            FighterClass::Mage => "ultimate-star-hit",
        });
    }
    if arena.duel.meteor_impacts != 0 {
        for (index, center) in arena.duel.meteor_centers.iter().copied().enumerate() {
            if arena.duel.meteor_impacts & (1 << index) != 0 {
                if let Some([x, z]) = center {
                    let hazard = arena.duel.ground_hazard();
                    if hazard == duel::GroundHazard::Meteor {
                        effects::area_burst(
                            &mut commands,
                            &effects,
                            Vec3::new(x, 0.06, z),
                            duel::METEOR_RADIUS,
                            true,
                        );
                    }
                    info!(
                        "{hazard:?} {} impacted at ({x:.2}, {z:.2}), player HP {}",
                        index + 1,
                        arena.duel.player_hp
                    );
                }
            }
        }
        web::duel_sound(match arena.duel.ground_hazard() {
            duel::GroundHazard::Meteor | duel::GroundHazard::Rift => "ground-impact",
            _ => "spell-impact",
        });
    }
    if reflected_hit {
        cue = arena.duel.reflected_impact().or(cue);
    }
    if heavy_contact {
        let center = if arena.duel.heavy_targets_area() {
            arena.player_cast_center
        } else {
            player.translation
        };
        if !effects::alternate_heavy_contact(
            &mut commands,
            &effects,
            arena.duel.technique,
            arena.duel.heavy_arc(),
            center,
            arena.facing,
            effect_radius,
            rich_fx,
        ) {
            effects::skill_contact(
                &mut commands,
                &effects,
                arena.duel.class,
                Move::Heavy,
                center,
                arena.facing,
                effect_radius,
                rich_fx,
            );
        }
        web::duel_sound(match arena.duel.class {
            FighterClass::Archer if arena.duel.snare_star() => "spell-impact",
            FighterClass::Mage => "spell-impact",
            FighterClass::Barbarian => "ground-impact",
            _ => "blade-contact",
        });
    }
    if dash_contact {
        if action.q_moves() {
            effects::skill_contact(
                &mut commands,
                &effects,
                arena.duel.class,
                Move::Dash,
                player.translation,
                arena.facing,
                0.0,
                rich_fx,
            );
        } else {
            effects::alternate_q_contact(
                &mut commands,
                &effects,
                arena.duel.q_skill,
                player.translation,
                arena.facing,
                q_radius,
            );
        }
    }
    if action.pose == Move::Dodge && action.elapsed < 0.52 && action.elapsed + dt >= 0.52 {
        effects::dust(
            &mut commands,
            &effects,
            player.translation,
            -arena.direction * 0.35,
        );
    }
    if ranged && !arena.duel.lost && !arena.duel.won {
        if let Some(shot) = arena.duel.released_shot.take() {
            let origin = if magician {
                Some(player.translation + Vec3::Y * 1.25 + arena.direction * 0.35)
            } else {
                release.release.map(|o| o.position)
            };
            if let Some(pos) = origin {
                released_actual = Some(shot);
                let direction = if archer {
                    // The visual nock and the target may have moved during drawing.
                    // Aim at the current target only at release; once flying, the arrow is unchanged.
                    let aim = target.translation + Vec3::Y * 1.12;
                    let lead = if dt > 0.0001 {
                        ((target.translation - target_before) * (pos.distance(aim) / 22.0 / dt))
                            .clamp_length_max(0.55)
                    } else {
                        Vec3::ZERO
                    };
                    (aim + lead - pos).normalize_or_zero()
                } else {
                    arena.direction
                };
                let direction = if direction == Vec3::ZERO {
                    arena.direction
                } else {
                    direction
                };
                arena.shot_group = arena.shot_group.wrapping_add(1);
                let group = arena.shot_group;
                let range = arena.duel.shot_range_for(shot);
                let angles = action.projectile_angles(shot);
                let alternative = arrow_assets.alternate_projectile(kit_art);
                let skill_arrow = alternative
                    .clone()
                    .or_else(|| effects::skill_projectile(&effects, arena.duel.class, shot));
                let visual_scale = if alternative.is_some() {
                    ranged_kit_scale(kit_art, shot)
                } else {
                    effects::projectile_visual_scale(arena.duel.class, shot)
                };
                for &angle in angles {
                    let dir = Quat::from_rotation_y(angle) * direction;
                    let rotation = Quat::from_rotation_arc(Vec3::Z, dir);
                    let entity = commands
                        .spawn((
                            Name::new(match (kit_art, arena.duel.class, shot) {
                                (crate::bow_visual::RangedVisualKit::Crossbow, _, _) => {
                                    "Actual fantasy crossbow dart Flight"
                                }
                                (crate::bow_visual::RangedVisualKit::ArcaneFocus, _, _) => {
                                    "Actual arcane focus bolt Flight"
                                }
                                (_, FighterClass::Mage, Shot::Pierce) => {
                                    "Actual lightning lance Flight"
                                }
                                (_, FighterClass::Mage, _) => "Arcane orb",
                                (_, FighterClass::Archer, Shot::Pierce) => {
                                    "Actual piercing arrow Flight"
                                }
                                (_, FighterClass::Archer, Shot::Volley) => {
                                    "Actual volley arrow Flight"
                                }
                                _ => "Flying Eirin arrow",
                            }),
                            Mesh3d(if let Some((mesh, _)) = &skill_arrow {
                                mesh.clone()
                            } else if magician {
                                magic_assets.mesh.clone()
                            } else {
                                arrow_assets.arrow_mesh.clone()
                            }),
                            MeshMaterial3d(if let Some((_, material)) = &skill_arrow {
                                material.clone()
                            } else if magician {
                                magic_assets.material.clone()
                            } else {
                                effects::rune_arrow(&effects, arena.duel.rune)
                                    .unwrap_or_else(|| arrow_assets.arrow_material.clone())
                            }),
                            Transform::from_translation(pos)
                                .with_rotation(rotation)
                                .with_scale(visual_scale),
                        ))
                        .id();
                    arena.arrows.push(Flight {
                        entity,
                        pos,
                        direction: dir,
                        remaining: range,
                        shot,
                        group,
                        linked: action.linked,
                        followup: action.shot_followup(shot),
                        reflected: false,
                        delay: 0.0,
                    });
                }
                if magician && shot == Shot::Normal {
                    effects::burst(
                        &mut commands,
                        &effects,
                        effects.mage_tip.unwrap_or(pos),
                        false,
                        true,
                    );
                }
                effects::projectile_release(
                    &mut commands,
                    &effects,
                    arena.duel.class,
                    kit_art,
                    arena.duel.q_skill,
                    action.shot_followup(shot),
                    shot,
                    pos,
                    direction,
                    angles,
                    rich_fx,
                );
                web::duel_sound(
                    if magician || kit_art == crate::bow_visual::RangedVisualKit::ArcaneFocus {
                        if shot == Shot::Pierce {
                            "magic-lance"
                        } else {
                            "magic"
                        }
                    } else {
                        match shot {
                            Shot::Normal
                                if kit_art == crate::bow_visual::RangedVisualKit::Crossbow =>
                            {
                                "arrow-pierce"
                            }
                            Shot::Normal => "arrow",
                            Shot::Pierce => "arrow-pierce",
                            Shot::Volley => "arrow-volley",
                        }
                    },
                );
                info!(
                    "{} released {:?} ({})",
                    if magician { "Mage" } else { "Eirin" },
                    shot,
                    angles.len()
                );
            }
        }
    }
    if archer {
        *bow = archer_bow(&arena.duel, target.translation);
    }
    if arena.duel.target.pose.is_cast() && previous_target_pose != arena.duel.target.pose {
        arena.cast_center = player.translation;
    }
    if arena.duel.player.pose != before_action {
        if arena.duel.player.linked {
            web::duel_sound("link");
        }
        match arena.duel.player.pose {
            Move::Light(_) => web::duel_sound(if arena.duel.class == FighterClass::Barbarian {
                "axe-slash"
            } else {
                "slash"
            }),
            Move::Dodge => web::duel_sound("dodge"),
            Move::Backstep => web::duel_sound("backstep"),
            Move::Dash => web::duel_sound(if arena.duel.class == FighterClass::Barbarian {
                "axe-dash"
            } else {
                "dash"
            }),
            Move::Heavy => web::duel_sound(match arena.duel.class {
                FighterClass::Archer if arena.duel.snare_star() => "magic",
                FighterClass::Mage => "magic",
                FighterClass::Barbarian => "axe-sweep",
                _ => "sweep",
            }),
            _ => {}
        }
    }
    if hp[0] > u16::from(arena.duel.player_hp) && !matches!(cue, Some(Cue::Block(_))) {
        web::duel_sound(
            if hp[0].saturating_sub(u16::from(arena.duel.player_hp)) >= 20 {
                "hit-player-heavy"
            } else {
                "hit-player"
            },
        );
        effects::burst(
            &mut commands,
            &effects,
            player.translation + Vec3::Y * 0.95,
            false,
            false,
        );
    }
    if let Some(kind) = impact_identity::confirmed_impact(
        hp[1].saturating_sub(arena.duel.target_hp),
        arena.duel.periodic_damage,
        cue,
        incoming,
        action,
        heavy_contact,
        dash_contact,
        arena.duel.ultimate_impacts,
    ) {
        let power = kind.power();
        let magic = arena.duel.class == FighterClass::Mage;
        let armored = arena.duel.shield
            || arena.duel.elite
            || (arena.duel.boss && !arena.duel.queen)
            || (arena.duel.mini && !arena.duel.stalker && !arena.duel.mage);
        // F already emits its authored per-pulse sound. Other hit sound
        // identity follows the confirmed projectile, not the current pose.
        if kind != impact_identity::ImpactKind::Ultimate {
            web::duel_sound(if magic {
                "spell-impact"
            } else if power || hp[1].saturating_sub(arena.duel.target_hp) >= 24 {
                if armored {
                    "heavy-impact"
                } else {
                    "hit-flesh-heavy"
                }
            } else if armored {
                "hit-target"
            } else {
                "hit-flesh"
            });
        }
        effects::target_impact(
            &mut commands,
            &effects,
            arena.duel.class,
            // Only a real existing Flight with a retained actual direction
            // may request the distinct alternate ranged impact artwork.
            if impact_direction.is_some() {
                kit_art
            } else {
                crate::bow_visual::RangedVisualKit::Bow
            },
            arena.duel.q_skill,
            impact_followup,
            kind,
            target.translation + Vec3::Y * 0.98,
            impact_direction.unwrap_or(arena.facing),
            rich_fx,
        );
    }
    if arena.duel.rune_flash {
        effects::rune_burst(
            &mut commands,
            &effects,
            target.translation + Vec3::Y * 0.98,
            arena.duel.rune,
        );
    }
    if matches!(cue, Some(Cue::Parry | Cue::ShieldBlock | Cue::Block(_))) {
        effects::burst(
            &mut commands,
            &effects,
            player.translation.lerp(target.translation, 0.45) + Vec3::Y * 1.12,
            false,
            false,
        );
    }
    let hp_after = [u16::from(arena.duel.player_hp), arena.duel.target_hp];
    let away_from_player = final_delta.normalize_or_zero();
    for index in 0..hp.len() {
        if hp_after[index] < hp[index]
            && !(index == 0 && matches!(cue, Some(Cue::Block(_))))
            && !(index == 1
                && hp[index].saturating_sub(hp_after[index])
                    <= u16::from(arena.duel.periodic_damage))
        {
            arena.flinches[index] = Some(Flinch {
                elapsed: 0.0,
                intensity: (0.40
                    + f32::from(hp[index].saturating_sub(hp_after[index]).min(40)) * 0.015)
                    .min(1.0),
                away: if index == 0 {
                    -away_from_player
                } else {
                    away_from_player
                },
            });
        }
    }
    if web::duel_telemetry_enabled() {
        let d = &arena.duel;
        let [ax, az] = d.bastion_anchor.unwrap_or([f32::NAN; 2]);
        web::duel_telemetry(
            d.combat_time,
            d.elite_phase(),
            d.player_hp,
            d.target_hp,
            player.translation.x,
            player.translation.z,
            target.translation.x,
            target.translation.z,
            d.stamina,
            &format!("{:?}", d.player.pose),
            &format!("{:?}", d.target.pose),
            &cue.map(|c| format!("{c:?}")).unwrap_or_default(),
            &incoming.map(|s| format!("{s:?}")).unwrap_or_default(),
            missed,
            reflected_shot,
            reflected_hit,
            &released_actual
                .map(|s| format!("{s:?}"))
                .unwrap_or_default(),
            d.ultimate_impacts,
            d.periodic_damage,
            ax,
            az,
            d.bastion_stuck,
            d.posture_value(),
            d.posture_broken(),
        );
    }
    if music_battle {
        if arena.duel.won || arena.duel.lost {
            web::duel_music_state(0);
        } else if arena.duel.elite_phase() != music_phase {
            web::duel_music_state(arena.duel.elite_phase());
        }
    }
    // Persist the authoritative completed frame before sending a terminal result.
    // Charge consumption, HP changes, action changes and projectile contacts are
    // synchronous durable writes. Other frames are cached for pagehide and batched.
    #[cfg(target_arch = "wasm32")]
    if arena.campaign && web::duel_checkpoint_active() {
        let force = hp != hp_after
            || ultimate_started
            || before_action != arena.duel.player.pose
            || previous_target_pose != arena.duel.target.pose
            || incoming.is_some()
            || missed
            || reflected_hit
            || reflected_shot
            || released_actual.is_some()
            || arena.duel.ultimate_impacts != 0
            || arena.duel.meteor_impacts != 0
            || arena.duel.won
            || arena.duel.lost;
        if !checkpoint::write(&arena, &player, &target, force) {
            return;
        }
    }
    let king_chain_sound = arena.duel.king_chain_sound(previous_target_pose);
    let king_chain_owns_warning = arena.duel.is_king() && arena.duel.elite_phase() == 3;
    if let Some(cue) = cue {
        match cue {
            // Phase III warnings are emitted once on pose entry below, even
            // when the frame's outcome cue is a simultaneous player hit.
            Cue::CloseWarning(1) | Cue::CleaveWarning if king_chain_owns_warning => {}
            Cue::StanceBreak | Cue::Parry | Cue::ShieldBreak => web::duel_sound("parry"),
            Cue::Block(_) | Cue::ShieldBlock => web::duel_sound("block"),
            Cue::ShieldRaise => web::duel_sound("bastion-guard"),
            Cue::CastWarning => web::duel_sound("cast-warning"),
            Cue::EchoWarning => web::duel_sound("queen-echo"),
            Cue::MeteorWarning if arena.duel.is_king() => {
                web::duel_sound(if arena.duel.elite_phase() == 2 {
                    "king-rot"
                } else {
                    "king-rifts"
                })
            }
            Cue::MeteorWarning => web::duel_sound("queen-nova"),
            Cue::EliteOpen if arena.duel.king_core => web::duel_sound("king-core"),
            Cue::AreaWindup if arena.duel.is_king() => web::duel_sound("king-root"),
            Cue::NovaWarning => web::duel_sound("queen-nova"),
            Cue::CleaveWarning => web::duel_sound("king-cleave"),
            Cue::CastInterrupted => web::duel_sound("parry"),
            Cue::AreaWindup if arena.duel.bastion_anchor.is_some() => {
                web::duel_sound("bastion-followup")
            }
            Cue::Windup | Cue::AreaWindup | Cue::CloseWarning(_) => web::duel_sound("warning"),
            Cue::Miss => web::duel_sound("miss"),
            Cue::LungeWarning => web::duel_sound("lunge-warning"),
            Cue::ElitePhase => web::duel_sound("boss-phase"),
            Cue::Win => web::duel_sound("victory"),
            Cue::Loss => web::duel_sound("defeat"),
            _ => {}
        }
        let center = match cue {
            Cue::Hurt(_)
            | Cue::Block(_)
            | Cue::Loss
            | Cue::Miss
            | Cue::Dodge
            | Cue::DodgeAvoided => player.translation,
            _ => target.translation,
        };
        arena.flash = Some((cue, center, 0.48));
        if matches!(cue, Cue::Win | Cue::Loss) && !arena.result_posted {
            // Terminal state has already been durably written above. This
            // optional presentation never changes positions, damage or rewards.
            if cue == Cue::Win
                && arena.duel.won
                && victory_reveal::eligible(
                    arena.duel.class == FighterClass::Samurai,
                    arena.duel.boss || arena.duel.mini,
                    arena.campaign,
                    arena.model_ready.iter().all(|&ready| ready),
                )
            {
                arena.victory_reveal.begin();
            } else {
                arena.result_posted = true;
                web::duel_result(
                    cue == Cue::Win,
                    arena.duel.player_hp,
                    arena.duel.ultimate_used,
                );
            }
        }
    }
    if let Some(sound) = king_chain_sound {
        web::duel_sound(sound);
    }
}

#[cfg(test)]
mod melee_heading_tests {
    use super::*;

    #[test]
    fn typed_ranged_art_stays_selected_when_idle_and_uses_actual_action_clock() {
        use crate::bow_visual::RangedVisualKit;
        let target = Vec3::Z * 4.0;
        for (weapon, expected) in [
            (Weapon::Recurve, RangedVisualKit::Bow),
            (Weapon::Crossbow, RangedVisualKit::Crossbow),
            (Weapon::ArcanePistol, RangedVisualKit::ArcaneFocus),
        ] {
            let mut duel = Duel::new(false).with_class(FighterClass::Archer);
            duel.weapon = weapon;
            assert_eq!(archer_bow(&duel, target).kit, expected);
            duel.input(Keys {
                heavy: true,
                ..Default::default()
            });
            let pose = archer_bow(&duel, target);
            assert!(pose.aiming && pose.nocked);
            assert_eq!(pose.kit, expected);
            assert_eq!(pose.tension, 0.0);
        }
        assert_ne!(
            ranged_kit_scale(RangedVisualKit::Crossbow, Shot::Pierce),
            ranged_kit_scale(RangedVisualKit::Crossbow, Shot::Volley)
        );
        assert_ne!(
            ranged_kit_scale(RangedVisualKit::ArcaneFocus, Shot::Pierce),
            ranged_kit_scale(RangedVisualKit::ArcaneFocus, Shot::Volley)
        );
    }

    #[test]
    fn nearby_committed_melee_aim_is_locked_at_each_attack_start() {
        let side_target = Vec3::new(0.0, 0.0, -2.0);
        for class in [FighterClass::Samurai, FighterClass::Barbarian] {
            for pose in [Move::Light(1), Move::Light(2), Move::Light(3), Move::Dash] {
                assert_eq!(
                    melee_attack_heading(class, pose, true, side_target),
                    Some(Vec3::NEG_Z)
                );
                assert_eq!(melee_attack_heading(class, pose, false, side_target), None);
                assert_eq!(
                    melee_attack_heading(class, pose, true, Vec3::new(0., 0., -5.)),
                    None
                );
                assert_eq!(melee_attack_heading(class, pose, true, Vec3::ZERO), None);
            }
            for pose in [Move::Idle, Move::Run, Move::Dodge, Move::Parry, Move::Heavy] {
                assert_eq!(melee_attack_heading(class, pose, true, side_target), None);
            }
        }
        for class in [FighterClass::Archer, FighterClass::Mage] {
            assert_eq!(
                melee_attack_heading(class, Move::Dash, true, side_target),
                None
            );
        }
    }

    #[test]
    fn directed_e_can_aim_farther_than_x_but_respects_intentional_movement() {
        let target = Vec3::NEG_Z * 4.9;
        let old = Vec3::Z;
        assert_eq!(
            directed_heavy_heading(Vec3::ZERO, target, old, 5.2),
            Vec3::NEG_Z
        );
        assert_eq!(directed_heavy_heading(Vec3::ZERO, target, old, 4.6), old);
        assert_eq!(directed_heavy_heading(Vec3::X, target, old, 5.2), Vec3::X);
        assert_eq!(
            directed_heavy_heading(Vec3::ZERO, Vec3::ZERO, old, 5.2),
            old
        );
    }
    #[test]
    fn queen_stops_within_melee_basic_reach_without_changing_ranged() {
        assert_eq!(encounter_approach(true, false), 1.53);
        assert!(encounter_approach(true, false) < 1.72);
        assert_eq!(encounter_approach(true, true), 1.95);
        assert_eq!(encounter_approach(false, false), 1.53);
        assert_eq!(encounter_approach(false, true), 1.53);
    }
}
