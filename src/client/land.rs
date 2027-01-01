//! Manhattan sky, sunlight, river water plane, skyline atmospheric fog, and world camera.

use crate::{
    kit::{Kit, color},
    physics::GROUP_WORLD,
    schedule::WorldCamera,
};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_rapier3d::prelude::*;

/// Wide river/harbor ocean plane riding under the camera beneath the Manhattan island mesh.
const WATER_SIZE: f32 = 24_000.;

pub struct LandPlugin;

impl Plugin for LandPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(122, 184, 224)))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb_u8(205, 224, 248),
                brightness: 520.,
                ..default()
            })
            .add_systems(Startup, build_land)
            .add_systems(Update, follow_camera);
    }
}

/// Endless harbor water plane riding beneath the camera below the island landmass.
#[derive(Component)]
struct Ground;

fn build_land(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut materials);
    let plane = meshes.add(Plane3d::default().mesh().size(WATER_SIZE, WATER_SIZE));
    let water = materials.add(StandardMaterial {
        base_color: color(0x28_5c_7f),
        perceptual_roughness: 0.35,
        metallic: 0.12,
        ..default()
    });
    commands.spawn((
        Ground,
        Mesh3d(plane),
        MeshMaterial3d(water),
        Transform::from_xyz(0., -0.05, 0.),
    ));
    commands.spawn((
        RigidBody::Fixed,
        Collider::halfspace(Vec3::Y).expect("up is a unit normal"),
        CollisionGroups::new(GROUP_WORLD, Group::ALL),
        Friction::coefficient(0.9),
        Restitution::coefficient(0.2),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 16_000.,
            shadow_maps_enabled: true,
            color: color(0xff_f1_df),
            ..default()
        },
        Transform::from_xyz(-120., 220., 95.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        WorldCamera,
        Camera3d::default(),
        Tonemapping::AcesFitted,
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 70_f32.to_radians(),
            near: 0.06,
            far: 12_000.,
            ..default()
        }),
        DistanceFog {
            color: color(0xb4_d4_ea),
            falloff: FogFalloff::Linear {
                start: 550.,
                end: 4_800.,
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
    ground.into_inner().translation = camera.into_inner().translation.with_y(-0.05);
}
