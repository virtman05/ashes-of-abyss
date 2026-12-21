mod archery;
mod atmosphere031;
mod bow_visual;
mod character;
mod forest031;
mod hud;
mod level;
mod player_control;
mod ruins;
mod terrain031;
mod training;
mod world;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function use_portal_scene(){
    return new URLSearchParams(location.search).has('portal');
}
"#)]
extern "C" {
    fn use_portal_scene() -> bool;
}
#[cfg(not(target_arch = "wasm32"))]
fn use_portal_scene() -> bool {
    std::env::args().any(|arg| arg == "--portal")
}

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Пепел Бездны · Забытые руины".into(),
                    resolution: (1280.0_f32, 720.0_f32).into(),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
    );
    if use_portal_scene() {
        app.insert_resource(level::LevelGeometry {
            portal: true,
            half_size: Vec2::splat(15.),
            floor: |_, _| 0.25,
            obstacles: Vec::new(),
        })
        .add_plugins(world::WorldPlugin);
    } else {
        app.insert_resource(ruins::build_geometry()).add_plugins((
            ruins::RuinsPlugin,
            atmosphere031::ForestAtmosphere,
            terrain031::TerrainPlugin,
        ));
    }
    app.add_plugins((
        character::CharacterPlugin,
        player_control::PlayerControlPlugin,
        bow_visual::BowVisualPlugin,
        archery::ArcheryPlugin,
        hud::GameHudPlugin,
    ))
    .run();
}
