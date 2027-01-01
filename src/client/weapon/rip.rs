//! Three-phase theatrical chest-arm rip execution (Clamp → Tug → Snap + radial crowd blast).

use super::{ArmState, CombatOutputs, CombatWorld, RipState, WeaponState, spawn};
use crate::{
    arena::{ICHOR, Kit},
    audio::{PlaySfx, Sfx},
    enemy::{CHEST_SOCKET_LOCAL, MonsterState},
    hud::{CombatCallout, HitRegistered},
    player::{CameraKick, PlayerInput, PlayerMotion},
    schedule::{HitstopRequest, MatchState},
    vfx::{SpawnBurst, SpawnShockwave},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{
    MONSTER_MASS, RIP_BLAST_RADIUS, RIP_DURATION, RipPhase, STEP, SwingPose, radial_blast_impulse,
    rip_phase, rip_time_scale,
};

pub fn apply_radial_blast(
    world: &mut CombatWorld<'_, '_>,
    origin: Vec3,
    exclude: Option<Entity>,
    radius: f32,
    force: f32,
    lift: f32,
) -> u16 {
    let mut launched = 0_u16;
    for (entity, mut m, pose, mut locked, mut impulse) in &mut world.monsters {
        if exclude == Some(entity) || matches!(m.state, MonsterState::BeingRipped) {
            continue;
        }
        let Some((lin, torq)) = radial_blast_impulse(origin, pose.translation, radius, force, lift)
        else {
            continue;
        };
        *locked = LockedAxes::empty();
        impulse.impulse += lin;
        impulse.torque_impulse += torq;
        if !matches!(m.state, MonsterState::Dying { .. }) {
            m.state = MonsterState::Launched { timer: 1.2 };
            m.domino_cooldown = 0.25;
            launched = launched.saturating_add(1);
        }
    }
    launched
}

pub struct RipContext<'a> {
    pub match_state: &'a mut MatchState,
    pub weapon: &'a mut WeaponState,
    pub motion: &'a mut PlayerMotion,
    pub kit: &'a Kit,
    pub aim_dir: Vec3,
}

fn finish_rip_snap(
    commands: &mut Commands,
    ctx: &mut RipContext<'_>,
    world: &mut CombatWorld<'_, '_>,
    out: &mut CombatOutputs<'_>,
    monster_id: Entity,
) {
    let player_pos = world.player.translation;
    let mut blast_origin = None;
    if let Ok((_, mut m, pose, mut locked, mut impulse)) = world.monsters.get_mut(monster_id) {
        let socket_world = pose.translation + pose.rotation * CHEST_SOCKET_LOCAL;
        let away = (pose.translation - player_pos)
            .with_y(0.)
            .try_normalize()
            .unwrap_or(ctx.aim_dir);

        // Ripping the center chest-arm kills the alien immediately.
        m.has_arm = false;
        m.state = MonsterState::Dying { timer: 3.0 };
        *locked = LockedAxes::empty();
        let spin = Vec3::Y.cross(away).try_normalize().unwrap_or(Vec3::X);
        impulse.impulse += (away * 18.5 + Vec3::Y * 8.4) * MONSTER_MASS;
        impulse.torque_impulse += (spin * 11.5 + Vec3::Y * 4.8) * MONSTER_MASS;
        ctx.match_state.remaining = ctx.match_state.remaining.saturating_sub(1);

        if let Ok(mut vis) = world.vis.get_mut(m.chest_arm_root) {
            *vis = Visibility::Hidden;
        }
        commands.entity(m.arm_target).despawn();
        out.bursts.write(SpawnBurst {
            at: socket_world,
            normal: -away,
            color: ICHOR,
            count: 24,
            speed: 10.5,
        });
        out.rings.write(SpawnShockwave {
            at: socket_world.with_y(0.14),
            max_radius: RIP_BLAST_RADIUS,
            color: ICHOR,
        });

        let spawn_rot = Quat::from_rotation_arc(Vec3::Y, (-away + Vec3::Y * 0.45).normalize());
        let pair = spawn::spawn_physics_arm(commands, ctx.kit, socket_world, spawn_rot, m.palette);
        ctx.weapon.held_arm = Some(pair);
        ctx.weapon.prev_grip_target = Some(socket_world);
        out.hitstop.write(HitstopRequest(0.090));
        out.kicks.write(CameraKick::new(-away, 0.30, 7.5));
        out.callouts.write(CombatCallout::new("RIPPED!", 0.80));
        out.sfx.write(PlaySfx::new(Sfx::Rip, 0.96, 1.15));
        blast_origin = Some(socket_world);
    }

    if let Some(origin) = blast_origin {
        let extras =
            apply_radial_blast(world, origin, Some(monster_id), RIP_BLAST_RADIUS, 15.0, 6.8);
        out.hits.write(HitRegistered(1 + extras));
    }
}

pub fn advance_rip(
    commands: &mut Commands,
    ctx: &mut RipContext<'_>,
    world: &mut CombatWorld<'_, '_>,
    out: &mut CombatOutputs<'_>,
) -> bool {
    let Some(mut rip) = ctx.weapon.rip else {
        ctx.match_state.rip_time_scale = 1.0;
        return false;
    };
    let player_pos = world.player.translation;
    rip.progress += STEP / RIP_DURATION;
    if rip.progress >= 1.0 {
        ctx.weapon.rip = None;
        ctx.match_state.rip_time_scale = 1.0;
        finish_rip_snap(commands, ctx, world, out, rip.monster);
        return true;
    }

    ctx.match_state.rip_time_scale = rip_time_scale(rip.progress);
    let (phase, _) = rip_phase(rip.progress);
    if let Ok((_, _, pose, _, _)) = world.monsters.get(rip.monster) {
        let to_m = (pose.translation - player_pos).with_y(0.);
        if phase == RipPhase::Clamp && to_m.length() > 2.05 {
            ctx.motion.lunge_vel = to_m.try_normalize().unwrap_or(ctx.aim_dir) * 10.5;
        }
        if phase == RipPhase::Tug {
            rip.spark_timer -= STEP;
            if rip.spark_timer <= 0. {
                rip.spark_timer = 0.085;
                let socket = pose.translation + pose.rotation * CHEST_SOCKET_LOCAL;
                let dir = (player_pos - pose.translation)
                    .with_y(0.25)
                    .try_normalize()
                    .unwrap_or(Vec3::Y);
                out.bursts.write(SpawnBurst {
                    at: socket,
                    normal: dir,
                    color: ICHOR,
                    count: 5,
                    speed: 5.5,
                });
            }
        }
    }

    ctx.weapon.rip = Some(rip);
    ctx.weapon.swing_pose = SwingPose::guard();
    true
}

pub fn try_start_rip(
    input: &PlayerInput,
    motion: &mut PlayerMotion,
    weapon: &mut WeaponState,
    world: &mut CombatWorld<'_, '_>,
    out: &mut CombatOutputs<'_>,
    aim_dir: Vec3,
) -> bool {
    let Some(target_entity) = weapon.targeted_monster else {
        return false;
    };
    let Ok((_, mut m, pose, _, _)) = world.monsters.get_mut(target_entity) else {
        return false;
    };
    if !m.can_be_ripped() {
        return false;
    }
    if let Some(old_pair) = weapon.held_arm.take() {
        let toss = input.facing() * Vec3::new(-5.0, 3.0, -2.5);
        spawn::release_arm_to_world(
            &mut world.uppers,
            &mut world.forearms,
            old_pair,
            ArmState::Loose,
            toss,
            Vec3::new(3.5, 5.5, -4.),
        );
    }
    weapon.combo.cancel();
    m.state = MonsterState::BeingRipped;
    weapon.rip = Some(RipState {
        monster: target_entity,
        progress: 0.,
        spark_timer: 0.06,
    });
    let player_pos = world.player.translation;
    let to_m = (pose.translation - player_pos)
        .with_y(0.)
        .try_normalize()
        .unwrap_or(aim_dir);
    if pose.translation.distance(player_pos) > 2.0 {
        motion.lunge_vel += to_m * 11.5;
    }
    out.sfx.write(PlaySfx::new(Sfx::Grab, 0.92, 1.0));
    true
}
