"""Fria platser att se muren från: kamera.py KANT LÄNGS [ute]  ger x,z,yaw för de bästa."""
import importlib.util, json, sys, numpy as np
from math import atan2, degrees
from pathlib import Path; WT = str(Path(__file__).resolve().parents[3]); sys.dont_write_bytecode = True; sys.path.insert(0, WT + "/scripts/wall")
import wall_plan as P
B = [np.array(b["polygon"], float) for b in json.load(open(WT + "/lore/places/ombreval_buildings.json"))["buildings"]]
A = np.concatenate(B); E = np.concatenate([np.roll(b, -1, 0) for b in B]) - A
def inside(p):
    for b in B:
        o = False
        for a, c in zip(b, np.roll(b, -1, 0)):
            if (a[1] > p[1]) != (c[1] > p[1]) and p[0] < (c[0] - a[0]) * (p[1] - a[1]) / (c[1] - a[1]) + a[0]: o = not o
        if o: return True
def wall(p):
    t = np.clip(((p - A) * E).sum(1) / (E * E).sum(1), 0, 1); return np.hypot(*(A + E * t[:, None] - p).T).min()
def clear(p, q):
    d = q - p; den = d[0] * E[:, 1] - d[1] * E[:, 0]; den = np.where(abs(den) < 1e-9, 1e-9, den); w = A - p
    t = (w[:, 0] * E[:, 1] - w[:, 1] * E[:, 0]) / den; u = (w[:, 0] * d[1] - w[:, 1] * d[0]) / den
    return not np.any((t > .001) & (t < .97) & (u >= 0) & (u <= 1))
e, s = int(sys.argv[1]), float(sys.argv[2]); a, d, long, n = P.side(e); n = -n if len(sys.argv) > 3 else n; goal = a + d * s + n * 1.7; best = []
for off in np.arange(8, 24, 1.0):
    for lat in np.arange(-14, 14.1, 1.0):
        p = a + d * (s + lat) + n * (1.6 + off)
        if inside(p) or wall(p) < 1.6 or not all(clear(p, goal + d * k) for k in (-6, 0, 6)): continue
        best.append((abs(off - 13) + abs(abs(lat) - 6) * .7, off, lat, p))
for q, off, lat, p in sorted(best, key=lambda b: b[0])[:4]:
    v = goal - p; print(f"kant {e} längs {s}: {p[0]:.1f},{p[1]:.1f} yaw {degrees(atan2(-v[0], -v[1])):.0f}  avstånd {off:.0f} sidled {lat:.0f}")
if not best: print("ingen", e, s)
