"""De bakade naten, lasta som NavData gor det (crates/cathedral-sim/src/nav): rutnat, noder och lankar, exakt
strackprov, lokal vag, narmaste gatunod, gatuvag, sidoforskjutning och connected_route. Bara lasning."""
from vag import ROT, HAR, ARB
import hashlib, heapq, json, math
import numpy as np
R = ROT+''
dist = math.dist
class Grid:
    def __init__(s, g):
        s.x0, s.z0, s.c, s.w, s.h = g['x0'], g['z0'], g['cell_m'], g['w'], g['h']
    def to_px(s, p): return ((p[0] - s.x0) / s.c, (p[1] - s.z0) / s.c)
    def cell(s, x, z): return (math.floor((z - s.z0) / s.c), math.floor((x - s.x0) / s.c))
    def world(s, r, c): return (s.x0 + (c + .5) * s.c, s.z0 + (r + .5) * s.c)
class Nav:
    def __init__(s, sub='', json_path=None, bin_path=None):
        s.doc = json.load(open(json_path or f'{R}/assets/world/{sub}navigation.json'))
        raw = open(bin_path or f'{R}/assets/world/{sub}navigation.bin', 'rb').read()
        assert hashlib.sha256(raw).hexdigest() == s.doc['grid']['bitset_sha256'], 'bitset och json hor inte ihop'
        s.g = Grid(s.doc['grid']); s.h, s.w = s.g.h, s.g.w
        s.m = (np.unpackbits(np.frombuffer(raw, np.uint8), count=s.h * s.w).reshape(s.h, s.w) > 0)
        s.nodes = [tuple(map(float, p)) for p in s.doc['nodes']]; s.ends = s.doc['endpoint_nodes']
        s.adj = [[] for _ in s.nodes]
        for a, b, w in s.doc['edges']:
            d = dist(s.nodes[a], s.nodes[b]); s.adj[a].append((b, w, d)); s.adj[b].append((a, w, d))
        s.xz = np.array(s.nodes)
    def seg(s, a, b):
        g = s.g; ax, az = g.to_px(a); bx, bz = g.to_px(b); times = [0., 1.]
        for p, q in ((ax, bx), (az, bz)):
            if abs(q - p) < 1e-12: continue
            for l in range(math.ceil(min(p, q)), math.floor(max(p, q)) + 1):
                t = (l - p) / (q - p)
                if 0 < t < 1: times.append(t)
        times.sort()
        def clear(t):
            x, z = ax + (bx - ax) * t, az + (bz - az) * t
            cols = (round(x) - 1, round(x)) if abs(x - round(x)) < 1e-8 else (math.floor(x),)
            rows = (round(z) - 1, round(z)) if abs(z - round(z)) < 1e-8 else (math.floor(z),)
            return all(0 <= r < s.h and 0 <= c < s.w and s.m[r, c] for r in rows for c in cols)
        return all(clear(t) for t in times) and all(clear((a + b) / 2) for a, b in zip(times, times[1:]))
    def local(s, a, b, limit=30., cap=8192):
        if dist(a, b) > limit: return None
        if s.seg(a, b): return [a, b]
        g = s.g; st, go = g.cell(*a), g.cell(*b); start, target = g.world(*st), g.world(*go)
        if not s.seg(a, start) or not s.seg(target, b): return None
        cost = {st: dist(a, start)}; came = {}; closed = set(); rad = math.ceil(limit / s.g.c) + 1
        # BinaryHeap med HeapEntry: minst kostnad, sedan hogst nummer.
        heap = [(cost[st] + dist(start, b), -st[0], -st[1])]
        while heap:
            _, r, k = heapq.heappop(heap); r, k = -r, -k; c = (r, k)
            if c in closed: continue
            if len(closed) == cap: return None
            closed.add(c)
            if c == go:
                raw = [b, target]
                while c != st: c = came[c]; raw.append(g.world(*c))
                raw.append(a); raw.reverse()
                raw = [p for i, p in enumerate(raw) if i == 0 or p != raw[i - 1]]
                pts = [a]; an = 0
                for n in range(1, len(raw)):
                    if not s.seg(raw[an], raw[n]):
                        if n == an + 1: return None
                        pts.append(raw[n - 1]); an = n - 1
                if pts[-1] != b: pts.append(b)
                return pts if sum(dist(p, q) for p, q in zip(pts, pts[1:])) <= limit else None
            for dr, dc in ((-1, 0), (0, -1), (0, 1), (1, 0), (-1, -1), (-1, 1), (1, -1), (1, 1)):
                nr, nc = r + dr, k + dc
                if abs(nr - st[0]) > rad or abs(nc - st[1]) > rad or not (0 <= nr < s.h and 0 <= nc < s.w): continue
                if (nr, nc) in closed or not s.m[nr, nc]: continue
                if dr and dc and not (s.m[r, nc] and s.m[nr, k]): continue
                ng = cost[c] + s.g.c * (math.sqrt(2) if dr and dc else 1.); hh = dist(g.world(nr, nc), b)
                if ng < cost.get((nr, nc), math.inf) and ng + hh <= limit:
                    cost[nr, nc] = ng; came[nr, nc] = c; heapq.heappush(heap, (ng + hh, -nr, -nc))
        return None
    def nearest(s, p):
        d = ((s.xz[:s.ends] - p) ** 2).sum(1); return int(d.argmin())
    def route(s, a, b):
        goal = s.nodes[b]; g = {a: 0.}; came = {}; heap = [(dist(s.nodes[a], goal), -a)]; closed = set()
        while heap:
            _, n = heapq.heappop(heap); n = -n
            if n == b:
                p = [b]
                while p[-1] != a: p.append(came[p[-1]])
                return p[::-1]
            if n in closed: continue
            closed.add(n)
            for to, _, d in s.adj[n]:
                t = g[n] + d
                if t < g.get(to, math.inf): g[to] = t; came[to] = n; heapq.heappush(heap, (t + dist(s.nodes[to], goal), -to))
    def between(s, a, b): return s.route(s.nearest(a), s.nearest(b))
    def width(s, a, b): return next((w for to, w, _ in s.adj[a] if to == b), .6)
    def offset(s, nodes, lane):
        pts = [s.nodes[n] for n in nodes]; n = len(pts)
        if n < 2 or lane == 0: return pts if all(s.seg(a, b) for a, b in zip(pts, pts[1:])) else []
        hw = [s.width(a, b) for a, b in zip(nodes, nodes[1:])]; sh = []
        def way(a, b): d = dist(a, b); return None if d < 1e-9 else ((b[0] - a[0]) / d, (b[1] - a[1]) / d)
        for i in range(n):
            if i == n - 1: sh.append((0., 0.)); break
            out = way(pts[i], pts[i + 1]); d = out
            if i:
                inn = way(pts[i - 1], pts[i])
                if inn and out:
                    v = (inn[0] + out[0], inn[1] + out[1]); l = math.hypot(*v); d = out if l < 1e-6 else (v[0] / l, v[1] / l)
                else: d = out or inn
            if d is None: sh.append((0., 0.)); continue
            right = (-d[1], d[0]); half = hw[0] if i == 0 else min(hw[i - 1], hw[i])
            off = max(-1., min(1., lane)) * max(half - .35, 0.); got = (0., 0.)
            for _ in range(3):
                c = (right[0] * off, right[1] * off)
                if s.seg(pts[i], (pts[i][0] + c[0], pts[i][1] + c[1])): got = c; break
                off *= .5
            sh.append(got)
        add = lambda i: (pts[i][0] + sh[i][0], pts[i][1] + sh[i][1])
        for _ in range(8):
            settled = True
            for i in range(n - 1):
                if sh[i] == (0., 0.) and sh[i + 1] == (0., 0.) or s.seg(add(i), add(i + 1)): continue
                settled = False
                for k in (i, i + 1):
                    v = (sh[k][0] * .5, sh[k][1] * .5); sh[k] = (0., 0.) if math.hypot(*v) < .125 else v
            if settled: break
        res = [add(i) for i in range(n)]
        for r in (res, pts):
            if all(s.seg(a, b) for a, b in zip(r, r[1:])): return r
        return []
    def street(s, p):
        d = np.hypot(*(s.xz - p).T); near = [int(n) for n in np.lexsort((np.arange(len(d)), d))[:32] if d[n] <= 30]
        for n in near:
            r = s.local(p, s.nodes[n])
            if r: return n, r
    def connected(s, a, b, lane):
        r = s.local(a, b)
        if r: return r
        f, l = s.street(a), s.street(b)
        if not f or not l: return None
        nodes = s.route(f[0], l[0])
        if nodes is None: return None
        st = s.offset(nodes, lane)
        if not st or not s.seg(s.nodes[f[0]], st[0]): return None
        p = f[1] + st + l[1][::-1]; p = [q for i, q in enumerate(p) if i == 0 or q != p[i - 1]]
        return p if all(s.seg(x, y) for x, y in zip(p, p[1:])) else None
