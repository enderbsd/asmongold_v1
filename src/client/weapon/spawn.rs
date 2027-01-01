//! Two-segment Rapier physics alien chest-arm construction and world-release helpers.

use super::{ArmForearm, ArmSegment, ArmState, ArmUpper, ForearmMutQuery, UpperMutQuery};
use crate::{
    arena::{ICHOR, INK, Kit, MONSTER_PALETTES, STEEL, YELLOW},
    physics::{GROUP_HELD_ARM, GROUP_LOOSE_ARM, GROUP_MONSTER, GROUP_WORLD, PrevPose, VisualRoot},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use std::collections::HashMap;

fn spawn_upper_segment(
    commands: &mut Commands,
    kit: &Kit,
    origin: Vec3,
    rot: Quat,
    crest: u32,
) -> Entity {
    let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
    let upper_t = Transform::from_translation(origin).with_rotation(rot);
    let upper = commands
        .spawn((
            ArmSegment,
            upper_t,
            PrevPose::from_transform(upper_t),
            Visibility::Inherited,
            RigidBody::Dynamic,
            Collider::capsule_y(0.30, 0.14),
            AdditionalMassProperties::Mass(3.8),
            Velocity::zero(),
            GravityScale(0.),
            Damping {
                linear_damping: 0.55,
                angular_damping: 0.85,
            },
            Restitution::coefficient(0.25),
            held_groups,
            Ccd::enabled(),
        ))
        .id();

    let upper_vis = commands
        .spawn((
            VisualRoot { owner: upper },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(upper),
        ))
        .id();
    commands.spawn((
        kit.part(
            &kit.cube,
            crest,
            Transform::from_scale(Vec3::new(0.27, 0.72, 0.27)),
        ),
        ChildOf(upper_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.stone,
            ICHOR,
            Transform::from_xyz(0., -0.36, 0.).with_scale(Vec3::new(0.18, 0.13, 0.18)),
        ),
        ChildOf(upper_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.stone,
            STEEL,
            Transform::from_xyz(0., 0.38, 0.).with_scale(Vec3::splat(0.20)),
        ),
        ChildOf(upper_vis),
    ));
    upper
}

fn spawn_forearm_segment(
    commands: &mut Commands,
    kit: &Kit,
    upper: Entity,
    origin: Vec3,
    rot: Quat,
    skin: u32,
) -> Entity {
    let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
    let forearm_t =
        Transform::from_translation(origin + rot * Vec3::new(0., 0.84, 0.)).with_rotation(rot);
    let joint = SphericalJointBuilder::new()
        .local_anchor1(Vec3::new(0., 0.38, 0.))
        .local_anchor2(Vec3::new(0., -0.46, 0.))
        .contacts_enabled(false)
        .limits(JointAxis::AngX, [-1.40, 1.40])
        .limits(JointAxis::AngY, [-0.65, 0.65])
        .limits(JointAxis::AngZ, [-1.40, 1.40])
        .motor_position(JointAxis::AngX, 0.24, 15., 2.4)
        .motor_position(JointAxis::AngY, 0., 11., 2.1)
        .motor_position(JointAxis::AngZ, 0., 15., 2.4)
        .build();

    let forearm = commands
        .spawn((
            (
                ArmSegment,
                forearm_t,
                PrevPose::from_transform(forearm_t),
                Visibility::Inherited,
                ArmForearm {
                    state: ArmState::Wielded,
                    hit_cooldowns: HashMap::new(),
                    prev_tip: None,
                    fresh_timer: 1.4,
                },
            ),
            (
                RigidBody::Dynamic,
                Collider::capsule_y(0.42, 0.20),
                AdditionalMassProperties::Mass(6.4),
                Velocity::zero(),
                GravityScale(0.38),
                Damping {
                    linear_damping: 0.24,
                    angular_damping: 0.34,
                },
                Restitution::coefficient(0.32),
                held_groups,
                ActiveEvents::COLLISION_EVENTS,
                Ccd::enabled(),
                ImpulseJoint::new(upper, joint),
            ),
        ))
        .id();

    let forearm_vis = commands
        .spawn((
            VisualRoot { owner: forearm },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(forearm),
        ))
        .id();
    commands.spawn((
        kit.part(
            &kit.cube,
            skin,
            Transform::from_xyz(0., -0.02, 0.).with_scale(Vec3::new(0.34, 0.78, 0.32)),
        ),
        ChildOf(forearm_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.cube,
            INK,
            Transform::from_xyz(0., 0.40, 0.).with_scale(Vec3::new(0.40, 0.28, 0.36)),
        ),
        ChildOf(forearm_vis),
    ));
    for (cx, cz, roll) in [(-0.15, -0.06, 0.24), (0., -0.11, 0.), (0.15, -0.06, -0.24)] {
        commands.spawn((
            kit.part(
                &kit.cube,
                YELLOW,
                Transform::from_xyz(cx, 0.64, cz)
                    .with_rotation(Quat::from_rotation_z(roll))
                    .with_scale(Vec3::new(0.10, 0.36, 0.11)),
            ),
            ChildOf(forearm_vis),
        ));
    }
    forearm
}

pub fn spawn_physics_arm(
    commands: &mut Commands,
    kit: &Kit,
    origin: Vec3,
    rot: Quat,
    palette: usize,
) -> (Entity, Entity) {
    let (skin, crest) = MONSTER_PALETTES[palette];
    let upper = spawn_upper_segment(commands, kit, origin, rot, crest);
    let forearm = spawn_forearm_segment(commands, kit, upper, origin, rot, skin);
    commands.entity(upper).insert(ArmUpper {
        forearm,
        state: ArmState::Wielded,
    });
    (upper, forearm)
}

pub fn release_arm_to_world(
    uppers: &mut UpperMutQuery<'_, '_>,
    forearms: &mut ForearmMutQuery<'_, '_>,
    pair: (Entity, Entity),
    state: ArmState,
    launch_vel: Vec3,
    launch_ang: Vec3,
) {
    let loose_groups = CollisionGroups::new(
        GROUP_LOOSE_ARM,
        GROUP_WORLD | GROUP_MONSTER | GROUP_LOOSE_ARM,
    );
    if let Ok((mut u, mut g, mut cg, mut v)) = uppers.get_mut(pair.0) {
        u.state = state;
        g.0 = 1.0;
        *cg = loose_groups;
        v.linear = launch_vel;
        v.angular = launch_ang;
    }
    if let Ok((mut f, mut g, mut cg, mut v)) = forearms.get_mut(pair.1) {
        f.state = state;
        g.0 = 1.0;
        *cg = loose_groups;
        v.linear = launch_vel * 1.08;
        v.angular = launch_ang * 1.25;
    }
}
