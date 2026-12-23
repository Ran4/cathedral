# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Make the black runs that rain has drawn below every ledge of the Lanthorn.

The picture is dark all over. Its alpha is the soot: thick at the top, in streaks of uneven
length that thin out downward. It repeats sideways only.
"""

import argparse
from pathlib import Path

import numpy as np

from generate_lanthorn_limestone import ktx2

N = 1024


def make(seed=39011):
    r = np.random.default_rng(seed)

    def wave(knots):
        a = r.uniform(0, 1, knots)
        t = np.arange(N) * knots / N
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        return a[i % knots] * (1 - f) + a[(i + 1) % knots] * f

    y = np.arange(N)[:, None] / N
    # How far down each streak runs, and how black it is, column by column.
    reach = 0.12 + 0.42 * wave(18) ** 1.6 + 0.30 * wave(61) ** 2.5 + 0.16 * wave(170) ** 3
    black = 0.35 + 0.35 * wave(27) + 0.30 * wave(120)
    fall = np.clip(1 - y / np.maximum(reach[None, :], 1e-3), 0, 1) ** 1.3
    alpha = fall * black[None, :]
    # A film of soot right under the ledge.
    alpha += 0.42 * np.clip(1 - y / 0.10, 0, 1) ** 1.6
    thin = 0.0
    for knots, share in ((40, 0.16), (160, 0.12), (420, 0.10)):
        grid = r.uniform(-1, 1, (knots, knots))
        t = np.arange(N) * knots / N
        i, f = t.astype(int), t % 1
        row = grid[:, i % knots] * (1 - f) + grid[:, (i + 1) % knots] * f
        thin = thin + share * (row[i % knots] * (1 - f[:, None]) + row[(i + 1) % knots] * f[:, None])
    alpha = np.clip(alpha * (1 + thin), 0, 1) * 0.86
    # Clear at the foot, whatever the filter does there.
    alpha *= np.clip((1 - y) / 0.06, 0, 1)
    rgb = np.empty((N, N, 3))
    rgb[:] = (43, 38, 33)
    return np.uint8(np.dstack([rgb, alpha * 255]) + 0.5)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    picture = make()
    if a.png:
        from PIL import Image

        Image.fromarray(picture).save(a.png)
    a.out.write_bytes(ktx2(picture))
    print("mean alpha", picture[..., 3].mean() / 255, "bytes", a.out.stat().st_size)
