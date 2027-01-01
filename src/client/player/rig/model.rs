//! Procedural hero armor, first-person gauntlets, and articulated limbs builder.

use super::{Actor, Joint, Part};
use crate::kit::{BLUE, INK, Kit, LIGHT, OFFWHITE, STEEL, YELLOW};
use bevy::{light::NotShadowCaster, prelude::*};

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
    let head = joint(c, Some(parent), Actor::Hero, Part::Head, 0.);
    let mut piece = |mount, mesh, color, pos: [f32; 3], scale: [f32; 3]| {
        c.spawn((
            kit.part(
                mesh,
                color,
                Transform::from_translation(pos.into()).with_scale(scale.into()),
            ),
            ChildOf(mount),
        ));
    };
    piece(parent, &kit.stone, INK, [0., 0.16, 0.], [0.255, 0.37, 0.18]);
    piece(parent, &kit.cube, suit, [0., 0.32, 0.], [0.49, 0.32, 0.37]);
    piece(
        parent,
        &kit.cube,
        STEEL,
        [0., 0.03, 0.],
        [0.435, 0.095, 0.34],
    );
    piece(
        parent,
        &kit.cube,
        trim,
        [0., 0.04, 0.17],
        [0.16, 0.07, 0.025],
    );
    piece(
        parent,
        &kit.cube,
        INK,
        [0., 0.32, 0.20],
        [0.26, 0.31, 0.085],
    );
    for y in [0.26, 0.32, 0.38] {
        piece(
            parent,
            &kit.cube,
            LIGHT,
            [0., y, 0.247],
            [0.155, 0.024, 0.015],
        );
    }
    piece(
        parent,
        &kit.cube,
        trim,
        [0., 0.32, -0.195],
        [0.28, 0.08, 0.027],
    );
    piece(
        parent,
        &kit.cylinder,
        trim,
        [0., 0.51, 0.],
        [0.245, 0.105, 0.23],
    );
    piece(
        head,
        &kit.stone,
        OFFWHITE,
        [0., 0.72, -0.02],
        [0.226, 0.236, 0.236],
    );
    piece(
        head,
        &kit.cube,
        INK,
        [0., 0.713, -0.201],
        [0.348, 0.153, 0.112],
    );
    piece(
        head,
        &kit.cube,
        LIGHT,
        [0., 0.725, -0.261],
        [0.259, 0.032, 0.012],
    );
    piece(head, &kit.cube, suit, [0., 0.73, 0.2], [0.18, 0.1, 0.044]);
    for s in [-1., 1.] {
        piece(
            head,
            &kit.cube,
            INK,
            [s * 0.208, 0.714, -0.015],
            [0.064, 0.17, 0.135],
        );
        piece(
            head,
            &kit.cube,
            trim,
            [s * 0.24, 0.73, -0.015],
            [0.02, 0.1, 0.07],
        );
        piece(
            parent,
            &kit.stone,
            suit,
            [s * 0.304, 0.388, 0.],
            [0.15, 0.154, 0.165],
        );
        piece(
            parent,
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
        let forearm = joint(c, Some(parent), actor, Part::Lower, side);
        c.spawn((
            kit.part(
                &kit.cube,
                STEEL,
                Transform::from_scale(Vec3::new(0.15, 1., 0.15)),
            ),
            ChildOf(forearm),
            NotShadowCaster,
        ));
    }
}

fn spawn_legs(c: &mut Commands, kit: &Kit, root: Entity, actor: Actor, side: f32, suit: u32) {
    for (part, paint, size) in [
        (Part::Thigh, suit, [0.21, 1., 0.22]),
        (Part::Shin, STEEL, [0.18, 1., 0.19]),
        (Part::Boot, OFFWHITE, [0.23, 0.20, 0.36]),
    ] {
        let id = joint(c, Some(root), actor, part, side);
        let mut mesh = c.spawn((
            kit.part(&kit.cube, paint, Transform::from_scale(size.into())),
            ChildOf(id),
        ));
        if actor == Actor::Hands {
            mesh.insert(NotShadowCaster);
        }
        if matches!(part, Part::Boot) {
            c.spawn((
                kit.part(
                    &kit.cube,
                    INK,
                    Transform::from_xyz(0., -0.1, 0.).with_scale(Vec3::new(0.24, 0.055, 0.37)),
                ),
                ChildOf(id),
            ));
        }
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
            spawn_legs(&mut commands, kit, root, actor, side, suit);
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
        }
    }
}
