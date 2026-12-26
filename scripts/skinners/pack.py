"""Shade the corners of Skinners' Court and pack it for the game.

    blender --background --threads 2 --python scripts/skinners/pack.py [-- --draft] [-- --to FILE]

Writes assets/places/skinners.bin in the form of scripts/coswald/pack.py, whose tools it uses, and skinners.tsv beside it:
a row for each part, with the place that it goes up with (X and Z of the plan, or a house), the first and the last of its
corners in each batch, and those of its solids. The rows of the lamps have X, Y over the floor of the malt-house, Z,
lumens and reach.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import build  # noqa: E402

there = importlib.util.spec_from_file_location("baking", HERE.parent / "coswald/pack.py")
baking = importlib.util.module_from_spec(there)
sys.path.insert(1, str(HERE.parent / "coswald"))
there.loader.exec_module(baking)

if __name__ == "__main__":
    baking.MAGIC = b"SKINNER1"
    baking.OUT = Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else HERE.parents[1] / "assets/places/skinners.bin"
    meshes, solids, parts, lamps = build.build()
    baking.shade(meshes, 10 if "--draft" in sys.argv else 64, build.OVER)
    for a in meshes.values():
        a["p"] -= np.array((build.PLACE[0], 0, build.PLACE[1]), np.float32)
    baking.write(meshes, [([p - np.array(build.PLACE) for p in ring], low, high) for ring, low, high in solids])
    rows = ["place\tsolids\t" + "\t".join(meshes)]
    for where, corners, (n, m) in parts:
        name = where if isinstance(where, str) else f"{where[0]:.3f},{where[1]:.3f}"
        rows.append("\t".join([name, f"{n},{m}", *("{},{}".format(*corners[b]) if b in corners else "" for b in meshes)]))
    rows += ["lamp\t" + "\t".join(f"{v:.3f}" for v in (*at, lumens, reach)) for at, lumens, reach in lamps]
    baking.OUT.with_suffix(".tsv").write_text("\n".join(rows) + "\n")
