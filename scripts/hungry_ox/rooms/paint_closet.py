"""Paint what the cupboard of the Hungry Ox has for its own: washed linen, straw that lies one way, the clean wood of pails and handles, and
the old oak and the lime of a room where one stands with the nose at the wall.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_closet.py [--png DIRECTORY]

writes assets/textures/ox_clolin.ktx2, ox_clostr.ktx2, ox_cloash.ktx2, ox_clooak.ktx2 and ox_clolim.ktx2 with the tools of `paint.py`.
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from paint import N, OUT, X, Y, field, ktx2, layers, lit, mix, strands  # noqa: E402


def clolin():
    """Linen that has been boiled and beaten some two hundred times: thin threads, slubs, and here and there a faint crease of the press."""
    warp, weft = field(601, 210, stretch=(1, 11)), field(602, 210, stretch=(11, 1))
    fine = np.sin(2 * np.pi * X * 256) * 0.5 + np.sin(2 * np.pi * Y * 256) * 0.5
    c = mix((0.80, 0.755, 0.665), (0.875, 0.845, 0.775), layers(610, (3, 9, 30)))
    c = c * (1 + 0.085 * (warp - 0.5) + 0.095 * (weft - 0.5) + 0.02 * fine * (0.5 + field(603, 20)))[..., None]
    for seed, way in ((620, (22, 1)), (621, (1, 22))):
        slub = np.clip(field(seed, 90, 1.6, stretch=way) * 6 - 5.1, 0, 1)
        c = c * (1 + 0.06 * slub)[..., None]
    soft = layers(630, (8, 17, 34))
    c = c * np.clip(lit(soft, 0.55), 0.9, 1.08)[..., None]
    c = mix(c, c * (0.95, 0.87, 0.71), np.clip(layers(640, (5, 14)) * 2.4 - 1.5, 0, 0.2))
    return np.clip(c, 0, 1)


def clostr():
    """Rye straw as the sheaf has it, all one way, with the joints of the stalks."""
    c = strands(650, 2300, ((0.74, 0.60, 0.34), (0.82, 0.70, 0.45), (0.60, 0.46, 0.24), (0.66, 0.57, 0.35), (0.52, 0.38, 0.20)), (0.005, 0.0105), (0.22, 0.9), (0.085, 0.055, 0.025), 0.075)
    return np.clip(c * (0.86 + 0.28 * layers(651, (5, 20)))[..., None], 0, 1)


def grain(seed, rings, pale, late, pores, wave=1.0, much=0.55):
    """Wood that is cut along: the grain goes along Y, in flames where the board was sawn near the bark."""
    bend = field(seed, 3, stretch=(1, 4)) * 2.2 * wave + field(seed + 1, 9, stretch=(1, 7)) * 0.5 * wave
    ring = (X * rings + bend * rings * 0.16) % 1
    dark = np.clip((ring - 0.35) / 0.55, 0, 1) ** 1.6 * np.clip((1 - ring) / 0.08, 0, 1)
    dark = dark * (0.45 + 0.9 * field(seed + 2, 5, stretch=(1, 3)))
    thread = layers(seed + 3, (60, 130), stretch=(1, 30)) - 0.5
    c = mix(pale, late, np.clip(much * dark + 0.50 * thread + 0.14, 0, 1))
    short = np.clip(field(seed + 6, 230, 1.5, stretch=(1, 12)) * 3.2 - 2.15, 0, 1) * np.clip(0.35 + dark, 0, 1)
    return c * (1 - pores * short)[..., None], dark


def cloash():
    """Ash and lime wood, riven and shaved: what a cooper and a turner have left, and hands since then."""
    c, _ = grain(660, 13, (0.76, 0.63, 0.47), (0.60, 0.455, 0.31), 0.26)
    c = c * (0.90 + 0.20 * layers(670, (3, 8), stretch=(1, 2)))[..., None]
    c = mix(c, (0.40, 0.30, 0.205), np.clip(layers(674, (3, 8), stretch=(1, 3.5)) * 1.5 - 0.72, 0, 0.30))
    dent = np.clip(field(675, 120, 1.2, stretch=(7, 1.5)) * 9 - 8.45, 0, 1)
    return np.clip(mix(c, (0.84, 0.74, 0.59), dent * 0.30), 0, 1)


def clooak():
    """Oak that has been a shelf for eighty years: brown to the heart, with the silver in it, and rubbed pale where things are drawn over it."""
    c, dark = grain(680, 16, (0.58, 0.455, 0.325), (0.43, 0.315, 0.21), 0.30, 0.8, 0.5)
    silver = np.clip(field(690, 42, 1.3, stretch=(1.0, 3.5)) * 5 - 3.9, 0, 1) * (1 - dark)
    c = mix(c, (0.68, 0.56, 0.41), silver * 0.30)
    c = c * (0.91 + 0.18 * layers(691, (2, 6, 15), stretch=(1, 3.5)))[..., None]
    c = mix(c, (0.20, 0.135, 0.085), np.clip(layers(695, (4, 11), stretch=(1, 5)) * 1.2 - 0.62, 0, 0.24))
    check = np.clip(field(697, 90, 2.0, stretch=(1, 34)) * 12 - 11.35, 0, 1)
    c = mix(c, (0.115, 0.075, 0.045), check * 0.75)
    worn = np.clip(field(698, 150, 1.1, stretch=(1.5, 9)) * 9 - 8.3, 0, 1)
    return np.clip(mix(c, (0.72, 0.58, 0.42), worn * 0.25), 0, 1)


def clolim():
    """Lime on daub, laid on with a wooden float and washed every other spring: swells and hollows, hairs of the brush, sand, and fine cracks."""
    swell = layers(700, (4, 9, 21, 48))
    brush = (field(705, 130, stretch=(13, 1)) - 0.5) * np.clip(field(706, 4) * 2 - 0.5, 0, 1) + (field(707, 130, stretch=(1, 13)) - 0.5) * np.clip(field(708, 4) * 2 - 0.7, 0, 1)
    sand = field(709, 210) - 0.5
    c = mix((0.80, 0.745, 0.635), (0.875, 0.835, 0.745), layers(710, (2, 6, 18)))
    c = c * (np.clip(lit(swell, 0.95), 0.80, 1.17) * (1 + 0.10 * brush + 0.07 * sand))[..., None]
    # Cracks run where three flakes of it would part, and most of them stop half way.
    r = np.random.default_rng(711)
    n = 5
    g = (np.stack(np.meshgrid(np.arange(n), np.arange(n)), -1).reshape(-1, 2) + 0.5 + r.uniform(-0.45, 0.45, (n * n, 2))) / n
    x, y = X + (field(712, 9) - 0.5) * 0.06 + (field(714, 45) - 0.5) * 0.004, Y + (field(713, 9) - 0.5) * 0.06 + (field(715, 45) - 0.5) * 0.004
    best, second = np.full((N, N), 9.0), np.full((N, N), 9.0)
    for a, b in g:
        dx, dy = np.abs(x - a) % 1, np.abs(y - b) % 1
        d = np.hypot(np.minimum(dx, 1 - dx), np.minimum(dy, 1 - dy))
        second = np.where(d < best, best, np.minimum(second, d))
        best = np.minimum(best, d)
    part = np.clip(field(716, 3.2, 1.4) * 4 - 2.5, 0, 1)
    line = np.clip(1 - (second - best) / 0.0042, 0, 1) * part
    c = mix(c, c * (0.50, 0.44, 0.36), line * 0.75)
    pit = np.clip(field(717, 95, 1.2) * 9 - 8.5, 0, 1)
    c = mix(c, c * (0.72, 0.66, 0.57), pit * 0.8)
    return np.clip(mix(c, c * (0.93, 0.85, 0.70), np.clip(layers(720, (3, 9, 30)) * 1.8 - 0.95, 0, 0.35)), 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    for make in (clolin, clostr, cloash, clooak, clolim):
        rgb = np.clip(make(), 0, 1)
        assert rgb.shape[:2] == (N, N)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
