//! Pure fixed-step player physics: ground movement, dash, Neo flight, and rip approach.

use super::{PLAYER_START, Player, PlayerInput};
use crate::{
    events::{DashEvent, FlightEvent},
    physics::{GROUP_MONSTER, GROUP_PLAYER, GROUP_WORLD},
    schedule::MatchState,
    weapon::RipState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{
    DashState, FlightInput, FlightPhase, FlightState, FlightTick, STEP, SpaceState, vertical_speed,
};

#[derive(Resource, Clone, Copy, Debug)]
pub struct MovementConfig {
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub terminal_fall_speed: f32,
    pub landing_speed_scale: f32,
    pub heavy_landing_speed: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            walk_speed: 6.4,
            sprint_speed: 9.4,
            ground_accel: 54.0,
            air_accel: 18.0,
            terminal_fall_speed: 22.0,
            landing_speed_scale: 0.45,
            heavy_landing_speed: 13.5,
        }
    }
}

#[derive(Resource)]
pub struct PlayerMotion {
    pub speed: Vec3,
    pub previous: Vec3,
    pub stride: f32,
    pub dash: DashState,
    pub flight: FlightState,
}

impl Default for PlayerMotion {
    fn default() -> Self {
        Self {
            speed: Vec3::ZERO,
            previous: PLAYER_START,
            stride: 0.,
            dash: DashState::default(),
            flight: FlightState::default(),
        }
    }
}

fn emit_flight_events(
    pos: Vec3,
    tick: FlightTick,
    motion: &PlayerMotion,
    cfg: MovementConfig,
    events: &mut MessageWriter<FlightEvent>,
) {
    if tick.charge_started {
        events.write(FlightEvent::ChargeStarted { at: pos });
    }
    if tick.charge_pulse {
        events.write(FlightEvent::ChargePulse {
            at: pos,
            progress: motion.flight.charge_progress(),
        });
    }
    if tick.takeoff_boom {
        events.write(FlightEvent::TakeoffBoom {
            at: pos,
            radius: motion.flight.config.blast_radius,
        });
    }
    if let Some(impact) = tick.landed_impact {
        events.write(FlightEvent::Landed {
            at: pos,
            impact,
            heavy: impact > cfg.heavy_landing_speed,
        });
    }
}

fn configure_controller(controller: &mut KinematicCharacterController, flying: bool) {
    if flying {
        controller.snap_to_ground = None;
        controller.filter_groups = Some(CollisionGroups::new(GROUP_PLAYER, GROUP_WORLD));
    } else {
        controller.snap_to_ground = Some(CharacterLength::Absolute(0.24));
        controller.filter_groups = Some(CollisionGroups::new(
            GROUP_PLAYER,
            GROUP_WORLD | GROUP_MONSTER,
        ));
    }
}

type PlayerBody<'w, 's> = Single<
    'w,
    's,
    (
        &'static Transform,
        &'static mut KinematicCharacterController,
        Option<&'static KinematicCharacterControllerOutput>,
    ),
    With<Player>,
>;

pub fn step_locomotion(
    (match_state, config, rip): (Res<MatchState>, Res<MovementConfig>, Res<RipState>),
    mut input: ResMut<PlayerInput>,
    mut motion: ResMut<PlayerMotion>,
    (mut flight_events, mut dash_events): (MessageWriter<FlightEvent>, MessageWriter<DashEvent>),
    body: PlayerBody<'_, '_>,
) {
    let (pose, mut controller, contact) = body.into_inner();
    motion.previous = pose.translation;
    if !match_state.into_inner().active {
        return;
    }
    let cfg = *config.into_inner();
    let grounded = contact.is_some_and(|state| state.grounded);
    let facing = input.facing();
    let move_axes = input.move_axes;
    let move_dir = facing * move_axes.normalize_or_zero();
    if let Some(rip) = rip.into_inner().active {
        motion.dash = DashState::default();
        motion.flight.cancel();
        configure_controller(&mut controller, false);
        motion.speed.x = 0.;
        motion.speed.z = 0.;
        motion.speed.y = vertical_speed(motion.speed.y, grounded, false, STEP);
        let approach = (rip.stand - pose.translation)
            .with_y(0.)
            .clamp_length_max(19. * STEP);
        controller.translation = Some(approach + Vec3::Y * motion.speed.y * STEP);
        return;
    }

    let space = match (input.actions.take_jump(), input.actions.space_held()) {
        (true, true) => SpaceState::JustPressed,
        (true, false) => SpaceState::Tapped,
        (false, true) => SpaceState::Held,
        (false, false) => SpaceState::Released,
    };
    let boost_held = input.actions.boost_held();
    let look = facing * Quat::from_rotation_x(input.pitch);
    let current_vy = motion.speed.y;
    let flight_tick = motion.flight.step(
        STEP,
        FlightInput {
            space,
            boost_held,
            grounded,
            altitude: (pose.translation.y - PLAYER_START.y).max(0.),
            move_axes,
            look_forward: look * Vec3::NEG_Z,
            look_right: look * Vec3::X,
        },
        current_vy,
    );
    emit_flight_events(
        pose.translation,
        flight_tick,
        &motion,
        cfg,
        &mut flight_events,
    );
    configure_controller(&mut controller, motion.flight.is_flying());

    if input.actions.take_dash()
        && !motion.flight.is_flying()
        && !motion.flight.is_charging_committed()
    {
        let dash_dir = if move_dir.length_squared() > 0.01 {
            move_dir.xz()
        } else {
            (facing * Vec3::NEG_Z).xz()
        };
        if motion.dash.trigger(dash_dir) {
            dash_events.write(DashEvent {
                at: pose.translation,
                dir: dash_dir,
            });
        }
    }

    if let Some(vel) = flight_tick.override_vel {
        motion.dash = DashState::default();
        motion.speed = vel;
        controller.translation = Some(motion.speed * STEP);
        return;
    }

    let dash_v = motion.dash.step(STEP);
    let mut max = if boost_held {
        cfg.sprint_speed
    } else {
        cfg.walk_speed
    };
    if matches!(motion.flight.phase, FlightPhase::Landing { .. }) {
        max *= cfg.landing_speed_scale;
    }
    let target = move_dir * max;
    let vertical = flight_tick.jump_vy.unwrap_or_else(|| {
        vertical_speed(motion.speed.y, grounded, false, STEP).max(-cfg.terminal_fall_speed)
    });
    let accel = if grounded {
        cfg.ground_accel
    } else {
        cfg.air_accel
    };
    motion.speed.y = 0.;
    motion.speed = motion.speed.move_towards(target, accel * STEP);
    if grounded && !matches!(motion.flight.phase, FlightPhase::Landing { .. }) {
        motion.stride += motion.speed.length() * 1.9 * STEP;
    }
    motion.speed.y = vertical;
    controller.translation = Some((motion.speed + Vec3::new(dash_v.x, 0., dash_v.y)) * STEP);
}
