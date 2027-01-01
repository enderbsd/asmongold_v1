//! Alien brute AI state machine: stalking, telegraphed swipes, ragdoll recovery, and dissolution.

use super::{MONSTER_START_Y, Monster, MonsterState, SWIPE_TIME, WINDUP_TIME};
use crate::{
    arena::MONSTER_PALETTES,
    player::{CameraKick, Player, PlayerMotion},
    schedule::MatchState,
    vfx::SpawnBurst,
    weapon::WeaponState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{EDGE, MONSTER_MASS, STEP};

fn shortest_angle(from: f32, to: f32) -> f32 {
    let mut diff = (to - from) % std::f32::consts::TAU;
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    } else if diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    diff
}

fn step_stalking(
    m: &mut Monster,
    pose: &mut Transform,
    vel: &mut Velocity,
    dir: Vec3,
    dist: f32,
    desired_yaw: f32,
) {
    let delta = shortest_angle(m.yaw, desired_yaw);
    m.yaw += delta.clamp(-3.8 * STEP, 3.8 * STEP);
    pose.rotation = Quat::from_rotation_y(m.yaw);
    vel.angular = Vec3::ZERO;

    let right = Vec3::new(-dir.z, 0., dir.x);
    let flank_weight = ((dist - 2.8) / 6.5).clamp(0., 0.62);
    let move_dir = (dir + right * (m.flank * flank_weight))
        .try_normalize()
        .unwrap_or(dir);
    let desired = if dist > 2.0 {
        move_dir * m.speed
    } else {
        Vec3::ZERO
    };
    vel.linear.x += (desired.x - vel.linear.x) * (8.5 * STEP).min(1.);
    vel.linear.z += (desired.z - vel.linear.z) * (8.5 * STEP).min(1.);
    m.phase += vel.linear.xz().length() * 2.1 * STEP;

    if m.has_arm && dist < 3.4 && delta.abs() < 0.72 {
        m.state = MonsterState::Windup { timer: WINDUP_TIME };
    }
}

#[derive(Clone, Copy)]
struct PlayerContext {
    pos: Vec3,
    invulnerable: bool,
}

struct MonsterBody<'a> {
    pose: &'a mut Transform,
    vel: &'a mut Velocity,
    locked: &'a mut LockedAxes,
    impulse: &'a mut ExternalImpulse,
}

fn step_single(
    m: &mut Monster,
    body: &mut MonsterBody<'_>,
    player: PlayerContext,
    motion: &mut PlayerMotion,
    kicks: &mut MessageWriter<CameraKick>,
) -> bool {
    let to_player = (player.pos - body.pose.translation).with_y(0.);
    let dist = to_player.length();
    let dir = to_player.try_normalize().unwrap_or(Vec3::NEG_Z);
    let desired_yaw = (-dir.x).atan2(-dir.z);

    match m.state {
        MonsterState::Stalking => step_stalking(m, body.pose, body.vel, dir, dist, desired_yaw),
        MonsterState::Windup { ref mut timer } => {
            *timer -= STEP;
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-2.8 * STEP, 2.8 * STEP);
            body.pose.rotation = Quat::from_rotation_y(m.yaw);
            body.vel.linear.x *= 0.86;
            body.vel.linear.z *= 0.86;
            body.vel.angular = Vec3::ZERO;
            if *timer <= 0. {
                let lunge = body.pose.rotation * Vec3::NEG_Z * 7.8;
                body.vel.linear.x = lunge.x;
                body.vel.linear.z = lunge.z;
                m.state = MonsterState::Swiping {
                    timer: SWIPE_TIME,
                    hit_player: false,
                };
            }
        }
        MonsterState::Swiping {
            ref mut timer,
            ref mut hit_player,
        } => {
            *timer -= STEP;
            body.vel.linear.x *= 0.92;
            body.vel.linear.z *= 0.92;
            body.vel.angular = Vec3::ZERO;
            if !*hit_player && !player.invulnerable && *timer < 0.30 && *timer > 0.10 && dist < 2.45
            {
                let forward = body.pose.rotation * Vec3::NEG_Z;
                if forward.dot(dir) > 0.35 {
                    *hit_player = true;
                    motion.knockback += dir * 10.5 + Vec3::Y * 1.6;
                    kicks.write(CameraKick::new(dir, 0.20, 2.0));
                }
            }
            if *timer <= 0. {
                m.state = MonsterState::Stalking;
            }
        }
        MonsterState::BeingRipped => {
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-9. * STEP, 9. * STEP);
            body.pose.rotation = Quat::from_rotation_y(m.yaw);
            body.vel.linear.x *= 0.68;
            body.vel.linear.z *= 0.68;
            body.vel.angular = Vec3::ZERO;
            if dist > 2.15 {
                body.impulse.impulse += dir * (MONSTER_MASS * 3.0 * STEP);
            }
        }
        MonsterState::Launched { ref mut timer } => {
            *timer -= STEP;
            let settled =
                body.vel.linear.length() < 2.6 && body.pose.translation.y < MONSTER_START_Y + 0.65;
            if *timer <= 0. && (settled || *timer < -1.1) {
                *body.locked = LockedAxes::ROTATION_LOCKED_X | LockedAxes::ROTATION_LOCKED_Z;
                m.yaw = desired_yaw;
                body.pose.rotation = Quat::from_rotation_y(m.yaw);
                body.pose.translation.y = body.pose.translation.y.max(MONSTER_START_Y);
                body.vel.angular = Vec3::ZERO;
                m.state = MonsterState::Stalking;
            }
        }
        MonsterState::Dying { ref mut timer } => {
            *timer -= STEP;
            if *timer <= 0. {
                return true;
            }
        }
    }
    false
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct AiFeedback<'w> {
    bursts: MessageWriter<'w, SpawnBurst>,
    kicks: MessageWriter<'w, CameraKick>,
}

pub fn step_ai(
    mut commands: Commands,
    (match_state, weapon): (Res<MatchState>, Res<WeaponState>),
    motion: ResMut<PlayerMotion>,
    mut feedback: AiFeedback<'_>,
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut monsters: Query<(
        Entity,
        &mut Monster,
        &mut Transform,
        &mut Velocity,
        &mut LockedAxes,
        &mut ExternalImpulse,
    )>,
) {
    if !match_state.into_inner().active {
        for (_, _, _, mut vel, _, _) in &mut monsters {
            vel.linear = Vec3::ZERO;
            vel.angular = Vec3::ZERO;
        }
        return;
    }
    let player_ctx = PlayerContext {
        pos: player.into_inner().translation,
        invulnerable: weapon.into_inner().rip.is_some() || motion.invuln_timer > 0.,
    };
    let limit = EDGE - 1.3;
    let motion = motion.into_inner();

    for (entity, m, mut pose, mut vel, mut locked, mut impulse) in &mut monsters {
        let m = m.into_inner();
        m.domino_cooldown = (m.domino_cooldown - STEP).max(0.);
        let mut body = MonsterBody {
            pose: &mut pose,
            vel: &mut vel,
            locked: &mut locked,
            impulse: &mut impulse,
        };
        if step_single(m, &mut body, player_ctx, motion, &mut feedback.kicks) {
            feedback.bursts.write(SpawnBurst {
                at: pose.translation,
                normal: Vec3::Y,
                color: MONSTER_PALETTES[m.palette].0,
                count: 16,
                speed: 8.0,
            });
            commands.entity(entity).despawn();
            continue;
        }
        if pose.translation.x.abs() > limit {
            pose.translation.x = pose.translation.x.clamp(-limit, limit);
            vel.linear.x = -vel.linear.x * 0.4;
        }
        if pose.translation.z.abs() > limit {
            pose.translation.z = pose.translation.z.clamp(-limit, limit);
            vel.linear.z = -vel.linear.z * 0.4;
        }
    }
}
