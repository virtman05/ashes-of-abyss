mod character;
mod player_control;
mod world;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Пепел Бездны — Перерождение".to_string(),
                        resolution: (1280.0_f32, 720.0_f32).into(),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // GitHub Pages serves the self-contained GLB files, without .meta sidecars.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_plugins((
            world::WorldPlugin,
            character::CharacterPlugin,
            player_control::PlayerControlPlugin,
        ))
        .run();
}
