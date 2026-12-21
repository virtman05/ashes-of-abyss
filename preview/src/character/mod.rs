mod animation;
pub mod equipment;
mod profile;
mod spawn;

pub use profile::CharacterClass;

use bevy::app::Animation;
use bevy::prelude::*;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        spawn::configure(app);
        app.add_systems(PostUpdate, animation::update_locomotion.before(Animation));
    }
}

/// The gameplay root, in meters with +Z forward. Its child scene owns the rig.
#[derive(Component)]
pub struct PlayerCharacter;

/// Select the clip for accepted character movement, not raw input.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locomotion {
    #[default]
    Idle,
    Walk,
    Run,
    Dodge,
}
