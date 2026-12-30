"""The form of the two open plots inside the western wall, for one of the cities.

    uv run --no-project --offline --with numpy --with scipy python scripts/west/plots.py [terraces|level]

prints how much there is of each material.
"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
sys.dont_write_bytecode = True

import place  # noqa: E402  (it finds the other modules)
import poles  # noqa: E402
import ruin  # noqa: E402
import span  # noqa: E402
from form_ import arrays  # noqa: E402
from kit import Batch, Kit  # noqa: E402


def parts(city):
    """The meshes by material, the solids, and what the game makes itself. The same dice for both cities."""
    land = place.Land(city)
    k, w = Kit(5401), Kit(5403)
    # Leaves have the plain dark material, like all that is painted in the corners, but they throw a shadow.
    for kit in (k, w):
        kit.batches["leaf"] = Batch(1.0)
    r = np.random.default_rng(5402)
    a = place.ruin(land)
    ruin.build(k, w, a, r)
    ruin.leases(k, w, a, r)
    # From the boy's trap to his door.
    ruin.trap(w, a, 9.7, 9.75, a.own(175.5, 297.75), r)
    span.build(k, w, place.yard(land), r)
    span.trunks(k, place.logs(land), r)
    poles.build(k, w, place.poles(land), r)
    # What is gone from sight a hundred metres off has a name of its own (`src/city/west_field.rs`).
    meshes = arrays(k) | {"g_" + name: a for name, a in arrays(w).items()}
    return meshes, k.solids + w.solids, k.told + w.told


if __name__ == "__main__":
    meshes, solids, told = parts(sys.argv[1] if len(sys.argv) > 1 else "terraces")
    for name, a in meshes.items():
        print(f"  {name:8} {len(a['i']):7} triangles {len(a['p']):7} corners  y {a['p'][:, 1].min():.1f} to {a['p'][:, 1].max():.1f}")
    print("all", sum(len(a["i"]) for a in meshes.values()), "and", len(solids), "solids,", told)
