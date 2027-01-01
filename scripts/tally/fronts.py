"""Fronts for the houses along a street: what they carry out over it, in storeys of oak and plaster.

    uv run --no-project --with numpy python scripts/tally/fronts.py the_cut

prints how much there is of it on that street, and what breaks its rules. `streets.py` says which houses
have a front there, how far they may reach and what hangs on them. Nothing in this file knows a place.

No house gets higher: eaves and ridges are those of `building_verticals` and `add_building_roof` in
src/city/mod.rs, for a house without jetties of its own. People walk close along the walls, so nothing
stands on the ground but what lies within `FLAT` of the wall, and all else is `CLEAR` over the street.

A front counts from the floor of its house. In the city that climbs, the street can lie metres over it
or slope along it. `ground/STREET.json` has the ground by the floor of each house (`ground.py` makes
it). The gates and the stalls stand on the ground, so those are made once for each city.
"""
import json
import sys
from functools import cache
from math import cos, hypot, pi, sin
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True

import alley  # noqa: E402
import approach  # noqa: E402
import backlanes  # noqa: E402,F401
import bellside  # noqa: E402
import cartway  # noqa: E402
import chapter  # noqa: E402
import eastside  # noqa: E402,F401
import far  # noqa: E402
import glaziers  # noqa: E402
import lane  # noqa: E402
import northside  # noqa: E402
import opposite  # noqa: E402
import parish  # noqa: E402
import portway  # noqa: E402
import precinct  # noqa: E402,F401
import sides  # noqa: E402
import sixlanes  # noqa: E402,F401
import slip  # noqa: E402
import stock  # noqa: E402
import stores  # noqa: E402
import trades  # noqa: E402
import trialwall  # noqa: E402
import wallfoot  # noqa: E402
import wallfoot_north  # noqa: E402,F401
import wallfoot_proof  # noqa: E402,F401
import wallfoot_south  # noqa: E402,F401
import warden  # noqa: E402
import westside  # noqa: E402
import westway  # noqa: E402
import ways  # noqa: E402
import yard  # noqa: E402
from bridge import gate  # noqa: E402
from frame import LIME, OAK, OLD, Carpenter  # noqa: E402
from kit import UP, Arch, Kit, Mason, Side, unit, vec  # noqa: E402
from square import SACKING, bundle  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
STOREY = 3.15
CLEAR, FLAT = 2.6, 0.16
LEVEL, TERRACES = 1, 2
# How far the game's own roof sails past its walls, and how far these do beside a near neighbour.
EAVES, VERGE = 0.55, 0.32
# The rain map of the game has squares of two metres. The row at the wall reaches this far in.
BEHIND = -0.9
# The great gate: half its breadth, where its arch begins and how much it rises.
GREAT = (1.42, 1.85, 1.35)
# A window in the wall under a high front: its foot over the floor, its breadth and its height.
WALL_PANE = (4.35, 0.84, 1.12)
# What the pictures of the city have for a mean, so that a colour can be asked for as it will be seen.
CANVAS, PLASTER = vec(0.37, 0.254, 0.104), vec(0.378, 0.306, 0.182)
CLOTHS = [vec(0.150, 0.128, 0.100), vec(0.120, 0.105, 0.085), vec(0.185, 0.165, 0.135), vec(0.265, 0.240, 0.195), vec(0.095, 0.088, 0.080)]
MADDER = vec(0.175, 0.062, 0.048)
LIMES = [vec(0.34, 0.305, 0.245), vec(0.29, 0.25, 0.195), vec(0.235, 0.205, 0.165), vec(0.40, 0.37, 0.31), vec(0.17, 0.142, 0.110)]
STONE = vec(0.86, 0.72, 0.55)
# The washes of the city, and how many houses have each: white, cream, grey, umber, yellow, smoke, ochre, brick and green.
WASHES = [
    ((0.285, 0.252, 0.200), 7.0), ((0.240, 0.202, 0.148), 6.0), ((0.205, 0.190, 0.162), 6.0), ((0.150, 0.118, 0.084), 4.0), ((0.160, 0.122, 0.080), 3.0),
    ((0.115, 0.100, 0.083), 3.0), ((0.235, 0.160, 0.078), 2.4), ((0.200, 0.122, 0.082), 1.6), ((0.148, 0.151, 0.100), 1.6),
]
NIGHT = vec(0.16, 0.14, 0.12)


class Street:
    """A street, and all that its fronts have to know about it. Lengths are in metres."""

    def __init__(self, name, middle, houses, **more):
        # The file of its fronts in assets/places, the place that their meshes count from, and the houses
        # with the number of the wall that each has on the street.
        self.name, self.middle, self.houses = name, middle, houses
        # How high the ground by the walls is over a level street, and where the dice start.
        self.bank, self.dice = 0.03, (760, 4000, 5000, 790, 820)
        # From wall to wall.
        self.width = 23.4
        # How far out the first storey goes when it is the last one, when there are more over it, and each
        # of those over it. Then the most of all storeys, and of the gable and its brow.
        self.last, self.first, self.step, self.most = (1.2, 1.5), (1.0, 1.25), (0.42, 0.65), 2.45
        self.brow, self.brow_most = (0.28, 0.42), 2.75
        # A house of one storey carries out its gable alone, so far.
        self.loft = (0.95, 1.2)
        # The street lies so high before these houses of one storey that the gable stays on the wall: nobody would get in under it.
        self.flush = set()
        # How far the roof of a gable goes out beside the house, where no neighbour is near.
        self.past = 0.42
        # And where two that stand askew would meet over the gap between them: the most at either end of these houses.
        self.tight = {}
        # How much farther out than its tiles the rain ends on a roof, to the left and to the right, where the roof of a neighbour goes in far below it.
        self.drips = {}
        # How much farther out one half of a broad house stands than the other.
        self.halves = (0.55, 0.8)
        # The tip of a beam with a load, how high it starts over the eaves and how much it rises, and the
        # least that is free under the load.
        self.arm, self.rise, self.load = 5.3, lambda h: (1.0 if h.levels == 2 else 0.45, 1.55), 3.5
        # How far an awning goes out from the front, and how broad and high a painted board is.
        self.sail, self.board = (1.15, 1.45), (1.15, 1.3)
        # How dark it is between the joists, times the others. Where a covered way comes in there are no
        # knees, and light gets in. The game gives what is black there a colour of its own.
        self.gloom = 1.0
        # Where the studs stand closer, since one comes near.
        self.dense = lambda h: True
        # These begin a storey up, over a wall of stone or plaster, on long knees.
        self.high = set()
        # A closed bay stands out from these, and these have a roof with its eaves to the street.
        # And these have a great hatch for goods on every storey, one over the other.
        self.bays, self.pents, self.hatches = set(), set(), set()
        # A beam with a load: where along the house, and what hangs in it.
        self.arms = {}
        # What hangs out under the first storey to show what the people of the house live by (`trades.py`).
        self.trades = {}
        # Painted boards: where along the house, how high over its eaves the middle is, and the picture, by
        # its row and column in `ombreval_shop_signs.png`.
        self.signs = {}
        # Shops stand on these walls whatever the dice say.
        self.shops = set()
        # The plaster is old where a wall is seen from far away: this end of the house, from the street.
        self.bare = {}
        # A great gate that stands a little open.
        self.ajar = None
        # Nothing can stand before the wall here: from and to along it.
        self.taken = {}
        # What the city hangs on the wall itself, a gallery or a sign: from and to along it, and from and
        # to over the floor. No window, knee, awning or board of ours comes there.
        self.kept = {}
        # The upper storey of these is glass from end to end, one half of these has fallen (which of the two), and
        # these are nailed up (where along the wall they had a shop). A line with a basket goes from the first of these houses to the other, and on these
        # walls hang the boards that masons cut stone by: where along them (`portway.py`).
        self.glazed, self.ruined, self.vacant, self.lines, self.moulds = set(), {}, {}, [], {}
        # A plumb line hangs from the ridge of these, and stones carry the storeys of these: where along the wall
        # (`warden.py`).
        self.plumbed, self.corbelled = set(), {}
        # A storey of these is an open gallery: which one, and what is there ("linen", "beds", "goods" or "glass"). And
        # out of these a house for a hoist goes over the street and stands on the wall of the terrace: where
        # along the front.
        self.airy, self.hoists = {}, {}
        # Hides dry in the upper storey of these, behind boards that turn, and eels hang in the smoke in the
        # loft of these: which half of the house. And these have the poles of the boatmen on their front, or rope in hanks.
        self.tanned, self.smoked, self.poled, self.hanked = {}, {}, set(), set()
        # And one pane under the roof of these is of oiled cloth (`westway.py`).
        self.oiled = set()
        # Written leaves dry in the open upper storey of these, the edicts are posted on the wall of these (from
        # where to where), and doves live in the upper storey of these (which half of the house, `bellside.py`).
        self.drying, self.posted, self.doves = set(), {}, {}
        # These have one gable, however broad they are. And the washing of these is two blankets.
        self.whole, self.blankets = set(), set()
        # The number that a house has for its dice, where that is not its place in the row.
        self.numbers = {}
        # The ground of a place that is no wall of a house: from and to along X, and along Z (`parish.py`).
        self.site = None
        # What stands and hangs before houses that have no front (`approach.PIECES`): the city keeps their walls as
        # they are. And closed bays that are broader or deeper than others: half the breadth, the depth, and a
        # gable over it. One that also says where along the house has no gable, and only needs room there.
        self.own, self.oriels = {}, {}
        # The next terrace begins so near the wall of these that what is farther out than this does not count.
        self.close = {}
        # Open workshops: for each house where along it, half as broad, where the arch begins, how much that
        # rises (0 for a lintel) and how much of a fire there is. Nothing else is made in that wall.
        self.works = {}
        # The way one walks between them, for the pictures, where the plan has no road with the name of the file, and the road of the plan that it
        # is a part of: the covered ways of the city over it are asked for there.
        self.walk, self.road = None, ""
        # Which of them are smithies, each as its house and where along it.
        self.smithies = ()
        # What they have put out: the house, where along it, how far out, which way it is turned, and what.
        self.stands = []
        # And the washing, from a knee of the first jetty by its number, or from a place along the wall, to
        # the tip of another knee. The cities that have all this: only the one that climbs has a lane under
        # its street.
        self.wash, self.stands_in = {}, (LEVEL, TERRACES)
        # A bowl of iron that hangs in the first of the great beams, so far down.
        self.dish = 0.0
        # How light the stones round a door are.
        self.stones = 1.0
        # Houses finer than the others (`chapter.py`): 1 has the small arches along the first storey, and 2 along
        # them all. Which bays have a spire, where the banners hang and in what colour, and the slates by the doors.
        self.carved, self.spires, self.flags, self.slates = 0, set(), {}, {}
        # Where along the front a weaver hangs out new cloth, and where there is a pole with what (`chapter.AIRED`).
        self.woven, self.aired = {}, {}
        # Great bunches of herbs dry under the gable of these.
        self.dried = set()
        # Whether the plaster has the colour that the city gives the house, so that one knows it again.
        self.washed = False
        # Which of the other walls of a house get a few timbers, by their number, and from which height if not from
        # the foot of the first storey (`sides.py`).
        self.beside = {}
        # A lane so narrow that the walls take the light from each other. It has walls of its own (`alley.py`).
        self.lane = False
        # How finely it is made: the tiles and the plaster in larger pieces and less for sale. For a street
        # with less to spend.
        self.rolls, self.grids, self.wares = 0.4, (0.9, 1.15), 1.0
        # What each of the houses across from the places by the city wall has of its own (`opposite.py`).
        self.across = {}
        # Has it so many triangles that there is hardly room for more? Then the backs of the pots in its stalls are left
        # out, and only the place under a lantern gets better wares.
        self.full = False
        # With `lean` the stones of the gates are plain, every third joist has a knee, and there are fewer
        # gates and shops: this share of the homes has one, and most walls no more than one.
        # How often a wall on such a street is left with the first of them.
        self.lean, self.homes, self.few = False, 0.65, 0.7
        # So much of the street has one mesh of each material. And where a simpler form takes over, from
        # the middle of such a piece, or 0 for a street that has none.
        self.stretch, self.far = 60.0, 0.0
        # Do any of the houses stand so near when they change to their simple form that this needs the shores of the
        # beams with loads, and the dark in the hatches?
        self.nearer = False
        # How often a storey has boards and no plaster, and how often each of the limes comes.
        self.boarded, self.limes = 0.17, (0.27, 0.25, 0.2, 0.14, 0.14)
        # A bridge of timber: its houses, a place on the map that it goes over, and its deck over the floor
        # of the first. How high it has to be over the way of the carts and beside it, and how far from
        # the middle of the street that way and the banks go.
        self.bridge, self.over, self.carts = None, (5.5, 5.0), (5.0, 8.5)
        # Great beams that hold two houses apart: the houses, a place under the beam, how high it is over
        # the floor of the first, and where its dice start.
        self.shores = []
        # What else goes from one house to another (`opposite.SPANS`): which it is, the houses, a place under it, and where its dice start.
        # And the awnings of these houses are in stripes of two colours, whatever the dice say.
        self.spanned, self.dyes = [], {}
        for key, value in more.items():
            assert key in self.__dict__, key
            setattr(self, key, value)

    @property
    def ground(self):
        if "land" not in self.__dict__:
            self.land = json.loads((Path(__file__).resolve().parent / f"ground/{self.name}.json").read_text())
        return self.land


class House:
    """A house of the plan, by the wall it has on the street."""

    def __init__(self, street, plan, edge):
        p = np.array(plan["polygon"], float)
        assert len(p) == 4, plan["id"]
        self.street, self.edge = street, edge
        # A house with more than one front has the number of the wall in its name, for the tables: `omb_f0421/3`.
        self.house, self.levels, self.use, self.plan = plan["id"], plan["levels"], plan["use"], plan
        self.id = plan["id"] if street.houses.get(plan["id"]) == edge else f'{plan["id"]}/{edge}'
        a, b = p[edge], p[(edge + 1) % 4]
        self.middle = (a + b) / 2
        self.wide = hypot(*(b - a))
        way = (b - a) / self.wide
        out = np.array((way[1], -way[0]))
        out = out if out @ (self.middle - p.mean(0)) > 0 else -out
        self.deep = max(-(q - self.middle) @ out for q in p)
        self.eave = self.levels * STOREY + 0.45
        self.rise = min(max(min(self.wide, self.deep) * 0.32 + 0.65, 1.25), 4.2)
        # The ridge goes along the longer side. On most houses the gable is towards the street.
        self.across = self.wide > self.deep
        self.half = self.wide / 2 - 0.06
        self.under = street.ground[self.id]
        # `u` runs along the street from the middle of the house, and `d` out over it.
        x, z = self.middle - street.middle
        self.side = Side((x, 0, z), (-out[1], 0, out[0]), (out[0], 0, out[1]))
        self.goods = self.use in ("storage", "trade", "workshop", "industrial")
        # What is covered of the wall below, as (u0, u1, y0, y1), and the windows of the front, as
        # (u, foot, breadth, height, how far out, how deep a room can be behind it). Those that are not out
        # at all are in the wall itself.
        # And what the rain meets, as (u0, u1, ridge, d0, d1, top, slope): how it falls on both sides of
        # the ridge, over the floor of the house.
        self.covered, self.panes, self.tents, self.holes = [], [], [], []
        # The hatches that stand open upstairs, for the simple form: the middle, the foot, the breadth, the height and how far out.
        self.lofts, self.shored = [], []
        self.gap = [street.past] * 2
        # Is there no house as high as this one beside each end of its wall?
        self.bare = [True, True]
        self.kept = street.kept.get(self.id, [])
        # The storeys of the front, as (u0, u1, y0, y1, how far out): the wall of the house is not seen behind
        # them. And what `far.py` has to know of the rest.
        self.storeys, self.bay, self.long, self.hung, self.boards, self.cloths = [], [], [], [], [], {}
        # The gables over its bays: the middle, half the breadth, the foot, the top, and how far out their wall, their
        # brow and the end of their ridge are.
        self.heads = []
        # What else is seen from far away of what only this house has: each draws itself (`opposite.afar`).
        self.own_far = []

    def shape(self, u):
        """The opening of the workshop at this place of the wall."""
        return next(more for at, *more in self.street.works[self.id] if at == u)

    def floor(self, u, city):
        """The floor of the workshop at this place of the wall. One steps up on it from the street."""
        if city == LEVEL:
            return self.street.bank + 0.005
        return self.street.ground["works"][self.id][[at for at, *_ in self.street.works[self.id]].index(u)]

    def free(self, u, y, room=0.25):
        """Does the city have nothing on this piece of the wall?"""
        return all(u[1] < a - room or u[0] > b + room or y[1] < lo - room or y[0] > hi + room for a, b, lo, hi in self.kept)

    def along(self, place):
        """Where a place on the map is, along the wall."""
        x, z = np.asarray(place, float) - self.middle
        return float(x * self.side.along[0] + z * self.side.along[2])

    def land(self, u, d, city):
        """The ground at a place before the house, for what it has put out there."""
        if city == LEVEL:
            return self.street.bank
        us, ds, high = (np.array(self.under["yard"][name]) for name in "udh")
        return float(np.interp(u, us, [np.interp(d, ds, row) for row in high]))

    def foot(self, u, city):
        """The ground by the wall."""
        if city == LEVEL:
            return self.street.bank
        return float(np.interp(u, np.linspace(-self.wide / 2 + 0.1, self.wide / 2 - 0.1, 9), self.under["foot"]))


def stable(text):
    """As stable_hash in src/city/mod.rs."""
    h = 2166136261
    for c in text.encode():
        h = ((h ^ c) * 16777619) & 0xFFFFFFFF
    return h


def city_wash(name):
    """The colour of the plaster of a house, as `Look::of` in src/city/gator.rs has it."""
    own = stable(name)

    def share(salt):
        v = own ^ (salt * 0x9E3779B9 & 0xFFFFFFFF)
        v = ((v ^ (v >> 15)) * 0x85EBCA6B) & 0xFFFFFFFF
        v = ((v ^ (v >> 13)) * 0xC2B2AE35) & 0xFFFFFFFF
        return ((v ^ (v >> 16)) & 0xFFFF) / 65536

    left = share(1) * sum(weight for _, weight in WASHES)
    colour = next((c for n, (c, _) in enumerate(WASHES) if left < sum(w for _, w in WASHES[:n + 1])), WASHES[-1][0])
    return vec(*colour) * (0.86 + 0.28 * share(2) + (0.14 if share(12) < 0.32 else 0.0))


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


def houses(street):
    plan = json.loads((ROOT / "lore/places/ombreval_buildings.json").read_text())
    by_id = {b["id"]: b for b in plan["buildings"]}
    made = [House(street, by_id[name.split("/")[0]], edge) for name, edge in street.houses.items()]
    for h in made:
        for b in plan["buildings"]:
            q = [np.array(corner, float) - h.middle for corner in b["polygon"]]
            along = [x * h.side.along[0] + z * h.side.along[2] for x, z in q]
            out = max(x * h.side.out[0] + z * h.side.out[2] for x, z in q)
            if b["id"] == h.house or abs(out) > 1.5:
                continue
            for end, gap in ((1, min(along) - h.wide / 2), (0, -h.wide / 2 - max(along))):
                if 0 < gap < 2:
                    h.bare[end] = h.bare[end] and b["levels"] < h.levels
                    h.gap[end] = min(0.42, max(0.06, gap / 2 - 0.05))
                    # The tiles go a hand farther out than the eaves. On the older streets no two houses stand so.
                    if street.lean and gap < 2 * EAVES + (0.25 if street.washed else 0.03):
                        # Too near for the roof of a gable to grow as broad as that of the house.
                        h.gap[end] = min(0.40, h.gap[end])
        if street.washed and h.levels == 1 and h.under["reach"] > 0.45:
            # The ground is high here, and the edge of so low a roof must not come down on anybody's head.
            h.gap = [min(0.22, gap) for gap in h.gap]
        h.gap = [min(pair) for pair in zip(h.gap, street.tight.get(h.id, h.gap))]
    return made


class Framer(Carpenter):
    """The same carpenter, but for walls that nobody sees from behind. High up the edges are sharp."""

    fine, lean, gloom, carved = True, False, 1.0, 0

    def __init__(self, k, mason, lean=False):
        super().__init__(k, mason)
        self.lean = lean
        mason.clear, self.studs, self.knees, self.hooks = 0.08, [], [], []

    def timber(self, a, b, wide, deep, base, out, ends=False, cut=0.0, inset=0.0, spread=0.14):
        """`inset` is how far in from its ends the shade is measured: they go into other timbers."""
        k, m = self.k, self.k.oak
        k.tint(m, base, spread)
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis, long = unit(b - a), float(np.linalg.norm(b - a))
        across = unit(np.cross(axis, out))
        out = np.cross(across, axis) * (1 if np.cross(across, axis) @ out > 0 else -1)
        w, h, c = wide / 2, deep / 2, 0.016 if self.fine and wide > (0.24 if self.lean else 0.2) else 0.0
        cut *= 2 if self.lean else 1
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
        """What lies behind boards and between beams, where one would else see the wall of the house.
        `fronts.rs` makes what is between the joists brown (`brown_between_joists`)."""
        k = self.k
        k.dark.brush = tone
        k.dark.quad(s.at(u[0], y[0], d), s.at(u[1], y[0], d), s.at(u[1], y[1], d), s.at(u[0], y[1], d), normal=s.out)

    def window(self, s, c, f, w, h, kind, base=OLD):
        k = self.k
        if kind == "shut":
            super().window(s, c, f, w, h, kind, base)
            return portway.shut(self, s, c, f, w, h, base)
        if kind == "open":
            return super().window(s, c, f, w, h, "open" if self.fine else "bare", base)
        a, b = c - w / 2, c + w / 2
        # The glass and the room behind it are those of the city (`window_candles.rs` lights them).
        self.mason.hollow(s, (a, b), (f, f + h), 0.08, sides=k.oak, back=None)
        if self.carved:
            chapter.head(k, s, c, f, w, h, base)
        if kind == "shutters":
            self.shutter(s, a, f, w * 0.5, h, -1, k.r.uniform(130, 170), base * 0.85)
            self.shutter(s, b, f, w * 0.5, h, 1, k.r.uniform(130, 170) if k.r.random() < 0.7 else k.r.uniform(8, 25), base * 0.85)

    def knee(self, s, u, y, out, drop, base=OLD, wide=0.15):
        self.knees.append((u, drop))
        self.hooks.append((s, u, y, out, drop))
        tone = base * self.k.r.uniform(0.85, 1.15)
        if drop > 1.0:
            # A long one is nearly straight, as thick as a man's thigh, and stands on a block in the wall.
            wide = 0.25
            p = [(0.10, y - drop), (0.10 + (out - 0.10) * 0.42, y - drop * 0.44), (out - 0.04, y)]
            self.timber(s.at(u, y - drop - 0.35, 0.09), s.at(u, y, 0.09), wide * 0.9, 0.18, tone, s.out, ends=True, inset=0.08)
            self.k.plain(self.k.cut, s.frame(u, 0, 0), (-0.19, 0.19), (y - drop - 0.6, y - drop - 0.33), (-0.02, 0.22), STONE * 0.7, skip="b")
        else:
            n = 2 if self.lean else 3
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
        cuts = np.linspace(*u, 3 if self.lean else 4)
        for a, b in zip(cuts, cuts[1:]):
            self.k.oak.quad(s.at(a, y + high, -0.05), s.at(b, y + high, -0.05), s.at(b, y + high, out), s.at(a, y + high, out), normal=-UP)
        # Over the wall below and between the joists it is dark, not white from the house behind.
        self.dark(s, u, (y - 0.02, y + high), 0.02, NIGHT * 0.5 * self.gloom)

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
            # And over and under a window that is lower than the others.
            for a, b, lo, hi in holes:
                for low, high in ((min(h[2] for h in holes), lo), (hi, max(h[3] for h in holes))):
                    if high - low > 0.01:
                        self.dark(s, (a, b), (low, high), -0.04)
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
        # The studs, the braces and the rail of each storey that has a frame, for `far.py`.
        self.timbers = {}
        self.boarded, self.roof = (), ("none",)

    def over(self, parts):
        """As far out as these."""
        self.top = max(p.top for p in parts)
        return self


def front(k, h, r):
    """Everything that a house carries over the street."""
    wood = Framer(k, Mason(k), h.street.lean)
    wood.gloom, wood.carved = h.street.gloom, h.street.carved
    s = h.side
    first = 2 if h.id in h.street.high and h.levels > 2 else 1
    oak = OLD * r.uniform(0.52, 0.72) * vec(1, 0.98, 0.94)
    if h.street.carved:
        # Older and blacker.
        oak = oak * vec(0.70, 0.71, 0.74)
    # The game gives the tiles the colour of the roof behind them.
    tiles = vec(1, 1, 1) * r.uniform(0.92, 1.06)
    pick = lambda: LIMES[int(r.choice(5, p=h.street.limes))] / PLASTER * r.uniform(0.9, 1.08)
    h.parts = [Part(-h.half, h.half, 0.0, 0.0, pick(), oak, tiles)]
    if h.wide > 10.3 and h.id not in h.street.oriels and h.id not in h.street.whole:
        split, more, up = r.uniform(-0.09, 0.09) * h.wide, r.uniform(*h.street.halves), r.uniform(0.35, 0.55)
        two = [(0.0, up), (more, 0.0)] if r.random() < 0.5 else [(more, 0.0), (0.0, up)]
        h.parts = [Part(a, b, *e, pick(), oak * r.uniform(0.85, 1.15), tiles * r.uniform(0.9, 1.1)) for (a, b), e in zip(((-h.half, split), (split, h.half)), two)]
    fallen = h.street.ruined.get(h.id)
    if fallen is not None:
        # The half that stands is the narrower one, and reaches a little farther out.
        split = (0.06 if fallen == 0 else -0.06) * h.wide
        two = [(0.0, 0.0), (0.18, 0.0)] if fallen == 0 else [(0.18, 0.0), (0.0, 0.0)]
        h.parts = [Part(a, b, *e, pick(), oak, tiles) for (a, b), e in zip(((-h.half, split), (split, h.half)), two)]
    if h.street.washed:
        for n, p in enumerate(h.parts):
            p.lime = city_wash(h.house) / PLASTER * (1.06 if n % 2 else 1.0)
    lift = r.uniform(0.0, 0.35) if h.levels > 2 or h.under["reach"] < 0.8 else 0.0
    low = h.under["reach"] + 3.06 + lift
    # Over the sign of the house.
    low = max([low, *(hi + 0.06 for _, _, lo, hi in h.kept if lo > 2 and hi < 4)])
    h.low = STOREY * 2 - 0.14 if first == 2 else low
    # Where the bridge comes in the wall goes straight up, for there is a door at another height in each city.
    # The bridge as well: its two houses.
    flat = h.id in (h.street.bridge or ())[:2]
    deep = r.uniform(*(h.street.last if h.levels == 2 or first == h.levels - 1 else h.street.first))
    steps = [deep]
    for storey in range(first + 1, h.levels):
        steps.append(0.0 if flat else r.uniform(*h.street.step))
    boarded = r.random(h.levels + 1) < h.street.boarded
    # The finer houses have their bay on the first half that is broad enough, and the others on the first or none.
    least = 5.7 if h.street.carved else 6.0
    bay_on = next((n for n, p in enumerate(h.parts) if p.wide > least), None) if h.street.carved else 0 if h.parts[0].wide > least else None
    if h.id in h.street.bays and bay_on is None:
        print("no room for a bay at", h.id)
    for n, p in enumerate(h.parts):
        out = p.more
        for storey, step in zip(range(first, h.levels), steps):
            out = min(out + step, h.street.most)
            p.outs[storey] = out
            p.feet[storey] = max(low, STOREY - 0.14) + p.up if storey == 1 else STOREY * storey - 0.14 + p.up
        # The gable of a house of one storey goes out from the wall itself.
        p.top = out if h.levels > 1 else 0.0
    for n, p in enumerate(h.parts):
        p.boarded = [bool(b) or h.levels == 1 for b in boarded]
        other = h.parts[1 - n] if len(h.parts) > 1 else None
        below = [(-0.95, 0.95, 0, 2.7)] * h.under["door"]
        for storey in range(first, h.levels):
            wood.fine, wood.grid = storey == first, h.street.grids[0 if storey == first else 1]
            before, out = p.outs.get(storey - 1, 0.0), p.outs[storey]
            foot = p.feet[storey]
            head = p.feet[storey + 1] if storey + 1 < h.levels else h.eave - 0.2
            if n == fallen:
                sill = portway.bones(k, wood, h, p, (foot, head), out, r, 1 if n == 0 else -1)
                h.storeys.append([p.a, p.b, sill, h.eave, out])
                continue
            # A wall that goes straight on up has no joists under it.
            sill = foot + (0.22 if out - before > 0.05 else 0.0)
            if h.storeys and h.storeys[-1][:2] == [p.a, p.b]:
                h.storeys[-1][3] = sill
            h.storeys.append([p.a, p.b, sill, h.eave, out])
            if out - before > 0.05:
                long = first == 2 and storey == 2
                drop = 1.9 if long else 0.55 if storey == first else 0.72
                if storey == first and h.id in h.street.corbelled:
                    drop = 0.0
                gates = [(u - w - (0.55 if long else 0.1), u + w + (0.55 if long else 0.1)) for u, w, *_ in h.openings] if storey == first else []
                windows = [(a, b) for a, b, lo, hi in below if hi > foot - drop - 0.2]
                # In the seam between two halves the one that reaches farther out has the knee.
                seam = p.b if p.a < -h.half + 0.01 else p.a
                shared = [(seam - 0.35, seam + 0.35)] if other is not None and p.more < other.more else []
                if long:
                    # Over a gate they are shorter, or gone where there is no room for them.
                    drop = min(r.uniform(1.6, 2.05), foot - h.under["reach"] - CLEAR - 0.605)
                    for u, w, kind in h.openings:
                        crown = max(h.foot(e, city) for e in (u - w, u + w) for city in (LEVEL, TERRACES)) + (GREAT[1] + GREAT[2] + 0.42 if kind == "great" else 2.75)
                        if foot - crown - 0.65 > 1.15:
                            drop = min(drop, foot - crown - 0.65)
                            gates = [q for q in gates if not q[0] < u < q[1]]
                kept = [(a - 0.15, b + 0.15) for a, b, lo, hi in h.kept if lo < foot and hi > foot - drop - 0.4]
                # Without knees more light comes in between the joists.
                wood.gloom = h.street.gloom * (1.0 if drop > 0.2 else 0.5)
                wood.jetty(s.moved(before), (p.a, p.b), foot, out - before, 1.1 if long else (1.35 if storey == first else 1.8) if h.street.lean else 1.05, base=p.oak * 0.9, drop=drop, knees=drop > 0.2, avoid=[*windows, *gates, *shared, *kept], every=3 if h.street.lean else 2)
                wood.gloom = h.street.gloom
                if storey == first and h.id in h.street.corbelled:
                    warden.corbels(k, h, foot, out, np.random.default_rng(47), h.street.corbelled[h.id])
            oriel = h.street.oriels.get(h.id, ())[:3]
            needs = (oriel[2] * h.wide - oriel[0] - 0.1, oriel[2] * h.wide + oriel[0] + 0.1) if len(oriel) > 2 else (p.a, p.b)
            bay = h.id in h.street.bays and n == bay_on and storey == h.levels - 1 and h.free(needs, (foot, head))
            if h.id in h.street.glazed and storey == h.levels - 1:
                boarded[storey] = p.boarded[storey] = False
                below = portway.glass_storey(k, wood, h, p, (sill, head), out, r)
            elif h.street.airy.get(h.id, (0, ""))[0] == storey:
                lane.gallery(k, wood, h, p, (sill, head), out, r, h.street.airy[h.id][1])
                below = []
                boarded[storey] = False
            elif h.id in h.street.drying and storey == h.levels - 1:
                bellside.drying(k, wood, h, p, (sill, head), out, r)
                below = []
                boarded[storey] = False
            elif h.street.doves.get(h.id) == n and storey == h.levels - 1:
                bellside.dovecote(k, wood, h, p, (sill, head), out, r)
                below = []
            elif h.street.tanned.get(h.id) == n and storey == h.levels - 1:
                slip.louvres(k, wood, h, p, (sill, head), out, r)
                below = []
            elif (made := opposite.storey(k, wood, h, p, (sill, head), storey, out, r)) is not None:
                below = made
                boarded[storey] = p.boarded[storey] = False
            else:
                below = storey_wall(k, wood, h, s.moved(out), p, (sill, head), storey, r, boarded[storey], bay)
            if boarded[storey] and (storey + 1 == h.levels or p.outs[storey + 1] - out > 0.05):
                # Behind the joists that lie on the boards. A frame has a beam there.
                wood.dark(s.moved(out), (p.a, p.b), (head - 0.05, head + 0.23), -0.06)
            for e, way in ((p.a, -1), (p.b, 1)):
                inner = 0.0 if other is None or fallen is not None or abs(e) > h.half - 0.01 else other.outs[storey]
                if out - inner > 0.05:
                    end = Side(s.at(e, 0, 0), s.out, s.along * way)
                    over = 0.22 if storey + 1 < h.levels and p.outs[storey + 1] - out > 0.05 else 0.2 if storey + 1 == h.levels else 0.0
                    if h.id in h.street.glazed and storey == h.levels - 1:
                        portway.glass_end(k, wood, end, (inner, out), (sill, head + over), p, r)
                        continue
                    wood.framed(end, (inner, out), (sill, head + over), (), 1.3, base=p.oak, lime=p.lime * 0.92, seed=int(r.integers(90)))
            if other is not None and p.up < other.up:
                # The other half begins higher up. One would see in under it.
                e, way = (p.b, 1) if n == 0 else (p.a, -1)
                near, far_out = other.outs.get(storey - 1, 0.0), min(out, other.outs[storey])
                if far_out - near > 0.01:
                    k.oak.brush, k.oak.shift = p.oak * 0.6, np.zeros(2)
                    top = other.feet[storey] + 0.24
                    k.oak.quad(s.at(e, sill, near - 0.05), s.at(e, sill, far_out), s.at(e, top, far_out), s.at(e, top, near - 0.05), normal=s.along * way, long=0)
        wood.fine = False
        ends = [h.gap[0] if abs(p.a) > h.half - 0.01 else 0.10, h.gap[1] if abs(p.b) > h.half - 0.01 else 0.10]
        if n == fallen:
            portway.rafters(k, wood, h, p, r, 1 if n == 0 else -1)
        elif h.across and (other is None or n == 0):
            # Its roof falls towards the street, and goes on over the front.
            for q in h.parts:
                q.front = q.top
            whole = Part(-h.half, h.half, 0, 0, p.lime, p.oak, p.tiles).over(h.parts)
            pent(k, wood, h, whole, h.gap, r)
            p.roof = whole.roof
        elif h.across:
            pass
        elif h.id in h.street.pents and other is None:
            pent(k, wood, h, p, ends, r)
        else:
            gable(k, wood, h, p, ends, r, single=other is None, boarded=boarded[-1], below=[(a, b) for a, b, lo, hi in below if hi > h.eave - 0.85])
    wood.fine = True
    h.long_knees = sorted({round(u, 2) for u, drop in wood.knees if drop > 1.0})
    # Where every knee is along the wall, and how far down it comes.
    h.props = [(u, y - drop) for _, u, y, _, drop in wood.hooks]
    # Those of the first storey, from end to end of the wall.
    h.hooks = sorted((q for q in wood.hooks if q[2] in {p.feet.get(first) for p in h.parts}), key=lambda q: q[1])
    if first == 2:
        for u, drop in {(round(u, 2), drop) for u, drop in wood.knees if drop > 1.0}:
            p = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
            h.long.append((u, p.feet[2], drop, p.outs[2]))
        h.long.sort()
    if first == 2:
        wall_windows(h, h.long_knees)


def wall_windows(h, knees):
    """The storey under a high front keeps its wall. Its windows are where no knee comes down."""
    ends = [-h.half + 0.5, *knees, h.half - 0.5]
    last = -99.0
    for a, b in zip(ends, ends[1:]):
        u = (a + b) / 2
        crown = [max(h.foot(u, c) for c in (LEVEL, TERRACES)) + (GREAT[1] + GREAT[2] + 0.4 if kind == "great" else 3.0) for v, w, kind in h.openings if abs(u - v) < w + 0.75]
        if b - a > 1.35 and u - last > 2.0 and max(crown, default=0) < WALL_PANE[0] - 0.12 and h.free((u - 0.42, u + 0.42), (WALL_PANE[0], WALL_PANE[0] + WALL_PANE[2])):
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
        c, (w, deep, *place) = p.mid + r.uniform(-0.12, 0.12) * p.wide, h.street.oriels.get(h.id, (1.35, 0.72))
        c = place[0] * h.wide if place else c
        if opposite.kind(h) == "watch":
            c = h.street.across[h.id][1] * h.wide
            opposite.blind_bay(k, wood, face, c, w, deep, foot, head, p, h, r)
        else:
            closed_bay(k, wood, face, c, w, deep, foot, head, p, h, r, h.id in h.street.oriels and not place)
    bridge = h.street.bridge
    at_bridge = h.along(bridge[2]) if bridge and h.id in bridge[:2] else 99.0
    w_bay = w if bay else 0.0
    count = max(1, round(p.wide / 3.3))
    hatch = (h.goods and r.random() < 0.30 and h.id not in h.street.drying or h.id in h.street.hatches) and not bay
    for i in range(count):
        u = p.a + p.wide * (i + 0.5) / count + r.uniform(-0.12, 0.12) * (count > 1)
        if bay and abs(u - c) < w_bay + 0.75 or abs(u - at_bridge) < 1.9:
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
        kind = "shut" if h.id in h.street.vacant else kind
        for j in range(group):
            windows.append((u + (j - (group - 1) / 2) * (w + 0.17), foot + sill, w, high, kind if kind in ("lattice", "shut") or group == 2 and j == 0 else "lattice"))
    windows = [v for v in windows if p.a + 0.3 < v[0] - v[2] / 2 and v[0] + v[2] / 2 < p.b - 0.3 and h.free((v[0] - v[2] / 2, v[0] + v[2] / 2), (v[1], v[1] + v[3]))]
    out = float((face.o - h.side.o) @ h.side.out)
    # The timbers of the wall of the house stand out from it.
    h.panes += [(u, f, w, t, out - 0.065, out - 0.065 - 0.15) for u, f, w, t, kind in windows if kind not in ("open", "shut")]
    h.lofts += [(u, f, w, t, out) for u, f, w, t, kind in windows if kind == "open"]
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
    near = h.street.dense(h)
    wood.studs = []
    mid = foot + 0.62 if r.random() < (0.35 if h.street.lean else 0.6) and tall > 2.2 else None
    wood.framed(face, (p.a, p.b), (foot, head), windows, 0.74 if near else 1.4 if h.street.lean else 0.95, joined=h.street.lean, mid=mid, braces=braces, base=p.oak, lime=p.lime, seed=int(r.integers(90)))
    # A list of its own, for what comes after this puts its studs into the same one.
    p.timbers[storey] = (list(wood.studs), braces, mid)
    if h.street.carved == 2 or h.street.carved and storey == min(p.outs):
        # As high as there is room for between the beam that the storey stands on and its windows.
        top = min([f for _, f, *_ in windows], default=foot + 0.9) - 0.16
        if top - foot - 0.25 > 0.2:
            chapter.arcade(k, face, (p.a + 0.2, p.b - 0.2), (max(foot + 0.25, top - 0.44), top), p.oak)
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


def closed_bay(k, wood, face, c, half, deep, foot, head, p, h, r, gabled=False):
    low, top = foot + 0.05, head - 0.55 if not gabled else head - 0.05
    # Its joists go on from those of the floor. A knee would come down over the window below.
    wood.jetty(face, (c - half, c + half), low - 0.16, deep, 0.9, base=p.oak, high=0.16, knees=False)
    box = face.moved(deep)
    out = float((box.o - h.side.o) @ h.side.out)
    h.bay.append((c, half, deep, low - 0.16, head, out - deep, p.lime, p.oak, p.tiles * 0.9))
    w, sill, high = 0.62, low + 0.62, max(0.6, top - low - 0.95)
    n = max(3, round(2 * half / 0.82))
    windows = [(c + (j - (n - 1) / 2) * (w + 0.16), sill, w, high, "lattice") for j in range(n)]
    # Behind it is the wall that the bay hangs on.
    h.panes += [(u, f, a, b, out - 0.065, deep - 0.065 - 0.17) for u, f, a, b, _ in windows]
    wood.framed(box, (c - half, c + half), (low, top), windows, 0.8, base=p.oak, lime=p.lime * 1.05, seed=int(r.integers(90)))
    for e, way in ((c - half, -1), (c + half, 1)):
        end = Side(face.at(e, 0, 0), face.out, face.along * way)
        # One can look out along the wall from a deep one.
        beside = [(deep / 2, sill, 0.5, high, "lattice")] if deep > 0.9 else []
        wood.framed(end, (0, deep), (low, top), beside, 1.2, base=p.oak, lime=p.lime, seed=int(r.integers(90)))
        for u, f, a, b, _ in beside:
            wood.dark(end, (u - a / 2, u + a / 2), (f, f + b), -0.05, vec(0.05, 0.05, 0.052) / vec(0.08, 0.07, 0.06))
    if h.id in h.street.spires and not h.across and h.id not in h.street.pents:
        # Under eaves there is no room for one.
        chapter.spire(k, wood, face, c, half, deep, top - 0.06, min(chapter.SPIRE, h.rise * 0.6), p.tiles, p.oak, h.street.rolls)
        return
    e = half + 0.2
    if gabled:
        return approach.head(k, wood, h, p, face, box, c, half, deep, top, r)
    wood.slope(face.at(c - e, top - 0.06, deep + 0.26), face.at(c + e, top - 0.06, deep + 0.26), face.at(c + e, top + 0.5, 0), face.at(c - e, top + 0.5, 0), sag=0.02, step=1.4 if not h.street.lean else 2.0, rolls=h.street.rolls, base=p.tiles, seed=int(r.integers(90)), verge="lr")


def pent(k, wood, h, p, ends, r):
    """A roof with its eaves to the street, that leans on the gable of the house itself."""
    s = h.side
    p.front = p.top
    a, b = p.a - ends[0], p.b + ends[1]
    # Where the ground rises by the wall of a low house, the eaves end higher.
    low, top, back = max(h.eave - 0.32, CLEAR + h.under["reach"] + 0.20), h.eave + 0.62, 0.0
    if h.across:
        # It meets the old roof a step inside the wall.
        back = -0.8
        top = h.eave - back * h.rise / (h.deep / 2) + 0.10
    # The gable behind it is low at its corners. Where nobody stands beside it the roof falls to that side as
    # well, or its end would stick up over the roof of the house.
    hip = 0.0 if h.across else min(ends[0] + 0.62 / (h.rise / (h.wide / 2)), p.wide * 0.4)
    hips = [hip if bare else 0.0 for bare in h.bare]
    out = p.top + 0.45
    wood.slope(s.at(a, low, out), s.at(b, low, out), s.at(b - hips[1], top, back), s.at(a + hips[0], top, back), sag=0.05, step=1.3 if not h.street.lean else 2.0, rolls=h.street.rolls, base=p.tiles, seed=int(r.integers(90)), verge="l" * (not hips[0]) + "r" * (not hips[1]), bare=[0.55 * e for e in hips])
    h.tents.append((a, b, (a + b) / 2, BEHIND, p.top + 0.52, (low + top) / 2, 0.0))
    wood.rafters(s.at(a + 0.3 * hips[0], low, out), s.at(b - 0.3 * hips[1], low, out), s.way(0, top - low, back - out), 0.6, 0.8, base=p.oak * 0.8)
    keep, k.r = k.r, np.random.default_rng(29)
    for e, far_in in ((a, hips[0]), (b, -hips[1])):
        if far_in:
            peak = s.at(e + far_in, top, back)
            # No rolls: they are longer than what narrows to a point, and would stand up over it.
            wood.slope(s.at(e, low, back), s.at(e, low, out), peak + s.out * 0.03, peak, sag=0.0, step=2.0, rolls=9.0, base=p.tiles, seed=29)
            k.pole(s.at(e, low + 0.02, out), peak + UP * 0.02, 0.075, p.tiles * 0.9, k.tile, 5, 1.0, ends=False)
    k.r = keep
    p.roof = ("pent", a, b, low, top, back, out, hips)


def gable(k, wood, h, p, ends, r, single, boarded, below):
    """A gable of its own under the ridge of the house, with a roof that goes back into the old one."""
    s = h.side
    loft = h.levels == 1
    out = min(p.top + (p.more + r.uniform(*h.street.loft) if loft else r.uniform(*h.street.brow)), h.street.brow_most)
    flush = h.id in h.street.flush
    if flush:
        out = 0.045
    p.front = out
    rise = h.rise if single else min(p.wide / 2 * 1.12, h.rise - 0.3)
    # Over the heads of the people there is little room for knees under a loft.
    drop = min(0.4, h.eave - 0.45 - h.under["reach"] - CLEAR) if loft else 0.4
    if not flush:
        wood.jetty(s.moved(p.top), (p.a, p.b), h.eave - 0.2, out - p.top, 1.0 if loft else 1.2, base=p.oak * 0.9, high=0.2, drop=drop, knees=drop > 0.2, avoid=below)
    face = Side(s.at(p.mid, 0, out), s.along, s.out)
    half = p.wide / 2
    peak = h.eave + rise
    slope = rise / (h.wide / 2 if single else half)
    top = rise if single else rise
    share = lambda y: 1 - (y - h.eave) / top
    if loft:
        lading = flush or h.id in h.street.arms and p is min(h.parts, key=lambda q: abs(q.mid - h.street.arms[h.id][0] * h.wide))
        if h.street.smoked.get(h.id) == h.parts.index(p):
            slip.smoke_gable(k, wood, h, p, face, half, top, r)
        else:
            loft_gable(k, wood, h, p, face, half, top, out, lading, r)
    elif h.id in h.street.glazed:
        portway.eye(k, wood, h, p, face, half, top, out, r)
    elif boarded:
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
    if not loft and top > 2.0 and r.random() < 0.4 and h.id not in h.street.glazed:
        hatch = face.moved(0.07).frame(0, h.eave + 0.42, 0)
        w, t = 0.38, min(1.05, top * 0.36)
        k.plain(k.oak, hatch, (-w, w), (0, t), (-0.05, 0.03), p.oak * 0.7, skip="b")
        for v in (0.15, 0.8):
            k.plain(k.oak, hatch, (-w, w), (t * v, t * v + 0.1), (0.03, 0.055), p.oak * 0.95, skip="b", grain=0)
    ridge, roofs = 0.06, {}
    p.roof = ("gable", out, peak, slope, [], single)
    for way, end in ((-1, ends[0]), (1, ends[1])):
        near, far = out + 0.42, (VERGE - 0.12 if single else -1.2)
        # The tiles take over from those of the house where these end. Where a neighbour is near they
        # stay on their own side all the way.
        e0, e1 = way * (half + end), way * ((h.wide / 2 + EAVES) if single and end > 0.41 else half + end)
        low = lambda e: h.eave - (abs(e) - (h.wide / 2 if single else half)) * slope
        c = p.mid
        p.roof[4].append((e0, far, e1))
        # The roof of the house goes farther out than boards on the wall.
        if not flush:
            roofs[way] = wood.slope(s.at(c + e0, low(e0) + 0.05, near), s.at(c + e1, low(e1) + 0.05, far), s.at(c, peak + ridge, far), s.at(c, peak + ridge, near), sag=0.02, step=1.4 if not h.street.lean else 2.0, rolls=h.street.rolls, base=p.tiles, seed=int(r.integers(90)), verge="l")
        wood.brace(face if flush else face.moved(0.33), (e0, low(e0) - 0.05), (0, peak - 0.04), 0.24, 0.06, p.oak * 0.85)
    if not flush:
        wood.seated_ridge(s, p.mid, roofs, (out + 0.42, VERGE - 0.12 if single else -1.2), p.tiles, *(((0.8, 0.95), 3) if h.street.lean else ()))
    drip = h.street.drips.get(h.id, (0.0, 0.0))
    h.tents.append((p.mid - half - ends[0] - drip[0], p.mid + half + ends[1] + drip[1], p.mid, BEHIND, out + 0.50, peak + ridge, slope))
    if h.street.carved:
        chapter.knob(k, s.at(p.mid, peak + 0.10, out + 0.36), p.oak)
    if not single:
        # Behind it goes down into the old roof.
        k.tile.brush = p.tiles * 0.8
        k.tile.face([s.at(p.mid - half, h.eave, -1.2), s.at(p.mid + half, h.eave, -1.2), s.at(p.mid, peak, -1.2)], -s.out, [(-half, 0), (half, 0), (0, -top)])


def loft_gable(k, wood, h, p, face, half, top, out, lading, r):
    """The gable of a house of one storey, which goes out alone: grey boards up to the roof. In the middle
    of it is a window, or under a beam the shut hatch that the goods come in by."""
    s, eave = h.side, h.eave
    line = lambda u: eave + top * max(0.0, 1 - abs(u) / half)
    w, foot, tall = (0.98, eave + 0.14, 1.02) if lading else (0.70, eave + 0.66, 0.80)
    a = w / 2
    k.dark.brush = NIGHT * 0.5
    for ring in (
        [(-half, eave), (-a, eave), (-a, line(a))], [(a, eave), (half, eave), (a, line(a))],
        [(-a, eave), (a, eave), (a, foot), (-a, foot)], [(-a, foot + tall), (a, foot + tall), (a, line(a)), (0.0, eave + top), (-a, line(a))],
    ):
        k.dark.face([face.at(u, y, -0.045) for u, y in ring], s.out, [(0, 0)] * len(ring))
    for lo, hi in ((-half, -a), (-a, a), (a, half)):
        n = max(1, round((hi - lo) / 0.27))
        cuts = np.linspace(lo, hi, n + 1)
        cuts[1:-1] += r.uniform(-0.035, 0.035, n - 1)
        for x, to in zip(cuts, cuts[1:]):
            for low in (None, foot + tall) if lo == -a else (eave,):
                # Under the opening the boards end level, and all others end at the roof.
                y0, ends = (eave, (foot, foot)) if low is None else (low, (line(x), line(to)))
                if max(ends) - y0 < 0.03:
                    continue
                k.tint(k.oak, p.oak * 0.85, 0.22)
                d = r.uniform(-0.03, 0.0)
                q = [(x + 0.005, y0), (to - 0.005, y0), (to - 0.005, max(y0, ends[1])), (x + 0.005, max(y0, ends[0]))]
                k.oak.face([face.at(*e, d) for e in q], s.out, [(e[0], -e[1]) for e in q], probes=[face.at(e[0] * 0.9, eave + (e[1] - eave) * 0.6 + 0.15, d) for e in q])
    for v in (-a - 0.06, a + 0.06):
        wood.stud(face, v, (foot - 0.1, foot + tall + 0.1), 0.13, 0.10, p.oak * 1.2, 0.02)
    wood.rail(face, (-a - 0.15, a + 0.15), foot + tall + 0.06, 0.13, 0.12, p.oak * 1.4, 0.02)
    if lading:
        leaf = face.frame(0, foot, 0)
        for way in (-1, 1):
            k.plain(k.oak, leaf, sorted((way * 0.008, way * (a - 0.01))), (0.0, tall), (-0.04, 0.0), p.oak * 0.7, skip="b")
            for v in (0.16, 0.78):
                k.plain(k.oak, leaf, sorted((way * 0.03, way * (a - 0.03))), (tall * v, tall * v + 0.1), (0.0, 0.025), p.oak * 0.95, skip="b", grain=0)
        return
    wood.rail(face, (-a - 0.18, a + 0.18), foot - 0.06, 0.13, 0.16, p.oak * 1.4, 0.03)
    if h.id in h.street.vacant:
        wood.window(face, 0.0, foot, w, tall, "shut", p.oak)
        return
    wood.window(face, 0.0, foot, w, tall, "lattice", p.oak)
    h.panes.append((p.mid, foot, w, tall, out - 0.065, out - 0.065 - 0.15))


def rooms(h, r):
    """Where the gates and the stalls are, as (u, half breadth, kind): between the door and the corners."""
    spans = [(-h.half + 0.2, h.half - 0.2)]
    if h.under["door"]:
        spans = [(-h.half + 0.2, -1.25), (1.25, h.half - 0.2)]
    if h.id in h.street.works:
        return [(u, half, "work") for u, half, *_ in h.street.works[h.id]]
    if h.id in h.street.taken:
        a, b = h.street.taken[h.id]
        spans = [q for lo, hi in spans for q in ((lo, min(hi, a)), (max(lo, b), hi)) if q[1] - q[0] > 0]
    made = []
    great = h.id in h.street.high and not h.under["door"]
    for a, b in spans:
        if b - a < 2.3 or h.use == "residential" and r.random() < 1 - h.street.homes and not great and h.id not in h.street.shops:
            continue
        while b - a >= 2.3:
            room = b - a
            if great:
                w, kind = 1.5, "great"
                great = False
            elif h.id in h.street.shops and room >= 3.0:
                w, kind = min(room - 0.6, r.uniform(3.4, 4.2)) / 2, "stall"
            elif h.use in ("storage", "workshop", "industrial") and r.random() < 0.7 or room < 3.0:
                w, kind = (1.2 if room > 3.2 and r.random() < 0.6 else 0.9), "gate"
            else:
                w, kind = min(room - 0.6, r.uniform(3.0, 4.2)) / 2, "stall"
            u = a + w + 0.3 + r.uniform(0, 0.25) * min(1.0, room - 2 * w - 0.5)
            made.append((u, w, kind))
            a = u + w + 0.45
            if h.street.lean and r.random() < h.street.few:
                break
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
                k.plain(k.cut, f, sorted((way * 0.71, way * (0.71 + long))), (y + 0.005, y + 0.383), (-0.02, 0.11 + 0.012 * (i % 2)), STONE * h.street.stones * r.uniform(0.8, 1.0), skip="bdu" if h.street.lean else "b")
                y += 0.392
        # Over the lintel that the game has.
        for x0, x1, y1 in ((-1.05, -0.3, 2.95), (-0.29, 0.29, 3.02), (0.3, 1.05, 2.95)):
            k.plain(k.cut, f, (x0, x1), (2.66, y1), (-0.02, 0.15), STONE * h.street.stones * r.uniform(0.8, 1.0), skip="b")
    if h.id in h.street.ruined:
        portway.dead_shores(k, h, city, r)
    if h.id in h.street.vacant:
        portway.nailed(k, h, city, r)
    if h.id in h.street.posted:
        bellside.posted(k, h, h.street.posted[h.id], city, r)
    if h.id in h.street.moulds:
        portway.moulds(k, h, h.street.moulds[h.id], city, r)
    if h.id in h.street.works:
        glaziers.over_the_arches(k, h, [(u - w, u + w, h.floor(u, city) + sum(h.shape(u)[1:3])) for u, w, _ in h.openings])
        glaziers.shell(k, h, city, city == TERRACES)
    for u, w, kind in h.openings:
        ground = min(h.foot(u - w, city), h.foot(u + w, city))
        at = Side(s.at(0, ground - 0.04, 0), s.along, s.out)
        if kind == "work":
            ground, shape = h.floor(u, city), h.shape(u)
            at = Side(s.at(0, ground, 0), s.along, s.out)
            open_arch = plain_mason(k)
            open_arch.under = True
            glaziers.workshop(k, open_arch, at, u, shape, r, STONE * h.street.stones, (h.id, u) in h.street.smithies)
            top = shape[1] + shape[2]
            h.covered.append((u - w - 0.4, u + w + 0.4, ground, ground + top + 0.4))
            # The wall is open there, and the room so deep.
            h.holes.append((u, ground, 2 * w, top, 0.0, -glaziers.DEEP))
        elif kind == "stall":
            stall(k, at, u, 2 * w, r, h.street.wares, h.street.full)
            h.covered.append((u - w - 0.2, u + w + 0.2, ground, ground + 2.75))
        elif kind == "great":
            behind(k, at, u, *GREAT)
            gate(k, mason, at, u, r, GREAT, STONE)
            if h.id == h.street.ajar:
                # One leaf stands a little open.
                k.dark.brush = NIGHT * 0.4
                k.dark.quad(at.at(u + 0.02, 0.03, 0.082), at.at(u + 0.44, 0.03, 0.082), at.at(u + 0.44, 3.06, 0.082), at.at(u + 0.02, 3.15, 0.082), normal=s.out)
                k.plain(k.oak, at.frame(u, 0, 0), (0.42, 0.49), (0.03, 3.05), (0.03, 0.155), OAK * 0.55, skip="b")
            h.covered.append((u - 2.0, u + 2.0, ground, ground + 3.7))
        else:
            behind(k, at, u, w, 1.62, w * 0.92)
            gate(k, plain_mason(k) if h.street.lean else mason, at, u, r, (w, 1.62, w * 0.92), STONE)
            h.covered.append((u - w - 0.35, u + w + 0.35, ground, ground + 3.0))


class plain_mason(Mason):
    """One that leaves the edges of his stones sharp, and nothing behind them. One sees his stones from
    `under` where one can walk in through the arch."""

    under = False

    def ring(self, s, arch, deep, d, n, base, legs=0.0):
        k, r = self.k, self.k.r
        turn = np.linspace(0, pi, n + 1)
        for a, b in zip(turn, turn[1:]):
            far = deep[1] * r.uniform(0.92, 1.1)
            p, q = ([(arch.u + (arch.a + e) * cos(t), arch.y + (arch.b + e) * sin(t)) for e in (0.0, far)] for t in (a + 0.012, b - 0.012))
            self.stone([p[0], p[1], q[1], q[0]], s, d[1] * r.uniform(0.85, 1.1), base * r.uniform(0.8, 1.0))
        rows = max(2, round(legs / 0.42))
        for way in (-1, 1):
            for i in range(rows):
                lo, hi, far = legs * i / rows + 0.005, legs * (i + 1) / rows - 0.005, deep[1] * r.uniform(0.9, 1.25)
                x0, x1 = arch.u + way * arch.a, arch.u + way * (arch.a + far)
                self.stone([(x0, lo), (x1, lo), (x1, hi), (x0, hi)], s, d[1] * r.uniform(0.85, 1.1), base * r.uniform(0.8, 1.0))

    def stone(self, ring, s, d, base):
        """The face of it, and the sides that one sees."""
        m = self.k.cut
        self.k.tint(m, base, 0.08)
        m.face([s.at(*q, d) for q in ring], s.out, [(q[0], -q[1]) for q in ring])
        middle = np.mean(ring, 0)
        for a, b in ((ring[0], ring[3]), (ring[1], ring[2]), *(((ring[0], ring[1]),) if self.under else ())):
            way = np.array(((a[1] - b[1]), (b[0] - a[0])), float)
            way = way if way @ ((np.array(a) + b) / 2 - middle) > 0 else -way
            m.face([s.at(*a, 0), s.at(*b, 0), s.at(*b, d), s.at(*a, d)], s.way(*way, 0), [(0, 0), (0.4, 0), (0.4, d), (0, d)])


def behind(k, s, u, half, foot, rise):
    """The dark behind the boards of a gate. The wall of the house is pale, and shone through them."""
    turn = np.linspace(0, pi, 9)
    ring = [(-half, 0.0), (half, 0.0), *((half * cos(t), foot + rise * sin(t)) for t in turn)]
    k.dark.brush = NIGHT * 0.5
    k.dark.face([s.at(u + x, y, 0.022) for x, y in ring], s.out, [(0, 0)] * len(ring))


def stall(k, s, u, wide, r, wares=1.0, full=False):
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
    n = max(3, round(wide / 0.5)) if wares > 0.6 else max(2, round(wide / 1.1))
    for i in range(n):
        k.plain(k.oak, f, (-a + wide * i / n + 0.09 * (i == 0) + 0.005, -a + wide * (i + 1) / n - 0.09 * (i == n - 1) - 0.005), (-0.3, foot - 0.12), (0, 0.06), tone * 0.8, spread=0.2, skip="bdu")
    k.plain(k.oak, f, (-a, a), (1.62, 1.66), (0, 0.13), tone, skip="b", grain=0)
    before, things = {name: (len(b.p), len(b.i)) for name, b in k.batches.items()}, []
    for shelf in (foot, 1.66):
        x = -a + 0.25
        while x < a - 0.2:
            things.append(f.at(x, shelf, 0.075))
            size, high = r.uniform(0.045, 0.062), r.uniform(0.13, 0.42)
            if r.random() < 0.6:
                k.pole(f.at(x, shelf, 0.075), f.at(x, shelf + high, 0.075), size, vec(0.27, 0.155, 0.10) * r.uniform(0.6, 1.2), k.clay, 5, r.uniform(0.6, 1.0))
            else:
                k.plain(k.sack, f, (x - 0.12, x + 0.12), (shelf, shelf + high * 0.6), (0.02, 0.13), SACKING * r.uniform(0.35, 0.75), skip="bd")
            x += r.uniform(0.34, 0.75) / wares
    if full:
        for name, b in k.batches.items():
            stock.seen(b, *before[name], s.out)
    # Where they are in the meshes, for a stall that gets others (`restock`).
    k.__dict__.setdefault("things", {})[round(float(u), 4)] = things
    k.__dict__.setdefault("wares", {})[round(float(u), 4)] = {name: (*before[name], len(b.p), len(b.i)) for name, b in k.batches.items() if len(b.i) > before[name][1]}


def restock(k, h, u, half, city, kind, r, at):
    """Take what lies in a stall out of it, and fill it with what one sees by its lantern, which hangs at `at`. On a
    street that is `full` the wares are only there, and the others stay as they are."""
    alone = at - u if h.street.full else None
    things, posts = k.things.pop(round(float(u), 4)), np.linspace(-half, half, (3 if 2 * half > 3.4 else 2) + 1)

    def inside(face):
        """Is this of a thing that lies between the posts where the lantern is? A sack goes whole or not at all."""
        if alone is None:
            return True
        p = np.mean([b.p[c] for c in face], 0)
        own = min((thing for thing in things if -0.05 < p[1] - thing[1] < 0.6), key=lambda thing: abs((thing - p) @ h.side.along))
        x = (own - h.side.o) @ h.side.along - u
        return any(lo < alone < hi and lo < x < hi for lo, hi in zip(posts, posts[1:]))

    for name, (p0, i0, p1, i1) in k.wares.pop(round(float(u), 4)).items():
        b = k.batches[name]
        rest = [face for face in b.i[i0:i1] if not inside(face)]
        corners = sorted({c for face in rest for c in face})
        again, gone = {c: p0 + n for n, c in enumerate(corners)}, p1 - p0 - len(corners)
        for row in (b.p, b.s, b.n, b.uv, b.c):
            row[p0:p1] = [row[c] for c in corners]
        less = i1 - i0 - len(rest)
        b.i = b.i[:i0] + [tuple(again[c] for c in face) for face in rest] + [tuple(c - gone for c in face) for face in b.i[i1:]]
        # What came after them in this mesh has moved up.
        for marks in k.wares.values():
            if name in marks and marks[name][0] >= p1:
                marks[name] = tuple(e - moved for e, moved in zip(marks[name], (gone, less, gone, less)))
    ground = min(h.foot(u - half, city), h.foot(u + half, city))
    stock.fill(k, Side(h.side.at(0, ground - 0.04, 0), h.side.along, h.side.out), u, 2 * half, len(posts), kind, r, alone)


def sail(k, h, u, half, top, near, city, r):
    """An awning over a stall: canvas that hangs from the front of the jetty to a bar on two arms, with
    ropes up to the wall."""
    s = h.side
    hem = (h.street.bank if city == LEVEL else h.under["cloth"]) + CLEAR + 0.17
    if h.street.lean:
        # A short one would stand on end.
        hem = max(hem, top - 0.7)
    out = near + r.uniform(*h.street.sail)
    u0, u1 = u - half, u + half
    striped = r.random() < 0.16
    colour = CLOTHS[int(r.choice(5, p=[0.32, 0.26, 0.2, 0.14, 0.08]))]
    if opposite.kind(h) == "stained":
        colour = opposite.dusty(colour)
    other, striped = MADDER, striped or h.id in h.street.dyes
    colour, other = (vec(*dye) for dye in h.street.dyes.get(h.id, (colour, other)))
    h.cloths.setdefault(city, []).append((hem, out, (colour + other) / 2 if h.id in h.street.dyes else colour))
    n, m, wide = (4, 2, 2) if h.street.lean else (8, 4, 2)
    if h.id in h.street.dyes:
        # Each stripe is a good foot broad.
        n, wide = max(5, round((u1 - u0) / 0.42)) | 1, 1
    us, ts = np.linspace(u0, u1, n + 1), np.linspace(0, 1, m + 1)
    sag = r.uniform(0.10, 0.17)
    waves = r.uniform(0, 6, 2)
    grid = np.array([[s.at(v, top + (hem + 0.02 - top) * t - sag * sin(pi * t) * (0.7 + 0.3 * sin(i * 1.7 + waves[0])) - (0.0 if t < 1 else 0.02 * abs(sin(i * 1.3 + waves[1]))), near + 0.03 + (out - near - 0.02) * t) for t in ts] for i, v in enumerate(us)])
    for way in (1, -1):
        for i in range(n):
            dye = other if striped and i // wide % 2 else colour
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
        dye = other if striped and i // wide % 2 else colour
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
    reach = h.street.arm
    floor = h.under["street"] + h.street.load + 0.1
    # Where the street lies high over the house the beam has to begin high in the gable.
    root, up = h.street.rise(h)
    root += h.eave
    tip = root + up
    tone = OAK * 0.42
    k.beam(s.at(u, root - 0.1, out - 0.5), s.at(u, tip, reach), 0.24, 0.30, tone, chip=0.025, cut=1.5)
    shores = [(s.at(u, root - y, wall(root - y) + 0.03), s.at(u, root + (tip - root) * t - 0.1, out + (reach - out) * t)) for y, t in ((1.75, 0.66), (0.85, 0.30))]
    for a, b in shores:
        k.beam(a, b, 0.16, 0.19, tone * 0.95, chip=0.014)
    h.shored += shores if h.street.nearer else []
    end = s.frame(u, tip - 0.22, reach - 0.25)
    k.pulley(end, 0.2, OLD * 0.45)
    size = dict(bale=(1.25, 0.8, 1.0), basket=(1.3, 0.55, 1.3), cask=(0.8, 1.05, 0.8), coils=(1.0, 0.95, 0.42), bell=(0.98, 0.95, 0.98), planks=(2.2, 0.34, 0.50), stone=(0.86, 0.58, 0.60), salt=(1.15, 0.74, 0.9), wheel=(1.1, 1.1, 0.24), beef=(0.40, 2.00, 0.62), panes=(1.10, 0.36, 0.60), buckets=(1.05, 1.62, 1.05), sacks=(0.95, 0.88, 0.55), bark=(0.95, 0.88, 0.55), **westside.SIZES)[what]
    sling = 0.85 if tip - floor > 3.2 else 0.5
    room = tip - 0.75 - sling - size[1] - floor
    if room < 0:
        return False
    low = floor + room * r.uniform(0.05, 0.45)
    h.hung.append((u, root - 0.1, tip, reach, out, low, size, OAK))
    if what in opposite.LOADS:
        h.load = opposite.LOADS[what]
    if what in westside.AFAR:
        h.load = westside.AFAR[what]
    load = s.frame(u, low, reach - 0.25)
    if what in ("bale", "salt"):
        cloth = SACKING * r.uniform(0.6, 0.95) if what == "bale" else SACKING * vec(1.45, 1.5, 1.6)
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
    elif what == "coils":
        coils(k, load, size, r)
    elif what == "bell":
        bell(k, load, size)
    elif what == "planks":
        for i in range(6):
            across, up_ = -0.125 + 0.25 * (i % 2), 0.045 + 0.105 * (i // 2)
            shift = r.uniform(-0.09, 0.09)
            k.beam(load.at(-1.0 + shift, up_, across), load.at(1.0 + shift, up_, across), 0.235, 0.09, OLD * r.uniform(0.75, 1.1), chip=0, spread=0.1)
    elif what == "stone":
        k.plain(k.cut, load, (-0.43, 0.43), (0.0, 0.56), (-0.30, 0.30), STONE * 0.8, skip="")
    elif what == "wheel":
        glaziers.wheel(k, load.on(0, 0.55, 0), 0.55, OLD * 0.52, n=16, spokes=10)
    elif what == "beef":
        # Open towards those who come up from the gate, and with its foreleg out over the street, against the sky.
        half_ox = load.on(turn=100)
        half_ox.x = -half_ox.x
        cartway.beef(k, half_ox, size)
    elif what == "panes":
        westway.straw_crate(k, load, size, ("green", "sky", "amber", "teal", "pale"), r, tall=0.50)
    elif what == "buckets":
        opposite.buckets(k, load, r)
    elif what in ("sacks", "bark"):
        opposite.sacks(k, load, SACKING * 1.5 if what == "sacks" else opposite.DUSTY / vec(0.30, 0.235, 0.15), r)
    elif what in westside.LOADS:
        westside.LOADS[what](k, load, r)
    else:
        k.barrel(load, 0.42, 1.05, OLD * 0.5, n=12, solid=False)
        # Nor have the casks that stand there.
        k.oak.brush, k.oak.shift = OLD * 0.35, np.zeros(2)
        ring = [(0.42 * 0.93 * cos(2 * pi * j / 12), 0.42 * 0.93 * sin(2 * pi * j / 12)) for j in range(12)]
        k.oak.face([load.at(x, 0.0, z) for x, z in ring], -UP, ring)
        size = (0.80, 1.05, 0.80)
    # The ropes go down along the sides and cross under it, and meet in an iron ring.
    knot = load.at(0, size[1] + sling, 0)
    if what == "coils":
        # They hang in a loop through their eyes.
        for way in (-1, 1):
            k.rope([knot, load.at(0, size[1] * 0.80, way * size[2] * 0.62), load.at(0, size[1] * 0.80, 0)], 0.026, base=(0.30, 0.22, 0.145), n=4)
    if what in ("bell", "wheel", "beef", "buckets", "sacks", "bark", "cauldron"):
        # That of the ox parts over its hoof.
        k.rope([knot, load.at(0, size[1] * (1.055 if what == "beef" else 0.96), 0)], 0.030, base=(0.30, 0.22, 0.145), n=5)
    # Round loads have them on their own round, and the bale on its rounded corners.
    wide, narrow = dict(bale=((0.55, 0.42), (0.56, 0.43)), salt=((0.50, 0.37), (0.51, 0.38)), basket=((0.475, 0.475), (0.345, 0.345)), cask=((0.315, 0.315), (0.30, 0.30)), planks=((0.70, 0.265), (0.70, 0.265)), stone=((0.26, 0.315), (0.26, 0.315)), panes=((0.40, 0.33), (0.40, 0.33)), parcel=((0.44, 0.40), (0.44, 0.40))).get(what, (None, None))
    for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1)) if what not in ("coils", "bell", "wheel", "beef", "buckets", "sacks", "bark", "cauldron") else ():
        top_, foot_ = load.at(a * wide[0], size[1] * 0.96, b * wide[1]), load.at(a * narrow[0], 0.0, b * narrow[1])
        k.rope([knot, top_, foot_, load.at(0, -0.03, 0)], 0.026, base=(0.30, 0.22, 0.145), n=4)
    k.pole(knot - UP * 0.05, knot + UP * 0.09, 0.055, (1.2, 1.0, 0.9), k.iron, 6)
    # In three lengths, so that only its ends are dark.
    head = end.at(0, -0.3, 0)
    k.rope([head, head - UP * 0.35, knot + UP * 0.3, knot], 0.030, base=(0.30, 0.22, 0.145), n=4)
    k.rope([end.at(0, -0.1, -0.15), s.at(u, root - 0.6, wall(root - 0.6) + 0.05)], 0.022, base=(0.30, 0.22, 0.145), slack=0.15, n=4, parts=4)
    return True


def coils(k, f, size, r):
    """New rope from the walk behind the houses: three coils that hang side by side, each of three turns
    that are held together by two lashings."""
    wide, high, deep = size
    for z in (-deep / 3, 0.0, deep / 3):
        tone = vec(0.62, 0.47, 0.30) * r.uniform(0.75, 1.05)
        half, tall = wide / 2 * r.uniform(0.88, 0.96), high / 2 * r.uniform(0.90, 0.98)
        at = lambda t, e=0.80, side=0.0: f.at(half * e * cos(t), high - tall + tall * e * sin(t), z + side)
        for e, side in ((0.78, -0.036), (0.79, 0.036), (0.90, 0.0)):
            loose, first = r.uniform(-0.03, 0.03, 2), r.uniform(0, 6)
            laid(k, lambda t: at(t + first, e + loose[0] * cos(t + first) + loose[1] * sin(2 * (t + first)), side), 0.041, tone * r.uniform(0.92, 1.06), f.z)
        for t in (0.35, pi - 0.2):
            k.lashing(at(t, 0.83), at(t + 0.1, 0.83) - at(t, 0.83), 0.083, 0.06, tone * 0.6)


def laid(k, at, thick, tone, side, turn=15, n=5):
    """A closed turn of laid rope. It is one piece all the way round, and its strands wind about it:
    from each ring to the next they go on by one corner. `at` is its middle, for an angle."""
    angles = [2 * pi * i / turn for i in range(turn)]
    middle = [at(t) for t in angles]
    rings = []
    for i, p in enumerate(middle):
        out = unit(np.cross(middle[(i + 1) % turn] - middle[i - 1], side))
        rings.append([(p, out * cos(a) + side * sin(a)) for a in (2 * pi * (i + j) / n for j in range(n))])
    k.sack.brush, k.sack.shift = np.asarray(tone, float), np.zeros(2)
    light = (1.10, 0.66, 1.04, 0.70, 0.92)
    long = float(np.linalg.norm(middle[1] - middle[0]))
    for i in range(turn):
        for j in range(n):
            q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            ways = [rings[a % turn][b % n] for a, b in q]
            k.sack.face([p + w * thick for p, w in ways], sum(w for _, w in ways), [(long * a, 2 * pi * thick * b / n) for a, b in q], normals=[w for _, w in ways], tones=[light[b % n] for _, b in q])


def bell(k, f, size):
    """A new bell from the yard of the founders, by its crown. It is still dull from the clay."""
    wide, high = size[0] / 2, size[1] * 0.86
    bronze = vec(0.150, 0.098, 0.044)
    k.dark.shift = np.zeros(2)
    k.dark.brush = glaziers.colour(bronze)
    k.lathe(k.dark, f, [(wide, 0.0), (wide * 0.985, high * 0.05), (wide * 0.80, high * 0.22), (wide * 0.66, high * 0.48), (wide * 0.60, high * 0.76), (wide * 0.50, high * 0.93), (wide * 0.20, high), (0.0, high)], n=14)
    k.dark.brush = glaziers.colour(bronze * 1.5)
    k.lathe(k.dark, f, [(wide * 0.715, high * 0.40), (wide * 0.735, high * 0.42), (wide * 0.70, high * 0.45)], n=14)
    k.dark.brush = glaziers.colour(bronze * 0.4)
    k.lathe(k.dark, f, [(0.0, high * 0.86), (wide * 0.46, high * 0.80), (wide * 0.56, high * 0.45), (wide * 0.72, high * 0.18), (wide, 0.0)], n=14)
    # The loop that it hangs by, and the clapper.
    for a, b in (((-0.10, high - 0.02), (-0.07, high + 0.12)), ((-0.07, high + 0.12), (0.07, high + 0.12)), ((0.07, high + 0.12), (0.10, high - 0.02))):
        k.pole(f.at(*a, 0), f.at(*b, 0), 0.030, glaziers.colour(bronze), k.dark, 5, 1.0, ends=False)
    k.pole(f.at(0, high * 0.8, 0), f.at(0.02, 0.05, 0), 0.022, (1.2, 1.0, 0.9), k.iron, 5, 1.6)


def sign(k, h, where, over, picture, r):
    """A board as broad as a door on an arm of oak, with the picture of the trade on both its sides."""
    s, u, (wide, high) = h.side, where * h.wide, h.street.board
    middle = max(h.eave + over, h.under["street"] + h.street.load + 0.1 + high / 2)
    part = next((p for p in h.parts if p.a <= u <= p.b), h.parts[0])
    arm_y = middle + high / 2 + 0.24
    wall = lambda y: part.front if y > h.eave - 0.2 else part.top
    out, tone = wall(arm_y), OAK * 0.42
    if out == part.top:
        # Not before a window.
        free = lambda v: all(abs(v - c) > w / 2 + 0.22 or not f - 0.3 < arm_y < f + t + 0.3 for c, f, w, t, d, _ in h.panes)
        u = min((v for v in np.linspace(part.a + 0.3, part.b - 0.3, 60) if free(v)), key=lambda v: abs(v - u))
    near = out + 0.42
    h.boards.append((u, arm_y, out, near, wide, high, middle, tone))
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
    if h.id in h.street.high and h.plan["material"] == "plaster":
        busy = [(u - w - 0.6, u + w + 0.6, 4.3) for u, w, _ in h.openings] + [(u - w / 2 - 0.2, u + w / 2 + 0.2, 9) for u, f, w, t, d, _ in h.panes if d == 0]
        busy += [(u - 0.22, u + 0.22, 9) for u in h.long_knees] + [(-1.3, 1.3, 3.3)] * h.under["door"]
        for _ in range(60):
            wide, high = r.uniform(0.5, 1.7), r.uniform(0.5, 1.4)
            u, y = r.uniform(-h.half + 0.8, h.half - 0.8), r.uniform(1.3 + high / 2, 5.6 - high / 2)
            if all(u + wide / 2 < a or u - wide / 2 > b or y - high / 2 > top for a, b, top in busy):
                flake(k, s, u, y, wide, high, r)
                busy.append((u - wide / 2 - 0.3, u + wide / 2 + 0.3, 9))
    if h.id in h.street.bare:
        # The wall round the corner, in metres from the street.
        end = h.street.bare[h.id]
        side = Side(s.at(end * h.wide / 2, 0, 0), -s.out, s.along * end)
        p = np.array(h.plan["polygon"], float)
        # Of the walls beside that on the street, the one at this end.
        edge = next(e for e in ((h.edge + 1) % 4, (h.edge + 3) % 4) if h.along((p[e] + p[(e + 1) % 4]) / 2) * end > 0)
        far = edge == (h.edge + 3) % 4
        away = [(abs(along - (h.deep if far else 0)), y, w, t) for along, y, w, t in city_windows(h.plan, edge)]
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


def between(first, second, u, out, other):
    """What goes straight over the street from one front to another: its line, and where it begins and
    ends on it."""
    s = first.side
    zero = float(s.o @ s.out)
    line = Side(s.at(u, 0) - s.out * zero, s.out, s.along)
    return line, zero + out, zero + float((second.side.o - s.o) @ s.out) - other


def crossing(k, west, east, city, r):
    """The bridge of timber from house to house, with a door at either end. `city` says how much higher
    the east one stands."""
    _, _, place, y = west.street.bridge
    more = 0.0 if city == LEVEL else east.under["lift"] - west.under["lift"]
    ends = []
    for h, deck in ((west, y), (east, y - more)):
        storey = max((n for n, foot in h.parts[0].feet.items() if foot < deck + 0.2), default=1)
        u = h.along(place)
        part = next(p for p in h.parts if p.a <= u <= p.b)
        ends.append((h, part.outs[storey], deck, u))
    s, x0, x1 = between(west, east, ends[0][3], ends[0][1], ends[1][1])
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
    return u - 1.12, u + 1.12, u, ends[0][1], x1 - x0 + ends[0][1], y, 0.0


def shore(k, west, east, place, y, city, r):
    """A great beam that holds two old houses apart."""
    more = 0.0 if city == LEVEL else east.under["lift"] - west.under["lift"]
    tone = OAK * 0.40
    ends = []
    for h, at in ((west, y), (east, y - more)):
        u = h.along(place)
        part = min(h.parts, key=lambda p: 0 if p.a <= u <= p.b else 1)
        storey = max((n for n, foot in part.feet.items() if foot < at), default=min(part.feet))
        ends.append((h, part.outs[storey], at, u))
    s, x0, x1 = between(west, east, ends[0][3], ends[0][1], ends[1][1])
    knots = np.linspace(x0, x1, 8)
    rise = lambda x: 0.10 * (1 - (2 * (x - x0) / (x1 - x0) - 1) ** 2)
    for a, b in zip(knots, knots[1:]):
        k.beam(s.at(a, y + rise(a), 0), s.at(b, y + rise(b), 0), 0.36, 0.42, tone, chip=0.035, ends=False)
    for h, out, at, u in ends:
        face = Side(h.side.at(0, y - at, out), h.side.along, h.side.out)
        k.beam(face.at(u, at - 0.75, 0.10), face.at(u, at + 0.75, 0.10), 0.34, 0.2, tone * 0.9, up=face.out, chip=0.025)
        for way in (-1, 1):
            k.beam(face.at(u, at + 0.62 * way, 0.18), face.at(u, at + 0.12 * way, 2.0), 0.17, 0.18, tone * 0.95, chip=0.014)


HOUSE, GROUND, CROSSING, WAY, STAND = range(5)


def looks(h, openings):
    """What one remembers of a house from the street: does it have a stall, a gate and a bay?"""
    kinds = {kind for _, _, kind in openings}
    return "stall" in kinds, bool(kinds - {"stall"}), h.id in h.street.bays


def cast_all(street, every):
    """The dice for each ground floor. No house has the same of a stall, a gate and a bay
    as the one beside it, but for two that have none of them. They stand in a row, one side after the other."""
    number = [street.numbers.get(h.id, n) for n, h in enumerate(every)]
    cast = lambda n, again: np.random.default_rng(street.dice[0] + number[n] + 10007 * again)
    if not street.lean:
        return [cast(n, 0) for n in range(len(every))]
    ways = []
    for n, h in enumerate(every):
        found = {}
        for again in range(40):
            found.setdefault(looks(h, rooms(h, cast(n, again))), again)
        ways.append(list(found.items()))

    @cache
    def pick(n, last):
        if n == len(every):
            return []
        for look, again in ways[n]:
            alike = n and every[n].side.out @ every[n - 1].side.out > 0 and look == last and any(look)
            rest = None if alike else pick(n + 1, look)
            if rest is not None:
                return [again] + rest
        return None

    picked = pick(0, None)
    if picked is None:
        raise SystemExit(f"{street.name}: neighbours look the same whatever the dice say")
    return [cast(n, again) for n, again in enumerate(picked)]


def build(street):
    """The house, the cities that have the piece, its meshes by material, what it covers of the wall, its
    windows and its roofs. Then the storeys that hide the wall, what kind of piece it is, the house at its
    other end, and its meshes for far away."""
    made, by_id = [], {}
    # What each house has along the ground, in either city.
    low = {}
    every = houses(street)
    casts = cast_all(street, every)
    fronts, grounds, walls, plasters = street.dice[1:]
    for place, h in enumerate(every):
        n, r = street.numbers.get(h.id, place), casts[place]
        if h.id in street.own:
            # What its people have before the house and nothing else: the city builds the house as ever.
            own, afar = (pieces[street.own[h.id]] for pieces in (approach.PIECES | parish.PIECES | stores.PIECES | trialwall.PIECES | wallfoot.PIECES | warden.PIECES, approach.AFAR | parish.AFAR | stores.AFAR | trialwall.AFAR | wallfoot.AFAR | warden.AFAR))
            by_id[h.id], h.openings, h.parts, h.sails = h, [], [], []
            for city in (None, LEVEL, TERRACES):
                k, simple = Kit(fronts + n if city is None else grounds + 300 + n), Kit(1)
                # What stands on the ground has its roofs at another height in each city.
                h.tents = []
                own(k, h, city, np.random.default_rng(street.dice[4] + 900 + n))
                afar(simple, h, city)
                far.fold(k, ("rope", "iron"))
                made.append((h, city or LEVEL | TERRACES, k, (), (), h.tents, (), STAND, "", simple))
            continue
        h.openings = rooms(h, r)
        k = Kit(fronts + n)
        front(k, h, r)
        by_id[h.id] = h
        h.sails = []
        if h.id not in h.street.high and h.id != (street.bridge or [None])[0]:
            for u, w, kind in h.openings:
                part = next((p for p in h.parts if p.a <= u <= p.b), None)
                if part is None or kind == "work" or kind == "gate" and r.random() < 0.6 or kind == "stall" and h.id not in h.street.shops and r.random() < 0.12:
                    continue
                # From the front of the first storey, or of the loft over a house that has no more.
                near, top = (part.outs[1], part.feet[1] + 0.12) if h.levels > 1 else (part.front, h.eave - 0.08)
                half = min(w + r.uniform(0.2, 0.4), u - part.a, part.b - u)
                bridge = street.bridge and h.id == street.bridge[1] and abs(u - h.along(street.bridge[2])) < half + 1.2
                if top - (h.under["cloth"] + CLEAR + 0.17) > (0.5 if street.lean and h.levels > 1 else 0.28) and half > 0.9 and not bridge and h.free((u - half, u + half), (2.6, top)):
                    h.sails.append((u, half, top, near + 0.1, int(r.integers(9999))))
        if h.id in street.arms and not arm(k, h, *street.arms[h.id], r):
            print("no room for a load at", h.id)
        if h.id in street.trades and not trades.hang(k, h, street.trades[h.id], max(h.under["reach"], street.bank) + CLEAR + 0.03, np.random.default_rng(street.dice[4] + 800 + n)):
            print("no room for a trade at", h.id)
        if h.id in street.glazed:
            portway.burning_glass(k, h, 1)
        if h.id in street.plumbed:
            warden.plumb(k, h, r)
        if h.id in street.corbelled:
            warden.doorway(k, plain_mason(k), h, r)
        for where, over, picture in street.signs.get(h.id, ()):
            sign(k, h, where, over, picture, r)
        for where, dye in street.flags.get(h.id, ()):
            if not chapter.flag(k, h, where, dye, r, CLEAR):
                print("no room for a banner at", h.id)
        if h.id in street.slates:
            chapter.slate(k, h, street.slates[h.id])
        if h.id in street.woven and not chapter.lengths(k, h, street.woven[h.id], r, CLEAR):
            print("no room for the cloth at", h.id)
        if h.id in street.dried and not chapter.dried(k, h, r):
            print("no room for the herbs at", h.id)
        if h.id in street.aired and not chapter.airing(k, h, *street.aired[h.id], r, CLEAR):
            print("no room for a pole at", h.id)
        if h.id in street.poled:
            slip.poles(k, h, r)
        if h.id in street.hanked:
            cartway.hanks(k, h, np.random.default_rng(street.dice[4] + 880 + n))
        if h.id in street.oiled:
            westway.oiled(k, h, np.random.default_rng(street.dice[4] + 870 + n))
        old_plaster(k, h, np.random.default_rng(plasters + n))
        if h.id in street.across and not opposite.hang(k, h, max(h.under["cloth"], h.under["reach"], street.bank) + CLEAR + 0.03, np.random.default_rng(street.dice[4] + 940 + n)):
            print("no room for its own thing at", h.id)
        simple = street.far > 0
        if street.lean:
            far.fold(k, ("rope", "iron", "clay"))
        made.append((h, LEVEL | TERRACES, k, (), h.panes, h.tents, h.storeys, HOUSE, "", far.front(h) if simple else None))
        if h.id in street.beside:
            # They are on other walls than the front, so what holds for that says nothing about them.
            k = Kit(street.dice[4] + 900 + n)
            for edge, *foot in street.beside[h.id]:
                sides.dress(k, h, edge, Framer, city_windows(h.plan, edge), np.random.default_rng(street.dice[4] + 900 + 10 * n + edge), *foot)
            # They are few, and from far away the bare wall would still show without them.
            made.append((h, LEVEL | TERRACES, k, (), (), (), (), STAND, "", k if simple else None))
        for city in (LEVEL, TERRACES):
            k = Kit(grounds + n)
            below(k, h, city, np.random.default_rng(walls + n))
            for u, half, top, near, seed in h.sails:
                sail(k, h, u, half, top, near, city, np.random.default_rng(seed))
            low[h.id, city] = k
            made.append((h, city, k, h.covered, h.holes, (), (), GROUND, "", far.below(h, city, GREAT) if simple else None))
            h.covered, h.holes = [], []
    import lanterns

    hooks = [row[1:] for *_, k, _, _, _, _, _, _, _ in made for row in k.told if row[0] == "hook"]
    for n, (h, at, _, (u, half)) in enumerate(lanterns.lit(street, by_id, hooks)[1]):
        kind = stock.OF.get(street.trades.get(h.id), stock.KINDS[(n + street.dice[4] // 1000) % len(stock.KINDS)])
        for city in (LEVEL, TERRACES):
            restock(low[h.id, city], h, u, half, city, kind, np.random.default_rng(street.dice[4] + 1700 + n), at)
    if street.lean:
        for k in low.values():
            far.fold(k, ("rope", "iron", "clay", "sack"))
    for city in (LEVEL, TERRACES):
        if street.bridge:
            k, (first, second, _, _) = Kit(17), street.bridge
            deck = crossing(k, by_id[first], by_id[second], city, np.random.default_rng(17))
            made.append((by_id[first], city, k, (), (), (deck,), (), CROSSING, second, None))
        for first, second, place, y, dice in street.shores:
            k = Kit(dice)
            shore(k, by_id[first], by_id[second], place, y, city, np.random.default_rng(dice))
            if street.dish and dice == street.shores[0][4]:
                h = by_id[first]
                glaziers.dish(k, h.side.at(h.along(place), y + 0.05, street.width / 2), street.dish)
                far.fold(k, ("iron",))
            simple = None
            if street.far:
                simple = Kit(dice)
                shore(simple, by_id[first], by_id[second], place, y, city, np.random.default_rng(dice))
                far.coarse(simple)
                if street.dish and dice == street.shores[0][4]:
                    glaziers.dish(simple, h.side.at(h.along(place), y + 0.05, street.width / 2), street.dish)
                    far.fold(simple, ("iron",))
            made.append((by_id[first], city, k, (), (), (), (), CROSSING, second, simple))
        for what, first, second, place, dice in street.spanned:
            k, simple = Kit(dice), Kit(dice)
            for one, plain in ((k, False), (simple, True)):
                opposite.SPANS[what](one, by_id[first], by_id[second], place, city, np.random.default_rng(dice), plain)
            far.fold(k, ("rope", "iron"))
            made.append((by_id[first], city, k, (), (), (), (), CROSSING, second, simple if street.far else None))
        for n, (first, second) in enumerate(street.lines):
            k, (one, other) = Kit(street.dice[4] + 850 + n), (by_id[first], by_id[second])
            more = 0.0 if city == LEVEL else other.under["lift"] - one.under["lift"]
            portway.line(k, one, other, more, np.random.default_rng(street.dice[4] + 860 + n))
            far.fold(k, ("rope", "iron", "clay", "sack"))
            made.append((one, city, k, (), (), (), (), CROSSING, second, None))
        for name, where in street.hoists.items() if city == TERRACES else ():
            k, simple = (Kit(street.dice[4] + 900) for _ in range(2))
            roofs = lane.hoist_house(k, by_id[name], where, np.random.default_rng(street.dice[4] + 910))
            lane.hoist_house(simple, by_id[name], where, np.random.default_rng(street.dice[4] + 910), far=True)
            far.fold(k, ("rope", "iron", "clay", "sack"))
            made.append((by_id[name], city, k, (), (), roofs, (), STAND, "", simple))
        for n, h in enumerate(every if street.lane else ()):
            k = Kit(street.dice[4] + 700 + n)
            alley.build(k, h, city, np.random.default_rng(street.dice[4] + 710 + n))
            far.fold(k, ("rope", "iron", "clay", "sack"))
            made.append((h, city, k, [(-h.half, h.half, -9.0, h.low)], (), (), (), STAND, "", None))
        if city == TERRACES and city in street.stands_in and len(street.ground.get("stands", ())) != len(street.stands):
            raise SystemExit(f"{street.name}: ground/{street.name}.json was measured for other stands: run ground.py")
        for name in dict.fromkeys([name for name, *_ in street.stands] + list(street.wash)) if city in street.stands_in else ():
            h, k = by_id[name], Kit(street.dice[4] + 500)
            for n, (owner, u, d, turn, what) in enumerate(street.stands):
                if owner == name:
                    y = street.bank if city == LEVEL else street.ground["stands"][n]
                    f = h.side.frame(u, y, d).on(turn=turn)
                    glaziers.stand(k, f, what, np.random.default_rng(street.dice[4] + 600 + n))
            if name in street.wash:
                start, knee = street.wash[name]
                s, u, y, *_ = h.hooks[knee]
                first, u0 = (yard.on_a_knee(h.hooks[start], 0.55), h.hooks[start][1]) if type(start) is int else (s.at(start, y - 0.12, 0.05), start)
                floor = max(h.foot(e, city) for e in np.linspace(u0, u, 9))
                if yard.wash(k, first, yard.on_a_knee(h.hooks[knee], 0.86), floor + 0.02, CLEAR, np.random.default_rng(street.dice[4] + 650 + int(name[-4:])), name in street.blankets) is None:
                    raise SystemExit(f"{name}: no room for the washing")
            far.fold(k, ("rope", "iron", "clay", "sack"))
            made.append((h, city, k, (), (), (), (), STAND, "", None))
        for found in street.ground.get("ways", ()):
            homes = [by_id[name] for name in found["homes"]]
            lifts = [0.0 if city == LEVEL else h.under["lift"] for h in homes]
            way = ways.Way(found, lifts, lifts[0], np.array(street.middle))
            k, simple = (ways.build(way, street.width / 2, s) for s in (False, True))
            made.append((homes[0], city, k, (), (), (), (), WAY, homes[1].id, simple))
    arrays = lambda k: {name.rstrip("_"): b.arrays() for name, b in k.batches.items() if b.i} if k else {}
    told = lambda k: k.told if k else []
    return [(h, cities, arrays(k), *more, dict(storeys=storeys, kind=kind, other=other, far=arrays(simple), told=told(k))) for h, cities, k, *more, storeys, kind, other, simple in made]


def checks(made):
    """What breaks the rules of the street."""
    wrong = []
    for street in {id(h.street): h.street for h, *_ in made}.values():
        row = list({h.id: h for h, *_ in made}.values())
        for h, last in zip(row[1:], row) if street.lean else ():
            look = looks(h, h.openings)
            if h.side.out @ last.side.out > 0 and any(look) and look == looks(last, last.openings):
                wrong.append((h.id, last.id, "look the same", look))
    for h, cities, meshes, *_, more in made:
        if not meshes or more["kind"] in (WAY, STAND):
            continue
        if cities == LEVEL | TERRACES:
            # No timber before the opening of a gate.
            for u, w, kind in h.openings:
                foot, rise, half = (GREAT[1], GREAT[2], GREAT[0]) if kind == "great" else (1.62, w * 0.92, w)
                if kind == "work":
                    half, foot, rise, _ = h.shape(u)
                for city in (LEVEL, TERRACES) if kind != "stall" else ():
                    ground = h.floor(u, city) if kind == "work" else min(h.foot(u - w, city), h.foot(u + w, city))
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
        # What is farther out than this hangs in a beam.
        arm = h.street.arm - 1.1
        inside = np.abs((p - h.side.o) @ h.side.along) < h.wide / 2 + 0.6
        for near, limit, name in ((FLAT, "reach", "by the wall"), (3.0, "cloth", "by the front")):
            least = CLEAR + (h.street.bank if cities == LEVEL else h.under[limit])
            low = p[(d > near + 0.005) & (d < arm) & inside & (p[:, 1] < least - 0.005)]
            if len(low):
                wrong.append((h.id, cities, name, len(low), round(float((least - low[:, 1]).max()), 2)))
        far = p[(d > arm) & (p[:, 1] < h.eave - 0.6)]
        if cities == LEVEL | TERRACES:
            if len(far) and far[:, 1].min() - h.under["street"] < h.street.load:
                wrong.append((h.id, "a load", round(float(far[:, 1].min() - h.under["street"]), 2)))
        elif len(far) and h.under["over"]:
            # The bridge and the beam, against the ground under each metre of them.
            along = float(np.median((p - h.side.o) @ h.side.along))
            line = min(h.under["over"], key=lambda q: abs(q["along"] - along))
            across = h.street.width / 2
            ground = np.interp(d, line["out"], line["high"]) if cities == TERRACES else np.where(np.abs(d - across) < h.street.carts[0], 0.0, h.street.bank)
            free, away = p[:, 1] - ground, np.abs(d - across)
            for where, least, name in ((away < h.street.carts[0], h.street.over[0], "over the carts"), ((away >= h.street.carts[0]) & (away < h.street.carts[1]), h.street.over[1], "over the banks")):
                if where.any() and free[where].min() < least:
                    wrong.append((h.id, cities, name, round(float(free[where].min()), 2)))
    return wrong


if __name__ == "__main__":
    import streets

    street = streets.STREETS[sys.argv[1]]
    count = {LEVEL: 0, TERRACES: 0}
    kinds, by_house = {}, {}
    made = build(street)
    for h, cities, meshes, *_ in made:
        n = sum(len(a["i"]) for a in meshes.values())
        by_house[h.id] = by_house.get(h.id, 0) + n * (1 if cities == 3 else 0.5)
        for city in count:
            count[city] += n if cities & city else 0
        for name, a in meshes.items():
            kinds[name] = kinds.get(name, 0) + (len(a["i"]) if cities & TERRACES else 0)
    print({name[-4:]: round(n) for name, n in by_house.items()})
    simple = {city: sum(len(a["i"]) for _, cities, *_, more in made if cities & city for a in more["far"].values()) for city in count}
    print("far away", simple, sorted({name for *_, more in made for name in more["far"]}))
    print("level and terraces", count, dict(sorted(kinds.items(), key=lambda e: -e[1])))
    for line in checks(made):
        print("WRONG", *line)
