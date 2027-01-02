"""Draw a room as the game does, from the light of ox_bake.py.

    blender --background --threads 4 --python scripts/hungry_ox/rooms/ox_look.py -- ROOM IN.npz PICTURES view=hour ...
        [--wide 1280] [--person U,V,TURN] [--open] [--plain] [--city terraces]

The hour is noon, dusk, night (when only what always burns gives light) or lamp (night, with what somebody lights in the
evening). A view is one of VIEWS in the file of the room, or one of these, which every room has: door, door2 … from
each way in, as one comes through it, and nw, ne, se, sw from the corners. `all=noon` takes all of them. Also
`U,Y,V,U,Y,V,ANGLE=noon` for an eye, what it looks at, and the angle from top to bottom (the game has 70).
`--open` opens the doors. `--person` puts somebody of 1.72 m there, as a measure. `--plain` leaves the pictures off, to look at the form alone.
"""
import importlib
import sys
from math import cos, pi, radians, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import ox_doors  # noqa: E402
import pictures  # noqa: E402
import plan  # noqa: E402
from shell import HOUSE, Room, place  # noqa: E402

sys.path.insert(0, str(HERE.parent))
from mesh import curve  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
want = lambda name, other: ARGS[ARGS.index(name) + 1] if name in ARGS else other
NAME, PACK, OUT = ARGS[0], np.load(ARGS[1]), Path(ARGS[2])
WIDE, PLAIN = int(want("--wide", "1280")), "--plain" in ARGS
SKY = dict(noon=(1.8, 1.7, 1.5), dusk=(0.25, 0.34, 0.52), night=(0.012, 0.016, 0.028), lamp=(0.012, 0.016, 0.028))
module = importlib.import_module("the_" + NAME)
room = Room(NAME, want("--city", "level"))

# --- Where one can look from ---------------------------------------------------------------------------------------
VIEWS = {}
u0, u1, v0, v1 = room.spec.box
mid = np.array([(u0 + u1) / 2, (v0 + v1) / 2])
ways = [(w, (a + b) / 2, lo) for w in room.w.values() for key, a, b, lo, hi, _ in w.holes if key not in ("window", "hatch")]
for k, (w, x, lo) in enumerate(ways):
    o = w.f.at(x, 0, 0.25) - HOUSE.o
    u, v = o @ HOUSE.x, o @ HOUSE.z
    VIEWS["door" + (str(k + 1) if k else "")] = ((u, 1.6 + lo, v), (mid[0], 1.1, mid[1]), 70)
for name, u, v in (("nw", u0, v0), ("ne", u1, v0), ("se", u1, v1), ("sw", u0, v1)):
    e = np.array([u, v]) + np.sign(mid - (u, v)) * 0.45
    VIEWS[name] = ((e[0], 1.6, e[1]), (2 * mid[0] - u, 0.7, 2 * mid[1] - v), 70)
VIEWS.update(getattr(module, "VIEWS", {}))

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
spot = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)


def image(name):
    c = pictures.picture(name)
    high, wide = c.shape[:2]
    out = bpy.data.images.new(name, wide, high, float_buffer=True)
    out.colorspace_settings.name = "Non-Color"
    out.pixels.foreach_set(np.concatenate([c[::-1], np.ones((high, wide, 1))], 2).astype(np.float32).ravel())
    out.pack()
    return out


def shining(name, picture=None, colour=None, through=False):
    """A surface that shows what colour it has, by the picture that lies on it. A flame is laid on top of what is behind it."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    n.clear()
    e, out = n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    if through:
        t, both = n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeAddShader")
        l.new(t.outputs[0], both.inputs[0])
        l.new(e.outputs[0], both.inputs[1])
        l.new(both.outputs[0], out.inputs[0])
    else:
        l.new(e.outputs[0], out.inputs[0])
    if colour is not None:
        e.inputs[0].default_value = (*colour, 1)
        return m
    v = n.new("ShaderNodeVertexColor")
    v.layer_name = "Col"
    if picture in pictures.FILES and not PLAIN:
        t, x = n.new("ShaderNodeTexImage"), n.new("ShaderNodeMix")
        t.image = image(picture)
        x.data_type, x.blend_type, x.clamp_result = "RGBA", "MULTIPLY", False
        x.inputs["Factor"].default_value = 1
        l.new(v.outputs[0], x.inputs["A"])
        l.new(t.outputs[0], x.inputs["B"])
        l.new(x.outputs["Result"], e.inputs[0])
    else:
        l.new(v.outputs[0], e.inputs[0])
    return m


# What the game draws from both sides (`is_thin` in src/city/hungry_ox/rooms.rs). Of all the rest one sees only the side that the face
# looks to, and a shape that is turned inside out is gone.
# The leaves, cloths and curtains of the dancing floor are in a picture of their own.
BOTH = {"plain", "glow", "flame", "blaze", "linen", "hay", "hide", "dastuff"}


def one_sided(m):
    n, l = m.node_tree.nodes, m.node_tree.links
    out = next(x for x in n if x.type == "OUTPUT_MATERIAL")
    was = out.inputs[0].links[0].from_socket
    g, t, x = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader")
    l.new(g.outputs["Backfacing"], x.inputs[0])
    l.new(was, x.inputs[1])
    l.new(t.outputs[0], x.inputs[2])
    l.new(x.outputs[0], out.inputs[0])
    return m


def add(name, p, i, m, uv=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata(spot(np.asarray(p, float)).tolist(), [], np.asarray(i, int).tolist())
    if uv is not None:
        me.uv_layers.new().data.foreach_set("uv", (uv[np.asarray(i, int).ravel()] * (1, -1)).astype(np.float32).ravel())
    me.materials.append(m)
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    return o


meshes = {}
for key in PACK.files:
    if key.endswith("_p"):
        name = key[:-2]
        a = {k: PACK[f"{name}_{k}"] for k in ("p", "uv", "c", "d", "e", "i") if f"{name}_{k}" in PACK.files}
        o = add(name, a["p"], a["i"], shining(name, name, through=name.strip(" *") in ("flame", "blaze")) if name.strip(" *") in BOTH else one_sided(shining(name, name)), a["uv"])
        o.data.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
        meshes[name] = o, a

# The leaves that are shut, what one sees through a door that stands open, and the world in the windows.
beyond, outside = shining("beyond", None, (0.055, 0.032, 0.014)), shining("outside", None, (0.3, 0.27, 0.2))
for w in room.w.values():
    for key, a, b, lo, hi, what in w.holes:
        box = lambda x0, x1, y0, y1, z: [w.f.at(x0, y0, z), w.f.at(x1, y0, z), w.f.at(x1, y1, z), w.f.at(x0, y1, z)]
        if key == "window":
            add("out", [w.f.at(x, y, -11) for x, y in ((a - 25, -12), (b + 25, -12), (b + 25, 4.2), (a - 25, 4.2))], [(0, 1, 2, 3)], outside)
            bars = [((a + b) / 2 + d * (b - a), 0) for d in (-0.25, 0, 0.25)]
            for x, _ in bars:
                add("bar", box(x - 0.006, x + 0.006, lo, hi, -0.40), [(0, 1, 2, 3)], shining("lead", None, (0.004, 0.004, 0.004)))
        else:
            near, far = box(a - 0.05, b + 0.05, lo - 0.05, hi + 0.05, -0.24), box(a - 2, b + 2, lo - 0.5, hi + 0.5, -2.4)
            add("beyond", near + far, [(4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], beyond)
for key, door, shut, open_ in room.leaves():
    leaf = ox_doors.Leaf(key)
    a = leaf.arrays()
    (u0, v0), (u1, v1) = plan.leaf(key, None if door.leaf[1] == "open" or "--open" in ARGS else 0)
    d = np.array((u1 - u0, v1 - v0)) / np.hypot(u1 - u0, v1 - v0)
    p, foot = a["p"], min(at[1] for at in shut)
    flat = np.array((u0 + u1, v0 + v1)) / 2 + p[:, :1] * d + p[:, 2:] * np.array((-d[1], d[0]))
    there = flat[:, :1] * ox_doors.ALONG + flat[:, 1:] * ox_doors.INTO
    a["p"] = np.stack([there[:, 0], foot + door.high / 2 + p[:, 1], there[:, 1]], 1)
    a["e"] = sum(a["e"].values()) if a["e"] else 0 * p
    o = add("leaf " + key, a["p"], a["i"], one_sided(shining("leaf " + key, "leaf")), a["uv"])
    o.data.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    meshes["leaf " + key] = o, a
if "--person" in ARGS:
    u, v, turn = (float(x) for x in want("--person", "").split(","))
    f = place(u, 0, v, turn)
    grey = lambda s: shining("person", None, (0.10 * s, 0.075 * s, 0.055 * s))
    for (x, y, z), (a, b, c), s in (((0, 1.60, 0), (0.085, 0.12, 0.10), 1.6), ((0, 1.20, 0), (0.20, 0.30, 0.13), 1.0), ((-0.09, 0.45, 0), (0.075, 0.46, 0.085), 0.7), ((0.09, 0.45, 0), (0.075, 0.46, 0.085), 0.7), ((-0.26, 1.10, 0.03), (0.05, 0.33, 0.055), 0.9), ((0.26, 1.10, 0.03), (0.05, 0.33, 0.055), 0.9)):
        n, m = 14, 8
        p = [f.at(x + a * sin(pi * j / m) * cos(2 * pi * i / n), y + b * cos(pi * j / m), z + c * sin(pi * j / m) * sin(2 * pi * i / n)) for j in range(m + 1) for i in range(n)]
        add("person", p, [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(m) for i in range(n)], grey(s))

scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising, scene.cycles.max_bounces = "CPU", 16, False, 0
# The game lays any number of flames and wisps of smoke over each other. Eight of them were black here.
scene.cycles.transparent_max_bounces = 64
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
jobs = []
for word in ARGS[3:]:
    if "=" in word:
        view, hours = word.split("=")
        jobs += [(name, hour) for name in (VIEWS if view == "all" else (view,)) for hour in hours.split(",")]
for view, hour in jobs:
    for name, (o, a) in meshes.items():
        burns = name.strip(" *") in ("flame", "blaze")
        c = a["c"][:, :3].copy()
        if not burns:
            c += a["d"] * np.array(SKY[hour]) + (a["e"] if hour == "lamp" else 0)
            if PLAIN:
                c = c * pictures.even(name)
        o.data.color_attributes["Col"].data.foreach_set("color", np.concatenate([c, np.ones((len(c), 1))], 1).astype(np.float32).ravel())
        o.hide_render = name.startswith("*") and hour != "lamp"
    world.node_tree.nodes["Background"].inputs[0].default_value = (*(np.array(SKY[hour]) * (0.55, 0.75, 1.1)), 1)
    outside.node_tree.nodes["Emission"].inputs[0].default_value = (*(np.array(SKY[hour]) * (0.33, 0.29, 0.23)), 1)
    if view in VIEWS:
        at, to, angle = VIEWS[view]
    else:
        *six, angle = (float(x) for x in view.split(","))
        at, to, view = six[:3], six[3:], "at"
    a, b = (spot(np.array(HOUSE.at(*p))) for p in (at, to))
    eye.location = a
    eye.rotation_euler = Vector(b - a).to_track_quat("-Z", "Y").to_euler()
    eye.data.angle_y = radians(angle)
    path = OUT / f"{NAME}-{view}-{hour}.exr"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    drawn = bpy.data.images.load(str(path))
    drawn.colorspace_settings.name = "Non-Color"
    w, h = drawn.size
    c = np.array(drawn.pixels[:], np.float32).reshape(h, w, -1)[:, :, :3]
    done = bpy.data.images.new("done", w, h)
    done.colorspace_settings.name = "Non-Color"
    done.pixels.foreach_set(np.concatenate([curve(c.reshape(-1, 3)), np.ones((w * h, 1))], 1).astype(np.float32).ravel())
    done.filepath_raw, done.file_format = str(path.with_suffix(".png")), "PNG"
    done.save()
    path.unlink()
    print("drew", path.with_suffix(".png"), flush=True)
