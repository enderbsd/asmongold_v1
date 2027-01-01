//! Message-driven bursts tied to world time.

mod particles;

use crate::schedule::{RenderSet, ResetArena};
use bevy::prelude::*;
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

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SpawnBurst>().add_systems(
            Update,
            (
                clear_on_reset,
                particles::update_particles.run_if(in_state(Screen::Playing)),
            )
                .chain()
                .in_set(RenderSet::Vfx),
        );
    }
}

fn clear_on_reset(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    vfx: Query<Entity, With<Debris>>,
) {
    if events.read().count() == 0 {
        return;
    }
    for entity in &vfx {
        commands.entity(entity).despawn();
    }
}
