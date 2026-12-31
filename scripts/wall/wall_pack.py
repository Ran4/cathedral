"""Shade the corners of the wall and pack it for the game.

    blender --background --threads 2 --python scripts/wall/wall_pack.py [-- --rays 40]

Writes assets/places/wall.bin, which src/city/wall_stone.rs reads. Every piece and every tower is a part of its own, written as
those of the gates are. Its heights are over the line that the wall follows, and its places are from its middle. The leaf of the Reed
Postern is the last part, as it hangs when it is shut, from where it turns.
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
import wall_plan as plan  # noqa: E402
import wall_postern  # noqa: E402
from wall_parts import parts  # noqa: E402

OUT = plan.ROOT / "assets/places/wall.bin"
MAGIC = b"WALLS001"
# What stands so near gives shade.
BESIDE = 14.0


def of(name, file):
    spec = importlib.util.spec_from_file_location(name, HERE.parent / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def walk(piece):
    """The walk that the game lays on the wall. It stands out over both sides."""
    a, d, _, n = plan.side(piece.edge)
    p = [np.array((*(a + d * u + n * v), y))[[0, 2, 1]] for u in (piece.u0, piece.u1) for v in (-2.35, 2.35) for y in (14.0, 14.24)]
    quads = [(0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5)]
    return np.array(p), np.array([t for q in quads for t in ((q[0], q[1], q[2]), (q[0], q[2], q[3]))])


def eaves(tower):
    """The roof that the game sets on a tower."""
    x, z = tower.middle
    r, y = 6.65 * 2**0.5, tower.high - 0.05
    return np.array([(x, y, z - r), (x + r, y, z), (x, y, z + r), (x - r, y, z), (x, tower.high + 5.15, z)]), np.array([(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (0, 1, 2), (0, 2, 3)])


def leaf(tower, masonry, lit, rays, shade):
    """The leaf, and its simple form. Each corner has the light where it gets the most, for by day it lies along the wall."""
    own, near, far = wall_postern.Leaf(tower), build.made(wall_postern.leaf(tower)), build.made(wall_postern.far_leaf(tower))
    beside, done = [(a["p"], a["i"]) for m, a in masonry.items() if m != "iron"], []
    for turn in (lambda p: p, own.opened):
        put = [{m: a | {"p": (turn(a["p"]) + own.hinge()).astype(a["p"].dtype), "n": turn(a["n"]).astype(a["n"].dtype), "c": a["c"].copy()} for m, a in form.items()} for form in (near, far)]
        before = [{m: a["c"][:, :3].copy() for m, a in form.items()} for form in put]
        lit(*put, rays, shade, beside)
        for form, colours in zip(put, before):
            wall_postern.used_to_the_dark(tower, form, colours)
        done.append(put)
    for form, shut, opened in zip((near, far), *done):
        for m, a in form.items():
            a["c"] = np.maximum(shut[m]["c"], opened[m]["c"])
    return own, near, far


if __name__ == "__main__":
    sys.path.append(str(HERE.parent / "drapers"))
    batch, shade, gates = of("drapers_write", "drapers/write.py").batch, of("tally_pack", "tally/pack.py").shade, of("gates_packer", "gates/packer.py")
    rays = int(sys.argv[sys.argv.index("--rays") + 1]) if "--rays" in sys.argv else 40
    start = time.time()
    all_ = [(p, build.made(build.near(p)), build.made(build.far(p)), [walk(p)]) for p in plan.pieces()]
    all_ += [(t, build.made(build.tower(t)), build.made(build.far_tower(t)), [eaves(t)]) for t in build.TOWERS]
    t = build.Postern()
    all_.append((t, build.made(build.postern(t)), build.made(build.far_postern(t)), []))
    print("built", round(time.time() - start), "s", flush=True)
    boxes = []
    for _, near, _, over in all_:
        places = np.concatenate([a["p"] for a in near.values()] + [p for p, _ in over])[:, [0, 2]]
        boxes.append((places.min(0), places.max(0)))
    # As it was before any of it was shaded.
    bare = [[(a["p"].copy(), a["i"].copy()) for m, a in near.items() if m != "iron"] for _, near, _, _ in all_]
    all_.append((*leaf(t, all_[-1][1], gates.lit, rays, shade), None))
    records, count, corners = [], [0, 0], 0
    for n, (what, near, far, over) in enumerate(all_):
        # The leaf has its light already.
        if over is not None:
            beside = [m for m, (low, high) in enumerate(boxes) if m != n and np.all(low - BESIDE < boxes[n][1]) and np.all(high + BESIDE > boxes[n][0])]
            before = [{m: a["c"][:, :3].copy() for m, a in form.items()} for form in (near, far)]
            gates.lit(near, far, rays, shade, [*over, *(q for m in beside for q in (*bare[m], *all_[m][3]))])
            if what is t:
                for form, colours in zip((near, far), before):
                    wall_postern.used_to_the_dark(t, form, colours)
        rows = []
        for mark, meshes in (("", near), ("~", far)):
            assert not set(meshes) - set(gates.ORDER), set(meshes)
            for m in (m for m in gates.ORDER if m in meshes):
                a = meshes[m]
                a["p"] = a["p"] - np.array((what.middle[0], 0, what.middle[1]), a["p"].dtype)
                if m == "wall":
                    a["c"][:, :3] *= parts.LIMESTONE.astype(np.float32)
                build.packed(a)
                a = gates.weld(a)
                a["h"] = np.zeros(len(a["p"]))
                rows.append(batch(mark + m, a))
                count[mark == "~"] += len(a["i"])
                corners += len(a["p"])
        records.append(what.name.encode().ljust(24, b"\0") + pack("<2f4I", *what.middle, len(rows), 0, 0, 0) + b"".join(rows))
    OUT.write_bytes(MAGIC + pack("<I", len(records)) + b"".join(records))
    print("packed", OUT.name, OUT.stat().st_size, "bytes", len(records), "parts,", count[0], "triangles near,", count[1], "afar,", corners, "corners,", round(time.time() - start), "s")
