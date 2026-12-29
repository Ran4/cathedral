"""The Wool Gate, broad and low: a loft of timber for wool lies over the road, between "two squat towers".

Wool from Brede and the Combs, honey, hides and pilgrims come in here. The pack trains are counted as they pass, with a wooden tag on a
cord for each. Colm Vell keeps it, "speaks slowly and tests every claim", and looks for a market basket that somebody has moved
(`p00a8`). It hangs in the hook of the hoist, over the road.
"""
from math import cos, pi, sin

import numpy as np

import afar
import parts
from parts import CUT, DARK, OAK, RUST, UP, WALL, Frame, Gate, Side, noise, vec

GATE = Gate(
    name="wool", middle=(-24.5, 357.0), turn=90.0, half=7.0, inner=(5.98, 2.34), towers=("gate_wool_1", "gate_wool_2"),
    string=9.55, eave=15.2, ridge=18.4, grate=(-1.3, 7.42), seed=2090, lanes=(0.0,), track=1.1, mend=0.36, tone=(1.06, 1.0, 0.90),
)
FIRES = ((-6.15, -1.9),)
OUT, FLOOR = 0.46, 2.86
FLEECE = vec(1.55, 1.48, 1.30)
# Old lime. The plaster of the city is ochre in itself.
LIMED = vec(0.44, 0.39, 0.31) / vec(0.378, 0.306, 0.182)
SACK = vec(0.62, 0.50, 0.35)


def bag(k, at, r, high, base, turn=0.0):
    """A sack of wool, round and tight."""
    rings = [(0.02, 0.0), (r * 0.86, high * 0.04), (r, high * 0.30), (r * 0.97, high * 0.68), (r * 0.62, high * 0.93), (0.02, high)]
    k.tint(k.sack, base, 0.10)
    n = 8
    out = [vec(cos(turn + 2 * pi * i / n), 0, sin(turn + 2 * pi * i / n)) for i in range(n + 1)]
    for (r0, y0), (r1, y1) in zip(rings, rings[1:]):
        slope = vec(0, r0 - r1, 0) / max(y1 - y0, 1e-3)
        for i in range(n):
            q = [at + out[i] * r0 + UP * y0, at + out[i + 1] * r0 + UP * y0, at + out[i + 1] * r1 + UP * y1, at + out[i] * r1 + UP * y1]
            ns = [out[i] + slope, out[i + 1] + slope, out[i + 1] + slope, out[i] + slope]
            k.sack.face(q, out[i] + out[i + 1] + slope, [(i / n * 2, -y0), ((i + 1) / n * 2, -y0), ((i + 1) / n * 2, -y1), (i / n * 2, -y1)], ns)


def tuft(k, s, u, y, d, size):
    """Wool that has caught on something: a rag of it, that hangs a little."""
    m = k.rope_batch
    m.brush = FLEECE * vec(0.62, 0.58, 0.50) * k.r.uniform(0.75, 1.1)
    n = 7
    ring = [(size * k.r.uniform(0.35, 1.0) * cos(2 * pi * i / n), size * k.r.uniform(0.5, 1.7) * sin(2 * pi * i / n) - size * 0.4) for i in range(n)]
    for side in (-1, 1) if d > 0.05 else (1,):
        m.face([s.at(u + a, y + b, d) for a, b in ring], s.out * side, [(a, b) for a, b in ring], tones=list(k.r.uniform(0.7, 1.1, n)))


def store(k, gate, wood):
    """The loft: two floors of oak and lime, that go out over the arch on both sides, under clay tiles."""
    half, foot, pitch = gate.half, gate.string, 2 * gate.half / 8
    for s, seed in ((gate.country, 0), (gate.city, 1)):
        face = s.moved(OUT)
        parts.ledge(k, s, (-half, half), foot - 0.24, 0.22, 0.16, CUT * 0.92)
        parts.corbels(k, s, (-half, half), foot - 0.62, 0.38, 0.30, CUT * 0.84, 1.75)
        for u in np.arange(-half + 0.35, half, 0.70):
            k.plain(k.oak, s.frame(u, foot, 0), (-0.08, 0.08), (0.0, 0.20), (0.0, OUT + 0.12), OAK * 0.95, skip="bu")
        k.oak.brush = DARK * 0.35
        k.oak.quad(s.at(-half, foot + 0.2, 0), s.at(half, foot + 0.2, 0), s.at(half, foot + 0.2, OUT), s.at(-half, foot + 0.2, OUT), normal=-UP)
        # Between the joists.
        k.oak.quad(s.at(-half, foot - 0.03, 0.01), s.at(half, foot - 0.03, 0.01), s.at(half, foot + 0.2, 0.01), s.at(-half, foot + 0.2, 0.01), normal=s.out)
        for floor in range(2):
            y0, y1 = foot + 0.20 + FLOOR * floor, foot + 0.20 + FLOOR * (floor + 1)
            y1 = min(y1, gate.eave - 0.05)
            for y in ((y0 + 0.13,) if floor else (y0 + 0.13,)):
                wood.rail(face, (-half, half), y, 0.26, 0.24, OAK * 1.05, 0.02, chip=0, ends=False, cut=5.0)
            wood.rail(face, (-half, half), y1 - 0.10, 0.20, 0.22, OAK, 0.0, chip=0, ends=False, cut=5.0)
            for i in range(9):
                u = min(max(-half + pitch * i, -half + 0.1), half - 0.1)
                wood.stud(face, u, (y0 + 0.24, y1 - 0.18), 0.19, 0.18, OAK, chip=0)
            for i in range(8):
                a, b = -half + pitch * i, -half + pitch * (i + 1)
                c, hatch = (a + b) / 2, (i + floor + seed) % 2 == 1
                if not hatch:
                    # Lime between the timbers, with a brace. Rain runs down it from the rail above, the dust of the road
                    # comes up from below, and each panel was limed in a year of its own.
                    k.plaster.brush, k.plaster.shift = LIMED * k.r.uniform(0.72, 1.12) * vec(1, k.r.uniform(0.93, 1.0), k.r.uniform(0.82, 1.0)), k.r.uniform(0, 1, 2)
                    low, high = y0 + 0.2, y1 - 0.15
                    us, ys = np.linspace(a, b, 5), np.linspace(low, high, 6)
                    streak = 0.45 + 0.55 * k.r.random(5) ** 0.7
                    grime = lambda i, j: (1 - 0.55 * np.exp(-(high - ys[j]) / 0.55) * streak[i]) * (1 - 0.42 * np.exp(-(ys[j] - low) / 0.45)) * k_[i, j]
                    k_ = k.r.uniform(0.84, 1.08, (5, 6))
                    for m in range(4):
                        for j in range(5):
                            c_ = [(m, j), (m + 1, j), (m + 1, j + 1), (m, j + 1)]
                            tones = np.array([grime(*e) for e in c_])
                            k.plaster.face([face.at(us[e], ys[f], -0.02) for e, f in c_], face.out, [(us[e], -ys[f]) for e, f in c_], tones=list(np.stack([tones, tones**1.12, tones**1.4], -1)))
                    way = 1 if (i + seed) % 4 < 2 else -1
                    k.beam(face.at(c - way * 0.70, y0 + 0.30, 0.0), face.at(c + way * 0.70, y1 - 0.24, 0.0), 0.14, 0.14, OAK * 0.95, up=face.out, chip=0, ends=False)
                    continue
                # A hatch as wide as a sack, with its shutters open or not.
                k.dark.brush = vec(0.10, 0.082, 0.062)
                k.dark.quad(*(face.at(u, y, -0.55) for u, y in ((a, y0 + 0.2), (b, y0 + 0.2), (b, y1 + 0.35), (a, y1 + 0.35))), normal=face.out)
                for u, way in ((a + 0.09, 1), (b - 0.09, -1)):
                    k.oak.brush = OAK * 0.45
                    k.oak.quad(face.at(u, y0 + 0.2, 0), face.at(u, y1 - 0.1, 0), face.at(u, y1 - 0.1, -0.55), face.at(u, y0 + 0.2, -0.55), normal=face.way(way, 0, 0))
                k.plain(k.oak, face.frame(c, 0, 0), (-pitch / 2 + 0.1, pitch / 2 - 0.1), (y0 + 0.24, y0 + 0.86), (-0.06, 0.0), OAK * k.r.uniform(0.9, 1.3), skip="blr")
                if k.r.random() < 0.72:
                    for e, lift, r in ((-0.36, 0.0, 0.43), (0.37, 0.05, 0.42), (0.04 + k.r.uniform(-0.2, 0.2), 0.62, 0.42)):
                        bag(k, face.at(c + e, y0 + 0.58 + lift, -0.10 + k.r.uniform(-0.05, 0.08)), r, 0.74, SACK * k.r.uniform(0.8, 1.25), k.r.uniform(0, 1))
                else:
                    k.plain(k.oak, face.frame(c, 0, 0), (-pitch / 2 + 0.1, -0.01), (y0 + 0.86, y1 - 0.2), (-0.05, -0.01), OAK * 1.25, skip="b")
                    k.plain(k.oak, face.frame(c, 0, 0), (0.01, pitch / 2 - 0.1), (y0 + 0.86, y1 - 0.2), (-0.05, -0.01), OAK * 1.1, skip="b")
                for _ in range(2):
                    tuft(k, face, c + k.r.uniform(-0.6, 0.6), y0 + 0.80, 0.012, k.r.uniform(0.05, 0.10))
        # A beam and a hook under the eaves for the sacks.
        u = -half + pitch * (3.5 if seed else 4.5)
        top = gate.eave - 0.30
        k.beam(face.at(u, top, -0.6), face.at(u, top, 1.75), 0.20, 0.24, OAK * 1.1, chip=0.02)
        k.beam(face.at(u, top - 1.0, 0.05), face.at(u, top - 0.12, 1.1), 0.12, 0.14, OAK, chip=0)
        parts.disc(k, face.moved(1.50), u, top - 0.32, 0.15, 0.0, 0.09, n=8)
        if seed:
            low = top - 3.1
            k.rope([face.at(u, top - 0.34, 1.55), face.at(u, low + 1.18, 1.55)], 0.022, n=3)
            bag(k, face.at(u, low, 1.55), 0.42, 1.18, SACK * 1.15)
            for y in (0.35, 0.80):
                k.rope([face.at(u + 0.43 * cos(e), low + y, 1.55 + 0.43 * sin(e)) for e in np.linspace(0, 2 * pi, 9)], 0.014, n=3)
        else:
            low = 7.0
            k.rope([face.at(u, top - 0.34, 1.55), face.at(u, low + 0.62, 1.55)], 0.018, n=3)
            basket(k, face.at(u, low, 1.55))
    tiles(k, gate)


def basket(k, at):
    """Colm's."""
    n, r = 10, 0.21
    ring = [vec(cos(2 * pi * i / n), 0, sin(2 * pi * i / n)) for i in range(n + 1)]
    for a, b in zip(ring, ring[1:]):
        for (r0, y0), (r1, y1), way in (((r * 0.72, 0.0), (r, 0.26), 1), ((r, 0.26), (r * 0.70, 0.03), -1)):
            k.sack.brush = vec(0.70, 0.46, 0.24) * (1.0 if way > 0 else 0.45)
            k.sack.face([at + a * r0 + UP * y0, at + b * r0 + UP * y0, at + b * r1 + UP * y1, at + a * r1 + UP * y1], (a + b) * way, [(0, 0), (0.13, 0), (0.13, 0.26), (0, 0.26)])
    k.rope([at + vec(r * cos(t), 0.26 + 0.34 * sin(t), 0) for t in np.linspace(0, pi, 8)], 0.013, n=3)


def tiles(k, gate):
    """Clay tiles, on a ridge that has sunk under two hundred years of wool."""
    over, rise, half = gate.deep + OUT + 0.50, gate.ridge - gate.eave, gate.half
    zs = np.linspace(-half - 0.15, half + 0.15, 7)
    sunk = lambda z: 0.16 * cos(z / half * pi / 2)
    for side in (-1, 1):
        rows = 4
        k.tile.brush, k.tile.shift = vec(1, 1, 1) * 0.95, np.zeros(2)
        at = lambda z, t: vec(side * over * (1 - t), gate.eave - 0.12 + rise * t - sunk(z) * t + 0.035 * noise([(z * 0.5, t * 3, side)], 4)[0], z)
        for a, b in zip(zs, zs[1:]):
            for j in range(rows):
                q = [at(a, j / rows), at(b, j / rows), at(b, (j + 1) / rows), at(a, (j + 1) / rows)]
                long = np.hypot(over, rise)
                k.tile.face(q, vec(side * rise, over, 0), [(a, -long * j / rows), (b, -long * j / rows), (b, -long * (j + 1) / rows), (a, -long * (j + 1) / rows)],
                            tones=[0.82 + 0.30 * noise([(p[2] * 0.6, p[1] * 0.9, side * 3.0)], 6)[0] for p in q])
        k.oak.brush = DARK * 0.5
        a, b, y = zs[0], zs[-1], gate.eave - 0.12
        k.oak.quad(vec(side * over, y - 0.09, a), vec(side * over, y - 0.09, b), vec(side * over, y + 0.03, b), vec(side * over, y + 0.03, a), normal=vec(side, 0, 0))
        k.oak.quad(vec(side * over, y - 0.09, a), vec(side * over, y - 0.09, b), vec(side * (gate.deep + OUT - 0.1), y + 0.25, b), vec(side * (gate.deep + OUT - 0.1), y + 0.25, a), normal=-UP)
        for z in np.arange(-half + 0.35, half, 0.70):
            k.plain(k.oak, Side((side * (gate.deep + OUT), 0, 0), (0, 0, 1), (side, 0, 0)).frame(z, gate.eave - 0.20, 0), (-0.06, 0.06), (0.0, 0.13), (0.0, 0.44), OAK * 0.9, skip="bu")
    for a, b in zip(zs, zs[1:]):
        for side in (-1, 1):
            k.tile.brush = vec(1, 1, 1) * k.r.uniform(0.78, 0.95)
            p, q = (vec(0, gate.ridge - 0.12 - sunk(z) + 0.10, z) for z in (a, b))
            down = vec(side * 0.24, -0.20, 0)
            k.tile.face([p, q, q + down, p + down], vec(side, 1.2, 0), [(a, 0), (b, 0), (b, 0.3), (a, 0.3)])


# The wall of the city goes past behind both towers, a street's breadth nearer the city. Where its two ends are, which way they go, how far they
# have the stone of the gate, and whether a pier stands there. On one side a tower on the wall takes over: its middle,
# how far out its corners are and how high it is (`build_fortifications` in src/city/mod.rs).
ENDS = (((17.5, -9.0), (0, -1), 15.6, True), ((17.5, 9.0), (0, 1), 8.9, False))
TOWER = ((17.5, 24.5), 6 * 2**0.5, 20.09)


def settle(gate, meshes):
    """Little by little the stone of the gate becomes that of the old wall, which has neither dirt nor shade in its colours."""
    a = meshes["wall"]
    p = a["p"].astype(float)
    far = np.abs(p[:, 2]) - 9.0
    # Round the corner to the tower and out along its side.
    (x, z), reach, _ = TOWER
    turn = z - reach + parts.THICK / 2
    on = (p[:, 2] > 0) & (p[:, 0] - x - parts.THICK / 2 > 0.06)
    far = np.where(on, turn - 9.0 + np.hypot(p[:, 0] - x - parts.THICK / 2, p[:, 2] - turn), far)
    t = np.clip((far - 2.5) / (np.where(p[:, 2] > 0, 17.8, 15.0) - 2.5), 0, 1)
    t = np.clip(t + 0.5 * t * (1 - t) * noise(p * (0.35, 0.2, 0.35), gate.seed), 0, 1)
    share = np.where(p[:, 0] > 15.0, t * t * (3 - 2 * t), 0)[:, None]
    a["c"][:, :3] = (a["c"][:, :3] * (1 - share) + share / parts.LIMESTONE).astype(np.float32)


def own(k, gate, openings):
    for i, (at, way, long, pier) in enumerate(ENDS):
        parts.wall_end(k, gate, at, way, long, gate.seed + 200 + 10 * i, pier)
    parts.wall_tower(k, gate, *TOWER, gate.seed + 230)
    walls = {way: Side((0, 0, way * gate.half), (1, 0, 0), (0, 0, -way)) for way in (-1, 1)}
    # A tag on a cord for every pack train that is inside. It comes down when they go home.
    s = walls[-1]
    a, b, y0, y1 = -6.45, -3.65, 1.32, 2.34
    k.plain(k.oak, s.frame(), (a, b), (y0, y1), (0.0, 0.035), OAK * 0.55, skip="b")
    k.plain(k.oak, s.frame(), (a - 0.06, b + 0.06), (y1, y1 + 0.09), (0.0, 0.10), OAK * 1.1, skip="b")
    for row in range(2):
        for i in range(12):
            u, y = a + 0.15 + (b - a - 0.3) * i / 11, y1 - 0.13 - 0.47 * row
            k.plain(k.oak, s.frame(u, y, 0), (-0.012, 0.012), (-0.012, 0.012), (0.03, 0.09), OAK * 1.6, skip="b")
            if k.r.random() < 0.24:
                continue
            long, m = k.r.uniform(0.12, 0.24), k.rope_batch
            m.brush = [vec(0.80, 0.62, 0.40), vec(0.75, 0.22, 0.14), vec(0.30, 0.38, 0.52)][int(k.r.integers(3))]
            m.face([s.at(u + e, y - f, 0.07) for e, f in ((-0.008, 0), (0.008, 0), (0.008, long), (-0.008, long))], s.out, [(0, 0), (0.02, 0), (0.02, 0.3), (0, 0.3)])
            k.plain(k.oak, s.frame(u, y - long, 0), (-0.045, 0.045), (-0.13, 0.0), (0.055, 0.075), OAK * k.r.uniform(1.6, 2.6), skip="b")
    for way, side in walls.items():
        for u in (-10.4, -9.3, 9.6, 10.7):
            parts.ringed(k, side, u, 0.95)
        # Where the flanks of the beasts go along the wall, wool is left in the joints.
        for _ in range(20):
            tuft(k, side, k.r.uniform(-11.8, 11.8), k.r.uniform(0.62, 1.38), 0.012, k.r.uniform(0.02, 0.05))
    x, foot = gate.grate
    grate = Side((x, 0, 0), (0, 0, 1), (1, 0, 0))
    for z in k.r.uniform(-4.4, 4.4, 9):
        tuft(k, grate, z, foot - 0.12, 0.08, k.r.uniform(0.05, 0.10))


def own_afar(k, gate):
    afar.portcullis(k, gate, 4.3)
    for i, (at, way, long, _) in enumerate(ENDS):
        afar.wall_end(k, gate, at, way, long, gate.seed + 200 + 10 * i)
    afar.wall_tower(k, gate, *TOWER, gate.seed + 230)


def store_afar(k, gate):
    half, foot, pitch = gate.half, gate.string, 2 * gate.half / 8
    for s, seed in ((gate.country, 0), (gate.city, 1)):
        face = s.moved(OUT)
        k.oak.brush, k.oak.shift = DARK * 0.35, np.zeros(2)
        k.oak.quad(s.at(-half, foot + 0.1, 0), s.at(half, foot + 0.1, 0), s.at(half, foot + 0.1, OUT), s.at(-half, foot + 0.1, OUT), normal=-UP)
        for floor in range(2):
            y0, y1 = foot + 0.20 + FLOOR * floor, min(foot + 0.20 + FLOOR * (floor + 1), gate.eave - 0.05)
            k.tint(k.oak, OAK * 0.95, 0)
            k.oak.quad(*(face.at(u, y, 0.02) for u, y in ((-half, y0 - 0.45 * (floor == 0) - 0.1), (half, y0 - 0.45 * (floor == 0) - 0.1), (half, y0 + 0.24), (-half, y0 + 0.24))), normal=face.out)
            for i in range(8):
                a, b = -half + pitch * i, -half + pitch * (i + 1)
                q = [face.at(u, y, 0.0) for u, y in ((a + 0.09, y0 + 0.2), (b - 0.09, y0 + 0.2), (b - 0.09, y1), (a + 0.09, y1))]
                if (i + floor + seed) % 2 == 1:
                    # Sacks and shutters, and the dark behind them.
                    k.tint(k.oak, OAK * 0.70, 0)
                    k.oak.quad(*q, normal=face.out)
                else:
                    k.plaster.brush = LIMED * 0.74
                    k.plaster.quad(*q, normal=face.out)
            k.tint(k.oak, OAK * 0.95, 0)
            for i in range(9):
                u = min(max(-half + pitch * i, -half + 0.1), half - 0.1)
                k.oak.quad(*(face.at(e, y, 0.01) for e, y in ((u - 0.10, y0), (u + 0.10, y0), (u + 0.10, y1), (u - 0.10, y1))), normal=face.out)
    over, rise = gate.deep + OUT + 0.50, gate.ridge - gate.eave
    for side in (-1, 1):
        k.tile.brush, k.tile.shift = vec(1, 1, 1) * 0.92, np.zeros(2)
        for a, b in ((-half, 0.0), (0.0, half)):
            dip = lambda z: 0.16 * cos(z / half * pi / 2)
            q = [vec(side * over, gate.eave - 0.12, a), vec(side * over, gate.eave - 0.12, b), vec(0, gate.ridge - 0.05 - dip(b), b), vec(0, gate.ridge - 0.05 - dip(a), a)]
            k.tile.face(q, vec(side * rise, over, 0), [(a, 0), (b, 0), (b, -5.5), (a, -5.5)])


def finish(gate, meshes, moving=False, afar=False):
    """The flanks of the pack beasts have made the walls dark and smooth with the grease of the wool."""
    for name in ("wall", "cut", "stone"):
        a = meshes.get(name)
        if a is None:
            continue
        p = a["p"].astype(float)
        inside = (np.abs(p[:, 2]) < gate.half + 0.3) & (np.abs(p[:, 0]) < 12.6)
        share = np.where(inside, 0.62 * np.exp(-(((p[:, 1] - 0.95) / 0.75) ** 2)) * (0.8 + 0.7 * noise(p * 0.5, gate.seed)), 0)
        a["c"][:, :3] *= (1 - np.clip(share, 0, 0.75)[:, None] * vec(0.85, 0.95, 1.1)).astype(np.float32)
