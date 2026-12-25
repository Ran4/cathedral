// What the weather has done to the walls of the houses. The picture of the plaster or the stone
// is the same all over the city, and a house has one colour. Here the wash comes off in
// patches and has been mended, the rain runs down from the eaves and the sills, and the street
// has splashed the foot of the wall.
//
// The mesh says where: the opacity of a colour is how old the wall is, and the second place in
// the picture how high over the street it is, in metres, and how much water runs down there
// (src/city/gator.rs). `wall_weather.ktx2` is made by scripts/gator/paint.py.

#import bevy_pbr::pbr_fragment::pbr_input_from_standard_material

#ifdef BINDLESS
#import bevy_pbr::mesh_bindings::mesh
#import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d}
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

struct Walls {
    // How much of the wash can come off: all of it on plaster, none on stone. The second is 1
    // for tiles, slates and straw. The third is how wet the city is, and the last
    // how much of its colour the picture keeps.
    washed: vec4<f32>,
}

#ifdef BINDLESS
// All materials of the walls lie in one group, and a mesh says which row of the table is its own.
// The rows are as in `WallExtension` in src/city/gator.rs, from 100 on.
struct WallRow {
    walls: u32,
    weather: u32,
    weather_sampler: u32,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var<storage> wall_rows: array<WallRow>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var<storage> all_walls: array<Walls>;
var<private> mine: WallRow;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> only_walls: Walls;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var weather: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var weather_sampler: sampler;
#endif
// The one of this mesh.
var<private> walls: Walls;

fn weather_at(at: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSample(bindless_textures_2d[mine.weather], bindless_samplers_filtering[mine.weather_sampler], at);
#else
    return textureSample(weather, weather_sampler, at);
#endif
}

fn weather_over(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSampleGrad(bindless_textures_2d[mine.weather], bindless_samplers_filtering[mine.weather_sampler], at, dx, dy);
#else
    return textureSampleGrad(weather, weather_sampler, at, dx, dy);
#endif
}

const SPAN = 8.0;
const SOOT = vec3<f32>(0.075, 0.058, 0.042);
const SPLASH = vec3<f32>(0.085, 0.060, 0.038);

// The colour of a wall at a place along it and up it, both in metres. `plain` is its colour
// with no weather.
fn weathered(bright: vec3<f32>, along: f32, up: f32, age: f32, high: f32, run: f32) -> vec3<f32> {
    let at = vec2(along, -up);
    let near = weather_at(at / SPAN);
    let far = weather_at(at.yx * vec2(0.9, 1.0) / 23.0 + 0.37);
    let washed = walls.washed.x;
    let wet = walls.washed.z;
    let plain = mix(vec3(dot(bright, vec3(0.30, 0.59, 0.11))), bright, walls.washed.w);

    // A slow change of tone, as no wall is of one colour.
    var colour = plain * (0.74 + 0.52 * mix(near.a, far.a, 0.5));

    // Where the wash is gone there is brown daub, with a sharp edge that the wash throws a line
    // of shadow over. It goes in a few places at a time: low down where the street splashes, and
    // where water runs.
    let torn = 0.44 * near.r + 0.42 * far.r + 0.05 * (near.g - 0.5) + 0.24 * run
        + 0.30 * (1.0 - smoothstep(0.2, 2.4, high));
    let hole = mix(1.12, 0.64, age);
    let gone = washed * smoothstep(hole, hole + 0.007, torn);
    let lip = washed * smoothstep(hole - 0.030, hole, torn) * (1.0 - gone);
    // Straw and pebbles show in it.
    let daub = plain * vec3(0.70, 0.585, 0.455) * (0.50 + 1.0 * near.a) * (1.0 - 0.35 * near.b);
    colour = mix(colour, daub, gone);
    colour *= 1.0 - 0.38 * lip;
    // Mended with new lime. It is the same lime, only cleaner, and lies a little proud of the old.
    let fresh = 0.40 * near.r + 0.60 * far.r - 0.13 - 0.10 * age;
    let mend = washed * (1.0 - smoothstep(0.0, 0.010, fresh));
    colour *= 1.0 - 0.34 * (washed - mend) * (1.0 - smoothstep(0.010, 0.030, fresh));
    let pale = mix(vec3(dot(plain, vec3(0.30, 0.59, 0.11))), plain, 0.62) * vec3(1.20, 1.13, 1.02);
    colour = mix(colour, pale * (0.86 + 0.28 * near.a), 0.75 * mend);
    colour *= 1.0 - 0.45 * near.b * (0.35 + 0.65 * washed);

    // Rain: thin runs everywhere on an old wall, and dark ones below an edge that drips.
    // They begin broad and close together, and end one by one.
    let hang = clamp(run * (0.55 + 0.9 * near.a), 0.0, 1.0);
    let thread = smoothstep(0.62 - 0.45 * hang, 0.80, near.g);
    let runs = clamp(hang * (0.30 + 0.80 * thread) * (1.0 + 0.4 * wet) + 0.26 * age * thread * far.a, 0.0, 0.85);
    colour = mix(colour, colour * 0.30 + SOOT * 0.35, mix(0.55, 0.80, washed) * runs);

    // The street climbs the wall, higher here and lower there.
    let reach = 0.45 + 1.5 * near.r * far.a + 0.45 * age;
    let splashed = 1.0 - smoothstep(0.05, reach, high + 0.25 * (near.g - 0.5));
    colour = mix(colour, SPLASH * (0.7 + 0.6 * near.a), 0.80 * splashed);
    // Right at the ground it is always damp, and in the rain up to the knee.
    colour *= 1.0 - 0.30 * (1.0 - smoothstep(0.0, 0.28, high));
    colour *= 1.0 - wet * (0.08 + 0.34 * (1.0 - smoothstep(0.3, 1.5, high + 0.8 * (far.a - 0.5))));
    return colour;
}

// What one sees of a wall within a few steps of it, where the picture of the stone has no more
// to show: grit and pits a few millimetres wide. The first is a shade, the others how the
// surface leans along the wall and up it. `pixel` is how many metres one pixel takes.
fn grit(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, pixel: f32) -> vec3<f32> {
    let seen = 1.0 - smoothstep(0.0012, 0.0050, pixel);
    if seen <= 0.0 {
        return vec3(1.0, 0.0, 0.0);
    }
    // The picture of the weather again, over one metre and over a third of one.
    let step_ = max(pixel, 0.0015);
    let here = grain(at, dx, dy);
    let along = grain(at + vec2(step_, 0.0), dx, dy);
    let up = grain(at + vec2(0.0, step_), dx, dy);
    // So many metres high is the coarsest of it: stone is rougher than plaster and oak, which
    // keep all of their colour.
    let smooth_ = step(0.9, walls.washed.w);
    let rise = mix(0.0040, 0.0014, smooth_);
    let lean = clamp(vec2(along - here, up - here) * rise / step_, vec2(-0.7), vec2(0.7));
    return vec3(1.0 + (here - 0.5) * mix(0.75, 0.30, smooth_) * seen, lean * seen);
}

fn grain(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let coarse = weather_over(at / 1.10, dx / 1.10, dy / 1.10).r;
    let fine = weather_over(at.yx / 0.31, dx.yx / 0.31, dy.yx / 0.31).r;
    return 0.6 * coarse + 0.4 * fine;
}

// The same for a roof. `at` is a place on it in metres, along the eaves and down the slope.
fn mossy(plain: vec3<f32>, at: vec2<f32>, age: f32) -> vec3<f32> {
    let near = weather_at(at / SPAN);
    let far = weather_at(at / 27.0 + 0.61);
    var colour = plain * (0.66 + 0.68 * mix(near.a, far.a, 0.45));
    // Smoke and rain have run down it.
    let thread = smoothstep(0.35, 0.80, near.g);
    colour *= 1.0 - (0.18 + 0.34 * age) * thread * far.a;
    // Moss grows in patches, thickest on an old roof.
    let grown = smoothstep(0.0, 0.22, 0.45 * near.r + 0.40 * far.r + 0.15 * near.a - mix(0.94, 0.55, age));
    colour = mix(colour, vec3(0.040, 0.039, 0.021) * (0.55 + 0.9 * near.a), 0.72 * grown);
    // Here and there new tiles have been laid among the old.
    let mend = 1.0 - smoothstep(0.10, 0.12, 0.45 * near.r + 0.55 * far.r);
    return mix(colour, plain * vec3(1.55, 1.30, 1.10), 0.65 * mend);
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
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
#ifdef BINDLESS
    mine = wall_rows[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
    walls = all_walls[mine.walls];
#else
    walls = only_walls;
#endif
    let face = in.world_normal;
    let p = in.world_position.xyz;
    var high = 3.0;
    var run = 0.0;
    var age = 0.5;
#ifdef VERTEX_UVS_B
    high = in.uv_b.x;
    run = clamp(in.uv_b.y, 0.0, 0.95);
#endif
#ifdef VERTEX_COLORS
    age = in.color.a;
#endif
    // Along the wall. Under a floor that juts out it is any way at all.
    let way = normalize(vec2(-face.z, face.x) + vec2(1e-4, 0.0));
    // The top of a kerb and the underside of a floor lie flat in the plan.
    let lies = abs(face.y) > 0.7;
    let at = select(vec2(dot(p.xz, way), p.y), p.xz, lies);
    let dx = dpdx(at);
    let dy = dpdy(at);
    let plain = pbr_input.material.base_color.rgb;
    var colour = plain;
#ifdef VERTEX_UVS_A
    if walls.washed.y > 0.5 {
        // Seven metres to a picture of tiles, see `add_building_roof`.
        colour = mossy(plain, in.uv * 7.0, age);
    } else {
        colour = weathered(plain, dot(p.xz, way), p.y, age, high, run);
        let gritty = grit(at, dx, dy, max(length(dx), length(dy)));
        colour *= gritty.x;
        let right = select(vec3(way.x, 0.0, way.y), vec3(1.0, 0.0, 0.0), lies);
        let up = select(vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0), lies);
        pbr_input.N = normalize(pbr_input.N - right * gritty.y - up * gritty.z);
    }
#endif
    pbr_input.material.base_color = vec4(colour, 1.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
