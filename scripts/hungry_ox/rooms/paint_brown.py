"""Paint what the brown room is made of (`the_brown.py`).

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_brown.py [--only NAME] [--png DIRECTORY]

writes three pictures to assets/textures, 1024 by 1024: `ox_brlime` is limewash that somebody lays on with a broad brush every other
spring, and `ox_brcloth` and `ox_brthing` have many small pictures each, on a chequer of sixteen squares. `CELLS` says which square has what. Every small one goes on a little past its own edge, so that the
smaller levels do not mix it with its neighbour. Those that take their colour from the brush are grey, and give back about a half.
"""
import argparse
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402
from paint import field, layers, lit, mix, strands  # noqa: E402

TAU = 2 * pi
# Where the small pictures lie on their two sheets: the sheet, its corner and its sides in points of 1024, and how many metres it covers
# each way. `the_brown.py` finds them by this too.
SIDE, GUTTER = 1024, 8
Q = 256
CELLS = dict(
    wool=("brcloth", 0, 0, Q, Q, 0.30, 0.30), linen=("brcloth", Q, 0, Q, Q, 0.27, 0.27), brocade=("brcloth", 2 * Q, 0, Q, Q, 0.44, 0.44), cover=("brcloth", 3 * Q, 0, Q, Q, 0.52, 0.52),
    fleece=("brcloth", 0, Q, Q, Q, 0.42, 0.42), towel=("brcloth", Q, Q, Q, Q, 0.50, 0.50), hide=("brcloth", 2 * Q, Q, Q, Q, 0.40, 0.40), cushion=("brcloth", 3 * Q, Q, Q, Q, 1, 1),
    hanging=("brcloth", 0, 2 * Q, 3 * Q, 2 * Q, 1, 1), runner=("brcloth", 3 * Q, 2 * Q, Q, Q, 1, 1), tick=("brcloth", 3 * Q, 3 * Q, Q, Q, 0.30, 0.30),
    clay=("brthing", 0, 0, Q, Q, 0.5, 0.5), iron=("brthing", Q, 0, Q, Q, 0.4, 0.4), coal=("brthing", 2 * Q, 0, Q, Q, 1, 1), room=("brthing", 3 * Q, 0, Q // 2, Q // 2, 1, 1), mirror=("brthing", 3 * Q, Q // 2, Q // 2, Q // 2, 1, 1),
    crumb=("brthing", 7 * Q // 2, 0, Q // 2, Q // 2, 0.19, 0.19), curd=("brthing", 7 * Q // 2, Q // 2, Q // 2, Q // 2, 0.13, 0.13),
    withy=("brthing", 0, Q, Q, Q, 0.30, 0.30), cord=("brthing", Q, Q, Q, Q, 0.10, 0.10), mat=("brthing", 2 * Q, Q, Q, Q, 0.46, 0.46), glaze=("brthing", 3 * Q, Q, Q, Q, 0.28, 0.28),
    ash=("brthing", 0, 2 * Q, Q, Q, 0.4, 0.4), crust=("brthing", Q, 2 * Q, Q, Q, 0.25, 0.25), leaf=("brthing", 2 * Q, 2 * Q, Q, Q, 0.25, 0.25), saint=("brthing", 3 * Q, 2 * Q, Q, Q, 1, 1),
    straw=("brthing", 0, 3 * Q, Q, Q, 0.35, 0.35), rind=("brthing", Q, 3 * Q, Q, Q, 0.3, 0.3), yarn=("brthing", 2 * Q, 3 * Q, Q, Q, 1, 1),
)


def size(n):
    """From here on a picture of `paint.py` is so many points wide."""
    paint.N = n
    paint.Y, paint.X = np.mgrid[0:n, 0:n] / n
    return paint.X, paint.Y


def grey(level, much=1.0):
    return np.repeat(np.clip(level, 0, 1)[..., None], 3, 2) * much


# ------------------------------------------------------------------------------------------------- lime
def rare(f, share):
    """1 in the so-many highest places of a noise, and soft round them."""
    top, low = np.quantile(f, (1 - share * 0.4, 1 - share * 1.6))
    return np.clip((f - low) / max(top - low, 1e-6), 0, 1)


def gauss_line(r, soft, n=1024):
    """Noise along one line that closes on itself, 0 to 1."""
    f = np.fft.rfft(r.normal(size=n)) * np.exp(-((np.arange(n // 2 + 1) * soft / n * 2.2) ** 2))
    f[0] = 0
    v = np.fft.irfft(f, n)
    return 1 / (1 + np.exp(-v / v.std() * 1.6))


def brlime():
    """Limewash over old plaster: the strokes of the brush, hair cracks, and a breath of smoke."""
    x, y = size(1024)
    a, b = field(321, 70, 1, (1, 9)), field(322, 70, 1, (9, 1))
    which = np.clip(field(323, 7, 3.0) * 1.6 - 0.3, 0, 1)
    stroke = a * which + b * (1 - which)
    lump = layers(324, (9, 26, 70))
    c = mix((0.735, 0.69, 0.60), (0.80, 0.765, 0.685), layers(325, (3, 8)))
    c = c * (0.945 + 0.060 * stroke + 0.05 * (lump - 0.5))[..., None] * lit(lump * 1.4, 0.17)[..., None]
    c = mix(c, (0.64, 0.555, 0.43), np.clip(layers(326, (3, 7, 30)) * 1.0 - 0.45, 0, 0.17))
    # Where the lime has come off, the clay below shows through the next coat.
    flake = np.clip(layers(327, (16, 50, 120)) * 7 - 5.15, 0, 1)
    c = mix(c, (0.68, 0.62, 0.525), flake * 0.45)
    c *= (1 - 0.13 * np.clip(np.roll(flake, 2, 0) - flake, 0, 1))[..., None]
    crack = np.abs(field(328, 5) + 0.10 * (field(329, 40) - 0.5) - 0.5)
    c *= (1 - 0.42 * np.clip(1 - crack / 0.0022, 0, 1) * np.clip(field(330, 4, 2) * 6 - 3.1, 0, 1))[..., None]
    return c * (0.985 + 0.03 * np.random.default_rng(331).random(x.shape))[..., None]


# ------------------------------------------------------------------------------------------------- cloth
def threads(seed, much=0.10):
    """A weave too fine to count: the threads are seen as slubs, across and along."""
    return 1 - much + much * (field(seed, 110, 1.3, (1, 9)) + field(seed + 1, 110, 1.3, (9, 1)))


def wool():
    """Broadcloth, fulled and worn."""
    x, y = paint.X, paint.Y
    twill = np.sin(TAU * (x * 40 + y * 40 + field(401, 6) * 0.5)) * 0.5 + 0.5
    nap = field(402, 100) * 0.5 + field(403, 45) * 0.5
    return grey((0.68 + 0.035 * (layers(404, (3, 8)) - 0.5) + 0.060 * (twill - 0.5) + 0.045 * (nap - 0.5)) * threads(405, 0.085))


def linen():
    """Linen that was folded, and slept in: here and there a crease runs straight for a hand's breadth, light on its one side and dark on the other."""
    c = 0.80 * threads(411, 0.10)
    x, y = paint.X, paint.Y
    r = np.random.default_rng(412)
    crease = np.zeros_like(x)
    for _ in range(12):
        a, b, turn, long, wide = r.random(), r.random(), r.uniform(0, pi), r.uniform(0.05, 0.20), r.uniform(0.006, 0.016)
        dx, dy = (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5
        along, off = dx * np.cos(turn) + dy * np.sin(turn), dy * np.cos(turn) - dx * np.sin(turn)
        off = off + 0.6 * along * along / long * r.uniform(-1, 1)
        crease += r.uniform(0.5, 1.0) * off / wide * np.exp(0.5 - 0.5 * (off / wide) ** 2) * np.exp(-((along / long) ** 2) * 1.6)
    return grey(c * (1 + 0.040 * crease) * (0.985 + 0.03 * layers(414, (3, 9)))) * lit(layers(415, (3, 7, 15)) * 1.3, 0.085)[..., None] * np.array((1.0, 0.975, 0.915))


def ogee(x, y):
    """The pomegranate that the weavers of Lucca put in everything: 1 on the figure, 0 on the ground."""
    out = np.zeros_like(x)
    for dx, dy in ((0, 0), (0.5, 0.5)):
        u, v = (x + dx) % 1 - 0.5, (y + dy) % 1 - 0.5
        a = np.abs(u)
        # The pointed frame round it.
        wide = 0.25 * (np.cos(TAU * v) * 0.5 + 0.5) ** 0.8 + 0.01
        out = np.maximum(out, np.clip((0.030 - np.abs(a - wide * 0.93)) / 0.010, 0, 1) * (np.abs(v) < 0.47))
        # The fruit with its seeds, and its crown.
        d = np.hypot(u / 0.095, (v - 0.01) / 0.125)
        fruit = np.clip((1 - d) / 0.10, 0, 1)
        seed_ = (np.sin(TAU * (u + v) * 19) * np.sin(TAU * (u - v) * 19)) > 0.28
        out = np.maximum(out, fruit * np.where((d < 0.66) & seed_, 0.15, 1.0))
        for s in (-1, 0, 1):
            p = np.hypot((u - s * 0.035) / 0.018, (v + 0.15 + 0.01 * abs(s)) / 0.045)
            out = np.maximum(out, np.clip((1 - p) / 0.25, 0, 1))
        # Leaves on both sides of the stalk.
        out = np.maximum(out, np.clip((0.010 - a) / 0.006, 0, 1) * ((v > 0.12) & (v < 0.36)))
        for h, s in ((0.20, 1.0), (0.275, 0.75)):
            p = np.hypot(((a - 0.055 * s) * 0.80 + (v - h) * 0.60) / (0.055 * s), ((v - h) * 0.80 - (a - 0.055 * s) * 0.60) / (0.019 * s))
            out = np.maximum(out, np.clip((1 - p) / 0.25, 0, 1))
    return out


def brocade():
    """Wool on linen, russet on brown: what a skipper brought home once."""
    x, y = paint.X, paint.Y
    f = ogee(x + (field(421, 5) - 0.5) * 0.008, y + (field(422, 5) - 0.5) * 0.008)
    row = np.sin(TAU * y * 80) * 0.5 + 0.5
    ground = np.array((0.34, 0.185, 0.105)) * (0.90 + 0.16 * field(423, 70, 1, (1, 6)))[..., None]
    figure = np.array((0.63, 0.455, 0.235)) * (0.86 + 0.14 * row)[..., None]
    worn = np.clip(layers(424, (4, 15, 60)) * 2.4 - 1.35, 0, 0.6)
    return mix(mix(ground, figure, f * (1 - worn * 0.5)), (0.47, 0.345, 0.215), worn * 0.45) * threads(425, 0.09)[..., None]


def cover():
    """A coverlet from a loom in somebody's kitchen: thick wool, close beaten, in stripes that go across the bed. The dyer's lots did not
    match, and it has been washed for twenty years."""
    x, y = paint.X, paint.Y
    v = (y + (field(431, 3, 1, (3, 1)) - 0.5) * 0.010) % 1
    ground = mix((0.405, 0.265, 0.165), (0.47, 0.315, 0.20), field(432, 4, 1, (1, 6)))
    c = ground
    for at, half_, tone in ((0.12, 0.060, (0.66, 0.565, 0.41)), (0.12, 0.030, (0.405, 0.155, 0.105)), (0.345, 0.010, (0.66, 0.565, 0.41)), (0.385, 0.010, (0.66, 0.565, 0.41)),
                            (0.62, 0.085, (0.215, 0.245, 0.265)), (0.62, 0.050, (0.66, 0.565, 0.41)), (0.62, 0.018, (0.215, 0.245, 0.265)), (0.855, 0.010, (0.405, 0.155, 0.105)), (0.895, 0.010, (0.405, 0.155, 0.105))):
        d = np.abs((v - at + 0.5) % 1 - 0.5)
        c = mix(c, np.array(tone) * (0.94 + 0.12 * field(433, 60, 1, (1, 9)))[..., None], np.clip((half_ - d) / 0.004, 0, 1))
    rib = np.sin(TAU * (y * 72 + 0.25 * np.sin(TAU * x * 36))) * 0.5 + 0.5
    nap = field(434, 100) * 0.5 + field(435, 40) * 0.5
    c = c * (0.86 + 0.10 * rib + 0.16 * (nap - 0.5) + 0.06)[..., None]
    return mix(c, (0.50, 0.41, 0.30), np.clip(layers(436, (4, 14)) * 1.8 - 0.95, 0, 0.30)) * threads(437, 0.10)[..., None]


def fleece():
    """A sheepskin with its wool on: crimped locks that lie over each other like shingles, dark at the root and light at the tip."""
    n = len(paint.X)
    r = np.random.default_rng(441)
    out = np.broadcast_to(np.array((0.62, 0.54, 0.41)), (n, n, 3)).copy()
    drift = field(446, 3)
    for k in range(5200):
        x, y = r.uniform(0, 1, 2)
        a = 2.4 * (drift[int(y * n) % n, int(x * n) % n] - 0.5) + r.normal(0, 0.30)
        l, w = r.uniform(0.07, 0.15), r.uniform(0.007, 0.015)
        m = int(l * n * 1.4)
        t = np.linspace(0, 1, m)
        wave = r.uniform(0.0015, 0.0045) * np.sin(2 * pi * (t * l / r.uniform(0.028, 0.045) + r.uniform(0, 1)))
        cx, cy = x + np.sin(a) * t * l + np.cos(a) * wave, y + np.cos(a) * t * l - np.sin(a) * wave
        tone = np.array((0.845, 0.775, 0.645)) * r.uniform(0.90, 1.07) * np.array((1, r.uniform(0.975, 1.01), r.uniform(0.92, 1.03)))
        high = np.interp(t, (0, 0.25, 0.8, 1), (0.74, 0.90, 1.03, 1.06))
        half = w * n / 2 * np.interp(t, (0, 0.3, 0.75, 1), (0.8, 1.0, 0.8, 0.15))
        for j in range(-int(w * n / 2 + 1), int(w * n / 2 + 2)):
            on = np.abs(j) <= half
            px = np.round((cx * n + j * np.cos(a))[on]).astype(int) % n
            py = np.round((cy * n - j * np.sin(a))[on]).astype(int) % n
            out[py, px] = tone * (high[on] * (1 - 0.20 * np.abs((j + 0.25 * half[on]) / (half[on] + 0.5)) ** 2))[:, None]
    return np.clip(out, 0, 1)


def towel():
    """Linen with blue bands near its ends, as the women by the river weave them. The ends are at the top and the bottom."""
    x, y = paint.X, paint.Y
    c = linen()
    woad = np.array((0.145, 0.205, 0.30))
    e = np.minimum(y, 1 - y)
    for at, half in ((0.085, 0.008), (0.110, 0.0035), (0.265, 0.0035), (0.290, 0.008)):
        c = mix(c, woad * 1.1, np.clip((half - np.abs(e - at)) / 0.003, 0, 1) * 0.9)
    u, v = (x * 6) % 1 - 0.5, (e - 0.188) / 0.155
    rhomb = np.abs(u) * 1.25 + np.abs(v) * 1.1
    c = mix(c, woad, ((np.abs(rhomb - 0.46) < 0.07) | (rhomb < 0.20)) * (np.abs(v) < 0.5) * 0.88)
    return c * threads(451, 0.10)[..., None]


def runner():
    """What lies on her table: linen with red and yellow bands at its two ends."""
    c = linen()
    e = np.minimum(paint.Y, 1 - paint.Y)
    for at, half, tone in ((0.055, 0.006, (0.44, 0.15, 0.10)), (0.075, 0.003, (0.60, 0.42, 0.17)), (0.105, 0.014, (0.44, 0.15, 0.10)), (0.135, 0.003, (0.60, 0.42, 0.17)), (0.155, 0.006, (0.44, 0.15, 0.10))):
        c = mix(c, np.array(tone) * 1.1, np.clip((half - np.abs(e - at)) / 0.003, 0, 1) * 0.85)
    c = mix(c, (0.62, 0.50, 0.36), np.clip(layers(461, (4, 12)) * 3 - 2.1, 0, 0.35))
    return c * threads(455, 0.08)[..., None]


def tick():
    """The stuff that feather beds are sewn from: linen with brown lines."""
    u = (paint.X * 6) % 1
    c = linen() * np.array((0.93, 0.87, 0.76))
    for at, half in ((0.30, 0.055), (0.45, 0.02), (0.60, 0.055)):
        c = mix(c, (0.36, 0.245, 0.165), np.clip((half - np.abs(u - at)) / 0.015, 0, 1) * 0.8)
    return c * threads(456, 0.08)[..., None]


def hide():
    """Leather that hands have polished: fine grain, creases, scuffs on what stands out."""
    grain = field(461, 75) * 0.6 + field(462, 30) * 0.4
    crease = np.clip(np.abs(field(463, 7) + 0.25 * (field(464, 25) - 0.5) - 0.5) * 14, 0, 1)
    c = (0.62 + 0.22 * (grain - 0.5) + 0.20 * (layers(465, (3, 9)) - 0.5)) * (0.70 + 0.30 * crease)
    scuff = np.clip(layers(466, (8, 40, 100)) * 3 - 1.95, 0, 1)
    return grey(c * (1 + 0.28 * scuff))


def drawn(wide, high, draw, more=3):
    """What `draw` paints on a sheet of 1 by high/wide, in sRGB."""
    from PIL import Image, ImageDraw

    im = Image.new("RGB", (wide * more, high * more))
    draw(ImageDraw.Draw(im), wide * more)
    return np.asarray(im.resize((wide, high), Image.LANCZOS), float) / 255


def rgb(*c):
    return tuple(int(255 * v) for v in c)


def heron_(d, w, at, s, tone=(0.55, 0.53, 0.47), dark=(0.17, 0.11, 0.08), way=1):
    """A heron that stands in the reeds and waits."""
    p = lambda *q: [((at[0] + way * x * s) * w, (at[1] + y * s) * w) for x, y in q]
    d.polygon(p((-0.34, 0.02), (-0.16, -0.14), (0.06, -0.16), (0.16, -0.06), (0.10, 0.06), (-0.10, 0.10), (-0.40, 0.12)), fill=rgb(*tone), outline=rgb(*dark))
    d.line(p((0.10, -0.08), (0.20, -0.20), (0.10, -0.32), (0.17, -0.46)), fill=rgb(*dark), width=max(2, int(0.075 * s * w)), joint="curve")
    d.line(p((0.10, -0.08), (0.20, -0.20), (0.10, -0.32), (0.17, -0.46)), fill=rgb(*(t * 1.25 for t in tone)), width=max(1, int(0.050 * s * w)), joint="curve")
    d.polygon(p((0.11, -0.50), (0.22, -0.50), (0.44, -0.44), (0.21, -0.43), (0.13, -0.44)), fill=rgb(0.66, 0.47, 0.20), outline=rgb(*dark))
    d.line(p((0.14, -0.49), (0.0, -0.53), (-0.10, -0.50)), fill=rgb(*dark), width=max(1, int(0.022 * s * w)))
    d.polygon(p((-0.30, 0.00), (-0.06, -0.08), (0.02, 0.02), (-0.20, 0.07), (-0.42, 0.10)), fill=rgb(*(t * 0.62 for t in tone)))
    for a in (-0.03, 0.05):
        d.line(p((a, 0.07), (a + 0.02, 0.28), (a - 0.01, 0.48)), fill=rgb(0.55, 0.36, 0.17), width=max(1, int(0.026 * s * w)))


def reeds_(d, w, x, y, high, count, seed, tones=((0.33, 0.36, 0.19), (0.44, 0.42, 0.20), (0.26, 0.29, 0.17))):
    r = np.random.default_rng(seed)
    for _ in range(count):
        a, h, lean = r.uniform(*x), high * r.uniform(0.55, 1.1), r.uniform(-0.25, 0.25)
        b = y + r.uniform(-0.01, 0.01)
        t = tones[int(r.integers(len(tones)))]
        d.polygon([((a - 0.0035) * w, b * w), ((a + 0.0035) * w, b * w), ((a + lean * h) * w, (b - h) * w)], fill=rgb(*t))
        if r.random() < 0.4:
            c, e = a + lean * h * 0.86, b - h * 0.86
            d.ellipse([((c - 0.0055) * w), (e - 0.022) * w, (c + 0.0055) * w, (e + 0.022) * w], fill=rgb(0.34, 0.20, 0.11))


def cushion():
    """Needlework on the front of a cushion: a heron, in wools that have lost their colour."""
    def draw(d, w):
        d.rectangle([0, 0, w, w], fill=rgb(0.20, 0.135, 0.095))
        for a, t in ((0.045, (0.58, 0.42, 0.20)), (0.075, (0.20, 0.135, 0.095)), (0.095, (0.42, 0.14, 0.095)), (0.115, (0.24, 0.17, 0.115))):
            d.rectangle([a * w, a * w, (1 - a) * w, (1 - a) * w], fill=rgb(*t))
        d.polygon([(0.115 * w, 0.72 * w), (0.885 * w, 0.68 * w), (0.885 * w, 0.885 * w), (0.115 * w, 0.885 * w)], fill=rgb(0.20, 0.27, 0.29))
        for k in range(7):
            y = 0.735 + 0.022 * k
            d.line([((0.13 + 0.05 * (k % 3)) * w, y * w), ((0.55 + 0.1 * (k % 4)) * w, (y - 0.006) * w)], fill=rgb(0.42, 0.47, 0.45), width=int(0.006 * w))
        reeds_(d, w, (0.14, 0.34), 0.80, 0.42, 16, 5)
        reeds_(d, w, (0.72, 0.87), 0.78, 0.34, 11, 6)
        heron_(d, w, (0.53, 0.52), 0.62, (0.62, 0.59, 0.50))
        r = np.random.default_rng(8)
        for _ in range(24):
            a, b = r.uniform(0.15, 0.85), r.uniform(0.15, 0.45)
            s = r.uniform(0.010, 0.016)
            for e in range(5):
                q = TAU * e / 5
                d.ellipse([(a + s * cos(q) - s * 0.6) * w, (b + s * sin(q) - s * 0.6) * w, (a + s * cos(q) + s * 0.6) * w, (b + s * sin(q) + s * 0.6) * w], fill=rgb(*((0.62, 0.30, 0.20), (0.66, 0.53, 0.28))[int(r.integers(2))]))
    n = paint.N
    c = drawn(n, n, draw)
    # Every stitch is a small slanted square.
    k = 80
    i, j = np.floor(paint.X * k) / k, np.floor(paint.Y * k) / k
    c = c[(j * n).astype(int), (i * n).astype(int)] * 0.55 + c * 0.45
    u, v = (paint.X * k) % 1, (paint.Y * k) % 1
    return c * (0.84 + 0.22 * np.clip(1 - np.abs(u - v) * 1.6, 0, 1))[..., None] * (0.88 + 0.2 * layers(471, (4, 30)))[..., None]


def by_hand(c, seed, much=1.0):
    """Makes of a drawing what a hand did with a brush on cloth or wood: no line is as thick or as dark all along, no colour lies even,
    and no edge is where the ruler had it."""
    h, w = c.shape[:2]
    size(1024)
    cut = lambda f: f[:h, :w]
    dx, dy = ((cut(field(seed + e, 40)) - 0.5) * 2.2 + (cut(field(seed + 2 + e, 12)) - 0.5) * 4.5 for e in (0, 1))
    y, x = np.mgrid[:h, :w]
    c = c[np.clip(np.round(y + dy * much).astype(int), 0, h - 1), np.clip(np.round(x + dx * much).astype(int), 0, w - 1)]
    soft = c
    for axis in (0, 1):
        soft = sum(np.roll(soft, k, axis) for k in range(-4, 5)) / 9
    # The dark lines: in some places the brush was nearly dry.
    line = np.clip((soft.mean(2) - c.mean(2)) * 7, 0, 1)
    dry = np.clip(cut(field(seed + 5, 26)) * 2.6 - 0.45, 0, 1)
    c = mix(c, soft * 0.94, line * dry * 0.85)
    # The strokes, and where the colour pooled and dried darker.
    stroke = cut(field(seed + 6, 70, 1.2, (1, 5))) * 0.5 + cut(field(seed + 7, 60, 1.2, (5, 1))) * 0.5
    pool = cut(layers(seed + 8, (6, 17, 40)))
    return np.clip(c * (0.86 + 0.28 * stroke)[..., None] * (0.80 + 0.40 * pool)[..., None], 0, 1)


def hanging(wide, high):
    """A stained cloth, which is what one has who cannot pay for a woven one. Colour and glue on linen: the river with its boats, the
    city behind it with the great church, and Saint Vhairé of the Ford who carries her lamp over dry. It is from before the Serle was moved."""
    from PIL import Image

    dark = (0.30, 0.205, 0.135)

    def draw(d, w):
        h = w * high / wide
        line = lambda q, t=0.0028, c=dark: d.line([(x * w, y * w) for x, y in q], fill=rgb(*c), width=max(1, int(0.72 * t * w)), joint="curve")
        shape = lambda q, c, edge=dark, t=0.0026: (d.polygon([(x * w, y * w) for x, y in q], fill=rgb(*c)), line([*q, q[0]], t, edge) if edge else None)
        H = high / wide
        d.rectangle([0, 0, w, h], fill=rgb(0.77, 0.69, 0.52))
        r = np.random.default_rng(91)
        # The sky with its two suns, and hills.
        for k in range(18):
            y = 0.06 + 0.012 * k
            d.line([(0, y * w), (w, (y + 0.004 * sin(k)) * w)], fill=rgb(0.74 - 0.004 * k, 0.68 - 0.003 * k, 0.53), width=int(0.007 * w))
        hills = [(x, 0.285 - 0.045 * sin(2.2 * x * pi + 0.5) ** 2 - 0.018 * sin(13 * x)) for x in np.linspace(0, 1, 40)]
        shape([*hills, (1, 0.42), (0, 0.42)], (0.56, 0.52, 0.34))
        for a, b in ((0.06, 0.30), (0.13, 0.285), (0.19, 0.305), (0.60, 0.29), (0.665, 0.275), (0.90, 0.285), (0.955, 0.30)):
            line([(a, b + 0.03), (a, b)], 0.006, (0.34, 0.22, 0.13))
            for _ in range(7):
                x, y, s = a + r.normal(0, 0.012), b - 0.012 + r.normal(0, 0.010), r.uniform(0.008, 0.014)
                d.ellipse([(x - s) * w, (y - s) * w, (x + s) * w, (y + s) * w], fill=rgb(*(np.array((0.36, 0.385, 0.20)) * r.uniform(0.8, 1.15))), outline=rgb(0.25, 0.235, 0.13))
        # The city: a wall with towers, roofs, and the church with its rose.
        base = 0.325
        for k in range(26):
            x = 0.245 + 0.0125 * k + r.uniform(-0.003, 0.003)
            s, top = r.uniform(0.011, 0.018), base - r.uniform(0.035, 0.075)
            shape([(x - s, base), (x - s, top), (x, top - s * 1.2), (x + s, top), (x + s, base)], [(0.70, 0.60, 0.44), (0.63, 0.52, 0.37), (0.68, 0.55, 0.43)][k % 3], t=0.0018)
            shape([(x - s * 1.15, top + 0.001), (x, top - s * 1.25), (x + s * 1.15, top + 0.001)], [(0.53, 0.25, 0.155), (0.45, 0.235, 0.16)][k % 2], t=0.0018)
        for x, t in ((0.375, 0.100), (0.455, 0.100)):
            shape([(x - 0.016, base - 0.03), (x - 0.016, t), (x, t - 0.048), (x + 0.016, t), (x + 0.016, base - 0.03)], (0.735, 0.655, 0.50))
            for y in np.arange(t + 0.02, base - 0.06, 0.032):
                shape([(x - 0.005, y + 0.02), (x - 0.005, y + 0.005), (x, y - 0.002), (x + 0.005, y + 0.005), (x + 0.005, y + 0.02)], dark, None)
        shape([(0.391, base - 0.03), (0.391, 0.165), (0.415, 0.130), (0.439, 0.165), (0.439, base - 0.03)], (0.755, 0.675, 0.515))
        for s, c in ((0.0195, (0.47, 0.17, 0.11)), (0.013, (0.72, 0.52, 0.20)), (0.0055, (0.23, 0.30, 0.35))):
            d.ellipse([(0.415 - s) * w, (0.198 - s) * w, (0.415 + s) * w, (0.198 + s) * w], fill=rgb(*c), outline=rgb(*dark))
        wall = [(0.225 + 0.37 * k / 36, base - 0.028 - 0.007 * (k % 2)) for k in range(37) for _ in (0, 1)]
        wall = [(a[0], b[1]) for a, b in zip(wall[1:], wall)]
        shape([(0.225, base + 0.014), *wall, (0.595, base + 0.014)], (0.69, 0.595, 0.445))
        for x in (0.225, 0.315, 0.505, 0.595):
            shape([(x - 0.017, base + 0.018), (x - 0.017, base - 0.058), (x + 0.017, base - 0.058), (x + 0.017, base + 0.018)], (0.72, 0.625, 0.47))
            shape([(x - 0.021, base - 0.056), (x, base - 0.092), (x + 0.021, base - 0.056)], (0.49, 0.235, 0.15))
        # The river, from the far left to the front.
        shape([(0, 0.345), (0.20, 0.338), (0.45, 0.352), (0.72, 0.338), (1, 0.352), (1, 0.50), (0.80, 0.545), (0.55, 0.60), (0.30, H), (0, H)], (0.385, 0.455, 0.435))
        for _ in range(95):
            x, y = r.uniform(0.01, 0.97), r.uniform(0.36, 0.62)
            if x > 0.35 and y > 0.56:
                continue
            l = r.uniform(0.015, 0.05)
            line([(x, y), (x + l / 3, y - 0.004), (x + 2 * l / 3, y), (x + l, y - 0.004)], 0.0016, (0.60, 0.645, 0.57) if r.random() < 0.6 else (0.25, 0.315, 0.315))

        def boat(x, y, s, load, way=1):
            q = lambda *them: [(x + way * s * a, y + s * b) for a, b in them]
            shape(q((-0.50, -0.10), (-0.38, 0.06), (0.36, 0.06), (0.52, -0.13), (0.34, -0.055), (-0.34, -0.055)), (0.45, 0.27, 0.15))
            line(q((-0.44, -0.03), (0.42, -0.03)), 0.0016)
            for a, t in load:
                shape(q((a - 0.055, -0.055), (a - 0.06, -0.13), (a, -0.165), (a + 0.06, -0.13), (a + 0.055, -0.055)), t, t=0.0018)
            line(q((-0.30, -0.06), (-0.16, -0.62)), 0.0030, (0.40, 0.245, 0.13))
            shape(q((-0.27, -0.05), (-0.275, -0.25), (-0.235, -0.31), (-0.185, -0.25), (-0.18, -0.05)), (0.49, 0.18, 0.115), t=0.0018)
            d.ellipse([c * w for c in (x + way * s * -0.235 - s * 0.036, y - s * 0.385, x + way * s * -0.235 + s * 0.036, y - s * 0.305)], fill=rgb(0.74, 0.56, 0.42), outline=rgb(*dark))

        boat(0.11, 0.425, 0.15, ((0.02, (0.70, 0.60, 0.40)), (0.15, (0.64, 0.53, 0.34))))
        boat(0.885, 0.400, 0.115, ((0.0, (0.62, 0.50, 0.32)), (0.12, (0.72, 0.62, 0.43)), (0.24, (0.60, 0.47, 0.30))), -1)
        # The saint, as tall as the towers, in the middle of the stream.
        x, y, s = 0.655, 0.315, 0.27
        q = lambda *them: [(x + s * a, y + s * b) for a, b in them]
        shape(q((-0.17, 0.92), (-0.13, 0.35), (-0.16, 0.14), (-0.07, 0.02), (0.07, 0.02), (0.15, 0.14), (0.13, 0.35), (0.20, 0.92), (0.03, 0.985)), (0.40, 0.205, 0.125), t=0.0032)
        shape(q((-0.05, 0.92), (-0.03, 0.10), (0.04, 0.10), (0.07, 0.93)), (0.72, 0.64, 0.48), t=0.002)
        for a in (-0.11, -0.075, 0.10, 0.14):
            line(q((a * 0.75, 0.38), (a, 0.90)), 0.002)
        d.ellipse([(x - 0.115 * s) * w, (y - 0.225 * s) * w, (x + 0.115 * s) * w, (y + 0.005 * s) * w], fill=rgb(0.74, 0.55, 0.23), outline=rgb(*dark), width=int(0.0022 * w))
        d.ellipse([(x - 0.056 * s) * w, (y - 0.185 * s) * w, (x + 0.056 * s) * w, (y - 0.04 * s + 0.018 * s) * w], fill=rgb(0.77, 0.61, 0.46), outline=rgb(*dark), width=int(0.002 * w))
        shape(q((-0.065, -0.05), (-0.072, -0.16), (0.0, -0.205), (0.072, -0.16), (0.065, -0.05), (0.045, -0.15), (-0.045, -0.15)), (0.74, 0.68, 0.53), t=0.0016)
        # The face is turned to her lamp: the one side of it lies in shade, and time has taken the rest.
        shape(q((-0.050, -0.15), (-0.015, -0.165), (-0.018, -0.10), (-0.028, -0.055), (-0.048, -0.075)), (0.66, 0.49, 0.35), None)
        line(q((-0.026, -0.112), (-0.010, -0.110)), 0.0022, (0.44, 0.31, 0.21))
        line(q((0.014, -0.110), (0.030, -0.113)), 0.0022, (0.44, 0.31, 0.21))
        for a, b, c_ in ((-0.10, -0.145, (0.31, 0.150, 0.095)), (-0.055, -0.085, (0.31, 0.150, 0.095)), (0.075, 0.115, (0.49, 0.265, 0.165)), (0.11, 0.165, (0.31, 0.150, 0.095))):
            shape(q((a, 0.30), (a + 0.018, 0.32), (b + 0.035, 0.90), (b, 0.91)), c_, None)
        shape(q((0.10, 0.13), (0.30, -0.04), (0.335, 0.005), (0.15, 0.25)), (0.40, 0.205, 0.125))
        shape(q((0.275, -0.05), (0.275, -0.17), (0.325, -0.215), (0.375, -0.17), (0.375, -0.05)), (0.80, 0.61, 0.25))
        line(q((0.325, -0.06), (0.325, -0.15)), 0.004, (0.60, 0.22, 0.12))
        for k in range(9):
            a = pi * (0.05 + 0.9 * k / 8)
            line(q((0.325 + 0.085 * cos(a), -0.12 - 0.11 * sin(a)), (0.325 + 0.125 * cos(a), -0.12 - 0.17 * sin(a))), 0.0022, (0.68, 0.46, 0.17))
        line(q((-0.145, 0.16), (-0.24, 0.42), (-0.22, 0.44)), 0.010, (0.40, 0.205, 0.125))
        line(q((-0.235, -0.28), (-0.225, 0.95)), 0.0042, (0.41, 0.25, 0.14))
        for k in range(5):
            line(q((-0.28 - 0.03 * k, 0.90 + 0.012 * k), (0.30 + 0.03 * k, 0.895 + 0.012 * k)), 0.0022, (0.62, 0.66, 0.585))
        # The near bank, with a heron, reeds, and fish that one sees in the water.
        shape([(0.33, H), (0.55, 0.598), (0.80, 0.543), (1, 0.498), (1, H)], (0.47, 0.435, 0.235))
        for _ in range(70):
            a = r.uniform(0.45, 0.99)
            b = r.uniform(max(0.50, 0.63 - 0.15 * (a - 0.4) / 0.6), H - 0.035)
            line([(a, b), (a + r.uniform(-0.006, 0.006), b - r.uniform(0.008, 0.02))], 0.0016, (0.30, 0.30, 0.15))
        for _ in range(26):
            a, b = r.uniform(0.62, 0.985), r.uniform(0.575, H - 0.045)
            for e in range(5):
                g = TAU * e / 5
                d.ellipse([(a + 0.0050 * cos(g) - 0.0034) * w, (b + 0.0050 * sin(g) - 0.0034) * w, (a + 0.0050 * cos(g) + 0.0034) * w, (b + 0.0050 * sin(g) + 0.0034) * w], fill=rgb(*((0.64, 0.27, 0.17), (0.74, 0.66, 0.48))[int(e + a * 50) % 2]))
        for a, b, t in ((0.13, 0.56, 1), (0.23, 0.60, -1), (0.38, 0.54, 1)):
            shape([(a - 0.028 * t, b), (a, b - 0.011), (a + 0.026 * t, b), (a + 0.040 * t, b - 0.010), (a + 0.040 * t, b + 0.010), (a + 0.026 * t, b), (a, b + 0.011)], (0.55, 0.57, 0.47), t=0.0016)
        reeds_(d, w, (0.03, 0.10), 0.635, 0.17, 24, 11)
        reeds_(d, w, (0.47, 0.60), 0.615, 0.13, 26, 12)
        heron_(d, w, (0.800, 0.520), 0.125, (0.60, 0.575, 0.48), way=-1)
        # The border: a stem that winds round a red field.
        edge = 0.036
        for box in ((0, 0, 1, edge), (0, H - edge, 1, H), (0, 0, edge, H), (1 - edge, 0, 1, H)):
            d.rectangle([v * w for v in box], fill=rgb(0.45, 0.185, 0.12))
        for box in ((edge, edge, 1 - edge, edge + 0.005), (edge, H - edge - 0.005, 1 - edge, H - edge), (edge, edge, edge + 0.005, H - edge), (1 - edge - 0.005, edge, 1 - edge, H - edge)):
            d.rectangle([v * w for v in box], fill=rgb(0.74, 0.62, 0.40))
        for run, at_ in ((1, lambda s, o: (s, edge / 2 + o)), (1, lambda s, o: (s, H - edge / 2 + o)), (H, lambda s, o: (edge / 2 + o, s)), (H, lambda s, o: (1 - edge / 2 + o, s))):
            n = round(run / 0.055)
            line([at_(run * k / (n * 8), 0.0085 * sin(pi * k / 4)) for k in range(n * 8 + 1)], 0.0034, (0.74, 0.62, 0.40))
            for k in range(n):
                a, o = at_(run * (k + 0.5) / n, 0.0), 0.0075
                d.ellipse([(a[0] - o) * w, (a[1] - o) * w, (a[0] + o) * w, (a[1] + o) * w], fill=rgb(0.735, 0.55, 0.27))

    c = by_hand(drawn(wide, high, draw, 3), 460)
    # Fifty years on a wall: the glue has let go of some of it, and where it was rolled up it has cracked across.
    size(1024)
    keep = (slice(0, high), slice(0, wide))
    worn = np.clip(layers(481, (5, 22, 120)) * 1.9 - 0.80, 0, 0.60)[keep]
    c = mix(c, (0.64, 0.555, 0.42), 0.27 + worn * 0.73)
    # It has lain folded too, and the glue broke along the folds.
    for at_, axis in ((0.335, 1), (0.665, 1), (0.50, 0)):
        n = (wide, high)[1 - axis]
        run = at_ * n + 3 * np.sin(np.arange((high, wide)[1 - axis]) / 37 + at_ * 9)
        gap = np.abs((np.arange(n)[None] - run[:, None]) if axis else (np.arange(n)[:, None] - run[None]))
        broken = np.clip(1 - gap / (1.5 + 5 * field(489, 50)[keep]), 0, 1)
        c = mix(c, (0.66, 0.58, 0.45), broken * 0.7)
        c *= (1 - 0.16 * np.exp(-((gap / 7.0) ** 2)))[..., None]
    for k in range(9):
        x = (k + 0.5) / 9 * wide + 5 * np.sin(np.arange(high) / 50 + k)
        gap = np.abs(np.arange(wide)[None] - x[:, None])
        c *= (1 - 0.10 * np.clip(1 - gap / 2.2, 0, 1))[..., None]
    damp = np.clip(layers(485, (3, 9))[keep] * 2 - 1.1 + 0.5 * np.clip(np.arange(high) / high - 0.72, 0, 1)[:, None], 0, 0.5)
    c = mix(c, c * (0.80, 0.72, 0.60), damp)
    return c * threads(487, 0.06)[keep][..., None]


# ------------------------------------------------------------------------------------------------- things
def clay():
    """What has no picture of its own: nearly even, with a little dirt."""
    return grey(0.735 + 0.07 * (layers(501, (4, 14, 60)) - 0.5) + 0.05 * (field(502, 100) - 0.5))


def iron():
    """Forged iron that has been rubbed with fat and soot."""
    grain = layers(511, (14, 45, 100))
    c = grey(0.66 + 0.20 * (grain - 0.5)) * lit(layers(513, (14, 30)), 0.5)[..., None]
    return mix(c, (0.95, 0.60, 0.37), np.clip(layers(515, (7, 26, 80)) * 2.6 - 1.65, 0, 0.45))


# The room as it is seen in a thing of metal: its corners, where one looks from, and the window. U, height and V, as on the plan.
WITHIN, MIDDLE = ((9.0, 0.0, 21.1), (14.85, 2.55, 27.85)), (12.2, 1.35, 24.6)
PANE = ((11.62, 0.98), (12.62, 1.98))


def seen_from_the_middle(way):
    """Where in the picture of the room each way lies. The window wall is in its middle, where there is most room, and its edge is the wall
    behind one."""
    way = np.asarray(way, float)
    way = way / np.linalg.norm(way, axis=-1, keepdims=True)
    far = (np.arccos(np.clip(way[..., 2], -1, 1)) / pi) ** 0.62
    flat = np.maximum(np.hypot(way[..., 0], way[..., 1]), 1e-9)
    return np.stack([0.5 + 0.5 * far * way[..., 0] / flat, 0.5 - 0.5 * far * way[..., 1] / flat], -1)


def reflected(p, n, eye):
    """Where in that picture one who stands at `eye` sees what is mirrored at `p`, when the surface there faces `n`. All three as U, height, V."""
    p, n = np.asarray(p, float), np.asarray(n, float)
    v = p - eye
    v = v / np.linalg.norm(v, axis=-1, keepdims=True)
    r = v - 2 * (v * n).sum(-1, keepdims=True) * n
    with np.errstate(divide="ignore"):
        wall = np.where(r > 0, (np.array(WITHIN[1]) - p) / r, (np.array(WITHIN[0]) - p) / r)
    wall = np.where(np.abs(r) < 1e-9, 1e9, wall)
    return seen_from_the_middle(p + r * np.maximum(wall.min(-1, keepdims=True), 0.05) - np.array(MIDDLE))


def round_about(d):
    """What one sees from the middle of the room along each of the ways `d`: the window, the pale lime over dark boards, the beams, the red bed."""
    lo, hi, c = (np.array(e) for e in (*WITHIN, MIDDLE))
    with np.errstate(divide="ignore", invalid="ignore"):
        t = np.where(d > 0, (hi - c) / d, (lo - c) / d)
    t = np.where(np.abs(d) < 1e-9, 1e9, t)
    which, h = t.argmin(-1), c + d * t.min(-1)[..., None]
    u, high, v = h[..., 0], h[..., 1], h[..., 2]
    near = np.exp(-np.hypot(u - 12.1, v - 27.0) / 1.9)
    out = np.where((high > 1.16)[..., None], (0.40, 0.355, 0.265), (0.060, 0.042, 0.026))
    out = np.where(((high > 1.30) & (high < 1.34))[..., None], (0.13, 0.045, 0.025), out)
    side = np.where(which == 0, v, u)
    out = np.where((np.abs((side + 0.6) % 1.9 - 0.95) < 0.08)[..., None], (0.030, 0.021, 0.014), out)
    out = np.where(((which == 0) & (u < 10) & (v > 22.4) & (v < 24.4) & (high < 2.05))[..., None], (0.105, 0.022, 0.012), out)
    out = out * (0.45 + 1.0 * near)[..., None]
    floor = np.array((0.155, 0.115, 0.075)) * (0.40 + 2.4 * near)[..., None] * np.where(np.abs(u % 0.28 - 0.14) > 0.13, 0.5, 1.0)[..., None]
    roof = np.where((v % 0.62 < 0.17)[..., None], (0.011, 0.008, 0.006), (0.030, 0.022, 0.016)) * (0.6 + 1.2 * near)[..., None]
    out = np.where((which == 1)[..., None], np.where((d[..., 1] > 0)[..., None], roof, floor), out)
    (a, e), (b, f) = PANE
    there = (which == 2) & (d[..., 2] > 0) & (u > a) & (u < b) & (high > e) & (high < f)
    bars = np.abs((u - a) % 0.25 - 0.125) > 0.112
    return np.where(there[..., None], np.where(bars[..., None], (0.25, 0.25, 0.25), (1.0, 1.0, 0.97)), out)


def blurred(c, times):
    for axis in (0, 1) * times:
        c = sum(np.roll(c, k, axis) * w for k, w in ((-2, 0.08), (-1, 0.24), (0, 0.36), (1, 0.24), (2, 0.08)))
    return c


def room():
    """All that is round about, as pewter and latten show it that have been scoured with sand: one sees where it is light and not what it is."""
    x, y = 2 * paint.X - 1, 1 - 2 * paint.Y
    far = np.minimum(np.hypot(x, y), 1) ** (1 / 0.62)
    flat = np.maximum(np.hypot(x, y), 1e-9)
    c = blurred(round_about(np.stack([np.sin(pi * far) * x / flat, np.sin(pi * far) * y / flat, np.cos(pi * far)], -1)), 9)
    # It is scoured with sand every week, and goes dull again in spots.
    dull = 0.78 + 0.30 * layers(753, (7, 16, 34)) + 0.10 * (field(754, 60) - 0.5)
    return np.clip(c ** 0.66 * 1.10 * dull[..., None], 0, 1) ** (1 / 2.2)


def mirror():
    """The same in her mirror of tin, which is small and round as a lid."""
    x, y = 2 * paint.X - 1, 1 - 2 * paint.Y + 0.10
    far, flat = np.hypot(x, y) * 1.05, np.maximum(np.hypot(x, y), 1e-9)
    c = round_about(np.stack([np.sin(far) * x / flat, np.sin(far) * y / flat, np.cos(far)], -1))
    spots = np.clip(layers(751, (5, 13)) * 6 - 4.2, 0, 1)
    # By night the window is dark and the mirror the same, so it is no lighter in it than the wall.
    c = blurred(np.minimum(c, 0.24), 7) * (0.95 - 0.30 * np.clip(np.hypot(x, y - 0.10) - 0.55, 0, 1))[..., None]
    return np.clip(mix(c, (0.07, 0.06, 0.05), 0.12 + 0.5 * spots), 0, 1) ** (1 / 2.2)


def coal():
    """Wood that has burnt to charcoal. To the left it is black and cracked across and along. To the right it has lain in the fire, and there
    it goes from red in its cracks, below, to white with ash, above."""
    x, y = paint.X, paint.Y
    bend = 0.035 * (field(741, 7) - 0.5)
    along = (x * 16 + bend * 30) % 1
    row = np.floor(x * 16 + bend * 30)
    step = (y * 13 + 0.37 * row * row % 1 + 0.25 * (field(742, 20) - 0.5) * 2) % 1
    crack = np.maximum(np.exp(-((np.minimum(along, 1 - along) / 0.10) ** 2)) * (0.35 + 0.65 * field(743, 9)), np.exp(-((np.minimum(step, 1 - step) / 0.06) ** 2)) * np.clip(field(744, 12) * 2.2 - 0.6, 0, 1))
    shine = layers(745, (9, 40))
    black = np.array((0.050, 0.047, 0.046)) * (0.55 + 1.15 * shine)[..., None] * (1 - 0.85 * crack)[..., None]
    t = np.clip((x - 0.5) * 2, 0, 1)
    # The skin of ash is soft and thickest above. Where it has cracked one sees down into the glow.
    ash = np.clip((t - 0.12) * 2.1 + 0.9 * (layers(746, (5, 12)) - 0.5), 0, 1)
    hot = np.clip(1.15 - 1.9 * t + 0.7 * (field(747, 8) - 0.5), 0, 1)
    burnt = mix(np.broadcast_to(np.array((0.070, 0.050, 0.044)), black.shape), np.array((0.205, 0.190, 0.176)) * (0.86 + 0.24 * shine)[..., None], ash)
    burnt = burnt * (1 - 0.42 * crack)[..., None] + np.array((0.90, 0.17, 0.018)) * (hot * (0.20 + 0.80 * crack))[..., None] + np.array((0.55, 0.10, 0.01)) * (np.clip(crack - 0.55, 0, 1) * (1 - hot) * field(748, 6) * 0.8)[..., None]
    return np.clip(np.where((x < 0.5)[..., None], black, burnt), 0, 1) ** (1 / 2.2)


def withy():
    """Willow wands over and under, with the stakes between them."""
    x, y = paint.X, paint.Y
    rows, stakes = 20, 8
    yy = y * rows + (field(541, 6) - 0.5) * 0.5
    j = np.floor(yy).astype(int) % rows
    v = yy % 1
    phase = np.cos(TAU * (x * stakes / 2 + 0.5 * (j % 2)))
    over = phase * 0.5 + 0.5
    round_ = np.sqrt(np.clip(1 - (2 * v - 1) ** 2, 0, 1))
    r = np.random.default_rng(6)
    tone = r.uniform(0.88, 1.08, rows)[j]
    c = mix((0.37, 0.26, 0.155), (0.66, 0.50, 0.325), round_ * (0.42 + 0.58 * over)) * tone[..., None]
    stake = np.clip(1 - np.abs((x * stakes + 0.5) % 1 - 0.5) / 0.14, 0, 1)
    c = mix(c, (0.42, 0.28, 0.16), stake * (over < 0.25) * 0.8)
    return c * (0.90 + 0.20 * field(542, 80, 1, (6, 1)))[..., None]


def cord():
    """Three strands laid up. The line runs up the picture, and lies four times across it."""
    x, y = paint.X, paint.Y
    t = (x * 4 + y * 6) % 1
    lay = np.sqrt(np.clip(1 - (2 * t - 1) ** 2, 0, 1))
    return grey((0.38 + 0.50 * lay) * (0.82 + 0.36 * field(551, 90, 1, (1, 3))))


def mat():
    """A mat of plaited rushes: flat plaits of three broad strands, sewn side by side, and the rushes in each strand lie along it."""
    x, y = paint.X, paint.Y
    strips, rows = 6, 9
    bent = x * strips + 0.05 * (field(565, 4) - 0.5)
    u, k = bent % 1, np.floor(bent).astype(int) % strips
    right, way = u > 0.5, np.where(k % 2, -1, 1)
    near = np.abs(u - 0.5) * 2
    # Each strand goes from the edge down under the middle, and the next one over it from the other side.
    slope = way * near * 1.15
    along = y * rows + slope + np.where(right, 0.5, 0.0) + 0.29 * k + (field(563, 9) - 0.5) * 0.16
    t, n = along % 1, np.floor(along).astype(int) % rows
    body = np.clip(np.minimum(t, 1 - t) / 0.16, 0, 1) ** 0.7
    tone = np.random.default_rng(9).uniform(0.78, 1.14, (strips, rows, 2))[k, n, right.astype(int)]
    rush = 0.5 + 0.5 * np.sin(TAU * (t * 5 + 0.25 * (field(566, 14) - 0.5)))
    c = mix((0.60, 0.505, 0.335), (0.69, 0.60, 0.42), field(567, 7)) * tone[..., None]
    c = c * (0.86 + 0.16 * rush)[..., None] * (0.52 + 0.48 * body)[..., None]
    c *= (1 - 0.34 * np.clip((near - 0.86) / 0.14, 0, 1) - 0.10 * np.clip((0.10 - near) / 0.10, 0, 1))[..., None]
    c = mix(c, (0.42, 0.33, 0.21), np.clip(layers(561, (3, 8)) * 1.8 - 1.0, 0, 0.45))
    return c * (0.93 + 0.14 * field(562, 120, 1, (4, 1)))[..., None]


def glaze():
    """Salt-glazed stoneware from down the river: the brown has run together in freckles."""
    spot = np.clip(field(571, 62, 1.5) * 3.4 - 1.5, 0, 1)
    ring = np.sin(TAU * (paint.Y * 15 + field(572, 3) * 0.4)) * 0.5 + 0.5
    return grey((0.64 + 0.10 * spot + 0.04 * ring) * (0.84 + 0.32 * layers(573, (2, 5))))


def ash():
    """Fine and grey as flour, with a cinder here and there."""
    c = mix((0.565, 0.545, 0.515), (0.655, 0.635, 0.605), layers(581, (5, 18, 90)))
    c = mix(c, (0.33, 0.30, 0.28), rare(field(583, 50), 0.02) * 0.6)
    return c * lit(layers(584, (7, 20)), 0.16)[..., None] * (0.97 + 0.06 * field(585, 120))[..., None]


def crust():
    crack = np.abs(field(591, 8) - 0.5) * 2
    c = mix((0.45, 0.27, 0.14), (0.68, 0.46, 0.25), layers(592, (3, 9, 70)))
    c = mix(c, (0.80, 0.72, 0.58), np.clip(layers(595, (5, 40)) * 2.2 - 1.05, 0, 0.45))
    return c * np.clip(0.70 + crack * 4, 0, 1)[..., None]


def leaf():
    """Small leaves, close, for what grows in a pot. The tint is the brush's."""
    r = np.random.default_rng(17)
    x, y = paint.X, paint.Y
    c = np.full(x.shape, 0.16)
    for k in range(260):
        a, b, t, s = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0, TAU), r.uniform(0.03, 0.055)
        dx, dy = (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5
        u, v = dx * cos(t) + dy * sin(t), dy * cos(t) - dx * sin(t)
        d = np.hypot(u / s, v / (s * 0.36))
        on = d < 1
        c = np.where(on, (0.35 + 0.5 * k / 260) * (1 - 0.25 * (np.abs(v) < s * 0.03)) * (1 - 0.2 * d), c)
    return grey(c)


def saint():
    """The panel on the widow's shelf: Maren among her reeds, on gold that is only yellow."""
    def draw(d, w):
        dark = (0.20, 0.12, 0.08)
        d.rectangle([0, 0, w, w], fill=rgb(0.70, 0.49, 0.18))
        for k in range(14):
            for j in range(14):
                a, b = (k + 0.5 * (j % 2)) / 14, j / 14
                d.ellipse([(a - 0.008) * w, (b - 0.008) * w, (a + 0.008) * w, (b + 0.008) * w], fill=rgb(0.57, 0.37, 0.13))
        q = lambda *them: [(x * w, y * w) for x, y in them]
        d.polygon(q((0, 0.80), (0.3, 0.77), (0.7, 0.79), (1, 0.76), (1, 1), (0, 1)), fill=rgb(0.20, 0.29, 0.30))
        d.ellipse([0.34 * w, 0.09 * w, 0.66 * w, 0.41 * w], fill=rgb(0.78, 0.59, 0.24), outline=rgb(0.50, 0.32, 0.12), width=int(0.006 * w))
        blue, deep, high = (0.135, 0.175, 0.255), (0.075, 0.100, 0.155), (0.215, 0.270, 0.350)
        d.polygon(q((0.24, 0.90), (0.29, 0.58), (0.36, 0.43), (0.405, 0.35), (0.41, 0.22), (0.455, 0.155), (0.52, 0.145), (0.575, 0.18), (0.60, 0.25), (0.60, 0.36), (0.65, 0.44), (0.71, 0.58), (0.76, 0.90)), fill=rgb(*blue))
        d.polygon(q((0.44, 0.90), (0.455, 0.56), (0.49, 0.42), (0.53, 0.42), (0.555, 0.56), (0.575, 0.90)), fill=rgb(0.42, 0.13, 0.09))
        d.polygon(q((0.515, 0.90), (0.525, 0.44), (0.53, 0.42), (0.555, 0.56), (0.575, 0.90)), fill=rgb(0.31, 0.085, 0.065))
        # The face leans a little, with the light from the left.
        d.ellipse([0.452 * w, 0.195 * w, 0.558 * w, 0.345 * w], fill=rgb(0.69, 0.53, 0.38))
        d.polygon(q((0.515, 0.20), (0.556, 0.235), (0.558, 0.29), (0.525, 0.343), (0.505, 0.345), (0.522, 0.29), (0.512, 0.25)), fill=rgb(0.53, 0.37, 0.25))
        d.polygon(q((0.478, 0.335), (0.532, 0.335), (0.528, 0.40), (0.485, 0.40)), fill=rgb(0.50, 0.35, 0.24))
        for a, b in (((0.470, 0.258), (0.492, 0.262)), ((0.514, 0.262), (0.536, 0.257))):
            d.line(q(a, b), fill=rgb(0.34, 0.21, 0.14), width=int(0.006 * w))
        d.line(q((0.505, 0.262), (0.500, 0.295)), fill=rgb(0.55, 0.39, 0.27), width=int(0.006 * w))
        d.line(q((0.492, 0.317), (0.514, 0.316)), fill=rgb(0.47, 0.25, 0.18), width=int(0.006 * w))
        reeds_(d, w, (0.06, 0.28), 0.95, 0.62, 26, 21)
        reeds_(d, w, (0.74, 0.95), 0.95, 0.60, 24, 22)
        for a, b, c_, t_ in ((0.34, 0.29, deep, 0.030), (0.385, 0.355, high, 0.012), (0.40, 0.385, deep, 0.022), (0.625, 0.655, deep, 0.034), (0.665, 0.715, deep, 0.020), (0.600, 0.610, high, 0.010), (0.315, 0.262, high, 0.010)):
            d.line(q(((a + 0.5) / 2 + 0.01 * (a > 0.5) - 0.01 * (a < 0.5), 0.47), (a, 0.66), (b, 0.89)), fill=rgb(*c_), width=int(t_ * w))
        # Her hands, and the small lamp in them.
        d.polygon(q((0.425, 0.60), (0.47, 0.565), (0.505, 0.585), (0.545, 0.565), (0.580, 0.605), (0.53, 0.640), (0.465, 0.640)), fill=rgb(0.63, 0.47, 0.33))
        d.polygon(q((0.505, 0.585), (0.545, 0.565), (0.580, 0.605), (0.53, 0.640)), fill=rgb(0.49, 0.34, 0.23))
        d.polygon(q((0.478, 0.575), (0.490, 0.520), (0.503, 0.500), (0.516, 0.520), (0.526, 0.575)), fill=rgb(0.86, 0.68, 0.33))
        d.rectangle([0, 0, w - 1, w - 1], outline=rgb(0.33, 0.14, 0.09), width=int(0.045 * w))
    c = drawn(paint.N, paint.N, draw)
    small_ = paint.N
    c = by_hand(c, 620, 0.5)
    crack = np.clip(1 - np.abs(field(630, 22) - 0.5) * 30, 0, 1) + np.clip(1 - np.abs(field(631, 31) - 0.5) * 30, 0, 1)
    c *= (1 - 0.35 * np.clip(crack, 0, 1))[:small_, :small_, None]
    size(small_)
    c = c * (0.62 + 0.42 * np.clip(paint.Y * 2.2, 0, 1) * (0.75 + 0.5 * layers(613, (3, 9))))[..., None]
    return mix(c, (0.36, 0.24, 0.14), np.clip(layers(611, (5, 20, 70)) * 2.4 - 1.35, 0, 0.45))


def straw():
    """Flax that has been hackled, and straw: long soft stalks, all one way."""
    c = strands(621, 1500, ((0.66, 0.575, 0.42), (0.72, 0.64, 0.49), (0.60, 0.51, 0.36)), (0.004, 0.009), (0.4, 0.95), (0.42, 0.34, 0.22), 0.07)
    x, y = paint.X, paint.Y
    return np.clip(c * 0.6 + 0.4 * np.array((0.62, 0.54, 0.39)) * (0.8 + 0.4 * field(622, 30, 1, (6, 1)))[..., None], 0, 1)


def crumb():
    """The inside of a loaf of rye and barley: grey-brown, close, with holes of every size."""
    c = mix((0.68, 0.555, 0.385), (0.76, 0.645, 0.47), layers(761, (6, 18)))
    for seed, n, much, deep in ((762, 17, 5.4, 0.30), (763, 40, 4.4, 0.22)):
        hole = np.clip(field(seed, n) * 7 - much, 0, 1)
        c = c * (1 - deep * hole + 0.10 * np.roll(hole, -2, 0) * (1 - hole))[..., None]
    return c * (0.94 + 0.12 * field(764, 90))[..., None]


def curd():
    """Old hard cheese where the knife has gone: it breaks in flakes, and is darker where it has dried."""
    crack = np.abs(field(771, 5) + 0.25 * (field(772, 17) - 0.5) - 0.5)
    c = mix((0.80, 0.625, 0.33), (0.70, 0.50, 0.225), layers(773, (3, 9)))
    c = c * (1 - 0.20 * np.clip(1 - crack / 0.020, 0, 1) * field(774, 5))[..., None]
    return c * (1 - 0.10 * np.clip(field(775, 22) * 7 - 5.0, 0, 1))[..., None] * lit(layers(776, (7, 20)) * 1.2, 0.05)[..., None]


def yarn():
    """A ball of wool as a map of the world has it: each turn of the hand laid a band of threads round it, over those that were there."""
    x, y = paint.X, paint.Y
    lon, lat = TAU * x, pi * (y - 0.5)
    at = np.stack([np.cos(lat) * np.cos(lon), np.sin(lat), np.cos(lat) * np.sin(lon)], -1)
    r = np.random.default_rng(781)
    out = np.full(x.shape, 0.30)
    for k in range(34):
        n = r.normal(size=3) * (1, 0.55, 1)
        n /= np.linalg.norm(n)
        far = at @ n - r.uniform(-0.35, 0.35)
        wide = r.uniform(0.10, 0.17)
        on = np.abs(far) < wide
        count = round(wide * 2 / 0.050)
        thread = (far / wide * 0.5 + 0.5) * count % 1
        # Two strands that are twisted round each other.
        round_ = np.cross(at, n)
        along = np.arctan2(at @ np.cross(n, (0.3, 0.9, 0.2)), at @ np.cross(n, np.cross(n, (0.3, 0.9, 0.2))))
        ply = 0.90 + 0.14 * np.cos(along * 46 + thread * 5)
        out = np.where(on, (0.34 + 0.66 * np.sin(pi * thread) ** 0.7) * ply * (0.72 + 0.28 * min(1, k / 14)), out * np.where(np.abs(far) < wide + 0.035, 0.80, 1))
    return grey(0.30 + out * 0.50)


def rind():
    """Wax, tallow and cheese: nearly even, a little greasy."""
    return grey(0.78 + 0.10 * (layers(631, (5, 18)) - 0.5) + 0.03 * (field(633, 90) - 0.5))


def cells(sheet):
    """A picture with all the small ones on it, each with its own edge drawn on past itself."""
    out = np.zeros((1024, 1024, 3))
    for name, (where, x, y, w, h, _, _) in CELLS.items():
        if where != sheet:
            continue
        a, b = w - 2 * GUTTER, h - 2 * GUTTER
        if a == b:
            size(a)
            c = globals()[name]()
        else:
            c = globals()[name](a, b)
        c = np.clip(c, 0, 1)
        mode = "edge" if name in ("hanging", "cushion", "saint", "towel", "runner", "room", "mirror", "coal", "yarn") else "wrap"
        out[y:y + h, x:x + w] = np.pad(c, ((GUTTER, GUTTER), (GUTTER, GUTTER), (0, 0)), mode)
        print(f"  {name:8} {(c**2.2).mean((0, 1)).round(3)}")
    return out


def wood(high=2048):
    """The eight kinds of wood of `paint_board.py`, in their places, as one sees them from two steps away: the years are close and faint,
    and what one sees of it is long streaks, some broad and most of them narrow, that fade out again along the grain."""
    import paint_board as was

    usual, mild = was.KINDS, []
    for kind in usual:
        years = dict(pine=46).get(kind["name"], max(kind["years"] * 1.35, 84))
        mild.append(dict(kind, years=years, much=kind["much"] * {"pine": 0.58, "ash": 0.55, "elm": 0.50}.get(kind["name"], 0.38), pores=kind["pores"] * 0.55, arch=kind["arch"] * 1.1, cracks=(kind["cracks"] + 1) // 2, knots=min(kind["knots"], 2)))
    was.KINDS = tuple(mild)
    c = was.board(high)
    was.KINDS = usual
    wide = high * 2
    fx, fy = np.abs(np.meshgrid(np.fft.rfftfreq(wide, was.ACROSS / wide), np.fft.fftfreq(high, was.HIGH / high)))

    def streaks(seed, lo, hi, steep, long):
        """Streaks from `lo` to `hi` metres broad, and each as long as some `long` times its breadth."""
        f = np.fft.rfft2(np.random.default_rng(seed).normal(size=(high, wide)))
        across = np.where(fx > 0, np.maximum(fx, 1e-6), 1e6) ** -steep * np.exp(-((fx * lo) ** 2)) * (1 - np.exp(-((fx * hi) ** 2)))
        out = np.fft.irfft2(f * across * np.exp(-((fy * np.clip(long / np.maximum(fx, 1e-6), 0.05, 0.8)) ** 2) / 2), s=(high, wide))
        return (out - out.mean()) / out.std()

    def spots(seed, x, y):
        f = np.fft.rfft2(np.random.default_rng(seed).normal(size=(high, wide)))
        out = np.fft.irfft2(f * np.exp(-((fx * x) ** 2 + (fy * y) ** 2) / 2), s=(high, wide))
        return (out - out.mean()) / out.std()

    fibre, broad = streaks(31, 0.0011, 0.016, 0.35, 34), streaks(32, 0.006, 0.12, 0.5, 9)
    # It wanders with the grain.
    X = (np.arange(wide)[None] + np.round(0.0042 * spots(33, 0.16, 0.80) * wide / was.ACROSS).astype(int)) % wide
    rows = np.arange(high)[:, None]
    fibre, broad = fibre[rows, X], broad[rows, X]
    strong = np.clip(1 + 0.45 * spots(34, 0.10, 0.30), 0.2, 2.0)
    # Each tree in its own way: oak in many fine streaks, pine and ash smooth between their years, elm broad and uneven.
    fine_, wide_ = (np.repeat(np.array(e), wide // 8)[None] for e in ((0.060, 0.064, 0.085, 0.030, 0.050, 0.055, 0.036, 0.045), (0.060, 0.055, 0.080, 0.040, 0.050, 0.055, 0.045, 0.080)))
    by = 1 + fine_ * strong * np.tanh(fibre * 0.8) + wide_ * np.tanh(broad * 0.8)
    # Of the clouds that lie on it half are enough.
    f = np.fft.rfft2(c.mean(2))
    cloud = np.fft.irfft2(f * np.exp(-((fx * 0.16) ** 2 + (fy * 0.16) ** 2) / 2), s=(high, wide))
    each = np.repeat(c.mean(2).reshape(high, 8, -1).mean((0, 2)), wide // 8)[None]
    by = by * np.clip(each / cloud, 0.8, 1.25) ** 0.5
    # The light streaks are yellower and the dark ones redder.
    warm = 0.016 * np.tanh(broad)[..., None] * np.array((0.0, 0.6, -0.6))
    return np.clip(c * by[..., None] * (1 + warm), 0, 1)


brcloth, brthing = lambda: cells("brcloth"), lambda: cells("brthing")
ALL = dict(brlime=brlime, brcloth=brcloth, brthing=brthing, brwood=wood)


def small(level):
    """The next level of a picture of cells. Each has room round it for three of these."""
    n = level.shape[0] // 2
    return level.reshape(n, 2, n, 2, 4).mean(axis=(1, 3))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for name, make in ALL.items():
        if a.only not in (None, name):
            continue
        rgb_ = np.clip(make(), 0, 1)
        # A step of three in 255 is not seen in cloth and wood, and the file is a third smaller.
        rgb_ = np.round(rgb_ * 85) / 85
        size(min(len(rgb_), SIDE))
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb_ * 255 + 0.5)).save(a.png / f"ox_{name}.png")
        if name == "brwood":
            from paint_landing import wide_ktx2

            data = wide_ktx2(rgb_)
        else:
            data = paint.ktx2(rgb_)
        (paint.OUT / f"ox_{name}.ktx2").write_bytes(data)
        print("ox_" + name, "gives back", (rgb_**2.2).mean((0, 1)).round(3), f"{len(data) / 1e6:.2f} MB")
