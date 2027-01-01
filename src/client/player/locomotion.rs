//! Player movement, Neo-style crouch charge, 3D flight, graceful landing, and rip approach.

use super::{CameraKick, PLAYER_START, Player, PlayerInput};
use crate::{
    arena::{LIGHT, OFFWHITE, SAND},
    audio::{PlaySfx, Sfx},
    enemy::BlastMonsters,
    physics::{GROUP_MONSTER, GROUP_PLAYER, GROUP_WORLD},
    schedule::MatchState,
    vfx::{SpawnBurst, SpawnLevitate, SpawnShockwave, SpawnTrail},
    weapon::RipState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{
    DashState, FLIGHT_BLAST_RADIUS, FlightInput, FlightPhase, FlightState, FlightTick, STEP,
    SpaceState, vertical_speed,
};

#[derive(Resource)]
pub struct PlayerMotion {
    pub speed: Vec3,
    pub previous: Vec3,
    pub stride: f32,
    pub dash: DashState,
    pub flight: FlightState,
    pub pebble_timer: f32,
    pub prev_trail_pos: Option<Vec3>,
}

impl Default for PlayerMotion {
    fn default() -> Self {
        Self {
            speed: Vec3::ZERO,
            previous: PLAYER_START,
            stride: 0.,
            dash: DashState::default(),
            flight: FlightState::default(),
            pebble_timer: 0.,
            prev_trail_pos: None,
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct LocomotionOutputs<'w> {
    sfx: MessageWriter<'w, PlaySfx>,
    bursts: MessageWriter<'w, SpawnBurst>,
    levitate: MessageWriter<'w, SpawnLevitate>,
    shockwaves: MessageWriter<'w, SpawnShockwave>,
    trails: MessageWriter<'w, SpawnTrail>,
    blasts: MessageWriter<'w, BlastMonsters>,
    kicks: MessageWriter<'w, CameraKick>,
}

fn emit_flight_feedback(
    pos: Vec3,
    right: Vec3,
    tick: FlightTick,
    motion: &mut PlayerMotion,
    out: &mut LocomotionOutputs<'_>,
) {
    if tick.charge_started {
        out.sfx.write(PlaySfx::new(Sfx::Charge, 0.86, 0.88));
        out.levitate.write(SpawnLevitate {
            at: pos.with_y(0.05),
            radius: 2.6,
            count: 10,
        });
        out.shockwaves.write(SpawnShockwave {
            at: pos.with_y(0.05),
            max_radius: 3.4,
            color: OFFWHITE,
            shards: 18,
        });
    }
    if tick.charge_pulse {
        let p = motion.flight.charge_progress();
        out.sfx
            .write(PlaySfx::new(Sfx::Charge, 0.96 + 0.34 * p, 0.96));
        out.shockwaves.write(SpawnShockwave {
            at: pos.with_y(0.06),
            max_radius: 4.2 + 1.8 * p,
            color: LIGHT,
            shards: 22,
        });
        out.kicks.write(CameraKick::new(Vec3::NEG_Y, 0.08, 1.4));
    }
    if motion.flight.is_charging_committed() {
        motion.pebble_timer -= STEP;
        if motion.pebble_timer <= 0. {
            motion.pebble_timer = 0.065;
            out.levitate.write(SpawnLevitate {
                at: pos.with_y(0.04),
                radius: 2.9,
                count: 4,
            });
        }
    } else {
        motion.pebble_timer = 0.;
    }
    if tick.takeoff_boom {
        out.sfx.write(PlaySfx::new(Sfx::Boom, 0.92, 1.25));
        out.kicks.write(CameraKick::new(Vec3::Y, 0.34, 8.5));
        out.shockwaves.write(SpawnShockwave {
            at: pos.with_y(0.08),
            max_radius: 9.5,
            color: LIGHT,
            shards: 28,
        });
        out.shockwaves.write(SpawnShockwave {
            at: pos.with_y(0.06),
            max_radius: 7.0,
            color: OFFWHITE,
            shards: 20,
        });
        out.bursts.write(SpawnBurst {
            at: pos.with_y(0.18),
            normal: Vec3::Y,
            color: SAND,
            count: 32,
            speed: 12.5,
        });
        out.blasts.write(BlastMonsters {
            origin: pos,
            radius: FLIGHT_BLAST_RADIUS,
            force: 22.0,
            lift: 10.5,
        });
    }
    if let Some(impact) = tick.landed_impact {
        let heavy = impact > 13.5;
        out.sfx.write(PlaySfx::new(
            Sfx::Land,
            if heavy { 0.82 } else { 1.04 },
            if heavy { 1.15 } else { 0.82 },
        ));
        out.kicks.write(CameraKick::new(
            Vec3::NEG_Y,
            if heavy { 0.24 } else { 0.11 },
            if heavy { 3.5 } else { 1.2 },
        ));
        out.shockwaves.write(SpawnShockwave {
            at: pos.with_y(0.06),
            max_radius: if heavy { 6.6 } else { 3.2 },
            color: if heavy { OFFWHITE } else { SAND },
            shards: if heavy { 24 } else { 16 },
        });
        out.bursts.write(SpawnBurst {
            at: pos.with_y(0.14),
            normal: Vec3::Y,
            color: SAND,
            count: if heavy { 24 } else { 10 },
            speed: if heavy { 9.5 } else { 5.0 },
        });
        if heavy {
            out.blasts.write(BlastMonsters {
                origin: pos,
                radius: 6.2,
                force: 16.5,
                lift: 7.5,
            });
        }
    }
    if motion.flight.is_flying() {
        let boosted = motion.flight.is_boosted()
            || matches!(motion.flight.phase, FlightPhase::Takeoff { .. });
        if let Some(prev) = motion.prev_trail_pos
            && pos.distance_squared(prev) > 0.04
        {
            let color = if boosted { LIGHT } else { OFFWHITE };
            let width = if boosted { 0.085 } else { 0.045 };
            for side in [-0.42, 0.42] {
                let offset = right * side;
                out.trails.write(SpawnTrail {
                    from: prev + offset,
                    to: pos + offset,
                    color,
                    width,
                });
            }
        }
        motion.prev_trail_pos = Some(pos);
    } else {
        motion.prev_trail_pos = None;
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
        motion.flight.cancel();
        motion.prev_trail_pos = None;
        configure_controller(&mut controller, false);
        motion.speed.x = 0.;
        motion.speed.z = 0.;
        motion.speed.y = vertical_speed(motion.speed.y, grounded, false, STEP);
        let approach = (rip.stand - pose.translation)
            .with_y(0.)
            .clamp_length_max(29. * STEP);
        controller.translation = Some(approach + Vec3::Y * motion.speed.y * STEP);
        return;
    }

    let space = match (input.actions.take_jump(), keys.pressed(KeyCode::Space)) {
        (true, true) => SpaceState::JustPressed,
        (true, false) => SpaceState::Tapped,
        (false, true) => SpaceState::Held,
        (false, false) => SpaceState::Released,
    };
    let look = facing * Quat::from_rotation_x(input.pitch);
    let current_vy = motion.speed.y;
    let flight_tick = motion.flight.step(
        STEP,
        FlightInput {
            space,
            boost_held: keys.pressed(KeyCode::ShiftLeft),
            grounded,
            altitude: (pose.translation.y - PLAYER_START.y).max(0.),
            move_axes: move_input,
            look_forward: look * Vec3::NEG_Z,
            look_right: look * Vec3::X,
        },
        current_vy,
    );
    emit_flight_feedback(
        pose.translation,
        look * Vec3::X,
        flight_tick,
        &mut motion,
        &mut out,
    );
    configure_controller(&mut controller, motion.flight.is_flying());

    let dash_pressed = input.actions.take_dash();
    if dash_pressed && !motion.flight.is_flying() && !motion.flight.is_charging_committed() {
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

    if let Some(vel) = flight_tick.override_vel {
        motion.dash = DashState::default();
        motion.speed = vel;
        controller.translation = Some(motion.speed * STEP);
        return;
    }

    let dash_v = motion.dash.step(STEP);
    let mut max = if keys.pressed(KeyCode::ShiftLeft) {
        9.4 * 1.15
    } else {
        6.4 * 1.15
    };
    if matches!(motion.flight.phase, FlightPhase::Landing { .. }) {
        max *= 0.45;
    }
    let target = move_dir * max;
    let vertical = flight_tick
        .jump_vy
        .unwrap_or_else(|| vertical_speed(motion.speed.y, grounded, false, STEP).max(-22.0));
    motion.speed.y = 0.;
    motion.speed = motion
        .speed
        .move_towards(target, if grounded { 54. * STEP } else { 18. * STEP });
    if grounded && !matches!(motion.flight.phase, FlightPhase::Landing { .. }) {
        motion.stride += motion.speed.length() * 1.9 * STEP;
    }
    motion.speed.y = vertical;

    controller.translation = Some((motion.speed + Vec3::new(dash_v.x, 0., dash_v.y)) * STEP);
}
