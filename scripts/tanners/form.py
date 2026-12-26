"""The form of Tanners' Slip, house by house.

    uv run --no-project --with numpy python scripts/tanners/form.py

prints how much there is of each material. The packer and the drawer of the Draper's Reach work on it with `--site tanners`.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True

import ranges  # noqa: E402
from blocks import BLOCKS  # noqa: E402
from tanning import Tanners  # noqa: E402


def build(only=None):
    """By house: the meshes by material, the solids, the lights and the flues, all from its left corner."""
    out = {}
    for n, (name, make) in enumerate(ranges.ALL.items()):
        if only and name not in only:
            continue
        k = Tanners(5200 + n, BLOCKS[name])
        make(k, BLOCKS[name])
        out[name] = ({m: b.arrays() for m, b in k.batches.items() if b.i}, k.solids, k.lights, k.flues)
    return out


if __name__ == "__main__":
    total, afar = 0, 0
    for name, (meshes, solids, lights, flues) in build().items():
        count = {m: len(a["i"]) for m, a in meshes.items()}
        total += sum(count.values())
        afar += sum(count.get(m, 0) for m in ("core", "curb", "plaster", "rubble", "tile", "flags", "pane", "lit", "veil"))
        print(name, round(BLOCKS[name].lift, 2), count, "sum", sum(count.values()), "solids", len(solids), "lights", len(lights))
    print("all", total, "afar", afar)
