"""Samma krav som src/city/wall_stone/tests.rs, räknade på den packade filen: prova_mur.py FIL"""
import sys
from pathlib import Path
from struct import unpack_from as unpack
import numpy as np
WT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path[:0] = [str(WT / "scripts/wall")]
import wall_plan as P
src = (WT / "scripts/gates/scene.py").read_text(); ns = dict(np=np, unpack=unpack); exec(src[src.index("def records"):src.index("def crate")], ns)
parts = {name: (np.array(place, float), rows) for name, place, rows in ns["records"](Path(sys.argv[1]).read_bytes())}
fel = 0
def krav(ok, *text):
    global fel
    if not ok:
        fel += 1
        if fel < 40: print("  FEL", *text)
def hörn(name, far):
    at, rows = parts[name]
    p = np.concatenate([r[1] for r in rows if (r[0][0] == "~") == far]).astype(float)
    return p + (at[0], 0, at[1])
def ytor(name, far):
    at, rows = parts[name]
    return np.concatenate([r[1][r[5]] for r in rows if (r[0][0] == "~") == far]).astype(float) + (at[0], 0, at[1])
antal = lambda name, far: sum(len(r[5]) for r in parts[name][1] if (r[0][0] == "~") == far)
towers, near, far = P.towers(), 0, 0
krav(len(parts) == len(P.pieces()) + 26, "delar", len(parts)); krav({t.name for t in towers} <= set(parts), "torn")
fack = 0
for q in P.pieces():
    a, d, long, n = P.side(q.edge); fack += q.count
    krav(np.hypot(*(parts[q.name][0] - q.middle)) < .01, "plats", q.name)
    for f in (False, True):
        p = hörn(q.name, f); s = p[(p[:, 1] > 12) & (p[:, 1] < 14)]; u = (s[:, [0, 2]] - a) @ d
        krav(u.min() < q.u0 + .02 and u.max() > q.u1 - .02, "räcker inte", q.name, f, u.min(), u.max(), q.u0, q.u1)
        low = p[(p[:, 1] > -.3) & (p[:, 1] < 2.2)]; out = abs((low[:, [0, 2]] - a) @ n); u = (low[:, [0, 2]] - a) @ d
        krav(out.max() < 2.08 + .08, "ut i gatan", q.name, f, out.max())
        krav(u.min() > q.u0 - .56 and u.max() < q.u1 + .56, "längs", q.name, f, u.min() - q.u0, u.max() - q.u1)
krav(fack == 354, "fack", fack)
värst = 0
for t in towers:
    krav(np.hypot(*(parts[t.name][0] - t.middle)) < .01, "plats", t.name)
    for f in (False, True):
        p = hörn(t.name, f); low = p[(p[:, 1] > -.3) & (p[:, 1] < 2.2)]; out = (abs(low[:, [0, 2]] - t.middle).sum(1) - P.REACH) / 2**.5; värst = max(värst, out.max())
        krav(out.max() < .055, "torn ut i gatan", t.name, f, out.max())
print("torn sticker ut som mest", round(värst, 3), "m under 2,2 m")
mest = [0, 0, 0, 0]
for name in parts:
    a, b = antal(name, False), antal(name, True); near += a; far += b; w = name.startswith("wall")
    mest[0 if w else 1] = max(mest[0 if w else 1], a); mest[2 if w else 3] = max(mest[2 if w else 3], b)
    port = name.startswith("postern"); krav(0 < b <= (400 if w else 500 if port else 130) and 0 < a < 12000, "antal", name, a, b)
    p, q = hörn(name, False), hörn(name, True)
    # Dörrbladet går fritt över hällarna, som är 4 cm.
    fot = .07 if name == "postern 02" else -.03 if port else -1.1; krav(p[:, 1].min() < fot and q[:, 1].min() < fot, "fot", name)
    diff = max(abs(p.min(0) - q.min(0)).max(), abs(p.max(0) - q.max(0)).max()); krav(diff < .7, "ytterkanter", name, np.round(p.min(0) - q.min(0), 2), np.round(p.max(0) - q.max(0), 2))
print("trianglar nära", near, "på håll", far, "mest per bit och torn, nära", mest[:2], "på håll", mest[2:]); krav(150000 <= near <= 340000 and 4000 <= far <= 14000, "totalt")
# Gavlarna: hela änden täckt, i båda formerna.
runs, gavlar = {}, 0
for q in P.pieces(): runs.setdefault((q.edge, q.run), []).append(q)
def täckt(F, u, y):
    q = F - (u, y); cr = lambda m, n: m[:, 0] * n[:, 1] - m[:, 1] * n[:, 0]
    s = np.stack([cr(q[:, 0], q[:, 1]), cr(q[:, 1], q[:, 2]), cr(q[:, 2], q[:, 0])])
    return bool(((s >= -1e-4).all(0) | (s <= 1e-4).all(0)).any())
for (edge, _), qs in runs.items():
    a, d, long, n = P.side(edge)
    for q, u in ((min(qs, key=lambda q: q.u0), min(q.u0 for q in qs)), (max(qs, key=lambda q: q.u1), max(q.u1 for q in qs))):
        m = a + d * u
        if any(abs(t.middle - m).sum() < P.REACH - 2.4 for t in towers): continue
        gavlar += 1
        for f in (False, True):
            t = ytor(q.name, f); t = t[(abs((t[:, :, [0, 2]] - m) @ d) < .015).all(1)]; F = np.stack([(t[:, :, [0, 2]] - m) @ n + 1.6, t[:, :, 1]], -1)
            for y in (-.9, .5, 3.1, 7.3, 13.8):
                for v in (.03, .31, .52, .97): krav(täckt(F, 3.2 * v, y), "hål i gaveln", q.name, u, f, v, y)
        print("  gavel", q.name, m.round(1).tolist())
print("gavlar", gavlar); krav(6 <= gavlar <= 12, "gavlar")
# Tornet vid Reed Postern: hål där staden hänger rutorna och där gången går, sten överallt annars, i båda formerna.
import wall_build as B, wall_postern as W
def gången(e, long, u, y):
    """Bågens stenar ligger framför väggen, som slutar bakom dem."""
    if e not in W.ROUND: return False
    half, _, (high, rise) = W.ROUND[e]; r, v = (half ** 2 + rise ** 2) / (2 * rise), abs(u - W.middle(long))
    return v < half + .02 if y < high else np.hypot(v, y - high - rise + r) < r + .26
t = B.Postern(); krav(np.hypot(*(parts[t.name][0] - t.middle)) < .01, "plats", t.name)
for f in (False, True):
    T, sett = ytor(t.name, f), 0
    krav(abs(T[:, :, 1].max() - 21.2) < .03, "gavelspetsen", f, T[:, :, 1].max())
    low = hörn(t.name, f)
    for e, s, long, row, rise in t.sides():
        own = T[(abs((T - s.o)[:, :, [0, 2]] @ s.out[[0, 2]]) < .015).all(1)]; F = np.stack([(own - s.o) @ s.along, own[:, :, 1]], -1)
        for u, y, w, h, k in row:
            sett += 1
            for x, up in ((0, 0), (w / 2 - .03, h / 2 - .03), (.03 - w / 2, h / 2 - .03), (w / 2 - .03, .03 - h / 2), (.03 - w / 2, .03 - h / 2)): krav(not täckt(F, u + x, y + up), "sten i fönstret", f, e, u, y)
        for i in range(1, int(long * 2)):
            for j in range(1, 30):
                u, y = i * .5 - .13, j * .5 - .13
                krav(gången(e, long, u, y) or any(abs(o[0] - u) < o[2] / 2 + .02 and abs(o[1] - y) < o[3] / 2 + .02 for o in row) or täckt(F, u, y), "ingen vägg", f, e, u, y)
        if e in W.ROUND:
            half, _, (high, rise) = W.ROUND[e]; m = W.middle(long)
            for u, y in ((0, high + rise - .06), (.9, .1), (-.9, .1), (.9, high - .1), (-.9, high - .1)): krav(not täckt(F, m + u * half, y), "sten i gången", f, e, u, y)
        # Hällarna utanför gången går man på.
        krav(((low - s.o)[:, [0, 2]] @ s.out[[0, 2]])[(low[:, 1] < 2.2) & (low[:, 1] > (.06 if e in W.ROUND else -9))].max() < .055, "tornet sticker ut", f, e)
    way = W.Way(t); d, v = (low - way.o)[:, [0, 2]] @ way.into[[0, 2]], (low - way.o)[:, [0, 2]] @ way.north[[0, 2]]
    for d0, d1, half in ((-9.99, W.SHUT - .02, W.DOOR), (W.SHUT + .02, 9.99, W.HALF)):
        # Hakarna som dörren hänger på sitter där den ligger, och där stoppas man av den. Regelns järn sitter i hörnet mitt emot.
        inne = (d > d0) & (d < d1) & (low[:, 1] > .06) & (low[:, 1] < 2.0) & ~((v > W.HINGE[1] - .03) & (d < W.HINGE[0] + W.LONG)) & ~((v < -1.07) & (d < W.SHUT + .2))
        if inne.any(): krav(abs(v[inne]).min() > half - .08, "sticker in i gången", f, d0, abs(v[inne]).min())
        for sida in (-1, 1):
            g = [(T - way.o)[:, :, [0, 2]] @ q[[0, 2]] for q in (way.into, way.north)]; nära = (abs(g[1] - sida * half) < .1).all(1); F = np.stack([g[0], T[:, :, 1]], -1)[nära]
            for u in np.arange(d0 + .11, d1, .37):
                for y in (.13, .61, 1.17, 1.93): krav(täckt(F, u, y) or sida < 0 and abs(u - W.HATCH[0]) < W.HATCH[1] + .1 and W.HATCH[2] - .1 < y < W.HATCH[3] + .1, "ingen vägg i gången", f, sida, u.round(2), y)
    # Rakt på bågarna från staden och från floden, och inifrån mot väggen som dörren slår mot: varannan centimeter, och bara ytor som är vända hit.
    G = np.stack([(T - way.o) @ q for q in (way.into, np.array((0., 1, 0)), way.north)], -1); G = G[(abs(G[:, :, 2]).min(1) < 5) & (G[:, :, 1].min(1) < 6.5)]; marg = .06 if f else .01
    V, Y = np.meshgrid(np.arange(-1.88, 1.9, .02) + .003, np.arange(.06, 4.36, .02) + .003)
    def fri(e):
        half, _, (high, rise) = W.ROUND[e]; r = (half ** 2 + rise ** 2) / (2 * rise)
        return np.where(Y < high, half - abs(V), np.minimum(half - abs(V), r - np.hypot(V, Y - high - rise + r)))
    for namn, d0, håll, här, väggen in (("staden", 13., -1, fri(1) < -marg, 3.), ("floden", -13., 1, fri(3) < -marg, 3.), ("inifrån", 0., -1, (fri(3) < -marg) & (fri(1) > marg), -W.SHUT)):
        djup = np.full(V.shape, 1e9)
        for a, b, c in G:
            n = np.cross(b - a, c - a)
            if n[0] * håll >= -1e-9: continue
            i, j = (slice(*np.searchsorted(q, (min(a[m], b[m], c[m]), max(a[m], b[m], c[m]) + 1e-9))) for q, m in ((Y[:, 0], 1), (V[0], 2)))
            if i.start == i.stop or j.start == j.stop: continue
            y, v = Y[i, j], V[i, j]; k = [((q[2] - p[2]) * (y - p[1]) - (q[1] - p[1]) * (v - p[2])) * -np.sign(n[0]) for p, q in ((a, b), (b, c), (c, a))]
            x = a[0] - (n[1] * (y - a[1]) + n[2] * (v - a[2])) / n[0]; långt = (x - d0) * håll
            djup[i, j] = np.where((np.minimum.reduce(k) >= -1e-6) & (långt > 0), np.minimum(djup[i, j], långt), djup[i, j])
        hål = här & (djup > väggen + .05); krav(not hål.any(), "hål in i tornet från", namn, "på håll" if f else "nära", int(hål.sum()), "rutor", V[hål][:3].round(2), Y[hål][:3].round(2))
    print("Reed Postern", "på håll" if f else "nära", "fönster och dörrar", sett); krav(45 <= sett <= 65, "antal fönster", sett)
c = np.concatenate([r[4] for _, rows in parts.values() for r in rows]); print("ljusast", c.max().round(2), "hörn", len(c), "svarta", int((c[:, 1] < .02).sum()))
print("FEL", fel)
