"""Shade the corners of the gates and pack them for the game.

    blender --background --threads 2 --python scripts/gates/packer.py [-- --draft] [--only wool,harne FILE]

Writes assets/places/gates.bin, which src/city/gates/works.rs and scene.py read. Each part is written as a cloth hall is
(`scripts/drapers/write.py`), so that one reader does for both. `--only` packs some of them into a file of its own, to look at them. The masonry gets its shade without the leaves and the bar, and
these without the masonry, for they move. A grate has it as it stands in the arch, and its feet as they hang under the vault all day.
"""
import importlib.util
import sys
from pathlib import Path
from struct import pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import gatehouse  # noqa: E402
from parts import FEET, LIMESTONE, ROOT  # noqa: E402

OUT = ROOT / "assets/places/gates.bin"
MAGIC = b"GATES001"
ORDER = ("wall", "cut", "stone", "paving", "slate", "tile", "plaster", "oak", "lath", "iron", "dark", "rope", "sack")


def of(name, file):
    spec = importlib.util.spec_from_file_location(name, HERE.parent / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def weld(a):
    """One corner where several faces have the same."""
    row = np.concatenate([np.round(a["p"] * 2000), np.round(a["n"] * 100), np.round(a["uv"] * 4000), np.round(a["c"] * 500)], 1).astype(np.int64)
    _, at, back = np.unique(row, axis=0, return_index=True, return_inverse=True)
    order = np.argsort(at)
    place = np.empty(len(at), int)
    place[order] = np.arange(len(at))
    out = {key: a[key][at[order]] for key in ("p", "n", "uv", "c")}
    i = place[back.reshape(-1)][a["i"].astype(int)]
    out["i"] = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 0] != i[:, 2])].astype(np.uint32)
    return out


def lit(near, far, rays, shade, beside=()):
    """Shade the near form, and give the plain one the light that is on the near one there. It has corners only where it is
    darkest. `beside` is what else stands there and gives shade."""
    given = {m: a["c"][:, :3].copy() for m, a in near.items()}
    shade(near, rays, near=beside)
    light = {m: (a["c"][:, :3] / np.maximum(given[m], 1e-6))[:, 1] for m, a in near.items()}
    for m, a in far.items():
        own = near.get(m)
        if own is None:
            continue
        # A corner of a plain wall speaks for metres of it. The nook where another wall meets it is dark, and would make it all so.
        wide = 3.5 if m in ("wall", "stone") else 1.5
        order = np.argsort(light[m])
        places, ways, shades = own["p"][order], own["n"][order], light[m][order]
        for k, (p, n) in enumerate(zip(a["p"], a["n"])):
            total = np.cumsum(np.exp(-((places - p) ** 2).sum(1) / (2 * wide**2)) * (ways @ n > 0.8))
            # Many of the corners are behind something, so it is not the middle one that one sees.
            a["c"][k, :3] *= shades[np.searchsorted(total, total[-1] * 0.7)] if total[-1] > 1e-6 else 0.7


def hung(gate, near, far, masonry, rays, shade):
    """A grate, that is down at night and up by day."""
    beside, done = [(a["p"], a["i"]) for a in masonry.values()], []
    for up in (0.0, gate.grate[1] - FEET):
        put = [{m: a | {"p": a["p"] + np.array((gate.grate[0], up, 0.0), a["p"].dtype), "c": a["c"].copy()} for m, a in all_.items()} for all_ in (near, far)]
        lit(*put, rays, shade, beside)
        done.append(put)
    for own, down, up in zip((near, far), *done):
        for m, a in own.items():
            a["c"] = np.where(a["p"][:, 1:2] < 1.0, up[m]["c"], down[m]["c"])


if __name__ == "__main__":
    # Both have files of the same names as others here, so they are asked for by their place.
    sys.path.append(str(HERE.parent / "drapers"))
    batch, shade = of("drapers_write", "drapers/write.py").batch, of("tally_pack", "tally/pack.py").shade
    rays = 12 if "--draft" in sys.argv else 64
    records, total, names = [], {}, list(gatehouse.GATES)
    if "--only" in sys.argv:
        only, out = sys.argv[sys.argv.index("--only") + 1 :][:2]
        names, OUT = only.split(","), Path(out)
    for name in names:
        gate = gatehouse.ALL[name].GATE
        for part, meshes in gatehouse.build(name)[0].items():
            near = {m: a for m, a in meshes.items() if not m.startswith("~")}
            far = {m[1:]: a for m, a in meshes.items() if m.startswith("~")}
            if part == "grate":
                hung(gate, near, far, masonry, rays, shade)
            else:
                lit(near, far, rays, shade)
            if part == "stone":
                masonry = near
            stands = gate.middle if part == "stone" else (0.0, 0.0)
            rows = []
            for mark, all_ in (("", near), ("~", far)):
                for m in ORDER:
                    if m in all_:
                        a = weld(all_[m])
                        if m == "wall":
                            a["c"][:, :3] *= LIMESTONE.astype(np.float32)
                        a["h"] = np.zeros(len(a["p"]))
                        rows.append(batch(mark + m, a))
                        key = f"{name} {'afar' if mark else 'near'}"
                        total[key] = total.get(key, 0) + len(a["i"])
                assert not set(all_) - set(ORDER), set(all_)
            flues = gatehouse.flues(name) if part == "stone" else []
            head = f"{name} {part}".encode().ljust(24, b"\0") + pack("<2f4I", *stands, len(rows), 0, 0, len(flues))
            records.append(head + b"".join(rows) + b"".join(pack("<3f", *at) for at in flues))
    OUT.write_bytes(MAGIC + pack("<I", len(records)) + b"".join(records))
    print("packed", OUT.name, OUT.stat().st_size, "bytes", total)
