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
import birds  # noqa: E402
import plinth  # noqa: E402
from wings import join as wings_join  # noqa: E402

# How many triangles each thing may have near by.
NEAR = dict(head=27000, hands=15000, arm=7000, feet=3000, gown=30000, cloak=30000, fall=9000, sleeves=12000, veil=13000)
# And all of them together farther off. Wings and gilded things have simpler shapes of their own there.
AFAR = {
    "bronze": {
        "mid": dict(head=4200, hands=2600, arm=900, feet=120, gown=3600, cloak=3400, fall=1100, sleeves=1800, veil=2200, girdle=900, pins=120, slab=192),
        "far": dict(head=800, hands=500, arm=160, feet=0, gown=700, cloak=650, fall=220, sleeves=350, veil=450, girdle=0, pins=0, slab=60),
    },
    "gold": {"mid": dict(seam=60), "far": dict(seam=20)},
}
TILE = {"bronze": (1.6, 3.2), "gold": (1.6, 3.2), "light": (1, 1), "stone": (2, 2), "mortar": (2, 2)}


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


def packed(V, T, C, angle, tile, grain=None, lay=None):
    """One vertex for each corner that differs, with the picture laid on from the side it looks to, or
    along the shaft of each feather."""
    N = normals(V, T, angle)
    flat = np.abs(np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]))
    way = np.where(flat[:, 1] > 1.2 * np.maximum(flat[:, 0], flat[:, 2]), 1, np.where(flat[:, 0] > flat[:, 2], 0, 2))
    P = V[T]
    u = np.where(way[:, None] == 0, P[..., 2], P[..., 0]) / tile[0]
    v = np.where(way[:, None] == 1, P[..., 2], -P[..., 1]) / tile[1]
    if grain is not None:
        g = grain[T]
        on = ~np.isnan(g[..., 0])
        way = np.where(on.all(1), 3, way)
        u = np.where(on, g[..., 0] * body.SCALE / tile[0] + g[..., 2] * 0.377 % 1, u)
        v = np.where(on, g[..., 1] * body.SCALE / tile[1] + g[..., 2] * 0.619 % 1, v)
    if lay is not None:
        q = lay[T]
        c, s = np.cos(np.radians(q[..., 0])), np.sin(np.radians(q[..., 0]))
        u, v = u * c - v * s + q[..., 1], u * s + v * c + q[..., 2]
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
    meshes, kind, grain, afar = {}, {}, {}, []
    for material, group in things.items():
        for name, m in group.items():
            if isinstance(m, dict):  # with simpler shapes of its own farther off
                afar += [(material, level, name, body.metres(m[level][0]), *m[level][1:]) for level in ("mid", "far")]
                m = m["near"]
            V, T = thinned(body.metres(m[0]), m[1], NEAR.get(name, 10**9))
            meshes[name], kind[name] = (V, T), material
            if len(m) > 2:
                grain[name] = m[2]
    whole_ones = {n for _, _, n, *_ in afar}
    meshes["slab"], kind["slab"] = plinth.slab(), "bronze"
    blocks = plinth.build(seed)
    V, T, tint, use, fresh, lay = blocks["stone"]
    meshes["blocks"], kind["blocks"] = (V, T), "stone"
    meshes["mortar"], kind["mortar"] = blocks["mortar"], "mortar"
    lap("thinned")
    seen = sky({k: v for k, v in meshes.items() if kind[k] != "light"})
    lap("sky")
    whole = {}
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
            C = age.bronze(V, N, o, e, seed, 0.0 if who == "dawn" else 0.085, grain.get(name))
        elif material == "gold":
            C = age.gilding(V, N, o, e, seed)
        elif material == "stone":
            C = age.stone(V, N, o, e, tint, use, fresh, seed)
        elif material == "mortar":
            C = np.tile([0.115, 0.105, 0.075], (len(V), 1))
        else:
            C = np.ones((len(V), 3))
        # What no light reaches nobody sees.
        keep = (o[T].max(1) > 0.012) if material in ("bronze", "gold", "stone") else np.ones(len(T), bool)
        # The occlusion goes with the colour: the game has none of its own at this size.
        shade = 1.0 if material in ("light", "mortar") else (0.60 + 0.40 * np.clip(o * 1.25, 0, 1))[:, None]
        whole.setdefault(material, {})[name] = (V, T[keep], np.column_stack([C * shade, o]), grain.get(name))
    V, T = birds.splashes(*wings_join([meshes[n] for n in meshes if kind[n] in ("bronze", "stone")]), seed, *birds.of(who, seed))
    white = np.random.default_rng(seed).uniform(0.62, 1.05, len(V))[:, None] * [0.50, 0.49, 0.44]
    whole["stone"]["splashes"] = (V, T, np.column_stack([white, np.ones(len(V))]), None)
    lap(f"{len(T)} triangles of splashes")

    def together(group):
        base = np.cumsum([0] + [len(p[0]) for p in group])
        g = np.concatenate([p[3] if p[3] is not None else np.full((len(p[0]), 3), np.nan) for p in group])
        return np.concatenate([p[0] for p in group]), np.concatenate([p[1] + b for p, b in zip(group, base)]), np.concatenate([p[2] for p in group]), g

    out = {}
    angle = {"bronze": 52, "gold": 38, "light": 80, "stone": 44, "mortar": 30}
    for material, group in whole.items():
        levels = {"near": together(list(group.values()))}
        if material in AFAR:
            for level, counts in AFAR[material].items():
                some = []
                for n, (V, T, C, _) in group.items():
                    if n not in whole_ones and counts[n] > 0:
                        v, f = thinned(V, T, counts[n])
                        some.append((v, f, borrowed(v, V, C), None))
                for m, l, n, v, f, *g in afar:
                    if (m, l) == (material, level):
                        some.append((v, f, borrowed(v, group[n][0], group[n][2]), g[0] if g else None))
                levels[level] = together(some)
        elif material == "stone":
            v, f = plinth.core()
            levels["mid"] = (v, f, borrowed(v, group["blocks"][0], group["blocks"][2]), None)
        for level, (v, f, c, g) in levels.items():
            put_so = np.concatenate([lay, np.zeros((len(v) - len(lay), 3))]) if material == "stone" and level == "near" else None
            q = packed(v, f, c, angle[material] if level == "near" else 70, TILE[material], g, put_so)
            for key, value in q.items():
                out[f"{material}/{level}/{key}"] = value
            print(material, level, len(q["V"]), "corners", len(q["T"]), "triangles", v.min(0).round(2), v.max(0).round(2), "mean", c[:, :3].mean(0).round(3), flush=True)
    np.savez_compressed(folder / f"{who}-model.npz", **out)
    lap("done")


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1 :][:2])
