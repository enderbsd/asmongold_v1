//! Steer the living crowd toward the player, leaving room for the grip.
use super::{Monster, MonsterState};
use crate::{player::Player, schedule::MatchState};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::STEP;

pub fn step_ai(
    state: Res<MatchState>,
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut monsters: Query<(&mut Monster, &mut Transform, &mut Velocity)>,
) {
    if !state.into_inner().active {
        return;
    }
    let hero = player.into_inner().translation;
    for (mut m, mut pose, mut vel) in &mut monsters {
        if m.state != MonsterState::Stalking {
            continue;
        }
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
        let toward = (dir + Vec3::new(-dir.z, 0., dir.x) * m.flank * flank).normalize_or_zero();
        let desired = toward * ((distance - 3.6) * 3.8).clamp(-3.0, m.speed);
        vel.linear.x += (desired.x - vel.linear.x) * 8.5 * STEP;
        vel.linear.z += (desired.z - vel.linear.z) * 8.5 * STEP;
        m.phase += vel.linear.xz().length() * 2.1 * STEP;
    }
}
