// The surfaces under the old Gaunt house. The light from the sky knows of no roof, and in
// Bevy an occlusion texture shades the matt part of it alone: a wet floor would mirror the
// open sky in the middle of the house. So every corner of these meshes has, in its second
// place in the picture, how much of the sky reaches it (x), and how bright a white thing
// would be there in the light of the lanterns that the walls throw back, in cd/m2 (y). The
// same for the day that comes in through the arch is where a colour has its opacity.
// `scripts/gaunt/build_gaunt.py` works them out.

#import bevy_pbr::pbr_fragment::pbr_input_from_standard_material

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif
#endif

struct Roofed {
    // The colour of the light of the lanterns.
    lanterns: vec4<f32>,
    // The colour of the day, as much of it as there is now. The last says how much that is.
    day: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100)
var<uniform> roofed: Roofed;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
    var thrown_back = vec3<f32>(0.0);
#ifdef VERTEX_UVS_B
    // Joints and pits that turn away from the room are darker, though the corners of the
    // mesh know nothing of them.
    let relief = abs(dot(pbr_input.N, normalize(pbr_input.world_normal)));
    var light = roofed.lanterns.rgb * in.uv_b.y;
#ifdef VERTEX_COLORS
    light += roofed.day.rgb * in.color.a;
#endif
    thrown_back = pbr_input.material.base_color.rgb * light
        * pbr_input.diffuse_occlusion * (relief * relief * relief * view.exposure);
    // The light that an eye makes out in the dark comes from everywhere, and a wet floor by
    // an opening would mirror it all night. In the open, on the outer wall, it is left alone.
    let seen = in.uv_b.x;
    let sky = seen * mix(mix(0.3, 1.0, seen * seen), 1.0, roofed.day.w);
    pbr_input.diffuse_occlusion *= sky;
    pbr_input.specular_occlusion *= 0.7 * sky + 0.3 * seen * seen * sky;
#endif
#ifdef VERTEX_COLORS
    // In a lantern the flame shines and the panes only glimmer.
    pbr_input.material.emissive *= vec4<f32>(in.color.rgb, 1.0);
#endif
    pbr_input.material.base_color.a = 1.0;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input) + vec4<f32>(thrown_back, 0.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
