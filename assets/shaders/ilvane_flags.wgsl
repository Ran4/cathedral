// The wet flags in the lane by the Ilvane Chapel. Between two high walls hardly any sun reaches
// them, and beside the stone of the streets, which gives back more of the light in the shade
// (`street_ground.wgsl`), they were black. They do the same here, by day and by night. In the
// pools nothing is changed by it, and in the sun very little. The churchyard of Saint Maren's is
// drawn with it too, for the grass by the wall was black at noon, and blacker under the moon.

#import bevy_pbr::pbr_fragment::pbr_input_from_standard_material

#ifdef BINDLESS
#import bevy_pbr::mesh_bindings::mesh
#endif

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::lights,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#endif

struct Shaded {
    // How many times the light of the shade they give back: by day, and then in the dark.
    lift: vec4<f32>,
}

#ifdef BINDLESS
// All of them lie in one group, and a mesh says which row of the table is its own.
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var<storage> shaded_rows: array<u32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var<storage> all_shaded: array<Shaded>;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> only_shaded: Shaded;
#endif

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
#ifdef BINDLESS
    let shaded = all_shaded[shaded_rows[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu]];
#else
    let shaded = only_shaded;
#endif
    // By day the light in the shade is warm, or white under clouds. In the dark it is blue.
    let warm = lights.ambient_color.r / max(lights.ambient_color.b, 1e-6);
    // Water is as smooth as nothing else, and shows the sky as it is.
    let stone = smoothstep(0.10, 0.30, pbr_input.material.perceptual_roughness);
    let lift = mix(1.0, mix(shaded.lift.y, shaded.lift.x, smoothstep(0.5, 1.0, warm)), stone);
    // The same light is mirrored too, and that shall be no more than before.
    pbr_input.material.reflectance = pbr_input.material.reflectance / sqrt(lift);
    pbr_input.diffuse_occlusion *= lift;
    pbr_input.specular_occlusion *= lift;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
