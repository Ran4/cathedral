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


def build(city="level"):
    """The meshes by material, those within and those without, the solids as (corners in the plan, foot, top), and
    the lights: where, how large, how many lumens."""
    k, out = Inn(1887), Inn(1888)
    room.build(k, out, DROP[city], yard(city))
    arrays = lambda k: {name: b.arrays() for name, b in k.batches.items() if b.i}
    return arrays(k), arrays(out), k.solids + out.solids, k.lights + out.lights


if __name__ == "__main__":
    for city in DROP:
        *meshes, solids, lights = build(city)
        for where, m in zip(("within", "without"), meshes):
            print(city, where, {n: len(a["i"]) for n, a in m.items()}, "sum", sum(len(a["i"]) for a in m.values()))
        print(city, "solids", len(solids), "lights", len(lights))
