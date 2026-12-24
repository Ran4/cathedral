"""Draw the Old Sluice in its street, to hold beside the picture from the lore.

    blender --background --threads 2 --python scripts/sluice/look.py -- DIRECTORY [--city level|terraces]
        [--sun morning|noon|evening] [--half] VIEW ...

It reads the file that pack.py wrote, the same as the game. The houses around are plain boxes
on the plan of the city. Give --ground FILE.npz with the heights of the terraced city.

The light is that of the game: a sun with shadows, the sky as much on every face, no face from
behind, and the same curve from light to picture. SUN and SKY were measured at noon in a picture
from the game, on plaster in the sun and under the eaves.
"""
import json
import sys
from math import cos, pi, radians, sin
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
CENTRE, FRONT = -213.5, -406.0
# Eye, gaze as yaw and pitch in degrees, and the angle of the picture. In the frame of the gate.
VIEWS = {
    "cut38": ((0.0, 38.0), (0, 6), 70), "cut60": ((0.0, 60.0), (0, 4), 70), "cut18": ((0.0, 17.5), (0, 14), 70),
    "cut90": ((0.0, 90.0), (0, 3), 70),
    "lore": ((-3.4, 21.5), (-7, 14), 46), "left": ((-6.5, 9.0), (6, 14), 70), "right": ((9.5, 12.0), (24, 12), 70),
    "s02": ((18.5, 26.0), (30, 8), 70), "wheel": ((-3.0, 6.5), (22, 42), 70), "arch": ((-9.5, 5.0), (18, 2), 70),
    "bend": ((6.5, 3.2), (-62, 8), 70), "near": ((0.4, 5.0), (0, 22), 70), "lane": ((25.7, -30.0), (178, 6), 70),
    "back": ((-9.0, -46.5), (222, 10), 70), "west": ((-31.5, 4.0), (-32, 8), 70), "over": ((-40.0, 42.0), (-40, -24), 60),
    "house": ((13.0, 7.5), (-6, 22), 70), "flags": ((1.5, 9.5), (8, -14), 70), "slot": ((1.9, 3.0), (38, 14), 70),
}
HIGH = {"over": 38.0}


def args():
    rest = sys.argv[sys.argv.index("--") + 1:]
    opt = dict(city="level", sun="noon", ground=None, half=False)
    views = []
    out = Path(rest.pop(0))
    while rest:
        a = rest.pop(0)
        if a == "--half":
            opt["half"] = True
        elif a.startswith("--"):
            opt[a[2:]] = rest.pop(0)
        else:
            views.append(a)
    return out, opt, views


# Light on a white wall that looks south, from the sun and from the sky, by the hour.
SUN = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42))
SKY = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78))
OUT, OPT, NAMES = args()
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
place = lambda p: Vector((p[0], -p[2], p[1]))


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def material(name, tint, picture=None, relief=None, rough=0.9, alpha=False, glow=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    p.inputs["Specular IOR Level"].default_value = 0.1
    mix = lambda a, b: _mix(n, l, a, b)
    colour = n.new("ShaderNodeRGB")
    colour.outputs[0].default_value = (*tint, 1)
    last = colour.outputs[0]
    corner = n.new("ShaderNodeVertexColor")
    corner.layer_name = "Col"
    last = mix(last, corner.outputs[0])
    if picture:
        t = n.new("ShaderNodeTexImage")
        t.image = bpy.data.images.load(str(picture))
        last = mix(last, t.outputs[0])
        if alpha:
            seen = n.new("ShaderNodeMath")
            seen.operation = "MULTIPLY"
            l.new(t.outputs["Alpha"], seen.inputs[0])
            l.new(corner.outputs["Alpha"], seen.inputs[1])
            l.new(seen.outputs[0], p.inputs["Alpha"])
    if relief:
        t = n.new("ShaderNodeTexImage")
        t.image = bpy.data.images.load(str(relief))
        t.image.colorspace_settings.name = "Non-Color"
        bump = n.new("ShaderNodeNormalMap")
        l.new(t.outputs[0], bump.inputs["Color"])
        l.new(bump.outputs[0], p.inputs["Normal"])
    l.new(last, p.inputs["Base Color"])
    colour = n.new("ShaderNodeRGB")
    colour.outputs[0].default_value = (*SKY[OPT["sun"]], 1)
    l.new(mix(last, colour.outputs[0]), p.inputs["Emission Color"])
    p.inputs["Emission Strength"].default_value = 1
    # Nothing is drawn from behind.
    side, none, both = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader")
    l.new(side.outputs["Backfacing"], both.inputs[0])
    l.new(p.outputs[0], both.inputs[1])
    l.new(none.outputs[0], both.inputs[2])
    l.new(both.outputs[0], n["Material Output"].inputs[0])
    return m


def _mix(n, l, a, b):
    x = n.new("ShaderNodeMix")
    x.data_type, x.blend_type = "RGBA", "MULTIPLY"
    x.inputs["Factor"].default_value = 1
    l.new(a, x.inputs["A"])
    l.new(b, x.inputs["B"])
    return x.outputs["Result"]


def mesh(name, p, n, uv, c, i, m):
    me = bpy.data.meshes.new(name)
    v = np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
    me.vertices.add(len(v))
    me.vertices.foreach_set("co", v.astype(np.float32).ravel())
    me.loops.add(i.size)
    me.loops.foreach_set("vertex_index", i.astype(np.int32).ravel())
    me.polygons.add(len(i))
    me.polygons.foreach_set("loop_start", np.arange(0, i.size, 3, dtype=np.int32))
    me.update(calc_edges=True)
    t = uv[i.ravel()].astype(np.float32).copy()
    t[:, 1] = 1 - t[:, 1]
    me.uv_layers.new(name="UV").data.foreach_set("uv", t.ravel())
    col = me.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    col.data.foreach_set("color", (c if c.shape[1] == 4 else np.pad(c, ((0, 0), (0, 1)), constant_values=1)).astype(np.float32).ravel())
    if n is not None:
        me.normals_split_custom_set_from_vertices(np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1).tolist())
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    me.materials.append(m)
    return o


T = ROOT / "assets/textures"
RAW = Path(OPT.get("tex") or OUT.parent / "tex")
city = {k: material(k, linear(c), T / f"ombreval_{k}.png") for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), slate=(0.72, 0.75, 0.78),
    fieldstone=(0.72, 0.69, 0.65), paving=(0.78, 0.75, 0.69), dry_cut=(0.72, 0.68, 0.59), cobbles=(0.72, 0.70, 0.66),
    yard_ground=(0.62, 0.60, 0.54), limestone=(0.90, 0.87, 0.80), linen=(0.85, 0.8, 0.7), thatch=(0.72, 0.67, 0.55)).items()}
# As in sluice.rs.
STONE = (0.60, 0.58, 0.57)
own = dict(
    rough=material("rough", STONE, RAW / "sluice_stone.png", RAW / "sluice_stone_relief.png"),
    cut=material("cut", STONE, RAW / "sluice_block.png"),
    wood=city["timber"], plaster=city["plaster"], tile=city["terracotta"], slate=city["slate"], cloth=city["linen"],
    iron=material("iron", linear((0.13, 0.125, 0.12)), rough=0.62),
)
own["flakes"] = own["cut"]
own["glow"] = material("glow", linear((0.55, 0.47, 0.33)))
own["lime"] = material("lime", STONE, RAW / "sluice_lime.png", alpha=True)
soot = RAW / "soot.png"
if soot.exists():
    own["soot"] = material("soot", (1, 1, 1), soot, alpha=True)

# Heights: the level city is flat, the terraced one comes from a grid over the plan.
grid = np.load(OPT["ground"]) if OPT["city"] == "terraces" else None
LIFTS = dict(line.split("\t")[:2] for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])


def ground(x, z):
    """World height at a point of the plan, as many at a time as wanted."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    if grid is None:
        return np.zeros(np.broadcast(x, z).shape)
    u, v = (x - grid["x0"]) / grid["step"], (z - grid["z0"]) / grid["step"]
    h = grid["h"]
    i, j = np.clip(u.astype(int), 0, h.shape[0] - 2), np.clip(v.astype(int), 0, h.shape[1] - 2)
    a, b = np.clip(u - i, 0, 1), np.clip(v - j, 0, 1)
    return (h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b


BASE = float(ground(CENTRE, FRONT + 0.05))
FLOOR = float(LIFTS["named_old_sluice"]) if grid is not None else 0.0
data = (ROOT / "assets/city/old_sluice.bin").read_bytes()
batches, places, _ = unpack_from("<3I", data, 8)
at = 20


def take(kind, *shape):
    global at
    a = np.frombuffer(data, kind, int(np.prod(shape)), at).reshape(shape)
    at += a.nbytes
    return a


# Each part stands at its own height, as in the game.
stands = [float(ground(x + CENTRE, z + FRONT)) - BASE for x, z in take("<f4", places, 2)]
stands[0], stands[1] = 0.0, FLOOR - BASE
for _ in range(batches):
    name = take("S8", 1)[0].decode()
    count, corners, own_runs = take("<u4", 3)
    p = take("<f4", count, 3).copy()
    n = take("<i2", count, 4)[:, :3] / 32767
    uv, c = take("<f4", count, 2), take("<f4", count, 4)
    i = take("<u4", corners // 3, 3)
    for first, last, number in take("<u4", own_runs, 3):
        p[first:last, 1] += stands[number]
    if name == "flakes":
        p[:, 1] += ground(p[:, 0] + CENTRE, p[:, 2] + FRONT) - BASE
    if name in own and count:
        mesh(name, p, n, uv, c, i, own[name])


# The street and the houses round it.
def sheet(name, xs, zs, lift, m, tile=7.0, tint=(1, 1, 1)):
    X, Z = np.meshgrid(xs, zs, indexing="ij")
    Y = ground(X + CENTRE, Z + FRONT) - BASE + lift
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    k = np.arange(len(xs) * len(zs)).reshape(len(xs), len(zs))
    a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
    i = np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)])
    mesh(name, p, None, p[:, [0, 2]] / tile, np.ones_like(p) * tint, i, m)


line = lambda a, b, s=1.0: np.linspace(a, b, max(2, int(abs(b - a) / s) + 1))
sheet("soil", line(-80, 80, 2), line(-70, 130, 2), -0.035, city["yard_ground"])
sheet("cut", line(-5, 5), line(-3.0, 130, 1), 0.02, city["dry_cut"])
for a, b in ((-11.7, -5.15), (5.15, 11.7)):
    for z0, z1 in ((0.6, 130),) if a < 0 else ((0.6, 4.0), (22.0, 130)):
        sheet("flags", line(a, b), line(z0, z1), 0.28, city["paving"], tint=(0.55, 0.53, 0.48))
        x = -5.0 if a < 0 else 5.0
        sheet("kerb", np.array([x - 0.15, x + 0.15]), line(z0, z1), 0.31, city["limestone"])
        for e in (x - 0.15, x + 0.15):
            zs = line(z0, z1)
            y = ground(np.full(len(zs), e) + CENTRE, zs + FRONT) - BASE
            p = np.concatenate([np.stack([np.full(len(zs), e), y - 0.1, zs], 1), np.stack([np.full(len(zs), e), y + 0.31, zs], 1)])
            k = np.arange(len(zs) - 1)
            i = np.concatenate([np.stack([k, k + 1, k + 1 + len(zs)], 1), np.stack([k, k + 1 + len(zs), k + len(zs)], 1)])
            mesh("riser", p, None, p[:, [2, 1]] / 7, np.ones_like(p), i, city["limestone"])
sheet("corners", line(-21, 25), line(-15, 0.0), 0.015, city["cobbles"], tint=(1.5, 1.35, 1.1))


def house(b):
    q = np.array(b["polygon"]) - (CENTRE, FRONT)
    if b["id"] == "named_old_sluice" or np.abs(q.mean(0) - (0, 30)).max() > 95:
        return
    low = float(LIFTS[b["id"]]) - BASE if grid is not None else 0.0
    area = sum(q[k][0] * q[(k + 1) % len(q)][1] - q[(k + 1) % len(q)][0] * q[k][1] for k in range(len(q)))
    if area > 0:
        q = q[::-1]
    top = low + b["levels"] * 3.0 + 0.45
    kinds = {"half_timber": ("fieldstone", "plaster"), "stone_timber": ("fieldstone", "plaster"), "plaster": ("plaster", "plaster")}
    under, over = kinds.get(b["material"], (b["material"], b["material"]))
    for y0, y1, kind in ((low - 2, low + 2.9, under), (low + 2.9, top, over)):
        if y1 <= y0:
            continue
        k = 3.5 if kind == "fieldstone" else 1.0
        p, uv = [], []
        for a, e in zip(q, np.roll(q, -1, 0)):
            n = np.linalg.norm(e - a)
            p += [(a[0], y0, a[1]), (e[0], y0, e[1]), (e[0], y1, e[1]), (a[0], y1, a[1])]
            uv += [(0, -y0), (n, -y0), (n, -y1), (0, -y1)]
        r = np.arange(len(q)) * 4
        i = np.concatenate([np.stack([r, r + 1, r + 2], 1), np.stack([r, r + 2, r + 3], 1)])
        mesh(b["id"], np.array(p), None, np.array(uv) / 7, np.full((len(p), 3), k), i, city[kind])
    if len(q) == 4:
        a, b2, c, d = q if np.linalg.norm(q[1] - q[0]) <= np.linalg.norm(q[2] - q[1]) else np.roll(q, -1, 0)
        rise = min(max(np.linalg.norm(b2 - a) * 0.32 + 0.65, 1.25), 4.2)
        r0, r1 = (a + b2) / 2, (c + d) / 2
        p = [(a[0], top, a[1]), (d[0], top, d[1]), (r1[0], top + rise, r1[1]), (r0[0], top + rise, r0[1]),
             (b2[0], top, b2[1]), (c[0], top, c[1]), (r1[0], top + rise, r1[1]), (r0[0], top + rise, r0[1])]
        n, w = np.linalg.norm(d - a), np.linalg.norm(b2 - a) / 2 + rise * 0.3
        mesh(b["id"] + " roof", np.array(p), None, np.array([(0, 0), (n, 0), (n, -w), (0, -w)] * 2) / 7, np.ones((8, 3)),
             np.array([(0, 1, 2), (0, 2, 3), (4, 5, 6), (4, 6, 7)]), city["terracotta"])
        mesh(b["id"] + " gables", np.array([p[0], p[4], p[3], p[1], p[5], p[2]]), None, np.array([(0, 0), (1, 0), (0.5, -0.5)] * 2),
             np.ones((6, 3)), np.array([(0, 1, 2), (3, 4, 5)]), city[over if over != "fieldstone" else "plaster"])


for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"]:
    house(b)

# People, for the scale of it.
folk = material("folk", (0.10, 0.075, 0.055))
for x, z in ((3.4, 2.4), (-3.4, 9.5), (12.6, 4.4), (13.4, 5.0), (17.0, 7.5), (19.0, 3.0), (-5.9, 1.1), (6.9, 1.1), (4.4, 15.0)):
    y = float(ground(x + CENTRE, z + FRONT)) - BASE
    for r, h, up in ((0.23, 1.45, 0.72), (0.12, 0.26, 1.57)):
        bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=h, location=place((x, y + up, z)), vertices=12)
        bpy.context.object.data.materials.append(folk)


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


hour = dict(morning=8.0, noon=12.0, evening=17.5)[OPT["sun"]]
lamp = bpy.data.lights.new("sun", "SUN")
# The noon sun stands so high that a wall gets no more than this share of it.
lamp.energy, lamp.color, lamp.angle = pi / 0.416, SUN[OPT["sun"]], 0.009
o = bpy.data.objects.new("sun", lamp)
scene.collection.objects.link(o)
o.rotation_euler = place(sunlight(hour)).to_track_quat("Z", "Y").to_euler()
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
back = world.node_tree.nodes["Background"]
# The sky itself lights nothing here, and is only seen.
back.inputs[0].default_value = (*(0.62 * v for v in (0.52, 0.72, 0.88)), 1)
seen = world.node_tree.nodes.new("ShaderNodeLightPath")
world.node_tree.links.new(seen.outputs["Is Camera Ray"], back.inputs[1])
scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising, scene.cycles.max_bounces = "CPU", 16, False, 0
scene.cycles.transparent_max_bounces = 64
scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
INTO = np.array([(0.59719, 0.35458, 0.04823), (0.07600, 0.90834, 0.01566), (0.02840, 0.13383, 0.83777)])
FROM = np.array([(1.60475, -0.53108, -0.07367), (-0.10208, 1.10813, -0.00605), (-0.00327, -0.07276, 1.07602)])


def develop(raw, out):
    """From light to picture, as Bevy's `AcesFitted` does it."""
    image = bpy.data.images.load(str(raw))
    size = image.size[:]
    light = np.empty(size[0] * size[1] * 4, np.float32)
    image.pixels.foreach_get(light)
    v = light.reshape(-1, 4)[:, :3] @ INTO.T
    v = (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081)
    v = np.clip(v @ FROM.T, 0, 1)
    v = np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)
    picture = bpy.data.images.new("out", *size)
    picture.colorspace_settings.name = "Non-Color"
    picture.pixels.foreach_set(np.pad(v, ((0, 0), (0, 1)), constant_values=1).astype(np.float32).ravel())
    picture.filepath_raw, picture.file_format = str(out), "PNG"
    picture.save()
    raw.unlink()


for name in NAMES:
    (x, z), (yaw, pitch), angle = VIEWS[name]
    y = HIGH.get(name) or float(ground(x + CENTRE, z + FRONT)) - BASE + 1.62
    a, b = radians(yaw), radians(pitch)
    gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location, o.rotation_euler = place((x, y, z)), place(gaze).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
    size = (1152, 768) if name == "lore" else (1120, 630)
    scene.render.resolution_x, scene.render.resolution_y = size
    scene.render.resolution_percentage = 60 if OPT["half"] else 100
    out = OUT / f"{name}-{OPT['city']}-{OPT['sun']}.png"
    raw = out.with_suffix(".exr")
    scene.render.filepath = str(raw)
    bpy.ops.render.render(write_still=True)
    develop(raw, out)
    print("drew", out)
