//! Select a visible chest near the reticle. Once grabbed, the victim is locked.
use super::RipState;
use crate::{
    enemy::{CHEST_SOCKET_LOCAL, Monster, MonsterState},
    physics::GROUP_WORLD,
    player::{Player, PlayerInput, PlayerMotion},
    schedule::MatchState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::RIP_REACH;

pub fn select(
    mut state: ResMut<RipState>,
    (status, input, motion): (Res<MatchState>, Res<PlayerInput>, Res<PlayerMotion>),
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    monsters: Query<(Entity, &Monster, &Transform)>,
) {
    state.target = None;
    if state.active.is_some()
        || !status.into_inner().active
        || motion.into_inner().flight.blocks_combat()
    {
        return;
    }
    let input = input.into_inner();
    let (physics, hero) = observer;
    let Ok(world) = physics.single() else {
        return;
    };
    let eye = hero.into_inner().translation + Vec3::Y * crate::player::EYES;
    let look = input.facing() * Quat::from_rotation_x(input.pitch) * Vec3::NEG_Z;
    let mut best = f32::NEG_INFINITY;
    for (entity, m, pose) in &monsters {
        if m.state != MonsterState::Stalking {
            continue;
        }
        let delta = pose.transform_point(CHEST_SOCKET_LOCAL) - eye;
        let distance = delta.length();
        if distance > RIP_REACH {
            continue;
        }
        let direction = delta.normalize_or_zero();
        let align = direction.dot(look);
        let score = align * 5. - distance;
        if align < 0.64 || score <= best {
            continue;
        }
        if world
            .cast_ray(
                eye,
                direction,
                distance,
                true,
                QueryFilter::default().groups(CollisionGroups::new(Group::ALL, GROUP_WORLD)),
            )
            .is_some()
        {
            continue;
        }
        best = score;
        state.target = Some(entity);
    }
}
