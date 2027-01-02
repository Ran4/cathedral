// The colour attachment is still linear after Bevy's tone mapping. Work in a
// perceptual space for the paint mixtures, then return to linear before SMAA.
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_pbr::mesh_view_types::Fog
#import bevy_render::view::{View, uv_to_ndc, position_ndc_to_world}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var depths: texture_depth_2d;
@group(0) @binding(2) var normals: texture_2d<f32>;
@group(0) @binding(3) var<uniform> view: View;
@group(0) @binding(4) var sheet: texture_2d<f32>;
@group(0) @binding(5) var repeat_sampler: sampler;
@group(0) @binding(6) var<uniform> fog: Fog;
#ifndef DREAM
struct Sight {
    metres: f32,
    // How much of the light about one is that of flames.
    flames: f32,
    // How far up the map in the hands is.
    page: f32,
}
@group(0) @binding(7) var<uniform> sight: Sight;
#endif

fn value(c: vec3f) -> f32 {
    return dot(c, vec3f(0.269, 0.588, 0.143));
}

fn paint(c: vec3f, alpha: f32) -> vec4f {
    let clamped = saturate(c);
    return vec4f(clamped * clamped, alpha);
}

struct Surface {
    colour: vec3f,
    alpha: f32,
    normal: vec3f,
    metres: f32,
    sky: bool,
    tile: vec2f,
    contour: f32,
    // How much of the paint is seen through the air: 1 but in fog, in rain and far off.
    clear: f32,
    // The height of the line of sight, for the colour of the air there.
    height: f32,
}

// How far one sees down in the streets, in metres. Dry air has 260 m or more,
// and is not thick at all: `LOST` is what it takes. Fog has 48 m, and heavy rain 82 m. The fog itself
// is thinner the higher the eye is, and from a tower it has the density of dry
// air: the city under it was white against the grey sky, with a hard edge.
fn thickness() -> f32 {
#ifdef DREAM
    let metres = 1.7308 / max(fog.be.x, 1e-6);
#else
    let metres = sight.metres;
#endif
    return 1.0 - smoothstep(180.0, 255.0, metres);
}

// Project onto the dominant plane of a wall, roof or paving stone in metres.
// Offset parallel surfaces so that different buildings cut different panes.
// Use a stereographic projection for the sky, fixed to the viewing direction.
fn coordinates(p: vec3f, n: vec3f, sky: bool) -> vec2f {
    if sky {
        let ray = normalize(p - view.world_position);
        return 2.35 * ray.xz / max(0.5, 1.0 + ray.y);
    }
    let a = abs(n);
    let offset = vec2f(0.219, 0.573);
    if a.y >= max(a.x, a.z) {
        return p.xz + p.y * offset;
    }
    if a.x > a.z {
        return p.zy + p.x * offset;
    }
    return p.xy + p.z * offset;
}

// So much of a thing is still seen through the haze of a dry day where the paint begins to give way
// to the colour of the air. With a sight of 300 m that is 200 m off, and at 300 m a tenth of it is left.
const LOST = 0.25;

const CROSS = array<vec2i, 4>(vec2i(-1, 0), vec2i(1, 0), vec2i(0, -1), vec2i(0, 1));

fn surface(frag: FullscreenVertexOutput) -> Surface {
    let px = vec2i(frag.position.xy);
    let last = vec2i(textureDimensions(scene)) - 1;
    let centre = textureLoad(scene, px, 0);
    let c = sqrt(saturate(centre.rgb));
    let depth = textureLoad(depths, px, 0);
    let n = textureLoad(normals, px, 0).xyz * 2.0 - 1.0;
    let sky = depth == 0.0;
    let ndc = vec3f(uv_to_ndc(frag.uv), max(depth, 1e-6));
    let world = position_ndc_to_world(ndc, view.world_from_clip);
    let metres = distance(world, view.world_position);

    // Ink the foreground side of a depth break. Reverse-Z is affine on a
    // plane, so the second difference ignores a receding floor at the horizon.
    var neighbours = vec4f(0.0);
    var crease = 0.0;
    var contrast = 0.0;
    var total = c * 1.5;
    var weights = 1.5;
    for (var i = 0; i < 4; i++) {
        let q = clamp(px + CROSS[i], vec2i(0), last);
        let z = textureLoad(depths, q, 0);
        let other_n = textureLoad(normals, q, 0).xyz * 2.0 - 1.0;
        let other = sqrt(saturate(textureLoad(scene, q, 0).rgb));
        let difference = length(c - other);
        let facing = saturate(dot(n, other_n));
        neighbours[i] = z;
        crease = max(crease, 1.0 - facing);
        contrast = max(contrast, difference);
        // Keep pigment within a surface even at fine silhouettes.
        let w = facing * (1.0 - smoothstep(0.08, 0.33, difference));
        total += other * w;
        weights += w;
    }
    let ridge = 2.0 * depth - neighbours.xz - neighbours.yw;
    let silhouette = smoothstep(0.005, 0.042, max(ridge.x, ridge.y) / max(depth, 1e-7));
    let fold = smoothstep(0.19, 0.83, crease);
    // Drops of rain have no depth. Their colour alone would be inked black.
    let thick = thickness();
    let detail = smoothstep(0.17, 0.51, contrast) * (1.0 - thick);
    let through = metres * fog.be.x;
    let left = exp(-through * through);
#ifdef DREAM
    let dry = 1.0;
#else
    // Far off the air has taken all there is of the ground, also on a dry day. Painted as stone it
    // was white against the sky, seen from a roof.
    let dry = smoothstep(0.0, LOST, left);
#endif
    let clear = mix(dry, left, thick);
    let near = 1.0 - smoothstep(6.0, 48.0, metres);
    let line = max(silhouette, max(0.58 * fold, 0.44 * detail) * (0.61 + 0.39 * near));
    let ink = line * mix(0.64, 1.0, near) * (1.0 - 0.60 * smoothstep(60.0, 240.0, metres));
    return Surface(total / weights, centre.a, n, metres, sky, coordinates(world, n, sky),
                   select(ink * clear, 0.0, sky), clear,
                   (world.y - view.world_position.y) / metres);
}

// The colour film is more sensitive in shadow, especially in the narrow
// alleys. Preserve black and let the sky and emissive surfaces keep their range.
//
// In the light of a flame all is red, and a face was painted as red cloth, a glowing mask. So there the
// paint asks how red the thing itself is: 1 for madder, and nearly so for roof tiles, 0 for skin, wood and
// linen. What is less warm than that is lit by the sky, and is left as it is.
fn dyed(c: vec3f) -> f32 {
#ifdef DREAM
    return 1.0;
#else
    // The light before the tone mapping, which is that of Reinhard.
    let light = c * c / max(1.0 - c * c, vec3f(0.002)) + 1e-5;
    let blue = light.b / light.g;
    // Linen has 1 of it in the light of any flame, a face 0.7 and roof tiles 0.5. All have less where
    // the sky comes in beside the flame.
    let pale = (light.g / light.r) / pow(blue, 0.6) + 0.17 * smoothstep(0.20, 0.42, blue);
    let warm = 1.0 - smoothstep(0.55, 0.85, blue);
    return 1.0 - sight.flames * warm * smoothstep(0.54, 0.68, pale);
#endif
}

// How much of a thing is the map before the eye, which is drawn together to lie within 35 cm of it.
fn page(s: Surface) -> f32 {
#ifdef DREAM
    return 0.0;
#else
    return sight.page * (1.0 - smoothstep(0.36, 0.46, s.metres));
#endif
}

fn pigment(s: Surface, saturation: f32) -> vec3f {
    let c = s.colour;
    let y = value(c);
    // Keep reds legible in the ochre light of the market. Separate the red
    // component from the yellow shared by the roof tiles and sunlit walls.
    let upright = 1.0 - smoothstep(0.30, 0.83, abs(s.normal.y));
    let madder = smoothstep(0.023, 0.108, c.r - c.g - 0.55 * (c.g - c.b))
                 * smoothstep(0.044, 0.132, c.r - c.g);
    let dye = vec3f(0.043, -0.208, -0.146) * madder * dyed(c) * mix(0.18, 1.0, upright);
    // Lifted like a dark alley, the ink of the map is as pale as its parchment.
    let lift = mix(0.441 + 0.559 * y, 1.0, 0.75 * page(s));
    return (y + (c - y) * saturation) / lift + dye;
}

fn daylight(c: vec3f) -> f32 {
    return smoothstep(0.023, 0.195, value(c));
}

fn sky_light(c: vec3f) -> f32 {
    return smoothstep(0.36, 0.65, value(c));
}

fn limed_air(c: vec3f, wash: f32) -> vec3f {
    return c * vec3f(0.96, 0.98, 1.0) + sky_light(c) * (vec3f(0.070, 0.057, 0.055) + 0.053 * wash);
}

@fragment
fn limewash(frag: FullscreenVertexOutput) -> @location(0) vec4f {
    let s = surface(frag);
    let c = s.colour;
    let light = daylight(c);
    let wash = textureSample(sheet, repeat_sampler, s.tile * 0.103).b - 0.5;
    let strokes = vec2f(s.tile.x + s.tile.y * 0.14, s.tile.y - s.tile.x * 0.065);
    let brush = textureSample(sheet, repeat_sampler, strokes * vec2f(0.039, 0.32) + wash * 0.014).b - 0.5;
    let dry = textureSample(sheet, repeat_sampler, strokes * vec2f(0.30, 1.76)).b - 0.5;

    let lime = pigment(s, 1.075);
    let sun = smoothstep(0.30, 0.80, value(lime));
    let earth = mix(vec3f(1.008, 0.885, 1.045), vec3f(1.047, 0.963, 0.887), sun);
    let chalk = mix(vec3f(0.046, 0.022, 0.051), vec3f(0.051, 0.033, 0.026), sun);
    var col = lime * earth + chalk * light + vec3f(0.017, 0.009, 0.016);
    col += light * (vec3f(0.115, 0.098, 0.079) * (wash + brush) + 0.102 * dry);
    col = mix(col, vec3f(0.23, 0.142, 0.156) * light, 0.21 * s.contour);
    if s.sky {
        col = limed_air(c, wash);
    } else if s.clear < 1.0 {
        col = mix(limed_air(c, 0.0), col, s.clear);
    }
    return paint(col, s.alpha);
}

// A close-up of a face, a hand or a narrow prop already has a silhouette
// small enough to form a single piece of glass. Test the surrounding surface
// in a 17 cm radius to avoid cutting extra lead lines across these pieces.
const RING = array<vec2f, 8>(
    vec2f(1, 0), vec2f(0.707, 0.707), vec2f(0, 1), vec2f(-0.707, 0.707),
    vec2f(-1, 0), vec2f(-0.707, -0.707), vec2f(0, -1), vec2f(0.707, -0.707)
);

fn pane_coverage(px: vec2i, s: Surface) -> f32 {
    if s.sky || s.metres >= 10.0 {
        return 1.0;
    }
    let size = textureDimensions(scene);
    let depth = textureLoad(depths, px, 0);
    let forward = view.clip_from_view[3].z / depth;
    let radius = 0.17 * 0.5 * f32(size.y) * view.clip_from_view[1].y / forward;
    var same = 0.0;
    for (var i = 0; i < 8; i++) {
        let q = clamp(px + vec2i(round(RING[i] * radius)), vec2i(0), vec2i(size) - 1);
        let z = textureLoad(depths, q, 0);
        let n = 2.0 * textureLoad(normals, q, 0).xyz - 1.0;
        let gap = forward * abs(z - depth) / depth;
        same += smoothstep(0.59, 0.965, dot(n, s.normal)) * (1.0 - smoothstep(0.19, 0.56, gap));
    }
    return mix(smoothstep(1.75, 5.85, same), 1.0, smoothstep(5.5, 10.0, s.metres));
}

fn glass_air(c: vec3f, height: f32, wet: f32, wash: f32) -> vec3f {
    let sun = sky_light(c);
    let y_sky = value(c);
    let air = vec3f(y_sky) + (c - y_sky) * 1.1 + vec3f(0.018, 0.021, 0.015) * sun;
    let horizon = 1.0 - smoothstep(0.02, 0.56, height + 0.095 * wet);
    let tint = mix(vec3f(0.907, 0.978, 1.021), vec3f(1.16, 1.055, 0.935), horizon);
    let paper = air * mix(vec3f(1.0), tint, 0.90 * sun)
                + sun * vec3f(0.051, 0.028, -0.011);
    let brush = (wet * 0.085 + wash * 0.054) * (0.25 + 0.75 * sun);
    return paper + brush;
}

@fragment
fn stained_glass(frag: FullscreenVertexOutput) -> @location(0) vec4f {
    return glazed(frag, surface(frag));
}

fn glazed(frag: FullscreenVertexOutput, s: Surface) -> vec4f {
#ifdef DREAM
    // The glare of the sky lies over a small dark thing before it. This takes it away, so that a
    // raven is black far off too.
    let dark = 1.0 - smoothstep(0.09, 0.27, value(s.colour));
    let c = s.colour * (1.0 - 0.58 * dark * smoothstep(2.0, 4.5, s.metres));
    let light = smoothstep(0.085, 0.235, value(c));
#else
    let c = s.colour;
    let light = daylight(c);
#endif
    let st = select(s.tile * vec2f(0.183, 0.208), s.tile, s.sky);
    // Blend to a second, coarser sheet as the small panes approach pixel
    // size. Both are anchored to the masonry throughout the transition.
    let fine = textureSample(sheet, repeat_sampler, st);
    let coarse = textureSample(sheet, repeat_sampler, st * 0.331);
    let cloud = textureSample(sheet, repeat_sampler, st * vec2f(1.23, 1.67) + vec2f(0.12, 0.07)).b;
    // Sample ahead of the depth-dependent branch to keep implicit derivatives
    // valid. Only the sky uses the two washes. No cames or bevels there.
    let wet = textureSample(sheet, repeat_sampler, st * vec2f(0.135, 0.95)).b - 0.5;
    let wash = textureSample(sheet, repeat_sampler, st * vec2f(0.37, 2.6) + wet * 0.027).b - 0.5;
    if s.sky {
        // Invert the stereographic projection to recover the ray's height.
        let dir = s.tile / 2.35;
        let height = saturate((1.0 - dot(dir, dir)) / (1.0 + dot(dir, dir)));
        return paint(glass_air(c, height, wet, wash), s.alpha);
    }

#ifdef DREAM
    // The panes lie still in the town, so they would run over the wings of whoever flies.
    let coverage = pane_coverage(vec2i(frag.position.xy), s) * smoothstep(0.95, 1.35, s.metres);
#else
    let coverage = pane_coverage(vec2i(frag.position.xy), s);
#endif
    let glass = mix(fine, coarse, smoothstep(12.0, 29.0, s.metres));
    let temper = dot(glass.gb - 0.5, vec2f(0.318, 0.583)) + (cloud - 0.5) * 0.318;
#ifdef DREAM
    var glazed = s;
    glazed.colour = c;
    let jewel = pigment(glazed, 1.62);
#else
    let jewel = pigment(s, 1.62);
#endif
    let y = value(jewel);
    let warm = smoothstep(0.35, 0.74, y);
    let neutral = 1.0 - smoothstep(0.060, 0.32, length(jewel - y));
    let stone = mix(vec3f(0.223, 0.205, 0.300), vec3f(1.0, 0.869, 0.615), warm);
    let tint = (0.105 + 0.308 * neutral) * mix(0.16, 1.0, coverage) * light;
    var col = mix(jewel, stone * (0.391 + 0.886 * y), tint);
    col += vec3f(0.040, 0.026, 0.037) * light;
    let glint = glass.a * light * coverage;
    col *= 0.943 + temper * mix(0.13, 1.0, coverage);
    col += vec3f(1.0, 0.795, 0.39) * 0.37 * glint;
    col += vec3f(0.07, 0.15, 0.24) * abs(glass.g - 0.5) * light * coverage;
    let lead = vec3f(0.045, 0.024, 0.053) + vec3f(0.10, 0.08, 0.12) * glint;
    let outline = max(saturate(glass.r * 1.17) * coverage * s.clear, saturate(1.72 * s.contour));
    col = mix(col, lead, 0.98 * outline);
    if s.clear < 1.0 {
        col = mix(glass_air(c, saturate(s.height), 0.0, 0.0), col, s.clear);
    }
    return paint(col, s.alpha);
}

#ifdef DREAM
// The sleeper is a raven over the town. The streets lie in white fog, which ends under the eaves,
// and only one window is lit. See src/dream/look.rs for what the numbers are.
struct Air {
    place: vec4f,
    heights: vec4f,
    time: vec4f,
    glows: array<vec4f, 4>,
    hues: array<vec4f, 4>,
    dust: array<vec4f, 2>,
    thick: array<vec4f, 2>,
}

@group(0) @binding(7) var tops: texture_2d<f32>;
@group(0) @binding(8) var tops_sampler: sampler;
@group(0) @binding(9) var<uniform> air: Air;

const STEPS = 10;
// How far off the sky is, for the fog before it.
const FAR_M = 1400.0;

fn fog_top(at: vec2f) -> f32 {
    let uv = (at - air.place.xy) * air.place.z;
    let top = textureSampleLevel(tops, tops_sampler, uv, 0.0).r * air.heights.y + air.heights.x;
    // It lies in long swells, and they drift.
    let drift = vec2f(0.0021, 0.0009) * air.time.x;
    let swell = textureSampleLevel(sheet, repeat_sampler, at * 0.0083 + drift, 2.0).b - 0.5;
    let wisp = textureSampleLevel(sheet, repeat_sampler, at * 0.031 - drift * 2.3, 2.0).b - 0.5;
    return top + 4.2 * swell + 1.9 * wisp;
}

// How much fog there is over this height, for a top at 0: the integral of 1 / (1 + exp(y)).
fn over(y: f32) -> f32 {
    return -log(1.0 + exp(-clamp(y, -60.0, 60.0)));
}

struct Veil {
    // How much is seen through it, and where the thick of it begins.
    clear: f32,
    at: vec3f,
}

fn through_the_fog(eye: vec3f, ray: vec3f, far: f32) -> Veil {
    let highest = air.place.w;
    var begins = 0.0;
    var ends = far;
    if abs(ray.y) > 1e-4 {
        let crossing = (highest - eye.y) / ray.y;
        if eye.y > highest {
            begins = select(far, max(crossing, 0.0), ray.y < 0.0);
        } else if ray.y > 0.0 {
            ends = min(far, crossing);
        }
    } else if eye.y > highest {
        begins = far;
    }
    if begins >= ends {
        return Veil(1.0, eye + ray * far);
    }
    let softness = air.heights.z;
    var depth = 0.0;
    var at = eye + ray * ends;
    var found = false;
    let step = (ends - begins) / f32(STEPS);
    for (var i = 0; i < STEPS; i++) {
        let from_here = begins + step * f32(i);
        let middle = eye + ray * (from_here + 0.5 * step);
        let top = fog_top(middle.xz);
        let low = (eye.y + ray.y * from_here - top) / softness;
        let high = (eye.y + ray.y * (from_here + step) - top) / softness;
        var some = step / (1.0 + exp(clamp((middle.y - top) / softness, -60.0, 60.0)));
        if abs(high - low) > 0.05 {
            some = step * (over(high) - over(low)) / (high - low);
        }
        let more = depth + air.heights.w * some;
        if !found && more > 0.7 {
            let share = saturate((0.7 - depth) / max(more - depth, 1e-4));
            at = eye + ray * (from_here + share * step);
            found = true;
        }
        depth = more;
    }
    return Veil(exp(-depth), at);
}

// A round cloud that thins out from its middle, pressed flat.
fn through_the_dust(eye: vec3f, ray: vec3f, far: f32, n: i32) -> f32 {
    let cloud = air.dust[n];
    let thick = air.thick[n];
    if thick.x <= 0.0 {
        return 1.0;
    }
    let squash = vec3f(1.0, 1.0 / thick.y, 1.0);
    let to = (cloud.xyz - eye) * squash;
    let way = ray * squash;
    let long = length(way);
    let dir = way / long;
    let nearest = dot(to, dir);
    let off = max(dot(to, to) - nearest * nearest, 0.0);
    let wide = cloud.w;
    let here = tanh(1.2 * (far * long - nearest) / wide) + tanh(1.2 * nearest / wide);
    return exp(-thick.x * exp(-off / (wide * wide)) * 0.886 * wide * max(here, 0.0) / long);
}

// The light that the fog about a flame throws back on the way to what is seen.
fn halo(eye: vec3f, ray: vec3f, far: f32, n: i32) -> vec3f {
    let flame = air.glows[n];
    if flame.w <= 0.0 {
        return vec3f(0.0);
    }
    let to = flame.xyz - eye;
    let nearest = dot(to, ray);
    let off = sqrt(max(dot(to, to) - nearest * nearest, 0.04));
    let light = (atan((far - nearest) / off) + atan(nearest / off)) / off;
    return air.hues[n].rgb * flame.w * light * exp(-off / 16.0) * 0.55;
}

@fragment
fn dream(frag: FullscreenVertexOutput) -> @location(0) vec4f {
    let s = surface(frag);
    var col = sqrt(glazed(frag, s).rgb);
    let eye = view.world_position;
    let ndc = vec3f(uv_to_ndc(frag.uv), 1e-6);
    let ray = normalize(position_ndc_to_world(ndc, view.world_from_clip) - eye);
    let far = select(s.metres, FAR_M, s.sky);
    let day = air.time.z;

    // The air is blue before the sun and rosy gold when it comes.
    let up = saturate(ray.y * 2.2 + 0.12);
    let cold = mix(vec3f(0.40, 0.46, 0.64), vec3f(0.20, 0.24, 0.47), up);
    let warm = mix(vec3f(0.99, 0.83, 0.70), vec3f(0.62, 0.71, 0.88), up);
    let haze = mix(cold, warm, day);
    if s.sky {
        // No line between the land and the sky.
        col = mix(col, haze, 0.30 + 0.66 * exp(-4.6 * max(ray.y, 0.0)));
    } else {
        let thin = 1.0 - exp(-pow(far / 620.0, 1.6));
        col = mix(col, haze, 0.82 * thin);
    }

    let veil = through_the_fog(eye, ray, far);
    if veil.clear < 0.995 {
        // Milk glass, in large panes that lie still on the fog, with thin lead between them.
        let pane = textureSampleLevel(sheet, repeat_sampler, veil.at.xz * 0.0125, 1.0);
        let grain = textureSampleLevel(sheet, repeat_sampler, veil.at.xz * 0.021 + 0.3, 2.0).b - 0.5;
        let near = 1.0 - smoothstep(40.0, 420.0, distance(veil.at, eye));
        var milk = mix(vec3f(0.60, 0.67, 0.82), vec3f(1.00, 0.945, 0.885), day);
        milk *= 0.965 + 0.15 * grain + 0.13 * (pane.g - 0.5);
        milk += vec3f(0.05, 0.01, -0.03) * (pane.b - 0.5);
        milk = mix(milk, milk * vec3f(0.74, 0.77, 0.86), 0.55 * pane.r * near);
        milk = mix(milk, haze, 0.96 * smoothstep(160.0, 1100.0, distance(veil.at, eye)));
        col = mix(milk, col, veil.clear);
    }
    let clear = through_the_dust(eye, ray, far, 0) * through_the_dust(eye, ray, far, 1);
    col = mix(mix(vec3f(0.40, 0.37, 0.38), vec3f(0.86, 0.77, 0.66), day), col, clear);

    var light = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
        light += halo(eye, ray, far, i);
    }
    col += light * (1.0 - 0.45 * day);
    return paint(col, s.alpha);
}
#endif
