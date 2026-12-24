"""The hair of the oxen and the cloth of the bales, as small pictures that repeat. The colour is in the
corners of the mesh.

    uv run --no-project --with numpy --with pillow python scripts/tally/paint.py [--png DIRECTORY]

writes assets/textures/tally_hide.png and tally_sacking*.ktx2, or with `--png` the sacking for look.py.
The coat is made as that of the dogs is (src/smart_actors/dogs/coat_surface.rs), with longer locks.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 512
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/textures"


def borrowed():
    """The painter of Coswald's Yard, who has the same name."""
    spec = importlib.util.spec_from_file_location("coswald_paint", ROOT / "scripts/coswald/paint.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def field(u, v, nx, ny, seed):
    """Smooth noise that repeats after 1."""
    grid = np.random.default_rng(seed).random((nx, ny))
    x, y = u * nx, v * ny
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    a, b = x - i, y - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
    at = lambda p, q: grid[(i + p) % nx, (j + q) % ny]
    return (at(0, 0) * (1 - a) + at(1, 0) * a) * (1 - b) + (at(0, 1) * (1 - a) + at(1, 1) * a) * b


def hide():
    v, u = np.meshgrid(*2 * [np.arange(SIZE) / SIZE], indexing="ij")
    lean = (field(u, v, 4, 3, 1) - 0.5) * 0.05 + (field(u, v, 15, 11, 2) - 0.5) * 0.018
    lock = field(u + lean, v, 22, 7, 3)
    hair = field(u + lean, v, 90, 17, 4)
    fine = field(u + lean, v, 220, 40, 5)
    worn = field(u, v, 4, 5, 6)
    value = 0.46 + 0.17 * lock + 0.20 * hair + 0.20 * fine + 0.12 * worn
    between = np.clip((0.45 - lock) / 0.45, 0, 1) * np.clip((0.6 - hair) / 0.6, 0, 1)
    value *= 1 - 0.42 * between
    return np.uint8(np.clip(value, 0, 1) * 255)


def sacking(tools):
    """Coarse canvas that has been wet and dragged about: threads, creases, stains and a darn or two."""
    s, step, mix = tools.Sheet(1024, 1.1, 91), tools.step, tools.mix
    threads = 118 / s.span
    a = s.x * threads + 0.45 * s.noise(0.03, 0.3)
    b = s.y * threads + 0.45 * s.noise(0.3, 0.03)
    over = (np.floor(a) + np.floor(b)) % 2
    warp, weft = np.sin(np.pi * (a % 1)) ** 0.7, np.sin(np.pi * (b % 1)) ** 0.7
    weave = np.where(over > 0.5, warp, weft)
    # Creases are sharp on their backs and run a hand's breadth or two.
    crease = np.zeros_like(a)
    for wide, high, deep in ((0.10, 0.34, 0.0050), (0.34, 0.11, 0.0042), (0.06, 0.13, 0.0020), (0.13, 0.06, 0.0020)):
        crease += deep * step(1 - np.abs(s.noise(wide, high)), 0.35, 1.0)
    high = 0.00045 * weave + crease + 0.004 * s.noise(0.22)
    rgb = np.empty((s.n, s.n, 3), np.float32)
    rgb[:] = (178, 172, 162)
    rgb = mix(rgb, (128, 119, 105), step(-weave, -0.62, 0.0) * 0.75)
    slub = s.noise(0.004, 0.10) + s.noise(0.10, 0.004)
    rgb *= (1 + 0.018 * slub)[..., None]
    old = s.clouds(0.55, 0.22, 0.09)
    rgb = mix(rgb, (128, 112, 92), step(old, 0.0, 2.2) * 0.50)
    rgb = mix(rgb, (112, 98, 80), step(s.clouds(0.30, 0.12), 1.0, 2.4) * 0.55)
    rgb = mix(rgb, (194, 187, 174), step(-old, 0.3, 2.2) * 0.35)
    # Dirt stays where the cloth is folded in, and the backs of the creases are worn pale.
    flat = crease / crease.max()
    rgb *= (0.90 + 0.17 * flat)[..., None]
    return rgb, tools.relief(high, s)


if __name__ == "__main__":
    tools = borrowed()
    folder = Path(sys.argv[sys.argv.index("--png") + 1]) if "--png" in sys.argv else None
    if folder is None:
        Image.fromarray(hide()).convert("RGB").save(OUT / "tally_hide.png", optimize=True)
    for end, picture in zip(("", "_relief"), sacking(tools)):
        picture = np.uint8(np.clip(picture + 0.5, 0, 255))
        print("tally_sacking" + end, picture.shape, "mean in linear light", ((picture / 255.0) ** 2.2).mean((0, 1)).round(3))
        if folder:
            Image.fromarray(picture).save(folder / f"tally_sacking{end}.png")
        else:
            (OUT / f"tally_sacking{end}.ktx2").write_bytes(tools.ktx2(picture, not end))
