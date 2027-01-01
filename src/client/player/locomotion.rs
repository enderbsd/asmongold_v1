//! Player movement and approach to a locked grip.

use super::{CameraKick, PLAYER_START, Player, PlayerInput};
use crate::{
    arena::SAND,
    audio::{PlaySfx, Sfx},
    schedule::MatchState,
    vfx::SpawnBurst,
    weapon::RipState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{DashState, STEP, vertical_speed};

#[derive(Resource)]
pub struct PlayerMotion {
    pub speed: Vec3,
    pub previous: Vec3,
    pub stride: f32,
    pub dash: DashState,
}

impl Default for PlayerMotion {
    fn default() -> Self {
        Self {
            speed: Vec3::ZERO,
            previous: PLAYER_START,
            stride: 0.,
            dash: DashState::default(),
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct LocomotionOutputs<'w> {
    sfx: MessageWriter<'w, PlaySfx>,
    bursts: MessageWriter<'w, SpawnBurst>,
    kicks: MessageWriter<'w, CameraKick>,
}

pub fn step_locomotion(
    match_state: Res<MatchState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut input: ResMut<PlayerInput>,
    mut motion: ResMut<PlayerMotion>,
    rip: Res<RipState>,
    mut out: LocomotionOutputs<'_>,
    body: Single<
        (
            &Transform,
            &mut KinematicCharacterController,
            Option<&KinematicCharacterControllerOutput>,
        ),
        With<Player>,
    >,
) {
    let (pose, mut controller, contact) = body.into_inner();
    motion.previous = pose.translation;
    if !match_state.into_inner().active {
        return;
    }
    let grounded = contact.is_some_and(|state| state.grounded);
    let keys = keys.into_inner();
    let axis = |a, b| f32::from(u8::from(keys.pressed(a))) - f32::from(u8::from(keys.pressed(b)));
    let move_input = Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        0.,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    );
    let facing = input.facing();
    let move_dir = facing * move_input.normalize_or_zero();
    if let Some(rip) = rip.into_inner().active {
        motion.dash = DashState::default();
        motion.speed.x = 0.;
        motion.speed.z = 0.;
        motion.speed.y = vertical_speed(motion.speed.y, grounded, false, STEP);
        let approach = (rip.stand - pose.translation)
            .with_y(0.)
            .clamp_length_max(19. * STEP);
        controller.translation = Some(approach + Vec3::Y * motion.speed.y * STEP);
        return;
    }
    if input.actions.take_dash() {
        let dash_dir = if move_dir.length_squared() > 0.01 {
            move_dir.xz()
        } else {
            (facing * Vec3::NEG_Z).xz()
        };
        if motion.dash.trigger(dash_dir) {
            out.kicks.write(CameraKick::fov_only(4.5));
            out.sfx.write(PlaySfx::new(Sfx::Dash, 0.96, 0.92));
            out.bursts.write(SpawnBurst {
                at: pose.translation.with_y(0.14),
                normal: Vec3::new(-dash_dir.x, 0.45, -dash_dir.y).normalize(),
                color: SAND,
                count: 8,
                speed: 5.5,
            });
        }
    }
    let dash_v = motion.dash.step(STEP);

    let max = if keys.pressed(KeyCode::ShiftLeft) {
        9.4
    } else {
        6.4
    };
    let target = move_dir * max;
    let jump = input.actions.take_jump();
    let vertical = vertical_speed(motion.speed.y, grounded, jump, STEP);
    motion.speed.y = 0.;
    motion.speed = motion
        .speed
        .move_towards(target, if grounded { 54. * STEP } else { 18. * STEP });
    if grounded {
        motion.stride += motion.speed.length() * 1.9 * STEP;
    }
    motion.speed.y = vertical;

    controller.translation = Some((motion.speed + Vec3::new(dash_v.x, 0., dash_v.y)) * STEP);
}
