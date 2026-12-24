// What the city stands on: cobbles, flags and trodden earth as one surface, worn, dirty and
// wet. `street_stone.ktx2` has the three as layers, and `streets_*.ktx2` says for every half
// metre how far it is to a wall and to the edge of the street, whether the ground is laid with
// stone, and with which (scripts/gator/mask.py). So a street goes on to its houses, and the
// edge of its mesh cannot be seen.
//
// Everything counts in metres of the plan, so the ground looks the same however it is cut up.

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

struct StreetGround {
    // The corner of the picture of the streets, and one over its size.
    streets: vec4<f32>,
    // Which stone the mesh is laid with, or none if the picture says it. How wet the city is.
    // How much a puddle mirrors now. The last is how much mud there is.
    now: vec4<f32>,
}

const COBBLES = 1u;
const FLAGS = 2u;
const CUT = 3u;
// The walk on the city wall, plinths and floors indoors. Nothing grows there, and no street
// ends there.
const DRESSED = 4u;
// Stones that the mason cut one by one: the copings and the steps of the terraces. The mesh has
// their joints and gives each its shade.
const WORKED = 5u;

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> ground: StreetGround;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var streets: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var streets_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var stone: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var stone_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var relief: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var relief_sampler: sampler;

// The sides of the squares that the pictures cover.
const SPAN = 6.0;
// The slabs of the Cut are larger.
const SLABS = 6.6;
const CUT_X = -213.5;
// How low the ground has to be for water to stand there, in dry weather and right after rain.
const DRY_POOLS = 0.98;
const WET_POOLS = 0.82;
// EARTH in scripts/gator/mask.py.
const EARTH = 0.2;

// Times their pictures, so light are the cobbles of a street, those of a yard with the earth
// round them, and flags. On average they are as light as the ground was before it had these
// pictures, or they are black in the shade. The mesh of a street ends in a straight line, so
// the first goes over into the second across it.
const STREET = vec3<f32>(0.810, 0.800, 0.770);
const YARD = vec3<f32>(0.603, 0.571, 0.508);
const SQUARE = vec3<f32>(0.500, 0.489, 0.467);
// So far do the stones of a street and of a square reach in between each other.
const TEETH = 0.30;

const MUD = vec3<f32>(0.060, 0.041, 0.026);
const STRAW = vec3<f32>(0.255, 0.190, 0.100);
const GRASS = vec3<f32>(0.042, 0.043, 0.020);
// The wheels of the Cut have worn a pair of ruts each way, so far from its middle and half so
// broad.
const RUTS = vec2<f32>(1.20, 2.55);
const RUT = 0.07;
// Streets are laid a piece at a time, some of them this way.
const OTHER_WAY = mat2x2<f32>(0.53, 0.848, -0.848, 0.53);

struct Laid {
    colour: vec3<f32>,
    // How far the surface leans, along the two ways of its picture.
    lean: vec2<f32>,
    rough: f32,
    // How much of the sky it sees.
    open: f32,
    // How much of it is under water.
    pool: f32,
}

fn clouds(p: vec2<f32>, layer: i32) -> f32 {
    return textureSample(relief, relief_sampler, p, layer).a;
}

const CUT_STONE = vec3<f32>(0.160, 0.147, 0.127);
const LICHEN = vec3<f32>(0.190, 0.186, 0.140);

fn chipped(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let coarse = textureSampleGrad(relief, relief_sampler, at.yx / 0.93, 1, dx.yx / 0.93, dy.yx / 0.93).a;
    let fine = textureSampleGrad(relief, relief_sampler, at / 0.31, 0, dx / 0.31, dy / 0.31).a;
    return 0.62 * coarse + 0.38 * fine;
}

// A stone with no joint in it, rough from the chisel. `face` and `flat_` are those of `lay`.
fn worked(p: vec2<f32>, face: vec2<f32>, flat_: f32, wet: f32, muck: f32) -> Laid {
    let broad = clouds(face / 6.7, 0);
    let grown = clouds(p.yx / 2.9 + face.y * 0.13, 1);
    let dx = dpdx(face);
    let dy = dpdy(face);
    let pixel = max(length(dx), length(dy));
    let near = 1.0 - smoothstep(0.002, 0.009, pixel);
    let here = chipped(face, dx, dy);

    var out: Laid;
    out.colour = CUT_STONE * (0.66 + 0.30 * broad + 0.38 * here);
    // Lichen likes the top of a wall, where nobody treads. `muck` is 0 on a stair.
    let lichen = muck * flat_ * smoothstep(0.60, 0.74, 0.7 * grown + 0.3 * here);
    out.colour = mix(out.colour, LICHEN * (0.75 + 0.5 * here), 0.45 * lichen);
    out.colour *= 1.0 - 0.25 * wet * smoothstep(0.35, 0.65, broad);
    out.lean = vec2(0.0);
    if near > 0.0 {
        let step_ = max(pixel, 0.0015);
        let rise = 0.0045 / step_;
        let right = chipped(face + vec2(step_, 0.0), dx, dy) - here;
        let down = chipped(face + vec2(0.0, step_), dx, dy) - here;
        out.lean = clamp(-vec2(right, down) * rise, vec2(-0.6), vec2(0.6)) * near;
    }
    out.rough = 0.90;
    out.open = 0.80 + 0.20 * here;
    out.pool = 0.0;
    return out;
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
fn lay(p: vec2<f32>, face: vec2<f32>, flat_: f32, level: f32, kind: u32, wet: f32, muck: f32) -> Laid {
    if kind == WORKED {
        return worked(p, face, flat_, wet, muck);
    }
    let near = textureSample(streets, streets_sampler, (p - ground.streets.xy) * ground.streets.zw);
    let wall = near.r * 4.0;
    let side = near.g * 8.0 - 4.0;
    // Of the pictures of the stones, the opacity of the reliefs is for noise.
    let broad = clouds(p / 47.0, 0);
    let middle = clouds(p.yx / 13.0, 1);
    let fine = clouds(p / 3.7, 0);

    // How much stone there is. Below bare earth the picture says that another place has its own
    // dirt or its own flags over the ground. There this one is clean.
    let paved = clamp((near.b - EARTH) / (1.0 - EARTH), 0.0, 1.0);
    let calm = 1.0 - smoothstep(0.04, 0.18, near.b);
    // In the level city the ground is the floor of some houses too. No wall is near there, but
    // the picture says that all of it is one.
    let indoors = 1.0 - smoothstep(0.02, 0.07, wall);

    // Pieces of ten or twenty metres, with a line between them that wanders.
    var way = mat2x2<f32>(1.0, 0.0, 0.0, 1.0);
    let piece = sin(p.x * 0.29 + 1.7 * sin(p.y * 0.17)) + sin(p.y * 0.25 + 1.3 * sin(p.x * 0.21));
    if kind < CUT && flat_ > 0.5 && piece < 0.0 {
        way = OTHER_WAY;
    }
    // How many metres of the ground one pixel takes, the long way.
    let coarse = max(length(dpdx(p)), length(dpdy(p)));
    // Only what is to be seen at a place is read from the pictures there.
    let size = select(SPAN, SLABS, kind == CUT);
    let dx = way * dpdx(face) / size;
    let dy = way * dpdy(face) / size;
    let at = way * face / size;

    // Where the stone ends the earth first fills its joints and then closes over it.
    var bare = 0.0;
    if kind == 0u {
        bare = 1.0 - paved;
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
    var flags = 1.0;
    var seam = 0.0;
    var meet = false;
    if kind < CUT {
        flags = step(joint, 0.0);
        meet = abs(joint) < TEETH;
        // Between two pieces.
        seam = 1.0 - smoothstep(0.012, 0.034, abs(piece + 0.03 * (fine - 0.5)));
    }
    var laid = vec4(MUD, 0.3);
    var bumps = vec3(0.5, 0.5, 1.0);
    if bare < 1.0 {
        var flag = laid;
        var flag_bumps = bumps;
        if flags < 1.0 || meet {
            laid = textureSampleGrad(stone, stone_sampler, at, 0, dx, dy);
            bumps = textureSampleGrad(relief, relief_sampler, at, 0, dx, dy).rgb;
        }
        if flags > 0.0 || meet {
            flag = textureSampleGrad(stone, stone_sampler, at, 1, dx, dy);
            flag_bumps = textureSampleGrad(relief, relief_sampler, at, 1, dx, dy).rgb;
        }
        if meet {
            // The higher stone of the two is whole, with earth round it.
            let higher = flag.a - laid.a - joint / TEETH;
            flags = smoothstep(-0.06, 0.06, higher);
            seam = max(seam, 0.8 * (1.0 - smoothstep(0.05, 0.30, abs(higher))));
        }
        laid = mix(laid, flag, flags);
        bumps = mix(bumps, flag_bumps, flags);
    }
    // The Cut and what lies in a house have the colour of their material.
    var soil = vec3(1.0);
    var tone = vec3(1.0);
    if kind < CUT {
        soil = mix(STREET, YARD, smoothstep(-1.0, 1.6, side + wander));
        tone = mix(soil, SQUARE, flags);
    }
    laid = vec4(mix(laid.rgb, MUD, 0.8 * seam), laid.a * (1.0 - 0.8 * seam));
    let covered = smoothstep(-0.05, 0.05, bare * 1.3 - 0.15 - laid.a * 0.9);

    // Dirt gathers along the walls, in the gutter at the edge of the street and in hollows, and
    // wheels keep the middle of the street clean. The gutter wanders, and is trodden full here
    // and there.
    let foot = (1.0 - smoothstep(0.0, 0.9 + 0.9 * middle, wall)) * (1.0 - 0.7 * indoors);
    let from_edge = (side - 0.12 + wander) / 0.26;
    var gutter = exp(-from_edge * from_edge) * smoothstep(0.42, 0.56, broad);
    var rut = 0.0;
    var rut_lean = 0.0;
    // Feet keep the middle of a street clean, and handcarts have worn two tracks along it.
    let trod = (1.0 - flags) * f32(kind < FLAGS) * smoothstep(0.7, 1.6, -side);
    let track = trod * smoothstep(0.30, 0.55, middle)
        * (1.0 - smoothstep(0.08, 0.24, abs(-side - 1.4 + 0.3 * (broad - 0.5)) + 0.10 * (fine - 0.5)));
    var filth = 0.06 + 0.52 * foot + 0.80 * gutter + 1.15 * (broad - 0.5) + 0.50 * (middle - 0.5) + 0.35 * (fine - 0.5)
        - 0.10 * trod + 0.30 * track;
    if kind == CUT {
        gutter = 0.0;
        // Earth is trodden hard over the old stone, which shows only here and there. The carts
        // wander a little from side to side.
        let tongue = clouds(vec2(p.x / 9.0, p.y / 53.0), 1);
        let off = p.x - CUT_X - 0.30 * (clouds(vec2(0.31, p.y / 83.0), 0) - 0.5);
        let to_rut = vec2(abs(off)) - RUTS;
        let ruts = (1.0 - smoothstep(vec2(RUT - 0.03), vec2(RUT + 0.05), abs(to_rut) + 0.05 * (fine - 0.5)))
            * (0.75 + 0.5 * vec2(tongue, middle));
        rut = clamp(ruts.x + ruts.y, 0.0, 1.0);
        // Their sides are steep.
        rut_lean = sign(off) * dot(ruts * to_rut, vec2(-6.0));
        filth = 0.98 + 0.95 * (tongue - 0.5) + 0.75 * (middle - 0.5) + 0.35 * (fine - 0.5) + 0.35 * rut;
    } else if kind == DRESSED {
        gutter = 0.0;
        filth = 0.12 + 0.5 * (broad - 0.5) + 0.4 * (middle - 0.5);
    }
    filth = clamp(filth * muck, 0.0, 0.92) * (1.0 - 0.85 * calm);
    let mud = smoothstep(-0.10, 0.14, filth - laid.a * 0.85) * (0.35 + 0.65 * filth);
    // Grass and weeds grow at the foot of a wall, where nobody treads.
    let weeds = flat_ * f32(kind < CUT) * (1.0 - calm) * (1.0 - indoors) * (1.0 - smoothstep(0.06, 0.34, wall + 0.30 * (fine - 0.5)))
        * smoothstep(0.38, 0.62, 0.6 * middle + 0.4 * broad);

    var out: Laid;
    let shade = (0.80 + 0.40 * middle) * (1.0 + 0.10 * trod) * (1.0 - 0.24 * track);
    out.colour = laid.rgb * shade * tone;
    let soiled = max(max(covered, 0.9 * mud), weeds);
    if soiled > 0.02 {
        let earth = textureSampleGrad(stone, stone_sampler, at, 2, dx, dy).rgb * soil;
        let grain = textureSampleGrad(relief, relief_sampler, at, 2, dx, dy).rgb;
        // Mud is the same earth, trodden wet and dark. On the Cut it dries in the wind between
        // the banks, and as dark as in the lanes it was black in their shade.
        let trodden = select(vec3(0.60, 0.585, 0.575), vec3(0.89, 0.865, 0.84), kind == CUT);
        out.colour = mix(out.colour, earth * trodden * (0.72 + 0.56 * fine), mud);
        out.colour = mix(out.colour, earth * (0.72 + 0.5 * broad) * (0.8 + 0.4 * fine), covered);
        bumps = mix(bumps, grain, soiled);
        // Loose straw, turned another way than the picture and at another size.
        let turned = mat2x2(1.13, 0.68, -0.68, 1.13);
        let straw = textureSampleGrad(relief, relief_sampler, turned * at + 0.31, 2, turned * dx, turned * dy).a;
        let littered = max(mud, 0.7 * covered) * smoothstep(0.58, 0.86, middle + 0.22 * foot) * straw;
        out.colour = mix(out.colour, STRAW * soil, 0.75 * littered);
        out.colour = mix(out.colour, GRASS * soil * (0.55 + 0.9 * fine + 1.1 * straw), 0.75 * weeds);
    }
    out.lean = (bumps.rg * 2.0 - 1.0) * (1.0 - 0.35 * mud) * (1.0 - 0.4 * trod);
    out.lean = transpose(way) * out.lean - vec2(rut_lean, 0.0);
    out.colour *= 1.0 - 0.45 * rut;
    out.open = bumps.b * mix(0.62, 1.0, max(indoors, smoothstep(0.0, 0.8, wall)));
    // The tops of the stones are rubbed smooth.
    out.rough = mix(0.80, 0.97, max(mud, covered)) - 0.10 * laid.a * (1.0 - mud) * (1.0 - covered);

    // In dry weather water stands in the deepest ruts and gutters only, on less than one part in
    // a hundred of the streets. Right after rain it is one part in twenty. Those lines are thin.
    // Far away their water would be a row of dashes, all as long, so it fades and leaves the mud.
    let low = 0.55 * middle + 0.45 * broad + 0.10 * fine + 0.06 * foot
        - 0.16 * mix(laid.a, 0.4, max(mud, covered)) - (1.0 - flat_);
    let lower = low + 0.34 * gutter + 0.30 * rut + 0.10 * track;
    let water = mix(water_on(low, wet), water_on(lower, wet), 1.0 - smoothstep(0.12, 0.45, coarse));
    out.pool = water.x * (1.0 - 0.6 * covered) * (1.0 - calm) * (1.0 - indoors)
        * mix(1.0, wet, f32(kind == DRESSED)) * level;
    let damp = max(out.pool, 0.8 * water.y);
    out.colour *= (1.0 - 0.45 * damp) * (1.0 - 0.45 * out.pool);
    out.rough = mix(mix(out.rough, 0.62, 0.6 * damp), 0.11, out.pool);
    out.lean *= 1.0 - 0.94 * out.pool;
    out.open = mix(out.open, 1.0, 0.7 * out.pool);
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
    let wet = ground.now.y;
    let up = normalize(pbr_input.world_normal);
    let p = in.world_position.xyz;
    // The pictures lie flat on the ground, and stand on the side of a step.
    let flat_ = step(0.6, abs(up.y));
    let along = normalize(vec2(-up.z, up.x) + vec2(1e-4, 0.0));
    let face = mix(vec2(dot(p.xz, along), -p.y), p.xz, flat_);
    // From eight in a hundred it runs off, and on fourteen none is left.
    let level = smoothstep(0.990, 0.997, up.y);
    let laid = lay(p.xz, face, flat_, level, u32(ground.now.x), wet, ground.now.w);
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * laid.colour, 1.0);
    // The weather makes the whole material smoother. The dirt stays rougher than the stone.
    pbr_input.material.perceptual_roughness = clamp(
        laid.rough * mix(pbr_input.material.perceptual_roughness, 1.0, laid.pool), 0.09, 1.0);
    pbr_input.material.reflectance = mix(pbr_input.material.reflectance, vec3(ground.now.z), laid.pool);
    let right = mix(vec3(along.x, 0.0, along.y), vec3(1.0, 0.0, 0.0), flat_);
    let down = mix(vec3(0.0, -1.0, 0.0), vec3(0.0, 0.0, 1.0), flat_);
    // Water lies level, whatever is under it.
    let lies = mix(up, vec3(0.0, 1.0, 0.0), laid.pool);
    pbr_input.N = normalize(lies + right * laid.lean.x + down * laid.lean.y);
    pbr_input.diffuse_occlusion *= laid.open;
    pbr_input.specular_occlusion *= laid.open;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
