"""Rutor där folk får gå fast de ligger närmare ett hinder än 10 cm.  spalter.py

Bakningen ritar hindren i rutor om 25 cm. Ett som är tunt och lite snett kan falla mellan två rader av rutor, och då går en
väg rakt igenom det: så var det med ett stängsel om 18 cm hos bagarna i bygge 55. gardar.py ser det inte om vägen rundar det
ändå, men provet no_walkable_cell_is_solid (src/city/mod.rs) faller. Ägaren gör hindret minst 26 cm tjockt.

Exporten är gjord i den platta staden. Hinder 106 och 2592 till 2594 finns bara där, så i den klättrande betyder de inget. Vad som
bara den klättrande har, och det exporten saknar, läses ur assets/places/*.tsv och har namnet "ur platserna"."""
from vag import ROT, HAR, ARB
import json, os, sys
import numpy as np
sys.path[:0] = [ROT + "/scripts"]
import bake_navigation as B
os.chdir(ROT)

def away(ring, X, Z):
    """Avståndet till ringen, mindre än 0 inne i den."""
    inside, best = np.zeros(X.shape, bool), np.full(X.shape, np.inf)
    for (ax, az), (bx, bz) in zip(ring, ring[1:] + ring[:1]):
        if az != bz: inside ^= ((az > Z) != (bz > Z)) & (X < (bx - ax) * (Z - az) / (bz - az) + ax)
        long = (bx - ax) ** 2 + (bz - az) ** 2
        t = np.clip(((X - ax) * (bx - ax) + (Z - az) * (bz - az)) / long, 0, 1) if long else 0
        best = np.minimum(best, np.hypot(X - ax - t * (bx - ax), Z - az - t * (bz - az)))
    return np.where(inside, -best, best)

out = B.collision_footprints()
for sub in ("", "terraces/"):
    g = json.load(open(f"{ROT}/assets/world/{sub}navigation.json"))["grid"]; w, h, c = g["w"], g["h"], g["cell_m"]
    walk = np.unpackbits(np.fromfile(f"{ROT}/assets/world/{sub}navigation.bin", np.uint8), count=w * h).reshape(h, w) > 0
    found = []
    for i, ring in [*enumerate(out), *(("ur platserna", ring) for ring in B.not_exported(bool(sub)))]:
        low, high = (((np.array(f(ring, axis=0)) - (g["x0"], g["z0"])) / c).astype(int) for f in (np.min, np.max))
        c0, r0 = np.maximum(low - 1, 0); c1, r1 = np.minimum(high + 2, (w, h))
        if c0 >= c1 or r0 >= r1: continue
        X, Z = np.meshgrid(g["x0"] + (np.arange(c0, c1) + .5) * c, g["z0"] + (np.arange(r0, r1) + .5) * c)
        near = np.where(walk[r0:r1, c0:c1], away([tuple(p) for p in ring], X, Z), np.inf); at = near.argmin()
        if near.flat[at] < 0.10: found.append((i, int((near < 0.10).sum()), round(float(near.flat[at]), 3), (float(X.flat[at]), float(Z.flat[at]))))
    print("==", sub or "platt", len(found), "hinder med gångbara rutor närmare än 10 cm")
    for i, cells, near, at in found: print("   hinder", i, "rutor", cells, "INNE I HINDRET" if near < 0 else "", "närmast", near, "m vid", at)
