"""Vägar i den gamla klättrande staden som är längre i den nya fast marken är öppen.  tappade.py GAMMAL NY (mappar med navigation.json)"""
from vag import ROT, HAR, ARB
import json, math, sys, numpy as np
from collections import defaultdict
from pathlib import Path
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
sys.path.insert(0, HAR)
import io, contextlib
with contextlib.redirect_stdout(io.StringIO()): from coswald import load, way
a, b = map(Path, sys.argv[1:3]); (da, ga, Ba), (db, gb, Bb) = load(a), load(b)
def graph(d): P = np.array(d["nodes"]); e = np.array([(p, q) for p, q, _ in d["edges"]]); w = np.hypot(*(P[e[:, 0]] - P[e[:, 1]]).T); return P, coo_matrix((w, (e[:, 0], e[:, 1])), (len(P),) * 2).tocsr()
PA, GA = graph(da); PB, GB = graph(db); near = defaultdict(list)
for p, q, _ in da["edges"]: near[p].append(q); near[q].append(p)
here = {(round(x, 2), round(z, 2)): k for k, (x, z) in enumerate(PB)}; at = lambda n: here.get((round(PA[n][0], 2), round(PA[n][1], 2)))
ends = [n for n in near if len(near[n]) != 2]; seen, rows, lost = set(), [], 0
for s in ends:
    for q in near[s]:
        c = [s, q]
        while len(near[c[-1]]) == 2: c.append(next(v for v in near[c[-1]] if v != c[-2]) if near[c[-1]][0] != near[c[-1]][1] else c[-2])
        k = (min(c[0], c[-1]), max(c[0], c[-1]), round(sum(math.dist(PA[u], PA[v]) for u, v in zip(c, c[1:])), 2))
        if k in seen: continue
        seen.add(k); rows.append((c, k[2]))
u = sorted({at(c[0]) for c, _ in rows if at(c[0]) is not None}); D = dijkstra(GB, directed=False, indices=u); row = {n: i for i, n in enumerate(u)}; gone = 0; out = []
for c, L in rows:
    x, y = at(c[0]), at(c[-1])
    if x is None or y is None: gone += 1; continue
    N = D[row[x], y]
    if N > L + 3: out.append((N - L, L, N, c))
print("== kedjor vars ena ände är borta")
def line_open(c): return all(Bb[int((z - gb["z0"]) / .25), int((x - gb["x0"]) / .25)] for i in range(len(c) - 1) for t in np.linspace(0, 1, 30) for x, z in [PA[c[i]] * (1 - t) + PA[c[i + 1]] * t])
for c, L in rows:
    if at(c[0]) is not None and at(c[-1]) is not None: continue
    print(f"  {L:6.1f} m, {'ÖPPEN' if line_open(c) else 'stängd'}", tuple(map(float, np.round(PA[c[0]], 2))), "finns" if at(c[0]) is not None else "BORTA", tuple(map(float, np.round(PA[c[-1]], 2))), "finns" if at(c[-1]) is not None else "BORTA")
pins = sorted({d["node"] for d in da["doors"]} | {d["node"] for d in da["places"]}); DA = dijkstra(GA, directed=False, indices=pins); DB = dijkstra(GB, directed=False, indices=pins); X = DA[:, pins]; Y = DB[:, pins]
diff = Y - X; print("dörr till dörr och plats:", len(pins), "punkter; par", (len(pins) * (len(pins) - 1)) // 2, "| längre >10 m:", int((diff > 10).sum() / 2), ">30:", int((diff > 30).sum() / 2), "största", float(diff.max()), "| kortare >10:", int((diff < -10).sum() / 2), "| medel", round(float(X[X > 0].mean()), 2), "->", round(float(Y[Y > 0].mean()), 2))
near_ = (X < 120) & (diff > 10); name = {d["node"]: d["building"] for d in da["doors"]} | {d["node"]: d["name"] for d in da["places"]}
for i, j in sorted(zip(*np.nonzero(np.triu(near_))), key=lambda v: -diff[v[0], v[1]])[:22]: print("   ", name[pins[i]], "-", name[pins[j]], round(float(X[i, j])), "->", round(float(Y[i, j])))
print(len(rows), "kedjor i den gamla,", gone, "med en ände som är borta,", len(out), "mer än 3 m längre nu")
for m, L, N, c in sorted(out, key=lambda r: -r[0])[:40]:
    p, q = tuple(PA[c[0]]), tuple(PA[c[-1]]); lo = [min(p[k], q[k]) - 40 for k in (0, 1)]; hi = [max(p[k], q[k]) + 40 for k in (0, 1)]
    run, _ = way(gb, Bb, p, q, (*lo, *hi)); open_ = all(Bb[int((z - gb["z0"]) / .25), int((x - gb["x0"]) / .25)] for i in range(len(c) - 1) for t in np.linspace(0, 1, 30) for x, z in [PA[c[i]] * (1 - t) + PA[c[i + 1]] * t])
    print(f"{L:6.1f} -> {N:6.1f} m, cellerna {run and round(run, 1)}, gamla linjen {'ÖPPEN' if open_ else 'stängd'}", tuple(map(float, np.round(p, 2))), tuple(map(float, np.round(q, 2))))
