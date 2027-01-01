"""Draw the loft of the Hungry Ox as the game does, from the light of loft_bake.py.

    blender --background --threads 3 --python scripts/hungry_ox/loft_look.py -- OUT.npz PICTURES view=hour ...
        [--tex DIRECTORY] [--wide 960]

A view is one of VIEWS, and the hour is noon, dusk, night or lamp (night with the lamp of the room). DIRECTORY has
coswald_oak.png and wickmarket_plaster.png. Without it every surface has the even colour of its picture.
"""
import sys
from math import radians
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from loft import DOOR, DOORS, FLOOR, HALL, HOUSE, PAINT, ROOMS, loft_leaf  # noqa: E402
from mesh import curve  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
want = lambda name, other: ARGS[ARGS.index(name) + 1] if name in ARGS else other
TEX, WIDE = want("--tex", ""), int(want("--wide", "960"))
PACK, OUT = np.load(ARGS[0]), Path(ARGS[1])
# Where the eye is, where it looks, and the angle from top to bottom. Over the floor of the loft.
VIEWS = dict(
    passage=((10.0, 1.6 - FLOOR, 1.2), (11.2, 1.5 - FLOOR, 4.2), 62), door=((9.5, 1.6 - FLOOR, 4.2), (12.2, 2.2 - FLOOR, 4.4), 75),
    up=((11.85, 1.7 - FLOOR + 0.195, 3.75), (11.85, 1.2, 9.4), 72), down=((11.85, 1.6, 10.2), (11.85, -2.2, 4.6), 70), hall=((11.85, 1.6, 9.5), (11.9, 1.25, 16.0), 72), back=((11.8, 1.6, 20.2), (11.9, 1.25, 13.0), 70),
    arm=((11.9, 1.6, 19.9), (16.9, 1.2, 20.4), 70), mine=((17.2, 1.6, 21.6), (17.0, 0.95, 27.0), 78), bed=((18.9, 1.6, 23.2), (15.3, 0.85, 26.2), 70), window=((15.9, 1.6, 26.0), (19.6, 1.0, 22.8), 72),
    asleep=((15.35, 0.72, 26.3), (19.55, 1.25, 22.5), 75), chimney=((17.4, 1.5, 23.4), (16.6, 1.1, 27.0), 65), table=((17.3, 1.6, 25.6), (19.4, 0.7, 24.1), 65), above=((17.2, 1.0, 22.0), (16.6, 2.3, 25.6), 80),
    mere=((13.0, 1.6, 11.6), (19.0, 1.0, 11.9), 75), dunn=((13.0, 1.6, 16.8), (19.0, 1.0, 16.6), 75), pell=((10.8, 1.6, 13.0), (9.6, 0.9, 11.6), 80), pell2=((10.5, 1.6, 11.0), (9.6, 0.8, 15.0), 75),
    shut=((12.3, 1.6, 10.9), (11.25, 1.05, 9.85), 72), head=((11.85, 1.25, 8.6), (11.4, 1.15, 11.6), 80), west=((12.1, 1.6, 15.2), (10.6, 1.1, 16.9), 72), south=((12.0, 1.6, 19.9), (13.2, 1.1, 21.2), 76), closet=((12.2, 1.6, 18.6), (11.2, 1.1, 20.0), 72))
SKY = dict(noon=(1.8, 1.7, 1.5), dusk=(0.25, 0.34, 0.52), night=(0.012, 0.016, 0.028), lamp=(0.012, 0.016, 0.028))
PICTURE = dict(oak=(0.152, 0.126, 0.100), lime=(0.410, 0.351, 0.257), plain=(1, 1, 1), glow=(1, 1, 1), flame=(1, 1, 1))
FILES = dict(oak="coswald_oak.png", lime="wickmarket_plaster.png")

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
spot = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)


def shining(name, picture, colour=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    n.clear()
    e, out = n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    l.new(e.outputs[0], out.inputs[0])
    if colour is not None:
        e.inputs[0].default_value = (*colour, 1)
        return m
    v = n.new("ShaderNodeVertexColor")
    v.layer_name = "Col"
    if TEX and picture in FILES:
        t, x = n.new("ShaderNodeTexImage"), n.new("ShaderNodeMix")
        t.image = bpy.data.images.load(str(Path(TEX) / FILES[picture]))
        x.data_type, x.blend_type, x.clamp_result = "RGBA", "MULTIPLY", False
        x.inputs["Factor"].default_value = 1
        l.new(v.outputs[0], x.inputs["A"])
        l.new(t.outputs[0], x.inputs["B"])
        l.new(x.outputs["Result"], e.inputs[0])
    else:
        l.new(v.outputs[0], e.inputs[0])
    return m


def add(name, p, i, m, uv=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata(spot(np.asarray(p, float)).tolist(), [], np.asarray(i, int).tolist())
    if uv is not None:
        me.uv_layers.new().data.foreach_set("uv", (uv[np.asarray(i, int).ravel()] * (1, -1)).ravel())
    me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    return o


meshes = {}
for z in range(5):
    for name in PICTURE:
        if f"{z}_{name}_p" not in PACK:
            continue
        a = {k: PACK[f"{z}_{name}_{k}"] for k in ("p", "uv", "c", "d", "e", "i") if f"{z}_{name}_{k}" in PACK}
        o = add(f"{z} {name}", a["p"], a["i"], shining(f"{z} {name}", name), a["uv"])
        o.data.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
        meshes[z, name] = o, a
for name, them in loft_leaf().items():
    for k, (p, i, colour) in enumerate(them):
        add(f"{name} {k}", p, i, shining(f"{name} {k}", None, np.asarray(colour) * 0.30))
add("outside", [HOUSE.at(*p) for p in ((30, -12, -20), (30, -12, 50), (30, 3.0, 50), (30, 3.0, -20))], [(0, 1, 2, 3)], wall := shining("outside", None, (0.3, 0.27, 0.2)))

scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising, scene.cycles.max_bounces = "CPU", 12, False, 0
scene.render.resolution_x, scene.render.resolution_y = WIDE, WIDE * 9 // 16
scene.render.image_settings.file_format = "OPEN_EXR"
scene.view_settings.view_transform = "Raw"
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
scene.collection.objects.link(eye)
scene.camera = eye
eye.data.clip_start = 0.05
eye.data.sensor_fit = "VERTICAL"
OUT.mkdir(parents=True, exist_ok=True)
for word in ARGS[2:]:
    if "=" not in word:
        continue
    view, hour = word.split("=")
    for (z, name), (o, a) in meshes.items():
        c = a["c"][:, :3].copy()
        if name == "flame" and hour != "lamp":
            c *= 0
        elif name != "flame" and "d" in a:
            c += a["d"] * np.array(SKY[hour]) + (a["e"] if hour == "lamp" else 0)
        if not (TEX and name in FILES):
            c = c * np.array(PICTURE[name])
        o.data.color_attributes["Col"].data.foreach_set("color", np.concatenate([c, np.ones((len(c), 1))], 1).astype(np.float32).ravel())
        o.hide_render = name == "flame" and hour != "lamp"
    world.node_tree.nodes["Background"].inputs[0].default_value = (*(np.array(SKY[hour]) * (0.55, 0.75, 1.1)), 1)
    wall.node_tree.nodes["Emission"].inputs[0].default_value = (*(np.array(SKY[hour]) * (0.33, 0.29, 0.23)), 1)
    at, to, angle = VIEWS[view]
    a, b = (spot(np.array(HOUSE.at(*p))) for p in (at, to))
    eye.location = a
    eye.rotation_euler = Vector(b - a).to_track_quat("-Z", "Y").to_euler()
    eye.data.angle_y = radians(angle)
    path = OUT / f"{view}-{hour}.exr"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    image = bpy.data.images.load(str(path))
    image.colorspace_settings.name = "Non-Color"
    w, h = image.size
    c = np.array(image.pixels[:], np.float32).reshape(h, w, -1)[:, :, :3]
    done = bpy.data.images.new("done", w, h)
    done.colorspace_settings.name = "Non-Color"
    done.pixels.foreach_set(np.concatenate([curve(c.reshape(-1, 3)), np.ones((w * h, 1))], 1).astype(np.float32).ravel())
    done.filepath_raw, done.file_format = str(path.with_suffix(".png")), "PNG"
    done.save()
    path.unlink()
    print("drew", view, hour, flush=True)
