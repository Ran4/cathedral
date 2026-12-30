# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "wgpu==0.33.0"]
# ///
"""Draw a street of the city with the shaders of the game, to hold beside the lore.

    LP_NUM_THREADS=2 uv run --script scripts/gator/look.py DIRECTORY --tex DIRECTORY [--old] [--wet 0.8] VIEW ...

The two shaders are read from assets/shaders, so what is wrong in them shows here before the
game is built. What Bevy does round them is a short stand-in below: the sun, its shadow, the
light of the sky and the shade, the fog and the curve of the film, with the numbers of
src/weather/render.rs. `--old` draws the city as it was before. `--tex` is where paint.py and
mask.py wrote their PNG and NPY pictures. It needs no window and no graphics card.
"""
import argparse
import sys
from math import atan2, cos, degrees, pi, radians, sin, tan
from pathlib import Path

import numpy as np
import wgpu
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SHADERS = ROOT / "assets/shaders"
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from terraces import Terraces  # noqa: E402
from town import Town  # noqa: E402

# Eye in the plan, yaw and pitch in degrees, and how high the eye is if not a man's.
VIEWS = {
    "T08": ((26, 239.3), (-70.24, 2)), "T14": ((-213.5, 215), (0, 3)), "T09": ((-251, 32), (-112.4, 1)),
    "wick": ((17, 273), (59.2, 1)), "maren": ((-178, -221), (45.7, 2)), "over": ((-20, 330), (0, -22), 40),
    "down": ((26, 239.3), (-70.24, -32)),
}


def towards(eye, there, pitch):
    return eye, (degrees(atan2(eye[0] - there[0], eye[1] - there[1])), pitch)


VIEWS |= {
    # Open ground beside a street (plots.tsv): a trodden yard, and beds behind a ruin.
    "plotyard": towards((186.5, 296.5), (198.5, 286.5), -14), "plotbeds": (*towards((176.0, 291.0), (164.0, 308.0), -30), 11),
    # The Cut as the_cut_001.png has it, and streets that the wagons take.
    "cutlore": ((-215.5, -166), (180, 7)), "doors": towards((-207.0, -131.5), (-203.0, -137.6), -20),
    "gate": towards((-207.6, -135.6), (-202.0, -137.9), -17),
    "slip": towards((-256.6, -190.6), (-285.0, -208.5), -13), "slipturn": towards((-292.5, -209.5), (-298.5, -234.0), -13),
    # The great stair: its upper part from below and from above, and where that begins.
    "gradine": ((0.12, 187.6), (0, 3)), "gradinedown": ((2, 173), (180, -10)), "gradinefoot": ((0.12, 178.7), (0, 3)),
    # The stone of the houses, a step from a wall and along it.
    "stonenear": ((207.88, 24.12), (0, 2)), "stonecourt": ((207.88, 24.12), (64.3, 0)),
    # Where a street ends over the ground beside it: along that line, and from the other side of it.
    "fold": ((52.6, 146.0), (-21.3, -14)), "foldback": ((49.5, 137.0), (165.0, -14)), "foldway": ((77.8, 87.0), (-35.5, -12)), "foldout": ((305.0, 56.6), (74, -10)),
    "crookgate": towards((156.6, 21.5), (166.0, 24.6), -14), "crookstall": towards((150.5, 19.0), (152.2, 14.2), -20),
    "greatgate": towards((-207.6, 134.0), (-202.5, 127.0), -14), "cutlane": towards((-221.6, 171.5), (-223.9, 163.0), -12),
    # The darkest ground of the city: the lane at Ilvane Chapel, and the Cut below Tally Bridge.
    "lane": ((148.66, -68.853), (152.18, 4.57)), "bridge": ((-213.5, 71), (0, 2)),
    # A stair of Crookneck from its foot, and the tops of three walls: over Cinder Row,
    # a low one at the Wickmarket and one on the Tallage.
    "stair": ((104.68, -8.21), (24.7, 14.1)), "coping": ((-60.41, 177.26), (127.1, -18)), "low": ((37.11, 233.45), (129.1, -25)),
    "tallage": ((-234.82, 22.63), (-27.0, -14)),
    "cut": towards((-216.6, 262), (-214.5, 200), 6), "cinder": towards((-60, 193), (-87.5, 168), 5),
    "cinder2": towards((-88.6, 160), (-94.5, 115.5), 5), "needle": towards((-100, 178), (-113.4, 161), 4),
    "crook": towards((170, 30.3), (100, -14), 4), "bell": towards((-150, -150), (-98, -143.5), 4),
    "weigh": towards((-132, 85), (-121.8, 45), 4), "yard": towards((-141.0, -331.0), (-120, -300), 2),
    "foot": towards((-141.0, -331.0), (-138.0, -326.5), -24),
    # The ways of the wagons: by the Draper's Reach, inside both gates, to the Tallage and before the church.
    "reach": towards((139.0, 193.0), (179.0, 166.5), -8), "stonegate": towards((308.0, 95.0), (271.25, 97.75), -8),
    "woolgate": towards((-24.3, 336.0), (-24.25, 307.0), -8), "totallage": towards((-119.0, 95.5), (-153.5, 98.0), -8),
    "forecourt": towards((52.0, 102.0), (-2.0, 125.0), -10),
    # The Stone Gate: from the street, from the road outside, and the ground under it.
    "lime": towards((318.5, 96.5), (346.5, 94.5), -9), "limeout": towards((376.0, 97.0), (346.5, 94.5), -7), "limenear": towards((337.0, 92.0), (343.0, 95.5), -24),
    "limeaway": towards((338.5, 98.5), (331.4, 113.0), -16),
    # Where two pieces of a street meet: across it from a house on River Cartway, and beside it.
    "pieces": ((-284.5, -92.0), (212, -8)), "piecesnear": towards((-281.2, -91.0), (-280.35, -87.6), -26),
}

PRELUDE = """
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
    @location(6) @interpolate(flat) instance_index: u32,
}
// Every mesh is of the first kind in its own material.
struct OneMesh { tag: u32, material_and_lightmap_bind_group_slot: u32, }
var<private> mesh: array<OneMesh, 1>;
struct FragmentOutput { @location(0) color: vec4<f32>, }
struct StandardMaterial { base_color: vec4<f32>, emissive: vec4<f32>, reflectance: vec3<f32>, perceptual_roughness: f32, }
struct PbrInput {
    material: StandardMaterial, diffuse_occlusion: vec3<f32>, specular_occlusion: f32,
    world_position: vec4<f32>, world_normal: vec3<f32>, N: vec3<f32>, V: vec3<f32>,
}
struct View { clip: mat4x4<f32>, light: mat4x4<f32>, eye: vec4<f32>, sun: vec4<f32>, sun_colour: vec4<f32>, shade: vec4<f32>, sky: vec4<f32>, fog: vec4<f32>, }
struct Base { base_color: vec4<f32>, rough: vec4<f32>, }
struct Lights { ambient_color: vec4<f32>, }
// The colour of the shade by day, which Artist changes for the night.
const lights = Lights(vec4<f32>(1.121, 0.986, 0.762, 1.0));
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var shadows: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(1) @binding(0) var<uniform> base: Base;
@group(1) @binding(1) var base_texture: texture_2d<f32>;
@group(1) @binding(2) var base_sampler: sampler;

@vertex
fn vertex(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) uv_b: vec2<f32>, @location(4) c: vec4<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = view.clip * vec4(p, 1.0);
    out.world_position = vec4(p, 1.0);
    out.world_normal = n;
    out.uv = uv;
    out.uv_b = uv_b;
    out.color = c;
    return out;
}
@vertex
fn shadow_vertex(@location(0) p: vec3<f32>) -> @builtin(position) vec4<f32> { return view.light * vec4(p, 1.0); }

fn pbr_input_from_standard_material(in: VertexOutput, is_front: bool) -> PbrInput {
    var out: PbrInput;
    out.world_position = in.world_position;
    out.world_normal = normalize(in.world_normal);
    out.N = out.world_normal;
    out.V = normalize(view.eye.xyz - in.world_position.xyz);
    out.material.base_color = in.color * base.base_color;
    if base.rough.z > 0.5 { out.material.base_color *= textureSample(base_texture, base_sampler, in.uv * max(base.rough.w, 1.0)); }
    out.material.perceptual_roughness = base.rough.x;
    out.material.reflectance = vec3(base.rough.y);
    out.diffuse_occlusion = vec3(1.0);
    out.specular_occlusion = 1.0;
    return out;
}

// As in pbr_lighting.wgsl.
fn F_AB(rough: f32, nv: f32) -> vec2<f32> {
    let r = rough * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    return max(vec2(-1.04, 1.04) * a + r.zw, vec2(0.00005));
}
// 1 by night, when Artist has the light of the shade as the game has it, and counts what is mirrored of
// it as Bevy does. The day is set by a picture from the game.
const AS_BEVY = 0.0;

fn sunlit(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let q = view.light * vec4(p + n * 0.05, 1.0);
    var sum = 0.0;
    for (var i = -1; i < 2; i++) { for (var j = -1; j < 2; j++) {
        let at = vec2(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5) + vec2(f32(i), f32(j)) / 4096.0;
        sum += textureSampleCompareLevel(shadows, shadow_sampler, at, q.z - 0.0006);
    } }
    return sum / 9.0;
}

fn skylight(way: vec3<f32>) -> vec3<f32> {
    // Pale at the horizon and blue above. Below it lies the street.
    let up = way.y;
    let high = mix(vec3(0.62, 0.72, 0.84), vec3(0.20, 0.36, 0.66), sqrt(clamp(up, 0.0, 1.0)));
    return view.sky.x * mix(vec3(0.16, 0.13, 0.10), high, smoothstep(-0.12, 0.06, up));
}

fn apply_pbr_lighting(i: PbrInput) -> vec4<f32> {
    let colour = i.material.base_color.rgb;
    let rough = max(i.material.perceptual_roughness * i.material.perceptual_roughness, 0.002);
    let f0 = 0.16 * i.material.reflectance * i.material.reflectance;
    let nv = max(dot(i.N, i.V), 1e-4);
    let l = view.sun.xyz;
    let nl = max(dot(i.N, l), 0.0) * step(0.0, dot(i.world_normal, l) + 0.02);
    let h = normalize(l + i.V);
    let nh = max(dot(i.N, h), 0.0);
    let d = (nh * nh) * (rough * rough - 1.0) + 1.0;
    let ggx = rough * rough / (PI * d * d);
    let vis = 0.5 / (mix(2.0 * nl * nv, nl + nv, rough) + 1e-4);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - max(dot(i.V, h), 0.0), 5.0) * max(max(f0.x, f0.y), f0.z) * 25.0;
    let sun = view.sun_colour.rgb * sunlit(i.world_position.xyz, i.world_normal) * nl;
    var out = sun * (colour / PI + ggx * vis * min(fresnel, vec3(1.0)));
    let round = 0.5 * (skylight(i.N) + skylight(normalize(i.N + vec3(0.0, 0.7, 0.0)))) * 0.85;
    out += colour * i.diffuse_occlusion * (round + view.shade.rgb);
    // Bevy's own fit of what a rough surface mirrors of its surroundings.
    let c = i.material.perceptual_roughness * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    let a = min(c.x * c.x, exp2(-9.28 * nv)) * c.x + c.y;
    let ab = vec2(-1.04, 1.04) * a + c.zw;
    let mirror = reflect(-i.V, i.N);
    out += (f0 * ab.x + ab.y * clamp(50.0 * f0.y, 0.0, 1.0)) 
        * (i.specular_occlusion * skylight(mix(mirror, i.N, rough)) + (1.0 - AS_BEVY) * i.diffuse_occlusion * view.shade.rgb);
    out += AS_BEVY * (f0 * ab.x + ab.y) * clamp(49.5 * f0.y, 0.0, 1.0) * i.diffuse_occlusion * view.shade.rgb / 0.4524;
    // Bevy counts 0.45 of the light of the shade for a rough surface, and that is in `view.shade` here.
    out += i.material.emissive.rgb * view.shade.g / (0.45 * lights.ambient_color.g);
    return vec4(out, 1.0);
}
const PI = 3.14159265;
fn film(c: vec3<f32>) -> vec3<f32> {
    // tonemapping_shared.wgsl: ACESFitted
    let a = mat3x3<f32>(vec3(0.59719, 0.35458, 0.04823), vec3(0.07600, 0.90834, 0.01566), vec3(0.02840, 0.13383, 0.83777));
    let b = mat3x3<f32>(vec3(1.60475, -0.53108, -0.07367), vec3(-0.10208, 1.10813, -0.00605), vec3(-0.00327, -0.07276, 1.07602));
    var v = c * a;
    v = (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081);
    return clamp(v * b, vec3(0.0), vec3(1.0));
}
fn main_pass_post_lighting_processing(i: PbrInput, c: vec4<f32>) -> vec4<f32> {
    let far = distance(i.world_position.xyz, view.eye.xyz) * view.fog.w;
    return vec4(film(mix(view.fog.rgb, c.rgb, exp(-far * far))), 1.0);
}
@fragment
fn sky_fragment(@location(0) at: vec2<f32>) -> @location(0) vec4<f32> {
    let p = view.clip * vec4(0.0); // keeps the group in use
    let way = normalize(view.sky.yzw + vec3(at, 0.0) * 0.0 + p.xyz);
    return vec4(film(skylight(way)), 1.0);
}
@fragment
fn plain(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let i = pbr_input_from_standard_material(in, is_front);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(i, apply_pbr_lighting(i));
    return out;
}
"""


def preprocess(text):
    """What Bevy's own preprocessor makes of a shader when nothing is a prepass."""
    known, keep, out = {"VERTEX_UVS_B", "VERTEX_COLORS", "VERTEX_UVS_A"}, [], []
    while (at := text.find("#import")) >= 0:
        end = text.find("\n", at)
        if "{" in text[at:end]:
            deep, end = 1, text.index("{", at) + 1
            while deep:
                deep += {"{": 1, "}": -1}.get(text[end], 0)
                end += 1
        text = text[:at] + text[end:]
    for line in text.splitlines():
        word = line.split()
        if word[:1] == ["#ifdef"]:
            keep.append(word[1] in known)
        elif word[:1] == ["#else"]:
            keep[-1] = not keep[-1]
        elif word[:1] == ["#endif"]:
            keep.pop()
        elif all(keep):
            out.append(line)
    return "\n".join(out).replace("#{MATERIAL_BIND_GROUP}", "1")


def linear(c):
    return [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c]


def solar(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    v = np.array([-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat)])
    return v / np.linalg.norm(v)


def look_to(eye, way, up=(0, 1, 0)):
    z = -way / np.linalg.norm(way)
    x = np.cross(up, z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    m = np.eye(4)
    m[0, :3], m[1, :3], m[2, :3] = x, y, z
    m[:3, 3] = -m[:3, :3] @ eye
    return m


class Artist:
    def __init__(self, tex, new, wet, hour, muck, night=False, city="terraces"):
        # How far the sheets of the town lie from each other goes by the city, as `streets` in town.py has it.
        self.night, self.land = night, city == "terraces"
        self.device = wgpu.gpu.request_adapter_sync(power_preference="low-power", force_fallback_adapter=True).request_device_sync(
            required_features=["float32-filterable"] if False else [], required_limits={})
        self.tex, self.new, self.wet, self.hour, self.muck, self.coarse = tex, new, wet, hour, muck, False
        d = self.device
        # Not aslant, as the game does: for stone that lies askew the processor would read a whole
        # square of the picture for every pixel, and a drawing took half an hour.
        self.repeat = d.create_sampler(address_mode_u="repeat", address_mode_v="repeat", mag_filter="linear", min_filter="linear", mipmap_filter="linear")
        self.clamp = d.create_sampler(mag_filter="linear", min_filter="linear", mipmap_filter="linear")
        self.compare = d.create_sampler(compare="less-equal", mag_filter="linear", min_filter="linear")
        prelude = PRELUDE.replace("1.121, 0.986, 0.762", "0.62, 1.02, 1.87").replace("AS_BEVY = 0.0", "AS_BEVY = 1.0") if night else PRELUDE
        self.plain = d.create_shader_module(code=prelude)
        self.pictures = {}
        if new:
            shader = lambda name: d.create_shader_module(code=prelude + preprocess((SHADERS / name).read_text()))
            self.ground, self.walls = shader("street_ground.wgsl"), shader("walls.wgsl")
            self.stone = self.texture([Image.open(tex / f"street_stone_{k}.png") for k in range(3)], True)
            self.relief = self.texture([Image.open(tex / f"street_relief_{k}.png") for k in range(3)], False)
            self.weather = self.texture([Image.open(tex / "wall_weather_0.png")], False)
            self.streets = self.texture(list(np.load(tex / f"streets_{city}.npy")), False)
        self.shadow = d.create_texture(size=(4096, 4096), format="depth32float", usage="RENDER_ATTACHMENT|TEXTURE_BINDING")
        self.frame = d.create_buffer(size=16 * 14, usage="UNIFORM|COPY_DST")

    def texture(self, layers, colour):
        from paint import halves, raw
        levels = []
        for layer in layers:
            light = np.asarray(layer if isinstance(layer, np.ndarray) else layer.convert("RGBA"), np.float32) / 255
            if colour:
                light = np.dstack([light[..., :3] ** 2.2, light[..., 3:]])
            levels.append([raw(v, colour) for v in halves(light)])
        h, w = levels[0][0].shape[:2]
        t = self.device.create_texture(size=(w, h, len(layers)), format="rgba8unorm-srgb" if colour else "rgba8unorm",
                                       usage="TEXTURE_BINDING|COPY_DST", mip_level_count=len(levels[0]))
        for k, sizes in enumerate(levels):
            for m, v in enumerate(sizes):
                v = np.ascontiguousarray(v)
                self.device.queue.write_texture({"texture": t, "mip_level": m, "origin": (0, 0, k)}, v,
                                                {"bytes_per_row": v.shape[1] * 4, "rows_per_image": v.shape[0]}, (v.shape[1], v.shape[0], 1))
        return t.create_view(dimension="2d-array") if len(layers) > 1 else t.create_view()

    def picture(self, name):
        if name not in self.pictures:
            path = self.tex / f"{name}_0.png" if name == "wall_stone" else ROOT / f"assets/textures/ombreval_{name}.png"
            self.pictures[name] = self.texture([Image.open(path)], True)
        return self.pictures[name]

    def uniform(self, *rows):
        return self.device.create_buffer_with_data(data=np.array(rows, np.float32).tobytes(), usage="UNIFORM")

    def surface(self, name):
        """The shader module, its entry and the bindings of a batch."""
        wet = lambda c, k: [v * (1 - k * self.wet) for v in c]
        old = dict(soil=("yard_ground", (0.73, 0.705, 0.635), 0.97), yard=("yard_ground", (0.73, 0.683, 0.59), 0.97), cobbles=("cobbles", (0.84, 0.815, 0.77), 0.9),
                   paving=("paving", (0.78, 0.75, 0.69), 0.86), cut=("dry_cut", (0.72, 0.68, 0.59), 0.98), margin=("paving", (0.60, 0.57, 0.50), 0.95),
                   plaster=("plaster", (0.86, 0.81, 0.70), 0.9), fieldstone=("fieldstone", (0.72, 0.69, 0.65), 0.91), limestone=("limestone", (0.90, 0.87, 0.80), 0.82),
                   terracotta=("terracotta", (0.78, 0.70, 0.62), 0.88), slate=("slate", (0.72, 0.75, 0.78), 0.8), sills=("timber", (0.72, 0.65, 0.56), 0.88),
                   framing=(None, (0.075, 0.045, 0.028), 0.86), doors=(None, (0.075, 0.045, 0.028), 0.86), glass=(None, (0.08, 0.10, 0.115), 0.28))
        old |= dict(coping=old["paving"], stairs=old["paving"], church=old["limestone"], terrace=old["fieldstone"], rail=old["sills"])
        picture, tint, rough = old.get(name, old["limestone"])
        if self.new and name == "framing":
            picture, tint, rough = old["sills"]
        reflect = 0.1 if name in ("terracotta", "slate") else 0.35 if name == "glass" else 0.28
        kinds = dict(soil=0, yard=0, cobbles=1, paving=2, margin=2, cut=3, coping=5, stairs=5)
        if self.new and name in kinds:
            tone = dict(margin=(0.926, 0.925, 0.918), cut=(0.762, 0.749, 0.723), stairs=(0.973, 0.949, 0.915)).get(name, (1, 1, 1))
            dirt = self.muck * dict(paving=1.15, margin=1.35, stairs=0).get(name, 1)
            # GROUND and PAVING in src/weather/materials.rs, and half as much in the dark.
            tint = wet(tone, (0.24 if name in ("paving", "margin", "coping", "stairs") else 0.31) * (0.5 if self.night else 1))
            kept = linear(tint)[1] / linear(tone)[1]
            dry = dict(cobbles=0.9, paving=0.86, coping=0.86, stairs=0.86, margin=0.95, cut=0.98).get(name, 0.97)
            rough, reflect = dry + ((0.28 if name in ("paving", "margin", "coping", "stairs") else 0.34) - dry) * self.wet, 0.28 + ((0.07 if self.night else 0.14) - 0.28) * self.wet
            kind = (*linear(tint), rough), (kinds[name], self.wet, 0.1 if self.night else 0.2, dirt), (reflect, 0, dict(soil=0.024 + (0.06 if self.land else 0.035), yard=0.022 if self.land else 0.012, paving=0.022 if self.land else 0.012).get(name, 0), kept)
            own = [{"binding": 100, "resource": {"buffer": self.uniform((-408, -504, 1 / 800, 1 / 896), *kind, *[(0, 0, 0, 0)] * 30)}},
                   {"binding": 101, "resource": self.streets}, {"binding": 102, "resource": self.clamp}, {"binding": 103, "resource": self.stone},
                   {"binding": 104, "resource": self.repeat}, {"binding": 105, "resource": self.relief}, {"binding": 106, "resource": self.repeat}]
            return self.ground, "fragment", (1, 1, 1, 1), (rough, reflect, 0, 0), None, own
        if name == "lane":
            picture, tint, rough = old["cut"]
            tint, rough = wet(tint, 0.31 * (0.5 if self.night else 1)), rough + (0.34 - rough) * self.wet
        if name == "kerb":
            picture, tint, rough = old["limestone"]
            if self.new:
                tint = [v * f for v, f in zip(tint, (0.70, 0.69, 0.67))]
        if self.new and name in ("plaster", "fieldstone", "terrace", "limestone", "kerb", "terracotta", "slate", "rail"):
            keeps = 0.66 if name in ("fieldstone", "terrace", "limestone", "kerb") else 1.0
            own = [{"binding": 100, "resource": {"buffer": self.uniform((name == "plaster", name in ("terracotta", "slate"), self.wet, keeps))}}, {"binding": 101, "resource": self.weather}, {"binding": 102, "resource": self.repeat}]
            # RUBBLE and RUBBLE_TIMES in src/city/gator.rs.
            times = 0
            if name == "fieldstone" and not self.coarse:
                picture, times = "wall_stone", 1.5
            return self.walls, "fragment", (*linear(tint), 1), (rough, reflect, 1, times), picture, own
        return self.plain, "plain", (*linear(tint), 1), (rough, reflect, 1 if picture else 0, 0), picture, []

    def draw(self, town, eye, yaw, pitch, size, path, fov=70):
        d, (w, h) = self.device, size
        a, b = radians(yaw), radians(pitch)
        way = np.array([-sin(a) * cos(b), sin(b), -cos(a) * cos(b)])
        near, f = 0.05, 1 / tan(radians(fov) / 2)
        see = look_to(np.array(eye), way)
        project = np.zeros((4, 4))
        project[0, 0], project[1, 1], project[2, 3], project[3, 2] = f * h / w, f, near, -1
        sun = solar(self.hour)
        middle = np.array(eye) + way * [60, 0, 60]
        reach = 95.0
        cast = look_to(middle + sun * 200, -sun)
        ortho = np.diag([1 / reach, 1 / reach, -1 / 400, 1.0])
        low = max(0.0, sun[1]) ** 0.35
        view = np.concatenate([
            (project @ see).T.ravel(), (ortho @ cast).T.ravel(), [*eye, 1], [*sun, 0],
            # Lux of the sun through the air, as the camera takes them in.
            [(0.02 if self.night else 12.9 * low) * v for v in (1.0, 0.945, 0.86)] + [0],
            # NIGHT_SHADE in src/weather/render.rs in the camera, and what a rough surface gives back of it.
            [0.58 * 0.4524 * v for v in (0.62, 1.02, 1.87)] + [0] if self.night else [0.66 * v for v in (1.121, 0.986, 0.762)] + [0],
            # Both as light as the lane at Ilvane Chapel is in the game at four o'clock.
            [0.004 if self.night else 0.34, 0, 0, 0],
            [*linear((0.23, 0.29, 0.38) if self.night else (0.67, 0.75, 0.79)), 1.731 / 420]]).astype(np.float32)
        d.queue.write_buffer(self.frame, 0, view.tobytes())
        layout = [{"array_stride": 56, "attributes": [{"format": f"float32x{n}", "offset": o * 4, "shader_location": k}
                                                       for k, (n, o) in enumerate(((3, 0), (3, 3), (2, 6), (2, 8), (4, 10)))]}]
        shadow_layout = [{"array_stride": 56, "attributes": [{"format": "float32x3", "offset": 0, "shader_location": 0}]}]
        batches = [(name, mesh.array()) for name, mesh in town.m.items()]
        batches = [(name, rows) for name, rows in batches if len(rows)]
        batches = [(name, d.create_buffer_with_data(data=v.tobytes(), usage="VERTEX"), len(v)) for name, v in batches]
        scale = 2
        colour = d.create_texture(size=(w * scale, h * scale), format="rgba16float", usage="RENDER_ATTACHMENT|COPY_SRC")
        depth = d.create_texture(size=(w * scale, h * scale), format="depth32float", usage="RENDER_ATTACHMENT")
        code = d.create_command_encoder()
        cast_line = d.create_render_pipeline(layout="auto", vertex={"module": self.plain, "entry_point": "shadow_vertex", "buffers": shadow_layout},
                                             primitive={"topology": "triangle-list"}, depth_stencil={"format": "depth32float", "depth_write_enabled": True, "depth_compare": "less"})
        go = code.begin_render_pass(color_attachments=[], depth_stencil_attachment={"view": self.shadow.create_view(), "depth_clear_value": 1.0, "depth_load_op": "clear", "depth_store_op": "store"})
        go.set_pipeline(cast_line)
        go.set_bind_group(0, d.create_bind_group(layout=cast_line.get_bind_group_layout(0), entries=[{"binding": 0, "resource": {"buffer": self.frame}}]))
        for name, buffer, count in batches:
            if name not in ("soil", "glass"):
                go.set_vertex_buffer(0, buffer)
                go.draw(count)
        go.end()
        go = code.begin_render_pass(color_attachments=[{"view": colour.create_view(), "clear_value": (0.01, 0.014, 0.022, 1) if self.night else (0.40, 0.56, 0.72, 1), "load_op": "clear", "store_op": "store"}],
                                    depth_stencil_attachment={"view": depth.create_view(), "depth_clear_value": 0.0, "depth_load_op": "clear", "depth_store_op": "discard"})
        for name, buffer, count in batches:
            module, entry, tint, rough, picture, own = self.surface(name)
            line = d.create_render_pipeline(layout="auto", vertex={"module": module, "entry_point": "vertex", "buffers": layout},
                                            primitive={"topology": "triangle-list"}, depth_stencil={"format": "depth32float", "depth_write_enabled": True, "depth_compare": "greater"},
                                            fragment={"module": module, "entry_point": entry, "targets": [{"format": "rgba16float"}]})
            go.set_pipeline(line)
            go.set_bind_group(0, d.create_bind_group(layout=line.get_bind_group_layout(0), entries=[
                {"binding": 0, "resource": {"buffer": self.frame}}, {"binding": 1, "resource": self.shadow.create_view()}, {"binding": 2, "resource": self.compare}]))
            go.set_bind_group(1, d.create_bind_group(layout=line.get_bind_group_layout(1), entries=[
                {"binding": 0, "resource": {"buffer": self.uniform(tint, rough)}}, {"binding": 1, "resource": self.picture(picture or "plaster")}, {"binding": 2, "resource": self.repeat}, *own]))
            go.set_vertex_buffer(0, buffer)
            go.draw(count)
        go.end()
        d.queue.submit([code.finish()])
        raw = d.queue.read_texture({"texture": colour}, {"bytes_per_row": w * scale * 8}, (w * scale, h * scale, 1))
        image = np.frombuffer(raw, np.float16).reshape(h * scale, w * scale, 4)[..., :3].astype(np.float32)
        image = image.reshape(h, scale, w, scale, 3).mean((1, 3))
        image = np.where(image <= 0.0031308, image * 12.92, 1.055 * np.maximum(image, 1e-6) ** (1 / 2.4) - 0.055)
        Image.fromarray(np.uint8(np.clip(image, 0, 1) * 255 + 0.5)).save(path)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("out", type=Path)
    p.add_argument("views", nargs="+")
    p.add_argument("--tex", type=Path, required=True)
    p.add_argument("--old", action="store_true")
    p.add_argument("--wet", type=float, default=0.0)
    p.add_argument("--hour", type=float, default=12.0)
    p.add_argument("--night", action="store_true", help="in the light that the game has by night, without lamps")
    p.add_argument("--muck", type=float, default=1.0)
    p.add_argument("--size", default="1280x720")
    p.add_argument("--fov", type=float, default=70, help="less brings a place nearer")
    p.add_argument("--far", type=float, default=170, help="how far there are houses")
    p.add_argument("--city", default="terraces", choices=("terraces", "level"))
    p.add_argument("--coarse", action="store_true", help="the houses with the picture of the fieldstone, as with CATHEDRAL_COARSE_STONE")
    p.add_argument("--no-lime", action="store_true", help="the road outside the Stone Gate without its lime, for the shaders of an older version")
    p.add_argument("--shaders", type=Path, default=SHADERS, help="those of another version, to lay beside these")
    a = p.parse_args()
    globals()["SHADERS"] = a.shaders
    a.out.mkdir(parents=True, exist_ok=True)
    land = Terraces(a.tex / "terraces.npz") if a.city == "terraces" else None
    artist = Artist(a.tex, not a.old, a.wet, a.hour, a.muck, a.night, a.city)
    artist.coarse = a.coarse
    for name in a.views:
        (x, z), (yaw, pitch), *high = VIEWS[name]
        town = Town((x, z), a.far, not a.old, land, not a.no_lime)
        street = land.ground(complex(x, z)) if land else 0.0
        path = a.out / f"{name}-{'fore' if a.old else 'efter'}{'-vat' if a.wet else ''}{'-natt' if a.night else ''}{'' if land else '-platt'}.png"
        artist.draw(town, (x, street + (high[0] if high else 1.65), z), yaw, pitch, tuple(map(int, a.size.split("x"))), path, a.fov)
        print(path, {k: len(m.array()) // 3 for k, m in town.m.items()}, flush=True)


if __name__ == "__main__":
    main()
