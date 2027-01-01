//! Articulated hero and first-person gauntlets track the same world-space grip.

use super::{CameraRig, Player, PlayerInput, PlayerMotion};
use crate::{
    arena::{BLUE, INK, Kit, LIGHT, OFFWHITE, STEEL, YELLOW},
    weapon::RipState,
};
use bevy::{light::NotShadowCaster, prelude::*};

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

pub fn animate_hero_rig(
    (input, motion, rip, rig): (
        Res<PlayerInput>,
        Res<PlayerMotion>,
        Res<RipState>,
        Res<CameraRig>,
    ),
    time: Res<Time<Fixed>>,
    player: Single<&Transform, With<Player>>,
    mut joints: Query<(&Joint, &mut Transform, &mut Visibility), Without<Player>>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let action = rip.into_inner().active;
    let rig = rig.into_inner();
    let pos = motion.previous.lerp(
        player.into_inner().translation,
        time.into_inner().overstep_fraction(),
    );
    let weight = action.map_or(0., |a| a.clock.grip());
    let tension = action.map_or(0., |a| a.clock.tension()) * weight;
    let facing = action.map_or(input.facing(), |a| {
        input
            .facing()
            .slerp(Quat::from_rotation_arc(Vec3::NEG_Z, a.forward), weight)
    });
    let hero = Transform::from_translation(pos).with_rotation(facing);
    let hands = Transform::from_translation(rig.eye).with_rotation(rig.camera_rot);
    let lean = if motion.dash.active() {
        -0.34
    } else {
        -0.25 * weight + 0.55 * tension
    };
    let torso = Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.35 * tension, lean, 0.));
    for (joint, mut transform, mut visibility) in &mut joints {
        let fp = joint.actor == Actor::Hands;
        let side = joint.side;
        let sway = motion.stride.sin() * side * (1. - weight);
        let parent = if fp { hands } else { hero * torso };
        let rest = if fp {
            Vec3::new(side * 0.32, -0.29 + 0.014 * sway, -0.48)
        } else {
            Vec3::new(side * 0.33, 0.42, -0.44)
        };
        let fist = action.map_or(rest, |a| {
            let grip = a.grip() + a.forward.cross(Vec3::Y) * side * 0.18;
            rest.lerp(
                parent.rotation.inverse() * (grip - parent.translation),
                weight,
            )
        });
        let shoulder = Vec3::new(side * 0.314, 0.38, -0.04);
        let elbow = (shoulder + fist) * 0.5 + Vec3::new(side * 0.16, -0.18, 0.06);
        *transform = match joint.part {
            Part::Body => {
                *visibility = if fp == rig.inside {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if fp { hands } else { hero }
            }
            Part::Torso => torso,
            Part::Fist => Transform::from_translation(fist)
                .with_rotation(Quat::from_rotation_y(side * (0.22 + 0.65 * weight)))
                .with_scale(Vec3::splat(if fp { 0.76 + 0.24 * weight } else { 1. })),
            Part::Upper => limb(shoulder, elbow),
            Part::Lower => limb(elbow, fist),
            Part::Leg => {
                Transform::from_xyz(side * 0.159, -0.015, 0.).with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    0.32 * sway + side * (0.14 + 0.18 * tension),
                    0.,
                    side * 0.08,
                ))
            }
        };
    }
}
