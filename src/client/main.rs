#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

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
use audio::AudioPlugin;
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{HZ, STEP};
use enemy::EnemyPlugin;
use hud::HudPlugin;
use menu::{MenuPlugin, NAME, ui::scale::MIN_POINTS, version::Version};
use physics::PhysicsVisualPlugin;
use player::PlayerPlugin;
use schedule::SchedulePlugin;
use vfx::VfxPlugin;
use weapon::WeaponPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: NAME.into(),
                resolution: (1280, 720).into(),
                // The fewest pixels that hold the interface's fewest points.
                resize_constraints: WindowResizeConstraints {
                    min_width: MIN_POINTS.0,
                    min_height: MIN_POINTS.1,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MenuPlugin {
            version: Version {
                number: env!("CARGO_PKG_VERSION"),
                build: None,
            },
        })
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
            AudioPlugin,
            PlayerPlugin,
            EnemyPlugin,
            WeaponPlugin,
            HudPlugin,
        ))
        .run();
}
