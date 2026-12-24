// Ombreval window panes: leaded glass that goes see-through up close.
// Extends the StandardMaterial fragment: within `fade.y` metres of the
// camera the pane's alpha slides down toward `fade.z`, so the room shell
// behind the glass reads. Past `fade.y` the opaque pane carries the same
// candlelight by itself and the hollow buildings are never on screen.

#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    mesh_view_bindings::view,
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif
#endif

struct WindowGlassMaterial {
    // x: metres where the pane is at its clearest, y: metres where it is
    // fully opaque again, z: the point-blank alpha, w: padding.
    fade: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100)
var<uniform> window_glass: WindowGlassMaterial;

// Zero is the sky contribution in unlit rooms. Each real aperture has
// one other slot, shared by its glass and all five faces of its recess.
@group(#{MATERIAL_BIND_GROUP}) @binding(101)
var<storage, read> candles: array<f32>;

fn candlelight(point: vec3<f32>, slot: u32) -> vec3<f32> {
    let flame = candles[slot];
    if flame <= 0.0 {
        return vec3<f32>(0.0);
    }
    // A small, off-centre source below the crossbar. A honey-coloured
    // core falls off into warm plaster as it travels round the reveals.
    let side = fract(f32(slot) * 0.618034) - 0.5;
    let delta = point - vec3<f32>(side * 0.68, -0.22, 1.17);
    let pool = 1.0 / (1.0 + 7.5 * dot(delta, delta));
    let amber = vec3<f32>(1.0, 0.39, 0.075);
    let core = vec3<f32>(1.0, 0.72, 0.32);
    return flame * (amber * (0.085 + 1.55 * pool) + core * (1.3 * pool * pool));
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

#ifdef PREPASS_PIPELINE
    // Depth-only views (the shadow maps) keep the pane fully opaque, so
    // glass still stops the sun from streaming straight through a building.
    let out = deferred_output(in, pbr_input);
#else
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
    let room = (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u;
    var daylight = 1.0;
    var glow = vec3<f32>(0.0);
#ifdef VERTEX_UVS_B
    // The Stone House grate and Ilvane squint have no window coordinates.
    daylight = candles[0u];
    glow = candlelight(vec3<f32>(in.uv, in.uv_b.y), u32(round(in.uv_b.x)));
#ifdef VERTEX_COLORS
    glow *= in.color.rgb;
#endif
#endif

    var out: FragmentOutput;
    if room {
        out.color = vec4<f32>(pbr_input.material.base_color.rgb * daylight, 1.0);
    } else {
        let dist = distance(in.world_position.xyz, view.world_position);
        let opacity = mix(
            window_glass.fade.z,
            1.0,
            smoothstep(window_glass.fade.x, window_glass.fade.y, dist),
        );
        pbr_input.material.base_color.a *= opacity;
        pbr_input.material.base_color =
            alpha_discard(pbr_input.material, pbr_input.material.base_color);
        pbr_input.material.emissive *= vec4<f32>(vec3<f32>(daylight), 1.0);
        // The light in the shade comes from everywhere, and a pane would mirror it even from
        // where the sky is black. By night only the sky and the lamps are seen in the glass.
        pbr_input.diffuse_occlusion *= candles[0u];
        out.color = apply_pbr_lighting(pbr_input);
    }
    // Blend between two images of the same pool. Add it before fog and
    // tone mapping, once per surface, with no second alpha attenuation.
    out.color += vec4<f32>(glow, 0.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
