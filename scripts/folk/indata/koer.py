"""Ligger köerna ur stand_table.rs rätt?  koer.py [rita]"""
from vag import ROT, HAR, ARB
import re, sys, math
sys.argv, rita = [sys.argv[0]], "rita" in sys.argv
mark = open(HAR+"/mark.py").read(); exec(mark.split('if __name__')[0])
body = open(W + "/crates/cathedral-sim/src/round/stand_table.rs").read().split("const LINES")[1].split("];\n")[0]
pt = lambda s: [tuple(map(float, q)) for q in re.findall(r"\((-?[\d.]+), (-?[\d.]+)\)", s)]
LINES = [(m[1], pt(m[2])[0] if "Some" in m[2] else None, pt(m[3])) for m in re.finditer(r'\("([^"]+)", (None|Some\(\(.*?\)\)),\s*&\[(.*?)\]\)', body, re.S)]
def places(b):
    out = [b[0]]; last = b[0]
    for p, q in zip(b, b[1:]):
        n = int(math.dist(p, q) / .01)
        for k in range(n + 1):
            a = (p[0] + (q[0] - p[0]) * k / n, p[1] + (q[1] - p[1]) * k / n)
            if math.dist(a, last) >= .7: out.append(a); last = a
    return out
def dseg(p, a, b):
    dx, dz = b[0] - a[0], b[1] - a[1]; t = max(0, min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / max(dx * dx + dz * dz, 1e-9))); return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dz)
C = [City(""), City("terraces/")]; OFF = {s["name"]: s for s in food["stalls"]}
BREAD = [(-13.125 + .9 * k, 249.875) for k in range(12)] + [(-14.625, 249.875)]
ALL = {n: places(b) + ([k] if k else []) for n, k, b in LINES} | {"bröd": BREAD}
seg = lambda c, a, b: all(c.op(a[0] + (b[0] - a[0]) * k / 60, a[1] + (b[1] - a[1]) * k / 60) for k in range(61))
if __name__ == "__main__":
  for n, k, b in LINES:
    P = places(b); s = OFF[n]; node = C[0].at[s["site"]]; board = (node[0] + s["pitch_offset"][0], node[1] + s["pitch_offset"][1]); who = P + ([k] if k else [])
    near = min(math.dist(p, q) for i, p in enumerate(who) for q in who[:i]); fel = []
    for c, nm in zip(C, ("platt", "klättr")):
        if not all(seg(c, p, q) for p, q in zip([board] + P, P)) or (k and not seg(c, board, k)): fel.append(nm + ": stängd mark " + str([tuple(round(v, 1) for v in q) for p, q in zip([board] + P, P) if not seg(c, p, q)]))
        deg = __import__("collections").Counter(n for e in c.E for n in e[:2])
        E = [(c.N[e[0]], c.N[e[1]]) for e in c.E if min(deg[e[0]], deg[e[1]]) > 1 and min(math.dist(c.N[e[0]], board), math.dist(c.N[e[1]], board)) < 60]
        d = [min(dseg(p, a, b) for a, b in E) for p in P]; w = min(dseg(p, a, b) for p in who for q in c.ways for a, b in zip(q, q[1:]))
        fel.append(f"{nm}: gata {min(d):.2f} (från plats 3: {min(d[2:]):.2f}, i plats {d.index(min(d[2:]))}) vagn {w:.2f}")
    o = min((math.dist(p, q), m) for m, v in ALL.items() if m != n for p in who for q in v)
    print(f"{n:34} {len(P):2} platser, närmast {near:.2f}, disk-främst {math.dist(board, P[0]):.2f}, andra köer {o[0]:.1f} {o[1]}\n      " + "; ".join(fel))
  if rita:
    tail = mark.split('if __name__ == "__main__":\n')[1]
    tail = tail.replace("        im.save", "        for m, v in ALL.items():\n            for p in v: d.ellipse([*X(p[0] - .25, p[1] - .25), *X(p[0] + .25, p[1] + .25)], fill=(40, 120, 60), outline=(0, 0, 0))\n        im.save").replace("mark-{name}", "koer-{name}")
    exec("if True:\n" + tail)
