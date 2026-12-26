# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""Write the shaded houses of Tanners' Slip for the game: assets/places/tanners.bin, which src/city/tanners/pack.rs reads.

    DRAPERS_GROUND=FILE.npz uv run scripts/tanners/write.py SHADED.npz [OUT.bin]

First how high the floor of each house is in the city that climbs, and how far off it stands in the level one. The
rest is as for the cloth halls. What is drawn from afar has names that begin with `~`.
"""
import importlib.util
import sys
from pathlib import Path
from struct import pack

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
from blocks import BLOCKS  # noqa: E402

spec = importlib.util.spec_from_file_location("drapers_write", HERE.parent / "drapers/write.py")
kit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kit)

MAGIC = b"TANNERS1"

if __name__ == "__main__":
    made = np.load(sys.argv[1])
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else kit.ROOT / "assets/places/tanners.bin"
    data, total = [MAGIC, pack("<I", len(BLOCKS))], {}
    for n, b in BLOCKS.items():
        assert b.lift > 1, "no ground: DRAPERS_GROUND"
        names = [mark + name for mark in ("", "~") for name in kit.ORDER if f"{n}/{mark}{name}/i" in made.files]
        solids, lights = made[f"{n}/solids"], made[f"{n}/lights"]
        data.append(pack("<3f", b.lift, *b.level))
        data.append(n.encode().ljust(24, b"\0") + pack("<2f4I", *b.place, len(names), len(solids), len(lights), 0))
        for name in names:
            a = {key: made[f"{n}/{name}/{key}"] for key in ("p", "n", "uv", "c", "i", "h")}
            data.append(kit.batch(name, a))
            total[name] = total.get(name, 0) + len(a["i"])
        for row in solids:
            ring = row[:16][~np.isnan(row[:16])]
            data.append(pack("<I3f", len(ring) // 2, *row[16:]) + ring.astype("<f4").tobytes())
        data.append(lights[:, :5].astype("<f4").tobytes())
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(b"".join(data))
    near, afar = (sum(v for name, v in total.items() if name.startswith("~") == far) for far in (False, True))
    print("wrote", out, out.stat().st_size, "bytes,", near, "triangles near,", afar, "from afar", total)
