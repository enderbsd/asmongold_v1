import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sun: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - view.world_position.xyz);
    let dither = fract(52.982 * fract(dot(floor(in.position.xy), vec2(0.06711056, 0.00583715))));
    let jitter = fract(dither + 0.618034 * f32(globals.frame_count % 64u));
    return cloudLight_0(view.world_position.xyz, ray, sun.xyz, globals.time, jitter);
}
