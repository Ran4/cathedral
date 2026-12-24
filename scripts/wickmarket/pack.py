"""Shade the corners of the Wickmarket and pack it for the game.

    blender --background --threads 2 --python scripts/wickmarket/pack.py [-- --draft] [--out FILE]

Writes assets/places/wickmarket.bin, and wickmarket.tsv beside it with the lights and the flues, which
src/city/wickmarket.rs and look.py read. `--draft` casts few
rays, for a quick look.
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

OUT = HERE.parents[1] / "assets/places/wickmarket.bin"
MAGIC = b"WICKMKT3"
# Shade comes from what is this near, and from the ground only at the foot of things.
REACH, GROUND_REACH = 5.5, 1.2
# The largest colour that a corner can have.
BRIGHT = 4.0
SHINE = ("glow", "lit", "pane")


def rays(n):
    """Directions over a half sphere, denser towards its top."""
    k = np.arange(n) + 0.5
    r, t = np.sqrt(k / n), pi * (1 + 5**0.5) * k
    return np.stack([r * np.cos(t), np.sqrt(1 - r * r), r * np.sin(t)], 1)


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


def write(out, meshes, solids, lights, flues):
    data = [MAGIC, pack("<2I", len(meshes), len(solids))]
    for name, a in meshes.items():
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
    rows = [("light", *row) for row in lights] + [("flue", *row) for row in flues]
    lines = ("\t".join((row[0], *(f"{v:.3f}" for v in row[1:]))) for row in rows)
    out.with_suffix(".tsv").write_text("".join(line + "\n" for line in lines))
    print("packed", out.stat().st_size, "bytes,", sum(len(a["i"]) for a in meshes.values()), "triangles")


if __name__ == "__main__":
    meshes, solids, lights, flues = form.build()
    shade(meshes, 10 if "--draft" in sys.argv else 64)
    write(Path(sys.argv[sys.argv.index("--out") + 1]) if "--out" in sys.argv else OUT, meshes, solids, lights, flues)
