//! Desert arena plugin: shared procedural asset kit, environment, sunlight, and world camera.

pub mod field;
pub mod kit;

pub use kit::{
    BLUE, EYE_GOLD, ICHOR, INK, Kit, LIGHT, MONSTER_PALETTES, OFFWHITE, SAND, SOCKET_DARK, STEEL,
    TERRACOTTA, YELLOW, color,
};

use crate::schedule::WorldCamera;
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(110, 192, 221)))
            .insert_resource(GlobalAmbientLight {
                color: Color::srgb_u8(208, 230, 255),
                brightness: 440.,
                ..default()
            })
            .add_systems(Startup, build_arena);
    }
}

fn build_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut materials);
    field::spawn_field(&mut commands, &kit);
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
