#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

use bevy::{
    diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin},
    prelude::*,
    render::diagnostic::RenderDiagnosticsPlugin,
};
use gameplay::{
    AudioPlugin, CityRenderPlugin, CloudPlugin, CondensationPlugin, GameplayPlugin, HudPlugin,
    SavePlugin,
};
use menu::{MenuPlugin, NAME, ui::scale::MIN_POINTS, version::Version};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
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
    .add_plugins((
        CityRenderPlugin,
        CloudPlugin,
        CondensationPlugin,
        GameplayPlugin,
        AudioPlugin,
        HudPlugin,
        SavePlugin,
    ));
    if std::env::var_os("SWARM_PROFILE").is_some() {
        app.add_plugins((
            FrameTimeDiagnosticsPlugin::default(),
            RenderDiagnosticsPlugin,
            LogDiagnosticsPlugin::default(),
        ));
    }
    app.run();
}
