"""The fronts along the Cut: what the houses carry out over the banks of the street.

    uv run --no-project --with numpy python scripts/tally/cut.py

prints how much there is of it. No house gets higher: eaves and ridges are those of
`building_verticals` and `add_building_roof` in src/city/mod.rs. People walk close along the walls, so
nothing stands on the ground, and what is lower than `CLEAR` lies within `FLAT` of the wall.

A front counts from the floor of its house, which the game lifts. In the city that climbs, the street
lies up to 4 m over the floors on its west side, behind a wall. `cut_ground.json` has the ground there,
by the floor of each house, and one front clears it in both cities.
"""
import json
import sys
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

from bridge import awning  # noqa: E402
from frame import DARK, LIME, OAK, OLD, Carpenter  # noqa: E402
from kit import UP, Arch, Kit, Mason, Side, unit, vec  # noqa: E402
from square import SACKING, bundle  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
GROUND = json.loads((Path(__file__).resolve().parent / "cut_ground.json").read_text())
MIDDLE = -213.5
STOREY = 3.15
CLEAR, FLAT, BANK = 2.6, 0.16, 0.28
WEST = [f"omb_f{n:04}" for n in range(6, 20)]
EAST = [f"omb_f{n:04}" for n in range(37, 49)]
LEVEL, TERRACES = 1, 2
# Over this the game's roofs sail past their walls.
EAVES, VERGE = 0.42, 0.30
CLOTHS = [vec(0.40, 0.17, 0.13), vec(0.52, 0.48, 0.42), vec(0.40, 0.33, 0.26), vec(0.24, 0.24, 0.24), vec(0.30, 0.24, 0.18), vec(0.62, 0.58, 0.52)]
LIMES = [LIME * 1.35, LIME * vec(1.28, 1.16, 0.96), LIME * vec(1.02, 0.97, 0.87), LIME * vec(1.20, 1.03, 0.88), LIME * vec(0.86, 0.81, 0.73)]
STONE = vec(0.80, 0.74, 0.64)
# A bridge of timber from one house to another, at this height over the floor of the first. That is
# more than 5 m over the street in both cities.
BRIDGES = [("omb_f0015", "omb_f0045", -119.0, 9.75), ("omb_f0010", "omb_f0039", -48.2, 8.85)]


class House:
    """A house of the plan, by the wall it has on the street."""

    def __init__(self, plan):
        p = np.array(plan["polygon"], float)
        (x0, z0), (x1, z1) = p.min(0), p.max(0)
        self.id, self.levels, self.use = plan["id"], plan["levels"], plan["use"]
        self.west = (x0 + x1) / 2 < MIDDLE
        self.wide, self.deep = z1 - z0, x1 - x0
        self.face = x1 if self.west else x0
        self.eave = self.levels * STOREY + 0.45
        self.rise = min(max(min(self.wide, self.deep) * 0.32 + 0.65, 1.25), 4.2)
        # The ridge goes along the longer side, so the gable is towards the street.
        assert self.wide <= self.deep, self.id
        self.mid = (z0 + z1) / 2
        # The bank lies 0.28 m over the floors in the level city.
        self.under = {key: max(v, BANK) if key in ("reach", "cloth", "street") else v for key, v in GROUND[self.id].items()}
        way = 1 if self.west else -1
        # `u` runs along the street from the middle of the house, and `d` out over the bank.
        self.side = Side((self.face - MIDDLE, 0, self.mid), (0, 0, way), (way, 0, 0))
        # What of the wall below is covered, for the windows that the game puts there.
        self.covered = []


def houses():
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    by_id = {b["id"]: b for b in plan["buildings"]}
    return [House(by_id[name]) for name in WEST + EAST]


class Framer(Carpenter):
    """The same carpenter, but for walls that nobody sees from behind. High up the edges are sharp."""

    fine = True

    def timber(self, a, b, wide, deep, base, out, ends=False, cut=0.0):
        k, m = self.k, self.k.oak
        k.tint(m, base, 0.16)
        axis, long = unit(b - a), float(np.linalg.norm(b - a))
        across = unit(np.cross(axis, out))
        w, h, c = wide / 2, deep / 2, 0.013 if self.fine else 0.0
        ring = [(-w, -h), (-w, h - c), (-w + c, h), (w - c, h), (w, h - c), (w, -h)] if c else [(-w, -h), (-w, h), (w, h), (w, -h)]
        steps = np.linspace(0, 1, max(1, round(long / cut)) + 1) if cut else (0.0, 1.0)
        run = 0.0
        for p, q in zip(ring, ring[1:]):
            side = hypot(q[0] - p[0], q[1] - p[1])
            way = across * (p[1] - q[1]) + out * (q[0] - p[0])
            for s, t in zip(steps, steps[1:]):
                at = lambda e, v: a + (b - a) * v + across * e[0] + out * e[1]
                m.face([at(p, s), at(q, s), at(q, t), at(p, t)], way, [(run, -s * long), (run + side, -s * long), (run + side, -t * long), (run, -t * long)])
            run += side
        if ends:
            for e, way in ((a, -axis), (b, axis)):
                m.face([e + across * x + out * y for x, y in ((-w, -h), (-w, h), (w, h), (w, -h))], way, [(-w, -h), (-w, h), (w, h), (w, -h)])

    def stud(self, s, u, y, wide=0.19, deep=0.16, base=OLD, d=0.0, chip=0.0, cut=0.0):
        self.timber(s.at(u, y[0], d), s.at(u + self.k.r.uniform(-0.015, 0.015), y[1], d), wide, deep, base, s.out)

    def rail(self, s, u, y, high=0.20, deep=0.18, base=OLD, d=0.0, chip=0.0, ends=True, cut=3.4):
        self.timber(s.at(u[0], y, d), s.at(u[1], y, d), high, deep, base, s.out, ends, cut)

    def brace(self, s, a, b, wide=0.16, deep=0.13, base=OLD, d=0.0):
        self.timber(s.at(*a, d), s.at(*b, d), wide, deep, base, s.out)

    def window(self, s, c, f, w, h, kind, base=OLD):
        k = self.k
        if kind == "open":
            return super().window(s, c, f, w, h, "open" if self.fine else "bare", base)
        a, b = c - w / 2, c + w / 2
        self.mason.hollow(s, (a, b), (f, f + h), 0.4, sides=k.oak, back=0.05)
        if kind in ("half", "shutters"):
            self.shutter(s, a, f, w * 0.5, h, -1, k.r.uniform(120, 165), base)
            self.shutter(s, b, f, w * 0.5, h, 1, k.r.uniform(120, 165) if kind == "shutters" else k.r.uniform(8, 25), base)
        # The leads are seen from the street only.
        k.tint(k.iron, (1.3, 1.2, 1.1), 0.1)
        n, m, t = max(2, round(w / 0.24)), max(2, round(h / 0.28)), 0.013
        for i in range(1, n):
            x = a + w * i / n
            k.iron.quad(s.at(x - t, f, -0.09), s.at(x + t, f, -0.09), s.at(x + t, f + h, -0.09), s.at(x - t, f + h, -0.09), normal=s.out)
        for j in range(1, m):
            y = f + h * j / m
            k.iron.quad(s.at(a, y - t, -0.088), s.at(b, y - t, -0.088), s.at(b, y + t, -0.088), s.at(a, y + t, -0.088), normal=s.out)

    def knee(self, s, u, y, out, drop, base=OLD, wide=0.15):
        n = 4 if self.fine else 3
        p = [(0.05 + (out - 0.05) * (1 - cos(t)), y - drop + drop * sin(t)) for t in np.linspace(0, pi / 2, n + 1)]
        tone = base * self.k.r.uniform(0.85, 1.15)
        for a, b in zip(p, p[1:]):
            way = unit(s.at(u, b[1], b[0]) - s.at(u, a[1], a[0]))
            under = np.cross(way, s.along)
            self.timber(s.at(u, a[1], a[0]), s.at(u, b[1], b[0]), wide, 0.17, tone, under if under[1] < 0 or under @ s.out > 0 else -under)
        self.timber(s.at(u, y - drop - 0.22, 0.07), s.at(u, y, 0.07), wide * 0.95, 0.14, base, s.out, ends=True)

    def jetty(self, s, u, y, out, step=0.95, base=OLD, high=0.22, knees=True, drop=1.0, plank=True):
        n = max(1, round((u[1] - u[0]) / step))
        for i in range(n + 1):
            x = u[0] + 0.12 + (u[1] - u[0] - 0.24) * i / n
            a, b = s.at(x, y + high / 2, 0), s.at(x, y + high / 2, out + self.k.r.uniform(0.03, 0.10))
            self.timber(a, b, 0.17, high, base, -UP, ends=True)
            if knees and i % 2 == 0:
                self.knee(s, x, y, out * 0.86, drop, base)
        self.k.tint(self.k.oak, base * 0.55, 0.05)
        for a, b in zip(np.linspace(*u, 4), np.linspace(*u, 4)[1:]):
            self.k.oak.quad(s.at(a, y + high, -0.05), s.at(b, y + high, -0.05), s.at(b, y + high, out), s.at(a, y + high, out), normal=-UP)

    def shutter(self, s, u, y, wide, high, way, angle, base):
        k, a = self.k, angle * pi / 180
        along = s.way(-way * cos(a), 0, sin(a))
        leaf = Side(s.at(u, y, 0.09), along, np.cross(along, UP))
        for i in range(3):
            k.tint(k.oak, base * 1.12, 0.16)
            x0, x1 = wide * i / 3 + 0.004, wide * (i + 1) / 3 - 0.004
            for d in (-0.018, 0.018):
                k.oak.quad(leaf.at(x0, 0.02, d), leaf.at(x1, 0.02, d), leaf.at(x1, high - 0.03, d), leaf.at(x0, high - 0.03, d), normal=leaf.out * d)
        k.tint(k.oak, base * 0.8, 0.1)
        for h in (0.18, 0.82):
            for d in (-0.036, 0.036):
                k.oak.quad(leaf.at(0, high * h - 0.05, d), leaf.at(wide - 0.02, high * h - 0.05, d), leaf.at(wide - 0.02, high * h + 0.05, d), leaf.at(0, high * h + 0.05, d), normal=leaf.out * d, long=0)

    def boards(self, s, u, y, holes, base):
        """Upright planks, black with tar and age, around the windows."""
        k = self.k
        k.tint(k.oak, base * 0.3, 0.02)
        x = u[0]
        while x < u[1] - 0.02:
            to = min(x + k.r.uniform(0.19, 0.33), u[1])
            to = u[1] if u[1] - to < 0.12 else to
            free = [(y[0], y[1])]
            for a, b, lo, hi in holes:
                if a < to - 0.02 and x + 0.02 < b:
                    free = [(c, e) for q in free for c, e in ((q[0], min(q[1], lo)), (max(q[0], hi), q[1])) if e - c > 0.05]
            for lo, hi in free:
                k.tint(k.oak, base, 0.22)
                d = k.r.uniform(-0.02, 0.012)
                rows = np.linspace(lo, hi, max(1, round((hi - lo) / 1.3)) + 1)
                for a, b in zip(rows, rows[1:]):
                    k.oak.quad(s.at(x + 0.006, a, d), s.at(to - 0.006, a, d), s.at(to - 0.006, b, d), s.at(x + 0.006, b, d), normal=s.out)
            x = to
        for a, b, lo, hi in holes:
            for v in (a - 0.07, b + 0.07):
                self.stud(s, v, (lo - 0.1, hi + 0.1), 0.14, 0.10, base * 1.2, 0.02)
            self.rail(s, (a - 0.16, b + 0.16), lo - 0.07, 0.14, 0.16, base * 1.2, 0.03)
            self.rail(s, (a - 0.12, b + 0.12), hi + 0.07, 0.14, 0.12, base * 1.2, 0.02)


def front(k, h, r):
    """Everything that a house carries. Gives how far it reaches at its top, and where the first storey begins."""
    wood = Framer(k, Mason(k))
    s, half = h.side, h.wide / 2 - 0.06
    lime = LIMES[int(r.choice(5, p=[0.28, 0.22, 0.2, 0.18, 0.12]))] * r.uniform(0.88, 1.08)
    oak = OLD * r.uniform(0.42, 0.72)
    # A wide house was once two, and one half of it reaches farther out.
    parts = [(-half, half, 0.0)]
    if h.wide > 10.3:
        split, more = r.uniform(-0.14, 0.14) * h.wide, r.uniform(0.32, 0.5)
        parts = [(-half, split, 0.0), (split, half, more)] if r.random() < 0.5 else [(-half, split, more), (split, half, 0.0)]
    low = max(STOREY - 0.14, h.under["reach"] + 3.04)
    step = r.uniform(1.15, 1.45) if h.levels == 2 else r.uniform(0.95, 1.2)
    outs = [step]
    for _ in range(2, h.levels):
        outs.append(min(outs[-1] + r.uniform(0.38, 0.6), 2.05))
    boarded = r.random(h.levels + 1) < np.array([0, 0.05, 0.2, 0.2, 0.25])[: h.levels + 1]
    limes = [lime, lime * r.uniform(0.78, 0.95) if len(parts) > 1 else lime]
    for n, (a, b, more) in enumerate(parts):
        other = parts[1 - n][2] if len(parts) > 1 else 0.0
        for storey in range(1, h.levels):
            wood.fine, wood.grid = storey == 1, 0.62 if storey == 1 else 1.0
            before = outs[storey - 2] + more if storey > 1 else 0.0
            out = outs[storey - 1] + more
            foot = low if storey == 1 else STOREY * storey - 0.14
            head = STOREY * (storey + 1) - 0.14 if storey + 1 < h.levels else h.eave - 0.2
            if out - before > 0.05:
                wood.jetty(s.moved(before), (a, b), foot, out - before, 1.05, base=oak * 0.9, drop=0.55 if storey == 1 else 0.75)
            storey_wall(k, wood, h, s.moved(out), (a, b), (foot + 0.22, head), storey, r, oak, limes[n], boarded[storey])
            for e, way in ((a, -1), (b, 1)):
                inner = outs[storey - 1] + other if abs(e) < half - 0.01 else 0.0
                if out - inner > 0.05:
                    end = Side(s.at(e, 0, 0), s.out, s.along * way)
                    wood.framed(end, (inner, out), (foot + 0.22, head), (), 1.3, base=oak, lime=limes[n] * 0.92, seed=int(r.integers(90)))
    top = outs[-1] + max(p[2] for p in parts)
    peak = top + r.uniform(0.28, 0.42)
    wood.fine = False
    for a, b, more in parts:
        wood.jetty(s.moved(outs[-1] + more), (a, b), h.eave - 0.2, peak - outs[-1] - more, 1.2, base=oak * 0.9, high=0.2, drop=0.4)
    gable(k, wood, h, half, peak, r, oak, lime, boarded[-1])
    return outs[0] + min(p[2] for p in parts), outs[-1], peak, low, parts


def storey_wall(k, wood, h, face, u, y, storey, r, oak, lime, boarded):
    """A row of windows, or a great hatch for goods, with braces or boards between."""
    (a0, b0), (foot, head) = u, y
    wide, tall = b0 - a0, head - foot
    count = max(1, round(wide / 2.7))
    windows, at = [], []
    hatch = h.use in ("storage", "trade", "workshop", "industrial") and r.random() < (0.55 if storey == 1 else 0.2)
    for i in range(count):
        u = a0 + wide * (i + 0.5) / count + r.uniform(-0.2, 0.2) * (count > 1)
        big = hatch and i == count // 2
        w, high = (1.45, 1.7) if big else (r.choice([0.85, 1.05, 1.5]), r.choice([1.05, 1.3]))
        sill = 0.45 if big else 0.92
        high = min(high, tall - sill - 0.35)
        if high < 0.55:
            continue
        windows.append((u, foot + sill, w, high, "open" if big else r.choice(["lattice", "half", "shutters", "open"], p=[0.45, 0.2, 0.25, 0.1])))
        at.append((u - w / 2, u + w / 2))
    if boarded:
        holes = [(c - w / 2, c + w / 2, f, f + t) for c, f, w, t, _ in windows]
        wood.boards(face, (a0, b0), (foot - 0.12, head), holes, oak * r.uniform(0.55, 0.8))
        for c, f, w, t, kind in windows:
            wood.window(face, c, f, w, t, kind, oak)
        return
    braces = []
    edges = [a0, *(e for pair in at for e in pair), b0]
    cross = r.random() < 0.4
    for i, (a, b) in enumerate(zip(edges[::2], edges[1::2])):
        if b - a > 0.95:
            lo, hi = a + 0.2, min(b - 0.2, a + 1.45)
            way = i % 2 if not cross else 0
            braces.append((lo, foot + 0.24, hi, head - 0.22) if way else (hi, foot + 0.24, lo, head - 0.22))
            if cross and r.random() < 0.7:
                braces.append((lo, foot + 0.24, hi, head - 0.22))
    wood.framed(face, (a0, b0), (foot, head), windows, 1.15, mid=foot + 0.84 if r.random() < 0.55 else None, braces=braces, base=oak, lime=lime, seed=int(r.integers(90)))


def gable(k, wood, h, half, out, r, oak, lime, boarded):
    """The gable of the house, moved out with its roof."""
    s = h.side
    face = s.moved(out)
    peak = h.eave + h.rise
    slope = h.rise / (h.wide / 2)
    share = lambda y: 1 - (y - h.eave) / h.rise
    if boarded:
        x = -half
        while x < half - 0.02:
            to = min(x + r.uniform(0.2, 0.33), half)
            tops = [h.eave + h.rise * (1 - abs(v) / half) for v in (x, to)]
            k.tint(k.oak, oak * 0.65, 0.22)
            d = r.uniform(-0.03, 0.0)
            k.oak.face([face.at(x + 0.005, h.eave, d), face.at(to - 0.005, h.eave, d), face.at(to - 0.005, tops[1], d), face.at(x + 0.005, tops[0], d)], s.out, [(x, 0), (to, 0), (to, h.eave - tops[1]), (x, h.eave - tops[0])])
            x = to
    else:
        # Corners in the middle of the wall too, or all of it would have the shade under the tiles.
        k.plaster.brush, k.plaster.shift = lime * 0.95, r.uniform(0, 1, 2)
        ys, across = np.linspace(h.eave, peak, 6), (-1, -0.72, -0.36, 0, 0.36, 0.72, 1)
        for y0, y1 in zip(ys, ys[1:]):
            for a, b in zip(across, across[1:]):
                ring = [(a * half * share(y0), y0), (b * half * share(y0), y0), (b * half * share(y1), y1), (a * half * share(y1), y1)]
                k.plaster.face([face.at(u, y, -0.055) for u, y in ring], s.out, [(u, -y) for u, y in ring], tones=[0.82 + 0.18 * share(y) for _, y in ring])
        for t in (0.0, -0.34, 0.34, -0.66, 0.66):
            wood.stud(face, half * t, (h.eave, h.eave + h.rise * (1 - abs(t)) - 0.1), 0.16, 0.15, oak)
        y = h.eave + h.rise * 0.45
        wood.rail(face, (-half * share(y), half * share(y)), y, 0.15, 0.14, oak, -0.004)
    wood.rail(face, (-half, half), h.eave + 0.10, 0.2, 0.2, oak, 0.015)
    if h.rise > 2.0:
        # A hatch to the loft, shut.
        hatch = face.moved(0.07).frame(0, h.eave + 0.42, 0)
        w, t = 0.42, min(1.15, h.rise * 0.42)
        for i in range(3):
            k.plain(k.oak, hatch, (-w + 2 * w * i / 3 + 0.005, -w + 2 * w * (i + 1) / 3 - 0.005), (0, t), (-0.05, 0.03), oak * 0.8, spread=0.2, skip="b")
        for v in (0.15, 0.8):
            k.plain(k.oak, hatch, (-w, w), (t * v, t * v + 0.1), (0.03, 0.055), oak * 1.1, skip="b", grain=0)
    for way in (-1, 1):
        # The tiles go on from the roof behind, at its own pitch.
        e = way * (h.wide / 2 + EAVES)
        low = h.eave - EAVES * slope
        near, far = out + 0.5, VERGE - 0.12
        wood.slope(s.at(e, low + 0.05, near), s.at(e, low + 0.05, far), s.at(0, peak + 0.05, far), s.at(0, peak + 0.05, near), sag=0.02, step=1.15, seed=int(r.integers(90)), verge="l")
        wood.brace(face.moved(0.40), (e, low - 0.06), (0, peak - 0.05), 0.24, 0.06, oak * 0.8)
    wood.ridge(s.at(0, peak + 0.07, out + 0.5), s.at(0, peak + 0.07, VERGE - 0.12), sag=0.02)


def below(k, h, r):
    """The wall that people walk along: stone round the door, gates and stalls. All of it lies flat."""
    s, half, mason = h.side, h.wide / 2, Mason(k)
    rooms = [(-half + 0.25, half - 0.25)]
    if h.under["door"]:
        rooms = [(-half + 0.25, -1.3), (1.3, half - 0.25)]
        f = s.frame(0, 0, 0)
        for way in (-1, 1):
            y = 0.0
            for i in range(7):
                long = 0.36 if i % 2 else 0.24
                x = sorted((way * 0.71, way * (0.71 + long)))
                k.block(f, x, (y + 0.004, y + 0.354), (-0.02, 0.11 + 0.012 * (i % 2)), STONE * r.uniform(0.85, 1.05), 0.02, skip="b")
                y += 0.358
        for x0, x1, y1 in ((-1.02, -0.3, 2.82), (-0.29, 0.29, 2.9), (0.3, 1.02, 2.82)):
            k.block(f, (x0, x1), (2.53, y1), (-0.02, 0.13), STONE * r.uniform(0.85, 1.05), 0.022, skip="b")
    for a, b in rooms:
        if b - a < 2.7 or h.use == "residential" and r.random() < 0.6:
            continue
        for n in range(2 if b - a > 7.5 else 1):
            lo, hi = (a, b) if b - a <= 7.5 else ((a, (a + b) / 2) if n == 0 else ((a + b) / 2, b))
            u = (lo + hi) / 2 + r.uniform(-0.3, 0.3) * (hi - lo > 3.6)
            if h.use in ("storage", "workshop", "industrial") or r.random() < 0.3:
                gate(k, mason, s, u, r)
                h.covered.append((u - 1.4, u + 1.4))
            else:
                wide = min(hi - lo - 0.5, r.uniform(2.2, 3.0))
                stall(k, s, u, wide, r)
                h.covered.append((u - wide / 2 - 0.2, u + wide / 2 + 0.2))


def gate(k, mason, s, u, r):
    """The gate of a warehouse, shut, under a round arch of cut stone."""
    arch = Arch(u, 1.55, 1.05, 1.02)
    mason.ring(s, arch, (0.0, 0.29), (0.0, 0.12), 11, STONE * 0.9, legs=1.55)
    tone = OAK * r.uniform(0.4, 0.6)
    edge = np.linspace(-1.05, 1.05, 10)
    high = lambda x: 1.55 + 1.02 * max(0.0, 1 - (x / 1.05) ** 2) ** 0.5
    for x0, x1 in zip(edge, edge[1:]):
        k.tint(k.oak, tone, 0.2)
        ring = [(x0 + 0.006, 0.03), (x1 - 0.006, 0.03), (x1 - 0.006, high(x1)), ((x0 + x1) / 2, high((x0 + x1) / 2)), (x0 + 0.006, high(x0))]
        k.oak.face([s.at(u + x, y, 0.035) for x, y in ring], s.out, [(x, -y) for x, y in ring])
    f = s.frame(u, 0, 0)
    k.plain(k.dark, f, (-0.012, 0.012), (0.03, 2.5), (0.0, 0.04), (0.05, 0.045, 0.04), skip="b")
    for way in (-1, 1):
        for y in (0.42, 1.5):
            x = sorted((way * 0.06, way * 1.0))
            k.plain(k.oak, f, x, (y, y + 0.17), (0.03, 0.075), tone * 0.85, skip="b", grain=0)
            x = sorted((way * 0.25, way * 1.03))
            k.plain(k.iron, f, x, (y + 0.22, y + 0.275), (0.03, 0.05), (1.0, 0.85, 0.75), skip="b", grain=0)


def stall(k, s, u, wide, r):
    """The window of a shop: a deep frame with shelves, and what is sold on them."""
    f = s.frame(u, 0, 0)
    a, foot, head = wide / 2, 0.92, 2.42
    tone = OAK * r.uniform(0.5, 0.75)
    k.plain(k.dark, f, (-a, a), (foot, head), (0.0, 0.012), (0.10, 0.085, 0.07), skip="lrdub")
    for x in (-a, a):
        k.plain(k.oak, f, (x - 0.08, x + 0.08), (0.0, head + 0.12), (0, 0.15), tone, skip="bd")
    k.plain(k.oak, f, (-a - 0.08, a + 0.08), (head, head + 0.18), (0, 0.155), tone, skip="b", grain=0)
    k.plain(k.oak, f, (-a, a), (foot - 0.12, foot), (0, 0.155), tone * 1.1, skip="b", grain=0)
    # The boards under the counter.
    n = max(4, round(wide / 0.28))
    for i in range(n):
        k.plain(k.oak, f, (-a + wide * i / n + 0.09 * (i == 0) + 0.005, -a + wide * (i + 1) / n - 0.09 * (i == n - 1) - 0.005), (0.02, foot - 0.12), (0, 0.06), tone * 0.8, spread=0.2, skip="bdu")
    k.plain(k.oak, f, (-a, a), (1.62, 1.66), (0, 0.13), tone, skip="b", grain=0)
    for shelf in (foot, 1.66):
        x = -a + 0.25
        while x < a - 0.2:
            size, high = r.uniform(0.045, 0.062), r.uniform(0.13, 0.42)
            if r.random() < 0.55:
                k.pole(f.at(x, shelf, 0.075), f.at(x, shelf + high, 0.075), size, vec(0.62, 0.34, 0.22) * r.uniform(0.6, 1.3), k.clay, 6, r.uniform(0.6, 1.0))
            else:
                k.plain(k.sack, f, (x - 0.12, x + 0.12), (shelf, shelf + high * 0.6), (0.02, 0.13), CLOTHS[int(r.integers(6))], skip="bd")
            x += r.uniform(0.2, 0.42)
    for x in (-a / 3, a / 3):
        k.plain(k.oak, f, (x - 0.035, x + 0.035), (foot, head), (0.10, 0.15), tone, skip="bdu")


def arm(k, h, u, out, high, low, r):
    """A beam out over the street with a load that has stopped on its way up."""
    s = h.side
    reach = r.uniform(4.5, 5.4)
    k.beam(s.at(u, high, -0.4), s.at(u, high + 0.55, reach), 0.26, 0.32, OAK * 0.55, chip=0.025, cut=1.4)
    for y, far in ((1.9, 0.62), (1.0, 0.36)):
        k.beam(s.at(u, high - y, out + 0.05), s.at(u, high + 0.55 * far, reach * far), 0.17, 0.2, OAK * 0.5, chip=0.016)
    tip = s.frame(u, high + 0.33, reach - 0.3)
    k.pulley(tip, 0.21, OLD * 0.5)
    size = (r.uniform(1.15, 1.5), r.uniform(0.75, 0.95), r.uniform(0.95, 1.2))
    load = s.frame(u, low, reach - 0.3)
    bundle(k, load, size, SACKING * r.uniform(0.75, 1.1), int(r.integers(900)), n=6)
    knot = load.at(0, size[1] + 1.05, 0)
    for a in (-1, 1):
        for b in (-1, 1):
            k.rope([knot, load.at(a * size[0] * 0.52, size[1] * 0.92, b * size[2] * 0.52), load.at(a * size[0] * 0.5, 0.02, b * size[2] * 0.5)], 0.021)
    k.rope([tip.at(0, -0.3, 0), knot], 0.027)
    k.rope([tip.at(0, -0.1, -0.15), s.at(u, high - 0.9, out + 0.1)], 0.02, slack=0.12)


def crossing(k, west, east, z, y, r):
    """A foot bridge of two great timbers from house to house."""
    x0, x1 = west.face - MIDDLE + 0.9, east.face - MIDDLE - 0.9
    s = Side((0, 0, z), (1, 0, 0), (0, 0, 1))
    tone = OAK * 0.5
    sag = lambda x: -0.10 * (1 - (2 * (x - x0) / (x1 - x0) - 1) ** 2)
    ends = np.linspace(x0, x1, 7)
    for d in (-0.95, 0.95):
        for a, b in zip(ends, ends[1:]):
            k.beam(s.at(a, y - 0.24 + sag(a), d), s.at(b, y - 0.24 + sag(b), d), 0.30, 0.44, tone, chip=0.025, ends=False)
        for a, b in zip(ends, ends[1:]):
            k.beam(s.at(a, y + 1.0 + sag(a), d), s.at(b, y + 1.0 + sag(b), d), 0.13, 0.13, tone * 1.1, chip=0.012, ends=False)
        for x in np.linspace(x0 + 1.0, x1 - 1.0, 11):
            k.beam(s.at(x, y - 0.3 + sag(x), d * 1.16), s.at(x, y + 1.05 + sag(x), d * 1.16), 0.13, 0.12, tone * 1.05, up=s.out, chip=0.01)
        way = 1 if d > 0 else -1
        for a in np.arange(x0, x1 - 0.1, 1.45):
            for lo in (0.12, 0.52):
                k.plain(k.oak, s.frame(0, y + sag(a + 0.7), d), (a + 0.01, min(a + 1.44, x1)), (lo, lo + r.uniform(0.28, 0.34)), (-0.02, 0.02), tone * r.uniform(0.7, 1.1), grain=0)
        # Struts from the houses carry its ends.
        for x, side in ((x0, 1), (x1, -1)):
            k.beam(s.at(x, y - 2.35, d * 0.9), s.at(x + side * 4.6, y - 0.44 + sag(x + side * 4.6), d * 0.9), 0.24, 0.26, tone * 0.9, chip=0.02)
    for x in np.arange(x0, x1 - 0.1, 0.36):
        k.plain(k.oak, s.frame(0, y + sag(x), 0), (x + 0.008, x + 0.352), (-0.02, 0.035), (-1.12, 1.12), tone * r.uniform(0.7, 1.15), grain=0, spread=0.15)


def build():
    """The house, the cities that have it (all of it is in both), and its meshes by material."""
    made, by_id, deep = [], {}, {}
    for n, h in enumerate(houses()):
        k, r = Kit(4000 + n), np.random.default_rng(740 + n)
        near, top, peak, low, parts = front(k, h, r)
        below(k, h, r)
        by_id[h.id] = h
        hem = h.under["cloth"] + CLEAR + 0.12
        if low + 0.95 - hem > 0.75 and (h.use != "residential" or r.random() < 0.35):
            for a, b, more in parts:
                if r.random() < 0.8:
                    wide = min(b - a - 0.5, r.uniform(2.8, 5.2))
                    u = (a + b) / 2 + r.uniform(-0.5, 0.5) * (b - a - wide - 0.4)
                    awning(k, h.side.moved(near + more + 0.09), u - wide / 2, u + wide / 2, low + 1.05, hem, r.uniform(1.7, 2.1), CLOTHS[int(r.integers(len(CLOTHS)))], low + 0.15)
        if h.levels >= 3 and h.use in ("trade", "workshop", "storage", "tavern") and r.random() < 0.75:
            high = h.eave - 1.0
            floor = h.under["street"] + 3.6
            if high - floor > 1.6:
                hang = floor + r.uniform(0.0, 0.5) * (high - floor - 1.6)
                arm(k, h, r.uniform(-0.22, 0.22) * h.wide, top, high, hang, r)
        made.append((h, LEVEL | TERRACES, k))
    for a, b, z, y in BRIDGES:
        k = Kit(int(-z))
        crossing(k, by_id[a], by_id[b], z, y, np.random.default_rng(int(-z)))
        made.append((by_id[a], LEVEL | TERRACES, k))
    return [(h, cities, {name.rstrip("_"): b.arrays() for name, b in k.batches.items() if b.i}) for h, cities, k in made]


def checks(made):
    """What breaks the rules of the street: (house, how much, where)."""
    wrong = []
    for h, _, meshes in made:
        p = np.concatenate([a["p"] for a in meshes.values()]).astype(float)
        d = (p - h.side.o) @ h.side.out
        for near, limit, name in ((FLAT, "reach", "the wall"), (2.9, "cloth", "the front")):
            low = p[(d > near + 0.005) & (p[:, 1] < h.under[limit] + CLEAR - 0.005)]
            if len(low):
                wrong.append((h.id, name, len(low), round(float((h.under[limit] + CLEAR - low[:, 1]).max()), 2), round(float(d.max()), 2)))
        # Loads and bridges.
        far = p[(d > 3.9) & (p[:, 1] < h.eave - 1.2)]
        if len(far) and far[:, 1].min() - h.under["street"] < 3.5:
            wrong.append((h.id, "over the street", round(float(far[:, 1].min() - h.under["street"]), 2)))
    return wrong


if __name__ == "__main__":
    whole, kinds = 0, {}
    made = build()
    for h, cities, meshes in made:
        count = sum(len(a["i"]) for a in meshes.values())
        for name, a in meshes.items():
            kinds[name] = kinds.get(name, 0) + len(a["i"])
        whole += count
        print(f"{h.id} {'V' if h.west else 'O'} z {h.mid:7.1f} {h.wide:5.1f} m, {h.levels} floors, {h.use}: {count:6} triangles, covers {[(round(float(a), 1), round(float(b), 1)) for a, b in h.covered]}")
    print("all", whole, dict(sorted(kinds.items(), key=lambda e: -e[1])))
    for line in checks(made):
        print("WRONG", *line)
