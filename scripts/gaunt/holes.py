"""Look for holes in the shell of the room: rays from where people stand that meet nothing on
their way to the sky, though they leave by neither end and not where the lane is open.

    blender -b -t 2 --python scripts/gaunt/holes.py
"""
import sys
from pathlib import Path

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import build_gaunt as G  # noqa: E402
import plan as P  # noqa: E402
from preview import unpack  # noqa: E402

points, faces, of, count = [], [], [], 0
for name, rows, tri in unpack(G.OUT):
    points += rows[:, :3].tolist()
    faces += (tri + count).tolist()
    of += [name] * len(tri)
    count += len(rows)
for name, p, t in G.surroundings():
    if name in ("ground",) or "ferrant" in name or "over" in name or "wing" in name or "block" in name:
        points += p.tolist()
        faces += (t + count).tolist()
        of += [name] * len(t)
        count += len(p)
tree = BVHTree.FromPolygons(points, faces)
r = np.random.default_rng(1)
found, total = {}, 0
for eye in [(-158.6, 1.6, z) for z in range(-14, 26, 2)] + [(-160.4, 1.0, z) for z in (-13, -10, -7)] + [(-157.3, 1.6, z) for z in range(-1, 27, 3)] + [(x, 1.6, 26.7) for x in range(-165, -157, 2)]:
    d = r.normal(size=(9000, 3))
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    for way in d:
        total += 1
        hit, _, face, _ = tree.ray_cast(Vector(eye), Vector(way))
        if hit is not None and of[face] != "ground":
            continue
        far = np.array(hit) if hit is not None else np.array(eye) + way * 400
        # Out by an end, or up where the lane has no roof?
        t = np.linspace(0, 1, 800)[:, None]
        line = np.array(eye) + (far - np.array(eye)) * t if hit is not None else np.array(eye) + way * np.linspace(0, 45, 1500)[:, None]
        x, y, z = line.T
        if (z < P.STREET_Z).any() or (x < P.YARD_X).any() and y[np.argmax(x < P.YARD_X)] < 3.9 and z[np.argmax(x < P.YARD_X)] > 20:
            k = np.argmax(z < P.STREET_Z) if (z < P.STREET_Z).any() else 0
            if k == 0 or abs(x[k] - P.ARCH[0]) < P.ARCH[1] + 0.05 and y[k] < 3.2:
                continue
        up = np.argmax(y > 3.75) if (y > 3.75).any() else 0
        if up and (z[up] > P.COVER_Z - 0.1) and x[up] < P.GAUNT_X + 0.05 and z[up] < P.BLOCK_Z + 0.05:
            continue
        found.setdefault(tuple(np.round(eye, 1)), []).append(np.round(line[up] if up else line[-1], 2).tolist())
print("rays", total, "through holes", sum(map(len, found.values())))
for eye, where in found.items():
    print(eye, len(where), where[:6])
