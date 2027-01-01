//! Monster-to-monster domino knockback collisions when launched or dying bodies slam into peers.

use super::{Monster, MonsterState};
use crate::{
    arena::ORANGE,
    audio::{PlaySfx, Sfx},
    hud::{CombatCallout, HitRegistered},
    player::CameraKick,
    vfx::SpawnBurst,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{DOMINO_MIN_SPEED, MONSTER_MASS};

#[derive(bevy::ecs::system::SystemParam)]
pub struct DominoOutputs<'w> {
    bursts: MessageWriter<'w, SpawnBurst>,
    sfx: MessageWriter<'w, PlaySfx>,
    kicks: MessageWriter<'w, CameraKick>,
    hits: MessageWriter<'w, HitRegistered>,
    callouts: MessageWriter<'w, CombatCallout>,
}

pub fn resolve_domino_collisions(
    mut events: MessageReader<CollisionEvent>,
    mut out: DominoOutputs<'_>,
    mut monsters: Query<(
        &mut Monster,
        &Transform,
        &Velocity,
        &mut LockedAxes,
        &mut ExternalImpulse,
    )>,
) {
    let mut hits: Vec<(Entity, Vec3, Vec3)> = Vec::new();
    for event in events.read() {
        let CollisionEvent::Started(a, b, _) = *event else {
            continue;
        };
        let Ok([(ma, ta, va, _, _), (mb, tb, vb, _, _)]) = monsters.get_many([a, b]) else {
            continue;
        };
        let a_flying = matches!(
            ma.state,
            MonsterState::Launched { .. } | MonsterState::Dying { .. }
        );
        let b_flying = matches!(
            mb.state,
            MonsterState::Launched { .. } | MonsterState::Dying { .. }
        );
        if a_flying
            && !b_flying
            && mb.domino_cooldown <= 0.
            && va.linear.length() >= DOMINO_MIN_SPEED
        {
            let dir = (tb.translation - ta.translation)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::NEG_Z);
            hits.push((b, dir * va.linear.length().min(20.), tb.translation));
        } else if b_flying
            && !a_flying
            && ma.domino_cooldown <= 0.
            && vb.linear.length() >= DOMINO_MIN_SPEED
        {
            let dir = (ta.translation - tb.translation)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::NEG_Z);
            hits.push((a, dir * vb.linear.length().min(20.), ta.translation));
        }
    }

    for (victim, carry_vel, at) in hits {
        if let Ok((mut m, _, _, mut locked, mut impulse)) = monsters.get_mut(victim) {
            if matches!(
                m.state,
                MonsterState::Dying { .. } | MonsterState::BeingRipped
            ) {
                continue;
            }
            let dir = carry_vel.with_y(0.).try_normalize().unwrap_or(Vec3::NEG_Z);
            let speed = carry_vel.length();
            *locked = LockedAxes::empty();
            m.state = MonsterState::Launched { timer: 1.05 };
            m.domino_cooldown = 0.45;
            impulse.impulse += (dir * (speed * 0.95 + 7.5) + Vec3::Y * 5.2) * MONSTER_MASS;
            let spin = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
            impulse.torque_impulse += spin * (MONSTER_MASS * 7.2);

            out.bursts.write(SpawnBurst {
                at: at + Vec3::Y * 0.45,
                normal: -dir,
                color: ORANGE,
                count: 10,
                speed: 7.2,
            });
            out.sfx.write(PlaySfx::new(Sfx::Domino, 0.92, 0.92));
            out.hits.write(HitRegistered(1));
            out.callouts.write(CombatCallout::new("DOMINO!", 0.60));
            out.kicks.write(CameraKick::new(-dir, 0.10, 1.0));
        }
    }
}
