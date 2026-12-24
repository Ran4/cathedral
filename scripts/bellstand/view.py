"""Draw the Bellstand in its town, with the pack that the game reads.

    blender --background --threads 2 --python scripts/bellstand/view.py -- OUT lore far [--city terraces]
        [--sun morning|noon|evening|grey] [--half] --tex DIRECTORY [--ground FILE.npz] [--church DIRECTORY]
        [--pack FILE] [--town DIRECTORY]

`--tex` has the pictures of the game as PNG, `--ground` the heights of the city that climbs as x0, z0, step
and h in rows along X, `--church` the meshes of the Lanthorn, and `--town` is scripts/gator, which knows the
houses. The people are posts. The light is about that of the game, as in scripts/coswald/look.py.
"""
import json
import sys
from math import atan2, cos, degrees, hypot, pi, radians, sin
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
ARGS = sys.argv[sys.argv.index("--") + 1:]
OPT = dict(axle="36.9,29.55,-183.375", city="level", sun="noon", tex="", ground="", church="", half=False, pack=str(ROOT / "assets/places/bellstand.bin"), town=str(ROOT / "scripts/gator"))
NAMES = []
while ARGS:
    word = ARGS.pop(0)
    if word == "--half":
        OPT["half"] = True
    elif word.startswith("--"):
        OPT[word[2:]] = ARGS.pop(0)
    else:
        NAMES.append(word)
OUT = Path(NAMES.pop(0))
OUT.mkdir(parents=True, exist_ok=True)
sys.dont_write_bytecode = True
sys.path[:0] = [OPT["town"], str(ROOT / "scripts/bellstand"), str(ROOT / "scripts/coswald")]


def towards(eye, there, pitch, angle, high=None):
    """Eye and what it looks at in the plan, how far up, and the angle from top to bottom."""
    return eye, (degrees(atan2(eye[0] - there[0], eye[1] - there[1])), pitch), angle, high


VIEWS = {
    "lore": towards((6.6, -157.6), (33.4, -187.0), 22, 52),
    "lore2": towards((9.6, -153.2), (33.8, -186.5), 24, 48),
    "square": towards((8.1, -174.9), (36.0, -184.0), 26, 62),
    "far": towards((-97.9, -143.6), (38.0, -183.0), 7, 30),
    "farther": towards((-150.0, -150.0), (38.0, -183.0), 5, 30),
    "bellway": towards((84.1, -118.1), (42.0, -180.0), 14, 55),
    "harne": towards((52.0, -243.0), (38.0, -190.0), 18, 62),
    "north": towards((43.5, -152.0), (39.5, -183.0), 28, 70),
    "maren": towards((-20.0, -205.0), (36.0, -186.0), 16, 55),
    "east": towards((72.0, -186.0), (44.0, -184.0), 20, 65),
    "foot": towards((24.0, -183.4), (35.0, -183.4), 12, 65),
    "belly": towards((27.5, -181.0), (35.4, -183.4), 62, 60),
    "stage": towards((24.0, -178.0), (36.0, -183.4), 0, 45, 27.0),
    "over": towards((-25.0, -130.0), (36.0, -186.0), -14, 55, 38.0),
    "arch": towards((22.0, -190.0), (32.0, -208.0), 10, 65),
    "notices": towards((25.0, -161.5), (34.5, -168.0), 8, 60),
}

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene


def place(p):
    return Vector((p[0], -p[2], p[1]))


# The light of the sun on a wall that looks south at noon, and of the sky on any wall. Both were
# measured in a picture from the game (scripts/sluice/look.py).
SUN = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42), grey=(0.05, 0.05, 0.05))[OPT["sun"]]
SKY = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78), grey=(1.05, 1.1, 1.2))[OPT["sun"]]


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def mirrored(slope, reflectance, rough):
    """The share of the light in the shade that a surface mirrors to an eye: `ambient_light` and `F_AB` of
    `bevy_pbr`. `slope` is the sine of the angle that the eye sees it at."""
    x, y, z, w = 1 - rough, 0.0425 - 0.0275 * rough, 1.04 - 0.572 * rough, 0.022 * rough - 0.04
    a = min(x * x, 2 ** (-9.28 * slope)) * x + y
    front = 0.16 * reflectance**2
    return (front * max(z - 1.04 * a, 5e-5) + max(w + 1.04 * a, 5e-5)) * min(1, 3 * 50 * 0.33 * front)


def material(name, tint, picture=None, relief=None, wet=None, alpha=False, rough=0.9, glow=0.0, both=False, mirror=0.2):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    # `mirror` is the reflectance of the material in the game.
    p.inputs["Specular IOR Level"].default_value = 2 * mirror**2
    colour = n.new("ShaderNodeRGB")
    colour.outputs[0].default_value = (*tint, 1)
    corner = n.new("ShaderNodeVertexColor")
    corner.layer_name = "Col"

    def times(a, b):
        x = n.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        x.inputs["Factor"].default_value = 1
        x.clamp_result = False
        l.new(a, x.inputs["A"])
        l.new(b, x.inputs["B"])
        return x.outputs["Result"]

    def image(path, plain=False):
        t = n.new("ShaderNodeTexImage")
        t.image = bpy.data.images.load(str(path), check_existing=True)
        if plain:
            t.image.colorspace_settings.name = "Non-Color"
        return t

    last = times(colour.outputs[0], corner.outputs[0])
    if picture:
        t = image(picture)
        last = times(last, t.outputs[0])
        if alpha:
            seen = n.new("ShaderNodeMath")
            seen.operation = "MULTIPLY"
            l.new(t.outputs["Alpha"], seen.inputs[0])
            l.new(corner.outputs["Alpha"], seen.inputs[1])
            l.new(seen.outputs[0], p.inputs["Alpha"])
    if relief:
        bump = n.new("ShaderNodeNormalMap")
        l.new(image(relief, True).outputs[0], bump.inputs["Color"])
        l.new(bump.outputs[0], p.inputs["Normal"])
    if wet:
        part = n.new("ShaderNodeSeparateColor")
        l.new(image(wet, True).outputs[0], part.inputs[0])
        l.new(part.outputs[1], p.inputs["Roughness"])
    l.new(last, p.inputs["Base Color"])
    sky = n.new("ShaderNodeRGB")
    sky.outputs[0].default_value = (*((glow,) * 3 if glow else SKY), 1)
    if wet:
        # What is smooth mirrors the light of the shade, and the more the flatter one looks at it.
        there, dot, ramp, share = (n.new("ShaderNode" + kind) for kind in ("NewGeometry", "VectorMath", "ValToRGB", "Math"))
        dot.operation, share.operation = "DOT_PRODUCT", "LESS_THAN"
        l.new(there.outputs["Normal"], dot.inputs[0])
        l.new(there.outputs["Incoming"], dot.inputs[1])
        l.new(dot.outputs["Value"], ramp.inputs[0])
        stops = ramp.color_ramp.elements
        for x in (0.02, 0.05, 0.09, 0.14, 0.2, 0.3, 0.45, 0.7):
            stops.new(x)
        for stop in stops:
            v = mirrored(stop.position, mirror, 0.045)
            stop.color = (v, v, v, 1)
        l.new(part.outputs[1], share.inputs[0])
        share.inputs[1].default_value = 0.3
        sum_ = n.new("ShaderNodeMix")
        sum_.data_type, sum_.blend_type, sum_.clamp_result = "RGBA", "ADD", False
        l.new(share.outputs[0], sum_.inputs["Factor"])
        l.new(last, sum_.inputs["A"])
        l.new(ramp.outputs[0], sum_.inputs["B"])
        last = sum_.outputs["Result"]
    l.new(times(last, sky.outputs[0]), p.inputs["Emission Color"])
    p.inputs["Emission Strength"].default_value = 1
    if not both:
        # The game leaves out the backs of faces.
        side, none, pick = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader")
        l.new(side.outputs["Backfacing"], pick.inputs[0])
        l.new(p.outputs[0], pick.inputs[1])
        l.new(none.outputs[0], pick.inputs[2])
        l.new(pick.outputs[0], n["Material Output"].inputs[0])
    return m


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
RAW = Path(OPT["tex"])
city = {k: material(k, linear(c), T / f"ombreval_{k}.png", both=True) for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), fieldstone=(0.72, 0.69, 0.65), slate=(0.72, 0.75, 0.78),
    paving=(0.78, 0.75, 0.69), cobbles=(0.72, 0.70, 0.66), yard_ground=(0.62, 0.60, 0.54), limestone=(0.90, 0.87, 0.80),
    linen=(0.93, 0.92, 0.88), canvas=(0.92, 0.90, 0.86)).items()}
dark = dict(doors=material("doors", linear((0.075, 0.045, 0.028)), both=True), glass=material("panes", linear((0.08, 0.10, 0.115)), rough=0.28, both=True))
raw = lambda name: RAW / f"{name}.png"
# As in bell_square.rs.
own = dict(
    stone=material("stone", (1, 1, 1), raw("bellstand_stone"), raw("bellstand_stone_relief")),
    rubble=material("rubble", (1, 1, 1), raw("gaunt_stone"), raw("gaunt_stone_relief")),
    fine=material("fine", (0.56, 0.555, 0.57), raw("coswald_stone"), raw("coswald_stone_relief")),
    oak=material("oak", (0.98, 0.91, 0.83), raw("coswald_oak"), raw("coswald_oak_relief")),
    slate=material("slate", (1, 1, 1), raw("lanthorn_slate"), mirror=0.1),
    tile=material("tile", (0.62, 0.72, 0.82), raw("coswald_tile"), raw("coswald_tile_relief"), mirror=0.1),
    iron=material("iron", linear((0.055, 0.06, 0.06)), rough=0.68), glass=material("glass", linear((0.05, 0.06, 0.065)), rough=0.3),
    glow=material("glow", (1.0, 0.62, 0.25), glow=2.5), paper=material("paper", (0.40, 0.345, 0.255)), rope=city["linen"],
    lime=material("lime", linear((0.86, 0.81, 0.70)), T / "ombreval_plaster.png"),
)

grid = np.load(OPT["ground"]) if OPT["city"] == "terraces" else None
LIFTS = {line.split("\t")[0]: float(line.split("\t")[1]) for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:]}


def ground(x, z):
    """World height at a point of the plan, as many at a time as wanted."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    if grid is None:
        return np.zeros(np.broadcast(x, z).shape)
    h = grid["h"]
    u = np.clip((x - grid["x0"]) / grid["step"], 0, h.shape[0] - 1.001)
    v = np.clip((z - grid["z0"]) / grid["step"], 0, h.shape[1] - 1.001)
    i, j = u.astype(int), v.astype(int)
    a, b = u - i, v - j
    return (h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b


# The tower, and all that is heard and hung there, goes up with its own floor.
BASE = LIFTS["named_bellstand_tower"] if grid is not None else 0.0
data = Path(OPT["pack"]).read_bytes()
batches, _ = unpack_from("<2I", data, 8)
at = 16


def take(kind, *shape):
    global at
    a = np.frombuffer(data, kind, int(np.prod(shape)), at).reshape(shape)
    at += a.nbytes
    return a


for _ in range(batches):
    name = take("S8", 1)[0].decode()
    count, corners = take("<u4", 2)
    p = take("<f4", count, 3).copy()
    n = take("i1", count, 4)[:, :3] / 127
    take("i1", count, 4)
    uv, c = take("<f4", count, 2), take("u1", count, 4) / 255 * 4.0
    i = take("<u4", corners // 3, 3)
    p[:, 1] += BASE
    mesh(name, p, n, uv, c, i, own[name])


# ---------------------------------------------------------------- the town, by scripts/gator
import square  # noqa: E402
import town as gators  # noqa: E402

MIDDLE = np.mean([VIEWS[n][0] for n in NAMES], axis=0) * 0.5 + np.array((36.0, -183.0)) * 0.5
FAR = max(150.0, max(hypot(VIEWS[n][0][0] - 36, VIEWS[n][0][1] + 183) for n in NAMES) * 0.6 + 90)


class Town(gators.Town):
    def house(self, house):
        if house["id"] == "named_bellstand_tower":
            return
        # The houses round the square are higher than in the old plan.
        house = dict(house, levels=square.STOREYS.get(house["id"], house["levels"]))
        first = {k: len(m.rows) for k, m in self.m.items()}
        super().house(house)
        lift = LIFTS.get(house["id"], 0.0) if grid is not None else 0.0
        if not lift:
            return
        for k, m in self.m.items():
            for r in range(first.get(k, 0), len(m.rows)):
                row = m.rows[r]
                m.rows[r] = (row[0], row[1] + lift, *row[2:])
        # Its base, down the slope.
        if house["use"] != "bridge":
            stone = self.mesh("fieldstone")
            stone.colour = (2.6, 2.5, 2.4, 1)
            for _, a, d, n, long in self.edges([tuple(p) for p in house["polygon"]]):
                b = a + d * long
                stone.quad([(a[0], lift - 4, a[1]), (b[0], lift - 4, b[1]), (b[0], lift, b[1]), (a[0], lift, a[1])], (n[0], 0, n[1]), [(0, 4 / 7), (long / 7, 4 / 7), (long / 7, 0), (0, 0)])

    def streets(self, middle, far):
        pass


town = Town(tuple(MIDDLE), FAR, True)
skin = dict(plaster="plaster", fieldstone="fieldstone", limestone="limestone", terracotta="terracotta", slate="slate", sills="timber", framing="timber")
for name, m in town.m.items():
    a = m.array()
    if not len(a):
        continue
    mesh("town " + name, a[:, :3], None, a[:, 6:8], np.clip(a[:, 10:14], 0, 8) * (1, 1, 1, 0) + (0, 0, 0, 1), np.arange(len(a)).reshape(-1, 3), dark.get(name) or city[skin[name]])


# ---------------------------------------------------------------- the ground, a metre at a time
def inside(ring, spot):
    """Which of the points lie in a polygon."""
    out = np.zeros(len(spot), bool)
    for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
        cross = (spot[:, 1] < z0) != (spot[:, 1] < z1)
        out ^= cross & (spot[:, 0] < (x1 - x0) * (spot[:, 1] - z0) / ((z1 - z0) or 1e-9) + x0)
    return out


plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
xs, zs = np.arange(-240, 140, 1.0), np.arange(-330, -60, 1.0)
X, Z = np.meshgrid(xs + 0.5, zs + 0.5, indexing="ij")
spot = np.stack([X.ravel(), Z.ravel()], 1)
kind = np.zeros(len(spot), int)
for s in plan["sites"]:
    if s["kind"] in ("square", "monument", "precinct") and s["id"] != "lanthorn_precinct":
        kind[inside(s["polygon"], spot)] = 2
for r in plan["roads"]:
    for a, b in zip(r["points"], r["points"][1:]):
        a, b = np.array(a, float), np.array(b, float)
        t = np.clip(((spot - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
        kind[np.linalg.norm(spot - a - t[:, None] * (b - a), axis=1) < r["width_m"] / 2 + 0.3] = 1
kind = kind.reshape(X.shape)
gx, gz = np.meshgrid(np.append(xs, xs[-1] + 1), np.append(zs, zs[-1] + 1), indexing="ij")
top = np.stack([gx, ground(gx, gz), gz], -1).reshape(-1, 3)
k = np.arange(gx.size).reshape(gx.shape)
for which, stuff, tone in ((0, "yard_ground", (0.9, 0.86, 0.80)), (1, "cobbles", (0.75, 0.72, 0.66)), (2, "paving", (0.60, 0.57, 0.52))):
    i, j = np.nonzero(kind == which)
    a, b, c, d = k[i, j], k[i + 1, j], k[i + 1, j + 1], k[i, j + 1]
    tri = np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)])
    mesh("ground " + stuff, top, None, top[:, [0, 2]] / 6.0, np.ones_like(top) * tone, tri, city[stuff])


def box(x, y, z, m, tint=(1, 1, 1), tile=5.0, lift=None):
    lift = BASE if lift is None else lift
    out, uv, idx = [], [], []
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    for f in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        first = len(out)
        for v in f:
            u, h, w = c[v]
            out.append((u, h + lift, w))
            uv.append(((u + w) / tile, -h / tile if f not in ((2, 3, 7, 6), (0, 4, 5, 1)) else w / tile))
        idx += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
    p = np.array(out)
    mesh("box", p, None, np.array(uv), np.ones_like(p) * tint, np.array(idx), m)


# What the city has here already: the porch with the stairs of the watch (src/city/walking_levels), Colm's
# stone, the gaol and the pillory.
PORCH = material("porch", (1, 1, 1), raw("bellstand_stone"), raw("bellstand_stone_relief"), both=True)
grey = (0.50, 0.47, 0.45)
for x, y, z in (((34.45, 35.15), (0, 3.95), (-176.5, -163.5)), ((39.95, 40.65), (0, 2.45), (-176.5, -163.5)), ((34.45, 38.72), (3.8, 4.5), (-163.7, -163.32)),
                ((32.15, 42.05), (8.41, 8.71), (-176.5, -174.72))):
    box(x, y, z, PORCH, grey)
wood = own["oak"]
for x, y, z in (((35.15, 38.5), (3.15, 3.24), (-176.5, -163.5)), ((32.15, 42.05), (3.95, 4.20), (-168.0, -166.0)), ((34.6, 38.72), (3.41, 3.80), (-163.7, -163.3))):
    box(x, y, z, wood, (0.7, 0.66, 0.62), 2.0)
for k_ in range(20):
    front = -158.0 - 0.42 * k_ if k_ < 16 else -164.72 - 0.32 * (k_ - 16)
    deep = 0.42 if k_ < 16 else 0.32
    y = 0.10 + 0.205 * k_
    box((38.95, 42.05), (0 if k_ < 10 else y - 0.30, y), (front - deep, front), PORCH, grey)
for k_ in range(21):
    y, z = 4.20 + 0.205 * (k_ + 1), -168 - 0.32 * k_
    box((38.95, 42.05), (y - 0.3, y), (z - 0.32, z), PORCH, grey)
    box((32.15, 34.45), (y - 0.3, y), (z - 0.32, z), wood, (0.7, 0.66, 0.62), 2.0)
for side in (32.2, 34.4, 39.0, 42.0):
    for k_ in range(0, 21, 3):
        y, z = 4.20 + 0.205 * (k_ + 1), -168.16 - 0.32 * k_
        box((side - 0.05, side + 0.05), (y, y + 1.05), (z - 0.05, z + 0.05), wood, (0.6, 0.57, 0.53), 2.0)
box((39.0, 50.0), (0, 4.2), (-211.2, -203.2), PORCH, (0.4, 0.38, 0.36))
box((31.8, 33.8), (0, 0.5), (-178.0, -176.0), PORCH, grey)
box((32.3, 33.3), (0.5, 2.6), (-177.5, -176.5), PORCH, (0.6, 0.57, 0.54))
box((24.3, 24.6), (0, 1.7), (-172.0, -170.2), wood, (0.6, 0.55, 0.5), 2.0)

# The Scold, by src/city/scold.rs: her profile, and where she hangs.
AXLE = tuple(float(v) for v in OPT["axle"].split(","))
bronze = material("bronze", linear((0.27, 0.235, 0.165)), rough=0.5, both=True)
profile = [(0.32, 0.20), (0.32, 0.41), (0.73, 0.53), (0.88, 0.73), (0.92, 0.86), (0.89, 0.89), (0.92, 1.50), (1.01, 2.03), (1.08, 2.14), (1.20, 2.47), (1.43, 2.69), (1.46, 2.80),
           (1.40, 2.85), (1.10, 2.76), (1.10, 2.46), (0.79, 1.60), (0.72, 0.85), (0.08, 0.62)]
v, idx = [], []
for r, y in profile:
    v += [(AXLE[0] + r * cos(2 * pi * s / 32), AXLE[1] - y + BASE, AXLE[2] + r * sin(2 * pi * s / 32)) for s in range(32)]
for a in range(len(profile) - 1):
    for s in range(32):
        q = [a * 32 + s, a * 32 + (s + 1) % 32, (a + 1) * 32 + (s + 1) % 32, (a + 1) * 32 + s]
        idx += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
o = mesh("bell", np.array(v), None, np.zeros((len(v), 2)), np.ones((len(v), 3)), np.array(idx), bronze)
for q in o.data.polygons:
    q.use_smooth = True
box((AXLE[0] - 0.41, AXLE[0] + 0.41), (AXLE[1] - 0.33, AXLE[1] + 0.33), (AXLE[2] - 1.82, AXLE[2] + 1.82), wood, (0.5, 0.46, 0.42), 2.0)
for s in (-1, 1):
    lo, hi = sorted((AXLE[2] + s * 1.85, AXLE[2] + s * 3.9))
    box((AXLE[0] - 0.34, AXLE[0] + 0.34), (AXLE[1] - 0.28, AXLE[1] + 0.28), (lo, hi), wood, (0.5, 0.46, 0.42), 2.0)

if OPT["church"]:
    lift = 30.0 if grid is not None else 0.0
    tone = dict(stone=(0.46, 0.43, 0.37), norr=(0.46, 0.43, 0.37), thin=(0.44, 0.41, 0.36), lead=(0.16, 0.17, 0.19), glass=(0.05, 0.06, 0.09))
    for name, c in tone.items():
        file = Path(OPT["church"]) / f"{name}.npz"
        if file.exists():
            a = np.load(file)
            mesh("church " + name, a["pos"] + (0, lift, 0), None, a["uv"], np.ones_like(a["pos"]), a["idx"], material("church " + name, c))

# People, for the scale of it, and one on the platform.
folk = material("folk", (0.10, 0.075, 0.055))
CRIER = (17.0, -166.4)
crowd = [(12.5, -161.0), (14.0, -160.2), (16.2, -160.8), (18.4, -159.6), (9.0, -166.2), (8.4, -168.6), (27.0, -175.0), (28.4, -186.0), (20.4, -161.0), (30.0, -196.0), (36.9, -160.0), (31.0, -170.0), (-60, -150), (-40, -161), (24.0, -190.0)]
for x, z in crowd + [CRIER]:
    y = float(ground(x, z)) + (1.9 if (x, z) == CRIER else 0)
    for r, h, up in ((0.21, 1.38, 0.69), (0.115, 0.25, 1.52)):
        bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=h, location=place((x, y + up, z)), vertices=12)
        bpy.context.object.data.materials.append(folk)


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


hour = dict(morning=8.0, noon=12.0, evening=17.6, grey=13.5)[OPT["sun"]]
lamp = bpy.data.lights.new("sun", "SUN")
# The noon sun stands so high that a wall gets no more than this share of it.
lamp.energy, lamp.color, lamp.angle = pi / 0.416, SUN, 0.009 if OPT["sun"] != "grey" else 0.3
o = bpy.data.objects.new("sun", lamp)
scene.collection.objects.link(o)
o.rotation_euler = place(sunlight(hour)).to_track_quat("Z", "Y").to_euler()
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
back = world.node_tree.nodes["Background"]
back.inputs[0].default_value = (*(0.62 * v for v in ((0.52, 0.72, 0.88) if OPT["sun"] != "grey" else (0.9, 0.95, 1.0))), 1)
world.cycles_visibility.diffuse = False
scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", 14, True
scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces, scene.cycles.transparent_max_bounces = 4, 0, 1, 6
scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
for name in NAMES:
    (x, z), (yaw, pitch), angle, high = VIEWS[name]
    y = high + BASE if high else float(ground(x, z)) + 1.56
    a, b = radians(yaw), radians(pitch)
    gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location, o.rotation_euler = place((x, y, z)), place(gaze).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
    scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name.startswith("lore") else (1120, 630)
    scene.render.resolution_percentage = 60 if OPT["half"] else 100
    path = str(OUT / f"{name}-{OPT['city']}-{OPT['sun']}")
    scene.render.filepath = path + ".exr"
    bpy.ops.render.render(write_still=True)
    raw_ = bpy.data.images.load(path + ".exr")
    w, h = raw_.size
    light = np.empty(w * h * 4, np.float32)
    raw_.pixels.foreach_get(light)
    done = bpy.data.images.new(name, w, h)
    done.colorspace_settings.name = "Non-Color"
    done.pixels.foreach_set(np.concatenate([curve(light.reshape(-1, 4)[:, :3].astype(float)), np.ones((w * h, 1))], 1).ravel().astype(np.float32))
    done.filepath_raw, done.file_format = path + ".png", "PNG"
    done.save()
    Path(path + ".exr").unlink()
    print("drew", path + ".png")
