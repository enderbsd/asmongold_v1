//! Interactive and offscreen PBR material, facade, and street calibration gallery
//! modeled on Hexsaga's `Stage::gallery()`, running on the game's exact Bevy deferred
//! atmosphere, exposure, SSR, contact-shadow, and `CityMaterial` Slang pipeline.
#![forbid(unsafe_code)]

use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    app::{AppExit, ScheduleRunnerPlugin},
    asset::RenderAssetUsages,
    camera::{Exposure, Hdr, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::AccumulatedMouseMotion,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, SunDisk,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    mesh::{Indices, PrimitiveTopology},
    pbr::{
        AtmosphereSettings, ContactShadows, DefaultOpaqueRendererMethod,
        ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
        ScreenSpaceReflections,
    },
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    winit::WinitPlugin,
};
use gameplay::{CityMaterial, CityRenderPlugin, CloudPlugin, SUN, daylight_ev};
use std::{
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    time::Duration,
};

const FACADE_PALETTE: [[f32; 3]; 8] = [
    [0.58, 0.37, 0.29], // 0: Pre-war brownstone
    [0.67, 0.44, 0.33], // 1: Warm terracotta brick
    [0.79, 0.75, 0.66], // 2: Classic limestone
    [0.85, 0.81, 0.71], // 3: Art Deco cream
    [0.63, 0.61, 0.58], // 4: Mid-century granite
    [0.52, 0.56, 0.61], // 5: Modern slate concrete
    [0.45, 0.61, 0.74], // 6: Blue-glass curtain wall
    [0.66, 0.77, 0.85], // 7: Silver-ice supertall
];

struct CameraPreset {
    name: &'static str,
    eye: Vec3,
    target: Vec3,
}

const PRESETS: [CameraPreset; 4] = [
    CameraPreset {
        name: "overview",
        eye: Vec3::new(0.0, 5.2, 18.5),
        target: Vec3::new(0.0, 2.2, -3.5),
    },
    CameraPreset {
        name: "metals",
        eye: Vec3::new(0.0, 1.9, 9.6),
        target: Vec3::new(0.0, 1.15, 0.0),
    },
    CameraPreset {
        name: "facades",
        eye: Vec3::new(5.5, 4.0, 4.8),
        target: Vec3::new(7.5, 4.2, -6.5),
    },
    CameraPreset {
        name: "street",
        eye: Vec3::new(0.0, 1.7, 15.8),
        target: Vec3::new(0.0, 0.0, 6.2),
    },
];

struct SunPreset {
    label: &'static str,
    direction: Vec3,
}

const SUN_PRESETS: [SunPreset; 4] = [
    SunPreset {
        label: "Game Daylight",
        direction: SUN,
    },
    SunPreset {
        label: "High Noon",
        direction: Vec3::new(-0.32, 0.94, 0.35),
    },
    SunPreset {
        label: "Golden Hour",
        direction: Vec3::new(-0.92, 0.24, 0.30),
    },
    SunPreset {
        label: "Low Dusk",
        direction: Vec3::new(-0.96, 0.11, 0.25),
    },
];

macro_rules! component {
    ($($t:ty),+ $(,)?) => {
        $(
            impl Component for $t {
                const STORAGE_TYPE: bevy::ecs::component::StorageType =
                    bevy::ecs::component::StorageType::Table;
                type Mutability = bevy::ecs::component::Mutable;
            }
        )+
    };
}

macro_rules! resource {
    ($($t:ty),+ $(,)?) => {
        $(
            impl Component for $t {
                const STORAGE_TYPE: bevy::ecs::component::StorageType =
                    bevy::ecs::component::StorageType::SparseSet;
                type Mutability = bevy::ecs::component::Mutable;

                fn register_required_components(
                    requiree: bevy::ecs::component::ComponentId,
                    required_components: &mut bevy::ecs::component::RequiredComponentsRegistrator<'_, '_>,
                ) {
                    required_components.register_required::<bevy::ecs::resource::IsResource>(
                        move || bevy::ecs::resource::IsResource::new(requiree),
                    );
                }
            }
            impl Resource for $t {}
        )+
    };
}

struct GalleryCamera {
    yaw: f32,
    pitch: f32,
}

struct GallerySun;

struct Backdrop;

struct HudText;

struct GalleryState {
    preset: usize,
    sun: usize,
    tonemap: usize,
    ssr_on: bool,
    backdrop_on: bool,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            preset: 0,
            sun: 0,
            tonemap: 0,
            ssr_on: true,
            backdrop_on: true,
        }
    }
}

struct ShotRunner {
    out_dir: PathBuf,
    target: Handle<Image>,
    view: usize,
    warmup: usize,
    waiting: bool,
}

component!(GalleryCamera, GallerySun, Backdrop, HudText);
resource!(GalleryState, ShotRunner);

fn main() {
    let shot_out = std::env::var_os("SWARM_GALLERY_OUT").map(PathBuf::from);
    let mut app = App::new();
    if let Some(out_dir) = shot_out {
        app.add_plugins(DefaultPlugins.build().disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
            .insert_resource(ShotRunner {
                out_dir,
                target: Handle::default(),
                view: 0,
                warmup: 0,
                waiting: false,
            })
            .add_systems(PostStartup, setup_offscreen_target)
            .add_systems(PostUpdate, drive_shots.before(TransformSystems::Propagate));
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Swarm Material & Street Calibration Gallery".into(),
                resolution: (1600, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_hud)
        .add_systems(Update, (fly_camera, gallery_controls, update_hud));
    }

    app.init_resource::<Assets<ScatteringMedium>>()
        .init_resource::<GalleryState>()
        .insert_resource(DefaultOpaqueRendererMethod::deferred())
        .insert_resource(GlobalAmbientLight {
            brightness: 0.0,
            ..default()
        })
        .add_plugins((CityRenderPlugin, CloudPlugin))
        .add_systems(Startup, setup_gallery)
        .run();
}

fn ssr_config() -> ScreenSpaceReflections {
    ScreenSpaceReflections {
        max_perceptual_roughness: 0.34..0.48,
        thickness: 0.6,
        linear_steps: 32,
        linear_march_exponent: 2.0,
        bisection_steps: 4,
        use_secant: true,
        ..default()
    }
}

fn camera_angles(eye: Vec3, target: Vec3) -> (f32, f32) {
    let dir = (target - eye).normalize_or_zero();
    let yaw = (-dir.x).atan2(-dir.z);
    let pitch = dir.y.clamp(-0.99, 0.99).asin();
    (yaw, pitch)
}

fn make_city_quad(
    corners: [[f32; 3]; 4],
    normal: [f32; 3],
    uv0: [[f32; 2]; 4],
    uv1: [f32; 2],
    color: [f32; 4],
) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, corners.to_vec());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![normal; 4]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv0.to_vec());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![uv1; 4]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; 4]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    mesh
}

fn make_city_box(size: Vec3, style: [f32; 2], color: [f32; 4]) -> Mesh {
    let mut mesh = Cuboid::from_size(size).mesh().build();
    let count = mesh.count_vertices();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![style; count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; count]);
    mesh
}

fn spawn_reference_spheres(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // Neutral gallery floor plinth under the reference spheres (Hexsaga Stage::gallery style).
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(22.0, 0.2, 4.4))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.45, 0.44, 0.42),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.1, 0.0),
    ));

    let sphere_mesh = meshes.add(Sphere::new(0.95).mesh().uv(64, 32));
    // Left-to-right:
    // 0: Current buggy facade metal (albedo 0.14, rough 0.82, metal 0.82)
    // 1: Brushed Stainless Steel (true PBR F0 0.68, rough 0.22, metal 1.0)
    // 2: Anodized Aluminum (F0 0.84, rough 0.30, metal 1.0)
    // 3: Architectural Bronze (F0 0.72/0.52/0.30, rough 0.26, metal 1.0)
    // 4: Galvanized Zinc / Rooftop Steel (F0 0.58, rough 0.38, metal 1.0)
    // 5: Coated Curtain-Wall Glass (IOR 1.82 -> reflectance 0.73, rough 0.06)
    // 6: Classic NYC Limestone (diffuse dielectric reference, rough 0.82)
    let swatches: [([f32; 3], f32, f32, f32); 7] = [
        ([0.14, 0.17, 0.20], 0.82, 0.82, 0.50),
        ([0.66, 0.68, 0.70], 1.00, 0.22, 0.50),
        ([0.82, 0.84, 0.86], 1.00, 0.30, 0.50),
        ([0.72, 0.52, 0.30], 1.00, 0.26, 0.50),
        ([0.56, 0.59, 0.62], 1.00, 0.38, 0.50),
        ([0.02, 0.05, 0.08], 0.00, 0.06, 0.73),
        ([0.45, 0.42, 0.37], 0.00, 0.82, 0.42),
    ];

    for (idx, &(rgb, metallic, roughness, reflectance)) in swatches.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "swatch index <= 6")]
        let x = (idx as f32 - 3.0) * 2.55;
        commands.spawn((
            Mesh3d(sphere_mesh.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::linear_rgb(rgb[0], rgb[1], rgb[2]),
                metallic,
                perceptual_roughness: roughness,
                reflectance,
                ..default()
            })),
            Transform::from_xyz(x, 1.15, 0.0),
        ));
    }
}

fn spawn_facade_row(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city_mat: &Handle<CityMaterial>,
) {
    // All 8 `city.slang` architectural styles at true 1:1 scale (2 bays = 6.4 m wide, 3 floors = 10.8 m tall).
    for (style, &rgb) in FACADE_PALETTE.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "style index <= 7")]
        let x0 = (style as f32 - 4.0) * 6.8 + 0.2;
        let x1 = x0 + 6.4;
        let z = -6.5;
        #[expect(clippy::cast_precision_loss, reason = "style index <= 7")]
        let style_f = style as f32;
        #[expect(clippy::cast_precision_loss, reason = "seed fits f32")]
        let seed_f = (style * 97 + 13) as f32;
        let wall = make_city_quad(
            [[x0, 0.0, z], [x1, 0.0, z], [x1, 10.8, z], [x0, 10.8, z]],
            [0.0, 0.0, 1.0],
            [[0.0, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 3.0]],
            [style_f, seed_f],
            [rgb[0], rgb[1], rgb[2], 1.0],
        );
        commands.spawn((
            Mesh3d(meshes.add(wall)),
            MeshMaterial3d(city_mat.clone()),
            Transform::IDENTITY,
        ));
    }

    // Close-up 3D architectural detail blocks right in front of the curtain-wall swatches (z = -3.6):
    // Stone cornice (12), Galvanized Zinc HVAC (13, 0.32), Brushed Steel Spire (13, 0.22), Cedar Water Tower (14).
    let props: [(f32, Vec3, [f32; 2], [f32; 4]); 4] = [
        (
            -5.2,
            Vec3::new(2.2, 1.2, 1.2),
            [12.0, 0.0],
            [0.40, 0.38, 0.34, 1.0],
        ),
        (
            -1.8,
            Vec3::new(2.0, 1.5, 1.4),
            [13.0, 0.32],
            [0.58, 0.61, 0.65, 1.0],
        ),
        (
            1.8,
            Vec3::new(1.6, 2.2, 1.6),
            [13.0, 0.22],
            [0.70, 0.73, 0.77, 1.0],
        ),
        (
            5.2,
            Vec3::new(1.8, 2.0, 1.8),
            [14.0, 0.0],
            [0.29, 0.17, 0.10, 1.0],
        ),
    ];
    for (x, size, style, color) in props {
        commands.spawn((
            Mesh3d(meshes.add(make_city_box(size, style, color))),
            MeshMaterial3d(city_mat.clone()),
            Transform::from_xyz(x, size.y * 0.5, -3.6),
        ));
    }
}

fn spawn_street_comparison(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    city_mat: &Handle<CityMaterial>,
) {
    // Left half (x = -14..0): CURRENT `CityMaterial` Asphalt (style 9) + Sidewalk (style 12).
    let cur_asphalt = make_city_quad(
        [
            [-14.0, 0.01, 14.5],
            [0.0, 0.01, 14.5],
            [0.0, 0.01, 2.5],
            [-14.0, 0.01, 2.5],
        ],
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [9.0, 0.0],
        [0.050, 0.050, 0.049, 1.0],
    );
    commands.spawn((
        Mesh3d(meshes.add(cur_asphalt)),
        MeshMaterial3d(city_mat.clone()),
    ));
    let cur_sidewalk = make_city_quad(
        [
            [-14.0, 0.14, 5.2],
            [0.0, 0.14, 5.2],
            [0.0, 0.14, 2.5],
            [-14.0, 0.14, 2.5],
        ],
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        [12.0, 0.0],
        [0.29, 0.285, 0.265, 1.0],
    );
    commands.spawn((
        Mesh3d(meshes.add(cur_sidewalk)),
        MeshMaterial3d(city_mat.clone()),
    ));

    // Right half (x = 0..14): Target PBR Street Reference (neutral charcoal asphalt, granite curb,
    // double-yellow centerline, thermoplastic crosswalk bars, damp tire track, concrete sidewalk).
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(14.0, 0.02, 12.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.048, 0.048, 0.047),
            perceptual_roughness: 0.78,
            metallic: 0.0,
            reflectance: 0.45,
            ..default()
        })),
        Transform::from_xyz(7.0, 0.0, 8.5),
    ));
    // Tire-worn slightly smoother asphalt lane strip.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(14.0, 0.005, 1.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.036, 0.036, 0.037),
            perceptual_roughness: 0.34,
            metallic: 0.0,
            reflectance: 0.55,
            ..default()
        })),
        Transform::from_xyz(7.0, 0.012, 7.6),
    ));
    // Double yellow NYC centerline.
    let yellow = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.68, 0.46, 0.04),
        perceptual_roughness: 0.52,
        ..default()
    });
    for dz in [-0.14_f32, 0.14] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(13.6, 0.006, 0.12))),
            MeshMaterial3d(yellow.clone()),
            Transform::from_xyz(7.0, 0.014, 10.2 + dz),
        ));
    }
    // White crosswalk zebra bars.
    let white = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.62, 0.61, 0.58),
        perceptual_roughness: 0.55,
        ..default()
    });
    for i in 0..5 {
        #[expect(clippy::cast_precision_loss, reason = "crosswalk bar index <= 4")]
        let z = 6.2 + i as f32 * 1.15;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.6, 0.007, 0.55))),
            MeshMaterial3d(white.clone()),
            Transform::from_xyz(2.1, 0.015, z),
        ));
    }
    // Raised granite curb stone + concrete sidewalk slab.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(14.0, 0.16, 0.22))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.32, 0.31, 0.29),
            perceptual_roughness: 0.72,
            ..default()
        })),
        Transform::from_xyz(7.0, 0.08, 5.2),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(14.0, 0.14, 2.7))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.28, 0.275, 0.255),
            perceptual_roughness: 0.84,
            ..default()
        })),
        Transform::from_xyz(7.0, 0.07, 3.85),
    ));
}

fn spawn_reflective_backdrop(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    city_mat: &Handle<CityMaterial>,
) {
    // High-contrast sunlit towers behind the camera (z = +26, facing -Z) so metals & glass
    // can reflect real urban geometry via SSR when toggled on with `B`.
    let towers: [(f32, f32, f32, f32, [f32; 3]); 5] = [
        (-20.0, 9.6, 28.8, 6.0, [0.45, 0.61, 0.74]),
        (-9.6, 9.6, 36.0, 3.0, [0.85, 0.81, 0.71]),
        (0.0, 9.6, 43.2, 7.0, [0.66, 0.77, 0.85]),
        (9.6, 9.6, 32.4, 1.0, [0.67, 0.44, 0.33]),
        (20.0, 9.6, 25.2, 2.0, [0.79, 0.75, 0.66]),
    ];
    for (idx, (cx, w, h, style, rgb)) in towers.into_iter().enumerate() {
        let x0 = cx - w * 0.5;
        let x1 = cx + w * 0.5;
        let z = 26.0;
        #[expect(clippy::cast_precision_loss, reason = "tower index <= 4")]
        let seed = (idx * 53 + 7) as f32;
        let wall = make_city_quad(
            [[x1, 0.0, z], [x0, 0.0, z], [x0, h, z], [x1, h, z]],
            [0.0, 0.0, -1.0],
            [[0.0, 0.0], [3.0, 0.0], [3.0, h / 3.6], [0.0, h / 3.6]],
            [style, seed],
            [rgb[0], rgb[1], rgb[2], 1.0],
        );
        commands.spawn((
            Backdrop,
            Mesh3d(meshes.add(wall)),
            MeshMaterial3d(city_mat.clone()),
        ));
    }
}

fn setup_gallery(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut city_materials: ResMut<Assets<CityMaterial>>,
    mut media: ResMut<Assets<ScatteringMedium>>,
) {
    let city_mat = city_materials.add(CityMaterial::default());

    // Wide surrounding asphalt ground plane so the horizon matches street level.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(800.0, 800.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::linear_rgb(0.055, 0.056, 0.058),
            perceptual_roughness: 0.86,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.02, 0.0),
    ));

    spawn_reference_spheres(&mut commands, &mut meshes, &mut materials);
    spawn_facade_row(&mut commands, &mut meshes, &city_mat);
    spawn_street_comparison(&mut commands, &mut meshes, &mut materials, &city_mat);
    spawn_reflective_backdrop(&mut commands, &mut meshes, &city_mat);

    commands.spawn((
        GallerySun,
        DirectionalLight {
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 14.0,
            maximum_distance: 200.0,
            ..default()
        }
        .build(),
        SunDisk::EARTH,
        Transform::from_translation(SUN).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn(Atmosphere::earth(
        media.add(ScatteringMedium::earth(256, 256)),
    ));

    let p = &PRESETS[0];
    let (yaw, pitch) = camera_angles(p.eye, p.target);
    commands.spawn((
        GalleryCamera { yaw, pitch },
        Camera3d::default(),
        Hdr,
        Exposure {
            ev100: daylight_ev(SUN.normalize().y),
        },
        Tonemapping::AcesFitted,
        Msaa::Off,
        TemporalAntiAliasing::default(),
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight::default(),
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            ..default()
        },
        ssr_config(),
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
            fov: 55_f32.to_radians(),
            near: 0.06,
            far: 4_000.0,
            ..default()
        }),
        Transform::from_translation(p.eye).looking_at(p.target, Vec3::Y),
    ));
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        HudText,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(14.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.72)),
    ));
}

fn update_hud(state: Res<GalleryState>, mut text: Single<&mut Text, With<HudText>>) {
    let state = state.into_inner();
    let tonemap_label = match state.tonemap {
        0 => "AcesFitted",
        1 => "KhronosPbrNeutral",
        _ => "SomewhatBoring",
    };
    let sun = &SUN_PRESETS[state.sun];
    let ev = daylight_ev(sun.direction.normalize().y);
    text.0 = format!(
        " Gallery [1-4]: {}  |  Sun [L]: {} (EV {:.2})  |  Tonemap [T]: {}  |  SSR [R]: {}  |  Backdrop [B]: {}\n \
         Fly: WASD + Q/E + Right-Mouse  |  Spheres L->R: CurrentMetal, Steel, Aluminum, Bronze, Zinc, Glass, Limestone",
        PRESETS[state.preset].name,
        sun.label,
        ev,
        tonemap_label,
        if state.ssr_on { "ON" } else { "OFF" },
        if state.backdrop_on { "ON" } else { "OFF" },
    );
}

fn gallery_controls(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<GalleryState>,
    camera: Single<
        (
            Entity,
            &mut Transform,
            &mut GalleryCamera,
            &mut Exposure,
            &mut Tonemapping,
        ),
        Without<GallerySun>,
    >,
    mut sun_tf: Single<&mut Transform, With<GallerySun>>,
    mut backdrops: Query<&mut Visibility, With<Backdrop>>,
) {
    let keys = keys.into_inner();
    let (cam_entity, mut cam_tf, mut cam, mut exposure, mut tonemap) = camera.into_inner();
    for (idx, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .into_iter()
    .enumerate()
    {
        if keys.just_pressed(key) {
            state.preset = idx;
            let p = &PRESETS[idx];
            *cam_tf = Transform::from_translation(p.eye).looking_at(p.target, Vec3::Y);
            let (yaw, pitch) = camera_angles(p.eye, p.target);
            cam.yaw = yaw;
            cam.pitch = pitch;
        }
    }

    if keys.just_pressed(KeyCode::KeyL) {
        state.sun = (state.sun + 1) % SUN_PRESETS.len();
        let dir = SUN_PRESETS[state.sun].direction;
        **sun_tf = Transform::from_translation(dir).looking_at(Vec3::ZERO, Vec3::Y);
        exposure.ev100 = daylight_ev(dir.normalize().y);
    }

    if keys.just_pressed(KeyCode::KeyT) {
        state.tonemap = (state.tonemap + 1) % 3;
        *tonemap = match state.tonemap {
            0 => Tonemapping::AcesFitted,
            1 => Tonemapping::KhronosPbrNeutral,
            _ => Tonemapping::SomewhatBoringDisplayTransform,
        };
    }

    if keys.just_pressed(KeyCode::KeyR) {
        state.ssr_on = !state.ssr_on;
        if state.ssr_on {
            commands.entity(cam_entity).insert(ssr_config());
        } else {
            commands
                .entity(cam_entity)
                .remove::<ScreenSpaceReflections>();
        }
    }

    if keys.just_pressed(KeyCode::KeyB) {
        state.backdrop_on = !state.backdrop_on;
        let vis = if state.backdrop_on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut v in &mut backdrops {
            *v = vis;
        }
    }
}

fn fly_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    camera: Single<(&mut Transform, &mut GalleryCamera)>,
) {
    let (time, keys, buttons, motion) = (
        time.into_inner(),
        keys.into_inner(),
        buttons.into_inner(),
        motion.into_inner(),
    );
    let (mut tf, mut cam) = camera.into_inner();
    if buttons.pressed(MouseButton::Right) {
        let delta = motion.delta;
        cam.yaw -= delta.x * 0.003;
        cam.pitch = (cam.pitch - delta.y * 0.003).clamp(-1.45, 1.45);
        tf.rotation = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0);
    }
    let speed = if keys.pressed(KeyCode::ShiftLeft) {
        16.0
    } else {
        5.5
    };
    let mut move_dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        move_dir += *tf.forward();
    }
    if keys.pressed(KeyCode::KeyS) {
        move_dir += *tf.back();
    }
    if keys.pressed(KeyCode::KeyA) {
        move_dir += *tf.left();
    }
    if keys.pressed(KeyCode::KeyD) {
        move_dir += *tf.right();
    }
    if keys.pressed(KeyCode::KeyE) {
        move_dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::KeyQ) {
        move_dir -= Vec3::Y;
    }
    if move_dir.length_squared() > 0.0 {
        tf.translation += move_dir.normalize() * speed * time.delta_secs();
    }
}

fn setup_offscreen_target(
    mut camera: Single<&mut RenderTarget, With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
    mut runner: ResMut<ShotRunner>,
) {
    let mut image = Image::new_target_texture(1920, 1080, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    **camera = RenderTarget::Image(handle.clone().into());
    runner.target = handle;
}

fn write_ppm(path: &Path, image: &Image) {
    let width = image.width();
    let height = image.height();
    let Some(data) = image.data.as_deref() else {
        return;
    };
    let mut out = Vec::with_capacity(32 + (width * height * 3) as usize);
    let _ = write!(&mut out, "P6\n{width} {height}\n255\n");
    for px in data.as_chunks::<4>().0 {
        out.extend_from_slice(&px[..3]);
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, out).expect("write gallery capture");
}

fn on_shot_captured(
    mut captured: On<ScreenshotCaptured>,
    mut runner: ResMut<ShotRunner>,
    mut exit: MessageWriter<AppExit>,
) {
    let image = &captured.event_mut().image;
    let preset = &PRESETS[runner.view];
    let path = runner.out_dir.join(format!("{}.ppm", preset.name));
    write_ppm(&path, image);
    println!(
        "Captured {} ({}x{})",
        path.display(),
        image.width(),
        image.height()
    );
    runner.view += 1;
    runner.warmup = 0;
    runner.waiting = false;
    if runner.view >= PRESETS.len() {
        exit.write(AppExit::Success);
    }
}

fn drive_shots(
    mut commands: Commands,
    mut runner: ResMut<ShotRunner>,
    mut camera: Single<&mut Transform, With<GalleryCamera>>,
) {
    if runner.view >= PRESETS.len() {
        return;
    }
    let preset = &PRESETS[runner.view];
    **camera = Transform::from_translation(preset.eye).looking_at(preset.target, Vec3::Y);
    if runner.waiting {
        return;
    }
    runner.warmup += 1;
    if runner.warmup >= 40 {
        runner.waiting = true;
        commands
            .spawn(Screenshot::image(runner.target.clone()))
            .observe(on_shot_captured);
    }
}
