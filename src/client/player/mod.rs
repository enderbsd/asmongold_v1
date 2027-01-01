//! Player domain plugin: hero capsule, input, locomotion, unified FP/TP camera, and rig.

pub mod camera;
pub mod input;
pub mod locomotion;
mod rig;

pub use camera::CameraRig;
pub use input::PlayerInput;
pub use locomotion::{MovementConfig, PlayerMotion};

use crate::{
    physics::{GROUP_MONSTER, GROUP_PLAYER, GROUP_WORLD},
    schedule::{InputSet, RenderSet, ResetArena, SimSet, fighting},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use menu::Screen;

pub const PLAYER_START: Vec3 = Vec3::new(0., 0.96, 0.);
pub const EYES: f32 = 0.69;

#[derive(Component)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInput>()
            .init_resource::<MovementConfig>()
            .init_resource::<PlayerMotion>()
            .init_resource::<camera::CameraConfig>()
            .init_resource::<CameraRig>()
            .add_systems(Startup, spawn_player)
            .add_systems(PostStartup, rig::spawn_hero_rig)
            .add_systems(
                RunFixedMainLoop,
                input::read_controls
                    .run_if(fighting)
                    .in_set(InputSet::ReadControls),
            )
            .add_systems(
                FixedUpdate,
                locomotion::step_locomotion.in_set(SimSet::Movement),
            )
            .add_systems(
                Update,
                (
                    reset_player.in_set(RenderSet::Reset),
                    camera::step_camera_feedback
                        .run_if(fighting)
                        .in_set(RenderSet::Camera)
                        .before(camera::update_camera),
                    camera::update_camera
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Camera),
                    rig::animate_hero_rig
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Animate),
                ),
            );
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Transform::from_translation(PLAYER_START),
        RigidBody::KinematicPositionBased,
        Collider::capsule_y(0.56, 0.38),
        CollisionGroups::new(GROUP_PLAYER, GROUP_WORLD | GROUP_MONSTER),
        KinematicCharacterController {
            offset: CharacterLength::Absolute(0.01),
            snap_to_ground: Some(CharacterLength::Absolute(0.24)),
            filter_groups: Some(CollisionGroups::new(
                GROUP_PLAYER,
                GROUP_WORLD | GROUP_MONSTER,
            )),
            ..default()
        },
    ));
}

fn reset_player(
    mut events: MessageReader<ResetArena>,
    mut input: ResMut<PlayerInput>,
    mut motion: ResMut<PlayerMotion>,
    mut rig: ResMut<CameraRig>,
    mut body: Single<(&mut Transform, &mut KinematicCharacterController), With<Player>>,
) {
    let Some(reset) = events.read().last() else {
        return;
    };
    input.reset_view();
    *motion = PlayerMotion::default();
    rig.reset_feedback();
    body.0.translation = PLAYER_START;
    if let Some(saved) = reset.from {
        body.0.translation = saved.position;
        motion.previous = saved.position;
        input.yaw = saved.yaw;
        input.pitch = saved.pitch;
    }
    body.1.translation = None;
    body.1.snap_to_ground = Some(CharacterLength::Absolute(0.24));
    body.1.filter_groups = Some(CollisionGroups::new(
        GROUP_PLAYER,
        GROUP_WORLD | GROUP_MONSTER,
    ));
}
