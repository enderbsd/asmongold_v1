//! Articulated hero body and world-space first-person gauntlets synchronized to swings and rips.

use super::{CameraRig, Player, PlayerInput, PlayerMotion};
use crate::{
    arena::{BLUE, INK, Kit, LIGHT, OFFWHITE, STEEL, YELLOW},
    weapon::WeaponState,
};
use bevy::{light::NotShadowCaster, prelude::*};
use combat::{RipPhase, SwingKind, rip_phase};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Actor {
    Hero,
    Hands,
}

#[derive(Clone, Copy)]
enum Part {
    Body,
    Torso,
    Fist,
    Upper,
    Lower,
    Leg,
}

#[derive(Component)]
pub struct Joint {
    actor: Actor,
    part: Part,
    side: f32,
}

fn joint(c: &mut Commands, parent: Option<Entity>, actor: Actor, part: Part, side: f32) -> Entity {
    let mut entity = c.spawn((
        Joint { actor, part, side },
        Transform::default(),
        Visibility::Inherited,
    ));
    if let Some(parent) = parent {
        entity.insert(ChildOf(parent));
    }
    entity.id()
}

fn armor(c: &mut Commands, kit: &Kit, parent: Entity, suit: u32, trim: u32) {
    let mut piece = |mesh, color, pos: [f32; 3], scale: [f32; 3]| {
        c.spawn((
            kit.part(
                mesh,
                color,
                Transform::from_translation(pos.into()).with_scale(scale.into()),
            ),
            ChildOf(parent),
        ));
    };
    piece(&kit.stone, INK, [0., 0.16, 0.], [0.255, 0.37, 0.18]);
    piece(&kit.cube, suit, [0., 0.32, 0.], [0.49, 0.32, 0.37]);
    piece(&kit.cube, STEEL, [0., 0.03, 0.], [0.435, 0.095, 0.34]);
    piece(&kit.cube, trim, [0., 0.04, 0.17], [0.16, 0.07, 0.025]);
    piece(&kit.cube, INK, [0., 0.32, 0.20], [0.26, 0.31, 0.085]);
    for y in [0.26, 0.32, 0.38] {
        piece(&kit.cube, LIGHT, [0., y, 0.247], [0.155, 0.024, 0.015]);
    }
    piece(&kit.cube, trim, [0., 0.32, -0.195], [0.28, 0.08, 0.027]);
    piece(&kit.cylinder, trim, [0., 0.51, 0.], [0.245, 0.105, 0.23]);
    piece(
        &kit.stone,
        OFFWHITE,
        [0., 0.72, -0.02],
        [0.226, 0.236, 0.236],
    );
    piece(&kit.cube, INK, [0., 0.713, -0.201], [0.348, 0.153, 0.112]);
    piece(&kit.cube, LIGHT, [0., 0.725, -0.261], [0.259, 0.032, 0.012]);
    piece(&kit.cube, suit, [0., 0.73, 0.2], [0.18, 0.1, 0.044]);
    for s in [-1., 1.] {
        piece(
            &kit.cube,
            INK,
            [s * 0.208, 0.714, -0.015],
            [0.064, 0.17, 0.135],
        );
        piece(&kit.cube, trim, [s * 0.24, 0.73, -0.015], [0.02, 0.1, 0.07]);
        piece(
            &kit.stone,
            suit,
            [s * 0.304, 0.388, 0.],
            [0.15, 0.154, 0.165],
        );
        piece(
            &kit.cube,
            OFFWHITE,
            [s * 0.195, 0.344, 0.189],
            [0.049, 0.26, 0.024],
        );
    }
}

fn fist(c: &mut Commands, kit: &Kit, parent: Entity, actor: Actor, side: f32, suit: u32) {
    let fist = joint(c, Some(parent), actor, Part::Fist, side);
    for (mesh, paint, at, size) in [
        (&kit.cube, suit, [0., 0., 0.], [0.22, 0.20, 0.22]),
        (
            &kit.stone,
            INK,
            [-0.10 * side, -0.035, 0.02],
            [0.07, 0.085, 0.105],
        ),
        (&kit.cube, OFFWHITE, [0., -0.065, 0.095], [0.20, 0.15, 0.10]),
        (&kit.cube, INK, [0., -0.088, 0.15], [0.20, 0.15, 0.05]),
        (&kit.cube, OFFWHITE, [0., 0.02, 0.145], [0.095, 0.04, 0.034]),
    ] {
        let mut e = c.spawn((
            kit.part(
                mesh,
                paint,
                Transform::from_translation(at.into()).with_scale(size.into()),
            ),
            ChildOf(fist),
        ));
        if actor == Actor::Hands {
            e.insert(NotShadowCaster);
        }
    }
    if actor == Actor::Hands {
        c.spawn((
            kit.part(
                &kit.cube,
                STEEL,
                Transform::from_xyz(0., -0.20, 0.27)
                    .with_scale(Vec3::new(0.16, 0.16, 0.38))
                    .with_rotation(Quat::from_rotation_x(0.65)),
            ),
            ChildOf(fist),
            NotShadowCaster,
        ));
    }
}

pub fn spawn_hero_rig(mut commands: Commands, kit: Res<Kit>) {
    let kit = kit.into_inner();
    let (suit, trim) = (BLUE, YELLOW);
    for actor in [Actor::Hero, Actor::Hands] {
        let root = joint(&mut commands, None, actor, Part::Body, 0.);
        let upper_parent = if actor == Actor::Hero {
            let torso = joint(&mut commands, Some(root), actor, Part::Torso, 0.);
            armor(&mut commands, kit, torso, suit, trim);
            torso
        } else {
            root
        };
        for side in [-1., 1.] {
            fist(&mut commands, kit, upper_parent, actor, side, suit);
            if actor == Actor::Hands {
                continue;
            }
            for part in [Part::Upper, Part::Lower] {
                let id = joint(&mut commands, Some(upper_parent), actor, part, side);
                commands.spawn((
                    kit.part(
                        &kit.cube,
                        INK,
                        Transform::from_scale(Vec3::new(0.156, 1., 0.155)),
                    ),
                    ChildOf(id),
                ));
                commands.spawn((
                    kit.part(
                        &kit.cube,
                        suit,
                        Transform::from_scale(Vec3::new(0.165, 0.55, 0.165)),
                    ),
                    ChildOf(id),
                ));
            }
            let leg = joint(&mut commands, Some(root), actor, Part::Leg, side);
            for (paint, pos, scale) in [
                (INK, [0., -0.38, 0.], [0.184, 0.76, 0.18]),
                (suit, [0., -0.25, 0.], [0.215, 0.32, 0.218]),
                (STEEL, [0., -0.475, -0.059], [0.183, 0.15, 0.194]),
                (OFFWHITE, [0., -0.74, -0.058], [0.227, 0.185, 0.351]),
                (INK, [0., -0.845, -0.058], [0.239, 0.055, 0.359]),
            ] {
                commands.spawn((
                    kit.part(
                        &kit.cube,
                        paint,
                        Transform::from_translation(pos.into()).with_scale(scale.into()),
                    ),
                    ChildOf(leg),
                ));
            }
        }
    }
}

fn limb(a: Vec3, b: Vec3) -> Transform {
    let line = b - a;
    let dir = line.try_normalize().unwrap_or(Vec3::Y);
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
        .with_scale(Vec3::new(1., line.length() + 0.06, 1.))
}

fn hand_target(
    side: f32,
    motion: &PlayerMotion,
    weapon: &WeaponState,
    is_fp: bool,
) -> (Vec3, Quat) {
    let sway = motion.stride.sin() * side;
    if let Some(rip) = weapon.rip {
        let (phase, u) = rip_phase(rip.progress);
        let reach = match phase {
            RipPhase::Clamp => 0.4 + 0.6 * u,
            RipPhase::Tug => 1.0 - 0.52 * u,
            RipPhase::Snap => 0.48 - 0.24 * u,
        };
        let tremor = if phase == RipPhase::Clamp {
            0.01
        } else {
            (rip.progress * 54.).sin() * 0.036 * side
        };
        let base = if is_fp {
            Vec3::new(
                side * (0.16 + tremor),
                -0.16 - 0.08 * (1. - reach),
                -0.46 - 0.38 * reach,
            )
        } else {
            Vec3::new(
                side * (0.17 + tremor),
                0.42 - 0.06 * (1. - reach),
                -0.42 - 0.52 * reach,
            )
        };
        return (base, Quat::from_rotation_y(-side * 0.28));
    }

    let pose = weapon.swing_pose;
    if weapon.held_arm.is_some() {
        let two_hand = weapon.combo.active == Some(SwingKind::Overhead);
        if side > 0. {
            let offset = if is_fp {
                Vec3::new(0., -0.22, -0.10) + pose.grip_offset * 0.72
            } else {
                Vec3::new(0., 0.44, 0.) + pose.grip_offset * 0.78
            };
            return (offset, pose.grip_rotation);
        }
        if two_hand {
            let offset = if is_fp {
                Vec3::new(-0.12, -0.28, -0.10) + pose.grip_offset * 0.68
            } else {
                Vec3::new(-0.12, 0.38, 0.04) + pose.grip_offset * 0.74
            };
            return (offset, pose.grip_rotation);
        }
        let counter = if is_fp {
            Vec3::new(-0.36 - pose.torso_yaw * 0.16, -0.32 + 0.015 * sway, -0.44)
        } else {
            Vec3::new(
                -0.40 - pose.torso_yaw * 0.20,
                0.30 + 0.02 * sway,
                -0.28 + pose.torso_yaw * 0.18,
            )
        };
        return (counter, Quat::from_rotation_y(-0.24));
    }

    let shove = if weapon.combo.active == Some(SwingKind::Shove) {
        pose.lunge
    } else {
        0.
    };
    if is_fp {
        (
            Vec3::new(
                side * (0.32 - 0.14 * shove),
                -0.29 + 0.10 * shove + 0.014 * sway,
                -0.48 - 0.34 * shove,
            ),
            Quat::from_rotation_y(side * 0.22),
        )
    } else {
        (
            Vec3::new(
                side * (0.33 - 0.14 * shove),
                0.42 + 0.08 * shove,
                -0.42 - 0.46 * shove,
            ),
            Quat::from_rotation_y(side * 0.2),
        )
    }
}

fn joint_pose(joint: &Joint, motion: &PlayerMotion, weapon: &WeaponState) -> Transform {
    let side = joint.side;
    let sway = motion.stride.sin() * side;
    if joint.actor == Actor::Hands {
        let (pos, rot) = hand_target(side, motion, weapon, true);
        return Transform::from_translation(pos)
            .with_rotation(rot)
            .with_scale(Vec3::splat(0.76));
    }
    if matches!(joint.part, Part::Torso) {
        let rip_lean = weapon.rip.map_or(0., |r| match rip_phase(r.progress) {
            (RipPhase::Clamp, u) => -0.26 * u,
            (RipPhase::Tug, u) => -0.26 + 0.62 * u,
            (RipPhase::Snap, u) => 0.36 * (1. - u),
        });
        let dash_lean = if motion.dash.active() { -0.34 } else { 0. };
        let twist = weapon.swing_pose.torso_yaw;
        let pitch = weapon.swing_pose.torso_pitch + rip_lean + dash_lean;
        return Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, twist, pitch, 0.));
    }
    let shoulder = Vec3::new(side * 0.314, 0.38, -0.04);
    let (fist_pos, fist_rot) = hand_target(side, motion, weapon, false);
    let elbow = (shoulder + fist_pos) * 0.5 + Vec3::new(side * 0.16, -0.18, 0.06);
    match joint.part {
        Part::Fist => Transform::from_translation(fist_pos).with_rotation(fist_rot),
        Part::Upper => limb(shoulder, elbow),
        Part::Lower => limb(elbow, fist_pos),
        Part::Leg => Transform::from_xyz(side * 0.159, -0.015, 0.).with_rotation(Quat::from_euler(
            EulerRot::XYZ,
            0.32 * sway + side * 0.14,
            0.,
            side * 0.08,
        )),
        Part::Body | Part::Torso => Transform::default(),
    }
}

pub fn animate_hero_rig(
    (input, motion, weapon, rig): (
        Res<PlayerInput>,
        Res<PlayerMotion>,
        Res<WeaponState>,
        Res<CameraRig>,
    ),
    time: Res<Time<Fixed>>,
    player: Single<&Transform, With<Player>>,
    mut joints: Query<(&Joint, &mut Transform, &mut Visibility), Without<Player>>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let weapon = weapon.into_inner();
    let rig = rig.into_inner();
    let hero = motion.previous.lerp(
        player.into_inner().translation,
        time.into_inner().overstep_fraction(),
    );
    let inside = rig.inside;
    for (joint, mut transform, mut visibility) in &mut joints {
        if !matches!(joint.part, Part::Body) {
            *transform = joint_pose(joint, motion, weapon);
            continue;
        }
        *visibility = if (joint.actor == Actor::Hands) == inside {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if joint.actor == Actor::Hero {
            *transform = Transform::from_translation(hero).with_rotation(input.facing());
        } else {
            *transform = Transform::from_translation(rig.eye).with_rotation(rig.camera_rot);
        }
    }
}
