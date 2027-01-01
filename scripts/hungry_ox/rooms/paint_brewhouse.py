"""Paint what the brewhouse alone has: malt, the barm that stands on what ferments, scrubbed oak, the copper of the kettle, and old lime.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_brewhouse.py [--png DIRECTORY]

writes assets/textures/ox_brmalt.ktx2, ox_brbarm.ktx2, ox_brwood.ktx2, ox_brcop.ktx2 and ox_brlime.ktx2 as paint.py does. All repeat, and all are pale, so that the brush says
whether it is dry malt, mash or draff, and whether it is white foam or brown crust.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from paint import N, OUT, X, Y, field, ktx2, layers, lit, mix  # noqa: E402


def stamp(out, high, x, y, half, draw):
    """Put a small thing at a place of a picture that repeats. `draw` gives its colour and how high it stands, or nan outside it."""
    b, a = np.mgrid[-half:half + 1, -half:half + 1]
    i, j = (int(y) + b) % N, (int(x) + a) % N
    c, h = draw(a - (x - int(x)), b - (y - int(y)))
    on = h > high[i, j]
    out[i[on], j[on]] = c[on]
    high[i[on], j[on]] = h[on]


def brmalt():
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


def brbarm():
    """Foam: bubbles of every size pressed against each other, over a cream with lumps, and yeast that has dried in streaks."""
    r = np.random.default_rng(302)
    x, y = np.meshgrid(np.arange(N) + 0.5, np.arange(N) + 0.5)
    # Many small ones, and here and there a cluster of large ones: each takes the ground that is nearest by its size.
    n = 7000
    where = r.uniform(0, N, (n, 2))
    coarse = layers(350, (5, 14))[where[:, 1].astype(int), where[:, 0].astype(int)]
    size = np.clip(1.6 + 9.0 * r.random(n) ** 7 * (coarse > 0.5) + 2.0 * r.random(n) ** 3, 1.5, 11)
    near, second, who = np.full((N, N), 1e9), np.full((N, N), 1e9), np.zeros((N, N), int)
    for k in range(n):
        half = int(size[k] * 2 + 7)
        b, a = np.mgrid[-half:half + 1, -half:half + 1]
        i, j = (int(where[k, 1]) + b) % N, (int(where[k, 0]) + a) % N
        d = (a + 0.5 - where[k, 0] % 1) ** 2 + (b + 0.5 - where[k, 1] % 1) ** 2 - size[k] ** 2
        old = near[i, j]
        less = d < old
        second[i, j] = np.where(less, old, np.minimum(second[i, j], d))
        near[i, j] = np.where(less, d, old)
        who[i, j] = np.where(less, k, who[i, j])
    wall = np.clip((second - near) / (2.2 * size[who] + 5), 0, 1)
    dx, dy = ((x - where[who, 0] + N / 2) % N - N / 2) / size[who], ((y - where[who, 1] + N / 2) % N - N / 2) / size[who]
    glint = np.exp(-((dx + 0.35) ** 2 + (dy + 0.35) ** 2) / 0.06) * np.clip((size[who] - 1.8) / 2, 0, 1)
    thin = np.clip((size[who] - 2.5) / 5, 0, 1)
    light = (0.72 + 0.28 * wall ** 0.5) * (1 - 0.30 * thin * wall) * (1 - 0.10 * (dx + dy)) + 0.30 * glint
    lump = layers(330, (5, 13, 30))
    shade = np.clip(1 + 9 * (np.roll(lump, -3, 0) - np.roll(lump, 3, 0) + np.roll(lump, -3, 1) - np.roll(lump, 3, 1)) * 0.13, 0.78, 1.15)
    out = mix((0.72, 0.63, 0.48), (0.93, 0.88, 0.77), layers(320, (4, 11, 34))) * (np.clip(light, 0.3, 1.15) * shade)[..., None]
    streak = np.clip(layers(340, (3, 9, 40, 90)) * 2.6 - 1.45, 0, 0.5)
    out = mix(out, out * (0.62, 0.45, 0.28), streak)
    # It is cream, and the bubbles are only its skin.
    smooth = out.mean((0, 1)) * (0.86 + 0.28 * layers(360, (3, 7, 16)))[..., None]
    return np.clip(mix(smooth, out, np.full((N, N), 0.42)), 0, 1)


def brwood():
    """Oak that has been scrubbed for years: its grain stands up, pale and close, with flecks across it and the line where water stood."""
    fine = field(401, 2.5, stretch=(0.022, 1))
    broad = field(402, 1.5, stretch=(0.12, 1))
    hair = field(403, 9, stretch=(0.05, 1))
    wave = (field(404, 3) - 0.5) * 0.05
    rings = 0.5 + 0.5 * np.sin(2 * np.pi * (13 * X + 9 * wave + 1.6 * broad))
    grain = 0.44 * fine + 0.26 * broad + 0.18 * rings + 0.12 * hair
    out = mix((0.58, 0.46, 0.325), (0.79, 0.665, 0.49), 1.4 * grain - 0.2)
    flecks = np.clip(field(405, 30, stretch=(0.5, 1)) * 3.2 - 2.5, 0, 0.7) * (broad > 0.5)
    out = mix(out, out * 1.16, flecks)
    # Grain that has opened, and grey where it dried in the draught.
    open_ = np.clip(field(406, 5, stretch=(0.05, 1)) * 4 - 3.05, 0, 1)
    out = mix(out, out * (0.42, 0.37, 0.33), open_ * 0.6)
    out = mix(out, out.mean(-1, keepdims=True) * np.array((1.0, 0.98, 0.94)), 0.55 * layers(410, (2, 5)))
    out = out * (0.84 + 0.32 * layers(420, (2, 5, 12)))[..., None]
    stain = np.clip(layers(430, (2, 5, 14)) * 2 - 1.0, 0, 0.22)
    return np.clip(mix(out, out * (0.60, 0.50, 0.42), stain), 0, 1)


def brcop():
    """Copper that has been beaten out by hand and never polished: broad shallow marks, brown from the fire, and bright where it is rubbed."""
    high = layers(501, (7, 11))
    shade = lit(high, 0.8)
    out = mix((0.50, 0.305, 0.215), (0.63, 0.40, 0.285), layers(510, (3, 7, 18)))
    out = mix(out, out * (0.52, 0.46, 0.45), np.clip(layers(520, (3, 8, 24)) * 2.2 - 1.05, 0, 0.42))
    out = mix(out, (0.36, 0.44, 0.38), np.clip(layers(530, (6, 20, 60)) * 4 - 2.9, 0, 0.22))
    rub = field(540, 150, stretch=(0.12, 1))
    return np.clip(out * (shade * (0.93 + 0.14 * rub))[..., None], 0, 1)


def brlime():
    """An old coat of lime with coarse sand in it, laid on with a float, washed white many times, and cracked as fine as hair."""
    r = np.random.default_rng(601)
    x, y = np.meshgrid(np.arange(N) + 0.5, np.arange(N) + 0.5)
    # How even it is: the float has gone over it in broad sweeps.
    sweep = field(602, 9, stretch=(1, 0.28)) * 0.6 + field(603, 7, stretch=(0.3, 1)) * 0.4
    high = 0.55 * layers(604, (3, 6, 13)) + 0.30 * sweep + 0.10 * layers(605, (60, 150))
    out = mix((0.70, 0.635, 0.52), (0.84, 0.785, 0.67), layers(606, (3, 7, 17)))
    # Where the last white is worn through there is the sand of the coat under it.
    worn = np.clip((layers(607, (4, 9, 24, 60)) - 0.53) * 9, 0, 1)
    sand = 0.80 + 0.34 * field(608, 190) * field(609, 330)
    under = np.array((0.60, 0.505, 0.375)) * sand[..., None]
    out = mix(out, under, worn * 0.36)
    edge = np.clip(1 - np.abs(worn - 0.25) / 0.25, 0, 1) * (layers(610, (5, 11)) > 0.45)
    out = out * (1 - 0.09 * edge)[..., None]
    # Grains that stand out, and pits where one has gone.
    for k in range(2600):
        a, b, q = r.integers(0, N), r.integers(0, N), r.uniform(0.55, 0.9) if r.random() < 0.7 else 1.10
        out[b, a] *= q
        if r.random() < 0.25:
            out[b, (a + 1) % N] *= q
            out[(b + 1) % N, a] *= q
    # Cracks: between the cells of a net that is bent, and only here and there.
    wx, wy = x + 46 * (layers(611, (6, 15, 40)) - 0.5) * 2, y + 46 * (layers(612, (6, 15, 40)) - 0.5) * 2
    spots = r.uniform(0, N, (15, 2))
    d = np.sort(np.stack([np.hypot((wx - a + N / 2) % N - N / 2, (wy - b + N / 2) % N - N / 2) for a, b in spots]), 0)
    line = np.clip(1.15 - (d[1] - d[0]) / 1.5, 0, 1) * np.clip((layers(613, (4, 9)) - 0.47) * 9, 0, 1)
    out = mix(out, np.array((0.20, 0.16, 0.12)) * np.ones_like(out), line * 0.62)
    stain = np.clip(layers(614, (2, 5, 12)) * 2.2 - 1.0, 0, 0.30)
    out = mix(out, out * (0.80, 0.70, 0.56), stain)
    return np.clip(out * (0.55 + 0.45 * lit(high, 1.1))[..., None], 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    for make in (brmalt, brbarm, brwood, brcop, brlime):
        rgb = np.clip(make(), 0, 1)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
