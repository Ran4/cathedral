# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "scipy", "shapely"]
# ///
"""Let what stands before the walls of a street reach the ground that one sees.

    uv run scripts/tally/feet.py [--check] river_west_lane cinder_row

The builders set things on the ground of the plan. The game lays the cobbles of a street a little over that and the bare
earth beside it a little under (`STREET_Y` and `GROUND_Y` in `src/city/gator.rs`), so a cask by a wall hung some
centimetres over the earth. This takes the lowest corners of all that hangs so down into the ground, in the packed file, and
leaves everything else in it as it is, to the byte. So a cask is that much longer at its foot. Run it after `pack.py` on a
street without banks; a second run finds nothing. What rests on something else is left alone, and so is what no
solid reaches down to. With `--check` it only says what it finds.
"""
import sys
from pathlib import Path
from struct import unpack_from

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "terrain")]
sys.dont_write_bytecode = True

import make_city_ground as terrain  # noqa: E402
import parish  # noqa: E402
import streets  # noqa: E402

ROOT = HERE.parents[1]
LEVEL, TERRACES = 1, 2
# What hangs lower than the first is no gap that one sees, and higher than the second it hangs on something.
GAP, DEEP = (0.012, 0.10), 0.01


def pieces(data):
    """The house of each piece, its cities, and its near meshes, as places in the file and as numbers."""
    at = 32
    for _ in range(unpack_from("<I", data, 28)[0]):
        house = bytes(data[at:at + 16]).rstrip(b"\0").decode()
        _, _, cities, _, near, far, *rows = unpack_from("<10I", data, at + 32)
        at += 32 + 40 + 16 + 4 * sum(count * wide for count, wide in zip(rows, (4, 6, 7, 5)))
        meshes = []
        for n in range(near + far):
            corners, indices = unpack_from("<2I", data, at + 8)
            if n < near:
                p = np.frombuffer(data, "<f4", corners * 3, at + 16).reshape(-1, 3)
                i = np.frombuffer(data, "<u4", indices, at + 16 + 32 * corners).reshape(-1, 3)
                meshes.append((at + 16, p, i))
            at += 16 + 32 * corners + 4 * indices
        yield house, cities, meshes


def parts(p, i):
    """The corners of each loose part of a mesh."""
    places, again = np.unique(np.round(p.astype(float), 3), axis=0, return_inverse=True)
    faces, mark = again.ravel()[i], np.arange(len(places))
    while True:
        low, new = mark[faces].min(1), mark.copy()
        for k in range(3):
            np.minimum.at(new, faces[:, k], low)
        new = new[new]
        if (new == mark).all():
            break
        mark = new
    mark = mark[again.ravel()]
    order = np.argsort(mark, kind="stable")
    return np.split(order, np.flatnonzero(np.diff(mark[order])) + 1)


def main(name, check):
    if streets.STREETS[name].bank > 0.03:
        print(f"{name}: left as it is, for it has banks of its own")
        return
    file = ROOT / f"assets/places/{name}.bin"
    data = bytearray(file.read_bytes())
    if data[:8] != b"FRONTS04":
        raise SystemExit(f"{file.name} is no street")
    middle = np.array(unpack_from("<2f", data, 8), float)
    lifts = {line.split("\t")[0]: float(line.split("\t")[1]) for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:]}
    field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
    told = file.with_suffix(".tsv")
    solids = [row.split("\t") for row in told.read_text().splitlines() if row.startswith("thing\t")] if told.exists() else []
    all_, found, left = list(pieces(data)), 0, 0
    for house, cities, meshes in all_:
        if cities not in (LEVEL, TERRACES):
            # What both cities have hangs over the street.
            continue
        lift = lifts[house] if cities == TERRACES else 0.0

        def ground(q):
            at = q[:, [0, 2]].astype(float) + middle
            seen = np.array([min(parish.laid(round(x * 4) / 4 + a, round(z * 4) / 4 + b) for a in (-0.25, 0.25) for b in (-0.25, 0.25)) for x, z in at])
            return seen + (np.array(field.heights([tuple(e) for e in at])) - lift if cities == TERRACES else 0.0)

        lows = [float(row[3]) for row in solids if row[1] == house and int(row[2]) & cities]
        here = [(start, p, part) for start, p, i in meshes for part in parts(p, i)]
        near = [p[part] for other, has, more in all_ if other == house and has & cities for _, p, i in more for part in parts(p, i)]
        low, high = np.array([q.min(0) for q in near]), np.array([q.max(0) for q in near])
        for start, p, part in here:
            q = p[part]
            foot = q[:, 1].min()
            under = part[q[:, 1] < foot + 0.015]
            to = ground(p[under])
            gap = (p[under, 1] - to).min()
            if not GAP[0] < gap < GAP[1]:
                continue
            touches = ((low <= q.max(0) + 0.012) & (high >= q.min(0) - 0.012)).all(1)
            if (low[touches, 1] < foot - 0.004).any():
                continue
            if lows and min(lows) > (to - DEEP).min():
                left += 1
                continue
            found += 1
            if not check:
                for k, y in zip(under, to - DEEP):
                    data[start + 12 * k + 4:start + 12 * k + 8] = np.float32(min(y, p[k, 1])).tobytes()
    print(f"{name}: {found} parts hung over the ground", "and stand on it now" if found and not check else "", f"{left} left, for their solids end higher" if left else "")
    if found and not check:
        file.write_bytes(data)


if __name__ == "__main__":
    for name_ in [word for word in sys.argv[1:] if word != "--check"]:
        main(name_, "--check" in sys.argv)
