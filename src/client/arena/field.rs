//! Desert arena floor, perimeter colliders, ricochet sandstone monoliths, and distant rock ring.

use crate::{
    kit::{Kit, OFFWHITE, SAND, TERRACOTTA},
    physics::GROUP_WORLD,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::EDGE;

fn spawn_block(
    commands: &mut Commands,
    kit: &Kit,
    at: [f32; 3],
    size: [f32; 3],
    paint: u32,
) -> Entity {
    commands
        .spawn(kit.part(
            &kit.cube,
            paint,
            Transform::from_translation(at.into()).with_scale(size.into()),
        ))
        .id()
}

fn spawn_solid(commands: &mut Commands, kit: &Kit, at: [f32; 3], size: [f32; 3], paint: u32) {
    let id = spawn_block(commands, kit, at, size, paint);
    commands.entity(id).insert((
        RigidBody::Fixed,
        Collider::cuboid(0.5, 0.5, 0.5),
        CollisionGroups::new(GROUP_WORLD, Group::ALL),
        Friction::coefficient(0.9),
        Restitution::coefficient(0.2),
    ));
}

pub fn spawn_field(commands: &mut Commands, kit: &Kit) {
    spawn_solid(commands, kit, [0., -0.4, 0.], [210., 0.8, 210.], SAND);
    for side in [-EDGE, EDGE] {
        for (px, pz, width, depth) in [(side, 0., 0.36, 2. * EDGE), (0., side, 2. * EDGE, 0.36)] {
            spawn_block(
                commands,
                kit,
                [px, 0.01, pz],
                [width, 0.02, depth],
                OFFWHITE,
            );
            commands.spawn((
                Transform::from_xyz(px, 30.0, pz),
                RigidBody::Fixed,
                Collider::cuboid(width * 0.5, 30.0, depth * 0.5),
                CollisionGroups::new(GROUP_WORLD, Group::ALL),
            ));
        }
    }
    // Solid sandstone monoliths inside the outer ring for dramatic physics ricochets.
    for idx in 0_u16..8 {
        let angle = f32::from(idx) * std::f32::consts::TAU / 8. + 0.35;
        let radius = EDGE - 11.5;
        let height = 4.8 + 1.8 * (angle * 3.1).sin();
        let px = radius * angle.cos();
        let pz = radius * angle.sin();
        let paint = [TERRACOTTA, 0xc5_6c_48][usize::from(idx % 2)];
        let id = commands
            .spawn((
                kit.part(
                    &kit.cube,
                    paint,
                    Transform::from_xyz(px, height * 0.5, pz)
                        .with_rotation(Quat::from_rotation_y(angle))
                        .with_scale(Vec3::new(2.6, height, 2.2)),
                ),
                RigidBody::Fixed,
                Collider::cuboid(0.5, 0.5, 0.5),
                CollisionGroups::new(GROUP_WORLD, Group::ALL),
                Restitution::coefficient(0.35),
            ))
            .id();
        commands.spawn((
            kit.part(
                &kit.cube,
                0x8e_49_39,
                Transform::from_xyz(0., 0.52, 0.).with_scale(Vec3::new(1.08, 0.08, 1.08)),
            ),
            ChildOf(id),
        ));
    }
    for idx in 0_u16..64 {
        let angle = f32::from(idx) * 2.4;
        let radius = 58. / angle.sin().abs().max(angle.cos().abs());
        let height = 11. + 7. * (angle * 7.23).sin();
        let pose = Transform::from_xyz(radius * angle.cos(), height * 0.25, radius * angle.sin())
            .with_rotation(Quat::from_rotation_y(angle))
            .with_scale(Vec3::new(11., height, 9.5));
        let paint = [TERRACOTTA, 0xc5_6c_48, 0xe2_8b_57, 0x8e_49_39][usize::from(idx % 4)];
        commands.spawn(kit.part(&kit.stone, paint, pose));
    }
}
