use bevy::prelude::*;

use crate::{
    archery::{ShotState, Stamina},
    character::PlayerCharacter,
    level::LevelGeometry,
    player_control::ArcheryInput,
    training::{Trial, FIRING_LINE, TRIAL_SHOTS},
};

const GOLD: Color = Color::srgb(0.90, 0.74, 0.49);
const MUTED: Color = Color::srgb(0.79, 0.80, 0.72);
const INK: Color = Color::srgba(0.024, 0.036, 0.047, 0.79);

#[derive(Component)]
struct StaminaBar;
#[derive(Component)]
struct ChargeBar;
#[derive(Component)]
struct Aim;
#[derive(Component)]
struct TrialStatus;
#[derive(Component)]
struct ImpactMessage;
#[derive(Component)]
struct Pause;
#[derive(Component)]
struct Hint;
#[derive(Component)]
struct Landmark;
#[derive(Component)]
struct RegionEyebrow;
#[derive(Component)]
struct RegionBack;

pub struct GameHudPlugin;
impl Plugin for GameHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(
            Update,
            update.after(crate::player_control::PlayerControlSet::Camera),
        );
    }
}

fn label(value: &str, font: &Handle<Font>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (
        Text::new(value),
        TextFont {
            font: font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}
fn panel(left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>) -> Node {
    let v = |p: Option<f32>| p.map_or(Val::Auto, Val::Px);
    Node {
        position_type: PositionType::Absolute,
        left: v(left),
        right: v(right),
        top: v(top),
        bottom: v(bottom),
        padding: UiRect::axes(Val::Px(12.), Val::Px(8.)),
        border: UiRect::top(Val::Px(1.)),
        row_gap: Val::Px(3.),
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

fn trial_panel() -> Node {
    #[cfg(target_arch = "wasm32")]
    if web::is_touch_ui() {
        return panel(None, Some(12.), Some(76.), None);
    }
    panel(None, Some(12.), None, Some(12.))
}

fn spawn(mut commands: Commands, assets: Res<AssetServer>, geom: Res<LevelGeometry>) {
    if geom.portal {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    web::install_trial();
    let title = assets.load::<Font>("fonts/CormorantGaramond-Bold.ttf");
    let body = assets.load::<Font>("fonts/Carlito-Regular.ttf");
    commands
        .spawn((
            panel(Some(12.), None, Some(12.), None),
            BackgroundColor(INK),
            BorderColor(Color::srgba(0.73, 0.55, 0.29, 0.68)),
            BorderRadius::all(Val::Px(3.)),
        ))
        .with_children(|p| {
            p.spawn(label("Эйрин", &title, 24., GOLD));
            p.spawn((
                Node {
                    width: Val::Px(122.),
                    height: Val::Px(6.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.71, 0.68, 0.48, 0.25)),
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(GOLD),
                    StaminaBar,
                ));
            });
            p.spawn(label("ВЫНОСЛИВОСТЬ", &body, 10., MUTED));
        });
    let landmark = panel(None, Some(12.), Some(12.), None);
    commands
        .spawn((
            landmark,
            BackgroundColor(Color::NONE),
            BorderRadius::all(Val::Px(3.)),
            RegionBack,
        ))
        .with_children(|p| {
            p.spawn((
                label("П Р О К Л Я Т Ы Й   Л Е С", &body, 11., MUTED),
                RegionEyebrow,
            ));
            p.spawn((label("Угасший костёр", &title, 26., GOLD), Landmark));
        });
    commands
        .spawn((
            trial_panel(),
            BackgroundColor(INK),
            BorderColor(Color::srgba(0.73, 0.55, 0.29, 0.68)),
            BorderRadius::all(Val::Px(3.)),
        ))
        .with_children(|p| {
            p.spawn((label(" Свободная стрельба", &body, 14., GOLD), TrialStatus));
            p.spawn((label("", &body, 12., MUTED), Hint));
        });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(50.),
                left: Val::Percent(50.),
                width: Val::Px(0.),
                height: Val::Px(0.),
                display: Display::None,
                ..default()
            },
            Aim,
        ))
        .with_children(|p| {
            let hair = Color::srgb(0.99, 0.90, 0.68);
            for (x, y, w, h) in [
                (-11., -1., 6., 2.),
                (5., -1., 6., 2.),
                (-1., -11., 2., 6.),
                (-1., 5., 2., 6.),
                (-1., -1., 2., 2.),
            ] {
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        top: Val::Px(y),
                        width: Val::Px(w),
                        height: Val::Px(h),
                        ..default()
                    },
                    BackgroundColor(hair),
                ));
            }
            let mut track = panel(Some(-28.), None, Some(18.), None);
            track.width = Val::Px(56.);
            track.height = Val::Px(3.);
            track.padding = UiRect::ZERO;
            p.spawn((track, BackgroundColor(INK)))
                .with_children(|line| {
                    line.spawn((
                        Node {
                            width: Val::Percent(0.),
                            height: Val::Px(3.),
                            ..default()
                        },
                        BackgroundColor(GOLD),
                        ChargeBar,
                    ));
                });
        });
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            top: Val::Percent(25.),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|p| {
            p.spawn((label("", &title, 24., GOLD), ImpactMessage));
        });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            Pause,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(20.), Val::Px(12.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(INK),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_children(|p| {
                p.spawn(label("Забытые руины", &title, 29., GOLD));
                p.spawn(label(
                    "Нажмите на игру, чтобы продолжить",
                    &body,
                    15.,
                    MUTED,
                ));
            });
        });
}

fn update(
    time: Res<Time>,
    input: Res<ArcheryInput>,
    st: Res<Stamina>,
    shot: Res<ShotState>,
    trial: Res<Trial>,
    geom: Res<LevelGeometry>,
    player: Query<&Transform, With<PlayerCharacter>>,
    mut bars: ParamSet<(
        Query<&mut Node, With<StaminaBar>>,
        Query<&mut Node, With<ChargeBar>>,
        Query<&mut Node, With<Aim>>,
        Query<&mut Node, With<Pause>>,
    )>,
    mut labels: ParamSet<(
        Query<&mut Text, With<TrialStatus>>,
        Query<&mut Text, With<ImpactMessage>>,
        Query<&mut Text, With<Hint>>,
        Query<&mut Text, With<Landmark>>,
    )>,
    mut region_tint: Query<
        (&mut TextColor, Has<Landmark>),
        Or<(With<Landmark>, With<RegionEyebrow>)>,
    >,
    mut region_back: Query<&mut BackgroundColor, With<RegionBack>>,
    mut region_clock: Local<(Option<&'static str>, f32)>,
) {
    if geom.portal {
        return;
    }
    let Ok(hero) = player.get_single() else {
        return;
    };
    let position = hero.translation.xz();
    let near = position.distance(FIRING_LINE) < 5.;
    if let Ok(mut n) = bars.p0().get_single_mut() {
        let width = Val::Percent(st.value);
        if n.width != width {
            n.width = width;
        }
    }
    if let Ok(mut n) = bars.p1().get_single_mut() {
        let width = Val::Percent(shot.charge * 100.);
        if n.width != width {
            n.width = width;
        }
    }
    if let Ok(mut n) = bars.p2().get_single_mut() {
        let display = if input.aiming && input.active {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != display {
            n.display = display;
        }
    }
    if let Ok(mut n) = bars.p3().get_single_mut() {
        let display = if input.active {
            Display::None
        } else {
            Display::Flex
        };
        if n.display != display {
            n.display = display;
        }
    }
    if let Ok(mut t) = labels.p0().get_single_mut() {
        let status = if !trial.active {
            "Лук · свободная стрельба".to_owned()
        } else {
            let pct = if trial.shots > 0 {
                trial.hits as u32 * 100 / (trial.shots - trial.pending).max(1) as u32
            } else {
                0
            };
            format!(
                "Лук · {} / {} стрел\n{} очков · {} попад. · {}%",
                TRIAL_SHOTS - trial.shots,
                TRIAL_SHOTS,
                trial.score,
                trial.hits,
                pct
            )
        };
        if t.0 != status {
            t.0 = status;
        }
    }
    if let Ok(mut t) = labels.p1().get_single_mut() {
        let msg = if time.elapsed_secs() < shot.message_until {
            shot.message
        } else {
            ""
        };
        if t.0 != msg {
            t.0 = msg.into();
        }
    }
    if let Ok(mut t) = labels.p2().get_single_mut() {
        let msg = if near && trial.active {
            "T · повторить   F · свободно"
        } else if near {
            "T · испытание: 10 стрел"
        } else {
            ""
        };
        if t.0 != msg {
            t.0 = msg.into();
        }
    }
    let area = if position.y > 25. {
        "Угасший костёр"
    } else if near {
        "Учебная поляна"
    } else if position.y < -24. {
        "Забытые руины"
    } else {
        "Лесная дорога"
    };
    if region_clock.0 != Some(area) && input.active {
        *region_clock = (Some(area), time.elapsed_secs());
        if let Ok(mut t) = labels.p3().get_single_mut() {
            t.0 = area.into();
        }
    }
    let age = time.elapsed_secs() - region_clock.1;
    let blend = if region_clock.0.is_some() && age < 4.5 {
        (age / 0.35).clamp(0., 1.) * ((4.5 - age) / 1.25).clamp(0., 1.)
    } else {
        0.
    };
    for (mut color, title) in &mut region_tint {
        color.0 = (if title { GOLD } else { MUTED }).with_alpha(blend);
    }
    if let Ok(mut bg) = region_back.get_single_mut() {
        bg.0 = INK.with_alpha(blend * 0.69);
    }
    #[cfg(target_arch = "wasm32")]
    web::show_trial(near && input.active, trial.active);
}

#[cfg(target_arch = "wasm32")]
pub use web::{take_free_press, take_trial_press};
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(inline_js = r#"
let trial, free, tap=false, freeTap=false;
export function install_trial(){
 if (trial) return;
 trial=document.createElement('button');
 trial.type='button';
 trial.id='ashes-trial';
 trial.setAttribute('aria-label','Начать или повторить испытание');
 Object.assign(trial.style,{display:'none',position:'fixed',bottom:'max(12px,env(safe-area-inset-bottom))',
 left:'50%',transform:'translateX(-50%)',zIndex:'6',border:'1px solid #9c8052',borderRadius:'16px',
 background:'#1b211bdc',color:'#f0d7a1',font:'600 12px Georgia, serif',padding:'8px 13px',touchAction:'none'});
 trial.addEventListener('pointerdown',e=>{e.preventDefault();e.stopPropagation();tap=true;});
 free=trial.cloneNode();
 free.id='ashes-trial-exit';free.textContent='Свободно';
 free.setAttribute('aria-label','Выйти из испытания');
 free.style.left='calc(50% + 66px)';
 free.addEventListener('pointerdown',e=>{e.preventDefault();e.stopPropagation();freeTap=true;});
 document.body.append(trial,free);
}
export function show_trial(visible,running){
 if(!trial) return;
 const show=visible && matchMedia('(pointer:coarse)').matches;
 trial.style.display=show?'block':'none';
 free.style.display=show && running?'block':'none';
 const caption=running?'Повторить':'10 стрел';
 if(trial.textContent!==caption) trial.textContent=caption;
}
export function is_touch_ui(){return matchMedia('(pointer:coarse)').matches;}
export function take_free_press(){const out=freeTap;freeTap=false;return out;}
export function take_trial_press(){const out=tap;tap=false;return out;}
"#)]
    extern "C" {
        pub fn install_trial();
        pub fn show_trial(visible: bool, running: bool);
        pub fn take_trial_press() -> bool;
        pub fn take_free_press() -> bool;
        pub fn is_touch_ui() -> bool;
    }
}
