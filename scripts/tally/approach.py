"""The way in from the Wool Gate, by who has a house there: the inn for those who come with the pack trains, the
eaves under which a widow dries the candles she has dipped, a wing of the mill that the miller mends, and what
stands on the ground before them.

Each piece is made once for the house, which holds in both cities, and once for the ground of each city. Nothing
stands by the walls, for people walk close along them.
"""
from math import cos, pi, sin

import numpy as np

from frame import OLD
from kit import UP, Frame, Mason, Side, unit, vec
from square import LINEN, SACKING, bundle

HEMP = vec(0.30, 0.22, 0.145)
# What the pictures of canvas and plaster have for a mean, as in `fronts.py`.
CANVAS, PLASTER = vec(0.37, 0.254, 0.104), vec(0.378, 0.306, 0.182)
# Tallow is paler than wax. Any lighter, and it shines in the shade.
TALLOW = vec(0.62, 0.50, 0.31)
MADDER, UNDYED, WOAD = vec(0.175, 0.062, 0.048), vec(0.30, 0.265, 0.205), vec(0.085, 0.100, 0.120)
WING = vec(0.33, 0.29, 0.21)
STRAW = vec(0.52, 0.38, 0.17)
FLEECE = vec(0.46, 0.40, 0.30)
# Lumens of a lantern of horn.
LAMP = 90000.0


def stops(k, s, u, d, low, high):
    """What stops a body: an upright box by the wall, which the net that people walk on does not know of yet."""
    ring = [s.at(a, 0, b) for a, b in ((u[0], d[0]), (u[1], d[0]), (u[1], d[1]), (u[0], d[1]))]
    k.told.append(("later", low, high, *(e for q in ring for e in (q[0], q[2]))))


def lamp(k, at, share=1.0):
    """A lantern that hangs by `at`, and its light."""
    f = Frame()
    f.o = np.asarray(at, float)
    k.lantern(f, 0.15)
    k.told.append(("light", *(f.o - UP * 0.42), LAMP * share))


def drape(k, side, u, y, wide, down, dye, r):
    """A blanket that airs over a rail, with its hem on both sides."""
    m = max(3, round(wide / 0.16))
    phase = r.uniform(0, 6)
    wave = lambda i, t: 0.030 * t * sin(2.1 * i + phase)
    for way in (1, -1):
        long = down * (1.0 if way > 0 else 0.7)
        for i in range(m):
            q = [(i, 0.0), (i + 1, 0.0), (i + 1, 1.0), (i, 1.0)]
            # In triangles, for both sides of the cloth have to bend along the same line.
            for face, part in ((face, part) for face in (1, -1) for part in (q[:3], [q[0], *q[2:]])):
                k.cloth.brush, k.cloth.shift = dye / CANVAS, np.zeros(2)
                k.cloth.face([side.at(u + wide * a / m, y - long * t * (1 + 0.03 * sin(a + phase)), way * (0.075 + wave(a, t)) + 0.003 * face * way) for a, t in part],
                             side.out * way * face, [(wide * a / m, -long * t) for a, t in part], tones=[(1.0 if way > 0 else 0.6) * (0.92 + 0.12 * sin(2.1 * a + phase)) for a, t in part])
    k.cloth.quad(side.at(u, y + 0.004, -0.078), side.at(u + wide, y + 0.004, -0.078), side.at(u + wide, y + 0.004, 0.078), side.at(u, y + 0.004, 0.078), normal=UP)


def rail(k, wood, side, u, y, tone, step=0.27):
    """A rail with balusters, which is seen from both sides."""
    for high, wide in ((0.98, 0.12), (0.12, 0.10)):
        k.beam(side.at(u[0], y + high, 0), side.at(u[1], y + high, 0), 0.10, wide, tone(), chip=0, ends=False)
    n = max(2, round((u[1] - u[0]) / step))
    for i in range(1, n):
        x = u[0] + (u[1] - u[0]) * i / n
        k.beam(side.at(x, y + 0.16, 0), side.at(x, y + 0.94, 0), 0.06, 0.045, tone(), up=side.out, chip=0, ends=False)


def chamber(k, wood, s, u, foot, tone, ajar=False):
    """The door of a chamber, out to the gallery."""
    f = s.frame(u, foot, 0)
    for x in (-0.46, 0.46):
        k.plain(k.oak, f, (x - 0.06, x + 0.06), (0, 1.92), (0, 0.10), tone() * 1.1, skip="bd")
    k.plain(k.oak, f, (-0.56, 0.56), (1.86, 2.0), (0, 0.12), tone() * 1.1, skip="b", grain=0)
    k.plain(k.dark, f, (-0.40, 0.40), (0, 1.86), (0.0, 0.02), (0.10, 0.085, 0.07), skip="lrdub")
    if ajar:
        wood.shutter(s, u - 0.40, foot + 0.02, 0.78, 1.84, -1, 62, OLD * 0.5)
        return
    for i in range(4):
        k.plain(k.oak, f, (-0.39 + 0.195 * i + 0.004, -0.39 + 0.195 * (i + 1) - 0.004), (0.02, 1.85), (0.02, 0.06), tone(), spread=0.2, skip="bdu")
    for y in (0.35, 1.45):
        k.plain(k.oak, f, (-0.37, 0.37), (y, y + 0.11), (0.06, 0.085), tone() * 0.8, skip="b", grain=0)


def inn(k, h, city, r):
    """The inn by the gate. A gallery runs before its chambers: broad and on posts towards the gate, where those who
    wait stand dry under it, and narrow on knees where the carts turn. A bush hangs out on a pole, as it does
    before every house that sells ale."""
    from fronts import BEHIND, Framer

    s, wood = h.side, Framer(k, Mason(k), True)
    west, turn, east = -h.wide / 2, -1.15, 5.2
    broad, slim = 2.28, 1.32
    # The wall towards the gate, from the corner where the two meet.
    gate, deep = Side(s.at(west, 0, 0), -s.out, -s.along), h.deep - 0.12
    deck = max(3.32, h.under["reach"] + 2.62 + 0.44)
    posts = (west + 0.14, -5.6, -3.6, turn - 0.1)
    oak = OLD * 0.56
    tone = lambda: oak * r.uniform(0.85, 1.13)
    beam = lambda a, b, w, t, up=UP, **m: k.beam(a, b, w, t, tone(), up=up, chip=0.014, **m)
    if city:
        for u in posts:
            g = h.land(u, broad - 0.13, city)
            k.plain(k.cut, s.frame(u, g, broad - 0.13), (-0.21, 0.21), (-0.25, 0.16), (-0.21, 0.21), vec(0.62, 0.52, 0.40), skip="d")
            beam(s.at(u, g + 0.14, broad - 0.13), s.at(u, deck - 0.42, broad - 0.13), 0.22, 0.22, s.out)
            stops(k, s, (u - 0.21, u + 0.21), (broad - 0.34, broad + 0.08), g - 0.3, deck - 0.4)
        return
    # The floor and what carries it.
    for a, b, d in ((west, turn, broad), (turn, east, slim)):
        cuts = np.linspace(a, b, 4)
        for p, q in zip(cuts, cuts[1:]):
            for y, way, shade in ((deck, UP, 0.9), (deck - 0.045, -UP, 0.5)):
                k.tint(k.oak, oak * shade, 0.08)
                k.oak.quad(s.at(p, y, 0), s.at(q, y, 0), s.at(q, y, d), s.at(p, y, d), normal=way)
        n = round((b - a) / 0.72)
        for i in range(n + 1):
            u = a + 0.09 + (b - a - 0.18) * i / n
            beam(s.at(u, deck - 0.12, 0), s.at(u, deck - 0.12, d + 0.10), 0.12, 0.15)
        # The edge of the boards.
        k.plain(k.oak, s.frame(0, deck, d), (a, b), (-0.05, 0.0), (0, 0.02), tone(), skip="b", grain=0)
    beam(s.at(west - 0.08, deck - 0.31, broad - 0.13), s.at(turn + 0.08, deck - 0.31, broad - 0.13), 0.20, 0.23)
    beam(s.at(turn, deck - 0.31, slim - 0.10), s.at(east + 0.05, deck - 0.31, slim - 0.10), 0.16, 0.20)
    for u in (0.55, 2.6, east - 0.12):
        wood.knee(s, u, deck - 0.40, slim - 0.12, 0.42, oak)
    # And round the corner, on knees all the way.
    cuts = np.linspace(-broad, deep, 5)
    for p, q in zip(cuts, cuts[1:]):
        for y, way, shade in ((deck, UP, 0.9), (deck - 0.045, -UP, 0.5)):
            k.tint(k.oak, oak * shade, 0.08)
            k.oak.quad(gate.at(p, y, 0), gate.at(q, y, 0), gate.at(q, y, slim), gate.at(p, y, slim), normal=way)
    for u in np.linspace(-broad + 0.1, deep - 0.1, 15):
        beam(gate.at(u, deck - 0.12, 0 if u > 0 else -0.3), gate.at(u, deck - 0.12, slim + 0.10), 0.12, 0.15)
    k.plain(k.oak, gate.frame(0, deck, slim), (-broad, deep), (-0.05, 0.0), (0, 0.02), tone(), skip="b", grain=0)
    beam(gate.at(-broad - 0.05, deck - 0.31, slim - 0.10), gate.at(deep + 0.05, deck - 0.31, slim - 0.10), 0.16, 0.20)
    beam(gate.at(-broad + 0.13, deck - 0.31, -0.2), gate.at(-broad + 0.13, deck - 0.31, slim), 0.18, 0.22)
    for u in (0.25, 2.2, 5.4, deep - 0.12):
        wood.knee(gate, u, deck - 0.40, slim - 0.12, 0.42, oak)
    for u in posts:
        for way in (-1, 1):
            if west < u + way * 0.5 < turn:
                beam(s.at(u + way * 0.08, deck - 0.95, broad - 0.13), s.at(u + way * 0.55, deck - 0.44, broad - 0.13), 0.11, 0.13, s.out, ends=False)
    # The roof goes on from that of the house, over the gallery.
    slope = h.rise / (h.deep / 2)
    top = h.eave + 0.8 * slope + 0.10
    fall = (top - (h.eave - 0.42)) / (broad + 0.42 + 0.8)
    line = lambda d: top - fall * (d + 0.8)
    # From here up the posts and the rails.
    head = lambda d: line(d) - 0.20
    for u in posts:
        beam(s.at(u, deck, broad - 0.13), s.at(u, head(broad - 0.13), broad - 0.13), 0.17, 0.17, s.out)
    for u in (0.5, 2.8, east - 0.1):
        beam(s.at(u, deck, slim - 0.10), s.at(u, head(slim - 0.10), slim - 0.10), 0.15, 0.15, s.out)
    for a, b, d in ((west - 0.1, turn + 0.1, broad - 0.13), (turn, east + 0.05, slim - 0.10)):
        beam(s.at(a, head(d) + 0.02, d), s.at(b, head(d) + 0.02, d), 0.16, 0.18)
        for u in [v for v in (*posts, 0.5, 2.8, east - 0.1) if a <= v <= b]:
            for way in (-1, 1):
                if a < u + way * 0.5 < b:
                    beam(s.at(u + way * 0.06, head(d) - 0.62, d), s.at(u + way * 0.50, head(d) - 0.08, d), 0.10, 0.12, s.out, ends=False)
    rail(k, wood, s.moved(broad - 0.13), (west + 0.14, turn - 0.1), deck, tone)
    rail(k, wood, s.moved(slim - 0.10), (turn, east - 0.1), deck, tone)
    for u, a, b in ((turn - 0.1, slim - 0.10, broad - 0.13), (east - 0.1, 0.05, slim - 0.10)):
        rail(k, wood, Side(s.at(u, 0, 0), s.out, s.along), (a, b), deck, tone)
    # The rails round the corner, their posts, and a roof that leans on the gable.
    rail(k, wood, gate.moved(slim - 0.10), (-broad + 0.13, deep - 0.1), deck, tone)
    rail(k, wood, Side(gate.at(-broad + 0.13, 0, 0), gate.out, gate.along), (0.14, slim - 0.10), deck, tone)
    rail(k, wood, Side(gate.at(deep - 0.1, 0, 0), gate.out, gate.along), (0.05, slim - 0.10), deck, tone)
    lean = lambda d: h.eave - 0.55 - 0.34 * d
    for u in (-broad + 0.13, 1.1, 4.1, deep - 0.1):
        beam(gate.at(u, deck, slim - 0.10), gate.at(u, lean(slim - 0.10) - 0.20, slim - 0.10), 0.15, 0.15, gate.out)
        for way in (-1, 1):
            if -broad < u + way * 0.5 < deep:
                beam(gate.at(u + way * 0.06, lean(slim) - 0.80, slim - 0.10), gate.at(u + way * 0.48, lean(slim) - 0.26, slim - 0.10), 0.10, 0.12, gate.out, ends=False)
    beam(gate.at(-broad, lean(slim - 0.10) - 0.18, slim - 0.10), gate.at(deep, lean(slim - 0.10) - 0.18, slim - 0.10), 0.16, 0.18)
    a, b, d = -broad - 0.25, deep + 0.28, slim + 0.38
    wood.slope(gate.at(a, lean(d), d), gate.at(b, lean(d), d), gate.at(b, lean(0.0), 0.0), gate.at(a, lean(0.0), 0.0), sag=0.04, step=1.5, rolls=0.45, base=vec(0.95, 0.94, 0.93), seed=int(r.integers(90)), verge="lr")
    for u in (2.35, 6.3):
        chamber(k, wood, gate, u, deck, tone)
    drape(k, gate.moved(slim - 0.10), 4.75, deck + 1.045, 1.0, 0.75, UNDYED, r)
    tiles = vec(1, 1, 1)
    for a, b, d, verge in ((west - 0.34, turn + 0.28, broad + 0.42, "lr"), (turn + 0.28, east + 0.35, slim + 0.42, "r")):
        wood.slope(s.at(a, line(d), d), s.at(b, line(d), d), s.at(b, top, -0.8), s.at(a, top, -0.8), sag=0.05, step=1.5, rolls=0.45, base=tiles, seed=int(r.integers(90)), verge=verge)
        h.tents.append((a, b, (a + b) / 2, BEHIND, d + 0.05, line(d / 2), 0.0))
        up = s.way(0, fall, -1)
        wood.rafters(s.at(a, line(d), d), s.at(b, line(d), d), up, 1.4, 0.85, base=oak * 0.8)
    # What closes the gap between the two roofs at both ends.
    old = lambda d: h.eave - d * slope
    for u, way, d in ((west - 0.30, -1, broad + 0.38), (east + 0.31, 1, slim + 0.38)):
        k.tint(k.oak, oak * 0.7, 0.05)
        q = [(-0.75, line(-0.75) - 0.08), (0.52, old(0.52) - 0.05), (d, line(d) - 0.08)]
        k.oak.face([s.at(u, y, e) for e, y in q], s.along * way, [(e, -y) for e, y in q])
    for u, ajar in ((-6.65, False), (-1.75, True), (2.15, False)):
        chamber(k, wood, s, u, deck, tone, ajar)
    # Bedding over the rail.
    for u, wide, down, dye, d in ((-5.15, 1.05, 0.80, MADDER, broad - 0.13), (-3.2, 0.85, 0.70, UNDYED, broad - 0.13), (1.05, 1.15, 0.78, WOAD, slim - 0.10)):
        drape(k, s.moved(d), u, deck + 1.045, wide, down, dye, r)
    # The pole of the ale house, with its bush.
    root, tip = s.at(turn - 0.1, deck + 1.55, broad - 0.1), s.at(turn + 0.5, deck + 2.25, broad + 2.6)
    k.pole(root - (tip - root) * 0.12, tip, 0.055, oak * 0.9, n=6, thin=0.7)
    k.rope([s.at(turn - 0.1, head(broad - 0.13) - 0.1, broad - 0.13), root + (tip - root) * 0.72], 0.014, base=HEMP, n=4)
    middle = root + (tip - root) * 0.93 - UP * 0.42
    for i in range(70):
        a, t = r.uniform(0, 2 * pi), r.uniform(-1, 1)
        way = unit(vec(cos(a) * (1 - t * t) ** 0.5, t, sin(a) * (1 - t * t) ** 0.5))
        p = middle + way * vec(0.30, 0.34, 0.30) * r.uniform(0.55, 1.0)
        x = unit(np.cross(way, UP + way * 0.1 + s.along * r.uniform(-1, 1))) * 0.085
        y = unit(np.cross(x, way) + way * r.uniform(-0.4, 0.4)) * 0.13
        k.cloth.brush = vec(0.075, 0.088, 0.038) * r.uniform(0.6, 1.3) / CANVAS
        k.cloth.face([p - x - y, p + x - y, p + x * 0.6 + y, p - x * 0.6 + y], way, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
        k.cloth.face([p - x - y, p + x - y, p + x * 0.6 + y, p - x * 0.6 + y], -way, [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
    k.pole(middle + UP * 0.2, middle + UP * 0.44, 0.03, HEMP, k.rope_batch, 5, 1.0)
    lamp(k, s.at(turn + 2.0, deck - 0.20, slim - 0.30), 1.0)


def head(k, wood, h, p, face, box, c, half, deep, top, r):
    """The gable over a broad bay, which goes back into the roof of the house, and the lantern that hangs under its
    brow. It is the first to be lit on the road and the last to go out."""
    s = h.side
    out = float((face.o - s.o) @ s.out)
    rise = half * 1.02
    peak = top + rise
    k.plaster.brush, k.plaster.shift = p.lime, r.uniform(0, 1, 2)
    k.plaster.face([box.at(c - half, top, -0.05), box.at(c + half, top, -0.05), box.at(c, peak, -0.05)], s.out, [(-half, 0), (half, 0), (0, -rise)], tones=[0.85, 0.85, 1.0])
    for t in (0.0, -0.40, 0.40):
        wood.stud(box, c + half * t, (top, top + rise * (1 - abs(t)) + 0.04), 0.15, 0.14, p.oak)
    for way in (-1, 1):
        wood.brace(box, (c + way * half * 0.72, top + 0.10), (c + way * 0.05, top + rise * 0.62), 0.14, 0.12, p.oak, -0.01)
    wood.rail(box, (c - half - 0.05, c + half + 0.05), top + 0.06, 0.22, 0.20, p.oak, 0.02)
    # Where the ridge meets the old roof.
    slope = h.rise / (h.deep / 2)
    back = -(peak - h.eave - 0.02) / slope - out - 0.15
    near, e = deep + 0.42, half + 0.30
    low = top - 0.30 * rise / half
    for way, verge in ((-1, "l"), (1, "l")):
        wood.slope(face.at(c + way * e, low, near), face.at(c + way * e, low, 0.10), face.at(c, peak + 0.05, back), face.at(c, peak + 0.05, near), sag=0.02, step=1.6, rolls=0.6, base=p.tiles, seed=int(r.integers(90)), verge=verge)
        wood.brace(box.moved(0.34), (c + way * e, low - 0.06), (c, peak - 0.05), 0.22, 0.06, p.oak * 0.85)
    wood.ridge(face.at(c, peak + 0.07, near), face.at(c, peak + 0.07, back), sag=0.01, base=p.tiles, piece=(0.8, 0.95), sides=3)
    k.pole(box.at(c, peak - 0.55, 0.0), box.at(c, peak - 0.50, 0.62), 0.035, p.oak, n=5)
    lamp(k, box.at(c, peak - 0.52, 0.55), 1.2)


def candles(k, a, b, step, long, r):
    """Candles that hang by their wicks from a rod, from `a` to `b`."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(1, int(np.linalg.norm(b - a) / step))
    way = unit(b - a)
    out = np.cross(way, UP)
    k.pole(a, b, 0.012, OLD * 0.5, k.oak, 3, 1.0, ends=False)
    for i in range(n):
        p = a + (b - a) * (i + 0.5) / n + way * r.uniform(-0.012, 0.012)
        deep, thick = long * r.uniform(0.9, 1.05), r.uniform(0.019, 0.024)
        ring = [(way * cos(t) + out * sin(t)) for t in (0.5, 0.5 + 2 * pi / 3, 0.5 + 4 * pi / 3)]
        k.plaster.brush = TALLOW * r.uniform(0.88, 1.06) / PLASTER
        for e, f in zip(ring, ring[1:] + ring[:1]):
            q = [p + e * thick * 0.55 - UP * 0.05, p + f * thick * 0.55 - UP * 0.05, p + f * thick * 1.15 - UP * (0.05 + deep), p + e * thick * 1.15 - UP * (0.05 + deep)]
            k.plaster.face(q, e + f, [(0, 0), (0.03, 0), (0.03, 0.3), (0, 0.3)], normals=[e, f, f, e])


def dipper(k, h, city, r):
    """The house of a woman who dips candles. The roof goes on down over her wall towards the gate, and under it hang
    more candles than she can count, row behind row. Below stand the racks with those of today, and the tub."""
    from fronts import BEHIND, Framer

    s, wood = h.side, Framer(k, Mason(k), True)
    oak = OLD * 0.52
    tone = lambda: oak * r.uniform(0.85, 1.13)
    a, b, deep = -4.75, 6.12, 1.55
    if city:
        ground = lambda u: h.foot(u, city)
        for u, v in ((-4.05, -2.92), (-0.88, 1.68), (3.02, 5.88)):
            g = min(ground(u), ground(v)) - 0.02
            ends = np.linspace(u + 0.04, v - 0.04, 3 if v - u > 2 else 2)
            for x in ends:
                for d in (0.10, 0.54):
                    k.beam(s.at(x, g, d), s.at(x, g + 1.78, d), 0.07, 0.07, tone(), up=s.out, chip=0)
                k.beam(s.at(x, g + 0.22, 0.10), s.at(x, g + 0.22, 0.54), 0.05, 0.06, tone(), chip=0, ends=False)
            for y in (0.66, 1.18, 1.70):
                for d in (0.10, 0.54):
                    k.beam(s.at(u, g + y, d), s.at(v, g + y, d), 0.045, 0.06, tone(), chip=0)
                for x in np.arange(u + 0.10, v - 0.06, 0.105):
                    if r.random() < 0.9:
                        candles(k, s.at(x, g + y + 0.045, 0.06), s.at(x, g + y + 0.045, 0.60), 0.13, 0.32, r)
            stops(k, s, (u, v), (0.04, 0.60), g - 0.3, g + 1.80)
        g = ground(2.36) - 0.02
        k.barrel(s.frame(2.36, g, 0.38), 0.33, 0.66, OLD * 0.6, full=TALLOW * 1.5, n=12, solid=False)
        stops(k, s, (2.03, 2.69), (0.05, 0.71), g - 0.3, g + 0.66)
        return
    slope = h.rise / (h.deep / 2)
    top = h.eave + 0.8 * slope + 0.10
    low = h.street.bank + 2.60 + 0.16
    fall = (top - low) / (deep + 0.8)
    line = lambda d: top - fall * (d + 0.8)
    wood.slope(s.at(a, low, deep), s.at(b, low, deep), s.at(b, top, -0.8), s.at(a, top, -0.8), sag=0.05, step=1.5, rolls=0.45, base=vec(0.96, 0.95, 0.94), seed=int(r.integers(90)), verge="lr")
    h.tents.append((a, b, (a + b) / 2, BEHIND, deep + 0.05, line(deep / 2), 0.0))
    old = lambda d: h.eave - d * slope
    for u, way in ((a + 0.04, -1), (b - 0.04, 1)):
        k.tint(k.oak, oak * 0.7, 0.05)
        q = [(-0.75, line(-0.75) - 0.08), (0.0, h.eave - 0.05), (0.0, 3.02), (deep - 0.1, line(deep - 0.1) - 0.10)]
        k.oak.face([s.at(u, y, e) for e, y in (q[0], q[1], q[3])], s.along * way, [(e, -y) for e, y in (q[0], q[1], q[3])])
    # Arms out of the wall, which carry the edge of the roof and the rods.
    arms = np.linspace(a + 0.2, b - 0.2, 8)
    for u in arms:
        k.beam(s.at(u, 3.06, 0), s.at(u, 3.06 - 0.02, 0.94), 0.09, 0.11, tone(), chip=0)
        k.beam(s.at(u, line(0.05) - 0.16, 0.05), s.at(u, low - 0.03, deep - 0.06), 0.09, 0.11, tone(), chip=0)
    k.beam(s.at(a + 0.05, low - 0.045, deep - 0.12), s.at(b - 0.05, low - 0.045, deep - 0.12), 0.10, 0.09, tone(), chip=0)
    for d in (0.30, 0.62, 0.90):
        for p, q in zip(arms, arms[1:]):
            if r.random() < 0.94:
                candles(k, s.at(p + 0.06, 3.125, d), s.at(q - 0.06, 3.125, d), 0.085, 0.36, r)
    # Before the rows and the racks, so that it falls on them and not on the wall.
    lamp(k, s.at(0.45, line(1.12) - 0.06, 1.12), 0.9)


def wing(k, h, city, r, u, near):
    """A wing of the mill beyond the gate, as long and as broad as those that turn there (`src/city/post_mill`).
    It leans on two spars before the house of the miller, who mends it: only the middle of it has cloth yet."""
    s = h.side
    g = h.land(u, near, city)
    foot, tip = s.at(u, g - 0.02, near), s.at(u + 0.1, g + 6.25, near - 1.75)
    axis = unit(tip - foot)
    # Its broad side is towards the gate, and a little towards the road.
    side = unit(s.out * 0.45 - s.along * 0.9)
    out = unit(np.cross(axis, side))
    out = out if out @ (s.along * 0.5 + s.out) > 0 else -out
    side = np.cross(axis, out)
    side = side if side @ s.along < 0 else -side
    oak = OLD * 0.62
    k.beam(foot, foot + axis * 6.5, 0.20, 0.20, oak, up=out, chip=0.02)
    # The spars, their lashing, and the block that keeps the foot where it is.
    cross = foot + axis * 5.0
    for way in (-1, 1):
        d = near - 3.0
        y = h.land(u + way * 0.95, d, city)
        k.pole(s.at(u + way * 0.95, y - 0.05, d), cross + s.along * way * -0.32 + UP * 0.55 + s.out * 0.12, 0.075, oak * 0.85, n=7, thin=0.75)
        k.plain(k.oak, s.frame(u + way * 0.22, g, near), (-0.08, 0.08), (-0.05, 0.13), (-0.35, 0.35), oak * 0.8, skip="d")
    k.lashing(cross + UP * 0.05, UP, 0.17, 0.22, HEMP)
    edge = lambda i: foot + axis * (1.68 + 0.66 * i) + side * (1.16 if i == 4 else 1.39) + out * 0.02
    root = lambda i: foot + axis * (1.68 + 0.66 * i) + out * 0.02
    for i in range(8):
        k.beam(root(i), edge(i), 0.077, 0.06, oak * r.uniform(0.9, 1.15), up=out, chip=0)
        if i == 7:
            break
        k.beam(edge(i), edge(i + 1), 0.063, 0.06, oak * r.uniform(0.9, 1.15), up=out, chip=0, ends=False)
        half = lambda j: (root(j) + edge(j)) / 2
        k.beam(half(i), half(i + 1), 0.045, 0.045, oak, up=out, chip=0, ends=False)
        if i not in (2, 3, 4):
            continue
        for a, b in ((0.03, 0.5), (0.5, 0.985)):
            dye = MADDER * 1.25 if i == 4 and a > 0.4 else WING
            at = lambda t, v: root(i) * (1 - t) * (1 - v) + edge(i) * t * (1 - v) + root(i + 1) * (1 - t) * v + edge(i + 1) * t * v
            for face in (1, -1):
                q = [at(a, 0.04), at(b, 0.04), at(b, 0.96), at(a, 0.96)]
                k.cloth.brush = dye * r.uniform(0.92, 1.05) / CANVAS * (1.0 if face > 0 else 0.75)
                k.cloth.face([p + out * (0.045 + 0.003 * face) for p in q], out * face, [(a, 0), (b, 0), (b, 0.66), (a, 0.66)], tones=[0.82, 0.86, 1.05, 1.0])
    # What is left of the cloth is rolled up under it.
    k.pole(root(2) + out * 0.10 + side * 0.08, edge(2) + out * 0.10, 0.075, WING * 1.1 / CANVAS, k.cloth, 7, 1.0)
    for t in (0.25, 0.75):
        k.lashing(root(2) * (1 - t) + edge(2) * t + out * 0.10, side, 0.085, 0.05, HEMP)
    stops(k, s, (u - 1.50, u + 1.06), (near - 3.10, near + 0.45), g - 0.3, g + 2.6)


def millstone(k, f, radius=0.56, thick=0.20):
    """A stone out of the mill, with its eye and the furrows that he cuts anew."""
    base = vec(0.80, 0.70, 0.56)
    k.tint(k.cut, base, 0.05)
    k.lathe(k.cut, f, [(radius, 0.0), (radius, thick - 0.02), (radius - 0.02, thick), (0.10, thick), (0.09, thick - 0.12), (0.0, thick - 0.12)], 20)
    k.tint(k.cut, base * 0.85, 0.05)
    k.lathe(k.cut, f, [(0.0, 0.0), (radius, 0.0)], 20)
    for i in range(14):
        t = 2 * pi * i / 14
        a, b = (0.13 * cos(t), 0.13 * sin(t)), (radius * 0.95 * cos(t + 0.45), radius * 0.95 * sin(t + 0.45))
        way = unit(vec(b[1] - a[1], 0, a[0] - b[0])) * 0.013
        k.dark.brush = vec(0.20, 0.17, 0.14)
        k.dark.face([f.at(a[0] - way[0], thick + 0.003, a[1] - way[2]), f.at(a[0] + way[0], thick + 0.003, a[1] + way[2]), f.at(b[0] + way[0], thick + 0.003, b[1] + way[2]), f.at(b[0] - way[0], thick + 0.003, b[1] - way[2])], f.y, [(0, 0)] * 4)


def manger(k, f, r, long=2.0):
    """A rack of hay for beasts that wait."""
    oak = OLD * 0.62
    tone = lambda: oak * r.uniform(0.85, 1.13)
    for x in (-long / 2 + 0.1, long / 2 - 0.1):
        for z in (-0.36, 0.36):
            k.beam(f.at(x, -0.05, z), f.at(x, 1.42, z * 0.9), 0.09, 0.09, tone(), up=f.x, chip=0)
        for y in (0.42, 1.34):
            k.beam(f.at(x, y, -0.38), f.at(x, y, 0.38), 0.07, 0.08, tone(), chip=0)
    for z in (-0.34, 0.34):
        k.beam(f.at(-long / 2, 1.38, z), f.at(long / 2, 1.38, z), 0.07, 0.08, tone(), chip=0)
        for x in np.linspace(-long / 2 + 0.16, long / 2 - 0.16, 9):
            k.beam(f.at(x, 0.58, z * 0.18), f.at(x, 1.36, z), 0.028, 0.028, tone(), up=f.x, chip=0, ends=False)
    k.beam(f.at(-long / 2 + 0.05, 0.56, 0), f.at(long / 2 - 0.05, 0.56, 0), 0.16, 0.06, tone(), chip=0)
    # The hay: a rough loaf between the slats, with stalks that stand out from it.
    n, m = 12, 11
    form = [(0.05, 0.64), (0.20, 1.00), (0.29, 1.30), (0.36, 1.50), (0.27, 1.68), (0.09, 1.78), (-0.11, 1.77), (-0.28, 1.66), (-0.36, 1.48), (-0.29, 1.28), (-0.20, 1.00), (-0.05, 0.64)]
    x = np.linspace(-long / 2 + 0.13, long / 2 - 0.13, n + 1)
    point = np.array([[f.at(x[i] + r.uniform(-0.03, 0.03), y + (r.uniform(-0.05, 0.06) - 0.12 * (abs(2 * i / n - 1) ** 4) if y > 1.4 else 0.0), z + r.uniform(-0.025, 0.025)) for z, y in form] for i in range(n + 1)])
    core = lambda p: unit(p - f.at(float((p - f.o) @ f.x), 1.25, 0))
    for i in range(n):
        for j in range(m):
            four = [point[i, j], point[i + 1, j], point[i + 1, j + 1], point[i, j + 1]]
            k.sack.brush, k.sack.shift = STRAW * r.uniform(0.80, 1.08), r.uniform(0, 1, 2)
            k.sack.face(four, core(np.mean(four, 0)), [(0, 0), (0.17, 0), (0.17, 0.2), (0, 0.2)], normals=[core(p) for p in four], tones=[0.55 if y < 1.2 else 1.0 for y in (form[j][1], form[j][1], form[j + 1][1], form[j + 1][1])])
    for i, way in ((0, -1), (n, 1)):
        k.sack.brush = STRAW * 0.8
        k.sack.face(list(point[i]), f.x * way, [(0.1 * j, 0) for j in range(m + 1)])
    for _ in range(110):
        i, j = int(r.integers(n + 1)), int(r.integers(1, m))
        p = point[i, j] + f.x * r.uniform(-0.07, 0.07)
        way = unit(core(p) + r.normal(0, 0.55, 3)) * r.uniform(0.10, 0.24)
        a = unit(np.cross(way, r.normal(0, 1, 3))) * 0.006
        k.sack.brush = STRAW * r.uniform(0.9, 1.5)
        for face in (1, -1):
            k.sack.face([p - a, p + a, p + way], np.cross(a, way) * face, [(0, 0), (0.02, 0), (0.01, 0.2)])


def miller(k, h, city, r):
    """Before the house of the miller: the wing that he mends, and two stones."""
    if not city:
        return
    s = h.side
    wing(k, h, city, r, -4.9, 5.55)
    u, d = -2.35, 4.35
    g = h.land(u, d, city)
    millstone(k, s.frame(u, g + 0.02, d).on(turn=20))
    # The other one leans on it.
    millstone(k, s.frame(u + 0.98, g + 0.06, d + 0.1).on(turn=-8, roll=64), 0.52, 0.18)
    stops(k, s, (u - 0.58, u + 1.08), (d - 0.58, d + 0.66), g - 0.3, g + 0.95)


def packs(k, h, city, r):
    """Where the pack trains are counted: a floor of planks with the fleeces that they brought, a post with rings, and hay."""
    s = h.side
    # Fleeces are counted in the morning and at dusk. The arm goes out under the storey that leans over the wall.
    k.beam(s.at(-1.9, 3.42, 0), s.at(-1.9, 3.42, 1.95), 0.10, 0.12, OLD * 0.5, chip=0.012)
    k.beam(s.at(-1.9, 2.75, 0.02), s.at(-1.9, 3.38, 0.75), 0.08, 0.10, OLD * 0.5, up=s.along, chip=0, ends=False)
    lamp(k, s.at(-1.9, 3.37, 1.86), 1.0)
    u, d = -0.4, 3.7
    g = h.land(u, d, city)
    f = s.frame(u, g, d)
    oak = OLD * 0.60
    for z in (-0.62, 0.0, 0.62):
        k.beam(f.at(-1.6, 0.09, z), f.at(1.6, 0.09, z), 0.16, 0.18, oak * r.uniform(0.7, 0.9), chip=0.02)
    for i in range(11):
        k.plain(k.oak, f, (-1.6 + 3.2 * i / 11 + 0.006, -1.6 + 3.2 * (i + 1) / 11 - 0.006), (0.18, 0.23), (-0.80 + r.uniform(-0.03, 0.03), 0.80), oak * r.uniform(0.85, 1.2), skip="d")
    on = f.on(0, 0.23, 0)
    size = lambda: (r.uniform(1.0, 1.12), r.uniform(0.66, 0.74), r.uniform(0.72, 0.80))
    for n, (x, y, z, t) in enumerate(((-0.95, 0, -0.33, 3), (0.28, 0, -0.35, -4), (-0.90, 0, 0.42, -2), (-0.40, 0.67, -0.15, 9))):
        bundle(k, on.on(x, y, z, turn=t), size(), FLEECE * r.uniform(0.85, 1.1), 71 + n, cords=(2, 1), soft=0.13, n=6)
    stops(k, s, (u - 1.62, u + 1.62), (d - 0.84, d + 0.84), g - 0.3, g + 1.0)
    # The post.
    p = s.frame(u + 2.15, g, d + 0.1)
    k.beam(p.at(0, -0.1, 0), p.at(0, 1.35, 0), 0.17, 0.17, oak * 0.9, up=p.z, chip=0.03)
    for a in range(8):
        t, v = 2 * pi * a / 8, 2 * pi * (a + 1) / 8
        k.pole(p.at(0.07 * cos(t), 1.02 + 0.07 * sin(t), 0.10), p.at(0.07 * cos(v), 1.02 + 0.07 * sin(v), 0.10), 0.010, (1.4, 1.2, 1.1), k.iron, 4, 1.0, ends=False)
    stops(k, s, (u + 2.03, u + 2.27), (d - 0.02, d + 0.22), g - 0.3, g + 1.35)
    # And hay, for those who have to wait.
    u, d = u - 3.0, d - 0.35
    g = h.land(u, d, city)
    manger(k, s.frame(u, g, d), r)
    stops(k, s, (u - 1.02, u + 1.02), (d - 0.40, d + 0.40), g - 0.3, g + 1.75)


PIECES = dict(inn=inn, dipper=dipper, miller=miller, packs=packs)
