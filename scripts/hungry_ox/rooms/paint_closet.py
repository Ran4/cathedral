"""Paint what the cupboard of the Hungry Ox has for its own: washed linen, straw that lies one way, the clean wood of pails and handles, and
the old oak and the lime of a room where one stands with the nose at the wall.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_closet.py [--png DIRECTORY]

writes assets/textures/ox_clolin.ktx2, ox_clostr.ktx2, ox_cloash.ktx2, ox_clobee.ktx2, ox_clopot.ktx2, ox_clooak.ktx2 and ox_clolim.ktx2 with the tools of `paint.py`.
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
    c = mix((0.80, 0.755, 0.665), (0.875, 0.845, 0.775), layers(610, (2, 5)))
    c = c * (1 + 0.085 * (warp - 0.5) + 0.095 * (weft - 0.5) + 0.02 * fine * (0.5 + field(603, 20)))[..., None]
    for seed, way in ((620, (22, 1)), (621, (1, 22))):
        slub = np.clip(field(seed, 90, 1.6, stretch=way) * 6 - 5.1, 0, 1)
        c = c * (1 + 0.06 * slub)[..., None]
    soft = layers(630, (8, 17, 34))
    c = c * np.clip(lit(soft, 0.32), 0.92, 1.07)[..., None]
    c = mix(c, c * (0.96, 0.90, 0.78), np.clip(layers(640, (3, 7)) * 2.0 - 1.1, 0, 0.16))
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
    c, dark = grain(680, 16, (0.58, 0.455, 0.325), (0.45, 0.335, 0.228), 0.11, 0.5, 0.30)
    silver = np.clip(field(690, 42, 1.3, stretch=(1.0, 3.5)) * 5 - 3.9, 0, 1) * (1 - dark)
    c = mix(c, (0.68, 0.56, 0.41), silver * 0.30)
    c = c * (0.91 + 0.18 * layers(691, (2, 6, 15), stretch=(1, 3.5)))[..., None]
    c = mix(c, (0.20, 0.135, 0.085), np.clip(layers(695, (4, 11), stretch=(1, 5)) * 1.2 - 0.62, 0, 0.24))
    check = np.clip(field(697, 90, 2.0, stretch=(1, 34)) * 12 - 11.35, 0, 1)
    c = mix(c, (0.115, 0.075, 0.045), check * 0.50)
    c = c * (1 + 0.16 * (field(699, 250, stretch=(1, 11)) - 0.5) + 0.05 * (field(700, 170, stretch=(7, 1)) - 0.5))[..., None]  # The fibres, and across them the saw.
    worn = np.clip(field(698, 150, 1.1, stretch=(1.5, 9)) * 9 - 8.3, 0, 1)
    return np.clip(mix(c, (0.72, 0.58, 0.42), worn * 0.25), 0, 1)


def clobee():
    """Beech, lime and willow, which has no pores to speak of: pale, even, with the short dark flecks of beech, and brown where hands hold it."""
    c, dark = grain(760, 13, (0.80, 0.665, 0.480), (0.66, 0.505, 0.335), 0.10, 0.22, 0.30)
    fleck = np.clip(field(770, 200, 1.5, stretch=(1.4, 9)) * 7 - 5.6, 0, 1)
    c = mix(c, c * (0.78, 0.69, 0.60), fleck * 0.05)
    c = c * (0.90 + 0.20 * layers(771, (3, 8), stretch=(1, 4)))[..., None]
    hand = np.clip(layers(775, (3, 7, 20), stretch=(1, 1.6)) * 2.6 - 1.35, 0, 1)
    c = mix(c, c * (0.78, 0.69, 0.58), hand * 0.40)
    nick = np.clip(field(778, 120, 1.9, stretch=(1, 14)) * 12 - 11.2, 0, 1)
    return np.clip(mix(c, c * 0.45, nick * 0.22), 0, 1)


def clopot():
    """Glaze on a pot from the next town: thin where the fingers went round and thick between, run downwards, clouded by the smoke of the kiln, with
    a few specks of iron no bigger than a pin's head."""
    rings = layers(800, (34, 70), stretch=(24, 1)) - 0.5
    cloud = layers(804, (2, 5, 11))
    run = layers(808, (16, 40), stretch=(1, 7)) - 0.5
    c = mix((0.69, 0.63, 0.545), (0.81, 0.76, 0.67), np.clip(cloud * 1.5 - 0.25, 0, 1))
    c = c * (1 + 0.045 * rings + 0.08 * run)[..., None]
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
    runs, dull = layers(830, (26, 60), stretch=(1, 5)), layers(834, (9, 24, 60), stretch=(1, 2.2))
    fat = mix((0.815, 0.775, 0.685), (0.725, 0.650, 0.520), np.clip(dull * 1.9 - 0.5, 0, 1)) * np.clip(lit(runs * 0.16, 0.8), 0.84, 1.10)[..., None]
    fat = fat * (1 - 0.30 * np.clip(field(842, 110, 1.5) * 14 - 13.55, 0, 1))[..., None]
    return np.clip(np.where((X < 0.225)[..., None], fat, c), 0, 1)


def clolim():
    """Lime on daub, washed every other spring with a brush of bristle: coat on coat, sand, pits, hair-cracks, and what has rubbed off."""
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
    # Cracks as thin as a hair, where it dried too fast.
    w = 0.02 * (layers(730, (9, 27)) - 0.5) * 2
    for _ in range(5):
        cx, cy, a, bend = r.uniform(0, 1), r.uniform(0, 1), r.uniform(0, np.pi), r.uniform(-3, 3)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        u, v = dx * np.cos(a) + dy * np.sin(a), -dx * np.sin(a) + dy * np.cos(a)
        line = np.clip(1 - np.abs(v + w - bend * u * u) * N / 0.9, 0, 1) * np.clip((r.uniform(0.05, 0.13) - np.abs(u)) / 0.04, 0, 1)
        c = c * (1 - 0.20 * line)[..., None]
    return np.clip(c, 0, 1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    for make in (clolin, clostr, cloash, clobee, clooak, clopot, clolim):
        rgb = np.clip(make(), 0, 1)
        assert rgb.shape[:2] == (N, N)
        if a.png:
            from PIL import Image

            a.png.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(a.png / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print("ox_" + make.__name__, "gives back", (rgb**2.2).mean((0, 1)).round(3))
