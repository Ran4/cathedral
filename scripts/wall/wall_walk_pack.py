"""Shade the corners of the way along the top of the wall and pack it for the game.

    blender --background --threads 2 --python scripts/wall/wall_walk_pack.py [-- --rays 40]

Writes assets/places/wall_walk.bin, which src/city/wall_walk.rs reads. Each part is written as a cloth hall is (`scripts/drapers/write.py`),
with its solids, and after it the doors of a room: where its sill is on the map and the side of the wall that it opens on. Run it again
whenever the wall itself is packed (`wall_pack.py`), for the battlements stop a body where that one draws them.
"""
import importlib.util
import sys
import time
from pathlib import Path
from struct import pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE), str(HERE.parent / "gates")]
import wall_build as build  # noqa: E402
import wall_pack  # noqa: E402
import wall_parts  # noqa: E402
import wall_plan as plan  # noqa: E402
import wall_traits  # noqa: E402
import wall_walk as walk  # noqa: E402
from wall_parts import parts  # noqa: E402
from wall_way import FRONT  # noqa: E402

OUT = plan.ROOT / "assets/places/wall_walk.bin"
MAGIC = b"WALKS001"


def weld(a):
    """One corner where several faces have the same."""
    row = np.concatenate([np.round(a["p"] * 2000), np.round(a["n"] * 100), np.round(a["uv"] * 4000), np.round(a["c"] * 500), np.round(a["h"] * 1000)[:, None]], 1).astype(np.int64)
    _, at, back = np.unique(row, axis=0, return_index=True, return_inverse=True)
    order = np.argsort(at)
    place = np.empty(len(at), int)
    place[order] = np.arange(len(at))
    out = {key: a[key][at[order]] for key in ("p", "n", "uv", "c", "h")}
    i = place[back.reshape(-1)][a["i"].astype(int)]
    out["i"] = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 0] != i[:, 2])].astype(np.uint32)
    return out


def bare(k):
    """What gives shade of something else."""
    return [(a["p"], a["i"]) for m, a in build.made(k).items() if m not in ("iron", "rope")]


def about():
    """What stands by each part: the battlements and the roof over the walk, the towers, and the way itself."""
    out = []
    for piece in walk.pieces():
        k = parts.Works(6)
        city, country = wall_parts.faces(piece)
        if piece.edge == 2:
            wall_traits.roofed(k, piece, city)
        else:
            wall_parts.crown(k, piece, country)
        out += [*bare(k), wall_pack.walk(piece)]
    for tower in walk.towers():
        out += [*bare(build.tower(tower)), wall_pack.eaves(tower)]
    return out


def box(p):
    return p[:, [0, 2]].min(0), p[:, [0, 2]].max(0)


if __name__ == "__main__":
    sys.path.append(str(HERE.parent / "drapers"))
    of = wall_pack.of
    batch, shade, gates = of("drapers_write", "drapers/write.py").batch, of("tally_pack", "tally/pack.py").shade, of("gates_packer", "gates/packer.py")
    rays = int(sys.argv[sys.argv.index("--rays") + 1]) if "--rays" in sys.argv else 40
    start, all_ = time.time(), walk.build()
    stands = [(*box(p), p, i) for p, i in about()]
    own = [[(*box(p), p, i) for p, i in bare(part.near)] if part.name != "gate 1" else [] for part in all_]
    records, count, corners = [], [0, 0], 0
    for n, part in enumerate(all_):
        near, far = build.made(part.near), build.made(part.far)
        for k, meshes in ((part.near, near), (part.far, far)):
            for m, a in meshes.items():
                a["h"] = part.rises(k, m)
        places = np.concatenate([a["p"] for a in near.values()])
        low, high = box(places)
        by = [*stands, *(e for m, rows in enumerate(own) if m != n for e in rows)] if part.name != "gate 1" else []
        beside = [(p, i) for lo, hi, p, i in by if np.all(lo - wall_pack.BESIDE < high) and np.all(hi + wall_pack.BESIDE > low)]
        gates.lit(near, far, rays, shade, beside)
        rows = []
        for mark, meshes in (("", near), ("~", far)):
            assert not set(meshes) - set(gates.ORDER), set(meshes)
            for m in (m for m in gates.ORDER if m in meshes):
                a = meshes[m]
                a["p"] = a["p"] - np.array((part.middle[0], 0, part.middle[1]), a["p"].dtype)
                if m == "wall":
                    a["c"][:, :3] *= parts.LIMESTONE.astype(np.float32)
                build.packed(a)
                a = weld(a)
                rows.append(batch(mark + m, a))
                count[mark == "~"] += len(a["i"])
                corners += len(a["p"])
        solids = [pack("<I3f", len(ring), lo, hi, follows) + np.array([p - part.middle for p in ring], "<f4").tobytes() for ring, lo, hi, follows in part.solids]
        doors = [pack("<3f", *end.at(FRONT, 0), end.edge) for end in part.doors]
        records.append(part.name.encode().ljust(24, b"\0") + pack("<2f4I", *part.middle, len(rows), len(solids), 0, 0) + b"".join(rows) + b"".join(solids) + pack("<I", len(doors)) + b"".join(doors))
    OUT.write_bytes(MAGIC + pack("<I", len(records)) + b"".join(records))
    print("packed", OUT.name, OUT.stat().st_size, "bytes", len(records), "parts,", count[0], "triangles near,", count[1], "afar,", corners, "corners,", sum(len(p.solids) for p in all_), "solids,", round(time.time() - start), "s")
