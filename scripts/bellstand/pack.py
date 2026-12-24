"""Shade the corners of the Bellstand and pack it for the game.

    blender --background --threads 2 --python scripts/bellstand/pack.py [-- --draft] [-- --to FILE]

Writes assets/places/bellstand.bin in the form of scripts/coswald/pack.py, whose tools it uses.
"""
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import build  # noqa: E402

there = importlib.util.spec_from_file_location("baking", HERE.parent / "coswald/pack.py")
baking = importlib.util.module_from_spec(there)
sys.path.insert(1, str(HERE.parent / "coswald"))
there.loader.exec_module(baking)

if __name__ == "__main__":
    baking.OUT = Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else HERE.parents[1] / "assets/places/bellstand.bin"
    meshes, solids = build.build()
    baking.shade(meshes, 10 if "--draft" in sys.argv else 64)
    baking.write(meshes, solids)
