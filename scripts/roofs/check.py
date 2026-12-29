# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Try the roofs of assets/places/roofs.tsv against the rules, as src/city/roofs/tests.rs does, and count their triangles.

    uv run --script scripts/roofs/check.py [ID ...]
"""
import sys
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE), str(HERE.parent / "gator")]
import city  # noqa: E402
import form  # noqa: E402

GAUNT = "named_gaunt_house"


def faces(pieces):
    out = [(p["points"][0], p["points"][i - 1], p["points"][i]) for p in pieces for i in range(2, len(p["points"]))]
    return np.array(out, float).reshape(-1, 3, 3)


def top(t, at):
    """The topmost of the faces over each place, or -inf."""
    a, b, c = (t[:, k][:, None, [0, 2]] for k in range(3))
    ab, ac, ap = b - a, c - a, at[None] - a
    cross = lambda p, q: p[..., 0] * q[..., 1] - p[..., 1] * q[..., 0]
    area = cross(ab, ac)
    with np.errstate(divide="ignore", invalid="ignore"):
        v, w = cross(ap, ac) / area, cross(ab, ap) / area
    inside = (np.abs(area) > 1e-6) & (v >= -1e-4) & (w >= -1e-4) & (v + w <= 1 + 1e-4)
    y = t[:, 0, 1][:, None] + (t[:, 1, 1] - t[:, 0, 1])[:, None] * v + (t[:, 2, 1] - t[:, 0, 1])[:, None] * w
    return np.where(inside, y, -np.inf).max(0)


def edges(ring):
    p = np.array(ring, float)
    q = np.roll(p, -1, 0)
    turn = np.sign(np.sum(p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]))
    way = (q - p) / np.hypot(*(q - p).T)[:, None]
    return p, way, np.column_stack([way[:, 1], -way[:, 0]]) * turn, np.hypot(*(q - p).T)


def outside(ring, at):
    p, _, out, _ = edges(ring)
    return np.max([(at - a) @ o for a, o in zip(p, out)], 0)


def main():
    wrong, kinds, seen, rain_off, places = defaultdict(list), Counter(), Counter(), 0, 0
    size = defaultdict(Counter)
    ids = sys.argv[1:] or list(city.table())
    for i in ids:
        house = city.HOUSES[i]
        ring, eave = city.outline(house)
        k, old = city.roof(house, ring, eave), city.roof(house, ring, eave, True)
        rise = form.rise_of(ring) if i != GAUNT else 0.08
        kind = "ordinary" if i.startswith("omb_") else i if i in ("named_bonded_warehouse", "named_toll_house", GAUNT) else "named"
        size[kind].update(houses=1, before=city.count(old), near=city.count(k), far=city.count(k, True))
        flues = [(r.at(float(w[1]), 1, 0) + (0, 1.5, 0))[[0, 2]] for r, lines in zip(k.roofs, split(i)) for w in lines if w[0] == "stack"]
        points = np.concatenate([p["points"] for p in k.pieces])
        of = np.concatenate([[p["of"]] * len(p["points"]) for p in k.pieces])
        stack = np.zeros(len(points), bool)
        for f in flues:
            stack |= np.hypot(*(points[:, [0, 2]] - f).T) < 1.2
        y = points[:, 1] - eave
        if y[~stack].max() > rise + 0.095:
            wrong["roof too high"].append((i, round(float(y[~stack].max() - rise), 3)))
        if stack.any() and y.max() > (rise if i != GAUNT else 0) + 1.40:
            wrong["chimney too high"].append((i, round(float(y.max() - rise), 3)))
        far = outside(ring, points[:, [0, 2]]) if i != GAUNT else np.full(len(points), -1.0)
        # A house that is not square has its old eaves a little further out at a corner.
        most = max(form.EAVES, outside(ring, np.concatenate([p["points"] for p in old.pieces])[:, [0, 2]]).max()) if i != GAUNT else 0
        if far[of != "oak"].max() > most + 0.05:
            wrong["reaches out"].append((i, round(float(far[of != "oak"].max()), 3)))
        beams = points[(of == "oak") & (far > form.EAVES)][:, [0, 2]]
        for j, m in city.MIDDLE.items():
            if len(beams) and j != i and np.hypot(*(m - city.MIDDLE[i])) < 60 and (outside(city.HOUSES[j]["polygon"], beams) < 0).any() and city.town.convex([tuple(q) for q in city.HOUSES[j]["polygon"]]):
                wrong["beam in a neighbour"].append((i, j))
        for p in k.pieces:
            for a, b, c in faces([p]):
                n = np.cross(b - a, c - a)
                if np.linalg.norm(n) < 1e-6 or n @ p["normals"][0] / np.linalg.norm(n) < 0.9:
                    wrong["face turned or empty"].append((i, p["of"], round(float(np.linalg.norm(n)), 5)))
        # Holes, and where the rain ends.
        low, high = np.min(ring, 0), np.max(ring, 0)
        grid = np.stack(np.meshgrid(np.arange(low[0] + 0.35, high[0], 0.7), np.arange(low[1] + 0.35, high[1], 0.7)), -1).reshape(-1, 2)
        if i == GAUNT:
            grid = grid[((grid[:, 0] > -157.3) | (grid[:, 1] < -6.5) | (grid[:, 1] > 26.6)) & (grid[:, 0] > -166.3) & (grid[:, 0] < -122.3) & (grid[:, 1] > -15.4) & (grid[:, 1] < 31.6)]
        else:
            grid = grid[outside(ring, grid) < -0.05]
        # Not where a chimney is.
        tiles = [p for p in k.pieces if p["of"] == "roof"]
        drawn = top(faces(tiles), grid) - eave
        if np.isinf(drawn).any():
            wrong["open to the sky"].append((i, int(np.isinf(drawn).sum()), grid[np.isinf(drawn)][0].round(2).tolist()))
        rain = np.array([k.top(q) if k.top(q) is not None else -99.0 for q in grid[:: 1 if len(ids) < 50 else 3]]) + (k.roofs[0].eave - eave)
        # The round tiles along a ridge and a hip stand over the others.
        off = np.abs(rain - drawn[:: 1 if len(ids) < 50 else 3]) > 0.2
        rain_off += off.sum()
        places += len(off)
        if off.mean() > 0.03:
            wrong["rain off"].append((i, int(off.sum()), len(off), grid[:: 1 if len(ids) < 50 else 3][off][0].round(2).tolist(), float(rain[off][0].round(2)), float(drawn[:: 1 if len(ids) < 50 else 3][off][0].round(2))))
        # No tile is lower than the head of the wall, or than the beam on it that stands 13 cm out and ends 13 cm lower.
        p, way, out, long = edges(ring)
        every = faces([p for p in k.pieces if p["of"] == "roof"])
        for e in range(len(p)) if i != GAUNT else ():
            along = np.concatenate([np.linspace(0, long[e], 60), [0.1, long[e] - 0.1]])[:, None]
            for far, low in ((0.0, 0.0001), (0.13, 0.13)):
                over = top(every, p[e] + way[e] * along + out[e] * far) - eave + low
                if far == 0 and np.isinf(over).any() or over[~np.isinf(over)].min(initial=1) < 0:
                    wrong["timber through the tiles"].append((i, e, far, round(float(over.min()), 4)))
        # Behind a front the roof is as it was.
        for e in city.FRONTS.get(i, ()):
            for deep in (0.1, 0.5, 1.0, 1.4):
                at = p[e] + way[e] * np.arange(0.7, long[e], 0.7)[:, None] - out[e] * deep
                was = top(faces([q for q in old.pieces if q["of"] == "roof"]), at) - eave
                now = np.array([k.top(q) if k.top(q) is not None else -99.0 for q in at])
                gap = was - now
                if np.max(np.where(gap > 0, gap - 0.14, -gap)) > 0.01:
                    wrong["behind a front"].append((i, e, deep, round(float(np.abs(gap).max()), 2)))
                    break
        for lines in split(i):
            for w in lines:
                if w[0] in ("gabled", "shed", "gable"):
                    seen[w[0] + " " + w[-1]] += 1
                elif w[0] in ("stack", "patch"):
                    seen[w[0]] += 1
    for kind, c in size.items():
        print(kind, dict(c))
    print(dict(seen))
    print(f"the rain is off at {rain_off} of {places} places")
    for name, all_ in wrong.items():
        print("WRONG", name, len(all_), all_[:12])
    print("all right" if not wrong else f"{len(wrong)} rules broken")


def split(i):
    """The lines of a house, roof by roof."""
    out = []
    for line in city.table()[i]:
        if line[0] in ("roof", "sunk"):
            out.append([])
        else:
            out[-1].append(line)
    return out


if __name__ == "__main__":
    main()
