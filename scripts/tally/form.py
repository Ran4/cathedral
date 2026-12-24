"""The form of the Tally Bridge and the square before it.

    uv run --no-project --with numpy python scripts/tally/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import bridge  # noqa: E402
from kit import Kit  # noqa: E402


def build():
    """The meshes by material, and the solids as (corners in the plan, foot, top)."""
    k = Kit(1247)
    bridge.build(k)
    return {name: b.arrays() for name, b in k.batches.items() if b.i}, k.solids


if __name__ == "__main__":
    meshes, solids = build()
    for name, a in meshes.items():
        print(f"{name:8} {len(a['i']):7} triangles {len(a['p']):7} corners  y {a['p'][:, 1].min():.1f} to {a['p'][:, 1].max():.1f}")
    print("all", sum(len(a["i"]) for a in meshes.values()), "and", len(solids), "solids")
