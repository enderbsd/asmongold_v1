//! World-space condensation behind the animated shoulders. Only the render plugin
//! needs a GPU. The same motion, geometry and lifetime code runs in headless tests.
mod ribbon;

use crate::{
    land::SUN,
    player::{CameraRig, PlayerMotion},
    schedule::{MatchState, RenderSet},
};
use bevy::{
    asset::uuid_handle,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use ribbon::Path;

const SHADER: Handle<Shader> = uuid_handle!("bd39bc6c-d4bd-4dbc-baa3-1907e431abde");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Vapour {
    #[uniform(0)]
    sun: Vec4,
}

impl Material for Vapour {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub struct CondensationPlugin;

impl Plugin for CondensationPlugin {
    fn build(&self, app: &mut App) {
        let source = concat!(
            include_str!("../shaders/condensation.wesl"),
            "\n",
            include_str!(env!("CONDENSATION_SHADER"))
        );
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                SHADER.id(),
                Shader::from_wesl(source, "shaders/condensation.wesl"),
            )
            .expect("fixed condensation shader UUID");
        app.add_plugins(MaterialPlugin::<Vapour>::default());
    }
}

/// Width and length in metres, speed in m/s, dissipation in virtual seconds.
#[derive(Resource)]
pub struct CondensationConfig {
    pub minimum_speed: f32,
    pub cruise_opacity: f32,
    pub boost_opacity: f32,
    pub cruise_length: f32,
    pub boost_length: f32,
    pub cruise_width: f32,
    pub boost_width: f32,
    pub turbulence: f32,
    pub dissipation_time: f32,
}

impl Default for CondensationConfig {
    fn default() -> Self {
        Self {
            minimum_speed: 12.,
            cruise_opacity: 0.06,
            boost_opacity: 0.18,
            cruise_length: 2.5,
            boost_length: 7.,
            cruise_width: 0.06,
            boost_width: 0.16,
            turbulence: 1.,
            dissipation_time: 0.25,
        }
    }
}

#[derive(Resource, Default, Clone, Copy)]
pub(crate) struct Shoulders {
    pub center: Vec3,
    pub roots: [Vec3; 2],
}

/// One persistent, reusable ribbon per side of the third-person rig.
#[derive(Component)]
pub struct FlightRibbon(usize);

pub(super) fn setup(app: &mut App) {
    app.init_resource::<Shoulders>()
        .init_resource::<CondensationConfig>()
        .init_resource::<Assets<Vapour>>()
        .init_resource::<Path>()
        .add_systems(Startup, spawn)
        .add_systems(Update, update.in_set(RenderSet::Vfx));
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vapour: ResMut<Assets<Vapour>>,
) {
    let material = vapour.add(Vapour {
        sun: SUN.normalize().extend(0.),
    });
    for side in 0..2 {
        commands.spawn((
            FlightRibbon(side),
            Mesh3d(meshes.add(ribbon::mesh())),
            MeshMaterial3d(material.clone()),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
        ));
    }
}

fn update(
    (state, time, camera): (Res<MatchState>, Res<Time<Virtual>>, Res<CameraRig>),
    (motion, shoulders, config): (Res<PlayerMotion>, Res<Shoulders>, Res<CondensationConfig>),
    mut path: ResMut<Path>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ribbons: Query<(&FlightRibbon, &Mesh3d, &mut Visibility)>,
) {
    let state = state.into_inner();
    let camera = camera.into_inner();
    let dt = time.into_inner().delta_secs();
    if state.reset || camera.inside {
        path.clear();
    } else if !state.active || dt <= 0. {
        return;
    } else {
        path.advance(
            *shoulders.into_inner(),
            &motion.into_inner().flight,
            config.into_inner(),
            dt,
        );
    }
    for (side, handle, mut visible) in &mut ribbons {
        if path.visible() {
            let mut mesh = meshes.get_mut(&handle.0).expect("persistent ribbon");
            path.draw(&mut mesh, side.0, camera.eye);
            visible.set_if_neq(Visibility::Inherited);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
}
