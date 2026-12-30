// What the city stands on: cobbles, flags and trodden earth as one surface, worn, dirty and
// wet. `street_stone.ktx2` has the three as layers, and `streets_*.ktx2` says for every half
// metre how far it is to a wall and to the edge of the street, whether the ground is laid with
// stone, and with which (scripts/gator/mask.py). So a street goes on to its houses, and the
// edge of its mesh cannot be seen. Its second layer has the ways of the wagons.
//
// Everything counts in metres of the plan, so the ground looks the same however it is cut up.

#import bevy_pbr::pbr_fragment::pbr_input_from_standard_material

#import bevy_pbr::mesh_bindings::mesh
#ifdef BINDLESS
#import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d_array}
#endif

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    lighting::F_AB,
    mesh_view_bindings::lights,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#ifdef SCREEN_SPACE_AMBIENT_OCCLUSION
#import bevy_pbr::{
    lighting::perceptualRoughnessToRoughness,
    mesh_view_bindings::screen_space_ambient_occlusion_texture,
    ssao_utils::ssao_multibounce,
}
#endif
#endif

// One kind of ground, as it is now. The tag of a mesh says which is its own.
struct GroundKind {
    // The colour it is seen in, and how rough it is.
    colour: vec4<f32>,
    // Which stone the mesh is laid with, or none if the picture says it. How wet the city is.
    // How much a puddle mirrors now. The last is how much mud there is.
    now: vec4<f32>,
    // How much it mirrors, in the first place. The second is 1 if it is to have no ruts, the third
    // is how far it lies under a street, and the last how much of its colour the rain has left.
    mirrors: vec4<f32>,
}

struct StreetGround {
    // The corner of the picture of the streets, and one over its size.
    streets: vec4<f32>,
    kinds: array<GroundKind, 11>,
}

const COBBLES = 1u;
const FLAGS = 2u;
const CUT = 3u;
// The walk on the city wall and plinths. Nothing grows there, and no street ends there.
const DRESSED = 4u;
// Stones that the mason cut one by one: the copings and the steps of the terraces. The mesh has
// their joints and gives each its shade.
const WORKED = 5u;
// As dressed stone, but it has the light of its room.
const INDOORS = 6u;

#ifdef BINDLESS
// All materials of the ground lie in one group, and a mesh says which row of the table is its own.
// The rows are as in `GroundExtension` in src/city/gator.rs, from 100 on.
struct GroundRow {
    ground: u32,
    streets: u32,
    streets_sampler: u32,
    stone: u32,
    stone_sampler: u32,
    relief: u32,
    relief_sampler: u32,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var<storage> ground_rows: array<GroundRow>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var<storage> all_ground: array<StreetGround>;
var<private> mine: GroundRow;
#else
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> only_ground: StreetGround;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var streets: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var streets_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var stone: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var stone_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var relief: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var relief_sampler: sampler;
#endif
// The corner of the picture of the streets, and one over its size.
var<private> corner: vec4<f32>;
// For measuring only: the ground without the ruts of the wagons.
var<private> unworn: bool;
// How far this ground lies under a street.
var<private> under: f32;
// How much of its colour the rain has left it.
var<private> rained: f32;
// So many metres does the picture that is no longer seen take on a street, and so steep does the
// edge of one go down (FLOOR_TEXTURE_SPAN_METERS, and `hem` in src/city/terrain_trial/land.rs).
const PICTURE = 6.0;
const EDGE = 0.9;

// What the picture of the streets says of a place.
fn streets_at(at: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSample(bindless_textures_2d_array[mine.streets], bindless_samplers_filtering[mine.streets_sampler], at, 0);
#else
    return textureSample(streets, streets_sampler, at, 0);
#endif
}

// What its second layer says there: the way of the wagons, how worn it is, the trodden ground, and
// how far it is to Tanners' Slip. Of most places it says nothing.
fn traffic_near(at: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSampleLevel(bindless_textures_2d_array[mine.streets], bindless_samplers_filtering[mine.streets_sampler], at, 1, 0.0);
#else
    return textureSampleLevel(streets, streets_sampler, at, 1, 0.0);
#endif
}

// One pixel of its second layer, which says who goes there.
fn traffic_in(at: vec2<i32>) -> vec4<f32> {
    let pixel = clamp(at, vec2(0), vec2(1599, 1791));
#ifdef BINDLESS
    return textureLoad(bindless_textures_2d_array[mine.streets], pixel, 1, 0);
#else
    return textureLoad(streets, pixel, 1, 0);
#endif
}

fn stone_at(at: vec2<f32>, layer: i32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSampleGrad(bindless_textures_2d_array[mine.stone], bindless_samplers_filtering[mine.stone_sampler], at, layer, dx, dy);
#else
    return textureSampleGrad(stone, stone_sampler, at, layer, dx, dy);
#endif
}

fn relief_at(at: vec2<f32>, layer: i32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
#ifdef BINDLESS
    return textureSampleGrad(bindless_textures_2d_array[mine.relief], bindless_samplers_filtering[mine.relief_sampler], at, layer, dx, dy);
#else
    return textureSampleGrad(relief, relief_sampler, at, layer, dx, dy);
#endif
}

// The sides of the squares that the pictures cover.
const SPAN = 6.0;
// The slabs of the Cut are larger.
const SLABS = 8.6;
const CUT_X = -213.5;
// How low the ground has to be for water to stand there, in dry weather and right after rain.
const DRY_POOLS = 0.98;
const WET_POOLS = 0.82;
// EARTH in scripts/gator/mask.py.
const EARTH = 0.2;
// Times its colour, so dark is earth that has been dug.
const DUG = vec3(0.62, 0.57, 0.50);

// Times their pictures, so light are the cobbles of a street, those of a yard with the earth
// round them, and flags. On average they are as light as the ground was before it had these
// pictures, or they are black in the shade. The mesh of a street ends in a straight line, so
// the first goes over into the second across it.
const STREET = vec3<f32>(0.810, 0.800, 0.770);
const YARD = vec3<f32>(0.603, 0.571, 0.508);
const SQUARE = vec3<f32>(0.500, 0.489, 0.467);
// Earth and worn stone are darker than any wall, and by day a street in the shade was as black as
// by night. So many times more does the ground give back of the light there, that from the sky and
// from the walls round it. Where it is damp it needs more, and a stair has edges to go by.
const LIFT = 2.0;
const LIFT_DAMP = 0.9;
const LIFT_STAIR = 1.4;
// The mud of the Cut is twice as dark as that of the lanes, and the film on its slabs is dark too. So
// many times more again do they give back.
const LIFT_MUD = 1.9;
const LIFT_FILM = 1.25;
// In the dark the moon leaves earth and mud in the shade as black as pitch, and the slabs of the Cut
// and of Tanners' Slip nearly so. There they give back as much of the light as if they were so
// light, in green, whatever colour they have, and more where they are damp. Other stone can be seen as
// it is while it is dry. In the rain there is no moon, and it gives back as much as when it was dry.
const DARK_EARTH = 0.100;
const DARK_SLABS = 0.073;
const DARK_DAMP = 0.5;
const DARK_MOST = 8.5;
const WATER = 0.45;
// So much of the colour does Bevy count for the light of the shade that comes from all sides
// (F_AB of a wholly rough surface in pbr_ambient.wgsl).
const ALL_ROUND = 0.45;
// And so much do all of them mirror when they are dry, and so rough is then the stone of a yard, of a
// street and of a stair. In the rain by night they mirror next to nothing of that light, seen from
// above (`Mirrors` in src/weather/materials.rs), or they looked snowed over.
const DRY_MIRROR = 0.28;
const DRY_ROUGH = vec3<f32>(0.74, 0.70, 0.80);
// The green of the pictures of cobbles, flags and earth, on the whole.
const PICTURES = vec3<f32>(0.0705, 0.1018, 0.0801);
// That much of the light on an open square is the same, in the sun and under a closed sky. There
// the stones are darker again by what they get more of it, so that a square stays as it is.
const SHADE_IN_SUN = 0.13;
const SHADE_IN_CLOUDS = 0.40;
// So far do the stones of a street and of a square reach in between each other.
const TEETH = 0.30;

const MUD = vec3<f32>(0.060, 0.041, 0.026);
const STRAW = vec3<f32>(0.255, 0.190, 0.100);
const GRASS = vec3<f32>(0.042, 0.043, 0.020);
// The wheels of the Cut have worn a pair of ruts each way, so far from its middle. In the other
// streets they go so far to either side of the way of the wagon (TRACK in road_carts/team.rs).
const RUTS = vec2<f32>(1.20, 2.55);
const TRACK = 1.10;
// How far the second layer of the streets counts from that way, and its pixels to a metre (WAY_M and
// PIXEL_M in scripts/gator/mask.py).
const WAY = 4.0;
const PIXELS = 2.0;
// So much of its colour does a slab keep under what the wheels carry over it.
const FILM = vec3<f32>(0.78, 0.745, 0.70);
// A rut is so deep.
const RUT_DEEP = 0.045;
// Tanners' Slip is laid from wall to wall with worn slabs, in rows across it, and is kept dry for the
// hides. How far the second layer counts to either side of its edge (SLIP_M in scripts/gator/mask.py),
// the side of the square that the picture covers there, how the rows lie, where it turns, and which
// way it is from that corner to its long part.
const SLIP = 2.0;
const SLIP_SLABS = 7.8;
const SLIP_WAY = mat2x2<f32>(0.413, 0.911, -0.911, 0.413);
const SLIP_TURN = vec2<f32>(-292.0, -211.5);
const SLIP_LONG = vec2<f32>(0.676, 0.737);
const SLIP_STONE = vec3<f32>(0.480, 0.442, 0.440);
// So far beyond its edge the cobbles lie as its slabs do.
const SLIP_OUT = 0.7;
const BARK = vec3<f32>(0.150, 0.082, 0.045);
// The quarries send their stone and lime in through the Stone Gate, and it is white with the dust.
// From where to where its towers reach, its middle and half its breadth, and how far the dust goes
// on beyond them, into the city and out on the road.
const LIME_GATE = vec4<f32>(334.5, 358.5, 94.5, 12.0);
const LIME_GOES = vec2<f32>(12.0, 13.5);
const LIME_BEND = 8.0;
// Where it lies thick, and the slush that the rain makes of it.
const LIME = vec3<f32>(0.375, 0.348, 0.296);
const SLUSH = vec3<f32>(0.160, 0.155, 0.145);
// Streets are laid a piece at a time, some of them this way.
const OTHER_WAY = mat2x2<f32>(0.53, 0.848, -0.848, 0.53);
const STRAIGHT = mat2x2<f32>(1.0, 0.0, 0.0, 1.0);

// Stones as they are laid at one place: their colour and how high they are, how they lean, how much
// of them is flags and not cobbles, and how much earth lies where the two meet.
struct Stones {
    laid: vec4<f32>,
    bumps: vec3<f32>,
    flags: f32,
    seam: f32,
}

// The stones of a piece that is laid this way, and whose picture covers so much. `joint` is how far
// it is to the line between cobbles and flags, and they `meet` where that is near.
fn stones_laid(way: mat2x2<f32>, size: f32, face: vec2<f32>, east: vec2<f32>, south: vec2<f32>, joint: f32, meet: bool) -> Stones {
    let at = way * face / size;
    let dx = way * east / size;
    let dy = way * south / size;
    var out = Stones(vec4(MUD, 0.3), vec3(0.5, 0.5, 1.0), step(joint, 0.0), 0.0);
    var flag = out.laid;
    var flag_bumps = out.bumps;
    if out.flags < 1.0 || meet {
        out.laid = stone_at(at, 0, dx, dy);
        out.bumps = relief_at(at, 0, dx, dy).rgb;
    }
    if out.flags > 0.0 || meet {
        flag = stone_at(at, 1, dx, dy);
        flag_bumps = relief_at(at, 1, dx, dy).rgb;
    }
    if meet {
        // The higher stone of the two is whole, with earth round it.
        let higher = flag.a - out.laid.a - joint / TEETH;
        out.flags = smoothstep(-0.06, 0.06, higher);
        out.seam = 0.8 * (1.0 - smoothstep(0.05, 0.30, abs(higher)));
    }
    out.laid = mix(out.laid, flag, out.flags);
    out.bumps = mix(out.bumps, flag_bumps, out.flags);
    return out;
}

struct Laid {
    colour: vec3<f32>,
    // How far the surface leans, along the two ways of its picture.
    lean: vec2<f32>,
    rough: f32,
    // How much of the sky it sees.
    open: f32,
    // How much of it is under water.
    pool: f32,
    // How many times the light of the shade it gives back by day, and in the dark.
    lift: f32,
    lift_dark: f32,
    // The same of water and of wet stone in the dark, over what they give back already. This is for the
    // light that they scatter and not for what they mirror.
    glow: f32,
    // How much of it is stone that the rain has made darker.
    soaked: f32,
}

#ifdef PREPASS_PIPELINE
#else
// What a surface mirrors of the light of the shade, seen aslant by so much (`ambient_light` in
// pbr_ambient.wgsl).
fn mirrored(reflectance: f32, rough: f32, aslant: f32) -> f32 {
    let head_on = 0.16 * reflectance * reflectance;
    let share = F_AB(rough, aslant);
    return (head_on * share.x + share.y) * saturate(49.5 * head_on);
}
#endif

// What a wheel has worn: how much of the depth of the rut there is at a place, how much its
// middle is rubbed smooth, and how much mud lies along it.
struct Rut {
    deep: f32,
    rubbed: f32,
    verge: f32,
    // The line of mud at its bottom.
    mud: f32,
    // How the depth changes for each metre that `away` grows.
    slope: f32,
}

// A rut with its middle so far away and half so broad. `pixel` is how much of the ground one pixel
// takes across it, for along a street that is much less than the long way. Far off a rut is as much
// of a pixel as it fills.
fn rut_at(away: f32, half_: f32, pixel: f32) -> Rut {
    let off = abs(away);
    let part = half_ / (half_ + 0.5 * pixel);
    var out: Rut;
    let sides = vec2(0.45 * half_, half_ + 0.05 + 0.5 * pixel);
    let down = clamp((off - sides.x) / (sides.y - sides.x), 0.0, 1.0);
    out.deep = part * (1.0 - down * down * (3.0 - 2.0 * down));
    out.slope = -sign(away) * part * 6.0 * down * (1.0 - down) / (sides.y - sides.x);
    out.rubbed = part * (1.0 - smoothstep(0.2 * half_, 1.1 * half_, off));
    out.verge = part * smoothstep(0.6 * half_, half_ + 0.04, off) * (1.0 - smoothstep(half_ + 0.06, half_ + 0.24 + 0.5 * pixel, off));
    let line = 0.4 * half_ + 0.5 * pixel;
    out.mud = (0.4 * half_ / line) * (1.0 - smoothstep(0.6 * line, 1.5 * line, off));
    return out;
}

fn both(a: Rut, b: Rut, share: f32) -> Rut {
    let rubbed = max(a.rubbed, share * b.rubbed);
    let slope = select(a.slope, share * b.slope, share * b.deep > a.deep);
    return Rut(max(a.deep, share * b.deep), rubbed, max(a.verge, share * b.verge) * (1.0 - rubbed), max(a.mud, share * b.mud), slope);
}

// The way up from what is low in `value` to what is high, for each metre of the ground, from
// how that and the ground change between two pixels.
fn uphill(value: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec2<f32> {
    let across = dx.x * dy.y - dx.y * dy.x;
    let turn = mat2x2<f32>(dy.y, -dy.x, -dx.y, dx.x) * (1.0 / select(across, 1e-9, abs(across) < 1e-9));
    return turn * vec2(dpdx(value), dpdy(value));
}

fn clouds(p: vec2<f32>, layer: i32) -> f32 {
#ifdef BINDLESS
    return textureSample(bindless_textures_2d_array[mine.relief], bindless_samplers_filtering[mine.relief_sampler], p, layer).a;
#else
    return textureSample(relief, relief_sampler, p, layer).a;
#endif
}

// Sandstone and limestone of the terraces, and what grows and gathers on them.
const WARM = vec3<f32>(0.124, 0.103, 0.077);
const COOL = vec3<f32>(0.098, 0.092, 0.080);
const LICHEN = vec3<f32>(0.146, 0.140, 0.112);
const MOSS = vec3<f32>(0.052, 0.050, 0.027);
const JOINT = vec3<f32>(0.026, 0.021, 0.015);
// What is taller than this was built of courses about so high.
const TALL = 0.75;
const COURSE = 0.36;
// A tread goes on so far below the next step, and the front of a step below its tread. No tread
// is deeper than the last.
const UNDER_NEXT = 0.06;
const UNDER_TREAD = 0.10;
const TREAD = 0.62;
const LAST_TREAD = 0.36;

// A line so broad along an edge, or as much of a pixel as it fills.
fn line(from_edge: f32, broad: f32, pixel: f32) -> f32 {
    let wide = max(broad, pixel);
    return (1.0 - smoothstep(0.0, wide, from_edge)) * broad / wide;
}

fn chipped(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let coarse = relief_at(at.yx / 0.93, 1, dx.yx / 0.93, dy.yx / 0.93).a;
    let fine = relief_at(at / 0.31, 0, dx / 0.31, dy / 0.31).a;
    return 0.55 * coarse + 0.45 * fine;
}

// A stone that the mason cut, rough from the chisel and worn since. `face` and `flat_` are those
// of `lay`. `given` is how far it is to the left, the lower, the right and the upper edge of this
// side of it. On a tread the left one is at the back. `muck` is 0 where feet keep it bare.
fn worked(p: vec2<f32>, face: vec2<f32>, flat_: f32, level: f32, given: vec4<f32>, wet: f32, muck: f32) -> Laid {
    let dx = dpdx(face);
    let dy = dpdy(face);
    let pixel = max(length(dx), length(dy));
    let near = 1.0 - smoothstep(0.002, 0.009, pixel);
    let stands = 1.0 - flat_;
    let stair = 1.0 - step(0.01, muck);
    let size = given.xy + given.zw;
    // The two ways across this side, away from its left and from its lower edge.
    let from_left = uphill(given.x, dx, dy);
    let from_foot = uphill(given.y, dx, dy);

    // Courses, every other of them of two stones.
    var edges = given;
    var joint = 9.0;
    var shade = 1.0;
    if stands * (1.0 - stair) > 0.5 && size.y > TALL {
        let count = round(size.y / COURSE);
        let high = size.y / count;
        let row = floor(min(given.y / high, count - 0.01));
        edges.y = given.y - row * high;
        edges.w = high - edges.y;
        joint = min(edges.y, edges.w);
        var number = row + 3.0 * size.y;
        if fract(row * 0.5) > 0.25 {
            let cut = given.x - size.x * select(0.38, 0.62, fract(row * 0.25) > 0.5);
            joint = min(joint, abs(cut));
            number += step(0.0, cut) * 0.37;
        }
        shade = 0.80 + 0.38 * fract(sin(number * 12.9898) * 437.58);
    }
    // At its ends lies the next one. The corners of a post are free, and so is the front of a tread.
    // The stones beside a stair are as short here and there, but they lie on a slope.
    let tread = stair * flat_ * step(size.x, TREAD) * step(0.5, level);
    if size.x > TALL || stair > 0.5 {
        joint = min(joint, select(min(edges.x, edges.z), min(edges.y, edges.w), tread > 0.5));
    }

    let broad = clouds(face / 6.7, 0);
    let grown = clouds(p.yx / 1.9 + face.y * 0.13, 1);
    let here = chipped(face, dx, dy);
    // The strokes of the axe go aslant.
    let slant = mat2x2<f32>(0.80, 0.6 / 0.055, -0.60, 0.8 / 0.055);
    let stroke = relief_at(slant * face, 0, slant * dx, slant * dy).a;
    let ragged = 0.022 * (here - 0.5);
    let seam = line(joint + ragged, 0.013, pixel);
    let rim = line(min(min(edges.x, edges.z), min(edges.y, edges.w)) + ragged, 0.035, pixel) * (1.0 - seam);

    var out: Laid;
    out.colour = mix(WARM, COOL, smoothstep(0.3, 0.7, broad)) * shade * (0.58 + 0.62 * here + 0.22 * stroke);
    out.colour *= 1.0 - 0.30 * (1.0 - smoothstep(0.10, 0.24, here));
    // Rain and soot run down the sides.
    let run = clouds(vec2(face.x / 1.1, face.y / 7.0), 0);
    out.colour *= 1.0 - 0.32 * muck * stands * smoothstep(0.46, 0.80, run);
    // An edge is rubbed light, and dirt fills a joint.
    out.colour *= 1.0 + 0.24 * rim;
    // Lichen likes the top of a wall, where nobody treads, and moss its joints.
    let spots = 0.55 * grown + 0.45 * here;
    let lichen = muck * mix(0.30, 0.55, flat_) * smoothstep(0.66, 0.78, spots);
    out.colour = mix(out.colour, LICHEN * (0.62 + 0.76 * here), lichen);
    let moss = muck * smoothstep(0.80, 1.05, 1.0 - grown + 0.34 * line(joint, 0.09, pixel));
    out.colour = mix(out.colour, MOSS * (0.6 + 0.8 * here), 0.55 * moss);
    out.colour = mix(out.colour, JOINT, 0.80 * seam);

    // On a stair the dirt lies where the tread meets the next step, and goes up a little on that.
    // It is what one tells the steps by from below.
    var corner = 0.0;
    if stair > 0.5 {
        let up = given.y - UNDER_TREAD;
        let back = given.x - UNDER_NEXT;
        let riser = stands * (1.0 - smoothstep(0.0, 0.15, up + 2.0 * ragged));
        // The last tread is only half as deep, and no step comes after it.
        let behind = tread * step(LAST_TREAD, size.x) * (1.0 - smoothstep(0.0, 0.13, back + 2.0 * ragged));
        corner = mix(max(riser, behind), 0.45, smoothstep(0.08, 0.30, pixel));
        out.colour *= 1.0 - 0.62 * corner;
    }

    out.colour *= 1.0 - 0.25 * wet * smoothstep(0.35, 0.65, broad);
    out.lean = vec2(0.0);
    if near > 0.0 {
        let step_ = max(pixel, 0.0015);
        let rise = 0.0060 / step_;
        let right = chipped(face + vec2(step_, 0.0), dx, dy) - here;
        let down = chipped(face + vec2(0.0, step_), dx, dy) - here;
        out.lean = clamp(-vec2(right, down) * rise, vec2(-0.6), vec2(0.6)) * near;
    }
    // Its edges are round.
    let round_ = clamp(1.0 - (edges + ragged) / 0.022, vec4(0.0), vec4(1.0));
    out.lean += (1.0 - smoothstep(0.006, 0.03, pixel)) * 0.7
        * (from_left * (round_.z - round_.x) + from_foot * (round_.w - round_.y));
    out.rough = 0.92;
    out.open = (0.80 + 0.20 * here) * (1.0 - 0.45 * seam) * (1.0 - 0.25 * corner);
    out.pool = 0.0;
    out.lift = mix(1.0, LIFT_STAIR, stair);
    out.lift_dark = 1.0;
    // As the stones of the street, or the steps would be black beside it.
    out.soaked = stair * wet;
    out.glow = out.soaked * (1.0 / rained - 1.0);
    return out;
}

// How much lime lies at a place, which is so far from the way of the wagons.
fn lime_at(p: vec2<f32>, from_way: f32) -> f32 {
    let beyond = vec2(LIME_GATE.x - p.x, p.x - LIME_GATE.y);
    let aside = abs(p.y - LIME_GATE.z);
    // So far is it from the mouth of the gate. One way of the wagons turns off right inside it.
    let mouth = length(max(vec2(beyond.x, aside - LIME_BEND), vec2(0.0)));
    if unworn || mouth > LIME_GOES.x || beyond.y > LIME_GOES.y {
        return 0.0;
    }
    // Between the towers it lies from wall to wall, and beyond them only where the wagons go.
    let within = mix(0.75, 0.55, smoothstep(4.0, LIME_GATE.w, aside)) * (1.0 - smoothstep(-1.5, 2.5, max(beyond.x, beyond.y)))
        * (1.0 - smoothstep(LIME_GATE.w, LIME_GATE.w + 2.0, aside));
    let into = 0.75 * (1.0 - smoothstep(1.2, 3.6, from_way)) * (1.0 - smoothstep(0.0, LIME_GOES.x, mouth));
    let out = 0.60 * (1.0 - smoothstep(2.4, 4.6, aside)) * (1.0 - smoothstep(0.0, LIME_GOES.y, beyond.y));
    return max(within, select(out, into, beyond.x > beyond.y));
}

// How much water stands on ground that is so low, and how damp it is there.
fn water_on(low: f32, wet: f32) -> vec2<f32> {
    return vec2(
        smoothstep(0.0, 0.08, low - mix(DRY_POOLS, WET_POOLS, wet)),
        smoothstep(0.0, 0.16, low - mix(0.80, 0.56, wet)),
    );
}

// `p` is a place in the plan. `face` is the same on the ground, and on the side of a step or a
// kerb a place on that side. `flat_` is 1 on the ground and 0 on a side, and `level` is 1 only
// where water would not run off.
// `below` is where the ground itself is, which differs from `p` where it lies under the street.
fn lay(p: vec2<f32>, below: vec2<f32>, face: vec2<f32>, flat_: f32, level: f32, kind: u32, tint: f32, wet: f32, muck: f32) -> Laid {
    var there = vec4(1.0, 0.0, 0.0, 1.0);
    if kind < CUT {
        there = traffic_near((p - corner.xy) * corner.zw);
    }
    let from_slip = (there.a - 0.5) * 2.0 * SLIP;
    let slip = 1.0 - smoothstep(-0.2, 0.2, from_slip);
    let near = streets_at((p - corner.xy) * corner.zw);
    var wall = near.r * 4.0;
    if under > 0.02 {
        // What grows and gathers at the foot of a wall stays there. By `p` alone it would slide in
        // under the wall as one goes away from it.
        let foot = streets_at((below - corner.xy) * corner.zw).r * 4.0;
        wall = mix(foot, wall, smoothstep(0.2, 0.7, foot));
    }
    let side = near.g * 8.0 - 4.0;
    // Of the pictures of the stones, the opacity of the reliefs is for noise.
    let broad = clouds(p / 47.0, 0);
    let middle = clouds(p.yx / 13.0, 1);
    let fine = clouds(p / 3.7, 0);

    // How much stone there is. Below bare earth the picture says that another place has its own
    // dirt or its own flags over the ground. There this one is clean.
    let paved = clamp((near.b - EARTH) / (1.0 - EARTH), 0.0, 1.0);
    let calm = 1.0 - smoothstep(0.04, 0.18, near.b);
    // Where no wagon comes near, the picture tells of gardens and yards in place of how worn its way is
    // (scripts/gator/plots.py): on half of them and more no water stands, and on all of it the earth is dug.
    let open_ground = there.g * smoothstep(0.96, 1.0, there.r);
    let drained = smoothstep(0.20, 0.45, open_ground);
    let dug = smoothstep(0.60, 0.95, open_ground);
    // In the level city the ground is the floor of some houses too. No wall is near there, but
    // the picture says that all of it is one.
    let indoors = 1.0 - smoothstep(0.02, 0.07, wall);


    // Pieces of ten or twenty metres, with a line between them that wanders. The stones of the next
    // one lie the `next_way`, and it begins so many metres `off`.
    let pieces = kind < CUT && flat_ > 0.5;
    var way = STRAIGHT;
    var next_way = OTHER_WAY;
    var size = select(SPAN, SLABS, kind == CUT);
    var next_size = SPAN;
    let bends = vec2(p.x * 0.29 + 1.7 * sin(p.y * 0.17), p.y * 0.25 + 1.3 * sin(p.x * 0.21));
    let piece = sin(bends.x) + sin(bends.y);
    // It is twice the sine of the one times the cosine of the other of these, and so there are two
    // sets of lines. Where they cross, one distance to both would be too short.
    let halves = 0.5 * vec2(bends.x + bends.y, bends.x - bends.y);
    let bend_x = vec2(0.29, 0.289 * cos(p.y * 0.17));
    let bend_y = vec2(0.273 * cos(p.x * 0.21), 0.25);
    var off = min(abs(sin(halves.x)) / max(0.5 * length(bend_x + bend_y), 0.05),
        abs(cos(halves.y)) / max(0.5 * length(bend_x - bend_y), 0.05));
    // The slabs of Tanners' Slip have a straight joint where it turns.
    var turned = 1.0;
    if pieces {
        if piece < 0.0 {
            way = OTHER_WAY;
            next_way = STRAIGHT;
        }
        turned = dot(p - SLIP_TURN, SLIP_LONG) + 0.25 * (middle - 0.5);
        var slip_way = STRAIGHT;
        if turned > 0.0 {
            slip_way = SLIP_WAY;
        }
        let to_slip = abs(from_slip - SLIP_OUT);
        if from_slip < SLIP_OUT {
            next_way = way;
            way = slip_way;
            size = SLIP_SLABS;
            off = to_slip;
        } else {
            turned = 1.0;
            if to_slip < off {
                next_way = slip_way;
                next_size = SLIP_SLABS;
                off = to_slip;
            }
        }
    }
    // How many metres of the ground one pixel takes, the long way.
    let coarse = max(length(dpdx(p)), length(dpdy(p)));
    // Only what is to be seen at a place is read from the pictures there.
    let face_east = dpdx(face);
    let face_south = dpdy(face);
    let dx = way * face_east / size;
    let dy = way * face_south / size;
    let at = way * face / size;

    // Where the stone ends the earth first fills its joints and then closes over it.
    var bare = 0.0;
    if kind == 0u {
        bare = (1.0 - paved) * smoothstep(-0.3, 0.6, from_slip);
        bare = clamp(bare + (0.55 * middle + 0.45 * fine - 0.5) * 4.0 * bare * (1.0 - bare), 0.0, 1.0);
    }

    // Which stone. The picture says how far it is to the joint between cobbles and flags, which
    // wanders. The mesh of a street or a square says what it is laid with, but close to the edge
    // of a street the stones of the other come in over it.
    let wander = 0.8 * (middle - 0.5) + 0.6 * (fine - 0.5);
    var joint = near.a * 4.0 - 2.0 + wander;
    if kind == COBBLES {
        joint = max(joint, -side - 0.5);
    } else if kind == FLAGS {
        joint = min(joint, 0.5 - side);
    }
    joint = min(joint, from_slip + 0.3 * wander);
    let meet = kind < CUT && abs(joint) < TEETH;
    // Everything else is laid with flags.
    joint = select(-1.0, joint, kind < CUT);
    var stones_ = Stones(vec4(MUD, 0.3), vec3(0.5, 0.5, 1.0), step(joint, 0.0), 0.0);
    if bare < 1.0 {
        stones_ = stones_laid(way, size, face, face_east, face_south, joint, meet);
        // Between two pieces the stones reach in between each other too. A line across them was as
        // if cut with a saw. From far off nobody sees which way they lie, and they do it less and less.
        if pieces && off < TEETH && coarse < 0.35 {
            let next = stones_laid(next_way, next_size, face, face_east, face_south, joint, meet);
            let higher = next.laid.a - stones_.laid.a - off / TEETH - 1.4 * smoothstep(0.12, 0.35, coarse);
            let part = smoothstep(-0.06, 0.06, higher);
            let bumps = vec3(way * transpose(next_way) * (next.bumps.rg - 0.5) + 0.5, next.bumps.b);
            stones_.laid = mix(stones_.laid, next.laid, part);
            stones_.bumps = mix(stones_.bumps, bumps, part);
            stones_.flags = mix(stones_.flags, next.flags, part);
            // Where both are as high there is earth, or splinters of the one lie on the other.
            stones_.seam = max(mix(stones_.seam, next.seam, part), 0.9 * (1.0 - smoothstep(0.10, 0.36, abs(higher))));
        }
    }
    var laid = stones_.laid;
    var bumps = stones_.bumps;
    let flags = stones_.flags;
    let seam = max(stones_.seam, 1.0 - smoothstep(0.012, 0.034, abs(abs(turned) + 0.03 * (fine - 0.5))));
    // The Cut and what lies in a house have the colour of their material.
    var soil = vec3(1.0);
    var tone = vec3(1.0);
    if kind < CUT {
        soil = mix(STREET, YARD, smoothstep(-1.0, 1.6, side + wander));
        tone = mix(soil, mix(SQUARE, SLIP_STONE, slip), flags);
    }
    laid = vec4(mix(laid.rgb, MUD, 0.8 * seam), laid.a * (1.0 - 0.8 * seam));
    let covered = smoothstep(-0.05, 0.05, bare * 1.3 - 0.15 - laid.a * 0.9);

    // Dirt gathers along the walls, in the gutter at the edge of the street and in hollows, and
    // wheels keep the middle of the street clean. The gutter wanders, and is trodden full here
    // and there.
    let foot = max((1.0 - smoothstep(0.0, 0.9 + 0.9 * middle, wall)) * (1.0 - 0.7 * indoors),
        0.85 * slip * (1.0 - smoothstep(0.0, 0.5 + 0.9 * middle, -from_slip)));
    let from_edge = (side - 0.12 + wander) / 0.26;
    var gutter = exp(-from_edge * from_edge) * smoothstep(0.42, 0.56, broad) * (1.0 - slip);
    // Where the wagons go, and where the ground is trodden to dark earth.
    var rut = Rut(0.0, 0.0, 0.0, 0.0, 0.0);
    // The way from the middle of the wagons to the side.
    var aside = vec2(0.0);
    var across = coarse;
    var worn = 0.0;
    var foul = 0.0;
    var film = 0.0;
    // A hard stone gives way less than the joints round it.
    let broad_ = mix(0.12, 0.17, middle) * (1.35 - 0.70 * laid.a);
    let east = dpdx(p);
    let south = dpdy(p);
    if !unworn && (there.r < 1.0 || there.b > 0.0) {
        // The card itself goes from pixel to pixel in 256 steps, and these are half a metre wide.
        let place = (p - corner.xy) * PIXELS - 0.5;
        let pixel = vec2<i32>(floor(place));
        let part = place - floor(place);
        let a = traffic_in(pixel);
        let b = traffic_in(pixel + vec2(1, 0));
        let c = traffic_in(pixel + vec2(0, 1));
        let d = traffic_in(pixel + vec2(1, 1));
        let traffic = mix(mix(a, b, part.x), mix(c, d, part.x), part.y);
        let from_way = traffic.r * WAY + 0.26 * (middle - 0.5) + 0.08 * (fine - 0.5);
        // They come and go, for not every stone is as hard. The mesh of a street lies a little over the
        // ground beside it, and its edge would cut one off that ran along it.
        worn = traffic.g * (1.0 - smoothstep(0.75 * WAY, 0.95 * WAY, from_way)) * (1.0 - calm)
            * mix(0.22, 1.0, smoothstep(0.34, 0.58, relief_at(p / 21.0, 0, east / 21.0, south / 21.0).a)) * smoothstep(0.04, 0.30, abs(side));
        aside = WAY * PIXELS * vec2(mix(b.r - a.r, d.r - c.r, part.y), mix(c.r - a.r, d.r - b.r, part.x));
        across = min(coarse, abs(dot(east, aside)) + abs(dot(south, aside)) + 1e-4);
        // Not every wagon goes in the ruts of the one before.
        rut = both(rut_at(from_way - TRACK, broad_, across), rut_at(from_way - TRACK - 0.62 * (broad - 0.34), 0.8 * broad_, across), 0.6);
        rut = Rut(worn * rut.deep, worn * rut.rubbed, worn * rut.verge, worn * rut.mud, worn * rut.slope);
        foul = smoothstep(0.15, 0.80, traffic.b + 0.50 * (fine - 0.5) + 0.50 * (middle - 0.5)) * step(0.02, traffic.b);
    }
    // Feet keep the middle of a street clean, and handcarts have worn two tracks along it.
    let trod = (1.0 - flags) * f32(kind < FLAGS) * smoothstep(0.7, 1.6, -side);
    let track = (1.0 - worn) * trod * smoothstep(0.30, 0.55, middle)
        * (1.0 - smoothstep(0.08, 0.24, abs(-side - 1.4 + 0.3 * (broad - 0.5)) + 0.10 * (fine - 0.5)));
    var filth = 0.06 + 0.52 * foot + 0.80 * gutter + 1.15 * (broad - 0.5) + 0.50 * (middle - 0.5) + 0.35 * (fine - 0.5)
        - 0.10 * trod + 0.30 * track;
    if kind == CUT {
        gutter = 0.0;
        // The old bed is laid with great slabs, and earth lies in their joints and hollows, along
        // the kerbs and where the horses go. The carts wander a little from side to side.
        let tongue = clouds(vec2(p.x / 9.0, p.y / 53.0), 1);
        // Each pair keeps its line, and bends a little over some tens of metres.
        let bend = vec2(sin(p.y * 0.061), sin(p.y * 0.143 + 1.9));
        let off = p.x - CUT_X - 0.10 * bend.x;
        let near_ = sign(off) * bend.y;
        let uneven = 0.04 * (fine - 0.5);
        across = min(coarse, fwidth(p.x));
        if !unworn {
            rut = both(rut_at(abs(off) - RUTS.x - 0.05 * near_ + uneven, broad_, across),
                rut_at(abs(off) - RUTS.y + 0.07 * near_ + uneven, broad_, across), 1.0);
            // Some leave the one rut for the other.
            let stray = mix(RUTS.x, RUTS.y, smoothstep(-0.5, 0.5, sin(p.y * 0.031 + 2.0 * sign(off))));
            rut = both(rut, rut_at(abs(off) - stray + uneven, 0.8 * broad_, across), 0.35);
        }
        // Between the kerbs all of it is brown with what the wheels carry along, most in the middle.
        film = (1.0 - smoothstep(2.4, 4.4, abs(off))) * (0.60 + 0.40 * smoothstep(0.30, 0.70, tongue));
        aside = vec2(sign(off), 0.0);
        filth = 0.22 + 0.62 * (tongue - 0.5) + 0.50 * (middle - 0.5) + 0.30 * (fine - 0.5)
            + 0.30 * smoothstep(3.3, 4.8, abs(off)) + 0.14 * (1.0 - smoothstep(0.2, 0.9, abs(off)));
    } else if kind >= DRESSED {
        gutter = 0.0;
        filth = 0.12 + 0.5 * (broad - 0.5) + 0.4 * (middle - 0.5);
    }
    // Wheels throw the mud to the side and rub the stone bare between.
    // In the hard cobbles they are only a hollow, and one sees the stones all through it.
    let bed = f32(kind == CUT);
    filth += mix(0.16, 0.34, bed) * rut.verge + 0.12 * rut.deep - 0.20 * rut.rubbed + 0.95 * foul;
    filth = clamp(filth * muck, 0.0, 0.92) * (1.0 - 0.85 * calm);
    let thick = mix(0.35 + 0.65 * filth, 1.0, max(foul, 0.55 * f32(kind == CUT)));
    let mud = smoothstep(-0.10, 0.14, filth - laid.a * 0.85) * thick;
    // Grass and weeds grow at the foot of a wall, where nobody treads.
    let weeds = flat_ * f32(kind < CUT) * (1.0 - calm) * (1.0 - slip) * (1.0 - indoors) * (1.0 - smoothstep(0.06, 0.34, wall + 0.30 * (fine - 0.5)))
        * smoothstep(0.38, 0.62, 0.6 * middle + 0.4 * broad);

    var out: Laid;
    let shade = (0.80 + 0.40 * middle) * (1.0 + 0.10 * trod) * (1.0 - 0.24 * track);
    out.colour = laid.rgb * shade * tone * mix(vec3(1.0), FILM, film);
    let soiled = max(max(covered, 0.9 * mud), weeds);
    // Mud is the same earth, trodden wet and dark. On the Cut coal and dung have gone into it.
    let trodden = select(vec3(0.60, 0.585, 0.575), vec3(0.33, 0.345, 0.375), kind == CUT) * (1.0 - 0.10 * foul);
    if soiled > 0.02 {
        // Nobody has laid the earth. It goes on over the line between two pieces of the street, which
        // lie this way and that.
        let straight = transpose(way) * (size / select(SPAN, SLABS, kind == CUT));
        let loose = straight * at;
        let loose_dx = straight * dx;
        let loose_dy = straight * dy;
        let earth = stone_at(loose, 2, loose_dx, loose_dy).rgb * soil;
        let relief_ = relief_at(loose, 2, loose_dx, loose_dy).rgb;
        let grain = vec3(way * (relief_.rg - 0.5) + 0.5, relief_.b);
        out.colour = mix(out.colour, earth * trodden * (0.72 + 0.56 * fine), mud);
        // Where a yard is trodden its earth is as dark as before the great doors, though nobody has laid a stone there.
        let used = mix(vec3(1.0), DUG, dug) * mix(vec3(1.0), trodden, foul * drained);
        out.colour = mix(out.colour, earth * used * (0.72 + 0.5 * broad) * (0.8 + 0.4 * fine), covered);
        bumps = mix(bumps, grain, soiled);
        // Loose straw, turned another way than the picture and at another size.
        let turned = mat2x2(1.13, 0.68, -0.68, 1.13);
        let straw = relief_at(turned * loose + 0.31, 2, turned * loose_dx, turned * loose_dy).a;
        let littered = max(mud, 0.7 * covered) * smoothstep(0.58, 0.86, middle + 0.22 * foot + 0.30 * foul) * straw
            * (1.0 - 0.5 * f32(kind == CUT)) * (1.0 - rut.deep) * (1.0 - dug);
        out.colour = mix(out.colour, mix(STRAW, BARK, slip) * soil, 0.75 * littered);
        out.colour = mix(out.colour, GRASS * soil * (0.55 + 0.9 * fine + 1.1 * straw), 0.75 * weeds);
    }
    out.lean = (bumps.rg * 2.0 - 1.0) * (1.0 - 0.35 * mud) * (1.0 - 0.4 * trod);
    // The stones in a rut are ground flat, and it has sides that lean in.
    out.lean = transpose(way) * out.lean * (1.0 - 0.6 * rut.rubbed)
        + RUT_DEEP * rut.slope * aside * (1.0 - smoothstep(0.015, 0.06, across));
    // At its bottom it is dark and damp, and its edges are rubbed light.
    out.colour *= 1.0 - mix(0.62, 0.46, bed) * rut.deep + mix(0.20, 0.66, bed) * rut.deep * (1.0 - rut.deep);
    let filled = smoothstep(-0.10, 0.30, middle + 0.4 * fine - mix(0.95, 0.35, bed) * laid.a);
    out.colour = mix(out.colour, MUD * mix(0.62, 0.36, bed) * soil, mix(0.55, 0.90, bed) * rut.mud * filled);
    out.open = bumps.b * mix(0.62, 1.0, max(indoors, smoothstep(0.0, 0.8, wall)));
    // The tops of the stones are rubbed smooth.
    out.rough = mix(0.80, 0.97, max(mud, covered)) - 0.10 * laid.a * (1.0 - mud) * (1.0 - covered) - 0.12 * rut.rubbed;
    // Lime falls off the loads in patches. Feet rub it off the tops of the stones, and it stays in the
    // joints, along the walls and most of all in the ruts, where the wheels grind it. The rain makes a
    // grey slush of it that does not shine.
    var lime = 0.0;
    var limy = LIME;
    if kind < CUT && flat_ > 0.5 {
        lime = lime_at(p, there.r * WAY);
    }
    if lime > 0.0 {
        limy = mix(LIME, SLUSH, wet);
        let joints = 1.0 - smoothstep(0.12, 0.58, mix(laid.a, 0.4, max(mud, covered)));
        let patches = 0.40 + smoothstep(0.34, 0.66, 0.6 * middle + 0.4 * fine);
        let ground_in = 1.10 * max(rut.deep, 0.45 * rut.verge);
        lime = clamp(lime * ((0.18 + 0.70 * joints + 0.25 * foot) * patches + ground_in), 0.0, 0.92) * mix(1.0, 0.75, wet);
        out.colour = mix(out.colour, limy, lime);
        out.lean *= 1.0 - 0.5 * lime;
        out.rough = mix(out.rough, mix(0.97, 1.9, wet), lime);
    }

    // In dry weather water stands in the deepest ruts and gutters only, on less than one part in
    // a hundred of the streets. Right after rain it is one part in twenty. Those lines are thin.
    // Far away their water would be a row of dashes, all as long, so it fades and leaves the mud.
    let low = 0.55 * middle + 0.45 * broad + 0.10 * fine + 0.06 * foot
        - 0.16 * mix(laid.a, 0.4, max(mud, covered)) - (1.0 - flat_);
    let lower = low + 0.34 * gutter + mix(mix(0.02, 0.30, wet), mix(0.26, 0.40, wet), bed) * rut.deep + 0.10 * track;
    let near_by = 1.0 - smoothstep(0.12, 0.45, coarse);
    let water = mix(water_on(low, wet), water_on(lower, wet), near_by);
    out.pool = water.x * (1.0 - 0.6 * covered) * (1.0 - calm) * (1.0 - indoors) * (1.0 - slip * (1.0 - 0.4 * wet))
        * mix(1.0, wet, f32(kind >= DRESSED)) * level * (1.0 - lime) * (1.0 - drained);
    let damp = max(out.pool, 0.8 * water.y);
    out.colour *= (1.0 - 0.45 * damp) * (1.0 - 0.45 * out.pool);
    out.rough = mix(mix(out.rough, 0.62, 0.6 * damp), 0.11, out.pool);
    out.lean *= 1.0 - 0.94 * out.pool;
    out.open = mix(out.open, 1.0, 0.7 * out.pool);
    // Water shows the sky as it is.
    let lifted = f32(kind != INDOORS) * (1.0 - indoors) * (1.0 - out.pool) * (1.0 - lime);
    let darker = mix(mix(1.0, LIFT_FILM, film), LIFT_MUD, f32(kind == CUT) * mud);
    out.lift = mix(1.0, (LIFT + LIFT_DAMP * max(damp, wet)) * darker, lifted);
    // How light the ground is here without its grain, and how light it shall seem in the dark.
    let stones = tint * mix(PICTURES.x, PICTURES.y, flags) * tone.g;
    let earthen = tint * PICTURES.z * soil.g * mix(1.0, DUG.g, dug) * mix(1.0, trodden.g, foul * drained);
    let own = mix(mix(mix(stones * mix(1.0, FILM.g, film), earthen * trodden.g, mud), earthen, covered), tint * limy.g, lime);
    let earthy = max(mud, covered);
    let asked = mix(max(stones, max(bed, slip) * DARK_SLABS), DARK_EARTH, earthy);
    let damper = 1.0 + DARK_DAMP * max(damp, wet) * max(earthy, bed);
    let in_dark = clamp(asked / max(own, 1e-4), 1.0, DARK_MOST) * damper;
    out.lift_dark = mix(1.0, in_dark, lifted);
    // Water has only a black sky to show there, and was a hole in the ground. It is as light as the
    // ground round it. Its colour is WATER of that.
    out.glow = f32(kind != INDOORS) * (1.0 - indoors) * max(in_dark / mix(1.0, WATER, out.pool) - out.lift_dark, 0.0) * smoothstep(0.0, 0.2, out.pool);
    // In the rain there is no moon, and the stones are darker for the wet. They give back as much as
    // when they are dry, here and not in `lift_dark`, or a lantern would glint less in them. Some
    // places are damp in any weather. A pool sees more of the sky than the stone in it.
    let in_the_dry = low + 0.34 * gutter + 0.02 * rut.deep + 0.10 * track;
    let ever = 0.8 * mix(water_on(low, 0.0), water_on(in_the_dry, 0.0), near_by).y;
    let as_dry = (1.0 - 0.45 * ever) / (rained * (1.0 - 0.45 * damp) * (1.0 - 0.38 * out.pool));
    out.soaked = f32(kind != INDOORS) * (1.0 - indoors) * (1.0 - max(earthy, max(bed, slip))) * (1.0 - lime) * wet;
    out.glow = max(out.glow, out.soaked * (as_dry - out.lift_dark));
    return out;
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
    let tag = mesh[in.instance_index].tag;
#ifdef BINDLESS
    mine = ground_rows[mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu];
    corner = all_ground[mine.ground].streets;
    let own = all_ground[mine.ground].kinds[tag];
#else
    corner = only_ground.streets;
    let own = only_ground.kinds[tag];
#endif
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * own.colour.rgb, 1.0);
    pbr_input.material.perceptual_roughness = own.colour.a;
    pbr_input.material.reflectance = vec3(own.mirrors.x);
#ifdef SCREEN_SPACE_AMBIENT_OCCLUSION
    // How deep the corners are goes by the colour and the roughness, as in `pbr_fragment.wgsl`,
    // which knew neither.
    let seen = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(in.position.xy), 0i).r;
    let facing = max(dot(pbr_input.N, pbr_input.V), 0.0001);
    let roughness = perceptualRoughnessToRoughness(own.colour.a);
    pbr_input.diffuse_occlusion = min(vec3(1.0), ssao_multibounce(seen, pbr_input.material.base_color.rgb));
    pbr_input.specular_occlusion = saturate(pow(facing + seen, exp2(-16.0 * roughness - 1.0)) - 1.0 + seen);
#endif
    unworn = own.mirrors.y > 0.5;
    under = own.mirrors.z;
    rained = max(own.mirrors.w, 0.05);
    let wet = own.now.y;
    let up = normalize(pbr_input.world_normal);
    let p = in.world_position.xyz;
    // The pictures lie flat on the ground, and stand on the side of a step.
    let flat_ = step(0.6, abs(up.y));
    let along = normalize(vec2(-up.z, up.x) + vec2(1e-4, 0.0));
    // From eight in a hundred it runs off, and on fourteen none is left.
    let level = smoothstep(0.990, 0.997, up.y);
    let kind = u32(own.now.x);
    // The soil, the yards and the streets lie a few centimetres over each other, and each ends in an
    // edge that goes down into the next. All are drawn as if they lay as high as a street: each stone
    // is where the eye meets that height. So no row is bent where it goes down, or broken beyond.
    var deep = under;
#ifdef VERTEX_UVS_A
    // The picture on an edge runs ahead of its place, by as much as that is out from the stone. It
    // goes down from where it begins, also where the ground beside it rises or falls.
    let away = in.uv * PICTURE - p.xz;
    let beyond = length(away);
    deep += select(0.0, EDGE * beyond - dot(away, up.xz) / max(up.y, 0.6), kind <= CUT && beyond < 0.15);
#endif
    let spot = p.xz + deep * flat_ * pbr_input.V.xz * up.y / max(dot(up, pbr_input.V), 0.05);
    let face = mix(vec2(dot(p.xz, along), -p.y), spot, flat_);
    var laid: Laid;
    if kind == WORKED {
        // Its corners say how far they are from its edges (`edges` in src/city/gator.rs).
        var edges = vec4(1.0);
#ifdef VERTEX_UVS_A
#ifdef VERTEX_UVS_B
        edges = vec4(in.uv, in.uv_b);
#endif
#endif
        laid = worked(p.xz, face, flat_, smoothstep(0.975, 0.990, up.y), edges, wet, own.now.w);
    } else {
        laid = lay(spot, p.xz, face, flat_, level, kind, pbr_input.material.base_color.g, wet, own.now.w);
    }
    // By day the light in the shade is warm, or white under clouds. In the dark it is blue, and the
    // colour stays what it is, or the lanterns would light the ground less.
    let warm = lights.ambient_color.r / max(lights.ambient_color.b, 1e-6);
    let day = smoothstep(0.5, 1.0, warm);
    let lift = mix(laid.lift_dark, laid.lift, day);
    let share = day * mix(SHADE_IN_CLOUDS, SHADE_IN_SUN, smoothstep(1.08, 1.35, warm));
    let colour = laid.colour / (1.0 + share * (lift - 1.0));
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * colour, 1.0);
    // The weather makes the whole material smoother. The dirt stays rougher than the stone.
    pbr_input.material.perceptual_roughness = clamp(
        laid.rough * mix(pbr_input.material.perceptual_roughness, 1.0, laid.pool), 0.09, 1.0);
    // The same light is mirrored too, and that shall be no more than before: a wet street is darker
    // than its walls.
    pbr_input.material.reflectance = mix(pbr_input.material.reflectance, vec3(own.now.z), laid.pool) / sqrt(lift);
    let right = mix(vec3(along.x, 0.0, along.y), vec3(1.0, 0.0, 0.0), flat_);
    let down = mix(vec3(0.0, -1.0, 0.0), vec3(0.0, 0.0, 1.0), flat_);
    // Water lies level, whatever is under it.
    let lies = mix(up, vec3(0.0, 1.0, 0.0), laid.pool);
    pbr_input.N = normalize(lies + right * laid.lean.x + down * laid.lean.y);
    // To lift the shade on water would make it mirror more too, as pale as snow.
    let shade = lights.ambient_color.rgb * pbr_input.diffuse_occlusion * laid.open;
    // Dry stone also mirrors more of it, and that has the colour of the light and not of the stone. Seen
    // along the ground the water mirrors more than dry stone, and then it has so much less to give back:
    // together it is never more than when it is dry.
    let aslant = max(dot(pbr_input.N, pbr_input.V), 0.0001);
    let dry_rough = select(select(DRY_ROUGH.y, DRY_ROUGH.x, kind == 0u), DRY_ROUGH.z, kind == WORKED);
    let missed = laid.soaked * (mirrored(DRY_MIRROR, dry_rough, aslant)
        - mirrored(pbr_input.material.reflectance.g, pbr_input.material.perceptual_roughness, aslant) * lift);
    let given_back = max(pbr_input.material.base_color.rgb * ALL_ROUND * laid.glow + missed, vec3(0.0));
    pbr_input.material.emissive = vec4(given_back * shade * (1.0 - day), 1.0);
    pbr_input.diffuse_occlusion *= laid.open * lift;
    pbr_input.specular_occlusion *= laid.open * lift;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
