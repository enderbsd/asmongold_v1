//! What the player asks of the menus, whichever device asked: the one place keys and pad buttons become actions.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;

use super::pad::{Button, PadState};

/// The device the player last used: whose prompts the interface shows, and whether the pad's focus is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    KeyboardMouse,
    Pad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Close what is open; with nothing open, the settings.
    Back,
    Settings,
    /// Press the widget in focus.
    Confirm,
    FocusUp,
    FocusDown,
    FocusLeft,
    FocusRight,
    /// Change the tab of the window in focus.
    TabPrevious,
    TabNext,
}

impl Action {
    pub const ALL: [Self; 9] = [
        Self::Back,
        Self::Settings,
        Self::Confirm,
        Self::FocusUp,
        Self::FocusDown,
        Self::FocusLeft,
        Self::FocusRight,
        Self::TabPrevious,
        Self::TabNext,
    ];

    /// The key that asks for it, if one does: the keyboard moves the focus and presses by egui's own keys.
    #[must_use]
    pub const fn key(self) -> Option<KeyCode> {
        match self {
            Self::Back => Some(KeyCode::Escape),
            Self::Settings
            | Self::Confirm
            | Self::FocusUp
            | Self::FocusDown
            | Self::FocusLeft
            | Self::FocusRight
            | Self::TabPrevious
            | Self::TabNext => None,
        }
    }

    /// Its key as a prompt names it: nothing where no key asks for it.
    #[must_use]
    pub const fn key_name(self) -> &'static str {
        match self {
            Self::Back => "Esc",
            Self::Confirm => "Enter",
            Self::FocusUp | Self::FocusDown | Self::FocusLeft | Self::FocusRight => "Tab / arrows",
            Self::Settings | Self::TabPrevious | Self::TabNext => "",
        }
    }

    /// The pad button that asks for it. A focus step is also asked by the left stick.
    #[must_use]
    pub const fn button(self) -> Button {
        match self {
            Self::Back => Button::B,
            Self::Settings => Button::Start,
            Self::Confirm => Button::A,
            Self::FocusUp => Button::Up,
            Self::FocusDown => Button::Down,
            Self::FocusLeft => Button::Left,
            Self::FocusRight => Button::Right,
            Self::TabPrevious => Button::L2,
            Self::TabNext => Button::R2,
        }
    }

    const fn steps(self) -> bool {
        matches!(
            self,
            Self::FocusUp | Self::FocusDown | Self::FocusLeft | Self::FocusRight
        )
    }

    const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// The actions asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actions(u32);

impl Actions {
    #[must_use]
    pub fn just(self, action: Action) -> bool {
        self.0 & action.bit() != 0
    }
}

#[must_use]
pub fn actions(keys: &ButtonInput<KeyCode>, pad: &PadState) -> Actions {
    let asked = |action: &Action| {
        let by_pad = if action.steps() {
            pad.nudged(action.button())
        } else {
            pad.pressed(action.button())
        };
        by_pad || action.key().is_some_and(|key| keys.just_pressed(key))
    };
    Actions(
        Action::ALL
            .iter()
            .filter(|action| asked(action))
            .fold(0, |asked, action| asked | action.bit()),
    )
}
