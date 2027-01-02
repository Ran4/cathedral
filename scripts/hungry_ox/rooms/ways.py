"""Write the ways that people go in the new rooms into `assets/world/rooms.json`: the spaces, the doors, and the nodes between what
stands there.

    uv run --no-project --with numpy --with scipy python scripts/hungry_ox/rooms/ways.py [--look OUT.png]

It reads `plan.py` and the `.tsv` of every room, and puts its own rows, and those alone, in the place of the ones that it wrote
before. The rest of the file is written by hand and stays as it is. A new room needs no more than to be run through this again.

A way keeps `FREE` from everything that stands on the floor, and a little more where there is room. A place where somebody works,
sits or lies has a node of its own, `ox_ROOM_work_1` and so on, in the order of the file.
"""
import heapq
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import plan  # noqa: E402

FILE = plan.PLACES.parent / "world/rooms.json"
ALONG, INTO = np.array([0.9961946980917455, -0.08715574274765817]), np.array([0.08715574274765817, 0.9961946980917455])
WALK = 0.91
CELL = 0.05
FREE, ROOMY = 0.27, 0.55
# Who waits before a door stands this far from the middle of its wall.
BEFORE = 0.95
# Where one waits in the passage and in the public room, along the front and into the house.
FEET = dict(store=(10.1, 1.825), games=(10.04, 10.65), brew=(10.02, 5.85), kitchen=(15.26, 19.0), dance_north=(9.75, 19.9), dance_south=(9.75, 26.0))
# In the public room nobody sees the street, and the streets of the city do not go in there. These lead from the end of the passage,
# between the tables, to the feet there, and out into the lane behind the house, where those of the house come in.
TAP = dict(ox_tap_in=(10.06, 18.9), ox_tap_middle=(11.55, 21.9), ox_tap_low=(11.5, 24.3), ox_tap_lane=(12.5, 29.1))
TAPS = [("ox_tap_in", "ox_kitchen_foot"), ("ox_tap_in", "ox_dance_north_foot"), ("ox_tap_in", "ox_tap_middle"), ("ox_tap_middle", "ox_tap_low"), ("ox_tap_low", "ox_dance_south_foot"), ("ox_tap_low", "ox_tap_lane")]
# And along the passage.
TAPS += [("ox_tap_in", "ox_games_foot"), ("ox_games_foot", "ox_brew_foot"), ("ox_brew_foot", "ox_foot"), ("ox_foot", "ox_store_foot")]
# In the corridor of the loft, and the node there that each hangs on.
HALL = dict(landing=((11.85, 16.6), "ox_before_dunn"), closet=((11.85, 19.825), "ox_turn"), brown=((13.1, 20.35), "ox_turn"))


def round_(*them):
    return [round(float(x), 3) + 0.0 for x in them]


def boxes(name):
    """The boxes of a room, to the middle of its walls."""
    s = plan.ROOMS[name]
    thick = {("kitchen", "v1"), ("dance", "u1")}
    out = []
    for k, (u0, u1, v0, v1) in enumerate((s.box, *((s.more,) if s.more else ()))):
        half = lambda side, at: 0.225 if at in (0.45, 19.55, 27.55) or (name, side) in thick else 0.1
        box = [u0 - half("u0", u0), u1 + half("u1", u1), v0 - half("v0", v0), v1 + half("v1", v1)]
        if k:
            # Both its parts are one room, and between them is no wall.
            box[1] = out[0][0]
        out.append(box)
    return out


def things(name):
    """What stands on the floor in either city, as rings of (u, v)."""
    rings, spots = [], []
    for city in ("", "_terraces"):
        path = plan.PLACES / f"ox_rooms/{name}{city}.tsv"
        if not path.exists():
            continue
        rows = [line.split("\t") for line in path.read_text().splitlines() if not line.startswith("#")]
        for row in rows:
            if row[0] == "thing":
                low, high, *ring = map(float, row[1:])
                ring = np.array(ring).reshape(-1, 2)
                if low < 1.7 and high > 0.25 and not (name == "store" and city and high < 0.62 and is_step(ring)):
                    rings.append(np.stack([ring @ ALONG, ring @ INTO], 1))
            elif row[0] == "spot" and not city:
                spots.append((row[1], *map(float, row[2:])))
    return rings, spots


def is_step(ring):
    """One of the four steps up to the larder door."""
    u, v = ring @ ALONG, ring @ INTO
    a, b, c, d = plan.STEPS
    return a - 0.05 < u.min() and u.max() < b + 0.05 and c - 0.05 < v.min() and v.max() < d + 0.05


class Floor:
    """Where the middle of a body can be in a room."""

    def __init__(self, name):
        s = plan.ROOMS[name]
        self.name = name
        self.rings, self.spots = things(name)
        parts = [s.box, *((s.more,) if s.more else ())]
        self.low = np.array([min(p[0] for p in parts), min(p[2] for p in parts)])
        high = np.array([max(p[1] for p in parts), max(p[3] for p in parts)])
        self.shape = np.ceil((high - self.low) / CELL).astype(int) + 1
        grid = np.stack(np.meshgrid(*(np.arange(n) * CELL for n in self.shape), indexing="ij"), -1) + self.low
        # How far it is from each place to the nearest wall or thing.
        far = np.full(self.shape, -1.0)
        for u0, u1, v0, v1 in parts:
            inner = np.minimum.reduce([grid[..., 0] - u0, u1 - grid[..., 0], grid[..., 1] - v0, v1 - grid[..., 1]])
            far = np.maximum(far, inner)
        if s.more:
            # Across the line between the two one is as free as in one room.
            u, (v0, v1) = s.more[1], s.more[2:]
            across = (np.abs(grid[..., 0] - u) < 0.8) & (grid[..., 1] > v0) & (grid[..., 1] < v1)
            far = np.where(across, np.minimum(grid[..., 1] - v0, v1 - grid[..., 1]), far)
        for ring in self.rings:
            far = np.minimum(far, outside(ring, grid))
        self.far = far

    def cell(self, at):
        return tuple(np.clip(np.round((np.asarray(at) - self.low) / CELL).astype(int), 0, self.shape - 1))

    def place(self, cell):
        return self.low + np.array(cell) * CELL

    def sees(self, a, b, free):
        """Whether one goes straight from a to b with so much room about one, or as much as there is at both ends."""
        steps = max(2, int(np.ceil(np.linalg.norm(np.subtract(b, a)) / (CELL * 0.5))))
        at = np.asarray(a) + (np.asarray(b) - a) * np.linspace(0, 1, steps + 1)[:, None]
        i, j = np.clip(np.round((at - self.low) / CELL).astype(int), 0, self.shape - 1).T
        gap = np.linspace(0, 1, steps + 1) * np.linalg.norm(np.subtract(b, a))
        near = np.minimum(gap, gap[-1] - gap)
        # Close to an end one may be nearer to what one came for.
        return bool(np.all(self.far[i, j] >= np.where(near < 0.5, min(free, 0.12), free) - 0.03))

    def way(self, start, goals):
        """The shortest way from a place to the nearest of some others, and along the middle where there is room."""
        start = self.cell(start)
        goals = {self.cell(goal): goal for goal in goals}
        ends = [start, *goals]
        cost, before, queue = {start: 0.0}, {}, [(0.0, start)]
        while queue:
            d, here = heapq.heappop(queue)
            if d > cost[here]:
                continue
            if here in goals:
                path = [here]
                while path[-1] in before:
                    path.append(before[path[-1]])
                return [self.place(cell) for cell in path[::-1]], goals[here]
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    there = (here[0] + di, here[1] + dj)
                    if (di, dj) == (0, 0) or not (0 <= there[0] < self.shape[0] and 0 <= there[1] < self.shape[1]):
                        continue
                    far = self.far[there]
                    # A seat or a place before a tub is close to what it is for.
                    near = min(np.hypot(there[0] - e[0], there[1] - e[1]) for e in ends) * CELL
                    if far < (FREE if near > 0.45 else 0.02):
                        continue
                    step = np.hypot(di, dj) * CELL * (1 + 3.0 * max(0.0, ROOMY - far) / ROOMY)
                    if d + step < cost.get(there, np.inf):
                        cost[there], before[there] = d + step, here
                        heapq.heappush(queue, (d + step, there))
        raise SystemExit(f"{self.name}: nobody gets from {self.place(start)} to any of {list(goals.values())}")

    def straight(self, path):
        """The same way with as few corners as it can have."""
        out, k = [path[0]], 0
        while k < len(path) - 1:
            last = max((j for j in range(k + 1, len(path)) if self.sees(path[k], path[j], FREE)), default=k + 1)
            while np.linalg.norm(path[last] - path[k]) > 6.0:
                last -= 1
            out.append(path[last])
            k = last
        return out


def outside(ring, grid):
    """How far outside a convex ring each place lies, and less than nothing within."""
    a, b = ring, np.roll(ring, -1, 0)
    if np.sum(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) < 0:
        a, b = a[::-1], np.roll(a[::-1], -1, 0)
    side, near = [], []
    for p, q in zip(a, b):
        way = q - p
        long = max(np.linalg.norm(way), 1e-9)
        off = grid - p
        side.append((off[..., 0] * way[1] - off[..., 1] * way[0]) / long)
        t = np.clip((off @ way) / long ** 2, 0, 1)
        near.append(np.linalg.norm(off - t[..., None] * way, axis=-1))
    side, near = np.max(side, 0), np.min(near, 0)
    return np.where(side < 0, side, near)


def middle(door):
    """The middle of a doorway, in the middle of its wall, and the way through it."""
    axis, low, high = door.line
    at = ((low + high) / 2, sum(door.along) / 2)
    return np.array(at if axis == "u" else at[::-1]), np.array((1.0, 0.0) if axis == "u" else (0.0, 1.0))


def build():
    spaces, nodes, edges, doors = [], [], [], []
    name_of = lambda room: "ox_stair" if room == "landing" else f"ox_{room}"

    def node(key, u, y, v):
        nodes.append({"id": key, "in": "hungry_ox", "at": round_(u, y, v)})
        return key

    for name, s in plan.ROOMS.items():
        low, top = (3.85, 6.35) if s.floor == "loft" else (0.05, plan.STEP + s.high)
        for u0, u1, v0, v1 in boxes(name):
            spaces.append({"id": name_of(name), "in": "hungry_ox", "min": round_(u0, low, v0), "max": round_(u1, top, v1)})
    inside = {name: [] for name in plan.ROOMS}
    for key, (u, v) in TAP.items():
        node(key, u, WALK, v)
    for key, door in plan.DOORS.items():
        if key == "hatch":
            continue  # Nobody climbs through it.
        at, way = middle(door)
        high = (plan.LOFT if "hall" in door.rooms or "landing" in door.rooms else plan.STEP) + WALK
        own = f"ox_{key}_door"
        node(own, at[0], high, at[1])
        if key != "landing":
            axis, low, far = door.line
            line = (low + far) / 2
            ends = [round_(line, v) if axis == "u" else round_(v, line) for v in door.along]
            row = {"id": own, "name": door.leaf[0] if door.leaf else NAMES[key], "in": "hungry_ox", "node": own, "jambs": ends, "lock": None, "initial": door.leaf[1] if door.leaf else "open"}
            doors.append(row if door.leaf else {**row, "gap": True})
        for room in door.rooms:
            if room in plan.ROOMS:
                u0, u1, v0, v1 = plan.ROOMS[room].box
                if plan.ROOMS[room].more and key == "store":
                    u0, u1, v0, v1 = plan.ROOMS[room].more
                side = np.sign((np.array([(u0 + u1) / 2, (v0 + v1) / 2]) - at) @ way)
                inside[room].append((own, at + way * side * BEFORE, key))
            elif key in FEET:
                edges.append([node(f"ox_{key}_foot", FEET[key][0], WALK, FEET[key][1]), own])
            elif key in HALL:
                (u, v), on = HALL[key]
                edges.append([on, node(f"ox_before_{key}", u, high, v)])
                edges.append([f"ox_before_{key}", own])
    edges += [list(pair) for pair in TAPS]
    look = {}
    for name in plan.ROOMS:
        floor = Floor(name)
        y = (plan.LOFT if plan.ROOMS[name].floor == "loft" else plan.STEP) + WALK
        net, links, count = [], [], [0]

        def add(at, key=None):
            at = np.asarray(at, float)
            for other, (place, own) in enumerate(net):
                if np.linalg.norm(place - at) < 0.02 and key is None:
                    return other
            if key is None:
                count[0] += 1
                key = f"ox_{name}_{count[0]}"
            net.append((at, key))
            return len(net) - 1

        seen = {}
        kinds = [(what, *rest) for what, *rest in floor.spots]
        goals = [(at, f"ox_{name}_in" if len(inside[name]) == 1 else f"ox_{name}_by_{key}", own) for own, at, key in inside[name]]
        for what, u, v, *_ in kinds:
            seen[what] = seen.get(what, 0) + 1
            goals.append((np.array([u, v]), f"ox_{name}_{what}_{seen[what]}", None))
        for at, key, own in goals:
            if not net:
                first = add(at, key)
            else:
                # To the nearest place on the ways that there are already, where a new corner may come.
                spread = [(p + (q - p) * t, (a, b)) for a, b in links for p, q in ((net[a][0], net[b][0]),) for t in np.linspace(0, 1, max(2, int(np.linalg.norm(q - p) / 0.25)))]
                spread += [(p, None) for p, _ in net]
                path, end = floor.way(at, [tuple(p) for p, _ in spread])
                path = floor.straight([at, *path[1:-1], np.array(end)]) if len(path) > 1 else [at, np.array(end)]
                first = last = add(path[0], key)
                for p in path[1:-1]:
                    here = add(p)
                    links.append((last, here))
                    last = here
                goal = next((k for k, (p, _) in enumerate(net) if k != first and np.linalg.norm(p - path[-1]) < 0.02), None)
                if goal is None:
                    a, b = next(edge for p, edge in spread if edge and np.linalg.norm(p - path[-1]) < 0.02)
                    goal = add(path[-1])
                    if (a, b) in links:
                        links.remove((a, b))
                        links += [(a, goal), (goal, b)]
                if goal != last:
                    links.append((last, goal))
            if own:
                edges.append([own, net[first][1]])
        for at, key in net:
            node(key, at[0], y, at[1])
        edges += [[net[a][1], net[b][1]] for a, b in links]
        look[name] = (floor, net, links)
    return dict(spaces=spaces, nodes=nodes, edges=edges, thresholds=doors), look


NAMES = dict(dance_north="the way to the dancing floor", dance_south="the way to the dancing floor")


def ours(key):
    """Whether a row is one that this file writes."""
    names = ["tap", *plan.ROOMS, *plan.DOORS, *(f"before_{key}" for key in HALL)]
    return any(key == f"ox_{name}" or key.startswith(f"ox_{name}_") for name in names) and key != "ox_landing"


def entries(text, key):
    """The entries of a list in the file, as they are written there, and from where to where the list goes."""
    begin = at = text.index(f'"{key}": [') + len(key) + 5
    out, read = [], json.JSONDecoder()
    while True:
        while text[at] in " \n,":
            at += 1
        if text[at] == "]":
            return out, begin, at
        value, end = read.raw_decode(text, at)
        out.append((value, text[at:end]))
        at = end


def main():
    text = FILE.read_text()
    mine, look = build()
    # The corridor is a part of the space of the stair, and is known by where it is.
    west = lambda row: row["id"] == "ox_stair" and "min" in row and row["min"][0] < 5
    made = dict(edges=lambda row: any(map(ours, row)))
    for key, rows in mine.items():
        old, begin, end = entries(text, key)
        kept = [raw for row, raw in old if not made.get(key, lambda row: ours(row["id"]) or west(row))(row)]
        kept += [json.dumps(row, ensure_ascii=False) for row in rows]
        text = text[:begin] + "\n    " + ",\n    ".join(kept) + "\n  " + text[end:]
    json.loads(text)
    FILE.write_text(text)
    for name, (floor, net, links) in look.items():
        print(f"{name:10} {len(floor.rings):3} things {len(floor.spots):2} places {len(net):3} nodes")
    if "--look" in sys.argv:
        draw(look, sys.argv[sys.argv.index("--look") + 1])


def draw(look, out):
    from PIL import Image, ImageDraw

    size = 40
    image = Image.new("RGB", (int(20 * size) * 2 + 40, int(28 * size)), (30, 30, 34))
    pen = ImageDraw.Draw(image)
    for name, (floor, net, links) in look.items():
        off = 20 * size + 40 if plan.ROOMS[name].floor == "loft" else 0
        at = lambda p: (off + p[0] * size, p[1] * size)
        s = plan.ROOMS[name]
        for u0, u1, v0, v1 in (s.box, *((s.more,) if s.more else ())):
            pen.rectangle((*at((u0, v0)), *at((u1, v1))), fill=(92, 84, 70))
        for ring in floor.rings:
            pen.polygon([at(p) for p in ring], fill=(150, 96, 50), outline=(60, 36, 20))
        for a, b in links:
            pen.line((*at(net[a][0]), *at(net[b][0])), fill=(120, 220, 255), width=2)
        for p, key in net:
            x, y = at(p)
            spot = any(w in key for w in ("_work_", "_sit_", "_lie_", "_stand_"))
            pen.ellipse((x - 4, y - 4, x + 4, y + 4), fill=(255, 220, 80) if spot else (90, 255, 120))
    image.save(out)


if __name__ == "__main__":
    main()
