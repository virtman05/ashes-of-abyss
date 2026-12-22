mod duel;
mod stage;
mod visual;
mod web;

use bevy::{app::Animation, prelude::*};
use duel::{
    roll_distance, Armor, Cue, Duel, FighterClass, Gear, Keys, Move, Technique, Weapon,
    DODGE_MOVEMENT,
};

pub use web::is_samurai;

pub struct SamuraiPlugin;

impl Plugin for SamuraiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arena>()
            .add_systems(Startup, (stage::setup, visual::load_model))
            .add_systems(PostUpdate, visual::observe_swing.after(Animation))
            .add_systems(
                Update,
                (
                    update_duel,
                    visual::resolve_model,
                    visual::animate,
                    visual::emphasize_pose,
                    stage::update_view,
                )
                    .chain(),
            );
    }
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
}

#[derive(Resource)]
struct Arena {
    duel: Duel,
    facing: Vec3,
    direction: Vec3,
    flash: Option<(Cue, Vec3, f32)>,
    flinches: [Option<Flinch>; 2],
    result_posted: bool,
    campaign: bool,
    started: bool,
    mobile: bool,
    model_ready: [bool; 2],
    model_problem: bool,
    cast_center: Vec3,
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            duel: Duel::equipped(web::is_stalker(), Gear::from_query(&web::duel_gear()))
                .with_class(FighterClass::from_query(&web::duel_class()))
                .with_technique(Technique::from_query(&web::duel_technique()))
                .with_equipment(
                    Weapon::from_query(&web::duel_weapon()),
                    Armor::from_query(&web::duel_armor()),
                )
                .with_elite_guard(web::is_elite())
                .with_boss(web::is_boss())
                .with_shield(web::is_shield())
                .with_mage(web::is_mage())
                .with_cycle(web::duel_ng())
                .with_start_hp(&web::duel_hp()),
            facing: Vec3::NEG_Z,
            direction: Vec3::NEG_Z,
            flash: None,
            flinches: [None; 2],
            result_posted: false,
            campaign: web::is_campaign(),
            started: false,
            mobile: false,
            model_ready: [false; 2],
            model_problem: false,
            cast_center: PLAYER_START,
        }
    }
}

fn inside(pos: Vec3) -> Vec3 {
    Vec3::new(pos.x.clamp(-5.65, 5.65), 0.0, pos.z.clamp(-6.3, 5.55))
}
fn rotate(tr: &mut Transform, facing: Vec3) {
    tr.rotation = Quat::from_rotation_y(facing.x.atan2(facing.z));
}

fn update_duel(
    time: Res<Time>,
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
    let keys = Keys {
        light: mouse.just_pressed(MouseButton::Left)
            || keyboard.just_pressed(KeyCode::KeyX)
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
        arena.result_posted = false;
        arena.flash = None;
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
    if !arena.model_ready.iter().all(|&ready| ready) && !arena.model_problem {
        return;
    }
    if !web::duel_entry_ready() {
        return;
    }
    arena.started |=
        walk != Vec3::ZERO || keys.light || keys.parry || keys.dash || keys.dodge || keys.heavy;
    if !arena.started {
        return;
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
        return;
    }

    let delta = target.translation - player.translation;
    let enemy_dir = delta.normalize_or_zero();
    if arena.duel.player.free() {
        let d = if keys.dodge && arena.duel.dodge_left <= 0.0 {
            if walk == Vec3::ZERO {
                arena.facing
            } else {
                walk
            }
        } else if keys.light || keys.parry || keys.dash {
            if walk != Vec3::ZERO {
                walk
            } else if delta.length() < 4.65 && enemy_dir != Vec3::ZERO {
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
        && walk != Vec3::ZERO
    {
        arena.facing = walk;
        arena.direction = walk;
        rotate(&mut player, walk);
    }
    let before_action = arena.duel.player.pose;
    arena.duel.input(keys);

    let action = arena.duel.player;
    let step = match action.pose {
        Move::Idle | Move::Walk | Move::Run => walk * (4.65 * dt),
        Move::Dodge if action.elapsed < DODGE_MOVEMENT => {
            arena.direction * (roll_distance(action.elapsed + dt) - roll_distance(action.elapsed))
        }
        Move::Dash if action.elapsed < 0.24 => arena.direction * (10.4 * dt),
        Move::Light(_) if action.elapsed < 0.12 => arena.direction * (1.35 * dt),
        _ => Vec3::ZERO,
    };
    let next = inside(player.translation + step);
    if next.distance(target.translation) >= 0.84
        || next.distance(target.translation) > delta.length()
    {
        player.translation = next;
    }
    let back = player.translation - target.translation;
    let pursuit = back.normalize_or_zero();
    if arena.duel.target.free() {
        if pursuit != Vec3::ZERO {
            rotate(&mut target, pursuit);
        }
        if arena.duel.mage {
            let distance = back.length();
            if distance < 3.1 {
                target.translation =
                    inside(target.translation - pursuit * (1.45 * dt).min(3.1 - distance));
                arena.duel.target.pose = Move::Walk;
            } else if distance > 5.2 {
                target.translation =
                    inside(target.translation + pursuit * (1.65 * dt).min(distance - 5.2));
                arena.duel.target.pose = Move::Walk;
            } else {
                arena.duel.target.pose = Move::Idle;
            }
        } else if back.length() > 1.53 {
            target.translation =
                inside(target.translation + pursuit * (1.8 * dt).min(back.length() - 1.53));
            arena.duel.target.pose = Move::Walk;
        } else {
            arena.duel.target.pose = Move::Idle;
        }
    }
    if arena.duel.stalker || arena.duel.elite {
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
            let advance = 5.65 * dt.min(duel::LUNGE_CONTACT - enemy.elapsed);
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
    let hp = [arena.duel.player_hp, arena.duel.target_hp];
    arena.duel.target_bearing = (target.rotation * Vec3::Z).dot(-final_delta.normalize_or_zero());
    let was_casting = arena.duel.target.pose == Move::Cast;
    arena.duel.hazard_distance = player.translation.distance(arena.cast_center);
    let cue = arena.duel.tick(dt, final_delta.length(), facing);
    if !was_casting && arena.duel.target.pose == Move::Cast {
        arena.cast_center = player.translation;
    }
    if arena.duel.player.pose != before_action {
        match arena.duel.player.pose {
            Move::Light(_) => web::duel_sound("slash"),
            Move::Dodge => web::duel_sound("dodge"),
            Move::Dash => web::duel_sound("dash"),
            Move::Heavy => web::duel_sound("sweep"),
            _ => {}
        }
    }
    if hp[0] > arena.duel.player_hp && !matches!(cue, Some(Cue::Block(_))) {
        web::duel_sound("hit-player");
    }
    if hp[1] > arena.duel.target_hp {
        web::duel_sound("hit-target");
    }
    let hp_after = [arena.duel.player_hp, arena.duel.target_hp];
    let away_from_player = final_delta.normalize_or_zero();
    for index in 0..hp.len() {
        if hp_after[index] < hp[index] && !(index == 0 && matches!(cue, Some(Cue::Block(_)))) {
            arena.flinches[index] = Some(Flinch {
                elapsed: 0.0,
                away: if index == 0 {
                    -away_from_player
                } else {
                    away_from_player
                },
            });
        }
    }
    if let Some(cue) = cue {
        match cue {
            Cue::Parry | Cue::Block(_) | Cue::ShieldBlock | Cue::ShieldBreak => {
                web::duel_sound("parry")
            }
            Cue::ShieldRaise | Cue::CastWarning => web::duel_sound("warning"),
            Cue::CastInterrupted => web::duel_sound("parry"),
            Cue::Windup | Cue::AreaWindup | Cue::CloseWarning(_) => web::duel_sound("warning"),
            Cue::LungeWarning | Cue::ElitePhase => web::duel_sound("lunge-warning"),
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
            arena.result_posted = true;
            web::duel_result(cue == Cue::Win, arena.duel.player_hp);
        }
    }
}
