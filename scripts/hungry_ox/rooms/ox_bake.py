"""Work out the light in one of the new rooms of the Hungry Ox, and write the room for the game.

    blender --background --threads 4 --python scripts/hungry_ox/rooms/ox_bake.py -- ROOM OUT.npz
        [--draft] [--samples 96] [--city terraces] [--write]

It goes as in `../loft_bake.py`: a tiny white leaf stands before each corner, and what it gives back is what the corner has.
Every corner gets three colours: `c` from what always burns, `d` from the sky for a sky of 1 on a wall outside, and `e`
from what somebody lights at dusk. The doors with a leaf are shut, but those of the kitchen, and by the open ones comes
what `plan.py` says.

OUT.npz is for ox_look.py. `--draft` takes a fraction of the time: the grain is coarse, and what nobody can see is left in.
`--write` writes `assets/places/ox_rooms/ROOM.bin` and `.tsv`, and wants the whole light.
"""
import multiprocessing
import struct
import sys
import time
from math import pi
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import pictures  # noqa: E402
import plan  # noqa: E402
from shell import HOUSE, build  # noqa: E402

sys.path.insert(0, str(HERE.parent))  # The yards that the tools come from have a pack.py each.
from mesh import curve, divide, join, weld  # noqa: E402
from pack import batch  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
want = lambda name, other: ARGS[ARGS.index(name) + 1] if name in ARGS else other
NAME, OUT, CITY = ARGS[0], Path(ARGS[1]), want("--city", "level")
DRAFT, WRITE = "--draft" in ARGS, "--write" in ARGS
SAMPLES = int(want("--samples", "20" if DRAFT else "96"))
assert not (DRAFT and WRITE), "a draft is not for the game"
EXPOSED, WARM = 1 / (1.2 * 2**12.8), (1.0, 0.66, 0.34)
# How the eye takes it: what always burns, the day, and the lamps of the evening count for so much, and nothing in
# the light of a flame takes more than `glare`. A room may have a TONE of its own, but it lies beside the others.
# `about` and `way` are for the fill and for the day from the ways in, by themselves.
TONE = dict(always=1.7, day=19.0, evening=2.4, glare=1.1, even=0.10, about=1.0, way=1.0)
MOST = 0.90
NOON = np.array([1.8, 1.7, 1.5])
began = time.time()
say = lambda *them: print(f"[{time.time() - began:5.0f} s]", *them, flush=True)

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene
spot = lambda p: np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)
room, module = build(NAME, CITY)
TONE.update(getattr(module, "TONE", {}))
kits = (room.always, room.evening)
parts = {name: b.arrays() for name, b in room.always.batches.items() if b.i and name not in ("flame", "blaze")}
flames = [np.array(l[:3]) for k in kits for l in k.lights] or [np.zeros(3)]
say("made", sum(len(a["i"]) for a in parts.values()), "triangles")

# --- What nobody can see -------------------------------------------------------------------------------------------
r = np.random.default_rng(7)
THIN = {"cloth", "glow", "lit", "rope", "wax", "iron", "clay", "linen", "sacking", "straw", "forged", "copper", "wicker"}


def crossed(ring, p):
    """Which of the points (x, z) lie in a ring of corners."""
    a, b = ring, np.roll(ring, -1, 0)
    inside = np.zeros(len(p), bool)
    for (x0, z0), (x1, z1) in zip(a, b):
        if z0 != z1:
            inside ^= ((p[:, 1] > z0) != (p[:, 1] > z1)) & (p[:, 0] < (x1 - x0) * (p[:, 1] - z0) / (z1 - z0) + x0)
    return inside


def eyes(n):
    """Where somebody's eyes can be: over the floor, in no piece of furniture, and in the doorways."""
    out = []
    for u0, u1, v0, v1 in room.floors:
        out.append(np.stack([r.uniform(u0 + 0.2, u1 - 0.2, 4 * n), np.concatenate([r.uniform(0.35, 1.3, n), r.uniform(1.3, 2.05, 3 * n)]), r.uniform(v0 + 0.2, v1 - 0.2, 4 * n)], 1))
    p = np.array([HOUSE.at(*e) for e in np.concatenate(out)])
    free = np.ones(len(p), bool)
    for ring, low, high in room.always.solids:
        free &= ~(crossed(np.asarray(ring, float).reshape(-1, 2), p[:, (0, 2)]) & (p[:, 1] > low - 0.05) & (p[:, 1] < high + 0.1))
    p = r.permutation(p[free])[:n]
    door = []
    for w in room.w.values():
        for key, a, b, lo, hi, _ in w.holes:
            door += [w.f.at(r.uniform(a, b), r.uniform(max(lo, 0.9), min(hi, 2.0)), -r.uniform(0.05, 0.3)) for _ in range(8 if key != "window" else 0)]
    return np.concatenate([p, np.array(door).reshape(-1, 3)])


if not DRAFT:
    first, corner, face = 0, [], []
    for a in parts.values():
        corner.append(a["p"].astype(float))
        face.append(a["i"].astype(int) + first)
        first += len(a["p"])
    tree = BVHTree.FromPolygons(np.concatenate(corner).tolist(), np.concatenate(face).tolist())
    EYES = eyes(170)
    spots = r.dirichlet((1, 1, 1), 32)
    spots[0] = 1 / 3
    # Of a wall, a corner may stand out from behind a post, or of a table from behind the foot of a candlestick, and the rest of the piece not.
    rim = [np.roll((0.97 - 0.94 * s, 0.01 + 0.94 * s, 0.02), k) for k in range(3) for s in np.linspace(0, 1, 7)]
    owner = [(name, k) for name, a in parts.items() for k in range(len(a["i"]))]

    def seen(job):
        """Of some triangles, which an eye can come to."""
        name, lo, hi = job
        also = rim if name not in THIN else []
        a = parts[name]
        t = a["p"].astype(float)[a["i"][lo:hi].astype(int)]
        out = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
        area = np.linalg.norm(out, axis=1) / 2
        out /= np.maximum(2 * area[:, None], 1e-12)
        # Of what stands behind a timber often no more than an edge shows, and a few places would miss it.
        asked = np.clip(area / 0.002, 12, 32).astype(int)
        keep = np.zeros(len(t), bool)
        cast = tree.ray_cast
        for k in range(len(t)):
            for way in [out[k], -out[k]] if name in THIN else [out[k]]:
                to = EYES - t[k].mean(0)
                far = np.linalg.norm(to, axis=1)
                who = np.flatnonzero((to @ way > 0.01 * far) & (far > 0.02))
                who = who[np.argsort(far[who])][:90]
                if not len(who):
                    continue
                for s in [*spots[:asked[k]], *(also if area[k] > 0.0003 else ())]:
                    p = s @ t[k] + way * 0.002
                    d = EYES[who] - p
                    long = np.linalg.norm(d, axis=1).tolist()
                    p = Vector(p)
                    if any(cast(p, e, far_)[0] is None for e, far_ in zip(d.tolist(), long)):
                        keep[k] = True
                        break
                if keep[k]:
                    break
        return keep

    def about(seed):
        """What one meets who looks about, as the numbers of triangles."""
        g = np.random.default_rng(seed)
        n = 120_000
        got = set()
        for p, d in zip((EYES[g.integers(len(EYES), size=n)] + g.uniform(-0.12, 0.12, (n, 3))).tolist(), g.normal(size=(n, 3)).tolist()):
            at, out, k, _ = tree.ray_cast(Vector(p), Vector(d), 30.0)
            if at is not None and (out.dot(Vector(d)) < 0 or owner[k][0] in THIN):
                got.add(k)
        return got

    jobs = [(name, lo, min(lo + 800, len(a["i"]))) for name, a in parts.items() for lo in range(0, len(a["i"]), 800)]
    with multiprocessing.get_context("fork").Pool(4) as pool:
        kept = pool.map(seen, jobs, 1)
        met = set().union(*pool.map(about, range(4)))
    for a in parts.values():
        a["keep"] = np.zeros(len(a["i"]), bool)
    for (name, lo, hi), keep in zip(jobs, kept):
        parts[name]["keep"][lo:hi] = keep
    for k in met:
        parts[owner[k][0]]["keep"][owner[k][1]] = True
    for name, a in parts.items():
        keep = a.pop("keep")
        if name in ("plaster", "clay"):
            # What lies behind the stones of a wall shows in a joint here and there, and no ray finds that. It is large, and so it costs little.
            t = a["p"][a["i"].astype(int)]
            keep |= np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1) / 2 > 0.02
        a["i"] = a["i"][keep]
    parts = {name: a for name, a in parts.items() if len(a["i"])}
    say("seen", sum(len(a["i"]) for a in parts.values()), "triangles of them")

# --- The scene -----------------------------------------------------------------------------------------------------
SHINING = pictures.SHINING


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


for name, a in parts.items():
    if name not in SHINING and name != "wax":
        # What it gives back in the light of this scene: its brush, by the tint and the picture that lie over it.
        mesh, _ = pictures.KINDS[name]
        add(name, a["p"], a["i"], dull(name, tuple(pictures.tint(name) * pictures.even(mesh)), True), a["c"])


def slabs(name, boxes, colour):
    p, i = [], []
    for u0, u1, y0, y1, v0, v1 in boxes:
        n = len(p)
        p += [HOUSE.at(u, y, v) for v in (v0, v1) for y in (y0, y1) for u in (u0, u1)]
        i += [[n + k for k in q] for q in ((0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5))]
    add(name, p, i, dull(name, colour))


# The house about the room, a hair behind its own faces, with its holes. So no light comes in where two things meet.
e, thick = 0.03, 0.5
air = [(u0 - e, u1 + e, -0.06 if NAME != "store" else -0.06, room.high + e, v0 - e, v1 + e) for u0, u1, v0, v1 in room.floors]
spills, skies = [], []
for wall, w in zip(plan.walls(NAME).values(), room.w.values()):
    for key, a, b, lo, hi, what in w.holes:
        q = np.array([w.f.at(x, y, z) for x in (a - e, b + e) for y in (lo - e, hi + e) for z in (0.0, -thick - 0.1)]) - HOUSE.o
        u, v = q @ HOUSE.x, q @ HOUSE.z
        air.append((u.min(), u.max(), lo - e, hi + e, v.min(), v.max()))
        mid = (a + b) / 2
        if key == "window":
            skies.append((w.f.at(mid, (lo + hi) / 2, -0.44), w.f.at(mid, (lo + hi) / 2, 1.0), b - a, hi - lo, what.sky))
        elif not (what.leaf and what.leaf[1] == "closed"):
            spills.append((w.f.at(mid, max(lo + 0.5, 1.75), -1.0), what.spill[what.rooms.index(NAME)]))


def solid(part, air):
    """What is left of a box when the air is taken out of it, in boxes."""
    inside = [tuple(f(a, b) for a, b, f in zip(h, part, (max, min) * 3)) for h in air]
    inside = [h for h in inside if h[0] < h[1] and h[2] < h[3] and h[4] < h[5]]
    cuts = [sorted({part[2 * k], part[2 * k + 1], *(v for h in inside for v in h[2 * k:2 * k + 2])}) for k in range(3)]
    full = np.ones([len(c) - 1 for c in cuts], bool)
    for h in inside:
        full[tuple(slice(c.index(h[2 * k]), c.index(h[2 * k + 1])) for k, c in enumerate(cuts))] = False
    boxes = []
    while full.any():
        first = np.argwhere(full)[0]
        end = first + 1
        for axis in (1, 0, 2):
            while end[axis] < full.shape[axis]:
                grown = [slice(a, b) for a, b in zip(first, end)]
                grown[axis] = slice(end[axis], end[axis] + 1)
                if not full[tuple(grown)].all():
                    break
                end[axis] += 1
        full[tuple(slice(a, b) for a, b in zip(first, end))] = False
        boxes.append(tuple(cuts[k][x[k]] for k in range(3) for x in (first, end)))
    return boxes


u0, u1, v0, v1 = (f(box[k] for box in room.floors) for k, f in enumerate((min, max, min, max)))
slabs("shell", solid((u0 - thick, u1 + thick, -0.5, room.high + 0.5, v0 - thick, v1 + thick), air), (0.05, 0.05, 0.05))
for key, door, shut, open_ in room.leaves():
    add("leaf " + key, open_ if door.leaf[1] == "open" else shut, [(0, 1, 2, 3)], dull("leaf", door.paint))

# --- The probes ----------------------------------------------------------------------------------------------------
rough = 1.7 if DRAFT else 1.0
FINE = {name: pictures.FINE.get(pictures.KINDS[name][0], 0.3) * rough for name in ("oak", "plaster", "stone", "brick") if name in parts}
FINE.update({name: size * rough for name, size in getattr(module, "FINE", {}).items() if name in parts})
near = lambda name: [(np.asarray(p, float), far, small) for p, far, small, of in getattr(module, "TOUCHES", []) if of == name]
cuts = {name: divide(a, FINE[name], flames, near(name)) if name in FINE else None for name, a in parts.items()}
where, way, count = [], [], {}
for name, a in parts.items():
    if name in SHINING:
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
say("probes", len(q))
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


def fill():
    """What the walls and bodies throw about that no lamp does: soft lights that nobody sees, over the whole floor."""
    own = getattr(module, "FILL", None)
    if own is not None:
        return [(HOUSE.at(*p), much) for p, much in own]
    out = []
    for u0, u1, v0, v1 in room.floors:
        a, b = (max(1, round((hi - lo) / 2.6)) for lo, hi in ((u0, u1), (v0, v1)))
        out += [(HOUSE.at(u0 + (u1 - u0) * (i + 0.5) / a, min(1.4, room.high * 0.55), v0 + (v1 - v0) * (j + 0.5) / b), 5_200 * (u1 - u0) * (v1 - v0) / a / b) for i in range(a) for j in range(b)]
    return out


always = [lamp(l[:3], l[3], l[4]) for l in room.always.lights] + [lamp(p, 0.18, much) for p, much in spills if much]
evening = [lamp(l[:3], l[3], l[4]) for l in room.evening.lights]
# The one fill serves both, and half of it is in the evening's share where something always burns.
about = [lamp(p, 0.4, much, (1.0, 0.86, 0.66)) for p, much in fill()] if always or evening else []
# The sky in a window is a lamp as large as the hole.
panes = []
for p, to, wide, high, much in skies:
    light = bpy.data.lights.new("pane", "AREA")
    light.shape, light.size, light.size_y = "RECTANGLE", wide, high
    light.energy = pi * wide * high * much
    o = bpy.data.objects.new("pane", light)
    o.location = (p[0], -p[2], p[1])
    o.rotation_euler = Vector((to[0] - p[0], -(to[2] - p[2]), to[1] - p[1])).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(o)
    panes.append(o)
ways = []
# What comes in by day through a way that has no leaf, or one that stands open, as a share of the sky.
for w in room.w.values():
    for key, a, b, lo, hi, what in w.holes:
        much = getattr(module, "DAYSPILL", {}).get(key, 0.0)
        if much:
            light = bpy.data.lights.new("way", "AREA")
            light.shape, light.size, light.size_y = "RECTANGLE", b - a, hi - lo
            light.energy = pi * (b - a) * (hi - lo) * much
            o = bpy.data.objects.new("way", light)
            p, to = w.f.at((a + b) / 2, (lo + hi) / 2, -0.15), w.f.at((a + b) / 2, (lo + hi) / 2, 1.0)
            o.location = (p[0], -p[2], p[1])
            o.rotation_euler = Vector((to[0] - p[0], -(to[2] - p[2]), to[1] - p[1])).to_track_quat("-Z", "Y").to_euler()
            scene.collection.objects.link(o)
            ways.append(o)
# A room may have a brighter piece of sky far outside, so that the shape of the window falls on its floor: from where, to where, how broad, how high and how
# bright. `way` in its TONE says how much of it counts, beside the `day` of the window itself.
for p, to, wide, high, much in getattr(module, "SKIES", ()):
    light = bpy.data.lights.new("far", "AREA")
    light.shape, light.size, light.size_y = "RECTANGLE", wide, high
    light.energy = pi * wide * high * much
    o = bpy.data.objects.new("far", light)
    p, to = HOUSE.at(*p), HOUSE.at(*to)
    o.location = (p[0], -p[2], p[1])
    o.rotation_euler = Vector((to[0] - p[0], -(to[2] - p[2]), to[1] - p[1])).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(o)
    ways.append(o)
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
world.node_tree.nodes["Background"].inputs[0].default_value = (0, 0, 0, 1)

scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", SAMPLES, False
scene.cycles.max_bounces = scene.cycles.diffuse_bounces = 6
scene.render.bake.use_pass_direct = scene.render.bake.use_pass_indirect = True
scene.render.bake.use_pass_color = False
scene.render.bake.target = "VERTEX_COLORS"
for o in scene.objects:
    o.select_set(False)
leaves.select_set(True)
bpy.context.view_layer.objects.active = leaves


def bake(these, what, most=1.2):
    """The light of some of the lamps. `most` is what one bounce may bring: the day is so weak beside the lamps that a single one from the
    frame of a window would else leave a white spot on a table."""
    if not these:
        return np.zeros((len(q), 3), np.float32)
    scene.cycles.sample_clamp_indirect = most
    for o in always + evening + about + panes + ways:
        o.hide_render = o not in these
    bpy.ops.object.bake(type="DIFFUSE")
    c = np.empty(len(probes) * 4, np.float32)
    leaves.data.color_attributes["light"].data.foreach_get("color", c)
    say("baked", what)
    return c.reshape(-1, 3, 4)[:, :, :3].mean(1)


# Each kind of light by itself, so that `--parts FILE` can keep them: with the file there, and the same shapes, a room is toned again in
# no time. The spill and the fill are made with the numbers of the file that kept them.
# What one bounce of the day may bring. A large room with few windows wants less, and then a stronger `day` in its TONE.
BOUNCE = getattr(module, "BOUNCE", 0.03)
PARTS = want("--parts", None)
kept = dict(np.load(PARTS)) if PARTS and Path(PARTS).exists() else {}
if kept and kept["day"].shape[0] != len(q):
    say("the shapes have changed since", PARTS)
    kept = {}
if not kept:
    kept = dict(always=bake(always, "what always burns"), about=bake(about, "what the walls throw about"), day=bake(panes, "the day", BOUNCE), way=bake(ways, "the day from the ways in", BOUNCE), evening=bake(evening, "the evening"))
    if PARTS:
        np.savez(PARTS, **{name: light.astype(np.float32) for name, light in kept.items()})
# The edge of a shadow that goes aslant over a surface would be a row of beads, one for each corner that has it. So on what the room names in
# SOFT the light of a corner is taken together with that of those so near to it that look the same way.
for name, wide in getattr(module, "SOFT", {}).items():
    if name in count:
        first = sum(c for other, c in list(count.items())[:list(count).index(name)])
        own = np.arange(first, first + count[name])
        cell = np.floor(q[own] / wide).astype(int)
        home = {}
        for k, key in zip(own, map(tuple, cell)):
            home.setdefault(key, []).append(k)
        home = {key: np.array(who) for key, who in home.items()}
        new = {part: light.copy() for part, light in kept.items()}
        for key, who in home.items():
            about_ = np.concatenate([home[o] for d in np.ndindex(3, 3, 3) if (o := (key[0] + d[0] - 1, key[1] + d[1] - 1, key[2] + d[2] - 1)) in home])
            d2 = ((q[who][:, None] - q[about_][None]) ** 2).sum(-1)
            much = np.exp(-d2 / (2 * (wide * 0.5) ** 2)) * (n[who] @ n[about_].T > 0.8) * (d2 < wide * wide)
            much /= much.sum(1, keepdims=True)
            for part in kept:
                new[part][who] = much @ kept[part][about_]
        kept = new
        say("made softer", name)
soft = lambda light, most: light / (1 + light.max(1, keepdims=True) / most)
day = (kept["day"] + kept["way"] * TONE["way"]).mean(1, keepdims=True)
LIGHT = np.concatenate([
    soft((kept["always"] + kept["about"] * TONE["about"] * bool(always)) * TONE["always"], TONE["glare"]),
    MOST * (1 - np.exp(-(day * TONE["day"] + (TONE["even"] if panes or ways else 0.0)) / MOST)),
    soft((kept["evening"] + kept["about"] * TONE["about"] * ((0.5 if always else 1.0) if evening else 0.0)) * TONE["evening"], TONE["glare"]),
], 1).astype(float)

first, corner, face = 0, [], []
for name, a in parts.items():
    corner.append(a["p"].astype(float))
    face.append(a["i"][a["leaf"]].astype(int) + first if "leaf" in a else a["i"].astype(int) + first)
    first += len(a["p"])
tree = BVHTree.FromPolygons(np.concatenate(corner).tolist(), np.concatenate(face).tolist())


def covered(q, n):
    """What stands inside a rail or a post has no light of its own."""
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
    i = same[(a["i"][a["leaf"]] if "leaf" in a else a["i"]).astype(int)]
    e = np.concatenate([i[:, (0, 1)], i[:, (1, 2)], i[:, (2, 0)]])
    e = np.concatenate([e, e[:, ::-1]])
    # In a deep shadow nearly all comes by chance. No corner is lighter or darker than all of those beside it.
    for _ in range(3):
        least, most = np.full_like(got, np.inf), np.zeros_like(got)
        np.minimum.at(least, e[:, 1], got[e[:, 0]])
        np.maximum.at(most, e[:, 1], got[e[:, 0]])
        alone = ~np.isfinite(least)
        got = np.where(alone, got, np.clip(got, np.where(alone, 0, least), np.where(alone, 0, most)))
    # The light of the sky has no hard shadows, and may be calmed more than that of a flame. A room says in CALM how much, and how often.
    far, often = getattr(module, "CALM", (0.60, 6))
    for turn in range(max(3, often)):
        for part, much_ in ((slice(0, 3), 0.25), (slice(3, 4), far), (slice(4, 7), 0.25))[slice(None) if turn < 3 else slice(1, 2)]:
            v = got[:, part].sum(1)
            near = np.abs(v[e[:, 0]] - v[e[:, 1]]) < much_ * np.maximum(v[e[:, 0]], v[e[:, 1]]) + 0.006
            total, many = got[:, part].copy(), np.ones(n)
            np.add.at(total, e[near, 1], got[e[near, 0], part])
            np.add.at(many, e[near, 1], 1)
            got[:, part] = (got[:, part] + total / many[:, None]) / 2
    return got[same]


# --- Three colours for every corner, and one mesh for each picture -------------------------------------------------
at, whole = 0, {}
for name, a in parts.items():
    if name in SHINING:
        a["c"] = a["c"][:, :3] * SHINING[name]
        a["d"] = a["e"] = np.zeros((len(a["p"]), 3))
        a["uv"] = a["uv"] * 0
        whole.setdefault("glow", []).append(a)
        continue
    size = count[name]
    light = LIGHT[at:at + size]
    if cuts[name] is not None and not DRAFT:
        light = spread(a, covered(q[at:at + size], n[at:at + size]), light)
    light = calm(a, light)
    at += size
    mesh, _ = pictures.KINDS[name]
    even = pictures.even(mesh)
    tint = a["c"][:, :3] * pictures.tint(name)
    a["c"], a["d"], a["e"] = tint * light[:, :3], tint * light[:, 3:4], tint * light[:, 4:7]
    if cuts[name] is not None:
        look = lambda *them: curve(sum(them) * even)
        a["i"] = join(a, cuts[name], [look(a["c"]), look(a["d"] * NOON), look(a["c"], a["e"])], 3.6)
    if mesh == "plain":
        a["uv"] = a["uv"] * 0
    whole.setdefault(mesh, []).append(a)

keep, files, total = {}, [], [0, 0]
fine = lambda c: 2 * np.sqrt(np.clip(c, 0, 4))


def into_file(name, a, c, i):
    assert len(name) <= 8, name
    files.append(batch(name, a["p"], a["n"], a["uv"], fine(c), i))
    total[0] += len(a["p"])
    total[1] += len(i)


print(f"{'mesh':10} always    day  evening", flush=True)
for mesh, them in sorted(whole.items()):
    first, all_ = 0, {k: [] for k in ("p", "n", "uv", "c", "d", "e", "i")}
    for a in them:
        for k in ("p", "n", "uv", "c", "d", "e"):
            all_[k].append(a[k])
        all_["i"].append(a["i"].astype(int) + first)
        first += len(a["p"])
    a = weld({k: np.concatenate(v) for k, v in all_.items()}, ("p", "uv", "c", "d", "e"))
    for k in ("p", "n", "uv", "c", "d", "e"):
        keep[f"{mesh}_{k}"] = a[k] = a[k].astype(np.float32)
    keep[f"{mesh}_i"] = a["i"]
    row = []
    # By day alone most rooms have nothing that burns, and then the first of the three has the black of whatever is in them.
    for sign, k, sun in ((" ", "c", 1.0), ("+", "d", NOON), ("*", "e", 1.0)):
        lit = np.ones(len(a["i"]), bool) if k == "c" else (curve(a[k] * pictures.even(mesh) * sun).max(1) * 255 > 5)[a["i"]].any(1)
        if k != "c" and (mesh == "glow" or lit.sum() < 40):
            row.append(0)
            continue
        used, faces = np.unique(a["i"][lit], return_inverse=True)
        into_file(sign + mesh, {x: a[x][used] for x in ("p", "n", "uv")}, a[k][used], faces.reshape(-1, 3).astype(np.uint32))
        row.append(int(lit.sum()))
    print(f"{mesh:10} {row[0]:6} {row[1]:6} {row[2]:6}", flush=True)
for sign, k in zip(" *", kits):
    for name in ("flame", "blaze"):
        b = k.batches[name]
        if b.i:
            a = weld({x: v for x, v in b.arrays().items() if x in ("p", "n", "uv", "c", "i")}, ("p", "c"))
            a["c"], a["uv"] = a["c"][:, :3], a["uv"] * 0
            if name == "flame":
                into_file(sign + name, a, a["c"], a["i"])
            for x in ("p", "n", "uv", "c", "i"):
                keep[f"{sign}{name}_{x}"] = a[x]
OUT.parent.mkdir(parents=True, exist_ok=True)
np.savez_compressed(OUT, **keep)
spec = room.spec
say(f"{NAME}: {len(files)} meshes of {spec.meshes}, {total[1]} triangles of {spec.triangles}, {total[0]} corners, {sum(map(len, files)) / 1e6:.1f} MB")
if not DRAFT and (len(files) > spec.meshes or total[1] > spec.triangles):
    print("TOO MUCH: it goes over what the room may have", flush=True)
if WRITE:
    places = plan.PLACES / "ox_rooms"
    places.mkdir(exist_ok=True)
    name = NAME if CITY == "level" else f"{NAME}_{CITY}"
    (places / f"{name}.bin").write_bytes(b"".join([b"OXROOM01", struct.pack("<2I", len(files), 0), *files]))
    numbers = lambda *them: "\t".join(f"{x:.4f}".rstrip("0").rstrip(".") for x in them)
    rows = ["# Written by scripts/hungry_ox/rooms/ox_bake.py, over the floor of this room: what stands there, its lamps, its fires, and where somebody can be."]
    k = room.always
    rows += ["thing\t" + numbers(low, high, *np.asarray(ring, float).ravel()) for ring, low, high in k.solids]
    for word, them in (("lamp", k.lights), ("candle", room.evening.lights)):
        rows += [f"{word}\t" + numbers(l[0], l[1], l[2], l[4]) for l in them]
    rows += ["fire\t" + numbers(*p, wide, high) for p, wide, high in k.fires]
    rows += [f"spot\t{what}\t" + numbers(*them) for what, *them in k.spots]
    (places / f"{name}.tsv").write_text("\n".join(rows) + "\n")
    say("wrote", places / f"{name}.bin")
