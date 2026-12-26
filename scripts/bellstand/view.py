"""Draw the Bellstand in its town, with the pack that the game reads.

    blender --background --threads 2 --python scripts/bellstand/view.py -- OUT lore far [options of stage.py]
        [--axle X,Y,Z] [--scold FILE]

The people are posts. `--scold` takes the colours of the bell from another copy of src/city/scold.rs.
"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
first = sys.argv.index("--") + 1
sys.argv[first:first] = ["--scold", "", "--axle", "36.4,29.55,-183.375", "--pack", str(HERE.parents[1] / "assets/places/bellstand.bin")]
from stage import *  # noqa: E402,F403
from build import PLACE  # noqa: E402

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
    "under": ((15.0, -176.5), (-72.13, 49), 45, None),
    "belly": towards((27.5, -181.0), (35.4, -183.4), 62, 60),
    "stage": towards((24.0, -178.0), (36.0, -183.4), 0, 45, 27.0),
    "over": towards((-25.0, -130.0), (36.0, -186.0), -14, 55, 38.0),
    "arch": towards((22.0, -190.0), (32.0, -208.0), 10, 65),
    "notices": towards((25.0, -161.5), (34.5, -168.0), 8, 60),
    # Bellfoot Passage: from Bell Way, at the mouth, out of the arch, from the yard and from the square.
    "real": towards((41.5, -153.0), (36.4, -168.0), 10, 58),
    "enter": towards((38.9, -160.9), (33.4, -168.4), 5, 62),
    "out": towards((38.7, -167.6), (22.0, -166.4), 3, 62),
    "yard": towards((47.6, -172.0), (24.0, -166.2), 7, 55),
    "through": towards((43.2, -170.4), (30.0, -167.0), 4, 58),
    "deep": towards((37.4, -165.2), (37.6, -176.0), 2, 66),
    "back": ((37.5, -174.4), (180.0, 3), 62, None),
    "facing": towards((25.0, -168.6), (36.5, -167.2), 11, 55),
}

# The tower, and all that is heard and hung there, goes up with its own floor.
BASE = lifted("named_bellstand_tower")
read_pack(PLACE, BASE, own)
eyes = np.array([VIEWS[name][0] for name in NAMES])
houses(eyes.mean(axis=0) * 0.5 + np.array((36.0, -183.0)) * 0.5, max(150.0, np.hypot(*(eyes - (36, -183)).T).max() * 0.6 + 90), ("named_bellstand_tower",))
soil((-240, 140), (-330, -60))


def block(x, y, z, m, tint=(1, 1, 1), tile=5.0):
    box(x, y, z, m, tint, tile, BASE)


# What the city has here already: the porch with the stairs of the watch (src/city/walking_levels), Colm's
# stone, the gaol and the pillory.
PORCH = material("porch", (1, 1, 1), raw("bellstand_stone"), raw("bellstand_stone_relief"), both=True)
grey = (0.50, 0.47, 0.45)
wood = own["oak"]
brown = (0.62, 0.52, 0.44)


def sloped(m, x, a, b, wide, high, tint):
    """A timber from a to b, each as (y, z), in the plane of one X."""
    q = [(x + sx * wide / 2, y + sy * high / 2 + BASE, z) for y, z in (a, b) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    f = [(0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7), (0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7)]
    q = np.array(q)
    mesh("timber", q, None, q[:, [1, 2]] / 2, np.ones_like(q) * tint, np.array(f), both_oak)


def across(x0, x1, y0, y1, z, wide, tint):
    """A timber or a brace in the plane of one Z."""
    q = [(x, y + sy * wide / 2 + BASE, z + sz * wide / 2) for x, y in ((x0, y0), (x1, y1)) for sy, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    f = [(0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7), (0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7)]
    q = np.array(q)
    mesh("timber", q, None, q[:, [0, 1]] / 2, np.ones_like(q) * tint, np.array(f), both_oak)


both_oak = material("both oak", (0.98, 0.91, 0.83), raw("coswald_oak"), both=True)
# The mouth: its posts on their shoes, the ring of its arch, and the lintel with the stone over it.
for x, top in ((34.8, 3.41), (40.3, 2.26)):
    block((x - 0.20, x + 0.20), (0, 0.59), (-163.70, -163.30), PORCH, grey)
    block((x - 0.175, x + 0.175), (0.59, top), (-163.675, -163.325), wood, brown, 2.0)
for k_ in range(18):
    a, b = 34.96 + 3.61 * k_ / 18, 34.96 + 3.61 * (k_ + 1) / 18
    low = 2.38 + 0.58 * (1 - (((a + b) / 2 - 36.765) / 1.805) ** 2)
    block((a, b), (low, 3.41), (-163.60, -163.38), PORCH, tuple(v * (1.12 if k_ % 2 else 0.95) for v in grey))
block((34.60, 38.72), (3.41, 3.80), (-163.70, -163.30), wood, brown, 2.0)
block((34.45, 38.72), (3.80, 4.50), (-163.70, -163.32), PORCH, grey)
block((38.45, 40.31), (2.09, 2.25), (-163.66, -163.34), wood, brown, 2.0)
block((38.45, 38.72), (2.25, 3.41), (-163.68, -163.32), wood, brown, 2.0)
for z in (-166.60, -171.40):
    block((35.05, 40.05), (2.88, 3.14), (z - 0.15, z + 0.15), wood, brown, 2.0)
# The bents on the low wall.
for z, head in ((-165.78, 3.56), (-167.72, 3.83), (-171.40, 5.91), (-175.25, 8.29)):
    block((40.17, 40.43), (2.42, head), (z - 0.14, z + 0.14), wood, brown, 2.0)
    if z > -166 or z == -171.40:
        block((38.98, 42.02), (head - 0.13, head + 0.13), (z - 0.13, z + 0.13), wood, brown, 2.0)
    for x in (39.19, 41.78):
        across(40.3, x, head - 0.94, head, z, 0.175, tuple(v * 1.25 for v in brown))
# The outer flight on its corbels and girders.
for z, seat in ((-166.60, 3.84), (-169.44, 4.657), (-171.68, 6.092), (-173.92, 7.527), (-175.25, 8.29)):
    for c_, x in enumerate((34.24, 34.03, 33.82)):
        block((x, 34.53), (3.22 + 0.16 * c_, 3.38 + 0.16 * c_), (z - 0.21, z + 0.21), PORCH, grey)
    block((32.21, 34.8), (seat - 0.12, seat + 0.12), (z - 0.12, z + 0.12), wood, brown, 2.0)
    across(34.6, 32.5, 3.8, seat - 0.05, z, 0.185, tuple(v * 1.3 for v in brown))
for y, z in ((8.29, -175.25), (3.83, -167.72)):
    block((32.18, 42.02), (y - 0.13, y + 0.13), (z - 0.145, z + 0.145), wood, brown, 2.0)
for x in (32.34, 34.26, 39.14, 41.86):
    sloped(wood, x, (3.69, -167.55), (8.59, -175.20), 0.21, 0.28, brown)
block((32.15, 42.05), (3.95, 4.20), (-168.0, -166.0), wood, brown, 2.0)
block((32.15, 42.05), (8.41, 8.71), (-176.5, -174.72), PORCH, grey)
steps = []
for k_ in range(20):
    front = -158.0 - 0.42 * k_ if k_ < 16 else -164.72 - 0.32 * (k_ - 16)
    deep = 0.42 if k_ < 16 else 0.32
    y = 0.10 + 0.205 * k_
    steps.append((front, y))
    block((38.95, 42.05), (0 if k_ < 10 else y - 0.30, y), (front - deep, front), PORCH, grey)
for k_ in range(21):
    y, z = 4.20 + 0.205 * (k_ + 1), -168 - 0.32 * k_
    block((38.95, 42.05), (y - 0.3, y), (z - 0.32, z), PORCH, grey)
    block((32.15, 34.45), (y - 0.3, y), (z - 0.32, z), wood, brown, 2.0)


def parapet(x, a, b):
    """Stone in lengths of two steps, from a to b as (z, y)."""
    n = max(1, round((a[0] - b[0]) / 0.72))
    for i in range(n):
        z0, z1 = a[0] + (b[0] - a[0]) * i / n, a[0] + (b[0] - a[0]) * (i + 1) / n
        y0, y1 = a[1] + (b[1] - a[1]) * i / n, a[1] + (b[1] - a[1]) * (i + 1) / n
        block((x - 0.066, x + 0.066), (y0 - 0.1, y1 + 1.195), (z1, z0), PORCH, tuple(v * 0.9 for v in grey))
        block((x - 0.09, x + 0.09), (y1 + 1.195, y1 + 1.30), (z1, z0), PORCH, tuple(v * 1.35 for v in grey))


def grip(x, a, b):
    """Posts of oak with a hand rail."""
    n = max(1, round(abs(b[0] - a[0]) / 0.98))
    for i in range(n + 1):
        z, y = a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n
        block((x - 0.065, x + 0.065), (y, y + 1.38), (z - 0.062, z + 0.062), wood, brown, 2.0)
    sloped(wood, x, (a[1] + 1.30, a[0]), (b[1] + 1.30, b[0]), 0.145, 0.14, tuple(v * 1.3 for v in brown))


for x in (39.025, 41.975):
    grip(x, (-159.26, 0.715), (-161.78, 1.945))
    parapet(x, (-161.78, 1.945), (-166.0, 4.2))
parapet(41.975, (-168.0, 4.2), (-174.72, 8.71))
for x in (32.225, 34.375, 39.025):
    grip(x, (-168.0, 4.2), (-174.72, 8.71))
for x in (32.225, 41.975):
    grip(x, (-166.07, 4.2), (-167.93, 4.2))
    grip(x, (-174.80, 8.71), (-176.40, 8.71))
block((39.0, 50.0), (0, 4.2), (-211.2, -203.2), PORCH, (0.4, 0.38, 0.36))
block((31.8, 33.8), (0, 0.5), (-178.0, -176.0), PORCH, grey)
block((32.3, 33.3), (0.5, 2.6), (-177.5, -176.5), PORCH, (0.6, 0.57, 0.54))
block((24.3, 24.6), (0, 1.7), (-172.0, -170.2), wood, (0.6, 0.55, 0.5), 2.0)

# The Scold, by src/city/scold.rs: her profile, and where she hangs.
AXLE = tuple(float(v) for v in OPT["axle"].split(","))
scold = Path(OPT["scold"]).read_text() if OPT["scold"] else (ROOT / "src/city/scold.rs").read_text()
number = {"SOUND_BOW": 1.10, "HINGE": 0.62}
row = lambda text: [number.get(v.strip()) or float(v) for v in text.split(",")]
bronze = material("bronze", linear(row(re.search(r"let bronze.*?srgb\((.*?)\)", scold, re.S)[1])), rough=0.62, both=True)
profile = [row(v) for v in re.findall(r"\(([^()]+)\)", re.search(r"let profile = \[(.*?)\];", scold, re.S)[1])]
old = "1.15 - shine" in scold


def weathered(shine, side, drop):
    a = side * 2 * pi / 32
    run = 0.5 + 0.25 * sin(3 * a + 0.7) + 0.25 * sin(7 * a + 2 * drop)
    if old:
        green = min(max(1.15 - shine, 0), 1) * run
        c = (1 - 0.52 * green, 1 - 0.12 * green, 1 + 0.10 * green)
    else:
        green = min(max(1.7 - shine, 0), 1) * 0.95 * run
        c = (1 - 0.48 * green, 1 + 0.08 * green, 1 + 0.28 * green)
        shine = min(shine, 1 + 0.6 * (shine - 1))
    return [q * shine * (0.86 + 0.22 * run) for q in c]


v, c, idx = [], [], []
for (r, y, shine), (r1, y1, _) in zip(profile, profile[1:]):
    for s in range(32):
        first = len(v)
        for rr, yy, t in ((r, y, s), (r, y, s + 1), (r1, y1, s + 1), (r1, y1, s)):
            v.append((AXLE[0] + rr * cos(2 * pi * t / 32), AXLE[1] - yy + BASE, AXLE[2] + rr * sin(2 * pi * t / 32)))
            c.append(weathered(shine, s, y))
        idx += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
o = mesh("bell", np.array(v), None, np.zeros((len(v), 2)), np.array(c), np.array(idx), bronze)
block((AXLE[0] - 0.41, AXLE[0] + 0.41), (AXLE[1] - 0.33, AXLE[1] + 0.33), (AXLE[2] - 1.82, AXLE[2] + 1.82), wood, (0.5, 0.46, 0.42), 2.0)
for s in (-1, 1):
    lo, hi = sorted((AXLE[2] + s * 1.85, AXLE[2] + s * 3.9))
    block((AXLE[0] - 0.34, AXLE[0] + 0.34), (AXLE[1] - 0.28, AXLE[1] + 0.28), (lo, hi), wood, (0.5, 0.46, 0.42), 2.0)

church()
# One of them on the platform.
people([(36.4, -169.2), (31.4, -164.6), (43.6, -163.0), (39.22, -165.5), (12.5, -161.0), (14.0, -160.2), (16.2, -160.8), (18.4, -159.6), (9.0, -166.2), (8.4, -168.6), (27.0, -175.0),
        (28.4, -186.0), (20.4, -161.0), (30.0, -196.0), (36.9, -160.0), (31.0, -170.0), (-60, -150), (-40, -161), (24.0, -190.0), (17.0, -166.4, 1.9)])
shoot(VIEWS, BASE)
