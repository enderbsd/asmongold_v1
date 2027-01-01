//! Message-driven bursts, levitating charge pebbles, shockwave rings, and flight contrails.

mod flight;
mod particles;

use crate::schedule::{RenderSet, ResetArena};
use bevy::prelude::*;
use flight::{LevitatePebble, ShockwaveShard, WindStreak};
use menu::Screen;
use particles::Debris;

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
                    clear_on_reset,
                    particles::update_particles.run_if(in_state(Screen::Playing)),
                    flight::update_levitate.run_if(in_state(Screen::Playing)),
                    flight::update_shockwaves.run_if(in_state(Screen::Playing)),
                    flight::update_trails.run_if(in_state(Screen::Playing)),
                )
                    .chain()
                    .in_set(RenderSet::Vfx),
            );
    }
}

type VfxFilter = Or<(
    With<Debris>,
    With<LevitatePebble>,
    With<ShockwaveShard>,
    With<WindStreak>,
)>;

fn clear_on_reset(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    vfx: Query<Entity, VfxFilter>,
) {
    if events.read().count() == 0 {
        return;
    }
    for entity in &vfx {
        commands.entity(entity).despawn();
    }
}
