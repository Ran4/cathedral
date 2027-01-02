"""Paint what the brewhouse alone has: malt, the barm that stands on what ferments, scrubbed oak, the copper of the kettle, old lime, and rough stone.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_brewhouse.py [--png DIRECTORY]

writes assets/textures/ox_bhmalt.ktx2, ox_bhbarm.ktx2, ox_bhwood.ktx2, ox_bhcop.ktx2, ox_bhlime.ktx2 and ox_bhstone.ktx2 as paint.py does. All repeat, and all are pale, so that the brush says
whether it is dry malt, mash or draff, and whether it is white foam or brown crust.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import paint  # noqa: E402
import paint_oak  # noqa: E402
from paint import N, OUT, X, Y, field, ktx2, layers, lit, mix  # noqa: E402


def sized(n):
    """The next pictures have so many points on a side: wood and lime are seen from near by."""
    global N, X, Y
    paint_oak.sized(n)
    N, X, Y = n, paint.X, paint.Y


def stamp(out, high, x, y, half, draw):
    """Put a small thing at a place of a picture that repeats. `draw` gives its colour and how high it stands, or nan outside it."""
    b, a = np.mgrid[-half:half + 1, -half:half + 1]
    i, j = (int(y) + b) % N, (int(x) + a) % N
    c, h = draw(a - (x - int(x)), b - (y - int(y)))
    on = h > high[i, j]
    out[i[on], j[on]] = c[on]
    high[i[on], j[on]] = h[on]


def bhmalt():
    """Corns of malt, each with its crease and its split husk, lying over each other."""
    r = np.random.default_rng(301)
    out, high = np.full((N, N, 3), (0.20, 0.155, 0.10)), np.full((N, N), -1.0)
    for k in range(11_000):
        turn, long, wide = r.uniform(0, np.pi), r.uniform(6.0, 8.6), r.uniform(2.5, 3.5)
        tone = mix((0.60, 0.48, 0.32), (0.93, 0.83, 0.63), np.array([r.beta(2.5, 2)]))[0]
        if r.random() < 0.05:
            tone = tone * (0.5, 0.42, 0.36)
        level, crease, tilt = r.uniform(0, 1.0), r.random() < 0.5, r.uniform(-0.25, 0.25)

        def draw(a, b):
            u, v = a * np.cos(turn) + b * np.sin(turn), b * np.cos(turn) - a * np.sin(turn)
            # Pointed at one end.
            w = wide * (1 - 0.30 * np.clip(u / long, -1, 1))
            d = (u / long) ** 2 + (v / w) ** 2
            dome = np.sqrt(np.clip(1 - d, 0, 1))
            light = 0.50 + 0.50 * dome + 0.16 * (-(a + b) / long)
            if crease:
                light = light * (1 - 0.42 * np.exp(-((v / 0.75) ** 2)) * (d < 0.8))
            light = light * (0.95 + 0.07 * np.sin(v * 2.3))
            return np.clip(tone * light[..., None], 0, 1), np.where(d < 1, level + 0.25 * dome + tilt * u / long, -2.0)

        stamp(out, high, r.uniform(0, N), r.uniform(0, N), 10, draw)
    return np.clip(out * (0.52 + 0.55 * np.clip(high, 0, 1))[..., None] * (0.90 + 0.2 * layers(310, (5, 20)))[..., None], 0, 1)


def bhbarm():
    """Barm: bubbles of every size that press against each other, as fine as cream here and as wide as a thumb there, with brown scum between
    the large ones and a hole where one has burst."""
    r = np.random.default_rng(302)
    high = np.full((N, N), -9.0)
    coarse = np.clip((layers(350, (3, 7, 15, 40)) - 0.40) * 3.0, 0, 1)
    warm = layers(320, (4, 11, 34))
    # Where it is fine one sees no bubbles, only that it is not smooth.
    fine = (0.78 + 0.16 * field(351, 170) + 0.22 * field(352, 330)) * (0.66 + 0.34 * lit(0.5 * layers(353, (60, 130, 260)) + layers(354, (14, 30)), 1.6))
    out = mix(mix((0.84, 0.735, 0.555), (0.96, 0.905, 0.785), warm) * np.clip(fine, 0, 1.1)[..., None], np.array((0.50, 0.37, 0.22)) * np.ones((N, N, 3)), coarse)
    e = N / 1024
    for k in range(int(34_000)):
        a, b = r.uniform(0, N, 2)
        big = coarse[int(b), int(a)]
        size = e * (1.0 + 1.6 * r.random() ** 2 + big * (1.0 + 2.5 * r.random() + 13.0 * r.random() ** 6))
        h = int(size + 2)
        j, i = np.mgrid[-h:h + 1, -h:h + 1]
        dx, dy = (i - a % 1 + 0.5) / size, (j - b % 1 + 0.5) / size
        d = np.hypot(dx, dy * r.uniform(0.9, 1.1))
        q, w = (int(b) + j) % N, (int(a) + i) % N
        dome = np.sqrt(np.clip(1 - d * d, 0, 1))
        level = r.uniform(-1.5, 1.5) * e + size * (dome * 0.9 - 0.25)
        on = (d < 1) & (level > high[q, w])
        if not on.any():
            continue
        light = 0.63 + 0.30 * dome + 0.24 * np.clip(-(dx + dy) * 0.7, -1, 1) * np.sqrt(np.clip(d, 0, 1))
        tone = mix((0.84, 0.735, 0.555), (0.96, 0.905, 0.785), np.array([warm[int(b), int(a)] + r.uniform(-0.25, 0.25)]))[0]
        if size > 5 * e:  # One sees into a large one: its skin is thin, and its foot is a bright ring.
            light = light * (0.80 + 0.20 * d**2) + 0.34 * np.exp(-((dx + 0.36) ** 2 + (dy + 0.36) ** 2) / 0.022)
            if r.random() < 0.10:
                light, tone = light * (0.55 + 0.42 * d**4), tone * (0.94, 0.84, 0.68)
        c = tone * np.clip(light, 0.1, 1.15)[..., None]
        out[q[on], w[on]], high[q[on], w[on]] = c[on], level[on]
    out = out * (0.72 + 0.28 * lit(layers(330, (4, 9, 20)), 1.1))[..., None]
    dry = np.clip(layers(340, (3, 7, 18, 50)) * 3.2 - 1.75, 0, 0.55)
    return np.clip(mix(out, out * (0.72, 0.53, 0.34), dry), 0, 1)


def bhwood():
    """Oak that has been scrubbed for years: its yearly rings stand up pale, the soft wood between them has worn away dark, and it is
    bleached where the sun and the lye came. The rings are those of `paint_oak.py`, cut from another place."""
    c = paint_oak.oak()
    grey = np.roll(c.mean(-1), (N // 3, N // 5), (0, 1))
    # Only the grain of it, without the broad stains.
    f = np.hypot(*np.meshgrid(np.fft.fftfreq(N, 1 / N), np.fft.fftfreq(N, 1 / N)))
    fine = grey - np.fft.ifft2(np.fft.fft2(grey) * np.exp(-((f / 9) ** 2))).real
    fine = np.clip(fine / fine.std(), -3.2, 2.2)
    broad = layers(401, (3, 8, 21), stretch=(1, 4))
    out = mix((0.52, 0.405, 0.275), (0.755, 0.640, 0.475), 0.50 + 0.17 * fine + 0.55 * (broad - 0.5))
    # Lye and water have taken the brown out of it in places, and elsewhere the wort has gone in.
    out = mix(out, out.mean(-1, keepdims=True) * np.array((1.05, 1.0, 0.91)), 0.60 * np.clip(layers(403, (2, 6, 17), stretch=(1, 3)) * 2.2 - 0.6, 0, 1))
    run = np.clip(layers(402, (9, 24, 60), stretch=(1, 6)) * 3.4 - 2.1, 0, 1)
    out = mix(out, out * (0.60, 0.50, 0.41), 0.45 * run)
    return np.clip(out, 0, 1)


def bhcop():
    """Copper that has been beaten out by hand and never polished: broad shallow marks, brown from the fire, and bright where it is rubbed."""
    high = layers(501, (7, 11))
    shade = lit(high, 0.8)
    out = mix((0.50, 0.305, 0.215), (0.63, 0.40, 0.285), layers(510, (3, 7, 18)))
    out = mix(out, out * (0.52, 0.46, 0.45), np.clip(layers(520, (3, 8, 24)) * 2.2 - 1.05, 0, 0.42))
    out = mix(out, (0.36, 0.44, 0.38), np.clip(layers(530, (6, 20, 60)) * 4 - 2.9, 0, 0.22))
    rub = field(540, 150, stretch=(0.12, 1))
    return np.clip(out * (shade * (0.93 + 0.14 * rub))[..., None], 0, 1)


def bhlime():
    """An old coat of lime with coarse sand in it, laid on with a float, washed white many times, and worn through to the sand here and there."""
    r = np.random.default_rng(601)
    # The float has left it in low waves, and the brush has left the white thicker in some places than in others.
    high = 0.60 * layers(604, (3, 6, 13)) + 0.16 * layers(602, (22, 50)) + 0.05 * layers(605, (150, 320))
    out = mix((0.71, 0.645, 0.53), (0.83, 0.775, 0.665), layers(606, (3, 7, 17, 60)))
    worn = np.clip((layers(607, (4, 9, 24, 60, 170)) - 0.55) * 5.5, 0, 1)
    sand = 0.78 + 0.40 * field(608, 300) * field(609, 520) + 0.10 * field(615, 160)
    out = mix(out, np.array((0.60, 0.510, 0.385)) * sand[..., None], worn * 0.24)
    # Grains of sand that stand out of it, each with its light and its shadow, and pits where one has gone.
    for k in range(5200):
        a, b, t = int(r.integers(0, N)), int(r.integers(0, N)), r.random()
        wide = 1 + int(r.random() < 0.35)
        for i in range(wide):
            for j in range(wide):
                out[(b + i) % N, (a + j) % N] *= 0.74 if t < 0.55 else 1.07
        if t > 0.55:
            out[(b + wide) % N, (a + np.arange(wide)) % N] *= 0.78
    # Here the last coats of white have scaled off: an edge as thin as paper, with its shadow, and the older, yellower coat under it.
    scale = layers(630, (4, 11, 26, 70, 150)) - 0.16 * np.clip(layers(632, (2, 3)) * 4 - 1.7, 0, 1)
    off = np.clip((scale - 0.560) * 17, 0, 1)
    rim = np.clip(1 - np.abs(scale - 0.575) / 0.0045, 0, 1)
    out = mix(out, out * (0.86, 0.805, 0.72) * (0.92 + 0.18 * field(631, 260))[..., None], off * 0.25)
    out = out * (1 - 0.07 * rim * (scale > 0.573))[..., None] * (1 + 0.03 * np.clip(1 - np.abs(scale - 0.566) / 0.006, 0, 1))[..., None]
    # Where the float was lifted it has left a ridge, long and a little bent, bright on one side of it and dark on the other.
    def line(x, y, way, long, turn, tone, wide=1):
        for j in range(int(long)):
            way += r.normal(0, turn)
            x, y = x + np.cos(way), y + np.sin(way)
            e = np.sin(np.pi * (j + 0.5) / long) ** 0.5
            for q in range(wide):
                i_, j_ = int(y + q) % N, int(x) % N
                out[i_, j_] *= 1 + (tone - 1) * e
        return x, y, way

    for k in range(70):
        x, y, way, long = r.uniform(0, N), r.uniform(0, N), r.normal(0.25, 0.55) + np.pi * (r.random() < 0.5), r.uniform(40, 190)
        state, t = r.bit_generator.state, r.uniform(0.35, 1.0)
        line(x, y, way, long, 0.012, 1 + 0.08 * t)
        r.bit_generator.state = state
        r.uniform(0.35, 1.0)
        line(x + 0.3, y + 1.4, way, long, 0.012, 1 - 0.13 * t)
    # Cracks: hair-thin, for a wider one would be known again wherever the picture comes back. They run nearly straight, and one starts from another.
    for k in range(9):
        x, y, way, long = r.uniform(0, N), r.uniform(0, N), r.normal(0.5 * np.pi, 0.55) + np.pi * (r.random() < 0.5), r.uniform(90, 330)
        for part in range(5):
            x, y, way = line(x, y, way, long / 5, 0.09, r.uniform(0.62, 0.80))
            way += r.normal(0, 0.30)
            if r.random() < 0.3:
                line(x, y, way + r.choice((-1, 1)) * r.uniform(0.6, 1.2), r.uniform(20, 80), 0.09, 0.80)
    stain = np.clip(layers(614, (2, 5, 12, 40), stretch=(1, 0.45)) * 2.2 - 1.0, 0, 0.22)
    out = mix(out, out * (0.80, 0.70, 0.57), stain)
    return np.clip(out * (0.42 + 0.58 * lit(high, 2.1))[..., None], 0, 1)


def bhstone():
    """Field stone and quarry slabs as they come: a rough skin with its light and shade, grains, pits, a few seams, and lichen in specks."""
    r = np.random.default_rng(701)
    high = 0.46 * layers(702, (6, 14, 31)) + 0.30 * layers(706, (55, 120)) + 0.15 * field(709, 230) + 0.09 * field(710, 420)
    out = mix((0.615, 0.565, 0.485), (0.735, 0.690, 0.610), layers(711, (4, 10, 26, 70)))
    out = mix(out, np.array((0.60, 0.605, 0.600)) * np.ones_like(out), 0.55 * np.clip(layers(715, (3, 8, 20)) * 2.4 - 0.9, 0, 1))
    out = mix(out, np.array((0.68, 0.560, 0.400)) * np.ones_like(out), 0.42 * np.clip(layers(720, (4, 9, 33)) * 2.6 - 1.45, 0, 1))
    # Grains of another colour, some dark and some that glitter.
    out = out * (0.90 + 0.20 * field(725, 480))[..., None]
    grain = field(726, 330)
    out = out * (1 - 0.34 * np.clip(grain * 9 - 7.6, 0, 1) + 0.20 * np.clip(1.3 - grain * 9, 0, 1))[..., None]
    # Pits, and seams where it will split one day.
    pit = np.clip(field(727, 95) * 8 - 6.3, 0, 1) * np.clip(layers(728, (5, 13)) * 3 - 1.1, 0, 1)
    seam = np.zeros((N, N))
    for k in range(3):
        f = layers(730 + 7 * k, (5, 12, 30, 80), stretch=((1, 0.35), (0.5, 1), (0.8, 0.6))[k]) - 0.5
        seam = np.maximum(seam, np.clip(1 - np.abs(f) / 0.0042, 0, 1) * np.clip(layers(760 + 5 * k, (4, 9)) * 5 - 3.0, 0, 1))
    high = high - 0.16 * pit - 0.12 * seam
    out = out * (1 - 0.30 * pit - 0.45 * seam)[..., None]
    spots = np.clip(field(770, 60) * 10 - 8.1, 0, 1) * np.clip(layers(771, (4, 9)) * 4 - 2.0, 0, 1)
    out = mix(out, (0.79, 0.77, 0.67), 0.62 * spots)
    return np.clip(out * (0.55 + 0.25 * lit(high, 1.9) + 0.20 * lit(layers(780, (7, 17, 38)), 9.0))[..., None], 0, 1)


def bhsack():
    """Coarse cloth of hemp close by: threads over and under each other, none as thick as the next, with knots and slubs in them."""
    r = np.random.default_rng(801)
    n = 292  # Threads each way over the picture, which is half a metre.
    wander = lambda seed: 1.5 * (layers(seed, (3, 7, 15)) - 0.5)
    x, y = X * n + wander(802), Y * n + wander(803)
    i, j = np.floor(x).astype(int) % n, np.floor(y).astype(int) % n
    a, b = x - np.floor(x) - 0.5, y - np.floor(y) - 0.5
    thick = lambda: np.clip(r.normal(0.44, 0.045, n), 0.30, 0.56)
    ta, tb = thick()[i] * (1 + 0.5 * (field(804, 60) - 0.5)), thick()[j] * (1 + 0.5 * (field(805, 60) - 0.5))
    up = (i + j) % 2 == 0  # Here the warp lies on top, and there the weft.
    warp, weft = np.clip(1 - (a / ta) ** 2, 0, 1) ** 0.5, np.clip(1 - (b / tb) ** 2, 0, 1) ** 0.5
    over = np.where(up, warp * (0.72 + 0.28 * np.cos(np.pi * b)), weft * (0.72 + 0.28 * np.cos(np.pi * a)))
    under = np.where(up, weft, warp) * 0.50
    high = np.maximum(over, under)
    tone = np.where(over >= under, np.where(up, r.normal(1, 0.085, n)[i], r.normal(1, 0.085, n)[j]), np.where(up, r.normal(0.92, 0.07, n)[j], r.normal(0.92, 0.07, n)[i]))
    # A slub: for a finger's breadth the thread is thick and pale.
    slub = np.clip(field(806, 1).clip(0, 0) + np.where(up, field(807, 40), field(808, 40)) * 9 - 7.9, 0, 1)
    out = mix((0.66, 0.60, 0.50), (0.80, 0.745, 0.64), layers(810, (5, 12, 40, 90)))
    out = out * (tone * (0.40 + 0.60 * high) * (1 + 0.14 * slub))[..., None]
    # Dirt that was never quite washed out, so faint that one does not see where the picture begins again.
    return np.clip(out * (0.90 + 0.16 * layers(820, (4, 9, 21)))[..., None], 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    for make, n in ((bhmalt, 512), (bhbarm, 512), (bhcop, 512), (bhwood, 1024), (bhlime, 1024), (bhstone, 1024), (bhsack, 1024)):
        sized(n)
        rgb = np.clip(make(), 0, 1)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
