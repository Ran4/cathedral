"""Paint the four pictures of the dancing floor of the Hungry Ox.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_dance.py [--png DIRECTORY]

writes ox_daboard.ktx2, ox_dabeam.ktx2, ox_dalime.ktx2 and ox_dastuff.ktx2 to assets/textures, each 1024 by 1024.

* `daboard` is a floor: seven old boards side by side, two metres long, which repeats both ways.
* `dabeam` is oak hewn with an adze, two metres each way, for posts, girders and joists.
* `dalime` is lime that somebody brushed on by hand, three metres each way.
* `dastuff` has a painted cloth in its upper half, and below it eight small grounds of 256 by 256 that `the_dance.py` lays on
  everything else: wool, linen, glaze, turned wood, hide, iron, leaf and wax. Those are grey, so that the brush is the colour.
"""
import argparse
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402

M = 1024
SCREEN = lambda c: np.clip(c, 0, 1) ** (1 / 2.2)


def size(n):
    """The functions of paint.py make pictures of this size."""
    paint.N = n
    paint.Y, paint.X = np.mgrid[0:n, 0:n] / n


# ------------------------------------------------------------------------------------------------------------ the floor
BOARDS = 7


def lines(seed, wide, long):
    """The grain of a board that was sawn along: lines from end to end that sway together and never cross. Fine, broad, and dark ones."""
    r = np.random.default_rng(seed)
    y, x = np.mgrid[0:long, 0:wide]
    t = y / long
    sway = sum(r.uniform(1.5, 5.0) / k * np.sin(2 * pi * (k * t + r.uniform())) for k in range(1, 5))
    lean = sum(r.uniform(0.02, 0.06) / k * np.sin(2 * pi * (k * t + r.uniform())) for k in range(1, 4))
    at, knots = x + sway + (x - wide / 2) * lean, np.zeros((long, wide))
    for _ in range(int(r.integers(0, 3))):  # The grain parts before a knot and closes behind it.
        kx, ky, kr = r.uniform(0.2, 0.8) * wide, r.uniform(0, 1) * long, r.uniform(4.0, 8.5)
        dx, dy = at - kx, (y - ky + long / 2) % long - long / 2
        push = kr * 1.5 * np.exp(-((dy / (kr * 3.2)) ** 2))
        at = kx + np.sign(dx) * np.maximum(0, np.abs(dx) - push * np.exp(-((np.abs(dx) - push).clip(0) / (kr * 4)) ** 2))
        q = np.hypot((x - kx) / kr, dy / (kr * 1.3)) + 0.07 * np.sin(2 * np.arctan2(dy, x - kx) + kx) + 0.05 * np.sin(3 * np.arctan2(dy, x - kx) + ky)
        knots = np.maximum(knots, np.clip((1.12 - q) * 5, 0, 1) * (0.62 + 0.20 * np.cos(q * 13) + 0.25 * np.exp(-((q - 1) / 0.14) ** 2)))
    at = at + 40

    def row(step):
        n = int((wide + 90) / step) + 4
        v = r.uniform(0, 1, n)
        e = at / step
        i = np.floor(e).astype(int)
        f = e - i
        f = f * f * (3 - 2 * f)
        return v[i] * (1 - f) + v[i + 1] * f

    strong = lambda k: 0.65 + 0.35 * np.sin(2 * pi * (k * t + r.uniform()) + x * r.uniform(-0.05, 0.05))
    fine = 0.5 + (0.6 * row(1.6) + 0.4 * row(3.1) - 0.5) * strong(2)
    broad = 0.5 + (0.5 * row(7.0) + 0.5 * row(19.0) - 0.5) * strong(1) * 1.4
    # Where the saw came near the heart the lines close in long arches.
    arch = np.hypot((x - wide * (0.5 + 0.25 * r.uniform(-1, 1)) - sway * 2) / wide, 0.38 * ((t + r.uniform()) % 1 - 0.5)) * r.uniform(30, 44)
    arch = (0.5 + 0.5 * np.cos(2 * pi * (arch % 1) ** 1.6)) * r.choice((0.0, 0.35, 0.6))
    return fine, np.clip(broad, 0, 1), np.clip(row(2.4) ** 3 * strong(3) * 1.2, 0, 1), arch, knots


def boards():
    size(M)
    across = M / BOARDS
    out = np.zeros((M, M, 3))
    high = np.zeros((M, M))
    fibre, streak, pores = (np.zeros((M, M)) for _ in range(3))
    fleck = 0.65 * paint.field(303, 210, 1.5, (0.8, 10.0)) + 0.35 * paint.field(306, 120, 1.3, (0.8, 4.0))
    cloud = paint.layers(304, (3, 9, 30), stretch=(1.0, 2.0))
    rub = paint.layers(305, (5, 16, 50), stretch=(1.0, 3.0))
    r = np.random.default_rng(17)
    for j in range(BOARDS):
        x0, x1 = round(j * across), round((j + 1) * across)
        part = (slice(None), slice(x0, x1))
        fibre[part], streak[part], pores[part], grain, knots = lines(500 + j, x1 - x0, M)
        warm = r.uniform(0, 1)
        soft = mixed((0.33, 0.245, 0.165), (0.345, 0.27, 0.19), warm)
        hard = mixed((0.205, 0.140, 0.088), (0.225, 0.162, 0.108), warm)
        t = np.clip(0.30 + 0.55 * grain * (0.5 + 0.5 * streak[part]) + 0.62 * (fibre[part] - 0.5) + 0.62 * (streak[part] - 0.5), 0, 1)
        c = paint.mix(soft, hard, t) * r.uniform(0.94, 1.06)
        c = paint.mix(c, (0.105, 0.060, 0.034), knots * 0.80)
        c *= (1 - 0.34 * np.clip(pores[part] * 2.6 - 1.75, 0, 1))[..., None]
        c *= (0.90 + 0.20 * fleck[part])[..., None]
        out[part] = c
        high[part] = 0.5 * (1 - t) + 0.35 * fibre[part] - 0.3 * knots
        # Its edges are rounded by feet, and dirt lies along them.
        a = np.minimum(np.arange(x1 - x0) + 0.5, x1 - x0 - np.arange(x1 - x0) - 0.5)[None, :] + (streak[part] - 0.5) * 3
        much = 0.45 + 0.75 * paint.field(320 + j, 5, 1.2)[:, :1]  # Dirt fills a seam here, and there the feet have rounded it.
        edge = np.clip(1 - a / (4.0 + 6.0 * much), 0, 1) ** 1.5
        out[part] *= (1 - 0.82 * np.clip(much, 0, 1) * edge)[..., None]
    # Cracks that follow the grain.
    for _ in range(46):
        j, y, long = int(r.integers(BOARDS)), r.uniform(0, M), r.uniform(50, 330)
        x = (j + r.uniform(0.08, 0.92)) * across
        n = int(long)
        drift = np.cumsum(r.normal(0, 0.10, n))
        for k in range(n):
            w = (1 - abs(2 * k / n - 1)) ** 0.5 * r.uniform(0.7, 1.0)
            px, py = (x + drift[k]) % M, int(y + k) % M
            i, f = int(px), px % 1
            out[py, i] *= 1 - 0.78 * w * (1 - f)
            out[py, (i + 1) % M] *= 1 - 0.78 * w * f
    # Where it is trodden it is pale and smooth, and the hard rings stand over the soft ones.
    out *= paint.lit(high, 0.30)[..., None]
    pale = np.clip(rub * 1.9 - 0.62, 0, 1) * (0.55 + 0.45 * high / high.max())
    out = paint.mix(out, out.mean(2, keepdims=True) * np.array([1.20, 1.02, 0.82]) * 1.30, pale * 0.40)
    out *= (0.88 + 0.24 * cloud)[..., None]
    # Scrapes of heels and bench legs, dents, and rings of ale.
    mark = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(mark)
    for _ in range(60):
        x, y, a, l = r.uniform(0, M), r.uniform(0, M), r.uniform(0, 2 * pi), r.uniform(8, 75)
        bend, tone = r.uniform(-0.8, 0.8), int(r.uniform(30, 120))
        p = [(x + l * (s - 0.5) * cos(a + bend * s), y + l * (s - 0.5) * sin(a + bend * s)) for s in np.linspace(0, 1, 9)]
        for ox in (-M, 0, M):
            for oy in (-M, 0, M):
                draw.line([(u + ox, v + oy) for u, v in p], fill=tone, width=int(r.integers(1, 3)))
    light = np.asarray(mark, float) / 255
    out = out * (1 + 0.55 * light)[..., None]
    dents = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(dents)
    for _ in range(130):
        x, y, s = r.uniform(4, M - 4), r.uniform(4, M - 4), r.uniform(0.7, 2.6)
        draw.ellipse((x - s, y - s * r.uniform(0.6, 1.3), x + s, y + s), fill=int(r.uniform(60, 190)))
    out *= (1 - 0.62 * np.asarray(dents, float) / 255)[..., None]
    return np.clip(out * 1.5, 0, 1)


mixed = lambda a, b, t: np.asarray(a) * (1 - t) + np.asarray(b) * t


# ------------------------------------------------------------------------------------------------- hewn oak and old lime
def beam():
    """Oak hewn with an adze two hundred years ago and smoked since: shallow scoops across, long cracks along, and the grain."""
    size(M)
    X, Y = paint.X, paint.Y
    r = np.random.default_rng(23)
    bend = (paint.field(700, 4) - 0.5) * 0.030 + (paint.field(701, 11) - 0.5) * 0.008
    # The scoops: each row of the adze has its own pitch, and they meet in low ridges.
    high = np.zeros((M, M))
    rows = 9
    for k in range(rows):
        d = ((X - (k + 0.5) / rows + 0.5) % 1 - 0.5) * rows
        inside = np.clip(1.15 - np.abs(d) * 2, 0, 0.3) / 0.3
        pitch, at = int(r.integers(13, 20)), r.uniform(0, 1)
        t = (Y * pitch + at + 0.16 * d * r.choice((-1, 1)) + 0.55 * (paint.field(710 + k, 7) - 0.5)) % 1
        scoop = 1 - (2 * t - 1) ** 2
        high = high * (1 - inside) + inside * (scoop * (0.35 + 0.9 * paint.field(730 + k, 9)) + r.uniform(0, 0.25))
    fibre = 0.6 * paint.field(740, 190, 1.0, (0.6, 20)) + 0.4 * paint.field(744, 260, 1.2, (0.8, 9))
    grain = paint.field(741, 46, 1.1, (0.7, 22))
    c = mixed((0.235, 0.205, 0.172), (0.320, 0.285, 0.240), paint.layers(742, (3, 8))[..., None])
    c = c * (0.80 + 0.24 * grain + 0.27 * fibre)[..., None]
    c *= paint.lit(high, 0.46)[..., None]
    # Sapwood and soot in long stripes, a few knots that the adze went round.
    c *= (0.86 + 0.26 * paint.field(743, 7, 1.0, (0.6, 5)))[..., None]
    for _ in range(4):
        kx, ky, s = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.013, 0.022)
        q = np.hypot(((X + bend - kx + 0.5) % 1 - 0.5) / s, ((Y - ky + 0.5) % 1 - 0.5) / (s * 1.6))
        c *= (1 - 0.52 * np.clip(1.2 - q, 0, 1) ** 0.7 - 0.10 * np.exp(-((q - 1.5) ** 2) / 0.12))[..., None]
    shade = np.ones((M, M))
    for _ in range(54):  # It cracked as it dried, along the grain and never straight.
        long, x, y = int(r.uniform(70, 560)), r.uniform(0, M), r.uniform(0, M)
        wide, drift = r.uniform(0.7, 2.6) * (long / 560) ** 0.4, np.cumsum(r.normal(0, 0.12, long)) + np.cumsum(np.cumsum(r.normal(0, 0.0016, long)))
        for k in range(long):
            w = wide * (sin(pi * (k + 0.5) / long)) ** 0.6 * r.uniform(0.75, 1.15)
            px, py = x + drift[k], int(y + k) % M
            for i in range(int(np.floor(px - w - 1)), int(np.ceil(px + w + 1)) + 1):
                e = np.clip(w / 2 + 0.6 - abs(i - px), 0, 1)
                shade[py, i % M] = min(shade[py, i % M], 1 - 0.80 * e)
            shade[py, int(px + w / 2 + 2) % M] *= 1.07
    c *= shade[..., None]
    for _ in range(150):
        x, y = int(r.uniform(0, M)), int(r.uniform(0, M))
        c[y, x] *= 0.35
        c[(y + 1) % M, x] *= 0.5
    return np.clip(c, 0, 1)


def lime():
    """Lime brushed over lime over clay: the waves of the trowel, the strokes of the brush, and where a coat has let go."""
    size(M)
    X, Y = paint.X, paint.Y
    r = np.random.default_rng(31)
    wave = 1.1 * paint.field(800, 4, 1.0, (1.5, 1.0)) + 0.60 * paint.field(801, 9, 1.0, (1.8, 1.0)) + 0.20 * paint.field(802, 24) + 0.030 * paint.field(806, 95)
    strokes = np.zeros((M, M))
    image = Image.new("L", (M, M), 128)
    draw = ImageDraw.Draw(image)
    for _ in range(620):  # The strokes go every way, as wide as a hand.
        x, y, a, l, w = r.uniform(0, M), r.uniform(0, M), r.normal(pi / 2, 0.8), r.uniform(70, 190), int(r.uniform(16, 38))
        tone = int(128 + r.normal(0, 26))
        for ox in (-M, 0, M):
            for oy in (-M, 0, M):
                if -250 < x + ox < M + 250 and -250 < y + oy < M + 250:
                    draw.line([(x + ox, y + oy), (x + ox + l * cos(a), y + oy + l * sin(a))], fill=tone, width=w)
    strokes = np.asarray(image.filter(ImageFilter.GaussianBlur(3)), float) / 255 - 0.5
    # The hairs of a worn brush, in short bent strokes, and here and there the ridge that the trowel left.
    image = Image.new("L", (M, M), 128)
    draw = ImageDraw.Draw(image)
    for k in range(2300):
        x, y, a, l = r.uniform(0, M), r.uniform(0, M), r.normal(pi / 2, 0.9), r.uniform(25, 110)
        bend, tone = r.uniform(-0.5, 0.5), int(128 + r.normal(0, 30))
        p = [(x + l * e * cos(a + bend * e), y + l * e * sin(a + bend * e)) for e in np.linspace(0, 1, 7)]
        for ox in (-M, 0, M):
            for oy in (-M, 0, M):
                if -120 < x + ox < M + 120 and -120 < y + oy < M + 120:
                    draw.line([(u + ox, v + oy) for u, v in p], fill=tone, width=int(r.integers(1, 3)))
    strokes = strokes + 0.55 * (np.asarray(image.filter(ImageFilter.GaussianBlur(0.8)), float) / 255 - 0.5)
    ridge = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(ridge)
    for _ in range(13):
        x, y, a, l, bend = r.uniform(0, M), r.uniform(0, M), r.uniform(-0.7, 0.7), r.uniform(50, 170), r.uniform(-0.9, 0.9)
        p = [(x + l * e * cos(a + bend * e), y + l * e * sin(a + bend * e)) for e in np.linspace(0, 1, 10)]
        for ox in (-M, 0, M):
            for oy in (-M, 0, M):
                draw.line([(u + ox, v + oy) for u, v in p], fill=int(r.uniform(90, 230)), width=int(r.integers(1, 4)))
    ridge = np.asarray(ridge.filter(ImageFilter.GaussianBlur(1.1)), float) / 255
    hair = 0.6 * (paint.field(803, 330) - 0.5) + 0.4 * (paint.field(809, 140) - 0.5)
    c = np.full((M, M, 3), (0.60, 0.575, 0.53))
    c *= (1 + 0.34 * strokes + 0.13 * hair)[..., None]
    c *= (1 + 0.20 * (ridge - np.roll(ridge, (3, 1), (0, 1))))[..., None]
    c *= paint.lit(wave, 0.60)[..., None]
    c *= (0.965 + 0.07 * paint.layers(804, (3, 8, 22)))[..., None]
    # Where the last coat has flaked off, the one under it is greyer and lies a little lower.
    worn = paint.layers(805, (5, 17, 52, 130))
    gone = np.clip((worn - 0.66) * 7, 0, 1)
    c = paint.mix(c, c * np.array([0.93, 0.90, 0.86]), gone * 0.55)
    # Here and there a flake has sprung off, and the daub shows with the edge of the lime over it.
    chips = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(chips)
    for _ in range(11):
        x, y, s, a = r.uniform(20, M - 20), r.uniform(20, M - 20), r.uniform(0.8, 4.2) * r.uniform(0.6, 1.5), r.uniform(0, pi)
        q = [(x + s * r.uniform(0.55, 1.35) * (cos(e) * cos(a) * 1.5 - sin(e) * sin(a)), y + s * r.uniform(0.55, 1.35) * (cos(e) * sin(a) * 1.5 + sin(e) * cos(a))) for e in np.linspace(0, 2 * pi, 12)[:-1]]
        draw.polygon(q, fill=255)
    chip = np.asarray(chips.filter(ImageFilter.GaussianBlur(0.7)), float) / 255
    c = paint.mix(c, np.array([0.40, 0.335, 0.26]) * (0.85 + 0.3 * paint.field(808, 120))[..., None], chip * 0.85)
    c *= (1 - 0.45 * np.clip(chip - np.roll(chip, (2, 1), (0, 1)), 0, 1) + 0.25 * np.clip(chip - np.roll(chip, (-2, -1), (0, 1)), 0, 1))[..., None]
    shade = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(shade)

    def crack(x, y, home, long, wide):
        p, a = [(x, y)], home
        while long > 0:
            a += r.normal(0, 0.30) + 0.30 * (home - a)
            step = r.uniform(5, 13)
            x, y, long = x + step * cos(a), y + step * sin(a), long - step
            p.append((x, y))
            if r.random() < 0.035 and wide > 1:
                crack(x, y, home + r.choice((-1, 1)) * r.uniform(0.5, 1.0), r.uniform(25, 110), 1)
        for (a0, b0), (a1, b1) in zip(p, p[1:]):
            for ox in (-M, 0, M):
                for oy in (-M, 0, M):
                    draw.line([(a0 + ox, b0 + oy), (a1 + ox, b1 + oy)], fill=int(r.uniform(70, 175)), width=wide)

    for _ in range(3):
        crack(r.uniform(0, M), r.uniform(0, M), r.normal(pi / 2, 0.5), r.uniform(160, 420), int(r.integers(1, 3)))
    c *= (1 - 0.72 * np.asarray(shade, float) / 255)[..., None]
    pits = Image.new("L", (M, M), 0)
    draw = ImageDraw.Draw(pits)
    for _ in range(150):
        x, y, q = r.uniform(3, M - 3), r.uniform(3, M - 3), r.uniform(0.4, 1.1)
        draw.ellipse((x - q * 1.2, y - q, x + q * 1.2, y + q), fill=int(r.uniform(40, 150)))
    c *= (1 - 0.55 * np.asarray(pits, float) / 255)[..., None]
    c *= (1 - 0.13 * np.clip(paint.layers(807, (4, 12, 40)) * 3 - 1.9, 0, 1))[..., None] * np.array([1, 1, 1])
    return np.clip(c, 0, 1)


# ------------------------------------------------------------------------------------------------------ the painted cloth
S = 3
WIDE, HIGH = 1024, 512
# What a painter of cloths had: red and yellow earth, woad, a green that has gone brown, soot, and the bare linen.
LINEN, RUST, YELLOW, WOAD, LEAF = (196, 180, 146), (146, 62, 38), (184, 134, 56), (72, 92, 112), (92, 100, 54)
BROWN, INK, CREAM, PINK, FLESH = (110, 72, 42), (62, 42, 32), (212, 198, 164), (170, 104, 82), (206, 168, 132)


def spline(points, closed=True, parts=8):
    """A soft line through some points."""
    p = [np.asarray(q, float) for q in points]
    n = len(p)
    out = []
    for k in range(n if closed else n - 1):
        a, b, c, d = (p[(k + e) % n] if closed else p[min(max(k + e, 0), n - 1)] for e in (-1, 0, 1, 2))
        for t in np.arange(parts) / parts:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    return out if closed else out + [p[-1]]


class Brush:
    def __init__(self, seed):
        self.image = Image.new("RGB", (WIDE * S, HIGH * S), LINEN)
        self.draw = ImageDraw.Draw(self.image)
        self.r = np.random.default_rng(seed)

    def out(self, points):
        return [(float(x) * S, float(y) * S) for x, y in points]

    def line(self, points, tone=INK, wide=1.6, soft=True):
        p = spline(points, False) if soft and len(points) > 2 else points
        p = self.out(p)
        # The hand presses harder in the middle of a stroke.
        for k, (a, b) in enumerate(zip(p, p[1:])):
            w = wide * S * (0.62 + 0.55 * sin(pi * (k + 0.5) / len(p))) * self.r.uniform(0.85, 1.15)
            self.draw.line([a, b], fill=tone, width=max(1, round(w)))

    def shape(self, points, tone, edge=INK, wide=1.5, soft=True):
        p = spline(points) if soft else [np.asarray(q, float) for q in points]
        t = tuple(int(np.clip(v * self.r.uniform(0.95, 1.05), 0, 255)) for v in tone)
        self.draw.polygon(self.out(p), fill=t)
        if edge:
            self.line([*p, p[0]], edge, wide, False)

    def disc(self, x, y, a, b, tone, edge=INK, wide=1.3):
        self.shape([(x + a * cos(q), y + b * sin(q)) for q in np.linspace(0, 2 * pi, 9)[:-1]], tone, edge, wide)


darker = lambda c, by=0.72: tuple(int(v * by) for v in c)


def dancer(b, x, y, size_, side, woman, gown, under, step, lean=0.0, hat=None):
    """One who dances, with the feet at (x, y). `side` is where the face looks. Gives the two shoulders."""
    s = size_
    at = lambda u, v: (x + s * (u * side + lean * v), y - s * v)
    if woman:
        sway = 0.10 * step
        for f in (-0.10, 0.12):
            b.shape([at(f - 0.05, 0.03), at(f + 0.10, 0.03), at(f + 0.13, -0.01), at(f - 0.05, -0.01)], BROWN, wide=1.1)
        b.shape([at(-0.10, 0.74), at(0.10, 0.74), at(0.13, 0.55), at(0.12, 0.46), at(0.22 + sway, 0.22), at(0.30 + sway, 0.035), at(0.10 + sway, 0.055), at(-0.10 + sway, 0.025), at(-0.28 + sway, 0.05), at(-0.19 + sway * 0.6, 0.25), at(-0.12, 0.46), at(-0.13, 0.58)], gown)
        for u0, u1 in ((-0.08, -0.20), (-0.04, -0.11), (0.0, -0.03), (0.03, 0.05), (0.07, 0.13), (0.09, 0.20)):
            b.line([at(u0, 0.44), at((u0 + u1) / 2 + sway * 0.4, 0.25), at(u1 + sway, 0.07)], darker(gown, 0.62), 1.5)
        b.line([at(0.04, 0.42), at(0.07 + sway * 0.5, 0.24), at(0.06 + sway, 0.08)], tuple(min(255, int(v * 1.25) + 10) for v in gown), 1.6)
        b.line([at(-0.115, 0.475), at(0.0, 0.462), at(0.115, 0.48)], under, 2.4)
    else:
        for f, lift in ((-0.07, 0.0), (0.09, 0.10 * max(step, 0.2))):
            k = f * 1.9 + 0.05 * step
            b.shape([at(f - 0.05, 0.42), at(f + 0.055, 0.42), at(k + 0.055, 0.20 + lift), at(k + 0.03, 0.03 + lift), at(k - 0.03, 0.03 + lift), at(k - 0.045, 0.21 + lift)], under)
            b.shape([at(k - 0.04, 0.045 + lift), at(k + 0.03, 0.05 + lift), at(k + 0.14, 0.02 + lift), at(k + 0.10, -0.005 + lift), at(k - 0.04, 0.0 + lift)], INK, None)
        b.shape([at(-0.12, 0.745), at(0.12, 0.745), at(0.14, 0.60), at(0.115, 0.50), at(0.20, 0.345), at(0.05, 0.325), at(-0.08, 0.335), at(-0.19, 0.34), at(-0.12, 0.50), at(-0.145, 0.60)], gown)
        for u in (-0.09, -0.01, 0.08):
            b.line([at(u, 0.48), at(u * 1.5, 0.36)], darker(gown, 0.62), 1.4)
        b.line([at(-0.125, 0.505), at(0.0, 0.49), at(0.125, 0.505)], BROWN, 2.6)
    # The head: it looks to the side, with a cap, a hood or a kerchief. Painters make it small.
    whole = at
    at = lambda u, v: whole(u * 0.76 + 0.004, 0.785 + (v - 0.785) * 0.76)
    b.shape([at(-0.03, 0.72), at(0.035, 0.72), at(0.035, 0.80), at(-0.035, 0.80)], FLESH, None)
    b.shape([at(-0.072, 0.90), at(-0.055, 0.965), at(0.02, 0.98), at(0.068, 0.935), at(0.072, 0.895), at(0.098, 0.872), at(0.070, 0.855), at(0.058, 0.805), at(0.0, 0.788), at(-0.055, 0.82)], FLESH, wide=1.2)
    b.line([at(0.036, 0.905), at(0.056, 0.908)], INK, 1.8, False)
    b.line([at(0.042, 0.83), at(0.064, 0.835)], RUST, 1.5, False)
    hat = hat or CREAM
    if woman:
        b.shape([at(0.045, 0.955), at(0.02, 0.91), at(-0.005, 0.83), at(-0.02, 0.765), at(-0.13, 0.745), at(-0.125, 0.86), at(-0.095, 0.965), at(-0.01, 1.01)], hat, wide=1.2)
    elif step > 0:
        b.shape([at(0.085, 0.935), at(-0.02, 0.935), at(-0.085, 0.915), at(-0.095, 0.965), at(-0.03, 1.025), at(0.045, 1.0)], hat, wide=1.2)
    else:
        b.shape([at(0.035, 0.965), at(0.012, 0.90), at(0.01, 0.80), at(0.10, 0.745), at(-0.11, 0.735), at(-0.10, 0.87), at(-0.16, 0.90), at(-0.25, 0.83), at(-0.20, 0.93), at(-0.08, 0.99)], hat, wide=1.2)
    return [whole(-0.115, 0.705), whole(0.115, 0.705)]


def arm(b, a, c, tone, sag=0.0, by=1.0):
    """A sleeve from a shoulder to a hand."""
    a, c = np.asarray(a, float), np.asarray(c, float)
    m = (a + c) / 2 + np.array([0, sag])
    way = c - a
    n = np.array([-way[1], way[0]]) / max(np.linalg.norm(way), 1e-6)
    b.shape([a + n * 6.2 * by, m + n * 5.6 * by, c + n * 3.2 * by, c - n * 3.2 * by, m - n * 5.6 * by, a - n * 6.2 * by], tone, wide=1.2)
    b.line([a * 0.8 + m * 0.2 - n * by, m - n * 2 * by, c * 0.7 + m * 0.3], darker(tone, 0.66), 1.1)


def ox(b, x, y, s):
    """The ox of the house. It stands in the middle of them all and eats the garland."""
    at = lambda u, v: (x + s * u, y - s * v)
    body = (192, 166, 122)
    patch = (134, 76, 46)
    for u, near in ((-0.66, 0), (0.44, 0), (-0.82, 1), (0.26, 1)):
        c = body if near else darker(body, 0.75)
        b.shape([at(u - 0.10, 0.62), at(u + 0.12, 0.62), at(u + 0.07, 0.34), at(u + 0.055, 0.10), at(u - 0.055, 0.10), at(u - 0.05, 0.34)], c)
        b.shape([at(u - 0.065, 0.11), at(u + 0.065, 0.11), at(u + 0.085, 0.0), at(u - 0.075, 0.0)], INK, None, soft=False)
    b.shape([at(-1.0, 0.95), at(-0.90, 1.16), at(-0.55, 1.17), at(-0.1, 1.12), at(0.30, 1.22), at(0.58, 1.12), at(0.70, 0.80), at(0.52, 0.56), at(0.0, 0.46), at(-0.5, 0.47), at(-0.88, 0.56)], body)
    b.shape([at(-0.52, 1.155), at(-0.30, 1.13), at(-0.16, 1.12), at(-0.19, 0.99), at(-0.05, 0.86), at(-0.20, 0.77), at(-0.33, 0.86), at(-0.50, 0.80), at(-0.44, 0.97), at(-0.58, 1.06)], patch, None)
    b.shape([at(0.18, 1.19), at(0.40, 1.19), at(0.47, 1.00), at(0.36, 0.86), at(0.22, 0.95), at(0.10, 1.04)], patch, None)
    b.shape([at(-0.95, 1.0), at(-0.83, 1.10), at(-0.74, 0.92), at(-0.82, 0.72), at(-0.92, 0.70)], patch, None)
    for k in range(7):
        b.line([at(-0.05 + 0.05 * k, 0.60 + 0.012 * k), at(0.0 + 0.05 * k, 0.70 + 0.01 * k)], darker(body, 0.7), 1.1, False)
    b.line([at(-0.98, 1.05), at(-1.09, 0.90), at(-1.08, 0.58), at(-1.13, 0.44)], darker(body, 0.7), 2.6)
    b.shape([at(-1.10, 0.48), at(-1.17, 0.30), at(-1.10, 0.24), at(-1.05, 0.34)], INK, None)
    # The head, lowered to the leaves.
    b.shape([at(0.50, 1.10), at(0.72, 1.17), at(0.90, 1.05), at(1.04, 0.80), at(1.10, 0.66), at(1.02, 0.57), at(0.90, 0.60), at(0.76, 0.74), at(0.58, 0.70)], tuple(min(255, int(v * 1.08)) for v in body))
    b.shape([at(1.00, 0.72), at(1.11, 0.67), at(1.04, 0.56), at(0.92, 0.60)], PINK, wide=1.1)
    b.shape([at(0.58, 1.08), at(0.44, 1.14), at(0.34, 1.06), at(0.46, 1.00)], darker(body, 0.85), wide=1.2)
    for d in (0.10, 0.0):
        b.shape([at(0.64 + d, 1.13), at(0.63 + d, 1.26), at(0.72 + d, 1.38), at(0.86 + d, 1.43), at(0.95 + d, 1.40), at(0.84 + d, 1.35), at(0.74 + d, 1.25), at(0.715 + d, 1.13)], CREAM, wide=1.2)
    b.disc(*at(0.82, 0.96), 3.6, 3.0, CREAM, wide=1.0)
    b.disc(*at(0.825, 0.958), 1.6, 1.8, INK, None)
    b.line([at(1.035, 0.68), at(1.05, 0.655)], INK, 1.8, False)
    # A wreath about its neck, and what it has got hold of.
    for k in range(15):
        t = k / 14
        u, v = at(0.46 + 0.22 * sin(pi * t) - 0.05 * t, 1.19 - 0.66 * t)
        b.disc(u, v, 6.5, 5.5, LEAF if k % 3 else YELLOW, wide=0.9)


def garland(b, points, n):
    p = spline(points, False, 12)
    b.line(points, darker(LEAF, 0.6), 1.6)
    for k in range(n):
        u, v = p[round((len(p) - 1) * k / max(n - 1, 1))]
        for s in (-1, 1):
            t = b.r.uniform(-0.5, 0.5) + s * 1.1
            b.shape([(u, v), (u + 5 * cos(t) - 2, v + 5 * sin(t)), (u + 11 * cos(t), v + 11 * sin(t)), (u + 5 * cos(t) + 2, v + 5 * sin(t))], LEAF if k % 2 else darker(LEAF, 0.8), None)
        if k % 4 == 1:
            b.disc(u, v, 3.4, 3.4, RUST if k % 8 == 1 else YELLOW, None)


def tree(b, x, y, size_, tone):
    """A tree as they paint it: a thin trunk, three boughs, and leaves as large as hands."""
    r, s = b.r, size_
    b.shape([(x - 6, y + 4), (x - 4, y - s * 0.30), (x - 5, y - s * 0.62), (x + 5, y - s * 0.62), (x + 4, y - s * 0.28), (x + 8, y + 4)], BROWN, wide=1.1)
    for dx, dy, q in ((0, -0.84, 0.17), (-0.13, -0.66, 0.13), (0.13, -0.68, 0.13), (0.0, -0.58, 0.11)):
        b.shape([(x + s * (dx + q * cos(a) * r.uniform(0.92, 1.08)), y + s * (dy + q * 0.95 * sin(a) * r.uniform(0.92, 1.08))) for a in np.linspace(0, 2 * pi, 10)[:-1]], darker(tone, 0.75), None)
        for a in np.arange(0, 2 * pi, 0.55):
            for e in (0.45, 1.0):
                u, v = x + s * (dx + q * e * cos(a + e)), y + s * (dy + q * 0.95 * e * sin(a + e))
                leaf_(b, u, v, a + e, 15 * s / 300, tone if r.random() < 0.6 else darker(tone, 1.25))
    for _ in range(6):
        a, q = r.uniform(0, 2 * pi), r.uniform(0.2, 0.9)
        b.disc(x + s * 0.22 * q * cos(a), y - s * 0.74 + s * 0.24 * q * sin(a), 4.0, 4.2, YELLOW, wide=0.9)


def leaf_(b, u, v, t, long, tone, edge=None):
    c, e = cos(t), sin(t)
    b.shape([(u, v), (u + long * 0.45 * c - long * 0.26 * e, v + long * 0.45 * e + long * 0.26 * c), (u + long * c, v + long * e), (u + long * 0.45 * c + long * 0.26 * e, v + long * 0.45 * e - long * 0.26 * c)], tone, edge, 0.9, soft=False)


def sprig(b, x, y, s):
    """One of the flowers that are strewn over the ground of such cloths."""
    r = b.r
    lean = r.uniform(-0.35, 0.35)
    tone = [LEAF, darker(LEAF, 1.2), (120, 112, 70)][int(r.integers(3))]
    tops = [(x + s * sin(lean + q), y - s * cos(lean + q)) for q in (-0.5, 0.0, 0.45)]
    for p in tops:
        b.line([(x, y), ((x + p[0]) / 2 + s * 0.05, (y + p[1]) / 2), p], tone, 1.2)
    for q in (-1.9, -1.2, 1.2, 1.9):
        leaf_(b, x + s * 0.18 * sin(lean), y - s * 0.22, q - pi / 2 + lean, s * 0.42, tone)
    head = [CREAM, YELLOW, WOAD, CREAM][int(r.integers(4))]
    for p in tops:
        for k in range(5):
            a = 2 * pi * k / 5 + lean
            b.disc(p[0] + 2.7 * cos(a), p[1] + 2.7 * sin(a), 1.9, 1.9, head, None)


def piper(b, x, y, s):
    """He goes before them with a pipe in both hands."""
    sh = dancer(b, x, y, s, 1, False, (150, 136, 84), WOAD, 0.8, 0.02, YELLOW)
    at = lambda u, v: (x + s * u, y - s * v)
    b.line([at(0.055, 0.815), at(0.30, 0.70)], CREAM, 4.2, False)
    b.shape([at(0.28, 0.715), at(0.35, 0.72), at(0.33, 0.65)], CREAM, wide=1.0, soft=False)
    for a, to in ((sh[1], at(0.17, 0.745)), (sh[0], at(0.245, 0.715))):
        arm(b, a, to, (150, 136, 84), 34, s / 185)
        b.disc(*to, 5.2, 4.6, FLESH, wide=0.9)


def cloth():
    """The ox in the ring, on linen: a ground of red earth strewn with flowers, and they who dance as tall as the cloth."""
    b = Brush(61)
    r, d = b.r, b.draw
    d.rectangle((0, 0, WIDE * S, HIGH * S), fill=(160, 104, 78))
    for _ in range(60):  # The brush went to and fro, and the earth was not evenly ground.
        x, y, much = r.uniform(0, WIDE), r.uniform(30, 430), r.uniform(0.92, 1.08)
        c = tuple(int(v * q) for v in (160, 104, 78) for q in (much,))
        b.shape([(x - r.uniform(30, 90), y), (x, y - r.uniform(6, 16)), (x + r.uniform(30, 90), y + 3), (x, y + r.uniform(6, 16))], c, None)
    rows = [(j, k) for j in range(4) for k in range(9)]
    for j, k in rows:
        sprig(b, (k + 0.5 + 0.5 * (j % 2)) * WIDE / 9 + r.uniform(-32, 32), 86 + j * 74 + r.uniform(-26, 26), r.uniform(19, 27))
    b.shape([(-40, 560), (-40, 436), (90, 428), (230, 438), (400, 427), (560, 437), (760, 426), (900, 437), (1064, 428), (1064, 560)], (104, 98, 58), darker((104, 98, 58), 0.7), 1.3)
    for _ in range(190):
        x, y, h = r.uniform(0, WIDE), r.uniform(440, 478), r.uniform(6, 15)
        for s in (-4, 0, 4):
            b.line([(x + s * 0.3, y), (x + s, y - h)], darker(LEAF, r.uniform(0.62, 1.2)), 1.2, False)
    tree(b, 36, 444, 372, LEAF)
    tree(b, 992, 446, 366, (100, 104, 56))
    piper(b, 112, 462, 296)
    ox(b, 520, 458, 150)
    DUN = (196, 172, 128)
    left = [(214, 1, 1, WOAD, CREAM, 0.7, CREAM), (306, 1, 0, YELLOW, (84, 96, 70), 0.9, (84, 78, 62))]
    right = [(746, -1, 1, DUN, RUST, 0.8, CREAM), (836, -1, 0, (96, 108, 76), RUST, 0.9, YELLOW), (922, -1, 1, (150, 92, 74), YELLOW, -0.5, CREAM)]
    hands = []
    for k, (x, side, woman, gown, under, step, hat) in enumerate(left + right):
        hands.append((dancer(b, x, 462 + 6 * (k % 2), 292 if woman else 300, side, woman, gown, under, step, 0.03 * side, hat), gown))
    join(b, hands[:2], 290)
    join(b, hands[2:], 290)
    for (sh, tone), to, sag in ((hands[1], (384, 288), 14), (hands[2], (700, 322), 16), (hands[4], (970, 268), 12), (hands[0], (170, 300), 12)):
        a = min(sh, key=lambda q: abs(q[0] - to[0]))
        arm(b, a, to, tone, sag, 290 / 185)
        b.disc(*to, 5.6, 5.0, FLESH, wide=0.9)
    garland(b, [(704, 320), (696, 352), (683, 366), (668, 378)], 8)
    # A border above and below: a ribbon wound about a rod.
    edge = (150, 78, 56)
    for y0, y1 in ((0, 42), (480, 512)):
        d.rectangle((0, y0 * S, WIDE * S, y1 * S), fill=edge)
        for y in (y0 + 4, y1 - 4):
            b.line([(x, y + r.uniform(-0.8, 0.8)) for x in np.linspace(0, WIDE, 40)], CREAM, 2.2, False)
        middle, h, x, side = (y0 + y1) / 2, (y1 - y0) / 2 - 9, -10.0, 1
        knots = []
        while x < WIDE + 40:  # A branch again, as on the walls: he knew how to do that one.
            knots.append((x, middle + side * h * r.uniform(0.5, 1.1)))
            x, side = x + r.uniform(30, 52), -side
        b.line(knots, RUST, 3.0)
        for x, y in knots:
            up = -1 if y > middle else 1
            for q in (-0.9, 0.0, 0.9):
                b.line([(x, y), (x + 9 * np.sin(q) * 1.3, y + up * 9 * cos(q))], LEAF if r.random() < 0.6 else RUST, 4.2, False)
    # A tear that somebody has drawn together, and a patch of another linen.
    for k in range(17):
        x, y = 606 + 3.0 * np.sin(k * 0.7) + k * 1.6, 92 + 7.0 * k
        b.line([(x - 7, y - 2 + r.uniform(-1, 1)), (x + 7, y + 2 + r.uniform(-1, 1))], (190, 172, 130), 1.7, False)
    b.line([(606 + 3.0 * np.sin(k * 0.7) + k * 1.6, 92 + 7.0 * k) for k in range(17)], INK, 1.4)
    p = [(318, 384), (391, 379), (396, 452), (322, 457)]
    b.shape(p, (150, 126, 92), None, soft=False)
    for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1]):
        n = max(3, int(np.hypot(x1 - x0, y1 - y0) / 7))
        for e in np.arange(n) / n:
            x, y = x0 + (x1 - x0) * e, y0 + (y1 - y0) * e
            b.line([(x - 2.5, y - 2.5), (x + 2.5, y + 2.5)], (84, 62, 44), 1.5, False)
    a = np.asarray(b.image.resize((WIDE, HIGH), Image.LANCZOS), float) / 255
    return aged(a)


def join(b, hands, tall=180):
    """They hold each other by the hand."""
    for k in range(len(hands) - 1):
        (one, g1), (two, g2) = hands[k], hands[k + 1]
        p, q = max(one, key=lambda e: e[0]), min(two, key=lambda e: e[0])
        m = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2 + tall * (0.17 if k % 2 else 0.12))
        arm(b, p, m, g1, 5, tall / 185)
        arm(b, q, m, g2, 5, tall / 185)
        b.disc(*m, 6.0, 5.4, FLESH, wide=0.9)


def aged(a):
    """Forty years over a tavern floor: threads, folds where the paint has gone, and the water that came in one winter."""
    size(M)
    h, w = a.shape[:2]
    cut = lambda f: f[:h, :w]
    n = 190
    x, y = np.meshgrid(np.arange(w) / M * n, np.arange(h) / M * n)
    wob = cut(paint.field(500, 9)) * 1.2
    thread = 0.5 + 0.25 * np.cos(2 * pi * (x + wob)) + 0.25 * np.cos(2 * pi * (y + wob))
    bare = np.array([0.66, 0.585, 0.45])
    worn = cut(paint.layers(510, (4, 14, 60, 220)))
    # The paint has come off the threads that stand highest, in specks, most where hands and backs have rubbed.
    fine = 0.55 * cut(paint.field(512, 230)) + 0.45 * cut(paint.field(513, 120, 1.0, (0.5, 2.5)))
    low = np.exp(-(h - np.arange(h)) / 120)[:, None]
    gone = np.clip((worn * 1.35 + 0.42 * fine + 0.12 * thread + 0.16 * low - 1.16) * 3.2, 0, 1) * 0.74
    rows, cols = np.arange(h)[:, None], np.arange(w)[None, :]
    for k, at in enumerate((262,)):
        gone = np.maximum(gone, 0.85 * np.exp(-((rows - at - 2.5 * np.sin(cols / 60 + k)) / 3.4) ** 2) * (0.15 + 0.7 * cut(paint.field(520 + k, 30))))
    for k, at in enumerate((338, 690)):
        gone = np.maximum(gone, 0.8 * np.exp(-((cols - at - 2.0 * np.sin(rows / 45 + k)) / 3.4) ** 2) * (0.15 + 0.7 * cut(paint.field(530 + k, 30))))
    gone = np.clip(gone + 0.20 * (thread - 0.5) + 0.06, 0, 0.93)
    # The colours have gone dull together.
    grey = a.mean(2, keepdims=True)
    a = grey + (a - grey) * 0.66
    a = paint.mix(a, bare * 0.86, np.full(a.shape[:2], 0.30))
    a = paint.mix(a, bare, gone)
    a = a * (0.88 + 0.16 * thread * (0.5 + 1.0 * cut(paint.field(540, 120))) + 0.10 * (cut(paint.field(541, 200)) - 0.5))[..., None]
    soot = np.clip(1.16 - 0.34 * np.exp(-rows / 90) - 0.20 * np.exp(-(h - rows) / 60), 0, 1.1)
    a = a * (soot * (0.84 + 0.30 * cut(paint.layers(550, (3, 10)))))[..., None]
    # Where the rain ran down it left a brown edge.
    edge = cut(paint.field(560, 7)) * 46
    for cx, wide, deep in ((880, 74, 250), (235, 44, 150)):
        inside = np.hypot((cols - cx) / wide, np.maximum(rows, 0) / deep) + (edge - 23) / 130
        a = a * (1 - 0.20 * np.exp(-((inside - 1) / 0.030) ** 2) * (0.4 + 0.9 * cut(paint.field(561, 14))) - 0.09 * np.clip((1.02 - inside) / 0.12, 0, 1))[..., None] * np.array([1, 0.97, 0.90]) ** (inside < 1)[..., None]
    return np.clip(a, 0, 1)


# ------------------------------------------------------------------------------------------------------- the small grounds
def wool():
    """Homespun in twill, fulled, so that the threads only just show."""
    n = 40
    a = paint.X * n + (paint.field(600, 6) - 0.5) * 1.3
    b = paint.Y * n + (paint.field(601, 6) - 0.5) * 1.3
    twill = 0.5 + 0.5 * np.cos(2 * pi * (a + b)) * (0.6 + 0.4 * np.cos(2 * pi * a * 2))
    nap = paint.layers(602, (30, 90))
    return 0.60 + 0.26 * twill * nap + 0.34 * (nap - 0.5) + 0.20 * (paint.layers(604, (3, 9)) - 0.5)


def flax():
    n = 36
    a, b = paint.X * n + (paint.field(610, 5) - 0.5) * 0.8, paint.Y * n + (paint.field(611, 5) - 0.5) * 0.8
    over = (np.floor(a) + np.floor(b)) % 2
    half = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    shade = np.where(over > 0, 0.52 + 0.48 * half(a), 0.47 + 0.44 * half(b))
    return shade * (0.72 + 0.34 * paint.layers(612, (4, 20, 70)))


def glaze():
    """Thrown clay: rings of the fingers, a glaze that ran, and where it has gone."""
    ring = np.sin(2 * pi * (paint.Y * 15 + (paint.field(620, 3) - 0.5) * 0.4)) * 0.5 + 0.5
    c = 0.66 + 0.14 * ring + 0.22 * (paint.layers(621, (5, 18, 60)) - 0.5)
    spots = np.clip(paint.field(623, 42, 1.3) * 5 - 4.1, 0, 1)
    run = np.clip(paint.field(624, 10, 1.4, (1, 0.35)) * 3 - 1.9, 0, 1)
    return c * (1 - 0.55 * spots) * (1 - 0.30 * run)


def turned():
    """Wood that hands have polished, grain along Y."""
    a = paint.field(630, 60, 1.2, (12, 0.7)).T
    b = paint.field(631, 110, 1.3, (20, 0.9)).T
    c = 0.62 + 0.30 * (a - 0.5) + 0.34 * (b - 0.5) + 0.18 * (paint.layers(632, (3, 10)) - 0.5)
    return c * (1 - 0.45 * np.clip(paint.field(633, 50, 1.4, (9, 0.8)).T * 4 - 3.1, 0, 1))


def skin():
    grain = paint.layers(640, (36, 80))
    crease = np.abs(paint.field(641, 8) - 0.5) * 2
    return (0.50 + 0.26 * (grain - 0.3)) * np.clip(0.5 + crease * 2.9, 0, 1) * (0.85 + 0.35 * paint.layers(642, (4, 12)))


def forged():
    grain = paint.layers(650, (8, 30, 80))
    return (0.40 + 0.42 * grain) * paint.lit(paint.layers(651, (18, 50)), 0.9)


def leaf():
    """Something dry: veins and streaks along X, and brown at the edges."""
    a = paint.field(660, 50, 1.2, (8, 0.9))
    return 0.50 + 0.40 * (a - 0.5) + 0.55 * (paint.layers(661, (4, 14, 50)) - 0.5) + 0.12


def wax():
    return 0.64 + 0.22 * (paint.layers(670, (4, 13, 50)) - 0.5) - 0.22 * np.clip(paint.field(671, 34, 1.3) * 5 - 4.2, 0, 1)


# Each with how much of its own contrast it keeps: what is small in the room is seen from far off.
GROUNDS = ((wool, 0.22), (flax, 0.32), (glaze, 0.26), (turned, 0.42), (skin, 0.6), (forged, 0.5), (leaf, 0.55), (wax, 0.7))


def stuff():
    out = np.zeros((M, M, 3))
    out[:512] = cloth()
    size(256)
    middle = (out[:512] ** 2.2).mean()
    for k, (make, much) in enumerate(GROUNDS):
        g = make()
        g = np.clip(g.mean() + (g - g.mean()) * much, 0.02, 1.4) ** 2.2
        g = np.clip(g * 0.30 / g.mean(), 0, 1)
        g = SCREEN(g * 0.30 / g.mean())
        y, x = 512 + 256 * (k // 4), 256 * (k % 4)
        out[y:y + 256, x:x + 256] = g[..., None]
    print("the cloth gives back", round(float(middle), 3), "and the grounds 0.300")
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for name, make in (("daboard", boards), ("dabeam", beam), ("dalime", lime), ("dastuff", stuff)):
        if a.only not in (None, name):
            continue
        rgb = np.clip(make(), 0, 1)
        if a.png:
            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{name}.png")
        size(M)
        (paint.OUT / f"ox_{name}.ktx2").write_bytes(paint.ktx2(rgb))
        print("ox_" + name, "gives back", (rgb**2.2).mean((0, 1)).round(3), f"{(paint.OUT / f'ox_{name}.ktx2').stat().st_size / 1e6:.1f} MB")
