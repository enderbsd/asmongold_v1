import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sun: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = in.world_position.xyz - view.world_position.xyz;
    return condensation_0(in.uv, in.color, ray, sun.xyz, fwidth(in.uv.x), fwidth(in.color.x));
}
