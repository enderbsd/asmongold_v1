//! Articulated training robots. Both camera modes use the same punch and guard timing.
use super::{BLUE, Framing, INK, Kit, LIGHT, OFFWHITE, ORANGE, STEEL, YELLOW};
use crate::{Player, Rival, Session};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*};
use drill::Impact;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Actor {
    Hero,
    Opponent,
    Hands,
}

#[derive(Clone, Copy)]
enum Part {
    Body,
    Glove,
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

fn armor(c: &mut Commands, kit: &Kit, root: Entity, suit: u32, trim: u32) {
    let mut piece = |mesh, color, pos: [f32; 3], scale: [f32; 3]| {
        c.spawn((
            kit.part(
                mesh,
                color,
                Transform::from_translation(pos.into()).with_scale(scale.into()),
            ),
            ChildOf(root),
        ));
    };
    piece(&kit.stone, INK, [0., 0.16, 0.], [0.255, 0.37, 0.18]);
    piece(&kit.cube, suit, [0., 0.32, 0.], [0.49, 0.32, 0.37]);
    piece(&kit.cube, STEEL, [0., 0.03, 0.], [0.435, 0.095, 0.34]);
    piece(&kit.cube, trim, [0., 0.04, 0.17], [0.16, 0.07, 0.025]);
    // Armored back plate with luminous power bars.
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

fn glove(c: &mut Commands, kit: &Kit, parent: Entity, actor: Actor, side: f32, suit: u32) {
    let glove = joint(c, Some(parent), actor, Part::Glove, side);
    for (mesh, paint, at, size) in [
        (&kit.stone, suit, [0., 0., 0.], [0.164, 0.165, 0.19]),
        (
            &kit.stone,
            INK,
            [-0.109 * side, -0.039, 0.024],
            [0.075, 0.09, 0.115],
        ),
        (
            &kit.cube,
            OFFWHITE,
            [0., -0.073, 0.108],
            [0.22, 0.16, 0.106],
        ),
        (&kit.cube, INK, [0., -0.096, 0.168], [0.218, 0.168, 0.054]),
        (
            &kit.cube,
            OFFWHITE,
            [0., 0.021, 0.164],
            [0.102, 0.044, 0.036],
        ),
    ] {
        let mut e = c.spawn((
            kit.part(
                mesh,
                paint,
                Transform::from_translation(at.into()).with_scale(size.into()),
            ),
            ChildOf(glove),
        ));
        if actor == Actor::Hands {
            e.insert((RenderLayers::layer(1), NotShadowCaster));
        }
    }
    if actor == Actor::Hands {
        c.spawn((
            kit.part(
                &kit.cube,
                STEEL,
                Transform::from_xyz(0., -0.23, 0.30)
                    .with_scale(Vec3::new(0.18, 0.18, 0.43))
                    .with_rotation(Quat::from_rotation_x(0.65)),
            ),
            ChildOf(glove),
            RenderLayers::layer(1),
            NotShadowCaster,
        ));
    }
}

pub fn spawn(c: &mut Commands, kit: &Kit, overlay: Entity) {
    for actor in [Actor::Hero, Actor::Opponent, Actor::Hands] {
        let (suit, trim) = if actor == Actor::Opponent {
            (ORANGE, INK)
        } else {
            (BLUE, YELLOW)
        };
        let root = joint(
            c,
            (actor == Actor::Hands).then_some(overlay),
            actor,
            Part::Body,
            0.,
        );
        if actor != Actor::Hands {
            armor(c, kit, root, suit, trim);
        }
        for side in [-1., 1.] {
            glove(c, kit, root, actor, side, suit);
            if actor == Actor::Hands {
                continue;
            }
            for part in [Part::Upper, Part::Lower] {
                let id = joint(c, Some(root), actor, part, side);
                c.spawn((
                    kit.part(
                        &kit.cube,
                        INK,
                        Transform::from_scale(Vec3::new(0.156, 1., 0.155)),
                    ),
                    ChildOf(id),
                ));
                c.spawn((
                    kit.part(
                        &kit.cube,
                        suit,
                        Transform::from_scale(Vec3::new(0.165, 0.55, 0.165)),
                    ),
                    ChildOf(id),
                ));
            }
            let leg = joint(c, Some(root), actor, Part::Leg, side);
            for (paint, pos, scale) in [
                (INK, [0., -0.38, 0.], [0.184, 0.76, 0.18]),
                (suit, [0., -0.25, 0.], [0.215, 0.32, 0.218]),
                (STEEL, [0., -0.475, -0.059], [0.183, 0.15, 0.194]),
                (OFFWHITE, [0., -0.74, -0.058], [0.227, 0.185, 0.351]),
                (INK, [0., -0.845, -0.058], [0.239, 0.055, 0.359]),
            ] {
                c.spawn((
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
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, line.normalize()))
        .with_scale(Vec3::new(1., line.length() + 0.063, 1.))
}

fn pose(joint: &Joint, session: &Session) -> Transform {
    let drill = &session.drill;
    let side = joint.side;
    let opponent = joint.actor == Actor::Opponent;
    let guard = if drill.guarded && !opponent { 1. } else { 0. };
    let windup = if opponent && side > 0. {
        drill.windup().min(0.55) * 1.8
    } else {
        0.
    };
    let reach = if opponent {
        if side > 0. { drill.counter() } else { 0. }
    } else if (side < 0.) == drill.left {
        drill.extension()
    } else {
        0.
    };
    let stride = if opponent {
        session.rival_stride
    } else {
        session.stride
    };
    let sway = stride.sin() * side;
    if joint.actor == Actor::Hands {
        return Transform::from_xyz(
            side * (0.355 - 0.125 * guard - 0.286 * reach),
            -0.297 + 0.138 * guard + 0.205 * reach + 0.012 * sway,
            -0.54 - 0.42 * reach,
        )
        .with_rotation(Quat::from_rotation_y(side * 0.19))
        .with_scale(Vec3::splat(0.78));
    }
    let shoulder = Vec3::new(side * 0.314, 0.38, -0.04);
    let elbow = Vec3::new(
        side * (0.365 - guard * 0.14 + windup * 0.08),
        0.142 + reach * 0.29 + windup * 0.21,
        -0.188 - 0.31 * reach + 0.27 * windup,
    );
    let fist = Vec3::new(
        side * (0.33 - guard * 0.174 - reach * 0.24 + windup * 0.10),
        0.429 + 0.218 * guard + 0.10 * reach + 0.235 * windup,
        -0.439 - 0.525 * reach + 0.286 * windup,
    );
    match joint.part {
        Part::Glove => Transform::from_translation(fist),
        Part::Upper => limb(shoulder, elbow),
        Part::Lower => limb(elbow, fist),
        Part::Leg => Transform::from_xyz(side * 0.159, -0.015, 0.).with_rotation(Quat::from_euler(
            EulerRot::XYZ,
            0.29 * sway + side * 0.17,
            0.,
            side * 0.1,
        )),
        Part::Body => Transform::default(),
    }
}

type ModelOnly = (Without<Player>, Without<Rival>);

pub fn animate(
    session: Res<Session>,
    framing: Res<Framing>,
    time: Res<Time<Fixed>>,
    player: Single<&Transform, With<Player>>,
    rival: Single<&Transform, With<Rival>>,
    mut joints: Query<(&Joint, &mut Transform, &mut Visibility), ModelOnly>,
) {
    let session = session.into_inner();
    let t = time.into_inner().overstep_fraction();
    let hero = session.previous.lerp(player.into_inner().translation, t);
    let rival = session
        .opponent_previous
        .lerp(rival.into_inner().translation, t);
    let inside = framing.into_inner().inside;
    let drill = &session.drill;
    for (joint, mut transform, mut visibility) in &mut joints {
        if !matches!(joint.part, Part::Body) {
            *transform = pose(joint, session);
            continue;
        }
        let show = match joint.actor {
            Actor::Hero => !inside,
            Actor::Hands => inside,
            Actor::Opponent => true,
        };
        *visibility = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if joint.actor == Actor::Hands {
            continue;
        }
        let enemy = joint.actor == Actor::Opponent;
        let hit = if enemy { Impact::Landed } else { Impact::Hurt };
        let tilt = if drill.last == hit { drill.flash } else { 0. };
        *transform = if enemy {
            Transform::from_translation(rival).looking_at(hero.with_y(rival.y), Vec3::Y)
        } else {
            Transform::from_translation(hero).with_rotation(session.facing())
        };
        transform.rotate_local_x(tilt);
        if enemy && drill.rival == 0 {
            let fall = ((1.25 - drill.rest) * 3.6).clamp(0., 1.);
            transform.translation.y -= fall * 0.67;
            transform.rotate_local_x(fall * std::f32::consts::FRAC_PI_2);
        }
    }
}
