"""Shade the corners of the Wickmarket and pack it for the game.

    blender --background --threads 2 --python scripts/wickmarket/pack.py [-- --draft] [--out FILE] [--half fine|simple|join]

Writes assets/places/wickmarket.bin, and wickmarket.tsv beside it with the lights, the flues and the groups of
wares, which src/city/wickmarket.rs and look.py read. First come the houses and all that stands still by the nearest
of them, a mesh for each material, and then for each group its wares as they are and in their simple form. `--draft` casts few
rays, for a quick look. `--half` does one form at a time, and then puts them together, for who may not
compute for ten minutes.
"""
import sys
from math import pi
from pathlib import Path
from struct import pack

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402
import wares  # noqa: E402

OUT = HERE.parents[1] / "assets/places/wickmarket.bin"
MAGIC = b"WICKMKT4"
# Shade comes from what is this near, and from the ground only at the foot of things.
REACH, GROUND_REACH = 5.5, 1.2
# The largest colour that a corner can have.
BRIGHT = 4.0
# Lines from a face to find out whether it is seen, and how many of them have to come out.
LINES, SLIT = 224, 3
SHINE = ("glow", "lit", "pane")


def rays(n):
    """Directions over a half sphere, denser towards its top."""
    k = np.arange(n) + 0.5
    r, t = np.sqrt(k / n), pi * (1 + 5**0.5) * k
    return np.stack([r * np.cos(t), np.sqrt(1 - r * r), r * np.sin(t)], 1)


def leave_out_unseen(meshes):
    """Drop the faces that no eye can come to: the backs of timbers in a wall, and what is in the shut houses.
    A face is seen when a line of a hand or more goes from it to the sky, or to the front of a face that is
    seen. Below the paving all is kept, for the street of the city that climbs lies lower at some feet."""
    corners, faces, first = [], [], 0
    both = []
    for name, a in meshes.items():
        corners.append(a["p"].astype(float))
        faces.append(a["i"].astype(int) + first)
        both += [name in ("cloth", "spill")] * len(a["i"])
        first += len(a["p"])
    # The paving, in pieces, for what stands on it within the walls of a house is not seen either.
    p = np.concatenate(corners)
    lo, hi = np.floor(p[:, [0, 2]].min(0)) - 1, np.ceil(p[:, [0, 2]].max(0)) + 1
    xs, zs = np.arange(lo[0], hi[0], 0.5), np.arange(lo[1], hi[1], 0.5)
    count = sum(len(f) for f in faces)
    ground = [[(x, 0, z), (x, 0, z + 0.5), (x + 0.5, 0, z + 0.5), (x + 0.5, 0, z)] for x in xs for z in zs]
    faces.append(np.array([(first + 4 * k + a, first + 4 * k + b, first + 4 * k + c) for k in range(len(ground)) for a, b, c in ((0, 1, 2), (0, 2, 3))]))
    p = np.concatenate([p, np.array(ground, float).reshape(-1, 3)])
    i = np.concatenate(faces)
    both = np.array(both + [False] * (len(i) - count))
    t = p[i]
    out = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)
    tree = BVHTree.FromPolygons(p.tolist(), i.tolist())
    seen = (t[:, :, 1].min(1) < -0.01) & (np.arange(len(i)) < count)
    # Each line goes from a place of its own, for a wall may show only between two timbers.
    r = np.random.default_rng(LINES)
    fan, (u, v) = rays(LINES)[r.permutation(LINES)], r.random((2, LINES))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    spots = np.stack([1 - u - v, u, v], 1)
    # How many of its lines come to the sky, or to a face that is seen. One or two are only a slit.
    open_, links = np.zeros(len(i), int), [[] for _ in i]
    for k in np.flatnonzero(~seen):
        for way in (out[k], -out[k]) if both[k] else (out[k],):
            x = np.cross(way, (0.0, 1.0, 0.0) if abs(way[1]) < 0.9 else (1.0, 0.0, 0.0))
            x /= np.linalg.norm(x)
            z = np.cross(x, way)
            lines = fan[:, :1] * x + fan[:, 1:2] * way + fan[:, 2:] * z
            starts = [Vector(s) for s in spots @ t[k] + way * 0.003]
            for n, d in enumerate(lines):
                _, _, hit, far = tree.ray_cast(starts[n], Vector(d))
                if hit is None:
                    open_[k] += d[1] > 0
                    if open_[k] >= SLIT:
                        break
                elif far > 0.15 and (both[hit] or out[hit] @ d < 0):
                    links[hit].append(k)
    todo = list(np.flatnonzero(seen | (open_ >= SLIT)))
    seen[todo] = True
    while todo:
        for q in links[todo.pop()]:
            open_[q] += 1
            if not seen[q] and open_[q] >= SLIT:
                seen[q] = True
                todo.append(q)
    at = 0
    for name, a in meshes.items():
        keep = a["i"][seen[at:at + len(a["i"])]]
        at += len(a["i"])
        used, back = np.unique(keep, return_inverse=True)
        print("   ", name, len(a["i"]), "->", len(keep))
        for part in set(a) - {"i"}:
            a[part] = a[part][used]
        a["i"] = back.reshape(-1, 3).astype(np.uint32)


def shade(meshes, n):
    """How much of the sky each corner sees. The game lights every place with the whole of it, also
    under a roof and far in a workshop, so the shade there has to be in the colours."""
    corners, faces, first = [], [], 0
    for name, a in meshes.items():
        if name in SHINE or name in ("wax", "spill"):
            continue
        corners.append(a["p"])
        faces.append(a["i"] + first)
        first += len(a["p"])
    tree = BVHTree.FromPolygons(np.concatenate(corners).tolist(), np.concatenate(faces).tolist())
    for name, a in meshes.items():
        if name in SHINE:
            continue
        fan = rays(max(6, n // 3) if name in ("wax", "rope", "wicker", "iron") else n)
        # Corners at one place with one normal get the same light. The small ware takes it by the hand.
        near = 12 if name in ("wax", "rope") else 100
        key = np.round(np.concatenate([a["p"] * near, a["n"] * (3 if near == 12 else 12)], 1)).astype(np.int64)
        _, at, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
        light = np.ones(len(at))
        turn = np.random.default_rng(5).uniform(0, 2 * pi, len(at))
        for k, v in enumerate(at):
            p, up = a["p"][v].astype(float), a["n"][v].astype(float)
            if p[1] < -0.25:
                light[k] = 0.4
                continue
            x = np.cross(up, (0.0, 1.0, 0.0) if abs(up[1]) < 0.9 else (1.0, 0.0, 0.0))
            x /= np.linalg.norm(x)
            z = np.cross(x, up)
            c, s = np.cos(turn[k]), np.sin(turn[k])
            x, z = x * c + z * s, z * c - x * s
            way = fan[:, :1] * x + fan[:, 1:2] * up + fan[:, 2:] * z
            # Beside a timber the plaster is not black: it is seen from a hand away.
            start = Vector(p + up * (0.22 if name in ("plaster", "rubble") else 0.012))
            dark = 0.0
            for d in way:
                far = tree.ray_cast(start, Vector(d), REACH)[3]
                own = 0.0 if far is None else (1 - far / REACH) ** 0.45
                if d[1] < -1e-3:
                    down = (p[1] + 0.01) / -d[1]
                    if down < GROUND_REACH and (far is None or down < far):
                        own = 0.75 * (1 - down / GROUND_REACH) ** 0.7
                dark += own
            light[k] = max(0.0, 1 - dark / len(fan))
        a["c"][:, :3] *= (0.15 + 0.85 * light[back.reshape(-1)] ** 1.3)[:, None].astype(np.float32)


def tangents(a):
    """Which way the picture runs over each corner, for its relief. The fourth number is the hand of it
    as the game has it, with the green of a relief towards the top of the picture."""
    p, uv, i = a["p"].astype(float), a["uv"].astype(float), a["i"]
    e1, e2 = p[i[:, 1]] - p[i[:, 0]], p[i[:, 2]] - p[i[:, 0]]
    d1, d2 = uv[i[:, 1]] - uv[i[:, 0]], uv[i[:, 2]] - uv[i[:, 0]]
    turn = np.sign(d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1])[:, None]
    along = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) * turn
    down = (e2 * d1[:, :1] - e1 * d2[:, :1]) * turn
    t, b = np.zeros_like(p), np.zeros_like(p)
    for k in range(3):
        np.add.at(t, i[:, k], along)
        np.add.at(b, i[:, k], down)
    n = a["n"].astype(float)
    t -= n * (t * n).sum(1, keepdims=True)
    long = np.linalg.norm(t, axis=1, keepdims=True)
    side = np.cross(n, np.where(np.abs(n[:, 1:2]) < 0.9, (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)))
    t = np.where(long > 1e-9, t / np.maximum(long, 1e-9), side / np.linalg.norm(side, axis=1, keepdims=True))
    hand = np.where((np.cross(n, t) * b).sum(1) > 0, -1.0, 1.0)
    return np.concatenate([t, hand[:, None]], 1)


def write(out, meshes, solids, lights, flues, groups):
    """`meshes` is a list of names and meshes, and `groups` tells which of the last ones go together."""
    data = [MAGIC, pack("<2I", len(meshes), len(solids))]
    for name, a in meshes:
        data.append(name.encode().ljust(8, b"\0"))
        data.append(pack("<2I", len(a["p"]), a["i"].size))
        data.append(a["p"].astype("<f4").tobytes())
        for way in (np.pad(a["n"], ((0, 0), (0, 1))), tangents(a)):
            data.append(np.int8(np.round(way * 127)).tobytes())
        data.append(a["uv"].astype("<f4").tobytes())
        data.append(np.uint8(np.clip(a["c"] / BRIGHT * 255 + 0.5, 0, 255)).tobytes())
        data.append(a["i"].astype("<u4").tobytes())
    for ring, low, high in solids:
        data.append(pack("<I2f", len(ring), low, high))
        data.append(np.array(ring, "<f4").tobytes())
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(b"".join(data))
    rows = [("light", *row) for row in lights] + [("flue", *row) for row in flues] + [("group", *row) for row in groups]
    lines = ("\t".join((row[0], *(f"{v:.3f}" for v in row[1:]))) for row in rows)
    out.with_suffix(".tsv").write_text("".join(line + "\n" for line in lines))
    print("packed", out.stat().st_size, "bytes,", len(meshes), "meshes")


def turn(a):
    """Let every face look the way that its corners are lit from. A few small ones in the gate look into it. Each keeps
    its first corner, by which the faces of one piece know each other."""
    q, i = a["p"].astype(float), a["i"]
    out = np.cross(q[i[:, 1]] - q[i[:, 0]], q[i[:, 2]] - q[i[:, 0]])
    away = (out * a["n"][i].sum(1)).sum(1) < 0
    i[away] = i[away][:, (0, 2, 1)]


def make(simple):
    """All of the square with its shade, the wares in one form or the other."""
    meshes, *_ = form.build(simple=simple)
    for a in meshes.values():
        turn(a)
    leave_out_unseen(meshes)
    for name in wares.SOFT:
        wares.soften(meshes[name])
    shade(meshes, 10 if "--draft" in sys.argv else 64)
    return meshes


def join(fine, simple):
    """The houses, then the groups."""
    group, middle, reach = wares.groups(fine)
    group = np.pad(group, (0, max(int(a["w"].max(initial=0)) for a in simple.values()) + 1), constant_values=-1)
    # The group of each face, or -1 for the houses. A piece of which only the simple form is seen has none.
    of = lambda a: np.where(a["w"][a["i"][:, 0]] > 0, np.where(group[a["w"][a["i"][:, 0]]] < 0, -2, group[a["w"][a["i"][:, 0]]]), -1)
    some = lambda a, faces: wares.part(a, np.flatnonzero(faces))
    pick = lambda meshes, k: [(name, wares.weld(name, some(a, of(a) == k))) for name, a in meshes.items() if (of(a) == k).any()]
    out, rows = [], []
    for k in range(len(wares.HOUSES)):
        for name, a in fine.items():
            faces = (of(a) == -1) & (wares.houses(a) == k)
            if faces.any():
                out.append((name, wares.weld(name, some(a, faces))))
    tell = lambda name, all_: print(f"{name:8s}", len(all_), "meshes", sum(len(a["i"]) for _, a in all_), "triangles", sum(len(a["p"]) for _, a in all_), "corners")
    tell("houses", out)
    all_ = [[], []]
    for k in range(len(middle)):
        forms = [pick(meshes, k) for meshes in (fine, simple)]
        rows.append((*middle[k], reach[k], *map(len, forms)))
        for own, form_ in zip(all_, forms):
            out += form_
            own += form_
    tell("fine", all_[0])
    tell("simple", all_[1])
    return out, rows


def put(file, meshes):
    np.savez(file, **{f"{name} {part}": v for name, a in meshes.items() for part, v in a.items()})


def take(file):
    meshes = {}
    with np.load(file) as all_:
        for key in all_.files:
            name, part = key.split()
            meshes.setdefault(name, {})[part] = all_[key]
    return meshes


if __name__ == "__main__":
    out = Path(sys.argv[sys.argv.index("--out") + 1]) if "--out" in sys.argv else OUT
    half = sys.argv[sys.argv.index("--half") + 1] if "--half" in sys.argv else ""
    kept = {name: out.with_name(f"{out.stem}-{name}.npz") for name in ("fine", "simple")}
    if half in kept:
        put(kept[half], make(half == "simple"))
    else:
        forms = [take(kept[name]) if half else make(name == "simple") for name in kept]
        _, solids, lights, flues = form.build()
        meshes, groups = join(*forms)
        write(out, meshes, solids, lights, flues, groups)
        for file in kept.values() if half else ():
            file.unlink()
