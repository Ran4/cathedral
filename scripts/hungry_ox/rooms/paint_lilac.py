"""Paint the pictures of the lilac room: its lime, its wool, its linen, and one picture with all the rest in it.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_lilac.py [--only NAME] [--png DIRECTORY]

writes assets/textures/ox_lilwall.ktx2, ox_lilwool.ktx2, ox_lillin.ktx2 and ox_lilart.ktx2. The first three repeat. The last
has the window that the painter gave the room, the boards of the bed and the chest, and a square each of iron, clay,
wicker and so on: `CELLS` says where, in pixels, and `the_lilac.py` lays them on small things, so that all those are one mesh.
"""
import argparse
import sys
from functools import partial
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
# Where each thing lies in ox_lilart: x, y, width and height. The squares also have how many metres they cover.
SIDE = (2048, 1024)
CELLS = dict(
    window=(0, 0, 640, 448), head=(640, 0, 384, 144), fleece=(640, 144, 384, 160), slip=(640, 304, 144, 144), moss=(784, 304, 144, 144), cheese=(928, 304, 96, 144),
    iron=(0, 448, 256, 256), glaze=(256, 448, 256, 256), wicker=(512, 448, 256, 256), leather=(768, 448, 256, 256),
    rush=(0, 704, 256, 256), yarn=(256, 704, 256, 256), paint=(512, 704, 256, 256), crust=(768, 704, 256, 256), cord=(0, 960, 1024, 64),
    spray0=(1584, 196, 150, 290), spray1=(1740, 196, 150, 290), leaf0=(1896, 196, 144, 70), leaf1=(1896, 270, 144, 70), leaf2=(1896, 344, 144, 70), leaf3=(1896, 418, 144, 70),
    hole8=(1024, 0, 560, 280), hole9=(1584, 0, 460, 190), hole3=(1024, 280, 520, 240), hole1=(1024, 520, 300, 400), hole4=(1324, 520, 320, 360), hole7=(1644, 520, 170, 420),
    pot=(1818, 524, 228, 494),
)
# The holes in the lime: how many metres one pixel of them is.
HOLE = 0.0015
METRES = dict(iron=0.30, glaze=0.26, wicker=0.25, leather=0.34, rush=0.145, yarn=0.060, paint=0.45, crust=0.20, cord=0.50, slip=0.12, moss=0.16, cheese=0.10)
# What the squares give back on the whole, in linear light. Their colour comes from the brush.
MEAN = 0.42


def size(n):
    import paint

    paint.N = n
    paint.Y, paint.X = np.mgrid[0:n, 0:n] / n
    return paint, paint.X, paint.Y


def grey(c, to=MEAN):
    """The same picture with so much light in it on the whole, in every colour."""
    c = np.clip(c, 0, 1) ** 2.2
    for _ in range(4):
        c = np.clip(c * to / c.mean((0, 1)), 0, 1)
    return c ** (1 / 2.2)


def specks(n, seed, count, radius, long=1.0, lean=0.0):
    """Small spots here and there, 0 to 1, as they fall and not in rows. `long` is how much longer they are up and down."""
    r = np.random.default_rng(seed)
    out = np.zeros((n, n))
    for a, b, q, t in zip(r.uniform(0, n, count), r.uniform(0, n, count), r.uniform(*radius, count), r.uniform(0.35, 1, count)):
        h, w = int(np.ceil(q * long)) + 1, int(np.ceil(q)) + 1
        j, i = np.mgrid[int(b) - h:int(b) + h + 1, int(a) - w:int(a) + w + 1]
        d = np.hypot((i - a - (j - b) * lean) / q, (j - b) / (q * long))
        np.maximum.at(out, (j % n, i % n), np.clip(1.35 - d, 0, 1) * t)
    return out


def lilwall():
    """Lime that a broad brush has laid on a wall of clay, many times over. What is seen once in a wall is not in here."""
    n = 2048
    p, x, y = size(n)
    r = np.random.default_rng(3)
    swell = p.layers(1, (4, 10, 22)) - 0.5
    pulls = strokes(n, 18, 1150, (170, 560), (46, 120))
    # Sand in the lime, sharp, and where it is thick the brush has left it in small ridges.
    sand = r.normal(0, 1, (n, n))
    sand = (sand + np.roll(sand, 1, 0) + np.roll(sand, 1, 1) + np.roll(sand, (1, 1), (0, 1))) / 2
    thick = np.clip(p.layers(15, (5, 13)) * 2.2 - 0.6, 0, 1)
    high = swell * 0.34 + p.layers(16, (34, 78)) * 0.017 + pulls * 0.0011 * (0.45 + thick) + (p.layers(8, (260, 520)) - 0.5) * 0.0075 + sand * 0.00062
    c = np.ones((n, n, 3)) * np.array((0.80, 0.785, 0.755))
    c = c * p.lit(high, 1.35)[..., None] * (1 + 0.020 * sand * (0.5 + thick) + 0.03 * swell)[..., None]
    # The last coat was thin, and the one under it shows through: chalk that comes off on the hand.
    c = c * (1 + 0.05 * (p.layers(17, (4, 15, 45)) - 0.5) + 0.026 * pulls)[..., None]
    c = p.mix(c, np.array((0.71, 0.67, 0.60)), np.clip(p.layers(12, (3, 8, 26)) * 1.4 - 0.66, 0, 0.11))
    # It has worn through to the coat below on what stands out, in small flecks with sharp edges.
    worn = np.clip((0.45 * p.layers(24, (18, 45)) + 0.55 * p.layers(25, (150, 330, 600)) - 0.575 - 0.05 * (1 - thick)) * 18, 0, 1)
    c = p.mix(c, np.array((0.66, 0.61, 0.53)), worn * 0.15)
    # Hair cracks, and only here and there.
    f = p.layers(20, (7, 26, 90), stretch=(1.0, 1.2))
    line = np.clip(1 - np.abs(f - 0.5) / 0.0030, 0, 1) * np.clip(p.field(23, 4, 2.0) * 3.2 - 1.55, 0, 1)
    c = p.mix(c, np.array((0.36, 0.31, 0.26)), line * 0.72)
    # Where a grain of sand or a straw has gone, and a few splashes.
    c = p.mix(c, np.array((0.40, 0.34, 0.27)), specks(n, 30, 380, (1.0, 2.6)) * 0.7)
    c = p.mix(c, np.array((0.50, 0.43, 0.33)), specks(n, 31, 120, (1.1, 2.0), 9.0, 0.6) * 0.6)
    c = p.mix(c, np.array((0.92, 0.91, 0.89)), specks(n, 33, 170, (1.6, 5.0)) * 0.5)
    return grey(c, 0.55)


def strokes(n, seed, count, long, wide):
    """What a broad brush of bristles leaves: pulls that lie over each other, this way and that, each with the streaks of its own hairs. About nothing on the whole."""
    r = np.random.default_rng(seed)
    out = np.zeros((n, n))
    for _ in range(count):
        l, w = r.uniform(*long), r.uniform(*wide)
        a = r.choice((0.25, 1.35, 1.75)) + r.normal(0, 0.28)
        x, y, e = r.uniform(0, n), r.uniform(0, n), int(np.ceil(np.hypot(l, w) / 2)) + 2
        j, i = np.mgrid[int(y) - e:int(y) + e, int(x) - e:int(x) + e]
        bow = r.normal(0, 0.0012)
        u = (i - x) * np.cos(a) + (j - y) * np.sin(a)
        v = -(i - x) * np.sin(a) + (j - y) * np.cos(a) + bow * u * u
        hair = np.convolve(r.normal(0, 1, 220), (0.25, 0.5, 0.25), "same")
        k = hair[np.clip((v + w) / (2 * w) * 110 + 20, 0, 219).astype(int)]
        # Full of lime where it was set down, and dry where it was lifted.
        full = np.clip((l / 2 - np.abs(u)) / (0.12 * l), 0, 1) * np.clip((w / 2 - np.abs(v)) / 2.5, 0, 1)
        dry = np.clip(u / l + 0.5, 0, 1)
        full = full * np.clip(1.25 - dry * (0.75 + 0.45 * (k > 0.35)), 0, 1)
        tone = r.normal(0, 0.55) + 0.42 * k * (0.5 + dry) + 0.7 * np.clip(np.abs(v) / w * 2 - 0.86, 0, 1) * 4
        j, i = j % n, i % n
        out[j, i] = out[j, i] * (1 - 0.8 * full) + 0.8 * full * tone
    return out


def lillin():
    """Linen that has been washed for years. Its threads are too fine to be seen from where one stands: what one sees is the slubs, and that it has
    never been ironed."""
    p, x, y = size(1024)
    slub = (p.field(73, 500, 1.0, (1.0, 30.0)) - 0.5) * 0.075 + (p.field(74, 500, 1.0, (30.0, 1.0)) - 0.5) * 0.085
    weave = (p.field(76, 500, 1.0) - 0.5) * 0.05
    # It was wrung, and folded wet: flat places with a sharp bend between them, one kind over the other.
    bent = sum(a * np.sqrt((p.layers(75 + 5 * k, (n, 2 * n)) - 0.5) ** 2 + 0.030 ** 2) for k, (n, a) in enumerate(((3, 0.55), (4, 0.50), (6, 0.26), (11, 0.08))))
    v = 0.66 + slub + weave + 0.03 * (p.layers(91, (4, 9)) - 0.5)
    v = v * np.clip(p.lit(bent, 1.3), 0.91, 1.08)
    # It lay folded in a chest all winter, and the folds are still in it.
    for at, line in ((x, y), (y, x)):
        off = at - 0.5 - 0.004 * (p.field(93, 5) - 0.5)
        v = v * (1 + 0.10 * np.exp(-((off - 0.0022) / 0.0022) ** 2) - 0.15 * np.exp(-((off + 0.0016) / 0.0024) ** 2) + 0.02 * np.sign(off) * np.exp(-np.abs(off) / 0.05))
    c = np.stack([v, v * 0.98, v * 0.94], -1)
    return grey(p.mix(c, (0.68, 0.60, 0.47), np.clip(p.layers(82, (3, 10)) * 1.2 - 0.72, 0, 0.07)), 0.46)


def lilwool():
    """Fulled wool: a twill under a short nap that was brushed one way, and worn thin in streaks."""
    p, x, y = size(512)
    n = 176
    wob = (p.field(60, 6) - 0.5) * 0.7
    a, b = x * n + wob, y * n + (p.field(61, 6) - 0.5) * 0.7
    twill = 0.5 + 0.5 * np.sin(2 * np.pi * (a + b) / 4)
    thread = 0.5 + 0.5 * np.sin(2 * np.pi * a)
    weft = 0.5 + 0.5 * np.sin(2 * np.pi * b)
    uneven = np.random.default_rng(5).normal(0, 1, (2, n + 4))
    slub = uneven[0][np.floor(a).astype(int) % n] + uneven[1][np.floor(b).astype(int) % n]
    hair = p.field(66, 220, 1.0, (7.0, 1.0)) + p.field(65, 150, 1.0, (5.0, 1.0)) - 1
    thin = np.clip(p.layers(67, (5, 18)) * 2.4 - 0.9, 0, 1)
    v = 0.62 + (0.055 * (twill - 0.5) + 0.06 * (thread * weft - 0.25)) * (0.75 + 0.5 * thin) + 0.17 * hair + 0.020 * slub
    c = np.stack([v, v * 0.985, v * 0.965], -1)
    pill = np.clip(p.field(68, 75, 1.0) * 8 - 7.3, 0, 0.35)
    return grey(p.mix(c, (0.86, 0.85, 0.83), pill), 0.42)


# ---------------------------------------------------------------------------------------------- the hand of the painter
class Board:
    """Something to paint on, four times as large as it will be. Colours are those of a screen, 0 to 255."""

    FINE = 4

    def __init__(self, wide, high, ground, seed):
        from PIL import Image, ImageDraw

        self.w, self.h, self.r = wide, high, np.random.default_rng(seed)
        self.image = Image.new("RGB", (wide * self.FINE, high * self.FINE), ground)
        self.draw = ImageDraw.Draw(self.image)

    def s(self, points):
        return [(x * self.FINE, y * self.FINE) for x, y in points]

    def shape(self, points, colour):
        self.draw.polygon(self.s(points), fill=tuple(int(max(0, min(255, c))) for c in colour))

    def line(self, points, colour, wide):
        self.draw.line(self.s(points), fill=tuple(int(c) for c in colour), width=max(1, int(wide * self.FINE)), joint="curve")

    def dot(self, x, y, r, colour, flat=1.0):
        f = self.FINE
        self.draw.ellipse([(x - r) * f, (y - r * flat) * f, (x + r) * f, (y + r * flat) * f], fill=tuple(int(max(0, min(255, c))) for c in colour))

    def leaf(self, x, y, long, turn, colour, rib=True):
        """Shaped like a heart, as those of the lilac are."""
        c, s = cos(turn), sin(turn)
        at = lambda a, b: (x + long * (a * c - b * s), y + long * (a * s + b * c))
        half = [(0, 0), (-0.06, 0.16), (0.02, 0.31), (0.18, 0.37), (0.40, 0.33), (0.68, 0.18), (1.0, 0.0)]
        self.shape([at(*q) for q in half + [(a, -b) for a, b in half[::-1]]], colour)
        self.shape([at(a, b * 0.94) for a, b in half], [v * 1.16 for v in colour])
        if rib:
            self.line([at(0, 0), at(0.9, 0)], [v * 0.72 for v in colour], 0.9)

    def spray(self, x, y, long, wide, turn, tones, petals=None):
        """A cluster of lilac: small flowers that crowd, dark ones first."""
        r = self.r
        n = petals or int(long * wide * 0.20)
        c, s = cos(turn), sin(turn)
        for k in range(n):
            t = r.uniform(0, 1) ** 0.85
            half = wide * 0.5 * (sin(pi * min(1, t * 0.86 + 0.12)) ** 0.8) * (1 - 0.45 * t)
            a, b = t * long, r.normal(0, 0.45) * half
            tone = np.array(tones[min(len(tones) - 1, int(k / n * len(tones) + r.uniform(0, 0.8)))]) * r.uniform(0.9, 1.1)
            u, v, q = x + a * c - b * s, y + a * s + b * c, r.uniform(1.5, 2.3)
            for j in range(4):
                w = pi / 2 * j + r.uniform(-0.3, 0.3)
                self.dot(u + q * 0.72 * cos(w), v + q * 0.72 * sin(w), q * 0.62, tone)

    def done(self, rough=1.6, strokes=0.10, seed=1):
        """What the brush and the years have made of it: edges that waver, streaks, and paint that has come off."""
        from PIL import Image

        p, x, y = size(1024)
        a = np.asarray(self.image, float) / 255
        h, w = a.shape[:2]
        pick = lambda f: np.asarray(Image.fromarray(f.astype(np.float32)).resize((w, h), Image.BILINEAR))
        dx, dy = (pick(p.layers(seed + k, (22, 60, 150)) - 0.5) * rough * self.FINE * 4 for k in (0, 7))
        yy, xx = np.mgrid[0:h, 0:w]
        a = a[np.clip(yy + dy, 0, h - 1).astype(int), np.clip(xx + dx, 0, w - 1).astype(int)]
        a = a * (1 + strokes * 2 * (pick(p.field(seed + 20, 120, 1.0, (10.0, 1.0))) - 0.5) + strokes * (pick(p.layers(seed + 21, (10, 40))) - 0.5))[..., None]
        small = Image.fromarray(np.uint8(np.clip(a, 0, 1) * 255)).resize((self.w, self.h), Image.LANCZOS)
        return np.asarray(small, float) / 255


def painted(c, seed, sizes=(15, 8, 4, 2.2)):
    """A picture done again with a brush: broad strokes first, along what they show, and smaller ones only where the broad ones were not enough."""
    from PIL import Image, ImageDraw, ImageFilter

    h, w = c.shape[:2]
    r, f = np.random.default_rng(seed), 4
    whole = Image.fromarray(np.uint8(np.clip(c, 0, 1) * 255))
    canvas = Image.new("RGB", (w * f, h * f), tuple(int(v * 255) for v in c.mean((0, 1)) * (0.92, 0.90, 0.95)))
    draw = ImageDraw.Draw(canvas)
    for layer, size_ in enumerate(sizes):
        ref = np.asarray(whole.filter(ImageFilter.GaussianBlur(size_ * 0.35)), float)
        tone = np.asarray(whole.convert("L").filter(ImageFilter.GaussianBlur(size_ * 0.8 + 1)), float)
        gy, gx = np.gradient(tone)
        have = np.asarray(canvas.resize((w, h), Image.BOX), float)
        off = np.abs(have - ref).mean(-1)
        n = int(w * h / size_**2 * 2.6)
        xs, ys = r.uniform(0, w - 1, n), r.uniform(0, h - 1, n)
        for x, y in zip(xs, ys):
            i, j = int(y), int(x)
            if layer and off[i, j] < (9, 9, 13, 20)[layer]:
                continue
            steep = np.hypot(gx[i, j], gy[i, j])
            turn = np.arctan2(gx[i, j], -gy[i, j]) if steep > 0.5 else r.normal(0, 0.30)
            turn += r.normal(0, 0.16)
            long = size_ * r.uniform(1.2, 2.6)
            d, e = np.array((np.cos(turn), np.sin(turn))), np.array((-np.sin(turn), np.cos(turn)))
            hue = ref[i, j] * (1 + r.normal(0, 0.030)) + r.normal(0, 2.2, 3)
            hairs = max(2, int(size_ * 0.8))
            bow = r.normal(0, 0.10) * long
            for q in range(hairs):
                a = (q + 0.5) / hairs - 0.5
                start, end = -0.5 - r.uniform(0, 0.12), 0.5 + r.uniform(-0.12, 0.12)
                t = np.linspace(start, end, 4)
                pts = [tuple((np.array((x, y)) + d * long * u + e * (a * size_ + bow * (4 * u * u - 1) * 0.25)) * f) for u in t]
                draw.line(pts, fill=tuple(int(np.clip(v, 0, 255)) for v in hue * (1 + r.normal(0, 0.028) - 0.05 * (abs(a) > 0.4))), width=max(1, int(size_ / hairs * f * 1.25)))
    return np.asarray(canvas.resize((w, h), Image.LANCZOS), float) / 255


def lined(c, lines, seed, colour=(106, 78, 66), wide=1.25):
    """Lines of a thin brush on a picture: now wet, now dry, and not always where they should be."""
    from PIL import Image, ImageDraw

    h, w = c.shape[:2]
    r, f = np.random.default_rng(seed), 4
    canvas = Image.fromarray(np.uint8(np.clip(c, 0, 1) * 255)).resize((w * f, h * f), Image.BICUBIC)
    draw = ImageDraw.Draw(canvas)
    for line in lines:
        p = np.asarray(line, float)
        run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(p, axis=0).T))])
        t = np.linspace(0, run[-1], max(2, int(run[-1] / 2.5)))
        x, y = np.interp(t, run, p[:, 0]), np.interp(t, run, p[:, 1])
        sway = lambda a: a * np.interp(t, np.linspace(0, run[-1] + 1, max(3, int(run[-1] / 22))), r.normal(0, 1, max(3, int(run[-1] / 22))))
        x, y, full = x + sway(0.9), y + sway(0.9), 1 + sway(0.35)
        for a in range(len(t) - 1):
            if full[a] > 0.55:
                draw.line([(x[a] * f, y[a] * f), (x[a + 1] * f, y[a + 1] * f)], fill=tuple(int(v * (1.25 - 0.22 * full[a])) for v in colour), width=max(1, int(wide * f * np.clip(full[a], 0.5, 1.5))))
    return np.asarray(canvas.resize((w, h), Image.LANCZOS), float) / 255


PLUM, LILACS = (78, 52, 104), ((104, 72, 158), (134, 98, 190), (168, 134, 216), (206, 182, 240))


def worn(c, seed, off, much=0.10):
    """Paint that has flaked from what is under it."""
    p, x, y = size(1024)
    h, w = c.shape[:2]
    cut = lambda f: f[:h, :w]
    flake = np.clip((cut(p.layers(seed, (14, 40, 110))) - (0.80 - much)) * 16, 0, 1)
    craze = np.clip(1 - np.abs(cut(p.layers(seed + 9, (40, 90))) - 0.5) / 0.012, 0, 1) * np.clip(cut(p.field(seed + 11, 9, 1.5)) * 2.4 - 1.1, 0, 1)
    c = p.mix(c, np.asarray(off, float), flake)
    edge = np.clip(flake * (1 - flake) * 4, 0, 1)
    c = c * (1 - 0.20 * edge)[..., None]
    return p.mix(c, np.asarray(off, float) * 0.55, craze * 0.45)


def window():
    """The room has no window, and so the painter gave it one: two lights with a post between them, the shutters thrown open, the
    evening over a river, and a cat in it with its back to us."""
    b = Board(640, 448, (150, 128, 176), 5)
    r = b.r
    wood, lightwood, shade = (150, 100, 56), (192, 142, 88), (74, 46, 34)
    x0, x1, top, low = 160, 480, 30, 398
    # The evening, in bands that the brush has drawn into each other.
    bands = [(74, 84, 122), (92, 98, 138), (116, 112, 148), (146, 126, 152), (178, 142, 146), (204, 164, 134), (222, 188, 138), (230, 206, 154)]
    sky, n = (top, 262), 76
    for j in range(n):
        t = j / (n - 1)
        k = t * (len(bands) - 1)
        i = min(int(k), len(bands) - 2)
        c = [u + (v - u) * (k - i) for u, v in zip(bands[i], bands[i + 1])]
        y = sky[0] + (sky[1] - sky[0]) * t
        b.shape([(x0, y - 2), (x1, y - 2 + r.uniform(-1.5, 1.5)), (x1, y + 5), (x0, y + 5)], [v * r.uniform(0.985, 1.015) for v in c])
    for cx, cy, w, tone in ((232, 128, 62, (214, 158, 192)), (262, 139, 46, (238, 180, 168)), (398, 96, 56, (176, 134, 190)), (428, 168, 66, (250, 198, 156)), (372, 178, 40, (244, 184, 158)), (196, 186, 44, (248, 192, 150))):
        pts = [(cx + w * cos(a) * r.uniform(0.9, 1.1), cy + 5.5 * sin(a) * r.uniform(0.6, 1.3)) for a in np.linspace(0, 2 * pi, 18)[:-1]]
        b.shape(pts, tone)
    for x, y, s in ((206, 70, 2.1), (352, 58, 1.7), (446, 72, 1.5)):
        b.dot(x, y, s, (250, 240, 214))
    # Hills behind hills, each darker than the last.
    hill = lambda y, a, f, q: [(x, y + a * sin(x * f + q) + a * 0.4 * sin(x * f * 2.7 + q * 3)) for x in np.linspace(x0, x1, 60)]
    for y, a, f, q, tone in ((246, 11, 0.028, 0.4, (160, 124, 178)), (262, 9, 0.034, 2.2, (124, 94, 156)), (280, 7, 0.026, 4.4, (92, 84, 124))):
        b.shape(hill(y, a, f, q) + [(x1, low), (x0, low)], tone)
    # A small town with its tower on the second hill.
    for x, w, h in ((392, 9, 20), (403, 12, 14), (417, 7, 30), (426, 14, 12), (441, 9, 17)):
        y = 262
        b.shape([(x, y + 8), (x + w, y + 8), (x + w, y - h), (x, y - h)], (104, 76, 128))
        b.shape([(x - 1.5, y - h), (x + w + 1.5, y - h), (x + w / 2, y - h - (16 if w < 8 else 8))], (80, 56, 104))
        b.dot(x + w / 2, y - h + 7, 1.2, (255, 222, 140))
    # Fields, and the river that has the sky in it.
    b.shape(hill(300, 5, 0.03, 1.0) + [(x1, low), (x0, low)], (86, 100, 78))
    b.shape(hill(330, 7, 0.022, 3.0) + [(x1, low), (x0, low)], (66, 84, 60))
    river = [(330, 285, 2), (322, 290, 3), (334, 296, 5), (362, 303, 8), (372, 311, 12), (348, 321, 17), (304, 334, 24), (270, 352, 34), (262, 376, 46), (280, 402, 62)]
    edge = lambda s: [(x + s * w, y) for x, y, w in river]
    b.shape(edge(-1.10) + edge(1.10)[::-1], (58, 62, 62))
    b.shape(edge(-1) + edge(1)[::-1], (138, 126, 164))
    for k in range(26):
        t = r.uniform(0.1, 1) * (len(river) - 2)
        i = int(t)
        x, y, w = (river[i][e] + (river[i + 1][e] - river[i][e]) * (t - i) for e in range(3))
        l = w * r.uniform(0.2, 0.6)
        x += r.uniform(-0.4, 0.4) * w
        b.line([(x - l, y), (x + l, y)], [(206, 168, 150), (110, 102, 148), (176, 152, 172)][k % 3], 1.1)
    # A boat on its way home.
    b.shape([(330, 325), (360, 325), (354, 331), (336, 331)], (70, 44, 50))
    b.line([(346, 326), (346, 294)], (70, 44, 50), 1.4)
    b.shape([(348, 297), (348, 322), (366, 322)], (238, 214, 184))
    b.shape([(344, 300), (344, 322), (333, 322)], (216, 182, 170))
    # Trees along the water, tall and thin.
    for x, y, h in ((178, 322, 74), (192, 328, 60), (207, 320, 46), (468, 326, 66), (454, 334, 50), (256, 312, 24), (266, 314, 20), (400, 318, 26)):
        for k in range(int(h * 1.2)):
            t = r.uniform(0, 1)
            w = h * 0.13 * sin(pi * min(1, t * 0.9 + 0.08)) ** 0.7
            tone = np.array((44, 60, 50)) * r.uniform(0.8, 1.15) + (np.array((52, 34, 14)) if r.random() < 0.28 else 0)
            b.dot(x + r.uniform(-w, w), y - h * t, r.uniform(1.6, 3.2), tone, 1.5)
    # Swallows.
    for x, y, s in ((286, 104, 9), (308, 92, 7), (420, 128, 8)):
        b.shape([(x, y), (x - s, y - s * 0.55), (x - s * 0.5, y - s * 0.12)], (40, 34, 62))
        b.shape([(x, y), (x + s, y - s * 0.45), (x + s * 0.45, y - s * 0.02)], (40, 34, 62))
        b.shape([(x - 1.5, y - 1.5), (x + 1.5, y - 1), (x + 2.5, y + s * 0.6), (x, y + s * 0.3), (x - 2, y + s * 0.6)], (40, 34, 62))
    # A lilac that grows up from below the window.
    for x, y, q, l in ((170, 400, -1.35, 70), (190, 400, -1.1, 62), (210, 402, -1.6, 46), (468, 402, -1.9, 70), (446, 402, -1.6, 52), (428, 404, -1.3, 34)):
        e = (x + l * cos(q), y + l * sin(q))
        b.line([(x, y), ((x + e[0]) / 2 + 3, (y + e[1]) / 2), e], (70, 52, 48), 2.2)
        for j in range(5):
            t = r.uniform(0.1, 0.9)
            b.leaf(x + (e[0] - x) * t, y + (e[1] - y) * t, r.uniform(15, 22), q + r.choice((-1, 1)) * r.uniform(0.7, 1.3), (62, 104, 62))
        b.spray(e[0] - 10 * cos(q), e[1] - 10 * sin(q), 36, 25, q + r.uniform(-0.2, 0.2), LILACS, 150)
    # The frame: a shadow falls from the left, for that is where the lantern hangs.
    mid = (x0 + x1) / 2
    for a, c in ((x0, mid - 9), (mid + 9, x1)):
        arch = [(a + (c - a) * (0.5 - 0.5 * cos(q)), top + 54 - 50 * sin(q) ** 0.8) for q in np.linspace(0, pi, 26)]
        b.shape([(a - 2, top - 6), *arch[:13], ((a + c) / 2, top - 6)], wood)
        b.shape([((a + c) / 2, top - 6), *arch[13:], (c + 2, top - 6)], lightwood)
        b.line(arch, shade, 3.0)
        # The thick of the wall on the one side.
        b.shape([(a, top + 50), (a + 9, top + 56), (a + 9, low), (a, low)], (112, 70, 44))
        b.line([(a + 9, top + 56), (a + 9, low)], shade, 1.6)
    b.shape([(mid - 9, top - 4), (mid + 9, top - 4), (mid + 9, low), (mid - 9, low)], wood)
    b.shape([(mid + 2, top + 40), (mid + 8, top + 48), (mid + 8, low), (mid + 2, low)], lightwood)
    b.line([(mid - 9, top + 50), (mid - 9, low)], shade, 1.8)
    for a, c, tone in ((x0 - 20, x0, wood), (x1, x1 + 20, lightwood)):
        b.shape([(a, 4), (c, 4), (c, low), (a, low)], tone)
    b.shape([(x0 - 20, 4), (x1 + 20, 4), (x1, top - 4), (x0, top - 4)], (170, 120, 70))
    b.line([(x0, top - 4), (x1, top - 4)], shade, 2.0)
    # The sill, and its edge.
    b.shape([(x0 - 30, low - 2), (x1 + 30, low - 2), (x1 + 40, low + 22), (x0 - 40, low + 22)], (214, 168, 108))
    b.shape([(x0 - 40, low + 22), (x1 + 40, low + 22), (x1 + 40, low + 44), (x0 - 40, low + 44)], (146, 96, 56))
    b.line([(x0 - 40, low + 22), (x1 + 40, low + 22)], (238, 200, 142), 1.8)
    for k in range(40):
        x, y = r.uniform(x0 - 30, x1 + 10), r.choice((r.uniform(low + 1, low + 20), r.uniform(low + 25, low + 42)))
        b.line([(x, y), (x + r.uniform(14, 60), y + r.uniform(-0.8, 0.8))], np.array((150, 104, 64)) * r.uniform(0.8, 1.25), 0.7)
    # The shutters, each of three boards with two bands of iron.
    for a, c, s in ((4, x0 - 24, 1), (x1 + 24, 636, -1)):
        tone = np.array((112, 86, 160)) if s > 0 else np.array((134, 106, 184))
        for j in range(3):
            u, v = a + (c - a) * j / 3, a + (c - a) * (j + 1) / 3
            b.shape([(u, 10), (v, 10), (v, low + 2), (u, low + 2)], tone * r.uniform(0.92, 1.08))
            b.line([(v, 10), (v, low + 2)], (52, 36, 84), 1.5)
            for k in range(16):
                x, y = r.uniform(u + 3, v - 3), r.uniform(14, low - 40)
                b.line([(x, y), (x + r.uniform(-1, 1), y + r.uniform(20, 80))], tone * r.uniform(0.86, 1.14), 0.8)
        for y in (62, 330):
            b.shape([(a + 8, y), (c, y - 5), (c, y + 7), (a + 8, y + 4)], (46, 38, 54))
            b.dot(a + 9, y + 2, 5.5, (46, 38, 54))
            for j in range(4):
                b.dot(a + 22 + j * (c - a - 30) / 4, y + 1.5, 1.6, (120, 108, 130))
    # The cat. It has seen the swallows.
    fur, dark, pale = (196, 120, 62), (142, 78, 40), (224, 156, 94)
    x, y = 392, low + 12
    b.shape([(x - 34, y + 4), (x + 30, y + 4), (x + 40, y + 8), (x - 20, y + 9)], (140, 100, 66))
    b.shape([(x - 27, y), (x - 31, y - 14), (x - 27, y - 34), (x - 17, y - 54), (x - 9, y - 66), (x + 9, y - 66), (x + 17, y - 54), (x + 26, y - 34), (x + 30, y - 14), (x + 27, y), (x + 14, y + 4), (x - 14, y + 4)], fur)
    b.shape([(x + 4, y - 60), (x + 15, y - 54), (x + 24, y - 34), (x + 28, y - 14), (x + 25, y - 1), (x + 15, y + 1), (x + 19, y - 24)], pale)
    b.shape([(x - 15, y - 74), (x - 13, y - 86), (x - 15, y - 99), (x - 5, y - 91), (x + 5, y - 91), (x + 15, y - 99), (x + 13, y - 86), (x + 15, y - 74), (x + 9, y - 64), (x - 9, y - 64)], fur)
    b.shape([(x + 12, y - 95), (x + 6, y - 90), (x + 11, y - 86)], dark)
    b.shape([(x - 12, y - 95), (x - 6, y - 90), (x - 11, y - 86)], dark)
    for t, w in ((-90, 4), (-82, 7), (-72, 8), (-58, 11), (-46, 15), (-33, 19), (-20, 22)):
        b.line([(x - w, y + t + 3), (x, y + t), (x + w, y + t + 3)], dark, 2.3)
    b.line([(x, y - 92), (x, y - 12)], dark, 2.4)
    tail = [(x + 22, y - 2), (x + 34, y + 4), (x + 39, y + 16), (x + 34, y + 29), (x + 25, y + 33)]
    b.line(tail, fur, 8.5)
    b.dot(x + 25, y + 33, 4.2, dark)
    b.line([(x + 36, y + 7), (x + 41, y + 10)], dark, 2.2)
    b.line([(x + 35, y + 19), (x + 42, y + 21)], dark, 2.2)
    # A pot with a sprig in it on the other side.
    b.shape([(206, low + 14), (232, low + 14), (236, low - 4), (230, low - 18), (208, low - 18), (202, low - 4)], (170, 88, 56))
    b.shape([(222, low + 14), (232, low + 14), (236, low - 4), (230, low - 18), (222, low - 18)], (204, 120, 78))
    b.shape([(204, low - 23), (234, low - 23), (232, low - 16), (206, low - 16)], (188, 104, 66))
    b.line([(219, low - 22), (214, low - 44), (222, low - 66)], (60, 76, 48), 2)
    b.leaf(216, low - 38, 17, -2.6, (70, 116, 66))
    b.leaf(217, low - 46, 17, -0.5, (78, 124, 70))
    b.spray(221, low - 58, 30, 20, -1.35, LILACS, 110)
    c = painted(b.done(0.25, 0.0, 70), 71, (12, 6, 3.2, 1.8))
    # Then the painter took the thin brush and drew round it all, as one did.
    b = lined(c, [[(a + 0.0, q) for q in (4, low)] for a in (x0 - 20, x1 + 20)] + [[(x0 - 20, 4), (x1 + 20, 4)], [(x0 - 40, low + 22), (x1 + 40, low + 22)], [(x0 - 40, low), (x0 - 40, low + 44), (x1 + 40, low + 44), (x1 + 40, low)], [(x0 - 40, low), (x1 + 40, low)], [(mid - 9, top + 50), (mid - 9, low)], [(mid + 9, top + 50), (mid + 9, low)], [(x0, top + 50), (x0, low)], [(x1, top + 50), (x1, low)]]
              + [[(a + (c_ - a) * (0.5 - 0.5 * cos(q)), top + 54 - 50 * sin(q) ** 0.8) for q in np.linspace(0, pi, 26)] for a, c_ in ((x0, mid - 9), (mid + 9, x1))]
              + [[p_ for p_ in hill(y, a, f, q) if u_ < p_[0] < v_] for y, a, f, q in ((246, 11, 0.028, 0.4), (262, 9, 0.034, 2.2), (280, 7, 0.026, 4.4)) for u_, v_ in ((x0 + 32, mid - 10), (mid + 20, 452))] + [[p_ for p_ in edge(-1) if p_[0] < mid - 10]]
              + [[(x - 27, y), (x - 31, y - 14), (x - 27, y - 34), (x - 17, y - 54), (x - 9, y - 66), (x - 15, y - 74), (x - 13, y - 86), (x - 15, y - 99), (x - 5, y - 91), (x + 5, y - 91), (x + 15, y - 99), (x + 13, y - 86), (x + 15, y - 74), (x + 9, y - 66), (x + 17, y - 54), (x + 26, y - 34), (x + 30, y - 14), (x + 27, y), (x + 14, y + 4), (x - 14, y + 4), (x - 27, y)], [(330, 325), (360, 325), (354, 331), (336, 331), (330, 325)], [(348, 297), (348, 322), (366, 322), (348, 297)]], 72)
    c = b
    # It is lime paint on a wall: dull, and the wall shows in it, with the years over all of it.
    p, x, y = size(1024)
    cut = lambda f: f[:448, :640]
    c = c * 0.64 + 0.36 * c.mean(-1, keepdims=True)
    c = p.mix(c, (0.62, 0.55, 0.52), cut(np.clip(p.layers(101, (3, 9, 40)) * 0.9 - 0.20, 0.12, 0.36)))
    c = c * cut(p.lit(p.layers(1, (7, 18, 40)) * 0.5, 0.6))[..., None]
    # Hands and the backs of chairs have rubbed it along the sill, and one large piece has come off high up, with a crack from it.
    rub = np.clip((cut(y) * 1024 - 330) / 90, 0, 1) * cut(p.layers(104, (6, 30, 120), stretch=(0.6, 1.0)))
    c = p.mix(c, (0.70, 0.64, 0.56), np.clip(rub * 2.4 - 1.35, 0, 0.55))
    X, Y = cut(x) * 1024, cut(y) * 1024
    n = cut(p.layers(107, (14, 40, 110))) - 0.5
    hole = np.clip((1 - np.hypot((X - 395) / 62, (Y - 70) / 34) + n * 0.9) * 9, 0, 0.0)
    c = p.mix(c, np.array((0.66, 0.59, 0.49)) * (1 + 0.5 * n[..., None]), hole)
    edge = np.clip(hole - np.roll(hole, 2, 0), 0, 1)
    c = c * (1 - 0.55 * edge)[..., None]
    path = 395 + (Y - 90) * 0.35 + (cut(p.field(111, 9)) - 0.5) * 70 + (cut(p.field(112, 40)) - 0.5) * 12
    crack = np.clip(1.2 - np.abs(X - path) / 1.1, 0, 1) * (Y > 92) * np.clip((330 - Y) / 60, 0, 1)
    c = p.mix(c, (0.20, 0.14, 0.13), crack * 0.8)
    # What is left of it is what a brush laid on, stroke beside stroke, and it lies deep in the lime.
    lime = np.clip(cut(p.layers(118, (12, 45, 150))) * 2.2 - 1.30, 0, 0.24)
    c = p.mix(c, (0.69, 0.63, 0.58), lime)
    # Damp has come up the wall on one side, and there and along the crack it has let go in scales. Elsewhere it has only worn thin.
    spots = lambda a, b, e, h: np.exp(-(((X - a) / e) ** 2) - ((Y - b) / h) ** 2)
    weak = np.clip(spots(20, 400, 95, 75) + 0.55 * spots(430, 185, 40, 70) + 0.8 * spots(600, 20, 70, 40) + 0.80 * spots(300, 445, 240, 22), 0, 1)
    f = cut(0.72 * p.layers(119, (15, 34)) + 0.28 * p.layers(120, (70, 150)))
    gone = np.clip((f - 0.80 + 0.235 * weak) * 13, 0, 1)
    # Each pull of the brush left less behind it than it began with.
    dry = cut(p.layers(127, (16, 50, 140), stretch=(0.5, 1.0)))
    c = p.mix(c, (0.655, 0.615, 0.615), np.clip((dry - 0.60 + 0.10 * weak) * 4, 0, 0.13))
    bare = np.array((0.665, 0.615, 0.625)) * (0.93 + 0.20 * (cut(p.layers(125, (20, 90, 240))) - 0.5))[..., None]
    c = p.mix(c, bare, gone * 0.86)
    # What still holds stands up a little round the bare places: light below them and dark above.
    step = np.roll(gone, 1, 0) + np.roll(gone, 1, 1) - np.roll(gone, -1, 0) - np.roll(gone, -1, 1)
    return c * (1 + 0.03 * step)[..., None]


def head():
    """The board at the head of the bed: two birds and a branch, on ochre."""
    b = Board(384, 144, (190, 148, 92), 8)
    r = b.r
    for k in range(140):
        x, y = r.uniform(0, 384), r.uniform(0, 144)
        b.line([(x, y), (x + r.uniform(20, 90), y + r.uniform(-0.6, 0.6))], np.array((184, 142, 88)) * r.uniform(0.88, 1.10), 1.2)
    for y in (6, 138):
        b.line([(0, y), (384, y)], (96, 62, 124), 5)
    b.line([(192, 132), (190, 96), (194, 62), (192, 30)], (84, 64, 46), 3)
    for s in (-1, 1):
        pts = [(192 + s * d, 108 + e) for d, e in ((0, 0), (40, -8), (78, 8), (118, -4), (156, 4))]
        b.line(pts, (84, 64, 46), 2.6)
        for (x, y), q in zip(pts[1:], (-0.9, 0.9, -0.8, -0.5)):
            turn = q if s > 0 else pi - q
            b.leaf(x, y, 26, turn + 0.5 * s, (74, 112, 64))
            b.leaf(x - s * 12, y, 23, -turn * 0.9 if s > 0 else pi + q, (64, 100, 60))
            b.spray(x, y, 40, 27, turn, LILACS, 170)
        # A bird that looks to the middle.
        x, y = 192 + s * 62, 62
        b.shape([(x + s * 30, y - 2), (x + s * 62, y + 7), (x + s * 60, y + 15), (x + s * 24, y + 10)], (52, 46, 84))
        b.shape([(x - s * 27, y - 12), (x - s * 19, y - 21), (x - s * 7, y - 20), (x + s * 6, y - 10), (x + s * 30, y - 3), (x + s * 26, y + 9), (x + s * 6, y + 17), (x - s * 12, y + 13), (x - s * 21, y + 1)], (70, 84, 146))
        b.shape([(x - s * 24, y - 4), (x - s * 10, y - 4), (x + s * 8, y + 12), (x + s * 4, y + 17), (x - s * 12, y + 13), (x - s * 20, y + 2)], (222, 176, 148))
        b.shape([(x - s * 2, y - 8), (x + s * 34, y + 3), (x + s * 14, y + 9), (x - s * 1, y + 3)], (48, 56, 110))
        b.shape([(x - s * 26, y - 14), (x - s * 36, y - 10), (x - s * 25, y - 9)], (70, 50, 30))
        b.dot(x - s * 18, y - 14, 1.7, (20, 16, 20))
        b.line([(x - s * 2, y + 16), (x - s * 3, y + 27)], (70, 50, 40), 1.2)
        b.line([(x + s * 5, y + 16), (x + s * 5, y + 27)], (70, 50, 40), 1.2)
    b.spray(192, 64, 48, 32, -pi / 2, LILACS, 230)
    b.leaf(192, 76, 28, 0.35, (74, 112, 64))
    b.leaf(192, 76, 28, pi - 0.35, (64, 100, 60))
    c = painted(b.done(0.5, 0.0, 120), 121, (9, 5, 2.6))
    return worn(c * 0.66 + 0.26 * c.mean(-1, keepdims=True), 140, (0.40, 0.315, 0.235), 0.11)


def fleece():
    """Raw wool from above: staple beside staple, each of them crimped, light at its tip and grey with grease where it goes in."""
    b = Board(384, 160, (134, 118, 92), 9)
    r = b.r
    p, x, y = size(1024)
    lie = p.layers(330, (3, 7)) * 9
    for k in range(3200):
        u, v = r.uniform(-8, 392), r.uniform(-8, 168)
        q = lie[int(np.clip(v, 0, 159)), int(np.clip(u, 0, 383))] + r.normal(0, 0.55)
        l, w, wave, t0 = r.uniform(12, 26), r.uniform(1.8, 3.8), r.uniform(1.0, 2.0), r.uniform(0, 6)
        tone = np.array((206, 188, 152)) * (0.60 + 0.42 * (k / 3200) ** 0.6 * r.uniform(0.75, 1.1))
        curl = r.uniform(-0.05, 0.05)
        for j in range(5):
            e = (j - 2) / 2
            way = []
            for t in np.linspace(0, 1, 12):
                a, d = t * l, e * w * (1 - 0.75 * t) + wave * 0.5 * sin(t * l * 0.85 + t0)
                h = q + curl * a
                way.append((u + a * cos(h) - d * sin(h), v + a * sin(h) + d * cos(h)))
            b.line(way, tone * (1.10 - 0.30 * abs(e) + 0.06 * (j % 2)) * r.uniform(0.93, 1.07), 0.75)
    c = b.done(0.1, 0.0, 3)
    dirt = p.layers(331, (4, 9, 20))[:160, :384]
    return p.mix(c, c * np.array((0.66, 0.58, 0.46)), np.clip(dirt * 1.6 - 0.5, 0, 0.8))


# The lilac wash as it lies on the walls, for what is painted on it lets it through.
GROUND = tuple(int(255 * v ** (1 / 2.2)) for v in (0.54, 0.495, 0.71))


def spray_(name):
    """A cluster of lilac on the wall, as a hand does it that has many to do: dab by dab with a round brush, the dark ones first, in three colours from three pots."""
    w, h = CELLS[name][2:]
    k = int(name[-1])
    b = Board(w, h, GROUND, 40 + k)
    r = b.r
    b.line([(w / 2, h - 2), (w / 2 + 3, h * 0.6), (w / 2, h * 0.2)], (92, 96, 74), 3.0)
    half = lambda t: w * 0.46 * sin(pi * min(1, t * 0.84 + 0.13)) ** 0.75 * (1 - 0.42 * t)
    for tone, many, size_, in_ in (((110, 86, 154), 120, (7.5, 10.5), 1.0), ((144, 114, 186), 95, (6.5, 9.0), 0.92), ((188, 166, 220), 46, (4.0, 6.5), 0.75)):
        for j in range(many):
            t = r.uniform(0, 1) ** 0.9
            q = r.uniform(-1, 1)
            e = r.uniform(*size_) * (1 - 0.35 * t)
            b.dot(w / 2 + q * in_ * half(t) + (-3 if size_[0] < 5 else 0), h - 16 - t * (h - 34), e, np.array(tone) * r.uniform(0.93, 1.07))
    c = b.done(1.0, 0.05, 41 + k)
    p, x, y = size(1024)
    off = np.clip((p.layers(440 + k, (9, 26, 80, 200))[:h, :w] - (0.58, 0.51)[k]) * 7, 0.30, (0.84, 0.93)[k])
    return p.mix(c, np.array(GROUND) / 255, off)


def leaf_(name):
    """A leaf in two strokes of a broad brush, the one from the lighter pot, and a vein along the middle. The later ones are more worn."""
    w, h = CELLS[name][2:]
    k = int(name[-1])
    green = np.array(((100, 118, 86), (108, 124, 92), (116, 126, 102), (126, 130, 108))[k])
    b = Board(w, h, tuple(int(v) for v in green * 0.91), 50 + k)
    r = b.r
    b.shape([(0, 0), (w, 0), (w, h / 2), (0, h / 2)], green * 1.06)
    for s in (-1, 1):
        # The hairs of the brush, along the stroke.
        for j in range(13):
            v = h / 2 + s * (j + 0.5) / 13 * h / 2
            bend_ = lambda q: h / 2 + (v - h / 2) * sin(pi * min(1, 0.12 + 0.86 * q)) ** 0.8
            base = green * (1.06 if s < 0 else 0.91) * r.uniform(0.90, 1.11)
            b.line([(w * q, bend_(q)) for q in (0, 0.15, 0.3, 0.5, 0.7, 0.88, 1.0)], base, r.uniform(1.5, 3.2))
    b.line([(0, h / 2), (w * 0.5, h / 2 + 1), (w * 0.95, h / 2)], green * 0.70, 2.4)
    c = b.done(0.8, 0.14, 51 + k)
    p, x, y = size(1024)
    off = np.clip((p.layers(450 + k, (10, 30, 80, 200), stretch=(0.4, 1.0))[:h, :w] - (0.68, 0.58, 0.51, 0.44)[k]) * 6, 0.34, (0.72, 0.82, 0.88, 0.92)[k])
    return p.mix(c, np.array(GROUND) / 255, off)


def cut(c, name):
    w, h = CELLS[name][2:]
    return c[:h, :w]


def slip():
    """Parchment with no word on it, and dabs of colour that somebody has tried."""
    p, x, y = size(256)
    c = p.mix((0.80, 0.72, 0.56), (0.66, 0.56, 0.40), p.layers(300, (4, 12, 40)))
    return cut(c, "slip")


def moss():
    """The lichen that the colour is made of: grey-green crumbs, heaped."""
    p, x, y = size(256)
    f = p.layers(310, (26, 50, 90))
    c = p.mix((0.20, 0.21, 0.16), (0.74, 0.76, 0.62), f**1.5) * p.lit(f, 0.9)[..., None]
    return cut(grey(c), "moss")


def cheese():
    p, x, y = size(256)
    c = p.mix((0.78, 0.66, 0.42), (0.90, 0.80, 0.56), p.layers(320, (10, 40)))
    return cut(p.mix(c, (0.50, 0.38, 0.2), specks(256, 325, 34, (1.0, 4.0)) * 0.8), "cheese")


def iron():
    p, x, y = size(256)
    grain = p.layers(330, (6, 20, 70))
    c = p.mix((0.50, 0.50, 0.51), (0.72, 0.71, 0.70), grain) * p.lit(p.layers(334, (9, 26)), 0.34)[..., None]
    return grey(p.mix(c, (0.66, 0.46, 0.34), np.clip(p.layers(338, (5, 18, 60)) * 2.4 - 1.5, 0, 0.28)))


def glaze():
    """Clay from the wheel: the rings that the fingers left, far apart and shallow, and here and there a pore or a dark grain."""
    p, x, y = size(256)
    ring = np.interp(y.ravel() * 256, np.arange(257), np.random.default_rng(341).normal(0, 1, 257)).reshape(y.shape)
    wide = sum(np.roll(ring, k, 0) for k in range(-3, 4)) / 7
    soft = lambda seed, n: 0.5 + 0.5 * np.sin(2 * pi * (x * n + y * (n // 2) + seed * 0.37)) * np.cos(2 * pi * (y * n - x * (n // 2) + seed * 0.61))
    c = 0.70 + 0.016 * wide + 0.010 * ring + 0.035 * (soft(1, 1) - 0.5) + 0.03 * (soft(2, 2) - 0.5)
    c = np.stack([c, c * 0.99, c * 0.97], -1)
    c = p.mix(c, (0.90, 0.89, 0.86), specks(256, 347, 40, (0.8, 1.8)) * 0.22)
    return grey(p.mix(c, (0.34, 0.26, 0.20), specks(256, 348, 60, (0.6, 1.6)) * 0.5))


def pot():
    """Half of a pot, from its foot to its lip: bare clay, and on it a glaze that somebody dipped it in with the mouth down, and that ran."""
    w, h = CELLS["pot"][2:]
    p, x, y = size(512)
    cut = lambda f: f[:h, :w]
    X, Y = np.mgrid[0:h, 0:w][::-1].astype(float)
    r = np.random.default_rng(77)
    up = h - Y
    ring = np.interp(Y[:, 0], np.arange(h), np.convolve(r.normal(0, 1, h + 8), np.ones(9) / 9, "same")[:h])[:, None]
    fine = np.interp(Y[:, 0], np.arange(h), r.normal(0, 1, h))[:, None]
    cloud = cut(p.layers(700, (5, 11, 30))) - 0.5
    grit = cut(p.layers(701, (90, 200))) - 0.5
    clay = np.array((0.62, 0.47, 0.35)) * (1 + 0.13 * ring + 0.014 * fine + 0.18 * cloud + 0.10 * grit)[..., None]
    # Smoke of the kiln, and what many floors have left on the foot.
    clay = clay * (1 - 0.42 * np.clip(1 - up / 46, 0, 1) - 0.20 * np.clip(cloud * 5 - 0.3, 0, 1))[..., None]
    low = h * 0.40 + 11 * np.sin(X / 31 + 0.7) + 7 * np.sin(X / 13 + 2.0) + 16 * cloud
    runs = np.full((h, w), 1e9)
    for at, wide, long in ((22, 6, 40), (52, 10, 88), (66, 5, 26), (118, 8, 120), (171, 13, 52), (186, 6, 84)):
        bow = at + 2.5 * np.sin(Y / 37 + at)
        foot = h * 0.40 - long
        half = wide * (0.62 + 0.38 * np.clip((foot + 26 - up) / 26 + 0.4, 0, 1))
        d = np.hypot(np.maximum(np.abs(X - bow) - 0, 0) / half, np.clip((foot + wide - up) / wide, 0, None))
        runs = np.minimum(runs, np.where(up > foot, d, 9.0))
    over = np.maximum(np.clip((up - low) / 7 + 0.5, 0, 1), np.clip((1.08 - runs) * 4, 0, 1))
    thick = np.maximum(np.clip((up - low) / 26, 0, 1) * 0.55, np.clip(1 - runs**2, 0, 1) * np.clip(1 - (up - low) / 34, 0, 1)) * over
    # Thin on the ridges, where it has gone brown, and green and nearly black where it stands.
    glass = p.mix(np.ones((h, w, 3)) * np.array((0.57, 0.45, 0.27)), np.array((0.43, 0.42, 0.26)), np.clip(0.50 + 0.25 * ring + 1.5 * cloud + 0.5 * thick, 0, 1))
    glass = glass * (1 - 0.26 * thick + 0.016 * fine + 0.05 * ring + 0.10 * grit)[..., None]
    craze = cut(p.layers(702, (24, 60)))
    glass = p.mix(glass, np.array((0.24, 0.20, 0.10)), np.clip(1 - np.abs(craze - 0.5) / 0.012, 0, 1) * 0.30)
    dots = specks(512, 703, 120, (0.7, 2.0))[:h, :w]
    glass = p.mix(glass, np.array((0.20, 0.13, 0.07)), dots * 0.55)
    # Light that stands in it, broken by the rings.
    for at, wide, much in ((62, 7, 0.34), (74, 3, 0.20), (176, 5, 0.22)):
        shine = np.exp(-(((X - at - 4 * np.sin(Y / 60)) / wide) ** 2)) * np.clip((up - low - 14) / 40, 0, 1) * np.clip(0.75 + 0.45 * ring + 2.0 * cloud, 0, 1)
        glass = p.mix(glass, np.array((0.93, 0.90, 0.76)), np.clip(shine * much, 0, 1))
    c = clay * (1 - over[..., None]) + glass * over[..., None]
    gy, gx = np.gradient(over + 0.9 * thick)
    c = c * (1 + np.clip((gx * 0.7 - gy) * -1.6, -0.34, 0.42))[..., None]
    # Chips, with an edge that catches the light.
    for a, b, q in ((38, 24, 9), (150, 9, 7), (205, 262, 6), (92, 318, 5)):
        d = np.hypot((X - a) / 1.3, Y - b) / q + 1.5 * grit + 0.9 * cloud
        c = p.mix(c, np.array((0.30, 0.22, 0.14)), np.clip((1.28 - d) * 6, 0, 1))
        c = p.mix(c, np.array((0.73, 0.58, 0.45)) * (1 + 0.3 * grit[..., None]), np.clip((1.0 - d) * 6, 0, 1))
    return np.clip(c, 0.02, 1)


def wicker():
    """Willow round its stakes, in front and behind by turns."""
    p, x, y = size(256)
    rows, stakes = 24, 6
    yy = y * rows + (p.field(350, 4) - 0.5) * 0.9
    row = np.floor(yy).astype(int) % rows
    r = np.random.default_rng(4)
    wave = np.sin(pi * (x * stakes + (row % 2))) * 0.9
    out = 0.5 + 0.5 * wave
    round_ = np.sqrt(np.clip(1 - (2 * (yy % 1) - 1) ** 2, 0, 1))
    tone = r.uniform(0.62, 1.15, rows)[row]
    bark = p.field(352, 50, 1.0, (9.0, 1.0))
    v = (0.10 + 0.90 * round_) * (0.30 + 0.70 * out**0.7) * tone * (0.70 + 0.55 * bark)
    warm = r.uniform(0.88, 1.0, rows)[row]
    return grey(np.stack([v, v * 0.95 * warm, v * 0.88 * warm**2], -1) * 0.9)


def leather():
    p, x, y = size(256)
    crease = np.abs(p.layers(360, (5, 16)) - 0.5) * 2
    c = p.mix((0.60, 0.55, 0.49), (0.75, 0.70, 0.64), p.layers(362, (3, 9, 26))) * p.lit(p.layers(366, (60, 110)), 0.11)[..., None]
    c = p.mix(c, (0.90, 0.84, 0.74), np.clip(p.layers(368, (4, 14)) * 2 - 1.3, 0, 0.15))
    return grey(c * np.clip(0.84 + crease * 1.3, 0, 1)[..., None])


def rush():
    """Rushes plaited five and five into narrow bands, and the bands sewn side by side."""
    p, x, y = size(256)
    bands, turns = 4, 9
    a = x * bands
    band = np.floor(a).astype(int)
    t = a % 1
    half = np.where(t < 0.5, 0, 1)
    out = np.abs(t - 0.5) * 2
    up = (y * turns * 1.0 + band * 0.37 + half * 0.5 - out * 0.62 + (p.field(370, 5) - 0.5) * 0.25) % turns
    k = np.floor(up).astype(int)
    f = up % 1
    round_ = np.clip(1 - (2 * f - 1) ** 2, 0, 1) ** 0.42
    fibre = np.random.default_rng(7).normal(0, 1, 4096)[((f * 11 + k * 31 + half * 97 + band * 211).astype(int)) % 4096]
    tone = np.random.default_rng(8).uniform(0.82, 1.12, 4096)[(k + half * 50 + band * 100) % 4096]
    under = np.clip(out * 5.5, 0.35, 1) * np.clip((1 - out) * 7, 0.30, 1)
    v = (0.56 + 0.44 * round_) * (0.45 + 0.55 * under) * tone * (1 + 0.075 * fibre)
    return grey(np.stack([v, v * 0.96, v * 0.84], -1))


def yarn():
    """Threads side by side, each of two plies, along the height of the picture."""
    p, x, y = size(256)
    n = 26
    a = x * n + (p.field(380, 5, 1.0, (1.0, 3.3)) - 0.5) * 0.9
    k = np.floor(a).astype(int) % n
    t = a % 1
    round_ = np.sqrt(np.clip(1 - (2 * t - 1) ** 2, 0, 1))
    off = np.random.default_rng(9).uniform(0, 1, n)[k]
    ply = 0.5 + 0.5 * np.sin(2 * pi * (y * 44 + off + t * 0.9))
    tone = np.random.default_rng(10).uniform(0.78, 1.15, n)[k]
    v = (0.42 + 0.58 * round_) * (0.80 + 0.20 * ply) * tone + 0.10 * (p.layers(383, (80, 120)) - 0.5)
    return grey(np.stack([v, v, v], -1))


def paint_():
    """A coat of paint or of wash, all of it nearly one colour."""
    p, x, y = size(256)
    r = np.random.default_rng(391)
    grain = r.normal(0, 1, (256, 256))
    grain = sum(np.roll(np.roll(grain, a, 0), b, 1) for a in (-1, 0, 1) for b in (-1, 0, 1)) / 9
    v = 0.66 + 0.035 * grain
    return grey(np.stack([v, v, v], -1))


def crust():
    p, x, y = size(256)
    crack = np.abs(p.field(400, 5) - 0.5) * 2
    c = p.mix((0.52, 0.46, 0.38), (0.92, 0.88, 0.80), p.layers(402, (6, 25, 70))) * p.lit(p.layers(405, (16, 50)), 0.3)[..., None]
    c = p.mix(c, (0.34, 0.27, 0.20), specks(256, 407, 130, (0.9, 2.6)) * 0.6)
    return grey(c * np.clip(0.72 + crack * 2.4, 0, 1)[..., None])


def cord():
    """Laid rope, along the width of the picture."""
    p, x, y = size(1024)
    x, y = x[:64], y[:64] * 16
    lay = (x * 46 + y * 1.6) % 1
    v = np.sqrt(np.clip(1 - (2 * lay - 1) ** 2, 0, 1)) * 0.75 + 0.25
    v = v * (0.85 + 0.3 * p.field(410, 200, 1.0, (3.3, 1.0))[:64])
    return grey(np.stack([v, v * 0.97, v * 0.90], -1))


# ------------------------------------------------------------------------------------------------- the holes in the lime
def torn(name):
    """How far into a hole each pixel of its picture lies, in something like pixels: under nothing is the lime that is still there."""
    p, x, y = size(1024)
    w, h = CELLS[name][2:]
    k = int(name[4:])
    cut = lambda f: f[:h, :w]
    X, Y = np.mgrid[0:h, 0:w][::-1]
    r = np.random.default_rng(k)
    n = cut(p.layers(500 + 20 * k, (7, 16, 36, 90))) - 0.5
    # Two or three places that have run together, never one round one.
    s = np.full((h, w), -9.0)
    for j in range(3):
        a, b = (0.5 + (j - 1) * 0.20 * (w > h) + r.uniform(-0.06, 0.06)) * w, (0.5 + (j - 1) * 0.20 * (h > w) + r.uniform(-0.08, 0.08)) * h
        s = np.maximum(s, 1 - np.hypot((X - a) / (w * r.uniform(0.17, 0.27)), (Y - b) / (h * r.uniform(0.17, 0.30))))
    s = s + n * 1.25
    edge = np.minimum(np.minimum(X, w - 1 - X), np.minimum(Y, h - 1 - Y))
    return np.minimum(s, (edge - 8) / 30) * min(w, h) * 0.2


def hole(name):
    """Where the lime has come off: the edges of its coats, the older and yellower ones first, under them the clay with its straw and its cracks, and in
    the deepest place the withies that hold it all. The light comes from above, and so the edge over the hole has its shadow in it."""
    p, x, y = size(1024)
    k = int(name[4:])
    w, h = CELLS[name][2:]
    cut = lambda f: f[:h, :w]
    s = torn(name)
    X, Y = np.mgrid[0:h, 0:w][::-1]
    f = lambda seed, *sizes: cut(p.layers(500 + 20 * k + seed, sizes)) - 0.5
    # How deep it is, in pixels, and the colour of what lies there.
    step = np.clip(0.5 + f(6, 14, 40, 120) * 2.2, 0, 1)
    lime, cream = np.clip(s / 2.0, 0, 1), np.clip((s - 2 - 15 * step - 20 * (k in (3, 8))) / 2.5, 0, 1)
    daub = f(9, 9, 22, 50, 130) * 8 + f(13, 90, 200) * 1.2
    crack = np.zeros((h, w))
    r = np.random.default_rng(90 + k)
    # The clay has dried in pieces.
    g = np.stack([r.uniform(0, w, 40 + w * h // 5200), r.uniform(0, h, 40 + w * h // 5200)], 1)
    px, py = X + f(3, 40, 90) * 26, Y + f(4, 40, 90) * 26
    d = np.partition(np.stack([np.hypot(px - a, py - b) for a, b in g]), 1, 0)[:2]
    crack = np.clip(1 - (d[1] - d[0]) / 2.4, 0, 1) * np.clip(0.2 + f(5, 6, 20) * 3.0, 0, 1)
    high = -4.5 * lime - 7.0 * cream + cream * daub - 4.0 * crack * cream
    c = p.mix((0.47, 0.415, 0.455), (0.58, 0.53, 0.56), 0.5 + f(7, 20, 70))
    c = p.mix(c, (0.52, 0.46, 0.40), np.clip(f(8, 9, 30, 90) * 3.2 - 0.3, 0, 0.7))
    earth = p.mix((0.47, 0.405, 0.335), (0.60, 0.53, 0.455), np.clip(0.5 + f(10, 7, 24, 90) * 2.2, 0, 1))
    earth = earth * (1 - 0.42 * crack)[..., None]
    c = p.mix(c, earth, cream)
    # Where the clay has gone too one sees what it was thrown on: split withies round the stakes.
    deep = np.clip((s - 27 - 30 * (0.5 + f(11, 8, 20))) / 3, 0, 1) * (k in (1, 4, 8))
    row = (Y + f(12, 6, 16) * 22) / 21.0 + k
    i = np.floor(row).astype(int) % 40
    t = row % 1
    stake = np.cos(pi * ((X + 40) / 62 + i % 2))
    rod = np.sqrt(np.clip(1 - (2 * t - 1) ** 2 * 1.25, 0, 1)) * (0.75 + 0.25 * stake)
    tone = r.uniform(0.6, 1.1, 40)[i]
    bark = cut(p.field(500 + 20 * k + 15, 90, 1.0, (9.0, 1.0)))
    c = p.mix(c, np.array((0.49, 0.415, 0.33)) * (tone * (0.72 + 0.55 * bark) * (0.45 + 0.55 * rod))[..., None], deep)
    high = high - deep * (7 - 7 * rod)
    # Straws stick out of the clay, short ones, whichever way the hand went.
    for _ in range(int(w * h / 1100)):
        a, b, q, l = r.uniform(0, w), r.uniform(0, h), r.normal(0, 0.8), r.uniform(6, 26)
        n = np.linspace(0, l, int(l * 1.5))
        bow = r.uniform(-0.02, 0.02)
        u, v = (a + n * np.cos(q + bow * n)).astype(int), (b + n * np.sin(q + bow * n)).astype(int)
        ok = (u >= 0) & (v >= 0) & (u < w) & (v < h - 1)
        u, v = u[ok], v[ok]
        ok = cream[v, u] > 0.9
        u, v = u[ok], v[ok]
        c[v, u] = np.array((0.60, 0.52, 0.40)) * r.uniform(0.6, 1.0)
        high[v, u] += 1.6
    up = np.roll(high, 1, 0)
    side = np.roll(high, 1, 1)
    shade = np.clip(1 + 0.11 * (high - up) + 0.05 * (high - side), 0.45, 1.24)
    dark = np.zeros((h, w))
    for n in range(1, 15):
        over = np.vstack([np.repeat(high[:1], n, 0), high[:-n]])
        dark = np.maximum(dark, np.clip((over - high - n * 0.62) / 3.5, 0, 1))
    c = c * (shade * (1 - 0.42 * dark))[..., None]
    return np.clip(c, 0, 1)


def ktx2(p, rgb):
    """As `ktx2` of paint.py, for a picture that is wider than it is high."""
    from struct import pack

    import zstandard

    level = np.dstack([np.clip(rgb, 0, 1) ** 2.2, np.ones(rgb.shape[:2])])
    blobs = []
    while True:
        out = level.copy()
        out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        blobs.append((zstandard.ZstdCompressor(level=19).compress(raw), len(raw)))
        if max(level.shape[:2]) == 1:
            break
        if level.shape[0] > 1:
            level = (level[0::2] + level[1::2]) / 2
        if level.shape[1] > 1:
            level = (level[:, 0::2] + level[:, 1::2]) / 2
    square = p.ktx2(np.zeros((p.N, p.N, 3)))
    # What is between the index and the pixels is the same whatever the size is.
    dfd_at, dfd_long = np.frombuffer(square[48:56], "<u4")
    dfd = square[dfd_at:dfd_at + dfd_long]
    after = 80 + 24 * len(blobs)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, rgb.shape[1], rgb.shape[0], 0, 0, 1, len(blobs), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(blobs):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


def lilart():
    out = np.zeros((SIDE[1], SIDE[0], 3))
    makers = dict(window=window, head=head, fleece=fleece, slip=slip, moss=moss, cheese=cheese, iron=iron, glaze=glaze, pot=pot, wicker=wicker, leather=leather, rush=rush, yarn=yarn, paint=paint_, crust=crust, cord=cord, **{name: partial(hole, name) for name in CELLS if name.startswith("hole")}, **{name: partial(spray_, name) for name in ("spray0", "spray1")}, **{name: partial(leaf_, name) for name in ("leaf0", "leaf1", "leaf2", "leaf3")})
    for name, (x, y, w, h) in CELLS.items():
        out[y:y + h, x:x + w] = np.clip(makers[name](), 0, 1)
    return out


ALL = (lilwall, lilwool, lillin, lilart)

if __name__ == "__main__":
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument("--png", type=Path)
    a.add_argument("--only")
    a = a.parse_args()
    for make in ALL:
        if a.only not in (None, make.__name__):
            continue
        rgb = np.clip(make(), 0, 1)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        p, *_ = size(rgb.shape[0])
        data = p.ktx2(rgb) if rgb.shape[0] == rgb.shape[1] else ktx2(p, rgb)
        (p.OUT / f"ox_{make.__name__}.ktx2").write_bytes(data)
        print(f"ox_{make.__name__}", "gives back", (rgb**2.2).mean((0, 1)).round(3), f"{len(data) / 1e6:.1f} MB")
