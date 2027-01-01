//! Draw the same stretched arm that the player's hands are tracking.
use super::{CHEST_SOCKET_LOCAL, Monster, MonsterState};
use crate::weapon::RipState;
use bevy::prelude::*;

pub fn animate_monsters(
    rip: Res<RipState>,
    time: Res<Time>,
    monsters: Query<(Entity, &Monster, Option<&super::CrystalKagune>)>,
    mut parts: Query<&mut Transform>,
) {
    let rip = rip.into_inner();
    let t = time.into_inner().elapsed_secs();
    for (entity, m, kagune) in &monsters {
        if let Some(fan) = kagune {
            fan.animate(t, m.state, &mut parts);
        }
        let stride = if m.state == MonsterState::Stalking {
            m.phase.sin() * 0.42
        } else {
            0.
        };
        for (id, sign) in [(m.left_leg, 1.), (m.right_leg, -1.)] {
            if let Ok(mut leg) = parts.get_mut(id) {
                leg.rotation = Quat::from_rotation_x(stride * sign);
            }
        }
        if m.state == MonsterState::Dying {
            if let Some(action) = rip.active.filter(|a| a.victim == entity)
                && let Ok(mut torso) = parts.get_mut(m.torso)
            {
                *torso = action.lean();
            }
            if let Ok(mut core) = parts.get_mut(m.socket_core) {
                core.scale = Vec3::new(0.26, 0.26, 0.16) * (1. + 0.28 * (t * 16.).sin());
            }
            continue;
        }
        if let Some(action) = rip.active.filter(|action| action.victim == entity) {
            if let Ok(mut torso) = parts.get_mut(m.torso) {
                *torso = action.lean();
            }
            if let Ok(mut arm) = parts.get_mut(m.chest_arm_root) {
                *arm = action.attached();
            }
        } else if let Ok(mut arm) = parts.get_mut(m.chest_arm_root) {
            let idle = (t * 2.6 + m.phase).sin();
            let scale = if rip.target == Some(entity) {
                1.06 + 0.04 * (t * 13.).sin()
            } else {
                1.
            };
            *arm = Transform::from_translation(
                CHEST_SOCKET_LOCAL + Vec3::new(0., 0.05 * idle, -0.04 * idle),
            )
            .with_rotation(Quat::from_rotation_x(-0.52 + 0.09 * idle))
            .with_scale(Vec3::splat(scale));
        }
    }
}

/// Omit bystanders between the lens and the action. Their colliders still simulate.
pub fn clear_sightline(
    rig: Res<crate::player::CameraRig>,
    rip: Res<RipState>,
    player: Single<&Transform, With<crate::player::Player>>,
    bodies: Query<&Transform, With<Monster>>,
    mut visuals: Query<(&crate::physics::VisualRoot, &mut Visibility)>,
) {
    let rig = rig.into_inner();
    let rip = rip.into_inner();
    let start = rig.eye;
    let hero = player.into_inner().translation;
    let end = rip.active.map_or(hero, |a| a.focus());
    let segment = end - start;
    let subject_center = rip.active.map(|a| a.point(Vec3::new(0., 0.45, 1.25)));
    for (root, mut visibility) in &mut visuals {
        let Ok(body) = bodies.get(root.owner) else {
            continue;
        };
        let pos = body.translation;
        let along = (pos - start).dot(segment) / segment.length_squared().max(0.001);
        let nearest = start + segment * along.clamp(0., 1.);
        let subject =
            rip.active.is_some_and(|a| a.victim == root.owner) || rip.target == Some(root.owner);
        // Chest claws project well in front of the collision capsule.
        let crowding = subject_center.is_some_and(|center| {
            let claw = body.transform_point(Vec3::new(0., -0.25, -1.95));
            pos.distance(center) < 2.05
                || claw.distance(center) < 1.4
                || claw.distance(nearest) < 1.15
        });
        let blocked = crowding || pos.distance(nearest) < 1.55 || pos.distance(start) < 1.75;
        visibility.set_if_neq(if blocked && !subject {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
