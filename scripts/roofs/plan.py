# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5"]
# ///
"""Say which roof each house gets, and write it down in assets/places/roofs.tsv.

    uv run --script scripts/roofs/plan.py [--dry]

What the house is for and who lives in it says what stands on its roof, how old it is how much its ridge hangs, and its number
the rest. One house in three has another outline than a plain gable: a great gable across, a wing across the end, a part that is
lower, two roofs side by side, or a hip at both ends. Two of those do not stand together, and neighbours have tiles of different
firings. The walls with a front (`scripts/tally`) keep the roof that they were built for.
"""
import sys
from collections import Counter
from math import hypot
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE), str(HERE.parent / "gator")]
import city  # noqa: E402
import form  # noqa: E402
import gator  # noqa: E402
from form import COPING, EAVES, VERGE, share, stable  # noqa: E402

TABLE = city.TABLE
# So far in from a wall with a front the ridge is straight, and so far nothing stands on the roof.
STRAIGHT, CLEAR = 1.5, 2.0
# On a house of timber no roof falls more steeply from the wall, or its wall plate would come up through the tiles.
PITCH = 0.95

# Who wants light, who has a great fire, who dries things in the draught, who keeps a roof well and who cannot.
LIGHT = {"garment_worker", "cloth_worker", "draper", "glazier", "painter", "scholar", "scribe_and_clerk", "instrument_maker", "fine_metalworker", "shoemaker"}
FIRE = {"baker", "smith", "brewer", "cook", "chandler", "potter", "bellfounder", "butcher", "tavern_worker", "salt_worker", "water_and_bath_worker"}
DRAUGHT = {"leather_worker", "laundress", "fish_trader", "roper", "farmer", "healer"}
KEPT = {"mason", "carpenter_and_builder", "cartwright_and_wheelwright", "cooper", "merchant", "money_dealer", "bailiff_and_gaoler", "court_officer", "candor_cleric", "civic_officer"}
POOR = {"general_labourer", "scavenger", "sanitation_worker", "cargo_worker", "pilgrim", "funerary_worker"}
# A cat sits at the end of the ridge here (src/city/cats/perches.rs).
CATS = {"omb_f0170", "omb_f0436", "omb_f0164", "omb_f0232"}

# On these sides others have built lofts that go into the roof: at the Alder Moorings (src/city/alder/walls.rs) and over the gate of
# Maren's Green (scripts/green/houses.py). There it stays as it was, as behind a front.
LOFTS = {"named_moorings_1": 1, "named_moorings_3": 1, "named_moorings_4": 0}
# These have rows of their own below.
GREAT = ("named_bonded_warehouse", "named_toll_house", "named_gaunt_house")

# The tiles that the city has (`ROOFS` in src/city/gator.rs): red, brown, faded, grey green, black with smoke, and new.
TILES = ((1.00, 1.02, 1.02), (0.90, 1.25, 1.50), (1.45, 2.00, 2.40), (0.78, 1.40, 1.50), (0.52, 0.70, 0.88), (1.40, 1.35, 1.25))
LEVELS = (0.85, 1.0, 1.2)


def say(*words):
    return [f"{w:.3f}".rstrip("0").rstrip(".").replace("-0", "0") if isinstance(w, float) and abs(w) < 0.0005 else f"{w:.3f}".rstrip("0").rstrip(".") if isinstance(w, float) else str(w) for w in words]


class House:
    """What there is to know of a house before it gets its roof."""

    def __init__(self, house):
        self.plan, self.id, self.use, self.floors = house, house["id"], house["use"], house["levels"]
        self.hash = stable(self.id)
        self.ring, self.eave = city.outline(house)
        self.rise = form.rise_of(self.ring)
        self.k = form.Roof(form.part(self.ring, 0, 1, 0, 1, False), self.eave, self.rise, ((VERGE, 0.0, 1.0),) * 2)
        self.long, self.half = self.k.long, min(self.k.half)
        sides, ends = city.turns(self.ring)
        walls = city.FRONTS.get(self.id, ())
        self.walls = sorted(walls)
        self.ends, self.sides = {ends[e] for e in walls if e in ends}, {sides[e] for e in walls if e in sides}
        trades = set(city.LIVE.get(self.id, ()))
        self.trades = trades
        look = gator.look(house)
        self.kept = bool(trades & KEPT) or not trades & POOR and look["age"] < 0.17
        self.poor = bool(trades & POOR) or self.floors == 1 and self.of(1) > 0.6
        self.age = 0.1 if self.kept else max(look["age"], 0.62 if self.poor else 0.0)
        self.timber = house["material"] in ("half_timber", "stone_timber")
        self.slate = city.slate(house)
        self.own = tuple(look["roof"])
        door = city.town.DOORS.get(self.id)
        self.door_end = ends.get(door)
        # The side to the street: that of the door, or the one with more room before it.
        self.street = sides[door] if door in sides else city.open_side(self.plan, self.k)
        # A beam of the hoists of the city stands out of this end, a little over the eaves (src/city/spans/hoists.rs).
        self.beam = self.door_end if self.use in ("trade", "storage") and self.floors > 1 and stable("gantry-" + self.id) % 8 == 0 else None
        if self.id == "named_malt_house":
            self.beam = 0
        if self.id in LOFTS:
            self.sides.add(LOFTS[self.id])

    def of(self, n):
        return share(self.hash, 100 + n)

    def shapes(self):
        """The outlines that it has room for, and how well each goes with what the house is for."""
        long, half, rise = self.long, self.half, self.rise
        out = {}
        if self.id in CATS or long < 6.5:
            return out
        trade, store = self.use in ("trade", "tavern", "lodging"), self.use in ("storage", "industrial")
        free = [w for w in (0, 1) if w not in self.sides]
        if free and long > 7.2 and rise > 1.7:
            out["great"] = 3.4 if trade else 2.8 if self.use == "residential" else 1.8
        if self.sides:
            return out
        if not self.ends and self.beam is None and half * 2 > 10.6 and long > 8:
            out["double"] = 5.0 if store else 3.5
        if len(self.ends) < 2 and self.wing() + 4.2 < long and self.wing_end() is not None:
            out["wing"] = 3.4 if trade else 2.8
        if len(self.ends) < 2 and long > 10.2 and rise > 2.0:
            out["step"] = 2.6 if store else 1.8
        if not self.ends and self.beam is None and long > 2 * rise / PITCH + 1.6:
            out["hipped"] = 1.8 if self.use in ("residential", "workshop") else 1.0
        return out

    def wing(self):
        return max(2 * (self.rise - 0.03) / PITCH, min(0.42 * self.long, 7.5))

    def wing_end(self):
        """The end for a wing: not that of a front, and rather that of the door."""
        ends = [e for e in (0, 1) if e not in self.ends and e != self.beam]
        if not ends:
            return None
        return self.door_end if self.door_end in ends else ends[int(self.of(50) * len(ends))]


def special(houses):
    """Which of them get another outline: one in three, no two of them next to each other, and never the same one twice in a row."""
    chosen = {}
    order = sorted((h for h in houses.values() if h.id not in GREAT), key=lambda h: share(h.hash, 7))
    middle = {i: city.MIDDLE[i] for i in houses}
    names = list(houses)
    at = np.array([middle[i] for i in names])
    for h in order:
        shapes = h.shapes()
        if not shapes:
            continue
        far = np.hypot(*(at - middle[h.id]).T)
        near = [names[k] for k in np.argsort(far)[1:9]]
        if near[0] in chosen or sum(i in chosen for i in near[:5]) > 1:
            continue
        # From the pool of its neighbours it takes what they do not have.
        weights = {name: weight * (0.15 if any(chosen.get(i) == name for i in near) else 1.0) for name, weight in shapes.items()}
        left = h.of(51) * sum(weights.values())
        for name, weight in weights.items():
            left -= weight
            if left <= 0:
                break
        chosen[h.id] = name
    return chosen


class Lines:
    """The lines of one roof, and what is on it already."""

    def __init__(self, house, eaves, rise, tiles):
        self.h, self.tiles, self.things, self.busy = house, tiles, [], ([], [])
        self.k = form.Roof(eaves, house.eave, rise, ((VERGE, 0.0, 1.0),) * 2)

    def head(self, u0, u1, v0, v1, turn, low, ends, reach, sag=0.0, lean=0.0, straight=(0.0, 0.0), notches=()):
        k = self.k
        # One that is kept is as straight as when it was new.
        if sag < 0.10 or k.long < 5:
            sag = lean = 0.0
        k.ends, k.reach, k.sag, k.lean, k.straight = ends, reach, sag, lean, straight
        parts = 1 if sag == 0 else 3 if sag < 0.16 else 4 if sag < 0.27 else 6
        tiles = [c or (0.0, 0.0, 0.0) for c in self.tiles]
        # A hip has to meet the head of the wall to a hair.
        fine = [f"{v:.6f}".rstrip("0").rstrip(".") for v in (*ends[0], *ends[1])]
        self.first = [say("roof", float(u0), float(u1), float(v0), float(v1), int(turn), float(low), float(k.rise), *fine, *map(float, (*reach, sag, lean, *straight)), parts, *map(float, (*tiles[0], *tiles[1])))]
        self.first += [say("notch", w, float(a), float(b)) for w, a, b in notches]
        for w, a, b in notches:
            self.busy[w].append((a, b))
        (sa, _), (sb, _) = k.tips()
        self.span = [max(sa, 0) + 0.25, min(sb, k.long) - 0.25]

    def put(self, *words):
        self.things.append(say(*words))

    def lines(self):
        return self.first + self.things

    def room(self, w, s, wide, t0, t1, reach=0.0):
        k = self.k
        a, b = s - wide / 2, s + wide / 2
        if a < self.span[0] or b > self.span[1] or w in self.h.sides or any(a < y + 0.45 and b > x - 0.45 for x, y in self.busy[w]):
            return False
        ring = [k.at(x, w, t)[[0, 2]] for x, t in ((a, t1), (b, t1), (b, t1 + (0.3 + reach) / k.half[w]), (a, t1 + (0.3 + reach) / k.half[w]))]
        return self.h.free(ring)

    def take(self, w, s, wide):
        self.busy[w].append((s - wide / 2, s + wide / 2))

    def high(self):
        return 0.90 * self.k.rise - self.k.sag

    def across(self, w, s, wide, walls, face):
        """A gable on the wall itself, no higher than nine tenths of the roof."""
        steep = min(1.15, (self.high() - walls) / (wide / 2))
        if steep < 0.7 or not self.room(w, s, wide + 0.4, 0, 1, 0.75 if face == "hatch" else 0):
            return False
        self.first.append(say("notch", w, s - wide / 2, s + wide / 2))
        self.put("gabled", w, s, wide, 1.0, walls, steep, 0.24, face)
        self.take(w, s, wide + 0.4)
        return True

    def dormer(self, w, s, wide, t, walls, face="panes"):
        base = self.k.height(s, t)
        steep = min(1.05, (self.high() - base - walls) / (wide / 2))
        if steep < 0.6 or not self.room(w, s, wide + 0.4, 0, t):
            return False
        self.put("gabled", w, s, wide, t, walls, steep, 0.24, face)
        self.take(w, s, wide + 0.4)
        return True

    def light(self, w, s, wide, t, walls, face="panes"):
        k = self.k
        wide = min(wide, self.span[1] - self.span[0] - 0.6)
        end = max(0.10, 1 - self.high() / k.ridge(s))
        if wide < 1.3 or k.height(s, t) + walls >= k.height(s, end) - 0.35 or not self.room(w, s, wide + 0.3, 0, t):
            return False
        self.put("shed", w, s, wide, t, walls, end, face)
        self.take(w, s, wide + 0.3)
        return True

    def stack(self, s, flues):
        s = min(max(s, self.span[0] + 0.35), self.span[1] - 0.35)
        self.put("stack", s, flues, 0.36)

    def patches(self, count, salt):
        h, of = self.h, self.h.of
        for i in range(count):
            i += salt
            w = int(of(20 + i) < 0.5)
            wide, tall = 1.3 + 1.7 * of(24 + i), 0.8 + 1.0 * of(28 + i)
            s = self.span[0] + wide / 2 + (self.span[1] - self.span[0] - wide) * of(32 + i)
            if all(s + wide / 2 < x or s - wide / 2 > y for x, y in self.busy[w]) and w not in h.sides:
                self.put("patch", w, s, 0.16 + 0.45 * of(36 + i), wide, tall, (1.35, 0.68, 1.5)[int(3 * of(40 + i))], int(of(44 + i) < 0.7))
                self.take(w, s, wide)

    def small(self, few=False):
        """What stands on a roof with a plain ridge."""
        h, k, of = self.h, self.k, self.h.of
        long, use, floors, trades = k.long, h.use, h.floors, h.trades
        middle = (self.span[0] + self.span[1]) / 2
        a, b = h.street, 1 - h.street
        # A window that somebody stands at is as large as one of the storeys below, and a long roof has more of them.
        window = lambda n: 1.75 + 0.40 * of(n)
        many = lambda every: max(1, int((self.span[1] - self.span[0]) / every))
        row = lambda n: [self.span[0] + (self.span[1] - self.span[0]) * (i + 0.5) / n for i in range(n)]
        if use in ("storage", "industrial") and k.rise > 1.8:
            walls = 1.55 if k.rise > 2.9 else 1.25 if k.rise > 2.3 else 0.9
            for s in row(many(10)) if long > 15 else [middle + (of(9) - 0.5) * 0.25 * long]:
                self.across(a, s, 2.5, walls, "hatch") or self.across(b, s, 2.5, walls, "hatch") or self.dormer(a, s, 2.0, 0.80, 1.1, "hatch")
            for s in row(many(11)) if long > 9 and of(10) < 0.8 and not few else ():
                self.light(b, s + (of(11) - 0.5) * 1.6, 2.4 + 1.6 * of(12), 0.62, 0.55, "slats")
        elif trades & DRAUGHT:
            self.light(b, middle, 0.45 * long, 0.66, 0.60, "slats")
            if not few:
                self.dormer(a, middle + (of(9) - 0.5) * 0.3 * long, window(13), 0.76, 1.12)
        elif trades & LIGHT:
            self.light(a, middle, min(5.4, 0.55 * long), 0.78, 1.05)
            if not few:
                self.dormer(b, middle + (of(9) - 0.5) * 0.4 * long, window(13), 0.76, 1.12)
        elif few:
            self.dormer(a, middle, window(13), 0.76, 1.12)
        elif use in ("trade", "tavern", "lodging"):
            for s in row(max(2, many(5.5))):
                self.dormer(a, s, window(13), 0.76, 1.12)
            if of(11) < 0.55:
                for s in row(many(6.5)):
                    self.dormer(b, s, window(14), 0.76, 1.12)
        elif use == "workshop":
            self.light(a, middle, min(4.8, 0.5 * long), 0.78, 1.0) if of(9) < 0.6 else self.across(a, middle, 2.4, 1.3 if k.rise > 2.7 else 0.9, "hatch")
            if of(10) < 0.4:
                self.dormer(b, middle + (of(11) - 0.5) * 0.4 * long, window(13), 0.76, 1.12)
        elif floors >= 2 and not h.poor:
            for s in row(0 if of(9) < 0.18 else 1 if of(9) < 0.60 or long < 10 else 2):
                self.dormer(a, s + (of(12) - 0.5) * 0.8, window(13), 0.76, 1.12)
            if of(10) < 0.5:
                self.dormer(b, middle + (of(11) - 0.5) * 0.4 * long, window(14), 0.76, 1.12)


def sag(h, long, n=2):
    """How much the ridge hangs. A roof that is kept hangs least, an old one so much that one sees it from the street, and a long
    one more than a short one. The lean-to of a front lies on the foot of the roof, which has to keep its slope there."""
    if h.sides:
        return 0.0, 0.0
    bend = 0.004 if h.kept else 0.010 + 0.006 * h.of(n) if h.age < 0.52 else 0.024 + 0.014 * h.of(n)
    return min(0.62, 0.16 * h.rise, long * bend), 0.7 * (h.of(n + 1) - 0.5)


def hips(h, rise, chance, fixed=()):
    """Half hips, which take half of the gable away: at both ends, or at one."""
    ends = [(VERGE, 0.0, 1.0)] * 2
    if rise > 1.9 and h.of(4) < chance:
        cut = 0.46 + 0.16 * h.of(5)
        both = h.of(6) < 0.65 and h.long > 8
        for e in (0, 1):
            if (both or e == int(h.of(7) < 0.5)) and e not in h.ends and e not in fixed:
                ends[e] = (VERGE, cut, 1.48)
    return ends


def fires(h):
    """Where the chimneys of the house have been, for the smoke comes from there."""
    if h.long < 2.5:
        return []
    two = h.long > 15.0 and h.hash % 3 == 0
    return [h.long * (0.26 + 0.48 * i if two else 0.28 + (h.hash % 45) / 100) for i in range(2 if two else 1)]


def flues(h, i=0):
    if h.use == "storage":
        return 1
    return 3 if h.trades & FIRE or h.use == "tavern" else 2 if h.floors >= 3 or h.use in ("trade", "lodging") or h.of(14 + i) < 0.3 else 1


def hoist(k, h, side, s, t):
    """The front of the gable of a warehouse: a hatch, if there is room for its beam before the wall, and else panes. The gable stands
    on a side of the roof, or it is the end of a wing."""
    if side is None:
        way = k.along * (-1 if s == 0 else 1)
        middle, across = k.at(s, 0, t)[[0, 2]], np.array((-way[1], way[0]))
    else:
        way, across = k.out[side], k.along
        middle = k.at(s, side, t)[[0, 2]]
    ring = [middle + across * a + way * b for a, b in ((-0.3, 0.1), (0.3, 0.1), (0.3, 1.3), (-0.3, 1.3))]
    return "great" + ("-hatch" if h.free(ring) else "") + ("-oak" if h.timber else "")


def roofs(h, shape, tiles):
    """The lines of a house."""
    long, half, rise, of = h.long, h.half, h.rise, h.of
    ring = lambda *part: form.part(h.ring, *part)
    whole = (0, 1, 0, 1, False)
    chance = {"residential": 0.44, "workshop": 0.44, "tavern": 0.55, "lodging": 0.55, "trade": 0.30, "storage": 0.18, "industrial": 0.30}.get(h.use, 0.3)
    chance = 0.0 if h.id in CATS else chance * (0.7 if h.plan["material"] in ("fieldstone", "limestone") else 1.0)
    straight = tuple(STRAIGHT if e in h.ends else 0.0 for e in (0, 1))
    panes = "great-oak" if h.timber else "great"
    patches = 0 if h.kept else 1 + (of(16) < 0.45) + h.poor + (h.age > 0.7)
    other = tiles[2] if len(tiles) > 2 else None
    main = Lines(h, ring(*whole), rise, tiles[:2])
    bend, lean = sag(h, long)

    def keep_clear(k):
        for e in h.ends:
            k.span[e] = CLEAR if e == 0 else k.k.long - CLEAR

    if shape == "great":
        w = h.street if h.street not in h.sides else 1 - h.street
        ends = hips(h, rise, chance * 0.6)
        main.head(*whole, 0.0, ends, (EAVES, EAVES), bend, lean, straight)
        keep_clear(main)
        (sa, _), (sb, _) = main.k.tips()
        lo, hi = max(main.span[0], sa + 0.3), min(main.span[1], sb - 0.3)
        two = hi - lo > 15
        wide = min(max(0.44 * long, 2 * rise / 1.05), 2 * rise / 0.72, (hi - lo - 1.0) / (2 if two else 1))
        store = h.use in ("storage", "industrial")
        through = not h.sides and h.of(62) < 0.55
        for i in range(2 if two else 1):
            s = lo + (hi - lo) * ((0.25, 0.75)[i] if two else 0.5)
            slack = (hi - lo - wide) / 2
            if not two:
                s += (of(52) - 0.5) * 1.6 * max(slack, 0)
            high = main.k.ridge(s) - 0.05
            steep = min(1.08, high / (wide / 2))
            walls = high - steep * wide / 2
            if wide > 2.6 and walls < 1.4:
                # In half of them it goes on through the house, so that one sees it from both sides.
                for side in (0, 1) if through else (w,):
                    main.first.append(say("notch", side, s - wide / 2, s + wide / 2))
                    main.put("gabled", side, s, wide, 1.0, max(walls, 0.0), steep, 0.30, hoist(main.k, h, side, s, 1.0) if store else panes)
                    main.take(side, s, wide + 0.5)
        if of(53) < 0.4 and not store and not through:
            main.dormer(1 - w, (lo + hi) / 2 + (of(11) - 0.5) * 0.3 * long, 1.9, 0.76, 1.12)
        for i, s in enumerate(fires(h)):
            main.stack(s, flues(h, i))
        main.patches(patches, 0)
        return main.lines()

    if shape == "double":
        out = []
        each = min(rise - 0.03, PITCH * half / 2)
        ends = hips(h, each, chance)
        for i in (0, 1):
            k = Lines(h, ring(0, 1, i / 2, (i + 1) / 2, False), each, tiles[:2] if i == 0 or other is None else (other, other))
            bend, lean = sag(h, long, 2 + 58 * i)
            k.head(0, 1, i / 2, (i + 1) / 2, False, 0.0, ends, (EAVES, 0.0) if i == 0 else (0.0, EAVES), bend, lean)
            # The gutter between them stays free.
            k.take(1 - i, long / 2, long)
            if h.use in ("storage", "industrial") and i == h.street:
                for s in (0.28, 0.72) if long > 14 else (0.5,):
                    k.across(i, long * s, 2.4, 0.9, "hatch")
            elif i == h.street and of(53) < 0.6:
                k.dormer(i, long * (0.35 + 0.3 * of(12)), 1.8, 0.74, 0.95)
            if h.door_end is not None and not ends[h.door_end][1]:
                k.put("gable", h.door_end, 0.0, panes)
            if i == (of(54) < 0.5):
                for j, s in enumerate(fires(h)):
                    k.stack(s, flues(h, j))
            k.patches(min(patches, 2), 2 * i)
            out += k.lines()
        return out

    if shape == "step":
        # The part with the front stays as high as it was. Else that is the one with the first fire.
        first = 0 if 0 in h.ends else 1 if 1 in h.ends else int(fires(h)[0] > long / 2)
        at = 0.46 + 0.16 * of(55) if first == 0 else 1 - (0.46 + 0.16 * of(55))
        ends = hips(h, rise, chance)
        low = max(1.25, rise * (0.60 + 0.10 * of(56)))
        out = []
        for e, (u0, u1) in enumerate(((0, at), (at, 1))):
            tall = e == first
            k = Lines(h, ring(u0, u1, 0, 1, False), rise if tall else low, tiles[:2] if tall or other is None else (other, other))
            inner = (0.22, 0.0, 1.0) if tall else (-1.0, 0.0, 1.0)
            mine = ends[e] if tall else (VERGE, 0.0, 1.0)
            part = k.k.long
            bend, lean = sag(h, part, 2 if tall else 60)
            k.head(u0, u1, 0, 1, False, 0.0, (mine, inner) if e == 0 else (inner, mine), (EAVES, EAVES), bend, lean, (straight[0], 0.0) if e == 0 else (0.0, straight[1]))
            for end in h.ends & {e}:
                k.span[end] = CLEAR if end == 0 else part - CLEAR
            if tall:
                k.small(few=part < 9)
            mine = [s for s in fires(h) if (s < at * long) == (e == 0)]
            for j, s in enumerate(mine):
                k.stack(s - u0 * long, flues(h, j + e))
            k.patches(1 if patches else 0, e)
            out += k.lines()
        return out

    if shape == "wing":
        e, wide = h.wing_end(), h.wing()
        share_ = wide / long
        out = []
        # The wing itself, with its ridge across the house and a gable to either side.
        u = (0, share_) if e == 0 else (1 - share_, 1)
        k = Lines(h, ring(*u, 0, 1, True), rise - 0.03, (other, other) if other else tiles[:2])
        side = [VERGE, 0.25] if e == 0 else [0.25, VERGE]
        k.head(*u, 0, 1, True, 0.0, ((VERGE, 0.0, 1.0),) * 2, tuple(side))
        store = h.use in ("storage", "industrial")
        for w in (0, 1):
            if w == h.street:
                k.put("gable", w, 0.0, hoist(k.k, h, None, 0.0 if w == 0 else k.k.long, 0.0) if store else panes)
            elif h.timber:
                k.put("gable", w, 0.0, "great-oak")
        out += k.lines()
        # The rest of the house, which goes in under its ridge.
        u = (share_ / 2, 1) if e == 0 else (0, 1 - share_ / 2)
        k = Lines(h, ring(*u, 0, 1, False), rise, tiles[:2])
        part = k.k.long
        gone = (0.0, wide / 2) if e == 0 else (part - wide / 2, part)
        ends = hips(h, rise, chance, (e,))
        ends[e] = (-1.0, 0.0, 1.0)
        bend, lean = sag(h, part)
        k.head(*u, 0, 1, False, 0.0, tuple(ends), (EAVES, EAVES), bend, lean, straight, [(w, *gone) for w in (0, 1)])
        keep_clear(k)
        if e == 0:
            k.span[0] = max(k.span[0], wide / 2 + 0.4)
        else:
            k.span[1] = min(k.span[1], part - wide / 2 - 0.4)
        if k.span[1] - k.span[0] > 2.6:
            k.small(few=True)
        for j, s in enumerate(fires(h)):
            k.stack(s - u[0] * long, flues(h, j))
        k.patches(min(patches, 2), 0)
        return out + k.lines()

    if shape == "hipped":
        main.k.rise = rise = round(rise, 3)
        deep = rise / PITCH
        verge = round(min(VERGE, deep * EAVES / half), 6)
        ends = ((verge, 1 + verge / deep, PITCH),) * 2
        # The ridge hangs between the hips, which are straight.
        main.head(*whole, 0.0, ends, (EAVES, EAVES), min(bend, 0.25), lean, (deep, deep))
        if main.span[1] - main.span[0] < 1.2:
            middle = long / 2
            main.span = [middle - 0.6, middle + 0.6]
        main.small(few=True)
        for i, s in enumerate(fires(h)):
            main.stack(s, flues(h, i))
        main.patches(patches, 0)
        return main.lines()

    ends = hips(h, rise, chance)
    main.head(*whole, 0.0, ends, (EAVES, EAVES), bend, lean, straight)
    keep_clear(main)
    if main.span[1] - main.span[0] < 1.0:
        middle = long / 2
        main.span = [middle - 0.5, middle + 0.5]
    main.small()
    for i, s in enumerate(fires(h)):
        main.stack(s, flues(h, i))
    main.patches(patches, 0)
    return main.lines()


# ------------------------------------------------------------ the tiles

def tone(colour):
    """How a colour strikes the eye: how light it is, and how red and how blue."""
    r, g, b = colour
    return np.array((np.log(0.2126 * r + 0.7152 * g + 0.0722 * b), 1.5 * np.log(r / g), 0.8 * np.log(b / g)))


def tiles(houses):
    """The tiles of every house, so that neighbours differ. Those with a front keep theirs, for the front has them too."""
    near = city.neighbours(houses)
    choices = [(i, tuple(round(c * level, 3) for c in kind)) for i, kind in enumerate(TILES) for level in LEVELS]
    has = {}
    for i in city.HOUSES:
        if not city.slate(city.HOUSES[i]):
            has[i] = tone(gator.look(city.HOUSES[i])["roof"])
    free = [h for h in houses.values() if not h.walls and not h.slate and not city.thatch(h.plan)]
    # Brown is what most of them had, so it comes last.
    liking = (0.10, -0.10, 0.02, 0.02, 0.04, 0.08)
    took, set_ = {}, {h.id for h in free}
    for turn in range(4):
        for h in free:
            others = [(has[i], gap) for i, gap in near[h.id] if i in has and (turn or i not in set_ or i in took)]
            def worth(choice):
                kind, colour = choice
                mine = tone(colour)
                apart = min((np.linalg.norm(mine - other) * (1 + gap / 6) for other, gap in others), default=1.0)
                fits = 0.12 * (kind == 5) - 0.1 * (kind == 4) if h.kept else 0.10 * (kind in (2, 3, 4)) - 0.15 * (kind == 5) if h.age > 0.6 else 0.0
                return min(apart, 1.15) + liking[kind] + fits + 0.30 * share(h.hash, 200 + choices.index(choice))
            took[h.id] = max(choices, key=worth)
            has[h.id] = tone(took[h.id][1])
    out = {}
    for h in houses.values():
        if h.id not in took:
            out[h.id] = (None, None)
            continue
        kind, colour = took[h.id]
        far = sorted((c for k, c in choices if k != kind), key=lambda c: abs(np.linalg.norm(tone(c) - tone(colour)) - 0.55))
        other = far[int(h.of(57) * 4)] if h.of(58) < 0.6 else None
        # Now and then one side of an old roof was laid anew.
        relaid = far[int(h.of(59) * 5)] if h.of(60) < (0.22 if h.age > 0.6 else 0.08) else colour
        out[h.id] = (colour, relaid, other) if h.of(61) < 0.5 else (relaid, colour, other)
    return out


# ------------------------------------------------------------ the great ones

def rows(house, count, slats, hatches):
    """The warehouse at the Tallage and the toll-house: roofs side by side, with gutters between them."""
    h = House(house)
    ring, long, of = h.ring, h.long, lambda n: share(h.hash, n)
    wide = 2 * h.half / count
    out = []
    for i in range(count):
        a, b = i / count, (i + 1) / count
        k = Lines(h, form.part(ring, 0, 1, a, b, False), min(4.2, h.rise), (None, None))
        k.head(0, 1, a, b, False, 0.0, ((VERGE, 0.0, 1.0),) * 2, (EAVES if i == 0 else 0.0, EAVES if i == count - 1 else 0.0), 0.16 + 0.2 * of(60 + i), 0.7 * (of(63 + i) - 0.5))
        for w in (0, 1):
            outer = (w == 0 and i == 0) or (w == 1 and i == count - 1)
            for j in range(3):
                s = long * (j + 0.5 + 0.24 * (of(66 + 8 * i + 3 * (2 * w - 1) + j) - 0.5)) / 3
                if outer and hatches:
                    # The house of the hoist and the Tally Bridge go into this side (scripts/tally/bridge.py).
                    s = (5.5, s, 30.5)[j] if w == 1 else s
                    k.put("gabled", w, s, 2.3, 0.82, 1.35, 0.9, 0.24, "hatch")
                    k.take(w, s, 2.8)
                elif not outer and slats and (i + j + w) % 2 == 0:
                    k.put("shed", w, s, 2.6, 0.62, 0.55, 0.16, "slats")
                    k.take(w, s, 3.0)
        k.patches(2, 2 * i)
        if i == 0:
            k.put("stack", long * 0.34, 2, 0.36)
        elif i == count - 1:
            k.put("stack", long * 0.70, 1, 0.36)
        out += k.lines()
    return out


def sunk(house):
    """The old Gaunt house had a lid. Its walls stay as high as they are, and five roofs lie side by side behind the head of them, with
    their ridges no higher than the lid was. No chimney stands higher than those of the city do over their ridges."""
    h = stable(house["id"])
    of = lambda n: share(h, n)
    out, last = [], len(form.GAUNT) - 1
    across = [(z0 + (COPING if i == 0 else 0), z1 - (COPING if i == last else 0)) for i, (_, (z0, z1)) in enumerate(form.GAUNT)]
    rises = [min(4.2, max(1.25, (d - c) * 0.32 + 0.65)) for c, d in across]
    # All end at one height: between two that did not, one saw in under the higher.
    foot = 0.08 - 0.09 - max(rises)
    for i, (((x0, x1), _), (c, d), rise) in enumerate(zip(form.GAUNT, across, rises)):
        a, b = x0 + COPING, x1 - COPING
        out.append(say("sunk", a, c, b, d, foot, rise, 0.10 + 0.16 * of(60 + i), 0.7 * (of(66 + i) - 0.5), 6))
        long = b - a
        for w in (0, 1):
            for j in range(3):
                s = long * (j + 0.5 + 0.3 * (of(72 + 8 * i + 3 * (2 * w - 1) + j) - 0.5)) / 3
                if rise > 3 and (i + 2 * j + w) % 3 == 0:
                    out.append(say("shed", w, s, 2.4 + 1.2 * of(120 + i + j), 0.60, 0.55, 0.16, "slats" if (i + j) % 2 else "panes"))
        for j in range(2):
            w = int(of(90 + 2 * i + j) < 0.5)
            out.append(say("patch", w, long * (0.12 + 0.76 * of(100 + 2 * i + j)), 0.14 + 0.2 * of(110 + 2 * i + j), 1.6 + 2.0 * of(130 + 2 * i + j), 0.9 + of(140 + 2 * i + j), (1.35, 0.68)[j], 1))
        if i in (1, 3):
            out.append(say("stack", long * (0.30 if i == 1 else 0.72), 3 if i == 1 else 2, 0.36))
    return out


HEAD = """# The roofs of the houses: a line for each house with the walls that carry a front, one for each roof of it, and then one for
# each thing on that roof. scripts/roofs/plan.py writes it, scripts/roofs/form.py draws it and src/city/roofs.rs builds it.
"""


def main():
    houses = {b["id"]: House(b) for b in city.HOUSES.values() if city.ordinary(b)}
    for h in houses.values():
        h.free = city.free(h.plan)
    shapes, colours = special(houses), tiles(houses)
    text, count = [HEAD], Counter()
    for h in houses.values():
        if h.id in GREAT:
            continue
        shape = shapes.get(h.id, "plain")
        lines = roofs(h, shape, colours[h.id])
        count[shape] += 1
        text.append(" ".join(("house", h.id, ",".join(map(str, h.walls)) or "-")) + "\n")
        text += [" ".join(line) + "\n" for line in lines]
        for line in lines:
            if line[0] in ("gabled", "shed", "gable"):
                count[line[0], line[-1]] += 1
            elif line[0] == "roof" and any(0 < float(line[8 + 3 * e + 1]) < 1 for e in (0, 1)):
                count["half hips"] += 1
    for name, lines in (("named_bonded_warehouse", rows(city.HOUSES["named_bonded_warehouse"], 3, True, True)), ("named_toll_house", rows(city.HOUSES["named_toll_house"], 2, False, False)), ("named_gaunt_house", sunk(city.HOUSES["named_gaunt_house"]))):
        text.append(f"house {name} -\n")
        text += [" ".join(line) + "\n" for line in lines]
    text = "".join(text)
    if "--dry" not in sys.argv:
        TABLE.write_text(text)
    for name, n in sorted(count.items(), key=str):
        print(name, n)
    print(len(houses), "houses,", text.count("\n"), "lines,", len(text), "bytes")


if __name__ == "__main__":
    main()
