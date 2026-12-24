// What the weather has done to the walls of the houses. The picture of the plaster or the stone
// is the same all over the city, and a house has one colour. Here the wash comes off in
// patches and has been mended, the rain runs down from the eaves and the sills, and the street
// has splashed the foot of the wall.
//
// The mesh says where: the opacity of a colour is how old the wall is, and the second place in
// the picture how high over the street it is, in metres, and how much water runs down there
// (src/city/gator.rs). `wall_weather.ktx2` is made by scripts/gator/paint.py.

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
}
#endif

struct Walls {
    // How much of the wash can come off: all of it on plaster, none on stone. The rest is free.
    washed: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> walls: Walls;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var weather: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var weather_sampler: sampler;

const SPAN = 8.0;
const SOOT = vec3<f32>(0.075, 0.058, 0.042);
const SPLASH = vec3<f32>(0.085, 0.060, 0.038);

// The colour of a wall at a place along it and up it, both in metres. `plain` is its colour
// with no weather.
fn weathered(plain: vec3<f32>, along: f32, up: f32, age: f32, high: f32, run: f32) -> vec3<f32> {
    let at = vec2(along, -up);
    let near = textureSample(weather, weather_sampler, at / SPAN);
    let far = textureSample(weather, weather_sampler, at.yx * vec2(0.9, 1.0) / 23.0 + 0.37);
    let washed = walls.washed.x;

    // A slow change of tone, as no wall is of one colour.
    var colour = plain * (0.74 + 0.52 * mix(near.a, far.a, 0.5));

    // Where the wash is gone there is brown daub, a little darker at the edge of the hole. It
    // goes in a few places at a time: low down where the street splashes, and where water runs.
    let torn = 0.45 * near.r + 0.55 * far.r + 0.05 * (near.g - 0.5) + 0.13 * run
        + 0.16 * (1.0 - smoothstep(0.3, 2.6, high));
    let hole = mix(0.96, 0.70, age);
    let gone = washed * smoothstep(hole, hole + 0.014, torn);
    let lip = washed * smoothstep(hole - 0.045, hole, torn) * (1.0 - gone);
    let daub = plain * vec3(0.66, 0.575, 0.475) * (0.72 + 0.56 * near.a);
    colour = mix(colour, daub, gone);
    colour *= 1.0 - 0.20 * lip;
    // Mended with new lime, paler and greyer than the old.
    let mend = 1.0 - smoothstep(0.13 + 0.10 * age, 0.15 + 0.10 * age, 0.40 * near.r + 0.60 * far.r);
    let pale = dot(plain, vec3(0.30, 0.59, 0.11)) * vec3(1.24, 1.08, 0.86);
    colour = mix(colour, pale, 0.55 * washed * mend);
    colour *= 1.0 - 0.45 * near.b * (0.35 + 0.65 * washed);

    // Rain: thin runs everywhere on an old wall, and dark ones below an edge that drips.
    let thread = smoothstep(0.42, 0.78, near.g);
    let runs = clamp(run * (0.30 + 0.95 * thread) + 0.26 * age * thread * far.a, 0.0, 0.85);
    colour = mix(colour, colour * 0.30 + SOOT * 0.35, mix(0.55, 0.80, washed) * runs);

    // The street climbs the wall, higher here and lower there.
    let reach = 0.45 + 1.5 * near.r * far.a + 0.45 * age;
    let splashed = 1.0 - smoothstep(0.05, reach, high + 0.25 * (near.g - 0.5));
    colour = mix(colour, SPLASH * (0.7 + 0.6 * near.a), 0.72 * splashed);
    // Right at the ground it is always damp.
    colour *= 1.0 - 0.30 * (1.0 - smoothstep(0.0, 0.28, high));
    return colour;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
    let face = in.world_normal;
    let p = in.world_position.xyz;
    var high = 3.0;
    var run = 0.0;
    var age = 0.5;
#ifdef VERTEX_UVS_B
    high = in.uv_b.x;
    run = in.uv_b.y;
#endif
#ifdef VERTEX_COLORS
    age = in.color.a;
#endif
    // Along the wall. Under a floor that juts out it is any way at all.
    let way = normalize(vec2(-face.z, face.x) + vec2(1e-4, 0.0));
    let colour = weathered(pbr_input.material.base_color.rgb, dot(p.xz, way), p.y, age, high, run);
    pbr_input.material.base_color = vec4(colour, 1.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
