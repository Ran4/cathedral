"""Paint the oak of all the rooms in the Hungry Ox.

    uv run --no-project --with numpy --with pillow --with zstandard python scripts/hungry_ox/rooms/paint_oak.py [--png DIRECTORY]

writes assets/textures/ox_oak.ktx2, 2048 by 2048 for 2 m, so that one pixel is a millimetre. It repeats, and the grain runs up. On the
whole it gives back as much light as `coswald_oak`, which was there before it, so what is baked for that one goes with this too.
"""
import sys
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import paint  # noqa: E402
from paint import OUT, field, ktx2, layers, lit, mix  # noqa: E402

N = 2048
EVEN = np.array((0.1522, 0.1264, 0.1002))


def sized(n):
    global N, X, Y
    paint.N = N = n
    paint.Y, paint.X = Y, X = np.mgrid[0:n, 0:n] / n


def apart(x, y, a, b):
    """How far each place is from (a, b), round the edges of the picture."""
    return (x - a + 0.5) % 1 - 0.5, (y - b + 0.5) % 1 - 0.5


def oak():
    r = np.random.default_rng(1502)
    # The yearly rings, cut along the trunk: lines that go apart and together, and where the saw met them flat they close in long arches.
    flat = np.clip(field(501, 3, stretch=(1, 2.5)) * 3 - 1.5, 0, 1)
    phase = X * 330 + (20 + 120 * flat) * (field(502, 5, stretch=(1, 7)) - 0.5) + 17 * (field(505, 13, stretch=(1, 9)) - 0.5) + 2.6 * (field(503, 24, stretch=(1, 7)) - 0.5) + 0.7 * (field(504, 90, stretch=(1, 9)) - 0.5)
    dark, rough = np.zeros((N, N)), field(506, 34) - 0.5
    for _ in range(11):
        a, b, size, lean, wide = r.uniform(), r.uniform(), r.uniform(0.0040, 0.0100), r.uniform(-0.5, 0.5), r.uniform(0.75, 1.15)
        dx, dy = apart(X, Y, a, b)
        dx = (dx + lean * dy) / wide
        # The rings go round a knot, and close above and below it.
        d = np.hypot(dx / size, dy / size / 1.25) * (1 + 0.30 * rough) + 0.16 * rough
        phase = phase + np.sign(r.uniform(-1, 1)) * 9 * size / 0.009 * np.exp(-np.hypot(dx / size / 2.1, dy / size / 5.0) ** 1.5)
        dark = np.maximum(dark, np.clip(1.30 - d, 0, 1) ** 0.9 * (0.86 + 0.10 * np.cos(d * 11 + 5 * rough)) + 0.5 * np.exp(-(((d - 1.05) / 0.16) ** 2)))
    ring, line = np.floor(phase).astype(int), phase % 1
    # Good years and bad ones come in rows.
    years = r.uniform(0, 1, 8192)
    years = 0.45 * years + 0.55 * (np.convolve(years, np.ones(7) / 7, "same") * 2.6 - 0.8)
    own = years[ring % 8192]
    c = mix((0.625, 0.565, 0.490), (0.430, 0.370, 0.305), 0.50 * line**2.2 + 0.55 * own)
    # Pores lie in rows where each ring begins.
    pore = np.clip(field(510, 620, stretch=(1, 16)) * 5 - 3.3, 0, 1) * np.clip(1.25 - 1.3 * line, 0.15, 1)
    c = mix(c, (0.25, 0.20, 0.155), 0.52 * pore)
    fibre = field(511, 700, stretch=(1, 30))
    c = c * (0.90 + 0.20 * fibre)[..., None]
    # Where it was split through the heart the rays show, as pale flecks across the grain.
    ray = np.clip(field(520, 120, stretch=(0.55, 1.9)) * 6 - 4.4, 0, 1) * np.clip(field(521, 3, stretch=(1, 3)) * 4 - 2.3, 0, 1)
    c = mix(c, (0.70, 0.645, 0.56), 0.34 * ray)
    # No two staves of it have the same colour, and hands, smoke and water have been there.
    tone = layers(530, (7, 19), stretch=(1, 11))
    c = c * (0.80 + 0.40 * tone)[..., None] * mix((1.03, 1.0, 0.95), (0.96, 1.0, 1.05), layers(531, (3, 8), stretch=(1, 2)))
    c = mix(c, (0.33, 0.285, 0.235), 0.42 * np.clip(layers(532, (5, 14, 60), stretch=(1, 2.2)) * 3.2 - 1.9, 0, 1))
    c = mix(c, (0.205, 0.140, 0.095), 0.86 * np.clip(dark, 0, 1))
    # The adze left shallow hollows.
    c = c * lit(layers(540, (11, 24), stretch=(0.9, 0.7)) * 9, 0.10)[..., None]
    c = mix(c, (0.105, 0.080, 0.062), 0.93 * checks(phase, r))
    c = np.clip(c, 0, 1) ** 2.2
    return np.clip(c * EVEN / c.mean((0, 1)), 0, 1) ** (1 / 2.2)


def checks(phase, r):
    """Where it dried and opened: a few thin lines that follow the grain."""
    out = np.zeros((N, N))
    gx, gy = np.roll(phase, -3, 1) - np.roll(phase, 3, 1), np.roll(phase, -3, 0) - np.roll(phase, 3, 0)
    gx = np.where(abs(gx) > N, 330 * 6 / N, gx)
    for _ in range(26):
        x, y, long, wide = r.uniform(0, N), int(r.uniform(0, N)), int(r.uniform(0.02, 0.13) * N), r.uniform(0.45, 1.25)
        for j in range(long):
            row, at = (y + j) % N, int(x) % N
            slope = -gy[row, at] / gx[row, at] if abs(gx[row, at]) > 0.3 else 0.0
            x += float(np.clip(slope, -0.12, 0.12)) + r.normal() * 0.10
            w = wide * (np.sin(np.pi * (j + 1) / (long + 1)) ** 0.5) * (1 + 0.25 * np.sin(j / 17))
            cols = np.arange(int(x) - 4, int(x) + 6)
            out[row, cols % N] = np.maximum(out[row, cols % N], np.clip(w + 0.5 - abs(cols - x), 0, 1))
    return out


if __name__ == "__main__":
    sized(2048)
    rgb = oak()
    if "--png" in sys.argv:
        from PIL import Image

        out = Path(sys.argv[sys.argv.index("--png") + 1])
        Image.fromarray(np.uint8(rgb * 255 + 0.5)).save(out / "ox_oak.png")
    else:
        (OUT / "ox_oak.ktx2").write_bytes(ktx2(rgb))
    print("ox_oak gives back", (rgb**2.2).mean((0, 1)).round(4), (rgb**2.2).std((0, 1)).round(3))
