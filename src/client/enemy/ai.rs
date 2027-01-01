//! Steer the living crowd toward the player and handle flight knockback physics.
use super::{BlastMonsters, Monster, MonsterState};
use crate::{
    arena::SAND,
    audio::{PlaySfx, Sfx},
    player::{CameraKick, Player, PlayerMotion},
    schedule::MatchState,
    vfx::SpawnBurst,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use bevy_rapier3d::prelude::*;
use combat::{STEP, blitz_knockback, radial_knockback};

#[derive(SystemParam)]
pub struct KnockbackOutputs<'w> {
    bursts: MessageWriter<'w, SpawnBurst>,
    kicks: MessageWriter<'w, CameraKick>,
    sfx: MessageWriter<'w, PlaySfx>,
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
    state: Res<MatchState>,
    motion: Res<PlayerMotion>,
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut blasts: MessageReader<BlastMonsters>,
    mut monsters: MonsterPhysics<'_, '_>,
    mut out: KnockbackOutputs<'_>,
) {
    if !state.into_inner().active {
        blasts.clear();
        return;
    }
    let motion = motion.into_inner();
    let hero = player.into_inner().translation;
    for blast in blasts.read() {
        for (mut m, pose, mut vel, mut axes) in &mut monsters {
            if matches!(m.state, MonsterState::BeingRipped | MonsterState::Dying) {
                continue;
            }
            if let Some((linear, angular)) = radial_knockback(
                blast.origin,
                pose.translation,
                blast.radius,
                blast.force,
                blast.lift,
            ) {
                m.state = MonsterState::Knocked { timer: 1.35 };
                vel.linear = linear;
                vel.angular = angular;
                *axes = LockedAxes::empty();
            }
        }
    }

    if !motion.flight.is_flying() || motion.speed.length_squared() < 56. {
        return;
    }
    let mut hit_any = false;
    for (mut m, pose, mut vel, mut axes) in &mut monsters {
        if m.state != MonsterState::Stalking {
            continue;
        }
        let delta = pose.translation - hero;
        if delta.xz().length() > 1.65 || delta.y.abs() > 2.05 {
            continue;
        }
        let (linear, angular) = blitz_knockback(hero, motion.speed, pose.translation);
        m.state = MonsterState::Knocked { timer: 1.45 };
        vel.linear = linear;
        vel.angular = angular;
        *axes = LockedAxes::empty();
        out.bursts.write(SpawnBurst {
            at: pose.translation,
            normal: motion.speed.normalize_or_zero(),
            color: SAND,
            count: 14,
            speed: 9.0,
        });
        hit_any = true;
    }
    if hit_any {
        out.kicks.write(CameraKick::new(
            -motion.speed.normalize_or_zero(),
            0.16,
            2.2,
        ));
        out.sfx.write(PlaySfx::new(Sfx::Dash, 0.78, 1.05));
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
