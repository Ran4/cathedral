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


def build(only=None, afar=False):
    """By house: the meshes by material, the solids, the lights and the flues, all from its left corner. With `afar` it is
    what one sees from seventy metres on."""
    out = {}
    for n, (name, make) in enumerate(ranges.ALL.items()):
        if only and name not in only:
            continue
        k = Tanners(5200 + n, BLOCKS[name], afar)
        make(k, BLOCKS[name])
        out[name] = ({m: b.arrays() for m, b in k.batches.items() if b.i and m != "veil"}, k.solids, k.lights, k.flues)
    return out


if __name__ == "__main__":
    for afar in (False, True):
        total = {}
        for name, (meshes, solids, lights, flues) in build(afar=afar).items():
            count = {m: len(a["i"]) for m, a in meshes.items()}
            for m, n in count.items():
                total[m] = total.get(m, 0) + n
            print(name, round(BLOCKS[name].lift, 2), count, "sum", sum(count.values()), "solids", len(solids), "lights", len(lights))
        print("afar" if afar else "near", total, sum(total.values()))
