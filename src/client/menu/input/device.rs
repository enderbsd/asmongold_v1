//! The pads themselves, through Bevy's gamepads (gilrs underneath): the one place the menus touch a device.

use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton as Wire};
use bevy::math::Vec2;

use super::pad::{self, Button, PadState, TRIGGER_PRESS};

/// Bevy's names for an Xbox pad's buttons, and ours. The triggers are read by their depth.
const BUTTONS: [(Wire, Button); 14] = [
    (Wire::South, Button::A),
    (Wire::East, Button::B),
    (Wire::West, Button::X),
    (Wire::North, Button::Y),
    (Wire::LeftTrigger, Button::L1),
    (Wire::RightTrigger, Button::R1),
    (Wire::LeftThumb, Button::L3),
    (Wire::RightThumb, Button::R3),
    (Wire::Start, Button::Start),
    (Wire::Select, Button::Select),
    (Wire::DPadUp, Button::Up),
    (Wire::DPadDown, Button::Down),
    (Wire::DPadLeft, Button::Left),
    (Wire::DPadRight, Button::Right),
];

fn ids(pad: &Gamepad) -> Option<(u16, u16)> {
    pad.vendor_id().zip(pad.product_id())
}

fn read(pad: &Gamepad) -> PadState {
    let stick = |x, y| pad::stick(Vec2::new(axis(pad, x), axis(pad, y)));
    let depth = |trigger| pad.get(trigger).unwrap_or(0.0);
    let triggers = (depth(Wire::LeftTrigger2), depth(Wire::RightTrigger2));
    let mut state = PadState::at(
        stick(GamepadAxis::LeftStickX, GamepadAxis::LeftStickY),
        stick(GamepadAxis::RightStickX, GamepadAxis::RightStickY),
        triggers,
    );
    for (wire, button) in BUTTONS {
        if pad.pressed(wire) {
            state.hold(button);
        }
    }
    for (depth, button) in [(triggers.0, Button::L2), (triggers.1, Button::R2)] {
        if depth > TRIGGER_PRESS {
            state.hold(button);
        }
    }
    state
}

fn axis(pad: &Gamepad, axis: GamepadAxis) -> f32 {
    pad.get(axis).unwrap_or(0.0)
}

/// The devices Steam asks games to leave alone (`SDL_GAMECONTROLLER_IGNORE_DEVICES`): the hardware behind the
/// virtual pad it gives them.
#[derive(bevy::prelude::Resource)]
pub struct Pads {
    ignored: Vec<(u16, u16)>,
}

impl Pads {
    #[must_use]
    pub fn open() -> Self {
        let ignored = std::env::var("SDL_GAMECONTROLLER_IGNORE_DEVICES")
            .map_or_else(|_| Vec::new(), |list| pad::ignored_devices(&list));
        Self { ignored }
    }

    /// The pads' state now, as one pad: Steam's virtual pads alone where there are any, since they are then the
    /// player's pads as Steam's layout gives them; otherwise every pad Steam has not asked games to leave alone.
    /// Nothing while the window is not the one in focus.
    pub fn poll<'a>(
        &self,
        pads: impl Iterator<Item = &'a Gamepad> + Clone,
        focused: bool,
    ) -> PadState {
        let mut all = PadState::default();
        if !focused {
            return all;
        }
        let steams = |pad: &Gamepad| ids(pad) == Some(pad::STEAM_VIRTUAL_PAD);
        let virtual_only = pads.clone().any(steams);
        for pad in pads.filter(|pad| {
            if virtual_only {
                steams(pad)
            } else {
                !ids(pad).is_some_and(|ids| self.ignored.contains(&ids))
            }
        }) {
            all.merge(&read(pad));
        }
        all
    }
}
