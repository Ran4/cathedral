"""The houses that stand close round the Wickmarket: the pound-house in the middle of the view, the two
of the chandlers' row, and the bridge between them.
"""
from math import cos, pi, sin

import numpy as np

from works import BLACK, BOARD, GREY, HEMP, HONEY, IRON, OAK, STONE, TALLOW, UP, WAX, at, vec

# Whitewash that has stood in the smoke. No two houses alike.
CREAM, UMBER, ASH = vec(1.0, 0.97, 0.90), vec(0.84, 0.76, 0.64), vec(0.80, 0.80, 0.78)
MOSS, BROWN = vec(0.84, 0.86, 0.74), vec(0.92, 0.88, 0.84)


def lights(k, long, high, gap=2.0, wide=(0.8, 1.5), foot=0.95, head=2.05, edge=0.75):
    """Where the windows of a wall are."""
    n = max(1, int((long - 2 * edge + 0.6) / gap))
    out = []
    for i in range(n):
        x = edge + (long - 2 * edge) * (i + 0.5) / n + k.r.uniform(-0.14, 0.14)
        b = k.r.uniform(*wide)
        out.append((x, min(b, long - 2 * abs(x - long / 2) - 0.6), foot, min(head + k.r.uniform(-0.05, 0.08), high - 0.35)))
    return out


def sides(f, w, d, out):
    """The four walls of a storey, as frames with their length. `out` is how far it hangs over the plan to
    the left, the right, the back and the front."""
    l, r, b, t = out
    return dict(
        front=(f.on(-l, 0, t), w + l + r),
        right=(f.on(w + r, 0, t, turn=90), d + b + t),
        back=(f.on(w + r, 0, -d - b, turn=180), w + l + r),
        left=(f.on(-l, 0, -d - b, turn=-90), d + b + t),
    )


def storey(k, f, w, d, y, high, out, below, wash, base=OAK, windows=None, lit=0.4, stud=1.05, shutters=0.25, grime=1.0, joist=0.19):
    """Four walls of oak and plaster on the ends of the beams of the floor below."""
    shut(k, f, w, d, y, below, out)
    for n, (name, (wall, long)) in enumerate(sides(f, w, d, out).items()):
        past = out[("left", "right", "back", "front").index(name)] - below[("left", "right", "back", "front").index(name)]
        g = wall.on(0, y, 0)
        if past > 0.05:
            k.joists(g, (0.12, long - 0.12), 0.0, -joist / 2, past, base)
        k.frame_wall(g, long, high, (windows or {}).get(name, lights(k, long, high)), base, wash, stud=stud, lit=lit, shutters=shutters, grime=grime)


def shut(k, f, w, d, y, below, out):
    """Dark boards behind the ends of the floor beams at `y`. The walls have no insides, so one would see the
    sky through a house between the head of one storey and the foot of the next. They go round on the lines
    of the storey below, and lie over the whole of the one above, for its beams stop short of its corners."""
    m = k.oak
    m.brush = BOARD * 0.28
    for g, long in sides(f, w, d, tuple(v - 0.05 for v in below)).values():
        m.quad(g.at(0, y - 0.30, 0), g.at(long, y - 0.30, 0), g.at(long, y + 0.02, 0), g.at(0, y + 0.02, 0), normal=g.z, long=0)
    l, r, b, t = (v - 0.03 for v in out)
    m.quad(f.at(-l, y + 0.01, -d - b), f.at(w + r, y + 0.01, -d - b), f.at(w + r, y + 0.01, t), f.at(-l, y + 0.01, t), normal=-UP)


def between_floors(k, f, w, d, y0, y1, base=BOARD * 0.35):
    """Dark boards that shut a house between the head of one wall and the foot of the next."""
    k.tint(k.oak, base, 0.03)
    k.oak.quad(f.at(0, y0 + 0.02, -d), f.at(w, y0 + 0.02, -d), f.at(w, y0 + 0.02, 0), f.at(0, y0 + 0.02, 0), normal=-UP)
    for g, long in sides(f, w, d, (-0.04, -0.04, -0.04, -0.04)).values():
        k.oak.quad(g.at(0, y0, 0), g.at(long, y0, 0), g.at(long, y1, 0), g.at(0, y1, 0), normal=g.z, long=0)


def gables(k, f, w, d, out, eave, rise, wash, base=OAK, window=True, back=True, lit=0.6):
    """The triangles of plaster below a roof whose ridge runs along f.z."""
    l, r, b, t = out
    long = w + l + r
    top = lambda x: max(0.0, rise * (1 - abs(x - long / 2) / (long / 2)))
    for g in (f.on(-l, eave, t), f.on(w + r, eave, -d - b, turn=180))[: 2 if back else 1]:
        opening = [(long / 2, 1.1, 0.85, min(2.05, rise * 0.45))] if window else []
        k.frame_wall(g, long, rise, opening, base, wash, top=top, stud=0.95, lit=lit, shutters=0.0, rail=0.22)
        y = rise * 0.60
        half = long / 2 * (1 - 0.60)
        k.beam(g.at(long / 2 - half, y, 0.02), g.at(long / 2 + half, y, 0.02), 0.15, 0.16, base, chip=0, ends=False)


def brackets(k, f, xs, y, out, base=OAK, drop=0.95, awning=None):
    """Crooked knees under a jetty, in the frame of the wall that hangs out. Over an awning there is no room for the one at `awning`: it came
    through the canvas. It is made and taken back, so that all that comes after it asks for the same random numbers as before."""
    for x in xs:
        had = {name: (len(batch.p), len(batch.i)) for name, batch in k.batches.items()}
        k.knee(f.at(x, y - drop, -out - 0.02), f.at(x, y - 0.12, -0.12), base)
        if x == awning:
            for name, batch in k.batches.items():
                batch.cut(*had.get(name, (0, 0)))


def pound_house(k):
    """The chandlers keep their heavy pound here. A room of stone, an open floor on posts, and four floors
    of oak and tiles that lean out over it. It stands askew, so that one sees its gable and its long side
    at once from the gate."""
    w, d = 7.0, 7.2
    f = at(-4.0, 234.7, -28).on(-w / 2, 0, d / 2)
    r = k.r
    # The room of stone, by its corners from the front left.
    x0, x1, z0, z1 = 2.0, 6.4, -6.9, -3.0
    room = f.on(x0, 0, z1)
    long, deep = x1 - x0, z1 - z0
    for g, n, holes in ((room, long, [(1.5, 2.9, 0.0, 2.25)]), (f.on(x1, 0, z1, turn=90), deep, []), (f.on(x1, 0, z0, turn=180), long, [(1.2, 1.7, 1.5, 2.1)]),
                        (f.on(x0, 0, z0, turn=-90), deep, [(1.8, 2.3, 1.5, 2.1)])):
        k.panel(g, n, 3.4, holes, STONE, m=k.rubble, z=0.0, foot=-0.5)
        for hx0, hx1, hy0, hy1 in holes:
            k.beam(g.at(hx0 - 0.2, hy1 + 0.12, 0.02), g.at(hx1 + 0.2, hy1 + 0.12, 0.02), 0.2, 0.24, OAK, chip=0.02)
            if hy0 > 0:
                k.window(g, hx0, hx1, hy0, hy1, lit=True, deep=0.2)
            else:
                for i in range(5):
                    a = hx0 + (hx1 - hx0) * i / 5
                    k.plain(k.oak, g, (a + 0.005, a + (hx1 - hx0) / 5 - 0.005), (0.02, hy1), (-0.06, 0.02), BOARD * 0.6, spread=0.2)
                for y in (0.5, 1.7):
                    k.beam(g.at(hx0, y, 0.03), g.at(hx1, y, 0.03), 0.02, 0.07, IRON, chip=0, m=k.iron, ends=False)
        for a in np.arange(-0.02, 3.3, 0.36):
            q = 0.42 if round(a / 0.36) % 2 else 0.26
            k.block(g, (-0.03, q), (a, a + 0.35), (-0.2, 0.05), STONE * 1.06, 0.025, spread=0.08, skip="b")
    k.solid(f, (x0, x1), (z0, z1), (-0.3, 3.4))
    # Posts on stones, and what they bear.
    for x, z in ((0.2, -0.2), (2.4, -0.2), (4.6, -0.2), (w - 0.2, -0.2), (0.2, -3.6), (0.2, -d + 0.2), (w - 0.2, -3.0), (w - 0.2, -d + 0.2)):
        k.block(f, (x - 0.27, x + 0.27), (-0.3, 0.32 + r.uniform(-0.05, 0.05)), (z - 0.27, z + 0.27), STONE * 0.8, 0.03)
        k.post(f, x, z, (0.3, 3.2), 0.30, OAK, lean=0.03, chip=0.03, cut=1.2)
        k.solid(f, (x - 0.2, x + 0.2), (z - 0.2, z + 0.2), (-0.3, 3.2))
        for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if 0 < x + dx < w and -d < z + dz < 0.3:
                k.knee(f.at(x + dx * 0.12, 2.3, z + dz * 0.12), f.at(x + dx * 0.92, 3.12, z + dz * 0.92), OAK, 0.15, 0.17, bow=0.10)
    for z in (-0.2, -3.0, -d + 0.2):
        k.beam(f.at(-0.15, 3.24, z), f.at(w + 0.15, 3.24, z), 0.3, 0.3, OAK, chip=0.03, cut=1.6)
    for x in (0.2, w - 0.2):
        k.beam(f.at(x, 3.24, -d - 0.1), f.at(x, 3.24, 0.1), 0.28, 0.28, OAK, chip=0.03, cut=1.6)
    between_floors(k, f, w, d, 3.36, 3.66)
    for x in np.arange(0.5, w, 0.75):
        k.beam(f.at(x, 3.44, -d), f.at(x, 3.44, 0), 0.14, 0.16, OAK * 0.8, chip=0, ends=False)
    none, one, two, three = (0, 0, 0, 0), (0.55, 0.6, 0.2, 0.7), (0.9, 1.05, 0.35, 1.25), (1.15, 1.35, 0.45, 1.7)
    storey(k, f, w, d, 3.62, 2.75, one, none, CREAM, lit=0.5)
    storey(k, f, w, d, 6.56, 2.6, two, one, CREAM * 0.97, lit=0.45)
    storey(k, f, w, d, 9.35, 2.4, three, two, CREAM * 0.95, lit=0.4, stud=0.9)
    for out, y, back, drop, feet in ((one, 3.5, 0.95, 0.95, (0.5, 2.9, 5.2, 7.6)), (two, 6.42, 0.6, 0.85, (0.3, 3.0, 5.9, 8.6)), (three, 9.2, 0.5, 0.75, (0.3, 4.75, 9.2))):
        brackets(k, sides(f, w, d, out)["front"][0], feet, y, back, drop=drop)
        wall, n = sides(f, w, d, out)["right"]
        brackets(k, wall, (0.4, n / 2, n - 0.4), y, back * 0.8, drop=drop)
    eave, rise = 11.75, 6.2
    gables(k, f, w, d, three, eave, rise, CREAM * 0.94)
    x, z = (-three[0], w + three[1]), (-d - three[2], three[3])
    k.gable_roof(f, x, z, eave, rise, 0.45, 0.65, BROWN)
    half = (x[1] - x[0]) / 2
    slope = lambda y: half * (1 - (y - eave) / rise)
    mid = f.on((x[0] + x[1]) / 2, 0, 0)
    k.dormer(mid, slope, -1.1, 1.8, 1.45, y=eave + 0.8, side=1, base=MOSS, wash=CREAM * 0.9)
    k.dormer(mid, slope, -4.6, 1.6, 1.35, y=eave + 0.9, side=1, base=MOSS, wash=CREAM * 0.9)
    k.dormer(mid, slope, -2.6, 1.6, 1.3, y=eave + 0.9, side=-1, base=MOSS, wash=CREAM * 0.9)
    k.chimney(mid, 1.2, -5.6, (eave + rise - 2.4, eave + rise + 0.9))
    # The hoist in the gable, and a rope that comes down from it.
    peak = three[3]
    k.beam(mid.at(0, eave + rise - 1.35, peak - 0.4), mid.at(0, eave + rise - 1.35, peak + 1.4), 0.2, 0.22, OAK, chip=0.02)
    k.pulley(mid.on(0, eave + rise - 1.5, peak + 1.2, turn=90), 0.15, BOARD * 0.6)
    k.rope([mid.at(0.12, eave + rise - 1.7, peak + 1.2), mid.at(0.12, 4.6, peak + 1.2)], 0.018, HEMP)
    # The scales and the pound itself under the roof, and the counters of those who sell there.
    beam = f.on(1.15, 0, -1.7)
    k.rope([f.at(1.15, 3.1, -1.7), f.at(1.15, 2.35, -1.7)], 0.02, HEMP)
    k.beam(beam.at(-0.7, 2.33, 0), beam.at(0.7, 2.27, 0), 0.05, 0.08, IRON, m=k.iron, chip=0.01)
    for s, y in ((-0.65, 0.95), (0.65, 0.88)):
        for a in range(3):
            c = 2 * pi * a / 3
            k.rope([beam.at(s, 2.3, 0), beam.at(s + 0.28 * cos(c), y, 0.28 * sin(c))], 0.007, HEMP, 4)
        k.pan(beam.on(s, y - 0.06, 0), 0.31, 0.07, None)
        k.cake(beam.on(s, y, 0), 0.2, 0.16, WAX if s < 0 else vec(0.055, 0.055, 0.06))  # Wax, and lead against it.
    k.solid(beam, (-0.96, 0.96), (-0.32, 0.32), (0.7, 1.4))
    for x, kind in ((3.5, "tapers"), (5.7, "wax")):
        counter = f.on(x, 0, -0.75)
        k.table(counter, 1.85, 0.8, 0.88)
        goods(k, counter, 1.85, 0.8, 0.88, kind, lit=0.35)
        k.awning(f.on(x - 1.05, 0, -0.05), 2.1, 1.7, 3.1, 2.68, vec(0.72, 0.74, 0.78) * r.uniform(0.85, 1.05), poles=False)
        k.broach(f.at(x - 1.0, 2.72, -0.35), f.at(x + 1.0, 2.72, -0.35), 13, 0.46)
    k.broach(f.at(0.45, 2.72, -3.45), f.at(1.9, 2.72, -3.45), 8, 0.46)
    for x, z, rr in ((1.6, -6.3, 0.33), (1.6, -5.55, 0.30), (1.6, -4.85, 0.34)):
        k.barrel(f.on(x, 0, z), rr, 0.86, OAK * 1.1, full=TALLOW * 0.9 if rr < 0.33 else None)
    k.sign(f.on(4.6, 4.7, 0.76))
    for x in (2.4, w - 0.2):
        k.lamp(f.on(x, 3.0, 0.35), 0.2, strong=1.4)
    # A flight for the player and the cameras: the storeys stop them too.
    k.solid(f, (-0.55, w + 0.6), (-d - 0.2, 0.7), (3.5, 6.5))
    k.solid(f, (-1.0, w + 1.2), (-d - 0.4, 1.5), (6.5, eave + 1.0))


def goods(k, f, wide, deep, high, kind="tapers", lit=0):
    """What lies on a counter."""
    r = k.r
    x = -wide / 2 + 0.2
    while x < wide / 2 - 0.15:
        z = r.uniform(-deep * 0.18, deep * 0.18)
        pick = r.random()
        g = f.on(x, high, z, turn=r.uniform(0, 90))
        if kind == "wax" and pick < 0.65 or pick < 0.25:
            rr = r.uniform(0.11, 0.17)
            n = int(r.integers(1, 4))
            for j in range(n):
                k.cake(g.on(r.uniform(-0.01, 0.01), j * 0.10, 0), rr * (1 - 0.04 * j), 0.10, (WAX if r.random() < 0.6 else HONEY * 1.1))
            x += 2 * rr + 0.05
        elif pick < 0.42:
            # Church candles, too thick to hang.
            for j in range(3):
                k.candle(f.on(x + r.uniform(-0.05, 0.05), high, z + (j - 1) * 0.17), r.uniform(0.05, 0.075), r.uniform(0.2, 0.5), lit=r.random() < lit * 1.4)
            x += 0.24
        elif pick < 0.66:
            for j in range(5):
                k.candle(f.on(x + r.uniform(-0.09, 0.09), high, z + (j - 2) * 0.10), r.uniform(0.022, 0.04), r.uniform(0.14, 0.34), lit=r.random() < lit)
            x += 0.26
        else:
            # A bundle of tapers, tied and laid down.
            tone = (WAX if r.random() < 0.5 else TALLOW) * r.uniform(0.85, 1.05)
            k.bundle(f, x, high, deep, tone)
            x += 0.24


def row_north(k):
    """The nearer end of the chandlers' row stands on posts, so that people walk through below it."""
    f = at(-25.2, 244.2, 90)
    w, d = 7.3, 9.8
    r = k.r
    for i, x in enumerate((0.2, 2.5, 4.8, w - 0.2)):
        for j, z in enumerate((-0.2, -3.3, -6.5, -d + 0.2)):
            if j in (1, 2) and i in (1, 2) and not (i == 1 and j == 2):
                continue
            k.block(f, (x - 0.27, x + 0.27), (-0.3, 0.3 + r.uniform(-0.05, 0.05)), (z - 0.27, z + 0.27), STONE * 0.75, 0.03)
            k.post(f, x, z, (0.28, 3.1), 0.29, OAK, lean=0.03, chip=0.03, cut=1.2)
            k.solid(f, (x - 0.2, x + 0.2), (z - 0.2, z + 0.2), (-0.3, 3.1))
            for dx, dz in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 < x + dx < w and -d < z + dz < 0.3:
                    k.knee(f.at(x + dx * 0.12, 2.25, z + dz * 0.12), f.at(x + dx * 0.88, 3.02, z + dz * 0.88), OAK, 0.14, 0.16, bow=0.10)
    for z in (-0.2, -3.3, -6.5, -d + 0.2):
        k.beam(f.at(-0.15, 3.14, z), f.at(w + 0.15, 3.14, z), 0.28, 0.3, OAK, chip=0.03, cut=1.6)
    for x in np.arange(0.25, w, 0.68):
        k.beam(f.at(x, 3.36, -d), f.at(x, 3.36, 0), 0.14, 0.17, OAK * 0.8, chip=0, ends=False, cut=2.5)
    between_floors(k, f, w, d, 3.27, 3.6)
    one, two = (0.4, 0.4, 0.0, 0.55), (0.65, 0.65, 0.0, 1.05)
    storey(k, f, w, d, 3.55, 2.65, one, (0, 0, 0, 0), UMBER, lit=0.45)
    storey(k, f, w, d, 6.4, 2.5, two, one, UMBER * 1.06, lit=0.4)
    brackets(k, sides(f, w, d, one)["front"][0], (0.5, 2.9, 5.2, 7.6), 3.44, 0.7)
    brackets(k, sides(f, w, d, two)["front"][0], (0.3, 2.9, 5.7, 8.3), 6.28, 0.5, drop=0.8)
    eave, rise = 8.9, 5.2
    gables(k, f, w, d, two, eave, rise, UMBER * 1.02)
    x, z = (-two[0], w + two[1]), (-d - two[2], two[3])
    k.gable_roof(f, x, z, eave, rise, 0.4, 0.55, MOSS)
    half = (x[1] - x[0]) / 2
    slope = lambda y: half * (1 - (y - eave) / rise)
    k.dormer(f.on(w / 2, 0, 0), slope, -4.0, 1.5, 1.2, y=eave + 0.9, side=1, base=BROWN, wash=UMBER)
    k.dormer(f.on(w / 2, 0, 0), slope, -4.4, 1.5, 1.2, y=eave + 0.9, side=-1, base=BROWN, wash=UMBER)
    k.chimney(f, w / 2 - 1.2, -7.6, (eave + rise - 2.4, eave + rise + 0.8))
    k.solid(f, (-0.4, w + 0.4), (-d, 0.55), (3.45, 6.3))
    k.solid(f, (-0.65, w + 0.65), (-d, 1.05), (6.3, eave + 1.0))
    # Candles hang to dry between the posts, over the heads of those who pass.
    for z in (-1.4, -2.2, -4.6, -5.4):
        k.broach(f.at(0.5, 2.95, z), f.at(w - 0.5, 2.95, z), 26, 0.42)
    k.lamp(f.on(2.5, 2.95, 0.3), 0.2, strong=1.4)
    k.awning(f.on(0.1, 0, 0.0), 2.3, 1.5, 3.0, 2.64, vec(0.58, 0.58, 0.60), poles=False)
    k.sign(f.on(4.8, 4.5, 0.62))


def row_south(k):
    """The deeper end of the row. Its front is three open workshops, with fire in the middle one."""
    f = at(-28.6, 257.4, 90)
    w, d = 11.4, 9.9
    r = k.r
    back = -2.6
    bays = ((0.35, 3.75), (4.05, 7.35), (7.65, 11.05))
    # Walls of stone round the closed part, and between the workshops.
    for g, n, foot in ((f.on(w, 0, 0, turn=90), d, -1.3), (f.on(w, 0, -d, turn=180), w, -1.3), (f.on(0, 0, -d, turn=-90), d, -1.3)):
        holes = [(1.6, 2.2, 1.3, 2.0), (n - 3.4, n - 2.5, 1.3, 2.1)]
        k.panel(g, n, 3.25, holes, STONE * 0.8, m=k.rubble, z=0.0, foot=foot)
        for h in holes:
            k.window(g, *h, lit=r.random() < 0.6, deep=0.2)
    k.panel(f.on(0, 0, back), w, 3.25, (), UMBER * 0.42, z=0.0)
    k.solid(f, (0, w), (-d, back), (-1.3, 3.4))
    for x0, x1 in ((0.0, 0.35), (3.75, 4.05), (7.35, 7.65), (11.05, 11.4)):
        for z0, z1, base in ((back, -0.9, STONE * 0.62), (-0.9, 0.0, STONE * 0.85)):
            y = -0.4
            while y < 3.0:
                h = min(r.uniform(0.3, 0.45), 3.02 - y)
                # At either end the first of them stand out of the wall, as its corner stones, and those
                # behind lie in it. In the plane of the wall the two would flicker.
                out = 0.03 if z1 == 0.0 else -0.03
                left, right = x0 - out * (x0 == 0.0), x1 + out * (x1 == w)
                # They reach into each other, or one would see through the joints from close by.
                k.block(f, (left, right), (y, y + h + 0.016), (z0 + 0.003, z1 - 0.003 + r.uniform(-0.012, 0.012)), base, 0.022, spread=0.14, skip="" if z1 == 0.0 else "b")
                y += h
        k.solid(f, (x0, x1), (back, 0.0), (-0.4, 3.05))
    for a, b in ((-0.03, 0.0), (w, w + 0.03)):
        k.stone.quad(f.at(a, -0.4, -0.895), f.at(b, -0.4, -0.895), f.at(b, 3.02, -0.895), f.at(a, 3.02, -0.895), normal=-f.z)
    k.beam(f.at(-0.1, 3.2, -0.2), f.at(w + 0.1, 3.2, -0.2), 0.34, 0.34, OAK, chip=0.03, cut=1.6)
    between_floors(k, f, w, d, 3.2, 3.6, BOARD * 0.28)
    for x in np.arange(0.4, w, 0.62):
        k.beam(f.at(x, 3.28, back), f.at(x, 3.28, 0), 0.13, 0.17, OAK * 0.6, chip=0, ends=False)
    # The floor in there is the ground, black with grease.
    k.tint(k.stone, STONE * 0.34, 0.05)
    k.stone.quad(f.at(0, 0.03, back), f.at(w, 0.03, back), f.at(w, 0.03, 0), f.at(0, 0.03, 0), normal=UP)
    for n, (x0, x1) in enumerate(bays):
        mid, wide = (x0 + x1) / 2, x1 - x0
        for y in (1.15, 1.7, 2.25):
            k.beam(f.at(x0, y, back + 0.17), f.at(x1, y, back + 0.17), 0.32, 0.045, OAK, chip=0.006, ends=False)
            x = x0 + 0.18
            while x < x1 - 0.15:
                if r.random() < 0.55:
                    k.candle(f.on(x, y + 0.022, back + 0.17), r.uniform(0.03, 0.055), r.uniform(0.16, 0.36), n=5, wick=False)
                    x += 0.13
                else:
                    rr = r.uniform(0.09, 0.13)
                    k.cake(f.on(x + rr, y + 0.022, back + 0.17), rr, r.uniform(0.09, 0.2), WAX if r.random() < 0.7 else HONEY)
                    x += 2 * rr + 0.05
        for z in (-1.0, -1.45):
            k.broach(f.at(x0 + 0.05, 2.86, z), f.at(x1 - 0.05, 2.86, z), int(wide / 0.105), r.uniform(0.5, 0.7), 0.016)
        k.broach(f.at(x0 + 0.05, 2.8, -0.25), f.at(x1 - 0.05, 2.8, -0.25), int(wide / 0.16), 0.62, 0.021)
        if n == 1:
            k.hearth(f.on(mid + 0.2, 0, -1.35), 1.6, 1.15, 0.6, 0.46, HONEY * 1.1)
        else:
            g = f.on(mid + (0.35 if n else -0.35), 0, -0.55)
            k.table(g, 2.2, 0.8, 0.86)
            goods(k, g, 2.2, 0.8, 0.86, "wax" if n else "tapers", lit=0.4)
            k.barrel(f.on(x1 - 0.45 if n else x0 + 0.45, 0, -1.7), 0.32, 0.84, OAK * 1.1, full=TALLOW * 0.85)
    for x, wide, tone in ((0.1, 3.8, vec(0.62, 0.64, 0.66)), (4.0, 3.5, vec(0.46, 0.44, 0.43)), (7.6, 3.75, vec(0.70, 0.72, 0.76))):
        k.awning(f.on(x, 0, 0.0), wide, 1.75, 3.28, 2.66, tone, poles=False, torn=0.10)
    one, two, three = (0.0, 0.0, 0.0, 0.75), (0.25, 0.25, 0.0, 1.2), (0.4, 0.4, 0.0, 1.55)
    storey(k, f, w, d, 3.55, 2.7, one, (0, 0, 0, 0), ASH, lit=0.5, stud=0.95)
    storey(k, f, w, d, 6.45, 2.6, two, one, ASH * vec(1.04, 1.0, 0.94), lit=0.4, stud=0.95)
    storey(k, f, w, d, 9.25, 2.4, three, two, ASH * vec(1.0, 0.97, 0.9), lit=0.35)
    brackets(k, sides(f, w, d, one)["front"][0], (0.2, 3.9, 7.5, 11.2), 3.44, 0.9, drop=0.7)
    brackets(k, sides(f, w, d, two)["front"][0], (0.4, 4.1, 7.8, 11.5), 6.34, 0.45, drop=0.8)
    # The ridge runs along the street, so the long eaves look over the square, with a gable across.
    brackets(k, sides(f, w, d, three)["front"][0], (0.4, 6.1, 11.7), 9.1, 0.35, drop=0.7)
    eave, rise = 11.65, 5.0
    side = f.on(w, 0, 0, turn=90)
    span, long = d + three[3], w + three[0] + three[1]
    g = side.on(-three[3], 0, three[1])
    k.gable_roof(g, (0, span), (-long, 0), eave, rise, 0.45, 0.45, BROWN * 0.95)
    top = lambda x: max(0.0, rise * (1 - abs(x - span / 2) / (span / 2)))
    for h in (g.on(0, eave, 0), g.on(span, eave, -long, turn=180)):
        k.frame_wall(h, span, rise, [(span / 2, 1.0, 0.9, 2.0)], OAK, ASH * 0.95, top=top, lit=0.5, shutters=0, rail=0.22)
    slope = lambda y: (span / 2) * (1 - (y - eave) / rise)
    mid = g.on(span / 2, 0, 0)
    for u, wide in ((-2.7, 1.7), (-9.4, 1.6)):
        k.dormer(mid, slope, u, wide, 1.3, y=eave + 0.75, side=-1, base=MOSS, wash=ASH)
    k.dormer(mid, slope, -6.0, 3.1, 1.75, y=eave + 0.15, side=-1, base=BROWN, wash=ASH * vec(1.05, 1.0, 0.92))
    k.chimney(g, span / 2 + 0.5, -4.0, (eave + rise - 1.2, eave + rise + 1.2), 1.1, 0.7)
    k.chimney(g, span / 2 + 0.6, -8.4, (eave + rise - 1.2, eave + rise + 0.9))
    k.solid(f, (0, w), (-d, 0.75), (3.4, 6.4))
    k.solid(f, (-0.35, w + 0.35), (-d, 1.4), (6.4, eave + 1.0))
    k.sign(f.on(3.9, 5.2, 0.86))
    k.lamp(f.on(7.5, 3.1, 0.35), 0.2, strong=1.4)


def bridge(k):
    """From the second floor of the row to the second floor of the pound-house. The rail is what carries it."""
    y = 6.5
    f = at(-24.6, 237.6, 7.64)
    long = 16.5
    r = k.r
    half = 0.82
    for s in (-half, half):
        for u0, u1 in ((0, 4.9), (4.9, 9.8), (9.8, long)):
            k.beam(f.at(u0, y - 0.2, s), f.at(u1, y - 0.2, s), 0.22, 0.34, OAK, chip=0.02, cut=1.6)
            k.beam(f.at(u0, y + 1.12, s), f.at(u1, y + 1.12, s), 0.14, 0.15, OAK, chip=0.014, cut=1.6)
        n = 9
        for i in range(n + 1):
            u = 0.1 + (long - 0.2) * i / n
            k.beam(f.at(u, y - 0.05, s), f.at(u, y + 1.1, s), 0.12, 0.12, OAK, up=f.z, chip=0.01, ends=False)
            if i < n:
                v = 0.1 + (long - 0.2) * (i + 1) / n
                k.beam(f.at(u, y + 0.02, s), f.at(v, y + 1.05, s), 0.09, 0.09, OAK, up=f.z, chip=0, ends=False)
                k.beam(f.at(v, y + 0.02, s), f.at(u, y + 1.05, s), 0.09, 0.09, OAK, up=f.z, chip=0, ends=False)
    x = 0.0
    while x < long - 0.05:
        wide = min(r.uniform(0.2, 0.32), long - x)
        k.beam(f.at(x + wide / 2, y - 0.0, -half - 0.12), f.at(x + wide / 2, y + 0.0, half + 0.12), wide - 0.012, 0.05, BOARD * 0.75, chip=0)
        x += wide
    # The trestle beside the way to the great stair.
    u = 2.9
    for s in (-half, half):
        k.block(f, (u - 0.3, u + 0.3), (-0.3, 0.3), (s * 1.25 - 0.28, s * 1.25 + 0.28), STONE * 0.8, 0.03)
        k.beam(f.at(u, 0.28, s * 1.25), f.at(u, y - 0.6, s), 0.28, 0.28, OAK, up=f.z, chip=0.03, cut=1.4)
        k.solid(f, (u - 0.22, u + 0.22), (s * 1.25 - 0.22, s * 1.25 + 0.22), (-0.3, 3.0))
        for way in (-1, 1):
            k.knee(f.at(u + way * 0.1, y - 2.1, s * 1.06), f.at(u + way * 1.9, y - 0.4, s), OAK, 0.17, 0.19, bow=0.14)
    k.beam(f.at(u, y - 0.48, -half - 0.35), f.at(u, y - 0.48, half + 0.35), 0.28, 0.26, OAK, chip=0.02)
    for y0, y1 in ((3.1, y - 0.7), ):
        k.beam(f.at(u, y0, -half * 1.12), f.at(u, y1, half * 1.02), 0.13, 0.13, OAK, up=f.x, chip=0)
        k.beam(f.at(u, y0, half * 1.12), f.at(u, y1, -half * 1.02), 0.13, 0.13, OAK, up=f.x, chip=0)
    k.beam(f.at(u, 3.0, -half * 1.2), f.at(u, 3.0, half * 1.2), 0.16, 0.18, OAK, chip=0.01)
    k.solid(f, (0, long), (-half - 0.1, half + 0.1), (y - 0.4, y + 0.03))
    for s in (-half, half):
        k.solid(f, (0, long), (s - 0.08, s + 0.08), (y, y + 1.2))
    k.lamp(f.on(8.6, y - 0.35, 0.95), 0.2, strong=0)  # Too high to light the street.
    # Skeins of wicking hang over the rail to dry.
    for u, wide in ((5.2, 0.5), (6.3, 0.35), (9.6, 0.6)):
        for i in range(int(wide / 0.045)):
            p = f.at(u + i * 0.045, y + 1.2, half + 0.09)
            k.rope([p, p - UP * r.uniform(0.75, 0.95)], 0.012, TALLOW * r.uniform(0.75, 0.95), 4)


def build(k):
    pound_house(k)
    row_north(k)
    row_south(k)
    bridge(k)
