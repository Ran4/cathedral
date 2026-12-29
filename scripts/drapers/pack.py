"""Shade the corners of the Draper's Reach and pack it.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/drapers/pack.py -- OUT.npz [--draft] [--only 3,5] [--site tanners]

look.py draws from the file. With `--only` the other halls stay in it as they were. With `--site` it packs the form of
another place that is made with the same tools.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
SITE = sys.argv[sys.argv.index("--site") + 1] if "--site" in sys.argv else "drapers"
sys.path.insert(0, str(HERE.parent / SITE))
sys.dont_write_bytecode = True
import form  # noqa: E402

# The quarters of the picture `drapers_small`, by what is made of them, with how bright the picture is there
# in linear light where it has no colour of its own.
# Shade comes from what is this near.
REACH = 6.5
# Beside a timber the plaster is not black: it is seen from a hand away. How far off each material is asked.
AWAY = dict(plaster=0.22, rubble=0.22)
# What is always drawn, and what hangs only afar. All the rest is drawn near.
PLAIN = ("core", "curb", "plaster", "rubble", "tile", "flags", "pane", "lit")
CELLS = {"roll": (0.0, 0.0), "wicker": (0.5, 0.0), "rope": (0.0, 0.5), "iron": (0.5, 0.5)}
TINTS = {"roll": (1.25, 1.25, 1.25), "wicker": (0.8, 0.8, 0.8), "rope": (0.85, 0.83, 0.75), "iron": (0.018, 0.016, 0.014)}


def borrowed():
    """The packer of the Wickmarket, who has the same name. It finds the form of this place."""
    spec = importlib.util.spec_from_file_location("wickmarket_pack", HERE.parent / "wickmarket/pack.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def into_one(meshes):
    """The small stuff gets one material, with a quarter of the picture for each kind. A face that needs more
    of its picture than there is gets all of it, drawn out."""
    parts, first = [], 0
    for name, cell in CELLS.items():
        a = meshes.pop(name, None)
        if a is None:
            continue
        # The corners of a face are its own, and follow each other from the first of its first triangle.
        head = np.zeros(len(a["p"]), int)
        head[a["i"][:, 0]] = a["i"][:, 0]
        head = np.maximum.accumulate(head)
        low, high = np.full((len(head), 2), np.inf), np.full((len(head), 2), -np.inf)
        np.minimum.at(low, head, a["uv"])
        np.maximum.at(high, head, a["uv"])
        low, high = low[head], high[head]
        start = np.where(high - np.floor(low) > 1.0, low, np.floor(low))
        flat = (a["uv"] - start) / np.maximum(1.0, high - start)
        a["uv"] = np.float32(np.array(cell) + 0.012 + 0.476 * np.clip(flat, 0, 1))
        a["c"][:, :3] *= np.float32(TINTS[name])
        a["i"] = a["i"] + first
        first += len(a["p"])
        parts.append(a)
    if parts:
        meshes["small"] = {key: np.concatenate([a[key] for a in parts]) for key in parts[0]}


def weld(a):
    """One corner where several faces have the same."""
    row = np.concatenate([np.round(a["p"] * 2000), np.round(a["n"] * 100), np.round(a["uv"] * 4000), np.round(a["c"] * 500), np.round(a["h"][:, None] * 2000)], 1).astype(np.int64)
    _, at, back = np.unique(row, axis=0, return_index=True, return_inverse=True)
    order = np.argsort(at)
    place = np.empty(len(at), int)
    place[order] = np.arange(len(at))
    for key in ("p", "n", "uv", "c", "h"):
        a[key] = a[key][at[order]]
    i = place[back.reshape(-1)][a["i"]]
    # A sliver has two corners in one place by now. Blender falls over such a face.
    a["i"] = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 0] != i[:, 2])].astype(np.uint32)


def rows(solids):
    """Up to eight corners of each, how low and how high it is, and how far it goes up with the street."""
    return np.array([(*np.pad(np.array(ring).ravel(), (0, 16 - 2 * len(ring)), constant_values=np.nan), low, high, up) for ring, low, high, up in solids], np.float32)


def copy(a):
    return {key: v.copy() for key, v in a.items()}


def shade(tools, meshes, others, n, reach=REACH, floor=None, fall=1.40):
    """How much of the sky each corner of `meshes` sees past them and `others`, in the colours. It is that of the
    Wickmarket, but the light falls off otherwise: it is dark in under the roof and light by the open side, and
    that is what draws one along the hall. Within a house no light comes from above, and with a long `reach` the way to
    the louvres counts. `floor` is what comes to the darkest corner."""
    corners, faces, first = [], [], 0
    for name, a in (*meshes.items(), *others.items()):
        if name not in tools.SHINE:
            corners.append(a["p"])
            faces.append(a["i"] + first)
            first += len(a["p"])
    tree = BVHTree.FromPolygons(np.concatenate(corners).tolist(), np.concatenate(faces).tolist())
    for name, a in meshes.items():
        if name in tools.SHINE:
            continue
        fan = tools.rays(max(6, n // 3) if name in ("rope", "wicker", "iron") else n)
        key = np.round(np.concatenate([a["p"] * (12 if name in ("rope", "iron") else 100), a["n"] * 12], 1)).astype(np.int64)
        _, at, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
        turn, light = np.random.default_rng(5).uniform(0, 2 * np.pi, len(at)), np.ones(len(at))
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
            start, dark = Vector(p + up * AWAY.get(name, 0.012)), 0.0
            for d in fan[:, :1] * x + fan[:, 1:2] * up + fan[:, 2:] * z:
                far = tree.ray_cast(start, Vector(d), reach)[3]
                own = 0.0 if far is None else (1 - far / reach) ** 0.45
                if d[1] < -1e-3:
                    down = (p[1] + 0.01) / -d[1]
                    if down < tools.GROUND_REACH and (far is None or down < far):
                        own = 0.75 * (1 - down / tools.GROUND_REACH) ** 0.7
                dark += own
            light[k] = max(0.0, 1 - dark / len(fan))
        # A dye that gets no light at all is black, and nobody would know it for cloth.
        least = floor or (0.17 if name in ("wool", "veil", "roll") else 0.12)
        a["c"][:, :3] *= (least + (1.08 - least) * light[back.reshape(-1)] ** fall)[:, None].astype(np.float32)


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:]
    only = [int(n) if n.isdigit() else n for n in args[args.index("--only") + 1].split(",")] if "--only" in args else None
    out = Path(args[0])
    tools = borrowed()
    made = dict(np.load(out, allow_pickle=False)) if only and out.exists() else {}
    for n, (meshes, solids, lights, flues) in form.build(only).items():
        made = {key: v for key, v in made.items() if not key.startswith(f"{n}/")}
        count = sum(len(a["i"]) for a in meshes.values())
        # How far a corner goes up with the street rides along as a fifth number of its colour.
        for a in meshes.values():
            a["c"] = np.concatenate([a["c"], a.pop("h")[:, None]], 1)
        # The packer knows of its own cloth that it is seen from both sides.
        veil = {"cloth": meshes.pop("veil")} if "veil" in meshes else {}
        near = {("cloth" if name == "wool" else name): copy(a) for name, a in meshes.items()}
        far = {name: copy(meshes[name]) for name in PLAIN if name in meshes}
        # The louvres of the loft are seen from both sides.
        louvres = {name: near.pop(name) for name in ("slats",) if name in near}
        # Near, the plain timbers stand within the others. Afar, nothing stands before them.
        tools.leave_out_unseen(near)
        tools.leave_out_unseen(far)
        # The sides of a floor are hardly seen at all, but without them one looks in under it.
        if "flags" in far:
            far["flags"] = copy(meshes["flags"])
        meshes = {("wool" if name == "cloth" else name): a for name, a in near.items() if name not in PLAIN} | far | louvres
        rays = 12 if "--draft" in args else 64
        bare = {name: meshes.pop(name) for name in ("core", "curb") if name in meshes}
        shade(tools, meshes, bare, rays)
        if veil:
            bare["veil"] = veil["cloth"]
        shade(tools, bare, {name: a for name, a in far.items() if name not in bare}, rays)
        meshes |= bare
        for a in meshes.values():
            a["c"], a["h"] = a["c"][:, :4], a["c"][:, 4]
        into_one(meshes)
        for name, a in meshes.items():
            weld(a)
            for key, v in a.items():
                made[f"{n}/{name}/{key}"] = v
        made[f"{n}/lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/flues"] = np.array(flues, np.float32).reshape(-1, 4)
        made[f"{n}/solids"] = rows(solids)
        print("shaded", n, "triangles", count, "->", sum(len(a["i"]) for a in meshes.values()), "corners", sum(len(a["p"]) for a in meshes.values()),
              "plain", sum(len(a["i"]) for name, a in meshes.items() if name in (*PLAIN, "veil")), {name: len(a["i"]) for name, a in meshes.items()}, flush=True)
    # What is within the loft lies in the same file with a mark before its name.
    for n, (meshes, solids, lights) in getattr(form, "lofts", lambda only: {})(only).items():
        for a in meshes.values():
            a["c"] = np.concatenate([a["c"], a.pop("h")[:, None]], 1)
        # The planks and the timbers are one wood here.
        ware = meshes.pop("ware")
        meshes["oak"] = {key: np.concatenate([meshes["oak"][key], v + (len(meshes["oak"]["p"]) if key == "i" else 0)]) for key, v in ware.items()}
        louvres = {"slats": {key: made[f"{n}/slats/{key}"] for key in ("p", "i")}}
        shade(tools, meshes, louvres, 12 if "--draft" in args else 48, 34.0, 0.26, 1.0)
        for name, a in meshes.items():
            a["c"], a["h"] = a["c"][:, :4], a["c"][:, 4]
            if name not in tools.SHINE:
                a["c"][:, :3] *= form.loft.LIGHT
        into_one(meshes)
        for name, a in meshes.items():
            weld(a)
            for key, v in a.items():
                made[f"{n}/~{name}/{key}"] = v
        made[f"{n}/~lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/~solids"] = rows(solids)
        print("shaded the loft over", n, {name: len(a["i"]) for name, a in meshes.items()}, "corners", sum(len(a["p"]) for a in meshes.values()), flush=True)
    np.savez(out, **made)
    print("packed", out)
