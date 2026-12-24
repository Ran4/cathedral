"""All that stands on the Bellstand, put together: `uv run --no-project --with numpy python scripts/bellstand/build.py` counts it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
import square  # noqa: E402
import tower  # noqa: E402
import watch  # noqa: E402
from mason import Mason  # noqa: E402


# The pack counts from here in the plan, near the tower: the game fades small things by the place of their mesh.
PLACE = (34.0, -183.0)


def build():
    """The meshes and the solids by the plan of the city."""
    k = Mason()
    tower.build(k)
    watch.build(k)
    square.build(k)
    return {name: b.arrays() for name, b in k.batches.items() if b.i}, k.solids


if __name__ == "__main__":
    meshes, solids = build()
    for name, a in meshes.items():
        low, high = a["p"].min(0), a["p"].max(0)
        print(f"{name:8} {len(a['i']):7} triangles {len(a['p']):7} corners ", *(f"{lo:.2f}..{hi:.2f}" for lo, hi in zip(low, high)))
    print(sum(len(a["i"]) for a in meshes.values()), "triangles,", len(solids), "solids")
