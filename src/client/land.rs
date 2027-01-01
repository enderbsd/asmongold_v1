//! Manhattan sky, sunlight, river water plane, skyline atmospheric fog, and world camera.

use crate::{city::material::CityMaterial, kit::Kit, physics::GROUP_WORLD, schedule::WorldCamera};
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, SunDisk,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    pbr::{
        AtmosphereSettings, ContactShadows, DefaultOpaqueRendererMethod,
        ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
        ScreenSpaceReflections,
    },
    post_process::bloom::Bloom,
    prelude::*,
};
use bevy_rapier3d::prelude::*;

/// Wide river/harbor ocean plane riding under the camera beneath the Manhattan island mesh.
const WATER_SIZE: f32 = 110_000.;

pub struct LandPlugin;

impl Plugin for LandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Assets<ScatteringMedium>>()
            .insert_resource(DefaultOpaqueRendererMethod::deferred())
            .insert_resource(GlobalAmbientLight {
                color: Color::linear_rgb(0.76, 0.80, 0.88),
                brightness: 1_100.0,
                ..default()
            })
            .add_systems(Startup, build_land)
            .add_systems(Update, (follow_camera, sync_atmosphere));
    }
}

/// Endless harbor water plane riding beneath the camera below the island landmass.
#[derive(Component)]
struct Ground;

fn build_land(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut media: ResMut<Assets<ScatteringMedium>>,
    mut surfaces: ResMut<Assets<CityMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut materials);
    let mut plane = Plane3d::default()
        .mesh()
        .size(WATER_SIZE, WATER_SIZE)
        .build();
    let vertices = plane.count_vertices();
    plane.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[11.0_f32, 0.]; vertices]);
    plane.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![[0.009_f32, 0.035, 0.051, 1.0]; vertices],
    );
    commands.spawn((
        Ground,
        Mesh3d(meshes.add(plane)),
        MeshMaterial3d(surfaces.add(CityMaterial::default())),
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
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 14.,
            maximum_distance: 560.,
            ..default()
        }
        .build(),
        SunDisk::EARTH,
        Transform::from_translation(SUN).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn(Atmosphere {
        ground_albedo: Vec3::new(0.28, 0.27, 0.25),
        ..Atmosphere::earth(media.add(ScatteringMedium::earth(256, 256)))
    });
    commands.spawn((
        WorldCamera,
        Camera3d::default(),
        Hdr,
        Exposure {
            ev100: daylight_ev(SUN.normalize().y),
        },
        Tonemapping::KhronosPbrNeutral,
        Msaa::Off,
        TemporalAntiAliasing::default(),
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            ..default()
        },
        ScreenSpaceReflections {
            max_perceptual_roughness: 0.34..0.48,
            thickness: 0.6,
            linear_steps: 32,
            linear_march_exponent: 2.0,
            bisection_steps: 4,
            use_secant: true,
            ..default()
        },
        ContactShadows {
            linear_steps: 12,
            thickness: 0.12,
            length: 0.45,
        },
        Bloom {
            intensity: 0.065,
            ..Bloom::NATURAL
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 70_f32.to_radians(),
            near: 0.06,
            far: 55_000.,
            ..default()
        }),
    ));
    commands.insert_resource(kit);
}

fn follow_camera(
    camera: Single<&Transform, (With<WorldCamera>, Without<Ground>)>,
    ground: Single<&mut Transform, With<Ground>>,
) {
    ground.into_inner().translation = camera.into_inner().translation.with_y(-0.05);
}

pub const SUN: Vec3 = Vec3::new(-0.82, 0.47, 0.48);

// Hexsaga 4680e334, render/lighting/exposure.rs. Meter an 18% grey surface
// illuminated by direct sunlight through the atmosphere and diffuse skylight.
#[must_use]
pub fn daylight_ev(sun_sine: f32) -> f32 {
    let sine = sun_sine.max(12_f32.to_radians().sin());
    let elevation = sine.asin().to_degrees();
    let mass = (sine + 0.50572 * (6.07995 + elevation).powf(-1.6364)).recip();
    let transmitted = (Vec3::new(0.10, 0.17, 0.33) * -mass).exp();
    let direct = lux::RAW_SUNLIGHT * transmitted.dot(Vec3::new(0.2126, 0.7152, 0.0722)) * sine;
    let sky = 18_000. * sine.powf(0.6);
    let luminance = 0.18 * (direct + sky) / std::f32::consts::PI;
    (luminance * 100. / 12.5).log2() - 0.55
}

// Bevy extracts the environment probe even for an inactive camera, but its
// atmosphere view uniforms only exist while that camera is rendering.
fn sync_atmosphere(
    mut commands: Commands,
    camera: Single<(Entity, &Camera, Has<AtmosphereSettings>), With<WorldCamera>>,
) {
    let (entity, camera, enabled) = camera.into_inner();
    if camera.is_active != enabled {
        if camera.is_active {
            commands.entity(entity).insert((
                AtmosphereSettings::default(),
                AtmosphereEnvironmentMapLight {
                    intensity: 1.35,
                    ..default()
                },
            ));
        } else {
            commands
                .entity(entity)
                .remove::<(AtmosphereSettings, AtmosphereEnvironmentMapLight)>();
        }
    }
}
