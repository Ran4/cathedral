"""The Stone Gate, for the quarries, the lime kilns and the timber roads.

"The largest timber cannot pass under a decorative barbican full of sharp turns. The defense therefore uses paired outer and inner doors
with a straight but steeply controlled throat. A side wicket and inspection shelter keep foot traffic away from moving loads."
(`lore/places/03_new_places_and_infrastructure.md`)

One arch goes right through, and nothing hangs under it. The inner leaves are those that the clock shuts; over them it is open, so they
have spikes. The outer ones were made for a siege. They lie folded back on the fronts of the towers, and the quarrymen draw on them.
"""
from dataclasses import replace
from math import cos, pi, sin

import numpy as np

import parts
from kit import Batch
from parts import CUT, DARK, OAK, RUST, UP, WALL, Gate, Leaves, Side, noise, vec

GATE = Gate(
    name="stone", middle=(346.5, 94.5), turn=180.0, half=12.0, inner=(8.6, 2.4),
    leaves=Leaves(long=11.92), lanes=(0.0,), track=1.1, towers=("gate_stone_1", "gate_stone_2"), seed=1090, mend=0.42, fresh=0.10,
    # There is lime in the ground too.
    flags=2.5,
)
# Where the watch had its fire, along the wall and in from the face towards the city. That was outside the leaves, and it
# stands within them now (`src/city/gate_fires.rs`), but the vault over the old place is still black.
FIRES = ((-11.15, -5.40),)
DEEP = 12.0
# The wicket: where it is along the passage, and how wide and high.
WICKET = (-4.75, 1.12, 2.10)
LIME = dict(wall=vec(2.85, 2.82, 2.72), cut=vec(1.60, 1.58, 1.50), stone=vec(4.0, 4.0, 3.9), oak=vec(1.15, 1.14, 1.08), lath=vec(1.15, 1.14, 1.08))


def north(gate):
    return Side((0, 0, gate.half), (1, 0, 0), (0, 0, -1))


def south(gate):
    return Side((0, 0, -gate.half), (1, 0, 0), (0, 0, 1))


def holes(gate, rings):
    """The wicket goes into the tower whose door is in the passage."""
    x, wide, high = WICKET
    return {gate.towers[0]: [[], [], [(x + DEEP, high / 2, wide, high, "door")], []]}


# The crown: battlements that are still open, and on the outside holes behind them to look down through.


def store(k, gate, wood):
    half, foot, n = gate.half, gate.string, 16
    pitch = 2 * half / n
    for s, out, seed in ((gate.country, 0.70, 21), (gate.city, 0.24, 25)):
        parts.ledge(k, s, (-half, half), foot - 0.22, 0.24, 0.24, CUT * 0.95)
        rail = foot + 1.42 if out > 0.5 else foot + 0.30
        if out > 0.5:
            parts.coursed(k, s, (-half, half), (foot, rail), WALL * 0.55, step=3.0, seed=gate.seed + seed)
            r = pitch / 2 - 0.21
            for i in range(n + 1):
                c = -half + pitch * i
                a, b = max(c - 0.21, -half), min(c + 0.21, half)
                for j in range(3):
                    y = foot + 0.02 + 0.25 * j
                    k.plain(k.cut, s.frame(), (a, b), (y, y + 0.245), (0.0, 0.26 + 0.22 * j), CUT * (0.80 + 0.06 * j), skip="b" + ("u" if j == 2 else ""), spread=0.08)
            low = foot + 0.77
            arch = lambda u: low + max(r * r - ((u + half) % pitch - pitch / 2) ** 2, 0) ** 0.5
            us = [-half + pitch * (i + 0.5) + r * sin(pi / 2 * t) for i in range(n) for t in (-1, -0.66, -0.33, 0, 0.33, 0.66, 1)]
            for u0, u1 in zip(us, us[1:]):
                q = [(u0, arch(u0)), (u1, arch(u1)), (u1, rail), (u0, rail)]
                k.wall.brush, k.wall.shift = WALL * 0.98, np.zeros(2)
                k.wall.face([s.at(*p, out) for p in q], s.out, [(p[0], -p[1]) for p in q])
                if u1 - u0 < r and arch(u0) + arch(u1) > 2 * low:
                    m = (u0 + u1) / 2
                    k.cut.brush = CUT * 0.62
                    k.cut.quad(s.at(u0, arch(u0), 0.0), s.at(u1, arch(u1), 0.0), s.at(u1, arch(u1), out), s.at(u0, arch(u0), out), normal=s.way(-((m + half) % pitch - pitch / 2), low - arch(m), 0))
        else:
            parts.coursed(k, s, (-half, half), (foot, rail), WALL * 0.8, step=3.0, seed=gate.seed + seed)
            parts.corbels(k, s, (-half, half), foot + 0.02, 0.28, out, CUT * 0.86, 1.2)
            k.plain(k.cut, s.frame(), (-half, half), (rail - 0.02, rail + 0.10), (0.0, out + 0.05), CUT * 0.88, skip="blr")
        crown, top = foot + 2.05, foot + 3.05
        parts.coursed(k, s, (-half, half), (rail, crown), WALL, step=2.4, seed=gate.seed + seed + 1, top=crown + 0.8, d=out, most=2)
        k.plain(k.cut, s.frame(), (-half, half), (crown, crown + 0.10), (out - 0.42, out + 0.05), CUT * 0.92, skip="blrd")
        wide, m = 2 * half / 10, 1.42
        for i in range(10):
            c = -half + wide * (i + 0.5)
            broken = (i + seed) % 7 == 3
            up = top - (0.38 if broken else 0.0)
            hole = [] if i % 2 else [(c - 0.07, c + 0.07, crown + 0.22, crown + 0.78)]
            parts.coursed(k, s, (c - m / 2, c + m / 2), (crown + 0.10, up), WALL * k.r.uniform(0.98, 1.10), holes=hole, step=1.5, seed=gate.seed + seed + 2 + i, top=up + 0.5, d=out, most=2)
            for h in hole:
                k.dark.brush = vec(0.05, 0.045, 0.04)
                k.dark.quad(s.at(h[0], h[2], out - 0.2), s.at(h[1], h[2], out - 0.2), s.at(h[1], h[3], out - 0.2), s.at(h[0], h[3], out - 0.2), normal=s.out)
            k.plain(k.cut, s.frame(c, 0, 0), (-m / 2, m / 2), (crown + 0.10, up), (out - 0.42, out - 0.004), CUT * 0.80, skip="fud")
            if not broken:
                k.plain(k.cut, s.frame(c, up, 0), (-m / 2 - 0.07, m / 2 + 0.07), (0, 0.15), (out - 0.50, out + 0.08), CUT * k.r.uniform(0.84, 1.0), skip="")
        # The house on the walk behind them, of boards.
        d, eave = 2.35 - gate.deep, foot + 2.95
        k.tint(k.cut, CUT * 0.5, 0)
        k.cut.quad(s.at(-half, crown - 0.4, d), s.at(half, crown - 0.4, d), s.at(half, crown - 0.4, out), s.at(-half, crown - 0.4, out), normal=UP)
        at = -half
        while at < half - 0.05:
            wide_ = min(k.r.uniform(0.42, 0.66), half - at)
            k.tint(k.oak, OAK * k.r.uniform(0.7, 1.1), 0.1)
            k.oak.quad(s.at(at + 0.01, crown - 0.4, d), s.at(at + wide_ - 0.01, crown - 0.4, d), s.at(at + wide_ - 0.01, eave, d), s.at(at + 0.01, eave, d), normal=s.out)
            at += wide_
        k.oak.brush = DARK * 0.10
        k.oak.quad(s.at(-half, crown - 0.4, d - 0.03), s.at(half, crown - 0.4, d - 0.03), s.at(half, eave, d - 0.03), s.at(-half, eave, d - 0.03), normal=s.out)
    parts.roof(k, replace(gate, deep=2.35, eave=foot + 2.95, ridge=foot + 5.35), over=0.45)


# What the loads have done to it.


def scars(k, s, u, y, count, seed, base, wood=False):
    """Long timber swings as the wagon turns, and goes along the wall. It takes the lime off, so these are kept apart until all else
    has its lime (`finish`)."""
    r, m_ = np.random.default_rng(seed), k.batches.setdefault("scar", Batch((k.oak if wood else k.cut).tile))
    for _ in range(count):
        c, v, lean, long = r.uniform(*u), y[0] + (y[1] - y[0]) * r.random() ** 1.3, r.normal(0, 0.035), r.uniform(0.9, 4.2)
        for _ in range(int(r.integers(3, 8))):
            a, e = c + r.normal(0, 0.35), long * r.uniform(0.45, 1.0)
            v0, high, tilt = v + r.normal(0, 0.06), r.uniform(0.010, 0.034), lean + r.normal(0, 0.006)
            a, b = max(a - e / 2, u[0]), min(a + e / 2, u[1])
            if b - a < 0.3:
                continue
            k.tint(m_, base * r.uniform(0.7, 1.3), 0.1)
            m = a + (b - a) * r.uniform(0.3, 0.7)
            at = lambda x, up: s.at(x, v0 + (x - a) * tilt + up, 0.007)
            m_.face([at(a, 0), at(m, -high / 2), at(b, 0.004), at(m, high / 2)], s.out, [(0, a), (0, m), (0.02, b), (0.03, m)])


def guards(k, gate):
    """Stones at the corners that throw a hub off. They stand out as little as a sill, for people walk there."""
    for x in (-1, 1):
        for z in (-1, 1):
            corner = vec(x * DEEP, 0, z * gate.half)
            for along, out in ((vec(-x, 0, 0), vec(0, 0, -z)), (vec(0, 0, z), vec(x, 0, 0))):
                # The city side has its leaves on the wall of the passage.
                s = Side(corner, along, out)
                # An outer leaf lies over the others.
                if out[0] >= 0:
                    k.tint(k.cut, CUT * 1.05, 0.06)
                    low, high, foot, head = 0.62, 0.40, 0.16, 0.05
                    k.cut.quad(s.at(0, 0, foot), s.at(low, 0, foot), s.at(high, 0.98, head), s.at(0, 0.98, head), normal=s.way(0, 0.12, 1))
                    k.cut.quad(s.at(low, 0, foot), s.at(low + 0.20, 0, 0), s.at(high + 0.14, 0.98, 0), s.at(high, 0.98, head), normal=s.way(0.6, 0.1, 0.8))
                    k.cut.quad(s.at(0, 0.98, head), s.at(high, 0.98, head), s.at(high + 0.14, 1.06, 0), s.at(0, 1.06, 0), normal=UP)


def ribs(k, gate):
    """Where the wagons brake, the paving has ribs across it."""
    for i in range(7):
        x, z = 1.55 + 0.82 * i, -7.0
        parts.bed(k, [vec(x - 0.02, parts.STREET + 0.003, -7.0), vec(x + 0.29, parts.STREET + 0.003, -7.0), vec(x + 0.29, parts.STREET + 0.003, 6.95), vec(x - 0.02, parts.STREET + 0.003, 6.95)], gate)
        while z < 6.95:
            long = min(k.r.uniform(0.9, 2.4), 7.0 - z)
            a, b = x + k.r.uniform(-0.03, 0.03), x + 0.27 + k.r.uniform(-0.04, 0.03)
            # The wheels have worn them down where they go.
            worn = 1 - 0.30 * max(np.exp(-(((abs(z + long / 2) - gate.track) / 0.6) ** 2)), 0)
            y = parts.STREET + 0.013
            parts.flag(k, [vec(a, y, z + 0.008), vec(b, y, z + 0.008), vec(b, y, z + long - 0.008), vec(a, y, z + long - 0.008)], parts.FLAGS * gate.flags * worn, spread=0.20)
            for e, way in ((a, -1), (b, 1)):
                k.paving.brush = parts.FLAGS * gate.flags * 1.15
                k.paving.quad(vec(e, -0.05, z), vec(e, -0.05, z + long), vec(e, y, z + long), vec(e, y, z), normal=vec(way, 0, 0))
            z += long


def wales(k, gate):
    """Baulks of oak along the walls outside the leaves, for the timber to go along. It has worn them pale and hollow. They end
    a metre before the fire of the watch."""
    free = {north: ((-9.35, -5.75), (-3.75, -0.45)), south: ((-11.2, -7.2), (-7.17, -3.0))}
    for side, spans in free.items():
        s = side(gate)
        for a, b in spans:
            n = max(1, round((b - a) / 1.5))
            us = np.linspace(a, b, n + 1)
            for u0, u1 in zip(us, us[1:]):
                # Two faces in front, for its upper edge is gone.
                w0, w1 = (0.10 + 0.035 * abs(noise([(u * 1.3, 0.0, 1.0)], 7)[0]) for u in (u0, u1))
                for low, high, d0, d1, e0, e1, tone in ((1.02, 1.24, 0.15, 0.15, 0.15, 0.15, 0.95), (1.24, 1.42, 0.15, 0.15, w0 - 0.03, w1 - 0.03, 2.5)):
                    k.tint(k.oak, OAK * tone, 0.10)
                    k.oak.quad(s.at(u0, low, d0), s.at(u1, low, d1), s.at(u1, high, e1), s.at(u0, high, e0), normal=s.way(0, 0.3 if low > 1.1 else 0, 1), long=0)
            for y, d, way in ((1.02, 0.15, (0, -1)), (1.42, 0.08, (0, 1))):
                k.oak.quad(s.at(a, y, 0), s.at(b, y, 0), s.at(b, y, d), s.at(a, y, d), normal=s.way(*way, 0), long=0)
            for u, way in ((a, -1), (b, 1)):
                k.tint(k.oak, OAK * 1.5, 0.1)
                k.oak.quad(s.at(u, 1.02, 0), s.at(u, 1.02, 0.15), s.at(u, 1.40, 0.10), s.at(u, 1.40, 0), normal=s.way(way, 0, 0))
            for u in np.arange(a + 0.45, b - 0.2, 1.45):
                k.plain(k.iron, s.frame(u, 0, 0), (-0.035, 0.035), (1.00, 1.27), (0.14, 0.162), RUST, skip="b")
                parts.nail(k, s, u, 1.13, 0.162, 0.032)


# Who goes on foot.


def wicket(k, gate):
    s, (x, wide, high) = north(gate), WICKET
    k.dark.brush = vec(0.05, 0.045, 0.04)
    back = -0.30
    k.cut.brush, k.cut.shift = CUT * 0.5, np.zeros(2)
    for p, q, way in (((x - wide / 2, 0), (x - wide / 2, high), (1, 0)), ((x + wide / 2, 0), (x + wide / 2, high), (-1, 0)), ((x - wide / 2, high), (x + wide / 2, high), (0, -1))):
        k.cut.quad(s.at(*p, 0), s.at(*q, 0), s.at(*q, back), s.at(*p, back), normal=s.way(*way, 0))
    k.plain(k.cut, s.frame(x, 0, 0), (-wide / 2 - 0.05, wide / 2 + 0.05), (0, 0.10), (back, 0.04), CUT * 0.62, skip="bd")
    for i in range(5):
        a = x - wide / 2 + wide * i / 5
        parts.board(k, s, (a + 0.006, a + wide / 5 - 0.006), (0.10, high), back + 0.05 + 0.006 * (i % 2), OAK * k.r.uniform(1.1, 1.5))
    k.dark.quad(s.at(x - wide / 2, 0.1, back + 0.03), s.at(x + wide / 2, 0.1, back + 0.03), s.at(x + wide / 2, high, back + 0.03), s.at(x - wide / 2, high, back + 0.03), normal=s.out)
    for y in (0.5, 1.72):
        parts.strap(k, s, x - wide / 2 + 0.02, x + wide / 2 - 0.12, y, back + 0.06, split=False)
    k.plain(k.cut, s.frame(x, high, 0), (-wide / 2 - 0.34, wide / 2 + 0.34), (0, 0.34), (0.0, 0.07), CUT * 0.95, skip="b")


def shelter(k, gate, wood):
    """A roof on brackets, where the loads are looked over and people wait for them to pass."""
    s, (a, b) = north(gate), (-9.3, -0.9)
    y, high, out = 2.98, 3.98, 1.42
    for u in np.linspace(a + 0.25, b - 0.25, 5):
        k.beam(s.at(u, y - 0.02, 0.0), s.at(u, y - 0.02, out - 0.02), 0.13, 0.15, OAK * 1.0, chip=0)
        # Nobody knocks a head on them.
        k.beam(s.at(u, y - 0.40, 0.06), s.at(u, y - 0.10, out - 0.62), 0.11, 0.13, OAK * 0.95, chip=0, ends=False)
        k.beam(s.at(u, y + 0.07, out - 0.06), s.at(u, high - 0.05, 0.02), 0.09, 0.11, OAK * 0.85, chip=0, ends=False)
    wood.rail(s.moved(out), (a, b), y + 0.05, 0.13, 0.14, OAK * 1.05, chip=0)
    low, top = (y + 0.10, out + 0.20), (high + 0.04, 0.0)
    n = 6
    k.slate.brush, k.slate.shift = vec(1, 1, 1) * 1.05, np.zeros(2)
    for u0, u1 in zip(np.linspace(a - 0.15, b + 0.15, n + 1), np.linspace(a - 0.15, b + 0.15, n + 1)[1:]):
        k.slate.face([s.at(u0, *low), s.at(u1, *low), s.at(u1, *top), s.at(u0, *top)], s.way(0, out, high - y), [(u0, 0), (u1, 0), (u1, -1.9), (u0, -1.9)], tones=list(k.r.uniform(0.85, 1.12, 4)))
    k.oak.brush = DARK * 0.5
    k.oak.quad(s.at(a - 0.15, low[0] - 0.05, low[1]), s.at(b + 0.15, low[0] - 0.05, low[1]), s.at(b + 0.15, top[0] - 0.05, 0), s.at(a - 0.15, top[0] - 0.05, 0), normal=s.way(0, -out, y - high))
    k.plain(k.oak, s.frame(), (a - 0.15, b + 0.15), (low[0] - 0.09, low[0] + 0.02), (low[1] - 0.02, low[1] + 0.01), OAK * 0.9, skip="b")
    # The frames that a block has to go through, if it is to pay as a small one, and what has been counted beside them.
    for u, w, h in ((-9.95, 0.95, 0.72), (-9.95, 0.62, 0.45), (-9.95, 0.34, 0.27)):
        for x0, x1, y0, y1 in ((u - w / 2, u + w / 2, 1.02, 1.05), (u - w / 2, u + w / 2, 1.02 + h, 1.05 + h), (u - w / 2, u - w / 2 + 0.03, 1.02, 1.05 + h), (u + w / 2 - 0.03, u + w / 2, 1.02, 1.05 + h)):
            k.plain(k.iron, s.frame(), (x0, x1), (y0, y1), (0.012, 0.045), RUST * 1.6, skip="b", spread=0.05)
    k.plain(k.oak, s.frame(), (-6.72, -5.72), (1.52, 2.36), (0.0, 0.035), OAK * 0.28, skip="b")
    k.cut.brush, k.cut.shift = vec(1.2, 1.2, 1.15), np.zeros(2)
    for row, count in enumerate((5, 5, 5, 3, 1)):
        for j in range(count):
            u, v = -6.60 + 0.10 * j, 2.19 - 0.15 * row
            k.cut.quad(*(s.at(u + e, v + f, 0.039) for e, f in ((0, 0), (0.013, 0), (0.024, 0.105), (0.011, 0.105))), normal=s.out)


GLYPHS = (
    ((0, 0, 0.5, 1), (0.5, 1, 1, 0), (0.5, 1, 0.5, 0.35)), ((0, 0, 1, 1), (0, 1, 1, 0), (0, 1, 1, 1)), ((0.5, 0, 0.5, 1), (0.5, 1, 1, 0.65), (0.5, 0.55, 1, 0.2)),
    ((0, 0, 0, 1), (0, 1, 1, 1), (1, 1, 1, 0.5)), ((0.5, 0, 0.5, 1), (0, 0.7, 1, 0.7), (0.2, 0, 0.8, 0)), ((0, 0.5, 0.5, 1), (0.5, 1, 1, 0.5), (1, 0.5, 0.5, 0), (0.5, 0, 0, 0.5)),
    ((0, 0, 0.5, 0.5), (1, 0, 0.5, 0.5), (0.5, 0.5, 0.5, 1)), ((0, 1, 0.5, 0), (0.5, 0, 1, 1), (0.25, 0.5, 0.25, 1)),
)


def stroke(k, s, p, q, d, wide):
    way = np.subtract(q, p)
    off = np.array((-way[1], way[0])) / max(np.hypot(*way), 1e-6) * wide / 2
    k.cut.face([s.at(*e, d) for e in (p + off, p - off, q - off * 0.7, q + off * 0.7)], s.out, [(0, 0), (0.02, 0), (0.02, 0.2), (0, 0.2)])


def marks(k, gate):
    """Each quarry has its mark. They are in red ochre, where the first load of the year was let in."""
    s = south(gate)
    for i in range(20):
        u, v, size = -10.8 + 0.78 * (i % 10) + k.r.normal(0, 0.10), 1.98 - 0.42 * (i // 10) * 0.9 + k.r.normal(0, 0.06), k.r.uniform(0.20, 0.32)
        if i // 10 and k.r.random() < 0.3:
            continue
        # Some years have washed off.
        k.cut.brush, k.cut.shift = vec(0.62, 0.20, 0.11) + vec(1.0, 1.25, 1.25) * k.r.uniform(0, 0.55), np.zeros(2)
        for a, b, c, d in GLYPHS[int(k.r.integers(len(GLYPHS)))]:
            stroke(k, s, np.array((u + a * size * 0.8, v + b * size)), np.array((u + c * size * 0.8, v + d * size)), 0.005, 0.024)


def folded(k, gate, way):
    """An outer leaf, folded back on the front of its tower. It has not been shut for as long as anyone knows. The boards go over
    the sills of the windows behind it, that stand out 14 cm."""
    s = Side((-DEEP, 0, way * gate.half), (0, 0, way), (-1, 0, 0))
    long, foot, tall, r = 11.8, 0.16, 6.3, k.r
    k.oak.brush, k.oak.shift = DARK * 0.12, np.zeros(2)
    k.oak.quad(s.at(0, foot, 0.12), s.at(long, foot, 0.12), s.at(long, tall, 0.12), s.at(0, tall, 0.12), normal=s.out)
    u = 0.0
    while u < long - 0.02:
        wide = r.uniform(0.30, 0.50)
        wide = long - u if long - u - wide < 0.2 else wide
        parts.board(k, s, (u + 0.009, u + wide - 0.009), (foot + abs(r.normal(0, 0.05)), tall - 0.02), 0.148 + r.uniform(-0.004, 0.004), OAK * r.uniform(0.95, 1.55) * vec(0.96, 0.99, 1.03))
        u += wide
    for a, b, y0, y1 in ((0, 0.30, foot, tall), (long - 0.28, long, foot, tall), (0, long, tall - 0.04, tall + 0.12), (0.30, long - 0.28, 3.0, 3.26)):
        k.plain(k.oak, s.frame(), (a, b), (y0, y1), (0.0, 0.165), OAK * 1.25, skip="b", spread=0.1)
    for y in (0.95, 4.7):
        parts.strap(k, s, -0.02, long * 0.8, y, 0.153)
    for y in (0.95, 3.13, 4.7):
        k.plain(k.iron, s.frame(0, y, 0), (-0.05, 0.34), (-0.13, 0.13), (0.16, 0.172), RUST, skip="b")
        k.pole(s.at(-0.05, y - 0.22, 0.11), s.at(-0.05, y + 0.22, 0.11), 0.055, RUST, k.iron, 6, 1.0)
    # What the setters-out of the quarries draw there in chalk: the stones of an arch, with their numbers.
    if way < 0:
        k.cut.brush, k.cut.shift = vec(1.15, 1.15, 1.12), np.zeros(2)
        c, low = np.array((5.4, 0.75)), 0.156
        ring = lambda t, q: c + q * np.array((cos(t), sin(t)))
        for q in (1.45, 1.95):
            for i in range(12):
                stroke(k, s, ring(pi * i / 12, q), ring(pi * (i + 1) / 12, q), low, 0.02)
        for i in range(10):
            stroke(k, s, ring(pi * i / 9, 1.45), ring(pi * i / 9, 1.95), low, 0.018)
        stroke(k, s, c - (2.2, 0), c + (2.2, 0), low, 0.016)
        stroke(k, s, c, c + (0, 2.25), low, 0.014)


def own(k, gate, openings):
    from frame import Carpenter
    from kit import Mason

    guards(k, gate)
    ribs(k, gate)
    wales(k, gate)
    wicket(k, gate)
    shelter(k, gate, Carpenter(k, Mason(k)))
    marks(k, gate)
    for way in (-1, 1):
        folded(k, gate, way)
    # What is under the lime is as grey as the rest of the gate.
    bare = CUT * 0.52
    scars(k, south(gate), (-11.6, -2.8), (1.48, 1.62), 9, 15, bare)
    scars(k, south(gate), (-11.6, -0.4), (2.55, 3.1), 15, 16, bare)
    scars(k, south(gate), (-11.6, -3.4), (3.3, 4.3), 8, 5, bare * 1.2)
    scars(k, north(gate), (-11.6, -9.5), (2.1, 3.6), 12, 17, bare)
    scars(k, north(gate), (-9.4, -5.8), (1.46, 1.52), 4, 18, bare)
    scars(k, north(gate), (-9.0, -0.6), (4.08, 4.45), 6, 7, bare * 1.2)
    for way in (-1, 1):
        s = Side((DEEP, 0, way * gate.half), (0, 0, way), (1, 0, 0))
        scars(k, s, (0.35, 3.2), (1.2, 4.0), 10, 8 + way, bare)


def leaf(k, gate, side):
    """Spikes, for there is only air over the leaves, and what the loads have done to them."""
    s = Side((0, 0, 0), (0, 0, side), (-1, 0, 0))
    high, long = gate.leaves.high, gate.leaves.long
    for u in np.arange(0.55, long - 0.2, 0.40):
        tip, w = high + 0.52 + k.r.uniform(-0.03, 0.02), 0.032
        c = [(-w, -w), (w, -w), (w, w), (-w, w)]
        k.iron.brush = RUST * 1.1
        for (a, b), (e, f) in zip(c, c[1:] + c[:1]):
            k.iron.face([s.at(u + a, high - 0.02, 0.13 + b), s.at(u + e, high - 0.02, 0.13 + f), s.at(u, tip, 0.13)], s.way((a + e) / 2, 0.004, (b + f) / 2), [(0, 0), (0.06, 0), (0.03, 0.5)])
    d = Side((-gate.leaves.thick / 2 + 0.058, 0, 0), (0, 0, side), (-1, 0, 0))
    scars(k, d, (0.6, long - 0.5), (1.1, 2.9), 14, 30 + side, OAK * 1.9, wood=True)


def store_afar(k, gate):
    """The crown from a hundred metres on: the row of dark arches, the merlons and the roof behind them."""
    half, foot = gate.half, gate.string
    crown = foot + 2.05
    for s, out in ((gate.country, 0.70), (gate.city, 0.24)):
        k.plain(k.cut, s.frame(), (-half, half), (foot - 0.22, foot + 0.02), (0.0, 0.24), CUT * 0.85, skip="blr", spread=0)
        if out > 0.5:
            k.dark.brush = vec(0.11, 0.10, 0.085)
            k.dark.quad(*(s.at(u, y, 0.10) for u, y in ((-half, foot), (half, foot), (half, foot + 1.36), (-half, foot + 1.36))), normal=s.out)
            for c in np.linspace(-half, half, 17):
                k.tint(k.cut, CUT * 0.80, 0)
                a, b = max(c - 0.21, -half), min(c + 0.21, half)
                k.cut.quad(*(s.at(u, y, 0.60) for u, y in ((a, foot), (b, foot), (b, foot + 0.90), (a, foot + 0.90))), normal=s.out)
        k.wall.brush, k.wall.shift = WALL * 0.96, np.zeros(2)
        low = foot + (1.18 if out > 0.5 else 0.0)
        k.wall.quad(*(s.at(u, y, out) for u, y in ((-half, low), (half, low), (half, crown + 0.1), (-half, crown + 0.1))), normal=s.out)
        wide = 2 * half / 10
        for i in range(10):
            c = -half + wide * (i + 0.5)
            k.plain(k.wall, s.frame(c, 0, 0), (-0.74, 0.74), (crown + 0.1, foot + 3.12), (out - 0.42, out), WALL * 0.92, skip="bd", spread=0)
        d = 2.35 - gate.deep
        k.oak.brush, k.oak.shift = OAK * 0.8, np.zeros(2)
        k.oak.quad(*(s.at(u, y, d) for u, y in ((-half, crown - 0.4), (half, crown - 0.4), (half, foot + 2.95), (-half, foot + 2.95))), normal=s.out)
        k.slate.brush, k.slate.shift = vec(1, 1, 1) * 0.97, np.zeros(2)
        e, r = foot + 2.90, foot + 5.28
        k.slate.face([s.at(-half, e, d + 0.45), s.at(half, e, d + 0.45), s.at(half, r, -gate.deep), s.at(-half, r, -gate.deep)], s.way(0, 2.8, 2.4), [(0, 0), (24, 0), (24, -3.6), (0, -3.6)])


def own_afar(k, gate):
    """The outer leaves, and the roof over those who wait."""
    for way in (-1, 1):
        s = Side((-DEEP, 0, way * gate.half), (0, 0, way), (-1, 0, 0))
        # The gaps between its boards make it as dark as that, and no two of them are alike.
        for i, tone in enumerate((0.72, 0.92, 0.80, 0.66, 0.95, 0.76, 0.88, 0.70)):
            k.plain(k.oak, s.frame(), (11.8 / 8 * i, 11.8 / 8 * (i + 1)), (0.16, 6.42), (0.0, 0.16), OAK * tone, skip="bd" + ("l" if i else "") + ("r" if i < 7 else ""), spread=0)
        for y in (0.95, 4.7):
            k.iron.brush = RUST
            k.iron.quad(*(s.at(u, v, 0.175) for u, v in ((0, y - 0.09), (9.4, y - 0.09), (9.4, y + 0.09), (0, y + 0.09))), normal=s.out)
    s = north(gate)
    k.slate.brush, k.slate.shift = vec(1, 1, 1) * 1.05, np.zeros(2)
    k.slate.face([s.at(-9.45, 3.08, 1.62), s.at(-0.75, 3.08, 1.62), s.at(-0.75, 4.02, 0), s.at(-9.45, 4.02, 0)], s.way(0, 1.42, 1), [(0, 0), (8.7, 0), (8.7, -1.9), (0, -1.9)])
    k.oak.brush = DARK * 0.5
    k.oak.face([s.at(-9.45, 3.03, 1.62), s.at(-0.75, 3.03, 1.62), s.at(-0.75, 3.97, 0), s.at(-9.45, 3.97, 0)], s.way(0, -1.42, -1), [(0, 0), (8.7, 0), (8.7, -1.9), (0, -1.9)])


def finish(gate, meshes, moving=False, afar=False):
    """The lime lies on everything that the wagons go past, thickest where the dust is thrown up, and less the higher and the farther in."""
    scar = meshes.pop("scar", None)
    for name, a in meshes.items():
        if name not in LIME or name.startswith("~"):
            continue
        p, n = a["p"].astype(float), a["n"]
        if moving:
            share = np.exp(-np.maximum(p[:, 1] - 1.2, 0) / 1.9) * 0.62
        else:
            fall = np.exp(-np.maximum(p[:, 1] - 3.0, 0) / 2.2)
            aside = np.exp(-np.maximum(np.abs(p[:, 2]) - gate.half - 0.1, 0) / 5.0)
            share = (0.60 if name == "oak" else 0.95) * fall * aside * (np.abs(p[:, 0]) < DEEP + 0.8)
            # They whitewash the vault, so that the porters see what is on top of a load.
            # The plain form has only the two edges of it.
            under = (np.abs(p[:, 0]) < gate.deep + (0.2 if afar else -0.1)) & (n[:, 1] < -0.3) & (p[:, 1] > 8.4) & (p[:, 1] < 11.2)
            share = np.where(under, 0.80, share)
            share = np.where(p[:, 1] < 0.06, 0.45, share)
        cloud = noise(p * (0.55, 0.35, 0.55), gate.seed) * 0.6 + noise(p * (1.7, 0.8, 1.7), gate.seed + 1) * 0.4
        share = np.clip(share * (0.86 + 0.62 * cloud), 0, 0.92)[:, None]
        # Not what is painted, cut or chalked on it.
        c = a["c"][:, :3]
        plain = (np.ptp(c, axis=1) < 0.55 * np.maximum(c.max(1), 1e-6))[:, None]
        a["c"][:, :3] = np.where(plain, c * (1 - share) + LIME[name] * share, c).astype(np.float32)
    if scar:
        a = meshes["oak" if moving else "cut"]
        first = len(a["p"])
        for key in ("p", "n", "uv", "c"):
            a[key] = np.concatenate([a[key], scar[key]])
        a["i"] = np.concatenate([a["i"], scar["i"] + np.uint32(first)])
        a.pop("s", None)
