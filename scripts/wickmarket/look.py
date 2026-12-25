"""Draw the Wickmarket in its town, with the pack that the game reads.

    blender --background --threads 2 --python scripts/wickmarket/look.py -- OUT lore stairs [--city terraces]
        [--sun morning|noon|evening|grey|night] [--half] [--tex DIRECTORY] [--ground FILE.npz] [--church DIRECTORY]
        [--wares fine|simple|METRES]

`--tex` has the PNGs that the painters write with `--png`, `--ground` the heights of the city that climbs as
x0, z0, step and h in rows along X, and `--church` the meshes of the Lanthorn, if somebody has them.
`--wares` draws all of them in one form. Else those that are nearer than so many metres are fine, as in the game.
The houses round the square are boxes and the people are posts: only what the pack holds is as in the game.
The light is about that of the game: a sky that no roof keeps out, but for the shade that pack.py put in
the corners, no light from one thing to another, no face from behind, and the tone curve of the game.
"""
import json
import sys
from math import cos, hypot, pi, radians, sin
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
ARGS = sys.argv[sys.argv.index("--") + 1:]
OPT = dict(city="level", sun="noon", tex="", ground="", church="", pack="", half=False, wares="12")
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
PLACE = (-17.5, 248.5)
# Eye in the plan, yaw and pitch, and the angle from top to bottom. A fourth number is the height.
VIEWS = {
    "lore": ((-17.7, 282.5), (-0.5, 7.5), 54),
    "gate": ((-18.2, 290.5), (-4.0, 6.0), 60),
    "mouth": ((-17.6, 274.6), (-3.0, 9.0), 66),
    "evening": ((-21.5, 263.3), (6.0, 7.0), 54),
    "stairs": ((-10.6, 214.0), (172.0, -4.0), 62),
    "foot": ((-13.4, 226.0), (178.0, 9.0), 66),
    "reach": ((20.0, 240.2), (83.0, 6.0), 62),
    "middle": ((-17.4, 248.4), (-8.0, 14.0), 66),
    "row": ((-20.0, 252.5), (82.0, 10.0), 66),
    "pound": ((-12.6, 247.0), (-38.0, 18.0), 66),
    "east": ((13.5, 268.0), (62.0, 6.0), 62),
    "corner": ((-19.6, 266.4), (118.0, 6.0), 62),
    "bench": ((-19.4, 279.6), (38.0, -4.0), 60),
    "back": ((-15.0, 250.0), (176.0, 9.0), 66),
    "west": ((-44.0, 243.0), (-98.0, 9.0), 66),
    "high": ((-14.0, 292.0), (-6.0, -24.0), 60, 24.0),
}

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene


def place(p):
    return Vector((p[0], -p[2], p[1]))


# The light of the sun on a wall that looks south at noon, and of the sky on any wall. Both were
# measured in a picture from the game (scripts/sluice/look.py).
SUN = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42), grey=(0.05, 0.05, 0.05), dusk=(0.0, 0.0, 0.0))[OPT["sun"]]
SKY = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78), grey=(1.05, 1.1, 1.2), dusk=(0.17, 0.235, 0.38))[OPT["sun"]]


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def material(name, tint, picture=None, relief=None, wet=None, alpha=False, rough=0.9, glow=0.0, both=False):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    p.inputs["Specular IOR Level"].default_value = 0.5 if wet else 0.2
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
RAW = Path(OPT["tex"] or OUT.parent / "tex")
city = {k: material(k, linear(c), T / f"ombreval_{k}.png", both=True) for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), fieldstone=(0.72, 0.69, 0.65),
    paving=(0.78, 0.75, 0.69), cobbles=(0.72, 0.70, 0.66), yard_ground=(0.62, 0.60, 0.54), limestone=(0.90, 0.87, 0.80),
    linen=(0.93, 0.92, 0.88), canvas=(0.92, 0.90, 0.86)).items()}
# As in wickmarket.rs. The oak and the dressed stone are Coswald's, and the rubble is the Ilvane's.
raw = lambda name: RAW / f"{name}.png"
GLOWS = {"noon": 0.06, "morning": 0.12, "grey": 0.10, "evening": 0.5, "dusk": 5.0}[OPT["sun"]]
own = dict(
    oak=material("oak", (2.10, 1.96, 1.80), raw("coswald_oak"), raw("coswald_oak_relief")),
    stone=material("stone", (0.56, 0.555, 0.57), raw("coswald_stone"), raw("coswald_stone_relief")),
    rubble=material("rubble", (0.80, 0.80, 0.82), raw("ilvane_rubble"), raw("ilvane_rubble_relief")),
    plaster=material("plaster", (0.95, 0.94, 0.95), raw("wickmarket_plaster"), raw("wickmarket_plaster_relief")),
    tile=material("tile", (0.86, 0.88, 0.92), raw("wickmarket_tile"), raw("wickmarket_tile_relief")),
    field=material("field", tuple(3.5 * v for v in linear((0.72, 0.69, 0.65))), T / "ombreval_fieldstone.png"),
    wicker=material("wicker", (0.8, 0.8, 0.8), raw("wickmarket_wicker")),
    rope=city["linen"], cloth=material("cloth", linear((0.92, 0.90, 0.86)), T / "ombreval_canvas.png", both=True),
    wax=material("wax", (0.80, 0.80, 0.80), rough=0.42), iron=material("iron", (0.016, 0.0125, 0.010), rough=0.85),
    spill=material("spill", (0.85, 0.85, 0.85), raw("wickmarket_spill"), alpha=True),
    pane=material("pane", (0.012, 0.016, 0.022), rough=0.25, wet=None),
    lit=material("lit", (1.0, 0.56, 0.20), glow=GLOWS) if OPT["sun"] in ("dusk", "evening") else material("lit", (0.03, 0.028, 0.026), rough=0.25),
    glow=material("glow", (1.0, 0.52, 0.16), glow=4.0),
)

grid = np.load(OPT["ground"]) if OPT["city"] == "terraces" else None
LIFTS = dict(line.split("\t")[:2] for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])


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


BASE = float(ground(*PLACE))
PACK = Path(OPT["pack"] or ROOT / "assets/places/wickmarket.bin")
data = PACK.read_bytes()
batches, _ = unpack_from("<2I", data, 8)
at = 16
# The middle of each group of wares, how far it reaches, and how many of the last meshes are its fine and its simple form.
GROUPS = [tuple(map(float, row.split("\t")[1:])) for row in PACK.with_suffix(".tsv").read_text().splitlines() if row.startswith("group")]
FORMS = [(k, form) for k, (*_, fine, simple) in enumerate(GROUPS) for form, many in (("fine", fine), ("simple", simple)) for _ in range(int(many))]
WARES = []


def take(kind, *shape):
    global at
    a = np.frombuffer(data, kind, int(np.prod(shape)), at).reshape(shape)
    at += a.nbytes
    return a


for number in range(batches):
    name = take("S8", 1)[0].decode()
    count, corners = take("<u4", 2)
    p = take("<f4", count, 3).copy()
    n = take("i1", count, 4)[:, :3] / 127
    take("i1", count, 4)
    uv, c = take("<f4", count, 2), take("u1", count, 4) / 255 * 4.0
    i = take("<u4", corners // 3, 3)
    made = mesh(name, p, n, uv, c, i, own[name])
    if number >= batches - len(FORMS):
        WARES.append((*FORMS[number - batches + len(FORMS)], made))


def sheet(name, xs, zs, lift, m, tile=7.0, tint=(1, 1, 1)):
    """A piece of level or climbing ground, by the plan."""
    X, Z = np.meshgrid(xs, zs, indexing="ij")
    p = np.stack([X - PLACE[0], ground(X, Z) - BASE + lift, Z - PLACE[1]], -1).reshape(-1, 3)
    k = np.arange(len(xs) * len(zs)).reshape(len(xs), len(zs))
    a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
    i = np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)])
    mesh(name, p, None, np.stack([X, Z], -1).reshape(-1, 2) / tile, np.ones_like(p) * tint, i, m)


def polygon(name, ring, lift, m, tile=7.0, tint=(1, 1, 1)):
    """A piece of level ground. Its corners can be under the bank, but it does not climb."""
    ring = np.array(ring, float)
    p = np.stack([ring[:, 0] - PLACE[0], np.full(len(ring), lift), ring[:, 1] - PLACE[1]], 1)
    i = np.array([(0, k + 1, k) for k in range(1, len(ring) - 1)])
    mesh(name, p, None, ring / tile, np.ones_like(p) * tint, i, m)


plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
line = lambda a, b, s=2.0: np.linspace(a, b, max(2, int(abs(b - a) / s) + 1))
dark = (0.62, 0.60, 0.58)
sheet("soil", line(-70, 45, 0.5), line(180, 302, 0.5), -0.02, city["cobbles"], tint=dark)
sheet("beyond", line(-260, 230), line(-40, 180), -0.05, city["cobbles"], tint=dark)
sheet("beyond", line(-260, 230), line(302, 420), -0.05, city["cobbles"], tint=dark)
sheet("beyond", line(-260, -70), line(180, 302), -0.05, city["cobbles"], tint=dark)
sheet("beyond", line(45, 230), line(180, 302), -0.05, city["cobbles"], tint=dark)
polygon("yard", next(s["polygon"] for s in plan["sites"] if s["id"] == "wickmarket"), 0.012, city["paving"], tint=(0.60, 0.575, 0.54))


def box(x, y, z, m, turn=0.0, about=(0, 0), tint=(1, 1, 1), tile=7.0):
    """An upright box by the plan, turned about its place."""
    a = radians(turn)
    base = float(ground(*about)) - BASE
    out, uv, idx = [], [], []
    turned = lambda u, v: (about[0] + u * cos(a) + v * sin(a) - PLACE[0], about[1] - u * sin(a) + v * cos(a) - PLACE[1])
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    for f in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        first = len(out)
        for v in f:
            u, h, w = c[v]
            X, Z = turned(u, w)
            out.append((X, h + base, Z))
            uv.append(((u + w) / tile, -h / tile if f not in ((2, 3, 7, 6), (0, 4, 5, 1)) else w / tile))
        idx += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
    p = np.array(out)
    mesh("box", p, None, np.array(uv), np.ones_like(p) * tint, np.array(idx), m)


# What the city has in the square already: the cistern, two canopies and the four lamps.
box((-2.5, 2.5), (0, 0.9), (-2, 2), city["limestone"], about=(8.0, 258.0), tint=(0.6, 0.6, 0.6))
for x in (5, 11):
    for z in (253, 255.8):
        box((-0.1, 0.1), (0, 3.1), (-0.1, 0.1), city["timber"], about=(x, z))
box((-3.6, 3.6), (3.1, 3.3), (-2.0, 2.0), city["timber"], about=(8.0, 254.4))
for x, z in ((-14.0, 250.0),):
    for a in (-3.15, 3.15):
        for b in (-2.35, 2.35):
            box((-0.06, 0.06), (0, 2.6), (-0.06, 0.06), city["timber"], about=(x + a, z + b))
    box((-3.2, 3.2), (2.6, 2.66), (-2.4, 2.4), city["canvas"], about=(x, z), tint=(0.8, 0.7, 0.55))
for x, z in ((-7.347, 254.653), (-22.903, 254.653), (-22.903, 239.097), (-7.347, 239.097)):
    box((-0.055, 0.055), (0, 3.1), (-0.055, 0.055), own["iron"], about=(x, z))
    box((-0.15, 0.15), (3.1, 3.46), (-0.15, 0.15), own["lit"], about=(x, z))


def house(b):
    q = np.array(b["polygon"]) - PLACE
    if b["id"] == "named_lanthorn" or np.abs(q.mean(0) - (0, -40)).max() > 190:
        return
    low = float(LIFTS[b["id"]]) - BASE if grid is not None and b["id"] in LIFTS else 0.0
    area = sum(q[k][0] * q[(k + 1) % len(q)][1] - q[(k + 1) % len(q)][0] * q[k][1] for k in range(len(q)))
    if area > 0:
        q = q[::-1]
    top = low + b["levels"] * 3.0 + 0.45
    kinds = {"half_timber": ("fieldstone", "plaster"), "stone_timber": ("fieldstone", "plaster"), "plaster": ("plaster", "plaster")}
    under, over = kinds.get(b["material"], (b["material"], b["material"]))
    for y0, y1, kind in ((low - 3, low + 2.9, under), (low + 2.9, top, over)):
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
        mesh(b["id"], np.array(p), None, np.array(uv) / 7, np.full((len(p), 3), k), i, city.get(kind, city["plaster"]))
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
             np.ones((6, 3)), np.array([(0, 1, 2), (3, 4, 5)]), city[over] if over in ("plaster",) else city["plaster"])


for b in plan["buildings"]:
    house(b)

if OPT["church"]:
    lift = (30.0 if grid is not None else 0.0) - BASE
    tone = dict(fine=(0.44, 0.41, 0.36), rose=(0.10, 0.12, 0.22), stone=(0.46, 0.43, 0.37), norr=(0.46, 0.43, 0.37), thin=(0.44, 0.41, 0.36), lead=(0.16, 0.17, 0.19), stallning=(0.14, 0.11, 0.08), glass=(0.05, 0.06, 0.09))
    for name, c in tone.items():
        file = Path(OPT["church"]) / f"{name}.npz"
        if file.exists():
            a = np.load(file)
            p = a["pos"] + (-PLACE[0], lift, -PLACE[1])
            mesh("church " + name, p, None, a["uv"], np.ones_like(p), a["idx"], material("church " + name, c))

# People, for the scale of it.
folk, skin = material("folk", (0.10, 0.075, 0.055)), material("skin", (0.42, 0.27, 0.19))
crowd = np.random.default_rng(9)
stand = [(-20.4, 246.2), (-19.2, 243.9), (-16.9, 244.6), (-15.6, 246.1), (-14.2, 245.2), (-21.0, 251.2), (-18.4, 250.6), (-17.3, 252.0), (-22.6, 253.9), (-24.4, 251.8), (-19.2, 255.4), (-15.4, 254.2),
         (-13.1, 249.9), (-12.2, 249.5), (-11.3, 249.9), (-10.4, 249.5), (-9.5, 249.8), (12.6, 242.8), (8.1, 261.0), (-16.6, 268.8), (-19.4, 262.5), (-25.6, 247.0), (-26.4, 244.2), (-12.8, 243.0), (-5.2, 241.0),
         (-9.8, 262.4), (4.4, 248.6), (6.1, 236.4), (-15.2, 233.5), (-14.4, 229.4), (-17.0, 236.5), (-26.8, 249.0), (-22.5, 264.6), (-15.0, 272.0), (-16.3, 279.0)]
for x, z in stand:
    y = float(ground(x, z)) - BASE
    tall = crowd.uniform(0.94, 1.05)
    for r, h, up, m in ((0.21, 1.38, 0.69, folk), (0.115, 0.25, 1.52, skin)):
        bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=h * tall, location=place((x - PLACE[0], y + up * tall, z - PLACE[1])), vertices=12)
        one = bpy.context.object.data
        one.materials.append(m)
        one.color_attributes.new("Col", "FLOAT_COLOR", "POINT").data.foreach_set("color", np.ones(4 * len(one.vertices), np.float32))


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


hour = dict(morning=8.0, noon=12.0, evening=17.6, grey=13.5, dusk=20.0)[OPT["sun"]]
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
back.inputs[0].default_value = (*(0.62 * v for v in dict(grey=(0.9, 0.95, 1.0), dusk=(0.075, 0.115, 0.20)).get(OPT["sun"], (0.52, 0.72, 0.88))), 1)
world.cycles_visibility.diffuse = False
scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", 14, True
scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces, scene.cycles.transparent_max_bounces = 4, 0, 1, 8
scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
# The lights beside the pack: where, how far, how strong, and whether it is a fire that burns by day too.
# As in wickmarket.rs, in lumens, and brought here by the exposure of the game.
LANTERN, FIRE, FED, EXPOSED = 3_000_000, 420_000, 3.5, 1 / (1.2 * 2 ** 12.8)
for row in PACK.with_suffix(".tsv").read_text().splitlines():
    if not row.startswith("light"):
        continue
    x, y, z, reach, strong, fire = map(float, row.split("\t")[1:])
    if not fire and OPT["sun"] not in ("dusk", "evening"):
        continue
    lamp = bpy.data.lights.new("lamp", "POINT")
    fed = FIRE * (1 + FED * (OPT["sun"] in ("dusk", "evening"))) if fire else LANTERN
    lamp.energy, lamp.color, lamp.shadow_soft_size, lamp.use_shadow = strong * fed * EXPOSED, linear((1.0, 0.78, 0.47)), 0.08, False
    lamp.use_custom_distance, lamp.cutoff_distance = True, reach
    o = bpy.data.objects.new("lamp", lamp)
    scene.collection.objects.link(o)
    o.location = place((x, y, z))
for name in NAMES:
    (x, z), (yaw, pitch), angle, *high = VIEWS[name]
    y = high[0] if high else float(ground(x, z)) - BASE + 1.55
    a, b = radians(yaw), radians(pitch)
    gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    for k, form, made in WARES:
        *middle, reach, _, _ = GROUPS[k]
        far = hypot(x - PLACE[0] - middle[0], y - middle[1], z - PLACE[1] - middle[2])
        near = OPT["wares"] == "fine" or OPT["wares"] != "simple" and far < float(OPT["wares"]) + reach
        made.hide_render = (form == "fine") != near
    o.location, o.rotation_euler = place((x - PLACE[0], y, z - PLACE[1])), place(gaze).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
    scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name in ("lore", "evening") else (1120, 630)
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
