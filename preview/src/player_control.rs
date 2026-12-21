use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    input::{
        mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    window::PrimaryWindow,
};
use std::f32::consts::{PI, TAU};

use crate::{
    archery::Stamina,
    character::{CharacterClass, Locomotion, PlayerCharacter},
    level::LevelGeometry,
};

const PLAYER_RADIUS: f32 = 0.30;
// Bound hitch recovery without slowing locomotion on ordinary 10–20 FPS frames.
const MAX_MOVEMENT_DT: f32 = 0.10;
const CAMERA_RADIUS: f32 = 0.18;
const DEFAULT_DISTANCE: f32 = 3.62;
const DEFAULT_PITCH: f32 = 0.17;
const NORMAL_FOV_DEGREES: f32 = 58.0;
const AIM_FOV_DEGREES: f32 = 48.0;

pub struct PlayerControlPlugin;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, SystemSet)]
pub enum PlayerControlSet {
    Input,
    Movement,
    Camera,
}

/// Per-frame intent; an interruption always takes precedence over release.
#[derive(Resource, Debug, Default)]
pub struct ArcheryInput {
    pub active: bool,
    pub aiming: bool,
    pub draw_held: bool,
    pub draw_pressed: bool,
    pub draw_released: bool,
    pub cancel: bool,
}

#[derive(Resource)]
pub struct CameraTuning {
    pub mouse_radians_per_px: f32,
    pub touch_radians_per_px: f32,
    pub aim_sensitivity_factor: f32,
}

impl Default for CameraTuning {
    fn default() -> Self {
        Self {
            mouse_radians_per_px: 0.003,
            touch_radians_per_px: 0.005,
            aim_sensitivity_factor: 0.73,
        }
    }
}

impl Plugin for PlayerControlPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PortalBounds>()
            .init_resource::<Controls>()
            .init_resource::<RollState>()
            .init_resource::<ArcheryInput>()
            .init_resource::<CameraTuning>()
            .init_resource::<Orbit>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    read_input.in_set(PlayerControlSet::Input),
                    move_player.in_set(PlayerControlSet::Movement),
                    follow_camera.in_set(PlayerControlSet::Camera),
                )
                    .chain(),
            );
        #[cfg(target_arch = "wasm32")]
        if review_tools::review_enabled() {
            app.add_systems(
                Update,
                apply_review_view
                    .after(PlayerControlSet::Movement)
                    .before(PlayerControlSet::Camera),
            );
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod review_tools {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(inline_js = r#"
    let frame = "";
    export function review_enabled() {
        if (!new URLSearchParams(location.search).has('review')) return false;
        window.ashesReviewView = (x,z,yaw,pitch,zoom,face) => { frame = [x,z,yaw,pitch,zoom,face].join(','); };
        return true;
    }
    export function take_review_view() {
        const last = frame; frame = ""; return last;
    }
    "#)]
    extern "C" {
        pub fn review_enabled() -> bool;
        pub fn take_review_view() -> String;
    }
}

#[cfg(target_arch = "wasm32")]
fn apply_review_view(
    mut orbit: ResMut<Orbit>,
    geom: Res<crate::level::LevelGeometry>,
    mut player: Query<&mut Transform, With<crate::character::PlayerCharacter>>,
) {
    if geom.portal {
        return;
    }
    let pending = review_tools::take_review_view();
    if pending.is_empty() {
        return;
    }
    let parsed = pending
        .split(',')
        .map(str::parse::<f32>)
        .collect::<Result<Vec<_>, _>>();
    let Ok(values) = parsed else {
        return;
    };
    let [x, z, yaw, pitch, zoom, face] = values.as_slice() else {
        return;
    };
    if !values.iter().all(|v| v.is_finite()) {
        return;
    }
    let Ok(mut transform) = player.get_single_mut() else {
        return;
    };
    let at = Vec2::new(*x, *z).clamp(-geom.half_size + Vec2::ONE, geom.half_size - Vec2::ONE);
    transform.translation = Vec3::new(at.x, geom.ground(at), at.y);
    transform.rotation = Quat::from_rotation_y(*face);
    orbit.yaw = *yaw;
    orbit.target_yaw = *yaw;
    orbit.pitch = pitch.clamp(-0.41, 1.02);
    orbit.target_pitch = orbit.pitch;
    orbit.zoom = zoom.clamp(2.4, 7.5);
    orbit.distance = orbit.zoom;
    orbit.focus = None;
}

#[derive(Component)]
pub struct FollowCamera;

#[derive(Resource)]
struct Controls {
    movement: Vec2,
    roll_pressed: bool,
    desktop_drawing: bool,
    move_finger: Option<(u64, Vec2, Vec2)>,
    look_finger: Option<(u64, Vec2)>,
    #[cfg(not(target_arch = "wasm32"))]
    native_active: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            movement: Vec2::ZERO,
            roll_pressed: false,
            desktop_drawing: false,
            move_finger: None,
            look_finger: None,
            #[cfg(not(target_arch = "wasm32"))]
            native_active: false,
        }
    }
}

#[derive(Resource)]
struct Orbit {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    target_yaw: f32,
    target_pitch: f32,
    shoulder: f32,
    shoulder_target: f32,
    aim_blend: f32,
    focus: Option<Vec3>,
    distance: f32,
}

impl Default for Orbit {
    fn default() -> Self {
        Self {
            yaw: PI,
            pitch: DEFAULT_PITCH,
            zoom: DEFAULT_DISTANCE,
            target_yaw: PI,
            target_pitch: DEFAULT_PITCH,
            shoulder: 1.0,
            shoulder_target: 1.0,
            aim_blend: 0.0,
            focus: None,
            distance: DEFAULT_DISTANCE,
        }
    }
}

impl Orbit {
    fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos())
    }

    fn right(&self) -> Vec3 {
        let f = self.forward();
        Vec3::new(-f.z, 0.0, f.x)
    }
}

#[derive(Clone, Copy)]
struct Pillar {
    center: Vec2,
    height: f32,
}

#[derive(Resource)]
pub struct PortalBounds {
    pillars: Vec<Pillar>,
}

impl Default for PortalBounds {
    fn default() -> Self {
        let pillars = (0..16)
            .filter_map(|i| {
                let angle = i as f32 * TAU / 16.0;
                let center = Vec2::new(angle.cos(), angle.sin()) * 9.0;
                (!(center.y > 6.0 && center.x.abs() < 4.0)).then_some(Pillar {
                    center,
                    height: 5.0 * (0.75 + (i % 4) as f32 * 0.1) + 0.125,
                })
            })
            .collect();
        Self { pillars }
    }
}

impl PortalBounds {
    fn floor(position: Vec2) -> f32 {
        if position.distance_squared(Vec2::new(0.0, -1.5)) <= 2.8_f32.powi(2) {
            0.65
        } else if position.length_squared() <= 64.0 {
            0.25
        } else {
            -0.25
        }
    }

    fn passable(&self, position: Vec2) -> bool {
        position.length_squared() <= 12.0_f32.powi(2)
            && self
                .pillars
                .iter()
                .all(|p| position.distance_squared(p.center) >= (0.65 + PLAYER_RADIUS).powi(2))
    }

    fn slide(&self, start: Vec2, delta: Vec2) -> Vec2 {
        let steps = (delta.length() / 0.10).ceil().max(1.0) as u32;
        let step = delta / steps as f32;
        let mut p = start;
        for _ in 0..steps {
            let full = p + step;
            if self.passable(full) {
                p = full;
                continue;
            }
            let x = p + Vec2::new(step.x, 0.0);
            if self.passable(x) {
                p = x;
            }
            let y = p + Vec2::new(0.0, step.y);
            if self.passable(y) {
                p = y;
            }
        }
        p
    }

    fn visible_distance(&self, focus: Vec3, ray: Vec3, distance: f32) -> f32 {
        let mut clear = distance;
        for p in &self.pillars {
            // Conservative collision around column, pedestal and capital.
            if let Some(t) = ray_cylinder(
                focus,
                ray,
                p.center,
                0.65 + CAMERA_RADIUS,
                -0.25 - CAMERA_RADIUS,
                p.height + CAMERA_RADIUS,
            ) {
                clear = clear.min((t - 0.04).max(0.0));
            }
        }
        // Floor/pedestal edges are low; sample the short sweep conservatively.
        let mut t = 0.10;
        while t <= clear + 0.10 {
            let point = focus + ray * t.min(clear);
            if point.y < Self::floor(Vec2::new(point.x, point.z)) + CAMERA_RADIUS {
                return (t - 0.12).max(0.0).min(clear);
            }
            t += 0.10;
        }
        clear
    }
}

fn ray_cylinder(
    origin: Vec3,
    dir: Vec3,
    center: Vec2,
    radius: f32,
    bottom: f32,
    top: f32,
) -> Option<f32> {
    let o = Vec2::new(origin.x, origin.z) - center;
    let d = Vec2::new(dir.x, dir.z);
    let a = d.length_squared();
    let c = o.length_squared() - radius * radius;
    let (near, far) = if a > 1e-6 {
        let b = o.dot(d);
        let discriminant = b * b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        ((-b - root) / a, (-b + root) / a)
    } else if c <= 0.0 {
        (f32::NEG_INFINITY, f32::INFINITY)
    } else {
        return None;
    };
    let (low, high) = if dir.y.abs() > 1e-6 {
        let b = (bottom - origin.y) / dir.y;
        let t = (top - origin.y) / dir.y;
        (b.min(t), b.max(t))
    } else if (bottom..=top).contains(&origin.y) {
        (f32::NEG_INFINITY, f32::INFINITY)
    } else {
        return None;
    };
    let enter = near.max(low).max(0.0);
    (enter <= far.min(high)).then_some(enter)
}

fn spawn_camera(mut commands: Commands) {
    #[cfg(target_arch = "wasm32")]
    web::install_controls();

    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: NORMAL_FOV_DEGREES.to_radians(),
            near: 0.08,
            ..default()
        }),
        Transform::from_xyz(0.52, 2.19, 7.77).looking_at(Vec3::new(0.20, 1.62, 4.2), Vec3::Y),
        FollowCamera,
    ));
}
fn read_input(
    time: Res<Time>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut touch: EventReader<TouchInput>,
    mut input: ResMut<Controls>,
    mut archery: ResMut<ArcheryInput>,
    mut orbit: ResMut<Orbit>,
    tuning: Res<CameraTuning>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    let mouse_delta: Vec2 = motion.read().map(|event| event.delta).sum();
    #[cfg(target_arch = "wasm32")]
    let mouse_delta = {
        motion.clear();
        Vec2::new(web::take_mouse_x(), web::take_mouse_y())
    };
    let scroll: f32 = wheel
        .read()
        .map(|event| {
            let scale = if event.unit == MouseScrollUnit::Pixel {
                0.007
            } else {
                0.28
            };
            event.y * scale
        })
        .sum();
    #[allow(unused_mut)] // Native capture writes cursor options; browser bridge owns WASM capture.
    let Ok(mut window) = window.get_single_mut() else {
        return;
    };
    let old_active = archery.active;
    let (active, touch_mode, look_enabled) = {
        #[cfg(target_arch = "wasm32")]
        {
            match web::input_mode() {
                1 => (true, false, true),
                2 => (true, false, web::dragging()),
                3 if window.width() >= window.height() => (true, true, true),
                _ => (false, false, false),
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use bevy::window::CursorGrabMode;
            if keys.just_pressed(KeyCode::Escape) || !window.focused {
                input.native_active = false;
            } else if buttons.just_pressed(MouseButton::Left) {
                input.native_active = true;
            }
            window.cursor_options.visible = !input.native_active;
            window.cursor_options.grab_mode = if input.native_active {
                CursorGrabMode::Locked
            } else {
                CursorGrabMode::None
            };
            (input.native_active, false, input.native_active)
        }
    };
    let mut look = Vec2::ZERO;
    if !touch_mode {
        input.move_finger = None;
        input.look_finger = None;
    }
    for event in touch.read() {
        if !touch_mode {
            continue;
        }
        match event.phase {
            TouchPhase::Started => {
                if event.position.x < 0.5 * window.width() {
                    if input.move_finger.is_none() {
                        input.move_finger = Some((event.id, event.position, event.position));
                    }
                } else if input.look_finger.is_none() {
                    input.look_finger = Some((event.id, event.position));
                }
            }
            TouchPhase::Moved => {
                if let Some((id, _, current)) = input.move_finger.as_mut() {
                    if *id == event.id {
                        *current = event.position;
                    }
                }
                if let Some((id, last)) = input.look_finger.as_mut() {
                    if *id == event.id {
                        look += event.position - *last;
                        *last = event.position;
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if input.move_finger.is_some_and(|(id, _, _)| id == event.id) {
                    input.move_finger = None;
                }
                if input.look_finger.is_some_and(|(id, _)| id == event.id) {
                    input.look_finger = None;
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let (bow, bow_look) = (0, Vec2::ZERO);
    #[cfg(target_arch = "wasm32")]
    let (bow, bow_look) = (
        web::take_bow_state(),
        Vec2::new(web::take_bow_x(), web::take_bow_y()),
    );
    let was_desktop_drawing = input.desktop_drawing;
    *archery = ArcheryInput {
        active,
        ..default()
    };
    if active && touch_mode {
        archery.draw_held = bow & 1 != 0;
        archery.draw_pressed = bow & 2 != 0;
        archery.draw_released = bow & 4 != 0;
        archery.cancel = bow & 8 != 0;
        archery.aiming = archery.draw_held || archery.draw_pressed || archery.draw_released;
        if archery.aiming || archery.cancel {
            look = bow_look;
        }
        input.desktop_drawing = false;
    } else {
        archery.aiming = active && buttons.pressed(MouseButton::Right);
        archery.cancel = (old_active && !active)
            || (was_desktop_drawing && !archery.aiming)
            || keys.just_pressed(KeyCode::KeyR)
            || keys.just_pressed(KeyCode::Escape);
        // The acquiring click is never an attack, even if RMB was already held.
        archery.draw_pressed = old_active
            && archery.aiming
            && buttons.just_pressed(MouseButton::Left)
            && !archery.cancel;
        archery.draw_released = was_desktop_drawing
            && archery.aiming
            && buttons.just_released(MouseButton::Left)
            && !archery.cancel;
        input.desktop_drawing = archery.aiming
            && !archery.cancel
            && (was_desktop_drawing || archery.draw_pressed)
            && buttons.pressed(MouseButton::Left);
        archery.draw_held = input.desktop_drawing;
    }
    if archery.cancel {
        archery.draw_pressed = false;
        archery.draw_released = false;
        archery.draw_held = false;
    }
    let keyboard = Vec2::new(
        (keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32) as f32,
        (keys.pressed(KeyCode::KeyW) as i32 - keys.pressed(KeyCode::KeyS) as i32) as f32,
    );
    let joystick = input
        .move_finger
        .map(|(_, origin, current)| {
            let delta = (current - origin) / 54.0;
            let strength = ((delta.length() - 0.13) / 0.87).clamp(0.0, 1.0);
            Vec2::new(delta.x, -delta.y).normalize_or_zero() * strength
        })
        .unwrap_or_default();
    input.movement = if !active {
        Vec2::ZERO
    } else if touch_mode {
        joystick
    } else {
        keyboard.clamp_length_max(1.0)
    };
    #[cfg(target_arch = "wasm32")]
    let touch_roll = web::take_roll_press();
    #[cfg(not(target_arch = "wasm32"))]
    let touch_roll = false;
    input.roll_pressed = active
        && if touch_mode {
            touch_roll
        } else {
            keys.just_pressed(KeyCode::Space)
        };
    if active && look_enabled {
        if !touch_mode {
            look = mouse_delta;
        }
        let base = if touch_mode {
            tuning.touch_radians_per_px
        } else {
            tuning.mouse_radians_per_px
        };
        let sensitivity = base
            * if archery.aiming {
                tuning.aim_sensitivity_factor
            } else {
                1.0
            };
        orbit.target_yaw = (orbit.target_yaw - look.x * sensitivity).rem_euclid(TAU);
        orbit.target_pitch = (orbit.target_pitch + look.y * sensitivity).clamp(-0.41, 1.02);
        if !touch_mode && !archery.aiming {
            orbit.zoom = (orbit.zoom - scroll).clamp(3.20, 3.95);
        }
    }
    if active && keys.just_pressed(KeyCode::KeyV) {
        orbit.shoulder_target = -orbit.shoulder_target;
    }
    let easing = smooth(
        if archery.aiming { 34.0 } else { 26.0 },
        time.delta_secs().min(0.05),
    );
    orbit.yaw = (orbit.yaw + angle_delta(orbit.yaw, orbit.target_yaw) * easing).rem_euclid(TAU);
    orbit.pitch += (orbit.target_pitch - orbit.pitch) * easing;

    #[cfg(target_arch = "wasm32")]
    if let Some((_, origin, current)) = input.move_finger {
        let delta = (current - origin).clamp_length_max(44.0);
        web::show_stick(true, origin.x, origin.y, delta.x, delta.y);
    } else {
        web::show_stick(false, 0.0, 0.0, 0.0, 0.0);
    }
}

const ROLL_DURATION: f32 = 0.48;
const ROLL_DISTANCE: f32 = 3.20;
const ROLL_RECOVERY: f32 = 0.18;

#[derive(Resource, Default)]
pub(crate) struct RollState {
    elapsed: Option<f32>,
    direction: Vec2,
    recovery: f32,
}

impl RollState {
    pub(crate) fn progress(&self) -> f32 {
        self.elapsed.unwrap_or(0.0) / ROLL_DURATION
    }
}

// Keep the displacement stable at different frame rates, with a quick start
// and a small slowdown before returning to the run.
fn roll_path(t: f32) -> f32 {
    t * (1.32 - 0.32 * t) * ROLL_DISTANCE
}

fn move_player(
    time: Res<Time>,
    portal: Res<PortalBounds>,
    level: Res<LevelGeometry>,
    mut input: ResMut<Controls>,
    mut archery: ResMut<ArcheryInput>,
    orbit: Res<Orbit>,
    mut stamina: ResMut<Stamina>,
    mut roll: ResMut<RollState>,
    mut player: Query<(&mut Transform, &mut Locomotion, &CharacterClass), With<PlayerCharacter>>,
) {
    let Ok((mut transform, mut animation, class)) = player.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(MAX_MOVEMENT_DT);
    let intent = orbit.forward() * input.movement.y + orbit.right() * input.movement.x;
    let start = transform.translation.xz();
    let slide = |delta| {
        if level.portal {
            portal.slide(start, delta)
        } else {
            level.slide(start, delta, PLAYER_RADIUS)
        }
    };
    let ground = |point| {
        if level.portal {
            PortalBounds::floor(point)
        } else {
            level.ground(point)
        }
    };

    if !archery.active {
        *animation = Locomotion::Idle;
        *roll = RollState::default();
        return;
    }
    if roll.elapsed == Some(ROLL_DURATION) {
        roll.elapsed = None;
        roll.recovery = ROLL_RECOVERY;
    }
    roll.recovery = (roll.recovery - dt).max(0.0);

    if input.roll_pressed && roll.elapsed.is_none() && roll.recovery == 0.0 {
        if stamina.spend_roll() {
            let heading = if intent.length_squared() > 0.005 {
                intent
            } else {
                transform.rotation * Vec3::Z
            };
            roll.elapsed = Some(0.0);
            roll.direction = heading.xz().normalize_or_zero();
            transform.rotation = Quat::from_rotation_y(heading.x.atan2(heading.z));
            #[cfg(target_arch = "wasm32")]
            web::cancel_touch_bow();
            debug!("Roll accepted, stamina: {:.0}", stamina.value);
        } else {
            debug!("Roll rejected: insufficient stamina");
        }
    }

    if let Some(previous) = roll.elapsed {
        let next = (previous + dt).min(ROLL_DURATION);
        roll.elapsed = Some(next);
        let distance = roll_path(next / ROLL_DURATION) - roll_path(previous / ROLL_DURATION);
        let end = slide(roll.direction * distance);
        transform.translation = Vec3::new(end.x, ground(end), end.y);
        *animation = Locomotion::Dodge;
        *archery = ArcheryInput {
            active: true,
            cancel: true,
            ..default()
        };
        input.desktop_drawing = false;
        return;
    }

    let speed = if archery.aiming {
        class.aim_speed
    } else {
        class.run_speed
    };
    let end = slide(intent.xz() * speed * dt);
    transform.translation = Vec3::new(end.x, ground(end), end.y);
    *animation = if dt <= 1e-6 || start.distance(end) / dt < 0.12 {
        Locomotion::Idle
    } else if archery.aiming {
        Locomotion::Walk
    } else {
        Locomotion::Run
    };

    if archery.aiming || intent.length_squared() > 0.005 {
        let direction = if archery.aiming {
            orbit.forward()
        } else {
            intent
        };
        let facing = Quat::from_rotation_y(direction.x.atan2(direction.z));
        transform.rotation = transform
            .rotation
            .slerp(facing, smooth(if archery.aiming { 18.0 } else { 26.0 }, dt));
    }
}

fn smooth(rate: f32, delta: f32) -> f32 {
    1.0 - (-rate * delta).exp()
}

fn angle_delta(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

fn follow_camera(
    time: Res<Time>,
    portal: Res<PortalBounds>,
    level: Res<LevelGeometry>,
    archery: Res<ArcheryInput>,
    mut orbit: ResMut<Orbit>,
    player: Query<&Transform, (With<PlayerCharacter>, Without<FollowCamera>)>,
    mut camera: Query<
        (&mut Transform, &mut Projection),
        (With<FollowCamera>, Without<PlayerCharacter>),
    >,
) {
    let (Ok(player), Ok((mut camera, mut projection))) =
        (player.get_single(), camera.get_single_mut())
    else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let blend = smooth(12.0, dt);
    let aim = if archery.aiming { 1.0 } else { 0.0 };
    orbit.aim_blend += (aim - orbit.aim_blend) * blend;
    orbit.shoulder += (orbit.shoulder_target - orbit.shoulder) * blend;
    let b = orbit.aim_blend;
    let target = player.translation + Vec3::Y * (1.34 + 0.27 * b);
    let desired_focus = orbit
        .focus
        .map(|f| f.lerp(target, smooth(15.0, dt)))
        .unwrap_or(target);
    let visible_distance = |point, ray, distance| {
        if level.portal {
            portal.visible_distance(point, ray, distance)
        } else {
            level.visible_distance(point, ray, distance, CAMERA_RADIUS)
        }
    };
    let lag = desired_focus - target;
    let focus = if lag.length_squared() > 0.0001 {
        let ray = lag.normalize();
        target + ray * visible_distance(target, ray, lag.length())
    } else {
        target
    };
    orbit.focus = Some(focus);
    let backward = -orbit.forward() * orbit.pitch.cos() + Vec3::Y * orbit.pitch.sin();
    let side = orbit.right() * orbit.shoulder;
    let offset = backward * (orbit.zoom + (2.03 - orbit.zoom) * b) + side * (0.52 + 0.16 * b);
    let wanted = offset.length();
    let ray = offset / wanted;
    // Snap inward to keep walls out of the line of sight; only ease outward.
    orbit.distance = visible_distance(focus, ray, wanted)
        .min(orbit.distance + (wanted - orbit.distance) * smooth(10.0, dt));
    camera.translation = focus + ray * orbit.distance.max(0.045);
    // Raise the lateral sight line in aim mode rather than staring at the
    // heroine. The projectile system uses the resulting center camera ray.
    let look_at = focus + side * (0.20 + 0.51 * b) + Vec3::Y * (0.03 + 0.03 * b);
    camera.look_at(look_at, Vec3::Y);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = (NORMAL_FOV_DEGREES + (AIM_FOV_DEGREES - NORMAL_FOV_DEGREES) * b).to_radians();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pillar_blocks_player_and_camera() {
        let world = PortalBounds::default();
        let p = world.slide(Vec2::new(8.0, 0.0), Vec2::new(2.0, 0.0));
        assert!(p.x <= 8.051 && p.x >= 8.0);
        assert!(world.visible_distance(Vec3::new(6.0, 1.55, 0.0), Vec3::X, 5.0) < 2.2);
        assert!(
            (world.visible_distance(Vec3::new(6.0, 7.0, 0.0), Vec3::X, 5.0) - 5.0).abs() < 0.01
        );
    }
    #[test]
    fn diagonal_and_terrain_are_bounded() {
        assert!((angle_delta(TAU - 0.02, 0.02) - 0.04).abs() < 0.001);
        let orbit = Orbit::default();
        let axes = Vec2::ONE.clamp_length_max(1.0);
        assert!(((orbit.forward() * axes.y + orbit.right() * axes.x).length() - 1.0).abs() < 0.001);
        assert_eq!(PortalBounds::floor(Vec2::ZERO), 0.65);
        assert_eq!(PortalBounds::floor(Vec2::new(0.0, 5.0)), 0.25);
        assert_eq!(PortalBounds::floor(Vec2::new(0.0, 9.0)), -0.25);
    }
}
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
let hint;
let stick;
let dot;
let touched = false;
let drag = false;
let fallback = false;
let pending = false;
let canvas = null;
let mouseX = 0;
let mouseY = 0;
let lockStartedAt = Infinity;

let bowButton, cancelButton, rollButton;
let rollPressed = false;
let bowFinger = null;
let bowEdge = 0;
let bowX = 0;
let bowY = 0;
let bowLastX = 0;
let bowLastY = 0;
let bowOutside = false;
let mobilePreferred = false;

function cancel_bow() {
    if (bowFinger !== null || (bowEdge & 6)) bowEdge = 8;
    bowFinger = null;
    bowX = bowY = 0;
    bowOutside = false;
    paint_bow();
}

function paint_bow() {
    if (!bowButton) return;
    const mobile = touched || (mobilePreferred && !fallback && !document.pointerLockElement);
    const landscape = window.innerWidth >= window.innerHeight;
    bowButton.hidden = !mobile || !landscape;
    cancelButton.hidden = bowButton.hidden || bowFinger === null;
    rollButton.hidden = !mobile || !landscape;
    bowButton.setAttribute('aria-pressed', bowFinger !== null ? 'true' : 'false');
    bowButton.style.background = bowFinger === null ? '#1b202bd6' : '#574532e8';
    cancelButton.style.background = bowOutside ? '#7a312be8' : '#211c24d9';
}

function create_bow() {
    bowButton = document.createElement('button');
    bowButton.type = 'button';
    bowButton.tabIndex = -1;
    bowButton.setAttribute('aria-label', 'Удерживайте для натяжения лука');
    bowButton.textContent = 'Лук';
    bowButton.style.cssText = 'position:fixed;z-index:6;touch-action:none;user-select:none;right:calc(max(0px,env(safe-area-inset-right)) + 20px);bottom:calc(max(0px,env(safe-area-inset-bottom)) + 23px);width:64px;height:64px;border:1px solid #e6cca088;border-radius:50%;color:#fff7e2;font:600 14px system-ui;padding:0;box-shadow:0 3px 12px #0008';
    cancelButton = document.createElement('button');
    cancelButton.type = 'button';
    cancelButton.tabIndex = -1;
    cancelButton.setAttribute('aria-label', 'Отменить натяжение лука');
    cancelButton.textContent = '×';
    cancelButton.style.cssText = 'position:fixed;z-index:6;touch-action:none;user-select:none;right:calc(max(0px,env(safe-area-inset-right)) + 98px);bottom:calc(max(0px,env(safe-area-inset-bottom)) + 32px);width:46px;height:46px;border:1px solid #e0b4a1a0;border-radius:50%;color:#ffe8dd;font:24px system-ui;padding:0';
    rollButton = document.createElement('button');
    rollButton.type = 'button';
    rollButton.tabIndex = -1;
    rollButton.textContent = 'Кувырок';
    rollButton.style.cssText = 'position:fixed;z-index:6;touch-action:none;user-select:none;right:calc(max(0px,env(safe-area-inset-right)) + 20px);bottom:calc(max(0px,env(safe-area-inset-bottom)) + 98px);width:64px;height:53px;border:1px solid #e6cca088;border-radius:20px;background:#1b202bd6;color:#fff7e2;font:600 12px system-ui;padding:0';
    rollButton.addEventListener('pointerdown', event => {
        if (event.pointerType !== 'touch' || document.hidden) return;
        event.preventDefault();
        event.stopPropagation();
        canvas ||= document.querySelector('canvas');
        if (!canvas) return;
        touched = true;
        rollPressed = true;
        label();
    });
    document.body.append(bowButton, cancelButton, rollButton);
    bowButton.addEventListener('pointerdown', event => {
        if (event.pointerType !== 'touch' || bowFinger !== null || document.hidden) return;
        event.preventDefault();
        event.stopPropagation();
        // On the first touch the button may be pressed before the canvas.
        canvas ||= document.querySelector('canvas');
        if (!canvas) return;
        touched = true;
        bowFinger = event.pointerId;
        bowLastX = event.clientX;
        bowLastY = event.clientY;
        bowEdge = 2;
        bowOutside = false;
        try { bowButton.setPointerCapture(event.pointerId); } catch {}
        label();
    });
    cancelButton.addEventListener('pointerdown', event => {
        if (event.pointerType !== 'touch') return;
        event.preventDefault();
        event.stopPropagation();
        cancel_bow();
    });
    document.addEventListener('pointermove', event => {
        if (event.pointerId !== bowFinger) return;
        bowX += event.clientX - bowLastX;
        bowY += event.clientY - bowLastY;
        bowLastX = event.clientX;
        bowLastY = event.clientY;
        bowOutside = contains(cancelButton.getBoundingClientRect(), event);
        paint_bow();
    }, true);
    document.addEventListener('pointerup', event => {
        if (event.pointerId !== bowFinger) return;
        const canceled = contains(cancelButton.getBoundingClientRect(), event) ||
            !contains(canvas.getBoundingClientRect(), event);
        if (canceled) { cancel_bow(); return; }
        bowFinger = null;
        bowEdge |= 4;
        bowOutside = false;
        paint_bow();
    }, true);
    document.addEventListener('pointercancel', event => {
        if (event.pointerId === bowFinger) cancel_bow();
    }, true);
    bowButton.addEventListener('lostpointercapture', event => {
        if (event.pointerId === bowFinger) cancel_bow();
    });
}

function contains(rect, event) {
    return event.clientX >= rect.left && event.clientX <= rect.right &&
        event.clientY >= rect.top && event.clientY <= rect.bottom;
}

export function take_bow_state() {
    const n = (bowFinger !== null ? 1 : 0) | bowEdge;
    bowEdge = 0;
    return n;
}
export function take_bow_x() { const n = bowX; bowX = 0; return n; }
export function take_bow_y() { const n = bowY; bowY = 0; return n; }

function reset_motion() {
    mouseX = 0;
    mouseY = 0;
}

function label() {
    if (!hint) return;
    paint_bow();
    if (touched || (mobilePreferred && !fallback && !document.pointerLockElement)) {
        const portrait = window.innerHeight > window.innerWidth;
        hint.hidden = !portrait;
        hint.textContent = portrait ? 'Поверните экран горизонтально' : '';
    } else {
        hint.hidden = !!document.pointerLockElement;
        hint.textContent = fallback
            ? 'Захват курсора недоступен. WASD: бег · Пробел: кувырок · потяните мышью для обзора · Esc: пауза'
            : 'Пауза · кликните по сцене · WASD: бег · Пробел: кувырок · Esc: пауза';
    }
}

export function install_controls() {
    if (hint) return;
    hint = document.createElement('div');
    hint.setAttribute('role', 'status');
    hint.style.cssText = 'position:fixed;z-index:5;pointer-events:none;left:50%;transform:translateX(-50%);bottom:max(16px,env(safe-area-inset-bottom));width:max-content;max-width:85vw;padding:9px 13px;border:1px solid #7d7867;border-radius:12px;background:#141720e8;color:#f6ead1;font:14px system-ui;text-align:center';
    stick = document.createElement('div');
    stick.hidden = true;
    stick.style.cssText = 'position:fixed;z-index:5;pointer-events:none;width:84px;height:84px;border-radius:50%;border:1px solid #f6ead189;background:#161c28a1;transform:translate(-50%,-50%)';
    dot = document.createElement('div');
    dot.style.cssText = 'position:absolute;left:50%;top:50%;width:32px;height:32px;border-radius:50%;background:#dfc899bc;transform:translate(-50%,-50%)';
    stick.append(dot);
    document.body.append(hint, stick);
    mobilePreferred = window.matchMedia('(hover: none) and (pointer: coarse)').matches;
    create_bow();
    label();
    const denied = () => {
        if (!pending) return;
        pending = false;
        fallback = true;
        label();
    };
    document.addEventListener('pointerdown', event => {
        if (!(event.target instanceof HTMLCanvasElement)) return;
        canvas = event.target;
        if (event.pointerType === 'touch') {
            touched = true;
            drag = false;
            fallback = false;
            if (document.pointerLockElement) document.exitPointerLock();
            label();
            return;
        }
        if (event.pointerType !== 'mouse') return;
        if (event.button === 2 && fallback) { drag = true; return; }
        if (event.button !== 0) return;
        touched = false;
        mobilePreferred = false;
        drag = true;
        if (document.pointerLockElement || pending) { label(); return; }
        pending = true;
        if (typeof canvas.requestPointerLock !== 'function') { denied(); return; }
        try {
            const result = canvas.requestPointerLock();
            if (result && typeof result.catch === 'function') result.catch(denied);
        } catch { denied(); }
    }, true);
    document.addEventListener('pointermove', event => {
        if (event.pointerType !== 'mouse' || !canvas) return;
        if (document.pointerLockElement === canvas) {
            // Lock can deliver absolute travel and an opposite recenter warp in
            // separate events. Never feed either to the game during acquisition.
            const sinceLock = event.timeStamp - lockStartedAt;
            if (sinceLock < 0 || !Number.isFinite(sinceLock)) return;
            if (sinceLock < 75 && Math.hypot(event.movementX, event.movementY) > 110) return;
        } else if (!(fallback && drag)) {
            return;
        }
        mouseX += event.movementX;
        mouseY += event.movementY;
    }, true);
    document.addEventListener('pointerlockchange', event => {
        reset_motion();
        lockStartedAt = canvas !== null && document.pointerLockElement === canvas
            ? event.timeStamp : Infinity;
        pending = false;
        fallback = false;
        drag = false;
        label();
    });
    document.addEventListener('pointerlockerror', denied);
    document.addEventListener('pointerup', event => {
        if (event.pointerType === 'mouse' && !(event.buttons & 3)) drag = false;
    }, true);
    document.addEventListener('pointercancel', event => {
        if (event.pointerType === 'mouse') drag = false;
    }, true);
    const pause = () => {
        reset_motion();
        lockStartedAt = Infinity;
        rollPressed = false;
        cancel_bow();
        pending = false;
        fallback = false;
        drag = false;
        touched = false;
        stick.hidden = true;
        if (document.pointerLockElement) document.exitPointerLock();
        label();
    };
    document.addEventListener('keydown', event => {
        if (event.code === 'Escape') pause();
    });
    document.addEventListener('visibilitychange', () => { if (document.hidden) pause(); });
    window.addEventListener('blur', pause);
    document.addEventListener('contextmenu', event => {
        if (event.target === canvas || event.target === bowButton || event.target === cancelButton) event.preventDefault();
    });
    window.addEventListener('resize', () => {
        if (window.innerHeight > window.innerWidth) cancel_bow();
        label();
    });
}

export function input_mode() {
    if (document.hidden || !document.hasFocus()) return 0;
    if (canvas && document.pointerLockElement === canvas) return 1;
    if (touched) return 3;
    return fallback ? 2 : 0;
}

export function dragging() { return drag; }
export function cancel_touch_bow() { cancel_bow(); }
export function take_roll_press() { const n = rollPressed; rollPressed = false; return n; }
export function take_mouse_x() { const n = mouseX; mouseX = 0; return n; }
export function take_mouse_y() { const n = mouseY; mouseY = 0; return n; }

export function show_stick(show, x, y, dx, dy) {
    if (!stick || !canvas) return;
    if (stick.hidden === show) stick.hidden = !show;
    if (!show) return;
    const rect = canvas.getBoundingClientRect();
    stick.style.left = 'clamp(calc(max(0px, env(safe-area-inset-left)) + 44px), ' + (rect.left + x) + 'px, calc(100vw - max(0px, env(safe-area-inset-right)) - 44px))';
    stick.style.top = 'clamp(calc(max(0px, env(safe-area-inset-top)) + 44px), ' + (rect.top + y) + 'px, calc(100vh - max(0px, env(safe-area-inset-bottom)) - 44px))';
    dot.style.transform = 'translate(-50%,-50%) translate(' + dx + 'px,' + dy + 'px)';
}
"#)]
    extern "C" {
        pub fn install_controls();
        pub fn input_mode() -> u32;
        pub fn dragging() -> bool;
        pub fn cancel_touch_bow();
        pub fn take_roll_press() -> bool;
        pub fn take_bow_state() -> u32;
        pub fn take_bow_x() -> f32;
        pub fn take_bow_y() -> f32;
        pub fn take_mouse_x() -> f32;
        pub fn take_mouse_y() -> f32;
        pub fn show_stick(show: bool, x: f32, y: f32, dx: f32, dy: f32);
    }
}
