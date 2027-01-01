//! Procedural towering alien brute (~2.52 m tall) and center chest-arm rig builder.

use super::{Monster, MonsterState};
use crate::{
    kit::{EYE_GOLD, ICHOR, INK, Kit, MONSTER_PALETTES, OFFWHITE, SOCKET_DARK, STEEL, YELLOW},
    physics::{GROUP_MONSTER, PrevPose, VisualRoot},
    schedule::ArenaScoped,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{MONSTER_COUNT, MONSTER_MASS, spawn_positions};

pub const MONSTER_HALF_H: f32 = 0.74;
pub const MONSTER_RADIUS: f32 = 0.52;
pub const MONSTER_START_Y: f32 = MONSTER_HALF_H + MONSTER_RADIUS + 0.02;
pub const CHEST_SOCKET_LOCAL: Vec3 = Vec3::new(0., 0.26, -0.50);

/// The opening crowd around `center`, each alien drawn in toward it out of any building it would stand in.
pub fn spawn_all(commands: &mut Commands, kit: &Kit, city: &crate::city::CityWorld, center: Vec2) {
    let offsets = spawn_positions(MONSTER_COUNT);
    for (index, offset) in offsets.into_iter().enumerate() {
        let raw_spot = center + offset;
        let spot = if city.is_inside_building(raw_spot, 1.4) {
            let dir = offset.normalize_or_zero();
            (1..=10_u8)
                .map(|step| raw_spot - dir * (f32::from(step) * 2.5))
                .find(|&p| p.distance(center) >= 7.0 && !city.is_inside_building(p, 1.4))
                .unwrap_or(raw_spot)
        } else {
            raw_spot
        };
        spawn_one(commands, kit, index, spot);
    }
}

fn spawn_piece(
    commands: &mut Commands,
    kit: &Kit,
    parent: Entity,
    mesh: &Handle<Mesh>,
    paint: u32,
    pose: Transform,
) -> Entity {
    commands
        .spawn((kit.part(mesh, paint, pose), ChildOf(parent)))
        .id()
}

fn part_pose(pos: [f32; 3], size: [f32; 3], rot: Quat) -> Transform {
    Transform::from_translation(pos.into())
        .with_rotation(rot)
        .with_scale(size.into())
}

fn spawn_head_features(commands: &mut Commands, kit: &Kit, visual: Entity, crest: u32) {
    for side in [-1., 1.] {
        for (mesh, paint, pos, size, roll) in [
            (
                &kit.stone,
                crest,
                [side * 0.70, 0.54, 0.04],
                [0.27, 0.31, 0.33],
                -side * 0.3,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.40, 1.50, -0.02],
                [0.16, 0.44, 0.16],
                -side * 0.42,
            ),
            (
                &kit.cube,
                INK,
                [side * 0.24, 1.12, -0.52],
                [0.33, 0.20, 0.06],
                side * 0.26,
            ),
            (
                &kit.cube,
                EYE_GOLD,
                [side * 0.23, 1.10, -0.555],
                [0.18, 0.10, 0.03],
                side * 0.26,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.20, 0.86, -0.55],
                [0.09, 0.16, 0.04],
                -side * 0.12,
            ),
        ] {
            spawn_piece(
                commands,
                kit,
                visual,
                mesh,
                paint,
                part_pose(pos, size, Quat::from_rotation_z(roll)),
            );
        }
    }
}

fn spawn_body_and_head(commands: &mut Commands, kit: &Kit, visual: Entity, skin: u32, crest: u32) {
    for (mesh, paint, pos, size, rot) in [
        (
            &kit.cube,
            skin,
            [0., 0.16, 0.04],
            [1.18, 1.06, 0.88],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 0.62, 0.15],
            [1.36, 0.40, 0.78],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., -0.38, 0.02],
            [0.92, 0.30, 0.70],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            skin,
            [0., 1.02, -0.11],
            [0.92, 0.64, 0.78],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 1.35, 0.02],
            [0.70, 0.18, 0.70],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., 0.84, -0.51],
            [0.58, 0.18, 0.06],
            Quat::IDENTITY,
        ),
    ] {
        spawn_piece(
            commands,
            kit,
            visual,
            mesh,
            paint,
            part_pose(pos, size, rot),
        );
    }
    spawn_head_features(commands, kit, visual, crest);
}

fn spawn_socket(commands: &mut Commands, kit: &Kit, visual: Entity) -> Entity {
    spawn_piece(
        commands,
        kit,
        visual,
        &kit.cylinder,
        SOCKET_DARK,
        part_pose(
            CHEST_SOCKET_LOCAL.into(),
            [0.27, 0.16, 0.27],
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        ),
    );
    spawn_piece(
        commands,
        kit,
        visual,
        &kit.stone,
        ICHOR,
        part_pose(
            (CHEST_SOCKET_LOCAL + Vec3::new(0., 0., -0.05)).into(),
            [0.17, 0.17, 0.10],
            Quat::IDENTITY,
        ),
    )
}

fn spawn_leg(commands: &mut Commands, kit: &Kit, parent: Entity, crest: u32, side: f32) -> Entity {
    let hip = commands
        .spawn((
            Transform::from_xyz(side * 0.33, -0.46, 0.),
            Visibility::Inherited,
            ChildOf(parent),
        ))
        .id();
    spawn_piece(
        commands,
        kit,
        hip,
        &kit.cube,
        crest,
        part_pose([0., -0.28, 0.], [0.31, 0.56, 0.40], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        hip,
        &kit.cube,
        INK,
        part_pose([0., -0.63, -0.07], [0.33, 0.24, 0.50], Quat::IDENTITY),
    );
    hip
}

fn spawn_brute_claw(
    commands: &mut Commands,
    kit: &Kit,
    chest_arm_root: Entity,
    skin: u32,
    crest: u32,
) {
    for (mesh, paint, pos, size) in [
        (&kit.cube, crest, [0., -0.04, -0.38], [0.29, 0.29, 0.74]),
        (&kit.cube, ICHOR, [0., 0.0, -0.31], [0.33, 0.11, 0.20]),
        (&kit.stone, STEEL, [0., -0.06, -0.74], [0.21, 0.21, 0.21]),
    ] {
        spawn_piece(
            commands,
            kit,
            chest_arm_root,
            mesh,
            paint,
            part_pose(pos, size, Quat::IDENTITY),
        );
    }
    let forearm_vis = commands
        .spawn((
            Transform::from_xyz(0., -0.06, -0.74).with_rotation(Quat::from_rotation_x(0.32)),
            Visibility::Inherited,
            ChildOf(chest_arm_root),
        ))
        .id();
    spawn_piece(
        commands,
        kit,
        forearm_vis,
        &kit.cube,
        skin,
        part_pose([0., 0.02, -0.42], [0.35, 0.33, 0.78], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        forearm_vis,
        &kit.cube,
        INK,
        part_pose([0., 0.04, -0.80], [0.42, 0.37, 0.29], Quat::IDENTITY),
    );
    for (cx, cy, roll) in [(-0.15, 0.09, 0.25), (0.0, 0.13, 0.), (0.15, 0.09, -0.25)] {
        spawn_piece(
            commands,
            kit,
            forearm_vis,
            &kit.cube,
            YELLOW,
            part_pose(
                [cx, cy, -1.04],
                [0.10, 0.12, 0.36],
                Quat::from_rotation_z(roll),
            ),
        );
    }
}

pub(super) fn spawn_one(commands: &mut Commands, kit: &Kit, index: usize, spot: Vec2) {
    let palette = index % MONSTER_PALETTES.len();
    let (skin, crest) = MONSTER_PALETTES[palette];
    let yaw = spot.x.atan2(spot.y);
    let root_transform = Transform::from_xyz(spot.x, MONSTER_START_Y, spot.y)
        .with_rotation(Quat::from_rotation_y(yaw));
    let root = commands
        .spawn((
            ArenaScoped,
            root_transform,
            PrevPose::from_transform(root_transform),
            Visibility::Inherited,
            RigidBody::Dynamic,
            Collider::capsule_y(MONSTER_HALF_H, MONSTER_RADIUS),
            AdditionalMassProperties::Mass(MONSTER_MASS),
            LockedAxes::ROTATION_LOCKED_X | LockedAxes::ROTATION_LOCKED_Z,
            Velocity::zero(),
            Damping {
                linear_damping: 0.42,
                angular_damping: 1.35,
            },
            Friction::coefficient(0.82),
            Restitution::coefficient(0.24),
            CollisionGroups::new(GROUP_MONSTER, Group::ALL),
            Ccd::enabled(),
        ))
        .id();

    let visual = commands
        .spawn((
            VisualRoot { owner: root },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id();

    let torso = commands
        .spawn((Transform::default(), Visibility::Inherited, ChildOf(visual)))
        .id();
    let fi = f32::from(u16::try_from(index).unwrap_or(0));
    let chest_arm_root = commands
        .spawn((
            Transform::from_translation(CHEST_SOCKET_LOCAL),
            Visibility::Inherited,
            ChildOf(torso),
        ))
        .id();
    let [left_leg, right_leg] = if index.is_multiple_of(5) {
        let (fan, legs) = super::kagune::spawn(commands, kit, torso, visual, fi * 0.73);
        kit.crystals.attach_claw(commands, chest_arm_root);
        commands.entity(root).insert(fan);
        legs
    } else {
        spawn_body_and_head(commands, kit, torso, skin, crest);
        spawn_brute_claw(commands, kit, chest_arm_root, skin, crest);
        [-1., 1.].map(|side| spawn_leg(commands, kit, visual, crest, side))
    };
    let socket_core = spawn_socket(commands, kit, torso);
    commands.entity(root).insert(Monster {
        state: MonsterState::Stalking,
        speed: (2.55 + 0.35 * (fi * 3.71).sin()) * 1.25,
        yaw,
        phase: fi * 1.3,
        flank: if index.is_multiple_of(2) { 0.48 } else { -0.48 },
        chest_arm_root,
        socket_core,
        torso,
        left_leg,
        right_leg,
    });
}
