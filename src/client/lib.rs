#![forbid(unsafe_code)]
mod arena;
mod audio;
mod enemy;
mod hud;
mod physics;
mod player;
mod schedule;
mod vfx;
mod weapon;

use arena::ArenaPlugin;
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{HZ, STEP};
use enemy::EnemyPlugin;
use physics::PhysicsVisualPlugin;
use player::PlayerPlugin;
use schedule::SchedulePlugin;
use vfx::VfxPlugin;
use weapon::RipPlugin;

pub use audio::{AudioPlugin, PlaySfx};
pub use enemy::{Monster, MonsterState};
pub use hud::HudPlugin;
pub use physics::GROUP_WORLD;
pub use player::{Player, PlayerInput, PlayerMotion};
pub use schedule::MatchState;
pub use weapon::RipState;

/// Complete arena simulation, usable without a renderer, audio device or window backend.
pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaySfx>()
            .add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
            .insert_resource(Time::<Fixed>::from_hz(f64::from(HZ)))
            .insert_resource(TimestepMode::Fixed {
                dt: STEP,
                substeps: 4,
            })
            .add_plugins((
                SchedulePlugin,
                PhysicsVisualPlugin,
                ArenaPlugin,
                VfxPlugin,
                PlayerPlugin,
                EnemyPlugin,
                RipPlugin,
            ));
    }
}
