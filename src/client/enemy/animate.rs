//! Procedural animation for alien brute legs, center chest-arm states, and chest socket pulse.

use super::{CHEST_SOCKET_LOCAL, Monster, MonsterState, SWIPE_TIME, WINDUP_TIME};
use crate::weapon::WeaponState;
use bevy::prelude::*;
use combat::{RipPhase, rip_phase};

pub fn animate_monsters(
    weapon: Res<WeaponState>,
    time: Res<Time>,
    monsters: Query<(Entity, &Monster)>,
    mut parts: Query<&mut Transform>,
) {
    let weapon = weapon.into_inner();
    let t = time.into_inner().elapsed_secs();
    let rip_progress = weapon.rip.as_ref().map(|r| (r.monster, r.progress));

    for (entity, m) in &monsters {
        let stride = if matches!(m.state, MonsterState::Stalking) {
            m.phase.sin()
        } else {
            0.
        };
        if let Ok(mut leg) = parts.get_mut(m.left_leg) {
            leg.rotation = Quat::from_rotation_x(0.42 * stride);
        }
        if let Ok(mut leg) = parts.get_mut(m.right_leg) {
            leg.rotation = Quat::from_rotation_x(-0.42 * stride);
        }

        if let Ok(mut arm) = parts.get_mut(m.chest_arm_root) {
            let targeted = weapon.targeted_monster == Some(entity) && m.can_be_ripped();
            let base_scale = if targeted {
                1.10 + 0.07 * (t * 13.).sin()
            } else {
                1.0
            };
            match m.state {
                MonsterState::Windup { timer } => {
                    let u = 1. - (timer / WINDUP_TIME).clamp(0., 1.);
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.24 * u, 0.16 * u);
                    arm.rotation = Quat::from_euler(EulerRot::YXZ, 0.58 * u, 0.72 * u, 0.);
                    arm.scale = Vec3::splat(base_scale * (1. + 0.14 * u));
                }
                MonsterState::Swiping { timer, .. } => {
                    let u = 1. - (timer / SWIPE_TIME).clamp(0., 1.);
                    let sweep = (u * std::f32::consts::PI).sin();
                    arm.translation =
                        CHEST_SOCKET_LOCAL + Vec3::new(0., -0.08 * sweep, -0.50 * sweep);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, -1.25 * (u - 0.5), -0.40 * sweep, 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
                MonsterState::BeingRipped => {
                    let p = rip_progress
                        .filter(|(id, _)| *id == entity)
                        .map_or(0., |(_, prog)| prog);
                    let (phase, u) = rip_phase(p);
                    let stretch = match phase {
                        RipPhase::Clamp => 0.12 * u,
                        RipPhase::Tug => 0.12 + 0.65 * u,
                        RipPhase::Snap => 0.77 + 0.25 * u,
                    };
                    let amp = if phase == RipPhase::Clamp {
                        0.02
                    } else {
                        0.065 * stretch
                    };
                    let jitter = Vec3::new(
                        (t * 82.).sin() * amp,
                        (t * 96.).cos() * amp,
                        -0.62 * stretch,
                    );
                    arm.translation = CHEST_SOCKET_LOCAL + jitter;
                    arm.rotation = Quat::from_rotation_x(-0.22 * stretch);
                    arm.scale = Vec3::new(
                        1. - 0.16 * stretch,
                        1. - 0.16 * stretch,
                        1. + 0.72 * stretch,
                    );
                }
                _ => {
                    let idle = (t * 2.6 + m.phase).sin();
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.05 * idle, -0.04 * idle);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, 0.14 * idle, 0.09 * idle.abs(), 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
            }
        }

        if let Ok(mut core) = parts.get_mut(m.socket_core) {
            core.scale = if m.has_arm {
                Vec3::new(0.16, 0.16, 0.09)
            } else {
                let pulse = 1. + 0.28 * (t * 16.).sin();
                Vec3::new(0.26 * pulse, 0.26 * pulse, 0.16)
            };
        }
    }
}
