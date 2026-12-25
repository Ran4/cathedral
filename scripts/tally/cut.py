"""The fronts along the Cut: what the houses carry out over the banks of the street.

    uv run --no-project --with numpy python scripts/tally/cut.py

prints how much there is of it, and what breaks the rules. No house gets higher: eaves and ridges are
those of `building_verticals` and `add_building_roof` in src/city/mod.rs, for a house without jetties
of its own. People walk close along the walls, so nothing stands on the ground but what lies within
`FLAT` of the wall, and all else is `CLEAR` over the bank.

A front counts from the floor of its house. In the city that climbs, the street lies up to 4 m over
the floors on its west side, behind a wall. `cut_ground.json` has the ground there with the bank on
it, by the floor of each house. The gates and the stalls stand on the ground, and the bridge meets its
two houses at other heights, so those are made once for each city.
"""
import json
import sys
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

from bridge import gate  # noqa: E402
from frame import LIME, OAK, OLD, Carpenter  # noqa: E402
from kit import UP, Arch, Kit, Mason, Side, unit, vec  # noqa: E402
from square import SACKING, bundle  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
GROUND = json.loads((Path(__file__).resolve().parent / "cut_ground.json").read_text())
MIDDLE = -213.5
STOREY = 3.15
CLEAR, FLAT, BANK = 2.6, 0.16, 0.28
# Under the bridge: over the way of the carts, and over the banks.
OVER_CARTS, OVER_BANKS = 5.5, 5.0
WEST = [f"omb_f{n:04}" for n in range(6, 20)]
EAST = [f"omb_f{n:04}" for n in range(37, 49)]
LEVEL, TERRACES = 1, 2
# How far the game's own roof sails past its walls, and how far these do beside a near neighbour.
EAVES, VERGE = 0.55, 0.32
# The rain map of the game has squares of two metres. The row at the wall reaches this far in.
BEHIND = -0.9
# These begin a storey up, over a wall of stone or plaster, on long knees.
HIGH = {"omb_f0007", "omb_f0012", "omb_f0014", "omb_f0019", "omb_f0039", "omb_f0043", "omb_f0047"}
# A closed bay stands out from these, and these have a roof with its eaves to the street.
BAYS = {"omb_f0008", "omb_f0010", "omb_f0011", "omb_f0013", "omb_f0037", "omb_f0041", "omb_f0043", "omb_f0039"}
PENTS = {"omb_f0009", "omb_f0011", "omb_f0042", "omb_f0043", "omb_f0019"}
# A beam with a load: where along the house, and what hangs in it.
ARMS = {"omb_f0018": (-0.24, "cask"), "omb_f0017": (0.25, "basket"), "omb_f0016": (0.24, "basket"), "omb_f0013": (0.0, "bale"), "omb_f0012": (0.22, "cask"), "omb_f0010": (0.1, "bale"), "omb_f0007": (-0.2, "basket"),
        "omb_f0047": (0.22, "bale"), "omb_f0046": (-0.24, "basket"), "omb_f0044": (0.25, "cask"), "omb_f0041": (0.1, "bale"), "omb_f0039": (0.0, "basket"), "omb_f0037": (-0.1, "bale")}
# Painted boards: where along the house, how high over its eaves the middle is, and the picture, by its
# row and column in `ombreval_shop_signs.png`. Most hang on the west side, which is the lower one in the
# city that climbs.
SIGNS = {"omb_f0018": [(0.27, 1.55, (2, 1))], "omb_f0017": [(-0.27, 1.75, (1, 3))], "omb_f0016": [(-0.24, 1.55, (2, 2))], "omb_f0014": [(0.0, 1.0, (2, 3))], "omb_f0013": [(-0.36, -1.2, (1, 2))],
         "omb_f0012": [(-0.25, 0.9, (0, 1))], "omb_f0010": [(0.33, -1.3, (2, 0))], "omb_f0019": [(0.0, -1.15, (1, 0))], "omb_f0044": [(-0.3, 0.7, (0, 3))], "omb_f0041": [(-0.28, 0.9, (1, 1))]}
# The plaster is old where a wall is seen from far away: this end of the house, from the street.
BARE = {"omb_f0047": 1}
# The bridge of timber: its houses, where it goes over, and its deck over the floor of the first.
WEST_END, EAST_END, BRIDGE_Z, DECK = "omb_f0015", "omb_f0045", -119.0, 10.15
# Great beams that hold two houses apart.
SHORES = [("omb_f0010", "omb_f0039", -48.2, 8.9), ("omb_f0017", "omb_f0047", -141.5, 0.0)]
# Shops stand on these walls whatever the dice say: they are in the middle of the old picture.
SHOPS = {"omb_f0045", "omb_f0046", "omb_f0038"}
# The great gate: half its breadth, where its arch begins and how much it rises.
GREAT = (1.42, 1.85, 1.35)
# A window in the wall under a high front: its foot over the floor, its breadth and its height.
WALL_PANE = (4.35, 0.84, 1.12)
# A block of stone with a grating stands before the wall here.
TAKEN = {"omb_f0046": (-4.2, -2.9)}
# What the pictures of the city have for a mean, so that a colour can be asked for as it will be seen.
CANVAS, PLASTER = vec(0.37, 0.254, 0.104), vec(0.378, 0.306, 0.182)
CLOTHS = [vec(0.150, 0.128, 0.100), vec(0.120, 0.105, 0.085), vec(0.185, 0.165, 0.135), vec(0.265, 0.240, 0.195), vec(0.095, 0.088, 0.080)]
MADDER = vec(0.175, 0.062, 0.048)
LIMES = [vec(0.34, 0.305, 0.245), vec(0.29, 0.25, 0.195), vec(0.235, 0.205, 0.165), vec(0.40, 0.37, 0.31), vec(0.17, 0.142, 0.110)]
STONE = vec(0.86, 0.72, 0.55)
NIGHT = vec(0.16, 0.14, 0.12)


class House:
    """A house of the plan, by the wall it has on the street."""

    def __init__(self, plan):
        p = np.array(plan["polygon"], float)
        (x0, z0), (x1, z1) = p.min(0), p.max(0)
        self.id, self.levels, self.use, self.plan = plan["id"], plan["levels"], plan["use"], plan
        self.west = (x0 + x1) / 2 < MIDDLE
        self.wide, self.deep = z1 - z0, x1 - x0
        self.face = x1 if self.west else x0
        self.eave = self.levels * STOREY + 0.45
        self.rise = min(max(min(self.wide, self.deep) * 0.32 + 0.65, 1.25), 4.2)
        # The ridge goes along the longer side, so the gable is towards the street.
        assert self.wide <= self.deep, self.id
        self.z = (z0, z1)
        self.mid, self.half = (z0 + z1) / 2, self.wide / 2 - 0.06
        self.under = GROUND[self.id]
        self.way = 1 if self.west else -1
        # `u` runs along the street from the middle of the house, and `d` out over the bank.
        self.side = Side((self.face - MIDDLE, 0, self.mid), (0, 0, self.way), (self.way, 0, 0))
        self.goods = self.use in ("storage", "trade", "workshop", "industrial")
        # What is covered of the wall below, as (u0, u1, y0, y1), and the windows of the front, as
        # (u, foot, breadth, height, how far out, how deep a room can be behind it). Those that are not out
        # at all are in the wall itself.
        # And what the rain meets, as (u0, u1, ridge, d0, d1, top, slope): how it falls on both sides of
        # the ridge, over the floor of the house.
        self.covered, self.panes, self.tents = [], [], []
        self.gap = [0.42, 0.42]

    def foot(self, u, city):
        """The ground by the wall."""
        if city == LEVEL:
            return BANK
        return float(np.interp(u, np.linspace(-self.wide / 2 + 0.1, self.wide / 2 - 0.1, 9), self.under["foot"]))


def stable(text):
    """As stable_hash in src/city/mod.rs."""
    h = 2166136261
    for c in text.encode():
        h = ((h ^ c) * 16777619) & 0xFFFFFFFF
    return h


def city_windows(plan, edge, door=False):
    """The windows that the game sets in a wall of a house (`plan_facade_openings`), as (metres from the
    first corner of the wall, middle, breadth, height)."""
    p = np.array(plan["polygon"], float)
    long = float(np.linalg.norm(p[(edge + 1) % len(p)] - p[edge]))
    made, own, eave = [], stable(plan["id"]), plan["levels"] * STOREY + 0.45
    if long < 3.2:
        return made
    count = int(min(4, max(1, (long - 1.0) // 4.2)))
    for floor in range(int(min(4, max(1, eave // STOREY)))):
        y = 2.05 + floor * STOREY
        if y + 0.75 >= eave:
            continue
        for n in range(count):
            h = own ^ (edge * 0x9E3779B9 & 0xFFFFFFFF) ^ (floor * 0x85EBCA6B & 0xFFFFFFFF) ^ (n * 0xC2B2AE35 & 0xFFFFFFFF)
            if h % 9 == 0:
                continue
            along = min(max(long * (n + 1) / (count + 1) + (((h >> 4) % 61) / 60 - 0.5) * 0.7, 0.9), long - 0.9)
            w, t = (0.78, 1.02) if floor == 0 else (1.0, 1.35)
            if door and floor == 0 and abs(along - long / 2) < (1.35 + w) / 2 + 0.3:
                continue
            made.append((along, y, w, t))
    return made


def houses():
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    by_id = {b["id"]: b for b in plan["buildings"]}
    made = [House(by_id[name]) for name in WEST + EAST]
    for h in made:
        for g in made:
            if g.west == h.west and g is not h:
                for end, gap in ((1, g.z[0] - h.z[1]), (0, h.z[0] - g.z[1])):
                    if 0 < gap < 2:
                        # `u` runs the other way on the east side.
                        h.gap[end if h.west else 1 - end] = min(0.42, max(0.06, gap / 2 - 0.05))
    return made


class Framer(Carpenter):
    """The same carpenter, but for walls that nobody sees from behind. High up the edges are sharp."""

    fine = True

    def __init__(self, k, mason):
        super().__init__(k, mason)
        mason.clear, self.studs, self.knees = 0.08, [], []

    def timber(self, a, b, wide, deep, base, out, ends=False, cut=0.0, inset=0.0, spread=0.14):
        """`inset` is how far in from its ends the shade is measured: they go into other timbers."""
        k, m = self.k, self.k.oak
        k.tint(m, base, spread)
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis, long = unit(b - a), float(np.linalg.norm(b - a))
        across = unit(np.cross(axis, out))
        out = np.cross(across, axis) * (1 if np.cross(across, axis) @ out > 0 else -1)
        w, h, c = wide / 2, deep / 2, 0.016 if self.fine and wide > 0.2 else 0.0
        ring = [(-w, -h), (-w, h - c), (-w + c, h), (w - c, h), (w, h - c), (w, -h)] if c else [(-w, -h), (-w, h), (w, h), (w, -h)]
        steps = np.linspace(0, 1, max(1, round(long / cut)) + 1) if cut else (0.0, 1.0)
        inset = min(inset, long * 0.35) / long
        run = 0.0
        for p, q in zip(ring, ring[1:]):
            side = hypot(q[0] - p[0], q[1] - p[1])
            way = across * (p[1] - q[1]) + out * (q[0] - p[0])
            at = lambda e, v: a + (b - a) * v + across * e[0] + out * e[1]
            for s, t in zip(steps, steps[1:]):
                c4 = ((p, s), (q, s), (q, t), (p, t))
                m.face([at(*v) for v in c4], way, [(run, -s * long), (run + side, -s * long), (run + side, -t * long), (run, -t * long)],
                       probes=[at(e, min(max(v, inset), 1 - inset)) for e, v in c4] if inset else None)
            run += side
        if ends:
            for e, way in ((a, -axis), (b, axis)):
                m.face([e + across * x + out * y for x, y in ((-w, -h), (-w, h), (w, h), (w, -h))], way, [(-w, -h), (-w, h), (w, h), (w, -h)])

    def stud(self, s, u, y, wide=0.19, deep=0.16, base=OLD, d=0.0, chip=0.0, cut=0.0):
        self.studs.append((u, *y))
        self.timber(s.at(u, y[0], d), s.at(u + self.k.r.uniform(-0.015, 0.015), y[1], d), wide, deep, base, s.out, inset=0.34)

    def rail(self, s, u, y, high=0.20, deep=0.18, base=OLD, d=0.0, chip=0.0, ends=True, cut=3.4):
        # What lies level catches the light. It is no paler than what stands.
        self.timber(s.at(u[0], y, d), s.at(u[1], y, d), high, deep, base * 0.74, s.out, ends, cut)

    def brace(self, s, a, b, wide=0.16, deep=0.13, base=OLD, d=0.0):
        self.timber(s.at(*a, d), s.at(*b, d), wide, deep, base, s.out, inset=0.4)

    def dark(self, s, u, y, d, tone=NIGHT * 0.5):
        """What lies behind boards and between beams, where one would else see the wall of the house."""
        k = self.k
        k.dark.brush = tone
        k.dark.quad(s.at(u[0], y[0], d), s.at(u[1], y[0], d), s.at(u[1], y[1], d), s.at(u[0], y[1], d), normal=s.out)

    def window(self, s, c, f, w, h, kind, base=OLD):
        k = self.k
        if kind == "open":
            return super().window(s, c, f, w, h, "open" if self.fine else "bare", base)
        a, b = c - w / 2, c + w / 2
        # The glass and the room behind it are those of the city (`window_candles.rs` lights them).
        self.mason.hollow(s, (a, b), (f, f + h), 0.08, sides=k.oak, back=None)
        if kind == "shutters":
            self.shutter(s, a, f, w * 0.5, h, -1, k.r.uniform(130, 170), base * 0.85)
            self.shutter(s, b, f, w * 0.5, h, 1, k.r.uniform(130, 170) if k.r.random() < 0.7 else k.r.uniform(8, 25), base * 0.85)

    def knee(self, s, u, y, out, drop, base=OLD, wide=0.15):
        self.knees.append((u, drop))
        tone = base * self.k.r.uniform(0.85, 1.15)
        if drop > 1.0:
            # A long one is nearly straight, as thick as a man's thigh, and stands on a block in the wall.
            wide = 0.25
            p = [(0.10, y - drop), (0.10 + (out - 0.10) * 0.42, y - drop * 0.44), (out - 0.04, y)]
            self.timber(s.at(u, y - drop - 0.35, 0.09), s.at(u, y, 0.09), wide * 0.9, 0.18, tone, s.out, ends=True, inset=0.08)
            self.k.plain(self.k.cut, s.frame(u, 0, 0), (-0.19, 0.19), (y - drop - 0.6, y - drop - 0.33), (-0.02, 0.22), STONE * 0.7, skip="b")
        else:
            n = 3
            p = [(0.05 + (out - 0.05) * (1 - cos(t)), y - drop + drop * sin(t)) for t in np.linspace(0, pi / 2, n + 1)]
            self.timber(s.at(u, y - drop - 0.22, 0.07), s.at(u, y, 0.07), wide * 0.95, 0.14, base, s.out, ends=True)
        for a, b in zip(p, p[1:]):
            way = unit(s.at(u, b[1], b[0]) - s.at(u, a[1], a[0]))
            under = np.cross(way, s.along)
            self.timber(s.at(u, a[1], a[0]), s.at(u, b[1], b[0]), wide, 0.17 if drop <= 1.0 else 0.25, tone, under if under[1] < 0 or under @ s.out > 0 else -under)

    def jetty(self, s, u, y, out, step=0.95, base=OLD, high=0.22, knees=True, drop=1.0, plank=True, avoid=(), every=2):
        """`avoid` are the places, as (u0, u1), where no knee may come down."""
        n = max(1, round((u[1] - u[0]) / step))
        for i in range(n + 1):
            x = u[0] + 0.12 + (u[1] - u[0] - 0.24) * i / n
            a, b = s.at(x, y + high / 2, 0), s.at(x, y + high / 2, out + self.k.r.uniform(0.03, 0.10))
            self.timber(a, b, 0.17 if drop <= 1.0 else 0.21, high, base, -UP, ends=True)
            free = all(x < a - 0.12 or x > b + 0.12 for a, b in avoid)
            if knees and free and (i % every == 0 or i == n):
                self.knee(s, x, y, out * (0.86 if drop <= 1.0 else 0.94), drop, base)
        self.k.tint(self.k.oak, base * 0.45, 0.05)
        for a, b in zip(np.linspace(*u, 4), np.linspace(*u, 4)[1:]):
            self.k.oak.quad(s.at(a, y + high, -0.05), s.at(b, y + high, -0.05), s.at(b, y + high, out), s.at(a, y + high, out), normal=-UP)
        # Over the wall below and between the joists it is dark, not white from the house behind.
        self.dark(s, u, (y - 0.02, y + high), 0.02)

    def shutter(self, s, u, y, wide, high, way, angle, base):
        k, a = self.k, angle * pi / 180
        along = s.way(-way * cos(a), 0, sin(a))
        leaf = Side(s.at(u, y, 0.09), along, np.cross(along, UP))
        k.tint(k.oak, base, 0.16)
        for d in (-0.018, 0.018):
            k.oak.quad(leaf.at(0, 0.02, d), leaf.at(wide, 0.02, d), leaf.at(wide, high - 0.03, d), leaf.at(0, high - 0.03, d), normal=leaf.out * d)
        k.tint(k.oak, base * 0.8, 0.1)
        for h in (0.18, 0.82):
            for d in (-0.036, 0.036):
                k.oak.quad(leaf.at(0, high * h - 0.05, d), leaf.at(wide - 0.02, high * h - 0.05, d), leaf.at(wide - 0.02, high * h + 0.05, d), leaf.at(0, high * h + 0.05, d), normal=leaf.out * d, long=0)

    def boards(self, s, u, y, holes, base):
        """Upright planks, grey with age, around the windows."""
        k = self.k
        x = u[0]
        for lo, hi in ((y[0], min([h[2] for h in holes], default=y[1])), (max([h[3] for h in holes], default=y[1]), y[1])):
            if hi > lo:
                self.dark(s, u, (lo, hi), -0.04)
        edges = [u[0], *(e for h in sorted(holes) for e in h[:2]), u[1]]
        if holes:
            for a, b in zip(edges[::2], edges[1::2]):
                self.dark(s, (a, b), (min(h[2] for h in holes), max(h[3] for h in holes)), -0.04)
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
                q = ((x + 0.006, lo), (to - 0.006, lo), (to - 0.006, hi), (x + 0.006, hi))
                inset = min(0.3, (hi - lo) * 0.4)
                k.oak.face([s.at(*e, d) for e in q], s.out, [(e[0], -e[1]) for e in q], probes=[s.at(e[0], min(max(e[1], lo + inset), hi - inset), d) for e in q])
            x = to
        for a, b, lo, hi in holes:
            for v in (a - 0.07, b + 0.07):
                self.stud(s, v, (lo - 0.1, hi + 0.1), 0.14, 0.10, base * 1.2, 0.02)
            self.rail(s, (a - 0.16, b + 0.16), lo - 0.07, 0.14, 0.16, base * 1.4, 0.03)
            self.rail(s, (a - 0.12, b + 0.12), hi + 0.07, 0.14, 0.12, base * 1.4, 0.02)


class Part:
    """One of the narrow houses that a broad one is made of, or the whole of a narrow one."""

    def __init__(self, a, b, more, up, lime, oak, tiles):
        self.a, self.b, self.more, self.up = a, b, more, up
        self.lime, self.oak, self.tiles = lime, oak, tiles
        self.mid, self.wide = (a + b) / 2, b - a
        self.outs, self.feet = {}, {}


def front(k, h, r):
    """Everything that a house carries over the street."""
    wood = Framer(k, Mason(k))
    s = h.side
    first = 2 if h.id in HIGH and h.levels > 2 else 1
    oak = OLD * r.uniform(0.52, 0.72) * vec(1, 0.98, 0.94)
    # The game gives the tiles the colour of the roof behind them.
    tiles = vec(1, 1, 1) * r.uniform(0.92, 1.06)
    pick = lambda: LIMES[int(r.choice(5, p=[0.27, 0.25, 0.2, 0.14, 0.14]))] / PLASTER * r.uniform(0.9, 1.08)
    h.parts = [Part(-h.half, h.half, 0.0, 0.0, pick(), oak, tiles)]
    if h.wide > 10.3:
        split, more, up = r.uniform(-0.09, 0.09) * h.wide, r.uniform(0.55, 0.8), r.uniform(0.35, 0.55)
        two = [(0.0, up), (more, 0.0)] if r.random() < 0.5 else [(more, 0.0), (0.0, up)]
        h.parts = [Part(a, b, *e, pick(), oak * r.uniform(0.85, 1.15), tiles * r.uniform(0.9, 1.1)) for (a, b), e in zip(((-h.half, split), (split, h.half)), two)]
    lift = r.uniform(0.0, 0.35) if h.levels > 2 or h.under["reach"] < 0.8 else 0.0
    low = h.under["reach"] + 3.06 + lift
    h.low = STOREY * 2 - 0.14 if first == 2 else low
    # Where the bridge comes in the wall goes straight up, for there is a door at another height in each city.
    flat = h.id in (WEST_END, EAST_END)
    deep = r.uniform(1.2, 1.5) if h.levels == 2 or first == h.levels - 1 else r.uniform(1.0, 1.25)
    steps = [deep]
    for storey in range(first + 1, h.levels):
        steps.append(0.0 if flat else r.uniform(0.42, 0.65))
    boarded = r.random(h.levels + 1) < 0.17
    for n, p in enumerate(h.parts):
        out = p.more
        for storey, step in zip(range(first, h.levels), steps):
            out = min(out + step, 2.45)
            p.outs[storey] = out
            p.feet[storey] = max(low, STOREY - 0.14) + p.up if storey == 1 else STOREY * storey - 0.14 + p.up
        p.top = out
    for n, p in enumerate(h.parts):
        other = h.parts[1 - n] if len(h.parts) > 1 else None
        below = [(-0.95, 0.95, 0, 2.7)] * h.under["door"]
        for storey in range(first, h.levels):
            wood.fine, wood.grid = storey == first, 0.9 if storey == first else 1.15
            before, out = p.outs.get(storey - 1, 0.0), p.outs[storey]
            foot = p.feet[storey]
            head = p.feet[storey + 1] if storey + 1 < h.levels else h.eave - 0.2
            # A wall that goes straight on up has no joists under it.
            sill = foot + (0.22 if out - before > 0.05 else 0.0)
            if out - before > 0.05:
                long = first == 2 and storey == 2
                drop = 1.9 if long else 0.55 if storey == first else 0.72
                gates = [(u - w - (0.55 if long else 0.1), u + w + (0.55 if long else 0.1)) for u, w, *_ in h.openings] if storey == first else []
                windows = [(a, b) for a, b, lo, hi in below if hi > foot - drop - 0.2]
                # In the seam between two halves the one that reaches farther out has the knee.
                seam = p.b if p.a < -h.half + 0.01 else p.a
                shared = [(seam - 0.35, seam + 0.35)] if other is not None and p.more < other.more else []
                if long:
                    # Over a gate they are shorter, or gone where there is no room for them.
                    drop = r.uniform(1.6, 2.05)
                    for u, w, kind in h.openings:
                        crown = max(h.foot(e, city) for e in (u - w, u + w) for city in (LEVEL, TERRACES)) + (GREAT[1] + GREAT[2] + 0.42 if kind == "great" else 2.75)
                        if foot - crown - 0.65 > 1.15:
                            drop = min(drop, foot - crown - 0.65)
                            gates = [q for q in gates if not q[0] < u < q[1]]
                wood.jetty(s.moved(before), (p.a, p.b), foot, out - before, 1.1 if long else 1.05, base=p.oak * 0.9, drop=drop, avoid=[*windows, *gates, *shared])
            bay = h.id in BAYS and n == 0 and storey == h.levels - 1 and p.wide > 6
            below = storey_wall(k, wood, h, s.moved(out), p, (sill, head), storey, r, boarded[storey], bay)
            for e, way in ((p.a, -1), (p.b, 1)):
                inner = 0.0 if other is None or abs(e) > h.half - 0.01 else other.outs[storey]
                if out - inner > 0.05:
                    end = Side(s.at(e, 0, 0), s.out, s.along * way)
                    over = 0.22 if storey + 1 < h.levels and p.outs[storey + 1] - out > 0.05 else 0.2 if storey + 1 == h.levels else 0.0
                    wood.framed(end, (inner, out), (sill, head + over), (), 1.3, base=p.oak, lime=p.lime * 0.92, seed=int(r.integers(90)))
        wood.fine = False
        ends = [h.gap[0] if abs(p.a) > h.half - 0.01 else 0.10, h.gap[1] if abs(p.b) > h.half - 0.01 else 0.10]
        if h.id in PENTS and other is None:
            pent(k, wood, h, p, ends, r)
        else:
            gable(k, wood, h, p, ends, r, single=other is None, boarded=boarded[-1], below=[(a, b) for a, b, lo, hi in below if hi > h.eave - 0.85])
    wood.fine = True
    h.long_knees = sorted({round(u, 2) for u, drop in wood.knees if drop > 1.0})
    if first == 2:
        wall_windows(h, h.long_knees)


def wall_windows(h, knees):
    """The storey under a high front keeps its wall. Its windows are where no knee comes down."""
    ends = [-h.half + 0.5, *knees, h.half - 0.5]
    last = -99.0
    for a, b in zip(ends, ends[1:]):
        u = (a + b) / 2
        crown = [max(h.foot(u, c) for c in (LEVEL, TERRACES)) + (GREAT[1] + GREAT[2] + 0.4 if kind == "great" else 3.0) for v, w, kind in h.openings if abs(u - v) < w + 0.75]
        if b - a > 1.35 and u - last > 2.0 and max(crown, default=0) < WALL_PANE[0] - 0.12:
            h.panes.append((u, WALL_PANE[0], WALL_PANE[1], WALL_PANE[2], 0.0, 1.5))
            last = u


def storey_wall(k, wood, h, face, p, y, storey, r, boarded, bay):
    """Windows in twos and threes, or a great hatch for goods, with studs close between them. Gives
    what the knees over them have to keep clear of."""
    foot, head = y
    tall = head - foot
    windows = []
    # A closed bay: a box with a window all round, and a small roof that leans on the wall.
    if bay:
        c, w, deep = p.mid + r.uniform(-0.12, 0.12) * p.wide, 1.35, 0.72
        closed_bay(k, wood, face, c, w, deep, foot, head, p, h, r)
    door = h.id in (WEST_END, EAST_END)
    at_bridge = (h.side.along[2] * (BRIDGE_Z - h.mid)) if door else 99.0
    count = max(1, round(p.wide / 3.3))
    hatch = h.goods and r.random() < 0.30 and not bay
    for i in range(count):
        u = p.a + p.wide * (i + 0.5) / count + r.uniform(-0.12, 0.12) * (count > 1)
        if bay and abs(u - c) < 2.1 or abs(u - at_bridge) < 1.9:
            continue
        if hatch and i == count // 2:
            high = min(1.65, tall - 0.75)
            if high > 1.1:
                windows.append((u, foot + 0.42, 1.35, high, "open"))
            continue
        w = r.uniform(0.66, 0.84)
        sill = min(0.95, max(0.55, tall - 1.75))
        high = min(r.uniform(1.15, 1.5), tall - sill - 0.36)
        if high < 0.55:
            continue
        group = 3 if p.wide / count > 3.5 and r.random() < 0.5 else 2
        kind = "shutters" if r.random() < 0.16 else "lattice"
        for j in range(group):
            windows.append((u + (j - (group - 1) / 2) * (w + 0.17), foot + sill, w, high, kind if kind == "lattice" or group == 2 and j == 0 else "lattice"))
    windows = [v for v in windows if p.a + 0.3 < v[0] - v[2] / 2 and v[0] + v[2] / 2 < p.b - 0.3]
    out = float((face.o - h.side.o) @ h.side.out)
    # The timbers of the wall of the house stand out from it.
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, kind in windows if kind != "open"]
    holes = [(c_ - w / 2, c_ + w / 2, f, f + t) for c_, f, w, t, _ in windows]
    if boarded:
        wood.boards(face, (p.a, p.b), (foot - 0.12, head), holes, p.oak * r.uniform(0.75, 0.95))
        for c_, f, w, t, kind in windows:
            wood.window(face, c_, f, w, t, kind, p.oak)
        return holes
    braces = []
    for e, way in ((p.a + 0.18, 1), (p.b - 0.18, -1)):
        if r.random() < 0.6:
            reach = 0.95
            if not any(a - 0.1 < e + way * reach and e < b + 0.1 or a - 0.1 < e and e + way * reach < b + 0.1 for a, b, *_ in holes):
                braces.append((e, head - 0.95, e + way * reach, head - 0.18) if r.random() < 0.5 else (e + way * reach, foot + 0.2, e, foot + 1.15))
    near = -168 < h.mid < -95
    wood.studs = []
    wood.framed(face, (p.a, p.b), (foot, head), windows, 0.74 if near else 0.95, mid=foot + 0.62 if r.random() < 0.6 and tall > 2.2 else None, braces=braces, base=p.oak, lime=p.lime, seed=int(r.integers(90)))
    # A panel here and there has lost its plaster and got boards, from stud to stud.
    tall_ones = sorted(u for u, lo, hi in wood.studs if hi - lo > tall * 0.7)
    for a, b in zip(tall_ones, tall_ones[1:]):
        if 0.45 < b - a < 1.2 and r.random() < 0.13 and not any(e < b and a < f for e, f, *_ in holes):
            x = np.linspace(a + 0.08, b - 0.08, 4)
            for x0, x1 in zip(x, x[1:]):
                k.tint(k.oak, p.oak * 0.85, 0.2)
                q = ((x0 + 0.004, foot + 0.2), (x1 - 0.004, foot + 0.2), (x1 - 0.004, head - 0.18), (x0 + 0.004, head - 0.18))
                k.oak.face([face.at(*e, -0.03) for e in q], face.out, [(e[0], -e[1]) for e in q], probes=[face.at(e[0], foot + tall * 0.5, 0.16) for e in q])
    return holes


def closed_bay(k, wood, face, c, half, deep, foot, head, p, h, r):
    low, top = foot + 0.05, head - 0.55
    # Its joists go on from those of the floor. A knee would come down over the window below.
    wood.jetty(face, (c - half, c + half), low - 0.16, deep, 0.9, base=p.oak, high=0.16, knees=False)
    box = face.moved(deep)
    out = float((box.o - h.side.o) @ h.side.out)
    w, sill, high = 0.62, low + 0.62, max(0.6, top - low - 0.95)
    windows = [(c + (j - 1) * (w + 0.16), sill, w, high, "lattice") for j in range(3)]
    # Behind it is the wall that the bay hangs on.
    h.panes += [(u, f, a, b, out - 0.065, deep - 0.065 - 0.17) for u, f, a, b, _ in windows]
    wood.framed(box, (c - half, c + half), (low, top), windows, 0.8, base=p.oak, lime=p.lime * 1.05, seed=int(r.integers(90)))
    for e, way in ((c - half, -1), (c + half, 1)):
        end = Side(face.at(e, 0, 0), face.out, face.along * way)
        wood.framed(end, (0, deep), (low, top), (), 1.2, base=p.oak, lime=p.lime, seed=int(r.integers(90)))
    e = half + 0.2
    wood.slope(face.at(c - e, top - 0.06, deep + 0.26), face.at(c + e, top - 0.06, deep + 0.26), face.at(c + e, top + 0.5, 0), face.at(c - e, top + 0.5, 0), sag=0.02, step=1.4, rolls=0.4, base=p.tiles, seed=int(r.integers(90)), verge="lr")


def pent(k, wood, h, p, ends, r):
    """A roof with its eaves to the street, that leans on the gable of the house itself."""
    s = h.side
    p.front = p.top
    a, b = p.a - ends[0], p.b + ends[1]
    low, top = h.eave - 0.32, h.eave + 0.62
    wood.slope(s.at(a, low, p.top + 0.45), s.at(b, low, p.top + 0.45), s.at(b, top, 0.0), s.at(a, top, 0.0), sag=0.05, step=1.3, rolls=0.4, base=p.tiles, seed=int(r.integers(90)), verge="lr")
    h.tents.append((a, b, (a + b) / 2, BEHIND, p.top + 0.52, (low + top) / 2, 0.0))
    wood.rafters(s.at(a, low, p.top + 0.45), s.at(b, low, p.top + 0.45), s.way(0, top - low, -p.top - 0.45), 0.6, 0.8, base=p.oak * 0.8)


def gable(k, wood, h, p, ends, r, single, boarded, below):
    """A gable of its own under the ridge of the house, with a roof that goes back into the old one."""
    s = h.side
    out = min(p.top + r.uniform(0.28, 0.42), 2.75)
    p.front = out
    rise = h.rise if single else min(p.wide / 2 * 1.12, h.rise - 0.3)
    wood.jetty(s.moved(p.top), (p.a, p.b), h.eave - 0.2, out - p.top, 1.2, base=p.oak * 0.9, high=0.2, drop=0.4, avoid=below)
    face = Side(s.at(p.mid, 0, out), s.along, s.out)
    half = p.wide / 2
    peak = h.eave + rise
    slope = rise / (h.wide / 2 if single else half)
    top = rise if single else rise
    share = lambda y: 1 - (y - h.eave) / top
    if boarded:
        wood.dark(face, (-half * 0.96, half * 0.96), (h.eave, h.eave + 0.05), -0.04)
        k.dark.brush = NIGHT * 0.5
        k.dark.face([face.at(-half, h.eave, -0.045), face.at(half, h.eave, -0.045), face.at(0, peak, -0.045)], s.out, [(0, 0)] * 3)
        x = -half
        while x < half - 0.02:
            to = min(x + r.uniform(0.2, 0.33), half)
            tops = [h.eave + top * (1 - abs(v) / half) for v in (x, to)]
            k.tint(k.oak, p.oak * 0.85, 0.22)
            d = r.uniform(-0.03, 0.0)
            q = [(x + 0.005, h.eave), (to - 0.005, h.eave), (to - 0.005, tops[1]), (x + 0.005, tops[0])]
            k.oak.face([face.at(*e, d) for e in q], s.out, [(e[0], -e[1]) for e in q], probes=[face.at(e[0] * 0.9, h.eave + (e[1] - h.eave) * 0.6 + 0.15, d) for e in q])
            x = to
    else:
        k.plaster.brush, k.plaster.shift = p.lime * 0.95, r.uniform(0, 1, 2)
        ys, across = np.linspace(h.eave, peak, 6), (-1, -0.72, -0.36, 0, 0.36, 0.72, 1)
        for y0, y1 in zip(ys, ys[1:]):
            for a, b in zip(across, across[1:]):
                ring = [(a * half * share(y0), y0), (b * half * share(y0), y0), (b * half * share(y1), y1), (a * half * share(y1), y1)]
                k.plaster.face([face.at(u, y, -0.055) for u, y in ring], s.out, [(u, -y) for u, y in ring], tones=[0.78 + 0.22 * share(y) for _, y in ring], probes=[face.at(u, y, 0.03) for u, y in ring])
        up = lambda t: h.eave + top * (1 - abs(t)) + 0.05
        if r.random() < 0.5:
            for t in (0.0, -0.26, 0.26, -0.5, 0.5, -0.74, 0.74):
                wood.stud(face, half * t, (h.eave, up(t)), 0.15, 0.15, p.oak)
            y = h.eave + top * 0.47
            wood.rail(face, (-half * share(y), half * share(y)), y, 0.15, 0.14, p.oak, -0.004)
        else:
            # A post under the ridge, and struts that lean on it.
            for t in (0.0, -0.36, 0.36, -0.68, 0.68):
                wood.stud(face, half * t, (h.eave, up(t)), 0.17, 0.15, p.oak)
            for way in (-1, 1):
                wood.brace(face, (way * half * 0.62, h.eave + 0.15), (way * 0.06, h.eave + top * 0.62), 0.16, 0.13, p.oak, -0.012)
    wood.rail(face, (-half, half), h.eave + 0.10, 0.2, 0.2, p.oak, 0.015)
    if top > 2.0 and r.random() < 0.4:
        hatch = face.moved(0.07).frame(0, h.eave + 0.42, 0)
        w, t = 0.38, min(1.05, top * 0.36)
        k.plain(k.oak, hatch, (-w, w), (0, t), (-0.05, 0.03), p.oak * 0.7, skip="b")
        for v in (0.15, 0.8):
            k.plain(k.oak, hatch, (-w, w), (t * v, t * v + 0.1), (0.03, 0.055), p.oak * 0.95, skip="b", grain=0)
    ridge = 0.06
    for way, end in ((-1, ends[0]), (1, ends[1])):
        near, far = out + 0.42, (VERGE - 0.12 if single else -1.2)
        # The tiles take over from those of the house where these end. Where a neighbour is near they
        # stay on their own side all the way.
        e0, e1 = way * (half + end), way * ((h.wide / 2 + EAVES) if single and end > 0.41 else half + end)
        low = lambda e: h.eave - (abs(e) - (h.wide / 2 if single else half)) * slope
        c = p.mid
        wood.slope(s.at(c + e0, low(e0) + 0.05, near), s.at(c + e1, low(e1) + 0.05, far), s.at(c, peak + ridge, far), s.at(c, peak + ridge, near), sag=0.02, step=1.4, rolls=0.4, base=p.tiles, seed=int(r.integers(90)), verge="l")
        wood.brace(face.moved(0.33), (e0, low(e0) - 0.05), (0, peak - 0.04), 0.24, 0.06, p.oak * 0.85)
    wood.ridge(s.at(p.mid, peak + 0.07, out + 0.42), s.at(p.mid, peak + 0.07, VERGE - 0.12 if single else -1.2), sag=0.02, base=p.tiles)
    h.tents.append((p.mid - half - ends[0], p.mid + half + ends[1], p.mid, BEHIND, out + 0.50, peak + ridge, slope))
    if not single:
        # Behind it goes down into the old roof.
        k.tile.brush = p.tiles * 0.8
        k.tile.face([s.at(p.mid - half, h.eave, -1.2), s.at(p.mid + half, h.eave, -1.2), s.at(p.mid, peak, -1.2)], -s.out, [(-half, 0), (half, 0), (0, -top)])


def rooms(h, r):
    """Where the gates and the stalls are, as (u, half breadth, kind): between the door and the corners."""
    spans = [(-h.half + 0.2, h.half - 0.2)]
    if h.under["door"]:
        spans = [(-h.half + 0.2, -1.25), (1.25, h.half - 0.2)]
    if h.id in TAKEN:
        a, b = TAKEN[h.id]
        spans = [q for lo, hi in spans for q in ((lo, min(hi, a)), (max(lo, b), hi)) if q[1] - q[0] > 0]
    made = []
    great = h.id in HIGH and not h.under["door"]
    for a, b in spans:
        if b - a < 2.3 or h.use == "residential" and r.random() < 0.35 and not great and h.id not in SHOPS:
            continue
        while b - a >= 2.3:
            room = b - a
            if great:
                w, kind = 1.5, "great"
                great = False
            elif h.id in SHOPS and room >= 3.0:
                w, kind = min(room - 0.6, r.uniform(3.4, 4.2)) / 2, "stall"
            elif h.use in ("storage", "workshop", "industrial") and r.random() < 0.7 or room < 3.0:
                w, kind = (1.2 if room > 3.2 and r.random() < 0.6 else 0.9), "gate"
            else:
                w, kind = min(room - 0.6, r.uniform(3.0, 4.2)) / 2, "stall"
            u = a + w + 0.3 + r.uniform(0, 0.25) * min(1.0, room - 2 * w - 0.5)
            made.append((u, w, kind))
            a = u + w + 0.45
    return made


def below(k, h, city, r):
    """The wall that people walk along. All of it lies flat, and it stands on the ground of the city."""
    s, mason = h.side, Mason(k)
    f = s.frame(0, 0, 0)
    if h.under["door"]:
        for way in (-1, 1):
            y = -0.1
            for i in range(7):
                long = 0.36 if i % 2 else 0.24
                k.plain(k.cut, f, sorted((way * 0.71, way * (0.71 + long))), (y + 0.005, y + 0.383), (-0.02, 0.11 + 0.012 * (i % 2)), STONE * r.uniform(0.8, 1.0), skip="b")
                y += 0.392
        # Over the lintel that the game has.
        for x0, x1, y1 in ((-1.05, -0.3, 2.95), (-0.29, 0.29, 3.02), (0.3, 1.05, 2.95)):
            k.plain(k.cut, f, (x0, x1), (2.66, y1), (-0.02, 0.15), STONE * r.uniform(0.8, 1.0), skip="b")
    for u, w, kind in h.openings:
        ground = min(h.foot(u - w, city), h.foot(u + w, city))
        at = Side(s.at(0, ground - 0.04, 0), s.along, s.out)
        if kind == "stall":
            stall(k, at, u, 2 * w, r)
            h.covered.append((u - w - 0.2, u + w + 0.2, ground, ground + 2.75))
        elif kind == "great":
            behind(k, at, u, *GREAT)
            gate(k, mason, at, u, r, GREAT, STONE)
            if h.id == "omb_f0047":
                # One leaf stands a little open.
                k.dark.brush = NIGHT * 0.4
                k.dark.quad(at.at(u + 0.02, 0.03, 0.082), at.at(u + 0.44, 0.03, 0.082), at.at(u + 0.44, 3.06, 0.082), at.at(u + 0.02, 3.15, 0.082), normal=s.out)
                k.plain(k.oak, at.frame(u, 0, 0), (0.42, 0.49), (0.03, 3.05), (0.03, 0.155), OAK * 0.55, skip="b")
            h.covered.append((u - 2.0, u + 2.0, ground, ground + 3.7))
        else:
            behind(k, at, u, w, 1.62, w * 0.92)
            gate(k, mason, at, u, r, (w, 1.62, w * 0.92), STONE)
            h.covered.append((u - w - 0.35, u + w + 0.35, ground, ground + 3.0))


def behind(k, s, u, half, foot, rise):
    """The dark behind the boards of a gate. The wall of the house is pale, and shone through them."""
    turn = np.linspace(0, pi, 9)
    ring = [(-half, 0.0), (half, 0.0), *((half * cos(t), foot + rise * sin(t)) for t in turn)]
    k.dark.brush = NIGHT * 0.5
    k.dark.face([s.at(u + x, y, 0.022) for x, y in ring], s.out, [(0, 0)] * len(ring))


def stall(k, s, u, wide, r):
    """The window of a shop: a deep frame with posts and shelves, and what is sold there."""
    f = s.frame(u, 0, 0)
    a, foot, head = wide / 2, 0.92, 2.42
    tone = OAK * r.uniform(0.38, 0.52)
    # Warm dark inside, and dark behind the boards of the counter.
    for lo, hi, tones in ((-0.3, foot, (0.3, 0.3)), (foot, head, (1.0, 0.55))):
        k.dark.brush = vec(0.62, 0.42, 0.25)
        k.dark.face([s.at(u + x, y, 0.012) for x, y in ((-a, lo), (a, lo), (a, hi), (-a, hi))], s.out, [(0, 0)] * 4, tones=[tones[0], tones[0], tones[1], tones[1]], probes=[s.at(u + x, 1.7, 0.30) for x in (-a, a, a, -a)])
    count = 3 if wide > 3.4 else 2
    for x in np.linspace(-a, a, count + 1):
        k.plain(k.oak, f, (x - 0.08, x + 0.08), (-0.3 if abs(x) > a - 0.01 else foot, head + 0.12), (0, 0.15), tone, skip="bd")
    k.plain(k.oak, f, (-a - 0.08, a + 0.08), (head, head + 0.18), (0, 0.155), tone, skip="b", grain=0)
    k.plain(k.oak, f, (-a, a), (foot - 0.12, foot), (0, 0.155), tone * 1.15, skip="b", grain=0)
    n = max(3, round(wide / 0.5))
    for i in range(n):
        k.plain(k.oak, f, (-a + wide * i / n + 0.09 * (i == 0) + 0.005, -a + wide * (i + 1) / n - 0.09 * (i == n - 1) - 0.005), (-0.3, foot - 0.12), (0, 0.06), tone * 0.8, spread=0.2, skip="bdu")
    k.plain(k.oak, f, (-a, a), (1.62, 1.66), (0, 0.13), tone, skip="b", grain=0)
    for shelf in (foot, 1.66):
        x = -a + 0.25
        while x < a - 0.2:
            size, high = r.uniform(0.045, 0.062), r.uniform(0.13, 0.42)
            if r.random() < 0.6:
                k.pole(f.at(x, shelf, 0.075), f.at(x, shelf + high, 0.075), size, vec(0.27, 0.155, 0.10) * r.uniform(0.6, 1.2), k.clay, 5, r.uniform(0.6, 1.0))
            else:
                k.plain(k.sack, f, (x - 0.12, x + 0.12), (shelf, shelf + high * 0.6), (0.02, 0.13), SACKING * r.uniform(0.35, 0.75), skip="bd")
            x += r.uniform(0.34, 0.75)


def sail(k, h, u, half, top, near, city, r):
    """An awning over a stall: canvas that hangs from the front of the jetty to a bar on two arms, with
    ropes up to the wall."""
    s = h.side
    hem = (BANK if city == LEVEL else h.under["cloth"]) + CLEAR + 0.17
    out = near + r.uniform(1.15, 1.45)
    u0, u1 = u - half, u + half
    striped = r.random() < 0.16
    colour = CLOTHS[int(r.choice(5, p=[0.32, 0.26, 0.2, 0.14, 0.08]))]
    n, m = 8, 4
    us, ts = np.linspace(u0, u1, n + 1), np.linspace(0, 1, m + 1)
    sag = r.uniform(0.10, 0.17)
    waves = r.uniform(0, 6, 2)
    grid = np.array([[s.at(v, top + (hem + 0.02 - top) * t - sag * sin(pi * t) * (0.7 + 0.3 * sin(i * 1.7 + waves[0])) - (0.0 if t < 1 else 0.02 * abs(sin(i * 1.3 + waves[1]))), near + 0.03 + (out - near - 0.02) * t) for t in ts] for i, v in enumerate(us)])
    for way in (1, -1):
        for i in range(n):
            dye = MADDER if striped and i // 2 % 2 else colour
            k.cloth.brush, k.cloth.shift = dye / CANVAS * (1.0 if way == 1 else 0.6), np.zeros(2)
            for j in range(m):
                q = [grid[i, j], grid[i + 1, j], grid[i + 1, j + 1], grid[i, j + 1]]
                up = np.cross(q[1] - q[0], q[3] - q[0])
                up = up if up[1] > 0 else -up
                dirt = [0.80 + 0.25 * sin(e * 2.3 + waves[0]) * 0.5 + 0.12 * t for e, t in ((i, ts[j]), (i + 1, ts[j]), (i + 1, ts[j + 1]), (i, ts[j + 1]))]
                k.cloth.face([p + UP * 0.006 * way for p in q], up * way, [(us[i], ts[j]), (us[i + 1], ts[j]), (us[i + 1], ts[j + 1]), (us[i], ts[j + 1])], tones=dirt)
    # The hem hangs down in uneven bows.
    for i in range(n):
        a, b = grid[i, m], grid[i + 1, m]
        deep = [0.09 + 0.05 * abs(sin(e * 1.9 + waves[1])) for e in (i, i + 1)]
        dye = MADDER if striped and i // 2 % 2 else colour
        for way in (1, -1):
            k.cloth.brush = dye / CANVAS * (0.8 if way == 1 else 0.5)
            side = s.out * 0.003 * way
            k.cloth.face([a + side, b + side, b - UP * deep[1] + side, a - UP * deep[0] + side], s.out * way, [(us[i], 0), (us[i + 1], 0), (us[i + 1], 0.12), (us[i], 0.12)])
    k.pole(s.at(u0 - 0.12, hem, out), s.at(u1 + 0.12, hem, out), 0.035, OLD * 0.5, n=5)
    for v in (u0 + 0.15, u1 - 0.15):
        # The arms come out of the wall itself, and the ropes go up to the sill over the joists.
        k.pole(s.at(v, hem + 0.02, 0.02), s.at(v, hem, out), 0.034, OLD * 0.5, n=5, ends=False)
        k.pole(s.at(v, hem, out), s.at(v, top + 0.25, near + 0.04), 0.011, vec(0.30, 0.22, 0.15), k.batches["rope"], 4, 1.0, ends=False)


def arm(k, h, where, what, r):
    """A beam out over the street, up from the gable, with a load that has stopped on its way."""
    s = h.side
    part = min(h.parts, key=lambda p: abs(p.mid - where * h.wide))
    out, u = part.front, part.mid
    # The gable stands farther out than the wall under it.
    wall = lambda y: part.front if y > h.eave else part.top
    reach = 5.3
    floor = h.under["street"] + 3.6
    # Where the street lies high over the house the beam has to begin high in the gable.
    # On that side, which is the lower one, the beams reach up for the height that the houses lack.
    root, up = (h.eave + (1.3 if h.levels == 2 else 0.9), 2.6) if h.west else (h.eave + (1.0 if h.levels == 2 else 0.45), 1.55)
    tip = root + up
    tone = OAK * 0.42
    k.beam(s.at(u, root - 0.1, out - 0.5), s.at(u, tip, reach), 0.24, 0.30, tone, chip=0.025, cut=1.5)
    for y, far in ((1.75, 0.66), (0.85, 0.30)):
        t = far
        k.beam(s.at(u, root - y, wall(root - y) + 0.03), s.at(u, root + (tip - root) * t - 0.1, out + (reach - out) * t), 0.16, 0.19, tone * 0.95, chip=0.014)
    end = s.frame(u, tip - 0.22, reach - 0.25)
    k.pulley(end, 0.2, OLD * 0.45)
    size = dict(bale=(1.25, 0.8, 1.0), basket=(1.3, 0.55, 1.3), cask=(0.8, 1.05, 0.8))[what]
    sling = 0.85 if tip - floor > 3.2 else 0.5
    room = tip - 0.75 - sling - size[1] - floor
    if room < 0:
        return False
    low = floor + room * r.uniform(0.05, 0.45)
    load = s.frame(u, low, reach - 0.25)
    if what == "bale":
        cloth = SACKING * r.uniform(0.6, 0.95)
        bundle(k, load, size, cloth, int(r.integers(900)), n=6, soft=0.13)
        # Those of the square lie on the ground and have no underside. This one is seen from below.
        half, turn = np.array(size) / 2, np.linspace(0, 2 * pi, 25)[:-1]
        ring = [np.array((cos(t), sin(t))) / max(abs(cos(t)), abs(sin(t))) for t in turn]
        ring = [(a, b, (abs(a) ** 7 + 1 + abs(b) ** 7) ** (1 / 7)) for a, b in ring]
        k.sack.brush, k.sack.shift = cloth * 0.7, np.zeros(2)
        k.sack.face([load.at(half[0] * a / m * 1.05, half[1] * (1 - 1 / m), half[2] * b / m * 1.05) for a, b, m in ring], -UP, [(a * half[0], b * half[2]) for a, b, _ in ring])
    elif what == "basket":
        rad, high = 0.64, 0.42
        tint = OAK * vec(0.62, 0.50, 0.36)
        for i in range(4):
            k.tint(k.oak, tint, 0.2)
            k.lathe(k.oak, load, [(rad * (0.72 + 0.28 * i / 4), high * i / 4), (rad * (0.72 + 0.28 * (i + 1) / 4) + 0.012, high * (i + 1) / 4)], 14)
        k.tint(k.oak, tint * 0.6, 0.1)
        k.oak.face([load.at(rad * 0.72 * cos(2 * pi * j / 14), 0.0, rad * 0.72 * sin(2 * pi * j / 14)) for j in range(14)], -UP, [(cos(2 * pi * j / 14), sin(2 * pi * j / 14)) for j in range(14)])
        k.tint(k.sack, SACKING * 0.7, 0.1)
        k.lathe(k.sack, load, [(rad * 0.98, high * 0.9), (rad * 0.7, high + 0.12), (rad * 0.3, high + 0.2), (0.0, high + 0.21)], 12)
        size = (2 * rad * 0.86, high, 2 * rad * 0.86)
    else:
        k.barrel(load, 0.42, 1.05, OLD * 0.5, n=12, solid=False)
        # Nor have the casks that stand there.
        k.oak.brush, k.oak.shift = OLD * 0.35, np.zeros(2)
        ring = [(0.42 * 0.93 * cos(2 * pi * j / 12), 0.42 * 0.93 * sin(2 * pi * j / 12)) for j in range(12)]
        k.oak.face([load.at(x, 0.0, z) for x, z in ring], -UP, ring)
        size = (0.80, 1.05, 0.80)
    # The ropes go down along the sides and cross under it, and meet in an iron ring.
    knot = load.at(0, size[1] + sling, 0)
    # Round loads have them on their own round, and the bale on its rounded corners.
    wide, narrow = dict(bale=((0.55, 0.42), (0.56, 0.43)), basket=((0.475, 0.475), (0.345, 0.345)), cask=((0.315, 0.315), (0.30, 0.30)))[what]
    for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        top_, foot_ = load.at(a * wide[0], size[1] * 0.96, b * wide[1]), load.at(a * narrow[0], 0.0, b * narrow[1])
        k.rope([knot, top_, foot_, load.at(0, -0.03, 0)], 0.026, base=(0.30, 0.22, 0.145), n=4)
    k.pole(knot - UP * 0.05, knot + UP * 0.09, 0.055, (1.2, 1.0, 0.9), k.iron, 6)
    # In three lengths, so that only its ends are dark.
    head = end.at(0, -0.3, 0)
    k.rope([head, head - UP * 0.35, knot + UP * 0.3, knot], 0.030, base=(0.30, 0.22, 0.145), n=4)
    k.rope([end.at(0, -0.1, -0.15), s.at(u, root - 0.6, wall(root - 0.6) + 0.05)], 0.022, base=(0.30, 0.22, 0.145), slack=0.15, n=4, parts=4)
    return True


def sign(k, h, where, over, picture, r):
    """A board as broad as a door on an arm of oak, with the picture of the trade on both its sides."""
    s, u, wide, high = h.side, where * h.wide, 1.15, 1.3
    middle = max(h.eave + over, h.under["street"] + 3.6 + high / 2)
    part = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    arm_y = middle + high / 2 + 0.24
    wall = lambda y: part.front if y > h.eave - 0.2 else part.top
    out, tone = wall(arm_y), OAK * 0.42
    if out == part.top:
        # Not before a window.
        free = lambda v: all(abs(v - c) > w / 2 + 0.22 or not f - 0.3 < arm_y < f + t + 0.3 for c, f, w, t, d, _ in h.panes)
        u = min((v for v in np.linspace(part.a + 0.3, part.b - 0.3, 60) if free(v)), key=lambda v: abs(v - u))
    near = out + 0.42
    k.beam(s.at(u, arm_y, out - 0.1), s.at(u, arm_y + 0.06, near + wide + 0.22), 0.13, 0.16, tone, chip=0.014)
    k.beam(s.at(u, arm_y - 0.75, wall(arm_y - 0.75) + 0.03), s.at(u, arm_y - 0.05, near + 0.06), 0.10, 0.11, tone, chip=0.01)
    k.pole(s.at(u, arm_y + 0.75, wall(arm_y + 0.75)), s.at(u, arm_y + 0.12, near + wide + 0.1), 0.014, (1.2, 1.0, 0.9), k.iron, 4, 1.0, ends=False)
    for d in (0.2, wide - 0.2):
        k.pole(s.at(u, arm_y - 0.05, near + d), s.at(u, middle + high / 2 - 0.04, near + d), 0.018, (1.2, 1.0, 0.9), k.iron, 4, 1.0, ends=False)
    k.plain(k.oak, s.frame(u, middle, 0), (-0.035, 0.035), (-high / 2, high / 2), (near, near + wide), tone * 0.8, skip="")
    # Sun and rain have been at the paint.
    row, column = picture
    top, foot = ((0, 361), (361, 703), (703, 1086))[row]
    left = column * 362 + 5
    for way in (-1, 1):
        k.paint.brush, k.paint.shift = vec(0.44, 0.40, 0.35) * r.uniform(0.85, 1.1), np.zeros(2)
        # To the right as one reads it.
        right = s.out if np.cross(s.out, UP) @ (s.along * way) > 0 else -s.out
        c = s.at(u + way * 0.040, middle, near + wide / 2)
        a, b = right * (wide / 2 - 0.05), UP * (high / 2 - 0.05)
        ring = [(c - a - b, left, foot - 5), (c + a - b, left + 352, foot - 5), (c + a + b, left + 352, top + 5), (c - a + b, left, top + 5)]
        k.paint.face([q[0] for q in ring], s.along * way, [(x / 1448, y / 1086) for _, x, y in ring], tones=[0.8, 0.85, 1.05, 1.0])


def flake(k, s, u, y, wide, high, r, foot=None):
    """Where the plaster has come off the stones, in tongues and bays. Over `foot` it goes on into the
    stones that the wall stands on."""
    n = 26
    turn = np.linspace(0, 2 * pi, n + 1)[:-1]
    a, b, c = r.uniform(0, 2 * pi, 3)
    far = 0.74 + 0.15 * np.sin(2 * turn + a) + 0.11 * np.sin(5 * turn + b) + 0.07 * np.sin(9 * turn + c) + r.uniform(-0.05, 0.05, n)
    ring = [(u + wide / 2 * f * cos(t), y + high / 2 * f * sin(t)) for f, t in zip(far, turn)]
    if foot is not None:
        ring = [(p, max(q, foot)) for p, q in ring]
    k.stone.brush, k.stone.shift = vec(1.0, 0.97, 0.92) * r.uniform(1.0, 1.2), r.uniform(0, 1, 2)
    k.plaster.brush, k.plaster.shift = vec(0.25, 0.222, 0.175) / PLASTER, r.uniform(0, 1, 2)
    # The plaster over it throws a little shade on the stones, and catches the light below them.
    edge = [0.55 if sin(t) > 0.25 else 0.95 for t in turn]
    thick = r.uniform(0.008, 0.03, n)
    lip = [(p + w * cos(t), q + w * sin(t)) for (p, q), w, t in zip(ring, thick, turn)]
    for i in range(n):
        j = (i + 1) % n
        tri = [(u, y), ring[i], ring[j]]
        k.stone.face([s.at(*q, 0.012) for q in tri], s.out, [(q[0], -q[1]) for q in tri], tones=[1.0, edge[i], edge[j]], probes=[s.at(*q, 0.2) for q in tri])
        if foot is None or max(ring[i][1], ring[j][1]) > foot + 0.01:
            four = [ring[i], ring[j], lip[j], lip[i]]
            k.plaster.face([s.at(*q, d) for q, d in zip(four, (0.022, 0.022, 0.008, 0.008))], s.out, [(q[0], -q[1]) for q in four], probes=[s.at(*q, 0.2) for q in four])


def hatch(k, s, u, foot, wide, high, r, leaves=2):
    """Shutters of boards in a frame of oak, over a hole that goods come in by."""
    f, a, tone = s.frame(u, foot, 0), wide / 2, OAK * r.uniform(0.36, 0.46)
    k.plain(k.dark, f, (-a, a), (0, high), (0.0, 0.015), NIGHT, skip="lrdub")
    for x in (-a - 0.07, a + 0.07):
        k.plain(k.oak, f, (x - 0.07, x + 0.07), (-0.1, high + 0.1), (0, 0.11), tone, skip="b")
    for y in (-0.07, high + 0.07):
        k.plain(k.oak, f, (-a - 0.2, a + 0.2), (y - 0.07, y + 0.07), (0, 0.13), tone * 1.1, skip="b", grain=0)
    n = max(3, round(wide / 0.24))
    for i in range(n):
        k.plain(k.oak, f, (-a + wide * i / n + 0.005, -a + wide * (i + 1) / n - 0.005), (0.01, high - 0.01), (0.02, 0.055), tone * 0.9, spread=0.2, skip="bdu")
    for y in (high * 0.2, high * 0.78):
        k.plain(k.oak, f, (-a + 0.02, a - 0.02), (y - 0.06, y + 0.06), (0.055, 0.085), tone, skip="b", grain=0)
        for way in (-1, 1)[:leaves]:
            k.plain(k.iron, f, sorted((way * a, way * a * 0.45)), (y - 0.022, y + 0.022), (0.085, 0.095), (1.4, 1.2, 1.1), skip="b", grain=0)


def old_plaster(k, h, r):
    """The bare walls under a high front, and the one that is seen from far away down the street."""
    s = h.side
    if h.id in HIGH and h.plan["material"] == "plaster":
        busy = [(u - w - 0.6, u + w + 0.6, 4.3) for u, w, _ in h.openings] + [(u - w / 2 - 0.2, u + w / 2 + 0.2, 9) for u, f, w, t, d, _ in h.panes if d == 0]
        busy += [(u - 0.22, u + 0.22, 9) for u in h.long_knees] + [(-1.3, 1.3, 3.3)] * h.under["door"]
        for _ in range(60):
            wide, high = r.uniform(0.5, 1.7), r.uniform(0.5, 1.4)
            u, y = r.uniform(-h.half + 0.8, h.half - 0.8), r.uniform(1.3 + high / 2, 5.6 - high / 2)
            if all(u + wide / 2 < a or u - wide / 2 > b or y - high / 2 > top for a, b, top in busy):
                flake(k, s, u, y, wide, high, r)
                busy.append((u - wide / 2 - 0.3, u + wide / 2 + 0.3, 9))
    if h.id in BARE:
        # The wall round the corner, in metres from the street.
        end = BARE[h.id]
        side = Side(s.at(end * h.wide / 2, 0, 0), -s.out, s.along * end)
        p = np.array(h.plan["polygon"], float)
        z = side.at(0, 0, 0)[2]
        edge = next(e for e in range(4) if abs(p[e][1] - z) < 0.01 and abs(p[(e + 1) % 4][1] - z) < 0.01)
        away = [(abs(along - (0 if abs(p[edge][0] - h.face) < 0.01 else h.deep)), y, w, t) for along, y, w, t in city_windows(h.plan, edge)]
        busy = [(u - w / 2 - 0.62, u + w / 2 + 0.62, y - t / 2 - 0.25, y + t / 2 + 0.22) for u, y, w, t in away]
        clear = lambda a, b, lo, hi: all(b < q[0] or a > q[1] or hi < q[2] or lo > q[3] for q in busy)
        # One for casks by the ground, and one under the eaves.
        for foot, wide, high in ((0.78, 1.5, 1.5), (7.55, 1.1, 1.45)):
            for u in np.arange(1.6, h.deep - 1.5, 0.1):
                if clear(u - wide / 2 - 0.35, u + wide / 2 + 0.35, foot - 0.3, foot + high + 0.3):
                    hatch(k, side, u, foot, wide, high, r)
                    busy.append((u - wide / 2 - 0.4, u + wide / 2 + 0.4, foot - 0.35, foot + high + 0.35))
                    break
        # The rain has taken most by the corner and over the stones of the foot.
        spots = [(0.85, 1.15, 1.6, 1.7, 0.6), (0.62, 4.0, 1.15, 2.1, None), (3.4, 3.6, 2.2, 1.3, None), (6.6, 3.5, 1.5, 1.0, None), (1.5, 6.7, 1.5, 0.9, None)]
        spots += [(r.uniform(1.2, h.deep - 1.2), 0.8, r.uniform(1.4, 3.2), r.uniform(0.7, 1.4), 0.6) for _ in range(12)]
        spots += [(r.uniform(1.0, h.deep - 1.0), r.uniform(3.0, 8.6), r.uniform(0.8, 2.4), r.uniform(0.6, 1.4), None) for _ in range(40)]
        count = 0
        for u, y, wide, high, foot in spots:
            low = y - high / 2 if foot is None else foot
            if count < 13 and u - wide / 2 > 0.02 and clear(u - wide / 2, u + wide / 2, low, y + high / 2):
                flake(k, side, u, y, wide, high, r, foot)
                busy.append((u - wide / 2 - 0.35, u + wide / 2 + 0.35, low - 0.3, y + high / 2 + 0.3))
                count += 1


def crossing(k, west, east, city, r):
    """The bridge of timber from house to house, with a door at either end. `city` says how much higher
    the east one stands."""
    more = 0.0 if city == LEVEL else east.under["lift"] - west.under["lift"]
    y = DECK
    ends = []
    for h, deck in ((west, y), (east, y - more)):
        storey = max((n for n, foot in h.parts[0].feet.items() if foot < deck + 0.2), default=1)
        u = h.side.along[2] * (BRIDGE_Z - h.mid)
        part = next(p for p in h.parts if p.a <= u <= p.b)
        ends.append((h, part.outs[storey], deck, u))
    x0, x1 = west.face - MIDDLE + ends[0][1], east.face - MIDDLE - ends[1][1]
    s = Side((0, 0, BRIDGE_Z), (1, 0, 0), (0, 0, 1))
    tone = OAK * 0.42
    sag = lambda x: -0.10 * (1 - (2 * (x - x0) / (x1 - x0) - 1) ** 2)
    knots = np.linspace(x0 - 0.3, x1 + 0.3, 8)
    for d in (-0.95, 0.95):
        way = 1 if d > 0 else -1
        for a, b in zip(knots, knots[1:]):
            k.beam(s.at(a, y - 0.30 + sag(a), d), s.at(b, y - 0.30 + sag(b), d), 0.32, 0.55, tone, chip=0.03, ends=False)
            k.beam(s.at(a, y + 1.05 + sag(a), d), s.at(b, y + 1.05 + sag(b), d), 0.15, 0.16, tone * 1.1, chip=0.014, ends=False)
        posts = np.linspace(x0 + 0.5, x1 - 0.5, 12)
        for i, x in enumerate(posts):
            k.beam(s.at(x, y - 0.4 + sag(x), d + way * 0.17), s.at(x, y + 1.1 + sag(x), d + way * 0.17), 0.14, 0.12, tone * 1.05, up=s.out, chip=0.01)
        # The rail is boarded close, so it carries as the web of a girder does.
        for a in np.arange(x0 - (0.0 if d > 0 else 0.6), x1 - 0.1, 1.25):
            lo_, hi_ = max(a, x0) + 0.008, min(a + 1.24, x1)
            for lo in (0.05, 0.38, 0.70):
                k.plain(k.oak, s.frame(0, y + sag(a + 0.6), d), (lo_, hi_), (lo, lo + r.uniform(0.29, 0.325)), (-0.025, 0.025), tone * r.uniform(0.7, 1.1), grain=0, skip="lr")
        # Something dark in the middle of it, or the sky shows between the boards.
        for a, b in zip(knots, knots[1:]):
            for side in (-1, 1):
                k.dark.brush = NIGHT * 0.6
                k.dark.quad(s.at(a, y - 0.05 + sag(a), d + 0.004 * side), s.at(b, y - 0.05 + sag(b), d + 0.004 * side), s.at(b, y + 1.05 + sag(b), d + 0.004 * side), s.at(a, y + 1.05 + sag(a), d + 0.004 * side), normal=s.out * side)
    for x in np.arange(x0 - 0.2, x1 + 0.1, 0.4):
        k.plain(k.oak, s.frame(0, y + sag(x), 0), (x + 0.008, x + 0.392), (-0.03, 0.03), (-1.12, 1.12), tone * r.uniform(0.7, 1.15), grain=0, spread=0.15, skip="lr")
    for h, out, deck, u in ends:
        lift = y - deck
        face = Side(h.side.at(0, lift, out), h.side.along, h.side.out)
        f = face.frame(u, 0, 0)
        # Two posts on the front carry its end, and the struts stand on blocks nailed to them.
        foot = max(h.low + 0.1, deck - 3.4)
        for e in (-0.95, 0.95):
            k.beam(face.at(u + e, foot, 0.10), face.at(u + e, deck + 2.05, 0.10), 0.28, 0.2, tone * 0.95, up=face.out, chip=0.02)
            long = min(3.6, (deck - foot) * 1.5)
            start = max(foot + 0.35, deck - 2.5)
            Framer(k, Mason(k)).timber(face.at(u + e, start, 0.2), face.at(u + e, deck - 0.52, 0.2 + long), 0.24, 0.28, tone * 1.1, face.out - UP, inset=0.6)
            k.plain(k.oak, face.frame(u + e, 0, 0), (-0.16, 0.16), (start - 0.42, start - 0.02), (0.16, 0.42), tone * 0.8, skip="b")
        # The door stands before the rail of the storey, a step in from the deck.
        k.plain(k.dark, f, (-0.62, 0.62), (deck, deck + 1.95), (0.0, 0.10), (0.2, 0.17, 0.14), skip="lrdub")
        for i in range(4):
            k.plain(k.oak, f, (-0.52 + 0.26 * i + 0.004, -0.52 + 0.26 * (i + 1) - 0.004), (deck + 0.02, deck + 1.88), (0.09, 0.14), tone * 1.15, spread=0.2, skip="b")
        for lo in (0.3, 1.45):
            k.plain(k.oak, f, (-0.5, 0.5), (deck + lo, deck + lo + 0.13), (0.14, 0.17), tone * 0.8, skip="b", grain=0)
        for e in (-0.6, 0.6):
            k.beam(face.at(u + e, deck, 0.10), face.at(u + e, deck + 2.02, 0.10), 0.17, 0.16, tone, up=face.out, chip=0.012)
        k.beam(face.at(u - 1.15, deck + 2.08, 0.12), face.at(u + 1.15, deck + 2.08, 0.12), 0.2, 0.2, tone, chip=0.014)
        # A small roof over it.
        wood = Framer(k, Mason(k))
        wood.slope(face.at(u - 1.25, deck + 2.2, 0.85), face.at(u + 1.25, deck + 2.2, 0.85), face.at(u + 1.25, deck + 2.62, 0.0), face.at(u - 1.25, deck + 2.62, 0.0), sag=0.02, step=1.4, rolls=0.4, base=vec(1, 1, 1), seed=5, verge="lr")

    # Its deck keeps the rain off.
    u = ends[0][3]
    return u - 1.12, u + 1.12, u, ends[0][1], east.face - west.face - ends[1][1], y, 0.0


def shore(k, west, east, z, y, city, r):
    """A great beam that holds two old houses apart."""
    more = 0.0 if city == LEVEL else east.under["lift"] - west.under["lift"]
    s = Side((0, 0, z), (1, 0, 0), (0, 0, 1))
    tone = OAK * 0.40
    ends = []
    for h, at in ((west, y), (east, y - more)):
        u = h.side.along[2] * (z - h.mid)
        part = min(h.parts, key=lambda p: 0 if p.a <= u <= p.b else 1)
        storey = max((n for n, foot in part.feet.items() if foot < at), default=min(part.feet))
        ends.append((h, part.outs[storey], at, u))
    x0, x1 = west.face - MIDDLE + ends[0][1], east.face - MIDDLE - ends[1][1]
    knots = np.linspace(x0, x1, 8)
    rise = lambda x: 0.10 * (1 - (2 * (x - x0) / (x1 - x0) - 1) ** 2)
    for a, b in zip(knots, knots[1:]):
        k.beam(s.at(a, y + rise(a), 0), s.at(b, y + rise(b), 0), 0.36, 0.42, tone, chip=0.035, ends=False)
    for h, out, at, u in ends:
        face = Side(h.side.at(0, y - at, out), h.side.along, h.side.out)
        k.beam(face.at(u, at - 0.75, 0.10), face.at(u, at + 0.75, 0.10), 0.34, 0.2, tone * 0.9, up=face.out, chip=0.025)
        for way in (-1, 1):
            k.beam(face.at(u, at + 0.62 * way, 0.18), face.at(u, at + 0.12 * way, 2.0), 0.17, 0.18, tone * 0.95, chip=0.014)


def build():
    """The house, the cities that have the piece, its meshes by material, and what it covers of the wall,
    its windows and its roofs."""
    made, by_id = [], {}
    every = houses()
    for n, h in enumerate(every):
        r = np.random.default_rng(760 + n)
        h.openings = rooms(h, r)
        k = Kit(4000 + n)
        front(k, h, r)
        by_id[h.id] = h
        h.sails = []
        if h.id not in HIGH and h.id != WEST_END:
            for u, w, kind in h.openings:
                part = next((p for p in h.parts if p.a <= u <= p.b), None)
                if part is None or kind == "gate" and r.random() < 0.6 or kind == "stall" and h.id not in SHOPS and r.random() < 0.12:
                    continue
                near, top = part.outs[1], part.feet[1] + 0.12
                half = min(w + r.uniform(0.2, 0.4), u - part.a, part.b - u)
                bridge = h.id == EAST_END and abs(u - h.side.along[2] * (BRIDGE_Z - h.mid)) < half + 1.2
                if top - (h.under["cloth"] + CLEAR + 0.17) > 0.28 and half > 0.9 and not bridge:
                    h.sails.append((u, half, top, near + 0.1, int(r.integers(9999))))
        if h.id in ARMS and not arm(k, h, *ARMS[h.id], r):
            print("no room for a load at", h.id)
        for where, over, picture in SIGNS.get(h.id, ()):
            sign(k, h, where, over, picture, r)
        old_plaster(k, h, np.random.default_rng(820 + n))
        made.append((h, LEVEL | TERRACES, k, (), h.panes, h.tents))
        for city in (LEVEL, TERRACES):
            k = Kit(5000 + n)
            below(k, h, city, np.random.default_rng(790 + n))
            for u, half, top, near, seed in h.sails:
                sail(k, h, u, half, top, near, city, np.random.default_rng(seed))
            made.append((h, city, k, h.covered, (), ()))
            h.covered = []
    for city in (LEVEL, TERRACES):
        k = Kit(17)
        deck = crossing(k, by_id[WEST_END], by_id[EAST_END], city, np.random.default_rng(17))
        made.append((by_id[WEST_END], city, k, (), (), (deck,)))
        for a, b, z, y in SHORES:
            if y:
                k = Kit(int(-z))
                shore(k, by_id[a], by_id[b], z, y, city, np.random.default_rng(int(-z)))
                made.append((by_id[a], city, k, (), (), ()))
    return [(h, cities, {name.rstrip("_"): b.arrays() for name, b in k.batches.items() if b.i}, *more) for h, cities, k, *more in made]


def checks(made):
    """What breaks the rules of the street."""
    wrong = []
    for h, cities, meshes, *_ in made:
        if not meshes:
            continue
        if cities == LEVEL | TERRACES:
            # No timber before the opening of a gate.
            for u, w, kind in h.openings:
                foot, rise, half = (GREAT[1], GREAT[2], GREAT[0]) if kind == "great" else (1.62, w * 0.92, w)
                for city in (LEVEL, TERRACES) if kind != "stall" else ():
                    ground = min(h.foot(u - w, city), h.foot(u + w, city))
                    for name in ("oak", "cut"):
                        a = meshes.get(name)
                        if a is None:
                            continue
                        q = (a["p"][a["i"]].astype(float) - h.side.o)
                        x, y, out = (q @ h.side.along).mean(1) - u, q[..., 1].min(1), (q @ h.side.out).min(1)
                        arch = ground + foot + rise * np.sqrt(np.maximum(0, 1 - (x / half) ** 2))
                        if ((np.abs(x) < half - 0.05) & (y < arch - 0.05) & (out < 0.5)).any():
                            wrong.append((h.id, city, "before the gate", kind, name))
        p = np.concatenate([a["p"] for a in meshes.values()]).astype(float)
        d = (p - h.side.o) @ h.side.out
        inside = np.abs((p - h.side.o) @ h.side.along) < h.wide / 2 + 0.6
        for near, limit, name in ((FLAT, "reach", "by the wall"), (3.0, "cloth", "by the front")):
            least = CLEAR + (BANK if cities == LEVEL else h.under[limit])
            low = p[(d > near + 0.005) & (d < 4.2) & inside & (p[:, 1] < least - 0.005)]
            if len(low):
                wrong.append((h.id, cities, name, len(low), round(float((least - low[:, 1]).max()), 2)))
        far = p[(d > 4.2) & (p[:, 1] < h.eave - 0.6)]
        if cities == LEVEL | TERRACES:
            if len(far) and far[:, 1].min() - h.under["street"] < 3.5:
                wrong.append((h.id, "a load", round(float(far[:, 1].min() - h.under["street"]), 2)))
        elif len(far):
            # The bridge and the beam, against the ground under each metre of them.
            z = float(np.median(p[:, 2]))
            line = min(GROUND["_under"], key=lambda v: abs(float(v) - z))
            under = np.array(GROUND["_under"][line])
            x = p[:, 0] + MIDDLE
            street = (x > -218.5) & (x < -208.5)
            ground = np.interp(x, under[:, 0], under[:, 1]) - h.under["lift"] if cities == TERRACES else np.where(street, 0.0, BANK)
            free = p[:, 1] - ground
            span = (x > -222.0) & (x < -205.0)
            for where, least, name in ((street, OVER_CARTS, "over the carts"), (span & ~street, OVER_BANKS, "over the banks")):
                if free[where].min() < least:
                    wrong.append((h.id, cities, name, round(float(free[where].min()), 2)))
    return wrong


if __name__ == "__main__":
    count = {LEVEL: 0, TERRACES: 0}
    kinds, by_house = {}, {}
    made = build()
    for h, cities, meshes, *_ in made:
        n = sum(len(a["i"]) for a in meshes.values())
        by_house[h.id] = by_house.get(h.id, 0) + n * (1 if cities == 3 else 0.5)
        for city in count:
            count[city] += n if cities & city else 0
        for name, a in meshes.items():
            kinds[name] = kinds.get(name, 0) + (len(a["i"]) if cities & TERRACES else 0)
    print({name[-4:]: round(n) for name, n in by_house.items()})
    print("level and terraces", count, dict(sorted(kinds.items(), key=lambda e: -e[1])))
    for line in checks(made):
        print("WRONG", *line)
