// Clothes, hats and bare arms, dyed for each person. The picture is painted in neutral grey wherever
// a dye goes; uv_b.x says which one: 0 as painted, 1 the coat's, 2 the legs', 3 the skin's, 4 the
// linen's. The person's four colours are packed in the mesh tag, eight bits each (figures.rs, `dyes`).
// 5 is the nape's, which every sitter has a certain way after the skin (figures.rs, `FIRST_NAPE`).

#import bevy_pbr::{
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
}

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
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif
#endif

struct Palette {
    colours: array<vec4<f32>, 192>,
}

#ifdef BINDLESS
// The clothes of all lie in one group, and a mesh says which row of the table is its own.
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var<storage> dyed_rows: array<u32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var<storage> all_palettes: array<Palette>;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> palette: Palette;
#endif

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

#ifdef VERTEX_UVS_B
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    let which = u32(round(in.uv_b.x));
    if which > 0u {
        let nape = which == 5u;
        let dye = select(which, 3u, nape) - 1u;
        let slot = ((get_tag(in.instance_index) >> (8u * dye)) & 255u) + select(0u, 53u, nape);
#ifdef BINDLESS
        let own = dyed_rows[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
        pbr_input.material.base_color *= all_palettes[own].colours[slot];
#else
        pbr_input.material.base_color *= palette.colours[slot];
#endif
    }
#endif
#endif

    // By a fire each cloth gives back the glow of the room in its own colour (body/firelight.rs).
    let glow = pbr_input.material.emissive;
    pbr_input.material.emissive = vec4(glow.rgb * pbr_input.material.base_color.rgb, glow.a);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif
    return out;
}
