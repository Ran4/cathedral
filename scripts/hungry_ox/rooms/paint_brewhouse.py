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
    """Barm: a thick cream full of pores as fine as in a crumpet, with larger bubbles in nests, and smooth where it has run together."""
    r = np.random.default_rng(302)
    x, y = np.meshgrid(np.arange(N) + 0.5, np.arange(N) + 0.5)
    lump = layers(330, (4, 9, 20))
    out = mix((0.80, 0.715, 0.56), (0.92, 0.86, 0.735), layers(320, (4, 11, 34))) * (0.62 + 0.38 * lit(lump, 0.9))[..., None]
    # Where the pores are: thick here, and hardly any there.
    where = np.clip((layers(350, (4, 9, 22)) - 0.36) * 3.2, 0, 1)
    shade = np.ones((N, N))
    for k in range(9000):
        a, b = r.uniform(0, N, 2)
        if r.random() > where[int(b), int(a)]:
            continue
        size = 0.55 + 1.5 * r.random() ** 4
        h = int(size + 2)
        j, i = np.mgrid[-h:h + 1, -h:h + 1]
        d = np.hypot(i - a % 1 + 0.5, j - b % 1 + 0.5) / size
        q, w = (int(b) + j) % N, (int(a) + i) % N
        shade[q, w] *= 1 - r.uniform(0.18, 0.46) * np.clip(1.5 - d, 0, 1)
    # Nests of bubbles that one can count, each with a bright rim and a dark heart.
    for k in range(34):
        a0, b0 = r.uniform(0, N, 2)
        for _ in range(int(r.integers(4, 16))):
            a, b, size = a0 + r.normal(0, 11), b0 + r.normal(0, 11), r.uniform(2.0, 5.5)
            h = int(size + 3)
            j, i = np.mgrid[-h:h + 1, -h:h + 1]
            dx, dy = i - a % 1 + 0.5, j - b % 1 + 0.5
            d = np.hypot(dx, dy) / size
            q, w = (int(b) + j) % N, (int(a) + i) % N
            shade[q, w] *= np.where(d < 1, 0.80 + 0.16 * d**3, 1) * (1 + 0.16 * np.exp(-((d - 1) / 0.16) ** 2)) * (1 + 0.25 * np.exp(-((dx / size + 0.35) ** 2 + (dy / size + 0.35) ** 2) / 0.05))
    out = out * np.clip(shade, 0.35, 1.25)[..., None]
    dry = np.clip(layers(340, (3, 7, 18)) * 2.4 - 1.25, 0, 0.40)
    return np.clip(mix(out, out * (0.74, 0.58, 0.40), dry), 0, 1)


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
