//! The menus' input: keys, mouse and pads read once a frame into what the menus were asked ([`actions::Actions`])
//! and the device the player last used. The devices add up: neither locks the other out.

pub mod actions;
pub mod device;
pub mod pad;

use bevy::input::ButtonInput;
use bevy::input::gamepad::Gamepad;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButton};
use bevy::math::Vec2;
use bevy::prelude::{Query, Res, ResMut, Resource, Single, Window, With};
use bevy::window::PrimaryWindow;

use actions::{Actions, Device};
use device::Pads;
use pad::PadState;

/// This frame's reading.
#[derive(Resource, Default)]
pub struct Input {
    pub pad: PadState,
    pub actions: Actions,
    pub device: Device,
}

/// Reads the frame: the pads after the last frame's, the actions both ask for, and which device is in hand.
pub(crate) fn read(
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    (motion, scroll): (Res<AccumulatedMouseMotion>, Res<AccumulatedMouseScroll>),
    (pads, gamepads): (Res<Pads>, Query<&Gamepad>),
    window: Single<&Window, With<PrimaryWindow>>,
    mut input: ResMut<Input>,
) {
    let pad = pads
        .into_inner()
        .poll(gamepads.iter(), window.into_inner().focused)
        .after(&input.pad);
    input.actions = actions::actions(&keys, &pad);
    let used = keys.get_just_pressed().next().is_some()
        || mouse.get_just_pressed().next().is_some()
        || motion.delta != Vec2::ZERO
        || scroll.delta != Vec2::ZERO;
    if used {
        input.device = Device::KeyboardMouse;
    } else if pad.active() {
        input.device = Device::Pad;
    }
    input.pad = pad;
}
