use bevy::prelude::*;

use crate::{
    bow_visual::{BowVisualAssets, BowVisualInput, BowVisualPose},
    character::PlayerCharacter,
    level::{LevelGeometry, Surface},
    player_control::{ArcheryInput, FollowCamera, PlayerControlSet},
    training::{self, TargetBoard, Trial, TRIAL_SHOTS},
};

const AIM_DISTANCE: f32 = 95.0;
use crate::bow_visual::VISUAL_ARROW_LENGTH as ARROW_LENGTH;
const MAX_EMBEDDED: usize = 24;
const MAX_IN_FLIGHT: usize = 20;
const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);

#[derive(Resource)]
pub struct ArcheryTuning {
    min_speed: f32,
    max_speed: f32,
    full_draw: f32,
    flight_life: f32,
    stamina_max: f32,
    sprint_cost: f32,
    draw_cost: f32,
    hold_cost: f32,
    recovery_rate: f32,
    recovery_delay: f32,
    sprint_restart: f32,
}

impl Default for ArcheryTuning {
    fn default() -> Self {
        Self {
            min_speed: 20.,
            max_speed: 60.,
            full_draw: 1.10,
            flight_life: 8.,
            stamina_max: 100.,
            sprint_cost: 12.,
            draw_cost: 8.,
            hold_cost: 5.,
            recovery_rate: 18.,
            recovery_delay: 0.7,
            sprint_restart: 20.,
        }
    }
}

#[derive(Resource)]
pub struct Stamina {
    pub value: f32,
    exhausted: bool,
    recovery_in: f32,
    run_cost: f32,
    recovery_delay: f32,
    restart: f32,
}
impl Default for Stamina {
    fn default() -> Self {
        let c = ArcheryTuning::default();
        Self {
            value: c.stamina_max,
            exhausted: false,
            recovery_in: 0.,
            run_cost: c.sprint_cost,
            recovery_delay: c.recovery_delay,
            restart: c.sprint_restart,
        }
    }
}
impl Stamina {
    pub fn spend_running(&mut self, dt: f32) -> bool {
        if self.exhausted {
            if self.value < self.restart {
                return false;
            }
            self.exhausted = false;
        }
        let ok = self.spend(self.run_cost * dt);
        if !ok {
            self.exhausted = true;
        }
        ok
    }
    fn spend(&mut self, cost: f32) -> bool {
        if self.value < cost {
            return false;
        }
        self.value -= cost;
        self.recovery_in = self.recovery_delay;
        true
    }
    fn recover(&mut self, dt: f32, c: &ArcheryTuning) {
        let gain_time = (dt - self.recovery_in).max(0.);
        self.recovery_in = (self.recovery_in - dt).max(0.);
        self.value = (self.value + gain_time * c.recovery_rate).min(c.stamina_max);
    }
}

#[derive(Resource, Default)]
pub struct ShotState {
    draw: Option<f32>,
    pub charge: f32,
    pub message: &'static str,
    pub message_until: f32,
    last_release: f32,
}

#[derive(Component)]
struct Arrow {
    previous: Vec3,
    velocity: Vec3,
    owner: Entity,
    force: f32,
    flight_age: f32,
    trial: Option<u32>,
}

#[derive(Component)]
struct Embedded {
    remaining: f32,
    created: f32,
}

#[derive(Component)]
struct Chip {
    velocity: Vec3,
    remaining: f32,
}
#[derive(Resource)]
struct ImpactFx {
    mesh: Handle<Mesh>,
    wood: Handle<StandardMaterial>,
    dust: Handle<StandardMaterial>,
    spark: Handle<StandardMaterial>,
}

pub struct ArcheryPlugin;
impl Plugin for ArcheryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArcheryTuning>()
            .init_resource::<Stamina>()
            .init_resource::<ShotState>()
            .init_resource::<Trial>()
            .add_systems(Startup, (training::spawn_range, setup_fx))
            .add_systems(
                Update,
                (reset_trial, update_draw, recover)
                    .chain()
                    .after(PlayerControlSet::Camera),
            )
            .add_systems(
                FixedUpdate,
                (training::move_target, fly_arrows, age_effects)
                    .chain()
                    .run_if(active_game),
            );
    }
}

fn active_game(input: Res<ArcheryInput>, geom: Res<LevelGeometry>) -> bool {
    input.active && !geom.portal
}

fn setup_fx(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let material = |color| StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.95,
        ..default()
    };
    commands.insert_resource(ImpactFx {
        mesh: meshes.add(Tetrahedron::new(
            Vec3::new(0., 0.04, 0.),
            Vec3::new(-0.02, -0.01, -0.015),
            Vec3::new(0.022, -0.01, -0.010),
            Vec3::new(0., -0.01, 0.025),
        )),
        wood: mats.add(material(Color::srgb(0.68, 0.49, 0.27))),
        dust: mats.add(material(Color::srgb(0.43, 0.41, 0.36))),
        spark: mats.add(StandardMaterial {
            emissive: LinearRgba::rgb(1.0, 0.52, 0.16),
            ..material(Color::srgb(1.0, 0.66, 0.30))
        }),
    });
}

fn reset_trial(
    keys: Res<ButtonInput<KeyCode>>,
    input: Res<ArcheryInput>,
    geom: Res<LevelGeometry>,
    player: Query<&Transform, With<PlayerCharacter>>,
    mut trial: ResMut<Trial>,
) {
    if !input.active || geom.portal {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    let request = keys.just_pressed(KeyCode::KeyT) || crate::hud::take_trial_press();
    #[cfg(not(target_arch = "wasm32"))]
    let request = keys.just_pressed(KeyCode::KeyT);
    #[cfg(target_arch = "wasm32")]
    let free = keys.just_pressed(KeyCode::KeyF) || crate::hud::take_free_press();
    #[cfg(not(target_arch = "wasm32"))]
    let free = keys.just_pressed(KeyCode::KeyF);
    if free {
        trial.active = false;
        trial.revision = trial.revision.wrapping_add(1);
    }
    if request
        && player.get_single().is_ok_and(|t| {
            Vec2::new(t.translation.x, t.translation.z).distance(training::FIRING_LINE) < 5.
        })
    {
        trial.reset();
        info!("Стрельбище: испытание начато");
    }
}

fn recover(time: Res<Time>, c: Res<ArcheryTuning>, mut stamina: ResMut<Stamina>) {
    stamina.recover(time.delta_secs().min(0.1), &c);
}

fn find_hit(
    geom: &LevelGeometry,
    targets: &Query<(Entity, &TargetBoard, &Transform)>,
    a: Vec3,
    b: Vec3,
    sweep_moving: bool,
) -> Option<(f32, Surface, Option<u32>, Option<Entity>)> {
    let mut nearest = geom.cast(a, b, 0.).map(|(t, s)| (t, s, None, None));
    for (entity, target, board) in targets {
        // Transform the starting point to the moving board's current frame.
        let relative_a = if sweep_moving { a + target.motion } else { a };
        if let Some((t, p)) = TargetBoard::hit(board, relative_a, b) {
            if nearest.is_none_or(|hit| t < hit.0) {
                nearest = Some((t, Surface::Wood, Some(p), Some(entity)));
            }
        }
    }
    nearest
}

#[allow(clippy::too_many_arguments)]
fn update_draw(
    mut commands: Commands,
    time: Res<Time>,
    input: Res<ArcheryInput>,
    cfg: Res<ArcheryTuning>,
    geom: Res<LevelGeometry>,
    mut state: ResMut<ShotState>,
    mut stamina: ResMut<Stamina>,
    mut visual: ResMut<BowVisualInput>,
    pose: Res<BowVisualPose>,
    assets: Res<BowVisualAssets>,
    mut trial: ResMut<Trial>,
    follow: Query<&Transform, With<FollowCamera>>,
    player: Query<(Entity, &Transform), With<PlayerCharacter>>,
    targets: Query<(Entity, &TargetBoard, &Transform)>,
    arrows: Query<&Arrow>,
    fx: Res<ImpactFx>,
) {
    let dt = time.delta_secs().min(0.10);
    let elapsed = time.elapsed_secs();
    if geom.portal || !input.active || (!input.aiming && !input.draw_released) {
        state.draw = None;
        state.charge = 0.;
        *visual = BowVisualInput::default();
        return;
    }
    let (Ok(camera), Ok((owner, hero))) = (follow.get_single(), player.get_single()) else {
        return;
    };
    let eye = camera.translation;
    let far = eye + *camera.forward() * AIM_DISTANCE;
    let aim = find_hit(&geom, &targets, eye, far, false).map_or(far, |h| eye.lerp(far, h.0));
    if input.cancel || (!input.aiming && !input.draw_released) {
        state.draw = None;
        state.charge = 0.;
    } else {
        if input.draw_pressed && state.draw.is_none() {
            if trial.active && trial.shots >= TRIAL_SHOTS {
                set_message(&mut state, "Испытание завершено. Повтор: T", elapsed);
            } else if arrows.iter().count() < MAX_IN_FLIGHT && elapsed - state.last_release > 0.19 {
                if stamina.spend(cfg.draw_cost) {
                    state.draw = Some(0.);
                } else {
                    set_message(&mut state, "Мало выносливости", elapsed);
                }
            }
        }
        if let Some(age) = state.draw {
            if input.draw_held {
                if age >= cfg.full_draw && !stamina.spend(cfg.hold_cost * dt) {
                    state.draw = None;
                    set_message(&mut state, "Выносливость закончилась", elapsed);
                } else {
                    state.draw = Some((age + dt).min(cfg.full_draw));
                }
            }
            if input.draw_released {
                if let Some(charge) = state.draw.take().map(|t| (t / cfg.full_draw).clamp(0., 1.)) {
                    if let Some(release) = pose.release {
                        let from = release.position;
                        let shoulder = hero.translation + Vec3::Y * 1.35;
                        let direction = (aim - from)
                            .try_normalize()
                            .unwrap_or(release.orientation * Vec3::Z);
                        if direction.length_squared() > 0.0
                            && direction.dot(*camera.forward()) > 0.0
                            && hero.translation.distance_squared(from) < 7.0
                        {
                            let tip = from + direction * ARROW_LENGTH;
                            let serial = trial.begin_shot();
                            state.last_release = elapsed;
                            let blocked = geom
                                .cast(shoulder, from, 0.)
                                .map(|(t, s)| (shoulder.lerp(from, t), s, None))
                                .or_else(|| {
                                    find_hit(&geom, &targets, from, tip, false)
                                        .map(|(t, s, p, _)| (from.lerp(tip, t), s, p))
                                });
                            if let Some((at, s, points)) = blocked {
                                trial.resolve(serial, points);
                                chips(&mut commands, &fx, at, s, elapsed);
                                info!("Стрела остановилась у лука: {s:?}");
                                set_message(&mut state, "Лук перекрыт препятствием", elapsed);
                            } else {
                                let speed =
                                    cfg.min_speed + (cfg.max_speed - cfg.min_speed) * charge;
                                commands.spawn((
                                    Name::new("Стрела в полёте"),
                                    Mesh3d(assets.arrow_mesh.clone()),
                                    MeshMaterial3d(assets.arrow_material.clone()),
                                    Transform::from_translation(from)
                                        .with_rotation(arrow_rotation(direction)),
                                    Arrow {
                                        previous: from,
                                        velocity: direction * speed,
                                        owner,
                                        force: charge,
                                        flight_age: 0.,
                                        trial: serial,
                                    },
                                ));
                                info!("Стрела выпущена: {speed:.1} м/с; натяжение {charge:.2}");
                            }
                        } else {
                            set_message(&mut state, "Сместите прицел вперёд", elapsed);
                        }
                    } else {
                        set_message(&mut state, "Лук ещё загружается", elapsed);
                    }
                }
            }
        }
    }
    state.charge = state.draw.map_or(0., |t| t / cfg.full_draw);
    *visual = BowVisualInput {
        aiming: input.aiming,
        nocked: state.draw.is_some(),
        tension: state.charge,
        aim_point: input.aiming.then_some(aim),
    };
}

fn arrow_rotation(direction: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Z, direction.normalize_or_zero())
}
fn set_message(s: &mut ShotState, message: &'static str, elapsed: f32) {
    s.message = message;
    s.message_until = elapsed + 1.25;
}

fn advance(pos: Vec3, velocity: Vec3, dt: f32) -> (Vec3, Vec3) {
    (
        pos + velocity * dt + GRAVITY * (0.5 * dt * dt),
        velocity + GRAVITY * dt,
    )
}

#[allow(clippy::too_many_arguments)]
fn fly_arrows(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    cfg: Res<ArcheryTuning>,
    geom: Res<LevelGeometry>,
    targets: Query<(Entity, &TargetBoard, &Transform)>,
    mut arrows: Query<(Entity, &mut Arrow, &mut Transform), Without<TargetBoard>>,
    mut trial: ResMut<Trial>,
    fx: Res<ImpactFx>,
    mut shot: ResMut<ShotState>,
    world_clock: Res<Time<Virtual>>,
) {
    let dt = time.delta_secs();
    for (entity, mut arrow, mut tr) in &mut arrows {
        arrow.previous = tr.translation;
        arrow.flight_age += dt;
        if arrow.flight_age > cfg.flight_life
            || tr
                .translation
                .xz()
                .abs()
                .cmpgt(geom.half_size + Vec2::splat(35.))
                .any()
        {
            trial.resolve(arrow.trial, None);
            commands.entity(entity).despawn();
            continue;
        }
        let direction = arrow.velocity.normalize_or_zero();
        let (next, next_v) = advance(tr.translation, arrow.velocity, dt);
        let new_direction = next_v.normalize_or_zero();
        let tip = tr.translation + direction * ARROW_LENGTH;
        let next_tip = next + new_direction * ARROW_LENGTH;
        if let Some((fraction, surface, points, target)) =
            find_hit(&geom, &targets, tip, next_tip, true)
        {
            let at = tip.lerp(next_tip, fraction);
            let dir = direction.lerp(new_direction, fraction).normalize();
            trial.resolve(arrow.trial, points);
            info!(
                "Столкновение: {surface:?}; очки {points:?}; сила {:.2}; стрелок {:?}",
                arrow.force, arrow.owner
            );
            if let Some(p) = points {
                let message = match p {
                    100 => "В яблочко · 100",
                    50 => "Попадание · 50",
                    _ => "Попадание · 20",
                };
                set_message(&mut shot, message, world_clock.elapsed_secs());
            }
            chips(&mut commands, &fx, at, surface, time.elapsed_secs());
            if matches!(surface, Surface::Wood | Surface::Earth) {
                tr.translation = at - dir * (ARROW_LENGTH - 0.065);
                tr.rotation = arrow_rotation(dir);
                if let Some(parent) = target {
                    if let Ok((_, _, board)) = targets.get(parent) {
                        let inverse = board.rotation.inverse();
                        tr.translation = inverse * (tr.translation - board.translation);
                        tr.rotation = inverse * tr.rotation;
                        commands.entity(entity).set_parent(parent);
                    }
                }
                commands.entity(entity).remove::<Arrow>().insert(Embedded {
                    remaining: 15.,
                    created: time.elapsed_secs(),
                });
            } else {
                commands.entity(entity).despawn();
            }
        } else {
            tr.translation = next;
            tr.rotation = arrow_rotation(new_direction);
            arrow.velocity = next_v;
        }
    }
}

fn chips(commands: &mut Commands, fx: &ImpactFx, at: Vec3, surface: Surface, now: f32) {
    let (mat, count) = match surface {
        Surface::Wood => (&fx.wood, 4),
        Surface::Metal => (&fx.spark, 4),
        _ => (&fx.dust, 3),
    };
    for i in 0..count {
        let a = i as f32 * 2.39 + now;
        commands.spawn((
            Mesh3d(fx.mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(at),
            Chip {
                velocity: Vec3::new(a.sin(), 0.55 + i as f32 * 0.19, a.cos()),
                remaining: 0.28 + i as f32 * 0.04,
            },
        ));
    }
}

fn age_effects(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut chips: Query<(Entity, &mut Chip, &mut Transform)>,
    mut embedded: Query<(Entity, &mut Embedded)>,
) {
    let dt = time.delta_secs();
    for (e, mut chip, mut t) in &mut chips {
        chip.remaining -= dt;
        if chip.remaining <= 0. {
            commands.entity(e).despawn();
            continue;
        }
        t.translation += chip.velocity * dt;
        chip.velocity.y -= 4.6 * dt;
        t.rotate_z(6.7 * dt);
    }
    let mut keep = Vec::new();
    for (e, mut stuck) in &mut embedded {
        stuck.remaining -= dt;
        if stuck.remaining <= 0. {
            commands.entity(e).despawn();
        } else {
            keep.push((e, stuck.created));
        }
    }
    if keep.len() > MAX_EMBEDDED {
        keep.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (e, _) in keep.iter().take(keep.len() - MAX_EMBEDDED) {
            commands.entity(*e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gravity_and_velocity_are_independent_of_fps() {
        let (v, p) = (Vec3::Z * 60., Vec3::ZERO);
        let (end, _) = advance(p, v, 1.0);
        let mut folded = (p, v);
        for _ in 0..64 {
            folded = advance(folded.0, folded.1, 1. / 64.);
        }
        assert!(end.distance(folded.0) < 0.0001);
        assert!(end.y < -4.90);
        assert!(end.z > advance(p, Vec3::Z * 20., 1.).0.z);
    }
    #[test]
    fn sprint_requires_recovery_after_exhaustion() {
        let mut s = Stamina {
            value: 0.02,
            ..default()
        };
        assert!(!s.spend_running(0.03));
        s.recover(0.01, &ArcheryTuning::default());
        assert!(!s.spend_running(0.01));
        s.value = 20.0;
        assert!(s.spend_running(0.01));
    }
}
