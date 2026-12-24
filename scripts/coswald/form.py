"""The form of Coswald's Yard, put together from the workshop and what stands before it.

    uv run --no-project --with numpy python scripts/coswald/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import workshop  # noqa: E402
import yard  # noqa: E402
from kit import Frame, Kit  # noqa: E402


def build():
    """The meshes by material, and the solids as (corners in the plan, foot, top)."""
    k = Kit(1207)
    workshop.build(k, Frame(0, 0, yard.TURN, 0.012))
    yard.build(k)
    meshes = {name: b.arrays() for name, b in k.batches.items() if b.i}
    meshes["mud"] = yard.mud()
    meshes["earth"] = yard.earth()
    return meshes, k.solids


if __name__ == "__main__":
    meshes, solids = build()
    for name, a in meshes.items():
        print(f"{name:6} {len(a['i']):7} triangles {len(a['p']):7} corners  up to {a['p'][:, 1].max():.1f} m")
    print("all", sum(len(a["i"]) for a in meshes.values()), "and", len(solids), "solids")
