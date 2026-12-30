"""Shades the form of the two open plots inside the western wall and writes it for the game.

    blender --background --threads 2 --python-exit-code 7 --python scripts/west/write.py [-- --draft]

makes assets/places/west_level.bin and west_terraces.bin, with the meshes and the solids as `src/city/pack.rs` reads them,
and west.tsv, a list of what has no mesh: a word, for which cities it is, and numbers. All of it counts from `place.PLACE`
and from the ground there.
"""
import sys
from pathlib import Path
from struct import pack as packed

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE)]
sys.dont_write_bytecode = True

import plots  # noqa: E402
import pack  # noqa: E402

DRAFT = "--draft" in sys.argv


def main():
    rows, shaded = [], None
    for number, city in enumerate(("level", "terraces")):
        meshes, solids, told = plots.parts(city)
        if shaded is None:
            pack.shade(meshes, 12 if DRAFT else 72)
            shaded = meshes
        # The same form stands on both grounds, corner for corner, and the shade is measured on the level one.
        for name, a in meshes.items():
            assert len(a["p"]) == len(shaded[name]["p"]), name
            a["c"] = shaded[name]["c"]
        out = [b"WEST0001", packed("<2I", len(meshes), len(solids)), *pack.batches(meshes)]
        for ring, low, high in solids:
            out += [packed("<I2f", len(ring), low, high), np.array(ring, "<f4").tobytes()]
        file = ROOT / f"assets/places/west_{city}.bin"
        file.write_bytes(b"".join(out))
        rows += [(word, 1 << number, *numbers) for word, *numbers in told]
        print("packed", file.name, file.stat().st_size, "bytes,", sum(len(a["i"]) for a in meshes.values()), "triangles,", len(solids), "solids")
    (ROOT / "assets/places/west.tsv").write_text("".join("\t".join((word, str(cities), *(f"{float(e):.4f}" for e in numbers))) + "\n" for word, cities, *numbers in rows))


if __name__ == "__main__":
    main()
