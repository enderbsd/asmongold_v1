//! Keyboard and mouse input state for player look, movement, camera toggle, and combat actions.

use crate::schedule::MatchState;
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

#[derive(Default, Clone, Copy)]
pub struct Actions(u8);

impl Actions {
    const JUMP: u8 = 1 << 0;
    const DASH: u8 = 1 << 1;
    const LMB_PRESS: u8 = 1 << 2;
    const LMB_HELD: u8 = 1 << 3;
    const RMB_PRESS: u8 = 1 << 4;

    fn set(&mut self, bit: u8, active: bool) {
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

    pub fn take_rmb(&mut self) -> bool {
        self.take(Self::RMB_PRESS)
    }

    #[must_use]
    pub const fn lmb_held(self) -> bool {
        (self.0 & Self::LMB_HELD) != 0
    }
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub actions: Actions,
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
        self.actions = Actions::default();
    }
}

pub fn read_controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut match_state: ResMut<MatchState>,
    mut input: ResMut<PlayerInput>,
    window: Single<&Window>,
    mut cursor: Single<&mut CursorOptions>,
) {
    let keys = keys.into_inner();
    let mouse = mouse.into_inner();
    let motion = motion.into_inner();
    let lmb = mouse.just_pressed(MouseButton::Left);
    let rmb = mouse.just_pressed(MouseButton::Right);
    if !window.into_inner().focused {
        match_state.active = false;
        input.actions = Actions::default();
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
        return;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        input.first_person = !input.first_person;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        input.left_shoulder = !input.left_shoulder;
    }
    if match_state.active {
        input.yaw -= motion.delta.x * 0.0023;
        input.pitch = (input.pitch - motion.delta.y * 0.0023).clamp(-1.18, 1.18);
        if keys.just_pressed(KeyCode::Space) {
            input.actions.set(Actions::JUMP, true);
        }
        if keys.just_pressed(KeyCode::ShiftLeft) {
            input.actions.set(Actions::DASH, true);
        }
        if lmb {
            input.actions.set(Actions::LMB_PRESS, true);
        }
        input
            .actions
            .set(Actions::LMB_HELD, mouse.pressed(MouseButton::Left));
        if rmb {
            input.actions.set(Actions::RMB_PRESS, true);
        }
    } else if lmb {
        match_state.active = true;
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}
