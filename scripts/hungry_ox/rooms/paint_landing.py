"""Paint what the corridor on the loft of the Hungry Ox is made of.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_landing.py [--only NAME] [--png DIRECTORY]

writes to assets/textures:

* ox_daub.ktx2, 2048 by 2048 for 2 m of wall, which repeats: lime over clay, smoothed by hand.
* ox_river.ktx2, 4096 by 2048 for 4 m, which repeats: the same wall with the river on it. Its two halves are alike but for what swims and
  sails and grows there, so that a wall can go from the one to the other wherever nothing is painted. In the second half there are four
  places of half a metre each, from the left: a boat with a red sail, one with a yellow, one with a blue, and rushes with a heron.
* ox_trim.ktx2, 2048 by 1024 for 2 m by 1 m, which does not repeat: four painted boards, the signs by the doors and the saint (`TRIM`).
* ox_rush.ktx2, 1024 by 1024 for six plaited strips of 75 mm.
* ox_board.ktx2, 2048 by 2048 for 1.25 m of hewn oak, which repeats, with the grain from top to bottom.
* ox_weave.ktx2, 1024 by 1024 for 0.40 m: homespun, of which everything that hangs there is made.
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


def relief(high, much=1.0):
    """The shade on a wall that is so many millimetres high at each place, in a light that comes along it from the upper left."""
    mm = 2000 / N
    dx, dy = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) / (2 * mm), (np.roll(high, -1, 0) - np.roll(high, 1, 0)) / (2 * mm)
    return np.clip(1 + much * (dx + dy), 0.45, 1.5)


def trowel():
    """What the trowel left, in millimetres: long flat strokes in no order, each with a low ridge where its edge went."""
    r = np.random.default_rng(4)
    high = np.zeros((N, N))
    for _ in range(64):
        cx, cy, long, wide, turn, bend = r.uniform(), r.uniform(), r.uniform(0.13, 0.30), r.uniform(0.035, 0.065), r.uniform(-0.55, 0.55) + np.pi * r.integers(2), r.uniform(-0.9, 0.9)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        b = b - bend * a * a
        ends = np.clip((1 - np.abs(a) / long) * 3, 0, 1)
        inside = ends * np.clip((1 - np.abs(b) / wide) * 4, 0, 1)
        high = high * (1 - 0.75 * inside) + (r.uniform(-0.45, 0.45) + 0.5 * b / wide * r.uniform(-1, 1)) * 0.75 * inside + 0.16 * ends * np.exp(-(((np.abs(b) - wide * 0.94) / 0.0016) ** 2)) * np.clip(a / long + 0.6, 0, 1)
    return high


def whitewash():
    """How light the lime is where the brush went, as a share: coat over coat, each stroke a hand broad and as long as an arm, this way and
    that. One sees where a stroke ended on one that had dried, and the bristles in it."""
    r = np.random.default_rng(14)
    out = np.zeros((N, N))
    hair = r.normal(size=4096)
    hair = np.convolve(hair, np.ones(3) / 3, "same") + 0.8 * np.convolve(hair, np.ones(11) / 11, "same")
    sway = (field(81, 9) - 0.5) * 0.012 + (field(82, 60) - 0.5) * 0.0022
    thin = layers(83, (30, 90, 260))
    for _ in range(170):
        cx, cy, long, wide = r.uniform(), r.uniform(), r.uniform(0.10, 0.20), r.uniform(0.022, 0.036)
        turn = r.normal(0.25, 0.30) if r.uniform() < 0.55 else np.pi / 2 + r.normal(-0.15, 0.30)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        near = np.hypot(dx, dy) < long + 0.04
        dx, dy = dx[near], dy[near]
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        b = b + sway[near] - r.uniform(-0.5, 0.5) * a * a
        lines = hair[(np.round(b * 2600).astype(int) + int(r.integers(4096))) % 4096]
        inside = np.clip((wide - np.abs(b)) * 900, 0, 1) * np.clip((long - np.abs(a) + 0.012 * lines) * 160, 0, 1)
        dry = np.clip(1.25 - 0.9 * (a / long * 0.5 + 0.5) - 0.5 * thin[near] + 0.10 * lines, 0.15, 1)
        ridge = np.exp(-(((wide - np.abs(b)) * 900 - 1.2) ** 2)) * 0.9
        much = inside * dry
        out[near] = out[near] * (1 - 0.72 * much) + (r.uniform(-1, 1) + 0.28 * lines + ridge) * 0.72 * much
    return out


def daub():
    """Old lime, as smooth as a hand can make it. What is dark in it is only dust in the hollows, sand, hair and chopped straw, and no spot
    is so large that one knows it again a step further on. Its cracks are not here: those go from a post or a door, and the room has them."""
    wave = 1.5 * (field(41, 3.2) - 0.5) + 1.5 * (field(42, 8) - 0.5)
    # It was smoothed here and left as it was there.
    coarse = np.clip(layers(45, (4, 11)) * 3.4 - 1.2, 0.12, 1)
    sand = (0.20 * (field(43, 260) - 0.5) + 0.26 * (field(44, 640) - 0.5)) * coarse
    high = wave + 0.30 * trowel()
    c = mix((0.826, 0.800, 0.745), (0.886, 0.868, 0.825), layers(51, (5, 14, 40)))
    c = mix(c, (0.800, 0.748, 0.655), 0.10 * np.clip(field(61, 4, stretch=(1, 0.7)) * 2.2 - 1.0, 0, 1))
    # Dust lies in what is low, and the high places are rubbed.
    c = c * (1 + 0.030 * np.clip(wave / 3, -1, 1) + 0.008 * np.clip(trowel() * 2, -1, 1))[..., None]
    c = c * (1 + 0.034 * whitewash())[..., None]
    c = c * relief(high, 0.80)[..., None] * relief(sand, 0.30)[..., None]
    c = c * (0.965 + 0.07 * field(52, 820))[..., None]
    # Small holes, where a grain of sand came out or a bubble burst.
    some = np.clip(field(72, 7) * 5 - 3.2, 0, 1)
    hole = np.maximum(np.clip(field(71, 190, 1.3) * 20 - 19.6, 0, 1), 0.7 * np.clip(field(73, 420, 1.3) * 16 - 15.5, 0, 1)) * some
    c = mix(c, (0.50, 0.44, 0.35), 0.42 * hole)
    r = np.random.default_rng(8)
    for _ in range(90):
        cx, cy, long, turn = r.uniform(), r.uniform(), r.uniform(0.0008, 0.0032), r.uniform(0, np.pi)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        c = mix(c, (0.62, 0.52, 0.36), r.uniform(0.25, 0.6) * np.clip((long - np.abs(a)) * 1200, 0, 1) * np.clip(1.3 - np.abs(b) * N, 0, 1))
    return c


# ------------------------------------------------------------------------------------------------- the river
RAIL = 0.96
# The water in three tones, from the dark to the light.
RIVER = (0.118, 0.215, 0.180), (0.195, 0.325, 0.265), (0.320, 0.455, 0.365)
FOAM, INK = (0.60, 0.60, 0.50), (0.050, 0.034, 0.025)
RED, YELLOW, BLUE, WHITE, HULL, GREEN = (0.34, 0.045, 0.028), (0.52, 0.27, 0.060), (0.055, 0.115, 0.250), (0.74, 0.70, 0.60), (0.135, 0.065, 0.030), (0.062, 0.120, 0.050)


class Brush:
    """Paint on 2 m of wall, in metres from the left and from the floor. Every stroke is a mask: its edge wavers as the hand did, the
    bristles leave lines in it, and where the brush was dry or the wall rough there is less. Only the piece of the wall about a stroke
    is worked on. `even` is how light the wall is on the whole."""

    def __init__(self, wall, even=0.62):
        from PIL import Image, ImageDraw

        self.image, self.draw, self.c, self.even = Image, ImageDraw, wall, even
        self.bend = [(field(300 + k, 26) - 0.5) * 0.0060 + (field(310 + k, 90) - 0.5) * 0.0016 for k in range(2)]
        self.rough = layers(320, (60, 190, 520))
        self.long = field(331, 11)
        r = np.random.default_rng(333)
        hair = r.normal(size=8192)
        hair = np.convolve(hair, [0.25, 0.5, 0.25], "same") + 1.3 * np.convolve(hair, np.ones(7) / 7, "same")
        self.hair = 1 / (1 + np.exp(-1.7 * (hair - hair.mean()) / hair.std()))
        self.all = (slice(0, N), slice(0, N))

    def near(self, x, y, more=0.03):
        """The piece of the wall about these places."""
        a, b = (int(np.clip(v / 2 * N, 0, N)) for v in (min(x) - more, max(x) + more))
        c, d = (int(np.clip((1 - v / 2) * N, 0, N)) for v in (max(y) + more, min(y) - more))
        return slice(c, max(d, c + 4)), slice(a, max(b, a + 4))

    def mask(self, draw, at, soft=0.8):
        """What `draw(pen, place)` has drawn on a sheet twice as fine, bent like the hand."""
        from PIL import ImageFilter

        high, wide = at[0].stop - at[0].start, at[1].stop - at[1].start
        sheet = self.image.new("L", (2 * wide, 2 * high), 0)
        place = lambda x, y: (x * N - 2 * at[1].start, (2 - y) * N - 2 * at[0].start)
        draw(self.draw.Draw(sheet), place)
        a = np.asarray(sheet.filter(ImageFilter.GaussianBlur(soft * N / 1024)), float) / 255
        x = np.clip(np.round((X[at] + self.bend[0][at] / 2) * 2 * N).astype(int) - 2 * at[1].start, 0, 2 * wide - 1)
        y = np.clip(np.round((Y[at] + self.bend[1][at] / 2) * 2 * N).astype(int) - 2 * at[0].start, 0, 2 * high - 1)
        return a[y, x]

    def lay(self, mask, colour, cover=0.86, dry=0.5, turn=0.0, seed=0, bristle=0.28, at=None):
        """`turn` is the way the brush went, in radians from level. `dry` is how much of the wall comes through in lines, and `bristle`
        how much the lines of the brush are seen in the paint."""
        at = at or self.all
        x, y, rough = X[at], Y[at], self.rough[at]
        across = -x * np.sin(turn) + y * np.cos(turn) + 0.004 * self.long[at]
        lines = self.hair[(np.round(across * 1150 + 997 * seed).astype(int)) % 8192]
        much = cover * (1 - dry * np.clip(1.6 * (rough * 0.50 + lines * 0.50) - 0.55, 0, 1))
        edge = np.clip(mask * 1.9 - 0.9 * rough * (1 - mask) - 0.25, 0, 1)
        # Paint is thin: the light and the dark of the wall are still there, and thicker at the end of a stroke.
        c = self.c[at]
        relief = c.mean(2, keepdims=True) ** 2.2 / self.even
        tone = np.asarray(colour) * (1 - bristle / 2 + bristle * lines[..., None]) * (0.45 + 0.55 * relief)
        t = (much * edge)[..., None]
        self.c[at] = ((c**2.2) * (1 - t) + tone * t) ** (1 / 2.2)

    def area(self, points, colour, **more):
        at = self.near(*zip(*points))
        self.lay(self.mask(lambda pen, place: pen.polygon([place(*p) for p in points], fill=255), at), colour, at=at, **more)

    def line(self, points, wide, colour, ends=(0.35, 0.25), **more):
        """A stroke that is set down and lifted."""
        p = np.array(points, float)
        fine = np.linspace(0, len(p) - 1, 120)
        p = np.stack([smoothed(p[:, k], fine) for k in (0, 1)], 1)
        t = np.linspace(0, 1, 120)
        half = wide / 2 * np.minimum(1, np.minimum(ends[0] + t * 5, ends[1] + (1 - t) * 4)) * (1 + 0.18 * np.sin(13 * t + wide * 900))

        def pen(d, place):
            for (x, y), h in zip(p, half):
                a, b = place(x, y)
                s = h * N
                d.ellipse((a - s, b - s, a + s, b + s), fill=255)

        at = self.near(p[:, 0], p[:, 1], 0.03 + wide)
        self.lay(self.mask(pen, at, 0.5), colour, at=at, **{"cover": 0.92, "dry": 0.35, **more})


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
    body = np.clip((crest - up) * 400, 0, 1)
    # First a thin coat all over, which the lime shines through.
    b.lay(body, mix(RIVER[1], RIVER[0], 0.35 + 0.5 * layers(350, (3, 8), stretch=(1.6, 0.4))), cover=0.80, dry=0.62, turn=0.02, bristle=0.30)
    # Then the water itself, stroke beside stroke with a flat brush, always the same way as the river goes.
    strokes = []
    y = 0.02
    while y < RAIL - 0.02:
        x = r.uniform(-0.5, 0.0)
        while x < 2.0:
            strokes.append((x, y + r.uniform(-0.014, 0.014), r.uniform(0.30, 0.80), r.uniform(0.030, 0.060)))
            x += strokes[-1][2] * r.uniform(0.75, 1.0)
        y += r.uniform(0.026, 0.040)
    for j in r.permutation(len(strokes)):
        x, y, long, wide = strokes[j]
        deep = np.clip((RAIL - y) / 0.9, 0, 1)
        tone = RIVER[int(np.clip(np.floor(r.normal(1.55 - 1.5 * deep, 0.75)), 0, 2))]
        tone = np.asarray(tone) * r.uniform(0.85, 1.18)
        w, lift, k = r.uniform(0, 6), r.uniform(0.003, 0.009), r.uniform(0.28, 0.55)
        line = lambda s: [(x + s + long * e, min(y + lift * np.sin(2 * np.pi * long * e / k + w), RAIL - 0.010)) for e in np.linspace(0, 1, 9)]
        for s in (0, 2):
            if x + s < 2.0 and x + s + long > 0 and (s == 0 or x < 0):
                b.line(line(s), wide, tone, ends=(0.75, 0.30), cover=0.93, dry=r.uniform(0.35, 0.80), seed=int(j), bristle=0.34, turn=0.02)
        if x + long > 2.0:
            b.line(line(-2), wide, tone, ends=(0.75, 0.30), cover=0.93, dry=0.55, seed=int(j), bristle=0.34, turn=0.02)
    for j in range(11):
        t = np.linspace(0.04, 0.96, 7)
        b.line([(ends[j] + (ends[j + 1] - ends[j]) * e, RAIL - 0.007 + high[j] * np.sin(np.pi * e) ** 0.9) for e in t], r.uniform(0.007, 0.012), FOAM, dry=0.75, cover=0.9, seed=j % 4)
    for y, count, tone in ((0.87, 5, FOAM), (0.77, 4, (0.34, 0.44, 0.36)), (0.64, 3, (0.20, 0.33, 0.27)), (0.48, 2, (0.14, 0.27, 0.22)), (0.33, 1, (0.11, 0.23, 0.19))):
        for j in range(count):
            a, l, d = (j + r.uniform(0.15, 0.55)) * 2 / count, r.uniform(0.20, 0.40), r.uniform(-0.02, 0.02)
            if a + l < 1.98:
                b.line([(a + l * e, y + d + 0.013 * np.sin(2 * np.pi * e * l / 0.20)) for e in np.linspace(0, 1, 9)], r.uniform(0.006, 0.010), tone, dry=0.95, cover=0.80, seed=j, ends=(0.2, 0.1))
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
    """Forty years of sleeves, baskets and brooms. It goes first where hips come by, and by the floor, and it goes in flakes: their edges
    are sharp, and where one went the next follows. Elsewhere it is only rubbed thin."""
    up = 2 - 2 * Y
    large = layers(400, (4, 11), stretch=(0.7, 1.2))
    small = layers(410, (34, 90, 260, 600))
    hip = np.exp(-(((up - 0.78) / 0.13) ** 2))
    foot = np.clip(1 - up / 0.34, 0, 1)
    much = 1.75 * (large - 0.5) + 0.95 * (small - 0.5) + 0.12 * hip + 0.92 * foot
    gone = np.clip((much - 0.76) * 22, 0, 1)
    # Rubbed the way that shoulders and skirts go: along the wall.
    rub = np.clip((much - 0.16) * 1.5, 0, 1) * np.clip(field(420, 30, stretch=(3.5, 0.7)) * 2.4 - 0.75, 0, 1) * 0.62
    # Only where there was paint.
    there = np.clip(np.abs(c - wall).mean(2, keepdims=True) * 9, 0, 1)
    under = wall * (1 - np.array((0.06, 0.085, 0.14)) * there)
    step = N // 1024
    edge = np.clip(gone - np.roll(gone, (2 * step, step), (0, 1)), 0, 1)[..., None]
    c = mix_(c, under, np.maximum(gone, rub * (0.45 + small)))
    return c * (1 - 0.38 * edge * there)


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


# ------------------------------------------------------------------------------------------------- paint on wood
# Four boards of 2 m by 150 mm from the top, and under them the signs, in metres from the left and from the foot of the picture.
STRIPS = dict(orange=(0.245, 0.108, 0.052), lilac=(0.152, 0.128, 0.158), white=(0.600, 0.545, 0.430), sea=(0.078, 0.152, 0.132))
SIGNS = dict(orange=(0.01, 0.01, 0.39, 0.39), lilac=(0.41, 0.01, 0.79, 0.39), white=(0.81, 0.01, 1.19, 0.39), saint=(1.21, 0.01, 1.50, 0.39))


def coat(c, colour, much, seed, lines, rough):
    """Milk paint over wood: it covers, shows the way of the brush and the grain a little, and comes off in flakes where `much` is high."""
    grain = c.mean(2, keepdims=True) ** 2.2
    grain = grain / grain.mean()
    tone = np.asarray(colour) * (0.90 + 0.20 * lines[..., None]) * (0.72 + 0.28 * np.clip(grain, 0, 1.6)) * (0.88 + 0.24 * layers(600 + seed, (5, 17), stretch=(2, 0.5))[..., None])
    gone = np.clip((much + 1.25 * (rough - 0.5) - 0.50) * 30, 0, 1)
    thin = np.clip((much + 0.5 * (lines - 0.5) - 0.12) * 1.2, 0, 1) * 0.42
    lip = np.clip(gone - np.roll(gone, (3, 1), (0, 1)), 0, 1)[..., None]
    shine = np.clip(np.roll(gone, (-3, -1), (0, 1)) - gone, 0, 1)[..., None]
    # Bare wood where hands come is brown and smooth.
    bare = c**2.2 * np.array((0.95, 0.90, 0.82)) * 0.95
    t = np.maximum(gone, thin)[..., None]
    out = tone * (1 - t) + bare * t
    return np.clip(out * (1 - 0.20 * lip) * (1 + 0.12 * shine), 0, 1) ** (1 / 2.2)


def trim():
    import paint_oak

    paint_oak.sized(N)
    sized(N)
    wood = np.swapaxes(paint_oak.oak(), 0, 1)
    c = wood.copy()
    x, up = 2 * X, 2 - 2 * Y
    hair = Brush(wood).hair
    for k, (name, colour) in enumerate(STRIPS.items()):
        at = slice(int(0.15 * k / 2 * N), int(0.15 * (k + 1) / 2 * N))
        v = np.abs((np.arange(N)[:, None] - at.start) / (at.stop - at.start) - 0.5) * 2
        edge = np.clip((v - 0.80) / 0.20, 0, 1)
        hands = np.exp(-(((x - 1.05) / 0.24) ** 2))
        feet = np.clip(1 - x / 0.30, 0, 1)
        baskets = np.exp(-(((x - 0.62) / 0.30) ** 2))
        bare = 0.0 if name in ("white", "sea") else 1.0
        much = (0.30 + 0.10 * bare) * edge + (0.42 + 0.16 * bare) * edge * hands + (0.10 + 0.14 * bare) * hands + 0.62 * feet + 0.16 * edge * baskets - 0.13 + 0.05 * bare
        lines = hair[(np.round((Y + 0.0025 * field(620, 6)) * 2300).astype(int) + 1999 * k) % 8192]
        rough = layers(630 + k, (26, 70, 190, 500), stretch=(3.2, 0.9))
        new = coat(c, colour, much, k, lines, rough)
        # Grease from the hands, soot above, mud below, and what the toes did.
        grease = np.clip(hands * 1.1 - 0.5 * rough, 0, 1)[..., None]
        new = new * (1 - np.array((0.30, 0.37, 0.44)) * grease) * (1 - np.array((0.34, 0.39, 0.45)) * (np.clip(1 - x / 0.24, 0, 1) * (0.5 + rough))[..., None])
        r = np.random.default_rng(640 + k)
        for _ in range(16):
            cx, cy, long, turn = r.uniform(0.03, 0.42), r.uniform(at.start, at.stop) / N * 2, r.uniform(0.010, 0.045), r.uniform(-0.9, 0.9)
            dx, dy = x - cx, 2 * Y - cy
            a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn) + 9 * dx * dx
            new = mix(new, (0.20, 0.15, 0.11), r.uniform(0.12, 0.42) * np.clip((long - np.abs(a)) * 60, 0, 1) * np.clip(1.4 - np.abs(b) * N / 2, 0, 1))
        c[at] = new[at]
    b = Brush(c, 0.50)
    for name, (x0, y0, x1, y1) in SIGNS.items():
        at = b.near((x0, x1), (y0 + 1, y1 + 1), 0.0)
        edge = np.maximum(np.abs((x[at] - (x0 + x1) / 2) / (x1 - x0)), np.abs((up[at] - 1 - (y0 + y1) / 2) / (y1 - y0))) * 2
        rough = layers(650, (22, 64, 200, 520), stretch=(2.6, 0.9))[at]
        ground = dict(saint=(0.050, 0.075, 0.135)).get(name, (0.600, 0.545, 0.430))
        lines = hair[np.round((2 * Y[at] + 0.002 * b.long[at]) * 1150).astype(int) % 8192]
        b.c[at] = coat_(b.c[at], ground, 0.34 * np.clip((edge - 0.84) / 0.16, 0, 1) + 0.04, lines, rough)
        sign(b, name, lambda u, v, x0=x0, y0=y0, x1=x1, y1=y1: (x0 + (x1 - x0) * u, 1 + y0 + (x1 - x0) * v))
        # It has hung there as long as the river, by the same smoke.
        old = np.clip(2.1 * (rough - 0.5) + 0.35 * (edge > 0.97) - 0.34, 0, 1)[..., None]
        b.c[at] = b.c[at] * (1 - old * 0.55) + wood[at] * old * 0.55 * 0.85
        b.c[at] = b.c[at] * (1 - np.array((0.10, 0.14, 0.20)) * (0.4 + 0.9 * (1 - lines) * rough)[..., None])
    return np.clip(b.c[: N // 2], 0, 1)


def coat_(c, colour, much, lines, rough):
    """As `coat`, for a piece of the picture."""
    grain = c.mean(2, keepdims=True) ** 2.2
    tone = np.asarray(colour) * (0.92 + 0.16 * lines[..., None]) * (0.78 + 0.22 * np.clip(grain / grain.mean(), 0, 1.6))
    gone = np.clip((much + 1.25 * (rough - 0.5) - 0.50) * 30, 0, 1)[..., None]
    return np.clip(tone * (1 - gone) + c**2.2 * 0.8 * gone, 0, 1) ** (1 / 2.2)


def sign(b, name, s):
    """What is behind the door, for whoever cannot read, by the one who painted the river. `s(u, v)` is a place on the board, 0 to 1."""
    r = np.random.default_rng(len(name) * 7)
    wide = s(1, 0)[0] - s(0, 0)[0]
    e = np.linspace(0, 1, 9)
    line = lambda points, w, tone, **more: b.line([s(*p) for p in points], w * wide, tone, **more)
    area = lambda points, tone, **more: b.area([s(*p) for p in points], tone, **{"cover": 0.95, "dry": 0.3, **more})
    ball = lambda x, y, a, c, n=17, turn=0.0: [(x + a * np.cos(q) * np.cos(turn) - c * np.sin(q) * np.sin(turn), y + a * np.cos(q) * np.sin(turn) + c * np.sin(q) * np.cos(turn)) for q in np.linspace(0, 2 * np.pi, n)[:-1]]
    brown, light = (0.120, 0.062, 0.030), (0.24, 0.135, 0.062)

    def leaf(x, y, long, turn, tone):
        side = lambda t, k: (x + long * (t * np.cos(turn) - k * 0.24 * np.sin(np.pi * t**0.8) * np.sin(turn)), y + long * (t * np.sin(turn) + k * 0.24 * np.sin(np.pi * t**0.8) * np.cos(turn)))
        area([side(t, 1) for t in e] + [side(t, -1) for t in e[::-1]], tone, turn=turn)
        area([side(t, 1) for t in e] + [side(t, 0) for t in e[::-1]], np.asarray(tone) * 1.7, turn=turn, dry=0.6, cover=0.7)
        line([side(0.0, 0), side(0.5, 0.06), side(0.95, 0)], 0.007, np.asarray(tone) * 0.4)

    def bed(x0, x1, y, high, cover, heads=1):
        """From the side: the legs, the blanket as high as who lies under it, and the head on its pillow."""
        for x, h in ((x0, high * 1.5), (x1, high * 1.05)):
            line([(x, y - high * 0.55), (x + 0.004, y + h * 0.4), (x, y + h)], 0.030, brown, ends=(1, 0.8))
            line([(x + 0.004, y - high * 0.4), (x + 0.006, y + h * 0.9)], 0.008, light, dry=0.7)
        area([(x0, y), (x1, y), (x1, y + high * 0.24), (x0, y + high * 0.24)], brown, dry=0.4)
        a, c = x0 + 0.20 * (x1 - x0), x1 - 0.015
        top = [(a + (c - a) * t, y + high * (0.60 + 0.42 * np.sin(np.pi * t) ** 0.6 - 0.16 * t)) for t in e]
        area([(a, y + 0.18 * high)] + top + [(c, y + 0.18 * high)], cover)
        for j in range(4):
            t = 0.16 + 0.21 * j
            line([(a + (c - a) * t, y + 0.22 * high), (a + (c - a) * (t + 0.03), y + high * 0.58), (a + (c - a) * (t - 0.01), y + high * 0.88)], 0.018, np.asarray(cover) * (1.9 if j % 2 else 0.5), dry=0.6, ends=(0.4, 0.2))
        line(top, 0.010, np.asarray(cover) * 0.35, dry=0.3)
        line([(a - 0.02, y + high * 0.64), (a + 0.03, y + high * 0.60)], 0.055, (0.66, 0.62, 0.52), ends=(0.9, 0.9), dry=0.1)
        face = (x0 + 0.115 * (x1 - x0), y + high * 0.60)
        area(ball(face[0], face[1] - high * 0.06, 0.10 * (x1 - x0), high * 0.20), (0.60, 0.56, 0.46))
        area(ball(face[0] + 0.012, face[1] + high * 0.05, high * 0.20, high * 0.17), (0.50, 0.31, 0.19), dry=0.1)
        line([(face[0] - high * 0.18, face[1] + high * 0.02), (face[0] - high * 0.10, face[1] + high * 0.22), (face[0] + high * 0.10, face[1] + high * 0.23)], high * 0.16, brown, ends=(0.6, 0.5), dry=0.3)
        line([(face[0] + high * 0.09, face[1] + high * 0.07), (face[0] + high * 0.14, face[1] + high * 0.06)], 0.006, INK, ends=(1, 1))

    edge = dict(orange=(0.42, 0.125, 0.022), lilac=(0.17, 0.095, 0.27), white=(0.10, 0.17, 0.16), saint=(0.50, 0.30, 0.06))[name]
    tall = 1.0 if name != "saint" else 0.38 / 0.29
    for a, c in (((0.045, 0.05), (0.955, 0.045)), ((0.95, 0.04), (0.955, tall - 0.045)), ((0.96, tall - 0.05), (0.04, tall - 0.045)), ((0.05, tall - 0.04), (0.045, 0.045))):
        line([a, ((a[0] + c[0]) / 2 + 0.006, (a[1] + c[1]) / 2 + 0.004), c], 0.040, edge, ends=(0.9, 0.8), dry=0.45)
    if name == "orange":
        bed(0.17, 0.83, 0.17, 0.20, (0.30, 0.060, 0.030))
        area(ball(0.50, 0.68, 0.185, 0.175), (0.46, 0.130, 0.014), turn=0.8)
        area(ball(0.535, 0.645, 0.140, 0.125, turn=0.5), (0.58, 0.200, 0.022), turn=0.7, dry=0.6, cover=0.8)
        line([(0.585, 0.745), (0.615, 0.70), (0.615, 0.655)], 0.030, (0.72, 0.42, 0.12), dry=0.6, ends=(0.5, 0.3))
        line([(0.345, 0.66), (0.37, 0.57), (0.45, 0.515), (0.55, 0.51)], 0.026, (0.26, 0.060, 0.012), dry=0.6)
        line([(0.50, 0.845), (0.505, 0.875), (0.53, 0.91)], 0.020, brown)
        leaf(0.505, 0.865, 0.27, 0.10, (0.040, 0.110, 0.036))
        leaf(0.495, 0.865, 0.22, 2.75, (0.032, 0.088, 0.034))
    elif name == "lilac":
        bed(0.17, 0.83, 0.15, 0.18, (0.13, 0.070, 0.20))
        line([(0.50, 0.37), (0.515, 0.55), (0.49, 0.72)], 0.020, (0.060, 0.090, 0.035))
        leaf(0.505, 0.43, 0.26, 0.45, (0.036, 0.105, 0.040))
        leaf(0.505, 0.42, 0.25, 2.70, (0.030, 0.085, 0.036))
        for j in range(190):
            t = r.uniform() ** 1.25
            a, q = 0.135 * (1 - 0.80 * t) * r.uniform() ** 0.6, r.choice((-1, 1))
            x, y = 0.50 + q * a, 0.53 + 0.37 * t + r.uniform(-0.01, 0.01)
            tone = np.array((0.30, 0.17, 0.46)) * r.choice((0.45, 0.8, 1.0, 1.5), p=(0.25, 0.35, 0.25, 0.15))
            line([(x - 0.008, y - 0.006), (x + 0.008, y + 0.006)], 0.028, tone, ends=(0.9, 0.7), dry=0.2)
    elif name == "white":
        # One long bed, and five in it.
        for x in (0.09, 0.91):
            line([(x, 0.16), (x + 0.004, 0.46), (x, 0.74)], 0.036, brown, ends=(1, 0.8))
        area([(0.08, 0.24), (0.92, 0.24), (0.92, 0.31), (0.08, 0.31)], brown, dry=0.4)
        area([(0.11, 0.52), (0.89, 0.52), (0.89, 0.66), (0.11, 0.655)], (0.63, 0.60, 0.50))
        who = (((0.50, 0.31, 0.19), (0.055, 0.035, 0.022)), ((0.46, 0.27, 0.16), (0.32, 0.17, 0.06)), ((0.52, 0.34, 0.22), (0.27, 0.045, 0.030)), ((0.30, 0.175, 0.10), (0.040, 0.030, 0.025)), ((0.53, 0.35, 0.23), (0.40, 0.38, 0.34)))
        for j, (skin, hair) in enumerate(who):
            x, y = 0.185 + 0.158 * j, 0.60 + 0.012 * (-1) ** j
            if j == 2:
                # He has his hood on, for the window does not shut.
                area(ball(x, y + 0.016, 0.066, 0.078), hair)
            else:
                area(ball(x, y + 0.026, 0.060, 0.064), hair, dry=0.4)
            area(ball(x, y - 0.004, 0.046, 0.054), skin, dry=0.1)
            for q in (-0.018, 0.018):
                line([(x + q - 0.010, y + 0.004), (x + q, y - 0.002), (x + q + 0.010, y + 0.004)], 0.0065, INK, dry=0.1)
            if j in (1, 3):
                area(ball(x, y - 0.030, 0.012, 0.016), (0.060, 0.025, 0.020), dry=0.0)
            else:
                line([(x - 0.012, y - 0.030), (x + 0.012, y - 0.030)], 0.0065, INK, dry=0.1)
        cover = (0.085, 0.160, 0.150)
        top = [(0.115 + 0.77 * t, 0.555 + 0.020 * np.cos(2 * np.pi * (t * 4.9 - 0.45))) for t in np.linspace(0, 1, 25)]
        area([(0.115, 0.285)] + top + [(0.885, 0.285)], cover)
        for j in range(13):
            x = 0.145 + 0.059 * j
            line([(x, 0.30), (x + 0.008, 0.42), (x - 0.004, 0.53)], 0.022, np.asarray(cover) * (2.2 if j % 3 == 0 else 0.55), dry=0.7, ends=(0.5, 0.2))
        line(top, 0.012, (0.55, 0.50, 0.38), dry=0.4)
        line([(0.50, 0.93), (0.45, 0.885), (0.475, 0.83), (0.535, 0.815)], 0.022, (0.55, 0.37, 0.09), dry=0.2)
    else:
        mid = tall / 2
        area(ball(0.50, 0.90, 0.235, 0.235), (0.55, 0.33, 0.065))
        for q in np.linspace(0, 2 * np.pi, 21)[:-1]:
            line([(0.50 + 0.185 * np.cos(q), 0.90 + 0.185 * np.sin(q)), (0.50 + 0.222 * np.cos(q), 0.90 + 0.222 * np.sin(q))], 0.014, (0.27, 0.13, 0.030), dry=0.3)
        area([(0.18, 0.09), (0.235, 0.47), (0.33, 0.66), (0.42, 0.74), (0.60, 0.74), (0.69, 0.65), (0.79, 0.45), (0.84, 0.09)], (0.26, 0.038, 0.026), turn=1.4)
        area([(0.335, 0.72), (0.345, 0.95), (0.42, 1.065), (0.52, 1.075), (0.63, 1.02), (0.67, 0.90), (0.665, 0.70), (0.57, 0.62), (0.42, 0.63)], (0.56, 0.52, 0.42), turn=1.2)
        area(ball(0.505, 0.885, 0.108, 0.140), (0.53, 0.345, 0.225), dry=0.1)
        for q in (-0.043, 0.043):
            line([(0.505 + q - 0.024, 0.905), (0.505 + q, 0.915), (0.505 + q + 0.024, 0.903)], 0.011, INK, dry=0.1)
            line([(0.505 + q - 0.028, 0.938), (0.505 + q, 0.950), (0.505 + q + 0.028, 0.936)], 0.008, brown, dry=0.1)
            line([(0.505 + q, 0.904), (0.505 + q + 0.002, 0.900)], 0.016, INK, ends=(1, 1), dry=0.0)
        line([(0.512, 0.915), (0.524, 0.862), (0.502, 0.855)], 0.008, (0.28, 0.13, 0.07), dry=0.1)
        line([(0.480, 0.818), (0.505, 0.812), (0.530, 0.820)], 0.012, (0.34, 0.060, 0.045), dry=0.1)
        for x, sway in ((0.30, -0.02), (0.42, 0.01), (0.60, 0.0), (0.72, 0.03)):
            line([(x, 0.12), (x + sway, 0.33), (0.505 + (x - 0.505) * 0.65, 0.58)], 0.020, (0.115, 0.016, 0.014), dry=0.5)
            line([(x + 0.03, 0.12), (x + 0.03 + sway, 0.31), (0.525 + (x - 0.505) * 0.66, 0.54)], 0.014, (0.46, 0.110, 0.070), dry=0.7)
        # She has a small boat in her hands.
        area([(0.31, 0.45), (0.37, 0.385), (0.62, 0.385), (0.70, 0.46), (0.60, 0.435), (0.40, 0.430)], (0.22, 0.115, 0.045))
        line([(0.50, 0.43), (0.50, 0.63)], 0.013, brown)
        area([(0.395, 0.615), (0.60, 0.615), (0.635, 0.49), (0.41, 0.48)], (0.64, 0.60, 0.50))
        for x in (0.375, 0.655):
            area(ball(x, 0.385, 0.045, 0.030), (0.50, 0.32, 0.205), dry=0.1)


def board():
    """Old oak near by: the grain runs on for a metre and goes round the knots, the pores are long thin lines, it has dried out in
    cracks, and across it one still sees where the adze went."""
    r = np.random.default_rng(900)
    wrap = lambda d: (d + 0.5) % 1 - 0.5
    # How far to the side the grain is at each place: it wanders slowly, and bends out round the knots.
    aside = 0.030 * (field(901, 3, stretch=(1, 2.5)) - 0.5) + 0.006 * (field(902, 9, stretch=(1, 3)) - 0.5)
    knots = [(r.uniform(), r.uniform(), (0.019, 0.011, 0.006, 0.005)[j], (1.25, 1.7, 1.4, 2.4)[j], r.uniform(-0.5, 0.5)) for j in range(4)]
    dark, rings = np.zeros((N, N)), np.zeros((N, N))
    for cx, cy, size, tall, turn in knots:
        dx, dy = wrap(X - cx), wrap(Y - cy)
        dx = dx - turn * dy
        far = np.hypot(dx / size, dy / (size * tall))
        aside = aside - 0.95 * size * np.tanh(dx / (0.5 * size)) * np.exp(-np.abs(dx) / (1.9 * size)) * np.exp(-((dy / (3.4 * size * tall)) ** 2))
        dark = np.maximum(dark, np.clip(1.25 - far, 0, 1))
        rings += np.clip(1.15 - far, 0, 1) * (0.5 + 0.5 * np.sin(far * 19 + 2 * np.arctan2(dy, dx)))
    at = X + aside
    hair = lambda seed, n, soft: np.convolve(np.tile(np.random.default_rng(seed).uniform(size=n), 3), np.hanning(soft + 2)[1:-1] / np.hanning(soft + 2).sum(), "same")[n:2 * n]
    look = lambda line, x: np.interp((x % 1) * len(line), np.arange(len(line) + 1), np.append(line, line[0]))
    # The years, each pale where it grew in summer and dark where it began.
    edges = np.cumsum(r.uniform(0.4, 1.6, 120))
    edges = edges / edges[-1]
    k = np.searchsorted(edges, at % 1)
    low = np.concatenate([[0], edges])[k]
    t = (at % 1 - low) / (edges[np.minimum(k, 119)] - low)
    year = r.uniform(0.3, 1.0, 121)[k]
    summer = 1 - year * np.exp(-t * 5.5) - 0.35 * year * np.clip((t - 0.86) * 7, 0, 1)
    fine = look(hair(903, 2400, 3), at + 0.0016 * (field(904, 40, stretch=(1, 6)) - 0.5))
    broad = look(hair(905, 160, 5), at)
    # Pores: thin and dark, as long as a finger, and most of them where a year began.
    slits = look(hair(907, 1500, 1), at)
    gate = field(908, 200, 1.3, stretch=(1, 34))
    pores = np.clip((slits - 0.60) * 4, 0, 1) * np.clip((gate - 0.30) * 2.4, 0, 1) * (0.35 + 0.80 * np.exp(-t * 4))
    # Where the adze took a chip, a hand broad, it dips a little. So many years have worn off the edges.
    col = X * 14 + 0.7 * field(909, 4) + 0.20 * field(910, 21)
    nr, across = np.floor(col).astype(int) % 14, col % 1
    row = (Y * r.integers(8, 13, 14)[nr] + r.uniform(0, 1, 14)[nr] + 0.35 * (across - 0.5) ** 2 + 0.10 * field(913, 30)) % 1
    chips = np.clip(field(911, 5, 2.0) * 2.4 - 1.15, 0, 1)
    adze = 0.055 * np.cos(2 * np.pi * row) * np.cos(np.pi * (across - 0.5)) * chips
    c = mix((0.445, 0.365, 0.275), (0.640, 0.555, 0.440), 0.62 * summer + 0.38 * broad)
    c = mix(c, (0.560, 0.530, 0.480), 0.55 * np.clip(layers(912, (4, 13), stretch=(1, 3)) * 2.4 - 0.95, 0, 1))
    c = c * (1 + 0.22 * (fine - 0.5) + adze)[..., None]
    c = mix(c, (0.235, 0.178, 0.125), 0.50 * pores)
    # A knot is red and brown, with its rings and a crack through its heart, and not black.
    c = mix(c, (0.345, 0.225, 0.135), 0.72 * np.clip(dark * 1.3, 0, 1)) * (1 - 0.42 * rings * np.clip(dark * 3, 0, 1))[..., None]
    # It cracked as it dried, always along the grain, and mostly from nowhere to nowhere.
    for _ in range(11):
        x0, y0, long, wide = r.uniform(), r.uniform(), r.uniform(0.06, 0.24), r.uniform(0.0007, 0.0021)
        dy = wrap(Y - y0)
        here = wrap(at - x0) + 0.0009 * np.sin(dy * 47 + 9 * x0) + 0.0004 * np.sin(dy * 173)
        half = wide * np.clip(1 - (dy / long) ** 2, 0, 1) ** 0.7 * (0.75 + 0.5 * np.sin(dy * 75 + x0 * 30) ** 2)
        inside = np.abs(dy) < long
        c = mix(c, (0.075, 0.055, 0.042), 0.92 * inside * np.clip((half - np.abs(here)) * N * 0.9 + 0.5, 0, 1) * (half > 0.00025))
        c = c * (1 + 0.16 * inside * np.exp(-(((here - half - 0.0012) / 0.0010) ** 2)) * (half > 0.0004))[..., None]
    # Worm, here and there.
    for _ in range(46):
        x0, y0 = r.normal(0.33, 0.07), r.normal(0.62, 0.12)
        c = mix(c, (0.09, 0.065, 0.045), 0.9 * np.clip((0.0009 - np.hypot(wrap(X - x0), wrap(Y - y0))) * N * 1.2 + 0.5, 0, 1))
    return np.clip(c, 0, 1)


def rush():
    """Six plaits of rushes side by side, sewn edge to edge. X goes along them. Each strand has a few blades, and they are soft."""
    r = np.random.default_rng(21)
    row = np.floor(Y * 6).astype(int) % 6
    across = (Y * 6) % 1 - 0.5 + 0.05 * (field(84, 9) - 0.5)
    half = (across > 0).astype(int)
    rounds, a = 27, np.clip(np.abs(across) * 2, 0, 1)
    push = r.uniform(0, 1, 6)[row] + 0.22 * (field(81, 6) - 0.5)
    # A strand comes in from the edge, turns along the plait and goes under at the middle, and the one from the other side lies over it.
    along = X * rounds + push + 0.5 * half + 1.9 * (1 - a) ** 1.5 + 0.14 * np.sin(np.pi * a) + 0.30 * (field(87, 13) - 0.5)
    strand = np.floor(along).astype(int) % rounds
    f = along % 1
    blades = f * 3 + 0.35 * (field(85, 24) - 0.5)
    blade = np.clip(np.floor(blades).astype(int), 0, 2)
    tone = r.uniform(0.76, 1.12, (6, 2, rounds))[row, half, strand] * r.uniform(0.88, 1.10, (6, 2, rounds, 4))[row, half, strand, blade]
    round_ = np.clip(1 - (2 * f - 1) ** 2, 0, 1) ** 0.6 * 0.72 + 0.28 * np.sqrt(np.clip(1 - (2 * (blades % 1) - 1) ** 2, 0, 1))
    plait = 0.62 + 0.38 * np.clip(1 - a**5, 0, 1) - 0.20 * np.exp(-((a / 0.10) ** 2))
    green = r.uniform(0, 1, (6, 2, rounds))[row, half, strand]
    c = mix((0.77, 0.68, 0.50), (0.66, 0.62, 0.46), np.clip(green * 2.0 - 1.3, 0, 1)) * (tone * (0.40 + 0.66 * round_) * plait)[..., None]
    c = c * (0.90 + 0.20 * field(83, 70, stretch=(0.25, 1)))[..., None]
    c = mix(c, (0.44, 0.34, 0.20), 0.45 * np.clip(layers(86, (5, 16, 60)) * 3 - 1.7, 0, 1))
    seam = np.exp(-(((1 - a) / 0.09) ** 2)) * (((X * 30 + 0.5 * row) % 1) < 0.40)
    return np.clip(mix(c, (0.50, 0.42, 0.29), 0.45 * seam) * 1.06, 0, 1)


def weave():
    """Homespun: fine threads, some thicker than others, fulled until they are hardly seen, and pilled where it was sat on."""
    n = 256
    r = np.random.default_rng(6)
    a, b = X * n + (field(110, 7) - 0.5) * 2.2 + (field(112, 60) - 0.5) * 0.5, Y * n + (field(111, 7) - 0.5) * 2.2 + (field(113, 60) - 0.5) * 0.5
    over = (np.floor(a) + np.floor(b)) % 2
    round_ = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    # A thread is thick in places, and thin again a hand further on.
    slub = lambda seed, way: 0.16 * (field(seed, 90, stretch=way) - 0.5)
    warp, weft = r.uniform(0.93, 1.05, n)[np.floor(a).astype(int) % n] + slub(115, (1, 9)), r.uniform(0.93, 1.05, n)[np.floor(b).astype(int) % n] + slub(116, (9, 1))
    thread = np.where(over > 0, (0.80 + 0.20 * round_(a)) * warp, (0.77 + 0.20 * round_(b)) * weft)
    nap = layers(121, (150, 330, 500))
    shade = (0.60 * thread + 0.40 * (0.80 + 0.20 * nap)) * (0.97 + 0.06 * layers(120, (3, 8)))
    pill = np.clip(field(125, 120, 2.0) * 14 - 13.0, 0, 1)
    c = mix((0.775, 0.755, 0.72), (0.825, 0.805, 0.765), layers(130, (10, 50))) * (shade * (1 + 0.10 * pill))[..., None]
    return np.clip(c * 1.12, 0, 1)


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
    for make, n in ((daub, 2048), (river, 2048), (trim, 2048), (board, 2048), (rush, 1024), (weave, 1024)):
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
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(wide_ktx2(rgb) if rgb.shape[1] != rgb.shape[0] else ktx2(rgb))
        print(f"ox_{make.__name__} gives back", (rgb**2.2).mean((0, 1)).round(3))
