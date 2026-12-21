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

use crate::character::{CharacterClass, Locomotion, PlayerCharacter};

const PLAYER_RADIUS: f32 = 0.30;
const CAMERA_RADIUS: f32 = 0.18;

pub struct PlayerControlPlugin;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, SystemSet)]
pub enum PlayerControlSet {
    Movement,
}

impl Plugin for PlayerControlPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PortalBounds>()
            .init_resource::<Controls>()
            .init_resource::<Orbit>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    read_input,
                    move_player.in_set(PlayerControlSet::Movement),
                    follow_camera,
                )
                    .chain(),
            );
    }
}

#[derive(Component)]
struct FollowCamera;

#[derive(Resource)]
struct Controls {
    movement: Vec2,
    running: bool,
    move_finger: Option<(u64, Vec2, Vec2)>,
    look_finger: Option<(u64, Vec2)>,
    #[cfg(not(target_arch = "wasm32"))]
    native_active: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            movement: Vec2::ZERO,
            running: false,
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
    focus: Option<Vec3>,
    distance: f32,
}

impl Default for Orbit {
    fn default() -> Self {
        Self {
            yaw: PI,
            pitch: 0.23,
            zoom: 4.5,
            focus: None,
            distance: 4.5,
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
            fov: 60_f32.to_radians(),
            near: 0.08,
            ..default()
        }),
        Transform::from_xyz(0.45, 2.85, 8.6).looking_at(Vec3::new(0.0, 1.8, 4.2), Vec3::Y),
        FollowCamera,
    ));
}
fn read_input(
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut touch: EventReader<TouchInput>,
    mut input: ResMut<Controls>,
    mut orbit: ResMut<Orbit>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    let mouse_delta: Vec2 = motion.read().map(|event| event.delta).sum();
    #[cfg(target_arch = "wasm32")]
    let mouse_delta = {
        motion.clear();
        // Accumulate only motion that occurred after lock (or during fallback
        // drag), not the mouse travel used to reach/click the canvas.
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
    #[allow(unused_mut)] // Native capture updates cursor options; the web bridge owns them in WASM.
    let Ok(mut window) = window.get_single_mut() else {
        return;
    };
    let (active, touch_mode, look_enabled) = {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = &buttons;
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
    input.running = active
        && if touch_mode {
            joystick.length_squared() >= 0.94
        } else {
            keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
        };
    if active && look_enabled {
        if !touch_mode {
            look = mouse_delta;
        }
        let sensitivity = if touch_mode { 0.005 } else { 0.003 };
        orbit.yaw = (orbit.yaw - look.x * sensitivity).rem_euclid(TAU);
        orbit.pitch = (orbit.pitch + look.y * sensitivity).clamp(-0.15, 1.04);
        if !touch_mode {
            orbit.zoom = (orbit.zoom - scroll).clamp(2.4, 6.4);
        }
    }

    #[cfg(target_arch = "wasm32")]
    if let Some((_, origin, current)) = input.move_finger {
        let delta = (current - origin).clamp_length_max(44.0);
        web::show_stick(true, origin.x, origin.y, delta.x, delta.y);
    } else {
        web::show_stick(false, 0.0, 0.0, 0.0, 0.0);
    }
}

fn move_player(
    time: Res<Time>,
    bounds: Res<PortalBounds>,
    input: Res<Controls>,
    orbit: Res<Orbit>,
    mut player: Query<(&mut Transform, &mut Locomotion, &CharacterClass), With<PlayerCharacter>>,
) {
    let Ok((mut transform, mut animation, class)) = player.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let intent = orbit.forward() * input.movement.y + orbit.right() * input.movement.x;
    let speed = if input.running {
        class.run_speed
    } else {
        class.walk_speed
    };
    let start = Vec2::new(transform.translation.x, transform.translation.z);
    let end = bounds.slide(start, Vec2::new(intent.x, intent.z) * speed * dt);
    transform.translation = Vec3::new(end.x, PortalBounds::floor(end), end.y);
    let distance = start.distance(end);
    let next = if dt <= 1e-6 || distance / dt < 0.12 {
        Locomotion::Idle
    } else if input.running {
        Locomotion::Run
    } else {
        Locomotion::Walk
    };
    *animation = next;
    if intent.length_squared() > 0.005 {
        // Combat stance can supply an aim heading instead of movement here.
        let facing = Quat::from_rotation_y(intent.x.atan2(intent.z));
        transform.rotation = transform.rotation.slerp(facing, smooth(18.0, dt));
    }
}

fn smooth(rate: f32, delta: f32) -> f32 {
    1.0 - (-rate * delta).exp()
}

fn follow_camera(
    time: Res<Time>,
    bounds: Res<PortalBounds>,
    mut orbit: ResMut<Orbit>,
    player: Query<&Transform, (With<PlayerCharacter>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerCharacter>)>,
) {
    let (Ok(player), Ok(mut camera)) = (player.get_single(), camera.get_single_mut()) else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let target = player.translation + Vec3::Y * 1.55;
    let focus = orbit
        .focus
        .map(|f| f.lerp(target, smooth(14.0, dt)))
        .unwrap_or(target);
    orbit.focus = Some(focus);
    let direction = -orbit.forward() * orbit.pitch.cos() + Vec3::Y * orbit.pitch.sin();
    let offset = direction * orbit.zoom + orbit.right() * 0.5;
    let wanted = offset.length();
    let ray = offset / wanted;
    let unobstructed = bounds.visible_distance(focus, ray, wanted);
    let recovery = orbit.distance + (wanted - orbit.distance) * smooth(10.0, dt);
    orbit.distance = unobstructed.min(recovery);
    camera.translation = focus + ray * orbit.distance.max(0.065);
    camera.look_at(focus, Vec3::Y);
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

function reset_motion() {
    mouseX = 0;
    mouseY = 0;
}

function label() {
    if (!hint) return;
    if (touched) {
        const portrait = window.innerHeight > window.innerWidth;
        hint.hidden = !portrait;
        hint.textContent = portrait ? 'Поверните экран горизонтально' : '';
    } else {
        hint.hidden = !!document.pointerLockElement;
        hint.textContent = fallback
            ? 'Захват курсора недоступен. WASD · потяните мышью для обзора · Esc: пауза'
            : 'Пауза · кликните по сцене · WASD / Shift · Esc: пауза';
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
        if (event.button !== 0 || event.pointerType !== 'mouse') return;
        touched = false;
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
        if (document.pointerLockElement === canvas || (fallback && drag)) {
            mouseX += event.movementX;
            mouseY += event.movementY;
        }
    }, true);
    document.addEventListener('pointerlockchange', () => {
        reset_motion();
        pending = false;
        fallback = false;
        drag = false;
        label();
    });
    document.addEventListener('pointerlockerror', denied);
    document.addEventListener('pointerup', event => {
        if (event.pointerType === 'mouse') drag = false;
    }, true);
    document.addEventListener('pointercancel', event => {
        if (event.pointerType === 'mouse') drag = false;
    }, true);
    const pause = () => {
        reset_motion();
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
    window.addEventListener('resize', label);
}

export function input_mode() {
    if (document.hidden || !document.hasFocus()) return 0;
    if (canvas && document.pointerLockElement === canvas) return 1;
    if (touched) return 3;
    return fallback ? 2 : 0;
}

export function dragging() { return drag; }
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
        pub fn take_mouse_x() -> f32;
        pub fn take_mouse_y() -> f32;
        pub fn show_stick(show: bool, x: f32, y: f32, dx: f32, dy: f32);
    }
}
