//! Message-driven visual effects plugin: debris bursts, claw trails, and ground shockwaves.

mod particles;
mod ribbons;

use crate::schedule::{RenderSet, ResetArena};
use bevy::prelude::*;
use menu::Screen;
use particles::Debris;
use ribbons::{ShockwaveShard, TrailSegment};

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnBurst {
    pub at: Vec3,
    pub normal: Vec3,
    pub color: u32,
    pub count: u8,
    pub speed: f32,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct SpawnShockwave {
    pub at: Vec3,
    pub max_radius: f32,
    pub color: u32,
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
            .add_message::<SpawnShockwave>()
            .add_message::<SpawnTrail>()
            .add_systems(
                Update,
                (
                    clear_on_reset,
                    particles::update_particles.run_if(in_state(Screen::Playing)),
                    ribbons::update_ribbons.run_if(in_state(Screen::Playing)),
                )
                    .chain()
                    .in_set(RenderSet::Vfx),
            );
    }
}

type VfxEntities = Or<(With<Debris>, With<TrailSegment>, With<ShockwaveShard>)>;

fn clear_on_reset(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    vfx: Query<Entity, VfxEntities>,
) {
    if events.read().next().is_none() {
        return;
    }
    for entity in &vfx {
        commands.entity(entity).despawn();
    }
}
