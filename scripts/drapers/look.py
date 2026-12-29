"""Draw the Draper's Reach in its street, in either city, about as the game lights it.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/drapers/look.py -- OUT.. --pack FILE.npz
        --tex DIRECTORY[:DIRECTORY..] VIEW ... [--city terraces] [--sun noon] [--half] [--church DIRECTORY] [--site tanners]

The houses round it are those of scripts/gator/town.py, and the ground is that of the city. The light is a sky
that no roof keeps out, but for the shade that pack.py put in the corners, the sun with its shadows, no light
from one thing to another, and the tone curve of the game.
"""
import sys
from math import atan2, cos, degrees, pi, radians, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import reach  # noqa: E402
from reach import HALLS, LIFTS, PLAN, ground  # noqa: E402

sys.path.append(str(ROOT / "scripts/gator"))
from town import Town  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
OPT = dict(city="level", sun="noon", tex="", church="", pack="", far="75", hour="", folk="", half=False, empty=False, today=False, plain=False, samples="16", site="")
NAMES = []
while ARGS:
    word = ARGS.pop(0)
    if word in ("--half", "--empty", "--today", "--plain"):
        OPT[word[2:]] = True
    elif word.startswith("--"):
        OPT[word[2:]] = ARGS.pop(0)
    else:
        NAMES.append(word)
OUT = Path(NAMES.pop(0))
OUT.mkdir(parents=True, exist_ok=True)
CLIMBS = OPT["city"] == "terraces"
O = np.array([100.0, 200.0])
BASE = float(ground(*O)) if CLIMBS else 0.0


def street(x, z):
    return ground(x, z) - BASE if CLIMBS else np.zeros(np.broadcast(np.asarray(x, float), np.asarray(z, float)).shape)


def hall(n, s, d, to=None, pitch=3.0, fov=62, eye=1.62):
    """An eye in a hall, that looks along it or at another place of it."""
    h = HALLS[n]
    here = h.plan(s, d)
    there = h.plan(*(to or (s + 10, d)))
    return here, degrees(atan2(here[0] - there[0], here[1] - there[1])), pitch, fov, eye


def up_there(n, s, d, to, pitch=3.0, fov=68, floor=6.46):
    """An eye in the loft over a hall."""
    here, yaw, pitch, fov, _ = hall(n, s, d, to, pitch, fov)
    return here, yaw, pitch, fov, HALLS[n].lift * CLIMBS - BASE + floor + 1.62 - float(street(*here))


def spot(x, z, yaw, pitch=3.0, fov=62, eye=1.62):
    return np.array([x, z]), yaw, pitch, fov, eye


VIEWS = {
    "lore": hall(3, 0.9, -0.1, (26, 0.9), 3.5, 58),
    "lore1": hall(1, 0.5, -2.4, (24, -2.6), 3.5, 58),
    "lore5": hall(5, 0.8, 0.9, (26, 0.6), 3.0, 58),
    "back3": hall(3, 25.8, 0.4, (0, 0.0), 3.0, 60),
    "back5": hall(6, 20.6, -0.9, (0, -1.0), 3.0, 60),
    "wick": spot(14.0, 249.5, -66, 5, 62),
    "from-wick": spot(26, 239.3, -70.24, 4, 60),
    "street2": hall(2, 6.0, 7.0, (24, 3.5), 5, 62),
    "court23": hall(3, -1.0, 9.0, (9, 0.0), 6, 64),
    "street3": hall(3, 8.0, 11.5, (22, 1.0), 6, 62),
    "trade": hall(4, -4.5, 7.5, (20, 1.0), 6, 64),
    "map": hall(4, 14.5, 9.0, (14.5, 0), 6, 62),
    "caps": hall(4, 19.6, 1.3, (21.1, -1.4), -16, 58),
    "hoses": hall(4, 25.4, 1.3, (23.8, -1.4), -16, 58),
    "street5": hall(5, -2.0, 9.5, (14, 1.0), 6, 62),
    "coswald": hall(6, 26.5, 5.6, (5, 1.0), 6, 62),
    "east4": hall(5, 9.0, 8.5, (-14, 4.0), 7, 62),
    "roofs": hall(3, 6.0, 26.0, (22, -3), -14, 60, 17.0),
    "end3": spot(96.0, 218.0, -70.6, 3, 62),
    "far": spot(4.0, 262.0, -62, 5, 40),
    "ell": hall(3, 2.3, 0.75, (6.0, -1.0), -9, 58, 1.62),
    "loft-stair": up_there(5, 9.7, -3.75, (24, -4.35), 6),
    "loft-nave": up_there(5, 10.8, -9.6, (25, -9.4), 14, 72),
    "loft-louvres": up_there(5, 21.9, -3.9, (6, -4.6), 4),
    "loft-end": up_there(6, 12.4, -7.6, (23, -9.6), 6),
    "loft-bridge": up_there(6, 2.9, -6.0, (-12, -6.6), 1, 64),
    "loft-dark": up_there(5, 3.9, -3.7, (12, -3.75), 22, 72, 1.42),
    "loft-down": up_there(6, 12.2, -5.2, (20, -5.2), -22),
    "steps5": hall(5, -1.6, 0.6, (5.2, -2.6), 5, 62),
    "steps6": hall(6, 14.6, 0.6, (21.0, -3.6), 5, 62),
    "lane": hall(5, 28.3, 3.2, (28.9, -7.0), 24, 66),
    "loft-seats": up_there(6, 17.6, -7.4, (21.5, -11.4), -4, 62),
    "yard": spot(198, 118, 158.7, 5, 30),
}

EXTENT, FOLK_AT = (-38, 288, 62, 338), [(3, 29.5, 4.5), (3, 30.6, 3.4), (3, 31.5, 5.6), (3, 6.1, 0.25), (3, 4.7, -1.45), (3, 16.4, 0.2), (3, 12.2, -0.4), (3, 24.2, 0.4), (5, 6.0, -0.2), (5, 12.5, 0.1), (5, 20.4, -0.3), (5, 31, 3), (6, 9, -1.2), (6, 15, -1.6),
                               (1, 6.0, -2.7), (1, 12.0, -3.4), (1, 17.5, -2.2), (2, 20, 6.0), (2, 10, 7.0), (4, 24, 5.0), (4, 9, 8.0), (4, 22, 11), (5, 10, 9)]
FOLK_AT = [(*HALLS[n].plan(s, d), None) for n, s, d in FOLK_AT]
site = None
if OPT["site"]:
    # Another place that is made with the same tools says where it is, and from where one looks at it.
    sys.path.insert(0, str(HERE.parent / OPT["site"]))
    import scene as site  # noqa: E402

    HALLS, VIEWS, O, EXTENT, FOLK_AT = site.HOUSES, site.VIEWS, np.array(site.MIDDLE), site.EXTENT, site.FOLK
    BASE = float(ground(*O)) if CLIMBS else 0.0

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene


def place(p):
    return Vector((p[0], -p[2], p[1]))


SUNS = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42), grey=(0.05, 0.05, 0.05), rain=(0.0, 0.0, 0.0), dusk=(0.0, 0.0, 0.0))
SKIES = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78), grey=(1.05, 1.1, 1.2), rain=(1.05, 1.13, 1.25), dusk=(0.17, 0.235, 0.38))
SUN, SKY = SUNS[OPT["sun"]], SKIES[OPT["sun"]]


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def material(name, tint=(1, 1, 1), picture=None, relief=None, wet=None, rough=0.9, glow=0.0, both=False, shine=0.2):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    p.inputs["Specular IOR Level"].default_value = 0.5 if wet else shine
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
        last = times(last, image(picture).outputs[0])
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


def raw(name):
    for folder in OPT["tex"].split(":"):
        if (Path(folder) / f"{name}.png").exists():
            return Path(folder) / f"{name}.png"
    raise FileNotFoundError(name)


city = {k: material(k, linear(c), T / f"ombreval_{k}.png", both=True) for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), fieldstone=(0.72, 0.69, 0.65), limestone=(0.90, 0.87, 0.80),
    slate=(0.6, 0.62, 0.66), linen=(0.93, 0.92, 0.88)).items()}
GLOWS = {"noon": 0.10, "morning": 0.14, "grey": 0.16, "rain": 0.35, "evening": 0.7, "dusk": 5.0}[OPT["sun"]]
# As the game has them, and the wool as it will.
own = dict(
    oak=material("oak", (1, 1, 1), raw("drapers_oak"), raw("drapers_oak_relief")),
    small=material("small", (1, 1, 1), raw("drapers_small"), rough=0.8, shine=0.15),
    stone=material("stone", (0.56, 0.555, 0.57), raw("coswald_stone"), raw("coswald_stone_relief")),
    rubble=material("rubble", (0.80, 0.80, 0.82), raw("ilvane_rubble"), raw("ilvane_rubble_relief")),
    plaster=material("own plaster", (0.95, 0.94, 0.95), raw("wickmarket_plaster"), raw("wickmarket_plaster_relief")),
    tile=material("tile", (0.86, 0.88, 0.92), raw("wickmarket_tile"), raw("wickmarket_tile_relief")),
    flags=material("flags", (1.0, 1.0, 1.0), raw("drapers_flags"), raw("drapers_flags_relief"), rough=0.75, shine=0.15),
    wool=material("wool", (1, 1, 1), raw("drapers_wool"), raw("drapers_wool_relief"), rough=0.95, both=True, shine=0.1),
    pane=material("pane", (0.012, 0.016, 0.022), rough=0.25),
    lit=material("lit", (1.0, 0.56, 0.20), glow=GLOWS) if OPT["sun"] in ("evening", "dusk") else material("lit", (0.03, 0.028, 0.026), rough=0.25),
)
own["ware"] = own["core"] = own["slats"] = own["oak"]
own["curb"], own["veil"] = own["stone"], own["wool"]
soil = material("street", (2.5, 2.3, 2.05), raw("street_stone_0"), raw("street_relief_0"), both=True)
bank = material("bank", (0.7, 0.7, 0.7), raw("ilvane_rubble"), both=True)

# What the game leaves out by how far the eye is from the middle of a hall: from and to where it is drawn.
NEAR = dict(ware=(0, 52), small=(0, 52), oak=(0, 64), stone=(0, 64), wool=(0, 64), slats=(0, 64), veil=(64, 1e9))
BY_REACH = []
if not OPT["today"]:
    made = np.load(OPT["pack"])
    for n, h in HALLS.items():
        lift = (h.lift - BASE) if CLIMBS else 0.0
        stands = h.place + (0 if CLIMBS else getattr(h, "level", 0))
        by = np.array([stands[0] - O[0], lift, stands[1] - O[1]])
        for name in {key.split("/")[1] for key in made.files if key.startswith(f"{n}/") and key.count("/") == 2}:
            a = {key: made[f"{n}/{name}/{key}"] for key in ("p", "n", "uv", "c", "i", "h")}
            p = a["p"].astype(float) + by
            if CLIMBS:
                p[:, 1] += a["h"]
            o = mesh(f"{n} {name}", p, a["n"], a["uv"], a["c"], a["i"], own[name.lstrip("~")])
            if OPT["site"]:
                # One form near by, and another from afar.
                BY_REACH.append((o, h.place, site.reach(name)))
            elif name in NEAR:
                BY_REACH.append((o, h.place, NEAR[name]))
            # The game throws shadows from the plain form alone.
            o.visible_shadow = name.lstrip("~") in ("core", "plaster", "rubble", "tile", "slats") or name in ("~oak", "~wool")


# The low walls of the city that climbs, where the site has some.
for n, (a, b, wide, high) in enumerate(getattr(site, "PARAPETS", ()) if CLIMBS else ()):
    way = (b - a) / np.linalg.norm(b - a)
    side = np.array([way[1], -way[0]]) * wide / 2
    k = max(2, round(float(np.linalg.norm(b - a))))
    for t0, t1 in zip(np.linspace(0, 1, k)[:-1], np.linspace(0, 1, k)[1:]):
        ring = [a + (b - a) * t + s * side for t, s in ((t0, 1), (t1, 1), (t1, -1), (t0, -1))]
        top = max(float(street(*(q + side * s))) for q in ring for s in (-2, 2)) + high
        p = np.array([(q[0] - O[0], y, q[1] - O[1]) for y in (top - high - 4, top) for q in ring], float)
        f = np.array([(0, 4, 1), (1, 4, 5), (1, 5, 2), (2, 5, 6), (2, 6, 3), (3, 6, 7), (3, 7, 0), (0, 7, 4), (4, 7, 5), (5, 7, 6)])
        p = p[f].reshape(-1, 3)
        mesh(f"parapet {n}", p, None, np.stack([p[:, 2] / 2, p[:, 1] / 2], 1), np.full((len(p), 3), 0.6), np.arange(len(p)).reshape(-1, 3), own["stone"])


# What the city itself hangs on the halls: the leaves of the doors, and the map of the roads.
if not OPT["today"] and not OPT["site"]:
    leaf = material("leaf", (0.055, 0.040, 0.028), both=True)
    chart = material("chart", (0.9, 0.9, 0.9), T / "road_supply_routes.png", both=True)

    def pane(h, corners, m, d=0.0):
        lift = (h.lift - BASE) if CLIMBS else 0.0
        p = np.array([h.at(s, y, w + d) for s, y, w in corners]) + (h.place[0] - O[0], lift, h.place[1] - O[1])
        mesh("pane", p, None, np.array([(0, 1), (1, 1), (1, 0), (0, 0)], float), np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), m)

    for n, s, w in ((1, (24.0, 24.0), (-6.825, -8.175)), (2, (14.175, 12.825), (0, 0)), (3, (0, 0), (-7.325, -8.675)), (4, (13.825, 15.175), (-16, -16)), (5, (27.0, 27.0), (-7.325, -8.675)), (6, (10.825, 12.175), (-15, -15))):
        h = HALLS[n]
        inward = (-0.10 if s[0] > 20 else 0.10) if s[0] == s[1] else 0.0
        back = -0.10 if w[0] == 0 else 0.10 if w[0] == w[1] else 0.0
        pane(h, [(s[0] + inward, 0, w[0] + back), (s[1] + inward, 0, w[1] + back), (s[1] + inward, 2.5, w[1] + back), (s[0] + inward, 2.5, w[0] + back)], leaf)
    pane(HALLS[4], [(17.45, 1.0, 0.2), (11.55, 1.0, 0.2), (11.55, 5.5, 0.2), (17.45, 5.5, 0.2)], chart)

# The other houses.
names = dict(roofs="terracotta")
halls = {h.id for h in HALLS.values()} if not OPT["site"] else set()
DARKER = dict(fieldstone=1.0)
eyes = np.array([VIEWS[name][0] for name in NAMES])
for house in PLAN["buildings"]:
    middle = np.mean(house["polygon"], 0)
    far = np.min(np.hypot(*(eyes - middle).T))
    if house["id"] == "named_lanthorn" or far > float(OPT["far"]) + 60 or (house["id"] in halls and not OPT["today"]):
        continue
    town = Town.__new__(Town)
    town.m, town.new, town.land = {}, True, None
    town.house(house)
    lift = LIFTS.get(house["id"], 0.0) - BASE if CLIMBS else 0.0
    for name, part in town.m.items():
        a = part.array()
        if not len(a):
            continue
        p = a[:, :3] + (-O[0], lift, -O[1])
        kind = {"fieldstone": "fieldstone", "plaster": "plaster", "limestone": "limestone", "terracotta": "terracotta", "slate": "slate"}.get(name, "timber")
        if name in ("glass", "windows", "panes"):
            kind = None
        i = np.arange(len(a)).reshape(-1, 3)
        mesh(f"{house['id']} {name}", p, a[:, 3:6], a[:, 6:8], a[:, 10:13], i, city[kind] if kind else own["pane"])
    # What stands below a house on a slope.
    if CLIMBS:
        ring = np.array(house["polygon"]) - O
        p, uv = [], []
        for a, b in zip(ring, np.roll(ring, -1, 0)):
            long = np.hypot(*(b - a))
            p += [(a[0], lift - 6, a[1]), (b[0], lift - 6, b[1]), (b[0], lift, b[1]), (a[0], lift, a[1])]
            uv += [(0, 6), (long, 6), (long, 0), (0, 0)]
        k = np.arange(len(ring)) * 4
        mesh("foot", np.array(p), None, np.array(uv) / 5.0, np.ones((len(p), 3)), np.concatenate([np.stack([k, k + 1, k + 2], 1), np.stack([k, k + 2, k + 3], 1)]), bank)

xs, zs = np.arange(*EXTENT[:2], 0.5), np.arange(*EXTENT[2:], 0.5)
X, Z = np.meshgrid(xs, zs, indexing="ij")
Y = street(X, Z)
p = np.stack([X - O[0], Y, Z - O[1]], -1).reshape(-1, 3)
k = np.arange(X.size).reshape(X.shape)
a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
steep = np.ptp(np.stack([Y.ravel()[q] for q in (a, b, c, d)]), 0) > 0.42
uv = np.stack([X, Z], -1).reshape(-1, 2) / 6.0
tone = np.ones_like(p)
for part, m, flat in ((~steep, soil, uv), (steep, bank, np.stack([(X + Z), -Y * 1.0], -1).reshape(-1, 2) / 5.0)):
    if part.any():
        q = [v[part] for v in (a, b, c, d)]
        mesh("ground", p, None, flat, tone, np.concatenate([np.stack([q[0], q[3], q[2]], 1), np.stack([q[0], q[2], q[1]], 1)]), m)

if OPT["church"]:
    lift = (30.0 if CLIMBS else 0.0) - BASE
    tones = dict(fine=(0.44, 0.41, 0.36), rose=(0.10, 0.12, 0.22), stone=(0.46, 0.43, 0.37), norr=(0.46, 0.43, 0.37), thin=(0.44, 0.41, 0.36), lead=(0.16, 0.17, 0.19), stallning=(0.14, 0.11, 0.08), glass=(0.05, 0.06, 0.09))
    for name, c in tones.items():
        file = Path(OPT["church"]) / f"{name}.npz"
        if file.exists():
            a = np.load(file)
            p = a["pos"] + (-O[0], lift, -O[1])
            mesh("church " + name, p, None, a["uv"], np.ones_like(p), a["idx"], material("church " + name, c))

# People, for the scale of it: a cloak, a head and a cap.
import json  # noqa: E402

nav = json.loads((ROOT / ("assets/world/terraces/navigation.json" if CLIMBS else "assets/world/navigation.json")).read_text())
r = np.random.default_rng(12)
dyes = [(0.05, 0.035, 0.025), (0.035, 0.045, 0.06), (0.10, 0.03, 0.022), (0.055, 0.055, 0.035), (0.12, 0.085, 0.05), (0.03, 0.03, 0.035)]
folk = [material(f"folk {j}", c, both=True) for j, c in enumerate(dyes)]
skin = material("skin", (0.40, 0.23, 0.15), both=True)


FOLK = {}
CLASSES = ("merchant", "craftsman", "laborer", "craftsman", "merchant", "laborer", "poor", "notable")


def part_of(name, picture):
    if name not in FOLK:
        a = dict(np.load(Path(OPT["folk"]) / f"{name}.npz"))
        FOLK[name] = a, material("folk " + name, (1, 1, 1), Path(OPT["folk"]) / f"{picture}.png", both=True)
    return FOLK[name]


def figure(x, z, y, yaw, tall):
    """One of the folk of the game, with the arms down and the hands before them."""
    dress = f"{CLASSES[int(r.integers(len(CLASSES)))]}_{'fm'[int(r.random() < 0.6)]}"
    a, m = part_of(dress, dress)
    p, w = a["p"].astype(float), a["w"] / 255.0
    q = np.zeros_like(p)
    bend = [r.uniform(0.2, 1.3) for _ in range(2)]

    def turned(v, about, axis, angle):
        v = v - about
        c, s = cos(angle), sin(angle)
        i, j = [(1, 2), (2, 0), (0, 1)][axis]
        out = v.copy()
        out[:, i], out[:, j] = c * v[:, i] - s * v[:, j], s * v[:, i] + c * v[:, j]
        return out + about

    for joint in range(int(a["j"].max()) + 1):
        share = (w * (a["j"] == joint)).sum(1)
        v = p
        if joint in (2, 3, 4, 5):
            side = -1 if joint % 2 == 0 else 1
            shoulder, elbow = np.array([side * 0.17, 0.43, 0.0]), np.array([side * 0.325, 0.19, 0.0])
            if joint in (4, 5):
                v = turned(v, elbow, 0, bend[(side + 1) // 2])
            v = turned(v, shoulder, 2, -side * 0.42)
            v = turned(v, shoulder, 0, 0.25)
        q += v * share[:, None]
    skin_ = int(r.integers(38))
    dye = lambda: np.array([(0.16, 0.10, 0.06), (0.09, 0.11, 0.15), (0.22, 0.07, 0.05), (0.13, 0.13, 0.08), (0.28, 0.20, 0.11), (0.07, 0.07, 0.08), (0.20, 0.15, 0.10)][int(r.integers(7))]) * 1.9
    parts = [(q + (0, 0.91, 0), a, m, dye())]
    a, m = part_of(f"head_{skin_:02}", f"head_{skin_:02}")
    parts.append((a["p"] + (0, 0.91 + 0.575, 0), a, m, np.ones(3)))
    a, m = part_of(f"hat_{('coif', 'knotted', 'hood', 'rolled', 'straw', 'brim')[int(r.integers(6))]}", "hats")
    parts.append((a["p"] + (0, 0.91 + 0.575, 0), a, m, dye()))
    c, s = cos(yaw), sin(yaw)
    for v, a, m, tint in parts:
        v = v * tall
        n = a["n"]
        spin = lambda t: np.stack([t[:, 0] * c + t[:, 2] * s, t[:, 1], -t[:, 0] * s + t[:, 2] * c], 1)
        mesh("folk", spin(v) + (x - O[0], y, z - O[1]), spin(n), a["uv"], np.ones((len(v), 3)) * 0.8 * tint, a["i"], m)


def person(x, z, yaw, m, cap):
    y, tall = float(street(x, z)), r.uniform(0.93, 1.05)
    rings = [(0.0, 0.17, 0.13), (0.05, 0.24, 0.20), (0.55, 0.21, 0.18), (0.95, 0.165, 0.13), (1.25, 0.215, 0.13), (1.40, 0.205, 0.115), (1.48, 0.09, 0.08), (1.50, 0.055, 0.06)]
    head = [(1.49, 0.05, 0.055), (1.55, 0.075, 0.09), (1.64, 0.085, 0.10), (1.70, 0.08, 0.095)]
    hat = [(1.66, 0.098, 0.115), (1.72, 0.095, 0.11), (1.78, 0.07, 0.08), (1.81, 0.0, 0.0)]
    n = 12
    if OPT["folk"]:
        return figure(x, z, y, yaw, tall)
    for part, mat in ((rings, m), (head, skin), (hat, cap)):
        p = np.array([[x - O[0] + a * cos(t) * cos(yaw) + b * sin(t) * sin(yaw), y + h * tall, z - O[1] - a * cos(t) * sin(yaw) + b * sin(t) * cos(yaw)] for h, a, b in part for t in np.linspace(0, 2 * pi, n, endpoint=False)])
        i = [(j * n + q, j * n + (q + 1) % n, (j + 1) * n + (q + 1) % n) for j in range(len(part) - 1) for q in range(n)]
        i += [(j * n + q, (j + 1) * n + (q + 1) % n, (j + 1) * n + q) for j in range(len(part) - 1) for q in range(n)]
        o = mesh("folk", p, None, np.zeros((len(p), 2)), np.ones_like(p), np.array(i), mat)
        for f in o.data.polygons:
            f.use_smooth = True


if not OPT["empty"]:
    for patch in nav["resident_places"]["patches"]:
        for q in patch["spots"]:
            x, z = q["xz"]
            if np.min(np.hypot(*(eyes - (x, z)).T)) < 1.6 or np.hypot(x - O[0], z - O[1]) > 110 or r.random() < 0.55:
                continue
            person(x, z, q["facing_yaw"] + r.uniform(-0.8, 0.8), folk[int(r.integers(6))], folk[int(r.integers(6))])
    for x, z, yaw in FOLK_AT:
        if np.min(np.hypot(*(eyes - (x, z)).T)) > 1.6:
            person(x, z, r.uniform(0, 6.28) if yaw is None else yaw, folk[int(r.integers(6))], folk[int(r.integers(6))])


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


hour = float(OPT["hour"] or dict(morning=8.0, noon=12.0, evening=17.6, grey=13.5, rain=13.5, dusk=20.0)[OPT["sun"]])
lamp = bpy.data.lights.new("sun", "SUN")
# The noon sun stands so high that a wall gets no more than this share of it.
lamp.energy, lamp.color, lamp.angle = pi / 0.416, SUN, 0.009 if OPT["sun"] not in ("grey", "rain") else 0.3
o = bpy.data.objects.new("sun", lamp)
scene.collection.objects.link(o)
o.rotation_euler = place(sunlight(hour)).to_track_quat("Z", "Y").to_euler()
world = bpy.data.worlds.new("sky")
scene.world = world
world.use_nodes = True
back = world.node_tree.nodes["Background"]
back.inputs[0].default_value = (*(0.62 * v for v in dict(grey=(0.9, 0.95, 1.0), rain=(1.15, 1.22, 1.30), dusk=(0.075, 0.115, 0.20)).get(OPT["sun"], (0.52, 0.72, 0.88))), 1)
world.cycles_visibility.diffuse = False
scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", int(OPT["samples"]), True
scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces, scene.cycles.transparent_max_bounces = 4, 0, 1, 8
scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
# The lanterns are lit from 18:03 on and burn as they will by 19:30: `flame` in `src/city/wickmarket.rs`.
lit = min(1.0, max(0.0, (0.95 * (hour - 17) / 4 - 0.25) / 0.35))
lit = 520 * lit * lit * (3 - 2 * lit) if OPT["hour"] else 520 if OPT["sun"] == "dusk" else 200
if OPT["sun"] in ("dusk", "evening") and not OPT["today"]:
    for n, h in HALLS.items():
        lift = (h.lift - BASE) if CLIMBS else 0.0
        for x, y, z, far, strong, fire in (*made[f"{n}/lights"], *(made[f"{n}/~lights"] if f"{n}/~lights" in made.files else ())):
            lamp = bpy.data.lights.new("lamp", "POINT")
            lamp.energy, lamp.color, lamp.shadow_soft_size, lamp.use_shadow = strong * lit, (1.0, 0.56, 0.24), 0.08, False
            lamp.use_custom_distance, lamp.cutoff_distance = True, far
            o = bpy.data.objects.new("lamp", lamp)
            scene.collection.objects.link(o)
            o.location = place((x + h.place[0] - O[0], y + lift, z + h.place[1] - O[1]))
for name in NAMES:
    (x, z), yaw, pitch, angle, high = VIEWS[name]
    y = float(street(x, z)) + high
    for o, place_, (low, far) in BY_REACH:
        o.hide_render = (low == 0 if OPT["site"] else not o.name.endswith("veil")) if OPT["plain"] else not low <= np.hypot(*(place_ - (x, z))) < far
    a, b = radians(yaw), radians(pitch)
    gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location, o.rotation_euler = place((x - O[0], y, z - O[1])), place(gaze).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
    scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name.startswith(("lore", "ell")) else (1120, 630)
    scene.render.resolution_percentage = 60 if OPT["half"] else 100
    path = str(OUT / f"{name}-{OPT['city']}-{OPT['sun']}{'-idag' if OPT['today'] else '-enkel' if OPT['plain'] else ''}")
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
    print("drew", path + ".png", flush=True)
