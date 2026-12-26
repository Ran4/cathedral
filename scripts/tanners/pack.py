"""Shade the corners of Tanners' Slip and pack it, as it is near by and as it is from afar.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/tanners/pack.py -- OUT.npz --site tanners [--draft] [--only S1,E2]

The work is that of the Draper's Reach. The meshes from afar have names that begin with `~`. With `--only` the other houses
stay in the file as they were.
"""
import importlib.util
import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402
import scene  # noqa: E402

spec = importlib.util.spec_from_file_location("drapers_pack", HERE.parent / "drapers/pack.py")
kit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kit)
# The posts of a wall have corners only at their ends, where they meet the beams, and are not as dark as that between.
kit.AWAY["oak"] = 0.16

ARGS = sys.argv[sys.argv.index("--") + 1:]


def eyes(afar):
    """Where people stand in the lane and the yard, and some way up, where one flies. From afar they are all round."""
    if afar:
        return [(*(scene.MIDDLE[0] + r * cos(a), high, scene.MIDDLE[1] + r * sin(a)),) for a in np.arange(0, 2 * pi, 0.3) for r, high in ((72, 2.0), (80, 14.0), (95, 30.0))]
    flat = [scene.first(s, d) for s in np.arange(6, 60, 2.5) for d in (-2.0, 0.0, 2.0)]
    flat += [scene.second(t, d) for t in np.arange(0, 36, 2.5) for d in (-2.5, 0.0, 2.2)]
    flat += [(-320.0, -219.0), (-313.0, -222.0), (-318.0, -240.0), (-318.0, -205.0), (-290.5, -229.0), (-267.5, -188.0)]
    return [(p[0], high, p[1]) for p in flat for high in (1.6,)] + [(p[0], 15.0, p[1]) for p in flat[::3]]


def looked_at(place, meshes, afar):
    """The faces that somebody sees, by material: from an eye before a face nothing stands before some spot of it. The packer's
    own rule goes by how much light comes to a face, and leaves out one of which only the rim shows."""
    names = [name for name in meshes if len(meshes[name]["i"])]
    p, i, both, first = [], [], [], 0
    for name in names:
        a = meshes[name]
        p.append(a["p"].astype(float)), i.append(a["i"].astype(int) + first)
        both += [name == "wool"] * len(a["i"])
        first += len(a["p"])
    p, i, both = np.concatenate(p), np.concatenate(i), np.array(both)
    tree = BVHTree.FromPolygons(p.tolist(), i.tolist())
    t = p[i]
    out = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)
    # The middle, and by the corners and the edges.
    share = np.array([(1, 1, 1), (8, 1, 1), (1, 8, 1), (1, 1, 8), (6, 6, 1), (1, 6, 6), (6, 1, 6), (20, 1, 1), (1, 20, 1), (1, 1, 20)], float)
    share /= share.sum(1, keepdims=True)
    spots = np.einsum("sk,fkd->fsd", share, t)
    all_ = np.array(eyes(afar)) - (place[0], 0, place[1])
    near = np.hypot(all_[:, 0], all_[:, 2]) < (300 if afar else 45)
    all_ = all_[near]
    seen = np.zeros(len(i), bool)
    for f in range(len(i)):
        before = (all_ - t[f, 0]) @ out[f]
        ways = np.flatnonzero(np.abs(before) > 0.02 if both[f] else before > 0.02)
        for e in ways[np.argsort(-np.abs(before[ways]) / np.linalg.norm(all_[ways] - t[f, 0], axis=1))]:
            for s in spots[f]:
                way = all_[e] - s
                far = np.linalg.norm(way)
                way /= far
                if tree.ray_cast(Vector(s + way * 0.004), Vector(way), far)[0] is None:
                    seen[f] = True
                    break
            if seen[f]:
                break
    at, by = 0, {}
    for name in names:
        n = len(meshes[name]["i"])
        by[name], at = seen[at:at + n], at + n
    return by


def finish(tools, meshes, rays, place, afar):
    """Leave out what nobody sees, shade the rest, and give each corner one place."""
    for a in meshes.values():
        a["c"] = np.concatenate([a["c"], a.pop("h")[:, None]], 1)
    whole = {name: {key: v.copy() for key, v in a.items()} for name, a in meshes.items()}
    wanted = looked_at(place, whole, afar)
    # The packer knows of its own cloth that it is seen from both sides.
    meshes = {("cloth" if name == "wool" else name): a for name, a in meshes.items()}
    tools.leave_out_unseen(meshes)
    meshes = {("wool" if name == "cloth" else name): a for name, a in meshes.items()}
    count = 0
    for name in ("core", "plaster", "rubble", "tile"):
        # What shuts a house stays, whether anybody is found to see it or not. Of a corner of plaster beside a brace, or of
        # what is dark behind the chinks of a wall, one sees a finger's breadth, and without it the sky.
        if name in wanted:
            wanted[name][:] = True
    for name, eyed in wanted.items():
        a, b = meshes[name], whole[name]
        corner = lambda m: m["p"][m["i"]].reshape(-1, 9).round(5)  # noqa: E731
        kept = {row.tobytes() for row in corner(a)}
        back = eyed & np.array([row.tobytes() not in kept for row in corner(b)])
        if back.any():
            used, i = np.unique(b["i"][back], return_inverse=True)
            a["i"] = np.concatenate([a["i"], i.reshape(-1, 3).astype(np.uint32) + len(a["p"])])
            for part in set(a) - {"i"}:
                a[part] = np.concatenate([a[part], b[part][used]])
            count += int(back.sum())
    print("back", count, flush=True)
    meshes = {name: a for name, a in meshes.items() if len(a["i"])}
    kit.shade(tools, meshes, {}, rays)
    for a in meshes.values():
        a["c"], a["h"] = a["c"][:, :4], a["c"][:, 4]
    kit.into_one(meshes)
    for a in meshes.values():
        kit.weld(a)
    return meshes


if __name__ == "__main__":
    only = ARGS[ARGS.index("--only") + 1].split(",") if "--only" in ARGS else None
    out = Path(ARGS[0])
    tools = kit.borrowed()
    made = dict(np.load(out, allow_pickle=False)) if only and out.exists() else {}
    near, afar = form.build(only), form.build(only, afar=True)
    total = [0, 0]
    for n, (meshes, solids, lights, _) in near.items():
        made = {key: v for key, v in made.items() if not key.startswith(f"{n}/")}
        for k, (mark, all_) in enumerate((("", meshes), ("~", afar[n][0]))):
            done = finish(tools, all_, 12 if "--draft" in ARGS else 64, form.BLOCKS[n].place, bool(mark))
            total[k] += sum(len(a["i"]) for a in done.values())
            print("shaded", n, mark, {name: len(a["i"]) for name, a in done.items()}, flush=True)
            for name, a in done.items():
                for key, v in a.items():
                    made[f"{n}/{mark}{name}/{key}"] = v
        made[f"{n}/lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/solids"] = np.array([(*np.pad(np.array(ring).ravel(), (0, 16 - 2 * len(ring)), constant_values=np.nan), low, high, up) for ring, low, high, up in solids], np.float32)
    np.savez(out, **made)
    print("packed", out, "near", total[0], "afar", total[1])
