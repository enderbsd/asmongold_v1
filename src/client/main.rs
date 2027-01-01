#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

use bevy::prelude::*;
use gameplay::{AudioPlugin, GameplayPlugin, HudPlugin};
use menu::{MenuPlugin, NAME, ui::scale::MIN_POINTS, version::Version};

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
        .add_plugins((GameplayPlugin, AudioPlugin, HudPlugin))
        .run();
}
