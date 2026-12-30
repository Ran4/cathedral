"""Läs ett nät och sök kortaste vägen på cellerna, för omvagar.py."""
import json, math, heapq
import numpy as np
def load(p): d = json.load(open(p / "navigation.json")); g = d["grid"]; return d, g, np.unpackbits(np.frombuffer((p / "navigation.bin").read_bytes(), np.uint8))[: g["w"] * g["h"]].reshape(g["h"], g["w"]) > 0
def way(g, B, a, b, box=(150, 60, 275, 175)):
    c = lambda p: (int((p[1] - g["z0"]) / .25), int((p[0] - g["x0"]) / .25)); s, t = c(a), c(b); lo, hi = c((box[0], box[1])), c((box[2], box[3])); D = {s: 0.}; F = {}; q = [(0, s)]; done = set()
    while q:
        f, u = heapq.heappop(q)
        if u in done: continue
        done.add(u)
        if u == t:
            out = [u]
            while out[-1] != s: out.append(F[out[-1]])
            return D[t] * .25, [(round(g["x0"] + (k + .5) * .25, 1), round(g["z0"] + (r + .5) * .25, 1)) for r, k in out[::-1]]
        for dr in (-1, 0, 1):
            for dk in (-1, 0, 1):
                r, k = u[0] + dr, u[1] + dk
                if (dr or dk) and lo[0] <= r <= hi[0] and lo[1] <= k <= hi[1] and B[r, k] and B[u[0], k] and B[r, u[1]]:
                    n = D[u] + math.hypot(dr, dk)
                    if n < D.get((r, k), 1e9): D[r, k] = n; F[r, k] = u; heapq.heappush(q, (n + math.hypot(r - t[0], k - t[1]), (r, k)))
    return None, []
