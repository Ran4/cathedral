"""The form of the Tally Bridge and the square before it.

    uv run --no-project --with numpy python scripts/tally/form.py

prints how much there is of each material. pack.py shades it and writes it for the game.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import bridge  # noqa: E402
import square  # noqa: E402
from kit import Kit  # noqa: E402


DIM = 0.1
PIVOT = (square.PIVOT[0] - square.PLACE[0], square.PIVOT[1], square.PIVOT[2] - square.PLACE[1])


def build():
    """The meshes by material, and the solids as (corners in the plan, foot, top)."""
    k, hung = Kit(1247), Kit(1277)
    bridge.build(k, hung)
    square.build(k)
    # What goes up and down with the warehouse has names of its own.
    return arrays(k) | {"h_" + name: a for name, a in arrays(hung).items()}, k.solids


def swinging():
    """What moves of the balance, round its pivot."""
    k = Kit(1251)
    square.balance(k)
    return arrays(k)


def arrays(k):
    meshes = {name.rstrip("_"): b.arrays() for name, b in k.batches.items() if b.i}
    for name in {"plain", "hide", "clay"} & set(meshes):
        # A corner has its colour in 255 steps up to 4. Dark hides need finer ones, so their material
        # is dark and the corners are light.
        meshes[name]["c"][:, :3] /= DIM
    return meshes


if __name__ == "__main__":
    meshes, solids = build()
    for name, a in meshes.items():
        print(f"{name:8} {len(a['i']):7} triangles {len(a['p']):7} corners  y {a['p'][:, 1].min():.1f} to {a['p'][:, 1].max():.1f}")
    print("all", sum(len(a["i"]) for a in meshes.values()), "and", len(solids), "solids")
    print("the arm of the balance", sum(len(a["i"]) for a in swinging().values()))
