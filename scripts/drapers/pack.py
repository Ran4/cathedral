"""Shade the corners of the Draper's Reach and pack it.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/drapers/pack.py -- OUT.npz [--draft] [--only 3,5]

look.py draws from the file. With `--only` the other halls stay in it as they were.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402

# The quarters of the picture `drapers_small`, by what is made of them, with how bright the picture is there
# in linear light where it has no colour of its own.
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


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:]
    only = [int(n) for n in args[args.index("--only") + 1].split(",")] if "--only" in args else None
    out = Path(args[0])
    tools = borrowed()
    tools.REACH = 6.5
    made = dict(np.load(out, allow_pickle=False)) if only and out.exists() else {}
    for n, (meshes, solids, lights, flues) in form.build(only).items():
        made = {key: v for key, v in made.items() if not key.startswith(f"{n}/")}
        count = sum(len(a["i"]) for a in meshes.values())
        # The packer knows of its own cloth that it is seen from both sides. How far a corner goes up with the
        # street rides along as a fifth number of its colour.
        meshes["cloth"] = meshes.pop("wool")
        for a in meshes.values():
            a["c"] = np.concatenate([a["c"], a.pop("h")[:, None]], 1)
        tools.leave_out_unseen(meshes)
        for a in meshes.values():
            a["c"], a["h"] = a["c"][:, :4], a["c"][:, 4]
        meshes["wool"] = meshes.pop("cloth")
        plain = {name: a["c"].copy() for name, a in meshes.items()}
        tools.shade(meshes, 12 if "--draft" in args else 64)
        for name, a in meshes.items():
            if name in tools.SHINE:
                continue
            # It is dark in under the roof and light by the open side: that is what draws one along the hall.
            share = np.clip((a["c"][:, :3].sum(1) / np.maximum(plain[name][:, :3].sum(1), 1e-6) - 0.15) / 0.85, 0, 1)
            a["c"][:, :3] = plain[name][:, :3] * (0.10 + 0.98 * share ** 1.10)[:, None].astype(np.float32)
        into_one(meshes)
        for name, a in meshes.items():
            weld(a)
            for key, v in a.items():
                made[f"{n}/{name}/{key}"] = v
        made[f"{n}/lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/solids"] = np.array([(*np.pad(np.array(ring).ravel(), (0, 16 - 2 * len(ring)), constant_values=np.nan), low, high, up) for ring, low, high, up in solids], np.float32)
        print("shaded", n, "triangles", count, "->", sum(len(a["i"]) for a in meshes.values()), "corners", sum(len(a["p"]) for a in meshes.values()), {name: len(a["i"]) for name, a in meshes.items()}, flush=True)
    np.savez(out, **made)
    print("packed", out)
