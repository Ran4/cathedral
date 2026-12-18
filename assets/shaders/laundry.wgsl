// One material for all of the washing. The city's tiles only translate,
// so the direction of a fold is the same in tile and world space.
#import bevy_pbr::{mesh_functions, view_transformations::position_world_to_clip}
#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::{Vertex, VertexOutput}
#else
#import bevy_pbr::forward_io::{Vertex, VertexOutput}
#endif

struct Line {
    center: vec2<f32>,
    normal: vec2<f32>,
    swing: vec2<f32>,
    previous: vec2<f32>,
}

struct Motion {
    flutter: f32,
    previous_flutter: f32,
    lines: array<Line>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100)
var<storage, read> motion: Motion;

struct Drape {
    position: vec3<f32>,
    normal: vec3<f32>,
}

fn drape(
    rest: vec3<f32>, v: Vertex, rope: Line, swing: vec2<f32>, flutter: f32,
) -> Drape {
    let up = vec3(0.0, 1.0, 0.0);
    let side = vec3(rope.normal.x, 0.0, rope.normal.y);
    let down = side * swing.y - up * swing.x;
    let face = side * swing.x + up * swing.y;
    let h = v.color.a; // 0 at the pegs, 1 at the hem
    let drop = v.uv_b.y;

    // Swing about each column's own peg on the sagging rope. Turn the
    // existing middle crease with the fabric. Pin the whole top row exactly.
    var p = rest;
    let phase = flutter + dot(v.uv, vec2(3.1, -6.8));
    if h > 0.0 {
        let crease = dot(rest.xz - rope.center, rope.normal);
        let fold = swing.y * h * (0.24 * (h - 1.0) + 0.048 * h * sin(phase));
        p += (down + up) * (drop * h) + (face - side) * crease + face * (drop * fold);
    }

    // Slope of the hanging curve, including the ripple running to the hem.
    let slope = swing.y * (0.24 * (2.0 * h - 1.0)
        + 0.048 * h * (2.0 * sin(phase) - 6.8 * h * cos(phase)));
    return Drape(p, normalize(face - down * slope));
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    let model = mesh_functions::get_world_from_local(v.instance_index);
    let rest = mesh_functions::mesh_position_local_to_world(model, vec4(v.position, 1.0));
    let rope = motion.lines[u32(v.uv_b.x)];
    let sheet = drape(rest.xyz, v, rope, rope.swing, motion.flutter);
    var out: VertexOutput;
    out.world_position = vec4(sheet.position, 1.0);
    out.position = position_world_to_clip(sheet.position);
#ifdef VERTEX_NORMALS
    out.world_normal = sheet.normal;
#endif
    out.uv = v.uv;
    out.uv_b = v.uv;
    out.color = vec4(v.color.rgb, 1.0);
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = v.instance_index;
#endif
#ifdef VISIBILITY_RANGE_DITHER
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        v.instance_index, model[3]);
#endif
#ifdef PREPASS_PIPELINE
#ifdef MOTION_VECTOR_PREPASS
    let last = drape(rest.xyz, v, rope, rope.previous, motion.previous_flutter);
    out.previous_world_position = vec4(last.position, 1.0);
#endif
#ifdef UNCLIPPED_DEPTH_ORTHO_EMULATION
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
#endif
#endif
    return out;
}
