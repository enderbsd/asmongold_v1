//! Proportional-derivative arm tracking, melee impact scaling, and radial shockwave impulses.

use crate::{HIT_MIN_SPEED, MONSTER_MASS};
use bevy_math::{Quat, Vec3};

const K_POS: f32 = 28.;
const MAX_LIN_SPEED: f32 = 38.;
const K_ROT: f32 = 22.;
const MAX_ANG_SPEED: f32 = 28.;

/// Clamped proportional-derivative velocity solver driving a dynamic rigid body toward a target pose.
#[must_use]
pub fn pd_track_velocity(
    current_pos: Vec3,
    current_rot: Quat,
    target_pos: Vec3,
    target_rot: Quat,
    target_vel: Vec3,
) -> (Vec3, Vec3) {
    let lin_err = target_pos - current_pos;
    let linvel = (lin_err * K_POS + target_vel).clamp_length_max(MAX_LIN_SPEED);

    let mut dq = target_rot.normalize() * current_rot.normalize().conjugate();
    if dq.w < 0. {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    let angvel = if angle > 1e-4 && axis.is_finite() {
        (axis * (angle * K_ROT)).clamp_length_max(MAX_ANG_SPEED)
    } else {
        Vec3::ZERO
    };
    (linvel, angvel)
}

#[derive(Clone, Copy, Debug)]
pub struct ImpactImpulse {
    pub impulse: Vec3,
    pub torque: Vec3,
    pub hitstop: f32,
    pub shake: f32,
    pub strength: f32,
}

/// Compute heavy physics knockback impulse and combat feedback from a forearm or thrown-arm impact.
#[must_use]
pub fn impact_impulse(tip_vel: Vec3, fallback_dir: Vec3, is_thrown: bool) -> Option<ImpactImpulse> {
    let speed = tip_vel.length();
    if speed < HIT_MIN_SPEED {
        return None;
    }
    let dir = tip_vel
        .with_y(0.)
        .try_normalize()
        .or_else(|| fallback_dir.with_y(0.).try_normalize())
        .unwrap_or(Vec3::NEG_Z);
    let intensity = ((speed - HIT_MIN_SPEED) / 15.).clamp(0.30, 1.8);
    let mult = if is_thrown { 1.28 } else { 1.0 };
    let horiz = (12.5 + 15.0 * intensity) * mult;
    let lift = (5.8 + 4.8 * intensity) * mult;
    let impulse = (dir * horiz + Vec3::Y * lift) * MONSTER_MASS;
    let spin_axis = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
    let torque = (spin_axis * (7.5 + 6.0 * intensity) + Vec3::Y * (3.0 * intensity)) * MONSTER_MASS;
    let hitstop = (0.050 + 0.028 * intensity.min(1.2)).clamp(0.050, 0.084);
    let shake = (0.12 + 0.16 * intensity.min(1.3)).clamp(0.12, 0.34);
    Some(ImpactImpulse {
        impulse,
        torque,
        hitstop,
        shake,
        strength: intensity.clamp(0.30, 1.6),
    })
}

/// Distance-attenuated radial shockwave launch impulse for overhead slams and rip snaps.
#[must_use]
pub fn radial_blast_impulse(
    origin: Vec3,
    target: Vec3,
    radius: f32,
    force: f32,
    lift: f32,
) -> Option<(Vec3, Vec3)> {
    let offset = (target - origin).with_y(0.);
    let dist = offset.length();
    if dist > radius {
        return None;
    }
    let dir = offset.try_normalize().unwrap_or(Vec3::NEG_Z);
    let falloff = 1. - 0.55 * (dist / radius.max(0.01));
    let impulse = (dir * (force * falloff) + Vec3::Y * (lift * falloff)) * MONSTER_MASS;
    let spin_axis = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
    let torque = (spin_axis * (8.5 * falloff) + Vec3::Y * (3.2 * falloff)) * MONSTER_MASS;
    Some((impulse, torque))
}
