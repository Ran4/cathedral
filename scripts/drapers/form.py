"""The form of the Draper's Reach, hall by hall.

    uv run --no-project --with numpy python scripts/drapers/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import halls  # noqa: E402
import loft  # noqa: E402
from reach import HALLS  # noqa: E402
from tools import Drapers  # noqa: E402


def build(only=None):
    """By hall: the meshes by material, the solids, the lights and the flues, all from its middle."""
    out = {}
    for n, make in halls.ALL.items():
        if only and n not in only:
            continue
        k = Drapers(4400 + n, HALLS[n])
        make(k, HALLS[n])
        out[n] = ({name: b.arrays() for name, b in k.batches.items() if b.i}, k.solids, k.lights, k.flues)
    return out



class Within(Drapers):
    """What is seen from near by alone, and has no plain form."""

    def cored(self):
        return False


def lofts(only=None):
    """The insides of the tenter loft, by hall."""
    out = {}
    for n in loft.LOFTS:
        if only and n not in only:
            continue
        k = Within(5200 + n, HALLS[n])
        loft.furnish(k, HALLS[n])
        out[n] = ({name: b.arrays() for name, b in k.batches.items() if b.i and name != "veil"}, k.solids, k.lights)
    return out


if __name__ == "__main__":
    total = 0
    for n, (meshes, solids, lights, flues) in build().items():
        count = {name: len(a["i"]) for name, a in meshes.items()}
        total += sum(count.values())
        print(n, count, "sum", sum(count.values()), "solids", len(solids), "lights", len(lights), "flues", len(flues))
    print("all", total)
    for n, (meshes, *_) in lofts().items():
        print("loft", n, {name: len(a["i"]) for name, a in meshes.items()}, "sum", sum(len(a["i"]) for a in meshes.values()))
