"""Draw the Tally Bridge and the square before it, with the pack that the game reads.

    blender --background --threads 2 --python scripts/tally/look.py -- OUT lore west [--city terraces]
        [--sun morning|noon|evening|grey|lamplight] [--half] [--tex DIRECTORY] [--ground FILE.npz]

`--ware wax` or `apples` lays that on the stalls instead. `--tex` has the PNGs of the pictures, and `--ground` the heights of the city that climbs as x0, z0, step
and h in rows along X. `--far yes` or `no` draws the simple form of the fronts everywhere, or nowhere. `--behind 1.35` puts the red so far
into the houses, where the dark behind an open hatch hides it. `--gate river` sets that gate of the city at the end of the street
(`scripts/gates/scene.py`), `--hour` is another hour of the day, and `--wide` how many pixels across. The houses are boxes and the people are posts: only the place itself is as in
the game. The light is about that of the game: a sky that no roof keeps out, but for the shade that
pack.py put in the corners, no light from one thing to another, no face from behind, and the tone
curve of the game.
"""
import json
import sys
from math import atan2, cos, degrees, pi, radians, sin
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.append(str(ROOT / "scripts/gator"))
sys.dont_write_bytecode = True

import streets  # noqa: E402
from laid import laid  # noqa: E402
from fronts import PLASTER, city_wash, city_windows  # noqa: E402
from glaziers import HEARTH  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
OPT = dict(city="level", sun="noon", tex="", ground="", church="", ware="provis", street="", far="", behind="0", lanterns="", bare="", fine="", red="", around="", bellday="", gate="", open="", hour="", wide="1120", wall="", citywall="", stone="", half=False, **{"with": ""})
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
ON_CUT = any(name.startswith("cut-") for name in NAMES)
OUT.mkdir(parents=True, exist_ok=True)
# With `--street` only that street is drawn, and a view is a way along its road in the plan: `on-40` stands
# forty metres from its beginning and looks on, `back-90` looks back, `up-60` looks on and up.
STREET = streets.STREETS[OPT["street"]] if OPT["street"] else None
# The views of the Cut beyond the bridge draw the bridge and the fronts there.
ON_NORTH = any(name.startswith("north-") for name in NAMES)
# The street whose fronts are drawn.
ROW = STREET or (streets.SHAMBLES if ON_NORTH else streets.CUT)
# And those of another street, `--with NAME`: a house can have a front on two of its sides.
ROWS = [ROW] + [streets.STREETS[name] for name in OPT["with"].split(",") if name]
PLACE = STREET.middle if STREET else (-213.5, 73.5)
# How far from the street there are houses and walls of terraces.
AROUND = float(OPT["around"] or 55)
# Eye in the plan, yaw and pitch, and the angle from top to bottom. A fourth number is the height.
VIEWS = {
    "lore": ((-218.8, 52.8), (177.0, 14.0), 62),
    "wide": ((-213.2, 45.5), (180.0, 13.0), 52),
    "near": ((-214.6, 56.5), (180.0, 20.0), 70),
    "square": ((-207.0, 32.0), (170.0, 7.0), 60),
    "tallage": ((-225.4, 26.4), (178.0, 5.0), 50),
    "street": ((-215.6, 23.6), (182.0, 5.0), 55),
    "balance": ((-225.6, 35.6), (184.0, 3.0), 62),
    "booth": ((-224.9, 31.0), (225.0, 4.0), 55),
    "goods": ((-225.6, 27.4), (150.0, -4.0), 55),
    "yoke": ((-226.6, 35.2), (-42.0, -5.0), 50),
    "west": ((-213.5, 101.0), (0.0, 8.0), 60),
    "d03": ((-213.5, 96.0), (0.0, 6.0), 70),
    "cut": ((-213.5, 179.0), (0.0, 4.0), 55),
    "under": ((-210.0, 71.6), (-60.0, 6.0), 70),
    "pier": ((-214.0, 62.5), (150.0, 12.0), 65),
    "tower": ((-207.5, 58.0), (205.0, 22.0), 70),
    "hall": ((-196.0, 60.0), (182.0, 4.0), 65),
    "lofts": ((-222.0, 52.0), (128.0, 22.0), 70),
    "corner": ((-226.0, 95.0), (-30.0, 12.0), 65),
    "over": ((-200.0, 30.0), (165.0, -18.0), 60, 34.0),
    "stall": ((-217.4, 47.75), (180.0, -16.0), 62),
    # The rest of the Cut.
    "cut-lore": ((-215.5, -166.0), (180.0, 7.0), 50),
    "cut-back": ((-212.0, -4.0), (0.0, 6.0), 50),
    "cut-bank": ((-206.0, -132.0), (163.0, 15.0), 65),
    "cut-mid": ((-216.0, -78.0), (20.0, 14.0), 65),
    "cut-shop": ((-210.5, -139.5), (-118.0, 9.0), 65),
    "cut-wall": ((-207.5, -157.0), (-148.0, 8.0), 60),
    "cut-signs": ((-209.5, -160.0), (157.0, 14.0), 60),
    # What hangs there, from below, and the board beside the beam, from both sides.
    "cut-cask": ((-218.6, -59.6), (24.0, 62.0), 50),
    "cut-bale": ((-208.6, -70.6), (-23.0, 40.0), 50),
    "cut-board": ((-215.5, -26.0), (18.0, 22.0), 45),
    "cut-board-back": ((-214.5, -64.0), (156.0, 20.0), 45),
    # And beyond the bridge, to the Shambles: along it both ways, into the lane under the street, and at
    # both rows of houses. `north-game` is a picture that there is of the game.
    "north-lore": ((-212.0, 178.0), (2.0, 6.0), 55),
    "north-back": ((-214.0, 99.0), (180.0, 6.0), 55),
    "north-game": ((-212.5, 166.0), (28.0, -12.3), 60),
    "north-west": ((-209.0, 158.0), (52.0, 8.0), 65),
    "north-east": ((-218.0, 158.0), (-48.0, 9.0), 65),
    "north-lane": ((-222.6, 168.0), (4.0, 12.0), 65),
    "north-high": ((-205.0, 134.0), (-62.0, 34.0), 65),
    # What stands in the lane under the street, from both ends of it and over the rail.
    "north-yard": ((-222.6, 138.2), (8.0, 6.0), 65),
    "north-wash": ((-222.6, 162.8), (163.0, 7.0), 65),
    "north-rail": ((-216.6, 135.5), (52.0, -14.0), 60),
}

for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene


def place(p):
    return Vector((p[0], -p[2], p[1]))


# The light of the sun on a wall that looks south at noon, and of the sky on any wall. Both were
# measured in a picture from the game (scripts/sluice/look.py).
SUN = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42), grey=(0.05, 0.05, 0.05), lamplight=(0.0, 0.0, 0.0))[OPT["sun"]]
SKY = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78), grey=(1.05, 1.1, 1.2), lamplight=(0.20, 0.29, 0.46))[OPT["sun"]]


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def material(name, tint, picture=None, relief=None, wet=None, alpha=False, rough=0.9, glow=0.0, both=False, unlit=False):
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
    if unlit:
        # It has the colour of its corners in any light.
        p.inputs["Base Color"].default_value, p.inputs["Specular IOR Level"].default_value, glow = (0, 0, 0, 1), 0.0, 1.0
    else:
        l.new(last, p.inputs["Base Color"])
    sky = n.new("ShaderNodeRGB")
    sky.outputs[0].default_value = (*((glow,) * 3 if glow else SKY), 1)
    l.new(times(last, sky.outputs[0]), p.inputs["Emission Color"])
    p.inputs["Emission Strength"].default_value = 1
    if OPT["sun"] == "lamplight" and not glow:
        # After the sun is down the light comes from above: the ground has more than three times that of a wall.
        turn, up, more = (n.new("ShaderNode" + k) for k in ("NewGeometry", "SeparateXYZ", "MapRange"))
        more.inputs["To Min"].default_value, more.inputs["To Max"].default_value = 1.0, 3.4
        l.new(turn.outputs["Normal"], up.inputs[0])
        l.new(up.outputs["Z"], more.inputs["Value"])
        l.new(more.outputs[0], p.inputs["Emission Strength"])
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
# The walls of the terraces, with `--wall` in another picture. That is the stone of the common houses, half as coarse.
terrace_stone, STONE_M = (material("terraces", linear((0.72, 0.69, 0.65)), OPT["wall"], both=True), 7 / 1.5) if OPT["wall"] else (city["fieldstone"], 3.5)
# With `--stone` the field stone of the fronts has the picture of the common houses and the tone of its house, as in the game.
if OPT["stone"]:
    from gator import look as tone_of
    TONES = {b["id"]: tone_of(b)["stone"] for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"]}
rubble = material("rubble", linear((0.72, 0.69, 0.65)), OPT["stone"], both=True) if OPT["stone"] else city["fieldstone"]
# As in tally.rs.
STONE = (0.62, 0.60, 0.57)
own = dict(
    wall=material("wall", STONE, T / "ombreval_limestone.png"),
    cut=material("cut", STONE, RAW / "coswald_stone.png", RAW / "coswald_stone_relief.png"),
    pier=material("pier", STONE, RAW / "coswald_stone.png", RAW / "coswald_stone_relief.png"),
    oak=material("oak", (0.78, 0.82, 0.90), RAW / "coswald_oak.png", RAW / "coswald_oak_relief.png"),
    tile=material("tile", (0.46, 0.56, 0.66), RAW / "coswald_tile.png", RAW / "coswald_tile_relief.png"),
    plaster=city["plaster"], rope=city["linen"], cloth=city["canvas"],
    sack=material("sack", (0.95, 0.95, 0.95), RAW / "tally_sacking.png", RAW / "tally_sacking_relief.png"),
    iron=material("iron", linear((0.055, 0.06, 0.06)), rough=0.68), glow=material("glow", (1.0, 0.62, 0.25), glow=2.5) if not STREET else material("glow", (1.0, 1.0, 1.0), unlit=True, both=True),
    hearth=material("hearth", (HEARTH,) * 3, T / "ombreval_fieldstone.png", unlit=True),
    dark=material("dark", (0.08, 0.07, 0.06)), glass=material("glass", (0.044, 0.048, 0.052), rough=0.3),
    clay=material("clay", (0.1, 0.1, 0.1), RAW / "coswald_stone.png", rough=0.8),
    stone=rubble, paint=material("paint", (1, 1, 1), T / "ombreval_shop_signs.png"),
)
# Where the arm of the balance hangs.
PIVOT = np.float32((-11.5, 3.28, -30.9))

grid = np.load(OPT["ground"]) if OPT["city"] == "terraces" else None
LIFTS = dict(line.split("\t")[:2] for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])


def ground(x, z):
    """World height at a point of the plan, as many at a time as wanted."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    # The flags along both sides of the Cut lie a step over its middle.
    bank = np.where(ON_NORTH & (np.abs(x + 213.5) > 5) & (np.abs(x + 213.5) < 11.7) & (z > 105) & (z < 181), 0.25, 0.0)
    if grid is None:
        return np.zeros(np.broadcast(x, z).shape) + bank
    h = grid["h"]
    u = np.clip((x - grid["x0"]) / grid["step"], 0, h.shape[0] - 1.001)
    v = np.clip((z - grid["z0"]) / grid["step"], 0, h.shape[1] - 1.001)
    i, j = u.astype(int), v.astype(int)
    a, b = u - i, v - j
    return (h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b + bank


BASE = float(ground(*PLACE))
data = (ROOT / "assets/places/tally.bin").read_bytes() if not STREET else b"\0" * 64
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
    if name.startswith("a_"):
        name, p = name[2:], p + PIVOT
    elif name.startswith("h_"):
        name = name[2:]
        if grid is not None:
            p[:, 1] += float(LIFTS["named_bonded_warehouse"]) - BASE
    mesh(name, p, n, uv, c, i, own[name])


# The walls that the fronts hide, and the pieces of a street near and far.
def added(name):
    """What is laid on top of the picture: it only makes it lighter (`scripts/hungry_ox/look.py`)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    n.clear()
    corner, shine, clear, both, end = (n.new("ShaderNode" + k) for k in ("VertexColor", "Emission", "BsdfTransparent", "AddShader", "OutputMaterial"))
    corner.layer_name = "Col"
    l.new(corner.outputs[0], shine.inputs[0])
    l.new(shine.outputs[0], both.inputs[0])
    l.new(clear.outputs[0], both.inputs[1])
    l.new(both.outputs[0], end.inputs[0])
    return m


def burn(street):
    """The fires of a street and their lamps, which the game makes from its list."""
    file = ROOT / f"assets/places/{street.name}.tsv"
    if not file.exists():
        return
    sys.path.append(str(ROOT / "scripts/hungry_ox"))
    from kit import Batch
    from tools import Inn

    class Fire:
        batches = {"blaze": Batch(1.0)}

    for word, house_id, cities, *numbers in (row.split("\t") for row in file.read_text().splitlines()):
        if not int(cities) & (1 if grid is None else 2) or word not in ("fire", "light", "lamp"):
            continue
        x, y, z, *more = map(float, numbers)
        at_ = np.array((x - PLACE[0], y + (0.0 if grid is None else float(LIFTS[house_id]) - BASE), z - PLACE[1]))
        if word == "fire":
            p = Fire.batches["blaze"].p
            first = len(p)
            Inn.blaze(Fire, at_, *more, t=1.7 + 4.7 * x)
            # A tongue turns on its way up, as in `src/city/fronts/works.rs`.
            for k in range(first, len(p), 3):
                turn = (p[k + 1][1] - at_[1]) / more[1]
                c, s = np.cos(turn), np.sin(turn)
                for e in (k, k + 2):
                    d = p[e] - p[k + 1]
                    p[e] = p[k + 1] + np.array((c * d[0] + s * d[2], d[1], c * d[2] - s * d[0]))
        else:
            lamp = bpy.data.lights.new("fire", "POINT")
            # Lumens as watts in the exposure of the noon.
            lamp.energy, lamp.color, lamp.shadow_soft_size, lamp.use_shadow = more[0] * 1.17e-4, (1.0, 0.52, 0.20), 0.1, False
            made = bpy.data.objects.new("fire", lamp)
            made.location = (at_[0], -at_[2], at_[1])
            bpy.context.scene.collection.objects.link(made)
    a = Fire.batches["blaze"].arrays()
    mesh("blaze", a["p"], a["n"], a["uv"], a["c"], a["i"], added("blaze"))


def hang(street):
    """The lanterns of a street and their light, as `src/city/hung_lanterns.rs` hangs and lights them."""
    size, small, half = 0.85, 0.42, 0.17
    glass = (-0.34 - 1.5 * half, -0.32)
    low = -0.40 - 1.5 * half
    own["lantern"], own["horn"] = material("lantern", (0.012, 0.012, 0.012), rough=0.68, both=True), material("horn", (1, 1, 1), unlit=True, both=True)
    for row in (ROOT / "assets/places/lanterns.tsv").read_text().splitlines():
        name, house_id, cities, kind, *numbers = row.split("\t")
        if name != street.name or not int(cities) & (1 if grid is None else 2):
            continue
        x, y, z, ox, oz = map(float, numbers)
        ring = np.array((x - PLACE[0], y + (0.0 if grid is None else float(LIFTS[house_id]) - BASE), z - PLACE[1]))
        out, side, up = np.array((ox, 0, oz)), np.array((oz, 0, -ox)), np.array((0, 1.0, 0))
        big = size if kind == "arm" else size * small
        def quads(faces, m, tint):
            p = np.concatenate(faces)
            i = np.array([(4 * k + a, 4 * k + b, 4 * k + c) for k in range(len(faces)) for a, b, c in ((0, 1, 2), (0, 2, 3))])
            mesh("lantern", p, None, np.zeros((len(p), 2)), np.ones_like(p) * tint, i, m).visible_shadow = False
        def lathe(rings):
            at_ = lambda k, r: ring + (side * cos(k * pi / 3) * r[0] + out * sin(k * pi / 3) * r[0] + up * r[1]) * big
            return [np.array((at_(k, b), at_(k + 1, b), at_(k + 1, a), at_(k, a))) for a, b in zip(rings, rings[1:]) for k in range(6)]
        def rod(a, b, r):
            way = (b - a) / np.linalg.norm(b - a)
            u = np.cross(way, side if abs(way @ side) < 0.9 else up)
            u /= np.linalg.norm(u)
            v = np.cross(way, u)
            c = [a + (u * s + v * t) * r for s, t in ((1, 1), (-1, 1), (-1, -1), (1, -1))]
            d = [q + b - a for q in c]
            return [np.array((c[k], c[(k + 1) % 4], d[(k + 1) % 4], d[k])) for k in range(4)]
        faces = lathe([(0.004, low), (0.46 * half, low + 0.03), (0.50 * half, low + 0.07), (0.004, low + 0.071)]) + lathe([(0.62 * half, -0.322), (0.78 * half, -0.33), (0.80 * half, -0.30), (0.34 * half, -0.17), (0.02, -0.12)])
        if kind == "arm":
            faces += rod(ring - out * 0.85, ring + out * 0.05 + up * 0.04, 0.017) + rod(ring - out * 0.85 - up * 0.42, ring - out * 0.28 + up * 0.01, 0.012)
        for k in range(6):
            bar = side * cos(k * pi / 3) + out * sin(k * pi / 3)
            faces += rod(ring + (bar * 0.44 * half + up * glass[0]) * big, ring + (bar * 0.68 * half + up * glass[1]) * big, 0.009 * big / size)
        quads(faces, own["lantern"], 1.0)
        quads(lathe([(0.42 * half, glass[0]), (0.65 * half, glass[1])]), own["horn"], (3.4, 1.6, 0.46))
        # Lumens as watts in the exposure of the noon, and no farther than the game has it.
        strong, reach = (0.85, 7.5) if kind == "arm" else (0.24, 4.5)
        flame = ring + up * (glass[0] + glass[1]) / 2 * big + (0 if kind == "arm" else out * 0.34 - up * 0.25)
        lamp = bpy.data.lights.new("lantern", "POINT")
        lamp.energy, lamp.color, lamp.shadow_soft_size, lamp.use_shadow = 3_000_000 * strong * 1.17e-4, linear((1.0, 0.78, 0.47)), 0.1, False
        lamp.use_nodes = True
        n, l = lamp.node_tree.nodes, lamp.node_tree.links
        last = n.new("ShaderNodeLightPath").outputs["Ray Length"]
        for what, by in (("DIVIDE", reach), ("POWER", 4.0), ("SUBTRACT", None), ("MAXIMUM", 0.0), ("POWER", 2.0)):
            node = n.new("ShaderNodeMath")
            node.operation = what
            if by is None:
                node.inputs[0].default_value = 1.0
                l.new(last, node.inputs[1])
            else:
                l.new(last, node.inputs[0])
                node.inputs[1].default_value = by
            last = node.outputs[0]
        shine = next(q for q in n if q.type == "EMISSION")
        l.new(last, shine.inputs["Strength"])
        made = bpy.data.objects.new("lantern", lamp)
        made.location = (flame[0], -flame[2], flame[1])
        bpy.context.scene.collection.objects.link(made)


BEHIND, FORWARD, LENGTHS, HOLES, COVERED = {}, {}, {}, {}, {}
own["flame"] = added("flame")
RED = material("missing", (4.0, 0.0, 0.0) if OPT["red"] != "no" else (0.01, 0.01, 0.01), both=True)
for street in ROWS if (STREET or ON_CUT or ON_NORTH) and not OPT["bare"] else []:
    burn(street)
    if OPT["sun"] == "lamplight" and OPT["lanterns"] != "no":
        hang(street)
    data, at = (ROOT / f"assets/places/{street.name}.bin").read_bytes(), 8
    (mx, mz, _, _, change), count = take("<f4", 5), take("<u4", 1)[0]
    for _ in range(count):
        house_id, _ = (name.decode() for name in take("S16", 2))
        edge_, stretch, cities, kind, parts, simple, covered, panes, tents, storeys = (int(v) for v in take("<u4", 10))
        middle, out = take("<f4", 2), take("<f4", 2)
        along = np.array((-out[1], out[0]))
        hides = take("<f4", covered, 4)
        if cities & (1 if grid is None else 2):
            COVERED.setdefault((house_id, edge_), []).extend(hides.tolist())
        lift = 0.0 if grid is None else float(LIFTS[house_id]) - BASE
        # The windows, which the game makes. A pane in the wall has a frame round it.
        for u, foot, wide, high, far, room in take("<f4", panes, 6):
            if room < 0:
                # No window but an open workshop.
                if cities & (1 if grid is None else 2):
                    HOLES.setdefault((house_id, edge_), []).append((u, wide / 2, foot, foot + high))
                continue
            for more, d, m, tone in ((0.0, 0.012, own["glass"], 0.7), (0.09, 0.006, own["oak"], 0.5)):
                if far > 0 and more:
                    continue
                q = [(*(middle + along * (u + x) + out * (far + d) - PLACE), foot + y + lift) for x, y in ((-wide / 2 - more, -more), (wide / 2 + more, -more), (wide / 2 + more, high + more), (-wide / 2 - more, high + more))]
                mesh(house_id, np.array([(x, y, z) for x, z, y in q], np.float32), None, np.zeros((4, 2)), np.full((4, 4), tone), np.array([(0, 2, 1), (0, 3, 2)]), m)
        take("<f4", tents, 7)
        for a, b, low, _, _ in take("<f4", storeys, 5):
            # The game has no wall behind them. Here it is black, so that one sees where it would be missed.
            BEHIND.setdefault((house_id, edge_), []).append((a, b, low))
        for part in range(parts + simple):
            name = take("S8", 1)[0].decode()
            corners, corner = take("<u4", 2)
            p = take("<f4", corners, 3).copy()
            n = take("i1", corners, 4)[:, :3] / 127
            take("i1", corners, 4)
            uv, c = take("<f4", corners, 2), take("u1", corners, 4) / 255 * 4.0
            i = take("<u4", corner // 3, 3)
            if name == "tile":
                # The roofs of the city as they are on average (`fronts.rs`).
                c = c * np.array((0.363, 0.496, 0.498, 1.0), np.float32)
            if name == "stone":
                # `gator::Look::stone` on average, or as it is for this house (RUBBLE_TIMES in `gator.rs`).
                tone = (3.35, 3.35, 3.25) if not OPT["stone"] else 3.5 * np.array(TONES[house_id.split("/")[0]])
                c, uv = c * np.array((*tone, 1.0), np.float32), uv * (1.5 if OPT["stone"] else 1.0)
            if name == "dark" and part < parts:
                # The boards between the joists are brown in the game (`brown_between_joists` in `fronts.rs`).
                size = np.ptp(p[i], axis=1)
                strips = (size[:, 1] >= 0.2) & (size[:, 1] < 0.3) & (np.hypot(size[:, 0], size[:, 2]) > 0.6) & (c[i][:, :, :3] < 0.1).all((1, 2))
                c = c.copy()
                c[np.unique(i[strips]), :3] = (0.42, 0.29, 0.18)
            if cities & (1 if grid is None else 2):
                p += np.float32((mx - PLACE[0], lift, mz - PLACE[1]))
                made = mesh(house_id, p, n, uv, c, i, own[name])
                if change:
                    LENGTHS.setdefault((street.name, int(stretch)), ([], [], change))[int(part >= parts)].append((made, p.mean(0)))


def sheet(name, xs, zs, lift, m, tile=7.0, tint=(1, 1, 1), but=None):
    """A piece of level or climbing ground, by the plan, without what lies in the square `but`."""
    X, Z = np.meshgrid(xs, zs, indexing="ij")
    p = np.stack([X - PLACE[0], ground(X, Z) - BASE + lift, Z - PLACE[1]], -1).reshape(-1, 3)
    k = np.arange(len(xs) * len(zs)).reshape(len(xs), len(zs))
    a, b, c, d = k[:-1, :-1].ravel(), k[1:, :-1].ravel(), k[1:, 1:].ravel(), k[:-1, 1:].ravel()
    if but is not None:
        x0, x1, z0, z1 = but
        own = ~((X.ravel()[a] > x0) & (X.ravel()[c] < x1) & (Z.ravel()[a] > z0) & (Z.ravel()[c] < z1))
        a, b, c, d = a[own], b[own], c[own], d[own]
    i = np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)])
    mesh(name, p, None, np.stack([X, Z], -1).reshape(-1, 2) / tile, np.ones_like(p) * tint, i, m)


def polygon(name, ring, lift, m, tile=7.0, tint=(1, 1, 1)):
    ring = np.array(ring, float)
    p = np.stack([ring[:, 0] - PLACE[0], ground(ring[:, 0], ring[:, 1]) - BASE + lift, ring[:, 1] - PLACE[1]], 1)
    i = np.array([(0, k + 1, k) for k in range(1, len(ring) - 1)])
    mesh(name, p, None, ring / tile, np.ones_like(p) * tint, i, m)


plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
line = lambda a, b, s=2.0: np.linspace(a, b, max(2, int(abs(b - a) / s) + 1))
road = next((np.array(r["points"], float) for r in plan["roads"] if STREET and r["id"] == dict(fabric_way_upper="fabric_way", cut_to_old_sluice="cut", cut_to_chain_bridge="cut").get(STREET.name, STREET.name)), None if not (STREET and STREET.walk) else np.array(STREET.walk, float))
if STREET and road is None:
    # A yard is no road in the plan. There the way goes along the walls of its houses.
    road = np.array(sorted((np.mean([q[e], q[(e + 1) % len(q)]], 0) for q, e in ((np.array(next(b["polygon"] for b in plan["buildings"] if b["id"] == name), float), e) for name, e in STREET.houses.items())), key=lambda p: -p[1]))
    road += (np.array(STREET.middle) - road.mean(0)) * (1, 0)


def on_road(s, points=None):
    """The place that is so far along a road, and which way it goes there."""
    points = road if points is None else points
    for n, (a, b) in enumerate(zip(points, points[1:])):
        long = np.linalg.norm(b - a)
        if s <= long or n == len(points) - 2:
            return a + (b - a) / long * min(s, long), (b - a) / long
        s -= long


def off_road(p):
    """How far a place is from the road."""
    near = []
    for a, b in zip(road, road[1:]):
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        near.append(np.linalg.norm(p - a - (b - a) * t))
    return min(near)


if STREET:
    low, high_ = road.min(0) - 60, road.max(0) + 60
    # Under the finer ground it would come up through the street at the foot of a wall, as great heaps.
    fine = np.load(OPT["fine"] or OPT["ground"]) if grid is not None else None
    near_by = None if grid is None else [float(e) for at, n in ((fine["x0"], fine["h"].shape[0]), (fine["z0"], fine["h"].shape[1])) for e in (at, at + fine["step"] * (n - 1))]
    sheet("soil", line(low[0], high_[0], 1.5), line(low[1], high_[1], 1.5), -0.02 if grid is None else -0.9, city["yard_ground"], but=near_by)
    if grid is not None:
        # Close by it is measured every 25 cm. What falls steeply is a wall, and the stairs lie on it.
        F, x_, z_ = fine["h"].copy(), fine["x0"] + fine["step"] * np.arange(fine["h"].shape[0]), fine["z0"] + fine["step"] * np.arange(fine["h"].shape[1])
        X, Z = np.meshgrid(x_, z_, indexing="ij")
        steep = np.zeros((len(x_) - 1, len(z_) - 1), bool)
        q = np.stack([F[:-1, :-1], F[1:, :-1], F[1:, 1:], F[:-1, 1:]])
        steep |= q.max(0) - q.min(0) > 0.28 * fine["step"] / 0.25
        for row in (ROOT / "crates/cathedral-sim/src/terrain/stairs.tsv").read_text().splitlines()[1:]:
            fx, fz, hx, hz, n, fl, fr, hl, hr, *_ = map(float, row.split("\t"))
            way = np.array((hx - fx, hz - fz)); long = np.linalg.norm(way); way /= long
            t, e = (X - fx) * way[0] + (Z - fz) * way[1], -(X - fx) * way[1] + (Z - fz) * way[0]
            under = (t > 0) & (t < long) & (e > min(fl, hl)) & (e < max(fr, hr))
            steep |= under[:-1, :-1] & under[1:, 1:]
        k = np.arange(F.size).reshape(F.shape)
        a, b, c, d = (v[~steep] for v in (k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, 1:]))
        p = np.stack([X - PLACE[0], F - BASE - 0.02, Z - PLACE[1]], -1).reshape(-1, 3)
        stone, beside = np.zeros(F.size, bool), np.zeros(F.size, bool)
        for breadth, points in (stretch for r in plan["roads"] for stretch in laid(r)):
            pts = np.array(points, float)
            for m0, m1 in zip(pts, pts[1:]):
                way = m1 - m0; tt = np.clip(((X - m0[0]) * way[0] + (Z - m0[1]) * way[1]) / (way @ way), 0, 1)
                far_ = np.hypot(X - m0[0] - way[0] * tt, Z - m0[1] - way[1] * tt).ravel() - breadth / 2
                stone |= far_ < 0
                # The stone goes on to its sides (STONE_M in scripts/gator/mask.py), but not over the ground of a yard.
                beside |= far_ < 5.5
        paved = stone[a] & stone[c]
        flags = np.zeros(F.size, bool)

        def within(ring):
            ring, inside = np.array(ring, float), np.zeros(F.size, bool)
            for m0, m1 in zip(ring, np.roll(ring, -1, 0)):
                if m0[1] != m1[1]:
                    inside ^= (((m0[1] > Z) != (m1[1] > Z)) & (X < (m1[0] - m0[0]) * (Z - m0[1]) / (m1[1] - m0[1]) + m0[0])).ravel()
            return inside

        for site in plan["sites"]:
            # The squares are laid with flags. The ground that is kept for a church is like any yard.
            if site["kind"] in ("square", "monument", "precinct"):
                flags |= within(site["polygon"])
        for row in (ROOT / "scripts/gator/plots.tsv").read_text().splitlines()[1:]:
            _, _, city_, ground_, corners = row.split("\t") if "\t" in row else ("", "", "", "stone", "")
            if city_ in ("both", "terraces") and ground_ != "stone":
                beside &= ~within([tuple(map(float, corner.split(","))) for corner in corners.split()])
        flags = flags[a] & flags[c] & ~paved
        paved |= beside[a] & beside[c] & ~flags
        for name_, take_, m_, tile_ in (("soil near", ~paved & ~flags, city["yard_ground"], 7.0), ("flags near", flags, city["paving"], 7.0), ("road near", paved, city["cobbles"], 4.0)):
            i = np.concatenate([np.stack([a, d, c], 1)[take_], np.stack([a, c, b], 1)[take_]])
            mesh(name_, p, None, np.stack([X, Z], -1).reshape(-1, 2) / tile_, np.ones_like(p), i, m_)
    for breadth, points in (stretch for r in plan["roads"] for stretch in laid(r)):
        points = np.array(points, float)
        total = np.linalg.norm(np.diff(points, axis=0), axis=1).sum()
        for s in np.arange(0, total, 2.0):
            (p, way), (q, on) = on_road(s, points), on_road(min(s + 2.05, total), points)
            if off_road(p) < 60 and not (grid is not None and x_[0] + 1 < p[0] < x_[-1] - 1 and z_[0] + 1 < p[1] < z_[-1] - 1):
                a, b = np.array((way[1], -way[0])) * breadth / 2, np.array((on[1], -on[0])) * breadth / 2
                polygon("road", [p - a, p + a, q + b, q - b], 0.024, city["cobbles"], tile=4.0)
else:
    sheet("soil", line(-290, -140), line(-260, 330), -0.03, city["yard_ground"])
    polygon("square", next(s["polygon"] for s in plan["sites"] if s["id"] == "tallage"), 0.012, city["paving"])
for z0 in np.arange(-260, 325, 5.0) if not STREET else ():
    polygon("cut", [(-218.5, z0), (-208.5, z0), (-208.5, z0 + 5), (-218.5, z0 + 5)], 0.024, city["yard_ground"], tint=(1.5, 1.45, 1.35))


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


def stable(text):
    """As stable_hash in src/city/mod.rs."""
    h = 2166136261
    for c in text.encode():
        h = ((h ^ c) * 16777619) & 0xFFFFFFFF
    return h


# The goods and the dyes of the common stalls, as in market_stalls.rs.
DYES = ((0.46, 0.20, 0.17), (0.33, 0.43, 0.42), (0.56, 0.47, 0.37))
WARES = {}
stock = ROOT / "assets/places/market.bin"
if stock.exists():
    data, at = stock.read_bytes(), 16
    for _ in range(unpack_from("<I", data, 8)[0]):
        name = take("S8", 1)[0].decode()
        count, corners = take("<u4", 2)
        p, n = take("<f4", count, 3).copy(), take("i1", count, 4)[:, :3] / 127
        take("i1", count, 4)
        WARES[name] = p, n, take("<f4", count, 2), take("u1", count, 4) / 255 * 4.0, take("<u4", corners // 3, 3)
goods = material("goods", (0.2, 0.2, 0.2), rough=0.62)


def lay(ware, about, turn):
    if ware is None:
        return
    (p, n, uv, c, i), a = ware, radians(turn)
    spin = np.array([[cos(a), 0, sin(a)], [0, 1, 0], [-sin(a), 0, cos(a)]])
    mesh("goods", p @ spin.T + (about[0] - PLACE[0], float(ground(*about)) - BASE, about[1] - PLACE[1]), n @ spin.T, uv, c, i, goods)


# What the city has here already: the balance, the stone, the stalls, the posts and the lamps.
GONE = ("tallage_fixture_01", "tallage_fixture_07")
for f in plan["fixtures"]:
    if STREET or not f["id"].startswith("tallage_") or f["id"] in GONE:
        continue
    (w, d), at_ = f["size"], f["position"]
    if f["kind"] == "stone":
        box((-1.3, 1.3), (0, 1.1), (-1.3, 1.3), city["fieldstone"], about=at_)
    elif f["kind"] == "stall":
        for x in (-2.3, 2.3):
            for z in (-1.2, 1.2):
                box((x - 0.06, x + 0.06), (0, 2.8), (z - 0.06, z + 0.06), city["timber"], f["angle_deg"], at_, tint=(2.2, 2.05, 1.85))
        box((-2.22, 2.22), (0.94, 1.02), (-1.08, 1.08), city["timber"], f["angle_deg"], at_, tint=(4.2, 3.9, 3.5))
        box((-2.48, 2.48), (2.5, 2.52), (-1.37, 1.37), city["canvas"], f["angle_deg"], at_, tint=DYES[(stable(f["id"]) >> 16) % 3])
        lay(WARES.get(OPT["ware"]), at_, f["angle_deg"])
for x in (-218.5, -208.5) if not STREET else ():
    for z in (22.4, 64.5, 82.5, 106.0):
        box((-0.21, 0.21), (0, 0.87), (-0.21, 0.21), city["limestone"], about=(x, z))
for x, z in () if STREET else ((-219.752, 68.752), (-206.847, 71.403), (-222.403, 55.847), (-206.847, 55.847)):
    box((-0.055, 0.055), (0, 3.1), (-0.055, 0.055), city["timber"], about=(x, z), tint=(0.1, 0.1, 0.1))
    box((-0.15, 0.15), (3.1, 3.46), (-0.15, 0.15), city["canvas"], about=(x, z), tint=(0.3, 0.3, 0.3))
# The posts and the hood that the city sets before the two houses, but not where the tower is.
for x, way, runs in () if STREET else ((-232.5, 1, [(48.5, 98.5)]), (-193.0, -1, [(53.5, 66.8), (80.0, 93.5)])):
    for z0, z1 in runs:
        for z in np.linspace(z0 + 0.8, z1 - 0.8, max(2, int((z1 - z0) / 2.4))):
            box((-0.09, 0.09), (0, 3.24), (-0.09, 0.09), city["timber"], about=(x + 1.35 * way, z), tint=(0.25, 0.25, 0.25))
        box((-0.8, 0.8), (3.4, 3.55), (z0 - (z0 + z1) / 2, z1 - (z0 + z1) / 2), city["terracotta"], about=(x + 0.8 * way, (z0 + z1) / 2), tint=(0.3, 0.35, 0.45))


def door(name, edge):
    """The leaf of the door that the game hangs in a wall, as a dark board."""
    ring = np.array(next(b for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"] if b["id"] == name)["polygon"], float)
    a, e = ring[edge], ring[(edge + 1) % 4]
    way = (e - a) / np.linalg.norm(e - a)
    out = np.array((way[1], -way[0]))
    out = out if out @ (a - ring.mean(0)) > 0 else -out
    low = 0.0 if grid is None else float(LIFTS[name]) - BASE
    p = np.array([(*((a + e) / 2 + way * x + out * 0.03 - PLACE), low + y) for x, y in ((-0.68, 0), (0.68, 0), (0.68, 2.64), (-0.68, 2.64))])[:, [0, 2, 1]]
    turned = np.cross(p[1] - p[0], p[2] - p[0]) @ (out[0], 0, out[1]) < 0
    mesh("door", p.astype(np.float32), None, np.array([(0, 0), (1.36, 0), (1.36, -2.6), (0, -2.6)]) / 0.9, np.full((4, 4), 0.45), np.array([(0, 2, 1), (0, 3, 2)] if turned else [(0, 1, 2), (0, 2, 3)]), own["oak"])


def pierced(u, v, s, t, holes):
    """What is left of a piece of a wall round the holes in it."""
    us, ys = sorted({u, v, *(min(max(e, u), v) for h in holes for e in h[:2])}), sorted({s, t, *(min(max(e, s), t) for h in holes for e in h[2:])})
    for a, b in zip(us, us[1:]):
        for c, d in zip(ys, ys[1:]):
            if not any(h[0] < (a + b) / 2 < h[1] and h[2] < (c + d) / 2 < h[3] for h in holes):
                yield a, b, c, d


def highest_foot(rows):
    """Where the hole in the wall begins. Each half of a broad house has storeys of its own (`fronts::open`)."""
    return max(min(y for a, _, y in rows if a == b) for b, _, _ in rows)


def wall_behind(name, edge, a, e, n, low, y0, y1, top, m, k):
    """A wall with a front: the strips that the storeys leave, and a red one where they hide it."""
    way = (e - a) / n
    # The storeys count along the wall as the house in the plan has it, which can be the other way.
    turn = 1 if ROW and FORWARD.get((name, edge), True) else -1
    rows = BEHIND[name, edge]
    left, right = min(min(turn * u, turn * v) for u, v, _ in rows) + n / 2 + 0.06, max(max(turn * u, turn * v) for u, v, _ in rows) + n / 2 - 0.06
    under = low + highest_foot(rows)
    holes = [(turn * u + n / 2 - half, turn * u + n / 2 + half, low + s, low + t) for u, half, s, t in HOLES.get((name, edge), ())]
    for whole in ((0, left, y0, y1, m), (right, n, y0, y1, m), (left, right, y0, min(y1, under), m), (left, right, max(y0, under), y1, RED)):
        if whole[1] - whole[0] < 0.005 or whole[3] - whole[2] < 0.005:
            continue
        for u, v, s, t in pierced(*whole[:4], holes):
            c, d, paint = a + way * u, a + way * v, whole[4]
            if paint is RED:
                inside = np.array((way[1], -way[0])) * float(OPT["behind"])
                inside = inside if inside @ (INWARD[name] - a) > 0 else -inside
                c, d = c + inside, d + inside
            p = np.array([(c[0], s, c[1]), (d[0], s, d[1]), (d[0], t, d[1]), (c[0], t, c[1])])
            mesh(name, p, None, np.array([(u, -s), (v, -s), (v, -t), (u, -t)]) / 7, np.ones((4, 3)) * (k if paint is m else 1.0), np.array([(0, 1, 2), (0, 2, 3)]), paint)


INWARD = {}


def house(b):
    q = np.array(b["polygon"]) - PLACE
    INWARD[b["id"]] = q.mean(0)
    if b["id"] in ("named_lanthorn", "named_tally_bridge") or OPT["gate"] and b["id"].startswith(f"gate_{OPT['gate']}") or (off_road(np.array(b["polygon"]).mean(0)) > AROUND if STREET else np.abs(q.mean(0) - (0, -175 if ON_CUT else 60 if ON_NORTH else -10)).max() > (190 if ON_CUT else 170)):
        return
    low = float(LIFTS[b["id"]]) - BASE if grid is not None and b["id"] in LIFTS else 0.0
    area = sum(q[k][0] * q[(k + 1) % len(q)][1] - q[(k + 1) % len(q)][0] * q[k][1] for k in range(len(q)))
    if area > 0:
        q = q[::-1]
    top = low + b["levels"] * 3.15 + 0.45
    kinds = {"half_timber": ("fieldstone", "plaster"), "stone_timber": ("fieldstone", "plaster"), "plaster": ("plaster", "plaster")}
    under, over = kinds.get(b["material"], (b["material"], b["material"]))
    # The wall that the front hangs on, by its first corner in the plan. The storeys count from its middle.
    corner = lambda edge: np.array(b["polygon"][edge % len(b["polygon"])]) - PLACE
    fronts_ = [(edge, highest_foot(BEHIND[b["id"], edge]), corner(edge), corner(edge + 1)) for edge in range(len(b["polygon"])) if (b["id"], edge) in BEHIND]
    # The foot of stone of `footings.rs`.
    for y0, y1, kind in ((low - 3, low + 0.65, "fieldstone"), (low + 0.65, low + 2.9, under), (low + 2.9, top, over)):
        if y1 <= y0:
            continue
        k = np.full(3, 3.5) if kind == "fieldstone" else city_wash(b["id"]) / PLASTER if STREET and kind == "plaster" else np.ones(3)
        p, uv = [], []
        for a, e in zip(q, np.roll(q, -1, 0)):
            n = np.linalg.norm(e - a)
            found = next((f for f in fronts_ if (np.allclose(a, f[2]) and np.allclose(e, f[3]) or np.allclose(e, f[2]) and np.allclose(a, f[3])) and (y1 > low + f[1] or (b["id"], f[0]) in HOLES)), None)
            if found:
                # What is left of it in the game, and red where one must not see in.
                FORWARD[b["id"], found[0]] = bool(np.allclose(a, found[2]))
                wall_behind(b["id"], found[0], a, e, n, low, y0, y1, top, city.get(kind, city["plaster"]), k)
                continue
            p += [(a[0], y0, a[1]), (e[0], y0, e[1]), (e[0], y1, e[1]), (a[0], y1, a[1])]
            uv += [(0, -y0), (n, -y0), (n, -y1), (0, -y1)]
        r = np.arange(len(p) // 4) * 4
        i = np.concatenate([np.stack([r, r + 1, r + 2], 1), np.stack([r, r + 2, r + 3], 1)])
        mesh(b["id"], np.array(p), None, np.array(uv) / 7, np.ones((len(p), 3)) * k, i, city.get(kind, city["plaster"]))
    if (ON_CUT or ON_NORTH or STREET) and len(b["polygon"]) == 4:
        ring = np.array(b["polygon"], float)
        for e in range(4):
            a, z = ring[e], ring[(e + 1) % 4]
            below = any(name.split("/")[0] == b["id"] and edge == e for row in ROWS for name, edge in row.houses.items() if name not in row.own) and not OPT["bare"]
            if below and (b["id"], e) not in BEHIND and b["levels"] > 1:
                continue
            way = (z - a) / np.linalg.norm(z - a)
            out = np.array((way[1], -way[0]))
            out = out if out @ (a - ring.mean(0)) > 0 else -out
            if not below and b["material"] in ("half_timber", "stone_timber"):
                # About the timbers that the city lays on such a wall.
                long, foot = float(np.linalg.norm(z - a)), low + (2.95 if b["material"] == "stone_timber" else 2.95)
                n_ = max(2, round(long / 2.1))
                pieces = [(long * i / n_, long * i / n_, foot, top, 0.10) for i in range(n_ + 1)] + [(0, long, low + 3.15 * i, low + 3.15 * i, 0.11) for i in range(1, b["levels"] + 1)]
                pieces += [(s_, s_ + w_ * 1.5, low + 3.15 * i + 0.1, low + 3.15 * (i + 1) - 0.2, 0.09) for i in range(1, b["levels"]) for s_, w_ in ((0.1, 1), (long - 0.1, -1))]
                for u0, u1, y0, y1, half_ in pieces:
                    p0, p1 = np.array((u0, y0)), np.array((u1, y1))
                    side_ = np.array((-(p1 - p0)[1], (p1 - p0)[0])) / np.linalg.norm(p1 - p0) * half_
                    p = np.array([(*(a + way * u + out * 0.05 - PLACE), v) for u, v in (p0 - side_, p1 - side_, p1 + side_, p0 + side_)])[:, [0, 2, 1]]
                    mesh(b["id"], p.astype(np.float32), None, np.zeros((4, 2)), np.full((4, 3), 0.35), np.array([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)]), own["oak"])
            for along, y, wide, high in city_windows(b, e):
                if below:
                    # Under a front the wall has the windows that nothing hides.
                    u = (along - np.linalg.norm(z - a) / 2) * (1 if (way @ np.array((-out[1], out[0]))) > 0 else -1)
                    if y > 3 or any(u + wide / 2 > lo and u - wide / 2 < hi and y + high / 2 > f and y - high / 2 < t for lo, hi, f, t in COVERED.get((b["id"], e), ())):
                        continue
                for more, depth, m, tone in ((0.0, 0.012, own["glass"], 0.7), (0.09, 0.006, own["oak"], 0.35)):
                    p = [(*(a + way * (along + x) + out * depth - PLACE), low + y + t) for x, t in ((-wide / 2 - more, -high / 2 - more), (wide / 2 + more, -high / 2 - more), (wide / 2 + more, high / 2 + more), (-wide / 2 - more, high / 2 + more))]
                    p = np.array([(x, t, v) for x, v, t in p], np.float32)
                    turned = np.cross(p[1] - p[0], p[2] - p[0]) @ (out[0], 0, out[1]) < 0
                    mesh(b["id"], p, None, np.zeros((4, 2)), np.full((4, 4), tone), np.array([(0, 2, 1), (0, 3, 2)] if turned else [(0, 1, 2), (0, 2, 3)]), m)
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
             np.ones((6, 3)) * (city_wash(b["id"]) / PLASTER if STREET else 1.0), np.array([(0, 1, 2), (3, 4, 5)]), city[over] if over in ("plaster",) else city["plaster"])


def church(folder):
    """The cathedral, from the meshes that `rust-modell` of its builder made of its source: `--church FOLDER`."""
    folder = Path(folder)
    look = dict(
        stone=material("church", linear((0.86, 0.82, 0.75)), folder / "kalksten.png"), glass=material("panes", (1, 1, 1), folder / "glas.png", rough=0.3),
        rose=material("rose", (1, 1, 1), folder / "rose_window.png", rough=0.3), lead=material("lead", (0.12, 0.13, 0.145), rough=0.55), wood=material("scaffold", (0.5, 0.45, 0.4)),
    )
    for name, m in dict(stone="stone", fine="stone", thin="stone", glass="glass", rose="rose", lead="lead", wood="wood").items():
        d = np.load(folder / f"{name}.npz")
        at = np.array((-PLACE[0], float(LIFTS["named_lanthorn"]) - BASE if grid is not None else -BASE, -PLACE[1]))
        mesh("church " + name, d["pos"] + at, d["nrm"], d["uv"], d["col"], d["idx"], look[m])


if OPT["church"]:
    church(OPT["church"])


def hang_banners():
    """What hangs along the great stair on Bellday (`banners.py`): `--bellday yes`."""
    import banners

    looks, meshes = {"pole": city["timber"]}, banners.build()
    for x, z, turn, name in banners.places():
        f = banners.frame(x - PLACE[0], banners.step(x, z)[1] - BASE, z - PLACE[1])
        a = radians(turn)
        turned = np.array(((cos(a), 0, -sin(a)), (0, 1, 0), (sin(a), 0, cos(a))))
        for what, up in (("pole", (0, 0, 0)), (name, (0, banners.BAR, banners.BEFORE))):
            m = meshes[what]
            mesh("banner " + what, (m["p"] + np.array(up)) @ turned + f.o, m["n"] @ turned, m["uv"], m["c"], m["i"], looks.get(what, city["canvas"]))


if OPT["bellday"]:
    hang_banners()


def terrace(points):
    """A wall of the terraces with its rail, where the city that climbs has one."""
    points = np.array(points, float)
    for (p, way), (q, _) in zip(*(lambda all_: (all_, all_[1:]))([on_road(s, points) for s in np.arange(0, np.linalg.norm(np.diff(points, axis=0), axis=1).sum() + 1.9, 2.0)])):
        long = np.linalg.norm(q - p)
        if long < 0.1 or not (abs(p[0] - PLACE[0]) < AROUND - 10 and abs(p[1] - PLACE[1]) < AROUND + 5 if STREET else -245 < p[0] < -190 and 95 < p[1] < 215):
            continue
        way = (q - p) / long
        middle, out = (p + q) / 2, np.array((-way[1], way[0]))
        low, high = sorted(float(ground(*(middle + out * e))) for e in (-1.0, 1.0))
        turn, base = degrees(atan2(-way[1], way[0])), float(ground(*middle))
        box((-long / 2, long / 2), (low - base - 0.3, high - base + 0.12), (-0.25, 0.25), terrace_stone, turn, middle, tint=(3, 3, 3), tile=STONE_M)
        # The oak of the rail is grey in the game (`gator.rs`).
        for y in (0.45, 1.0):
            box((-long / 2, long / 2), (high - base + y, high - base + y + 0.09), (-0.05, 0.05), city["timber"], turn, middle, tint=(1.2, 2.0, 3.5))
        for u in (-long / 2, -long / 6, long / 6):
            box((u - 0.05, u + 0.05), (high - base, high - base + 1.05), (-0.05, 0.05), city["timber"], turn, middle, tint=(1.2, 2.0, 3.5))


for b in plan["buildings"]:
    house(b)
for row in (ROOT / "crates/cathedral-sim/src/terrain/walls.tsv").read_text().splitlines()[1:] if (ON_NORTH or STREET) and grid is not None else ():
    terrace([tuple(map(float, p.split(","))) for p in row.split("\t")])
# The buttresses of those walls.
for row in (ROOT / "scripts/terrain/buttresses.tsv").read_text().splitlines()[1:] if STREET and grid is not None else ():
    q = np.array(list(map(float, row.split("\t")))).reshape(4, 2)
    if off_road(q.mean(0)) < AROUND:
        n_ = (q[1] - q[0]) / max(np.linalg.norm(q[1] - q[0]), 1e-6)
        ends = [q.mean(0) + e * np.linalg.norm(d) * d / np.linalg.norm(d) for d in (q[1] - q[0], q[2] - q[1]) for e in (-0.9, 0.9)]
        hi, lo = (f(float(ground(*e)) for e in ends) for f in (max, min))
        size = np.linalg.norm(q[1] - q[0]) / 2, np.linalg.norm(q[2] - q[1]) / 2
        base = float(ground(*q.mean(0)))
        box((-size[0], size[0]), (lo - base - 0.3, hi - base - 0.30), (-size[1], size[1]), terrace_stone, degrees(atan2(-n_[1], n_[0])), q.mean(0), tint=(3, 3, 3), tile=STONE_M)


def stairs(row):
    """A great stair of the terraces, step by step, with a low wall on both sides."""
    fx, fz, hx, hz, n, fl, fr, hl, hr, *ys = map(float, row.split("\t"))
    foot, head = np.array((fx, fz)), np.array((hx, hz))
    if abs(foot - PLACE).max() > 70:
        return
    way = (head - foot) / np.linalg.norm(head - foot)
    side = np.array((-way[1], way[0]))
    p, uv, idx = [], [], []
    n = int(n)
    at_ = lambda t, e: foot + (head - foot) * t + side * ((fl + (hl - fl) * t) if e < 0 else (fr + (hr - fr) * t))
    y = lambda t: float(np.mean(ys[:2])) * (1 - t) + float(np.mean(ys[2:])) * t
    for i in range(n):
        a, b, y0, y1 = i / n, (i + 1) / n, y(i / n) - BASE, y((i + 1) / n) - BASE
        for quad in ([(a, -1, y0), (a, 1, y0), (a, 1, y1), (a, -1, y1)], [(a, -1, y1), (a, 1, y1), (b, 1, y1), (b, -1, y1)]):
            k = len(p)
            for t, e, h in quad:
                q = at_(t, e)
                p.append((q[0] - PLACE[0], h + 0.01, q[1] - PLACE[1]))
                uv.append((e * 2 / 4, (t * n * 0.45 + h) / 4))
            idx += [(k, k + 1, k + 2), (k, k + 2, k + 3)]
    if not p:
        # A slope that has no steps.
        return
    mesh("stairs", np.array(p), None, np.array(uv), np.full((len(p), 3), 1.0), np.array(idx), city["limestone"])


for row in (ROOT / "crates/cathedral-sim/src/terrain/stairs.tsv").read_text().splitlines()[1:] if STREET and grid is not None else ():
    stairs(row)
for row in ROWS if STREET or ON_NORTH else ():
    for name, edge in row.houses.items():
        if row.ground[name]["door"]:
            door(name.split("/")[0], edge)


def covered_way(ends):
    """The floor and the roof of a gallery that the city has over the street, by its place on the walls of two houses."""
    ring = []
    for name, (a, b, low, high) in ends:
        plan_ = next(b_ for b_ in plan["buildings"] if b_["id"] == name)
        p, e = np.array(plan_["polygon"], float), STREET.houses[name]
        c, d = p[e], p[(e + 1) % len(p)]
        way = (d - c) / np.linalg.norm(d - c)
        lift = float(LIFTS[name]) - BASE if grid is not None else 0.0
        ring.append([((*((c + d) / 2 + way * u - PLACE),), y + lift) for u, y in ((a, low), (b, low), (b, high), (a, high))])
    # Along the other wall one goes the other way.
    p, q = ring[0], [ring[1][k] for k in (1, 0, 3, 2)]
    corners = np.array([(x, y, z) for (x, z), y in p + q], np.float32)
    # Its walls are in the pack (`ways.py`).
    for face, m in (((0, 1, 5, 4), own["oak"]), ((3, 7, 6, 2), city["terracotta"])):
        mesh("covered way", corners[list(face)], None, np.array([(0, 0), (1, 0), (1, 0.4), (0, 0.4)]), np.full((4, 4), 0.8), np.array([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)]), m)


if STREET:
    ways = [(name, q) for name, rows in STREET.kept.items() for q in rows if q[1] - q[0] > 2 and q[2] > 3.5]
    if len(ways) == 2:
        covered_way(ways)

if OPT["gate"]:
    exec((ROOT / "scripts/gates/scene.py").read_text())

if OPT["citywall"]:
    # The wall of the city, with `--citywall scripts/wall`, which builds it: the pieces near the road, as the ground goes.
    sys.path[:0] = [OPT["citywall"]]
    import wall_build
    import wall_plan

    for piece in wall_plan.pieces():
        if off_road(np.array(piece.middle)) < 75:
            a_, d_, _, _ = wall_plan.side(piece.edge)
            for name, a in wall_build.made(wall_build.near(piece)).items():
                p = a["p"].copy()
                u_ = (p[:, [0, 2]] - a_) @ d_
                foot_ = a_ + d_ * u_[:, None]
                p[:, 1] += ground(foot_[:, 0], foot_[:, 1]) - BASE
                p[:, [0, 2]] -= np.float32(PLACE)
                mesh(piece.name, p, a["n"], a["uv"], a["c"], a["i"], own[name])
    for tower_ in wall_plan.towers():
        if off_road(np.array(tower_.middle)) < 90:
            for name, a in wall_build.made(wall_build.tower(tower_)).items():
                p = a["p"].copy()
                p[:, 1] += float(ground(*tower_.middle)) - BASE
                p[:, [0, 2]] -= np.float32(PLACE)
                mesh(tower_.name, p, a["n"], a["uv"], a["c"], a["i"], own.get(name) or own["tile"])
    # What the game itself lays on it (`build_fortifications` in src/city/mod.rs): the walk, 4.7 m wide, and the roofs of the towers.
    slate_ = material("slate", linear((0.72, 0.75, 0.78)), T / "ombreval_slate.png", both=True)
    for piece in wall_plan.pieces():
        if off_road(np.array(piece.middle)) >= 75:
            continue
        a_, d_, _, n_ = wall_plan.side(piece.edge)
        for i_ in range(piece.count):
            ends = [a_ + d_ * (piece.u0 + piece.bay * (i_ + e)) for e in (0, 1)]
            high = [float(ground(*e)) - BASE for e in ends]
            inner, outer = ([e + n_ * w for e in ends] for w in (2.35, -2.35))
            for p, q in (inner, outer):
                c = np.array([(e[0] - PLACE[0], h + y, e[1] - PLACE[1]) for e, h, y in ((p, high[0], 14.0), (q, high[1], 14.0), (q, high[1], 14.24), (p, high[0], 14.24))])
                mesh("walk", c, None, np.array([(0, 0), (piece.bay, 0), (piece.bay, 0.24), (0, 0.24)]) / 4, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), city["paving"])
            ring = [*zip(inner, high), *zip(outer[::-1], high[::-1])]
            for y in (14.0, 14.24):
                c = np.array([(e[0] - PLACE[0], h + y, e[1] - PLACE[1]) for e, h in ring])
                mesh("walk", c, None, np.array([e for e, _ in ring]) / 4, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), city["paving"])
    for tower_ in wall_plan.towers():
        if off_road(np.array(tower_.middle)) < 90:
            y = float(ground(*tower_.middle)) - BASE + tower_.high
            eaves = [(*(tower_.middle + np.array(c) * 6.65 * 2**0.5), y - 0.05) for c in ((0, -1), (1, 0), (0, 1), (-1, 0))]
            for p, q in zip(eaves, eaves[1:] + eaves[:1]):
                c = np.array([(e[0] - PLACE[0], e[2], e[1] - PLACE[1]) for e in (p, q, (*tower_.middle, y + 5.15))])
                mesh("tower roof", c, None, np.array([(0, 0), (13.3, 0), (6.65, -8.4)]) / 7, np.ones((3, 3)), np.array([(0, 1, 2)]), slate_)

# People, for the scale of it.
folk, FOLK = material("folk", (0.10, 0.075, 0.055)), []
walkers = [on_road(s)[0] + np.array((on_road(s)[1][1], -on_road(s)[1][0])) * e for s, e in zip(range(12, 300, 17), (1.6, -1.9, 0.4, 2.3, -0.8, -2.4, 1.1) * 3)] if STREET else ()
for x, z in walkers if STREET else ((-213.4, 73.6), (-216.2, 69.5), (-211.0, 60.0), (-209.8, 68.0), (-215.6, 88.0), (-194.5, 78.5), (-193.7, 75.9), (-196.5, 66.0), (-214.6, 63.6),
             *(((-216.0, -140.0), (-211.5, -120.0), (-214.0, -96.0), (-205.0, -112.0), (-203.8, -84.0), (-214.5, -60.0), (-222.0, -128.0)) if ON_CUT else ()),
             *(((-211.0, 152.0), (-215.5, 140.0), (-205.0, 128.0), (-222.8, 156.0), (-223.4, 131.0), (-209.0, 112.0), (-204.2, 163.0)) if ON_NORTH else ()),
             (-226.0, 71.0), (-227.4, 74.5), (-231.1, 59.6), (-231.1, 61.6), (-205.0, 47.0), (-217.6, 52.5), (-212.0, 101.0), (-216.4, 110.0)):
    y = float(ground(x, z)) - BASE
    for r, h, up in ((0.21, 1.38, 0.69), (0.115, 0.25, 1.52)):
        bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=h, location=place((x - PLACE[0], y + up, z - PLACE[1])), vertices=12)
        bpy.context.object.data.materials.append(folk)
        FOLK.append(bpy.context.object)


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


hour = float(OPT["hour"]) if OPT["hour"] else dict(morning=8.0, noon=12.0, evening=17.6, grey=13.5, lamplight=19.5)[OPT["sun"]]
# The lanterns of tally.rs, by eye: only the clerks' burns by day.
for at, power in () if STREET else (((-6.7, 1.85, -38.6), 30), *((((12.0, 2.55, 0.1), 60), ((-16.45, 3.85, -5.3), 45)) if OPT["sun"] == "evening" else ())):
    flame = bpy.data.lights.new("flame", "POINT")
    flame.energy, flame.color, flame.shadow_soft_size = power, (1.0, 0.45, 0.13), 0.1
    held = bpy.data.objects.new("flame", flame)
    held.location = place(at)
    scene.collection.objects.link(held)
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
back.inputs[0].default_value = (*(0.62 * v for v in dict(grey=(0.9, 0.95, 1.0), lamplight=(0.20, 0.31, 0.32)).get(OPT["sun"], (0.52, 0.72, 0.88))), 1)
world.cycles_visibility.diffuse = False
scene.render.engine = "CYCLES"
scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", 14, True
scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces, scene.cycles.transparent_max_bounces = 4, 0, 1, 48
scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
for name in NAMES:
    if "=" in name:
        # `wall=-90.2,161.5,8,6,60`: a name, the place in the plan, yaw and pitch, and the angle.
        name, numbers = name.split("=")
        x, z, yaw, pitch, angle, *high = map(float, numbers.split(","))
    elif STREET:
        kind, s = name.split("-")
        (x, z), way = on_road(float(s))
        way = -way if kind == "back" else way
        yaw, pitch, angle, high = degrees(atan2(-way[0], -way[1])), 32.0 if kind == "up" else 6.0, 60, ()
        print("view", name, round(float(x), 1), round(float(z), 1), round(yaw, 1), pitch)
    else:
        (x, z), (yaw, pitch), angle, *high = VIEWS[name]
    y = high[0] if high else float(ground(x, z)) - BASE + 1.55
    # Nobody stands right before the camera.
    for o_ in FOLK:
        o_.hide_render = (o_.location.xy - Vector((x - PLACE[0], PLACE[1] - z))).length < 5
    # Each stretch of a street is drawn near or far, as the game does it.
    for near, away, change in LENGTHS.values():
        middle = np.mean([p for _, p in near], 0)
        off = float(np.linalg.norm(middle - (x - PLACE[0], y, z - PLACE[1])))
        simple = OPT["far"] == "yes" or bool(off > change) and OPT["far"] != "no"
        for o_, _ in near:
            o_.hide_render = simple
        for o_, _ in away:
            o_.hide_render = not simple
    a, b = radians(yaw), radians(pitch)
    gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location, o.rotation_euler = place((x - PLACE[0], y, z - PLACE[1])), place(gaze).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
    scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name in ("lore", "tallage") else (int(OPT["wide"]), int(OPT["wide"]) * 9 // 16)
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
