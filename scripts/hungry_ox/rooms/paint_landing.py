"""Paint what the corridor on the loft of the Hungry Ox is made of.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_landing.py [--only NAME] [--png DIRECTORY]

writes to assets/textures, each of which repeats:

* ox_daub.ktx2, 1024 by 1024 for 2 m of wall: lime over clay, smoothed by hand.
* ox_river.ktx2, 2048 by 1024 for 4 m: the same wall with the river on it. Its two halves are alike but for what swims and sails and grows
  there, so that a wall can go from the one to the other wherever nothing is painted. In the second half there are four places of
  half a metre each, from the left: a boat with a red sail, one with a yellow, one with a blue, and rushes with a heron.
* ox_rush.ktx2, 512 by 512 for six plaited strips of 75 mm.
* ox_weave.ktx2, 512 by 512 for 0.32 m: homespun, of which everything that hangs there is made.
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402
from paint import OUT, field, ktx2, layers, lit, mix  # noqa: E402


def sized(n):
    """The pictures here have a size of their own."""
    global N, X, Y
    paint.N = N = n
    paint.Y, paint.X = Y, X = np.mgrid[0:n, 0:n] / n


def sweeps():
    """The height that the trowel left: short arcs, laid over each other in no order, each with a low ridge at its edge."""
    r = np.random.default_rng(4)
    high = np.zeros((N, N))
    for _ in range(230):
        cx, cy, long, wide, turn, bend = r.uniform(), r.uniform(), r.uniform(0.07, 0.17), r.uniform(0.018, 0.036), r.uniform(-0.8, 0.8) + np.pi * r.integers(2), r.uniform(-2.2, 2.2)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        b = b - bend * a * a
        inside = np.clip((1 - np.abs(a) / long) * 6, 0, 1) * np.clip((1 - np.abs(b) / wide) * 5, 0, 1)
        ridge = np.exp(-(((np.abs(b) - wide * 0.93) / 0.0024) ** 2)) * np.clip((1 - np.abs(a) / long) * 6, 0, 1)
        high = high * (1 - 0.8 * inside) + r.uniform(-0.5, 0.5) * 0.8 * inside + 0.30 * ridge
    return high


def cracks():
    """Hairs, where the clay shrank: the borders between a few places, wavering, and broken off here and there."""
    r = np.random.default_rng(12)
    places = r.uniform(0, 1, (13, 2))
    x, y = (X + (field(31, 6) - 0.5) * 0.060 + (field(32, 42) - 0.5) * 0.0075, Y + (field(33, 6) - 0.5) * 0.060 + (field(34, 42) - 0.5) * 0.0075)
    d = np.sort([np.hypot((x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5) for a, b in places], axis=0)
    gap = d[1] - d[0]
    there = np.clip(field(35, 5, 1.4) * 4 - 2.3, 0, 1)
    # How many pixels off, so that a crack is as thin where two places lie alike far away.
    off = gap / np.maximum(np.hypot((np.roll(gap, -1, 1) - np.roll(gap, 1, 1)) / 2, (np.roll(gap, -1, 0) - np.roll(gap, 1, 0)) / 2), 2e-4)
    return np.clip(1.35 - off / (0.6 + 1.1 * field(36, 20)), 0, 1) * there


def daub():
    """Old lime. What is dark in it is only dust in the hollows, hair and chopped straw, and no spot is so large that one
    knows it again a step further on."""
    high = sweeps() * 0.9 + layers(41, (40, 110, 300)) * 1.2
    c = mix((0.805, 0.780, 0.725), (0.900, 0.884, 0.843), layers(51, (6, 17, 52)))
    c = mix(c, (0.800, 0.740, 0.640), np.clip(layers(61, (9, 26, 90), stretch=(1, 0.6)) * 2.2 - 1.15, 0, 0.45))
    c = c * lit(high, 0.24)[..., None]
    # Where flakes went from the coat on top, one sees the older one under it.
    flake = np.clip(layers(71, (16, 60, 170)) * 12 - 9.4, 0, 1)
    c = mix(c, (0.755, 0.715, 0.640), 0.55 * flake)
    c = c * (1 - 0.22 * np.clip(flake - np.roll(flake, 2, 0), 0, 1))[..., None]
    c = mix(c, (0.27, 0.21, 0.15), 0.72 * cracks())
    r = np.random.default_rng(8)
    for _ in range(46):
        cx, cy, long, turn = r.uniform(), r.uniform(), r.uniform(0.0018, 0.0055), r.uniform(0, np.pi)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        c = mix(c, (0.58, 0.47, 0.30), 0.7 * np.clip((long - np.abs(a)) * 900, 0, 1) * np.clip(1.2 - np.abs(b) * N, 0, 1))
    return c


# ------------------------------------------------------------------------------------------------- the river
RAIL, WIDE = 0.96, 1024
DEEP, SHOAL, FOAM, INK = (0.030, 0.118, 0.118), (0.085, 0.235, 0.205), (0.60, 0.60, 0.50), (0.050, 0.034, 0.025)
RED, YELLOW, BLUE, WHITE, HULL, GREEN = (0.34, 0.045, 0.028), (0.52, 0.27, 0.060), (0.055, 0.115, 0.250), (0.74, 0.70, 0.60), (0.135, 0.065, 0.030), (0.062, 0.120, 0.050)


class Brush:
    """Paint on 2 m of wall, in metres from the left and from the floor. Every stroke is a mask: its edge wavers as the hand did, the
    bristles leave lines in it, and where the brush was dry or the wall rough there is less."""

    def __init__(self, wall):
        from PIL import Image, ImageDraw

        self.image, self.draw, self.c = Image, ImageDraw, wall
        self.bend = [(field(300 + k, 26) - 0.5) * 0.0060 + (field(310 + k, 60) - 0.5) * 0.0013 for k in range(2)]
        self.rough = layers(320, (60, 150, 330))

    def mask(self, draw, soft=0.8):
        """What `draw(pen)` has drawn on a sheet twice as fine, bent like the hand."""
        from PIL import ImageFilter

        sheet = self.image.new("L", (2 * N, 2 * N), 0)
        draw(self.draw.Draw(sheet))
        a = np.asarray(sheet.filter(ImageFilter.GaussianBlur(soft * 2)), float) / 255
        x = np.clip(np.round((X + self.bend[0] / 2) * 2 * N).astype(int), 0, 2 * N - 1)
        y = np.clip(np.round((Y + self.bend[1] / 2) * 2 * N).astype(int), 0, 2 * N - 1)
        return a[y, x]

    def lay(self, mask, colour, cover=0.86, dry=0.5, turn=0.0, seed=0, bristle=0.28):
        """`turn` is the way the brush went, in radians from level. `dry` is how much of the wall comes through in lines, and `bristle`
        how much the lines of the brush are seen in the paint."""
        a, b = X * np.cos(turn) + Y * np.sin(turn), -X * np.sin(turn) + Y * np.cos(turn)
        lines = 0.5 + 0.25 * np.sin(2 * np.pi * (b * 150 + 1.7 * self.rough + seed)) * 1.0 + 0.25 * np.sin(2 * np.pi * (b * 61 + 1.1 * field(330 + seed, 7) + 0.3 * np.sin(9 * a)))
        much = cover * (1 - dry * np.clip(1.5 * (self.rough * 0.55 + lines * 0.45) - 0.55, 0, 1))
        edge = np.clip(mask * 1.9 - 0.9 * self.rough * (1 - mask) - 0.25, 0, 1)
        # Paint is thin: the light and the dark of the wall are still there, and thicker at the end of a stroke.
        relief = self.c.mean(2, keepdims=True) ** 2.2 / 0.62
        tone = np.asarray(colour) * (1 - bristle / 2 + bristle * lines[..., None]) * (0.45 + 0.55 * relief)
        t = (much * edge)[..., None]
        self.c = ((self.c**2.2) * (1 - t) + tone * t) ** (1 / 2.2)

    def area(self, points, colour, **more):
        self.lay(self.mask(lambda pen: pen.polygon([self.at(*p) for p in points], fill=255)), colour, **more)

    def line(self, points, wide, colour, ends=(0.35, 0.25), **more):
        """A stroke that is set down and lifted."""
        p = np.array(points, float)
        fine = np.linspace(0, len(p) - 1, 90)
        p = np.stack([smoothed(p[:, k], fine) for k in (0, 1)], 1)
        t = np.linspace(0, 1, 90)
        half = wide / 2 * np.minimum(1, np.minimum(ends[0] + t * 5, ends[1] + (1 - t) * 4)) * (1 + 0.18 * np.sin(13 * t + wide * 900))

        def pen(d):
            for (x, y), h in zip(p, half):
                a, b = self.at(x, y)
                s = h / 2 * 2 * N
                d.ellipse((a - s, b - s, a + s, b + s), fill=255)

        self.lay(self.mask(pen, 0.5), colour, **{"cover": 0.92, "dry": 0.35, **more})

    @staticmethod
    def at(x, y):
        return x / 2 * 2 * N, (1 - y / 2) * 2 * N


def smoothed(v, at):
    """A curve through the values at 0, 1, 2, …"""
    v = np.concatenate([[2 * v[0] - v[1]], v, [2 * v[-1] - v[-2]]])
    i = np.minimum(at.astype(int), len(v) - 4)
    t = at - i
    a, b, c, d = (v[i + k] for k in range(4))
    return 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)


def water(wall):
    """The river, which is the same in both halves."""
    b = Brush(wall)
    up = 2 - 2 * Y
    # The waves: one beside the other, none as long or as high as the next, and together they come to 2 m.
    r = np.random.default_rng(77)
    long = r.uniform(0.7, 1.4, 11)
    ends = np.concatenate([[0], np.cumsum(long / long.sum() * 2)])
    high = r.uniform(0.008, 0.030, 11)
    x = 2 * X[0]
    k = np.clip(np.searchsorted(ends, x, "right") - 1, 0, 10)
    t = (x - ends[k]) / (ends[k + 1] - ends[k])
    crest = RAIL + 0.002 + high[k] * np.sin(np.pi * t ** r.uniform(0.75, 1.35, 11)[k]) ** 0.9
    crest = crest[None] + (b.rough - 0.5) * 0.010 + (field(340, 40) - 0.5) * 0.006
    deep = np.clip((RAIL - up) / 0.75, 0, 1)
    body = np.clip((crest - up) * 260, 0, 1)
    shade = layers(350, (5, 16, 40), stretch=(0.35, 1.3))
    tone = mix(SHOAL, DEEP, np.clip(0.30 + 0.55 * deep + 1.1 * (shade - 0.5), 0, 1))
    # With a broad brush and thin paint, this way and that, so that no lines are left.
    sweep = 0.9 * (field(341, 5) - 0.5)
    b.lay(body, tone, cover=0.97, dry=0.16, turn=0.35 + sweep, bristle=0.07)
    # He went over it a second time, where he had paint left.
    b.lay(body * np.clip(field(360, 9, stretch=(0.5, 1.6)) * 3 - 1.3, 0, 1), DEEP, cover=0.55, dry=0.45, turn=1.2 + sweep, seed=1, bristle=0.10)
    for j in range(11):
        t = np.linspace(0.04, 0.96, 7)
        b.line([(ends[j] + (ends[j + 1] - ends[j]) * e, RAIL - 0.007 + high[j] * np.sin(np.pi * e) ** 0.9) for e in t], r.uniform(0.007, 0.012), FOAM, dry=0.75, cover=0.9, seed=j % 4)
    for y, count, tone in ((0.86, 5, FOAM), (0.74, 4, (0.28, 0.40, 0.34)), (0.60, 4, (0.19, 0.33, 0.29)), (0.45, 3, (0.15, 0.28, 0.25)), (0.30, 2, (0.12, 0.24, 0.22))):
        for j in range(count):
            a, l, d = (j + r.uniform(0.15, 0.55)) * 2 / count, r.uniform(0.20, 0.40), r.uniform(-0.02, 0.02)
            if a + l < 1.98:
                b.line([(a + l * e, y + d + 0.013 * np.sin(2 * np.pi * e * l / 0.20)) for e in np.linspace(0, 1, 9)], r.uniform(0.007, 0.012), tone, dry=0.85, cover=0.85, seed=j)
    return b


def boat(b, x, size, sail, stripe, way):
    """A cog under sail, by one who has seen many. Its hull lies in the water."""
    y = RAIL - 0.030
    s = lambda u, v: (x + way * size * u, y + size * v)
    e = np.linspace(0, 1, 9)
    keel = [s(-0.47 + 0.94 * t, 0.02 + 0.30 * (2 * t - 1) ** 4 - 0.02 * np.sin(np.pi * t)) for t in e]
    board = [s(0.52 - 1.06 * t, 0.20 + 0.20 * (2 * t - 1) ** 2 + 0.03 * (1 - t)) for t in e]
    b.area(keel + board, HULL, cover=0.97, dry=0.35)
    for v, tone, wide in ((0.145, (0.26, 0.145, 0.065), 0.010), (0.085, (0.055, 0.028, 0.016), 0.008)):
        b.line([s(-0.42 + 0.86 * t, v + 0.16 * (2 * t - 1) ** 2) for t in e], wide, tone, dry=0.7)
    b.line([s(0.03, 0.18), s(0.03, 0.7), s(0.035, 1.24)], 0.0125, (0.16, 0.090, 0.045))
    # The sail, which the wind has hold of, in five cloths.
    lee = lambda t: 0.10 * np.sin(np.pi * t)
    left, right = (lambda t: -0.33 + 0.03 * t + lee(t)), (lambda t: 0.34 + 0.08 * t + 1.3 * lee(t))
    point = lambda u, t: s(left(t) + (right(t) - left(t)) * u, 1.10 - 0.68 * t - 0.055 * np.sin(np.pi * u) * (1 if t > 0.5 else -0.3))
    b.area([point(0, t) for t in e] + [point(u, 1) for u in e] + [point(1, t) for t in e[::-1]] + [point(u, 0) for u in e[::-1]], sail, cover=0.95, dry=0.35, turn=1.45)
    for k in (1, 3):
        b.area([point(k / 5, t) for t in e] + [point((k + 1) / 5, t) for t in e[::-1]], stripe, cover=0.92, dry=0.55, turn=1.45, seed=k)
    for u in (0.0, 1.0):
        b.line([point(u, t) for t in e], 0.0062, INK, dry=0.5)
    b.line([point(u, 1) for u in e], 0.0062, INK, dry=0.5)
    b.line([s(-0.38, 1.10), s(0.0, 1.125), s(0.39, 1.095)], 0.014, (0.13, 0.070, 0.035))
    b.line([s(0.035, 1.25), s(0.15, 1.285), s(0.24, 1.235), s(0.36, 1.27)], 0.022, stripe, ends=(1.0, 0.1))
    for u, v in ((-0.50, 0.40), (0.50, 0.40)):
        b.line([s(u, v), s(u * 0.55, 0.80), s(0.03, 1.19)], 0.0036, INK, dry=0.4)
    b.line(board, 0.0068, INK, dry=0.4)
    b.line(keel, 0.0068, INK, dry=0.4)
    # Three who look over the side, no more than a face and a hood each.
    for u, hood in ((-0.27, BLUE if stripe != BLUE else RED), (-0.13, (0.25, 0.14, 0.06)), (0.26, GREEN)):
        v = 0.225 + 0.20 * (1.9 * u) ** 2
        ball = lambda a, c, r_: [(s(a, c)[0] + size * r_ * np.cos(q), s(a, c)[1] + size * r_ * 1.15 * np.sin(q)) for q in np.linspace(0, 2 * np.pi, 13)[:-1]]
        b.area(ball(u, v + 0.045, 0.050), hood, cover=0.97, dry=0.2)
        b.area(ball(u + 0.014, v + 0.040, 0.027), (0.50, 0.31, 0.19), cover=0.95, dry=0.1)
    # Where it goes through the water.
    b.line([s(0.58, 0.02), s(0.44, 0.10), s(0.20, 0.045), s(-0.2, 0.06), s(-0.55, 0.03)], 0.011, FOAM, dry=0.7)


def fish(b, x, y, size, colour, way):
    s = lambda u, v: (x + way * size * u, y + size * v)
    e = np.linspace(0, 1, 9)
    back, belly = [s(-0.5 + 0.78 * t, 0.17 * np.sin(np.pi * t**0.8)) for t in e], [s(0.28 - 0.78 * t, -0.14 * np.sin(np.pi * (1 - t) ** 0.8)) for t in e]
    b.area(back + belly, colour, cover=0.90, dry=0.45)
    b.area([s(0.24, 0.0), s(0.52, 0.17), s(0.44, 0.0), s(0.50, -0.16)], colour, cover=0.88, dry=0.5)
    b.area([s(-0.16, 0.15), s(0.02, 0.27), s(0.10, 0.11)], np.asarray(colour) * 0.7, cover=0.85, dry=0.4)
    b.line(back, 0.0050, INK)
    b.line(belly, 0.0050, INK)
    b.line([s(-0.30, 0.10), s(-0.26, 0.0), s(-0.30, -0.09)], 0.0040, INK)
    for u in (-0.16, -0.05, 0.06):
        b.line([s(u, 0.08), s(u + 0.035, 0.0), s(u, -0.08)], 0.0030, np.asarray(colour) * 0.45)
    b.line([s(-0.385, 0.030), s(-0.375, 0.032)], 0.0085, WHITE, ends=(1, 1), dry=0.0)
    b.line([s(-0.380, 0.030), s(-0.378, 0.031)], 0.0042, INK, ends=(1, 1), dry=0.0)


def rushes(b, x):
    """A clump of them, and a heron that stands in it and has all the time in the world."""
    r = np.random.default_rng(5)
    for j in range(9):
        a, h, lean = x - 0.135 + r.uniform(-0.085, 0.075), r.uniform(0.28, 0.52), r.uniform(-0.05, 0.10)
        tone = np.asarray(GREEN) * r.uniform(0.7, 1.7)
        b.line([(a + lean * t**2, RAIL - 0.06 + (h + 0.06) * t) for t in np.linspace(0, 1, 6)], 0.0085, tone, ends=(0.8, 0.15))
        if j % 3 != 0:
            far = r.uniform(0.04, 0.10) * (-1) ** j
            b.line([(a + far * t**1.7, RAIL - 0.05 + h * 0.85 * (t - 0.28 * t**4)) for t in np.linspace(0, 1, 7)], 0.014, tone * 1.15, ends=(0.5, 0.1), dry=0.6)
        else:
            b.line([(a + lean * t**2, RAIL - 0.06 + (h + 0.06) * t) for t in (0.76, 0.84, 0.94)], 0.022, (0.115, 0.052, 0.024), ends=(0.7, 0.7), dry=0.4)
    s = lambda u, v: (x + 0.120 + u, RAIL + v)
    grey = (0.25, 0.29, 0.31)
    for u in (0.000, 0.028):
        b.line([s(u, 0.155), s(u + 0.006, 0.08), s(u - 0.004, -0.03)], 0.0058, (0.24, 0.17, 0.07))
    b.area([s(-0.055, 0.215), s(-0.02, 0.240), s(0.03, 0.215), s(0.085, 0.145), s(0.105, 0.105), s(0.05, 0.135), s(0.0, 0.145), s(-0.045, 0.175)], grey, cover=0.95, dry=0.35, turn=-0.6)
    b.line([s(0.0, 0.215), s(0.05, 0.165), s(0.10, 0.108)], 0.014, (0.060, 0.070, 0.085))
    neck = [s(-0.045, 0.195), s(-0.070, 0.245), s(-0.040, 0.290), s(-0.052, 0.335)]
    b.line(neck, 0.026, (0.17, 0.20, 0.22), ends=(0.9, 0.7), dry=0.2)
    b.line([s(-0.026, 0.345), s(-0.055, 0.350), s(-0.074, 0.338)], 0.029, (0.17, 0.20, 0.22), ends=(0.7, 0.8), dry=0.2)
    b.line(neck, 0.013, WHITE, ends=(0.9, 0.7), dry=0.1)
    b.line([s(-0.032, 0.343), s(-0.055, 0.345), s(-0.070, 0.338)], 0.015, WHITE, ends=(0.7, 0.8), dry=0.1)
    b.line([s(-0.058, 0.354), s(-0.025, 0.358), s(0.024, 0.338)], 0.0085, INK, ends=(0.8, 0.1))
    b.line([s(-0.072, 0.338), s(-0.105, 0.330), s(-0.142, 0.322)], 0.0095, (0.52, 0.28, 0.06), ends=(1.0, 0.1))
    b.line([s(-0.062, 0.3425), s(-0.061, 0.3425)], 0.0050, INK, ends=(1, 1), dry=0.0)


def worn(c, wall, seed):
    """Forty years of sleeves, baskets and brooms. It goes first along the cracks and where hips come by, and by the floor, and it goes in flakes:
    their edges are sharp, and where one went the next follows."""
    up = 2 - 2 * Y
    large = layers(400, (4, 11), stretch=(0.7, 1.2))
    small = layers(410, (34, 90, 220))
    crack = np.clip(1 - wall.mean(2) / 0.62, 0, 1)
    near = sum(np.roll(crack, (i, j), (0, 1)) for i in (-4, 0, 4) for j in (-4, 0, 4)) / 9
    hip = np.exp(-(((up - 0.76) / 0.16) ** 2))
    foot = np.clip(1 - up / 0.26, 0, 1)
    much = 1.55 * (large - 0.5) + 0.95 * (small - 0.5) + 0.34 * hip + 0.50 * foot + 1.6 * near
    gone = np.clip((much - 0.66) * 14, 0, 1)
    rubbed = np.clip((much - 0.30) * 1.6, 0, 1) * 0.42
    under = wall * np.array((0.93, 0.90, 0.84))
    edge = np.clip(gone - np.roll(gone, (2, 1), (0, 1)), 0, 1)[..., None]
    c = mix_(c, under, np.maximum(gone, rubbed * (0.5 + small)))
    return c * (1 - 0.35 * edge)


def mix_(a, b, t):
    return a * (1 - np.clip(t, 0, 1)[..., None]) + b * np.clip(t, 0, 1)[..., None]


def river():
    wall = np.clip(daub(), 0, 1)
    b = water(wall.copy())
    plain = b.c.copy()
    fish(b, 0.27, 0.53, 0.21, YELLOW, 1)
    fish(b, 1.20, 0.60, 0.17, (0.42, 0.44, 0.38), 1)
    fish(b, 1.38, 0.50, 0.14, (0.42, 0.44, 0.38), 1)
    fish(b, 1.77, 0.42, 0.23, (0.36, 0.085, 0.045), 1)
    boat(b, 0.25, 0.385, WHITE, RED, -1)
    boat(b, 0.75, 0.360, YELLOW, (0.27, 0.060, 0.040), -1)
    boat(b, 1.25, 0.345, WHITE, BLUE, -1)
    rushes(b, 1.75)
    halves = [worn(c, wall, 0) for c in (plain, b.c)]
    # Nothing may cross from one place to the next.
    return np.concatenate(halves, 1)


def rush():
    """Six plaits of rushes side by side, sewn edge to edge. X goes along them. Each strand has a few blades, and they are soft."""
    r = np.random.default_rng(21)
    row = np.floor(Y * 6).astype(int) % 6
    across = (Y * 6) % 1 - 0.5 + 0.05 * (field(84, 9) - 0.5)
    half = (across > 0).astype(int)
    rounds, a = 17, np.clip(np.abs(across) * 2, 0, 1)
    push = r.uniform(0, 1, 6)[row] + 0.22 * (field(81, 6) - 0.5)
    # A strand comes in from the edge, turns along the plait and goes under at the middle, and the one from the other side lies over it.
    along = X * rounds + push + 0.5 * half + 1.25 * (1 - a) ** 1.5 + 0.10 * np.sin(np.pi * a)
    strand = np.floor(along).astype(int) % rounds
    f = along % 1
    blades = f * 4 + 0.35 * (field(85, 24) - 0.5)
    blade = np.clip(np.floor(blades).astype(int), 0, 3)
    tone = r.uniform(0.90, 1.07, (6, 2, rounds))[row, half, strand] * r.uniform(0.88, 1.10, (6, 2, rounds, 4))[row, half, strand, blade]
    round_ = np.clip(1 - (2 * f - 1) ** 2, 0, 1) ** 0.6 * 0.72 + 0.28 * np.sqrt(np.clip(1 - (2 * (blades % 1) - 1) ** 2, 0, 1))
    plait = 0.62 + 0.38 * np.clip(1 - a**5, 0, 1) - 0.20 * np.exp(-((a / 0.10) ** 2))
    green = r.uniform(0, 1, (6, 2, rounds))[row, half, strand]
    c = mix((0.80, 0.68, 0.46), (0.68, 0.62, 0.41), np.clip(green * 2.0 - 1.5, 0, 1)) * (tone * (0.40 + 0.66 * round_) * plait)[..., None]
    c = c * (0.90 + 0.20 * field(83, 70, stretch=(0.25, 1)))[..., None]
    c = mix(c, (0.44, 0.34, 0.20), 0.45 * np.clip(layers(86, (5, 16, 60)) * 3 - 1.7, 0, 1))
    seam = np.exp(-(((1 - a) / 0.09) ** 2)) * (((X * 30 + 0.5 * row) % 1) < 0.40)
    return np.clip(mix(c, (0.50, 0.42, 0.29), 0.55 * seam) * 1.06, 0, 1)


def weave():
    """Homespun: fine threads, some thicker than others, fulled until they are hardly seen, with the creases that it was folded in."""
    n = 110
    r = np.random.default_rng(6)
    a, b = X * n + (field(110, 7) - 0.5) * 1.6, Y * n + (field(111, 7) - 0.5) * 1.6
    over = (np.floor(a) + np.floor(b)) % 2
    round_ = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    warp, weft = r.uniform(0.86, 1.08, n)[np.floor(a).astype(int) % n], r.uniform(0.86, 1.08, n)[np.floor(b).astype(int) % n]
    thread = np.where(over > 0, (0.70 + 0.30 * round_(a)) * warp, (0.66 + 0.30 * round_(b)) * weft)
    nap = layers(121, (60, 140, 230))
    fold = layers(120, (3, 8))
    shade = (0.55 * thread + 0.45 * (0.72 + 0.22 * nap)) * (0.93 + 0.14 * fold) * lit(layers(122, (5, 13)), 0.55)
    c = mix((0.70, 0.68, 0.64), (0.84, 0.82, 0.78), layers(130, (10, 50))) * shade[..., None]
    return np.clip(c * 1.22, 0, 1)


def wide_ktx2(rgb):
    """As `paint.ktx2`, for a picture that is twice as wide as it is high."""
    from struct import pack

    import zstandard

    level, blobs = np.dstack([rgb**2.2, np.ones(rgb.shape[:2])]), []
    high, wide = rgb.shape[:2]
    while True:
        out = level.copy()
        out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        h, w = level.shape[:2]
        if h == w == 1:
            break
        if h > 1:
            level = (level[::2] + level[1::2]) / 2
        level = (level[:, ::2] + level[:, 1::2]) / 2
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, wide, high, 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else None
    for make, n in ((daub, 1024), (river, 1024), (rush, 512), (weave, 512)):
        if only not in (None, make.__name__):
            continue
        sized(n)
        rgb = np.clip(make(), 0, 1)
        if "--png" in sys.argv:
            from PIL import Image

            out = Path(sys.argv[sys.argv.index("--png") + 1])
            out.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(out / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(wide_ktx2(rgb) if rgb.shape[1] != n else ktx2(rgb))
        print(f"ox_{make.__name__} gives back", (rgb**2.2).mean((0, 1)).round(3))
