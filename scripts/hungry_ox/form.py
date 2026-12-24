"""The form of the Hungry Ox, put together.

    uv run --no-project --with numpy python scripts/hungry_ox/form.py

prints how much there is of each material. bake.py works out the light in it, and look.py draws it.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import numpy as np  # noqa: E402

import room  # noqa: E402
from tools import Inn  # noqa: E402


# How far the room lies over the floor of the house, to meet the lane behind it.
DROP = dict(level=0.0, terraces=0.60)


def yard(city):
    """How high the ground before the door to the Cut lies over the floor of the room. It follows the ground of
    the city that climbs to within a centimetre and a half."""
    if city == "level":
        return lambda u, v: 0.0
    return lambda u, v: 0.1583 + 0.0555 * (u - 20) + 0.0056 * (v - 5.6) - 0.0014 * (u - 20) ** 2 - 0.0011 * (u - 20) * (v - 5.6)


# The light lies in the corners of the meshes, so no side may be longer than this.
FINE = dict(stone=0.30, plaster=0.34, oak=0.50, cloth=0.3, apron=0.6)


def divide(a, most):
    """Halve the longest side of every triangle that has one over `most`. A narrow one may be longer."""
    keys = ("p", "n", "uv", "c")
    while True:
        i = a["i"].astype(int)
        t = a["p"][i]
        long = np.linalg.norm(t - np.roll(t, -1, 1), axis=2)
        k = long.argmax(1)
        high = np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1) / long.max(1)
        cut = long.max(1) > np.where(high < 0.07, 2.6 * most, most)
        if not cut.any():
            return a
        r = np.flatnonzero(cut)
        x, y, z = (i[r, (k[r] + s) % 3] for s in range(3))
        new = len(a["p"]) + np.arange(len(r))
        for key in keys:
            half = (a[key][x] + a[key][y]) / 2
            if key == "n":
                half /= np.maximum(np.linalg.norm(half, axis=1, keepdims=True), 1e-9)
            a[key] = np.concatenate([a[key], half.astype(a[key].dtype)])
        a["i"] = np.concatenate([i[~cut], np.stack([x, new, z], 1), np.stack([new, y, z], 1)]).astype(np.uint32)


def build(city="level"):
    """The meshes by material, the solids as (corners in the plan, foot, top), the lights and the flues."""
    k = Inn(1887)
    room.build(k, DROP[city], yard(city))
    meshes = {name: b.arrays() for name, b in k.batches.items() if b.i}
    for name, most in FINE.items():
        divide(meshes[name], most)
    return meshes, k.solids, k.lights, k.flues


if __name__ == "__main__":
    for city in DROP:
        meshes, solids, lights, flues = build(city)
        print(city, {n: len(a["i"]) for n, a in meshes.items()}, "sum", sum(len(a["i"]) for a in meshes.values()), "solids", len(solids), "lights", len(lights))
