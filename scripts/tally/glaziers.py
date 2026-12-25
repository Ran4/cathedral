"""What only Cinder Row has: the workshops of the glaziers, and what they have put out on the street.

A workshop is an opening like the gates and the stalls of `fronts.py`, but it goes through the wall: an
arch of stone, or posts under a lintel, and a room behind it with a fire. No light of the game reaches
in there, so the light of the fire is in the colours of the room (`hearth`, which no lamp and no sun
changes). `streets.py` says where they are.
"""
from math import cos, pi, sin, tan

import numpy as np

import far
from kit import UP, Arch, Side, unit, vec
from square import OLD, chain

# Firelight on old brick, and how many times its picture the brick is drawn.
WARM = vec(1.0, 0.42, 0.115)
HEARTH = 2.5
# How deep the rooms are, how thick the wall is before them, and how far they go to the sides of the
# opening and over it.
DEEP, WALL, BESIDE, OVER = 2.3, 0.42, 0.34, 0.28
OAK = vec(1.55, 1.42, 1.24)
SOOT = vec(0.16, 0.14, 0.12)
# Glass as it lies in the shade, and the lead between it.
GLASS = dict(
    blue=vec(0.013, 0.028, 0.078), teal=vec(0.016, 0.047, 0.050), green=vec(0.020, 0.046, 0.022), amber=vec(0.105, 0.058, 0.014),
    red=vec(0.072, 0.014, 0.011), wine=vec(0.040, 0.016, 0.025), pale=vec(0.095, 0.095, 0.070), sky=vec(0.042, 0.066, 0.080),
)
LEAD = vec(0.020, 0.021, 0.023)


def colour(albedo):
    """A colour as one for the plain material."""
    return np.minimum(np.asarray(albedo, float) / far.DARK, far.BRIGHT)


class Room:
    """The room behind an opening. `x` runs along the wall from the middle of the opening, `y` up from the
    street and `d` in from the wall."""

    def __init__(self, k, s, u, shape, r):
        self.k, self.s, self.u, self.r = k, s, u, r
        self.half, self.foot, self.rise, power = shape
        self.wide, self.top = self.half + BESIDE, self.foot + self.rise + OVER
        # The fire lies at the back, to one side.
        self.fire = vec(-self.half * 0.42, 1.12, DEEP - 0.55)
        self.power = power

    def at(self, x, y, d):
        return self.s.at(self.u + x, y, -d)

    def light(self, p, n):
        """The light of the fire at a place that looks this way."""
        to = self.fire - np.asarray(p, float)
        far_ = float(np.linalg.norm(to))
        on = max(0.0, float(unit(to) @ n)) * 0.85 + 0.15
        return self.power * (4.4 * on / (0.38 + far_ * far_)) + 0.03

    def quad(self, corners, normal, tone, step=0.5, flat=None):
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
                p = [a + (b - a) * e + (d - a) * f for e, f in ring]
                m.face([self.at(*q) for q in p], way, [(e * lu, -f * lv) for e, f in ring], tones=[np.minimum(WARM * tone * self.light(q, n), far.BRIGHT) for q in p])

    def box(self, x, y, d, tone, skip="", step=0.5):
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
        great = self.power > 0.8
        step = 0.42 if great else 0.75
        self.quad(((-w, 0, DEEP), (w, 0, DEEP), (w, top, DEEP), (-w, top, DEEP)), (0, 0, -1), 0.95, step)
        for way in (-1, 1):
            self.quad(((way * w, 0, WALL), (way * w, 0, DEEP), (way * w, top, DEEP), (way * w, top, WALL)), (-way, 0, 0), 0.85, step)
        self.quad(((-w, 0.02, WALL - 0.05), (w, 0.02, WALL - 0.05), (w, 0.02, DEEP), (-w, 0.02, DEEP)), (0, 1, 0), 0.55, step)
        self.quad(((-w, top, WALL), (w, top, WALL), (w, top, DEEP), (-w, top, DEEP)), (0, -1, 0), 0.30, 0.75)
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
        if great:
            self.bench(self.half * 0.42)

    def hearth(self, great):
        """A block of brick with coals on it and a hood over them."""
        k, r = self.k, self.r
        x, _, d = self.fire
        half, tall = (0.62, 0.86) if great else (0.44, 0.80)
        near = d - 0.42
        self.box((x - half, x + half), (0, tall), (near, DEEP), 0.75, skip="db", step=0.35)
        hood = self.top - 0.9 if great else self.top - 0.8
        self.quad(((x - half, hood, near + 0.08), (x + half, hood, near + 0.08), (x + half * 0.6, self.top, near + 0.45), (x - half * 0.6, self.top, near + 0.45)), (0, -0.35, -0.94), 0.55, 0.4)
        for way in (-1, 1):
            self.quad(((x + way * half, hood, near + 0.08), (x + way * half, hood, DEEP), (x + way * half * 0.6, self.top, DEEP), (x + way * half * 0.6, self.top, near + 0.45)), (way * 0.94, -0.35, 0), 0.5, 0.6)
        glow = k.glow
        glow.shift = np.zeros(2)
        for _ in range(20 if great else 10):
            a, b = r.uniform(-0.8, 0.8) * half * 0.7, r.uniform(-0.24, 0.24)
            heat = r.uniform(0.6, 1.9)
            size = r.uniform(0.04, 0.09)
            f = self.s.frame(self.u + x + a, tall, -(d + b)).on(turn=r.uniform(0, 90), pitch=r.uniform(-20, 20))
            k.plain(glow, f, (-size, size), (-0.03, size * 0.9), (-size, size), (heat, 0.17 * heat * heat, 0.012 * heat), skip="d", spread=0)
        # Tongues of fire, none like another, each of two leaves across each other.
        for i in range(9 if great else 5):
            a, b = r.uniform(-0.62, 0.62) * half * 0.6, r.uniform(-0.16, 0.16)
            high = r.uniform(0.22, 0.42) * (1.5 if i == 0 else 1.0) * (1.0 if great else 0.72) * (1.25 - abs(a) / half)
            broad, lean, turn = high * r.uniform(0.16, 0.24), r.uniform(-0.35, 0.35) * high, r.uniform(0, pi)
            for t in (turn, turn + pi / 2):
                way = vec(cos(t), 0, sin(t))
                p = lambda e, y, l=0.0: self.at(x + a + way[0] * e + l, tall + y, d + b + way[2] * e)
                ring = [p(-broad * 0.7, 0), p(broad * 0.7, 0), p(broad, high * 0.32, lean * 0.1), p(broad * 0.45, high * 0.68, lean * 0.5), p(0, high, lean), p(-broad * 0.5, high * 0.6, lean * 0.45), p(-broad, high * 0.28, lean * 0.1)]
                glow.brush = vec(1, 1, 1)
                tones = [vec(1.9, 1.05, 0.28)] * 2 + [vec(1.9, 0.85, 0.15), vec(1.5, 0.45, 0.05), vec(0.8, 0.14, 0.01), vec(1.5, 0.50, 0.06), vec(1.9, 0.90, 0.17)]
                glow.face(ring, self.s.out if abs(cos(t)) > 0.7 else self.s.along, [(0, 0)] * 7, tones=tones)

    def bench(self, x):
        """Where they work, before the light: a board on legs with a frame of glass on it, and a tub."""
        d = WALL + 0.55
        self.box((x - 0.5, x + 0.5), (0.80, 0.87), (d, d + 0.5), 0.5, skip="d", step=0.5)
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


def workshop(k, mason, s, u, shape, r, stone):
    """An open workshop in the wall. `s` lies in the wall with its zero on the street, and `shape` is half
    the breadth of the opening, where its arch begins, how much that rises (0 for a lintel) and how
    much of a fire there is."""
    half, foot, rise, _ = shape
    room = Room(k, s, u, shape, r)
    room.build()
    n = 10 if half > 1.1 else 8
    edge = outline(half, foot, rise, n)
    # Its stones go through the wall. Those far in have the light of the fire and no other.
    lap = 0.11 if rise else 0.0
    for (x0, y0), (x1, y1) in zip(edge, edge[1:]):
        way = vec(y0 - y1, x1 - x0)
        way = way / max(np.linalg.norm(way), 1e-9)
        way = way if way @ (vec(0, foot * 0.7) - (vec(x0, y0) + (x1, y1)) / 2) > 0 else -way
        k.tint(k.cut, stone * vec(0.92, 0.80, 0.66), 0.12)
        corners = [s.at(u + x0, y0, lap), s.at(u + x1, y1, lap), s.at(u + x1, y1, -0.17), s.at(u + x0, y0, -0.17)]
        long = float(np.hypot(x1 - x0, y1 - y0))
        k.cut.face(corners, s.way(way[0], way[1], 0), [(0, 0), (long, 0), (long, 0.28), (0, 0.28)])
        room.quad(((x0, y0, 0.17), (x1, y1, 0.17), (x1, y1, WALL), (x0, y0, WALL)), (way[0], way[1], 0), 1.1, 0.9)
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
    # The doorstep, worn, and a leaf of the door folded back into the room.
    k.plain(k.cut, s.frame(u, 0, 0), (-half, half), (-0.3, 0.035), (-WALL, 0.09), stone * 0.75, skip="bd")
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
    shift = r.uniform(-0.12, 0.12, ny)
    for j in range(ny):
        y0, y1 = (y[0] + 0.03 + (high - 0.10) * e / ny for e in (j, j + 1))
        cuts = [x[0] + 0.03 + (wide - 0.06) * min(1, max(0, (i + (shift[j] if 0 < i < nx else 0)) / nx)) for i in range(nx + 1)]
        for a, b in zip(cuts, cuts[1:]):
            hue = GLASS[hues[int(r.integers(len(hues)))]] * r.uniform(0.6, 1.35)
            m.brush = colour(hue)
            m.quad(g.at(a + 0.011, y0 + 0.011, 0.007), g.at(b - 0.011, y0 + 0.011, 0.007), g.at(b - 0.011, y1 - 0.011, 0.007), g.at(a + 0.011, y1 - 0.011, 0.007), normal=g.z)
    tone = OAK * r.uniform(0.40, 0.60)
    for e in x:
        k.plain(k.oak, g, (e - 0.025, e + 0.025), (0, high + 0.03), (-0.03, 0.022), tone, skip="bd")
    for e in (0.03, high):
        k.plain(k.oak, g, x, (e - 0.025, e + 0.025), (-0.03, 0.02), tone, skip="blr", grain=0)


def panels(k, f, r, sizes, hues, on=0.0):
    """Some of them, one before the other, against the wall, or against what stands so far out from it."""
    x = 0.0
    for n, (wide, high) in enumerate(sizes):
        lean = r.uniform(6, 9)
        foot = max(0.17, on + 0.03 + high * tan(lean * pi / 180)) if on else 0.17
        leaded(k, f.on(x + wide / 2, 0, foot + 0.07 * n, turn=r.uniform(-3, 3)), wide, high, r, hues[n % len(hues)], lean=lean, cells=(max(2, round(wide / 0.24)), max(3, round(high / 0.28))))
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
    k.glow.brush, k.glow.shift = vec(1, 1, 1), np.zeros(2)
    for t in (0.0, pi / 2):
        way = vec(cos(t), 0, sin(t))
        p = lambda e, y: f.at(way[0] * e, y, way[2] * e)
        k.glow.face([p(-0.016, 0.07), p(0.016, 0.07), p(0.024, 0.12), p(0, 0.20), p(-0.024, 0.12)], f.z if t == 0 else f.x, [(0, 0)] * 5, tones=[vec(1.9, 1.05, 0.28)] * 3 + [vec(1.6, 0.55, 0.06), vec(1.9, 1.05, 0.28)])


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


def blocks(k, f, r):
    """Bricks for the hearth, and one that has cracked."""
    for x, z, turn, size in ((0, 0, 8, (0.34, 0.17, 0.22)), (0.33, 0.06, -24, (0.30, 0.14, 0.20)), (0.12, 0.02, 40, (0.28, 0.13, 0.18))):
        y = 0.17 if x == 0.12 else 0.0
        w, h, d = size
        k.block(f.on(x, y, z, turn=turn), (-w / 2, w / 2), (0, h), (-d / 2, d / 2), base=vec(0.52, 0.40, 0.31) * r.uniform(0.7, 1.1), skip="d")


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
    """One of the things on the street, by its name in `streets.py`."""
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
    elif what == "blocks":
        blocks(k, f, r)
    elif what == "coal":
        # Charcoal for the fires, tipped out where there was room.
        k.heap(k.dark, f, (0.62, 0.42), 0.34, colour((0.013, 0.012, 0.012)), n=9, rings=3, rough=0.3, seed=int(r.integers(99)))
    elif what == "crates":
        crate(k, f, (1.0, 0.62, 0.62), r)
        crate(k, f.on(0.06, 0.62, -0.03, turn=r.uniform(-9, 9)), (0.8, 0.40, 0.52), r)
    elif what == "panels":
        panels(k, f, r, ((0.84, 1.45), (0.70, 1.02), (0.55, 0.66)), (("green", "teal", "pale"), warm, cold), on=0.13)
    elif what == "tall panels":
        panels(k, f, r, ((0.62, 1.62), (0.66, 1.18)), (cold, ("wine", "red", "wine", "amber")), on=0.13)
    elif what == "panel":
        panels(k, f, r, ((0.56, 1.25),), (warm,))
    else:
        raise KeyError(what)
