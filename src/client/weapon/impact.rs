//! Zero-whiff arm collision resolution combining `CollisionEvent::Started` and active Rapier pairs.

use super::{ArmForearm, ArmState, ArmUpper, WeaponState};
use crate::{
    arena::ORANGE,
    audio::{PlaySfx, Sfx},
    enemy::{MONSTER_START_Y, Monster, MonsterState},
    hud::{CombatCallout, HitRegistered},
    player::{CameraKick, PlayerInput},
    schedule::HitstopRequest,
    vfx::SpawnBurst,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::impact_impulse;

#[derive(bevy::ecs::system::SystemParam)]
pub struct ImpactWorld<'w, 's> {
    rapier: ReadRapierContext<'w, 's>,
    forearms: Query<
        'w,
        's,
        (
            &'static mut ArmForearm,
            &'static Transform,
            &'static Velocity,
        ),
    >,
    uppers: Query<
        'w,
        's,
        (&'static ArmUpper, &'static Transform, &'static Velocity),
        Without<ArmForearm>,
    >,
    monsters: Query<
        'w,
        's,
        (
            &'static mut Monster,
            &'static Transform,
            &'static mut LockedAxes,
            &'static mut ExternalImpulse,
        ),
    >,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ImpactOutputs<'w> {
    bursts: MessageWriter<'w, SpawnBurst>,
    sfx: MessageWriter<'w, PlaySfx>,
    kicks: MessageWriter<'w, CameraKick>,
    hitstop: MessageWriter<'w, HitstopRequest>,
    hits: MessageWriter<'w, HitRegistered>,
    callouts: MessageWriter<'w, CombatCallout>,
}

fn collect_impact_pairs(
    weapon: &WeaponState,
    events: &mut MessageReader<CollisionEvent>,
    rapier: &ReadRapierContext<'_, '_>,
) -> Vec<(Entity, Entity)> {
    let mut pairs = Vec::new();
    for event in events.read() {
        if let CollisionEvent::Started(e1, e2, _) = *event {
            pairs.push((e1, e2));
        }
    }
    if weapon.swing_pose.active
        && let Some((_, forearm_id)) = weapon.held_arm
        && let Ok(ctx) = rapier.single()
    {
        for contact in ctx.contact_pairs_with(forearm_id) {
            if contact.has_any_active_contact()
                && let (Some(c1), Some(c2)) = (contact.collider1(), contact.collider2())
            {
                pairs.push((c1, c2));
            }
        }
    }
    pairs
}

fn arm_contact_velocity(
    world: &ImpactWorld<'_, '_>,
    arm_entity: Entity,
    monster_entity: Entity,
    active_swing: bool,
    facing: Quat,
) -> Option<(Vec3, bool, Vec3, Option<Entity>)> {
    if let Ok((forearm, f_pose, f_vel)) = world.forearms.get(arm_entity) {
        if matches!(forearm.state, ArmState::Wielded)
            && !active_swing
            && f_vel.linear.length() < 9.5
        {
            return None;
        }
        if forearm.hit_cooldowns.contains_key(&monster_entity) {
            return None;
        }
        let tip_r = f_pose.rotation * Vec3::new(0., 0.56, 0.);
        let mut tip_v = f_vel.linear + f_vel.angular.cross(tip_r);
        if active_swing && tip_v.length() < 11.5 {
            let fallback = facing * Vec3::NEG_Z;
            tip_v = tip_v.try_normalize().unwrap_or(fallback) * 12.5;
        }
        return Some((
            tip_v,
            matches!(forearm.state, ArmState::Thrown { .. }),
            f_pose.translation + tip_r,
            Some(arm_entity),
        ));
    }
    if let Ok((upper, u_pose, u_vel)) = world.uppers.get(arm_entity) {
        if !matches!(upper.state, ArmState::Thrown { .. }) {
            return None;
        }
        if let Ok((f, _, _)) = world.forearms.get(upper.forearm)
            && f.hit_cooldowns.contains_key(&monster_entity)
        {
            return None;
        }
        return Some((u_vel.linear, true, u_pose.translation, Some(upper.forearm)));
    }
    None
}

pub fn resolve_arm_impacts(
    (input, weapon): (Res<PlayerInput>, Res<WeaponState>),
    mut events: MessageReader<CollisionEvent>,
    mut world: ImpactWorld<'_, '_>,
    mut out: ImpactOutputs<'_>,
) {
    let facing = input.into_inner().facing();
    let weapon = weapon.into_inner();
    let active_swing = weapon.swing_pose.active;
    let pairs = collect_impact_pairs(weapon, &mut events, &world.rapier);

    for (e1, e2) in pairs {
        let (arm_entity, monster_entity) = if world.monsters.contains(e1) {
            (e2, e1)
        } else if world.monsters.contains(e2) {
            (e1, e2)
        } else {
            continue;
        };

        let Some((tip_vel, is_thrown, arm_pos, forearm_id)) =
            arm_contact_velocity(&world, arm_entity, monster_entity, active_swing, facing)
        else {
            continue;
        };

        let Ok((mut m, m_pose, mut locked, mut impulse)) = world.monsters.get_mut(monster_entity)
        else {
            continue;
        };
        if matches!(m.state, MonsterState::BeingRipped) {
            continue;
        }
        let fallback_dir = (m_pose.translation - arm_pos)
            .with_y(0.)
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        let Some(hit) = impact_impulse(tip_vel, fallback_dir, is_thrown) else {
            continue;
        };

        if let Some(fid) = forearm_id
            && let Ok((mut f, _, _)) = world.forearms.get_mut(fid)
        {
            f.hit_cooldowns.insert(monster_entity, 0.28);
        }

        *locked = LockedAxes::empty();
        impulse.impulse += hit.impulse;
        impulse.torque_impulse += hit.torque;
        if !matches!(m.state, MonsterState::Dying { .. }) {
            m.state = MonsterState::Launched { timer: 1.15 };
            m.domino_cooldown = 0.20;
        }

        let normal = (-fallback_dir + Vec3::Y * 0.28).normalize();
        let impact_at = m_pose
            .translation
            .lerp(arm_pos, 0.45)
            .with_y((m_pose.translation.y + 0.25).max(MONSTER_START_Y * 0.6));
        out.bursts.write(SpawnBurst {
            at: impact_at,
            normal,
            color: ORANGE,
            count: 16,
            speed: 8.2 + hit.strength * 3.4,
        });
        out.hits.write(HitRegistered(1));
        out.hitstop.write(HitstopRequest(hit.hitstop));
        out.kicks.write(CameraKick::new(
            -fallback_dir,
            hit.shake,
            2.8 * hit.strength,
        ));
        out.callouts.write(CombatCallout::new(
            if is_thrown { "BULLSEYE!" } else { "SMASH!" },
            0.55,
        ));
        let volume = (0.72 + 0.35 * hit.strength).clamp(0.72, 1.25);
        out.sfx
            .write(PlaySfx::new(Sfx::Hit, 1.0 - 0.14 * hit.strength, volume));
    }
}
