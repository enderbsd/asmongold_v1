//! Reticle and proximity target selection for live alien chest-arms and loose ground arms.

use super::{ArmState, ArmUpper, WeaponState};
use crate::{
    enemy::{CHEST_SOCKET_LOCAL, Monster},
    player::{CameraRig, Player},
};
use bevy::prelude::*;
use combat::RIP_REACH;

pub fn update_targets(
    mut weapon: ResMut<WeaponState>,
    rig: Res<CameraRig>,
    player: Single<&Transform, With<Player>>,
    monsters: Query<(Entity, &Monster, &Transform)>,
    loose_arms: Query<(Entity, &ArmUpper, &Transform)>,
) {
    let rig = rig.into_inner();
    let player_pos = player.into_inner().translation;
    let aim_origin = rig.eye;
    let aim_dir = rig.aim_dir.try_normalize().unwrap_or(Vec3::NEG_Z);

    let mut best_monster = None;
    let mut best_score = f32::MAX;
    for (entity, m, pose) in &monsters {
        if !m.can_be_ripped() {
            continue;
        }
        let chest =
            pose.translation + pose.rotation * (CHEST_SOCKET_LOCAL + Vec3::new(0., 0., -0.58));
        let dist = player_pos.distance(chest);
        if dist > RIP_REACH {
            continue;
        }
        let to_chest = (chest - aim_origin).try_normalize().unwrap_or(aim_dir);
        let align = aim_dir.dot(to_chest);
        if align < 0.48 {
            continue;
        }
        let score = dist - align * 2.4;
        if score < best_score {
            best_score = score;
            best_monster = Some(entity);
        }
    }
    weapon.targeted_monster = best_monster;

    let mut best_loose = None;
    let mut best_loose_score = f32::MAX;
    if weapon.held_arm.is_none() && best_monster.is_none() {
        for (entity, upper, pose) in &loose_arms {
            if !matches!(upper.state, ArmState::Loose | ArmState::Thrown { .. }) {
                continue;
            }
            let dist = player_pos.distance(pose.translation);
            if dist > 3.8 {
                continue;
            }
            let to_arm = (pose.translation - aim_origin)
                .try_normalize()
                .unwrap_or(aim_dir);
            let align = aim_dir.dot(to_arm);
            if align < 0.60 {
                continue;
            }
            let score = dist - align * 2.0;
            if score < best_loose_score {
                best_loose_score = score;
                best_loose = Some(entity);
            }
        }
    }
    weapon.targeted_loose_arm = best_loose;
}
