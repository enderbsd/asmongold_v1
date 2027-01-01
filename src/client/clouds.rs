//! A transparent sky pass. The inward-facing sphere bounds the background pixels.
//! Slang integrates the cloud layer in world space so the view changes during flight.
use crate::{land::SUN, schedule::WorldCamera};
use bevy::{
    asset::uuid_handle, light::NotShadowCaster, prelude::*, render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const SHADER: Handle<Shader> = uuid_handle!("825e213e-745c-43e5-9b93-b91e02fdd743");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Clouds {
    #[uniform(0)]
    sun: Vec4,
}

impl Material for Clouds {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

pub struct CloudPlugin;

impl Plugin for CloudPlugin {
    fn build(&self, app: &mut App) {
        let source = concat!(
            include_str!("shaders/clouds.wesl"),
            "\n",
            include_str!(env!("CLOUD_SHADER"))
        );
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                SHADER.id(),
                Shader::from_wesl(source, "shaders/clouds.wesl"),
            )
            .expect("fixed cloud shader UUID");
        app.add_plugins(MaterialPlugin::<Clouds>::default())
            .add_systems(Startup, sky)
            .add_systems(PostUpdate, center.before(TransformSystems::Propagate));
    }
}

#[derive(Component)]
struct Sky;

fn sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut clouds: ResMut<Assets<Clouds>>,
) {
    let sphere = Sphere::new(45_000.)
        .mesh()
        .uv(32, 16)
        .with_inverted_winding()
        .expect("triangle sphere");
    commands.spawn((
        Sky,
        Mesh3d(meshes.add(sphere)),
        MeshMaterial3d(clouds.add(Clouds {
            sun: SUN.normalize().extend(0.),
        })),
        NotShadowCaster,
    ));
}

fn center(
    camera: Single<&Transform, With<WorldCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<WorldCamera>)>,
) {
    sky.translation = camera.translation;
}
