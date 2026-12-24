"""Shade the corners of the Old Sluice and pack it for the game.

    blender --background --threads 2 --python scripts/sluice/pack.py [-- --draft]

Writes assets/city/old_sluice.bin, which src/city/sluice.rs and look.py read. `--draft` casts
few rays, for a quick look. A house that one can see through is not packed.
"""
import sys
from collections import Counter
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

OUT = HERE.parents[1] / "assets/city/old_sluice.bin"
MAGIC = b"SLUICE2\0"
REACH = 4.0


def rays(n):
    """Directions over a half sphere, denser towards its top."""
    k = np.arange(n) + 0.5
    r, t = np.sqrt(k / n), pi * (1 + 5**0.5) * k
    return np.stack([r * np.cos(t), np.sqrt(1 - r * r), r * np.sin(t)], 1)


def shade(meshes, n):
    """How much of the sky each corner sees, near things only. It is darker where walls meet,
    under the eaves and deep in a hole."""
    solid = [a for name, a in meshes.items() if name not in ("soot", "lime", "flakes")]
    corners, faces, first = [], [], 0
    for a in solid:
        corners.append(a["p"])
        faces.append(a["i"] + first)
        first += len(a["p"])
    corners, faces = np.concatenate(corners), np.concatenate(faces)
    # The street itself, so that the foot of a wall is not lit from below.
    edge = len(corners)
    corners = np.concatenate([corners, np.array([(-60, -0.02, 40), (60, -0.02, 40), (60, -0.02, -80), (-60, -0.02, -80)], np.float32)])
    faces = np.concatenate([faces, np.array([(edge, edge + 1, edge + 2), (edge, edge + 2, edge + 3)])])
    tree = BVHTree.FromPolygons(corners.tolist(), faces.tolist())
    fan = rays(n)
    for name, a in meshes.items():
        if name in ("soot", "glow"):
            continue
        # Corners at one place with one normal get the same light.
        key = np.round(np.concatenate([a["p"] * 200, a["n"] * 20], 1)).astype(np.int64)
        _, at, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
        light = np.ones(len(at))
        for k, v in enumerate(at):
            p, up = a["p"][v].astype(float), a["n"][v].astype(float)
            if p[1] < -0.3:
                light[k] = 0.4
                continue
            x = np.cross(up, (0.0, 1.0, 0.0) if abs(up[1]) < 0.9 else (1.0, 0.0, 0.0))
            x /= np.linalg.norm(x)
            z = np.cross(x, up)
            way = fan[:, :1] * x + fan[:, 1:2] * up + fan[:, 2:] * z
            start = Vector(p + up * 0.012)
            dark = 0.0
            for d in way:
                far = tree.ray_cast(start, Vector(d), REACH)[3]
                if far is not None:
                    dark += (1 - far / REACH) ** 0.7
            light[k] = 1 - dark / n
        # The game adds the sky's light everywhere, so the corners have to be darker than they are.
        a["c"][:, :3] *= (0.16 + 0.84 * light[back.reshape(-1)] ** 1.15)[:, None].astype(np.float32)


def holes(meshes, solids):
    """Where one sees through the house. The game draws no face from behind, so a ray from the
    street that meets the back of one first goes on through it, and none may reach the inside of
    a wall without meeting anything. A crack that one ray in a hundred thousand finds is thinner
    than a line in the picture, so a hole is where three of them go through in one metre."""
    corners, faces, own, first = [], [], [], 0
    for name, a in meshes.items():
        if name in ("rough", "cut", "wood", "plaster", "tile", "slate"):
            corners.append(a["p"].astype(float))
            faces.append(a["i"] + first)
            own += [name] * len(a["i"])
            first += len(a["p"])
    corners.append(np.array([(-60, 0, 60), (60, 0, 60), (60, 0, -80), (-60, 0, -80)], float))
    faces.append(np.array([(0, 1, 2), (0, 2, 3)]) + first)
    corners, faces = np.concatenate(corners), np.concatenate(faces)
    tree = BVHTree.FromPolygons(corners.tolist(), faces.tolist())
    a, b, c = (corners[faces[:, k]] for k in range(3))
    ways, middles, r = np.cross(b - a, c - a), (a + b + c) / 3, np.random.default_rng(3)
    eyes = [(x, 1.6, z) for x in np.linspace(-34, 34, 18) for z in (1.2, 3, 6, 12, 24, 45)]
    eyes += [(x, 1.6, z) for x in (-29, 29) for z in np.linspace(-46, 0, 10)]
    eyes += [(x, 1.6, -46) for x in np.linspace(-29, 29, 12)]
    deep = []
    for plan, _, high, on in solids:
        low, top = np.min(plan, 0), np.max(plan, 0)
        if on > 1 or high < 4 or min(top - low) < 3.6:
            continue
        for x, z in r.uniform(low + 1.7, top - 1.7, (60, 2)):
            sides = [((bx - ax) * (z - az) - (bz - az) * (x - ax)) / np.hypot(bx - ax, bz - az) for (ax, az), (bx, bz) in zip(plan, plan[1:] + plan[:1])]
            if min(map(abs, sides)) > 1.7 and (min(sides) > 0 or max(sides) < 0):
                deep.append((x, r.uniform(0.4, high - 1.2), z))
    found = {}
    for eye in map(Vector, eyes):
        aims = [*middles[r.choice(len(middles) - 2, 2000, replace=False)], *deep]
        for k, aim in enumerate(aims):
            way = Vector(aim) - eye
            # The city hangs its own door in the gap at the back.
            share = (-form.LONG - eye.z) / way.z if way.z else 0
            if 0 < share < 1 and abs(eye.x + share * way.x) < 0.7 and eye.y + share * way.y < 2.55:
                continue
            way.normalize()
            hit, _, face, _ = tree.ray_cast(eye, way)
            if hit is None:
                if k >= 2000:
                    found.setdefault(("nothing", *(round(v) for v in aim)), eye)
            elif hit.y > 0 and Vector(ways[face]).dot(way) > 1e-9:
                name = own[face]
                # A crack or the rim of a barrel is no hole, as long as something is right behind.
                start = hit.copy()
                while face is not None and Vector(ways[face]).dot(way) > 0 and (hit - start).length < 1.6:
                    hit, _, face, _ = tree.ray_cast(hit + way * 1e-3, way)
                if face is None or (hit - start).length > 1.6:
                    found.setdefault((name, *(round(v, 1) for v in start)), eye)
    near = lambda at: (at[0], *(round(v) for v in at[1:]))
    count = Counter(map(near, found))
    print(len(found), "rays of", len(eyes) * (2000 + len(deep)), "found a crack")
    return {at: eye for at, eye in found.items() if count[near(at)] > 2}


def write(meshes, runs, stands, solids):
    out = [MAGIC, pack("<3I", len(meshes), len(stands), len(solids))]
    out += [pack("<2f", *(at or (0.0, 0.0))) for at in stands]
    for name, a in meshes.items():
        own = [run[1:] for run in runs if run[0] == name]
        out.append(name.encode().ljust(8, b"\0"))
        out.append(pack("<3I", len(a["p"]), a["i"].size, len(own)))
        out.append(a["p"].astype("<f4").tobytes())
        out.append(np.int16(np.round(np.pad(a["n"], ((0, 0), (0, 1))) * 32767)).astype("<i2").tobytes())
        out.append(a["uv"].astype("<f4").tobytes())
        out.append(a["c"].astype("<f4").tobytes())
        out.append(a["i"].astype("<u4").tobytes())
        out += [pack("<3I", *run) for run in own]
    for plan, low, high, on in solids:
        out.append(pack("<2I2f", len(plan), on, low, high))
        out.append(np.array(plan, "<f4").tobytes())
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(b"".join(out))
    print("packed", OUT.stat().st_size, "bytes,", sum(len(a["i"]) for a in meshes.values()), "triangles")


if __name__ == "__main__":
    meshes, runs, stands, solids = form.build()
    found = holes(meshes, solids)
    for at, eye in list(found.items())[:40]:
        print("one sees through", *at, "from", *(round(v, 1) for v in eye))
    if found:
        sys.exit(f"{len(found)} rays go through the house")
    shade(meshes, 24 if "--draft" in sys.argv else 96)
    write(meshes, runs, stands, solids)
