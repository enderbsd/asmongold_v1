//! Weapon combat step, throw/pickup, overhead shockwave slam, PD arm driver, and claw trails.

use super::{
    ArmForearm, ArmSegment, ArmState, ArmUpper, CombatOutputs, CombatWorld, WeaponState, rip, spawn,
};
use crate::{
    arena::{ICHOR, Kit, ORANGE, YELLOW},
    audio::{PlaySfx, Sfx},
    enemy::MonsterState,
    hud::{CombatCallout, HitRegistered},
    physics::{GROUP_HELD_ARM, GROUP_MONSTER, GROUP_WORLD},
    player::{CameraKick, CameraRig, Player, PlayerInput, PlayerMotion},
    schedule::{HitstopRequest, MatchState},
    vfx::{SpawnBurst, SpawnShockwave, SpawnTrail},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{MONSTER_MASS, SLAM_RADIUS, STEP, SwingKind, pd_track_velocity};

fn handle_throw_or_pickup(
    rig: &CameraRig,
    motion: &PlayerMotion,
    weapon: &mut WeaponState,
    world: &mut CombatWorld<'_, '_>,
    out: &mut CombatOutputs<'_>,
    aim_dir: Vec3,
) -> bool {
    if let Some(pair) = weapon.held_arm.take() {
        weapon.combo.cancel();
        let throw_dir = (rig.aim_point - (rig.eye + aim_dir * 0.6))
            .try_normalize()
            .unwrap_or(aim_dir);
        let throw_vel = throw_dir * 26. + Vec3::Y * 4.5 + motion.speed * 0.35;
        let spin_axis = Vec3::Y.cross(throw_dir).try_normalize().unwrap_or(Vec3::X);
        spawn::release_arm_to_world(
            &mut world.uppers,
            &mut world.forearms,
            pair,
            ArmState::Thrown { grace: 0.95 },
            throw_vel,
            spin_axis * 19. + Vec3::Y * 6.,
        );
        out.kicks.write(CameraKick::new(-throw_dir, 0.16, 3.0));
        out.sfx.write(PlaySfx::new(Sfx::Throw, 0.96, 1.0));
        return true;
    }
    if let Some(upper_id) = weapon.targeted_loose_arm
        && let Ok((mut u, mut ug, mut ucg, _)) = world.uppers.get_mut(upper_id)
    {
        let forearm_id = u.forearm;
        let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
        u.state = ArmState::Wielded;
        ug.0 = 0.;
        *ucg = held_groups;
        if let Ok((mut f, mut fg, mut fcg, _)) = world.forearms.get_mut(forearm_id) {
            f.state = ArmState::Wielded;
            fg.0 = 0.38;
            *fcg = held_groups;
        }
        weapon.held_arm = Some((upper_id, forearm_id));
        weapon.prev_grip_target = None;
        out.sfx.write(PlaySfx::new(Sfx::Grab, 1.05, 0.9));
        return true;
    }
    false
}

fn trigger_overhead_slam(
    facing: Quat,
    world: &mut CombatWorld<'_, '_>,
    out: &mut CombatOutputs<'_>,
) {
    let forward = facing * Vec3::NEG_Z;
    let slam_at = (world.player.translation + forward * 2.1).with_y(0.14);
    out.rings.write(SpawnShockwave {
        at: slam_at,
        max_radius: SLAM_RADIUS,
        color: ORANGE,
    });
    out.bursts.write(SpawnBurst {
        at: slam_at + Vec3::Y * 0.25,
        normal: Vec3::Y,
        color: ORANGE,
        count: 22,
        speed: 10.0,
    });
    let launched = rip::apply_radial_blast(world, slam_at, None, SLAM_RADIUS, 16.5, 11.2);
    if launched > 0 {
        out.hits.write(HitRegistered(launched));
        out.hitstop.write(HitstopRequest(0.082));
        out.callouts.write(CombatCallout::new("PLUME SLAM!", 0.65));
    } else {
        out.hitstop.write(HitstopRequest(0.042));
    }
    out.kicks
        .write(CameraKick::new(Vec3::NEG_Y - forward * 0.4, 0.30, 5.5));
    out.sfx.write(PlaySfx::new(Sfx::Slam, 0.95, 1.15));
}

pub fn combat_step(
    mut commands: Commands,
    (match_state, input, motion, weapon): (
        ResMut<MatchState>,
        ResMut<PlayerInput>,
        ResMut<PlayerMotion>,
        ResMut<WeaponState>,
    ),
    (rig, kit): (Res<CameraRig>, Res<Kit>),
    mut world: CombatWorld<'_, '_>,
    mut out: CombatOutputs<'_>,
) {
    let match_state = match_state.into_inner();
    if !match_state.active {
        return;
    }
    let rig = rig.into_inner();
    let kit = kit.into_inner();
    let input = input.into_inner();
    let motion = motion.into_inner();
    let weapon = weapon.into_inner();
    let aim_dir = rig.aim_dir.try_normalize().unwrap_or(Vec3::NEG_Z);

    let lmb_pressed = input.actions.take_lmb();
    let rmb_pressed = input.actions.take_rmb();
    let lmb_held = input.actions.lmb_held();

    let mut rip_ctx = rip::RipContext {
        match_state,
        weapon,
        motion,
        kit,
        aim_dir,
    };
    if rip::advance_rip(&mut commands, &mut rip_ctx, &mut world, &mut out) {
        return;
    }

    let wants_rip = (rmb_pressed && weapon.targeted_monster.is_some())
        || (lmb_pressed && weapon.held_arm.is_none() && weapon.targeted_monster.is_some());
    if wants_rip && rip::try_start_rip(input, motion, weapon, &mut world, &mut out, aim_dir) {
        return;
    }

    if rmb_pressed && handle_throw_or_pickup(rig, motion, weapon, &mut world, &mut out, aim_dir) {
        return;
    }

    let has_arm = weapon.held_arm.is_some();
    let tick = weapon.combo.step(STEP, has_arm, lmb_pressed, lmb_held);
    weapon.swing_pose = tick.pose;

    if tick.slam_impact && has_arm {
        trigger_overhead_slam(input.facing(), &mut world, &mut out);
    }

    if let Some(kind) = tick.started {
        let forward = input.facing() * Vec3::NEG_Z;
        motion.lunge_vel += forward
            * if kind == SwingKind::Overhead {
                6.2
            } else {
                4.8
            };
        match kind {
            SwingKind::Shove => {
                out.sfx.write(PlaySfx::new(Sfx::Dash, 1.12, 0.75));
                let player_pos = world.player.translation;
                for (_, mut m, pose, _, mut impulse) in &mut world.monsters {
                    if !m.is_live() {
                        continue;
                    }
                    let diff = (pose.translation - player_pos).with_y(0.);
                    let dir = diff.try_normalize().unwrap_or(forward);
                    if diff.length() < 2.8 && dir.dot(forward) > 0.45 {
                        impulse.impulse += (dir * 9.5 + Vec3::Y * 1.8) * MONSTER_MASS;
                        if matches!(m.state, MonsterState::Windup { .. }) {
                            m.state = MonsterState::Stalking;
                        }
                    }
                }
            }
            SwingKind::Forehand | SwingKind::Backhand | SwingKind::Overhead => {
                let pitch = if kind == SwingKind::Overhead {
                    0.76
                } else {
                    0.94
                };
                out.sfx.write(PlaySfx::new(Sfx::Whoosh, pitch, 1.0));
            }
        }
    }
}

pub fn drive_wielded_arm(
    (input, rig): (Res<PlayerInput>, Res<CameraRig>),
    mut weapon: ResMut<WeaponState>,
    player: Single<&Transform, (With<Player>, Without<ArmSegment>)>,
    mut uppers: Query<(&ArmUpper, &Transform, &mut Velocity), Without<ArmForearm>>,
    mut forearms: Query<(&mut ArmForearm, &mut Velocity), Without<ArmUpper>>,
) {
    let input = input.into_inner();
    let rig = rig.into_inner();

    for (mut forearm, _) in &mut forearms {
        forearm.fresh_timer = (forearm.fresh_timer - STEP).max(0.);
        for cd in forearm.hit_cooldowns.values_mut() {
            *cd = (*cd - STEP).max(0.);
        }
        forearm.hit_cooldowns.retain(|_, cd| *cd > 0.);
        if let ArmState::Thrown { ref mut grace } = forearm.state {
            *grace -= STEP;
            if *grace <= 0. {
                forearm.state = ArmState::Loose;
            }
        }
    }

    let Some((upper_id, forearm_id)) = weapon.held_arm else {
        weapon.prev_grip_target = None;
        return;
    };
    let Ok((_, upper_pose, mut upper_vel)) = uppers.get_mut(upper_id) else {
        weapon.held_arm = None;
        return;
    };

    let player_pos = player.into_inner().translation;
    let aim_quat = if rig.inside {
        rig.camera_rot
    } else {
        let shoulder = player_pos + Vec3::Y * 0.44;
        let to_aim = (rig.aim_point - shoulder)
            .try_normalize()
            .unwrap_or(input.facing() * Vec3::NEG_Z);
        Transform::from_translation(shoulder)
            .looking_to(to_aim, Vec3::Y)
            .rotation
    };

    let anchor = if rig.inside {
        rig.eye + aim_quat * Vec3::new(0.0, -0.22, -0.10)
    } else {
        player_pos + Vec3::Y * 0.44
    };

    let pose = weapon.swing_pose;
    let target_pos = anchor + aim_quat * pose.grip_offset;
    let target_rot = aim_quat * pose.grip_rotation;
    let target_vel = weapon.prev_grip_target.map_or(Vec3::ZERO, |prev| {
        ((target_pos - prev) / STEP).clamp_length_max(32.)
    });
    weapon.prev_grip_target = Some(target_pos);

    let (linvel, angvel) = pd_track_velocity(
        upper_pose.translation,
        upper_pose.rotation,
        target_pos,
        target_rot,
        target_vel,
    );
    upper_vel.linear = linvel;
    upper_vel.angular = angvel;

    if pose.active
        && let Ok((_, mut fvel)) = forearms.get_mut(forearm_id)
    {
        let whip = target_vel * 0.42;
        fvel.linear = (fvel.linear + whip * (9. * STEP)).clamp_length_max(46.);
    }
}

pub fn emit_claw_trails(
    (match_state, weapon): (Res<MatchState>, Res<WeaponState>),
    mut trails: MessageWriter<SpawnTrail>,
    mut forearms: Query<(&mut ArmForearm, &Transform, &Velocity)>,
) {
    if !match_state.into_inner().active {
        return;
    }
    let weapon = weapon.into_inner();
    let active_swing = weapon.swing_pose.active;

    for (mut forearm, pose, vel) in &mut forearms {
        let tip = pose.translation + pose.rotation * Vec3::new(0., 0.68, 0.);
        let prev = forearm.prev_tip.replace(tip);
        let speed = vel.linear.length() + vel.angular.length() * 0.5;
        let show = (matches!(forearm.state, ArmState::Wielded) && (active_swing || speed > 12.))
            || matches!(forearm.state, ArmState::Thrown { .. });
        if !show {
            continue;
        }
        let Some(from) = prev else {
            continue;
        };
        let color = if forearm.fresh_timer > 0. {
            ICHOR
        } else if weapon.combo.active == Some(SwingKind::Overhead) {
            YELLOW
        } else {
            ORANGE
        };
        trails.write(SpawnTrail {
            from,
            to: tip,
            color,
            width: if active_swing { 0.16 } else { 0.11 },
        });
    }
}
