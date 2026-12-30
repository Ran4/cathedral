"""Taket över vaktgången: inga smala springor där himlen blinkar, och hela hål där en bräda är borta. prova_tak.py"""
import sys
from pathlib import Path
import numpy as np
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import wall_build as b, wall_plan as p
fel = hål = 0
for q in (q for q in p.pieces() if q.edge == 2):
    a = b.made(b.near(q))["oak"]; o, d, _, n = p.side(2)
    T = a["p"][a["i"].astype(int)].astype(float)
    way = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]); way /= np.linalg.norm(way, axis=1)[:, None]
    U, V = (T[:, :, [0, 2]] - o) @ d, (T[:, :, [0, 2]] - o) @ n
    # Undersidorna: de lutar som taket, är så långa som en bräda och bredare än en takbjälke.
    long = np.ptp(V, axis=1) > 2
    under, rafters = (way[:, 1] < -0.75) & (way[:, 1] > -0.9) & long & (np.ptp(U, axis=1) > 0.14), long & (np.ptp(U, axis=1) < 0.14)
    for side in (-1, 1):
        s = under & (np.sign(V.mean(1)) == side)
        spans = sorted({(round(u.min(), 4), round(u.max(), 4)) for u in U[s]})
        end = q.u0
        for u0, u1 in spans:
            if u0 > end + 1e-3:
                print(q.name, side, "öppet", round(u0 - end, 3), "m vid", round(end, 1)); hål += 1; fel += u0 - end < 0.15
                fel += bool(((U[rafters].min(1) < u0) & (U[rafters].max(1) > end) & (np.sign(V[rafters].mean(1)) == side)).any())
            end = max(end, u1)
        # Den sista brädan i en bit kan vara smalare än en takbjälke, och räknas då inte ovan.
        if end < q.u1 - 1e-3:
            smal = [(u0, u1) for u0, u1 in {(round(u.min(), 4), round(u.max(), 4)) for u in U[(way[:, 1] < -0.75) & (way[:, 1] > -0.9) & long & (np.sign(V.mean(1)) == side)]} if u0 <= end + 1e-3 and u1 >= q.u1 - 1e-3]
            print(q.name, side, "sista brädan", smal); fel += not smal
        # Allt i ett plan: annars ser man himlen snett mellan två brädor.
        h = T[s][:, :, 1]; v = np.abs(V[s]); f = np.polyfit(v.ravel(), h.ravel(), 1); av = np.abs(np.polyval(f, v) - h).max()
        # Och varje bräda når från nocken till takfoten: en strimma vid nocken syns snett underifrån.
        kort = [k for k in spans if v[[(round(u.min(), 4), round(u.max(), 4)) == k for u in U[s]]].min() > 0.002 or v[[(round(u.min(), 4), round(u.max(), 4)) == k for u in U[s]]].max() < 2.69]
        fel += len(kort)
        print(q.name, side, "korta brädor", len(kort), "brädor", len(spans), "avvikelse från planet", round(float(av), 4)); fel += av > 0.002
print("hål", hål, "FEL", int(fel))
