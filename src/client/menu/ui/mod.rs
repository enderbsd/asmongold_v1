pub(crate) mod about;
mod controls;
pub mod focus;
pub mod scale;
pub(crate) mod settings;
pub mod slots;
mod theme;
pub(crate) mod title_screen;

use bevy::prelude::Resource;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overlay {
    #[default]
    None,
    Settings,
    About,
    Slots(slots::Picker),
}

pub(crate) fn install_theme(ctx: &egui::Context) {
    theme::install(ctx);
}

/// Back unwinds one menu level, including an overwrite prompt.
#[must_use]
pub fn settings_toggled(overlay: Overlay) -> Overlay {
    match overlay {
        Overlay::None => Overlay::Settings,
        Overlay::Slots(picker) => picker.back(),
        Overlay::About | Overlay::Settings => Overlay::None,
    }
}
