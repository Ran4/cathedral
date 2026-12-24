"""Work out the light in the Hungry Ox and keep it for pack.py and look.py.

    blender --background --threads 2 --python scripts/hungry_ox/bake.py -- OUT.npz [--city level|terraces] [--samples 96]

The fire and every candle shine here with their shadows, and the walls throw the light on. A probe stands before
each corner of the meshes: a tiny white leaf. What it gives back is what the corner has. There are three lights: the
warm one of the flames, the day, with a white sky outside the doors and the windows, and the blue of the evening in
the door to the Cut, which is a lamp of its own in the game. All are as the camera of the game sees them, times pi
over what the thing itself gives back.
"""
import sys
from math import pi
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402
from room import BAYS, CUT, HALL, HOUSE, INTO, PASSAGE, SIDE_WINDOWS, U0, V1, WALL, across  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
OUT = Path(ARGS[0])
want = lambda name, other: ARGS[ARGS.index(name) + 1] if name in ARGS else other
SAMPLES, CITY = int(want("--samples", "96")), want("--city", "level")
DROP = form.DROP[CITY]
EXPOSED = 1 / (1.2 * 2**12.8)
WARM = (1.0, 0.62, 0.30)
# What thirty bodies, smoke and soot throw about, that no lamp in the room does: soft lights that nobody sees.
# Along the front, up and into the room, as in room.py.
FILL, FILLED = ((11.4, 1.7, 3.6), (11.0, 1.7, 7.4), (14.6, 1.9, 5.6), (17.7, 1.9, 4.0), (17.9, 1.6, 8.4), (14.0, 1.6, 9.8)), 300_000
HALL_FILL, HALL_FILLED = ((10.0, 1.2, -12.5), (10.0, 1.2, -8.0), (10.0, 1.2, -3.5)), 150_000
# The evening in the door: where it shines from, how strongly, and its colour.
BLUE, BLUE_LUMENS, BLUE_COLOUR = (20.3, 1.75, 5.6), 1_600_000, (0.40, 0.62, 1.0)
# What the materials give back on the whole, with the picture that lies on them.
ALBEDO = dict(apron=(0.38, 0.36, 0.32), oak=(0.32, 0.25, 0.18), stone=(0.17, 0.165, 0.16), plaster=(0.42, 0.39, 0.34), cloth=(0.32, 0.28, 0.2), wicker=(0.3, 0.22, 0.14), rope=(0.4, 0.35, 0.28))

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
place = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)


def add(name, p, i, m=None, c=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata(place(np.asarray(p, float)).tolist(), [], np.asarray(i, int).tolist())
    if c is not None:
        me.color_attributes.new("Col", "FLOAT_COLOR", "POINT").data.foreach_set("color", np.concatenate([c[:, :3], np.ones((len(c), 1))], 1).astype(np.float32).ravel())
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    if m:
        me.materials.append(m)
    return o


def dull(name, colour, corner=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    n.clear()
    d, out = n.new("ShaderNodeBsdfDiffuse"), n.new("ShaderNodeOutputMaterial")
    d.inputs[0].default_value = (*colour, 1)
    if corner:
        v, x = n.new("ShaderNodeVertexColor"), n.new("ShaderNodeMix")
        v.layer_name = "Col"
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        x.inputs["Factor"].default_value = 1
        x.inputs["B"].default_value = (*colour, 1)
        l.new(v.outputs[0], x.inputs["A"])
        l.new(x.outputs["Result"], d.inputs[0])
    l.new(d.outputs[0], out.inputs[0])
    return m


meshes, _, lights, _ = form.build(CITY)
for name, a in meshes.items():
    if name in ("glow", "pane", "wax"):
        continue
    add(name, a["p"], a["i"], dull(name, ALBEDO.get(name, (0.8, 0.8, 0.8)), True), a["c"])

# The house round the room, black, with its holes.
f = HOUSE
black = dull("black", (0.05, 0.05, 0.05))
shell = []


def slab(a, b, c, d):
    shell.append([f.at(*q) for q in (a, b, c, d)])


def pierced(at, long, holes, high=3.4):
    """The outside of a wall, in upright strips between its holes. `at` is a place along it and up."""
    cuts = sorted({0.0, long, *(e for h in holes for e in h[:2])})
    for x0, x1 in zip(cuts, cuts[1:]):
        ys = [(-0.1, high)]
        for h in holes:
            if h[0] <= x0 and x1 <= h[1]:
                ys = [(-0.1, h[2]), (h[3], high)] if h[2] > 0 else [(h[3], high)]
        for y0, y1 in ys:
            slab(at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1))


end = V1 + WALL
pierced(lambda x, y: (20.0, y, x), end, [CUT, *((s - 0.39, s + 0.39, 1.50, 2.52) for s in SIDE_WINDOWS)])
pierced(lambda x, y: (x, y, end), 20.0, [(0.0, U0 - 0.3, -0.1, 3.4), *BAYS])
pierced(lambda x, y: (x, y, 0.0), 20.0, [(0.0, U0 - 0.3, -0.1, 3.4), (PASSAGE[0] - 0.02, PASSAGE[1] + 0.02, -0.1, 2.6)])
# The passage, as far as the front, which is open.
a, b, low = HALL[0] - 0.02, HALL[1] + 0.02, -DROP - 0.1
for u in (a, b):
    slab((u, low, -INTO), (u, low, 0), (u, 2.6, 0), (u, 2.6, -INTO))
for y in (low, 2.6):
    slab((a, y, -INTO), (b, y, -INTO), (b, y, 0), (a, y, 0))
slab((a, low, 0), (b, low, 0), (b, -0.1, 0), (a, -0.1, 0))
for u0, u1 in ((a, PASSAGE[0]), (PASSAGE[1], b)):
    slab((u0, low, -INTO), (u1, low, -INTO), (u1, 2.6, -INTO), (u0, 2.6, -INTO))
add("alley", [f.at(*q) for q in ((0, 0, -INTO - 3.3), (20, 0, -INTO - 3.3), (20, 9.5, -INTO - 3.3), (0, 9.5, -INTO - 3.3))], [(0, 1, 2, 3)], dull("alley", (0.35, 0.31, 0.25)))
add("alley floor", [f.at(*q) for q in ((0, -DROP - 0.03, -INTO - 3.3), (20, -DROP - 0.03, -INTO - 3.3), (20, -DROP - 0.03, -INTO), (0, -DROP - 0.03, -INTO))], [(0, 1, 2, 3)], dull("alley floor", (0.12, 0.11, 0.10)))
slab((U0 - 0.3, -0.1, 0), (U0 - 0.3, -0.1, end), (U0 - 0.3, 3.4, end), (U0 - 0.3, 3.4, 0))
slab((U0 - 0.3, 3.4, 0), (20, 3.4, 0), (20, 3.4, end), (U0 - 0.3, 3.4, end))
slab((U0 - 0.3, -0.12, 0), (20, -0.12, 0), (20, -0.12, end), (U0 - 0.3, -0.12, end))
p = np.array(shell).reshape(-1, 3)
add("shell", p, [(k, k + 1, k + 2, k + 3) for k in range(0, len(p), 4)], black)
# The warehouse over the lane, the upper floors of this house, the streets, and what stands beyond the Cut.
wall = dull("lane", (0.35, 0.31, 0.25))
add("warehouse", [f.at(20, 0, end + across(20)), f.at(-6, 0, end + across(-6)), f.at(-6, 10, end + across(-6)), f.at(20, 10, end + across(20))], [(0, 1, 2, 3)], wall)
add("above", [f.at(0, 3.4, end), f.at(20, 3.4, end), f.at(20, 10, end), f.at(0, 10, end), f.at(20, 3.4, -17), f.at(20, 10, -17)], [(0, 1, 2, 3), (1, 4, 5, 2)], wall)
add("street", [f.at(*q) for q in ((-8, -0.03, end), (20, -0.03, end), (60, -0.03, end), (60, -0.03, 60), (-8, -0.03, 60), (20, -0.03, -40), (60, -0.03, -40))], [(0, 2, 3, 4), (5, 6, 2, 1)], dull("ground", (0.12, 0.11, 0.10)))
add("cut", [f.at(*q) for q in ((46, 0, -40), (46, 0, 60), (46, 8, 60), (46, 8, -40))], [(0, 1, 2, 3)], wall)

# What stands inside a rail or a post has no light of its own. It takes that of its neighbours, or the plaster
# beside every timber would run out in dark teeth.
from mathutils import Vector  # noqa: E402
from mathutils.bvhtree import BVHTree  # noqa: E402

P, I = [], []
for name, a in meshes.items():
    if name not in ("glow", "pane", "wax", "straw", "apron"):
        I.extend((a["i"].astype(int) + sum(len(p) for p in P)).tolist())
        P.append(a["p"].astype(float))
tree = BVHTree.FromPolygons(np.concatenate(P).tolist(), I)


def covered(q, n):
    out = np.zeros(len(q), bool)
    for k, (p, d) in enumerate(zip(q, n)):
        way = Vector(d)
        hit = tree.ray_cast(Vector(p), way, 0.35)
        out[k] = hit[0] is not None and hit[1].dot(way) > 0.05
    return out


def spread(a, hidden, light):
    """The light of the covered corners, from those that they share a side or a place with."""
    _, same = np.unique(a["p"].round(3), axis=0, return_inverse=True)
    same = same.ravel()
    i = same[a["i"].astype(int)]
    e = np.concatenate([i[:, (0, 1)], i[:, (1, 2)], i[:, (2, 0)]])
    e = np.concatenate([e, e[:, ::-1]])
    n = same.max() + 1
    know, got = np.zeros(n), np.zeros((n, light.shape[1]))
    np.add.at(know, same[~hidden], 1)
    np.add.at(got, same[~hidden], light[~hidden])
    got /= np.maximum(know, 1)[:, None]
    know = know > 0
    for _ in range(12):
        many, much = np.zeros(n), np.zeros_like(got)
        k = know[e[:, 0]]
        np.add.at(many, e[k, 1], 1)
        np.add.at(much, e[k, 1], got[e[k, 0]])
        new = ~know & (many > 0)
        got[new] = much[new] / many[new][:, None]
        know |= new
        if not new.any():
            break
    light = light.copy()
    light[hidden] = got[same[hidden]]
    return light


# The probes: a leaf of a millimetre before every corner, a little in on its triangle.
where, face, count = [], [], {}
for name, a in meshes.items():
    q, n, i = a["p"].astype(float), a["n"].astype(float), a["i"].astype(int)
    middle, share = np.zeros_like(q), np.zeros(len(q))
    for k in range(3):
        np.add.at(middle, i[:, k], q[i].mean(1))
        np.add.at(share, i[:, k], 1)
    middle /= np.maximum(share, 1)[:, None]
    into = middle - q
    long = np.linalg.norm(into, axis=1, keepdims=True)
    into *= np.minimum(1, 0.035 / np.maximum(long, 1e-9))
    where.append(q + into + n * 0.006)
    face.append(n)
    count[name] = len(q)
q, n = np.concatenate(where), np.concatenate(face)
x = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
x /= np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-9)
y = np.cross(n, x)
e = 0.0006
probes = np.stack([q + x * e, q - x * e / 2 + y * e, q - x * e / 2 - y * e], 1).reshape(-1, 3)
turned = np.einsum("ij,ij->i", np.cross(probes[1::3] - probes[::3], probes[2::3] - probes[::3]), n) < 0
i = np.arange(len(probes)).reshape(-1, 3)
i[turned] = i[turned][:, ::-1]
leaves = add("probes", probes, i, dull("white", (1, 1, 1)))
leaves.data.color_attributes.new("light", "FLOAT_COLOR", "POINT")
leaves.data.color_attributes.active_color = leaves.data.color_attributes["light"]
leaves.visible_diffuse = leaves.visible_shadow = leaves.visible_glossy = False

lamps = []
for x0, y0, z0, size, lumens, _ in lights:
    lamp = bpy.data.lights.new("flame", "POINT")
    lamp.energy, lamp.color, lamp.shadow_soft_size = lumens * EXPOSED, WARM, size
    o = bpy.data.objects.new("flame", lamp)
    o.location = (x0, -z0, y0)
    scene.collection.objects.link(o)
    lamps.append(o)
for (u, y, v), much in (*((p, FILLED) for p in FILL), *((p, HALL_FILLED) for p in HALL_FILL)):
    lamp = bpy.data.lights.new("fill", "POINT")
    lamp.energy, lamp.color, lamp.shadow_soft_size = much * EXPOSED, (1.0, 0.66, 0.36), 0.5
    o = bpy.data.objects.new("fill", lamp)
    p = HOUSE.at(u, y, v)
    o.location = (p[0], -p[2], p[1])
    scene.collection.objects.link(o)
    lamps.append(o)
evening = bpy.data.lights.new("evening", "SPOT")
evening.energy, evening.color, evening.shadow_soft_size, evening.spot_size, evening.spot_blend = BLUE_LUMENS * EXPOSED, BLUE_COLOUR, 0.35, 2.4, 0.6
o = blue_lamp = bpy.data.objects.new("evening", evening)
a, b = HOUSE.at(*BLUE), HOUSE.at(16.8, 0.0, 5.3)
o.location = (a[0], -a[2], a[1])
o.rotation_euler = Vector((b[0] - a[0], -(b[2] - a[2]), b[1] - a[1])).to_track_quat("-Z", "Y").to_euler()
scene.collection.objects.link(o)
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
sky = world.node_tree.nodes["Background"].inputs[0]

scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", SAMPLES, False
scene.cycles.max_bounces = scene.cycles.diffuse_bounces = 6
scene.cycles.sample_clamp_indirect = 4.0
scene.render.bake.use_pass_direct = scene.render.bake.use_pass_indirect = True
scene.render.bake.use_pass_color = False
scene.render.bake.target = "VERTEX_COLORS"
for o in scene.objects:
    o.select_set(False)
leaves.select_set(True)
bpy.context.view_layer.objects.active = leaves


def bake():
    bpy.ops.object.bake(type="DIFFUSE")
    c = np.empty(len(probes) * 4, np.float32)
    leaves.data.color_attributes["light"].data.foreach_get("color", c)
    return c.reshape(-1, 3, 4)[:, :, :3].mean(1)


sky.default_value = (0, 0, 0, 1)
blue_lamp.hide_render = True
warm = bake()
for o in lamps:
    o.hide_render = True
blue_lamp.hide_render = False
blue = bake()
blue_lamp.hide_render = True
sky.default_value = (1, 1, 1, 1)
day = bake()
OUT.parent.mkdir(parents=True, exist_ok=True)
at, keep = 0, {}
for name, size in count.items():
    lit = np.concatenate([warm[at:at + size], day[at:at + size], blue[at:at + size]], 1)
    if name in ("oak", "plaster", "stone"):
        hidden = covered(q[at:at + size], n[at:at + size])
        lit = spread(meshes[name], hidden, lit)
        print(name, "covered", int(hidden.sum()), "of", size, flush=True)
    keep["warm_" + name], keep["day_" + name], keep["blue_" + name] = lit[:, :3], lit[:, 3:6], lit[:, 6:]
    print(f"{name:8} warm median {np.median(warm[at:at + size], 0).round(3)} upper tenth {np.percentile(warm[at:at + size], 90, 0).round(2)}", flush=True)
    at += size
np.savez_compressed(OUT, **keep)
print("baked", len(q), "corners, warm", warm.mean(0).round(4), "day", day.mean(0).round(4), flush=True)
