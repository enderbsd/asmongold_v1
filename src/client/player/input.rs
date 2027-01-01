//! Unified hardware keyboard/mouse input mapped to hardware-agnostic player controls.

use crate::schedule::MatchState;
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

#[derive(Default, Clone, Copy)]
pub struct Actions(u8);

impl Actions {
    const JUMP: u8 = 1 << 0;
    const DASH: u8 = 1 << 1;
    const LMB_PRESS: u8 = 1 << 2;
    const SPACE_HELD: u8 = 1 << 3;
    const BOOST_HELD: u8 = 1 << 4;

    fn set(&mut self, bit: u8) {
        self.0 |= bit;
    }

    fn set_flag(&mut self, bit: u8, active: bool) {
        if active {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }

    fn take(&mut self, bit: u8) -> bool {
        let was = (self.0 & bit) != 0;
        self.0 &= !bit;
        was
    }

    pub fn take_jump(&mut self) -> bool {
        self.take(Self::JUMP)
    }

    pub fn take_dash(&mut self) -> bool {
        self.take(Self::DASH)
    }

    pub fn take_lmb(&mut self) -> bool {
        self.take(Self::LMB_PRESS)
    }

    #[must_use]
    pub const fn space_held(self) -> bool {
        (self.0 & Self::SPACE_HELD) != 0
    }

    #[must_use]
    pub const fn boost_held(self) -> bool {
        (self.0 & Self::BOOST_HELD) != 0
    }
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub actions: Actions,
    pub move_axes: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub first_person: bool,
    pub left_shoulder: bool,
}

impl PlayerInput {
    #[must_use]
    pub fn facing(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    pub fn reset_view(&mut self) {
        self.yaw = 0.;
        self.pitch = 0.;
        self.move_axes = Vec3::ZERO;
        self.actions = Actions::default();
    }
}

pub fn read_controls(
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    (motion, scroll): (Res<AccumulatedMouseMotion>, Res<AccumulatedMouseScroll>),
    mut match_state: ResMut<MatchState>,
    mut input: ResMut<PlayerInput>,
    window: Single<&Window>,
    mut cursor: Single<&mut CursorOptions>,
    (mut clock, sequence): (ResMut<Time<Virtual>>, Res<crate::weapon::RipState>),
) {
    let keys = keys.into_inner();
    let mouse = mouse.into_inner();
    let motion = motion.into_inner();
    let lmb = mouse.just_pressed(MouseButton::Left);
    if !window.into_inner().focused {
        match_state.active = false;
        clock.pause();
        input.actions = Actions::default();
        input.move_axes = Vec3::ZERO;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
        return;
    }
    if !match_state.active {
        if lmb {
            match_state.active = true;
            clock.unpause();
            cursor.visible = false;
            cursor.grab_mode = CursorGrabMode::Locked;
        }
        return;
    }
    if sequence.into_inner().active.is_some() {
        input.actions = Actions::default();
        input.move_axes = Vec3::ZERO;
        return;
    }
    // Scroll in to look through the hero's eyes, out to go back over the shoulder.
    let wheel = scroll.into_inner().delta.y;
    if wheel != 0. {
        input.first_person = wheel > 0.;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        input.left_shoulder = !input.left_shoulder;
    }
    input.yaw -= motion.delta.x * 0.0023;
    input.pitch = (input.pitch - motion.delta.y * 0.0023).clamp(-1.18, 1.18);
    let axis = |a, b| f32::from(u8::from(keys.pressed(a))) - f32::from(u8::from(keys.pressed(b)));
    input.move_axes = Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        0.,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    );
    input
        .actions
        .set_flag(Actions::SPACE_HELD, keys.pressed(KeyCode::Space));
    input
        .actions
        .set_flag(Actions::BOOST_HELD, keys.pressed(KeyCode::ShiftLeft));
    if keys.just_pressed(KeyCode::Space) {
        input.actions.set(Actions::JUMP);
    }
    if keys.just_pressed(KeyCode::ShiftLeft) {
        input.actions.set(Actions::DASH);
    }
    if lmb {
        input.actions.set(Actions::LMB_PRESS);
    }
}
