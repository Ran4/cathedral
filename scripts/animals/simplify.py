"""Fewer triangles where the skin is flat. Runs in Blender.

    blender --background --threads 2 --python scripts/animals/simplify.py -- horse OUT.npz
"""
import importlib
import sys
from pathlib import Path

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import skin  # noqa: E402


def fewer(P, T, keep, count):
    """Collapse edges until there are `count` triangles. `keep` is how dear each corner is, 0 to 1."""
    mesh = bpy.data.meshes.new("skin")
    mesh.from_pydata(P.tolist(), [], T.tolist())
    thing = bpy.data.objects.new("skin", mesh)
    bpy.context.collection.objects.link(thing)
    group = thing.vertex_groups.new(name="spare")
    for v, k in enumerate(keep):
        group.add([v], float(1 - k), "REPLACE")
    m = thing.modifiers.new("fewer", "DECIMATE")
    m.ratio = count / len(T)
    m.vertex_group = "spare"
    m.vertex_group_factor = 2.0
    m.use_collapse_triangulate = True
    done = thing.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    Q = np.array([v.co[:] for v in done.vertices])
    F = np.array([f.vertices[:] for f in done.polygons])
    bpy.data.objects.remove(thing)
    return Q, F


def skin_of(animal, count):
    """The right half of an animal in about `count` triangles, its corners back on the skin."""
    P, T = skin.nets(animal.field, animal.BOX, 0.0085)
    middle = P[:, 0] < 1e-9
    Q, F = fewer(P, T, animal.dear(P), count)
    edge = np.sort(np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]), 1)
    lines, times = np.unique(edge, axis=0, return_counts=True)
    rim = np.unique(lines[times == 1])
    Q = skin.onto(animal.field, Q, rounds=2)
    Q[rim, 0] = 0
    # An edge over a hollow can turn a triangle over. There are few, and they are tiny.
    n = np.cross(Q[F[:, 1]] - Q[F[:, 0]], Q[F[:, 2]] - Q[F[:, 0]])
    out = (n * skin.slope(animal.field, Q[F].mean(1), 0.004)).sum(1) > 0
    print("corners", len(Q), "triangles", len(F), "turned", int((~out).sum()), "before", len(T), "middle", int(middle.sum()), "rim", len(rim))
    return Q, F


if __name__ == "__main__":
    name, target = sys.argv[sys.argv.index("--") + 1 :][:2]
    animal = importlib.import_module(name)
    P, T = skin_of(animal, animal.HALF_TRIANGLES)
    np.savez(target, P=P, T=T)
