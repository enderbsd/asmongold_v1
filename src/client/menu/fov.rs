//! The field of view the camera is given, in degrees: chosen in the settings, and kept.

use bevy::prelude::Resource;

use crate::settings;

/// The narrowest and widest the settings offer.
pub const FOV_MIN: f32 = 20.0;
pub const FOV_MAX: f32 = 90.0;
/// What the camera has before the player chooses.
pub const DEFAULT: f32 = 68.0;

const SETTING: &str = "fov";

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Fov(pub f32);

impl Default for Fov {
    fn default() -> Self {
        Self(DEFAULT)
    }
}

impl Fov {
    #[must_use]
    pub(crate) fn load() -> Self {
        Self::kept(settings::get(SETTING).as_deref())
    }

    /// The field a kept setting holds, within what the settings offer: the default where it holds none.
    #[must_use]
    pub fn kept(setting: Option<&str>) -> Self {
        setting
            .and_then(|degrees| degrees.parse::<u8>().ok())
            .map_or_else(Self::default, |degrees| {
                Self(f32::from(degrees).clamp(FOV_MIN, FOV_MAX))
            })
    }

    /// What [`Self::kept`] reads back.
    #[must_use]
    pub fn setting(self) -> String {
        format!("{:.0}", self.0.round())
    }

    pub(crate) fn keep(self) {
        settings::keep(SETTING, Some(&self.setting()));
    }
}
