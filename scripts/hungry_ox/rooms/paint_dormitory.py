"""Paint what is woven, tanned, plaited and thrown in the long white room of the Hungry Ox, the lime on its walls, and its wood.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_dormitory.py [--png DIRECTORY]

writes assets/textures/ox_dormlim.ktx2, a wall from the floor at its foot to the joists, ox_dormoak.ktx2, and ox_dormclo.ktx2, one picture for all the rest, so that it costs the room no more than one cloth would. It has four
by four squares of 256, and each of them repeats. Every square gives back the same on the whole, so the brush in
`the_dormitory.py` is the colour of the thing, and nothing shows where one runs into the next from afar.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
import paint  # noqa: E402

S, GRID, EVEN = 256, 4, 0.40
Y, X = np.mgrid[0:S, 0:S] / S


def spots(seed, size, stretch=(1, 1)):
    """Noise that repeats, with a spread of 1. `size` is how many spots lie across the square."""
    r = np.random.default_rng(seed)
    f = np.fft.fft2(r.normal(size=(S, S)))
    fx, fy = np.meshgrid(np.fft.fftfreq(S, 1 / S) * stretch[0], np.fft.fftfreq(S, 1 / S) * stretch[1])
    d = np.hypot(fx, fy)
    out = np.fft.ifft2(f * np.exp(-((d / size) ** 2) / 2) * (1 - np.exp(-((d / size * 3) ** 2)))).real
    return (out - out.mean()) / out.std()


def deep(seed, sizes, **more):
    out = sum(spots(seed + k, s, **more) * 0.6**k for k, s in enumerate(sizes))
    return out / out.std()


def lit(high, much):
    dx, dy = np.roll(high, -1, 1) - np.roll(high, 1, 1), np.roll(high, -1, 0) - np.roll(high, 1, 0)
    return np.clip(1 - much * (dx + dy), 0.3, 1.8)


def weave(threads, much, slub, seed):
    """Thread over thread, each as thick as it was spun, with the lumps that make linen look like linen."""
    r = np.random.default_rng(seed)
    a, b = X * threads + spots(seed + 1, 4) * 0.12, Y * threads + spots(seed + 2, 4) * 0.12
    over = (np.floor(a) + np.floor(b)) % 2
    swell = lambda t: np.sqrt(np.clip(1 - (2 * (t % 1) - 1) ** 2, 0, 1))
    warp, weft = (1 + r.normal(0, slub, threads) for _ in range(2))
    shade = np.where(over > 0, 1 - much + much * swell(a), 0.94 - much + much * swell(b))
    shade *= warp[np.floor(a).astype(int) % threads] * weft[np.floor(b).astype(int) % threads]
    return shade * (1 + slub * 1.3 * np.clip(spots(seed + 3, 24, (0.10, 1.2)), -1, 3)) * (1 + slub * 1.1 * np.clip(spots(seed + 4, 24, (1.2, 0.10)), -1, 3))


def twill(ribs, much, seed):
    t = (X * ribs + Y * ribs + spots(seed, 5) * 0.16) % 1
    fuzz = deep(seed + 5, (60, 110))
    return (1 - much + much * np.sin(np.pi * t)) * (1 + 0.10 * fuzz) * (1 + 0.05 * spots(seed + 9, 6))


def linen():
    return weave(64, 0.30, 0.026, 10) * (1 + 0.05 * spots(18, 5))


def hemp():
    return weave(44, 0.45, 0.045, 20) * (1 + 0.07 * spots(28, 6))


def blanket():
    return twill(30, 0.34, 30)


def felt():
    """Wool that has been walked on by the fuller, and then worn for twenty years."""
    return 1 + 0.10 * deep(40, (90, 40, 14)) + 0.05 * spots(44, 5) + 0.10 * np.clip(spots(45, 34) - 1.6, 0, 1.5)


def ticking():
    """What straw is sewn into: hemp with a pair of blue stripes, and one that was brown."""
    t = (X * 3) % 1
    blue = ((t > 0.10) & (t < 0.24)) | ((t > 0.32) & (t < 0.46))
    brown = (t > 0.70) & (t < 0.76)
    w = weave(52, 0.38, 0.08, 50)
    fade = 1 + 0.10 * spots(55, 7)
    c = np.broadcast_to(np.array((1.0, 0.95, 0.83)), (S, S, 3)).copy()
    c[blue], c[brown] = (0.33, 0.43, 0.60), (0.50, 0.33, 0.20)
    return c * (w * fade)[..., None]


def check():
    """Brown sheep and grey sheep, over and across: small, and worn into each other."""
    wave = spots(61, 6) * 0.012
    a, b = ((X * 7 + wave) % 1 < 0.42), ((Y * 7 + wave) % 1 < 0.42)
    c = np.where(a & b, 0.66, np.where(a | b, 0.86, 1.10))
    return c * twill(40, 0.22, 60) * (1 + 0.10 * spots(62, 5))


def quilt():
    """Two sheets with wool between them, sewn through in a lattice."""
    a, b = (X + Y) * 4 + 0.03 * spots(70, 5), (X - Y) * 4 + 0.03 * spots(71, 5)
    u, v = np.abs(((a + 0.5) % 1) - 0.5), np.abs(((b + 0.5) % 1) - 0.5)
    high = np.clip(np.minimum(u, v) * 2, 0, 1) ** 0.55
    pucker = deep(72, (50, 90)) * np.exp(-np.minimum(u, v) * 9) * 0.10
    stitch = np.where((np.minimum(u, v) < 0.022) & (((a + b) * 14 % 1) < 0.5), 0.62, 1.0)
    return (0.60 + 0.40 * high + pucker) * lit(high, 1.6) * stitch * weave(64, 0.10, 0.04, 73)


def sail():
    """Canvas that has been on the river, with a seam down the cloth and mildew in it."""
    w = weave(50, 0.34, 0.036, 80)
    seam = np.abs(X - 0.5)
    line = np.where(seam < 0.030, 1.12, 1.0) * np.where(np.abs(seam - 0.032) < 0.005, 0.55, 1.0)
    mould = np.clip(deep(85, (16, 40, 90)) - 1.35, 0, 1) * 0.5
    return w * line * (1 - mould) * (1 + 0.09 * spots(88, 4))


def strands(seed, count, wide, long, spread, hues):
    """Stalks that lie across each other, those on top lighter."""
    r = np.random.default_rng(seed)
    out = np.zeros((S, S, 3)) + 0.10
    for k in range(count):
        x, y, a = r.uniform(0, 1), r.uniform(0, 1), r.normal(0, spread)
        l, w = r.uniform(*long), r.uniform(*wide)
        n = int(l * S * 1.5)
        t = np.linspace(-0.5, 0.5, n)
        angle = a + r.uniform(-0.3, 0.3) * t
        cx, cy = x + t * l * np.cos(angle), y + t * l * np.sin(angle)
        tone = np.asarray(hues[int(r.integers(len(hues)))]) * r.uniform(0.7, 1.2) * (0.22 + 0.95 * (k / count) ** 1.3)
        half = max(0.5, w * S / 2)
        for j in np.arange(-half, half + 0.5, 0.7):
            px, py = np.round((cx - j / S * np.sin(angle)) * S).astype(int) % S, np.round((cy + j / S * np.cos(angle)) * S).astype(int) % S
            out[py, px] = tone * (1.05 - 0.5 * (j / (half + 0.5)) ** 2 - 0.2 * j / (half + 0.5))
    return out


def straw():
    return strands(90, 900, (0.006, 0.016), (0.25, 0.8), 1.0, ((1.0, 0.86, 0.50), (1.05, 0.95, 0.66), (0.78, 0.66, 0.38), (0.90, 0.84, 0.52)))


def rushes():
    """A mat of rushes: plaits as broad as a hand, sewn side by side, and grey where they have been walked on."""
    n = 4
    a = Y * n + spots(103, 5) * 0.03
    u, row = 2 * (a % 1) - 1, np.floor(a).astype(int) % n
    r = np.random.default_rng(100)
    way = np.where(row % 2 > 0, 1, -1)
    # Each half of a plait leans its own way, and the strands go over each other in the middle.
    t = X * 11 + way * np.abs(u) * 1.15 + 0.5 * (u > 0) + r.uniform(0, 1, n)[row] + spots(101, 9) * 0.07
    v = t % 1
    tone = r.uniform(0.78, 1.16, (n, 2, 97))[row, (u > 0).astype(int), np.floor(t).astype(int) % 11]
    lines = 0.84 + 0.16 * np.abs(np.sin(np.pi * v * 5 + spots(104, 20) * 0.4))
    bulge = (0.28 + 0.72 * np.sin(np.pi * v) ** 0.55) * (0.35 + 0.65 * np.clip((1 - np.abs(u)) * 3.2, 0, 1) ** 0.6)
    return tone * lines * bulge * (1 + 0.10 * spots(105, 4)) * (1 + 0.08 * deep(106, (40, 100)))


def leather():
    grain = deep(110, (70, 110))
    crease = np.minimum(np.abs(spots(112, 8)), np.abs(spots(113, 14, (1.6, 0.6))))
    return (1 + 0.13 * grain) * lit(grain, 0.03) * np.clip(0.50 + crease * 3.0, 0, 1) * (1 + 0.16 * deep(115, (5, 16)))


def fleece():
    """The curls of a sheepskin that many have sat on."""
    r = np.random.default_rng(120)
    best, high = np.full((S, S), 9.0), np.zeros((S, S))
    for _ in range(420):
        x, y, a = r.uniform(0, 1, 3)
        dx, dy = (X - x + 0.5) % 1 - 0.5, (Y - y + 0.5) % 1 - 0.5
        d = np.hypot(dx, dy) * r.uniform(17, 26)
        turn = np.arctan2(dy, dx)
        near = d < best
        best = np.where(near, d, best)
        high = np.where(near, (1 - np.clip(d, 0, 1)) * 0.7 + 0.3 * np.cos(turn * 1 + d * 7 + a * 6.28), high)
    return (0.55 + 0.55 * np.clip(high, 0, 1)) * (1 + 0.10 * deep(121, (60, 110))) * (1 + 0.10 * spots(125, 5))


def wicker():
    n, m = 10, 24
    a, b = X * n + spots(132, 6) * 0.03, Y * m + spots(133, 6) * 0.10
    col, row = np.floor(a), np.floor(b)
    u, v = a % 1, b % 1
    over = (col + row) % 2
    r = np.random.default_rng(130)
    tone = r.uniform(0.72, 1.2, m)[row.astype(int) % m]
    withy = np.sqrt(np.clip(1 - (2 * v - 1) ** 2, 0, 1)) * np.where(over > 0, 0.62 + 0.38 * np.sin(np.pi * u), 0.30 + 0.25 * np.abs(np.cos(np.pi * u)))
    stake = (np.abs(u - 0.5) < 0.11) & (over == 0)
    return np.where(stake, 0.82, withy * tone) * (1 + 0.08 * deep(131, (30, 90))) + 0.05


def glaze():
    """Thrown clay with a thin glaze: the rings of the fingers go across, and the glaze has run."""
    ring = np.sin(2 * np.pi * (Y * 14 + spots(140, 3) * 0.05)) * 0.5 + 0.5
    run = np.clip(spots(141, 10, (1.0, 0.16)), -1, 2)
    speck = np.clip(spots(142, 50) - 2.0, 0, 1.2)
    return (0.90 + 0.14 * ring) * (1 + 0.07 * run) * (1 - 0.5 * speck) * (1 + 0.05 * deep(143, (20, 60)))


def rust():
    scale = 1 + 0.16 * deep(150, (30, 80, 120)) * 1.0
    red = np.clip(deep(154, (6, 18, 60)) * 0.9 - 0.35, 0, 1)[..., None]
    return scale[..., None] * (np.array((0.95, 0.95, 0.97)) * (1 - red) + np.array((1.9, 1.02, 0.62)) * red)


def rope():
    """Three strands laid up, going up the picture."""
    t = (X * 4 + Y * 4) % 1
    s = (X * 4 * 9 - Y * 20) % 1
    return (0.30 + 0.75 * np.sin(np.pi * t) ** 0.7) * (0.85 + 0.15 * np.sin(np.pi * s)) * (1 + 0.10 * deep(160, (50, 100)))


SQUARES = (linen, hemp, blanket, felt, ticking, check, quilt, sail, straw, rushes, leather, fleece, wicker, glaze, rust, rope)


def sheet():
    out = np.zeros((S * GRID, S * GRID, 3))
    for k, make in enumerate(SQUARES):
        c = np.clip(make(), 0.02, None)
        c = c if c.ndim == 3 else np.repeat(c[..., None], 3, 2)
        for _ in range(4):
            c = np.clip(c * EVEN / c.mean((0, 1)), 0, 1)
        y, x = k // GRID * S, k % GRID * S
        out[y:y + S, x:x + S] = c ** (1 / 2.2)
        print(f"{make.__name__:8} from {c.min():.2f} to {c.max():.2f}")
    return out


def lime():
    """A wall that has been limed each spring for eighty years: the strokes of the brush, the older coats where the last one scaled off, hair cracks,
    the clay where something knocked on it, and damp from the foot up. The picture is as high as the room, 2.4 m, and repeats along the wall."""
    f = paint.field
    n = paint.N
    y, x = np.mgrid[0:n, 0:n] / n
    low = np.clip((y - 0.62) / 0.38, 0, 1)
    across = (f(301, 190, 1.0, stretch=(30, 1)) - 0.5) + 0.8 * (f(302, 60, 1.0, stretch=(14, 1)) - 0.5)
    upright = (f(303, 190, 1.0, stretch=(1, 30)) - 0.5) + 0.8 * (f(304, 60, 1.0, stretch=(1, 14)) - 0.5)
    which = np.clip((f(305, 7, 1.6) - 0.5) * 3 + 0.5, 0, 1)
    brush = across * which + upright * (1 - which)
    daub = paint.layers(310, (3, 7, 15))
    grit = f(315, 260) - 0.5
    coat = f(320, 7, 1.5) * 0.55 + f(321, 24, 1.3) * 0.30 + f(322, 70) * 0.15 + 0.34 * (f(323, 2.6, 1.5) - 0.5)
    off = np.clip((coat + 0.07 * low - 0.915) / 0.03, 0, 1)  # Where the last coats have come off.
    older = np.clip((coat + 0.07 * low - 1.0) / 0.012, 0, 1)
    knock = f(330, 11, 1.5) * 0.7 + f(331, 45, 1.2) * 0.3
    bare = np.clip((knock + 0.16 * low + 0.22 * (f(332, 3, 1.5) - 0.5) - 1.10) / 0.012, 0, 1)
    step = 0.45 * off + 0.35 * older + 1.3 * bare
    ridge = lambda seed, size: np.abs(f(seed, size, 1.0) - 0.5)
    where = np.clip((f(345, 6, 1.5) - 0.50) * 4, 0, 1)
    crack = np.clip(1.3 - ridge(340, 7) / 0.0075, 0, 1) * where * 0.8 + 0.4 * np.clip(1.2 - ridge(341, 16) / 0.012, 0, 1) * np.clip((f(346, 7, 1.5) - 0.62) * 5, 0, 1)
    runs = np.clip(f(350, 60, 1.6, stretch=(1, 22)) - 0.62, 0, 1) * np.clip(f(351, 5, 1.6) - 0.35, 0, 1)
    tide = np.clip((y - 0.86 - 0.10 * (f(355, 9, 1.4) - 0.5) - 0.05 * (f(356, 30) - 0.5)) / 0.012, 0, 1)
    rim = np.exp(-(((y - 0.865 - 0.10 * (f(355, 9, 1.4) - 0.5) - 0.05 * (f(356, 30) - 0.5)) / 0.010) ** 2))
    shade = 1 + 0.080 * brush + 0.14 * (f(312, 3) - 0.5) + 0.10 * (f(313, 9) - 0.5) + 0.06 * grit
    c = np.array((0.80, 0.775, 0.715))[None, None] * shade[..., None]
    c = paint.mix(c, np.array((0.765, 0.73, 0.65)) * (shade * (0.97 + 0.25 * grit))[..., None], off)
    c = paint.mix(c, np.array((0.71, 0.65, 0.54)) * (1 + 0.4 * grit)[..., None], older * 0.9)
    clay = np.array((0.40, 0.305, 0.20)) * (0.85 + 0.35 * f(360, 60) + 0.25 * f(361, 200, 1, stretch=(0.15, 1.2)))[..., None]
    c = paint.mix(c, clay, bare)
    c = paint.mix(c, (0.60, 0.50, 0.34), runs * 1.1)
    c = paint.mix(c, c * np.array((0.88, 0.84, 0.76)), tide)
    c = paint.mix(c, (0.56, 0.47, 0.33), rim * 0.28)
    c = c * (1 - 0.62 * crack)[..., None]
    dx, dy = np.roll(daub, -3, 1) - np.roll(daub, 3, 1), np.roll(daub, -3, 0) - np.roll(daub, 3, 0)
    c = c * np.clip(1 - 1.5 * (0.5 * dx + dy), 0.8, 1.2)[..., None]
    dx, dy = np.roll(step, -1, 1) - np.roll(step, 1, 1), np.roll(step, -1, 0) - np.roll(step, 1, 0)
    c = c * np.clip(1 + 0.16 * (dx * 0.5 + dy), 0.55, 1.25)[..., None]
    return np.clip(c, 0.02, 1) ** (1 / 2.2)


def oak():
    """Old wood that has been scrubbed for a lifetime: fine fibre that runs up the picture, hardly lighter here than there, a few long cracks, and two
    knots that the fibre goes round. 1.3 m across."""
    f = paint.field
    n = paint.N
    y, x = np.mgrid[0:n, 0:n] / n
    u = x + 0.085 * (f(401, 3, 1.0, stretch=(1, 2)) - 0.5) + 0.026 * (f(402, 8, 1.0, stretch=(1, 3)) - 0.5)
    eye = np.zeros((n, n))
    for a, b, size in ((0.23, 0.31, 0.026), (0.71, 0.77, 0.017), (0.48, 0.06, 0.010)):
        dx, dy = (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5
        r2 = dx**2 + (dy * 0.45) ** 2
        u = u + np.sign(dx) * size * 0.9 * np.exp(-r2 / (2 * (size * 1.5) ** 2))
        eye += np.exp(-((dx**2 + (dy * 0.8) ** 2) / (size * 0.42) ** 2) ** 2)
    r = np.random.default_rng(400)
    year = lambda count, seed, soft: np.interp((u % 1) * count, np.arange(count + 1), (lambda t: np.append(t, t[0]))(np.random.default_rng(seed).normal(0, 1, count)))
    ring = 0.75 * year(46, 403, 1) + 0.55 * year(130, 404, 1)
    fibre = f(405, 330, 1.0, stretch=(1, 40)) - 0.5
    pore = np.clip(f(406, 420, 1.5, stretch=(1, 16)) - 0.80, 0, 1) / 0.2
    broad = f(407, 3, 1.0, stretch=(1, 2)) - 0.5
    tone = 1 + 0.085 * ring * (0.4 + 1.2 * f(408, 4)) + 0.17 * fibre - 0.17 * pore + 0.20 * broad + 0.05 * (f(409, 22) - 0.5)
    tone = tone * (1 - 0.34 * np.clip(eye, 0, 1))
    crack = np.zeros((n, n))
    for _ in range(13):
        at, top, long, w = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0.12, 0.55), r.uniform(0.0006, 0.0017)
        t = ((y - top) % 1) / long
        way = at + 0.004 * np.sin(t * r.uniform(3, 9) + r.uniform(0, 6)) + 0.35 * (u - x)
        d = np.abs((x - way + 0.5) % 1 - 0.5)
        crack = np.maximum(crack, np.clip(1.2 - d / (w * np.sqrt(np.clip(4 * t * (1 - t), 0, 1)) + 1e-6), 0, 1) * (t < 1))
    c = np.array((0.50, 0.40, 0.285))[None, None] * np.clip(tone, 0.2, 2)[..., None] ** np.array((0.9, 1.0, 1.15))
    c = paint.mix(c, c * (0.36, 0.31, 0.27), crack * 0.85)
    return np.clip(c, 0.02, 1) ** (1 / 2.2)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    paint.N = S * GRID
    for name, make in (("ox_dormclo", sheet), ("ox_dormlim", lime), ("ox_dormoak", oak)):
        rgb = make()
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"{name}.png")
        else:
            raw = paint.ktx2(rgb)
            (paint.OUT / f"{name}.ktx2").write_bytes(raw)
            print(f"{name} {len(raw) / 1e6:.2f} MB")
