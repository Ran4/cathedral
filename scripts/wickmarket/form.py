"""The form of the Wickmarket, put together from its houses, its gate and its stalls.

    uv run --no-project --with numpy python scripts/wickmarket/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import east  # noqa: E402
import gate  # noqa: E402
import houses  # noqa: E402
import stalls  # noqa: E402
from works import Works  # noqa: E402


# The eastern houses are a draft that nobody has seen in the game yet.
EAST = "WICKMARKET_EAST" in os.environ


def build(only=None):
    """The meshes by material, the solids as (corners in the plan, foot, top), the lights and the flues."""
    k = Works(1124)
    parts = [("houses", houses.build), ("gate", gate.build), ("stalls", stalls.build), ("moved", stalls.moved)]
    if EAST:
        parts.append(("east", east.build))
    for name, part in parts:
        if only is None or name in only:
            k.wood = 0.5 if name in ("stalls", "moved") else 1.0
            part(k)
    return {name: b.arrays() for name, b in k.batches.items() if b.i}, k.solids, k.lights, k.flues


if __name__ == "__main__":
    for part in ("houses", "gate", "stalls", "moved", *(("east",) if EAST else ())):
        meshes, solids, lights, flues = build([part])
        print(part, {n: len(a["i"]) for n, a in meshes.items()}, "sum", sum(len(a["i"]) for a in meshes.values()), "solids", len(solids), "lights", len(lights), "flues", len(flues))
