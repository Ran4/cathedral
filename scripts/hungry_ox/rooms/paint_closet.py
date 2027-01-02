"""Paint what the cupboard of the Hungry Ox has for its own: washed linen and the folds of it in a pile, straw that lies one way, glaze and
tallow, and the lime of a room where one stands with the nose at the wall.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_closet.py [--png DIRECTORY] [--only clolin]

writes assets/textures/ox_clolin.ktx2, ox_clofold.ktx2, ox_clocrum.ktx2, ox_clostr.ktx2, ox_clopot.ktx2 and ox_clolim.ktx2 with the tools of `paint.py`.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import paint  # noqa: E402
from paint import N, OUT, X, Y, field, layers, lit, mix  # noqa: E402


def clolin():
    """Linen that has been boiled and beaten some two hundred times: thin threads, slubs, and here and there a faint crease of the press."""
    warp, weft = field(601, 210, stretch=(1, 11)), field(602, 210, stretch=(11, 1))
    fine = np.sin(2 * np.pi * X * 256) * 0.5 + np.sin(2 * np.pi * Y * 256) * 0.5
    c = mix((0.80, 0.755, 0.665), (0.875, 0.845, 0.775), layers(610, (2, 5)))
    c = c * (1 + 0.085 * (warp - 0.5) + 0.095 * (weft - 0.5) + 0.02 * fine * (0.5 + field(603, 20)))[..., None]
    for seed, way in ((620, (22, 1)), (621, (1, 22))):
        slub = np.clip(field(seed, 90, 1.6, stretch=way) * 6 - 5.1, 0, 1)
        c = c * (1 + 0.06 * slub)[..., None]
    soft = layers(630, (8, 17, 34))
    c = c * np.clip(lit(soft, 0.32), 0.92, 1.07)[..., None]
    c = mix(c, c * (0.96, 0.90, 0.78), np.clip(layers(640, (3, 7)) * 2.0 - 1.1, 0, 0.16))
    return np.clip(c, 0, 1)


def clofold():
    """The edges of linen that lies folded. Each strip, an eighth of the picture, is the whole height of one piece, and 55 cm of it: in four of
    them one sees folds, of one cloth, two, three and four, and in the next four the same from the side, where the layers lie open.
    The shade between them is painted, for no corner of a mesh is as small."""
    high, wide, metres = 256, 2048, 0.55
    u, v = np.arange(wide) / wide, 1 - (np.arange(high)[:, None] + 0.5) / high
    strips = []

    def rough(seed, along, up):
        """Noise from about -1 to 1, with spots of so many metres along it and so large a part of its height."""
        f = np.fft.fft2(np.random.default_rng(seed).normal(size=(high, wide)))
        fu, fv = np.meshgrid(np.fft.fftfreq(wide, metres / wide), np.fft.fftfreq(high, 1 / high))
        out = np.fft.ifft2(f * np.exp(-((fu * along) ** 2 + (fv * up) ** 2) * 1.6)).real
        return (out - out.mean()) / out.std() * 0.6

    def creased(seed, tall, turn, long, thin):
        """The same, drawn out to folds that go slantwise over it."""
        f = np.fft.fft2(np.random.default_rng(seed).normal(size=(high, wide)))
        fu, fv = np.meshgrid(np.fft.fftfreq(wide, metres / wide), np.fft.fftfreq(high, tall / high))
        a, b = fu * np.cos(turn) + fv * np.sin(turn), fv * np.cos(turn) - fu * np.sin(turn)
        out = np.fft.ifft2(f * np.exp(-((a * long) ** 2 + (b * thin) ** 2) * 1.6)).real
        out = out / out.std()
        return np.tanh(np.abs(out) * 1.1) * np.sign(out) * 0.7

    line = lambda seed, along: rough(seed, along, 9.0)[:1]
    for side in (0, 1):
        for kind, (tall, folds) in enumerate(((0.019, 1), (0.036, 2), (0.050, 3), (0.066, 4))):
            seed = 9000 + 100 * kind
            r = np.random.default_rng(seed)
            lie = np.concatenate([[0], np.cumsum(r.dirichlet([3.2] * folds))])
            edges = [(line(seed + 1 + j, 0.10) * 0.16 + line(seed + 31 + j, 0.035) * 0.05) * min(lie[j] - lie[j - 1], lie[j + 1] - lie[j]) + lie[j] if 0 < j < folds else lie[j] + 0 * u[None] for j in range(folds + 1)]
            if side:
                # Each fold is a cloth that goes to the back and comes again, twice where it was folded twice.
                fine = [edges[0]]
                for j in range(folds):
                    n = 3 if folds == 1 else 2
                    part = np.cumsum(r.dirichlet([14.0] * n))
                    fine += [edges[j] + (edges[j + 1] - edges[j]) * (q + (line(seed + 20 + 7 * j + e, 0.05) * 0.22 / n if e < n - 1 else 0)) for e, q in enumerate(part)]
                edges = fine
            deep = np.full((high, wide), -0.004)
            tone = np.ones((high, wide))
            for j, (a, b) in enumerate(zip(edges, edges[1:])):
                thick = np.maximum(b - a, 0.012)
                s = (v - a) / thick
                inside = (s > 0) & (s < 1)
                belly = np.sqrt(np.clip(1 - np.abs(2 * s - 1) ** (3.4 if side else 2.8), 0, 1)) * thick * tall * (0.45 if side else 0.50)
                out = line(seed + 50 + j, 0.07) * (0.0022 if side else 0.0015) + line(seed + 70 + j, 0.016) * (0.0007 if side else 0.0004)
                deep = np.where(inside, belly + out, deep)
                tone = np.where(inside, 1 + 0.045 * r.uniform(-1, 1), tone)
            # It has been pressed, and then carried up a stair: short creases that go in from the folds.
            crease = creased(seed + 90, tall, 0.45, 0.045, 0.009) * 0.28 + creased(seed + 91, tall, -0.60, 0.035, 0.0065) * 0.35 + creased(seed + 93, tall, 1.2, 0.022, 0.005) * 0.25
            deep = deep + (0.0011 if not side else 0.0004) * crease + 0.00003 * rough(seed + 92, 0.002, 0.03)
            du = (np.roll(deep, -1, 1) - np.roll(deep, 1, 1)) / (2 * metres / wide)
            pad = np.pad(deep, ((1, 1), (0, 0)), constant_values=-0.003)
            dv = (pad[:-2] - pad[2:]) / (2 * tall / high)
            n = 1 / np.sqrt(1 + du**2 + dv**2)
            light = np.clip((-du * -0.30 - dv * 0.62 + 0.72) * n, 0, 1)
            # What stands out over it takes the light away, and what lies deep between two others gets none.
            above, shut = np.pad(deep, ((120, 0), (0, 0)), constant_values=0.001), np.zeros((high, wide))
            for e in range(1, 120):
                shut = np.maximum(shut, np.clip((above[120 - e:120 - e + high] - e * tall / high * 0.95 - deep) / 0.0009, 0, 1))
            near = np.pad(deep, ((48, 48), (0, 0)), constant_values=-0.001)
            reach = [max(1, round(x / tall * high)) for x in (0.0012, 0.0028, 0.0055)]
            hole = sum(np.clip((np.maximum(near[48 - e:48 - e + high], near[48 + e:48 + e + high]) - deep) / (e * tall / high) * 0.75, 0, 1) for e in [min(48, x) for x in reach]) / 3
            shade = (0.45 + 0.68 * light * (1 - 0.36 * shut)) * (1 - 0.34 * hole) * tone
            strips.append(shade.reshape(high // 2, 2, wide // 2, 2).mean((1, 3)))
    shade = np.concatenate(strips)
    big = lambda a: np.kron(a, np.ones((2, 2)))
    warp, weft = big(field(601, 230, stretch=(1, 9))), big(field(602, 230, stretch=(9, 1)))
    warp, weft = (q + 0.5 * (np.random.default_rng(s).random((1024, 1024)) - 0.5) * 0.6 for s, q in ((911, warp), (912, weft)))
    c = mix((0.845, 0.815, 0.745), (0.885, 0.865, 0.815), big(layers(610, (3, 6))))
    c = c * (1 + 0.10 * (warp - 0.5) + 0.12 * (weft - 0.5))[..., None]
    # Where the light does not come to, the cloth itself throws it to and fro and makes it warm.
    return np.clip(c * np.clip(shade, 0.02, 1.12)[..., None] ** np.array([0.92, 1.0, 1.09]), 0, 1)


def smooth(a, much):
    """`a` without what is smaller than `much` places, along its first two sides."""
    reach = max(1, int(much * 3))
    w = np.exp(-0.5 * (np.arange(-reach, reach + 1) / much) ** 2)
    w /= w.sum()
    for side in (0, 1):
        q = np.pad(a, [(reach, reach) if e == side else (0, 0) for e in range(a.ndim)], mode="reflect", reflect_type="odd")
        a = sum(x * np.take(q, np.arange(e, e + a.shape[side]), axis=side) for e, x in enumerate(w))
    return a


def clocrum():
    """The pillows: each kind has its own half of it (`CELLS`), and the light and the shade in that come from the creases into which it fell in
    `the_closet.py`, of which the mesh has only the large ones."""
    import the_closet
    from shell import Room

    the_closet.make(Room("closet"))
    n, r = 1024, np.random.default_rng(951)
    big = lambda a: np.kron(a, np.ones((2, 2)))
    warp, weft = (big(field(s, 240, stretch=way)) + 0.45 * (r.random((n, n)) - 0.5) for s, way in ((601, (1, 10)), (602, (10, 1))))
    c = mix((0.825, 0.785, 0.70), (0.875, 0.845, 0.775), big(layers(610, (2, 5))))
    c = c * (1 + 0.055 * (warp - 0.5) + 0.06 * (weft - 0.5))[..., None]
    c = mix(c, c * (0.95, 0.88, 0.75), big(np.clip(layers(640, (3, 7)) * 0.9 - 0.30, 0, 0.30)))
    lamp = the_closet.HOUSE.at(*the_closet.LAMP)
    for name, (net, up) in the_closet.SEWN.items():
        x, y, w, h = the_closet.CELLS[name]
        a, b = net.shape[:2]
        rows, across = np.linspace(0, a - 1, h), np.linspace(0, b - 1, w)
        i, j = np.minimum(rows.astype(int), a - 2), np.minimum(across.astype(int), b - 2)
        s, t = (rows - i)[:, None, None], (across - j)[None, :, None]
        p = (net[i][:, j] * (1 - t) + net[i][:, j + 1] * t) * (1 - s) + (net[i + 1][:, j] * (1 - t) + net[i + 1][:, j + 1] * t) * s
        place_ = h / (a - 1)

        def light(p):
            way = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
            way /= np.maximum(np.linalg.norm(way, axis=2, keepdims=True), 1e-12)
            way *= 1 if (way @ up).sum() > 0 else -1
            to = lamp - p
            to /= np.linalg.norm(to, axis=2, keepdims=True)
            return 0.30 + 0.70 * np.clip((way * to).sum(2) * 0.85 + 0.15, 0, 1), way

        fine, coarse = smooth(p, place_ * 0.55), smooth(p, place_ * 2.4)
        (one, way), (two, _) = light(fine), light(coarse)
        hollow = np.clip(((coarse - fine) * way).sum(2) / 0.0035, -1, 1)
        shade = np.clip(one / two, 0.62, 1.15) * (1 - 0.30 * np.maximum(hollow, 0) + 0.06 * np.maximum(-hollow, 0))
        c[y : y + h, x : x + w] *= shade[..., None] ** np.array([0.92, 1.0, 1.08])
    return np.clip(c, 0, 1)


def clostr():
    """Rye straw as the sheaf has it: whole stalks beside and over each other, nearly all one way, round and shining, with a joint here and
    there and the dark between them. 45 cm of it."""
    n, r = 1024, np.random.default_rng(650)
    metre = n / 0.45
    c = np.empty((n, n, 3))
    c[:] = (0.10, 0.060, 0.026)
    tones = np.array(((0.80, 0.655, 0.385), (0.86, 0.735, 0.475), (0.66, 0.505, 0.265), (0.72, 0.610, 0.370), (0.56, 0.415, 0.215), (0.77, 0.600, 0.310)))
    np.arange(n)
    for e in range(1500):
        last = e / 1500  # The first lie deepest, and get the least light.
        half = r.uniform(0.0017, 0.0027) * metre
        long = n if r.random() < 0.55 else int(r.uniform(0.25, 0.8) * n)
        start = int(r.integers(n))
        t = np.arange(long)
        bend = r.normal(0, 0.006) * n * np.sin(2 * np.pi * t / n + r.uniform(0, 6)) + (0 if long == n else r.normal(0, 0.030) * t)
        middle = r.uniform(0, n) + bend
        own = tones[r.integers(len(tones))] * r.uniform(0.80, 1.12) * (0.42 + 0.58 * last ** 0.7)
        along = 1 + 0.10 * np.sin(2 * np.pi * (t / n * r.integers(1, 4)) + r.uniform(0, 6))
        for joint in np.cumsum(r.uniform(0.10, 0.22, 5)) * metre - r.uniform(0, 0.1) * metre:
            along = along * (1 - 0.30 * np.exp(-(((t - joint) / 2.2) ** 2)) + 0.16 * np.exp(-(((t - joint - 7) / 5) ** 2)))
        columns = (start + t) % n
        for row in range(-int(half) - 3, int(half) + 4):
            y = np.floor(middle).astype(int) + row
            s = (y + 0.5 - middle) / half
            at = (y % n, columns)
            inside = np.abs(s) < 1
            # Its shadow falls on what it lies on, and more of it on the one side.
            c[at] = np.where(inside[:, None], c[at], c[at] * (1 - 0.34 * np.clip(1 - (np.abs(s) - 1) * half / 3.0, 0, 1) * np.where(s > 0, 1.0, 0.55))[:, None])
            light = 0.50 + 0.50 * np.sqrt(np.clip(1 - s * s, 0, 1)) - 0.16 * s + 0.22 * np.exp(-(((s + 0.35) / 0.22) ** 2))
            c[at] = np.where(inside[:, None], own * (light * along)[:, None], c[at])
    return np.clip(c, 0, 1)


def clopot():
    """Glaze on a pot from the next town: thin where the fingers went round and thick between, run downwards, clouded by the smoke of the kiln, with
    a few specks of iron no bigger than a pin's head."""
    rings = layers(800, (34, 70), stretch=(24, 1)) - 0.5
    cloud = layers(804, (2, 5, 11))
    run = layers(808, (16, 40), stretch=(1, 7)) - 0.5
    c = mix((0.69, 0.63, 0.545), (0.81, 0.76, 0.67), np.clip(cloud * 1.5 - 0.25, 0, 1))
    c = c * (1 + 0.050 * rings + 0.030 * run)[..., None]
    # Where it was thick it has parted in a net as fine as the veins of a leaf.
    spots = np.random.default_rng(820).uniform(0, 1, (800, 2)).astype(np.float32)
    wx, wy = (X + 0.012 * (field(822, 14) - 0.5)).astype(np.float32), (Y + 0.012 * (field(823, 14) - 0.5)).astype(np.float32)
    near = np.full((2, N, N), 9.0, np.float32)
    for px, py in spots:
        d = np.hypot(np.abs((wx - px + 0.5) % 1 - 0.5), np.abs((wy - py + 0.5) % 1 - 0.5))
        near[1] = np.minimum(near[1], np.maximum(near[0], d))
        near[0] = np.minimum(near[0], d)
    veins = np.clip(1 - (near[1] - near[0]) * 380, 0, 1)
    c = mix(c, c * (0.50, 0.42, 0.34), veins * 0.42 * np.clip(cloud * 2.4 - 0.7, 0.15, 1))
    pool = np.clip(layers(818, (3, 8), stretch=(1, 2.5)) * 3.2 - 1.7, 0, 1)
    c = mix(c, c * (0.62, 0.60, 0.56), pool * 0.32)
    speck = np.clip(field(812, 150, 1.3) * 12 - 11.55, 0, 1)
    c = mix(c, c * (0.42, 0.36, 0.32), speck * 0.5)
    pale = np.clip(field(816, 60, 1.4) * 10 - 9.2, 0, 1)
    c = mix(c, (0.90, 0.86, 0.78), pale * 0.22)
    # A strip at the side is tallow: what ran down and set, clouded, with a pit here and there and the ash of the fire in it.
    runs, dull = layers(830, (18, 40), stretch=(1, 2)), layers(834, (7, 16, 34), stretch=(1, 1.4))
    fat = mix((0.815, 0.780, 0.695), (0.760, 0.700, 0.585), np.clip(dull * 1.7 - 0.4, 0, 1)) * np.clip(lit(runs * 0.10, 0.8), 0.90, 1.07)[..., None]
    fat = fat * (1 - 0.10 * np.clip(field(842, 110, 1.5) * 14 - 13.55, 0, 1))[..., None]
    return np.clip(np.where((X < 0.225)[..., None], fat, c), 0, 1)


def clolim():
    """Lime on daub, washed every other spring with a brush of bristle: coat on coat, sand, pits, and what has rubbed off."""
    r = np.random.default_rng(700)
    # The daub under it is uneven the width of a hand, and the lime has the sand in it.
    swell = layers(701, (3, 7, 15))
    sand, grit = field(709, 240) - 0.5, field(703, 130) - 0.5
    c = mix((0.800, 0.765, 0.690), (0.850, 0.825, 0.760), layers(710, (2, 5)))
    # The brush: short strokes this way and that, each with the marks of its bristles, and thinner where it ran dry.
    brush = np.zeros((N, N))
    for _ in range(210):
        cx, cy, a = r.uniform(0, 1), r.uniform(0, 1), r.normal(0, 0.42) + (np.pi / 2 if r.random() < 0.3 else 0)
        long, wide = r.uniform(0.07, 0.16), r.uniform(0.022, 0.040)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        u, v = (dx * np.sin(a) + dy * np.cos(a)) / long, (dx * np.cos(a) - dy * np.sin(a)) / wide
        v = v + 0.35 * u * u * r.uniform(-1, 1)
        inside = np.clip((1 - np.abs(v)) / 0.25, 0, 1) * np.clip((1 - np.abs(u)) / 0.5, 0, 1)
        hairs = np.interp(v, np.linspace(-1, 1, 24), r.uniform(0.25, 1, 24))
        brush += inside * hairs * r.uniform(-0.6, 1.0)
    brush = np.tanh(brush * 0.8)
    c = c * (np.clip(lit(swell * 0.50 + grit * 0.011 + brush * 0.016, 0.75), 0.86, 1.10) * (1 + 0.045 * sand + 0.040 * brush))[..., None]
    pit = np.clip(field(717, 150, 1.2) * 11 - 10.45, 0, 1)
    c = mix(c, c * (0.70, 0.65, 0.57), pit * 0.5)
    # Where the last wash has rubbed off one sees the one before it, which smoke and hands have made yellow.
    old = np.clip(layers(721, (3, 7, 24), sharp=1.1) * 3.4 - 2.05 + 0.25 * grit, 0, 1)
    c = mix(c, c * (0.955, 0.925, 0.865), old * 0.42)
    return np.clip(c, 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    p.add_argument("--only")
    a = p.parse_args()
    for make in (clolin, clofold, clocrum, clostr, clopot, clolim):
        if a.only not in (None, make.__name__):
            continue
        rgb = np.clip(make(), 0, 1)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            paint.N = len(rgb)
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(paint.ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
