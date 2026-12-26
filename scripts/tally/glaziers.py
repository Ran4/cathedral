"""What only Cinder Row has: the workshops of the glaziers, and what they have put out on the street.

A workshop is an opening like the gates and the stalls of `fronts.py`, but it goes through the wall: an
arch of stone, or posts under a lintel, and a room behind it with a fire. No light of the game reaches
in there, so the light of the fire is in the colours of the room (`hearth`, which no lamp and no sun
changes). `streets.py` says where they are.

The player can walk in. What the meshes cannot say goes in `Kit.told`: where a fire burns, for its flames
move, where its light falls out on the street, and what stops a body in the house and before it.
"""
from math import cos, pi, sin, tan

import numpy as np

import cartway
import far
import slip
import yard
from kit import UP, Arch, Side, unit, vec
from square import OLD, chain

# Firelight on old brick, and how many times its picture the brick is drawn.
WARM = vec(1.0, 0.42, 0.115)
HEARTH = 2.5
# How deep the rooms are, how thick the wall is before them, and how far they go to the sides of the
# opening and over it.
DEEP, WALL, BESIDE, OVER = 2.3, 0.42, 0.34, 0.28
# What the greatest of the fires sends out on the street, in lumens.
LAMP = 900_000
OAK = vec(1.55, 1.42, 1.24)
SOOT = vec(0.16, 0.14, 0.12)
# Glass with no light behind it is dull, and has the dust of the street on it. And the lead between it.
GLASS = dict(
    blue=vec(0.016, 0.028, 0.056), teal=vec(0.018, 0.038, 0.040), green=vec(0.022, 0.037, 0.023), amber=vec(0.075, 0.049, 0.019),
    red=vec(0.050, 0.016, 0.013), wine=vec(0.032, 0.016, 0.022), pale=vec(0.074, 0.075, 0.062), sky=vec(0.038, 0.052, 0.060),
)
LEAD = vec(0.020, 0.021, 0.023)


def colour(albedo):
    """A colour as one for the plain material."""
    return np.minimum(np.asarray(albedo, float) / far.DARK, far.BRIGHT)


class Room:
    """The room behind an opening. `x` runs along the wall from the middle of the opening, `y` up from the
    street and `d` in from the wall."""

    def __init__(self, k, s, u, shape, r, smithy=False):
        self.k, self.s, self.u, self.r, self.smithy = k, s, u, r, smithy
        self.half, self.foot, self.rise, power = shape
        self.wide, self.top = self.half + BESIDE, self.foot + self.rise + OVER
        # The fire lies at the back, to one side.
        self.fire = vec(-self.half * 0.42, 1.12, DEEP - 0.55)
        self.power = power
        self.edge = outline(self.half, self.foot, self.rise, 10 if self.half > 1.1 else 8)
        # The solids in it, as from and to along the wall, in from it and up from the floor.
        self.solids, self.later = [], []

    def at(self, x, y, d):
        return self.s.at(self.u + x, y, -d)

    def light(self, p, n):
        """The light of the fire at a place that looks this way. It falls off fast, and less of it finds
        its way into a corner, so that the ends of the room are dark."""
        p = np.asarray(p, float)
        to = self.fire - p
        on = max(0.0, float(unit(to) @ n)) * 0.92 + 0.08
        shut = 1.0
        for axis, wall in ((0, -self.wide), (0, self.wide), (1, 0.0), (1, self.top), (2, DEEP)):
            if abs(n[axis]) < 0.7:
                shut *= 1 - 0.45 * np.exp(-abs(p[axis] - wall) / 0.28)
        return self.power * 1.3 * on * shut / (0.2 + float(to @ to)) ** 1.35 + 0.012 * shut

    def quad(self, corners, normal, tone, step=0.34):
        """A flat piece of the room, in parts so small that one sees the light fall off over it."""
        a, b, c, d = (np.asarray(q, float) for q in corners)
        nu, nv = (max(1, int(np.ceil(np.linalg.norm(q - a) / step))) for q in (b, d))
        n = vec(*normal)
        way = self.s.way(n[0], n[1], -n[2])
        m = self.k.hearth
        m.brush, m.shift = vec(1, 1, 1), self.r.uniform(0, 1, 2)
        lu, lv = np.linalg.norm(b - a), np.linalg.norm(d - a)
        for i in range(nu):
            for j in range(nv):
                ring = [(i / nu, j / nv), ((i + 1) / nu, j / nv), ((i + 1) / nu, (j + 1) / nv), (i / nu, (j + 1) / nv)]
                p = [a + (b - a) * e + (d - a) * f + (a - b + c - d) * e * f for e, f in ring]
                m.face([self.at(*q) for q in p], way, [(e * lu, -f * lv) for e, f in ring], tones=[np.minimum(WARM * tone * self.light(q, n), far.BRIGHT) for q in p])

    def box(self, x, y, d, tone, skip="", step=0.34):
        """A box in the room. `skip` leaves out sides: left, right, down, up, back and front."""
        (x0, x1), (y0, y1), (d0, d1) = x, y, d
        for name, n, q in (
            ("l", (-1, 0, 0), ((x0, y0, d0), (x0, y0, d1), (x0, y1, d1), (x0, y1, d0))), ("r", (1, 0, 0), ((x1, y0, d0), (x1, y0, d1), (x1, y1, d1), (x1, y1, d0))),
            ("d", (0, -1, 0), ((x0, y0, d0), (x1, y0, d0), (x1, y0, d1), (x0, y0, d1))), ("u", (0, 1, 0), ((x0, y1, d0), (x1, y1, d0), (x1, y1, d1), (x0, y1, d1))),
            ("b", (0, 0, 1), ((x0, y0, d1), (x1, y0, d1), (x1, y1, d1), (x0, y1, d1))), ("f", (0, 0, -1), ((x0, y0, d0), (x1, y0, d0), (x1, y1, d0), (x0, y1, d0))),
        ):
            if name not in skip:
                self.quad(q, n, tone, step)

    def build(self):
        w, top, r = self.wide, self.top, self.r
        great = self.power > 0.7
        step = 0.27 if great else 0.4
        self.quad(((-w, 0, DEEP), (w, 0, DEEP), (w, top, DEEP), (-w, top, DEEP)), (0, 0, -1), 0.95, step)
        for way in (-1, 1):
            self.quad(((way * w, 0, WALL), (way * w, 0, DEEP), (way * w, top, DEEP), (way * w, top, WALL)), (-way, 0, 0), 0.85, step)
        self.quad(((-w, 0.0, WALL - 0.05), (w, 0.0, WALL - 0.05), (w, 0.0, DEEP), (-w, 0.0, DEEP)), (0, 1, 0), 0.55, step)
        self.quad(((-w, top, WALL), (w, top, WALL), (w, top, DEEP), (-w, top, DEEP)), (0, -1, 0), 0.30, 0.5)
        # The wall to the street from within, beside the opening and over it.
        for way in (-1, 1):
            self.quad(((way * self.half, 0, WALL), (way * w, 0, WALL), (way * w, top, WALL), (way * self.half, top, WALL)), (0, 0, 1), 0.8, 0.5)
        for (x0, y0), (x1, y1) in zip(self.edge, self.edge[1:]):
            if abs(x1 - x0) > 0.01:
                self.quad(((x0, y0, WALL), (x1, y1, WALL), (x1, top, WALL), (x0, top, WALL)), (0, 0, 1), 0.8, 0.9)
        for d in np.arange(WALL + 0.35, DEEP - 0.2, 0.62):
            self.box((-w, w), (top - 0.16, top), (d, d + 0.14), 0.34, skip="lru", step=0.9)
        if self.power < 0.15:
            self.bench(0.1 * self.half)
            return
        self.hearth(great)
        # Irons on the wall, and a shelf with pots.
        for i in range(6 if great else 3):
            x = self.half * 0.35 + 0.17 * i + r.uniform(-0.03, 0.03)
            low, high = r.uniform(0.95, 1.2), r.uniform(1.75, 2.05)
            if x < w - 0.05:
                self.box((x - 0.013, x + 0.013), (low, high), (DEEP - 0.05, DEEP - 0.03), 0.05, skip="lrdub", step=9)
        if great and self.half > 1.1:
            # Beside the hearth, not in it.
            self.bench(self.fire[0] + 0.62 + 0.06 + 0.5)
        if self.smithy:
            self.anvil(0.62, 1.22)

    def hearth(self, great):
        """A block of brick with coals on it and a hood over them."""
        k, r = self.k, self.r
        x, _, d = self.fire
        half, tall = (0.62, 0.86) if great else (0.44, 0.80)
        near = d - 0.42
        self.box((x - half, x + half), (0, tall), (near, DEEP), 0.75, skip="db", step=0.25)
        self.solids.append(((x - half, x + half), (near, DEEP), (0, tall)))
        hood = self.top - 0.9 if great else self.top - 0.8
        self.quad(((x - half, hood, near + 0.08), (x + half, hood, near + 0.08), (x + half * 0.6, self.top, near + 0.45), (x - half * 0.6, self.top, near + 0.45)), (0, -0.35, -0.94), 0.55, 0.4)
        for way in (-1, 1):
            self.quad(((x + way * half, hood, near + 0.08), (x + way * half, hood, DEEP), (x + way * half * 0.6, self.top, DEEP), (x + way * half * 0.6, self.top, near + 0.45)), (way * 0.94, -0.35, 0), 0.5, 0.6)
        self.solids.append(((x - half, x + half), (near + 0.08, DEEP), (hood, self.top)))
        glow = k.glow
        glow.shift = np.zeros(2)
        for _ in range(20 if great else 10):
            a, b = r.uniform(-0.8, 0.8) * half * 0.7, r.uniform(-0.24, 0.24)
            heat = r.uniform(0.25, 0.95)
            size = r.uniform(0.026, 0.055)
            f = self.s.frame(self.u + x + a, tall, -(d + b)).on(turn=r.uniform(0, 90), pitch=r.uniform(-20, 20))
            # Red, and only the hottest of them orange.
            k.plain(glow, f, (-size, size), (-0.03, size * 0.9), (-size * 0.8, size * 0.8), (heat, 0.13 * heat * heat, 0.008 * heat), skip="d", spread=0)
        # Most of a fire of charcoal is black. These lie among the others and round them.
        own = r.spawn(1)[0]
        for _ in range(26 if great else 14):
            a, b, size = own.uniform(-0.95, 0.95) * half * 0.8, own.uniform(-0.30, 0.30), own.uniform(0.022, 0.05)
            f = self.s.frame(self.u + x + a, tall, -(d + b)).on(turn=own.uniform(0, 90), pitch=own.uniform(-25, 25))
            k.plain(k.dark, f, (-size, size), (-0.03, size * 0.8), (-size * 0.75, size * 0.75), colour(vec(0.030, 0.016, 0.011) * own.uniform(0.5, 1.6)), skip="d", spread=0)
        # The flames move, and the game makes them (`fire.rs` of the Hungry Ox): the middle of the fire, half
        # how wide it is and how high it goes.
        wide, high = (0.40, 0.62) if great else (0.27, 0.44)
        k.told.append(("fire", *self.at(x, tall - 0.02, d), wide, high))
        if self.power > 0.55:
            k.told.append(("light", *self.at(self.half * -0.2, 1.35, 0.35), LAMP * self.power))

    def lit(self, corners, normal, albedo, shine=0.0):
        """A flat piece of something that is not brick, in the light of the fire. Iron shines where it lies
        between the fire and the street."""
        n = unit(vec(*normal))
        corners = [np.asarray(q, float) for q in corners]
        glow = self.k.glow
        glow.brush, glow.shift = vec(1, 1, 1), np.zeros(2)
        eye = vec(0, 1.6, -1.5)
        tones = []
        for q in corners:
            half = unit(unit(self.fire - q) + unit(eye - q))
            # And a little that the bricks throw back, or its dark side would be a hole.
            light = self.light(q, n) + 0.05 * self.power
            tones.append(np.minimum(HEARTH * WARM * light * (vec(*albedo) + shine * max(0.0, float(half @ n)) ** 5), far.BRIGHT))
        glow.face([self.at(*q) for q in corners], self.s.way(n[0], n[1], -n[2]), [(0, 0)] * len(corners), tones=tones)

    def loft(self, rings, albedo, shine=0.0, top=True):
        """Rings of corners in the room, one after the other, joined into a body. The last of them is shut."""
        for low, high in zip(rings, rings[1:]):
            heart = (np.mean(low, axis=0) + np.mean(high, axis=0)) / 2
            for i in range(len(low)):
                j = (i + 1) % len(low)
                ring = [vec(*q) for q in (low[i], low[j], high[j], high[i])]
                n = np.cross(ring[2] - ring[0], ring[3] - ring[1])
                self.lit(ring, n if n @ (sum(ring) / 4 - heart) > 0 else -n, albedo, shine)
        if top:
            way = np.mean(rings[-1], axis=0) - np.mean(rings[-2], axis=0)
            self.lit(rings[-1], way, albedo, shine)

    def anvil(self, x, d):
        """An anvil on the stump of an oak, with the hammer on it. Whoever works at the hearth has it a
        step to their left."""
        around = lambda r, y, n=12: [(x + r * cos(2 * pi * (i + 0.5) / n), y, d + r * sin(2 * pi * (i + 0.5) / n)) for i in range(n)]
        bark, wood, iron = (0.17, 0.15, 0.135), (0.36, 0.33, 0.28), (0.075, 0.09, 0.115)
        self.loft([around(0.245, 0.0), around(0.225, 0.12), around(0.215, 0.50)], bark, top=False)
        self.lit(around(0.215, 0.50), (0, 1, 0), wood)
        # A hoop holds it together.
        self.loft([around(0.226, 0.38), around(0.226, 0.43)], iron, 0.2, top=False)
        flat = lambda a, b, y, e: [(x + a, y, d - e), (x + b, y, d - e), (x + b, y, d + e), (x + a, y, d + e)]
        # Its feet, its waist, and the block with the face that they strike on.
        self.loft([flat(-0.16, 0.16, 0.50, 0.115), flat(-0.15, 0.15, 0.56, 0.105), flat(-0.09, 0.09, 0.60, 0.06), flat(-0.09, 0.09, 0.67, 0.055),
                   flat(-0.17, 0.13, 0.72, 0.065), flat(-0.20, 0.14, 0.75, 0.065), flat(-0.20, 0.14, 0.82, 0.065)], iron, 0.55)
        # The horn, round and pointed.
        ring = lambda a, r, y: [(x + a, y + r * sin(2 * pi * i / 8), d + r * cos(2 * pi * i / 8)) for i in range(8)]
        self.loft([ring(0.13, 0.058, 0.762), ring(0.20, 0.050, 0.770), ring(0.28, 0.034, 0.784), ring(0.35, 0.012, 0.800)], iron, 0.55)
        # The hammer lies where it was put down, with its handle out over the edge.
        way, side = vec(-0.42, 0, -0.91), vec(0.91, 0, -0.42)
        head, foot = vec(x - 0.04, 0.842, d + 0.02), vec(x - 0.04, 0.838, d + 0.02) + way * 0.34
        turn = lambda q, along, r, n: [tuple(q + np.cross(along, vec(0, 1, 0)) * r * cos(2 * pi * (i + 0.5) / n) + vec(0, r * sin(2 * pi * (i + 0.5) / n), 0)) for i in range(n)]
        self.loft([turn(head - side * 0.062, side, 0.030, 4), turn(head + side * 0.062, side, 0.030, 4)], iron, 0.55)
        self.lit(turn(head - side * 0.062, side, 0.030, 4), -side, iron, 0.55)
        self.loft([turn(head, way, 0.012, 5), turn(foot, way, 0.014, 5)], (0.34, 0.27, 0.19))
        self.later.append(((x - 0.24, x + 0.24), (d - 0.24, d + 0.24), (0, 0.82)))

    def bench(self, x):
        """Where they work, before the light: a board on legs with a frame of glass on it, and a tub."""
        d = WALL + 0.55
        self.box((x - 0.5, x + 0.5), (0.80, 0.87), (d, d + 0.5), 0.5, skip="d")
        self.solids.append(((x - 0.5, x + 0.5), (d, d + 0.5), (0, 0.9)))
        for e in (-0.42, 0.42):
            self.box((x + e - 0.045, x + e + 0.045), (0, 0.80), (d + 0.05, d + 0.14), 0.4, skip="dub", step=0.9)
        self.box((x - 0.30, x + 0.18), (0.87, 0.92), (d + 0.1, d + 0.4), 0.9, skip="db", step=0.5)
        self.box((x + 0.24, x + 0.40), (0.87, 1.10), (d + 0.15, d + 0.3), 0.6, skip="db", step=0.5)


def outline(half, foot, rise, n):
    """The edge of an opening from its right foot over its crown to its left foot."""
    if not rise:
        return [(half, 0.0), (half, foot), (-half, foot), (-half, 0.0)]
    turn = np.linspace(0, pi, n + 1)
    return [(half, 0.0), *((half * cos(t), foot + rise * sin(t)) for t in turn), (-half, 0.0)]


def workshop(k, mason, s, u, shape, r, stone, smithy=False):
    """An open workshop in the wall. `s` lies in the wall with its zero on the street, and `shape` is half
    the breadth of the opening, where its arch begins, how much that rises (0 for a lintel) and how
    much of a fire there is."""
    half, foot, rise, _ = shape
    room = Room(k, s, u, shape, r, smithy)
    room.build()
    # The walking net was baked before the second kind of them was there.
    for word, ((x0, x1), (d0, d1), y) in [("shell", solid) for solid in room.solids] + [("later", solid) for solid in room.later]:
        ring = [room.at(x, 0, d) for x, d in ((x0, d0), (x1, d0), (x1, d1), (x0, d1))]
        k.told.append((word, *(s.o[1] + e for e in y), *(e for p in ring for e in (p[0], p[2]))))
    n = 10 if half > 1.1 else 8
    edge = room.edge
    # Its stones go through the wall. Those far in have the light of the fire and no other.
    lap = 0.02 if rise else 0.0
    for (x0, y0), (x1, y1) in zip(edge, edge[1:]):
        way = vec(y0 - y1, x1 - x0)
        way = way / max(np.linalg.norm(way), 1e-9)
        way = way if way @ (vec(0, foot * 0.7) - (vec(x0, y0) + (x1, y1)) / 2) > 0 else -way
        k.tint(k.cut, stone * vec(0.92, 0.80, 0.66), 0.12)
        corners = [s.at(u + x0, y0, lap), s.at(u + x1, y1, lap), s.at(u + x1, y1, -0.17), s.at(u + x0, y0, -0.17)]
        long = float(np.hypot(x1 - x0, y1 - y0))
        k.cut.face(corners, s.way(way[0], way[1], 0), [(0, 0), (long, 0), (long, 0.28), (0, 0.28)])
        room.quad(((x0, y0, 0.17), (x1, y1, 0.17), (x1, y1, WALL), (x0, y0, WALL)), (way[0], way[1], 0), 1.1, 0.9)
        if rise:
            # Mortar in the joints of the ring, or one would see the sky between its stones from within.
            k.dark.brush = colour((0.270, 0.210, 0.145))
            (a0, b0), (a1, b1) = (vec(*q) - way * 0.008 for q in ((x0, y0), (x1, y1)))
            k.dark.quad(s.at(u + a0, b0, 0.0), s.at(u + a1, b1, 0.0), s.at(u + a1, b1, 0.10), s.at(u + a0, b0, 0.10), normal=s.way(way[0], way[1], 0))
    # What the hole in the wall leaves over beside the arch.
    if rise:
        k.stone.brush, k.stone.shift = vec(1, 1, 1), np.zeros(2)
        for way in (-1, 1):
            corner = (way * half, foot + rise)
            arc = [(way * half * cos(t), foot + rise * sin(t)) for t in np.linspace(0, pi / 2, n // 2 + 1)]
            for a, b in zip(arc, arc[1:]):
                ring = [corner, a, b]
                k.stone.face([s.at(u + x, y, 0.004) for x, y in ring], s.out, [(u + x, -y) for x, y in ring])
        first = len(k.cut.c)
        mason.ring(s, Arch(u, foot, half, rise), (0.0, 0.34 if half > 1.1 else 0.27), (0.0, 0.125), n + 1, stone, legs=foot)
        # Smoke has gone up over the crown for as long as anybody remembers.
        for i in range(first, len(k.cut.c)):
            over = float((k.cut.p[i] - s.o) @ UP) - foot - rise * 0.35
            k.cut.c[i] = k.cut.c[i] * (1 - 0.55 * min(1.0, shape[3]) * min(1.0, max(0.0, over / rise)))
    else:
        f, tone = s.frame(u, 0, 0), OAK * r.uniform(0.42, 0.52)
        for way in (-1, 1):
            k.plain(k.oak, f, sorted((way * half, way * (half + 0.2))), (-0.2, foot + 0.02), (-0.1, 0.14), tone, skip="bd")
        k.plain(k.oak, f, (-half - 0.32, half + 0.32), (foot, foot + 0.27), (-0.1, 0.155), tone * 1.1, skip="b", grain=0)
    # The doorstep, worn, with what the arch stands on where the street falls away. And a leaf of the door
    # folded back into the room.
    k.plain(k.cut, s.frame(u, 0, 0), (-half, half), (-0.45, 0.012), (-WALL, 0.05), stone * 0.75, skip="bd")
    for way in (-1, 1) if rise else ():
        k.plain(k.cut, s.frame(u, 0, 0), sorted((way * half, way * (half + 0.3))), (-0.45, 0.0), (0, 0.115), stone * 0.7, skip="bdu")
    if half > 1.4:
        shutters(k, s, u, shape, r)
    leaf = min(0.95, half * 0.9)
    way = 1 if room.fire[0] < 0 else -1
    tall = foot - 0.05 if rise else foot - 0.1
    boards = max(2, round(leaf / 0.24))
    for i in range(boards):
        d0, d1 = (WALL + 0.02 + leaf * e / boards for e in (i + 0.03, i + 0.97))
        x = way * (half + 0.02)
        room.quad(((x, 0.06, d0), (x, 0.06, d1), (x, tall, d1), (x, tall, d0)), (-way, 0, 0), 0.62 * r.uniform(0.7, 1.15), 1.3)
    for y in (0.45, tall - 0.4):
        x = way * (half - 0.02)
        room.quad(((x, y, WALL), (x, y, WALL + leaf), (x, y + 0.13, WALL + leaf), (x, y + 0.13, WALL)), (-way, 0, 0), 0.5, 1.3)


def shutters(k, s, u, shape, r):
    """The leaves of a great opening, which they take off its hinges by day no more than they must: folded in
    two, and flat against the wall on both sides."""
    half, foot, _, _ = shape
    iron = colour((0.014, 0.013, 0.013))
    for way in (-1, 1):
        f = s.frame(u + way * (half + 0.015), 0, 0).on(roll=way * r.uniform(-0.6, 0.4))
        tone, boards, wide = OAK * r.uniform(0.34, 0.42), 3, 0.56
        for i in range(boards):
            x = sorted((way * wide * (i + 0.02) / boards, way * wide * (i + 0.98) / boards))
            k.plain(k.oak, f, x, (0.05 + r.uniform(0, 0.03), foot + 0.92 + r.uniform(-0.02, 0.02)), (0.138, 0.146 + r.uniform(0, 0.003)), tone, skip="bd", spread=0.22)
        for y in (0.42, foot + 0.55):
            k.plain(k.oak, f, sorted((way * 0.02, way * (wide - 0.02))), (y, y + 0.12), (0.146, 0.158), tone * 1.1, skip="b", grain=0)
            k.plain(k.dark, f, sorted((way * -0.03, way * 0.40)), (y + 0.045, y + 0.075), (0.158, 0.160), iron, skip="b")


def shell(k, h, city, climbs):
    """What stops a body in a house with open workshops, in the place of the whole house: its walls and its
    floors, up to over the highest of the rooms. From there up the house is solid as before."""
    lap, low = 0.005, -9.0
    rooms = sorted((u, half, foot, rise, h.floor(u, city)) for u, half, foot, rise, _ in h.street.works[h.id])
    over = max(floor + foot + rise for _, _, foot, rise, floor in rooms) + OVER + 0.05
    end = h.wide / 2

    def solid(u, d, y):
        ring = [h.side.at(a, 0, -b) for a, b in ((u[0], d[0]), (u[1], d[0]), (u[1], d[1]), (u[0], d[1]))]
        k.told.append(("shell", *y, *(e for p in ring for e in (p[0], p[2]))))

    for d, more in (((0.0, WALL), 0.0), ((WALL - lap, DEEP), BESIDE)):
        edges = [-end, *(e for u, half, *_ in rooms for e in (u - half - more, u + half + more)), end]
        for a, b in zip(edges[::2], edges[1::2]):
            assert b - a > 0.05, (h.id, "the rooms meet", a, b)
            solid((a, b), d, (low, over))
    solid((-end, end), (DEEP - lap, h.deep), (low, over))
    for u, half, foot, rise, floor in rooms:
        wide, n = half + BESIDE, 6 if rise else 1
        if climbs:
            # In the level city one walks on the street itself, and what is higher than that is a wall there.
            solid((u - wide, u + wide), (0.0, DEEP), (low, floor))
        solid((u - wide, u + wide), (WALL - lap, DEEP), (floor + foot + rise + OVER, over))
        for i in range(n):
            a, b = (half * (2 * e / n - 1) for e in (i, i + 1))
            solid((u + a, u + b), (0.0, WALL), (floor + foot + rise * max(0.0, 1 - ((a + b) / 2 / half) ** 2) ** 0.5, over))
    k.told.append(("ceiling", over))


def over_the_arches(k, h, tops):
    """In these houses the stone goes on up to the storeys, where others have plaster. `tops` are the
    openings, as from and to along the wall and how high they go."""
    k.stone.brush, k.stone.shift = vec(1, 1, 1), np.zeros(2)
    for p in h.parts:
        low, high = 2.78, p.feet[min(p.feet)] + 0.03
        # Round the corner of the house, where the wall before it ends.
        a, b = p.a - (0.055 if p.a < -h.half + 0.01 else 0), p.b + (0.055 if p.b > h.half - 0.01 else 0)
        us = sorted({a, b, *(min(max(e, a), b) for q in tops for e in q[:2])})
        for u0, u1 in zip(us, us[1:]):
            foot = max([low, *(top for c, d, top in tops if c < (u0 + u1) / 2 < d)])
            if u1 - u0 > 0.005 and high - foot > 0.02:
                ring = [(u0, foot), (u1, foot), (u1, high), (u0, high)]
                k.stone.face([h.side.at(*q, 0.007) for q in ring], h.side.out, [(q[0], -q[1]) for q in ring])


def far_away(k, s, u, shape, stone):
    """The same from far away: its stones, and a glow in the dark."""
    half, foot, rise, power = shape
    edge = outline(half, foot, rise, 6)
    for more, d, m, tone in ((0.27, 0.10, k.dark, far.plain("cut", stone * 0.85)), (0.0, 0.12, k.dark, SOOT * 0.5)):
        m.brush, m.shift = np.asarray(tone, float), np.zeros(2)
        ring = [(x * (half + more) / half, y + (more if y > 0.01 else 0)) for x, y in edge]
        m.face([s.at(u + x, y, d) for x, y in ring], s.out, [(x, -y) for x, y in ring])
    if power > 0.15:
        k.glow.brush, k.glow.shift = vec(0.42, 0.13, 0.025) * min(1.0, power + 0.25), np.zeros(2)
        ring = [(x * 0.8, 0.15 + y * 0.8) for x, y in edge]
        k.glow.face([s.at(u + x, y, 0.13) for x, y in ring], s.out, [(0, 0)] * len(ring))


# What stands on the street. A place is a frame with its zero on the ground, X along the wall and Z out.


def leaded(k, f, wide, high, r, hues, lean=0.0, cells=(3, 4)):
    """A panel of coloured glass in lead, in a frame of oak. It leans back on what is behind it."""
    g = f.on(pitch=-lean) if lean else f
    m = k.dark
    m.brush, m.shift = colour(LEAD), np.zeros(2)
    x, y = (-wide / 2, wide / 2), (0.04, high)
    for d, way in ((0.0, 1), (-0.02, -1)):
        m.quad(g.at(x[0], y[0], d), g.at(x[1], y[0], d), g.at(x[1], y[1], d), g.at(x[0], y[1], d), normal=g.z * way)
    nx, ny = cells
    r.uniform(-0.12, 0.12, ny)
    # No two pieces are alike: where the leads meet is a little off, and some pieces are cut across.
    own = r.spawn(1)[0]
    wx, wy = (wide - 0.06) / nx, (high - 0.10) / ny
    knot = {(i, j): (x[0] + 0.03 + wx * (i + own.uniform(-0.24, 0.24) * (0 < i < nx)), y[0] + 0.03 + wy * (j + own.uniform(-0.24, 0.24) * (0 < j < ny))) for i in range(nx + 1) for j in range(ny + 1)}
    for j in range(ny):
        for i in range(nx):
            hue = GLASS[hues[int(r.integers(len(hues)))]] * r.uniform(0.6, 1.35)
            a, b, c, d = (vec(*knot[e]) for e in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)))
            # Along which of its diagonals the piece can be cut, for it may be bent inwards at a corner.
            turns = lambda p, q, s: (q - p)[0] * (s - p)[1] - (q - p)[1] * (s - p)[0] > 1e-5
            first, other = turns(a, b, c) and turns(a, c, d), turns(b, c, d) and turns(b, d, a)
            how = own.random()
            if not first or (other and how > 0.75):
                a, b, c, d = b, c, d, a
            for n, piece in enumerate(((a, b, c, d),) if how < 0.5 else ((a, b, c), (c, d, a))):
                m.brush = colour(hue if n == 0 else GLASS[hues[int(own.integers(len(hues)))]] * own.uniform(0.6, 1.35))
                mid = sum(piece) / len(piece)
                ring = [p + (mid - p) * min(0.35, 0.015 / np.linalg.norm(mid - p)) for p in piece]
                m.face([g.at(*p, 0.007) for p in ring], g.z, [(0, 0)] * len(ring))
    tone = OAK * r.uniform(0.40, 0.60)
    for e in x:
        k.plain(k.oak, g, (e - 0.025, e + 0.025), (0, high + 0.03), (-0.03, 0.022), tone, skip="bd")
    for e in (0.03, high):
        k.plain(k.oak, g, x, (e - 0.025, e + 0.025), (-0.03, 0.02), tone, skip="blr", grain=0)


def panels(k, f, r, sizes, hues, on=0.0):
    """Some of them, one before the other, against the wall, or against what stands so far out from it."""
    x, first = 0.0, None
    for n, (wide, high) in enumerate(sizes):
        lean = r.uniform(6, 9)
        # Each stands on its own feet before the one behind it, and a little more upright, or they would go
        # through one another.
        first = first or (lean * 0.72, max(0.15, on + 0.03 + high * tan(lean * 0.72 * pi / 180)) if on else 0.17)
        lean, foot = first[0] - 0.6 * n, first[1]
        leaded(k, f.on(x + wide / 2, 0, foot + 0.057 * n, turn=r.uniform(-3, 3) * 0.15), wide, high, r, hues[n % len(hues)], lean=lean, cells=(max(2, round(wide / 0.24)), max(3, round(high / 0.28))))
        x += wide * r.uniform(0.55, 0.8)


def crate(k, f, size, r, full=True):
    """An open crate of slats, with panes and shards standing in it."""
    (w, h, d), tone = size, OLD * r.uniform(0.34, 0.46)
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 - 0.06))), (0, h), sorted((sz * d / 2, sz * (d / 2 - 0.06))), tone, skip="d")
    rows = 3 if h > 0.5 else 2
    for i in range(rows):
        y = h * (i + 0.12) / rows, h * (i + 0.80) / rows
        for sz in (-1, 1):
            k.plain(k.oak, f, (-w / 2 - 0.02, w / 2 + 0.02), y, sorted((sz * d / 2, sz * (d / 2 + 0.022))), tone, skip="", grain=0, spread=0.2)
        for sx in (-1, 1):
            k.plain(k.oak, f, sorted((sx * w / 2, sx * (w / 2 + 0.022))), y, (-d / 2, d / 2), tone, skip="", spread=0.2)
    k.plain(k.dark, f, (-w / 2 + 0.03, w / 2 - 0.03), (0.02, h * (0.55 if full else 0.12)), (-d / 2 + 0.03, d / 2 - 0.03), SOOT * 0.6, skip="dlrbf")
    names = list(GLASS)
    for _ in range(int(w * 9) if full else 0):
        g = f.on(r.uniform(-w / 2 + 0.1, w / 2 - 0.1), h * 0.4, r.uniform(-d / 2 + 0.08, d / 2 - 0.08), turn=r.uniform(-25, 25), roll=r.uniform(-14, 14))
        half, tall = r.uniform(0.08, 0.2), h * 0.6 + r.uniform(0.0, 0.22)
        k.dark.brush = colour(GLASS[names[int(r.integers(len(names)))]] * r.uniform(0.7, 1.3))
        ring = [(-half, 0), (half, 0), (half * r.uniform(0.6, 1), tall * r.uniform(0.7, 1)), (-half * r.uniform(0.2, 1), tall)]
        for way in (-1, 1):
            k.dark.face([g.at(x, y, 0.004 * way) for x, y in ring], g.z * way, [(0, 0)] * 4)


def table(k, f, r):
    """Where the leads are laid: boards on two trestles, panels under work, tools and a lantern."""
    tone = OLD * 0.40
    for i in range(4):
        k.beam(f.at(-1.08 + r.uniform(-0.03, 0.03), 0.80, -0.33 + 0.22 * i), f.at(1.08 + r.uniform(-0.03, 0.03), 0.80, -0.33 + 0.22 * i), 0.212, 0.055, tone, chip=0.006, spread=0.2)
    for x in (-0.78, 0.78):
        k.beam(f.at(x, 0.74, -0.40), f.at(x, 0.74, 0.40), 0.09, 0.08, tone * 0.85, chip=0)
        for sz in (-1, 1):
            k.beam(f.at(x, 0.0, sz * 0.40), f.at(x, 0.72, sz * 0.24), 0.085, 0.085, tone * 0.85, chip=0, ends=False)
        k.beam(f.at(x, 0.27, -0.34), f.at(x, 0.27, 0.34), 0.06, 0.06, tone * 0.8, chip=0, ends=False)
    k.beam(f.at(-0.78, 0.30, 0), f.at(0.78, 0.30, 0), 0.06, 0.07, tone * 0.8, chip=0, ends=False)
    for x, z, wide, high, hues, turn in ((-0.50, 0.20, 0.52, 0.50, ("blue", "sky", "blue"), 8), (0.15, 0.24, 0.56, 0.54, ("amber", "pale", "red"), -5), (-0.42, -0.36 + 0.3, 0.4, 0.3, ("teal", "green"), 3)):
        leaded(k, f.on(x, 0.835 + (0.03 if z < 0.1 else 0.0), z, turn=turn, pitch=-90), wide, high, r, hues, cells=(3, 3))
    for x, z, turn, long in ((0.62, 0.12, 30, 0.30), (0.75, -0.1, -20, 0.24), (0.55, -0.22, 70, 0.27), (-0.95, 0.1, 80, 0.26)):
        g = f.on(x, 0.83, z, turn=turn)
        k.plain(k.dark, g, (-long / 2, long / 2), (0, 0.016), (-0.012, 0.012), colour((0.02, 0.021, 0.022)), skip="d")
        k.plain(k.oak, g, (-long / 2 - 0.11, -long / 2), (0, 0.03), (-0.018, 0.018), OLD * 0.5, skip="d")
    lantern(k, f.on(-0.86, 0.828, -0.24))


def lantern(k, f, size=0.085, high=0.34):
    """A lantern that stands and burns."""
    iron = colour((0.012, 0.012, 0.012))
    k.plain(k.dark, f, (-size - 0.02, size + 0.02), (0, 0.03), (-size - 0.02, size + 0.02), iron, skip="d")
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.plain(k.dark, f, sorted((sx * size, sx * (size - 0.014))), (0.03, high), sorted((sz * size, sz * (size - 0.014))), iron, skip="du")
    k.lathe(k.dark, f, [(size * 1.6, high), (size * 0.5, high + 0.10), (0.02, high + 0.13)], n=6)
    k.plain(k.dark, f, (-0.016, 0.016), (0.03, 0.085), (-0.016, 0.016), colour((0.20, 0.16, 0.09)), skip="d", spread=0)
    flame(k, f.on(0, 0.08, 0), 0.13)


def flame(k, f, high):
    """A flame that stands still: two ribbons that cross, with a bright spine, that give out towards their edges
    and their tip. They are laid on top of what is behind them, as those of the Hungry Ox are."""
    m, rows = k.flame, 5
    for t in (0.3, 0.3 + pi / 2):
        way, first = vec(cos(t), 0, sin(t)), len(m.p)
        out = np.cross(f.way(*way), f.y)
        for row in range(rows + 1):
            u = row / rows
            half = way * high * 0.24 * (1 - u * u) ** 0.8 * (0.62 + 0.38 * sin(pi * min(1.0, u * 1.7)))
            spine = vec(2.4, 0.55 + 0.95 * (1 - u), 0.10 + 0.32 * (1 - u) ** 2) * (1 - u**3) * 0.9
            for p, c in ((vec(0, high * u, 0) - half, vec(0, 0, 0)), (vec(0, high * u, 0), spine), (vec(0, high * u, 0) + half, vec(0, 0, 0))):
                p = f.at(*p)
                m.p.append(p)
                m.s.append(p)
                m.n.append(out)
                m.uv.append(np.zeros(2))
                m.c.append(c)
        for row in range(rows):
            for a in (first + 3 * row, first + 3 * row + 1):
                m.i += [(a, a + 1, a + 4), (a, a + 4, a + 3)]


def tub(k, f, r, wide=0.27, high=0.52):
    """A tub of staves with water and ash in it."""
    rings = [(wide * 0.86, 0.0), (wide, high), (wide - 0.035, high), (wide - 0.045, high * 0.72)]
    k.tint(k.oak, OLD * r.uniform(0.32, 0.44), 0.1)
    k.lathe(k.oak, f, rings, n=11)
    k.dark.brush = SOOT * 0.7
    k.lathe(k.dark, f, [(wide - 0.045, high * 0.74), (0.0, high * 0.74)], n=11)
    for y in (0.18, 0.76):
        a = wide * (0.86 + 0.14 * y) + 0.006
        k.dark.brush = colour((0.016, 0.015, 0.014))
        k.lathe(k.dark, f, [(a, high * y), (a + 0.004, high * y + 0.045)], n=11)


def mound(k, f, wide, high, tone, r, n=10, rings=3):
    """Something tipped out in a heap, in dull folds: charcoal, or nets."""
    k.dark.shift, k.dark.brush = np.zeros(2), vec(1, 1, 1)
    point = lambda t, a, more: f.at(wide[0] * (1 - t) * more * cos(a), high * (1 - (1 - t) ** 2) * (0.85 + 0.15 * more), wide[1] * (1 - t) * more * sin(a))
    grid = [[point(i / rings, 2 * pi * j / n, r.uniform(0.86, 1.12)) for j in range(n)] for i in range(rings)]
    top = f.at(0, high, 0)
    for i in range(rings):
        for j in range(n):
            q = [grid[i][j], grid[i][(j + 1) % n]] + ([grid[i + 1][(j + 1) % n], grid[i + 1][j]] if i + 1 < rings else [top])
            out = np.cross(q[1] - q[0], q[2] - q[0])
            k.dark.face(q, out if out[1] > 0 else -out, [(0, 0)] * len(q), tones=[colour(np.asarray(tone) * r.uniform(0.7, 1.25))] * len(q))


def blocks(k, f, r):
    """Bricks for the hearth, and one that has cracked."""
    for x, z, turn, size in ((0, 0, 8, (0.34, 0.17, 0.22)), (0.33, 0.06, -24, (0.30, 0.14, 0.20)), (0.12, 0.02, 40, (0.28, 0.13, 0.18))):
        y = 0.17 if x == 0.12 else 0.0
        w, h, d = size
        k.block(f.on(x, y, z, turn=turn), (-w / 2, w / 2), (0, h), (-d / 2, d / 2), base=vec(0.52, 0.40, 0.31) * r.uniform(0.7, 1.1), skip="d")


def cask(k, f, r, wide=0.31, high=0.80):
    """A cask of sand or ash, with its lid on."""
    k.tint(k.oak, OLD * r.uniform(0.34, 0.46), 0.1)
    k.lathe(k.oak, f, [(wide * 0.82, 0.0), (wide * 0.97, high * 0.3), (wide, high * 0.5), (wide * 0.97, high * 0.7), (wide * 0.84, high), (wide * 0.76, high), (wide * 0.76, high - 0.05), (0.0, high - 0.05)], n=12)
    for y, a in ((0.10, 0.88), (0.30, 0.985), (0.70, 0.985), (0.90, 0.88)):
        k.dark.brush = colour((0.016, 0.015, 0.014))
        k.lathe(k.dark, f, [(wide * a + 0.006, high * y - 0.02), (wide * a + 0.008, high * y + 0.02)], n=12)


def firewood(k, f, r, wide=1.5, rows=6):
    """Split logs, stacked with their ends to the street."""
    for j in range(rows):
        n = 10 - (j == rows - 1) * 3
        for i in range(n):
            x, y, thick = -wide / 2 + wide * (i + 0.5 + 0.35 * (j % 2)) / 10.4, 0.075 + 0.142 * j, r.uniform(0.064, 0.082)
            out = 0.24 + r.uniform(-0.03, 0.03)
            k.pole(f.at(x, y, -0.24), f.at(x + r.uniform(-0.01, 0.01), y, out), thick, OLD * vec(1.0, 0.92, 0.82) * r.uniform(0.36, 0.66), n=5, thin=1.0)


def rack(k, f, r):
    """A frame on the wall where the finished panes stand on their edges. It is no deeper than a hand."""
    tone, half = OLD * 0.36, 1.32
    for x in (-half, -half / 3, half / 3, half):
        k.plain(k.oak, f, (x - 0.04, x + 0.04), (0.0, 2.02 + r.uniform(-0.03, 0.05)), (0.0, 0.10), tone, skip="bd", spread=0.2)
    for y in (0.16, 1.04, 1.90):
        k.plain(k.oak, f, (-half - 0.09, half + 0.09), (y, y + 0.055), (0.0, 0.145), tone * 1.1, skip="b", grain=0, spread=0.15)
        k.plain(k.oak, f, (-half - 0.05, half + 0.05), (y + 0.14, y + 0.17), (0.135, 0.15), tone, skip="b", grain=0)
    hues = [("blue", "sky", "blue"), ("amber", "pale", "red"), ("green", "teal", "pale"), ("wine", "red", "amber"), ("teal", "sky", "pale")]
    for y, tall in ((0.215, 0.76), (1.095, 0.72)):
        x, n = -half + 0.07, int(r.integers(5))
        while x < half - 0.3:
            wide, high = r.uniform(0.26, 0.46), tall * r.uniform(0.72, 1.0)
            if r.random() < 0.86:
                leaded(k, f.on(x + wide / 2, y, 0.105, roll=r.uniform(-1.5, 1.5)), wide, high, r, hues[n % 5], lean=r.uniform(3.0, 4.5), cells=(2, 3))
            x, n = x + wide + r.uniform(0.03, 0.09), n + 1


def easel(k, f, r):
    """A great pane under work, on three legs."""
    tone = OLD * 0.40
    for x in (-0.44, 0.44):
        k.beam(f.at(x, 0.0, 0.26), f.at(x * 0.5, 1.95, -0.06), 0.07, 0.055, tone, up=f.z, chip=0, ends=False)
    k.beam(f.at(0, 0.0, -0.34), f.at(0, 1.90, -0.08), 0.06, 0.055, tone * 0.9, up=f.z, chip=0, ends=False)
    k.plain(k.oak, f, (-0.52, 0.52), (0.52, 0.59), (0.13, 0.26), tone * 1.1, skip="", grain=0)
    leaded(k, f.on(0, 0.57, 0.225), 0.88, 1.18, r, ("blue", "sky", "teal", "blue", "pale", "sky", "amber"), lean=9.3, cells=(5, 6))


def handcart(k, f, r):
    """A cart with two wheels and wood for the fires."""
    tone = OLD * 0.36
    for sz in (-1, 1):
        k.beam(f.at(-0.75, 0.55, sz * 0.36), f.at(1.45, 0.62, sz * 0.30), 0.07, 0.08, tone, chip=0)
        for i in range(2):
            k.plain(k.oak, f, (-0.72, 0.68), (0.62 + 0.17 * i, 0.77 + 0.17 * i), sorted((sz * 0.40, sz * 0.375)), tone, spread=0.2, grain=0, skip="")
        wheel(k, f.on(0, 0.42, sz * 0.52), 0.42, tone)
    for x in (-0.72, 0.68):
        k.plain(k.oak, f, (x - 0.015, x + 0.015), (0.60, 0.94), (-0.38, 0.38), tone, spread=0.15)
    k.plain(k.oak, f, (-0.72, 0.68), (0.59, 0.62), (-0.38, 0.38), tone * 0.8, skip="")
    k.beam(f.at(0, 0.42, -0.56), f.at(0, 0.42, 0.56), 0.07, 0.07, tone, chip=0)
    k.beam(f.at(1.2, 0.0, 0.0), f.at(1.05, 0.60, 0.0), 0.06, 0.06, tone, chip=0)
    for i in range(9):
        y, z = 0.70 + 0.11 * (i // 4), -0.27 + 0.18 * (i % 4) + 0.07 * (i // 4)
        k.pole(f.at(-0.66 + r.uniform(-0.05, 0.1), y, z), f.at(0.60 + r.uniform(-0.1, 0.12), y + r.uniform(-0.03, 0.05), z), r.uniform(0.045, 0.07), OLD * r.uniform(0.3, 0.55), n=5)


def wheel(k, f, r_, tone, n=14, spokes=8):
    """A wheel in the plane z = 0 of a frame."""
    ring = [(r_ * cos(2 * pi * i / n), r_ * sin(2 * pi * i / n)) for i in range(n + 1)]
    for a, b in zip(ring, ring[1:]):
        k.beam(f.at(*a, 0), f.at(*b, 0), 0.06, 0.075, tone, up=f.z, chip=0, ends=False, spread=0.06)
    for i in range(spokes):
        t = 2 * pi * (i + 0.3) / spokes
        k.beam(f.at(0, 0, 0), f.at((r_ - 0.03) * cos(t), (r_ - 0.03) * sin(t), 0), 0.04, 0.04, tone * 1.2, up=f.z, chip=0, ends=False)
    k.pole(f.at(0, 0, -0.09), f.at(0, 0, 0.09), 0.07, tone, n=7, thin=1.0)


def dish(k, at, long):
    """A great bowl of iron on three chains, that is lit when there is a feast."""
    f = Side(at - UP * long, vec(1, 0, 0), vec(0, 0, 1)).frame()
    iron = (1.6, 1.35, 1.1)
    k.iron.brush = vec(*iron)
    k.lathe(k.iron, f, [(0.0, -0.02), (0.30, 0.03), (0.50, 0.15), (0.55, 0.22), (0.50, 0.22), (0.28, 0.09), (0.0, 0.05)], n=14)
    ring = at - UP * (long - 1.15)
    for i in range(3):
        t = 2 * pi * i / 3 + 0.4
        chain(k, f.at(0.52 * cos(t), 0.22, 0.52 * sin(t)), ring, r=0.010, link=0.12, base=iron)
    chain(k, ring, at, r=0.013, link=0.14, base=iron)


def stand(k, f, what, r):
    """One of the things on the street, by its name in `streets.py`, and the box that stops a body there."""
    first = {name: len(b.p) for name, b in k.batches.items()}
    put_out(k, f, what, r)
    p = np.array([p for name, b in k.batches.items() for p in b.p[first[name]:]]) - f.o
    x, y, z = p @ f.x, p[:, 1], p @ f.z
    if what in ("rack", "eels", "hide", *cartway.FLAT):
        # They lie as flat on the wall as the timbers do.
        return
    ring = [f.at(a, 0, b) for a, b in ((x.min(), z.min()), (x.max(), z.min()), (x.max(), z.max()), (x.min(), z.max()))]
    k.told.append(("thing", f.o[1] - 0.3, f.o[1] + y.max(), *(e for q in ring for e in (q[0], q[2]))))


def put_out(k, f, what, r):
    cold, warm = ("blue", "sky", "teal", "blue"), ("amber", "pale", "red", "amber")
    if what == "table":
        table(k, f, r)
    elif what == "cart":
        handcart(k, f, r)
    elif what == "crate":
        crate(k, f, (1.0, 0.62, 0.62), r)
    elif what == "low crate":
        crate(k, f, (0.85, 0.36, 0.55), r, full=False)
    elif what == "tub":
        tub(k, f, r)
    elif what == "small tub":
        tub(k, f, r, 0.23, 0.44)
    elif what == "cask":
        cask(k, f, r)
    elif what == "wood":
        firewood(k, f, r)
    elif what == "rack":
        rack(k, f, r)
    elif what == "easel":
        easel(k, f, r)
    elif what == "blocks":
        blocks(k, f, r)
    elif what == "coal":
        # Charcoal for the fires, tipped out where there was room.
        mound(k, f, (0.62, 0.42), 0.34, (0.013, 0.012, 0.012), r, 9)
    elif what == "crates":
        crate(k, f, (1.0, 0.62, 0.62), r)
        crate(k, f.on(0.06, 0.62, -0.03, turn=r.uniform(-9, 9)), (0.8, 0.40, 0.52), r)
    elif what == "panels":
        panels(k, f, r, ((0.84, 1.45), (0.70, 1.02), (0.55, 0.66)), (("green", "teal", "pale"), warm, cold), on=0.13)
    elif what == "tall panels":
        panels(k, f, r, ((0.62, 1.62), (0.66, 1.18)), (cold, ("wine", "red", "wine", "amber")), on=0.13)
    elif what == "panel":
        panels(k, f, r, ((0.56, 1.25),), (warm,))
    elif what == "bench":
        yard.bench(k, f, r)
    elif what == "eels":
        slip.rack(k, f, r)
    elif what == "hide":
        slip.stretched(k, f, r)
    elif what == "cart bed":
        slip.cart_bed(k, f, r)
    elif what == "wheel":
        slip.cartwheel(k, f, r)
    else:
        cartway.THINGS[what](k, f, r)
