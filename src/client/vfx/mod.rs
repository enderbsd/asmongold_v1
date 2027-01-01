//! Presentation-layer VFX plugin observing gameplay events and managing transient effects.

mod levitate;
mod particles;
mod react;
mod shockwave;
mod trails;

use crate::schedule::RenderSet;
use bevy::prelude::*;
use menu::Screen;

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnBurst {
    pub at: Vec3,
    pub normal: Vec3,
    pub color: u32,
    pub count: u8,
    pub speed: f32,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnLevitate {
    pub at: Vec3,
    pub radius: f32,
    pub count: u8,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnShockwave {
    pub at: Vec3,
    pub max_radius: f32,
    pub color: u32,
    pub shards: u8,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnTrail {
    pub from: Vec3,
    pub to: Vec3,
    pub color: u32,
    pub width: f32,
}

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnBurst>()
            .add_message::<SpawnLevitate>()
            .add_message::<SpawnShockwave>()
            .add_message::<SpawnTrail>()
            .add_systems(
                Update,
                (
                    react::react_to_events,
                    (
                        particles::update_particles,
                        levitate::update_levitate,
                        shockwave::update_shockwaves,
                        trails::update_trails,
                    ),
                )
                    .chain()
                    .run_if(in_state(Screen::Playing))
                    .in_set(RenderSet::Vfx),
            );
    }
}
