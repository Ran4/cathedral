"""The watch-bell tower, after `the_bellstand_001.png`: narrow, of pale worn stone, with buttresses that go
in by steps, one great traceried window to the square, and at the top an open stage where the Scold hangs.

It stands in the north-west corner of the ground that the city has for it. Nothing goes outside that
ground lower than a man can reach, for the street runs hard by the foot of it.
"""
from math import cos, pi, sin

import numpy as np

from mason import UP, Frame, arch, noise, vec

# The middle of the tower. The axle of the bell lies over TZ, as it always did.
TX, TZ = 40.4, -183.375
# The ways that its walls look, as one walks round it with the wall at the right: the turn of a frame.
WEST, NORTH, EAST, SOUTH = -90, 0, 90, 180
STONE = (0.80, 0.76, 0.74)
PALE = (0.90, 0.86, 0.84)
OAK = (0.78, 0.74, 0.70)
# Half the breadth of the bay between the buttresses, and where these end.
BAY, SIDE = 2.45, 3.75
# From the middle to the wall, to the face of the buttresses and to the bay between them: west, north, east, south.
FOOT = ((6.0, 6.6, 5.1), (6.875,) * 3, (6.1,) * 3, (6.875,) * 3)
BODY = ((5.55, 6.3, 5.1), (5.95, 6.6, 5.2), (5.55, 6.0, 4.95), (5.95, 6.6, 5.2))
BELL = ((4.95, 5.28, 4.95),) * 4
BACK = FOOT[0][2]
STEPS = [11.2, 12.4, 20.3, 21.4, 33.1]
FLOOR, SILL = 24.0, 24.4
EAVES = 33.7


def outline(stage):
    """The plan of a stage: nine corners to a side, from the south-west and round by west and north."""
    out = []
    for n, (turn, (away, butt, bay)) in enumerate(zip((WEST, NORTH, EAST, SOUTH), stage)):
        f = Frame(TX, TZ, turn)
        before, after = stage[n - 1][0], stage[(n + 1) % 4][0]
        for s, o in ((-before, away), (-SIDE, away), (-SIDE, butt), (-BAY, butt), (-BAY, bay), (BAY, bay), (BAY, butt), (SIDE, butt), (SIDE, away)):
            q = f.at(s, 0, o)
            out.append((q[0], q[2]))
    return out


def build(k):
    k.ledges += [(11.2, 1.7), (20.3, 1.8), (24.3, 1.5), (33.0, 1.8)]
    stages(k, *map(outline, (FOOT, BODY, BELL)))
    windows(k)
    foot_of_the_square(k)
    hoarding(k)
    chamber(k)
    roof(k)
    solids(k)


def edges(path):
    for a, b in zip(path, path[1:] + path[:1]):
        a, b = vec(a[0], 0, a[1]), vec(b[0], 0, b[1])
        long = np.linalg.norm(b - a)
        yield a, b, long


def upright(k, path, y0, y1, leave=(), base=STONE):
    """The walls of a stage. `leave` has the numbers of the edges that are built elsewhere."""
    for i, (a, b, long) in enumerate(edges(path)):
        if long < 1e-3 or i in leave:
            continue
        f = Frame(a[0], a[2])
        f.x = (b - a) / long
        f.z = np.cross(f.x, UP)
        k.wall(k.stone, f, (0, long), (y0, y1), base)


# A drip along a ledge: it goes out, hangs a little and slopes back.
DRIP = [(0, -0.16), (0.10, -0.06), (0.10, 0.02), (0.0, 0.10)]


def stages(k, foot, body, bell):
    # The bays of the west go from the ground to the bell in one piece, with the great window in them. So do
    # the others, over the houses.
    upright(k, foot, -0.3, STEPS[0], leave={4})
    k.loft(foot, body, STEPS[0], STEPS[1], STONE)
    upright(k, body, STEPS[1], STEPS[2], leave={4, 13, 22, 31})
    k.loft(body, bell, STEPS[2], STEPS[3], STONE)
    # The stage of the bell: its walls are open, so only the piers stand here.
    upright(k, bell, STEPS[3], EAVES - 0.6, leave={4, 13, 22, 31})
    k.band(foot, STEPS[0], DRIP, PALE)
    k.band(body, STEPS[2], DRIP, PALE)
    k.band(bell, 24.1, [(0, -0.14), (0.09, -0.05), (0.09, 0.03), (0.0, 0.09)], PALE)
    # The cornice, on a row of small corbels.
    square = [(TX - 4.95, TZ - 4.95), (TX - 4.95, TZ + 4.95), (TX + 4.95, TZ + 4.95), (TX + 4.95, TZ - 4.95)]
    k.band(square, EAVES - 0.62, [(0.0, 0.0), (0.30, 0.10), (0.30, 0.26), (0.40, 0.34), (0.52, 0.52), (0.52, 0.62), (0.0, 0.62)], PALE)
    for turn in (WEST, NORTH, EAST, SOUTH):
        f = Frame(TX, TZ, turn)
        for s in np.arange(-4.6, 4.61, 0.46):
            k.brick(f, (s - 0.09, s + 0.09), (EAVES - 0.92, EAVES - 0.60), (4.93, 5.20), PALE)


def windows(k):
    # To the square.
    f = Frame(TX, TZ, WEST).on(z=BACK)
    great = arch(1.45, 16.7, 2.75, 16)
    k.wall(k.stone, f, (-BAY, BAY), (-0.3, STEPS[3]), STONE, hole=(0, great, 12.6))
    k.reveal(k.stone, f, 0, great, 12.6, 0.62, STONE, slope=0.35)
    k.voussoirs(f, 0, great, 0.36, 0.05, PALE, jambs=12.7)
    # A hood that throws the rain off.
    hood = [(x * 1.32, 16.7 + (y - 16.7) * 1.21) for x, y in great]
    k.voussoirs(f, 0, hood, 0.13, 0.17, PALE)
    k.slab(k.stone, f.at(-1.8, 12.25, 0.16), f.at(1.8, 12.25, 0.16), f.at(1.8, 12.62, 0), f.at(-1.8, 12.62, 0), f.way(0, 0.4, 1), PALE)
    k.slab(k.stone, f.at(-1.8, 12.05, 0.0), f.at(1.8, 12.05, 0.0), f.at(1.8, 12.25, 0.16), f.at(-1.8, 12.25, 0.16), f.way(0, -1, 0.3), PALE)
    tracery(k, f.on(z=-0.42), great, 12.75, 1.45)
    # Up the other walls, above the houses, one light each.
    for turn, (_, _, bay) in zip((NORTH, EAST, SOUTH), BODY[1:]):
        f = Frame(TX, TZ, turn).on(z=bay)
        light = arch(0.80, 17.0, 1.55, 12)
        low = STEPS[1] - 0.2
        k.wall(k.stone, f, (-BAY, BAY), (low, STEPS[3]), STONE, hole=(0, light, 13.9))
        k.reveal(k.stone, f, 0, light, 13.9, 0.55, STONE, slope=0.3)
        k.voussoirs(f, 0, light, 0.30, 0.05, PALE, jambs=14.0)
        glazing(k, f.on(z=-0.4), light, 14.0, 0.80)


def glazing(k, f, points, sill, half):
    """Old glass, nearly black, in a net of lead and iron."""
    k.tint(k.glass, (1, 1, 1), 0)
    ring = [(points[0][0], sill), *points, (points[-1][0], sill)]
    middle = f.at(0, (sill + points[0][1]) / 2, 0)
    for a, b in zip(ring, ring[1:] + ring[:1]):
        k.glass.face([middle, f.at(*a, 0), f.at(*b, 0)], f.z, [(0, 0), a, b])
    top = max(y for _, y in points)

    def height(x):
        for a, b in zip(points, points[1:]):
            if a[0] <= x <= b[0]:
                return a[1] + (b[1] - a[1]) * (x - a[0]) / max(b[0] - a[0], 1e-6)
        return points[0][1]

    for x in np.arange(-half + 0.24, half - 0.1, 0.24):
        k.beam(f.at(x, sill, 0.03), f.at(x, height(x), 0.03), 0.022, 0.02, (1.0, 0.95, 0.9), up=f.z, chip=0, m=k.iron, ends=False, spread=0.05)
    for y in np.arange(sill + 0.31, top - 0.1, 0.31):
        x = half
        while x > 0.05 and y > height(-x + 1e-3):
            x -= 0.03
        thick = 0.045 if round((y - sill) / 0.31) % 3 == 0 else 0.02
        k.beam(f.at(-x, y, 0.045), f.at(x, y, 0.045), thick, 0.02, (1.0, 0.95, 0.9), up=f.z, chip=0, m=k.iron, ends=False, spread=0.05)


def tracery(k, f, points, sill, half):
    """Two mullions, a transom and three small arches with a wheel over them."""
    glazing(k, f, points, sill, half)
    bar = lambda a, b, w=0.15: k.beam(f.at(*a, 0.10), f.at(*b, 0.10), w, 0.22, np.array(STONE) * 0.95, up=f.z, chip=0.03, m=k.stone, spread=0.04, ends=False)
    spring = points[0][1] - 0.35
    third = half * 2 / 3
    for x in (-third / 2, third / 2):
        bar((x, sill), (x, spring + 0.4))
    bar((-half, 14.65), (half, 14.65), 0.16)
    for base in (14.65 - 0.62, spring):
        for c in (-third, 0, third):
            small = arch(third / 2 - 0.02, base, 0.48, 8)
            for a, b in zip(small, small[1:]):
                bar((c + a[0], a[1]), (c + b[0], b[1]), 0.10)
    ring = [(0.52 * cos(a), spring + 1.42 + 0.52 * sin(a)) for a in np.linspace(0, 2 * pi, 17)]
    for a, b in zip(ring, ring[1:]):
        bar(a, b, 0.10)
    for n in range(4):
        a = pi / 4 + n * pi / 2
        bar((0, spring + 1.42), (0.5 * cos(a), spring + 1.42 + 0.5 * sin(a)), 0.07)
    for s in (-1, 1):
        bar((s * third / 2, spring + 0.4), (s * 0.50, spring + 1.2), 0.09)
        bar((s * third, spring + 0.48), (s * 0.95, spring + 1.05), 0.09)


def foot_of_the_square(k):
    """What stands low down on the west: the plinth and a row of blind arches."""
    f = Frame(TX, TZ, WEST).on(z=BACK)
    for y, out in ((0.75, 0.14), (5.6, 0.12)):
        k.band([(f.at(-BAY, 0, 0)[0], f.at(-BAY, 0, 0)[2]), (f.at(BAY, 0, 0)[0], f.at(BAY, 0, 0)[2])], y,
               [(0, -0.1), (out, 0), (out, 0.08), (0, 0.2)], PALE, closed=False)
    # The arcade: thin shafts on the wall, with arches over them.
    for n in range(4):
        c = -1.8 + 1.2 * n
        small = arch(0.46, 4.1, 0.62, 10)
        k.voussoirs(f, c, small, 0.11, 0.12, PALE)
        for s in (-0.52, 0.52):
            k.pole(f.at(c + s, 0.95, 0.07), f.at(c + s, 4.1, 0.07), 0.055, PALE, m=k.stone, n=6, thin=1.0, ends=False, spread=0.06)


def hoarding(k):
    """The gallery under the bell, where the watch cries the hour from: a thin deck on corbels, an open rail,
    and below it a boarded front with a hatch."""
    f = Frame(TX, TZ, WEST).on(z=BACK)
    half, out = 2.42, 1.75
    dark = np.array(OAK) * 0.62
    deck = 22.75
    for s in (-2.05, -0.7, 0.7, 2.05):
        g = f.on(x=s)
        k.brick(g, (-0.17, 0.17), (21.25, 21.80), (-0.1, 0.45), PALE)
        k.brick(g, (-0.17, 0.17), (21.75, 22.30), (-0.1, 0.92), PALE)
        k.beam(g.at(0, deck - 0.33, -0.2), g.at(0, deck - 0.33, out + 0.15), 0.18, 0.24, dark)
    for z in np.arange(0.14, out, 0.24):
        k.beam(f.at(-half, deck - 0.17, z), f.at(half, deck - 0.17, z), 0.23, 0.08, dark, chip=0.008)
    k.beam(f.at(-half, deck - 0.24, out + 0.06), f.at(half, deck - 0.24, out + 0.06), 0.10, 0.30, dark * 1.1)
    for s in np.linspace(-half + 0.08, half - 0.08, 5):
        k.beam(f.at(s, deck - 0.2, out), f.at(s, deck + 1.0, out), 0.12, 0.12, dark, up=f.z)
    k.beam(f.at(-half, deck + 0.98, out), f.at(half, deck + 0.98, out), 0.15, 0.10, dark * 1.15)
    for i in range(23):
        s = -half + 0.12 + i * (2 * half - 0.24) / 22
        k.beam(f.at(s, deck - 0.1, out), f.at(s, deck + 0.94, out), 0.045, 0.045, dark * k.r.uniform(0.8, 1.2), up=f.z, chip=0)
    # The boards below it, with a hatch that is shut.
    n = 17
    for i in range(n):
        s = -half + (i + 0.5) * 2 * half / n
        k.beam(f.at(s, 19.95, 0.05), f.at(s, 21.95, 0.05), 2 * half / n - 0.012, 0.05, dark * k.r.uniform(0.75, 1.15), up=f.z, chip=0)
    for y in (20.1, 21.75):
        k.beam(f.at(-half, y, 0.10), f.at(half, y, 0.10), 0.15, 0.10, dark, up=f.z, chip=0.006)
    k.beam(f.at(-0.45, 20.95, 0.10), f.at(0.45, 20.95, 0.10), 1.25, 0.05, dark * 0.55, up=f.z, chip=0)


def chamber(k):
    """The stage of the bell. Its west side is all but open, and through the others one sees the sky."""
    thick = 1.05
    for turn in (WEST, NORTH, EAST, SOUTH):
        f = Frame(TX, TZ, turn).on(z=4.95)
        great = turn == WEST
        half = 2.35 if great else 1.55
        top = arch(half, 29.35 if great else 28.9, half if great else 2.6, 16)
        k.wall(k.stone, f, (-BAY, BAY), (STEPS[3], EAVES - 0.6), STONE, hole=(0, top, SILL))
        k.reveal(k.stone, f, 0, top, SILL, thick, np.array(STONE) * 0.85, slope=0.0)
        k.voussoirs(f, 0, top, 0.42 if great else 0.32, 0.05, PALE)
        # Inside, where one looks up past the bell.
        g = Frame(TX, TZ, turn + 180).on(z=-(4.95 - thick))
        mirrored = [(-x, y) for x, y in reversed(top)]
        k.wall(k.stone, g, (-(4.95 - thick), 4.95 - thick), (FLOOR, EAVES), np.array(STONE) * 0.62, hole=(0, mirrored, SILL), step=1.2, wet=None)
        if not great:
            # A low wall of boards, and a bar.
            for y in (24.75, 25.05, 25.35):
                k.beam(f.at(-half, y, -0.3), f.at(half, y, -0.3), 0.05, 0.27, OAK, chip=0, up=UP)
    inner = 4.95 - thick
    k.tint(k.oak, np.array(OAK) * 0.8, 0)
    for z in np.arange(-inner, inner, 0.42):
        k.beam(vec(TX - inner, FLOOR - 0.02, TZ + z + 0.2), vec(TX + inner, FLOOR - 0.02, TZ + z + 0.2), 0.41, 0.06, np.array(OAK) * 0.75, chip=0, ends=False)
        k.beam(vec(TX - inner, 32.9, TZ + z + 0.2), vec(TX + inner, 32.9, TZ + z + 0.2), 0.41, 0.06, np.array(OAK) * 0.5, chip=0, ends=False)
    for z in (-2.6, 0.0, 2.6):
        k.beam(vec(TX - inner, 32.68, TZ + z), vec(TX + inner, 32.68, TZ + z), 0.26, 0.34, np.array(OAK) * 0.6, ends=False)
    k.brick(Frame(TX, TZ), (-5.0, 5.0), (FLOOR - 0.35, FLOOR - 0.06), (-5.0, 5.0), np.array(STONE) * 0.5, skip="lrbf")


def roof(k):
    """A steep hood of slate that spreads at the eaves, with a small gabled louvre to each side."""
    rings = [(5.72, EAVES + 0.05), (4.95, EAVES + 1.02), (4.36, EAVES + 2.55), (3.80, EAVES + 4.2), (0.22, EAVES + 14.6)]
    tone = (1.75, 1.42, 1.08)
    for turn in (WEST, NORTH, EAST, SOUTH):
        f = Frame(TX, TZ, turn)
        run = 0.0
        for (h0, y0), (h1, y1) in zip(rings, rings[1:]):
            long = np.hypot(h0 - h1, y1 - y0)
            q = [f.at(-h0, y0, h0), f.at(h0, y0, h0), f.at(h1, y1, h1), f.at(-h1, y1, h1)]
            uv = [(-h0, -run), (h0, -run), (h1, -run - long), (-h1, -run - long)]
            k.grid(k.slate, q, f.way(0, h0 - h1, y1 - y0), (max(2, int(h0 * 2)), max(1, int(long / 0.9))), uv, tone, None,
                   lambda p: 1 + 0.16 * noise(p * 0.5, 8) - 0.25 * np.clip(noise(p * vec(1.3, 0.16, 1.3), 9), 0, 1), 0.05)
            run += long
        h0, y0 = rings[0]
        k.slab(k.oak, f.at(-h0, y0, h0), f.at(h0, y0, h0), f.at(5.2, EAVES - 0.02, 5.2), f.at(-5.2, EAVES - 0.02, 5.2), f.way(0, -1, 0.1), np.array(OAK) * 0.5, 3, None)
        k.beam(f.at(-h0, y0 - 0.03, h0), f.at(h0, y0 - 0.03, h0), 0.07, 0.10, np.array(OAK) * 0.7, chip=0)
        # Lead along the hips.
        for (h0, y0), (h1, y1) in zip(rings, rings[1:]):
            k.pole(f.at(h0, y0 + 0.03, h0), f.at(h1, y1 + 0.03, h1), 0.10, (1.9, 1.7, 1.5), m=k.slate, n=6, thin=1.0, ends=False, spread=0.04)
        louvre(k, f.on(y=EAVES + 3.0, z=3.25))
    top = EAVES + 14.6
    f = Frame(TX, TZ)
    k.lathe(k.slate, f, [(0.34, top - 0.55), (0.40, top - 0.2), (0.16, top + 0.15), (0.10, top + 0.5)], 10)
    k.pole(f.at(0, top, 0), f.at(0, top + 3.3, 0), 0.055, (1.2, 1.1, 1.0), m=k.iron, n=6, thin=0.5)
    k.lathe(k.iron, f, [(0.0, top + 0.95), (0.17, top + 1.05), (0.24, top + 1.25), (0.17, top + 1.45), (0.0, top + 1.55)], 10)
    # The vane: a plain pennant of iron, for the town and no saint.
    g = f.on(y=top + 2.75, turn=-35)
    k.tint(k.iron, (1.3, 1.1, 0.9), 0)
    for s in (-1, 1):
        k.iron.face([g.at(0.03, -0.26, 0.012 * s), g.at(1.15, -0.02, 0.012 * s), g.at(1.15, 0.05, 0.012 * s), g.at(0.03, 0.30, 0.012 * s)], g.z * s, [(0, 0), (1, 0), (1, 0.1), (0, 0.5)])
    k.pole(g.at(-0.7, 0, 0), g.at(0, 0, 0), 0.02, (1.2, 1.1, 1.0), m=k.iron, n=4)


def louvre(k, f):
    """A little house on the slope, for the sound to come out of."""
    w, h, deep = 0.72, 1.35, 1.9
    k.slab(k.oak, f.at(-w, 0, 0.95), f.at(w, 0, 0.95), f.at(w, h, 0.95), f.at(-w, h, 0.95), f.z, np.array(OAK) * 0.35, 3, None)
    k.oak.face([f.at(-w, h, 0.95), f.at(w, h, 0.95), f.at(0, h + 0.85, 0.95)], f.z, [(-w, 0), (w, 0), (0, -0.85)])
    for s in (-1, 1):
        k.slab(k.slate, f.at(s * w, -0.3, 0.95), f.at(s * w, -0.3, 0.95 - deep), f.at(s * w, h, 0.95 - deep), f.at(s * w, h, 0.95), f.x * s, (1.4, 1.15, 0.9), 3, None)
        k.slab(k.slate, f.at(s * (w + 0.18), h - 0.2, 1.12), f.at(s * (w + 0.18), h - 0.2, 0.95 - deep), f.at(0, h + 0.88, 0.95 - deep), f.at(0, h + 0.88, 1.12),
               f.way(s * 1.0, 0.8, 0), (1.75, 1.42, 1.08), 3, None)
        k.beam(f.at(s * w, 0, 0.98), f.at(s * w, h, 0.98), 0.11, 0.09, OAK, up=f.z, chip=0)
        k.beam(f.at(s * (w + 0.14), h - 0.18, 1.08), f.at(0, h + 0.85, 1.08), 0.09, 0.08, OAK, up=f.z, chip=0)
    for i in range(5):
        y = 0.14 + i * 0.26
        k.slab(k.oak, f.at(-w, y, 1.05), f.at(w, y, 1.05), f.at(w, y + 0.2, 0.93), f.at(-w, y + 0.2, 0.93), f.way(0, 0.5, 1), OAK, 3, None)


def solids(k):
    def box(x0, x1, z0, z1, y0, y1):
        k.solids.append(([vec(x0, z0), vec(x1, z0), vec(x1, z1), vec(x0, z1)], y0, y1))

    f = Frame(TX, TZ, WEST)

    def west(s0, s1, o0, o1, y0, y1):
        a, b = f.at(s0, 0, o1), f.at(s1, 0, o0)
        box(min(a[0], b[0]), max(a[0], b[0]), min(a[2], b[2]), max(a[2], b[2]), y0, y1)

    # The foot, with its recess to the square.
    box(TX - BACK, TX + 6.1, TZ - 6.875, TZ + 6.875, 0, STEPS[0])
    for s in (-1, 1):
        a, b = sorted((s * BAY, s * SIDE))
        west(a, b, BACK, 6.6, 0, STEPS[1])
        a, b = sorted((s * SIDE, s * 6.875))
        west(a, b, BACK, 6.0, 0, STEPS[0])
    box(TX - BACK, TX + 5.55, TZ - 5.95, TZ + 5.95, STEPS[0], STEPS[2])
    for s in (-1, 1):
        a, b = sorted((s * BAY, s * SIDE))
        west(a, b, BACK, 6.3, STEPS[1], STEPS[2])
        a, b = sorted((s * SIDE, s * 5.95))
        west(a, b, BACK, 5.55, STEPS[0], STEPS[2])
    box(TX - 4.95, TX + 4.95, TZ - 4.95, TZ + 4.95, STEPS[2], FLOOR)
    west(-2.45, 2.45, BACK, BACK + 1.9, 22.2, 22.75)
    west(-2.45, 2.45, BACK + 1.68, BACK + 1.82, 22.75, 23.78)
    # The stage: its piers, the low walls and what is over the arches.
    for turn, half, crown in ((WEST, 2.35, 31.5), (NORTH, 1.55, 31.3), (EAST, 1.55, 31.3), (SOUTH, 1.55, 31.3)):
        g = Frame(TX, TZ, turn)
        for s0, s1, y0, y1 in ((-4.95, -half, FLOOR, EAVES), (half, 4.95, FLOOR, EAVES), (-half, half, FLOOR, SILL + (0 if turn == WEST else 1.1)), (-half, half, crown, EAVES)):
            a, b = g.at(s0, 0, 4.95), g.at(s1, 0, 3.9)
            box(min(a[0], b[0]), max(a[0], b[0]), min(a[2], b[2]), max(a[2], b[2]), y0, y1)
    for half, y0, y1 in ((5.2, 32.85, EAVES + 1.0), (4.4, EAVES + 1.0, EAVES + 4.2), (3.0, EAVES + 4.2, EAVES + 7.7), (1.7, EAVES + 7.7, EAVES + 11.2), (0.6, EAVES + 11.2, EAVES + 14.8)):
        box(TX - half, TX + half, TZ - half, TZ + half, y0, y1)
