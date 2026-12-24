"""Puts a statue together, thins it out, finds what the sky reaches and gives it its years.

blender -b -t 2 --python scripts/statyer/model.py -- FOLDER dawn|seraph

Reads the garments that drape.py left in FOLDER and leaves FOLDER/NAME-model.npz: for each of
bronze, gold, light, stone and mortar, near, middling and far, the places in metres over the
street, normals, colours, picture coordinates and triangles.
"""

import sys
import time
from pathlib import Path

import bpy
import numpy as np
from mathutils.kdtree import KDTree

sys.path[:0] = [str(Path(__file__).resolve().parent)]

import body  # noqa: E402, first, for it knows the way to scripts/figures
import age  # noqa: E402
import parts  # noqa: E402
import plinth  # noqa: E402

# How many triangles each thing may have near by.
NEAR = dict(head=30000, hands=17000, arm=8000, feet=3500, gown=36000, cloak=34000, fall=7000, sleeves=9000, veil=13000, wings=46000)
TILE = {"bronze": (1.6, 3.2), "gold": (1.6, 3.2), "light": (1, 1), "stone": (2, 2), "mortar": (2, 2)}
# Where birds sit: x, height and z over the street, how wide and how far it runs.
PERCHES = {
    "dawn": [(0.0, 23.7, 0.15, 0.8, 2.6), (-1.35, 19.9, 0.0, 0.6, 3.0), (1.5, 20.2, 0.1, 0.5, 2.0), (-2.85, 16.9, -1.0, 0.7, 4.2), (2.3, 25.4, 1.0, 0.7, 2.6), (-2.3, 25.4, 1.0, 0.7, 2.6), (1.3, 26.6, -0.5, 0.5, 2.8)],
    "seraph": [(0.0, 24.1, 0.0, 0.9, 2.6), (-1.7, 20.4, 0.0, 0.6, 3.0), (1.7, 20.4, 0.0, 0.6, 3.0), (3.3, 23.4, 1.0, 0.8, 2.6), (-3.3, 23.4, 1.0, 0.8, 2.6), (1.7, 27.3, 1.0, 0.6, 2.2), (-1.7, 27.3, 1.0, 0.6, 2.2)],
}


def put(name, V, T):
    m = bpy.data.meshes.new(name)
    m.from_pydata(np.asarray(V, float).tolist(), [], np.asarray(T).tolist())
    m.validate()
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    return o


def take(o):
    m = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    m.calc_loop_triangles()
    V, T = np.empty(len(m.vertices) * 3), np.empty(len(m.loop_triangles) * 3, int)
    m.vertices.foreach_get("co", V)
    m.loop_triangles.foreach_get("vertices", T)
    return V.reshape(-1, 3), T.reshape(-1, 3)


def thinned(V, T, count):
    """Fewer triangles, taken where they are missed least."""
    if len(T) <= count:
        return V, T
    o = put("thin", V, T)
    d = o.modifiers.new("d", "DECIMATE")
    d.ratio, d.use_collapse_triangulate = count / len(T), True
    out = take(o)
    bpy.data.objects.remove(o)
    return out


def normals(V, T, angle):
    """Smooth, but parted where the surface turns more sharply than this: a normal for each corner."""
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    u = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    corner = T.ravel()
    face = np.repeat(np.arange(len(T)), 3)
    order = np.argsort(corner, kind="stable")
    start = np.searchsorted(corner[order], np.arange(len(V) + 1))
    out = np.empty((len(corner), 3))
    limit = np.cos(np.radians(angle))
    count = np.diff(start)
    for k in np.unique(count[count > 0]):
        at = np.flatnonzero(count == k)
        c = order[start[at][:, None] + np.arange(k)]
        f = face[c]
        near = np.einsum("aik,ajk->aij", u[f], u[f]) > limit
        s = np.einsum("aij,ajk->aik", near.astype(float), n[f])
        out[c.ravel()] = s.reshape(-1, 3)
    out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)
    return out.reshape(-1, 3, 3)


def sky(meshes, samples=48, far=5.0):
    """How open each point is, by Cycles, among all the others."""
    s = bpy.context.scene
    s.render.engine, s.cycles.samples = "CYCLES", samples
    s.world = s.world or bpy.data.worlds.new("w")
    s.world.light_settings.distance = far
    things = []
    for name, (V, T) in meshes.items():
        o = put(name, V, T)
        o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
        o.data.color_attributes.new("sky", "FLOAT_COLOR", "POINT")
        o.data.color_attributes.active_color = o.data.color_attributes["sky"]
        o.data.materials.append(bpy.data.materials.new(name))
        things.append(o)
    ground = put("ground", [(-60, 0, -60), (60, 0, -60), (60, 0, 60), (-60, 0, 60)], [(0, 2, 1), (0, 3, 2)])
    out = {}
    for o in things:
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
        c = np.empty(len(o.data.vertices) * 4, np.float32)
        o.data.color_attributes["sky"].data.foreach_get("color", c)
        out[o.name] = c.reshape(-1, 4)[:, 0].astype(float)
    for o in things + [ground]:
        bpy.data.objects.remove(o)
    return out


def packed(V, T, C, angle, tile):
    """One vertex for each corner that differs, with the picture laid on from the side it looks to."""
    N = normals(V, T, angle)
    flat = np.abs(np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]))
    way = np.where(flat[:, 1] > 1.2 * np.maximum(flat[:, 0], flat[:, 2]), 1, np.where(flat[:, 0] > flat[:, 2], 0, 2))
    P = V[T]
    u = np.where(way[:, None] == 0, P[..., 2], P[..., 0]) / tile[0]
    v = np.where(way[:, None] == 1, P[..., 2], -P[..., 1]) / tile[1]
    rows = np.column_stack([T.ravel(), np.round(N.reshape(-1, 3) * 60).astype(int), np.repeat(way, 3)])
    _, first, back = np.unique(rows, axis=0, return_index=True, return_inverse=True)
    return dict(
        V=P.reshape(-1, 3)[first], N=N.reshape(-1, 3)[first], C=C[T.ravel()][first],
        uv=np.column_stack([u.ravel(), v.ravel()])[first], T=back.reshape(-1, 3),
    )


def borrowed(V, source, colours):
    """The colour of the points of the full model nearest to each, of those that can be seen."""
    seen = colours[:, 3] > 0.10
    source, colours = source[seen], colours[seen]
    tree = KDTree(len(source))
    for k, p in enumerate(source):
        tree.insert(p, k)
    tree.balance()
    return np.array([colours[[q[1] for q in tree.find_n(p, 5)]].mean(0) for p in V])


def main(folder, who):
    t = time.time()
    folder = Path(folder)
    seed = {"dawn": 3, "seraph": 8}[who]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    things = getattr(parts, who)(folder)
    lap = lambda what: print(what, round(time.time() - t, 1), "s", flush=True)
    lap("parts")
    meshes, kind = {}, {}
    for material, group in things.items():
        for name, (V, T) in group.items():
            V = body.metres(V)
            V, T = thinned(V, T, NEAR.get(name, 10**9))
            meshes[name], kind[name] = (V, T), material
    meshes["slab"], kind["slab"] = plinth.slab(), "bronze"
    blocks = plinth.build(seed)
    V, T, tint, use = blocks["stone"]
    meshes["blocks"], kind["blocks"] = (V, T), "stone"
    meshes["mortar"], kind["mortar"] = blocks["mortar"], "mortar"
    lap("thinned")
    seen = sky({k: v for k, v in meshes.items() if kind[k] != "light"})
    lap("sky")
    out, whole = {}, {}
    for name, (V, T) in meshes.items():
        material = kind[name]
        N = np.zeros_like(V)
        n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
        for k in range(3):
            np.add.at(N, T[:, k], n)
        N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)
        o = seen.get(name, np.ones(len(V)))
        e = age.edges(V, T, N)
        if material == "bronze":
            C = age.bronze(V, N, o, e, PERCHES[who], seed, 0.0 if who == "dawn" else 0.10)
        elif material == "gold":
            C = age.gilding(V, N, o, e, seed)
        elif material == "stone":
            C = age.stone(V, N, o, e, tint, use, seed)
        elif material == "mortar":
            C = np.tile([0.115, 0.105, 0.075], (len(V), 1))
        else:
            C = np.ones((len(V), 3))
        # What no light reaches nobody sees.
        keep = (o[T].max(1) > 0.012) if material in ("bronze", "gold", "stone") else np.ones(len(T), bool)
        # The occlusion goes with the colour: the game has none of its own at this size.
        shade = 1.0 if material in ("light", "mortar") else (0.52 + 0.48 * np.clip(o * 1.25, 0, 1))[:, None]
        whole.setdefault(material, []).append((V, T[keep], np.column_stack([C, np.ones(len(V))]) if np.isscalar(shade) else np.column_stack([C * shade, o])))
    angle = {"bronze": 58, "gold": 38, "light": 80, "stone": 44, "mortar": 30}
    for material, group in whole.items():
        base = np.cumsum([0] + [len(v) for v, _, _ in group])
        V = np.concatenate([v for v, _, _ in group])
        T = np.concatenate([f + b for (_, f, _), b in zip(group, base)])
        C = np.concatenate([c for _, _, c in group])
        levels = {"near": (V, T, C)}
        if material in ("bronze", "gold"):
            for level, count in (("mid", 26000 if material == "bronze" else 1600), ("far", 5200 if material == "bronze" else 500)):
                v, f = thinned(V, T, count)
                levels[level] = (v, f, borrowed(v, V, C))
        elif material == "stone":
            v, f = plinth.core()
            levels["mid"] = (v, f, borrowed(v, V, C))
        for level, (v, f, c) in levels.items():
            q = packed(v, f, c, angle[material] if level == "near" else 75, TILE[material])
            for key, value in q.items():
                out[f"{material}/{level}/{key}"] = value
            print(material, level, len(q["V"]), "corners", len(q["T"]), "triangles", v.min(0).round(2), v.max(0).round(2), "mean", c[:, :3].mean(0).round(3), flush=True)
    np.savez_compressed(folder / f"{who}-model.npz", **out)
    lap("done")


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1 :][:2])
