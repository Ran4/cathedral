"""Shade the corners of Tanners' Slip and pack it, as it is near by and as it is from afar.

    DRAPERS_GROUND=FILE.npz blender --background --threads 2 --python scripts/tanners/pack.py -- OUT.npz --site tanners [--draft] [--only S1,E2]

The work is that of the Draper's Reach. The meshes from afar have names that begin with `~`. With `--only` the other houses
stay in the file as they were.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import form  # noqa: E402

spec = importlib.util.spec_from_file_location("drapers_pack", HERE.parent / "drapers/pack.py")
kit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kit)
# The posts of a wall have corners only at their ends, where they meet the beams, and are not as dark as that between.
kit.AWAY["oak"] = 0.16

ARGS = sys.argv[sys.argv.index("--") + 1:]


def finish(tools, meshes, rays):
    """Leave out what nobody sees, shade the rest, and give each corner one place."""
    for a in meshes.values():
        a["c"] = np.concatenate([a["c"], a.pop("h")[:, None]], 1)
    # The packer knows of its own cloth that it is seen from both sides.
    meshes = {("cloth" if name == "wool" else name): a for name, a in meshes.items()}
    tools.leave_out_unseen(meshes)
    meshes = {("wool" if name == "cloth" else name): a for name, a in meshes.items() if len(a["i"])}
    kit.shade(tools, meshes, {}, rays)
    for a in meshes.values():
        a["c"], a["h"] = a["c"][:, :4], a["c"][:, 4]
    kit.into_one(meshes)
    for a in meshes.values():
        kit.weld(a)
    return meshes


if __name__ == "__main__":
    only = ARGS[ARGS.index("--only") + 1].split(",") if "--only" in ARGS else None
    out = Path(ARGS[0])
    tools = kit.borrowed()
    made = dict(np.load(out, allow_pickle=False)) if only and out.exists() else {}
    near, afar = form.build(only), form.build(only, afar=True)
    total = [0, 0]
    for n, (meshes, solids, lights, _) in near.items():
        made = {key: v for key, v in made.items() if not key.startswith(f"{n}/")}
        for k, (mark, all_) in enumerate((("", meshes), ("~", afar[n][0]))):
            done = finish(tools, all_, 12 if "--draft" in ARGS else 64)
            total[k] += sum(len(a["i"]) for a in done.values())
            print("shaded", n, mark, {name: len(a["i"]) for name, a in done.items()}, flush=True)
            for name, a in done.items():
                for key, v in a.items():
                    made[f"{n}/{mark}{name}/{key}"] = v
        made[f"{n}/lights"] = np.array(lights, np.float32).reshape(-1, 6)
        made[f"{n}/solids"] = np.array([(*np.pad(np.array(ring).ravel(), (0, 16 - 2 * len(ring)), constant_values=np.nan), low, high, up) for ring, low, high, up in solids], np.float32)
    np.savez(out, **made)
    print("packed", out, "near", total[0], "afar", total[1])
