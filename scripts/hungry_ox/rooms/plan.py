"""Where the new rooms of the Hungry Ox are, with their doors and windows (`features/vardshuskvallen.md`, part 9).

    uv run --no-project --with numpy python scripts/hungry_ox/rooms/plan.py

writes `assets/places/ox_rooms.tsv` for the game, which has the same numbers from there. Nothing else says where a
wall, a door or a window is: a room asks here, and so does the game. Whoever makes a room changes nothing in this file.

Metres, as in the rest of the house: U along the front with the painted ox, 0 to 20, which is east, and V into the
house, 0 to 28, which is south. Heights in this file count from the floor of the room, unless they say otherwise.
"""
import sys
from dataclasses import dataclass
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
PLACES = HERE.parents[2] / "assets/places"

# How high the floors lie over that of the house. The public room, the kitchen and the dancing floor lie with the lane
# behind the house, which is higher in the city that climbs.
LOFT = 3.90
RISE = dict(level=0.0, terraces=0.60)
# The floors of the new rooms downstairs lie a step over that. Whoever walks there is off the plane of the street, and no
# way of the street goes through them (`off_plane` in crates/cathedral-sim/src/nav).
STEP = 0.12
WIDE, DEEP = 20.0, 28.0


@dataclass(frozen=True)
class Spec:
    """A room: what it is called, from where to where it goes, on which floor it lies and how high it is."""

    title: str
    u: tuple
    v: tuple
    floor: str  # "house", "lane" or "loft"
    high: float
    triangles: int  # So many at most, with what is drawn again for the day and the evening.
    meshes: int
    more: tuple = ()  # Another piece of its floor, as (u0, u1, v0, v1).

    @property
    def box(self):
        return (*self.u, *self.v)

    def lift(self, city):
        return dict(house=STEP, lane=RISE[city] + STEP, loft=LOFT)[self.floor]


ROOMS = dict(
    kitchen=Spec("the kitchen", (11.12, 19.55), (11.10, 17.80), "lane", 3.08, 320_000, 20),
    store=Spec("the store", (12.65, 19.55), (0.45, 10.90), "house", 3.05, 300_000, 18, more=(11.12, 12.65, 0.45, 3.10)),
    dance=Spec("the dancing floor", (0.45, 8.45), (17.00, 27.55), "lane", 3.08, 260_000, 18),
    games=Spec("Ede Rook's room", (0.45, 8.86), (10.00, 16.80), "house", 2.80, 280_000, 18),
    brewhouse=Spec("the brewhouse", (0.45, 8.86), (0.45, 9.80), "house", 3.40, 320_000, 20),
    landing=Spec("the west corridor", (0.45, 11.05), (16.00, 17.20), "loft", 2.40, 360_000, 26),
    orange=Spec("the orange room", (0.45, 4.80), (10.50, 15.80), "loft", 2.40, 160_000, 14),
    lilac=Spec("the lilac room", (5.00, 8.90), (10.50, 15.80), "loft", 2.40, 160_000, 14),
    dormitory=Spec("the long white room", (0.45, 8.90), (17.40, 27.55), "loft", 2.40, 240_000, 16),
    brown=Spec("the brown room", (9.10, 14.80), (21.20, 27.55), "loft", 2.40, 170_000, 14),
    closet=Spec("the cupboard", (9.10, 11.05), (17.40, 21.00), "loft", 2.40, 100_000, 10),
)
# What is there already. The heights of their floors are those of `Spec.floor`.
OLD = dict(passage="house", taproom="lane", hall="loft")


@dataclass(frozen=True)
class Door:
    """A way from one room to another, in the wall between them. `line` is the axis that it stands still on, from where to
    where the wall goes across it, and `along` from where to where the hole goes the other way. It is `high` over the
    higher of the two floors. `leaf` is a door that the game hangs in the middle of the wall: what people
    call it, and how it stands when one comes. A hole without a leaf is open for good."""

    rooms: tuple
    line: tuple  # ("u" or "v", from, to)
    along: tuple
    high: float
    leaf: tuple = ()  # (name, "open" or "closed")
    paint: tuple = ()  # Its colour, as a share of the light that it gives back.
    # Where it hangs: at the "low" or the "high" end of `along`, and how far it swings, into the new room (of two, the
    # kitchen), in degrees from shut.
    hinge: tuple = ()
    # What comes in from the other side for as long as it stands open, in lumens, for each of `rooms`.
    spill: tuple = (0, 0)


DOORS = dict(
    store=Door(("passage", "store"), ("u", 10.92, 11.12), (1.30, 2.35), 2.10, ("the store door", "closed"), (0.16, 0.10, 0.055), ("low", 95), (0, 60_000)),
    larder=Door(("store", "kitchen"), ("v", 10.90, 11.10), (13.25, 14.45), 2.10, ("the larder door", "open"), (0.13, 0.085, 0.05), ("low", 168), (420_000, 60_000)),
    kitchen=Door(("kitchen", "taproom"), ("v", 17.80, 18.25), (14.76, 15.76), 2.10, ("the kitchen door", "open"), (0.045, 0.16, 0.15), ("low", 168), (300_000, 0)),
    hatch=Door(("kitchen", "taproom"), ("v", 17.80, 18.25), (11.70, 13.30), 1.95, (), (), (), (200_000, 0)),
    dance_north=Door(("dance", "taproom"), ("u", 8.45, 8.90), (18.90, 20.90), 2.45, (), (), (), (500_000, 0)),
    dance_south=Door(("dance", "taproom"), ("u", 8.45, 8.90), (25.10, 26.90), 2.45, (), (), (), (700_000, 0)),
    games=Door(("games", "passage"), ("u", 8.86, 9.06), (10.20, 11.10), 2.05, ("Ede Rook's door", "closed"), (0.035, 0.05, 0.055), ("low", 92), (60_000, 0)),
    brew=Door(("brewhouse", "passage"), ("u", 8.86, 9.06), (5.35, 6.35), 2.10, ("the brewhouse door", "closed"), (0.20, 0.115, 0.05), ("low", 95), (60_000, 0)),
    landing=Door(("landing", "hall"), ("u", 11.05, 11.25), (16.05, 17.15), 2.20, (), (), (), (110_000, 0)),
    orange=Door(("orange", "landing"), ("v", 15.80, 16.00), (2.15, 3.05), 2.05, ("the orange door", "closed"), (0.42, 0.145, 0.045), ("low", 95), (30_000, 0)),
    lilac=Door(("lilac", "landing"), ("v", 15.80, 16.00), (6.45, 7.35), 2.05, ("the lilac door", "closed"), (0.20, 0.135, 0.235), ("low", 95), (30_000, 0)),
    white=Door(("landing", "dormitory"), ("v", 17.20, 17.40), (4.20, 5.30), 2.05, ("the white door", "closed"), (0.60, 0.56, 0.46), ("low", 95), (0, 30_000)),
    closet=Door(("closet", "hall"), ("u", 11.05, 11.25), (19.40, 20.25), 2.00, ("the cupboard door", "closed"), (0.17, 0.115, 0.065), ("high", 95), (30_000, 0)),
    brown=Door(("hall", "brown"), ("v", 21.00, 21.20), (12.65, 13.55), 2.05, ("the brown door", "closed"), (0.16, 0.07, 0.03), ("high", 95), (0, 30_000)),
)
# The hatch begins this high over the floor of the kitchen.
SILLS = dict(hatch=1.02)
# In the city that climbs, four steps go up to the kitchen in the store: (u0, u1, v0, v1). In the other the floor is free
# there, and it stays so in both.
STEPS = (13.05, 14.65, 9.70, 10.90)
# At the head of the stair, on the right: it is never opened, and nothing is behind it yet.
SHUT = Door(("hall",), ("u", 11.05, 11.25), (9.40, 10.30), 2.10, ("the shut door", "closed"), (0.035, 0.03, 0.028))


@dataclass(frozen=True)
class Window:
    """A window in an outer wall: where its middle is along that wall, half how wide it is, its sill and its head. Those are
    where the plain house has its windows. `sky` is how much of the sky is over the way."""

    room: str
    wall: str  # front, east, end or west
    at: float
    half: float
    y: tuple
    sky: float


LOW, UPPER = (1.54, 2.56), (0.62, 1.97)
WINDOWS = (
    Window("brewhouse", "front", 3.71, 0.39, LOW, 0.55),
    Window("brewhouse", "front", 7.99, 0.39, LOW, 0.55),
    Window("brewhouse", "west", 5.73, 0.39, LOW, 0.20),
    Window("store", "front", 11.79, 0.39, LOW, 0.55),
    Window("store", "east", 5.76, 0.39, LOW, 0.85),
    Window("kitchen", "east", 11.75, 0.39, LOW, 0.85),
    Window("kitchen", "east", 16.64, 0.39, LOW, 0.85),
    Window("games", "west", 10.95, 0.39, LOW, 0.50),
    Window("dance", "west", 22.58, 0.39, LOW, 0.60),
    Window("dance", "end", 3.67, 0.39, LOW, 0.35),
    Window("dance", "end", 7.55, 0.39, LOW, 0.35),
    Window("landing", "west", 16.60, 0.36, UPPER, 0.70),
    Window("orange", "west", 11.48, 0.50, UPPER, 0.65),
    Window("dormitory", "west", 22.49, 0.50, UPPER, 0.70),
    Window("dormitory", "end", 4.29, 0.50, UPPER, 0.60),
    Window("dormitory", "end", 7.85, 0.50, UPPER, 0.60),
    Window("brown", "end", 12.05, 0.50, UPPER, 0.60),
)


def walls(name):
    """The walls of a room as one goes round it: its name, where its frame stands, how that is turned, how long it is,
    and what stands still along it. In the frame X runs along the wall, to the right of whoever looks at it, and Z into the room."""
    u0, u1, v0, v1 = ROOMS[name].box
    if not ROOMS[name].more:
        return dict(front=(u0, v0, 0, u1 - u0, "v", v0), east=(u1, v0, -90, v1 - v0, "u", u1), end=(u1, v1, 180, u1 - u0, "v", v1), west=(u0, v1, 90, v1 - v0, "u", u0))
    # The store goes round the foot of the stair.
    a, _, _, b = ROOMS[name].more
    return dict(front=(a, v0, 0, u1 - a, "v", v0), east=(u1, v0, -90, v1 - v0, "u", u1), end=(u1, v1, 180, u1 - u0, "v", v1),
                west=(u0, v1, 90, v1 - b, "u", u0), stair=(u0, b, 180, u0 - a, "v", b), nook=(a, b, 90, b - v0, "u", a))


def along(wall, x):
    """Where a place of the house lies along a wall, given the U or the V that changes along it."""
    u, v, turn, *_ = wall
    return {0: x - u, -90: x - v, 180: u - x, 90: v - x}[turn]


def floor_of(room, city):
    return ROOMS[room].lift(city) if room in ROOMS else dict(house=0.0, lane=RISE[city], loft=LOFT)[OLD[room]]


def holes(name, city="level"):
    """What is open in the walls of a room: for each wall the doors and the windows, as (key, x0, x1, y0, y1, what), in the
    frame of the wall and over the floor of this room."""
    out = {side: [] for side in walls(name)}

    def add(key, axis, plane, span, y, what):
        for side, wall in walls(name).items():
            if wall[4] == axis and min(abs(wall[5] - p) for p in plane) < 1e-6:
                x0, x1 = sorted(along(wall, e) for e in span)
                if -1e-6 <= x0 and x1 <= wall[3] + 1e-6:
                    return out[side].append((key, x0, x1, *y, what))
        raise ValueError(f"{key} is in no wall of {name}")

    for key, door in DOORS.items():
        if name in door.rooms:
            foot = max(floor_of(room, city) for room in door.rooms) - floor_of(name, city)
            axis, *plane = door.line
            add(key, axis, plane, door.along, (foot + SILLS.get(key, 0.0), foot + door.high), door)
    for window in WINDOWS:
        if window.room == name:
            axis = "v" if window.wall in ("front", "end") else "u"
            plane = walls(name)[window.wall][5]
            add("window", axis, (plane,), (window.at - window.half, window.at + window.half), window.y, window)
    return out


HANGS = 0.03  # So far before the wall.


def into(door):
    """The room that the leaf of a door swings into."""
    return "kitchen" if "kitchen" in door.rooms else next(room for room in door.rooms if room in ROOMS and room != "landing")


def leaf(key, angle=None):
    """How the leaf of a door stands when it is open `angle` degrees, as far as it goes if nothing is said: where it hangs and where it
    ends, as two places (u, v)."""
    from math import cos, radians, sin

    door = DOORS[key]
    axis, low, high = door.line
    end, most = door.hinge
    a = radians(most if angle is None else angle)
    long = door.along[1] - door.along[0]
    at, way = (door.along[0], 1) if end == "low" else (door.along[1], -1)
    u0, u1, v0, v1 = ROOMS[into(door)].box
    # It hangs at the face of the wall of that room, and swings to the side of it where the room is.
    middle = ((u0 + u1) if axis == "u" else (v0 + v1)) / 2
    side = 1 if middle > low else -1
    face = high + HANGS if side > 0 else low - HANGS
    p, q = (face, at), (face + side * long * sin(a), at + way * long * cos(a))
    return (p, q) if axis == "u" else (p[::-1], q[::-1])


def write():
    """The plan for the game. Every line begins with a word, and its numbers are as they are written here."""
    floors = dict(house=0, lane=1, loft=2)
    sides = dict(front=0, east=1, end=2, west=3)
    names = list(ROOMS)
    place = lambda room: names.index(room) if room in names else -1 - list(OLD).index(room)
    rows = ["# Written by scripts/hungry_ox/rooms/plan.py. Rooms count from 0 as they stand here; the passage is -1, the public room -2 and the hall of the loft -3."]
    for name, s in ROOMS.items():
        rows.append("\t".join(["room", name, *(f"{x:g}" for x in (*s.box, floors[s.floor], s.high))]))
        if s.more:
            rows.append("\t".join(["more", str(place(name)), *(f"{x:g}" for x in s.more)]))
    for key, d in DOORS.items():
        a, b = (place(room) for room in d.rooms)
        axis, low, high = d.line
        rows.append("\t".join(["door", "ox_%s_door" % key, *(str(x) for x in (a, b, "uv".index(axis))), *(f"{x:g}" for x in (low, high, *d.along, SILLS.get(key, 0.0), d.high)), d.leaf[1] if d.leaf else "none"]))
        if d.leaf:
            (u0, v0), (u1, v1) = leaf(key)
            rows.append("\t".join(["leaf", "ox_%s_door" % key, str(place(into(d))), *(f"{x:.4f}" for x in (u0, v0, u1, v1)), d.hinge[0], f"{d.hinge[1]:g}", *(f"{x:g}" for x in d.paint)]))
    for w in WINDOWS:
        rows.append("\t".join(["window", str(place(w.room)), str(sides[w.wall]), *(f"{x:g}" for x in (w.at - w.half, w.at + w.half, *w.y, w.sky))]))
    (PLACES / "ox_rooms.tsv").write_text("\n".join(rows) + "\n")
    print(len(rows) - 1, "rows")


if __name__ == "__main__":
    write()
