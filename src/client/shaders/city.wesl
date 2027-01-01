import bevy_pbr::render::{
    mesh_view_bindings::globals,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

// The pinned Slang compiler suffixes WGSL export and member names with _0.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, front);
    let pixel = length(fwidth(in.world_position.xyz));
    let surface = citySurface_0(in.uv, in.uv_b, in.color.rgb, in.world_position.xyz,
        normalize(in.world_normal), pbr.V, fwidth(in.uv), pixel, globals.time);
    pbr.N = surface.direction_0;
    pbr.material.base_color = vec4(surface.albedo_0, 1.0);
    pbr.material.perceptual_roughness = surface.roughness_0;
    pbr.material.metallic = surface.metal_0;
    pbr.material.reflectance = vec3(surface.specular_0);
    pbr.material.emissive = vec4(surface.glow_0, 0.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, apply_pbr_lighting(pbr));
    return out;
}
