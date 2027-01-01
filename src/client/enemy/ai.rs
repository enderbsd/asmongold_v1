//! Steer the living crowd toward the player and handle event-driven flight knockback physics.
use super::{Monster, MonsterState};
use crate::{
    events::{BlitzHitEvent, FlightEvent},
    player::{Player, PlayerMotion},
    schedule::MatchState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{STEP, blitz_knockback, radial_knockback};

#[derive(Resource, Clone, Copy, Debug)]
pub struct EnemyConfig {
    pub takeoff_blast_force: f32,
    pub takeoff_blast_lift: f32,
    pub landing_blast_radius: f32,
    pub landing_blast_force: f32,
    pub landing_blast_lift: f32,
    pub blitz_min_speed_sq: f32,
    pub blitz_radius_xz: f32,
    pub blitz_radius_y: f32,
    pub blast_knocked_time: f32,
    pub blitz_knocked_time: f32,
}

impl Default for EnemyConfig {
    fn default() -> Self {
        Self {
            takeoff_blast_force: 22.0,
            takeoff_blast_lift: 10.5,
            landing_blast_radius: 6.2,
            landing_blast_force: 16.5,
            landing_blast_lift: 7.5,
            blitz_min_speed_sq: 56.0,
            blitz_radius_xz: 1.65,
            blitz_radius_y: 2.05,
            blast_knocked_time: 1.35,
            blitz_knocked_time: 1.45,
        }
    }
}

type MonsterPhysics<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Monster,
        &'static mut Transform,
        &'static mut Velocity,
        &'static mut LockedAxes,
    ),
>;

pub fn apply_flight_knockback(
    (state, motion, config): (Res<MatchState>, Res<PlayerMotion>, Res<EnemyConfig>),
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut flight_events: MessageReader<FlightEvent>,
    mut blitz_events: MessageWriter<BlitzHitEvent>,
    mut monsters: MonsterPhysics<'_, '_>,
) {
    if !state.into_inner().active {
        flight_events.clear();
        return;
    }
    let motion = motion.into_inner();
    let cfg = *config.into_inner();
    let hero = player.into_inner().translation;

    for ev in flight_events.read() {
        let blast = match *ev {
            FlightEvent::TakeoffBoom { at, radius } => {
                Some((at, radius, cfg.takeoff_blast_force, cfg.takeoff_blast_lift))
            }
            FlightEvent::Landed {
                at, heavy: true, ..
            } => Some((
                at,
                cfg.landing_blast_radius,
                cfg.landing_blast_force,
                cfg.landing_blast_lift,
            )),
            _ => None,
        };
        let Some((origin, radius, force, lift)) = blast else {
            continue;
        };
        for (mut m, pose, mut vel, mut axes) in &mut monsters {
            if matches!(m.state, MonsterState::BeingRipped | MonsterState::Dying) {
                continue;
            }
            if let Some((linear, angular)) =
                radial_knockback(origin, pose.translation, radius, force, lift)
            {
                m.state = MonsterState::Knocked {
                    timer: cfg.blast_knocked_time,
                };
                vel.linear = linear;
                vel.angular = angular;
                *axes = LockedAxes::empty();
            }
        }
    }

    if !motion.flight.is_flying() || motion.speed.length_squared() < cfg.blitz_min_speed_sq {
        return;
    }
    let dir = motion.speed.normalize_or_zero();
    for (mut m, pose, mut vel, mut axes) in &mut monsters {
        if m.state != MonsterState::Stalking {
            continue;
        }
        let delta = pose.translation - hero;
        if delta.xz().length() > cfg.blitz_radius_xz || delta.y.abs() > cfg.blitz_radius_y {
            continue;
        }
        let (linear, angular) = blitz_knockback(hero, motion.speed, pose.translation);
        m.state = MonsterState::Knocked {
            timer: cfg.blitz_knocked_time,
        };
        vel.linear = linear;
        vel.angular = angular;
        *axes = LockedAxes::empty();
        blitz_events.write(BlitzHitEvent {
            at: pose.translation,
            dir,
        });
    }
}

pub fn step_ai(
    state: Res<MatchState>,
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut monsters: MonsterPhysics<'_, '_>,
) {
    if !state.into_inner().active {
        return;
    }
    let hero = player.into_inner().translation;
    for (mut m, mut pose, mut vel, mut axes) in &mut monsters {
        match m.state {
            MonsterState::Knocked { mut timer } => {
                timer -= STEP;
                let settled = timer <= 0. && vel.linear.length() < 2.2 && pose.translation.y < 1.95;
                if settled || timer < -2.2 {
                    *axes = LockedAxes::ROTATION_LOCKED_X | LockedAxes::ROTATION_LOCKED_Z;
                    pose.rotation = Quat::from_rotation_y(m.yaw);
                    vel.angular = Vec3::ZERO;
                    m.state = MonsterState::Stalking;
                } else {
                    m.state = MonsterState::Knocked { timer };
                }
            }
            MonsterState::Stalking => {
                let offset = (hero - pose.translation).with_y(0.);
                let dir = offset.normalize_or_zero();
                let distance = offset.length();
                let angle = (-dir.x).atan2(-dir.z) - m.yaw;
                m.yaw += angle
                    .sin()
                    .atan2(angle.cos())
                    .clamp(-3.8 * STEP, 3.8 * STEP);
                pose.rotation = Quat::from_rotation_y(m.yaw);
                vel.angular = Vec3::ZERO;
                let flank = ((distance - 2.8) / 6.5).clamp(0., 0.62);
                let toward =
                    (dir + Vec3::new(-dir.z, 0., dir.x) * m.flank * flank).normalize_or_zero();
                let desired = toward * ((distance - 3.6) * 3.8).clamp(-3.0, m.speed);
                vel.linear.x += (desired.x - vel.linear.x) * 8.5 * STEP;
                vel.linear.z += (desired.z - vel.linear.z) * 8.5 * STEP;
                m.phase += vel.linear.xz().length() * 2.1 * STEP;
            }
            MonsterState::BeingRipped | MonsterState::Dying => {}
        }
    }
}
