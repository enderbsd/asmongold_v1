//! The interface's scale: physical pixels to a point. The system proposes one, the player may choose another, and
//! neither may leave the interface fewer points than every window is laid out to fit.

use crate::settings;

/// The fewest points the interface is laid out for: every window fits them without scrolling.
pub const MIN_POINTS: (f32, f32) = (1024.0, 640.0);
/// The smallest scale: a point is never less than a pixel.
pub const LEAST: f32 = 1.0;
/// What one press of the setting's − or + changes.
pub const STEP: f32 = 0.05;

const SETTING: &str = "ui_scale";

/// The largest scale that still leaves a window of `physical` pixels its [`MIN_POINTS`], to a whole [`STEP`].
#[must_use]
pub fn most(physical: [u32; 2]) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "a window's pixels")]
    let room = (physical[0] as f32 / MIN_POINTS.0).min(physical[1] as f32 / MIN_POINTS.1);
    // The epsilon keeps a scale that is a whole number of steps (1.25) from flooring a step short.
    (((room + 1e-4) / STEP).floor() * STEP).max(LEAST)
}

/// The player's choice of scale, or none: the system's.
#[derive(bevy::prelude::Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Scale {
    chosen: Option<f32>,
}

impl Scale {
    #[must_use]
    pub(crate) fn load() -> Self {
        Self::kept(settings::get(SETTING).as_deref())
    }

    /// The choice a kept setting holds: a whole percent, or nothing.
    #[must_use]
    pub fn kept(setting: Option<&str>) -> Self {
        let percent = setting.and_then(|percent| percent.parse::<u16>().ok());
        Self {
            chosen: percent.map(|percent| f32::from(percent) / 100.0),
        }
    }

    /// What [`Self::kept`] reads back.
    #[must_use]
    pub fn setting(self) -> Option<String> {
        self.chosen
            .map(|scale| format!("{:.0}", (scale * 100.0).round()))
    }

    #[must_use]
    pub fn chosen(self) -> Option<f32> {
        self.chosen
    }

    /// The scale in use on a window of `physical` pixels whose system proposes `system`.
    #[must_use]
    pub fn effective(self, system: f32, physical: [u32; 2]) -> f32 {
        self.chosen.unwrap_or(system).clamp(LEAST, most(physical))
    }

    /// Chooses the scale `steps` from `in_use`, within what the window allows.
    pub fn step(&mut self, steps: i8, in_use: f32, physical: [u32; 2]) {
        let from = (in_use / STEP).round();
        let scale = ((from + f32::from(steps)) * STEP).clamp(LEAST, most(physical));
        self.choose(Some(scale));
    }

    /// Chooses `scale`, or the system's, and keeps the choice.
    pub fn choose(&mut self, scale: Option<f32>) {
        self.chosen = scale;
        settings::keep(SETTING, self.setting().as_deref());
    }
}
