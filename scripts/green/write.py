"""Shades the form of Maren's Green and writes it for the game (`src/city/green.rs`).

    blender --background --threads 2 --python-exit-code 7 --python scripts/green/write.py [-- --draft]

makes assets/places/green.bin, with the meshes and the solids as `src/city/pack.rs` reads them, and
assets/places/green.tsv, a list of what has no mesh: a word, and numbers. The places in both are on the map but
for those in the meshes and the solids, which count from (-214, -255). Heights are over the square.
"""
import json
import sys
from pathlib import Path
from struct import pack as packed

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(HERE.parent / "tally")]
sys.dont_write_bytecode = True

import form  # noqa: E402
import houses  # noqa: E402
import pack  # noqa: E402

OUT = ROOT / "assets/places/green.bin"
WAREHOUSE, EDGE = "named_moorings_3", 1
#: Deeper than any ground, and under the ceiling of the room.
FOOT = -9.0
DRAFT = "--draft" in sys.argv


def clip(ring, at, way):
    """What is left of a convex outline on the side of `at` that `way` looks to."""
    out = []
    for p, q in zip(ring, ring[1:] + ring[:1]):
        a, b = (p - at) @ way, (q - at) @ way
        if a >= 0:
            out.append(p)
        if a * b < 0:
            out.append(p + (q - p) * (a / (a - b)))
    return out


def shell(told):
    """The warehouse with the room in it, from the floor of the square up to the ceiling: outlines on the map,
    each with its foot and its top. Over that the house is as solid as it was. The ground is the floor of the room."""
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    ring = [np.array(p, float) for b in plan["buildings"] if b["id"] == WAREHOUSE for p in b["polygon"]]
    a, b = ring[EDGE], ring[EDGE + 1]
    along = (b - a) / np.linalg.norm(b - a)
    into = np.array([along[1], -along[0]]) * np.sign(np.array([along[1], -along[0]]) @ (ring[0] - a))
    (x0, x1, wall, deep, top), = (t[1:] for t in told if t[0] == "room")
    (u0, u1, _, high), = (t[1:] for t in told if t[0] == "hole")
    x0, x1 = x0 + houses.GATE_AT, x1 + houses.GATE_AT

    def part(u, d, y):
        left = ring
        for value, axis in ((u, along), (d, into)):
            for end, sign in zip(value, (1, -1)):
                if end is not None:
                    left = clip(left, a + axis * end, axis * sign)
        return left, *y

    solid, open_ = (FOOT, top), (None, None)
    return [
        part((None, x0), open_, solid), part((x1, None), open_, solid), part((x0, x1), (deep, None), solid),
        part((x0, u0), (None, wall), solid), part((u1, x1), (None, wall), solid), part((u0, u1), (None, wall), (high, top)),
    ], top


def main():
    first, more, solids, told = form.parts()
    rays = 12 if DRAFT else 72
    bare = ("glow", "flame", "rope")
    others = lambda meshes: [(a["p"].copy(), a["i"]) for name, a in meshes.items() if name not in bare]
    a, b = others(first), others(more)
    pack.shade(first, rays, b)
    pack.shade(more, rays, a)
    meshes = first | {"g_" + name: m for name, m in more.items()}
    out = [b"GREEN001", packed("<2I", len(meshes), len(solids)), *pack.batches(meshes)]
    for ring, low, high in solids:
        out += [packed("<I2f", len(ring), low, high), np.array(ring, "<f4").tobytes()]
    OUT.write_bytes(b"".join(out))
    x, z = houses.PLACE
    rows = [(t[0], t[1] + x, t[2], t[3] + z, *t[4:]) for t in told if t[0] in ("fire", "light", "lamp", "evening", "smoke", "chimney")]
    rows += [t for t in told if t[0] == "hole"]
    walls, top = shell(told)
    rows += [("shell", low, high, *np.concatenate(ring)) for ring, low, high in walls] + [("ceiling", top)]
    OUT.with_suffix(".tsv").write_text("".join("\t".join((word, *(f"{e:.4f}" for e in numbers))) + "\n" for word, *numbers in rows))
    count = lambda kit: sum(len(m["i"]) for m in kit.values())
    print("packed", OUT.name, OUT.stat().st_size, "bytes,", count(first), "triangles of houses and", count(more), "of wares,", len(solids), "solids")


if __name__ == "__main__":
    main()
