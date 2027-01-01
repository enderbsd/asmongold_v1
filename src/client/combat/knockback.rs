//! Pure deterministic knockback velocity math for flight blasts and high-speed blitzes.

use bevy_math::Vec3;

/// Radial blast `(linear_vel, angular_vel)` for sonic-boom takeoff and heavy superhero landings.
#[must_use]
pub fn radial_knockback(
    origin: Vec3,
    target: Vec3,
    radius: f32,
    force: f32,
    lift: f32,
) -> Option<(Vec3, Vec3)> {
    let delta = (target - origin).with_y(0.);
    let dist = delta.length();
    if dist > radius {
        return None;
    }
    let falloff = (1. - dist / radius).clamp(0.25, 1.);
    let dir = delta.try_normalize().unwrap_or(Vec3::Z);
    let linear = dir * (force * falloff) + Vec3::Y * (lift * falloff);
    let angular = Vec3::Y.cross(dir) * (9.5 * falloff) + Vec3::Y * (3.2 * falloff);
    Some((linear, angular))
}

/// Directional blitz `(linear_vel, angular_vel)` when the flying hero plows into a monster.
#[must_use]
pub fn blitz_knockback(hero_pos: Vec3, hero_vel: Vec3, target_pos: Vec3) -> (Vec3, Vec3) {
    let speed = hero_vel.length().max(12.);
    let forward = hero_vel.try_normalize().unwrap_or(Vec3::NEG_Z);
    let side = (target_pos - hero_pos).with_y(0.).normalize_or_zero();
    let dir = (forward * 0.72 + side * 0.55).normalize_or_zero();
    let linear = dir * (speed * 0.85 + 8.0) + Vec3::Y * 7.5;
    let angular = Vec3::Y.cross(dir) * 11.0 + Vec3::Y * 4.5;
    (linear, angular)
}
