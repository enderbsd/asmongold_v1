//! Endless flat desert: sky, sunlight, fog, the world camera, and ground without an edge.

use crate::{
    kit::{Kit, SAND, color},
    physics::GROUP_WORLD,
    schedule::WorldCamera,
};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_rapier3d::prelude::*;

/// Side of the ground mesh that rides under the camera. The camera draws out to its edge, so from any height the
/// ground runs to the horizon (Bevy's depth is infinite reverse-Z: a far `far` costs no precision).
const GROUND_SIZE: f32 = 200_000.;

pub struct LandPlugin;

impl Plugin for LandPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(110, 192, 221)))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb_u8(208, 230, 255),
                brightness: 440.,
                ..default()
            })
            .add_systems(Startup, build_land)
            .add_systems(Update, follow_camera);
    }
}

/// The visible ground: one flat colour, kept under the camera so its edge is never in view.
#[derive(Component)]
struct Ground;

fn build_land(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut materials);
    let plane = meshes.add(Plane3d::default().mesh().size(GROUND_SIZE, GROUND_SIZE));
    commands.spawn((Ground, kit.part(&plane, SAND, Transform::IDENTITY)));
    commands.spawn((
        RigidBody::Fixed,
        Collider::halfspace(Vec3::Y).expect("up is a unit normal"),
        CollisionGroups::new(GROUP_WORLD, Group::ALL),
        Friction::coefficient(0.9),
        Restitution::coefficient(0.2),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 13_800.,
            shadow_maps_enabled: true,
            color: color(0xff_ec_d5),
            ..default()
        },
        Transform::from_xyz(-10., 16., 8.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        WorldCamera,
        Camera3d::default(),
        Tonemapping::AcesFitted,
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 70_f32.to_radians(),
            near: 0.04,
            far: GROUND_SIZE * 0.5,
            ..default()
        }),
        DistanceFog {
            color: color(0xff_dd_bd),
            falloff: FogFalloff::Linear {
                start: 16.,
                end: 94.,
            },
            ..default()
        },
    ));
    commands.insert_resource(kit);
}

fn follow_camera(
    camera: Single<&Transform, (With<WorldCamera>, Without<Ground>)>,
    ground: Single<&mut Transform, With<Ground>>,
) {
    ground.into_inner().translation = camera.into_inner().translation.with_y(0.);
}
