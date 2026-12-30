# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "scipy", "shapely"]
# ///
"""Hold the packed fronts of a street against what the tests of src/city/fronts ask of them, without building the game.

    uv run --script scripts/gator/check_pack.py cinder_west_cross [washed]

Says how many triangles there are, how far each stretch reaches (the simple form has to take over 34 m beyond that), whether the
simple form closes the double gables from behind, and with `washed` how far the plaster is from the colour of the house (at most 0.08).
"""
import sys
from pathlib import Path
from struct import unpack_from

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/tally"))
sys.dont_write_bytecode = True
import fronts as F
name = sys.argv[1]; data = (ROOT / f"assets/places/{name}.bin").read_bytes(); assert data[:8] == b"FRONTS04"
mid = np.array(unpack_from("<2f", data, 8)); width, carts, change = unpack_from("<3f", data, 20 - 4); n = unpack_from("<I", data, 28)[0]; at = 32
print(name, len(data), "bytes, middle", mid, "breadth", width, "carts", carts, "changes at", change, "pieces", n)
P = []
for _ in range(n):
    house, other = data[at:at+16].rstrip(b"\0").decode(), data[at+16:at+32].rstrip(b"\0").decode()
    edge, stretch, cities, kind, near, far, *rows = unpack_from("<10I", data, at + 32); at += 72
    m = np.array(unpack_from("<4f", data, at)); at += 16; tabs = []
    for c, w in zip(rows, (4, 6, 7, 5)):
        tabs.append(np.frombuffer(data, "<f4", c * w, at).reshape(-1, w)); at += 4 * c * w
    ms = []
    for k in range(near + far):
        b = data[at:at+8].rstrip(b"\0").decode(); c, i = unpack_from("<2I", data, at + 8); at += 16
        p = np.frombuffer(data, "<f4", c * 3, at).reshape(-1, 3); q = at + c * 12
        nrm = np.frombuffer(data, "i1", c * 4, q).reshape(-1, 4)[:, :3] / 127; q += c * 8 + c * 8
        col = np.frombuffer(data, "u1", c * 4, q).reshape(-1, 4)[:, :3] / 255 * 4; q += c * 4
        ix = np.frombuffer(data, "<u4", i, q).reshape(-1, 3); at = q + i * 4; ms.append((k >= near, b, p, col, ix))
    P.append(dict(house=house, edge=edge, stretch=stretch, cities=cities, kind=kind, mid=m[:2], out=m[2:], panes=tabs[1], tents=tabs[2], storeys=tabs[3], ms=ms))
assert at == len(data), (at, len(data))
for far in (False, True): print("triangles", "far" if far else "near", {c: sum(len(b[4]) for p in P if p["cities"] & c for b in p["ms"] if b[0] == far) for c in (1, 2)})
# The colour of the house.
if len(sys.argv) > 2:
    worst = 0
    for p in P:
        for far, b, _, col, _ in p["ms"]:
            if b == "plaster" and not far and p["kind"] == 0:
                r = col.sum(0) * np.asarray(F.PLASTER, float) / F.city_wash(p["house"]); o = max(abs(r[0] / r[1] - 1), abs(r[2] / r[1] - 1)); worst = max(worst, o)
    print("colour off by", round(worst, 4), "(at most 0.08)")
housed = any(p["kind"] == 0 for p in P); afar = not housed and len({p["stretch"] for p in P}) == 1; st = {}
for p in P:
    if p["kind"] == 0 or not housed: st.setdefault(p["stretch"], []).append(p["mid"])
R = {}
for p in P:
    frm = mid if afar else np.mean(st[p["stretch"]], 0)
    for far, b, q, *_ in p["ms"]:
        w = q[:, [0, 2]] + mid - frm; R.setdefault((p["stretch"], far), []).append((w.min(0), w.max(0), np.linalg.norm(w, axis=1).max()))
for k, v in sorted(R.items()):
    lo, hi, r = np.min([e[0] for e in v], 0), np.max([e[1] for e in v], 0), max(e[2] for e in v); print("  stretch", k, "half its length", round(float((hi - lo).max() / 2), 1), "farthest", round(float(r), 1))
# The simple form is no smaller than 0.8 of the near one, for each stretch and each way (`the_simple_form_takes_over_where_the_other_ends`).
if housed:
    for k in sorted({p["stretch"] for p in P}):
        size = []
        for far in (False, True):
            q = np.concatenate([b[2] for p in P if p["stretch"] == k and p["cities"] & 1 for b in p["ms"] if b[0] == far]); size.append(q.max(0) - q.min(0))
        print("  size of stretch", k, "near", np.round(size[0], 2), "far", np.round(size[1], 2), "share", np.round(size[1] / size[0], 3), "OK" if (size[1] >= .8 * size[0]).all() else "WRONG")
# What is low and farther out than a hand has to stop a body (`what_stands_on_the_street_stops_a_body`). Here only what is told of nothing.
FLAT, CLEAR = 0.165, 2.6
sys.path.insert(0, str(ROOT / "scripts/terrain"))
if housed and not (ROOT / f"assets/places/{name}.tsv").exists():
    import json
    import make_city_ground as terrain
    field = terrain.Ground(terrain.OUT, (726, 832), (-368.0, -484.0))
    lifts = {l.split("\t")[0]: float(l.split("\t")[1]) for l in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:]}
    plan = {b["id"]: b for b in json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())["buildings"]}
    for p in P:
        if p["kind"] != 4:
            continue
        ring = np.array(plan[p["house"]]["polygon"], float); half = np.linalg.norm(ring[(p["edge"] + 1) % len(ring)] - ring[p["edge"]]) / 2; on = np.array((-p["out"][1], p["out"][0]))
        q = np.concatenate([b[2] for b in p["ms"] if not b[0]]).astype(float); at = q[:, [0, 2]] + mid; w = at - p["mid"]; al, ou = w @ on, w @ p["out"]
        flat = np.where(ou < 0, np.abs(al) < half + FLAT, ou < FLAT)
        for city in (1, 2):
            if p["cities"] & city:
                over = q[:, 1] - (np.array(field.heights([tuple(e) for e in at])) - lifts[p["house"]] if city == 2 else 0.0); bad = ~flat & (over <= CLEAR - 0.02)
                print("  stands at", p["house"], "in", "level" if city == 1 else "terraces", "low and out:", int(bad.sum()), *([f"along {al[bad].min():.2f} to {al[bad].max():.2f}, out {ou[bad].max():.4f}, high {q[bad, 1].min():.2f} to {q[bad, 1].max():.2f}"] if bad.any() else []))
# The gables from behind, as in `no_sky_comes_through_the_gables_from_behind`.
def hidden(p, far, over, backs):
    S = set(); on = np.array((-p["out"][1], p["out"][0]))
    for f, b, q, _, ix in p["ms"]:
        if f != far: continue
        w = q[:, [0, 2]] + mid - p["mid"]; al, ou = w @ on, w @ p["out"]
        for t in ix:
            if not backs and b == "tile" and max(abs(ou[t[0]] - ou[t[1]]), abs(ou[t[0]] - ou[t[2]])) < .01: continue
            a, c, d = (np.array((al[k], q[k, 1])) / .25 for k in t); X = lambda u, v: u[0] * v[1] - u[1] * v[0]
            if X(c - a, d - a) <= 1e-6: continue
            lo, hi = np.ceil(np.min((a, c, d), 0)).astype(int), np.floor(np.max((a, c, d), 0)).astype(int)
            for x in range(lo[0], hi[0] + 1):
                for y in range(lo[1], hi[1] + 1):
                    e = np.array((x, y), float)
                    if y * .25 > over and all(X(v - u, e - u) >= 0 for u, v in ((a, c), (c, d), (d, a))): S.add((x, y))
    return S
for on_sign in (1,):
    for p in P:
        g = [t for t in p["tents"] if t[6] > 0]
        if p["kind"] or len(g) < 2: continue
        over = max(t[5] - t[6] * max(t[1] - t[2], t[2] - t[0]) for t in g) + .3
        near = hidden(p, False, over, True); a, b = (len(near - hidden(p, True, over, k)) for k in (True, False))
        print("  gables", p["house"], len(near), "open", a, "without backs", b, "OK" if len(near) > 20 and a * 10 <= len(near) and b * 10 > 8 * len(near) else "WRONG")
