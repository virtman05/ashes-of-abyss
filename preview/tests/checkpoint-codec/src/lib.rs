// Test the actual Duels state JSON codec without building the renderer.
// The standalone rustc tests remain usable without any external dependencies.
#[path = "../../../src/samurai/duel.rs"]
pub mod duel;

#[cfg(all(test, feature = "group-core", feature = "checkpoint-codec"))]
mod group_parent_fixtures;
