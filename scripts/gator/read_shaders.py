# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "wgpu==0.33.0"]
# ///
"""Read the shaders of the streets, the walls, the flags of Ilvane and the clothes as the driver of a graphics card does, with BINDLESS
and without, with SSAO and without. Draws nothing. A shader that Bevy could not build shows here before the game is built.

    uv run --script scripts/gator/read_shaders.py

Wants a Vulkan driver: `mesa-vulkan-drivers` (lavapipe) does without a graphics card.
"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent)); sys.dont_write_bytecode = True
import look, wgpu
a = wgpu.gpu.request_adapter_sync(force_fallback_adapter=True)
print(a.info.get("device"), sorted(f for f in a.features if "bind" in f or "array" in f or "uniform" in f))
want = [f for f in a.features if "binding-array" in f or "non-uniform" in f or "partially" in f]
d = a.request_device_sync(required_features=want)
def pre(text, bindless, shade=False):
    known, keep, out = {"VERTEX_UVS_B", "VERTEX_COLORS", "VERTEX_UVS_A", "VERTEX_OUTPUT_INSTANCE_INDEX"} | ({"BINDLESS"} if bindless else set()) | ({"SCREEN_SPACE_AMBIENT_OCCLUSION"} if shade else set()), [], []
    while (at := text.find("#import")) >= 0:
        end = text.find("\n", at)
        if "{" in text[at:end]:
            deep, end = 1, text.index("{", at) + 1
            while deep:
                deep += {"{": 1, "}": -1}.get(text[end], 0); end += 1
        text = text[:at] + text[end:]
    for line in text.splitlines():
        w = line.split()
        if w[:1] == ["#ifdef"]: keep.append(w[1] in known)
        elif w[:1] == ["#else"]: keep[-1] = not keep[-1]
        elif w[:1] == ["#endif"]: keep.pop()
        elif all(keep): out.append(line)
    assert not keep
    return "\n".join(out).replace("#{MATERIAL_BIND_GROUP}", "1")
stub = look.PRELUDE.replace("var<private> mesh: array<OneMesh, 1>;", "@group(0) @binding(9) var<storage> mesh: array<OneMesh>;")
assert stub != look.PRELUDE
ao = """
@group(0) @binding(19) var screen_space_ambient_occlusion_texture: texture_2d<f32>;
fn ssao_multibounce(visibility: f32, base_color: vec3<f32>) -> vec3<f32> { return base_color * visibility; }
fn perceptualRoughnessToRoughness(p: f32) -> f32 { return p * p; }
"""
stub += """
@group(1) @binding(11) var bindless_samplers_filtering: binding_array<sampler>;
@group(1) @binding(15) var bindless_textures_2d: binding_array<texture_2d<f32>>;
@group(1) @binding(16) var bindless_textures_2d_array: binding_array<texture_2d_array<f32>>;
"""
tags = """
fn get_tag(i: u32) -> u32 { return mesh[i].tag; }
fn alpha_discard(m: StandardMaterial, c: vec4<f32>) -> vec4<f32> { return c; }
"""
for n in ("street_ground.wgsl", "walls.wgsl", "ilvane_flags.wgsl", "clothes.wgsl"):
    t = (look.ROOT/"assets/shaders"/n).read_text()
    for b, s in ((False, False), (True, False), (False, True), (True, True)):
        try:
            d.create_shader_module(code=(stub if b else look.PRELUDE) + (ao if s else "") + (tags if n == "clothes.wgsl" else "") + pre(t, b, s)); print(n, "BINDLESS" if b else "plain", "with SSAO" if s else "", "read without a fault")
        except Exception as e:
            print(n, b, "WRONG", str(e))
