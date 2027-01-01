"""Paint what the corridor on the loft of the Hungry Ox is made of: the walls, lime over clay that was smoothed by hand, and the
mat of plaited rushes.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_landing.py [--png DIRECTORY]

writes assets/textures/ox_daub.ktx2, 1024 by 1024 for 2 m of wall, and ox_rush.ktx2, 512 by 512 for six strips of 75 mm.
Both repeat.
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402
from paint import OUT, field, ktx2, layers, lit, mix  # noqa: E402


def sized(n):
    """The pictures here have a size of their own."""
    global N, X, Y
    paint.N = N = n
    paint.Y, paint.X = Y, X = np.mgrid[0:n, 0:n] / n


def sweeps():
    """The height that the trowel left: short arcs, laid over each other in no order, each with a low ridge at its edge."""
    r = np.random.default_rng(4)
    high = np.zeros((N, N))
    for _ in range(230):
        cx, cy, long, wide, turn, bend = r.uniform(), r.uniform(), r.uniform(0.07, 0.17), r.uniform(0.018, 0.036), r.uniform(-0.8, 0.8) + np.pi * r.integers(2), r.uniform(-2.2, 2.2)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        b = b - bend * a * a
        inside = np.clip((1 - np.abs(a) / long) * 6, 0, 1) * np.clip((1 - np.abs(b) / wide) * 5, 0, 1)
        ridge = np.exp(-(((np.abs(b) - wide * 0.93) / 0.0024) ** 2)) * np.clip((1 - np.abs(a) / long) * 6, 0, 1)
        high = high * (1 - 0.8 * inside) + r.uniform(-0.5, 0.5) * 0.8 * inside + 0.30 * ridge
    return high


def cracks():
    """Hairs, where the clay shrank: the borders between a few places, wavering, and broken off here and there."""
    r = np.random.default_rng(12)
    places = r.uniform(0, 1, (13, 2))
    x, y = (X + (field(31, 6) - 0.5) * 0.060 + (field(32, 42) - 0.5) * 0.0075, Y + (field(33, 6) - 0.5) * 0.060 + (field(34, 42) - 0.5) * 0.0075)
    d = np.sort([np.hypot((x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5) for a, b in places], axis=0)
    gap = d[1] - d[0]
    there = np.clip(field(35, 5, 1.4) * 4 - 2.3, 0, 1)
    # How many pixels off, so that a crack is as thin where two places lie alike far away.
    off = gap / np.maximum(np.hypot((np.roll(gap, -1, 1) - np.roll(gap, 1, 1)) / 2, (np.roll(gap, -1, 0) - np.roll(gap, 1, 0)) / 2), 2e-4)
    return np.clip(1.35 - off / (0.6 + 1.1 * field(36, 20)), 0, 1) * there


def daub():
    """Old lime. What is dark in it is only dust in the hollows, hair and chopped straw, and no spot is so large that one
    knows it again a step further on."""
    high = sweeps() * 0.9 + layers(41, (40, 110, 300)) * 1.2
    c = mix((0.805, 0.780, 0.725), (0.900, 0.884, 0.843), layers(51, (6, 17, 52)))
    c = mix(c, (0.800, 0.740, 0.640), np.clip(layers(61, (9, 26, 90), stretch=(1, 0.6)) * 2.2 - 1.15, 0, 0.45))
    c = c * lit(high, 0.24)[..., None]
    # Where flakes went from the coat on top, one sees the older one under it.
    flake = np.clip(layers(71, (16, 60, 170)) * 12 - 9.4, 0, 1)
    c = mix(c, (0.755, 0.715, 0.640), 0.55 * flake)
    c = c * (1 - 0.22 * np.clip(flake - np.roll(flake, 2, 0), 0, 1))[..., None]
    c = mix(c, (0.27, 0.21, 0.15), 0.72 * cracks())
    r = np.random.default_rng(8)
    for _ in range(46):
        cx, cy, long, turn = r.uniform(), r.uniform(), r.uniform(0.0018, 0.0055), r.uniform(0, np.pi)
        dx, dy = (X - cx + 0.5) % 1 - 0.5, (Y - cy + 0.5) % 1 - 0.5
        a, b = dx * np.cos(turn) + dy * np.sin(turn), -dx * np.sin(turn) + dy * np.cos(turn)
        c = mix(c, (0.58, 0.47, 0.30), 0.7 * np.clip((long - np.abs(a)) * 900, 0, 1) * np.clip(1.2 - np.abs(b) * N, 0, 1))
    return c


def rush():
    """Six plaits of rushes side by side, sewn edge to edge. X goes along them. Each strand has five blades."""
    r = np.random.default_rng(21)
    row = np.floor(Y * 6).astype(int) % 6
    across = (Y * 6) % 1 - 0.5
    half = (across > 0).astype(int)
    rounds = 13
    push = r.uniform(0, 1, 6)[row] + 0.06 * (field(81, 5) - 0.5)
    # A strand comes in from the edge on a slant, goes under at the middle, and the one from the other side lies over it.
    along = X * rounds + push + 0.5 * half + 2.3 * (0.5 - np.abs(across)) ** 1.35
    strand = np.floor(along).astype(int) % rounds
    f = along % 1
    blades = f * 5
    blade = np.floor(blades).astype(int)
    tone = r.uniform(0.84, 1.10, (6, 2, rounds))[row, half, strand] * r.uniform(0.80, 1.14, (6, 2, rounds, 5))[row, half, strand, blade]
    round_ = np.sqrt(np.clip(1 - (2 * f - 1) ** 2, 0, 1)) * 0.55 + 0.45 * np.sqrt(np.clip(1 - (2 * (blades % 1) - 1) ** 2, 0, 1))
    under = np.clip(np.abs(across) / 0.10, 0, 1) * 0.35 + 0.65
    edge = np.clip((0.5 - np.abs(across)) / 0.045, 0, 1) * 0.6 + 0.4
    green = r.uniform(0, 1, (6, 2, rounds))[row, half, strand]
    c = mix((0.80, 0.66, 0.42), (0.62, 0.58, 0.36), np.clip(green * 2.4 - 1.9, 0, 1)) * (tone * (0.30 + 0.75 * round_) * under * edge)[..., None]
    c = c * (0.88 + 0.24 * field(83, 70, stretch=(0.25, 1)))[..., None]
    # The thread between the strips, where it lies on top.
    seam = np.exp(-(((0.5 - np.abs(across)) / 0.045) ** 2)) * (((X * 26 + 0.5 * row) % 1) < 0.42)
    return np.clip(mix(c, (0.55, 0.45, 0.31), 0.75 * seam) * 1.08, 0, 1)


if __name__ == "__main__":
    for make, n in ((daub, 1024), (rush, 512)):
        sized(n)
        rgb = np.clip(make(), 0, 1)
        if "--png" in sys.argv:
            from PIL import Image

            out = Path(sys.argv[sys.argv.index("--png") + 1])
            out.mkdir(parents=True, exist_ok=True)
            Image.fromarray(np.uint8(np.tile(rgb, (1024 // n, 1024 // n, 1)) * 255 + 0.5)).save(out / f"ox_{make.__name__}.png")
        else:
            (OUT / f"ox_{make.__name__}.ktx2").write_bytes(ktx2(rgb))
        print(f"ox_{make.__name__} gives back", (rgb**2.2).mean((0, 1)).round(3))
