"""The hair of the oxen, as a small grey picture that repeats. The colour is in the corners of the mesh.

    uv run --no-project --with numpy --with pillow python scripts/tally/paint.py

It is made as the coat of the dogs is (src/smart_actors/dogs/coat_surface.rs), with longer locks.
"""
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 512
OUT = Path(__file__).resolve().parents[2] / "assets/textures/tally_hide.png"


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


if __name__ == "__main__":
    Image.fromarray(hide()).convert("RGB").save(OUT, optimize=True)
    print(OUT, OUT.stat().st_size)
