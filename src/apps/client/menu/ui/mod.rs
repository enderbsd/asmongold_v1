pub(crate) mod about;
mod controls;
pub mod focus;
pub mod scale;
pub(crate) mod settings;
mod theme;
pub(crate) mod title_screen;

use bevy::prelude::Resource;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overlay {
    #[default]
    None,
    Settings,
    About,
}

pub(crate) fn install_theme(ctx: &egui::Context) {
    theme::install(ctx);
}

/// The settings opened, or whatever dialog is open closed: what Back and Settings do, there being nothing else to
/// close.
#[must_use]
pub fn settings_toggled(overlay: Overlay) -> Overlay {
    if overlay == Overlay::None {
        Overlay::Settings
    } else {
        Overlay::None
    }
}
