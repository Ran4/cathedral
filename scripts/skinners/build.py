"""All of Skinners' Court, put together: `uv run --no-project --with numpy python scripts/skinners/build.py` counts it."""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "bellstand")]
sys.dont_write_bytecode = True
import court  # noqa: E402

# The pack counts from here in the plan.
PLACE = (122.0, 118.0)
# The corners of the boards under the malt-house, by their batch. The game has a ceiling there too, which has never been in
# the shade of what stands below, so these are not either.
OVER = {}


def build():
    """The meshes and the solids by the plan of the city, what goes up with which place, and the flames."""
    k = court.Court()
    court.build(k)
    meshes = {name: b.arrays() for name, b in k.batches.items() if b.i}
    ends = [first for _, first, _ in k.parts[1:]] + [{name: len(b.p) for name, b in k.batches.items()}]
    solids = [n for _, _, n in k.parts[1:]] + [len(k.solids)]
    parts = [(where, {name: (first[name], last[name]) for name in meshes if last[name] > first[name]}, (n, m)) for (where, first, n), last, m in zip(k.parts, ends, solids)]
    OVER.update(parts[k.over][1])
    return meshes, k.solids, parts, k.lamps


if __name__ == "__main__":
    meshes, solids, parts, lamps = build()
    for name, a in meshes.items():
        low, high = a["p"].min(0), a["p"].max(0)
        print(f"{name:8} {len(a['i']):7} triangles {len(a['p']):7} corners ", *(f"{lo:.2f}..{hi:.2f}" for lo, hi in zip(low, high)))
    print(sum(len(a["i"]) for a in meshes.values()), "triangles,", len(solids), "solids,", len(parts), "parts,", len(lamps), "lamps")
    print({"always": sum(len(a["i"]) for n, a in meshes.items() if n in court.Court.ALWAYS), "in the shadows": sum(len(a["i"]) for n, a in meshes.items() if n in court.Court.ALWAYS[:4])})
