// Ombreval window panes: small quarries of old glass in lead, each a little
// askew and with a tone of its own. Extends the StandardMaterial fragment:
// within `fade.y` metres of the camera the pane's alpha slides down toward
// `fade.z`, so the dark room behind the glass is seen as well as the sky in
// it. Past `fade.y` the opaque pane carries the same candlelight by itself
// and the hollow buildings are never on screen.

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
    // fully opaque again, z: the point-blank alpha, w: how much of the light in
    // the shade the pane mirrors by day.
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

struct Quarry {
    // Three numbers of its own, from 0 to 1.
    own: vec3<f32>,
    // How much of the lead round it is in this pixel.
    lead: f32,
}

// `at` is in metres from the middle of the window, and `pixel` is as wide as
// one there. Upright quarries in two windows of three, lozenges in the third.
fn quarry(at: vec2<f32>, slot: u32, pixel: f32) -> Quarry {
    var spacing = vec2<f32>(0.135, 0.17);
    var place = at / spacing;
    if slot % 3u == 0u {
        let across = at / vec2<f32>(0.17, 0.24);
        place = vec2<f32>(across.x + across.y, across.x - across.y);
        spacing = vec2<f32>(0.1387);
    }
    let to_lead = (0.5 - abs(fract(place) - 0.5)) * spacing;
    let seen = clamp((0.0045 - min(to_lead.x, to_lead.y)) / pixel + 0.5, 0.0, 1.0);
    // Where a quarry is a pixel or two, the mean of glass and lead.
    let far = smoothstep(0.04, 0.10, pixel);
    let seed = vec3<f32>(floor(place), f32(slot % 512u));
    var out: Quarry;
    out.lead = mix(seen, 0.12, far);
    out.own = mix(
        fract(sin(vec3<f32>(
            dot(seed, vec3<f32>(127.1, 311.7, 74.7)),
            dot(seed, vec3<f32>(269.5, 183.3, 246.1)),
            dot(seed, vec3<f32>(113.5, 271.9, 124.6)),
        )) * 43758.547),
        vec3<f32>(0.5),
        far,
    );
    return out;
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
        // The day comes in by the window alone, and falls to the floor.
#ifdef VERTEX_UVS_B
        daylight *= exp(-0.5 * in.uv_b.y) * mix(1.0, 0.45, smoothstep(-0.6, 0.9, in.uv.y));
#endif
        out.color = vec4<f32>(pbr_input.material.base_color.rgb * daylight, 1.0);
    } else {
        let dist = distance(in.world_position.xyz, view.world_position);
        let far = smoothstep(window_glass.fade.x, window_glass.fade.y, dist);
        var clear = window_glass.fade.z;
#ifdef VERTEX_UVS_B
        let pixel = 2.0 * dist / (view.clip_from_view[1][1] * view.viewport.w)
            / max(abs(dot(pbr_input.world_normal, pbr_input.V)), 0.15);
        let glass = quarry(in.uv, u32(round(in.uv_b.x)), pixel);
        clear *= 0.7 + 0.6 * glass.own.x;
        pbr_input.N = normalize(pbr_input.N + (glass.own - 0.5) * 0.1);
        pbr_input.material.base_color = vec4<f32>(
            mix(
                pbr_input.material.base_color.rgb * (0.7 + 0.6 * glass.own.y),
                vec3<f32>(0.012, 0.012, 0.014),
                glass.lead,
            ),
            pbr_input.material.base_color.a,
        );
        pbr_input.material.perceptual_roughness =
            mix(pbr_input.material.perceptual_roughness, 0.75, glass.lead);
        pbr_input.material.reflectance *= 1.0 - 0.6 * glass.lead;
        pbr_input.material.emissive *= vec4<f32>(vec3<f32>(1.0 - glass.lead), 1.0);
        glow *= 1.0 - glass.lead;
        clear = mix(clear, 1.0, glass.lead);
#endif
        pbr_input.material.base_color.a *= mix(clear, 1.0, far);
        pbr_input.material.base_color =
            alpha_discard(pbr_input.material, pbr_input.material.base_color);
        pbr_input.material.emissive *= vec4<f32>(vec3<f32>(daylight), 1.0);
        // The light in the shade comes from everywhere, and a pane would mirror it even from
        // where the sky is black. By night only the sky and the lamps are seen in the glass.
        // By day that light is stronger than the sky's, so not all of it is.
        pbr_input.diffuse_occlusion *= candles[0u] * window_glass.fade.w;
        out.color = apply_pbr_lighting(pbr_input);
    }
    // Blend between two images of the same pool. Add it before fog and
    // tone mapping, once per surface, with no second alpha attenuation.
    out.color += vec4<f32>(glow, 0.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
