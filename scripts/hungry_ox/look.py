"""Draw the Hungry Ox from within, in either city, about as the game would light it.

    blender --background --threads 2 --python scripts/hungry_ox/look.py -- OUT picture door [--city terraces]
        [--sun dusk|noon] [--tex DIRECTORY] [--ground FILE.npz] [--half] [--light FILE.npz] [--samples 16]

It has the materials, the tone curve and the plan of `scripts/wickmarket/look.py`. The room itself comes straight
from form.py, and the light in it from bake.py. The dusk was measured in a picture from the game at 20:12.
"""
import json
import sys
from math import cos, pi, radians, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.dont_write_bytecode = True
SOURCE = (HERE.parent / "wickmarket/look.py").read_text()
ARGS = sys.argv[sys.argv.index("--") + 1:]
MORE = dict(light="", samples="16", warm="1.0")
for word in list(MORE):
    if "--" + word in ARGS:
        k = ARGS.index("--" + word)
        MORE[word] = ARGS[k + 1]
        del ARGS[k:k + 2]
sys.argv = ["look", "--", *ARGS]


def part(first, last):
    a = SOURCE.index(first)
    return SOURCE[a:SOURCE.index(last, a)]


exec(part("import json", "PLACE = (-17.5"))
sys.path.insert(0, str(HERE))
import form  # noqa: E402
from room import BAYS, CUT, HOUSE, INTO, PASSAGE, V1, WALL, across  # noqa: E402
from tools import CORNER, vec  # noqa: E402

PLACE = CORNER
# Eye in the house (along the front, into it), its height, where it looks, and the angle from top to bottom.
VIEWS = {
    "picture": ((15.25, 2.4), 1.60, (17.67, 6.77, 1.26), 46),
    "played": ((15.25, 2.4), 1.55, (16.95, 7.2, 1.35), 70),
    "passage": ((10.0, 1.2), 1.55, (13.4, 9.6, 1.35), 70),
    "way": ((9.8, -14.4), 1.55, (10.1, 2.0, 1.3), 70),
    "end": ((9.9, -4.6), 1.55, (10.05, 2.0, 1.2), 70),
    "front": ((11.6, -18.9), 1.55, (9.9, -13.0, 1.4), 70),
    "fire": ((13.0, 9.6), 1.55, (17.2, 2.6, 1.4), 70),
    "hatch": ((13.5, 7.35), 1.55, (12.75, 1.6, 1.35), 70),
    "west": ((13.2, 4.6), 1.55, (8.9, 5.2, 1.35), 74),
    "west south": ((12.2, 7.0), 1.55, (8.9, 9.2, 1.3), 74),
    "kitchen": ((15.2, 6.2), 1.55, (15.4, 1.6, 1.3), 74),
    "board": ((12.6, 3.6), 1.55, (12.5, 1.6, 1.25), 60),
    "store": ((9.6, -13.2), 1.55, (10.9, -15.0, 1.1), 74),
    "brew": ((10.4, -12.6), 1.55, (9.06, -10.6, 1.1), 74),
    "games": ((10.3, -7.6), 1.55, (9.06, -5.9, 1.1), 74),
    "hearth": ((15.6, 7.9), 1.5, (16.6, 10.2, 0.75), 70),
    "bay": ((12.3, 12.9), 1.55, (13.56, 10.18, 1.47), 70),
    "table": ((15.25, 3.3), 1.4, (15.5, 4.38, 0.80), 45),
    "crowd": ((15.0, 7.6), 1.55, (13.4, 11.6, 1.45), 60),
    "out": ((16.2, 4.9), 1.55, (20.6, 5.7, 1.5), 70),
    "lane": ((22.6, 12.6), 1.55, (15.0, 12.0, 1.5), 70),
    "cut": ((25.5, 2.4), 1.55, (20.0, 5.9, 1.5), 70),
}
RISE = form.DROP[OPT["city"]]
exec(part("for old in list(bpy", "T = ROOT / "))
# On a wall, and the sky itself.
if OPT["sun"] == "dusk":
    SKY = (0.25, 0.34, 0.52)
T = ROOT / "assets/textures"
RAW = Path(OPT["tex"] or OUT.parent / "tex")
raw = lambda name: RAW / f"{name}.png"
city = {k: material(k, linear(c), T / f"ombreval_{k}.png", both=True) for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), fieldstone=(0.72, 0.69, 0.65),
    paving=(0.78, 0.75, 0.69), cobbles=(0.72, 0.70, 0.66), limestone=(0.90, 0.87, 0.80)).items()}
# What hangs and lies outside has the light of the sky, and the lamps come to it.
out = dict(
    oak=material("out oak", (2.10, 1.96, 1.80), raw("coswald_oak"), raw("coswald_oak_relief"), rough=0.75), iron=material("out iron", (0.016, 0.0125, 0.010), rough=0.6),
    apron=material("apron", (0.80, 0.80, 0.82), raw("coswald_stone"), raw("coswald_stone_relief"), rough=0.5), lit=material("lit", (1.0, 0.56, 0.20), glow=3.0),
)
# Within, the light of every corner is in its colour, and nothing else comes to it.
SKY = (1.0, 1.0, 1.0)
own = {name: material("in " + name, (1.0, 1.0, 1.0), raw(f"{picture}") if picture else None, both=name == "plain") for name, picture in dict(oak="coswald_oak", stone="coswald_stone", plaster="wickmarket_plaster", plain=None, glow=None).items()}
grid = np.load(OPT["ground"]) if OPT["city"] == "terraces" else None
LIFTS = dict(row.split("\t")[:2] for row in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:])
exec(part("def ground(x, z):", "BASE = "))
BASE = float(LIFTS["named_hungry_ox"]) + RISE if grid is not None else 0.0

# The room, as bake.py wrote it.
DAY = np.array((0.25, 0.34, 0.52) if OPT["sun"] == "dusk" else (1.8, 1.7, 1.5))
_, without, inside, outside_ = form.build(OPT["city"])
lights = inside.lights + outside_.lights
pack = np.load(MORE["light"])
for name in ("oak", "stone", "plaster", "plain", "glow"):
    a = {k: pack[f"{name}_{k}"] for k in ("p", "n", "uv", "c", "d", "i")}
    c = a["c"] * float(MORE["warm"]) + a["d"] * DAY
    mesh(name, a["p"], a["n"], a["uv"], c, a["i"], own[name])


def added(name):
    """What is laid on top of the picture: it only makes it lighter."""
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


for name in ("flame", "blaze"):
    a = {k: pack[f"{name}_{k}"] for k in ("p", "n", "uv", "c", "i")}
    mesh(name, a["p"], a["n"], a["uv"], a["c"], a["i"], added(name))
for name, a in without.items():
    mesh("out " + name, a["p"], a["n"], a["uv"], a["c"], a["i"], out[name])

exec(part("def sheet(", "plan = json"))
plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
exec(part("def box(", "# What the city has in the square"))
line = lambda a, b, s: np.linspace(a, b, max(2, int(abs(b - a) / s) + 1))
if grid is not None:
    # The street comes to the walls of the house and no farther. Within them it falls away.
    xs, zs = line(-262, -181, 0.4), line(-372, -304, 0.4)
    gx, gz = np.meshgrid(xs, zs, indexing="ij")
    q = np.stack([gx - PLACE[0], np.zeros_like(gx), gz - PLACE[1]], -1) - HOUSE.o
    u, v = q @ HOUSE.x, q @ HOUSE.z + INTO
    deep = np.minimum(np.minimum(u, 20 - u), np.minimum(v, 28 - v))
    p = np.stack([gx - PLACE[0], ground(gx, gz) - BASE - 2.5 * (deep > 0.02), gz - PLACE[1]], -1).reshape(-1, 3)
    i = [t for a in range(len(xs) - 1) for b in range(len(zs) - 1) for k in [a * len(zs) + b] for t in ((k, k + 1, k + len(zs)), (k + len(zs), k + 1, k + len(zs) + 1))]
    mesh("street", p, None, np.stack([gx, gz], -1).reshape(-1, 2) / 3, np.tile(np.array((0.62, 0.60, 0.58)), (len(p), 1)), np.array(i), city["cobbles"])
else:
    sheet("street", line(-300, -150, 2), line(-420, -260, 2), -0.03, city["cobbles"], tint=(0.62, 0.60, 0.58))
source = part("def house(b):", "for b in plan").replace('"named_lanthorn"', '"named_hungry_ox"').replace("(0, -40)", "(0, 0)").replace("> 190", "> 110")
exec(source)
for b in plan["buildings"]:
    house(b)
# The Cut: ten metres of beaten earth between two kerbs, with flags to either side of it. In the city that climbs it lies
# over the yard of the inn, behind a wall with a rail on it. As src/city/mod.rs and terrain/walls.tsv have them.
def strip(x0, x1, y, kind, tint, z0=-372, z1=-262, foot=None):
    xs, zs = line(x0, x1, 1.0), line(z0, z1, 1.0)
    gx, gz = np.meshgrid(xs, zs, indexing="ij")
    # From `foot` the bank comes up over 2.66 m.
    up = y if foot is None else y * np.clip((gx - foot) / 2.66, 0, 1) + 0.01
    p = np.stack([gx - PLACE[0], ground(gx, gz) - BASE + up, gz - PLACE[1]], -1).reshape(-1, 3)
    i = [q for a in range(len(xs) - 1) for b in range(len(zs) - 1) for k in [a * len(zs) + b] for q in ((k, k + 1, k + len(zs)), (k + len(zs), k + 1, k + len(zs) + 1))]
    mesh("street", p, None, np.stack([gx, gz], -1).reshape(-1, 2) / 4, np.tile(np.array(tint, float), (len(p), 1)), np.array(i), city[kind])


strip(-218.5, -208.5, 0.16, "cobbles", (1.9, 1.35, 0.85))
strip(-208.5, -201.8, 0.28, "paving", (0.8, 0.72, 0.62))
if grid is None:
    strip(-225.2, -218.5, 0.28, "paving", (0.8, 0.72, 0.62))
    for x in (-225.2, -218.5):
        z0, z1 = -372 - PLACE[1], -262 - PLACE[1]
        mesh("kerb", np.array([(x - PLACE[0], -0.05, z0), (x - PLACE[0], -0.05, z1), (x - PLACE[0], 0.28, z1), (x - PLACE[0], 0.28, z0)]), None, np.array([(0, 0), (30, 0), (30, 0.1), (0, 0.1)], float), np.full((4, 3), 1.0), np.array([(0, 1, 2), (0, 2, 3)]), city["limestone"])
else:
    strip(-225.2, -220.4, 0.25, "paving", (0.8, 0.72, 0.62), foot=-225.2)
    a, b = np.array([-221.56, -302.06]), np.array([-219.0, -336.0])
    n = 34
    at = [a + (b - a) * j / n for j in range(n + 1)]
    for j in range(n):
        p, q = at[j], at[j + 1]
        rail = min(p[1], q[1]) > -329.2
        P = []
        for c in (p, q):
            low, high = float(ground(c[0] - 0.6, c[1])) - BASE, float(ground(c[0] + 0.8, c[1])) - BASE
            top = high + (0.30 if rail else 0.12)
            P.append((c, low - 0.3, top))
        for side in (-0.25, 0.25):
            w = np.array([(P[0][0][0] + side - PLACE[0], P[0][1], P[0][0][1] - PLACE[1]), (P[1][0][0] + side - PLACE[0], P[1][1], P[1][0][1] - PLACE[1]), (P[1][0][0] + side - PLACE[0], P[1][2], P[1][0][1] - PLACE[1]), (P[0][0][0] + side - PLACE[0], P[0][2], P[0][0][1] - PLACE[1])])
            mesh("wall", w, None, np.array([(j, 0), (j + 1, 0), (j + 1, P[1][2] - P[1][1]), (j, P[0][2] - P[0][1])], float) / 5, np.full((4, 3), 2.2), np.array([(0, 1, 2), (0, 2, 3)]), city["fieldstone"])
        w = np.array([(c[0] + s - PLACE[0], t, c[1] - PLACE[1]) for (c, _, t), s in ((P[0], -0.25), (P[1], -0.25), (P[1], 0.25), (P[0], 0.25))])
        mesh("wall", w, None, np.array([(0, 0), (1, 0), (1, 0.5), (0, 0.5)], float) / 5, np.full((4, 3), 2.2), np.array([(0, 1, 2), (0, 2, 3)]), city["fieldstone"])
        if rail:
            for t in np.arange(0.05, 1.0, 0.17):
                c = p + (q - p) * t
                y = P[0][2] + (P[1][2] - P[0][2]) * t
                for s in ((0.03, 0), (0, 0.03)):
                    w = np.array([(c[0] - s[0] - PLACE[0], y, c[1] - s[1] - PLACE[1]), (c[0] + s[0] - PLACE[0], y, c[1] + s[1] - PLACE[1]), (c[0] + s[0] - PLACE[0], y + 0.95, c[1] + s[1] - PLACE[1]), (c[0] - s[0] - PLACE[0], y + 0.95, c[1] - s[1] - PLACE[1])])
                    mesh("rail", w, None, np.array([(0, 0), (0.1, 0), (0.1, 1), (0, 1)], float), np.full((4, 3), 0.8), np.array([(0, 1, 2), (0, 2, 3)]), city["timber"])
            w = np.array([(P[0][0][0] - PLACE[0], P[0][2] + 0.92, P[0][0][1] - PLACE[1]), (P[1][0][0] - PLACE[0], P[1][2] + 0.92, P[1][0][1] - PLACE[1]), (P[1][0][0] - PLACE[0], P[1][2] + 1.02, P[1][0][1] - PLACE[1]), (P[0][0][0] - PLACE[0], P[0][2] + 1.02, P[0][0][1] - PLACE[1])])
            mesh("rail", w, None, np.array([(0, 0), (1, 0), (1, 0.1), (0, 0.1)], float), np.full((4, 3), 0.8), np.array([(0, 1, 2), (0, 2, 3)]), city["timber"])

# The outside of the house, with the holes to the lane and to the Cut.
END = V1 + WALL


def outside(at, long, holes, y0, y1, kind):
    cuts = sorted({0.0, long, *(e for h in holes for e in h[:2])})
    for a, b in zip(cuts, cuts[1:]):
        low = max([h[3] for h in holes if h[0] <= a and b <= h[1]], default=y0)
        if low < y1:
            k = 3.5 if kind == "fieldstone" else 1.0
            mesh("outside", np.array([at(a, low), at(b, low), at(b, y1), at(a, y1)]), None, np.array([(a, -low), (b, -low), (b, -y1), (a, -y1)]) / 7, np.full((4, 3), k), np.array([(0, 1, 2), (0, 2, 3)]), city[kind])


o = HOUSE
for y0, y1, kind in ((-1.3, 3.0, "fieldstone"), (3.0, 10.0, "plaster")):
    outside(lambda x, y: o.at(20, y, x - INTO), INTO + END, [(CUT[0] + INTO, CUT[1] + INTO, 0, CUT[3] + 0.05)] if y0 < 0 else [], y0, y1, kind)
    outside(lambda x, y: o.at(x, y, END), 20.0, list(BAYS) if y0 < 0 else [], y0, y1, kind)
    outside(lambda x, y: o.at(x, y, -INTO), 20.0, [(*PASSAGE[:2], 0, 2.32 - RISE)] if y0 < 0 else [], y0, y1, kind)

# Those who stand in the lane from the forenoon until two at night, where the game has them: along the wall from its
# corner at the Cut, and out from it. They are dolls here, for the scale and the light.
FOLK = ((0.73, 0.96), (1.08, 1.65), (1.82, 0.79), (1.84, 0.41), (2.16, 1.37), (2.48, 1.34), (3.47, 1.97), (3.83, 2.19), (4.32, 2.90), (4.47, 1.40), (4.50, 1.11), (4.51, 0.30), (4.61, 1.47), (4.96, 2.40), (5.08, 2.13), (5.10, 1.32), (5.59, 0.16), (6.12, 1.16), (6.46, 0.92), (6.68, 1.69), (6.85, 1.40), (6.99, 2.05), (7.39, 1.90), (7.63, 1.85))
WARM = np.array([1.0, 0.66, 0.34])
EXPOSED = 1 / (1.2 * 2**12.8)
some = np.random.default_rng(4)


def doll(u, w, turn, coat, face, tall):
    """A body in a coat with a head, arms and hair, in the light of the lamps round it."""
    f = HOUSE.on(u, 0, w, turn=turn)
    f.o[1] = float(ground(f.o[0] + PLACE[0], f.o[2] + PLACE[1])) - BASE
    P, C, I = [], [], []

    def lathe(g, rings, colour, wide=1.0, n=12):
        first = len(P)
        for r, y in rings:
            for k in range(n):
                a = 2 * pi * k / n
                P.append(g.at(r * wide * cos(a), y * tall, r * 0.72 * sin(a)))
                C.append(colour)
        for j in range(len(rings) - 1):
            for k in range(n):
                a, b = first + j * n + k, first + j * n + (k + 1) % n
                I.extend([(a, a + n, b), (b, a + n, b + n)])

    lathe(f, ((0.15, 0.02), (0.19, 0.5), (0.20, 0.95), (0.23, 1.25), (0.235, 1.38), (0.13, 1.46), (0.06, 1.49)), coat)
    lathe(f.on(0, 0, 0.01), ((0.055, 1.46), (0.075, 1.53), (0.095, 1.60), (0.09, 1.68), (0.05, 1.745), (0.0, 1.76)), face, 0.85)
    lathe(f.on(0, 0, -0.022), ((0.10, 1.60), (0.105, 1.69), (0.06, 1.765), (0.0, 1.785)), coat * 0.5, 0.88)
    for s in (-1, 1):
        lathe(f.on(s * 0.26, 0, 0.05, roll=s * 4), ((0.045, 0.82), (0.055, 1.05), (0.06, 1.34), (0.03, 1.40)), coat * 0.9)
    p, c, i = np.array(P), np.array(C, float), np.array(I)
    n = np.zeros_like(p)
    t = p[i]
    flat = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    for k in range(3):
        np.add.at(n, i[:, k], flat)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    middle = p - f.o * (1, 0, 1)
    if (n[:, [0, 2]] * middle[:, [0, 2]]).sum() < 0:
        n, i = -n, i[:, ::-1]
    lit = np.full((len(p), 1), 0.35) * DAY
    for x, y, z, _, lumens, _ in lights:
        if lumens > 2_000_000:  # The fire is behind the wall.
            continue
        d = np.array([x, y, z]) - p
        far = np.linalg.norm(d, axis=1)
        lit = lit + (lumens * EXPOSED / (4 * pi**2) * np.clip((n * d).sum(1) / far, 0, 1) / np.maximum(far, 0.3) ** 2)[:, None] * WARM
    mesh("doll", p, n, np.zeros((len(p), 2)), c * lit * float(MORE["warm"]), i, dolls)


dolls = material("dolls", (1.0, 1.0, 1.0), rough=0.9)
for s, n in FOLK:
    u, w = 20 - s, END + n
    to = some.uniform(-60, 60) + (180 if some.random() < 0.6 else 0)
    coat = np.array([(0.10, 0.075, 0.055), (0.06, 0.065, 0.075), (0.13, 0.10, 0.07), (0.09, 0.05, 0.04), (0.16, 0.14, 0.11)][int(some.integers(5))])
    doll(u, w, to if s != 5.59 else 180, coat, np.array([0.42, 0.27, 0.19]), some.uniform(0.94, 1.05))

exec(part("def sunlight(hour):", "# The lights beside the pack"))
# The lamps in the lane and by the doors are real ones in the game too, for those who stand there.
for x, y, z, size, lumens, _ in lights:
    q = np.array([x, y, z]) - HOUSE.o
    if OPT["sun"] == "dusk" and lumens < 2_000_000 and (q @ HOUSE.z > END - 1.2 or q @ HOUSE.x > 20):
        lamp = bpy.data.lights.new("lamp", "POINT")
        lamp.energy, lamp.color, lamp.shadow_soft_size = lumens * EXPOSED, WARM, size
        # As in the game: no shadow, and an end to how far it reaches.
        lamp.use_shadow, lamp.use_custom_distance, lamp.cutoff_distance = False, True, 6.0
        o = bpy.data.objects.new("lamp", lamp)
        o.location = place((x, y, z))
        scene.collection.objects.link(o)
scene.cycles.samples = int(MORE["samples"])
if OPT["sun"] == "dusk":
    back.inputs[0].default_value = (0.10, 0.14, 0.175, 1)
for name in NAMES:
    (u, v), high, (tu, tv, ty), angle = VIEWS[name]
    eye, to = HOUSE.at(u, high, v), HOUSE.at(tu, ty, tv)
    if v < -INTO + 0.5:
        eye[1], to[1] = eye[1] - RISE, to[1] - RISE
    elif not (0 < u < 20 and v < END):
        x, z = eye[0] + PLACE[0], eye[2] + PLACE[1]
        eye[1] = float(ground(x, z)) - BASE + high
        to[1] += eye[1] - high
    if name in ("way", "end"):
        eye[1] -= RISE
    cam = bpy.data.cameras.new(name)
    o = bpy.data.objects.new(name, cam)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location, o.rotation_euler = place(eye), place(to - eye).to_track_quat("-Z", "Y").to_euler()
    cam.sensor_fit, cam.angle, cam.clip_start, cam.clip_end = "VERTICAL", radians(angle), 0.05, 2000
    scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name == "picture" else (1280, 720)
    scene.render.resolution_percentage = 70 if OPT["half"] else 100
    path = str(OUT / f"{name}-{OPT['city']}-{OPT['sun']}")
    exec(part('    scene.render.filepath = path + ".exr"', "    done.save()").replace("\n    ", "\n").strip())
    done.save()
    Path(path + ".exr").unlink()
    print("drew", path + ".png", flush=True)
