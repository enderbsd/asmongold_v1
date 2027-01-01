//! Slang supplies the surface properties. Bevy owns the view bindings, PBR lighting and shadows.
use bevy::{
    asset::uuid_handle,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const CITY_SHADER: Handle<Shader> = uuid_handle!("d1fadd73-ead4-4f9a-918e-0d597a2ef348");

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub(crate) struct Architecture {}

pub(crate) type CityMaterial = ExtendedMaterial<StandardMaterial, Architecture>;

impl MaterialExtension for Architecture {
    fn fragment_shader() -> ShaderRef {
        CITY_SHADER.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        CITY_SHADER.into()
    }
}

pub struct CityRenderPlugin;

impl Plugin for CityRenderPlugin {
    fn build(&self, app: &mut App) {
        let source = concat!(
            include_str!("../shaders/city.wesl"),
            "\n",
            include_str!(env!("CITY_SHADER"))
        );
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                CITY_SHADER.id(),
                Shader::from_wesl(source, "shaders/city.wesl"),
            )
            .expect("fixed city shader UUID");
        app.add_plugins(MaterialPlugin::<CityMaterial>::default());
    }
}
