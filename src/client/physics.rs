//! Physics collision groups and stutter-free visual child interpolation for 60 Hz Rapier bodies.

use crate::schedule::{RenderSet, SimSet};
use bevy::prelude::*;
use bevy_rapier3d::prelude::Group;
use menu::Screen;

pub const GROUP_WORLD: Group = Group::GROUP_1;
pub const GROUP_PLAYER: Group = Group::GROUP_2;
pub const GROUP_MONSTER: Group = Group::GROUP_3;
pub const GROUP_HELD_ARM: Group = Group::GROUP_4;
pub const GROUP_LOOSE_ARM: Group = Group::GROUP_5;
pub const GROUP_ARM_TARGET: Group = Group::GROUP_6;

#[derive(Component, Clone, Copy)]
pub struct PrevPose {
    pub translation: Vec3,
    pub rotation: Quat,
}

impl PrevPose {
    #[must_use]
    pub const fn from_transform(t: Transform) -> Self {
        Self {
            translation: t.translation,
            rotation: t.rotation,
        }
    }
}

#[derive(Component)]
pub struct VisualRoot {
    pub owner: Entity,
}

pub struct PhysicsVisualPlugin;

impl Plugin for PhysicsVisualPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, record_prev_poses.in_set(SimSet::RecordPoses))
            .add_systems(
                Update,
                interpolate_visuals
                    .run_if(in_state(Screen::Playing))
                    .in_set(RenderSet::Interpolate),
            );
    }
}

fn record_prev_poses(mut query: Query<(&Transform, &mut PrevPose)>) {
    for (transform, mut prev) in &mut query {
        prev.translation = transform.translation;
        prev.rotation = transform.rotation;
    }
}

fn interpolate_visuals(
    time: Res<Time<Fixed>>,
    bodies: Query<(&Transform, &PrevPose), Without<VisualRoot>>,
    mut visuals: Query<(&VisualRoot, &mut Transform)>,
) {
    let alpha = time.into_inner().overstep_fraction();
    for (root, mut local) in &mut visuals {
        let Ok((curr, prev)) = bodies.get(root.owner) else {
            continue;
        };
        let interp_pos = prev.translation.lerp(curr.translation, alpha);
        let interp_rot = prev.rotation.slerp(curr.rotation, alpha);
        let inv_rot = curr.rotation.conjugate();
        local.translation = inv_rot * (interp_pos - curr.translation);
        local.rotation = inv_rot * interp_rot;
    }
}
