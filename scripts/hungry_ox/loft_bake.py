"""Work out the light on the loft of the Hungry Ox, and write it for the game.

    blender --background --threads 3 --python scripts/hungry_ox/loft_bake.py -- OUT.npz [--samples 96]

It goes as in bake.py: a tiny white leaf stands before each corner, and what it gives back is what the corner has.
Here every corner gets three colours: `c` from what always burns, `d` from the sky for a sky of 1 on a wall outside,
and `e` from the lamp of the room, which somebody lights. All doors are shut but that of the stair, so each room has
its own light alone.

OUT.npz is for loft_look.py. `assets/places/hungry_ox_loft.bin` has the meshes, a batch for each room, light and
picture: the number of the room, then a blank, "+" or "*" for the three colours, and then the picture.
`hungry_ox_loft.tsv` has what stands there, in the plan of the house, and the lamps. The walls are those of hollow.py.
"""
import struct
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import hollow  # noqa: E402
import loft  # noqa: E402
from loft import DEEP, DOOR, DOORS, FLOOR, HALL, HEAD, HIGH, HOUSE, LANDING, OUTSIDE, ROOMS, SILL, STAIR_WALL, WINDOWS  # noqa: E402
from mesh import FINE, curve, divide, join, weld  # noqa: E402
from rooms import plan  # noqa: E402

# The yards that the tools come from have a pack.py each.
sys.path.insert(0, str(HERE))
from pack import batch  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
OUT = Path(ARGS[0])
SAMPLES = int(ARGS[ARGS.index("--samples") + 1]) if "--samples" in ARGS else 96
EXPOSED, WARM = 1 / (1.2 * 2**12.8), (1.0, 0.66, 0.34)
# The eye opens in a small room with one window, more than it does in the street. So much of the day comes in.
# That close to the window takes nothing more than `MOST` of the light outside.
DAYLIGHT, EVEN, MOST = 19.0, 0.10, 0.90
# `EVEN` is what comes back from all sides at once and no ray is long enough for.
# Nor does a wall beside a lantern burn out. The lamps of the rooms count for more, as the eye is used to the dark.
GLARE, EVENING = 1.1, 2.4
NOON = np.array([1.8, 1.7, 1.5])
# What the walls and bodies throw about that no lamp does, for each room: where, and how many lumens.
FILL = dict(hall=(((11.85, -1.9, 4.6), 160_000), ((11.85, 0.2, 7.2), 120_000), ((11.85, 1.3, 12.6), 130_000), ((11.85, 1.3, 17.4), 180_000), ((15.9, 1.2, 20.3), 130_000)), mere=(((16.0, 1.3, 11.7), 55_000),), dunn=(((16.0, 1.3, 16.8), 55_000),),
            pell=(((10.2, 1.3, 13.0), 45_000),), chamber=(((17.3, 1.3, 23.6), 110_000), ((17.3, 1.3, 25.6), 60_000)))
# The passage below has a lantern and two dips, which shine on the door of the stair.
PASSAGE = (((10.0, 2.14 - FLOOR, 1.6), 700_000), ((10.62, 1.72 - FLOOR, 6.05), 62_000), ((9.3, 1.72 - FLOOR, 9.1), 62_000), ((10.0, 1.2 - FLOOR, 4.2), 90_000))
# And what comes in from the lanterns of the new corridor.
WESTWARD = (((9.3, 1.9, 16.6), 300_000),)
# Which mesh each material goes into, its tint, and what the picture on that mesh gives back. As in bake.py.
LINEN, CANVAS = np.array([0.383, 0.338, 0.231]), np.array([0.36, 0.245, 0.099])
KINDS = dict(
    oak=("oak", (2.10, 1.96, 1.80), (0.152, 0.126, 0.100)), plaster=("lime", (0.95, 0.94, 0.95), (0.410, 0.351, 0.257)), rope=("plain", LINEN, 1), cloth=("plain", CANVAS, 1),
    clay=("plain", (1, 1, 1), 1), wax=("plain", (0.8, 0.8, 0.8), 1), iron=("plain", (0.016, 0.0125, 0.010), 1), stone=("plain", (0.32, 0.285, 0.23), 1))
SHINING = dict(glow=(2.6, 1.30, 0.39), lit=(3.0, 1.68, 0.60))
PICTURE = dict(oak=(0.152, 0.126, 0.100), lime=(0.410, 0.351, 0.257), plain=(1, 1, 1))

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
spot = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)
zones = loft.build()
parts = {}
flames = {}
for z, zone in enumerate(zones):
    for name, b in zone.always.batches.items():
        if b.i:
            parts[z, name] = b.arrays()
    flames[z] = [np.array(l[:3]) for l in zone.always.lights + zone.evening.lights]
flames[0] += [np.array(HOUSE.at(*p)) for p, _ in PASSAGE[:1]]
print("made", sum(len(a["i"]) for a in parts.values()), "triangles", flush=True)

# --- What nobody can see -------------------------------------------------------------------------------------------
r = np.random.default_rng(7)
corner, face, first = [], [], 0
for a in parts.values():
    corner.append(a["p"].astype(float))
    face.append(a["i"].astype(int) + first)
    first += len(a["p"])
tree = BVHTree.FromPolygons(np.concatenate(corner).tolist(), np.concatenate(face).tolist())
within = lambda u0, u1, v0, v1, y0=0.35, y1=2.0, n=70, edge=0.22: np.stack([r.uniform(u0 + edge, u1 - edge, n), r.uniform(y0, y1, n), r.uniform(v0 + edge, v1 - edge, n)], 1)
steps = np.stack([r.uniform(HALL[0] + 0.2, HALL[1] - 0.2, 60), np.zeros(60), r.uniform(3.5, 9.3, 60)], 1)
steps[:, 1] = [loft.nosing(v) + r.uniform(0.6, 1.9) for v in steps[:, 2]]
passage = np.stack([r.uniform(9.2, 10.75, 40), r.uniform(0.5, 2.3, 40) - FLOOR, r.uniform(0.6, 15.0, 40)], 1)
EYES = [np.concatenate([within(*HALL, 9.3, 21.0), within(*loft.TURN[:2], loft.TURN[2], 21.0), steps, passage])] + [within(*ROOMS[zone.name], n=130) for zone in zones[1:]]
# And whoever looks in from the new rooms.
ways = [within(8.0, 11.4, 15.95, 17.25), within(10.9, 11.3, 19.4, 20.25, edge=0.08, n=20), within(12.6, 13.6, 20.9, 21.3, edge=0.08, n=20)]
EYES[0] = np.concatenate([EYES[0], *ways])
# And whoever lies in the bed of the chamber.
EYES[4] = np.concatenate([EYES[4], np.stack([r.uniform(15.35, 15.75, 30), r.uniform(0.66, 0.95, 30), r.uniform(25.9, 26.5, 30)], 1)])
EYES = [np.array([HOUSE.at(*e) for e in eyes]) for eyes in EYES]
spots = r.dirichlet((1, 1, 1), 32)
spots[0] = 1 / 3
thin = {"cloth", "glow", "lit", "rope", "wax", "iron", "clay"}
for (z, name), a in parts.items():
    t = a["p"].astype(float)[a["i"].astype(int)]
    out = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    area = np.linalg.norm(out, axis=1) / 2
    out /= np.maximum(2 * area[:, None], 1e-12)
    asked = np.clip(area / 0.006, 6, 32).astype(int)
    keep = np.zeros(len(t), bool)
    for k in range(len(t)):
        for way in [out[k]] if name != "cloth" else [out[k], -out[k]]:
            to = EYES[z] - t[k].mean(0)
            far = np.linalg.norm(to, axis=1)
            who = np.flatnonzero((to @ way > 0.01 * far) & (far > 0.02))
            who = who[np.argsort(far[who])]
            for s in spots[:asked[k]]:
                p = s @ t[k] + way * 0.002
                start = Vector(p)
                for e in who:
                    d = EYES[z][e] - p
                    if tree.ray_cast(start, Vector(d), float(np.linalg.norm(d)))[0] is None:
                        keep[k] = True
                        break
                if keep[k]:
                    break
            if keep[k]:
                break
    a["keep"] = keep
owner = [(key, k) for key, a in parts.items() for k in range(len(a["i"]))]
found = 0
for eyes in EYES:
    n = 260_000
    start = eyes[r.integers(len(eyes), size=n)] + r.uniform(-0.12, 0.12, (n, 3))
    ways = r.normal(size=(n, 3))
    for p, d in zip(start.tolist(), ways.tolist()):
        at, out, k, _ = tree.ray_cast(Vector(p), Vector(d), 30.0)
        if at is not None:
            key, t = owner[k]
            if (out.dot(Vector(d)) < 0 or key[1] in thin) and not parts[key]["keep"][t]:
                parts[key]["keep"][t] = True
                found += 1
for a in parts.values():
    a["i"] = a["i"][a.pop("keep")]
print("seen", sum(len(a["i"]) for a in parts.values()), "triangles,", found, "of them by looking about", flush=True)

# --- The scene -----------------------------------------------------------------------------------------------------
ALBEDO = dict(oak=(0.32, 0.25, 0.18), plaster=(0.39, 0.33, 0.24), cloth=(0.36, 0.25, 0.1), rope=LINEN, stone=(0.32, 0.285, 0.23), iron=(0.02, 0.016, 0.013))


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


def add(name, p, i, m=None, c=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata(spot(np.asarray(p, float)).tolist(), [], np.asarray(i, int).tolist())
    if c is not None:
        me.color_attributes.new("Col", "FLOAT_COLOR", "POINT").data.foreach_set("color", np.concatenate([np.clip(c[:, :3], 0, 6), np.ones((len(c), 1))], 1).astype(np.float32).ravel())
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    if m:
        me.materials.append(m)
    return o


for (z, name), a in parts.items():
    if name not in SHINING and name != "wax":
        add(f"{z} {name}", a["p"], a["i"], dull(name, ALBEDO.get(name, (1, 1, 1)), True), a["c"])


def slabs(name, boxes, colour):
    p, i = [], []
    for u0, u1, y0, y1, v0, v1 in boxes:
        n = len(p)
        p += [HOUSE.at(u, y, v) for v in (v0, v1) for y in (y0, y1) for u in (u0, u1)]
        i += [[n + k for k in q] for q in ((0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5))]
    add(name, p, i, dull(name, colour))


# What is left of the house, a hair behind its own faces, and above it all a roof. So no light comes in where two
# things meet.
# The new corridor is open to this one, and the door that nobody opens stands a little way into its wall.
e = 0.03
AIR = [*loft.hollows(0.0), *((a, b, c - FLOOR, d - FLOOR, v0, v1) for a, b, c, d, v0, v1 in hollow.rooms("level")), (loft.SHUT.line[1] + 0.05, HALL[0], 0.0, loft.SHUT.high, *loft.SHUT.along)]
shell = [(a + e, b - e, c + e, d - e, v0 + e, v1 - e) for a, b, c, d, v0, v1 in hollow.left((0.0, 20.0, LANDING, HIGH, 0.0, DEEP), AIR) if b - a > 3 * e and d - c > 3 * e and v1 - v0 > 3 * e]
slabs("shell", [*shell, (0, 20, HIGH + 0.03, HIGH + 3, 0, DEEP)], (0.05, 0.05, 0.05))
h = 0.03
for name, (which, a, b) in DOORS.items():
    at = dict(east=(HALL[1] + ROOMS["mere"][0]) / 2, west=(HALL[0] + ROOMS["pell"][1]) / 2, end=(loft.END + ROOMS["chamber"][2]) / 2)[which]
    slabs(name + " leaf", [(a, b, 0, DOOR, at - h, at + h) if which == "end" else (at - h, at + h, 0, DOOR, a, b)], tuple(loft.PAINT[name]))
for key in loft.NEW:
    door = plan.DOORS[key]
    if door.leaf:
        # It hangs at the far face of the wall.
        far = door.line[1] - 0.06 if key == "closet" else door.line[2]
        box = (far, far + 0.06, 0, door.high, *door.along) if door.line[0] == "u" else (*door.along, 0, door.high, far, far + 0.06)
        slabs(key + " leaf", [box], tuple(loft.PAINT[key]))
# The passage, with its two ends, and the houses over the Cut.
slabs("passage", [(8.9, 9.06, -FLOOR, -1.3, 0, 17.8), (9.0, 10.92, -FLOOR - 0.1, -FLOOR, 0, 17.8), (9.0, 10.92, 2.56 - FLOOR, 2.7 - FLOOR, 0, 17.8), (9.0, 11.0, -FLOOR, -1.3, 0.35, 0.45), (9.0, 11.0, -FLOOR, -1.3, 17.8, 17.9)], (0.28, 0.22, 0.15))
slabs("over the way", [(46, 47, -FLOOR, 5.5, -40, 60), (20.05, 46, -FLOOR - 0.1, -FLOOR, -40, 60)], (0.33, 0.29, 0.23))

# --- The probes ----------------------------------------------------------------------------------------------------
FINE = dict(FINE, oak=0.45, stone=0.25)
cuts = {key: divide(a, FINE[key[1]], flames[key[0]] or [np.zeros(3)]) if key[1] in FINE else None for key, a in parts.items()}
where, way, count = [], [], {}
for key, a in parts.items():
    if key[1] in SHINING:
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
    count[key] = len(q)
# What stands on the flats of the chamber and lies in the beds, and who walks there, is no part of these meshes. How much of the
# day a white leaf has there is for the game, which has a lamp in each window for them.
LOOSE = [(z, u, y, v, d) for z, u, y, v in (
    (4, 19.15, 0.82, 24.17), (4, 19.15, 0.82, 23.70), (4, 18.42, 0.54, 24.15), (4, 15.50, 0.66, 25.60), (4, 15.31, 0.66, 23.25), (4, 18.50, 1.50, 27.42), (4, 16.80, 1.30, 26.80),
    (4, 19.64, 0.70, 22.53), (4, 17.30, 0.10, 23.40), (4, 17.30, 1.45, 23.40), (4, 18.60, 1.45, 22.50), (1, 17.60, 0.80, 13.41), (1, 17.20, 0.80, 9.92), (1, 16.50, 1.45, 11.60), (2, 18.40, 0.80, 19.01), (2, 16.50, 1.45, 16.80))
    for d in ((0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1))]
where.append(np.array([HOUSE.at(*l[1:4]) for l in LOOSE]))
way.append(np.array([HOUSE.at(*np.add(l[1:4], l[4])) - HOUSE.at(*l[1:4]) for l in LOOSE]))
q, n = np.concatenate(where), np.concatenate(way)
print("probes", len(q), flush=True)
x = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
x /= np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-9)
y = np.cross(n, x)
s = 0.0006
probes = np.stack([q + x * s, q - x * s / 2 + y * s, q - x * s / 2 - y * s], 1).reshape(-1, 3)
turned = np.einsum("ij,ij->i", np.cross(probes[1::3] - probes[::3], probes[2::3] - probes[::3]), n) < 0
i = np.arange(len(probes)).reshape(-1, 3)
i[turned] = i[turned][:, ::-1]
leaves = add("probes", probes, i, dull("white", (1, 1, 1)))
leaves.data.color_attributes.new("light", "FLOAT_COLOR", "POINT")
leaves.data.color_attributes.active_color = leaves.data.color_attributes["light"]
leaves.visible_diffuse = leaves.visible_shadow = leaves.visible_glossy = False


# --- The lamps -----------------------------------------------------------------------------------------------------
def lamp(p, size, lumens, colour=WARM):
    light = bpy.data.lights.new("lamp", "POINT")
    light.energy, light.color, light.shadow_soft_size = lumens * EXPOSED, colour, size
    o = bpy.data.objects.new("lamp", light)
    o.location = (p[0], -p[2], p[1])
    scene.collection.objects.link(o)
    return o


always = [lamp(l[:3], l[3], l[4]) for zone in zones for l in zone.always.lights]
always += [lamp(HOUSE.at(*p), 0.4, much, (1.0, 0.86, 0.66)) for name in ("hall", "chamber") for p, much in FILL[name]]
always += [lamp(HOUSE.at(*p), 0.1, much) for p, much in PASSAGE + WESTWARD]
evening = [lamp(l[:3], l[3], l[4]) for zone in zones for l in zone.evening.lights]
evening += [lamp(HOUSE.at(*p), 0.4, much, (1.0, 0.86, 0.66)) for zone in zones[1:] for p, much in FILL[zone.name]]
# The sky in a window is a lamp as large as the hole. A few rays of the sky itself would find it, and the corners were full
# of spots. Up to the eaves over the way it is dimmer, and so it gives a little less.
panes = []
for name, (a, b) in WINDOWS.items():
    light = bpy.data.lights.new("pane", "AREA")
    light.shape, light.size, light.size_y = "RECTANGLE", b - a, HEAD - SILL
    light.energy = np.pi * light.size * light.size_y * 0.85
    o = bpy.data.objects.new("pane", light)
    p, to = (HOUSE.at(u, (SILL + HEAD) / 2, (a + b) / 2) for u in (OUTSIDE - 0.03, OUTSIDE - 1))
    o.location = (p[0], -p[2], p[1])
    o.rotation_euler = Vector((to[0] - p[0], -(to[2] - p[2]), to[1] - p[1])).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(o)
    panes.append(o)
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


def bake(these, samples=SAMPLES):
    sky.default_value = (0, 0, 0, 1)
    for o in always + evening + panes:
        o.hide_render = o not in these
    scene.cycles.samples = samples
    bpy.ops.object.bake(type="DIFFUSE")
    c = np.empty(len(probes) * 4, np.float32)
    leaves.data.color_attributes["light"].data.foreach_get("color", c)
    print("baked", flush=True)
    return c.reshape(-1, 3, 4)[:, :, :3].mean(1)


# Without the fill the lamp of a neighbour would leave their corners black.
soft = lambda light, most: light / (1 + light.max(1, keepdims=True) / most)
day = bake(panes).mean(1, keepdims=True)
LIGHT = np.concatenate([soft(bake(always) * 1.7, GLARE), MOST * (1 - np.exp(-(day * DAYLIGHT + EVEN) / MOST)), soft(bake(evening) * EVENING, GLARE)], 1).astype(float)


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
    """Take the grain out of the light, as in bake.py."""
    _, same = np.unique(np.concatenate([a["p"].round(3), a["n"].round(1)], 1), axis=0, return_inverse=True)
    same = same.ravel()
    n = same.max() + 1
    much = np.zeros(n)
    np.add.at(much, same, 1)
    got = np.zeros((n, light.shape[1]))
    np.add.at(got, same, light)
    got /= much[:, None]
    i = same[(a["i"][a["leaf"]] if "leaf" in a else a["i"]).astype(int)]
    e = np.concatenate([i[:, (0, 1)], i[:, (1, 2)], i[:, (2, 0)]])
    e = np.concatenate([e, e[:, ::-1]])
    for _ in range(3):
        for part in (slice(0, 3), slice(3, 4), slice(4, 7)):
            v = got[:, part].sum(1)
            near = np.abs(v[e[:, 0]] - v[e[:, 1]]) < 0.25 * np.maximum(v[e[:, 0]], v[e[:, 1]]) + 0.006
            total, many = got[:, part].copy(), np.ones(n)
            np.add.at(total, e[near, 1], got[e[near, 0], part])
            np.add.at(many, e[near, 1], 1)
            got[:, part] = (got[:, part] + total / many[:, None]) / 2
    return got[same]


# --- Three colours for every corner, and one mesh for each room and picture ----------------------------------------
at, whole = 0, {}
for key, a in parts.items():
    z, name = key
    if name in SHINING:
        a["c"] = a["c"][:, :3] * SHINING[name]
        a["d"] = a["e"] = np.zeros((len(a["p"]), 3))
        a["uv"] = a["uv"] * 0
        whole.setdefault((z, "glow"), []).append(a)
        continue
    size = count[key]
    light = LIGHT[at:at + size]
    if cuts[key] is not None:
        light = spread(a, covered(q[at:at + size], n[at:at + size]), light)
    light = calm(a, light)
    at += size
    mesh, tint, picture = KINDS[name]
    tint = a["c"][:, :3] * tint
    a["c"], a["d"], a["e"] = tint * light[:, :3], tint * light[:, 3:4], tint * light[:, 4:7]
    if cuts[key] is not None:
        look = lambda *them: curve(sum(them) * picture)
        a["i"] = join(a, cuts[key], [look(a["c"]), look(a["d"] * NOON), look(a["c"], a["e"])], 3.6)
    if picture == 1:
        a["uv"] = a["uv"] * 0
    whole.setdefault((z, mesh), []).append(a)

keep, files = {}, []
fine = lambda c: 2 * np.sqrt(np.clip(c, 0, 4))
up = np.array([0, FLOOR, 0])
total = [0, 0]
for (z, mesh), them in sorted(whole.items()):
    first, all_ = 0, {k: [] for k in ("p", "n", "uv", "c", "d", "e", "i")}
    for a in them:
        for k in ("p", "n", "uv", "c", "d", "e"):
            all_[k].append(a[k])
        all_["i"].append(a["i"].astype(int) + first)
        first += len(a["p"])
    a = weld({k: np.concatenate(v) for k, v in all_.items()}, ("p", "uv", "c", "d", "e"))
    for k in ("p", "n", "uv", "c", "d", "e"):
        keep[f"{z}_{mesh}_{k}"] = a[k] = a[k].astype(np.float32)
    keep[f"{z}_{mesh}_i"] = a["i"]
    files.append(batch(f"{z} {mesh}", a["p"] + up, a["n"], a["uv"], fine(a["c"]), a["i"]))
    total[0] += len(a["p"])
    total[1] += len(a["i"])
    for sign, k, sun in (("+", "d", NOON), ("*", "e", 1.0)):
        if mesh == "glow":
            continue
        lit = (curve(a[k] * PICTURE[mesh] * sun).max(1) * 255 > 5)[a["i"]].any(1)
        if lit.sum() < 40:
            continue
        used, faces = np.unique(a["i"][lit], return_inverse=True)
        files.append(batch(f"{z}{sign}{mesh}", a["p"][used] + up, a["n"][used], a["uv"][used], fine(a[k][used]), faces.reshape(-1, 3).astype(np.uint32)))
        total[0] += len(used)
        total[1] += int(lit.sum())
for z, zone in enumerate(zones):
    b = zone.evening.batches["flame"]
    if b.i:
        a = weld({k: v for k, v in b.arrays().items() if k in ("p", "n", "uv", "c", "i")}, ("p", "c"))
        files.append(batch(f"{z}*flame", a["p"] + up, a["n"], a["uv"] * 0, fine(a["c"][:, :3]), a["i"]))
        for k in ("p", "n", "uv", "c", "i"):
            keep[f"{z}_flame_{k}"] = a[k]

places = HERE.parents[1] / "assets/places"
data = b"".join([b"OXLOFT01", struct.pack("<2I", len(files), 0), *files])
(places / "hungry_ox_loft.bin").write_bytes(data)
numbers = lambda *them: "\t".join(f"{x:.4f}".rstrip("0").rstrip(".") for x in them)
rows = ["# Written by scripts/hungry_ox/loft_bake.py. Over the floor of the house: what stands on the loft, and its lamps."]
for z, zone in enumerate(zones):
    for ring, low, high in zone.always.solids:
        rows.append(f"thing\t{z}\t" + numbers(low + FLOOR, high + FLOOR, *np.asarray(ring, float).ravel()))
    for word, them in (("lamp", zone.always.lights), ("candle", zone.evening.lights)):
        rows += [f"{word}\t{z}\t" + numbers(l[0], l[1] + FLOOR, l[2], l[4]) for l in them]
# For each of LOOSE: where it is and which way it looks, and the three lights on it, with that of the day as one number.
rows += [f"white\t{z}\t" + numbers(u, y + FLOOR, v, *d, *much) for (z, u, y, v, d), much in zip(LOOSE, LIGHT[-len(LOOSE):])]
(places / "hungry_ox_loft.tsv").write_text("\n".join(rows) + "\n")
OUT.parent.mkdir(parents=True, exist_ok=True)
np.savez_compressed(OUT, **keep)
print(f"{len(data)} bytes, {len(files)} batches, {total[0]} corners and {total[1]} triangles", flush=True)
