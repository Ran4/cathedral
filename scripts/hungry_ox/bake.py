"""Work out the light in the Hungry Ox, and write the room with it for pack.py and look.py.

    blender --background --threads 2 --python scripts/hungry_ox/bake.py -- OUT.npz [--city level|terraces] [--samples 96]

The fire and every candle shine here with their shadows, and the walls throw the light on. A probe stands before
each corner of the meshes: a tiny white leaf. What it gives back is what the corner has. So every corner gets two
colours, both as the camera of the game sees them: `c` is what the flames make of it, at any hour, and `d` is what
the sky through the doors and the windows makes of it, for a sky of 1 on a wall outside. The room is drawn as
`picture * (c + d * sky)` and needs no lamps. Whatever no eye can come to is left out, and corners between which
the light runs evenly are joined.

With `--candles PACK.bin` it only works out what the candles have of that light (candles.py).
"""
import sys
from math import pi
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import candles  # noqa: E402
import form  # noqa: E402
from mesh import FINE, curve, divide, join, weld  # noqa: E402
from room import BAYS, CUT, DANCE, HALL, HATCH, HOUSE, INTO, KITCHEN, PASSAGE, SIDE_WINDOWS, U0, V0, V1, WALL, across  # noqa: E402
from rooms import plan  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
OUT = Path(ARGS[0])
want = lambda name, other: ARGS[ARGS.index(name) + 1] if name in ARGS else other
SAMPLES, CITY = int(want("--samples", "96")), want("--city", "level")
PACK = want("--candles", None)
DROP = form.DROP[CITY]
EXPOSED = 1 / (1.2 * 2**12.8)
WARM = (1.0, 0.66, 0.34)
# What thirty bodies, smoke and soot throw about, that no lamp in the room does: soft lights that nobody sees.
# Along the front, up and into the room, as in room.py.
FILL, FILLED = ((11.4, 1.7, 3.6), (11.0, 1.7, 7.4), (14.6, 1.9, 5.6), (17.7, 1.9, 4.0), (17.9, 1.6, 8.4), (14.0, 1.6, 9.8)), 145_000
# The cask in the corner behind the door, where no flame reaches.
CORNER_FILL, CORNER_FILLED = ((18.5, 1.3, 3.2),), 480_000
HALL_FILL, HALL_FILLED = ((10.0, 1.2, -12.5), (10.0, 1.2, -8.0), (10.0, 1.2, -3.5)), 120_000
# Before the room the floor and the steps get back some of what shines in there.
END_FILL, END_FILLED = ((10.0, 1.0, -0.4),), 180_000
# The day in the door to the Cut comes in low over the wet stones: from where, and how much of it.
GLARE, GLARE_LUMENS = (20.3, 1.75, 5.6), 3_600_000
# The light of the sky on a wall outside at dusk and at noon. The dusk was measured in a picture from the game.
DUSK, NOON = np.array([0.25, 0.34, 0.52]), np.array([1.8, 1.7, 1.5])
# Each material: which mesh it goes into, its tint, and what the picture that lies on that mesh gives back. The
# meshes without a picture have its colour in their corners.
LINEN, CANVAS = np.array([0.383, 0.338, 0.231]), np.array([0.36, 0.245, 0.099])
KINDS = dict(
    oak=("oak", (2.10, 1.96, 1.80), (0.152, 0.126, 0.100)), stone=("stone", (0.56, 0.555, 0.57), (0.569, 0.513, 0.408)),
    plaster=("plaster", (0.95, 0.94, 0.95), (0.410, 0.351, 0.257)), wicker=("plain", (0.083, 0.050, 0.021), 1), rope=("plain", LINEN, 1),
    cloth=("plain", CANVAS, 1), clay=("plain", (1, 1, 1), 1), straw=("plain", (1, 1, 1), 1), wax=("plain", (0.8, 0.8, 0.8), 1),
    iron=("plain", (0.016, 0.0125, 0.010), 1), pane=("plain", (0.05, 0.06, 0.07), 1),
)
# These shine of themselves.
SHINING = dict(glow=("glow", (2.6, 1.30, 0.39)), lit=("glow", (3.0, 1.68, 0.60)))

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
place = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)
within, without, inside, outside = form.build(CITY)
lights = inside.lights + outside.lights
# Flames throw no shadow and take no light.
flares = {name: within.pop(name) for name in ("flame", "blaze")}
print("made", sum(len(a["i"]) for a in within.values()), "triangles", flush=True)


# --- What nobody can see -------------------------------------------------------------------------------------------
def grid(us, ys, vs):
    return [HOUSE.at(u, y, v) for u in us for v in vs for y in ys]


UP_AND_DOWN = (0.5, 1.55, 2.25, 2.75)
eyes = grid(np.arange(9.2, 19.4, 0.9), UP_AND_DOWN, np.arange(1.9, 9.3, 0.9))
eyes += grid((11.9, 12.9, 13.9, 14.7, 18.2, 19.0), UP_AND_DOWN, (9.6, 10.4, 11.1))
eyes += grid((9.3, 10.0, 10.7), tuple(y - DROP for y in (0.5, 1.55, 2.3)), np.arange(-16.4, 1.2, 1.0))
eyes += grid(np.arange(10.5, 24, 1.5), (0.6, 1.55, 2.5), (11.7, 12.6, 13.6))
eyes += grid((20.4, 21.4, 23.0, 26.0, 31.0), (0.6, 1.55, 3.0), np.arange(1.0, 12.0, 1.2))
eyes += grid(np.arange(7, 14, 1.0), (0.6 - DROP, 1.55 - DROP), (-17.2, -18.4, -19.6))
# And those in the new rooms, who look in by the ways between.
for a, b, *_ in DANCE:
    eyes += grid((5.5, 7.0, 8.2, 8.7), UP_AND_DOWN, np.linspace(a + 0.2, b - 0.2, 4))
for a, b, *_ in (HATCH, KITCHEN):
    eyes += grid(np.linspace(a + 0.2, b - 0.2, 4), (1.3, 1.7, 2.0), (-1.5, 0.2, 1.0))
for key, u in (("store", 11.1), ("games", 8.85), ("brew", 8.85)):
    eyes += grid((u,), (0.6 - DROP, 1.55 - DROP), [v - INTO for v in np.linspace(*plan.DOORS[key].along, 4)])
eyes = np.array(eyes)
corner, face, first = [], [], 0
for a in (*within.values(), *without.values()):
    corner.append(a["p"].astype(float))
    face.append(a["i"].astype(int) + first)
    first += len(a["p"])
tree = BVHTree.FromPolygons(np.concatenate(corner).tolist(), np.concatenate(face).tolist())
r = np.random.default_rng(7)
spots = r.dirichlet((1, 1, 1), 64)
spots[0] = 1 / 3
left = 0
for name, a in () if PACK else within.items():
    t = a["p"].astype(float)[a["i"].astype(int)]
    out = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    area = np.linalg.norm(out, axis=1) / 2
    out /= np.maximum(2 * area[:, None], 1e-12)
    # A large one may show only through a gap, so it is asked in many places.
    asked = np.clip(area / 0.006, 7, 64).astype(int)
    keep = np.zeros(len(t), bool)
    for k in range(len(t)):
        ways = [out[k]] if name not in ("cloth", "straw", "glow") else [out[k], -out[k]]
        for way in ways:
            to = eyes - t[k].mean(0)
            far = np.linalg.norm(to, axis=1)
            who = np.flatnonzero((to @ way > 0.01 * far) & (far > 0.02))
            who = who[np.argsort(far[who])]
            for s in spots[:asked[k]]:
                p = s @ t[k] + way * 0.002
                start = Vector(p)
                for e in who:
                    d = eyes[e] - p
                    long = float(np.linalg.norm(d))
                    if tree.ray_cast(start, Vector(d), long)[0] is None:
                        keep[k] = True
                        break
                if keep[k]:
                    break
            if keep[k]:
                break
    a["keep"] = keep
# That asks each triangle in a few places, and takes no account of those that look away and are not drawn. So look
# about as well, from where one can stand and past the backs of things, and keep whatever meets the eye. What
# shows only through a joint, or in a slit beside a post, would leave a hole otherwise.
owner = [(name, k) for name, a in (*within.items(), *without.items()) for k in range(len(a["i"]))]
thin = {"cloth", "straw", "glow", "lit", "wicker", "rope", "clay", "wax", "iron", "pane"}
LOOKS, found = 0 if PACK else 2_500_000, 0
start = eyes[r.integers(len(eyes), size=LOOKS)] + r.uniform(-0.45, 0.45, (LOOKS, 3)) * (1, 0.5, 1)
ways = r.normal(size=(LOOKS, 3))
ways /= np.linalg.norm(ways, axis=1, keepdims=True)
for p, d in zip(start.tolist(), ways.tolist()):
    p, d = Vector(p), Vector(d)
    for _ in range(12):
        at, out, k, _ = tree.ray_cast(p, d, 40.0)
        if at is None:
            break
        name, t = owner[k]
        if out.dot(d) < 0 or name in thin:
            if name in within and not within[name]["keep"][t]:
                within[name]["keep"][t] = True
                found += 1
            break
        p = at + d * 1e-4
for a in () if PACK else within.values():
    a["i"] = a["i"][a["keep"]]
    left += int(a.pop("keep").sum())
print("seen", left, "triangles,", found, "of them by looking about", flush=True)

# --- The scene -----------------------------------------------------------------------------------------------------
ALBEDO = dict(oak=(0.32, 0.25, 0.18), stone=(0.32, 0.285, 0.23), plaster=(0.39, 0.33, 0.24), cloth=(0.32, 0.28, 0.2), wicker=(0.3, 0.22, 0.14), rope=(0.4, 0.35, 0.28), apron=(0.40, 0.37, 0.32))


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


for where, meshes in (("in", within), ("out", without)):
    for name, a in meshes.items():
        if name not in ("glow", "lit", "pane", "wax"):
            add(where + " " + name, a["p"], a["i"], dull(name, ALBEDO.get(name, (0.8, 0.8, 0.8)), True), a["c"])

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
pierced(lambda x, y: (20.0, y, x), end, [CUT, *((s - 0.39, s + 0.39, 1.48, 2.35) for s in SIDE_WINDOWS)])
pierced(lambda x, y: (x, y, end), 20.0, [(0.0, U0 - 0.3, -0.1, 3.4), *BAYS])
# The passage, from the front, which is open, to the wall of the room. Its steps lie under the floor of the room.
a, b, low, last = HALL[0] - 0.02, HALL[1] + 0.02, -DROP - 0.1, V0 - WALL
pierced(lambda x, y: (x, y, 0.0), 20.0, [(0.0, U0 - 0.3, -0.1, 3.4), (a, b, -0.1, 2.6)])
for u in (a, b):
    slab((u, low, -INTO), (u, low, last), (u, 2.6, last), (u, 2.6, -INTO))
for y in (low, 2.6):
    slab((a, y, -INTO), (b, y, -INTO), (b, y, last), (a, y, last))
slab((a, low, last), (b, low, last), (b, -0.1, last), (a, -0.1, last))
for u0, u1 in ((a, PASSAGE[0]), (PASSAGE[1], b)):
    slab((u0, low, -INTO), (u1, low, -INTO), (u1, 2.6, -INTO), (u0, 2.6, -INTO))
add("alley", [f.at(*q) for q in ((0, -DROP, -INTO - 3.3), (20, -DROP, -INTO - 3.3), (20, 9.5, -INTO - 3.3), (0, 9.5, -INTO - 3.3))], [(0, 1, 2, 3)], dull("alley", (0.35, 0.31, 0.25)))
add("alley floor", [f.at(*q) for q in ((0, -DROP - 0.03, -INTO - 3.3), (20, -DROP - 0.03, -INTO - 3.3), (20, -DROP - 0.03, -INTO), (0, -DROP - 0.03, -INTO))], [(0, 1, 2, 3)], dull("alley floor", (0.12, 0.11, 0.10)))
# Behind the wall to the west a dark room, with the lamps that shine in from the dancing floor.
pierced(lambda x, y: (U0 - 0.3, y, x), end, DANCE)
far = U0 - 4.0
slab((far, -0.1, 0), (far, -0.1, end), (far, 3.4, end), (far, 3.4, 0))
for v in (0.0, end):
    slab((far, -0.1, v), (U0 - 0.3, -0.1, v), (U0 - 0.3, 3.4, v), (far, 3.4, v))
for y in (-0.05, 3.4):
    slab((far, y, 0), (U0 - 0.3, y, 0), (U0 - 0.3, y, end), (far, y, end))
slab((U0 - 0.3, 3.4, 0), (20, 3.4, 0), (20, 3.4, end), (U0 - 0.3, 3.4, end))
for u0, u1, v in ((U0 - 0.3, a, 0), (a, b, last), (b, 20, 0)):
    slab((u0, -0.12, v), (u1, -0.12, v), (u1, -0.12, end), (u0, -0.12, end))
p = np.array(shell).reshape(-1, 3)
add("shell", p, [(k, k + 1, k + 2, k + 3) for k in range(0, len(p), 4)], black)
# The warehouse over the lane, the upper floors of this house, the streets, and what stands beyond the Cut.
wall = dull("lane", (0.35, 0.31, 0.25))
add("warehouse", [f.at(20, 0, end + across(20)), f.at(-6, 0, end + across(-6)), f.at(-6, 10, end + across(-6)), f.at(20, 10, end + across(20))], [(0, 1, 2, 3)], wall)
add("above", [f.at(0, 3.4, end), f.at(20, 3.4, end), f.at(20, 10, end), f.at(0, 10, end), f.at(20, 3.4, -17), f.at(20, 10, -17)], [(0, 1, 2, 3), (1, 4, 5, 2)], wall)
add("street", [f.at(*q) for q in ((-8, -0.03, end), (20, -0.03, end), (60, -0.03, end), (60, -0.03, 60), (-8, -0.03, 60), (20, -0.03, -40), (60, -0.03, -40))], [(0, 2, 3, 4), (5, 6, 2, 1)], dull("ground", (0.12, 0.11, 0.10)))
add("cut", [f.at(*q) for q in ((46, 0, -40), (46, 0, 60), (46, 8, 60), (46, 8, -40))], [(0, 1, 2, 3)], wall)

# --- The probes: a leaf of a millimetre before every corner, a little in on its triangle ---------------------------
flames = [np.array(l[:3]) for l in lights]
cuts = {name: divide(a, FINE[name], flames) if name in FINE else None for name, a in within.items()} if not PACK else {}
probed = candles.read(PACK, DROP) if PACK else within
where, way, count = [], [], {}
for name, a in probed.items():
    if name in SHINING or name == "flame":
        continue
    q, n, i = a["p"].astype(float), a["n"].astype(float), a["i"].astype(int)
    middle, share = np.zeros_like(q), np.zeros(len(q))
    for k in range(3):
        np.add.at(middle, i[:, k], q[i].mean(1))
        np.add.at(share, i[:, k], 1)
    middle /= np.maximum(share, 1)[:, None]
    into = np.where(share[:, None] > 0, middle - q, 0)
    long = np.linalg.norm(into, axis=1, keepdims=True)
    into *= np.minimum(1, 0.035 / np.maximum(long, 1e-9))
    into -= n * np.minimum(0, (into * n).sum(1, keepdims=True))  # Never under a face that bends away.
    where.append(q + into + n * 0.006)
    way.append(n)
    count[name] = len(q)
q, n = np.concatenate(where), np.concatenate(way)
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

# --- The lamps -----------------------------------------------------------------------------------------------------
lamps = []
for x0, y0, z0, size, lumens, _ in lights:
    lamp = bpy.data.lights.new("flame", "POINT")
    lamp.energy, lamp.color, lamp.shadow_soft_size = lumens * EXPOSED, WARM, size
    o = bpy.data.objects.new("flame", lamp)
    o.location = (x0, -z0, y0)
    scene.collection.objects.link(o)
    lamps.append(o)
for (u, y, v), much in (*((p, FILLED) for p in FILL), *((p, CORNER_FILLED) for p in CORNER_FILL), *((p, HALL_FILLED) for p in HALL_FILL), *((p, END_FILLED) for p in END_FILL)):
    lamp = bpy.data.lights.new("fill", "POINT")
    lamp.energy, lamp.color, lamp.shadow_soft_size = much * EXPOSED, (1.0, 0.86, 0.66), 0.5
    o = bpy.data.objects.new("fill", lamp)
    p = HOUSE.at(u, y, v)
    o.location = (p[0], -p[2], p[1])
    scene.collection.objects.link(o)
    lamps.append(o)
glare = bpy.data.lights.new("glare", "SPOT")
glare.energy, glare.color, glare.shadow_soft_size, glare.spot_size, glare.spot_blend = GLARE_LUMENS * EXPOSED, (1, 1, 1), 0.35, 2.4, 0.6
o = glare_lamp = bpy.data.objects.new("glare", glare)
a, b = HOUSE.at(*GLARE), HOUSE.at(16.8, 0.0, 5.3)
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


# --- What stands inside a rail or a post has no light of its own. It takes that of its neighbours, or the plaster
# beside every timber would run out in dark teeth.
def covered(q, n):
    out = np.zeros(len(q), bool)
    for k, (p, d) in enumerate(zip(q, n)):
        d = Vector(d)
        hit = tree.ray_cast(Vector(p), d, 0.35)
        out[k] = hit[0] is not None and hit[1].dot(d) > 0.05
    return out


def spread(a, hidden, light):
    """The light of the covered corners, from those that they share a side or a place with."""
    _, same = np.unique(a["p"].round(3), axis=0, return_inverse=True)
    same = same.ravel()
    i = same[a["i"][a["leaf"]].astype(int)]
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


def calm(a, light):
    """Take the grain out of the light: each corner goes halfway to those beside it that look the same way and have
    about as much. An edge of a shadow stays where it is."""
    _, same = np.unique(np.concatenate([a["p"].round(3), a["n"].round(1)], 1), axis=0, return_inverse=True)
    same = same.ravel()
    n = same.max() + 1
    much = np.zeros(n)
    np.add.at(much, same, 1)
    got = np.zeros((n, light.shape[1]))
    np.add.at(got, same, light)
    got /= much[:, None]
    i = same[a["i"][a["leaf"]].astype(int)]
    e = np.concatenate([i[:, (0, 1)], i[:, (1, 2)], i[:, (2, 0)]])
    e = np.concatenate([e, e[:, ::-1]])
    for _ in range(3):
        for part in (slice(0, 3), slice(3, 4), slice(4, 5)):
            v = got[:, part].sum(1)
            near = np.abs(v[e[:, 0]] - v[e[:, 1]]) < 0.22 * np.maximum(v[e[:, 0]], v[e[:, 1]]) + 0.004
            total, many = got[:, part].copy(), np.ones(n)
            np.add.at(total, e[near, 1], got[e[near, 0], part])
            np.add.at(many, e[near, 1], 1)
            got[:, part] = (got[:, part] + total / many[:, None]) / 2
    return got[same]


if PACK:
    sky.default_value, glare_lamp.hide_render = (0, 0, 0, 1), True
    of = [candles.group(x, y, z, lumens) for x, y, z, _, lumens, _ in lights]
    # The soft lights of the room, the one in the corner, which has only the candle on its wall, and those of the passage.
    of += [None] * len(FILL) + [candles.TABLES] * len(CORNER_FILL) + [candles.STAYS] * len(HALL_FILL + END_FILL)
    got = []
    for which in (*range(5), None):
        for o, k in zip(lamps, of):
            o.hide_render = k != which
        got.append(bake().mean(1))
        print("baked", "the soft lights" if which is None else candles.NAMES[which], of.count(which), "lights", flush=True)
    got = np.stack(got[:5], 1) + got[5][:, None] * candles.THROWN
    hidden, light, at = covered(q, n), {}, 0
    for name, size in count.items():
        light[name] = spread(probed[name], hidden[at:at + size], got[at:at + size])
        at += size
    flame = probed["flame"]["p"][:, None] - np.array([l[:3] for l in lights])
    of = np.array(of[:len(lights)])[np.linalg.norm(flame, axis=2).argmin(1)]
    light["flame"] = (of[:, None] == np.arange(4)).astype(float)
    candles.write(OUT, probed, light)
    sys.exit()

sky.default_value = (0, 0, 0, 1)
glare_lamp.hide_render = True
warm = bake()
# The sky and the glare are even, and need fewer lines.
scene.cycles.samples = max(16, SAMPLES // 3)
for o in lamps:
    o.hide_render = True
glare_lamp.hide_render = False
shine = bake().mean(1, keepdims=True)
glare_lamp.hide_render = True
sky.default_value = (1, 1, 1, 1)
day = bake().mean(1, keepdims=True)


# --- Both colours of every corner, and one mesh for each picture ---------------------------------------------------
at, parts = 0, {}
fine = sum(int(a["leaf"].sum()) if "leaf" in a else len(a["i"]) for a in within.values())
for name, a in within.items():
    if name in SHINING:
        mesh, tint = SHINING[name]
        a["c"], a["d"] = a["c"][:, :3] * tint, np.zeros((len(a["p"]), 3))
        a["uv"] = a["uv"] * 0
        parts.setdefault(mesh, []).append(a)
        continue
    size = count[name]
    light = np.concatenate([warm[at:at + size], day[at:at + size], shine[at:at + size]], 1).astype(float)
    if name == "cloth":
        # Where its pieces meet, a cloth has one light. Those that are folded sharply keep their own.
        _, same = np.unique(np.concatenate([a["p"].round(3), a["n"].round(1)], 1), axis=0, return_inverse=True)
        same = same.ravel()
        light = np.stack([np.bincount(same, v) / np.bincount(same) for v in light.T], 1)[same]
    if cuts[name] is not None:
        light = calm(a, spread(a, covered(q[at:at + size], n[at:at + size]), light))
    at += size
    mesh, tint, picture = KINDS[name]
    tint = a["c"][:, :3] * tint
    dim = light[:, 3:4] + light[:, 4:5]
    a["c"] = tint * light[:, :3]
    # The floor at the door is wet, and gives back the sky more than itself.
    wet = np.zeros((len(tint), 1))
    if name == "stone":
        o = a["p"] - HOUSE.o
        u, v = o @ HOUSE.x, o @ HOUSE.z
        wet = ((a["n"][:, 1] > 0.9) * (o[:, 1] < 0.25) * np.clip((u - 16.6) / 1.6, 0, 1) * np.clip((2.4 - np.abs(v - 5.5)) / 1.2, 0, 1))[:, None]
    a["d"] = (tint * (1 - wet) + 0.42 * wet) * dim
    if name == "pane":
        a["d"] = tint * 0.9
    if cuts[name] is not None:
        seen = [curve(a["c"] * picture), curve(a["c"] * picture + a["d"] * picture * DUSK), curve(a["d"] * picture * NOON)]
        a["i"] = join(a, cuts[name], seen)
    if picture == 1:
        a["uv"] = a["uv"] * 0
    parts.setdefault(mesh, []).append(a)

keep, total = {}, [0, 0]
for mesh, them in parts.items():
    first, whole = 0, {k: [] for k in ("p", "n", "uv", "c", "d", "i")}
    for a in them:
        for k in ("p", "n", "uv", "c", "d"):
            whole[k].append(a[k])
        whole["i"].append(a["i"].astype(int) + first)
        first += len(a["p"])
    a = weld({k: np.concatenate(v) for k, v in whole.items()}, ("p", "uv", "c", "d"))
    for k in ("p", "n", "uv", "c", "d"):
        keep[f"{mesh}_{k}"] = a[k].astype(np.float32)
    keep[f"{mesh}_i"] = a["i"]
    total = [total[0] + len(a["p"]), total[1] + len(a["i"])]
    dayed = curve(a["d"] * NOON * 0.4).max(1)[a["i"].astype(int)].max(1) * 255 > 4
    print(f"{mesh:8} corners {len(a['p']):6} triangles {len(a['i']):6}, with day in them {int(dayed.sum())}", flush=True)
for mesh, a in flares.items():
    a = weld({**{k: a[k] for k in ("p", "n", "uv", "i")}, "c": a["c"][:, :3], "d": a["c"][:, :3] * 0}, ("p", "c"))
    for k in ("p", "n", "uv", "c", "d"):
        keep[f"{mesh}_{k}"] = a[k].astype(np.float32)
    keep[f"{mesh}_i"] = a["i"]
    print(f"{mesh:8} corners {len(a['p']):6} triangles {len(a['i']):6}", flush=True)
OUT.parent.mkdir(parents=True, exist_ok=True)
np.savez_compressed(OUT, **keep)
print("baked at", fine, "triangles, wrote", total[0], "corners and", total[1], "triangles;", "without", sum(len(a["p"]) for a in without.values()), "and", sum(len(a["i"]) for a in without.values()), flush=True)
