"""Paint what is in the orange room of the Hungry Ox: its walls, and what its things are made of.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_orange.py [--png DIRECTORY] [--only NAME]

writes two pictures. `assets/textures/ox_orwalls.ktx2` (4096 by 2048) has all four walls of the room, each as a whole, with what has happened to it in the
places where it has happened; beside them a piece of plain wash, and along the foot the boards of the ceiling between four joists. `assets/textures/ox_orprops.ktx2`
(2048 by 1024) has linen, wool, straw, leather and the rest in squares, a cloth with a face on it, the painted boards of the bed and the chest, and on its right the
sheet of the large bed, sackcloth and the striped blanket. `the_orange.py` knows where each of them lies.

The colours here are shares of the light that a thing gives back. They become those of a screen at the end.
"""
import argparse
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from paint import OUT  # noqa: E402

LIME, WASH, DADO = (0.60, 0.585, 0.535), (0.60, 0.520, 0.400), (0.415, 0.170, 0.066)
LEAF, FRUIT, EARTH, INK, OXEN, GOLD = (0.088, 0.128, 0.056), (0.57, 0.195, 0.035), (0.165, 0.095, 0.052), (0.085, 0.052, 0.034), (0.255, 0.072, 0.042), (0.54, 0.345, 0.095)


# ------------------------------------------------------------------------------------------------------------- noise
def field(shape, seed, size, turn=0.0, long=1.0, sharp=1.0):
    """Noise that repeats, 0 to 1. `size` is how many pixels a spot is across, `long` makes it longer along `turn` (degrees)."""
    coarse = int(min(size, size * long) // 5) if max(shape) > 1024 else 1
    h, w = (fast(-(-n // max(coarse, 1))) for n in shape) if max(shape) > 1024 else shape  # A wall is large: a broad spot is worked out small, and then made large.
    size = size / max(coarse, 1)
    r = np.random.default_rng(seed)
    f = np.fft.rfft2(r.normal(size=(h, w)))
    fx, fy = np.meshgrid(np.fft.rfftfreq(w), np.fft.fftfreq(h))
    a = np.radians(turn)
    x, y = (fx * cos(a) + fy * sin(a)) * long, -fx * sin(a) + fy * cos(a)
    d = np.hypot(x, y) * size
    out = np.fft.irfft2(f * np.exp(-(d**2) * 2.2) * (1 - np.exp(-((d * 3) ** 2))), s=(h, w))
    out = (out - out.mean()) / out.std()
    if coarse > 1:
        out = np.asarray(Image.fromarray(out.astype(np.float32)).resize((w * coarse, h * coarse), Image.BICUBIC), float)
    return 1 / (1 + np.exp(-out[:shape[0], :shape[1]] * 1.7 * sharp))


def fast(n):
    """The next length that is quick to work with."""
    return min(a * 2**k for a in (1, 3, 5, 9, 15) for k in range(13) if a * 2**k >= n)


def layers(shape, seed, sizes, **more):
    return sum(field(shape, seed + k, s, **more) * 0.6**k for k, s in enumerate(sizes)) / sum(0.6**k for k in range(len(sizes)))


def mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def lit(high, deep):
    dx, dy = np.roll(high, -1, 1) - np.roll(high, 1, 1), np.roll(high, -1, 0) - np.roll(high, 1, 0)
    return np.clip(1 + deep * (dx + dy), 0.4, 1.6)


def edge(t, soft):
    return np.clip(t / soft + 0.5, 0, 1)


def line(points, closed=False, parts=8):
    """A smooth line through points."""
    p = np.asarray(points, float)
    n = len(p)
    get = (lambda k: p[k % n]) if closed else (lambda k: p[min(max(k, 0), n - 1)])
    out = []
    for k in range(n if closed else n - 1):
        a, b, c, d = (get(k + j) for j in (-1, 0, 1, 2))
        for t in np.linspace(0, 1, parts, endpoint=False):
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    if not closed:
        out.append(p[-1])
    return np.array(out)


class Canvas:
    """A piece of wall to paint on. Places are in metres from its lower left corner. Each `stroke` of one colour is a mask."""

    FINE = 3

    def __init__(self, shape, scale, seed, round_=False):
        self.shape, self.scale, self.round, self.seed = shape, scale, round_, seed
        h, w = shape
        # A hand that is not quite steady.
        self.wave = [(field(shape, seed + k, 70) - 0.5) * 6.0 + (field(shape, seed + 7 + k, 20) - 0.5) * 1.1 for k in (0, 1)]
        self.y, self.x = np.mgrid[0:h, 0:w]

    def mask(self, draw):
        h, w = self.shape
        im = Image.new("L", (w * self.FINE, h * self.FINE), 0)
        pen = ImageDraw.Draw(im)
        s, high = self.scale * self.FINE, h * self.FINE

        def shape(points, shift=0):
            return [(x * s + shift, high - y * s) for x, y in points]

        class Pen:
            def area(_, points, tone=255):
                for shift in (-w * self.FINE, 0, w * self.FINE) if self.round else (0,):
                    pen.polygon(shape(points, shift), fill=tone)

            def brush(_, points, wide, tone=255):
                """A line with a breadth at each of its points."""
                p = np.asarray(points, float)
                wide = np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, len(np.atleast_1d(wide))), np.atleast_1d(wide))
                way = np.gradient(p, axis=0)
                side = np.stack([-way[:, 1], way[:, 0]], 1) / np.maximum(np.linalg.norm(way, axis=1), 1e-9)[:, None] * wide[:, None] / 2
                _.area([*(p + side), *(p - side)[::-1]], tone)

            def dot(_, x, y, r, tone=255, flat=1.0, n=22):
                _.area([(x + r * cos(a), y + r * flat * sin(a)) for a in np.linspace(0, 2 * pi, n, endpoint=False)], tone)

        draw(Pen())
        m = np.asarray(im.resize((w, h), Image.BOX), float) / 255
        # The wobble, by looking up each place a little beside itself.
        x, y = self.x + self.wave[0], self.y + self.wave[1]
        x = x % w if self.round else np.clip(x, 0, w - 1.001)
        y = np.clip(y, 0, h - 1.001)
        i, j = np.floor(y).astype(int), np.floor(x).astype(int)
        v, u = y - i, x - j
        i1, j1 = np.minimum(i + 1, h - 1), (j + 1) % w
        return (m[i, j] * (1 - u) + m[i, j1] * u) * (1 - v) + (m[i1, j] * (1 - u) + m[i1, j1] * u) * v


def paint(c, m, colour, seed, thick=0.9, turn=0.0):
    """Lay a colour over what is there. The brush had more in it here than there, and its hairs show."""
    shape = m.shape
    turn = turn + (seed * 47) % 150 - 75  # No two things were painted with the hand held the same way.
    load = 0.78 + 0.22 * field(shape, seed, 30, turn + 20, 2.0) + 0.12 * (field(shape, seed + 3, 2.4) - 0.5)
    hairs = 0.93 + 0.14 * field(shape, seed + 1, 2.2, turn + 24, 5)
    tone = 0.84 + 0.32 * field(shape, seed + 2, 16)
    return mix(c, np.asarray(colour) * (tone * hairs)[..., None], m * np.clip(thick * load * 1.20, 0, 1))


def ink(c, m, seed, thick=0.6):
    """A line with a thin brush, which was dry again after a hand's breadth."""
    thick = thick * 0.62
    shape = m.shape
    return mix(c, np.array(INK) * (0.8 + 0.6 * field(shape, seed, 12))[..., None], m * thick * np.clip(field(shape, seed + 1, 22) * 2.2 - 0.25, 0.12, 1))


# ------------------------------------------------------------------------------------------------------- what is on a wall
def plaster(shape, seed):
    """Bare lime over clay: trowelled, a little hairy, darker where it is thin."""
    c = mix((0.56, 0.475, 0.34), (0.70, 0.63, 0.49), layers(shape, seed, (120, 40, 12, 4)))
    high = layers(shape, seed + 20, (60, 18, 7))
    return c * lit(high, 1.3)[..., None] * (0.93 + 0.14 * field(shape, seed + 30, 1.6))[..., None]


def strokes(shape, seed, wide=40, long=(110, 260), much=1.5):
    """A broad brush, one stroke beside and over the last: how light each came out (-1 to 1), and how dry the brush was there (0 to 1). It repeats."""
    h, w = shape
    r = np.random.default_rng(seed)
    tone, dry = np.zeros(shape), np.full(shape, 0.3)
    hairs = [field((256, 512), seed + 60 + j, 2.0, 0, 30) for j in range(3)]
    for j in range(int(h * w * much / (wide * sum(long) / 2))):
        a = np.radians(r.choice((62, 118, 28, 150, 88, 75, 105)) + r.normal(0, 9))
        l, b = r.uniform(*long) / 2, wide * r.uniform(0.36, 0.56)
        cx, cy, bend = r.uniform(0, w), r.uniform(0, h), r.uniform(-0.0012, 0.0012)
        q = int(hypot_(l, b) + 3)
        y, x = np.mgrid[-q:q + 1, -q:q + 1]
        u = x * cos(a) + y * sin(a)
        v = -x * sin(a) + y * cos(a) + bend * u * u
        edge_ = b * (1 + 0.16 * np.sin(u * 0.11 + j))
        t = (u / l + 1) / 2  # From where it was set down to where it was lifted.
        hair = hairs[j % 3][(np.clip((v / b + 1) * 127, 0, 255)).astype(int), (np.clip(t, 0, 1) * 500).astype(int)]
        m = np.clip((edge_ - np.abs(v)) / 2.5, 0, 1) * np.clip(t * 14, 0, 1) * np.clip((1 - t) * 4 + (hair - 0.5) * 2.2, 0, 1)
        m = m * (0.62 + 0.38 * hair)
        rim = np.clip(1 - (edge_ - np.abs(v)) / 3.5, 0, 1)
        i, k = (y + int(cy)) % h, (x + int(cx)) % w
        own = r.normal(0, 0.45) - 0.35 * rim + 0.5 * (hair - 0.5)
        tone[i, k] += (own - tone[i, k]) * m * 0.72
        dry[i, k] += (np.clip(0.15 + 0.75 * t**2 + 0.5 * (hair - 0.5), 0, 1) - dry[i, k]) * m * 0.72
    return np.clip(tone, -1, 1), dry


hypot_ = lambda a, b: (a * a + b * b) ** 0.5


def limewash(c, colour, seed, thick, thin=0.30, much=1.0):
    """A wash put on with a broad brush, in coats that did not dry the same. `thin` is how much the lime shows where the brush was nearly dry."""
    shape = c.shape[:2]
    tone, dry = strokes(shape, seed)
    light = 1 + 0.075 * much * tone + 0.10 * (layers(shape, seed + 3, (230, 90)) - 0.5) + 0.05 * (field(shape, seed + 4, 1.6) - 0.5)
    pale = thin * np.clip((dry - 0.50) * 2.6 + 0.35 * (field(shape, seed + 8, 60) - 0.5), 0, 1)
    wash = mix(np.asarray(colour), np.asarray(colour) * 0.45 + np.array(LIME) * 0.55, pale) * light[..., None]
    return mix(c, wash, thick)


def cracks(shape, seed, size, wide=0.02, where=None):
    """Fine lines where the noise goes through the middle, and only here and there."""
    f = field(shape, seed, size) + 0.10 * (field(shape, seed + 1, size / 6) - 0.5) + 0.04 * (field(shape, seed + 2, size / 20) - 0.5)
    dx, dy = np.gradient(f)
    d = np.abs(f - 0.5) / np.maximum(np.hypot(dx, dy), 1e-5)
    keep = np.clip(field(shape, seed + 3, size * 0.9) * 5 - 2.9, 0, 1) if where is None else where
    return np.clip(1.25 - d / wide, 0, 1) * keep


def flakes(shape, seed, much, sizes=(90, 26, 9, 3)):
    """Where the paint has come off. `much` is from 0 to 1, for each place."""
    f = layers(shape, seed, sizes)
    f = (f - f.mean()) / f.std()
    return f + (np.asarray(much) - 1) * 4.0


def wear_off(c, under, f):
    """Take the paint away where `f` is over 0, with the shadow of its edge."""
    gone = edge(f, 0.10)
    rim = np.exp(-((f / 0.14) ** 2))
    shade = np.roll(np.roll(gone, 1, 0), 1, 1) - gone
    return mix(c * (1 - 0.15 * rim)[..., None], under * (1 - 0.55 * np.clip(-shade, 0, 1) + 0.15 * np.clip(shade, 0, 1))[..., None], gone)


def leaf(x, y, size, turn, fat=0.24):
    g = np.random.default_rng(int(abs(x * 7919 + y * 104729 + turn * 1299709)) % 2**31)
    fat, bend, tip = fat * g.uniform(0.72, 1.18), g.normal(0, 0.16), g.uniform(0.50, 0.68)
    c, s = cos(turn), sin(turn)
    spot = lambda a, b: (x + size * (a * c - (b + bend * a * a) * s), y + size * (a * s + (b + bend * a * a) * c))
    low, up = fat * g.uniform(0.8, 1.15), fat * g.uniform(0.8, 1.15)
    out = line([(0, 0), (0.28, -low * 0.85), (tip, -low), (0.86, -low * 0.50), (1.0, 0.0), (0.84, up * 0.55), (tip - 0.04, up), (0.25, up * 0.80)], True, 4)
    return [spot(*p) for p in out], [spot(*p) for p in ((0.04, 0), (0.45, 0.01), (0.88, 0.0))]


def foliage(canvas, c, leaves, seed):
    """The leaves of a tree, each in a stroke or two: some with a dark half, some with a rib, and some that the brush hardly reached. Three greens that
    the painter mixed himself."""
    g = np.random.default_rng(seed)
    greens = (np.array(LEAF), np.array(LEAF) * (1.9, 1.45, 1.1), np.array(LEAF) * (0.85, 0.85, 1.5), np.array(LEAF) * (2.6, 1.6, 0.9))
    of, kind = g.choice(4, len(leaves), p=(0.40, 0.26, 0.22, 0.12)), g.random(len(leaves))
    for k, green in enumerate(greens):
        for thick, lo, hi in ((0.98, 0.0, 0.70), (0.86, 0.70, 0.90), (0.70, 0.90, 1.0)):
            own = [l for l, o, t in zip(leaves, of, g.permutation(len(leaves)) / max(1, len(leaves))) if o == k and lo <= t < hi]
            if own:
                c = paint(c, canvas.mask(lambda pen: [pen.area(a) for a, _ in own]), green * g.uniform(0.9, 1.1), seed + 10 * k + int(thick * 10), thick)
    half = [l for l, t in zip(leaves, kind) if t < 0.45]
    c = paint(c, canvas.mask(lambda pen: [pen.area([*a[:len(a) // 2 + 1]]) for a, _ in half]), np.array(LEAF) * 0.60, seed + 40, 0.45)
    ribs = [l for l, t in zip(leaves, kind) if 0.28 < t < 0.62]
    c = ink(c, canvas.mask(lambda pen: [pen.brush(b, (0.0035, 0.002, 0.0008)) for _, b in ribs[::2]]), seed + 45, 0.6)
    return paint(c, canvas.mask(lambda pen: [pen.brush(b, (0.0035, 0.002, 0.0008)) for _, b in ribs[1::2]]), (0.24, 0.28, 0.10), seed + 50, 0.55)


def fruit(canvas, c, them, seed):
    """Oranges, by somebody who has only been told of them. They grow two by two, like cherries."""
    c = ink(c, canvas.mask(lambda pen: [pen.dot(x, y, r * 1.04) for x, y, r in them]), seed, 0.5)
    c = paint(c, canvas.mask(lambda pen: [pen.dot(x, y, r * 0.95) for x, y, r in them]), FRUIT, seed + 3, 1.0)
    c = paint(c, canvas.mask(lambda pen: [pen.area([(x + r * 0.93 * cos(a), y + r * 0.93 * sin(a)) for a in np.linspace(-0.55 * pi, 0.25 * pi, 12)] + [(x + r * (0.48 * cos(a) + 0.12), y + r * (0.62 * sin(a) - 0.16)) for a in np.linspace(0.25 * pi, -0.55 * pi, 12)]) for x, y, r in them]), np.array(FRUIT) * (0.70, 0.54, 0.7), seed + 6, 0.62)
    g = np.random.default_rng(seed + 9)
    light = [(x - r * g.uniform(0.15, 0.45), y + r * g.uniform(0.20, 0.45), r * g.uniform(0.16, 0.34), g.uniform(0.45, 0.9)) for x, y, r in them if g.random() < 0.16]
    c = paint(c, canvas.mask(lambda pen: [pen.dot(x, y, r, flat=f) for x, y, r, f in light]), (0.72, 0.36, 0.09), seed + 9, 0.45)
    return paint(c, canvas.mask(lambda pen: [pen.brush([(x + r * 0.72 * cos(a), y + r * 0.72 * sin(a)), (x + r * 0.78 * cos(a), y + r * 0.78 * sin(a))], r * 0.1) for x, y, r in them for a in (0.9, 2.9, 4.1, 5.2)]), np.array(FRUIT) * 0.4, seed + 12, 0.7)


M = 2.24  # After so many metres the branch along the wall is the same again.


LOW, HIGH = 0.9953125, 1.9643750  # As in `the_orange.py`.


def frieze(canvas, c, first, waves, turn, x0, x1):
    """Two lines along a cord, and between them a branch that winds, from `x0` to `x1`."""
    r = np.random.default_rng(first)
    wave = lambda x: 1.145 + 0.034 * sin(2 * pi * waves * x / M + turn + 0.8 * sin(0.9 * x + first)) + 0.010 * sin(4.1 * x + 1 + first) + 0.007 * sin(1.3 * x + first)
    for y, wide, tone, seed in ((1.022, 0.030, (0.62, 0.55, 0.42), first), (1.046, 0.007, np.array(INK) * 1.5, first + 4), (1.243, 0.007, np.array(DADO) * 0.9, first + 8)):
        # Each as long as the arm reaches, full where the brush was set down and thin where it ran out.
        q, pulls, a = np.random.default_rng(seed), [], x0
        while a < x1:
            b = min(x1, a + q.uniform(0.42, 0.78))
            x, t = np.linspace(a, min(x1, b + 0.06), 40), np.linspace(0, 1, 40)
            off = q.normal(0, 0.0035)
            pulls.append(([(u, y + off + 0.0025 * sin(5 * u) + 0.10 * wide * sin(4 * v + a)) for u, v in zip(x, t)], wide * (0.55 + 0.55 * np.minimum(1, t / 0.04) ** 0.5 - 0.40 * t + 0.10 * np.sin(9 * t + 7 * a)) * np.minimum(1, (1 - t) / 0.05 + 0.15)))
            a = b
        c = paint(c, canvas.mask(lambda pen: [pen.brush(*pull) for pull in pulls]), tone, seed, 0.86)
    xs = np.linspace(x0, x1, int((x1 - x0) * 100) + 2)
    c = paint(c, canvas.mask(lambda pen: pen.brush([(x, wave(x)) for x in xs], 0.0080 + 0.003 * np.sin(xs * 9))), np.array(EARTH) * 0.9, first + 12, 0.85)
    leaves, fruits, x = [], [], x0 + 0.05
    while x < x1 - 0.06:
        side = 1 if r.random() < 0.5 else -1
        leaves.append(leaf(x, wave(x), r.uniform(0.045, 0.088), side * r.uniform(0.55, 1.35) + (pi if r.random() < 0.15 else 0)))
        if r.random() < 0.24:
            fruits.append((x + 0.03, wave(x + 0.03) - side * r.uniform(0.030, 0.046), r.uniform(0.017, 0.025)))
        x += r.choice((0.045, 0.07, 0.085, 0.14), p=(0.3, 0.35, 0.25, 0.10))
    c = foliage(canvas, c, leaves, first + 20)
    return fruit(canvas, c, fruits, first + 80) if fruits else c


S, TALL = 370.0, 895  # Pixels to the metre on every wall, and how high a wall is in them: 2.42 m.
# What has happened to each wall. Its length, its posts, and from where to where somebody painted the branch. Then in places (x, y, half as wide, half as high,
# how much): where clothes, hands and backs have rubbed it, and where the wet has been. `soot` is over a flame (x, from, how broad, how much), `runs` are where
# water has come down (x, from, to), `ghosts` are where something hung for years (x, y, wide, high), and `mended` are where a hole was filled with lime and left.
WALLS = dict(
    front=dict(long=4.35, posts=(0.085, 1.74, 2.98, 4.265), frieze=(0.0, 4.35), fade=(0.0, 1.9, 0.60),
               rub=((0.85, 0.90, 0.62, 0.10, 0.9), (2.35, 1.05, 0.34, 0.20, 0.75), (3.45, 0.98, 0.42, 0.24, 1.0), (1.60, 1.20, 0.12, 0.30, 0.7), (3.10, 1.30, 0.10, 0.35, 0.8), (2.30, 0.42, 0.40, 0.12, 0.6)),
               wet=((2.05, 0.20, 0.50, 0.16, 0.8), (4.10, 0.22, 0.24, 0.20, 0.7)), soot=((3.91, 1.47, 0.085, 1.0), (0.85, 1.10, 0.16, 0.42)), runs=((2.72, 2.30, 1.30), (1.52, 2.35, 1.72)),
               ghosts=((3.52, 1.62, 0.34, 0.44),), mended=((2.52, 0.78, 0.17, 0.13), (1.15, 0.40, 0.11, 0.09))),
    east=dict(long=5.30, posts=(0.105, 3.265, 5.215), frieze=(3.18, 5.30), fade=(2.6, 4.8, 0.30),
              rub=((1.28, 1.10, 0.30, 0.14, 1.0), (1.90, 1.08, 0.26, 0.13, 0.9), (2.72, 0.88, 0.36, 0.24, 0.9), (3.95, 0.86, 0.50, 0.16, 1.0), (4.10, 1.38, 0.50, 0.22, 0.7), (0.52, 0.85, 0.30, 0.20, 0.7), (3.42, 1.25, 0.10, 0.35, 0.8)),
              wet=((4.92, 0.66, 0.26, 0.34, 1.0), (4.70, 0.18, 0.45, 0.12, 0.7)), soot=((4.86, 0.98, 0.12, 0.6),), runs=((4.62, 2.36, 1.50), (0.62, 2.36, 1.72)), ghosts=(), mended=((4.55, 0.60, 0.13, 0.16),)),
    end=dict(long=4.35, posts=(0.085, 4.265), frieze=(0.0, 4.35), fade=(3.2, 4.35, 0.25),
             rub=((1.60, 1.10, 0.17, 0.42, 1.0), (2.82, 1.08, 0.20, 0.42, 1.0), (1.10, 1.02, 0.34, 0.16, 0.7), (3.55, 0.55, 0.50, 0.20, 0.9), (3.05, 1.35, 0.12, 0.26, 0.6)),
             wet=((0.46, 0.72, 0.32, 0.34, 1.0), (1.30, 0.17, 0.40, 0.12, 0.8), (3.20, 0.18, 0.40, 0.14, 0.7)), soot=((0.34, 1.05, 0.10, 0.5),), runs=((3.95, 2.36, 1.40),), ghosts=((3.30, 1.62, 0.26, 0.36),), mended=((1.36, 0.52, 0.15, 0.20),)),
    west=dict(long=5.30, posts=(0.085, 1.72, 3.20, 5.215), frieze=(0.0, 5.30), fade=(3.0, 5.3, 0.55),
              rub=((1.15, 0.88, 0.52, 0.22, 1.0), (2.35, 0.95, 0.42, 0.18, 0.7), (4.30, 0.50, 0.55, 0.14, 1.0), (3.62, 1.10, 0.14, 0.50, 0.9), (4.98, 1.05, 0.14, 0.45, 0.8)),
              wet=((2.50, 0.30, 0.55, 0.26, 0.9), (3.72, 0.42, 0.22, 0.34, 0.8), (0.45, 0.20, 0.40, 0.14, 0.6)), soot=(), runs=((3.66, 2.36, 0.95), (3.74, 2.30, 1.35), (4.96, 2.36, 1.30), (0.95, 2.36, 1.62)), ghosts=((2.42, 1.66, 0.30, 0.40),), mended=((0.42, 0.62, 0.13, 0.17),)),
)
# Where each lies in the picture: its left edge and its upper one.
PLACE = dict(west=(0, 0), end=(1961, 0), east=(0, TALL), front=(1961, TALL))


def round_about(x, y, them, seed, shape, power=1.0):
    """How much of something there is at each place, with an edge that is nowhere round."""
    wob = 0.55 * (field(shape, seed, 150) - 0.5) + 0.35 * (field(shape, seed + 1, 45) - 0.5)
    out = np.zeros(shape)
    for a, b, wide, high, much in them:
        d = ((x - a) / wide) ** 2 + ((y - b) / high) ** 2
        out = np.maximum(out, much * np.exp(-np.maximum(d * (1 + wob * 1.6) + wob * 0.9, 0) ** power))
    return out


def wall(side):
    """One wall of the room, all of it, as it has become. It was painted once, in two days, and nobody has had the money to do it again."""
    own = WALLS[side]
    seed = 4000 + 700 * list(WALLS).index(side)
    shape = (TALL, round(own["long"] * S))
    up, x = np.mgrid[0:shape[0], 0:shape[1]]
    up, x = (TALL - up) / S, x / S
    canvas = Canvas(shape, S, seed)
    bare = plaster(shape, seed + 10)
    old = limewash(bare, (0.47, 0.365, 0.225), seed + 40, 0.85 * np.ones(shape))
    c = limewash(bare, WASH, seed + 50, np.clip(0.84 + 0.30 * (field(shape, seed + 58, 60) - 0.5), 0, 1), 0.36, 1.5)
    # The orange below goes up to a cord that was struck along the wall, and here and there over it.
    wobble = (field(shape, seed + 60, 160) - 0.5) * 0.016 + (field(shape, seed + 61, 14) - 0.5) * 0.006
    low = edge(1.015 + wobble - up, 0.005)
    dado = limewash(bare, DADO, seed + 70, np.clip(0.90 + 0.16 * (field(shape, seed + 78, 200) - 0.5) - 0.12 * np.exp(-((up - 1.0) / 0.05) ** 2), 0, 1), 0.42, 2.4)
    if side == "east":
        low = low * np.clip((x - 3.18) / 0.004, 0, 1)
    c = mix(c, dado, low)
    c = frieze(canvas, c, seed + 80, *dict(front=(4, 0.0), east=(3.4, 2.0), end=(3.1, 1.1), west=(3.7, 2.9))[side], *own["frieze"])
    if side == "east":
        # The tree is as old as the rest. The sun from the window across the room has been at the crown, and the lime comes through the whole of it.
        new, thin = tree(canvas, c, bare), layers(shape, seed + 90, (120, 34, 9, 3))
        c = mix(new, c, np.clip(0.16 + 0.55 * np.clip((thin - 0.52) * 4, 0, 1) + 0.30 * np.clip((layers(shape, seed + 96, (26, 8, 2.5)) - 0.54) * 6, 0, 1), 0, 0.85))

    rub, wet = round_about(x, up, own["rub"], seed + 100, shape), round_about(x, up, own["wet"], seed + 110, shape)
    post = np.zeros(shape)
    for p in own["posts"]:
        post = np.maximum(post, np.exp(-np.maximum(np.abs(x - p) - 0.075, 0) / 0.035))
    if side == "west":  # And about the window.
        d = np.maximum(np.maximum(3.82 - x, x - 4.82), np.maximum(0.62 - up, up - 1.97))
        post = np.maximum(post, np.exp(-np.maximum(d, 0) / 0.05))
    if side == "end":
        post = np.maximum(post, np.exp(-np.maximum(np.maximum(1.75 - x, x - 2.65), 0) / 0.05) * (up < 2.1))
    foot = np.clip(field(shape, seed + 120, 210) * 1.5 - 0.20, 0, 1) * np.exp(-((np.maximum(up - 0.13, 0) / (0.045 + 0.13 * field(shape, seed + 121, 120))) ** 2))

    # A sleeve takes the paint with it, a little every night: the colour goes thin, and grows together with the lime, along the way the arm goes.
    dust = np.clip((layers(shape, seed + 130, (60, 22, 7, 3)) - 0.66 + 0.40 * rub + 0.10 * field(shape, seed + 135, 260)) * 4.0, 0, 1)
    swept = np.clip(field(shape, seed + 136, 2.2, 6, 40) * 3 - 1.35, 0, 1) * np.clip(rub * 1.6 - 0.15, 0, 1)
    c = mix(c, limewash(bare, (0.52, 0.415, 0.275), seed + 140, 0.9 * np.ones(shape)), 0.80 * np.clip(dust * (0.35 + 0.60 * rub) + 0.45 * swept, 0, 1))
    # Where it is knocked it comes off in flakes: first the orange, then the straw colour that it had before, then the lime from the clay.
    much = 0.20 + 0.36 * foot + 0.30 * rub + 0.34 * wet + 0.46 * post * np.clip(field(shape, seed + 150, 110) * 2.2 - 0.45, 0, 1)
    if side == "east":
        much = much + 0.20 * (x < 3.18) * (up > 0.62) * np.clip(field(shape, seed + 152, 130) * 2.5 - 0.7, 0, 1)
    f = np.maximum(flakes(shape, seed + 160, much), flakes(shape, seed + 1167, much * 0.95, (150, 60, 20, 7, 3)))
    c = wear_off(c, old, f)
    c = wear_off(c, bare, f - 0.22 - 0.35 * field(shape, seed + 170, 24))
    clay = mix((0.235, 0.155, 0.088), (0.33, 0.235, 0.145), layers(shape, seed + 180, (14, 4))) * lit(layers(shape, seed + 186, (8, 3)), 1.4)[..., None]
    straw_ = np.clip(field(shape, seed + 188, 1.5, 25, 16) * 7 - 6.0, 0, 1)
    clay = mix(clay, (0.46, 0.36, 0.19), 0.7 * straw_)
    c = wear_off(c, clay, f - 1.10)

    # What was filled, with other lime, flush and smeared out, and never painted. One sees the trowel in it.
    for j, (a, b, wide, high) in enumerate(own["mended"]):
        m = round_about(x, up, ((a, b, wide, high, 1.0),), seed + 200 + 5 * j, shape, 2.0)
        fill = mix((0.37, 0.305, 0.210), (0.475, 0.405, 0.295), layers(shape, seed + 202 + 5 * j, (50, 12), turn=30, long=3)) * lit(layers(shape, seed + 204 + 5 * j, (24, 6), turn=30, long=3), 0.9)[..., None]
        gone = edge(m - 0.42 + 0.10 * (layers(shape, seed + 206 + 5 * j, (16, 5)) - 0.5), 0.07)
        rim = np.exp(-(((m - 0.42) / 0.05) ** 2))
        c = mix(mix(c, (0.45, 0.375, 0.26), 0.45 * edge(m - 0.16 - 0.2 * field(shape, seed + 207 + 5 * j, 40, 30, 4), 0.25)) * (1 - 0.18 * rim)[..., None], fill, 0.93 * gone)

    # Light and smoke. Towards the window the colour has gone out of it, but not where something hung.
    a, b, much = own["fade"]
    light = np.clip((b - x) / (b - a) if side == "front" else (x - a) / (b - a), 0, 1) * much
    for gx, gy, wide, high in own["ghosts"]:
        inside = edge(wide / 2 - np.abs(x - gx - 0.02 * (up - gy)), 0.010) * edge(high / 2 - np.abs(up - gy), 0.010)
        light = light * (1 - 0.85 * inside)
        c = c * (1 + 0.10 * inside - 0.22 * edge(0.007 - np.hypot(x - gx, (up - gy - high / 2 - 0.02)), 0.004))[..., None]
    grey = (c @ np.array((0.30, 0.59, 0.11)))[..., None] * np.array((1.13, 1.0, 0.80))
    c = mix(c, mix(grey, LIME, 0.28), np.clip(0.10 + light * (0.75 + 0.4 * (field(shape, seed + 210, 120) - 0.5)), 0, 0.8))
    smoke = 0.34 * np.clip((up - 1.55) / 0.85, 0, 1) ** 1.5 * (0.55 + 0.9 * layers(shape, seed + 220, (160, 60, 20)))
    c = c * (1 - 0.62 * smoke)[..., None] * mix((1, 1, 1), (0.92, 0.84, 0.70), smoke * 1.5)
    for a, b, wide, much in own["soot"]:
        t = np.clip((up - b) / 0.95, 0, 1)
        broad = wide * (0.45 + 1.7 * t**0.7)
        lean = a + 0.05 * np.sin(5 * t + a) * t
        m = much * np.exp(-np.abs((x - lean) / broad) ** 2.2) * np.clip((up - b) / 0.20, 0, 1) ** 0.7 * (1 - 0.72 * t) * (0.62 + 0.76 * layers(shape, seed + 230, (40, 14, 5), turn=90, long=2))
        c = mix(c, (0.030, 0.024, 0.020), np.clip(m, 0, 0.92))

    # Grease of hands and backs, round the places where the paint is thin; and water, that leaves a line where it stopped.
    c = c * mix((1, 1, 1), (0.56, 0.46, 0.35), np.clip(rub * 1.15 - 0.10, 0, 1) * (1 - 0.45 * dust) * (0.35 + 0.65 * layers(shape, seed + 240, (40, 12))))
    c = c * mix((1, 1, 1), (0.62, 0.55, 0.45), 0.55 * np.clip(wet * 1.3, 0, 1)) * (1 - 0.35 * np.exp(-(((wet - 0.30) / 0.035) ** 2)) * field(shape, seed + 250, 60))[..., None]
    for j, (a, top, end) in enumerate(own["runs"]):
        q = np.random.default_rng(seed + 260 + j)
        way = a + 0.020 * np.interp(up, np.linspace(0, 2.5, 14), np.cumsum(q.normal(0, 0.5, 14)))
        t = np.clip((top - up) / (top - end), 0, 1.3)
        # It came down in several threads that ran together, each time a little beside the last.
        broad = (0.075 * (1 - np.clip(t, 0, 1)) ** 1.4 + 0.016) * (0.45 + 1.5 * field(shape, seed + 270 + j, 26, 90, 4)) * (0.7 + 0.6 * field(shape, seed + 271 + j, 120))
        d = np.abs(x - way) / np.maximum(broad, 1e-3)
        body = np.clip(1.5 - d, 0, 1) * np.clip((1.05 - t + 0.25 * (field(shape, seed + 272 + j, 14, 90, 8) - 0.5)) * 5, 0, 1) * (up < top + 0.1)
        rim = np.exp(-(((d - 1.0) / 0.20) ** 2)) * np.clip((1.0 - t) * 4, 0, 1) * (up < top + 0.1)
        c = c * mix((1, 1, 1), (0.66, 0.56, 0.42), 0.50 * body * (0.35 + 0.65 * field(shape, seed + 273 + j, 20, 90, 7))) * (1 - 0.20 * rim * np.clip(field(shape, seed + 275 + j, 30) * 2 - 0.7, 0, 1))[..., None]

    # It has cracked where the house has settled, from the posts and from the corners of what was cut into it.
    q = np.random.default_rng(seed + 300)
    for p in own["posts"][:-1]:
        for _ in range(2):
            y0, side_ = q.uniform(0.5, 2.2), 1 if p < 0.2 else q.choice((-1, 1))
            way = [(p + 0.07 * side_, y0)]
            turn_ = q.uniform(-0.9, 0.9)
            for _ in range(int(q.integers(14, 42))):
                turn_ = 0.90 * turn_ + q.normal(0, 0.26)
                way.append((way[-1][0] + side_ * 0.022 * cos(turn_), way[-1][1] + 0.022 * sin(turn_)))
            m = canvas.mask(lambda pen: pen.brush(way, 0.0050 * (0.4 + q.random(len(way))) * np.linspace(1, 0.2, len(way))))
            c = c * (1 - 0.70 * m)[..., None]
    c = c * (1 - 0.5 * np.clip(0.75 * cracks(shape, seed + 340, 300, 0.7) * np.clip(field(shape, seed + 346, 200) * 6 - 3.3, 0, 1) + 0.5 * cracks(shape, seed + 348, 120, 0.5) * np.clip(field(shape, seed + 352, 130) * 6 - 4.0, 0, 1), 0, 1))[..., None]
    # Nails that are gone, each with its rust or its hole, scratches, flies, and the dirt of the floor.
    holes = [(q.uniform(0.2, own["long"] - 0.2), q.uniform(1.25, 2.05)) for _ in range(9)]
    c = c * (1 - 0.85 * canvas.mask(lambda pen: [pen.dot(a, b, 0.0042, n=7) for a, b in holes]))[..., None]
    c = c * mix((1, 1, 1), (0.62, 0.38, 0.20), 0.6 * canvas.mask(lambda pen: [pen.brush([(a, b), (a + 0.002, b - 0.05), (a, b - 0.12)], (0.009, 0.006, 0.001)) for a, b in holes[::2]]))
    flies = [(q.uniform(0, own["long"]), q.uniform(1.3, 2.3)) for _ in range(150)]
    c = c * (1 - 0.6 * canvas.mask(lambda pen: [pen.dot(a, b, q.uniform(0.0012, 0.0026), n=5) for a, b in flies]))[..., None]
    scratch = np.clip(field(shape, seed + 360, 1.3, 4, 60) * 6 - 5.1, 0, 1) * np.clip(field(shape, seed + 364, 70) * 2 - 0.8 + 0.6 * rub, 0, 1) * (up < 1.3)
    c = mix(c, LIME, 0.34 * scratch * field(shape, seed + 366, 40))
    dirt = 0.62 * np.clip(1 - up / 0.50, 0, 1) ** 1.6 + 0.16 * np.clip(field(shape, seed + 372, 120) * 2 - 1, 0, 1) * (up < 1.0)
    return np.clip(c * (1 - 0.72 * np.clip(dirt * (0.55 + 0.9 * layers(shape, seed + 370, (60, 20, 6))), 0, 1))[..., None], 0, 1)


def ox(canvas, c, x0, y0, size, seed):
    """The ox of the house, which has got at the tree: it has an orange in its mouth."""
    s = lambda *points: [(x0 + size * a, y0 + size * b) for a, b in points]
    far = lambda a, high: s(*line([(a - 0.075, 0.42), (a + 0.085, 0.42), (a + 0.060, 0.22), (a + 0.045, 0.06), (a + 0.075, 0.0), (a - 0.045, 0.0), (a - 0.035, 0.12), (a - 0.060, 0.24)], True, 5))
    body = s(*line([(0.10, 0.74), (0.02, 0.66), (0.02, 0.48), (0.10, 0.36), (0.30, 0.31), (0.55, 0.30), (0.74, 0.34), (0.86, 0.42), (0.95, 0.55), (1.02, 0.72), (0.98, 0.86), (0.84, 0.88), (0.66, 0.83), (0.45, 0.80), (0.25, 0.80)], True, 6))
    # The head goes up towards the leaves.
    head = s(*line([(0.84, 0.86), (0.90, 1.00), (1.00, 1.10), (1.12, 1.12), (1.26, 1.13), (1.36, 1.09), (1.385, 1.01), (1.31, 0.95), (1.20, 0.93), (1.10, 0.86), (1.02, 0.74), (0.90, 0.72)], True, 6))
    tail = s(*line([(0.06, 0.72), (-0.03, 0.66), (-0.055, 0.50), (-0.03, 0.34), (-0.07, 0.24)], False, 6))
    tuft = s(*line([(-0.03, 0.30), (-0.005, 0.22), (-0.05, 0.10), (-0.115, 0.07), (-0.10, 0.20)], True, 5))
    legs = [far(a, 0) for a in (0.16, 0.34, 0.66, 0.84)]
    dark = np.array(OXEN) * 0.55
    edges = lambda them: canvas.mask(lambda pen: [pen.brush([*legs[j], legs[j][0]], size * 0.010 * np.array((0.7, 1.3, 0.6, 1.2, 0.8))) for j in them])
    c = paint(c, canvas.mask(lambda pen: [pen.area(legs[j]) for j in (1, 2)]), dark, seed, 0.95)
    c = ink(c, edges((1, 2)), seed + 50, 0.8)
    c = paint(c, canvas.mask(lambda pen: [pen.area(legs[j]) for j in (0, 3)]), OXEN, seed + 2, 1.0, 80)
    c = ink(c, edges((0, 3)), seed + 52, 0.8)
    c = paint(c, canvas.mask(lambda pen: [pen.area(body), pen.area(head)]), OXEN, seed + 3, 1.0, 80)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(tail, size * 0.030), pen.area(tuft)]), dark, seed + 6, 0.95)
    # Shade under the belly and behind the shoulder, and a light back.
    c = paint(c, canvas.mask(lambda pen: [pen.area(s(*line([(0.12, 0.40), (0.30, 0.31), (0.55, 0.30), (0.76, 0.35), (0.70, 0.43), (0.50, 0.40), (0.28, 0.41)], True, 5))), pen.brush(s(*line([(0.74, 0.78), (0.69, 0.66), (0.72, 0.50), (0.80, 0.44)])), (size * 0.01, size * 0.035, size * 0.01))]), dark, seed + 9, 0.6)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(s(*line([(0.14, 0.755), (0.35, 0.765), (0.62, 0.79), (0.84, 0.845)])), (size * 0.01, size * 0.05, size * 0.02)), pen.brush(s(*line([(0.94, 0.98), (1.06, 1.07), (1.22, 1.085)])), (size * 0.01, size * 0.035, size * 0.01))]), np.array(OXEN) * (1.9, 2.3, 2.3), seed + 12, 0.55)
    white = [s(*line([(1.06, 1.095), (1.16, 1.10), (1.27, 1.105), (1.255, 1.055), (1.14, 1.045)], True, 5)), s(*line([(1.28, 1.08), (1.36, 1.08), (1.38, 1.01), (1.31, 0.955), (1.25, 0.965), (1.255, 1.02)], True, 5))]
    c = paint(c, canvas.mask(lambda pen: [pen.area(w) for w in white]), (0.40, 0.235, 0.145), seed + 15, 0.95)
    hooves = [s((a - 0.050, 0.0), (a + 0.080, 0.0), (a + 0.052, 0.062), (a - 0.036, 0.062)) for a in (0.16, 0.34, 0.66, 0.84)]
    eye = [(1.135, 1.045)]
    horns = [s(*line([(1.035, 1.08), (1.08, 1.17), (1.16, 1.235), (1.27, 1.25), (1.345, 1.315)])), s(*line([(0.965, 1.06), (0.925, 1.16), (0.93, 1.27), (1.00, 1.345), (1.085, 1.36)]))]
    c = paint(c, canvas.mask(lambda pen: [pen.brush(h, (size * 0.108, size * 0.092, size * 0.062, size * 0.020)) for h in horns]), INK, seed + 18, 0.9)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(h, (size * 0.080, size * 0.064, size * 0.038, size * 0.006)) for h in horns]), (0.42, 0.31, 0.18), seed + 21, 1.0)
    ear = [s(*line([(0.975, 1.03), (0.93, 1.02), (0.86, 1.055), (0.825, 1.03), (0.88, 0.975), (0.95, 0.97)], True, 5))]
    c = paint(c, canvas.mask(lambda pen: [pen.area(e) for e in ear]), np.array(OXEN) * 1.5, seed + 24, 0.95)
    lines = [(body, 0.011), (head, 0.012), (ear[0], 0.010)]
    c = ink(c, canvas.mask(lambda pen: [pen.brush([*l, l[0]], size * w * np.array((0.7, 1.3, 0.6, 1.2, 0.8))) for l, w in lines]), seed + 27, 0.8)
    # The near legs grow out of the body, and have no line there.
    c = paint(c, canvas.mask(lambda pen: [pen.area(s(*line([(a - 0.085, 0.50), (a + 0.095, 0.50), (a + 0.078, 0.32), (a - 0.066, 0.32)], True, 4))) for a in (0.16, 0.84)]), OXEN, seed + 29, 1.0, 80)
    c = paint(c, canvas.mask(lambda pen: [pen.area(s((0.86, 0.855), (0.98, 0.95), (1.07, 0.86), (1.00, 0.72), (0.90, 0.74)))]), OXEN, seed + 30, 0.9)
    c = paint(c, canvas.mask(lambda pen: [*(pen.area(h) for h in hooves), *(pen.dot(x0 + size * a, y0 + size * b, size * 0.030, flat=0.8) for a, b in eye), pen.dot(x0 + size * 1.345, y0 + size * 1.045, size * 0.014), pen.brush(s(*line([(1.235, 0.975), (1.30, 0.985), (1.35, 0.985)])), size * 0.010)]), INK, seed + 33, 0.95)
    c = paint(c, canvas.mask(lambda pen: [pen.dot(x0 + size * 1.143, y0 + size * 1.055, size * 0.010)]), (0.7, 0.62, 0.48), seed + 36, 1.0)
    on = [(x0 + size * 1.425, y0 + size * 0.985, size * 0.070)]
    return fruit(canvas, c, on, seed + 40)


class Beside:
    """A canvas that begins somewhere along another one."""

    def __init__(self, canvas, x0):
        self.canvas, self.x0 = canvas, x0

    def mask(self, draw):
        x0 = self.x0
        move = lambda points: [(x + x0, y) for x, y in points]

        class Pen:
            def __init__(self, pen):
                self.pen = pen

            def area(self, points, *more):
                self.pen.area(move(points), *more)

            def brush(self, points, *more):
                self.pen.brush(move(points), *more)

            def dot(self, x, *more, **how):
                self.pen.dot(x + x0, *more, **how)

        return self.canvas.mask(lambda pen: draw(Pen(pen)))


def tree(canvas, c, bare):
    """On the wall behind the bed: an orange tree, by a painter who had never seen one. 2.99 m of it, from 0.19."""
    shape = canvas.shape
    canvas = Beside(canvas, 0.19)
    r = np.random.default_rng(12)
    # The hill it stands on, with tufts.
    hill = lambda x: 0.66 + 0.10 * sin(1.1 * x + 0.4) + 0.03 * sin(3.1 * x)
    c = paint(c, canvas.mask(lambda pen: pen.area([(-0.25, -0.1), *((x, hill(x)) for x in np.linspace(-0.25, 2.99, 60)), (2.99, -0.1)])), (0.115, 0.185, 0.060), 520, 1.0, 10)
    blades = [(x, hill(x) - r.uniform(0.0, 0.42), r.uniform(0.045, 0.100), r.uniform(-0.45, 0.45)) for x in r.uniform(0, 2.99, 84)]
    for k, tone in enumerate(((0.06, 0.11, 0.035), (0.20, 0.27, 0.085))):
        c = paint(c, canvas.mask(lambda pen: [pen.brush([(x + d, y), (x + d + h * (a + d * 12) * 0.5, y + h * 0.6), (x + d + h * (a + d * 12), y + h)], (0.017, 0.013, 0.004)) for x, y, h, a in blades[k::2] for d in (-0.020, 0, 0.018)]), tone, 530 + 5 * k, 0.9, 80)
    flowers = [(x, hill(x) - r.uniform(0.03, 0.40)) for x in r.uniform(0.05, 2.9, 26)]
    c = paint(c, canvas.mask(lambda pen: [pen.dot(x + 0.013 * cos(a), y + 0.013 * sin(a), 0.0085, n=8) for x, y in flowers for a in np.linspace(0, 2 * pi, 6)[:-1]]), (0.66, 0.58, 0.44), 540, 0.95)
    c = paint(c, canvas.mask(lambda pen: [pen.dot(x, y, 0.007, n=8) for x, y in flowers]), GOLD, 544, 0.95)
    # The trunk comes up behind the head of the bed and goes out over the whole wall.
    stems = [
        ([(1.47, 0.55), (1.50, 0.85), (1.45, 1.10), (1.49, 1.30)], (0.25, 0.165, 0.15, 0.13)),
        ([(1.47, 1.22), (1.28, 1.40), (1.00, 1.50), (0.70, 1.48), (0.42, 1.60), (0.18, 1.56)], (0.10, 0.075, 0.055, 0.040, 0.025, 0.010)),
        ([(1.50, 1.24), (1.72, 1.42), (2.00, 1.50), (2.28, 1.66), (2.56, 1.70), (2.82, 1.82)], (0.10, 0.075, 0.055, 0.042, 0.026, 0.010)),
        ([(1.48, 1.28), (1.42, 1.55), (1.22, 1.76), (0.98, 1.86), (0.72, 2.00), (0.52, 2.16)], (0.085, 0.060, 0.045, 0.032, 0.022, 0.012)),
        ([(1.50, 1.28), (1.60, 1.56), (1.78, 1.76), (1.98, 1.90), (2.20, 2.14)], (0.085, 0.060, 0.045, 0.032, 0.018)),
        ([(1.49, 1.34), (1.50, 1.62), (1.46, 1.88), (1.54, 2.20)], (0.070, 0.050, 0.035, 0.020)),
        ([(0.70, 1.48), (0.55, 1.34), (0.34, 1.28), (0.14, 1.32)], (0.032, 0.026, 0.018, 0.008)),
        ([(0.98, 1.86), (0.60, 1.80), (0.28, 1.88), (0.10, 1.98)], (0.030, 0.024, 0.018, 0.008)),
        ([(2.28, 1.66), (2.48, 1.92), (2.70, 2.06), (2.86, 2.16)], (0.032, 0.026, 0.018, 0.010)),
        ([(1.00, 1.50), (0.92, 1.66), (0.74, 1.70)], (0.026, 0.018, 0.008)),
        ([(2.00, 1.50), (2.14, 1.42), (2.24, 1.43)], (0.026, 0.018, 0.008)),
    ]
    stems = [(line(p), w) for p, w in stems]
    c = paint(c, canvas.mask(lambda pen: [pen.brush(p, np.array(w) * 1.0 + 0.010) for p, w in stems] + [pen.brush(line([(1.47 + 0.05 * s, 0.72), (1.47 + 0.14 * s, 0.60), (1.47 + 0.30 * s, 0.56)]), (0.10, 0.05, 0.01)) for s in (-1, 1)]), INK, 550, 0.9, 80)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(p, np.array(w) * 0.88) for p, w in stems] + [pen.brush(line([(1.47 + 0.05 * s, 0.72), (1.47 + 0.14 * s, 0.60), (1.47 + 0.30 * s, 0.56)]), (0.08, 0.035, 0.004)) for s in (-1, 1)]), EARTH, 553, 0.95, 80)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(p + np.array([-0.18, 0.05]) * np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, len(w)), w)[:, None], np.array(w) * 0.26) for p, w in stems]), np.array(EARTH) * (1.9, 1.9, 1.7), 556, 0.75, 80)
    bark = [(1.47 + r.uniform(-0.06, 0.06), y) for y in np.linspace(0.62, 1.22, 16)]
    c = paint(c, canvas.mask(lambda pen: [pen.brush(line([(x - 0.02, y), (x, y + 0.018), (x + 0.02, y + 0.004)]), (0.002, 0.006, 0.002)) for x, y in bark]), INK, 559, 0.7)
    # Leaves along every branch, and the fruit under them on stalks.
    leaves, fruits, stalks = [], [], []
    for p, w in stems[1:]:
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        for t in np.arange(0.14, run[-1], 0.050):
            at = np.array([np.interp(t, run, p[:, k]) for k in (0, 1)])
            way = np.array([np.interp(t + 0.02, run, p[:, k]) - np.interp(t - 0.02, run, p[:, k]) for k in (0, 1)])
            a = np.arctan2(way[1], way[0])
            for side in (-1, 1):
                if r.random() < 0.86:
                    leaves.append(leaf(*at, r.uniform(0.085, 0.145), a + side * r.uniform(0.45, 1.35), r.uniform(0.19, 0.25)))
    # So that they neither lie on each other nor in a row.
    tries = 0
    while len(fruits) < 46 and tries < 6000:
        tries += 1
        p, w = stems[1 + int(r.integers(len(stems) - 1))]
        at = p[int(r.integers(len(p) // 5, len(p)))]
        x, y, size = at[0] + r.uniform(-0.05, 0.05), at[1] - r.uniform(0.10, 0.17), r.uniform(0.046, 0.058)
        pair = [(x - size * 0.98, y, size), (x + size * 0.98, y - r.uniform(-0.015, 0.03), size * r.uniform(0.9, 1.05))]
        if any(not (0.07 < a < 2.92 and 1.10 < b < 2.14) or (2.20 < a < 2.90 and b < 1.52) for a, b, _ in pair) or any(np.hypot(a - u, b - v) < (q + s) * 1.25 for a, b, q in pair for u, v, s in fruits):
            continue
        pair = pair[: 1 if r.random() < 0.3 else 2]
        fruits += pair
        stalks += [line([(at[0], at[1]), ((at[0] + a) / 2 + 0.01, (at[1] + b) / 2 + 0.02), (a, b + q * 0.9)]) for a, b, q in pair]
    c = foliage(canvas, c, leaves[::2], 560)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(s, 0.0055) for s in stalks]), np.array(LEAF) * 0.8, 620, 0.95)
    c = fruit(canvas, c, fruits, 630)
    c = foliage(canvas, c, leaves[1::2][: len(leaves) // 3], 650)
    c = ox(canvas, c, 2.14, 0.50, 0.58, 700)
    # A face in the sun, as he has it in the red room, with a cloud for company.
    sx, sy, sr = 0.36, 1.06, 0.13
    straight = [[(sx + sr * 0.97 * cos(a + d), sy + sr * 0.97 * sin(a + d)) for d in (-0.15, 0.15)] + [(sx + sr * 1.62 * cos(a), sy + sr * 1.62 * sin(a))] for a in np.linspace(0, 2 * pi, 9)[:-1]]
    flames = [line([(sx + sr * q * cos(a + e), sy + sr * q * sin(a + e)) for q, e in ((0.97, 0.0), (1.16, 0.10), (1.34, -0.06), (1.56, 0.06))]) for a in np.linspace(0, 2 * pi, 9)[:-1] + pi / 8]
    c = paint(c, canvas.mask(lambda pen: [pen.area(q) for q in straight] + [pen.brush(q, (0.040, 0.034, 0.022, 0.002)) for q in flames] + [pen.dot(sx, sy, sr)]), (0.70, 0.37, 0.045), 760, 0.92)
    c = paint(c, canvas.mask(lambda pen: [pen.area(line([(sx + 0.02, sy + 0.10), (sx + 0.085, sy + 0.06), (sx + 0.105, sy - 0.01), (sx + 0.08, sy - 0.075), (sx + 0.02, sy - 0.11), (sx + 0.055, sy - 0.03), (sx + 0.05, sy + 0.05)], True))]), (0.52, 0.215, 0.030), 763, 0.55)
    eye = lambda e: line([(sx + e - 0.026, sy + 0.022), (sx + e, sy + 0.036), (sx + e + 0.027, sy + 0.024), (sx + e, sy + 0.013)], True)
    c = paint(c, canvas.mask(lambda pen: [pen.area(eye(e)) for e in (-0.044, 0.044)]), (0.66, 0.57, 0.40), 765, 0.9)
    c = ink(c, canvas.mask(lambda pen: [
        pen.brush([(sx + sr * cos(a), sy + sr * sin(a)) for a in np.linspace(0, 2 * pi, 40)], 0.0055), *(pen.brush([*q, q[0]], 0.003) for q in straight),
        *(pen.brush([*eye(e), eye(e)[0]], 0.0036) for e in (-0.044, 0.044)), *(pen.dot(sx + e + 0.003, sy + 0.024, 0.0085) for e in (-0.044, 0.044)),
        *(pen.brush(line([(sx + e - 0.032, sy + 0.042), (sx + e, sy + 0.056), (sx + e + 0.030, sy + 0.046)]), (0.002, 0.007, 0.002)) for e in (-0.044, 0.044)),
        pen.brush(line([(sx - 0.016, sy + 0.046), (sx - 0.010, sy + 0.01), (sx - 0.019, sy - 0.030), (sx - 0.004, sy - 0.036), (sx + 0.014, sy - 0.029)]), (0.003, 0.0045, 0.006, 0.0045, 0.003)),
        pen.brush(line([(sx - 0.034, sy - 0.058), (sx - 0.010, sy - 0.055), (sx, sy - 0.058), (sx + 0.012, sy - 0.055), (sx + 0.036, sy - 0.060)]), (0.002, 0.006, 0.0045, 0.006, 0.002)),
        pen.brush(line([(sx - 0.016, sy - 0.072), (sx + 0.002, sy - 0.076), (sx + 0.018, sy - 0.071)]), 0.003),
        pen.brush(line([(sx - 0.070, sy - 0.020), (sx - 0.062, sy - 0.045), (sx - 0.045, sy - 0.060)]), 0.003)]), 766, 0.95)
    return c


BAYS = (1.54, 2.56, 2.30, 1.03)  # How far out from the wall the tree goes between one joist and the next, in metres.
WIDE = 358.0  # Pixels to the metre up there. Each has 1024 of them for its length, and 258 for its 0.72 m.


def canopy(bay):
    """The boards over the bed, between two joists: the tree goes on up there, from the wall out into the room, as far as he could reach from his bench. Each
    is another branch. Where he stopped there is the coal that he drew with first, and nothing on it."""
    shape, seed, long = (258, 1024), 900 + 120 * bay, BAYS[bay]
    canvas = Canvas(shape, WIDE, seed)
    r = np.random.default_rng(seed + 1)
    y, x = np.mgrid[0:258, 0:1024] / WIDE
    grain = field(shape, seed + 2, 2.0, 90, 30) * 0.5 + field(shape, seed + 3, 6, 90, 16) * 0.5
    wood = mix((0.20, 0.135, 0.080), (0.30, 0.215, 0.135), grain)
    done = long * (0.80, 0.70, 0.86, 0.72)[bay]  # So far he came with the colours.
    ground = np.clip(0.78 + 0.26 * (field(shape, seed + 6, 1.6, 90, 30) - 0.5) + 0.20 * (field(shape, seed + 7, 40) - 0.5), 0, 1) * edge(done + 0.22 + 0.25 * (field(shape, seed + 8, 6, 90, 9) - 0.5) - x, 0.10)
    c = mix(wood, np.array(WASH) * (0.90 + 0.20 * field(shape, seed + 5, 1.5, 90, 40))[..., None] * 0.84, ground)
    start = (0.44, 0.30, 0.40, 0.26)[bay]
    main = [(0.0, start)]
    for a in np.arange(0.35, long + 0.1, 0.38):
        main.append((a, float(np.clip(main[-1][1] + r.normal(0, 0.10), 0.18, 0.54))))
    main[-1] = (min(main[-1][0], long - 0.06), main[-1][1])
    stems = [(main, np.linspace(0.040 if bay in (1, 2) else 0.026, 0.006, len(main)))]
    for k, (a, b) in enumerate(main[1:-1]):
        way = (1 if b < 0.36 else -1) * (1 if r.random() < 0.8 else -1)
        l = r.uniform(0.25, 0.60)
        stems.append(([(a - 0.05, b), (a + 0.30 * l, b + way * r.uniform(0.07, 0.13)), (min(a + l, long - 0.04), float(np.clip(b + way * r.uniform(0.15, 0.28), 0.05, 0.68)))], (0.018, 0.012, 0.004)))
    stems = [(line(p), np.array(w)) for p, w in stems]
    here = lambda p: p[0] < done
    coal = canvas.mask(lambda pen: [pen.brush(p, 0.007) for p, w in stems] + [pen.brush([*leaf(*p[k], 0.10, r.uniform(0, 6), 0.22)[0]], 0.004) for p, w in stems for k in range(3, len(p), 5) if not here(p[k])])
    c = mix(c, (0.055, 0.048, 0.042), 0.62 * coal * np.clip(field(shape, seed + 9, 2.0, 30, 3) * 2 - 0.35, 0, 1))
    c = paint(c, canvas.mask(lambda pen: [pen.brush(q, np.interp(np.linspace(0, 1, len(q)), np.linspace(0, 1, len(w)), w)) for p, w in stems for q in [[e for e in p if here(e)]] if len(q) > 2]), np.array(EARTH) * 0.85, seed + 10, 0.9, 90)
    leaves, fruits = [], []
    for p, w in stems:
        run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
        for t in np.arange(0.05, run[-1], 0.066):
            at = np.array([np.interp(t, run, p[:, k]) for k in (0, 1)])
            way = np.array([np.interp(t + 0.02, run, p[:, k]) - np.interp(t - 0.02, run, p[:, k]) for k in (0, 1)])
            a = np.arctan2(way[1], way[0])
            leaves += [leaf(*at, r.uniform(0.070, 0.145), a + side * r.uniform(0.35, 1.45), r.uniform(0.17, 0.27)) for side in (-1, 1) if r.random() < 0.72 and at[0] < done - 0.02]
    for _ in range(300):
        a, b, size = 0.06 + (done - 0.15) * r.uniform() ** 1.1, r.uniform(0.09, 0.62), r.uniform(0.042, 0.058)
        if len(fruits) < done * 5.5 and all(np.hypot(a - u, b - v) > (0.11 if r.random() < 0.2 else 0.19) for u, v, _ in fruits):
            fruits.append((a, b, size))
    c = foliage(canvas, c, leaves[::2], seed + 20)
    c = fruit(canvas, c, fruits, seed + 60)
    c = foliage(canvas, c, leaves[1::2], seed + 80)
    thin = layers(shape, seed + 90, (60, 18, 5))
    c = mix(c, mix(wood, np.array(WASH) * 0.84, 0.7 * ground), np.clip(0.20 + 0.60 * np.clip((thin - 0.50) * 4, 0, 1) + 0.30 * np.clip(field(shape, seed + 96, 1.8, 90, 14) * 3 - 1.5, 0, 1), 0, 0.88))
    f = flakes(shape, seed + 100, 0.46 + 0.16 * (field(shape, seed + 101, 200) - 0.5), (46, 16, 6)) + 0.9 * (grain - 0.5)
    c = wear_off(c, wood, f)
    c = c * (0.88 + 0.22 * grain)[..., None] * mix((1, 1, 1), (0.58, 0.48, 0.36), layers(shape, seed + 110, (120, 40, 14)))
    wander = 0.05 * (field(shape, seed + 113, 40) - 0.5)
    stain_ = np.clip(1.2 + wander * 6 - np.hypot(x - done * 0.6, (y - 0.3) * 1.3) / (0.20 + 0.14 * field(shape, seed + 112, 90)), 0, 1)
    return np.clip(c * mix((1, 1, 1), (0.70, 0.60, 0.44), 0.45 * np.clip(stain_ * 3, 0, 1) + 0.12 * np.exp(-((stain_ - 0.10) / 0.08) ** 2)) if bay == 1 else c, 0, 1)


def plain():
    """What the deep window and the door have: lime with a little straw in it, worn at the edges."""
    shape = (2 * TALL, 4096 - 3571)
    bare = plaster(shape, 7000)
    c = limewash(bare, (0.55, 0.465, 0.325), 7010, 0.85 * np.ones(shape), 0.3, 1.6)
    c = wear_off(c, bare, flakes(shape, 7020, 0.28))
    return c * mix((1, 1, 1), (0.66, 0.58, 0.46), 0.8 * layers(shape, 7030, (120, 40, 12)))


def part(what):
    return wall(what) if isinstance(what, str) else canopy(what)


def walls():
    """All four walls of the room, 4096 by 2048, and along the foot the boards of the ceiling."""
    from multiprocessing import Pool

    with Pool(4) as pool:
        them = dict(zip((*PLACE, 0, 1, 2, 3), pool.map(part, (*PLACE, 0, 1, 2, 3), 1)))
    out = np.zeros((2048, 4096, 3))
    for side, (a, b) in PLACE.items():
        h, w = them[side].shape[:2]
        out[b:b + h, a:a + w] = them[side]
    out[:2 * TALL, 3571:] = plain()
    for bay in range(4):
        out[2 * TALL:, 1024 * bay:1024 * (bay + 1)] = them[bay]
    return out


# ------------------------------------------------------------------------------------------------- what things are made of
CELL, PERIOD = 256, 160
EVEN = 0.5  # What each of the squares gives back on the whole, so that a brush over it is the colour itself.


def square(c, n=CELL, period=None):
    """A picture that repeats, laid out so that a piece of it can begin anywhere. All of them give back as much."""
    period = period or PERIOD * n // CELL
    assert c.shape[:2] == (period, period), c.shape
    c = np.asarray(c, float)
    c = c / c.mean((0, 1)) * EVEN
    edge_ = 4 * n // CELL
    k = (np.arange(n) - edge_) % period
    return c[k][:, k]


P = (PERIOD, PERIOD)
GY, GX = np.mgrid[0:PERIOD, 0:PERIOD] / PERIOD
bump = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))


def weave(n, seed, over=1, rough=0.9, dark=0.30, twill=False):
    """Threads over and under each other, none of them quite as thick as the next."""
    a, b = GX * n + (field(P, seed, 40) - 0.5) * rough, GY * n + (field(P, seed + 1, 40) - 0.5) * rough
    i, j = np.floor(a).astype(int) % n, np.floor(b).astype(int) % n
    on_top = ((i + j) % 4 < 2) if twill else ((i + j) % 2 == 0)
    r = np.random.default_rng(seed)
    warp, weft = r.uniform(0.84, 1.12, n)[i], r.uniform(0.84, 1.12, n)[j]
    shade = np.where(on_top, (dark + (1 - dark) * bump(a)) * warp, (dark + (1 - dark) * bump(b)) * weft * 0.93)
    return shade * (0.95 + 0.1 * layers(P, seed + 5, (50, 16)))


def linen():
    """Fine threads: one sees hardly more of them than that some are thicker than others, both ways."""
    down, across = field(P, 2000, 1.15, 90, 16), field(P, 2001, 1.15, 0, 16)
    slubs = np.clip(field(P, 2002, 1.9, 90, 20) * 5 - 3.6, 0, 1) - np.clip(field(P, 2003, 1.9, 0, 22) * 5 - 3.6, 0, 1)
    cell = 0.5 + 0.5 * np.cos(2 * pi * GX * 64) * np.cos(2 * pi * GY * 64)
    c = 0.84 + 0.13 * down + 0.13 * across + 0.09 * slubs + 0.06 * cell
    return c[..., None] * mix((1.0, 0.965, 0.89), (1.02, 1.0, 0.97), 0.5 * (down + across))


def wool():
    """Fulled cloth: the threads hardly show under the nap."""
    w = weave(32, 2020, twill=True, dark=0.55)
    nap = 0.45 * field(P, 2030, 1.6, 30, 3) + 0.35 * field(P, 2031, 1.6, 110, 3) + 0.2 * field(P, 2032, 14)
    return np.repeat((0.55 * w / w.mean() + 0.55 * (0.55 + 0.9 * nap))[..., None], 3, 2)


def strands(seed, count, tones, wide, long, back, spread):
    r = np.random.default_rng(seed)
    n = PERIOD
    out = np.broadcast_to(np.asarray(back, float), (n, n, 3)).copy()
    for k in range(count):
        x, y, a = r.uniform(0, 1), r.uniform(0, 1), r.normal(0, spread)
        l, w, bend = r.uniform(*long), r.uniform(*wide), r.uniform(-0.25, 0.25)
        m = int(l * n * 1.4)
        t = np.linspace(-0.5, 0.5, m)
        angle = a + bend * t
        cx, cy = x + t * l * np.cos(angle), y + t * l * np.sin(angle)
        tone = np.asarray(tones[int(r.integers(len(tones)))]) * r.uniform(0.7, 1.2) * (0.25 + 0.8 * k / count)
        half = max(1, round(w * n / 2))
        for j in range(-half, half + 1):
            px, py = np.round((cx - j / n * np.sin(angle)) * n).astype(int) % n, np.round((cy + j / n * np.cos(angle)) * n).astype(int) % n
            out[py, px] = tone * (1 - 0.5 * (j / (half + 0.5)) ** 2)
    return out


def straw():
    return strands(2050, 620, ((0.95, 0.80, 0.45), (1.05, 0.92, 0.58), (0.75, 0.62, 0.34), (0.85, 0.80, 0.50)), (0.008, 0.020), (0.2, 0.8), (0.16, 0.12, 0.06), 0.9)


def rush():
    """Plaits of rush sewn side by side: the strands go in and out of each other at a slant."""
    n = 4
    a = GX * n
    i, u = np.floor(a).astype(int), a % 1
    side = np.where(u < 0.5, 1, -1)
    s = GY * 12 + side * np.abs(u - 0.5) * 2.4 + 0.5 * (side > 0)
    j = np.floor(s).astype(int)
    r = np.random.default_rng(21)
    tone = r.uniform(0.70, 1.15, (n, 2, 12))[i, (side > 0).astype(int), j % 12]
    fibre = 0.80 + 0.4 * field(P, 2060, 1.3, 50, 8) * (side > 0) + 0.4 * field(P, 2061, 1.3, -50, 8) * (side < 0)
    c = (0.15 + 0.85 * bump(s)) * (0.45 + 0.55 * np.clip(np.minimum(u, 1 - u) * 9, 0, 1)) * (0.75 + 0.25 * np.clip(np.abs(u - 0.5) * 12, 0, 1)) * tone * fibre
    return mix((0.93, 0.82, 0.52), (0.88, 0.84, 0.54), field(P, 2066, 20))[...] * c[..., None]


def leather():
    """Hide that has been oiled and handled: nearly even, with the fine lines of its grain, a few folds that have cracked and some scuffs."""
    grain = layers(P, 2070, (2.6, 1.4))
    crease = 1 - 0.30 * cracks(P, 2075, 40, 0.8) - 0.16 * cracks(P, 2077, 14, 0.5)
    c = mix((0.84, 0.81, 0.77), (1.10, 1.06, 1.0), layers(P, 2080, (70, 24))) * (lit(grain, 0.30) * crease)[..., None]
    return mix(c, c * 1.35, np.clip(field(P, 2085, 5, 25, 3) * 4 - 3.0, 0, 0.5))


def earthenware():
    """Glaze over thrown clay: rings from the fingers, runs, and pits with the clay in them."""
    ring = 0.5 + 0.5 * np.sin(2 * pi * (GY * 9 + (field(P, 2090, 60) - 0.5) * 0.5))
    c = mix((0.82, 0.80, 0.76), (1.10, 1.08, 1.05), 0.35 * ring + 0.65 * layers(P, 2092, (40, 9)))
    c = mix(c, (0.52, 0.42, 0.34), np.clip(field(P, 2096, 2.4) * 6 - 5.2, 0, 0.35))
    return c * (1 - 0.35 * cracks(P, 2098, 30, 0.6))[..., None]


def iron():
    c = mix((0.75, 0.74, 0.76), (1.3, 1.26, 1.22), layers(P, 2100, (14, 4))) * lit(layers(P, 2104, (7, 3)), 1.2)[..., None]
    return mix(c, (2.3, 0.95, 0.42), np.clip(layers(P, 2108, (26, 7, 3)) * 2.8 - 1.65, 0, 0.75))


def wicker():
    """Rods in front of and behind the stakes."""
    rows, stakes = 14, 5
    b = GY * rows + 0.12 * (field(P, 2110, 30) - 0.5)
    j = np.floor(b).astype(int) % rows
    a = GX * stakes + 0.5 * (j % 2)
    over = 0.5 + 0.5 * np.cos(2 * pi * a)
    r = np.random.default_rng(5)
    c = (0.10 + 0.90 * bump(b)) * (0.35 + 0.65 * over**0.7) * r.uniform(0.75, 1.15, rows)[j] * (0.85 + 0.3 * field(P, 2115, 2, 0, 10))
    stake = np.exp(-(((a % 1) - 0.5) / 0.10) ** 2)
    return mix(np.repeat(c[..., None], 3, 2) * (1.05, 0.95, 0.80), (0.55, 0.45, 0.33), 0.75 * stake * (over < 0.25))


def creased():
    """Linen that has been slept in and worn: folds that run into each other, soft on the one side and sharp on the other. 0.5 m of it."""
    wander = [(field(P, 2120 + k, 60) - 0.5) * 30 for k in (0, 1)]
    y, x = np.mgrid[0:PERIOD, 0:PERIOD]
    high = np.zeros(P)
    for k, (size, turn, much) in enumerate(((34, 65, 1.0), (26, 110, 0.8), (17, 30, 0.45))):
        f = field(P, 2122 + k, size, turn, 2.6)
        f = f[(y + wander[0].astype(int)) % PERIOD, (x + wander[1].astype(int)) % PERIOD]
        high += much * (1 - np.abs(2 * f - 1)) ** 2.2
    high = blur(high, 2.2)
    dx, dy = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) / 2, (np.roll(high, -1, 0) - np.roll(high, 1, 0)) / 2
    c = 1 + 0.46 * (dx * 0.8 + dy * 0.6) - 0.08 * np.clip(blur(high, 7) - high, 0, 1) + 0.05 * (field(P, 2127, 1.2) - 0.5)
    return np.clip(c, 0.6, 1.3)[..., None] * mix((1.0, 0.97, 0.90), (1.0, 1.0, 0.98), layers(P, 2128, (40, 12)))


def blur(a, size):
    """Soft, and it repeats."""
    fx, fy = np.meshgrid(np.fft.rfftfreq(a.shape[1]), np.fft.fftfreq(a.shape[0]))
    return np.fft.irfft2(np.fft.rfft2(a) * np.exp(-2 * (pi * size) ** 2 * (fx**2 + fy**2)), s=a.shape)


def sacking():
    """Coarse plain cloth, a thread over and a thread under, with thick places in them and the stains of whoever lay on it. 0.40 m of it in 320."""
    n, shape = 320, (320, 320)
    y, x = np.mgrid[0:n, 0:n]
    r = np.random.default_rng(2130)
    bend = (field(shape, 2131, 90) - 0.5) * 1.6, (field(shape, 2132, 90) - 0.5) * 1.6
    i, j = np.floor((x + bend[0]) / 2).astype(int) % 160, np.floor((y + bend[1]) / 2).astype(int) % 160
    warp, weft = r.normal(1, 0.085, 160)[i] * (0.93 + 0.14 * field(shape, 2133, 1.6, 90, 22)), r.normal(1, 0.085, 160)[j] * (0.93 + 0.14 * field(shape, 2134, 1.6, 0, 22))
    c = np.where((i + j) % 2 == 0, warp, weft * 0.84)
    thick = np.clip(field(shape, 2135, 1.5, 0, 14) * 6 - 4.7, 0, 1) + np.clip(field(shape, 2136, 1.5, 90, 14) * 6 - 4.7, 0, 1)
    c = (c + 0.16 * thick) * (0.90 + 0.20 * layers(shape, 2137, (110, 40)))
    return c[..., None] * mix((1.0, 0.90, 0.72), (1.02, 0.98, 0.86), layers(shape, 2138, (90, 20)))


def creases(shape, scale, them):
    """Folds in cloth as a height, in metres. Each is a line of points (in metres from the lower left), how broad, how high, and is thin at its ends."""
    h, w = shape
    out = np.zeros(shape)
    for points, wide, high in them:
        q = line(points, parts=6)
        lo, hi = np.floor((q.min(0) - 3 * wide) * scale).astype(int), np.ceil((q.max(0) + 3 * wide) * scale).astype(int)
        x0, x1, y0, y1 = max(0, lo[0]), min(w, hi[0]), max(0, lo[1]), min(h, hi[1])
        if x1 <= x0 or y1 <= y0:
            continue
        y, x = np.mgrid[y0:y1, x0:x1] / scale
        best, side, along = np.full(x.shape, 9.0), np.zeros(x.shape), np.zeros(x.shape)
        for k, (a, b) in enumerate(zip(q, q[1:])):
            d = b - a
            t = np.clip(((x - a[0]) * d[0] + (y - a[1]) * d[1]) / max(d @ d, 1e-12), 0, 1)
            ex, ey = x - a[0] - t * d[0], y - a[1] - t * d[1]
            far = np.hypot(ex, ey)
            near = far < best
            best = np.where(near, far, best)
            side = np.where(near, np.sign(ex * d[1] - ey * d[0]), side)
            along = np.where(near, (k + t) / (len(q) - 1), along)
        own = np.sin(pi * np.clip(along, 0, 1)) ** 0.6
        breadth = wide * np.where(side > 0, 0.55, 1.35) * (0.35 + 0.65 * own)  # Steep on the one side.
        one = high * own * np.exp(-((best / breadth) ** 2))
        out[y0:y1, x0:x1] = np.maximum(out[y0:y1, x0:x1], one) + 0.35 * np.minimum(out[y0:y1, x0:x1], one)
    return out[::-1]


SHEET_BOX = (0.04, 1.36, -0.27, 1.36)  # Of the sheet on the large bed: from the head, and from the side where one gets up.


def sheet():
    """The sheet as somebody left it: a hollow, with folds that run out from it, the lines in which it lay folded in the chest, and a darn. 1.32 by 1.63 m."""
    n = 512
    shape = (n, n)
    wide, high = SHEET_BOX[1] - SHEET_BOX[0], SHEET_BOX[3] - SHEET_BOX[2]
    # Painted square, in units of the longer side, and pressed together along the head.
    x0, t0 = SHEET_BOX[0], SHEET_BOX[2]
    spot = lambda a, b: ((a - x0) * high / wide, b - t0)
    r = np.random.default_rng(61)
    them = []
    for _ in range(26):  # From where the hip lay, and from where the shoulders did.
        cx, cy = ((1.06, 0.50), (0.62, 0.50))[int(r.random() < 0.45)]
        a = r.uniform(0, 2 * pi)
        d0, l, bend = r.uniform(0.10, 0.24), r.uniform(0.12, 0.42), r.normal(0, 0.35)
        q = [spot(cx + (d0 + l * t) * cos(a + bend * t), cy + 0.85 * (d0 + l * t) * sin(a + bend * t)) for t in (0, 0.33, 0.66, 1)]
        them.append((q, r.uniform(0.020, 0.044), r.uniform(0.0008, 0.0026)))
    for _ in range(22):  # Short ones across the hollow, as in the bend of an arm.
        a, b = r.normal(0.90, 0.20), r.normal(0.50, 0.11)
        l, lean = r.uniform(0.05, 0.16), r.normal(0, 0.5)
        them.append(([spot(a + l * t * sin(lean) + 0.02 * sin(3 * t + _), b + l * t * cos(lean)) for t in (-1, -0.3, 0.3, 1)], r.uniform(0.012, 0.024), r.uniform(0.0005, 0.0016)))
    for a in np.arange(0.10, 1.36, 3.0):  # Where it goes over the edge and hangs.
        a += r.normal(0, 0.014)
        up = r.uniform(0.02, 0.24)
        them.append(([spot(a + r.normal(0, 0.01), -0.27), spot(a, -0.14), spot(a + r.normal(0, 0.015), 0.0), spot(a + r.normal(0, 0.05), up)], r.uniform(0.010, 0.019), r.uniform(0.0015, 0.0035)))
    for _ in range(16):  # Under the pillows, and by the wall, where it is tucked in.
        b = r.uniform(0.05, 1.3)
        them.append(([spot(0.08, b), spot(0.20, b + r.normal(0, 0.03)), spot(0.36 + r.uniform(0, 0.15), b + r.normal(0, 0.08))], r.uniform(0.008, 0.016), r.uniform(0.0010, 0.0030)))
        a = r.uniform(0.2, 1.3)
        them.append(([spot(a, 1.36), spot(a + r.normal(0, 0.03), 1.22), spot(a + r.normal(0, 0.08), 1.02)], r.uniform(0.008, 0.016), r.uniform(0.0010, 0.0026)))
    scale = n / high
    h = creases(shape, scale, them)
    y, x = np.mgrid[0:n, 0:n] / n
    a, b = x0 + x * wide, t0 + (1 - y) * high
    # The squares in which it was folded.
    for at, axis in ((0.50, a), (0.98, a), (0.16, b), (0.62, b), (1.08, b)):
        h += 0.0036 * np.exp(-(((axis - at) / 0.0055) ** 2)) * (0.5 + 0.5 * field(shape, int(at * 100), 90))
    h += 0.004 * layers(shape, 2200, (70, 26))
    h = h * scale  # In pixels, so that a slope is a slope.
    dx, dy = np.gradient(h, axis=1), np.gradient(h, axis=0)
    # The day comes from the foot of the bed and a little from the side by the window, which is up in the picture.
    c = 1 - 0.62 * dx + 0.34 * dy - 0.05 * np.clip(blur(h, 9) - h, 0, 4)
    c = np.clip(c, 0.52, 1.24) * (0.97 + 0.06 * field(shape, 2204, 1.2)) * (0.95 + 0.10 * field(shape, 2205, 1.15, 0, 18)) * (0.95 + 0.10 * field(shape, 2203, 1.15, 90, 18))
    c *= 0.95 + 0.10 * ((np.digitize(a, (0.50, 0.98)) + np.digitize(b, (0.16, 0.62, 1.08))) % 2) * field(shape, 2202, 120)  # Each square has lain on its own side.
    used = np.exp(-(((a - 0.95) / 0.42) ** 2 + ((b - 0.48) / 0.20) ** 2)) + 0.7 * np.exp(-(((a - 0.40) / 0.14) ** 2 + ((b - 0.46) / 0.16) ** 2))
    c = c[..., None] * mix((1.0, 0.975, 0.92), (0.80, 0.71, 0.56), np.clip(used, 0, 1) * (0.5 + 0.5 * layers(shape, 2206, (50, 16))))
    # A darn, in thread that is whiter than the rest, and where wine or dye ran once.
    darn = (np.abs(a - 1.18) < 0.022) & (np.abs(b - 0.90) < 0.026)
    c = np.where(darn[..., None], c * (0.90 + 0.24 * (np.sin(a * 2600) > 0) * (np.sin(b * 2200) > 0))[..., None], c)
    ring = np.hypot(a - 0.78, (b - 0.98) * 1.2) + 0.014 * (field(shape, 2208, 24) - 0.5)
    c = c * mix((1, 1, 1), (0.93, 0.74, 0.55), 0.55 * np.clip((0.058 - ring) / 0.006, 0, 1) * (0.45 + 0.55 * np.clip(1 - (0.058 - ring) / 0.012, 0, 1)))
    return c / c.mean() * EVEN


RUN, ACROSS = 1.46, 0.48  # How much of the blanket lies along the picture, and after how much of its breadth it repeats.


def striped():
    """The striped blanket: its whole length, 1.46 m, up the picture from the foot, and 0.48 m of its breadth in 440, after which it begins again."""
    h, w = 1024, 440
    shape = (h, w)
    run = RUN * (1 - np.mgrid[0:h, 0:w][0] / h)
    wander = 0.0035 * (field(shape, 2300, 120, 0, 3) - 0.5)
    at = run + wander
    c = np.ones((h, w, 3)) * np.array((0.215, 0.056, 0.027))
    orange, weld, moss = np.array((0.50, 0.150, 0.016)), np.array((0.50, 0.335, 0.045)), np.array((0.115, 0.165, 0.045))
    bands = []
    for a in (0.045, 1.415):  # The same at both its ends, as one weaves it.
        e = 1 if a < 0.5 else -1
        bands += [(a, a + e * 0.040, orange), (a + e * 0.046, a + e * 0.088, weld), (a + e * 0.094, a + e * 0.100, moss), (a + e * 0.145, a + e * 0.178, orange), (a + e * 0.184, a + e * 0.189, weld)]
    bands += [(0.500, 0.545, moss), (0.551, 0.598, orange), (0.604, 0.650, moss), (0.570, 0.577, weld), (0.965, 1.000, moss), (1.006, 1.042, orange)]
    for a, b, tone in bands:
        a, b = min(a, b), max(a, b)
        c = mix(c, tone, np.clip(np.minimum(at - a, b - at) / 0.0016 + 0.5, 0, 1))
    # The thread was dyed in many small lots, and no two came out alike.
    r = np.random.default_rng(2301)
    lots = np.repeat(r.normal(1, 0.055, h // 7 + 1), 7)[:h] * np.repeat(r.normal(1, 0.035, h // 31 + 1), 31)[:h]
    c = c * lots[:, None, None]
    weft = 0.86 + 0.28 * field(shape, 2303, 1.25, 0, 9)
    twill = 0.93 + 0.14 * (((np.mgrid[0:h, 0:w][1] + np.mgrid[0:h, 0:w][0]) % 4) < 2)
    nap = 0.90 + 0.20 * layers(shape, 2305, (2.2, 7, 40))
    c = c * (weft * twill * nap)[..., None]
    # Where it has been handled and lain on the nap is off and the warp shows, and there are little balls of wool.
    thin = np.clip(layers(shape, 2310, (80, 24)) * 3 - 2.0, 0, 1) * 0.5
    c = mix(c, np.array((0.30, 0.20, 0.115)) * (0.8 + 0.4 * field(shape, 2312, 1.2, 90, 10))[..., None], thin * np.clip(field(shape, 2313, 1.6) * 3 - 1.2, 0, 1))
    c = c * (1 + 0.35 * np.clip(field(shape, 2315, 2.6) * 8 - 6.9, 0, 1))[..., None]
    # Stitches over the edge at both ends.
    for a in (0.0, 1.437):
        for k in range(28):
            x, lean = (k + 0.5 + r.uniform(-0.15, 0.15)) * w / 28, r.uniform(-2, 2)
            for d in np.linspace(0, 1, 26):
                i, j = int(h * (1 - (a + 0.017 * d) / RUN)) - 1, int(x + lean * d)
                if 0 <= i < h:
                    c[i, [j % w, (j + 1) % w]] = np.array((0.25, 0.115, 0.060)) * (0.8 + 0.3 * d)
    k = np.arange(512) % w
    grey = (c @ np.array((0.30, 0.59, 0.11)))[..., None] * np.array((1.16, 1.0, 0.78))
    c = mix(c, grey, 0.44 + 0.16 * (field(shape, 2330, 120) - 0.5)) * mix((1, 1, 1), (0.66, 0.57, 0.46), 0.8 * layers(shape, 2332, (110, 36)))
    return c[:, k]


def worn_paint():
    """A coat of paint on boards, gone along the grain and at the edges, with the brush still in it."""
    grain = 0.6 * field(P, 2130, 1.6, 90, 26) + 0.4 * field(P, 2131, 5, 90, 12)
    c = np.repeat((0.90 + 0.20 * field(P, 2132, 2.0, 86, 16) + 0.12 * field(P, 2133, 50))[..., None], 3, 2)
    off = np.clip((0.7 * grain + 0.5 * layers(P, 2135, (40, 10, 4)) - 0.70) * 7, 0, 1)
    return mix(c * (1 - 0.28 * np.clip(grain * 5 - 4.0, 0, 1))[..., None], np.array((0.60, 0.56, 0.52)) * (0.7 + 0.6 * grain)[..., None], off * 0.66)


def quarters():
    """Four small squares: what has no picture, twisted hemp, crust, and a leaf."""
    n = 80
    shape = (n, n)
    y, x = np.mgrid[0:n, 0:n] / n
    plain = np.ones((n, n, 3)) * (0.97 + 0.06 * field(shape, 2140, 6))[..., None]
    lay = (x * 3 + y * 3) % 1
    hemp = np.repeat(((0.25 + 0.75 * bump(lay)) * (0.75 + 0.5 * field(shape, 2144, 1.4, 45, 7)))[..., None], 3, 2) * (1.02, 0.97, 0.88)
    crust = mix((0.72, 0.62, 0.50), (1.15, 1.08, 0.95), layers(shape, 2150, (24, 8, 3))) * lit(layers(shape, 2155, (6, 2.5)), 1.3)[..., None]
    rib = np.exp(-((x - 0.5) / 0.035) ** 2)
    veins = np.exp(-((((y * 7 + np.abs(x - 0.5) * 4) % 1) - 0.5) / 0.13) ** 2)
    green = mix((0.85, 0.95, 0.80), (1.15, 1.1, 1.0), field(shape, 2160, 14)) * (1 + 0.5 * rib + 0.22 * veins)[..., None]
    them = [square(c, CELL // 2, n) for c in (plain, hemp, crust, green)]
    out = np.concatenate([np.concatenate(them[:2], 1), np.concatenate(them[2:], 1)], 0)
    out[:128, :128] = EVEN  # Where nothing asks for a picture it is even to its edge.
    return out


def board(shape, scale, base, seed):
    """Boards along the picture with a coat of colour, for something to be painted on."""
    grain = 0.6 * field(shape, seed, 1.6, 0, 20) + 0.4 * field(shape, seed + 1, 5, 0, 10)
    wood = mix((0.15, 0.085, 0.042), (0.33, 0.205, 0.110), grain) * (0.7 + 0.6 * field(shape, seed + 2, 30, 0, 4))[..., None]
    coat = np.asarray(base) * (0.82 + 0.36 * field(shape, seed + 3, 2.4, 2, 20) * (0.8 + 0.4 * field(shape, seed + 4, 50)))[..., None]
    return wood, coat, grain


def headboard():
    """The head of the bed: an ox lies on each side of a tub with a tree in it. 1.50 by 0.60 m in 640 by 256."""
    shape, scale = (256, 640), 640 / 1.5
    canvas = Canvas(shape, scale, 41)
    r = np.random.default_rng(3)
    wood, c, grain = board(shape, scale, (0.050, 0.120, 0.090), 2200)
    c = paint(c, canvas.mask(lambda pen: [pen.brush([(x, y), (1.5 - x, y)], 0.012) for x, y in ((0.03, 0.045), (0.03, 0.555))] + [pen.brush([(x, 0.045), (x, 0.555)], 0.012) for x in (0.035, 1.465)]), GOLD, 2210, 0.95)
    for side in (-1, 1):
        s = lambda *p: [(0.75 + side * a, b) for a, b in p]
        body = s(*line([(0.60, 0.13), (0.62, 0.24), (0.55, 0.31), (0.42, 0.32), (0.30, 0.345), (0.25, 0.30), (0.24, 0.17), (0.28, 0.115), (0.44, 0.105)], True, 6))
        head = s(*line([(0.32, 0.345), (0.27, 0.395), (0.20, 0.400), (0.145, 0.355), (0.150, 0.315), (0.20, 0.300), (0.25, 0.275), (0.30, 0.29)], True, 6))
        fold = [s(*line([(0.30, 0.16), (0.22, 0.155), (0.18, 0.125), (0.19, 0.10), (0.30, 0.105)], True, 5)), s(*line([(0.58, 0.19), (0.50, 0.20), (0.42, 0.155), (0.40, 0.105), (0.56, 0.10)], True, 5))]
        c = paint(c, canvas.mask(lambda pen: [pen.area(body), pen.area(head)]), np.array(OXEN) * (1.5, 1.6, 1.5), 2220 + side * 5, 1.0)
        c = paint(c, canvas.mask(lambda pen: [pen.area(f) for f in fold]), np.array(OXEN) * 1.0, 2230 + side * 4, 0.9)
        c = paint(c, canvas.mask(lambda pen: [pen.brush([*l, l[0]], 0.0055) for l in (body, head, *fold)] + [pen.dot(0.75 + side * 0.215, 0.358, 0.008), pen.brush(s(*line([(0.60, 0.25), (0.66, 0.22), (0.66, 0.14), (0.63, 0.10)])), (0.012, 0.008, 0.022))]), INK, 2240 + side * 3, 0.85)
        c = paint(c, canvas.mask(lambda pen: [pen.brush(s(*line(h)), (0.015, 0.011, 0.003)) for h in ([(0.27, 0.395), (0.285, 0.44), (0.255, 0.48)], [(0.235, 0.400), (0.215, 0.445), (0.18, 0.465)])] + [pen.area(s(*line([(0.145, 0.355), (0.175, 0.365), (0.185, 0.325), (0.155, 0.31)], True, 4)))]), (0.66, 0.57, 0.40), 2250 + side * 3, 0.95)
    c = paint(c, canvas.mask(lambda pen: [pen.area([(0.69, 0.10), (0.81, 0.10), (0.83, 0.21), (0.67, 0.21)])]), (0.30, 0.15, 0.05), 2260, 1.0, 90)
    c = paint(c, canvas.mask(lambda pen: [pen.brush([(0.675, y), (0.825, y)], 0.010) for y in (0.125, 0.19)] + [pen.brush(line([(0.75, 0.21), (0.755, 0.30), (0.75, 0.40)]), (0.018, 0.012))]), INK, 2264, 0.9)
    leaves = [leaf(0.75 + r.uniform(-0.02, 0.02), y, r.uniform(0.055, 0.085), a, 0.24) for y in np.linspace(0.27, 0.45, 9) for a in (r.uniform(-0.3, 0.9), pi - r.uniform(-0.3, 0.9))]
    c = foliage(canvas, c, [([*a], b) for a, b in leaves], 2270)
    c = paint(c, canvas.mask(lambda pen: [pen.brush(b, (0.006, 0.006, 0.002)) for _, b in leaves]), (0.30, 0.42, 0.12), 2290, 0.9)
    c = fruit(canvas, c, [(0.70, 0.335, 0.024), (0.80, 0.355, 0.025), (0.74, 0.42, 0.025), (0.805, 0.445, 0.022), (0.675, 0.43, 0.022), (0.75, 0.50, 0.023)], 2295)
    f = flakes(shape, 2310, 0.44 + 0.25 * np.exp(-((np.mgrid[0:256, 0:640][0] - 10) / 26.0) ** 2), (34, 10, 3.5)) + 0.8 * (grain - 0.5)
    c = wear_off(c, wood, f)
    return c * (1 - 0.45 * np.clip(field(shape, 2320, 1.2, 0, 30) * 4 - 3.4, 0, 1))[..., None] * mix((1, 1, 1), (0.66, 0.56, 0.45), layers(shape, 2330, (70, 20)))


def chest_front():
    """The front of the chest: two birds that look at an orange. 0.90 by 0.60 m in 384 by 256."""
    shape, scale = (256, 384), 384 / 0.9
    canvas = Canvas(shape, scale, 51)
    wood, c, grain = board(shape, scale, (0.34, 0.085, 0.030), 2400)
    c = paint(c, canvas.mask(lambda pen: pen.area(line([(0.07, 0.10), (0.45, 0.055), (0.83, 0.10), (0.85, 0.32), (0.83, 0.52), (0.45, 0.555), (0.07, 0.52), (0.05, 0.32)], True, 5))), (0.60, 0.44, 0.20), 2410, 0.95)
    c = paint(c, canvas.mask(lambda pen: pen.brush(line([(0.07, 0.10), (0.45, 0.055), (0.83, 0.10), (0.85, 0.32), (0.83, 0.52), (0.45, 0.555), (0.07, 0.52), (0.05, 0.32), (0.07, 0.10)], False, 5), 0.007)), INK, 2414, 0.85)
    for side in (-1, 1):
        s = lambda *p: [(0.45 + side * a, b) for a, b in p]
        bird = s(*line([(0.085, 0.395), (0.115, 0.435), (0.155, 0.425), (0.175, 0.37), (0.24, 0.30), (0.31, 0.225), (0.345, 0.17), (0.28, 0.19), (0.20, 0.20), (0.13, 0.245), (0.115, 0.32)], True, 6))
        wing = s(*line([(0.16, 0.335), (0.22, 0.30), (0.285, 0.225), (0.21, 0.225), (0.155, 0.27)], True, 6))
        c = paint(c, canvas.mask(lambda pen: pen.area(bird)), (0.075, 0.155, 0.17), 2420 + 9 * side, 1.0)
        c = paint(c, canvas.mask(lambda pen: pen.area(wing)), (0.18, 0.30, 0.28), 2424 + 9 * side, 0.95)
        c = paint(c, canvas.mask(lambda pen: [pen.brush([*l, l[0]], 0.005) for l in (bird, wing)] + [pen.dot(0.45 + side * 0.118, 0.405, 0.006), pen.area(s((0.088, 0.385), (0.050, 0.392), (0.088, 0.405)))] + [pen.brush(s((0.175, 0.215), (0.165, 0.135)), 0.006), pen.brush(s((0.205, 0.205), (0.20, 0.13)), 0.006)]), INK, 2428 + 9 * side, 0.9)
    r = np.random.default_rng(9)
    way = line([(0.12, 0.125), (0.30, 0.115), (0.45, 0.135), (0.60, 0.115), (0.78, 0.125)])
    c = paint(c, canvas.mask(lambda pen: [pen.brush(way, 0.008), pen.brush(line([(0.45, 0.13), (0.44, 0.22), (0.45, 0.30)]), 0.007)]), np.array(EARTH) * 0.9, 2440, 0.95)
    c = foliage(canvas, c, [leaf(*way[int(j)], r.uniform(0.05, 0.07), (1 if k % 2 else -1) * r.uniform(0.6, 1.2)) for k, j in enumerate(np.linspace(1, len(way) - 2, 14))] + [leaf(0.45, 0.45, 0.075, 0.5), leaf(0.45, 0.45, 0.075, pi - 0.5)], 2450)
    c = fruit(canvas, c, [(0.45, 0.385, 0.062)], 2460)
    y = np.mgrid[0:256, 0:384][0]
    f = flakes(shape, 2470, 0.46 + 0.28 * np.exp(-((256 - y) / 26.0) ** 2) + 0.2 * np.exp(-(y / 14.0) ** 2), (34, 10, 3.5)) + 0.8 * (grain - 0.5)
    c = wear_off(c, wood, f)
    return c * (1 - 0.45 * np.clip(field(shape, 2480, 1.2, 0, 30) * 4 - 3.4, 0, 1))[..., None] * mix((1, 1, 1), (0.66, 0.56, 0.45), layers(shape, 2490, (70, 20)))


def veil():
    """A cloth of 0.47 by 0.76 m, dipped in bark, with a face on it: long, with hair and a beard in two points, as everybody knows him. It was put on with a rag."""
    shape = (256, 256)
    y, x = np.mgrid[0:256, 0:256] / 256
    weave_ = np.tile(linen(), (2, 2, 1))[:256, :256]
    c = weave_ / weave_.mean((0, 1)) * np.array((0.50, 0.395, 0.255))
    c = c * mix((1, 1, 1), (0.66, 0.54, 0.38), 0.75 * layers(shape, 9001, (110, 36, 12)))
    px, py = x + 0.012 * (field(shape, 9005, 40) - 0.5), 1 - y + 0.012 * (field(shape, 9006, 40) - 0.5)
    spot_ = lambda a, b, w, h, k=2.0: np.exp(-(np.abs((px - a) / w) ** k + np.abs((py - b) / h) ** k))
    u, v = 0.50, 0.46  # The middle of the face. The picture is broader than the cloth, and he longer.
    face = 0.62 * spot_(u, v, 0.150, 0.150, 2.6)
    hair = spot_(u, v + 0.075, 0.225, 0.120, 2.8) + 0.9 * spot_(u - 0.185, v - 0.045, 0.060, 0.155, 2.4) + 0.9 * spot_(u + 0.185, v - 0.045, 0.060, 0.165, 2.4)
    hair = np.clip(hair, 0, 1) * (1 - 0.88 * spot_(u, v - 0.01, 0.128, 0.122, 4))
    beard = np.clip(spot_(u, v - 0.120, 0.085, 0.050) + 0.85 * spot_(u - 0.030, v - 0.170, 0.030, 0.045) + 0.85 * spot_(u + 0.030, v - 0.172, 0.030, 0.050), 0, 1)
    eyes = spot_(u - 0.062, v + 0.030, 0.034, 0.011) + spot_(u + 0.062, v + 0.030, 0.034, 0.011) + 0.6 * spot_(u - 0.064, v + 0.053, 0.046, 0.007) + 0.6 * spot_(u + 0.064, v + 0.053, 0.046, 0.007)
    nose = 0.8 * spot_(u, v - 0.006, 0.010, 0.046, 3) + 0.7 * spot_(u, v - 0.050, 0.028, 0.007) + 0.9 * spot_(u, v - 0.083, 0.045, 0.008)
    much = np.clip(0.42 * face + 0.95 * hair + 0.85 * beard + 0.95 * eyes + 0.75 * nose, 0, 1.15) * (0.55 + 0.75 * layers(shape, 9010, (26, 8, 3)))
    c = c * mix((1, 1, 1), (0.42, 0.22, 0.12), np.clip(much * 0.82, 0, 1))
    line_ = np.exp(-(((field(shape, 9020, 90) - 0.55) / 0.022) ** 2))  # Where the bark stopped.
    hem = np.clip(1 - np.minimum(np.minimum(x, 1 - x), np.minimum(y, 1 - y)) / 0.018, 0, 1)
    return c * (1 - 0.16 * line_)[..., None] * (1 - 0.35 * hem)[..., None]


def gilding():
    """Gold leaf on red bole on limewood, 0.42 m high: rubbed through on all that stands out, with the lines where one leaf lay over the next, and dirt in it."""
    shape = (256, 96)
    f = lambda seed, size, *more: field((256, 256), seed, size, *more)[:, :96]
    y, x = np.mgrid[0:256, 0:96]
    gold = mix((0.255, 0.146, 0.042), (0.350, 0.208, 0.064), 0.60 * f(9101, 34) + 0.40 * f(9102, 9))
    seam = np.maximum(np.exp(-(((y + 5 * f(9103, 60)) % 47) / 0.9) ** 2), np.exp(-(((x + 4 * f(9104, 60)) % 41) / 0.9) ** 2))
    gold = gold * (1 - 0.30 * seam)[..., None]
    bole = mix((0.190, 0.055, 0.028), (0.270, 0.095, 0.050), f(9120, 12))
    wood_ = mix((0.26, 0.170, 0.092), (0.36, 0.250, 0.145), f(9122, 12))
    # It is rubbed through along its foot, about the wrist and on the knuckles, and there alone.
    up = np.exp(-(((y / 256 - 0.20) / 0.06) ** 2)) + 0.7 * np.exp(-(((y / 256 - 0.55) / 0.035) ** 2)) + 1.1 * np.exp(-(((y / 256 - 0.985) / 0.022) ** 2))
    rubbed = 0.6 * f(9110, 20) + 0.4 * f(9111, 7) + 0.34 * np.clip(up, 0, 1)
    c = mix(gold, bole, np.clip((rubbed - 0.82) * 7, 0, 0.9))
    c = mix(c, wood_, np.clip((rubbed - 1.02) * 7, 0, 0.9))
    nick = np.clip((f(9140, 2.4) - 0.90) * 20, 0, 1) * np.clip(f(9141, 30) * 2 - 0.9, 0, 1)
    c = mix(c, bole, 0.35 * nick)
    return np.clip(c * mix((1, 1, 1), (0.60, 0.50, 0.40), np.clip(f(9135, 26) * 1.5 - 0.55, 0, 1)), 0, 1)


def aged(c, seed, pale=0.30):
    """What was painted for a wedding sixty years ago: the sun has taken some of it, and hands and smoke the rest."""
    shape = c.shape[:2]
    grey = (c @ np.array((0.30, 0.59, 0.11)))[..., None] * np.array((1.12, 1.0, 0.82))
    c = mix(c, mix(grey, (0.30, 0.25, 0.17), 0.35), pale * (0.55 + 0.9 * layers(shape, seed, (90, 30))))
    thin = np.clip((layers(shape, seed + 5, (30, 9, 3)) - 0.56) * 5, 0, 1) * np.clip(field(shape, seed + 9, 1.7, 0, 12) * 2 - 0.5, 0, 1)
    return mix(c, (0.245, 0.165, 0.098), 0.75 * thin) * mix((1, 1, 1), (0.58, 0.48, 0.37), 0.8 * layers(shape, seed + 12, (60, 18, 5)))


def props():
    them = [square(make()) if make is not veil else np.concatenate([np.asarray(Image.fromarray(np.uint8(np.clip(veil() * 255, 0, 255))).resize((160, 256), Image.BOX), float) / 255, gilding()], 1) for make in (linen, wool, veil, straw, rush, leather, earthenware, iron, wicker, creased, worn_paint)]
    them.insert(0, quarters())
    rows = [np.concatenate(them[k:k + 4], 1) for k in (0, 4, 8)]
    left = np.concatenate([*rows, np.concatenate([aged(headboard(), 9200), aged(chest_front(), 9230)], 1)], 0)
    return np.concatenate([left, np.concatenate([sheet(), square(sacking(), 512)], 0), striped()], 1)


def ktx2(c):
    """As `paint.ktx2`, for a picture of any size."""
    import zstandard
    from struct import pack

    high, wide = c.shape[:2]
    level = np.dstack([np.clip(c, 0, 1), np.ones((high, wide))])
    blobs = []
    while True:
        out = level.copy()
        out[..., :3] = screen(out[..., :3])
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        h, w = level.shape[:2]
        if h == w == 1:
            break
        if h > 1:
            level = (level[::2] + level[1::2]) / 2
        if w > 1:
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


def screen(c):
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - 0.055)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only", help="orwalls, orprops, or any of the functions here, to look at")
    a = p.parse_args()
    for name, make in dict(orwalls=walls, orprops=props).items() if a.only in (None, "orwalls", "orprops") else {a.only: globals()[a.only]}.items():
        if a.only not in (None, name):
            continue
        c = np.clip(make(), 0, 1)
        if a.png:
            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(np.clip(screen(c), 0, 1) * 255 + 0.5)).save(a.png / f"{name}.png")
        else:
            data = ktx2(c)
            (OUT / f"ox_{name}.ktx2").write_bytes(data)
            print(f"ox_{name}.ktx2, {len(data) / 1e6:.1f} MB", end=" ")
        print(name, "gives back", c.mean((0, 1)).round(3))

