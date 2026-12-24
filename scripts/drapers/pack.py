"""Shade the corners of the Draper's Reach and pack it.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/drapers/pack.py -- OUT.npz [--draft] [--only 3,5]
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402


def borrowed():
    """The packer of the Wickmarket, who has the same name. It finds the form of this place."""
    spec = importlib.util.spec_from_file_location("wickmarket_pack", HERE.parent / "wickmarket/pack.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:]
    only = [int(n) for n in args[args.index("--only") + 1].split(",")] if "--only" in args else None
    out = Path(args[0])
    tools = borrowed()
    tools.REACH = 6.5
    made = dict(np.load(out, allow_pickle=False)) if only and out.exists() else {}
    for n, (meshes, solids, lights, flues) in form.build(only).items():
        made = {key: v for key, v in made.items() if not key.startswith(f"{n}/")}
        plain = {name: a["c"].copy() for name, a in meshes.items()}
        tools.shade(meshes, 12 if "--draft" in args else 64)
        for name, a in meshes.items():
            if name in tools.SHINE:
                continue
            # What the light does again after it has met a wall or the street, which is a good deal in a
            # room that is open along one side.
            share = np.clip((a["c"][:, :3].sum(1) / np.maximum(plain[name][:, :3].sum(1), 1e-6) - 0.15) / 0.85, 0, 1)
            a["c"][:, :3] = plain[name][:, :3] * (0.22 + 0.78 * share ** 0.80)[:, None].astype(np.float32)
        for name, a in meshes.items():
            for key, v in a.items():
                made[f"{n}/{name}/{key}"] = v
        made[f"{n}/lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/solids"] = np.array([(*np.pad(np.array(ring).ravel(), (0, 16 - 2 * len(ring)), constant_values=np.nan), low, high, up) for ring, low, high, up in solids], np.float32)
        print("shaded", n, sum(len(a["i"]) for a in meshes.values()), flush=True)
    np.savez(out, **made)
    print("packed", out)
