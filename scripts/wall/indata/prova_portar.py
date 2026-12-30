"""Samma krav som src/city/gates/works/tests.rs, räknade på en packad fil: prova_portar.py FIL PORT [PORT ..]"""
import sys
from math import ceil, pi
from pathlib import Path
from struct import unpack_from as unpack
import numpy as np
WT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path[:0] = [str(WT / "scripts/gates")]
import gatehouse
src = (WT / "scripts/gates/scene.py").read_text()
ns = dict(np=np, unpack=unpack)
exec(src[src.index("def records"):src.index("def crate")], ns)
parts = {name: rows for name, _, rows in ns["records"](Path(sys.argv[1]).read_bytes())}
SPIKES = {"stone": 7.76}
fel = 0
def krav(ok, *text):
    global fel
    if not ok: fel += 1; print("  FEL", *text)
for key in sys.argv[2:]:
    gate = gatehouse.ALL[key].GATE
    HALF = gate.half
    own = {n: r for n, r in parts.items() if n.split()[0] == key}
    near = sum(len(r[5]) for rows in own.values() for r in rows if r[0][0] != "~"); far = sum(len(r[5]) for rows in own.values() for r in rows if r[0][0] == "~")
    print(key, "trianglar", near, far, "hörn", sum(len(r[1]) for rows in own.values() for r in rows), "ljusast", round(max(float(r[4].max()) for rows in own.values() for r in rows), 2))
    krav(8000 <= near <= 30000 and 300 <= far <= 2000, "antal")
    if gate.leaves:
        LONG = HALF - .08
        for name, side in (("south", 1), ("north", -1)):
            for mark in (False, True):
                p = np.concatenate([r[1] for r in own[f"{key} {name}"] if (r[0][0] == "~") == mark and not r[0].endswith(("iron", "lath"))])
                lo, hi = p.min(0), p.max(0); a, b = (lo[2], hi[2]) if side > 0 else (-hi[2], -lo[2])
                krav(abs(a) < .02 and abs(b - LONG) < .02 and 0 <= lo[1] < .15 and abs(hi[1] - 7.2) < .03 and -.24 < lo[0] < -.15 and .15 < hi[0] < .443, name, mark, np.round(lo, 3), np.round(hi, 3))
            p = next(r[1] for r in own[f"{key} {name}"] if r[0] == "iron")
            krav(p[:, 0].min() > -.27 and p[:, 1].min() >= 0 and p[:, 1].max() < SPIKES.get(key, 7.2), name, "järn", p.min(0), p.max(0))
    rows, FAR = ([r for r in own[f"{key} stone"] if (r[0][0] == "~") == mark] for mark in (False, True))
    tri = np.concatenate([r[1][r[5]] for r in rows]); kind = np.concatenate([[r[0]] * len(r[5]) for r in rows])
    use = (tri[:, :, 1].max(1) > .05) & (tri[:, :, 2].min(1) < HALF - .02) & (tri[:, :, 2].max(1) > .02 - HALF); tri, kind = tri[use], kind[use]
    P, K = [], []
    for t, k in zip(tri, kind):
        n = max(1, ceil(max(np.linalg.norm(t[i] - t[i - 1]) for i in range(3)) / .1))
        i, j = np.meshgrid(np.arange(n + 1), np.arange(n + 1), indexing="ij"); ok = i + j <= n
        P.append(t[0] + (t[1] - t[0]) * (i[ok] / n)[:, None] + (t[2] - t[0]) * (j[ok] / n)[:, None]); K += [k] * ok.sum()
    P, K = np.concatenate(P), np.array(K)
    print("  punkter", len(P))
    def struck(lo, hi, d0, d1, wall):
        for step in range(25):
            yaw = pi / 2 * step / 24
            for side in (1, -1):
                d = P - (0, 0, -side * HALF); c, s = np.cos(-side * yaw), np.sin(-side * yaw)
                x, z = d[:, 0] * c + d[:, 2] * s, -d[:, 0] * s + d[:, 2] * c
                hit = (np.abs(P[:, 2]) <= HALF - wall) & (z * side >= .3) & (z * side < LONG) & (x > d0) & (x < d1) & (P[:, 1] >= lo) & (P[:, 1] < hi)
                if hit.any(): return step, side, np.round(P[hit][0], 2).tolist(), str(K[hit][0]), int(hit.sum())
    if gate.leaves:
        krav(struck(.06, 7.4, -.24, .24, .3) is None, "bladen", struck(.06, 7.4, -.24, .24, .3)); krav(struck(.06, 9.2, -.24, .24, .3) is not None, "motfall")
        if key in SPIKES: krav(struck(7.2, SPIKES[key], -.17, -.09, 0) is None, "spikar", struck(7.2, SPIKES[key], -.17, -.09, 0)); krav(struck(7.2, SPIKES[key] + .4, -.17, -.09, 0) is not None, "spikar motfall")
    if gate.bar:
        bar = lambda hi: ((np.abs(P[:, 0] - .58) < .32) & (np.abs(P[:, 2]) < HALF - .02) & (P[:, 1] >= 3.0) & (P[:, 1] < hi)).any()
        krav(not bar(8.07), "bom"); krav(bar(8.57), "bom motfall")
    for lo, hi, out in ((.05, 1.81, .19), (1.81, 2.55, .30)):
        hit = (P[:, 1] >= lo) & (P[:, 1] < hi) & (np.abs(P[:, 2]) < HALF - out) & (np.abs(P[:, 0]) < 12)
        krav(not hit.any(), "i vägen", lo, np.round(P[hit][:3], 2).tolist(), sorted(set(K[hit])))
    over = P[(np.abs(P[:, 0]) < 12) & (np.abs(P[:, 2]) < HALF - .5) & (P[:, 1] > .1)]
    print("  lägst över passagen, en halv meter från väggen:", round(float(over[:, 1].min()), 2))
    W = np.concatenate([r[1][r[5]] for r in rows if r[0] in ("wall", "stone")])
    holes, seen = gatehouse.openings(gate), 0
    more = getattr(gatehouse.ALL[key], "holes", lambda g, r: {})(gate, {t: gatehouse.outline(gate, t) for t in gate.towers})
    for tower in gate.towers:
        ring = [np.array(q) for q in gatehouse.outline(gate, tower)]; inside = sum(ring) / 4
        for e in range(4):
            a, b = ring[e], ring[(e + 1) % 4]; long = np.linalg.norm(b - a); al = (b - a) / long
            out = (a - inside) - al * ((a - inside) @ al); out /= np.linalg.norm(out)
            own_ = W[(np.abs((W[:, :, [0, 2]] - a) @ out) < .015).all(1)]
            F = np.stack([(own_[:, :, [0, 2]] - a) @ al, own_[:, :, 1]], -1)
            def at(u, y):
                q = F - (u, y); cr = lambda m, n: m[:, 0] * n[:, 1] - m[:, 1] * n[:, 0]
                s = np.stack([cr(q[:, 0], q[:, 1]), cr(q[:, 1], q[:, 2]), cr(q[:, 2], q[:, 0])])
                return bool(((s >= 0).all(0) | (s <= 0).all(0)).any())
            row = holes[tower][e]; extra = more.get(tower, [[]] * 4)[e]
            for u, y, w, h, k in row + extra:
                seen += (u, y, w, h, k) not in extra
                for x, up in ((0, 0), (w / 2 - .03, h / 2 - .03), (.03 - w / 2, h / 2 - .03), (w / 2 - .03, .03 - h / 2), (.03 - w / 2, .03 - h / 2)): krav(not at(u + x, y + up), "sten i öppningen", tower, e, u, y)
            for i in range(1, int(long * 2)):
                for j in range(1, 30):
                    u, y = i * .5 - .13, j * .5 - .13
                    krav(any(abs(o[0] - u) < o[2] / 2 + .02 and abs(o[1] - y) < o[3] / 2 + .02 for o in row + extra) or at(u, y), "ingen vägg", tower, e, u, y)
    print("  öppningar", seen); krav(70 <= seen <= 130, "öppningar")
    # Den enkla formen: hål där rutorna sitter, vägg överallt annars.
    W, seen = np.concatenate([r[1][r[5]] for r in FAR if r[0] in ("~wall", "~stone")]), 0
    for tower in gate.towers:
        ring = [np.array(q) for q in gatehouse.outline(gate, tower)]; inside = sum(ring) / 4
        for e in range(4):
            a, b = ring[e], ring[(e + 1) % 4]; long = np.linalg.norm(b - a); al = (b - a) / long
            out = (a - inside) - al * ((a - inside) @ al); out /= np.linalg.norm(out)
            own_ = W[(np.abs((W[:, :, [0, 2]] - a) @ out) < .015).all(1)]
            F = np.stack([(own_[:, :, [0, 2]] - a) @ al, own_[:, :, 1]], -1)
            row = holes[tower][e]
            for u, y, w, h, k in row:
                seen += 1
                for x, up in ((0, 0), (w / 2 - .03, h / 2 - .03), (.03 - w / 2, h / 2 - .03), (w / 2 - .03, .03 - h / 2), (.03 - w / 2, .03 - h / 2)): krav(not at(u + x, y + up), "sten i öppningen på håll", tower, e, u, y)
            for i in range(1, int(long * 2)):
                for j in range(1, 30):
                    u, y = i * .5 - .13, j * .5 - .13
                    krav(any(abs(o[0] - u) < o[2] / 2 + .02 and abs(o[1] - y) < o[3] / 2 + .02 for o in row) or at(u, y), "ingen vägg på håll", tower, e, u, y)
    print("  öppningar på håll", seen)
print("FEL", fel)
