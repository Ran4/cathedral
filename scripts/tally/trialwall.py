"""The wall of the terrace under the Dawn Bearer, across the way from the hall of the glaziers' guild.

Whoever becomes a master of the guild makes a light for it, and it hangs here, where all who go to the Wickmarket see it:
three to a bay, in niches with lime behind them, under a roof of tiles for the hail. In F.288 the lodge of the masons
accused the guild of sorcery in glass, and three journeymen were put to the Question. Two were carried home and one to
his grave. For them the guild has the middle bay: two of its lights are of glass without any colour, and between them
is an empty frame.

Beside them the court of the statue sheds its rain through a beast of stone, and one who sells to the pilgrims there lets
a basket down to those who go by below. Farther on, where the wall looks out on the Wickmarket, the chandlers have
painted their sign on it, a candle between two bees. Only the city that climbs has this wall. Nothing here comes
lower than LOW over the street, but for what lies as flat on the wall as paint does.
"""
from math import cos, pi, sin

import numpy as np

import far as afar
from frame import LIME, OLD, Carpenter
from glaziers import LEAD, colour
from kit import UP, Arch, Mason, Side, noise, unit, vec

# The wall in the plan (crates/cathedral-sim/src/terrain/walls.tsv), and half its breadth.
LINES, HALF = ((-111.0, 194.0), (-72.01, 208.51), (-54.27, 219.77), (-33.0, 220.0)), 0.25
# What there is between its buttresses: on which stretch, from and to along it, the highest street before it, the lowest
# court behind it, and what.
BAYS = [
    (0, 3.84, 10.03, 14.12, 19.29, "beast"), (0, 10.77, 16.96, 13.98, 19.58, "lights"), (0, 17.70, 23.90, 13.98, 19.84, "lights"), (0, 24.64, 30.83, 14.08, 19.87, "lights"),
    (0, 31.57, 37.77, 14.20, 20.00, "seller"), (1, 3.87, 10.14, 14.22, 19.87, "ties"), (1, 10.88, 17.14, 14.22, 19.68, "green"), (2, 3.92, 10.27, 14.37, 19.44, "sign"), (2, 11.01, 17.36, 14.37, 19.42, "ties"),
]
# The court over the buttresses beside the lights. They stand 0.8 m out and come up higher than the eaves of the roof, so
# each bay has a roof of its own, from the side of one to that of the next.
ROOF = [(10.40, 19.57), (17.33, 19.83), (24.27, 19.86), (31.20, 19.99)]
BUTTRESS = 0.55
LOW = 1.92
STONE, WARM = vec(1.18, 1.14, 1.05), vec(0.80, 0.76, 0.69)
IRON = (0.022, 0.021, 0.021)
# Glass before a wall. The light goes in through it, comes back from the lime and goes out through it again, so what is red,
# blue or green is much darker than in a window, and what is pale hardly darker at all.
HUES = dict(
    ruby=vec(0.130, 0.020, 0.018), blue=vec(0.020, 0.036, 0.115), sea=vec(0.020, 0.066, 0.070), leaf=vec(0.027, 0.076, 0.026), gold=vec(0.330, 0.170, 0.028),
    wine=vec(0.064, 0.020, 0.042), straw=vec(0.300, 0.250, 0.125), clear=vec(0.240, 0.265, 0.245), milk=vec(0.330, 0.320, 0.275),
)
# Border, its other colour, ground, what the picture stands on, what is drawn in it and how the light is laid out: every
# master has their own hand.
LIGHTS = {
    1: [("ruby", "gold", "blue", "milk", "fish", "oval"), ("blue", "straw", "ruby", "gold", "bell", "three"), ("leaf", "gold", "straw", "blue", "boat", "rose")],
    2: ["clear", None, "clear"],
    3: [("gold", "wine", "sea", "straw", "jug", "rose"), ("sea", "milk", "wine", "gold", "bird", "oval"), ("ruby", "straw", "leaf", "gold", "lamp", "oval")],
}
# What one sees of each of them from far away, measured in the packed file: the mean of its ground with the border and the lead,
# and that of the greatest piece in it. The simple form takes over at once, so it has to be as light as the other.
MEANS = dict(
    fish=(vec(0.088, 0.057, 0.059), vec(0.208, 0.182, 0.158)), bell=(vec(0.099, 0.051, 0.041), vec(0.139, 0.081, 0.044)), boat=(vec(0.138, 0.112, 0.065), vec(0.114, 0.092, 0.071)),
    jug=(vec(0.097, 0.081, 0.050), vec(0.104, 0.089, 0.058)), bird=(vec(0.085, 0.062, 0.065), vec(0.190, 0.109, 0.038)), lamp=(vec(0.083, 0.082, 0.039), vec(0.194, 0.109, 0.036)),
    clear=(vec(0.194, 0.216, 0.194),),
)
# Every piece with its colour: 0 is the first of the picture, 1 the second. They go from -1 to 1.
DRAWN = {
    "fish": [
        (0, [(-0.98, 0.02), (-0.70, 0.30), (-0.52, 0.36), (-0.52, -0.34), (-0.70, -0.24)]), (1, [(-0.48, 0.37), (-0.12, 0.42), (-0.12, -0.40), (-0.48, -0.35)]),
        (0, [(-0.08, 0.42), (0.22, 0.32), (0.22, -0.30), (-0.08, -0.40)]), (1, [(0.26, 0.30), (0.56, 0.10), (0.56, -0.08), (0.26, -0.28)]),
        (0, [(0.60, 0.08), (0.98, 0.50), (0.86, 0.02)]), (0, [(0.60, -0.06), (0.86, -0.02), (0.98, -0.48)]), (1, [(-0.30, 0.46), (0.10, 0.44), (0.02, 0.74)]),
    ],
    "bell": [
        (0, [(-0.36, 0.46), (0.36, 0.46), (0.20, 0.76), (-0.20, 0.76)]), (1, [(-0.44, 0.10), (0.44, 0.10), (0.37, 0.42), (-0.37, 0.42)]), (0, [(-0.52, -0.34), (0.52, -0.34), (0.45, 0.06), (-0.45, 0.06)]),
        (1, [(-0.80, -0.62), (0.80, -0.62), (0.56, -0.38), (-0.56, -0.38)]), (0, [(-0.15, -0.66), (0.15, -0.66), (0.10, -0.94), (-0.10, -0.94)]), (0, [(-0.09, 0.80), (0.09, 0.80), (0.12, 0.98), (-0.12, 0.98)]),
    ],
    "boat": [
        (0, [(-0.92, -0.28), (0.92, -0.28), (0.62, -0.62), (-0.62, -0.62)]), (1, [(0.05, -0.18), (0.05, 0.92), (0.74, -0.18)]), (0, [(-0.05, -0.18), (-0.62, -0.18), (-0.05, 0.62)]),
        (1, [(-0.95, -0.70), (-0.35, -0.70), (-0.65, -0.88)]), (1, [(-0.30, -0.70), (0.30, -0.70), (0.0, -0.90)]), (1, [(0.35, -0.70), (0.95, -0.70), (0.65, -0.88)]),
    ],
    "jug": [
        (0, [(-0.36, -0.90), (0.36, -0.90), (0.54, -0.52), (-0.54, -0.52)]), (1, [(-0.56, -0.48), (0.56, -0.48), (0.54, -0.08), (-0.54, -0.08)]), (0, [(-0.52, -0.04), (0.52, -0.04), (0.26, 0.34), (-0.26, 0.34)]),
        (1, [(-0.25, 0.38), (0.25, 0.38), (0.34, 0.86), (-0.44, 0.86)]), (0, [(0.36, 0.62), (0.80, 0.52), (0.80, 0.36), (0.33, 0.46)]), (0, [(0.66, 0.34), (0.82, 0.34), (0.70, -0.08), (0.56, -0.02)]),
    ],
    "lamp": [
        (0, [(-0.50, -0.86), (0.50, -0.86), (0.42, -0.62), (-0.42, -0.62)]), (1, [(-0.36, -0.58), (-0.04, -0.58), (-0.04, 0.16), (-0.36, 0.16)]), (1, [(0.04, -0.58), (0.36, -0.58), (0.36, 0.16), (0.04, 0.16)]),
        (0, [(-0.52, 0.20), (0.52, 0.20), (0.14, 0.62), (-0.14, 0.62)]), (0, [(-0.13, 0.66), (0.13, 0.66), (0.19, 0.80), (0.0, 0.96), (-0.19, 0.80)]),
    ],
    "bird": [
        (0, [(-0.98, 0.34), (-0.66, 0.40), (-0.66, 0.26)]), (1, [(-0.62, 0.18), (-0.62, 0.46), (-0.36, 0.56), (-0.20, 0.36), (-0.32, 0.10)]), (0, [(-0.30, 0.06), (-0.16, 0.34), (0.30, 0.06), (0.36, -0.30), (-0.14, -0.40)]),
        (1, [(-0.02, 0.30), (0.40, 0.90), (0.62, 0.86), (0.34, 0.06)]), (0, [(0.38, 0.02), (0.98, -0.02), (0.98, -0.22), (0.41, -0.26)]), (1, [(-0.04, -0.44), (0.06, -0.42), (0.02, -0.80), (-0.08, -0.80)]),
    ],
}


class Pointed(Arch):
    """A pointed arch: two arcs that meet over the middle. It has to be higher than half its breadth."""

    def at(self, turn, grow=0.0):
        way = 1.0 if turn <= pi / 2 else -1.0
        part = min(turn, pi - turn) / (pi / 2)
        r = (self.a**2 + self.b**2) / (2 * self.a)
        off = r - self.a
        most = np.arccos(off / (r + grow))
        return self.u + way * ((r + grow) * cos(part * most) - off), self.y + (r + grow) * sin(part * most)

    def holds(self, u, y, grow=0.0):
        x, r = abs(u - self.u), (self.a**2 + self.b**2) / (2 * self.a)
        return x < self.a + grow and (y < self.y or (x + r - self.a) ** 2 + (y - self.y) ** 2 < (r + grow) ** 2)

    def ring_of(self, foot, grow=0.0, n=7):
        """Its outline from the right foot over the top to the left one."""
        arc = [self.at(t, grow) for t in np.linspace(0, pi, 2 * n + 1)]
        return [(self.u + self.a + grow, foot), *arc, (self.u - self.a - grow, foot)]


def clip(piece, ring):
    """What of a piece lies in a ring that bends outwards everywhere and goes round against the clock."""
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        side = lambda p: (bx - ax) * (p[1] - ay) - (by - ay) * (p[0] - ax)
        out = []
        for p, q in zip(piece, piece[1:] + piece[:1]):
            a, b = side(p), side(q)
            if a >= 0:
                out.append(p)
            if (a >= 0) != (b >= 0):
                t = a / (a - b)
                out.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
        piece = out
        if len(piece) < 3:
            return []
    return piece


def area(q):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(q, q[1:] + q[:1])) / 2


def wall(h, stretch=0):
    """The face of the wall as a side to build on, with heights over the floor of the house `h`."""
    (ax, az), (bx, bz) = LINES[stretch:stretch + 2]
    way = unit(vec(bx - ax, 0, bz - az))
    out = vec(-way[2], 0, way[0])
    o = vec(ax - h.street.middle[0], -h.under["lift"], az - h.street.middle[1]) + out * HALF
    return Side(o, way, out)


def glass(k, s, ring, d, hue, tone=1.0):
    k.dark.brush, k.dark.shift = colour(HUES[hue] * tone), np.zeros(2)
    k.dark.face([s.at(*p, d) for p in ring], s.out, [(0, 0)] * len(ring))


def light(k, s, arch, foot, d, kind, r):
    """A light in its lead: a border, a ground of lozenges, and three greater ones with something drawn in them. One of
    clear glass has the lozenges alone."""
    ring = arch.ring_of(foot)
    k.dark.brush, k.dark.shift = colour(LEAD * 1.3), np.zeros(2)
    k.dark.face([s.at(*p, d) for p in ring], s.out, [(0, 0)] * len(ring))
    plain = kind == "clear"
    band = 0.02 if plain else 0.10
    inner = Pointed(arch.u, arch.y, arch.a - band, arch.b - band * 1.5)
    field = inner.ring_of(foot + band)
    if not plain:
        edge, other, ground, great, drawn, how = kind
        outer = Pointed(arch.u, arch.y, arch.a - 0.014, arch.b - 0.02).ring_of(foot + 0.014)
        inside = Pointed(arch.u, arch.y, arch.a - band + 0.014, arch.b - band * 1.5 + 0.02).ring_of(foot + band - 0.014)
        # The long straight sides in pieces as long as a hand, and the arcs as they come.
        cuts = np.linspace(0, 1, 9)
        for (a, b, c, e) in zip(outer, outer[1:], inside[1:], inside):
            tall = abs(b[1] - a[1]) > 0.5
            for t0, t1 in zip(cuts, cuts[1:]) if tall else ((0.0, 1.0),):
                mix = lambda p, q, t: (p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t)
                g = 0.05 if tall else 0.06
                q = [mix(a, b, t0 + (t1 - t0) * g), mix(a, b, t1 - (t1 - t0) * g), mix(e, c, t1 - (t1 - t0) * g), mix(e, c, t0 + (t1 - t0) * g)]
                glass(k, s, q, d + 0.004, edge if r.random() < 0.62 else other, r.uniform(0.75, 1.25))
        for t0, t1 in zip(np.linspace(-1, 1, 7), np.linspace(-1, 1, 7)[1:]):
            a = arch.a - band
            glass(k, s, [(arch.u + a * t0 + 0.008, foot + 0.014), (arch.u + a * t1 - 0.008, foot + 0.014), (arch.u + a * t1 - 0.008, foot + band - 0.014), (arch.u + a * t0 + 0.008, foot + band - 0.014)], d + 0.004, edge if r.random() < 0.5 else other, r.uniform(0.75, 1.25))
    else:
        ground = "clear"
    half, high = 0.155 if plain else 0.125, 0.23 if plain else 0.19
    y, row = foot, 0
    while y < arch.y + arch.b + high:
        x = arch.u - arch.a - (half if row % 2 else 0.0)
        while x < arch.u + arch.a + half:
            g = 0.93
            q = clip([(x, y - high * g), (x + half * g, y), (x, y + high * g), (x - half * g, y)], field)
            if len(q) > 2 and area(q) > 0.0012:
                # Here and there a piece has been put in anew, and does not match.
                glass(k, s, q, d + 0.004, ground if plain or r.random() < 0.93 else other, r.uniform(0.80, 1.12) if plain else r.uniform(0.55, 1.15))
            x += 2 * half
        y, row = y + high, row + 1
    if plain:
        return
    long, px = arch.y + arch.b - foot, arch.u
    first, second = {"milk": ("ruby", "wine"), "gold": ("blue", "sea"), "blue": ("milk", "straw"), "straw": ("wine", "ruby")}[great]

    def lead(ring, out):
        k.dark.brush = colour(LEAD * 1.3)
        k.dark.face([s.at(*p, d + out) for p in ring], s.out, [(0, 0)] * len(ring))

    turning = lambda q: q if area(q) > 0 else q[::-1]

    def grown(q):
        """A piece with its lead round it."""
        q = np.array(q)
        mid = q.mean(0)
        return [tuple(p + (p - mid) / max(np.linalg.norm(p - mid), 1e-6) * 0.012) for p in q]

    round_ = lambda x, y, a, b, n: [(x + a * cos(t), y + b * sin(t)) for t in np.linspace(0, 2 * pi, n + 1)[:-1]]

    def rose(y, size, petals):
        """Petals round an eye, and between them small ones of the other colour."""
        lead(round_(px, y, size * 1.05, size * 1.05, 16), 0.006)
        for i in range(petals):
            a = 2 * pi * i / petals + pi / 2
            at = lambda r_, e: (px + size * r_ * cos(a + e), y + size * r_ * sin(a + e))
            w = pi / petals
            glass(k, s, [at(0.30, 0), at(0.62, -w * 0.72), at(0.86, -w * 0.55), at(0.97, 0), at(0.86, w * 0.55), at(0.62, w * 0.72)], d + 0.009, great, r.uniform(0.75, 1.1))
            glass(k, s, [at(0.72, w), at(0.96, w * 0.62), at(0.985, w), at(0.96, w * 1.38)], d + 0.009, edge, r.uniform(0.75, 1.1))
        glass(k, s, round_(px, y, size * 0.24, size * 0.24, 8), d + 0.010, other, 0.95)

    def picture(y, a, b, scale):
        """The thing itself on its own ground, in a ring of small pieces."""
        lead(round_(px, y, a * 1.05, b * 1.05, 18), 0.006)
        n = 14
        for i in range(n):
            t0, t1 = 2 * pi * (i + 0.05) / n, 2 * pi * (i + 0.95) / n
            glass(k, s, [(px + a * g * cos(t), y + b * g * sin(t)) for g, t in ((0.86, t0), (1.0, t0), (1.0, t1), (0.86, t1))], d + 0.009, edge if i % 2 else other, r.uniform(0.75, 1.15))
        # The ground is cut where the leads of the figure would come, so that no piece is greater than a hand.
        for i in range(6):
            t = np.linspace(2 * pi * (i + 0.02) / 6, 2 * pi * (i + 0.98) / 6, 4)
            glass(k, s, [(px + 0.01 * cos(t[1]), y + 0.01 * sin(t[1])), *((px + a * 0.83 * cos(e), y + b * 0.83 * sin(e)) for e in t)], d + 0.009, great, r.uniform(0.72, 1.02))
        for hue, part in DRAWN[drawn]:
            q = turning([(px + scale * x, y + scale * 1.08 * y_) for x, y_ in part])
            lead(grown(q), 0.012)
            glass(k, s, q, d + 0.014, second if hue else first, r.uniform(0.8, 1.1))

    if how == "oval":
        picture(foot + long * 0.45, 0.42, 0.62, 0.31)
        rose(foot + long * 0.82, 0.19, 5)
    elif how == "three":
        for t in (0.17, 0.47, 0.77):
            picture(foot + long * t, 0.33, 0.33, 0.20) if t == 0.47 else rose(foot + long * t, 0.30 if t < 0.5 else 0.26, 6)
    else:
        rose(foot + long * 0.66, 0.43, 8)
        picture(foot + long * 0.25, 0.37, 0.42, 0.25)


def frame(k, s, arch, foot, d, bars=(0.24, 0.50, 0.76)):
    """The iron that holds a light: round it, across it, and back into the wall."""
    iron = colour(IRON)
    ring = arch.ring_of(foot, 0.012, 5)
    for a, b in zip(ring, ring[1:] + ring[:1]):
        k.pole(s.at(*a, d), s.at(*b, d), 0.017, iron, k.dark, 4, 1.0, ends=False, spread=0.05)
    for t in bars:
        y = foot + (arch.y + arch.b - foot) * t
        x = arch.a + 0.05
        while not arch.holds(arch.u + x - 0.06, y):
            x -= 0.02
        k.pole(s.at(arch.u - x, y, d + 0.022), s.at(arch.u + x, y, d + 0.022), 0.011, iron, k.dark, 4, 1.0, ends=False, spread=0.05)


def niche(k, mason, s, u, soil, kind, r, simple):
    """One light in its place: cut stone round it, lime behind it, and iron that keeps it off the wall."""
    foot = soil + LOW + 0.16
    arch = Pointed(u, foot + 1.62, 0.62, 1.08)
    if simple:
        k.plaster.brush, k.plaster.shift = LIME * 1.01, np.zeros(2)
        ring = arch.ring_of(foot, 0.0, 2)
        k.plaster.face([s.at(*p, 0.02) for p in ring], s.out, [(0, 0)] * len(ring))
        back = arch.ring_of(foot, 0.22, 2)
        k.dark.brush = afar.plain("cut", STONE * 0.85)
        k.dark.face([s.at(*p, 0.012) for p in back], s.out, [(0, 0)] * len(back))
        if kind:
            ring = arch.ring_of(foot, -0.02, 2)
            ground, *great = MEANS[kind if kind == "clear" else kind[4]]
            k.dark.brush, k.dark.shift = colour(ground), np.zeros(2)
            k.dark.face([s.at(*p, 0.10) for p in ring], s.out, [(0, 0)] * len(ring))
            for hue in great:
                y = foot + (arch.y + arch.b - foot) * 0.47
                k.dark.brush = colour(hue)
                k.dark.face([s.at(u + 0.38 * cos(t), y + 0.54 * sin(t), 0.106) for t in np.linspace(0, 2 * pi, 9)[:-1]], s.out, [(0, 0)] * 8)
        return
    # The lime is thin at the foot, where the rain comes in.
    k.plaster.shift, own = r.uniform(0, 3, 2), r.uniform(0, 9)
    ring, rows = arch.ring_of(foot - 0.02, 0.10), np.linspace(foot - 0.02, arch.y + arch.b + 0.12, 7)
    for y0, y1 in zip(rows, rows[1:]):
        for x0, x1 in ((u - 0.75, u), (u, u + 0.75)):
            q = clip([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], ring)
            if len(q) < 3:
                continue
            k.plaster.brush = LIME * 1.20
            tones = [min(1.0, 0.55 + 0.35 * (y - foot)) * (1 + 0.22 * float(noise([(x * 2.1, y * 1.3, own)], 17)[0])) for x, y in q]
            k.plaster.face([s.at(*p, 0.014) for p in q], s.out, [(p[0], -p[1]) for p in q], tones=tones)
    mason.ring(s, arch, (0.02, 0.23), (0.0, 0.135), 8, STONE * r.uniform(0.92, 1.05), legs=1.62, uneven=0.010)
    frame(k, s, arch, foot + 0.02, 0.085)
    if kind:
        light(k, s, arch, foot + 0.02, 0.085, kind, r)
        return
    # Of the light that was to hang here there are only the ends of its leads, cut off along the iron.
    lead = colour(LEAD * 1.3)
    ring = [np.array(q) for q in arch.ring_of(foot + 0.02, -0.005, 5)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        long = np.linalg.norm(b - a)
        inward = np.array((-(b - a)[1], (b - a)[0])) / long
        for t in np.arange(0.5, max(1.0, round(long / 0.155))) / max(1.0, round(long / 0.155)):
            q, way = a + (b - a) * (t + r.uniform(-0.03, 0.03)), inward + (b - a) / long * r.choice((-0.75, 0.75))
            tip = q + way / np.linalg.norm(way) * r.uniform(0.035, 0.10)
            k.pole(s.at(*q, 0.085), s.at(*tip, 0.085 + r.uniform(-0.012, 0.025)), 0.006, lead, k.dark, 3, 0.9, spread=0.05)


def hood(k, wood, s, ends, r, simple):
    """The roof of tiles over the lights of a bay, between two buttresses, on brackets of oak."""
    (a, ta), (b, tb) = ends
    fall, a, b = (tb - ta) / (b - a), a + BUTTRESS, b - BUTTRESS
    ta, tb = ta + fall * BUTTRESS, tb - fall * BUTTRESS
    out, eaves, head = 0.72, -0.60, -0.15
    tone = vec(1.0, 0.96, 0.92) * r.uniform(0.92, 1.05)
    corners = s.at(a, ta + eaves, out), s.at(b, tb + eaves, out), s.at(b, tb + head, 0.0), s.at(a, ta + head, 0.0)
    at = lambda x: ta + (tb - ta) * (x - a) / (b - a)
    if simple:
        afar.tiles(k.tile, *corners, tone)
        k.oak.brush = OLD * 0.35
        k.oak.quad(s.at(a, ta + eaves - 0.16, out - 0.05), s.at(b, tb + eaves - 0.16, out - 0.05), s.at(b, tb + eaves, out - 0.05), s.at(a, ta + eaves, out - 0.05), normal=s.out)
        return
    wood.slope(*corners, sag=0.03, base=tone, step=0.62, thick=0.07, seed=int(r.integers(900)), verge="lr")
    oak = OLD * r.uniform(0.50, 0.62)
    k.beam(s.at(a, ta + eaves - 0.13, out - 0.12), s.at(b, tb + eaves - 0.13, out - 0.12), 0.12, 0.13, oak, cut=2.4)
    for x in np.linspace(a + 0.10, b - 0.10, 13):
        k.beam(s.at(x, at(x) + eaves - 0.05, out - 0.02), s.at(x, at(x) + head - 0.10, 0.02), 0.07, 0.08, oak * r.uniform(0.85, 1.1), chip=0, ends=False)
    third = (b - a) / 3
    for x in (a + 0.10, a + third, b - third, b - 0.10):
        wood.knee(s, x, at(x) + eaves - 0.19, out - 0.09, 0.50, oak, 0.12)


def relieving(k, mason, s, u, soil, top, r, simple):
    """An arch in the wall that takes the weight of the court off its foot."""
    # It springs from the buttresses, whose sides it goes into, and is of the stone of the wall, only better cut.
    arch = Arch((u[0] + u[1]) / 2, soil + 2.70, (u[1] - u[0]) / 2 - 0.16, 1.25)
    if simple:
        k.dark.brush = afar.plain("cut", WARM * 0.9)
        turn = np.linspace(0, pi, 9)
        for t0, t1 in zip(turn, turn[1:]):
            q = [arch.at(t0, 0.0), arch.at(t0, 0.42), arch.at(t1, 0.42), arch.at(t1, 0.0)]
            k.dark.face([s.at(*p, 0.02) for p in q], s.out, [(0, 0)] * 4)
        return
    mason.ring(s, arch, (0.0, 0.40), (-0.03, 0.085), 25, WARM * vec(0.94, 0.95, 0.99), uneven=0.030, spread=0.26)
    # Under it the wall lies a little deeper, and is darker for it.
    n = 14
    for t0, t1 in zip(np.linspace(0, pi, n + 1), np.linspace(0, pi, n + 1)[1:]):
        q = [arch.at(t0, 0.02), arch.at(t1, 0.02), arch.at(t1, -0.075), arch.at(t0, -0.075)]
        q = q if area(q) > 0 else q[::-1]
        k.dark.brush, k.dark.shift = colour((0.090, 0.084, 0.076)), np.zeros(2)
        k.dark.face([s.at(*p, 0.004) for p in q], s.out, [(0, 0)] * 4)


def cut_out(held, i, j, at):
    """What of a square in a grid lies where `held` is over nothing, with an edge that runs between its corners."""
    q, ends = [], ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))
    for a, b in zip(ends, ends[1:] + ends[:1]):
        pa, pb, ha, hb = np.array(at(*a)), np.array(at(*b)), held[a], held[b]
        if ha > 0:
            q.append(tuple(pa))
        if (ha > 0) != (hb > 0):
            q.append(tuple(pa + (pb - pa) * ha / (ha - hb)))
    return q


def beast(k, s, u, soil, top, r, simple):
    """The rain of the court comes out through the mouth of a beast, and has made the wall under it green."""
    y = top - 0.78
    # Under it the wall is dark and wet down to the street, and wider and paler the farther down. At its edges there is moss.
    n, m = 9, 14
    half = lambda t: 0.13 + 0.50 * t**0.8
    line = lambda i, j: u + (i / n * 2 - 1) * half(j / m) * (1 + 0.38 * float(noise([(3.0 if i < n / 2 else 9.0, j * 0.55, 5.1)], 7)[0]))
    fall = y - 0.10 - soil - 0.02
    wet = vec(0.017, 0.018, 0.015)
    if simple:
        k.dark.brush, k.dark.shift = colour(vec(0.057, 0.053, 0.025)), np.zeros(2)
        k.dark.face([s.at(*p, 0.006) for p in ((line(0, m), y - 0.10 - fall), (line(n, m), y - 0.10 - fall), (line(n, 0), y - 0.10), (line(0, 0), y - 0.10))], s.out, [(0, 0)] * 4)
        return
    # It is the stone of the wall that is wet, so it has the picture of a stone, and an edge that goes in and out.
    held = np.array([[1.0 - abs(i / n * 2 - 1) ** 1.7 * 1.25 + 0.38 * float(noise([(i * 0.8, j * 0.7, 2.2)], 11)[0]) for j in range(m + 1)] for i in range(n + 1)])
    for i in range(n):
        for j in range(m):
            q = cut_out(held, i, j, lambda i, j: (line(i, j), y - 0.10 - fall * j / m))
            if len(q) < 3:
                continue
            q = q if area(q) > 0 else q[::-1]
            k.cut.brush, k.cut.shift = vec(1, 1, 1), np.zeros(2)
            tones = []
            for px, py in q:
                side = min(1.0, abs(px - u) / max(half((y - 0.10 - py) / fall), 0.05))
                green_ = max(0.0, min(1.0, (side - 0.25) * 1.6 + 0.6 * float(noise([(px * 2.3, py * 1.9, 4.0)], 13)[0])))
                tones.append((vec(0.115, 0.112, 0.100) * (1 - green_) + vec(0.155, 0.185, 0.095) * green_) * (1 + 0.8 * side**3))
            k.cut.face([s.at(*p, 0.006) for p in q], s.out, [(p[0], -p[1]) for p in q], tones=tones)
    # A beast that lies on its belly and looks out over the street, with its paws under its jaw.
    f = s.frame(u, y, 0.0)
    stone = STONE * 0.55
    k.block(f, (-0.24, 0.24), (-0.26, -0.14), (-0.1, 0.30), stone * 1.1, 0.025, skip="b")
    k.beam(f.at(0, 0.02, -0.08), f.at(0, 0.10, 0.62), 0.34, 0.32, stone, chip=0.06, m=k.cut)
    k.beam(f.at(0, 0.12, 0.52), f.at(0, 0.20, 0.98), 0.27, 0.26, stone * 1.05, chip=0.05, m=k.cut)
    k.beam(f.at(0, 0.17, 0.90), f.at(0, 0.15, 1.20), 0.18, 0.13, stone * 1.08, chip=0.03, m=k.cut)
    k.beam(f.at(0, 0.02, 0.84), f.at(0, -0.02, 1.12), 0.15, 0.06, stone * 0.9, chip=0.015, m=k.cut)
    for way in (-1, 1):
        k.beam(f.at(way * 0.09, 0.28, 0.66), f.at(way * 0.19, 0.50, 0.56), 0.09, 0.05, stone, chip=0.012, m=k.cut)
        k.beam(f.at(way * 0.19, -0.04, 0.10), f.at(way * 0.17, -0.12, 0.62), 0.11, 0.12, stone * 0.95, chip=0.025, m=k.cut)
        k.dark.brush, k.dark.shift = colour((0.012, 0.012, 0.010)), np.zeros(2)
        k.dark.face([f.at(way * 0.142, 0.21 + 0.030 * sin(t), 0.80 + 0.038 * cos(t)) for t in np.linspace(0, 2 * pi, 7)[:-1]], f.x * way, [(0, 0)] * 6)
    # What grows where it is always damp.
    for _ in range(13):
        j = r.uniform(0.06, 0.62)
        fern(k, s, u + r.choice((-1, 1)) * half(j) * r.uniform(0.75, 1.15), y - 0.10 - fall * j, r)


def fern(k, s, u, y, r, size=1.0):
    """A tuft that hangs out of a joint."""
    green = vec(0.050, 0.072, 0.026) * r.uniform(0.7, 1.35)
    for i in range(int(r.integers(6, 10))):
        lean, long = r.uniform(-1.0, 1.0), r.uniform(0.09, 0.19) * size
        root, tip = s.at(u, y, 0.0), s.at(u + lean * long * 0.8, y - long * r.uniform(0.15, 0.75), min(0.15, long * 0.65))
        mid = (root + tip) / 2 + UP * long * 0.22 + s.out * 0.02
        wide = s.along * 0.021 * size + UP * 0.012
        for a, b, w0, w1 in ((root, mid, 0.5, 1.0), (mid, tip, 1.0, 0.1)):
            k.dark.brush, k.dark.shift = colour(green * r.uniform(0.8, 1.2)), np.zeros(2)
            q = [a - wide * w0, b - wide * w1, b + wide * w1, a + wide * w0]
            for way in (1, -1):
                k.dark.face(q if way > 0 else q[::-1], (s.out + UP * 0.6) * way, [(0, 0)] * 4)


def seller(k, wood, s, u, soil, top, r, simple):
    """A stall at the edge of the court above: its awning goes out over the wall, and a basket comes down on a line."""
    a, b = u[0] + 0.95, u[1] - 1.35
    n, m = (6, 1) if simple else (12, 6)
    high, low, back, out = top + 2.95, top + 2.05, -1.05, 1.25
    dyes = (vec(0.400, 0.060, 0.040), vec(0.560, 0.470, 0.330))
    from yard import CANVAS

    point = lambda i, j: s.at(a + (b - a) * i / n, high + (low - high) * (j / m) ** 1.25 - 0.10 * sin(pi * j / m) - 0.05 * sin(pi * i / n) * (j / m) - (0.04 * abs(sin(1.5 * pi * i / n * 4)) if j == m and not simple else 0), back + (out - back) * j / m)
    for i in range(n):
        for j in range(m):
            q = [point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1)]
            up = np.cross(q[1] - q[0], q[3] - q[0])
            up = up if up[1] > 0 else -up
            for way in (1, -1):
                k.cloth.brush, k.cloth.shift = dyes[(i // (1 if simple else 2)) % 2] / CANVAS * (1.0 if way > 0 else 0.62), np.zeros(2)
                k.cloth.face(q if way > 0 else q[::-1], up * way, [(0, 0), (1, 0), (1, 1), (0, 1)])
    oak = OLD * 0.62
    x = b - 0.45
    tip = 1.02
    if simple:
        for e in (a + 0.06, b - 0.06):
            afar.flat(k.oak, s, (e - 0.05, e + 0.05), (top - 0.75, low + 0.25), 0.14, oak * 0.6)
        return
    for e in (a + 0.06, b - 0.06):
        # Its posts are made fast to the face of the wall, not on the court.
        k.beam(s.at(e, top - 0.80, 0.09), s.at(e, low + 0.42, 0.09), 0.10, 0.11, oak, up=s.out)
        k.beam(s.at(e, low + 0.42, 0.06), s.at(e, low + 0.02, out - 0.06), 0.07, 0.08, oak, chip=0.006)
        k.beam(s.at(e, low - 0.70, 0.12), s.at(e, low + 0.14, 0.80), 0.06, 0.07, oak * 0.9, chip=0.006)
        for y in (top - 0.65, top - 0.20):
            k.plain(k.dark, s.frame(e, y, 0.0), (-0.09, 0.09), (-0.025, 0.025), (0.0, 0.155), colour(IRON), skip="b")
    k.beam(s.at(a - 0.08, low + 0.05, out - 0.05), s.at(b + 0.08, low + 0.05, out - 0.05), 0.07, 0.08, oak, chip=0.006)
    k.beam(s.at(x, top + 1.02, 0.02), s.at(x, top + 1.10, tip + 0.12), 0.10, 0.12, oak)
    k.beam(s.at(x, top + 0.30, 0.06), s.at(x, top + 0.98, tip * 0.62), 0.07, 0.08, oak * 0.9, chip=0.006)
    end = s.frame(x, top + 1.02, tip)
    k.pulley(end, 0.12, OLD * 0.5)
    import cartway

    deep, load = soil + 2.72, None
    knot = s.at(x, deep + 0.62, tip)
    k.rope([end.at(0, -0.20, 0), knot], 0.014, base=(0.36, 0.27, 0.17), n=4, parts=6)
    load = s.frame(x, deep, tip)
    cartway.basket(k, load, 0.25, 0.26)
    for t in np.linspace(0, 2 * pi, 4)[:-1]:
        k.rope([knot, load.at(0.24 * cos(t), 0.25, 0.24 * sin(t))], 0.010, base=(0.36, 0.27, 0.17), n=4)
    for i in range(7):
        t = i * 2.4
        k.dark.brush = colour(vec(0.330, 0.190, 0.080) * r.uniform(0.75, 1.2))
        k.lathe(k.dark, load.on(0.115 * cos(t) * (i > 0), 0.17 + 0.05 * (i % 2), 0.115 * sin(t) * (i > 0)), [(0.02, 0.0), (0.085, 0.02), (0.088, 0.05), (0.05, 0.085), (0.0, 0.095)], n=8)


def ties(k, s, u, soil, top, r, simple):
    """Where the wall has leant out they have drawn it back, with iron rods to the court and crosses of iron before them, and
    have set new stones."""
    y, middle = soil + LOW + 0.06, (u[0] + u[1]) / 2 + 0.25
    if simple:
        end = min(top - 2.03, y + 8 * 0.235)
        ring = [(-1.60, y), (1.85, y), (2.05, (y + end) / 2), (1.70, end), (-1.45, end), (-1.80, (y + end) / 2)]
        k.dark.brush, k.dark.shift = afar.plain("cut", WARM * vec(0.96, 0.97, 1.02) * 0.80), np.zeros(2)
        k.dark.face([s.at(middle + x, high, 0.02) for x, high in ring], s.out, [(0, 0)] * len(ring))
        return
    iron = colour(vec(0.050, 0.030, 0.021))
    for x, y_ in ((u[0] + 1.55, top - 1.35), (u[1] - 1.35, top - 1.55)):
        for turn in (38, -52):
            f = s.frame(x, y_, 0.0).on(roll=turn)
            k.plain(k.dark, f, (-0.40, 0.40), (-0.035, 0.035), (0.0, 0.035), iron, skip="b")
            for way in (-1, 1):
                k.plain(k.dark, f.on(way * 0.40, 0, 0, roll=way * 48), sorted((0.0, way * 0.13)), (-0.03, 0.03), (0.0, 0.034), iron, skip="b")
        k.pole(s.at(x, y_, 0.03), s.at(x, y_, 0.075), 0.055, iron, k.dark, 6, 0.9)
    for row in range(8):
        if y > top - 2.15:
            break
        reach = 1.75 * (1 - ((row - 2.6) / 6.2) ** 2) ** 0.5
        x, end, high = middle - reach + r.uniform(-0.35, 0.35), middle + reach + r.uniform(-0.35, 0.35), r.uniform(0.17, 0.30)
        while x < end:
            wide = r.uniform(0.24, 0.66)
            k.block(s.frame(), (x + 0.008, x + wide - 0.008), (y + 0.008, y + high - 0.008), (-0.05, 0.026 + r.uniform(-0.012, 0.014)), WARM * vec(0.96, 0.97, 1.02) * r.uniform(0.70, 1.15), 0.018, spread=0.18, skip="b")
            x += wide
        y += high


def green(k, s, u, top, r, simple):
    """What grows in the court hangs down over the wall, in strands of leaves."""
    wide = u[1] - u[0] - 0.5
    reach = lambda t: 0.45 + 3.1 * max(0.0, 0.5 + 0.5 * float(noise([(t * 5.2, 0.0, 1.7)], 21)[0])) * sin(pi * min(1.0, t * 1.15 + 0.06)) ** 0.7
    if simple:
        at = np.linspace(0, 1, 9)
        for t0, t1 in zip(at, at[1:]):
            q = [(u[0] + 0.25 + wide * t0, top + 0.24 - reach(t0)), (u[0] + 0.25 + wide * t1, top + 0.24 - reach(t1)), (u[0] + 0.25 + wide * t1, top + 0.26), (u[0] + 0.25 + wide * t0, top + 0.26)]
            k.dark.brush, k.dark.shift = colour(vec(0.030, 0.043, 0.018)), np.zeros(2)
            k.dark.face([s.at(*p, 0.05) for p in q], s.out, [(0, 0)] * 4)
        return
    for n in range(84):
        t = min(1.0, max(0.0, (n + r.uniform(0, 1)) / 84))
        x, y, long, d = u[0] + 0.25 + wide * t, top + 0.26, reach(t) * r.uniform(0.45, 1.15), r.uniform(0.04, 0.11)
        shade = r.uniform(0.55, 1.25)
        while long > 0:
            size, x = r.uniform(0.055, 0.100), x + r.uniform(-0.045, 0.045)
            turn, out = r.uniform(-0.7, 0.7), r.uniform(-0.3, 0.8)
            way, up = s.along * cos(turn) + UP * sin(turn), UP * cos(turn) - s.along * sin(turn)
            tip = s.at(x, y, d) - up * size * 1.25 + s.out * size * 0.35
            q = [tip, s.at(x, y, d) + way * size * 0.85, s.at(x, y, max(0.01, d - 0.03)) + up * size * 0.7, s.at(x, y, d) - way * size * 0.85]
            leaf = vec(0.034, 0.050, 0.020) * shade * r.uniform(0.6, 1.5)
            k.dark.brush, k.dark.shift = colour(leaf), np.zeros(2)
            k.dark.face(q, s.out + UP * out + s.along * turn * 0.8, [(0, 0)] * 4)
            y, long, d = y - size * 1.35, long - size * 1.35, max(0.03, d - 0.004)


def sign(k, s, u, soil, top, r, simple):
    """The sign of the chandlers, a candle between two bees on a ground of lime, as high as the wall lets them. It has been
    painted over more than once, and the rain takes it off again from below."""
    x, half, foot, head = (u[0] + u[1]) / 2, 2.25, soil + LOW + 0.05, top - 0.55
    long = head - foot
    if simple:
        k.plaster.brush, k.plaster.shift = LIME * 0.86, np.zeros(2)
        q = [(x + a * half, foot + b * long) for a, b in ((-0.93, 0.16), (-0.35, 0.05), (0.30, 0.02), (0.92, 0.10), (0.98, 0.70), (0.62, 0.90), (-0.55, 0.92), (-0.98, 0.72))]
        k.plaster.face([s.at(*p, 0.012) for p in q], s.out, [(p[0], -p[1]) for p in q])
    else:
        # The lime ends where it has flaked off, along a line that goes in and out.
        n, m = 26, 18
        at = lambda i, j: (x + half * (i / n * 2 - 1), foot + long * j / m)

        def thick(i, j):
            a, b = abs(i / n * 2 - 1), j / m
            return min(1 - a, (1 - b) * 0.9, b * 0.8) * 5 - 0.45 + 0.75 * float(noise([(i * 0.42, j * 0.42, 3.3)], 5)[0]) + 0.35 * float(noise([(i * 1.1, j * 1.1, 1.3)], 6)[0])

        held = np.array([[thick(i, j) for j in range(m + 1)] for i in range(n + 1)])
        for i in range(n):
            for j in range(m):
                q = cut_out(held, i, j, at)
                if len(q) < 3:
                    continue
                damp = 0.58 + 0.42 * min(1, j / m * 2.0)
                k.plaster.brush, k.plaster.shift = LIME * 1.05 * damp, np.zeros(2)
                k.plaster.face([s.at(*p, 0.012) for p in q], s.out, [(p[0], -p[1]) for p in q], tones=[0.92 + 0.14 * float(noise([(p[0] * 1.7, p[1] * 1.7, 0.4)], 9)[0]) for p in q])

    def paint(points, tone, d=0.018):
        q = points if area(points) > 0 else points[::-1]
        k.plaster.brush, k.plaster.shift = np.asarray(tone, float), np.zeros(2)
        k.plaster.face([s.at(*p, d) for p in q], s.out, [(p[0], -p[1]) for p in q])

    ochre, red, soot, wax = vec(1.05, 0.62, 0.18), vec(0.72, 0.17, 0.10), vec(0.16, 0.13, 0.11), vec(1.55, 1.38, 0.98)
    low, tall = foot + long * 0.16, foot + long * 0.70
    paint([(x - 0.27, low), (x + 0.27, low), (x + 0.27, tall), (x - 0.27, tall)], soot, 0.016)
    paint([(x - 0.23, low + 0.03), (x + 0.23, low + 0.03), (x + 0.23, tall - 0.04), (x - 0.23, tall - 0.04)], wax)
    paint([(x - 0.52, low - 0.14), (x + 0.52, low - 0.14), (x + 0.40, low + 0.02), (x - 0.40, low + 0.02)], ochre)
    flame_ = [(x + a, tall + b) for a, b in ((-0.02, 0.10), (0.20, 0.30), (0.15, 0.58), (0.02, 0.92), (-0.14, 0.55), (-0.19, 0.28))]
    paint(flame_, red)
    paint([(x + a * 0.55, tall + 0.10 + (b - 0.10) * 0.62) for a, b in ((-0.02, 0.10), (0.20, 0.30), (0.15, 0.58), (0.02, 0.92), (-0.14, 0.55), (-0.19, 0.28))], ochre * 1.3, 0.022)
    if not simple:
        paint([(x - 0.016, tall - 0.06), (x + 0.016, tall - 0.06), (x + 0.016, tall + 0.18), (x - 0.016, tall + 0.18)], soot, 0.024)
        for e, y in ((-0.12, 0.62), (0.09, 0.40), (0.16, 0.80)):
            paint([(x + e - 0.03, tall - 0.04), (x + e + 0.03, tall - 0.04), (x + e + 0.022, tall - 0.2 - 0.3 * y), (x + e - 0.022, tall - 0.2 - 0.3 * y)], wax * 0.8, 0.021)
    for way in (-1, 1):
        cx, cy = x + way * 1.12, foot + long * 0.52
        oval = lambda a, b, dx=0.0, dy=0.0, tip=0.0, n=10: [(cx + dx + a * cos(t) * cos(tip) - b * sin(t) * sin(tip), cy + dy + a * cos(t) * sin(tip) + b * sin(t) * cos(tip)) for t in np.linspace(0, 2 * pi, n + 1)[:-1]]
        # Four narrow wings, the hinder ones shorter, a body in three parts and six legs.
        for e in (-1, 1):
            for reach, wide, tip, up in ((0.40, 0.085, 0.98, 0.33), (0.29, 0.070, 1.45, 0.14)):
                paint(oval(wide, reach, dx=e * sin(tip) * reach * 0.92, dy=up + cos(tip) * reach * 0.92, tip=-e * tip, n=8), wax * 0.66, 0.0175)
        if not simple:
            for e in (-1, 1):
                for x0, y0, x1, y1 in ((0.10, 0.18, 0.27, 0.05), (0.11, 0.10, 0.30, -0.10), (0.10, 0.02, 0.27, -0.26)):
                    a, b = np.array((cx + e * x0, cy + y0)), np.array((cx + e * x1, cy + y1))
                    side = np.array((-(b - a)[1], (b - a)[0])) / np.linalg.norm(b - a) * 0.011
                    paint([tuple(a - side), tuple(b - side * 0.5), tuple(b + side * 0.5), tuple(a + side)], soot, 0.019)
        paint([(cx - 0.15, cy - 0.02), (cx + 0.15, cy - 0.02), (cx + 0.17, cy - 0.20), (cx + 0.11, cy - 0.42), (cx, cy - 0.56), (cx - 0.11, cy - 0.42), (cx - 0.17, cy - 0.20)], ochre * 0.85, 0.021)
        paint(oval(0.135, 0.125, dy=0.10, n=9), ochre * vec(0.62, 0.55, 0.50), 0.0215)
        paint(oval(0.085, 0.080, dy=0.285, n=8), soot, 0.022)
        if not simple:
            for i, wide in enumerate((0.160, 0.155, 0.115)):
                y = cy - 0.10 - 0.125 * i
                paint([(cx - wide, y - 0.024), (cx + wide, y - 0.024), (cx + wide, y + 0.024), (cx - wide, y + 0.024)], soot, 0.0235)
            for e in (-1, 1):
                paint([(cx + e * 0.02, cy + 0.35), (cx + e * 0.035, cy + 0.35), (cx + e * 0.13, cy + 0.47), (cx + e * 0.115, cy + 0.475)], soot, 0.022)
    if not simple:
        # Here and there the colour has come off, and one sees the lime.
        for _ in range(46):
            px, py, size = x + r.uniform(-1.55, 1.55), foot + long * r.uniform(0.14, 0.92), r.uniform(0.02, 0.075)
            turn = r.uniform(0, 2 * pi)
            paint([(px + size * r.uniform(0.5, 1.2) * cos(turn + t), py + size * r.uniform(0.4, 1.0) * sin(turn + t)) for t in np.linspace(0, 2 * pi, 7)[:-1]], LIME * r.uniform(0.80, 0.98), 0.0262)


def build(k, h, r, ours, simple=False):
    """The bays with these numbers, in the meshes of the kit `k`. The simple form is for whoever is far away."""
    mason = Mason(k)
    wood = Carpenter(k, mason)
    for n, (stretch, a, b, soil, top, what) in enumerate(BAYS):
        own, s = np.random.default_rng(int(r.integers(1 << 30))), wall(h, stretch)
        if n not in ours:
            continue
        if what == "lights":
            if not simple:
                mason.ledge(s, (a + 0.05, b - 0.05), soil + LOW, 0.13, 0.12, STONE * 0.9)
            for i, kind in enumerate(LIGHTS[n]):
                niche(k, mason, s, (a + b) / 2 + (i - 1) * 1.95, soil, kind, own, simple)
            hood(k, wood, s, ROOF[n - 1:n + 1], own, simple)
            continue
        if what == "sign":
            sign(k, s, (a, b), soil, top, own, simple)
            continue
        if what != "ties":
            relieving(k, mason, s, (a, b), soil, top, own, simple)
        if what == "beast":
            beast(k, s, (a + b) / 2, soil, top, own, simple)
        elif what == "seller":
            seller(k, wood, s, (a, b), soil, top, own, simple)
        elif what == "green":
            green(k, s, (a, b), top, own, simple)
        else:
            ties(k, s, (a, b), soil, top, own, simple)


def piece(ours, simple=False):
    """Some of the bays as what a house has of its own, which the city builds as ever. How far away one is counts from that
    house, so those by the Wickmarket are with the one over them."""

    def set_out(k, h, city, r=None):
        from fronts import TERRACES

        if city == TERRACES:
            build(k, h, np.random.default_rng(15820), ours, simple)
            afar.fold(k, ("rope", "iron", "clay", "sack"))

    return set_out


PIECES = {"guild wall": piece(range(5)), "chandlers' wall": piece(range(5, 9))}
AFAR = {"guild wall": piece(range(5), True), "chandlers' wall": piece(range(5, 9), True)}
