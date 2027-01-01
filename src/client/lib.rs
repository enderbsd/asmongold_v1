#![forbid(unsafe_code)]
mod audio;
mod city;
mod clouds;
mod enemy;
mod events;
mod hud;
mod kit;
mod land;
mod physics;
mod player;
mod save;
mod schedule;
mod vfx;
mod weapon;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use city::CityPlugin;
use combat::{HZ, STEP};
use enemy::EnemyPlugin;
use events::EventsPlugin;
use land::LandPlugin;
use physics::PhysicsVisualPlugin;
use player::PlayerPlugin;
use schedule::SchedulePlugin;
use vfx::VfxPlugin;
use weapon::RipPlugin;

pub use audio::{AudioPlugin, PlaySfx};
pub use city::material::{CityMaterial, CityRenderPlugin};
pub use clouds::CloudPlugin;
pub use enemy::{CrystalKagune, EnemyConfig, Monster, MonsterState};
pub use events::{BlitzHitEvent, DashEvent, FlightEvent, RipEvent};
pub use hud::HudPlugin;
pub use land::{SUN, daylight_ev};
pub use physics::GROUP_WORLD;
pub use player::{CameraRig, MovementConfig, Player, PlayerInput, PlayerMotion};
pub use save::SavePlugin;
pub use schedule::{ArenaScoped, MatchState, RenderSet};
pub use vfx::condensation::{CondensationConfig, CondensationPlugin, FlightRibbon};
pub use weapon::RipState;

/// Complete game simulation, usable without a renderer, audio device or window backend.
pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
            .insert_resource(Time::<Fixed>::from_hz(f64::from(HZ)))
            .insert_resource(TimestepMode::Fixed {
                dt: STEP,
                substeps: 4,
            })
            .add_plugins((
                EventsPlugin,
                SchedulePlugin,
                PhysicsVisualPlugin,
                LandPlugin,
                CityPlugin,
                VfxPlugin,
                PlayerPlugin,
                EnemyPlugin,
                RipPlugin,
            ));
    }
}
