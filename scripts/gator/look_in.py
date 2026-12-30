# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Does one look into the houses of a street through the hole that its fronts leave in the wall? Rays from the middle of the street
through every window and hatch, against the front as it is made now (not as it is packed).

    uv run --script scripts/gator/look_in.py cinder_west_cross

The first number is what gets as far as the wall, which an open hatch may. The second is what gets 1.6 m in, and has to be 0.
"""
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/tally"))
sys.dont_write_bytecode = True
import fronts, streets
name = sys.argv[1]; street = streets.STREETS[name]; made = fronts.build(street); mid = np.array(street.middle, float)
def local(h, p):
    s = h.side; o = np.asarray(s.o, float); q = p.astype(float)
    return np.stack([(q - o) @ np.asarray(s.along, float), q[:, 1], (q - o) @ np.asarray(s.out, float)], 1)
by = {}
for m in made:
    h, cities, a = m[:3]; by.setdefault((h.id, getattr(h, "edge", 0)), []).append(m)
for key, ms in by.items():
    h = next((m[0] for m in ms if m[0].storeys), None)
    if h is None: continue
    tris = []
    for m in ms:
        if m[1] == 2: continue
        for n, b in m[2].items():
            if len(b["i"]): tris.append(local(h, b["p"])[np.asarray(b["i"]).reshape(-1, 3)])
    for u, f, w, t, d, *_ in h.panes:
        a, b, c, e = (u - w/2, f, d), (u + w/2, f, d), (u + w/2, f + t, d), (u - w/2, f + t, d); tris.append(np.array([(a, b, c), (a, c, e)], float))
    T = np.concatenate(tris); rows = h.storeys
    left, right = min(min(r[0], r[1]) for r in rows) + .06, max(max(r[0], r[1]) for r in rows) - .06; foot = max(min(q[2] for q in rows if q[0] == r[0]) for r in rows); top = max(r[3] for r in rows)
    v0, e1, e2 = T[:, 0], T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]; bad = {0.0: 0, -1.6: 0}; where = []
    for gx in np.linspace(left + .02, right - .02, 30):
        for gy in np.linspace(foot + .03, top - .05, 26):
            for side in (-9., -4., 0., 4., 9.):
                eye = np.array((gx + side, 1.6, 7.0)); at = np.array((gx, gy, 0.0)); way = at - eye
                P = np.cross(way, e2); det = (e1 * P).sum(1); ok = np.abs(det) > 1e-9; inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
                S = eye - v0; u_ = (S * P).sum(1) * inv; Q = np.cross(S, e1); v_ = (Q @ way) * inv; r = (e2 * Q).sum(1) * inv
                hit = ok & (u_ >= -1e-6) & (v_ >= -1e-6) & (u_ + v_ <= 1 + 1e-6) & (r > 0)
                for deep in bad:
                    if not (hit & (r < (7.0 - deep) / 7.0)).any():
                        bad[deep] += 1
                        if deep < 0: where.append((round(gx, 2), round(gy, 2), side))
    if where:
        W_ = np.array(where); print("   u", W_[:, 0].min(), W_[:, 0].max(), "y", W_[:, 1].min(), W_[:, 1].max(), "hole", np.round((left, right, foot, top), 2), "parts", [(round(p.a, 2), round(p.b, 2)) for p in h.parts], "rows", [tuple(np.round(r, 2)) for r in rows])
    print(key, "to the wall", bad[0.0], "1.6 m in", bad[-1.6], where[:4])
