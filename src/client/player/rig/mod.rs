//! Articulated hero and first-person gauntlet rig: geometry builder and pose animation.

mod animate;
mod model;

pub use animate::animate_hero_rig;
pub use model::spawn_hero_rig;

use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Actor {
    Hero,
    Hands,
}

#[derive(Clone, Copy)]
pub(super) enum Part {
    Body,
    Torso,
    Fist,
    Upper,
    Lower,
    Head,
    Thigh,
    Shin,
    Boot,
}

#[derive(Component)]
pub struct Joint {
    pub(super) actor: Actor,
    pub(super) part: Part,
    pub(super) side: f32,
}
