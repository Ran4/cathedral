# /// script
# requires-python = ">=3.12"
# dependencies = ["numba==0.68.1", "numpy==2.5.5", "pillow==13.0.0", "scipy==1.18.1"]
# ///
"""Make the street graph of the terraced city from the graph of the level one.

    bake_terrace_navigation.py            write assets/world/terraces/navigation.json and .bin
    bake_terrace_navigation.py --check    compare the two files with what it would write
    bake_terrace_navigation.py --opened-only    write the ground alone, when something that stood
                                                in the way is gone and no cell has shut
    bake_terrace_navigation.py --shut-only      lay again only what something new shuts
                                                (`shut_streets.py` does it in both cities)

The simulation walks on a plane in both cities. What differs is where the plane is
closed: at the walls between the terraces, at their buttresses and rails, and wherever
the ground steps without a wall. It is open where a stair goes through a wall. The links that pass there are laid again close by or
taken out, and short links are added where that would send people a long way round.

The file that is written over is a source as well: which things beside the doors have yielded to
the people of a house, the ways that were laid again, and the places where people stand.

Every node keeps the number that it has in assets/world/navigation.json, so homes,
places and shelters are the same files for both cities. Nodes that no link needs any
more lie on the new links, and further ones come last. Nothing is written for the
level city.
"""
import argparse
import hashlib
import heapq
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
from numba import njit
from PIL import Image, ImageDraw
from scipy import ndimage
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import door_props  # noqa: E402
from bake_navigation import (AGENT_RADIUS, CELL, PLAN_PATH, Grid, Surface, build_walkable,  # noqa: E402
                             collision_footprints, only_opened, stands_of)
from bake_resident_places import (STANDING_COLLISION_CLEARANCE, bake_resident_places,  # noqa: E402
                                  segment_exact, without_people)
from bake_route_clearance import corridor  # noqa: E402
from nav_links import ABOUT, ABOUT_M, FURTHER, FURTHER_M, LOOK_M, PEOPLE_M, Links, chains  # noqa: E402
from nav_links import from_people, ground_of, keep_ways, over_people, straight  # noqa: E402
from make_city_ground import (COUNT, DATUM_M, NETS, ORIGIN, SIGHT_M, STEP, Ground, basis,  # noqa: E402
                              between)

WORLD = ROOT / "assets/world"
OUT = WORLD / "terraces"
TERRAIN = ROOT / "crates/cathedral-sim/src/terrain"
# What stands beside the walls and on the stairs, as the corners of each in plan. Both
# come from the builder of the walls, src/city/terrace_wall.
SOLIDS = [ROOT / "scripts/terrain" / name for name in ("buttresses.tsv", "stair_rails.tsv")]
# The square metres of the ground, as in terrain/city.rs.
SQUARES, CORNER = (726, 832), (-368, -484)

# The stalls that stand elsewhere than in the level city: MOVED in
# src/city/terrain_trial/stalls.rs, whose tests compare the two.
MOVED = {"wick_fixture_07": (-4.5, 227.1)}
# What goes with it, and what else of the Wickmarket stands elsewhere: MOVED in
# src/city/wickmarket.rs. Whatever has the middle of its corners in a box goes as far.
MOVED_FROM = [((-14.2, 224.2, -6.9, 229.6), (5.972, 0.016)), ((-22.2, 274.2, -20.6, 277.68), (1.05, 0.0))]

# Rooms that people have business in and that are no way to the next street. Whoever goes there
# finds the way from the nearest street on their own.
ROOMS = {"named_hungry_ox"}

WALL_HALF_M = 0.25
# The stone of a wall goes on past its line by as much as this to meet a house or
# another wall.
MEETS_M = 0.5
# The heap at Three-Curb stands in one of these places at a time and stops nobody:
# COURTS in src/city/dung_heap.rs. Its tests keep every lane, as wide as it is, 1.65 m
# from the middle.
HEAPS, HEAP_M = [(-98.83, 119.72), (-103.77, 129.87), (-84.75, 128.60)], 1.7
# A higher step between two cells beside each other is not for feet.
STEP_M = 0.22
# Nobody chooses to stand where it is steeper than this.
STANDING_GRADE = 0.15
# A link may be laid again if it gets at most this much longer.
AGAIN_M = 12.0
# And as long is the way at most that a door is led by, if something new has shut all the short ones.
LED_M = 150.0
# A new link is worth it where the way without it is more than half as long again, and
# thirty metres on top. Over a stair it is worth it for five metres.
TIMES, SLACK_M, STAIR_SLACK_M = 1.5, 30.0, 5.0
# Over open ground that people walked before, and where the way round is now just short enough
# for that rule, since the cloth halls were opened. The ends are nodes of the level city, and any
# other point becomes a node.
KEPT = [
    # Over the west of Coswald's Yard, up from the lane, and from there through the workshop.
    ((201.875, 144.875), (213.475, 115.875), (217.09558824, 104.33088235)),
    ((213.475, 115.875), (192.125, 114.125)),
    # To the lane behind it, where nobody passes.
    ((179.875, 131.125), (183.625, 109.625)),
    # On either side of the third cloth hall and the fourth, behind the street.
    ((84.875, 243.625), (68.27884615, 227.50961538)),
    ((142.375, 221.375), (129.76136364, 197.57954545)),
    # North of the stair over Bellfoot Passage, so that whoever only goes by need not go in there.
    ((35.625, -163.125), (41.625, -162.875), (68.875, -159.125)),
]
LANE_M = 4.0
# One of so many nodes nearest as the crow flies must be this near over the ground, wherever
# somebody can stand. NavData::street_connector tries twice as many and may walk 30 m.
TRIED, REACH_M = 16, 27.0


def log(message):
    print(message, file=sys.stderr)


# --------------------------------------------------------------------------- #
# What stands on it
# --------------------------------------------------------------------------- #
def footprints(plan):
    """What stops the player in the level city, with the stalls where they are in this one."""
    made, stalls = collision_footprints(), set()
    for stall in plan["fixtures"]:
        if stall["id"] in MOVED:
            turn = math.radians(stall["angle_deg"])
            c, s = abs(math.cos(turn)), abs(math.sin(turn))
            (x, z), (long, wide) = stall["position"], stall["size"]
            u, v = (long * c + wide * s) / 2, (long * s + wide * c) / 2
            box = [(x - u, z - v), (x + u, z - v), (x + u, z + v), (x - u, z + v)]
            k, = [k for k, old in enumerate(made) if len(old) == 4 and np.allclose(old, box, atol=0.01)]
            dx, dz = MOVED[stall["id"]][0] - x, MOVED[stall["id"]][1] - z
            made[k] = [(px + dx, pz + dz) for px, pz in made[k]]
            stalls.add(k)
    for k, ring in enumerate(made):
        x, z = np.mean(ring, 0)
        for (x0, z0, x1, z1), (dx, dz) in MOVED_FROM:
            if k not in stalls and x0 <= x <= x1 and z0 <= z <= z1:
                made[k] = [(px + dx, pz + dz) for px, pz in ring]
                break
    # Only this city has a lane under the Cut, with what people have put out there.
    for line in (ROOT / "assets/places/cut_to_shambles.tsv").read_text().splitlines():
        word, _, _, _, _, *ring = line.split("\t")
        if word == "thing":
            made.append([(float(x), float(z)) for x, z in zip(ring[::2], ring[1::2])])
    return made


# --------------------------------------------------------------------------- #
# The ground
# --------------------------------------------------------------------------- #
def heights(ground, grid):
    """The height of the ground in the middle of every cell, as [row, column]."""
    x = grid.x0 + (np.arange(grid.w) + 0.5) * CELL
    z = grid.z0 + (np.arange(grid.h) + 0.5) * CELL
    i, j = (np.clip(np.floor(v - c).astype(int), 0, n - 1) for v, c, n in zip((x, z), CORNER, SQUARES))
    net = ground.label[i[None, :], j[:, None]]
    # Past a wall a point reads another square than its own.
    for (bx, bz), ways in ground.seen.bins.items():
        columns, rows = (np.flatnonzero(np.floor(v / 8) == b) for v, b in ((x, bx), (z, bz)))
        if not len(columns) or not len(rows):
            continue
        c, r = (v.ravel() for v in np.meshgrid(columns, rows))
        hidden = lambda px, pz, qx, qz: np.any([between(way, px, pz, qx, qz) for way in ways], 0)
        far = hidden(x[c], z[r], i[c] + CORNER[0] + 0.5, j[r] + CORNER[1] + 0.5)
        c, r = c[far], r[far]
        nearest, best = np.full(len(c), np.inf), net[r, c]
        for di in range(-2, 3):
            for dj in range(-2, 3):
                p, q = i[c] + di, j[r] + dj
                inside = (p >= 0) & (p < SQUARES[0]) & (q >= 0) & (q < SQUARES[1])
                p, q = np.clip(p, 0, SQUARES[0] - 1), np.clip(q, 0, SQUARES[1] - 1)
                mx, mz = p + CORNER[0] + 0.5, q + CORNER[1] + 0.5
                away = np.where(inside, (mx - x[c])**2 + (mz - z[r])**2, np.inf)
                closer = (away < nearest) & ~hidden(x[c], z[r], mx, mz)
                nearest, best = np.where(closer, away, nearest), np.where(closer, ground.label[p, q], best)
        net[r, c] = best

    def weights(v, axis):
        at, share = basis(v, axis)
        full = np.zeros((len(v), COUNT[axis]))
        np.put_along_axis(full, at, share, 1)
        return full

    wx, wz = weights(x, 0), weights(z, 1)
    y = np.empty((grid.h, grid.w), np.float32)
    for k in range(NETS):
        whole = wz @ ground.nets[k].reshape(COUNT).T @ wx.T / 1000 + DATUM_M
        y[net == k] = whole[net == k]
    return y


def stairs():
    """Every flight and landing as in Stair of terrain/city.rs."""
    rows = [list(map(float, line.split("\t"))) for line in (TERRAIN / "stairs.tsv").read_text().splitlines()[1:]]
    for ax, az, bx, bz, steps, *sides_and_heights in rows:
        sides, heights = np.reshape(sides_and_heights, (2, 2, 2))
        yield np.array((ax, az)), np.array((bx, bz)), steps, sides, heights


def shoulders():
    """Every row of stones beside a stair as in Shoulder of terrain/city.rs."""
    for line in (TERRAIN / "shoulders.tsv").read_text().splitlines()[1:]:
        *corners, low, high, stones = map(float, line.split("\t"))
        yield np.reshape(corners, (4, 2)), low, high, stones


def on_stair(stair, x, z):
    """Which places are on a flight or a landing, and how high its stone is there."""
    foot, head, steps, sides, high = stair
    long = math.dist(foot, head)
    ux, uz = (head - foot) / long
    x, z = x - foot[0], z - foot[1]
    along, side = x * ux + z * uz, z * ux - x * uz
    reach = lambda up: (sides[0][k] + (sides[1][k] - sides[0][k]) * up for k in (0, 1))
    left, right = reach(np.clip(along / long, 0, 1))
    # A flight and its landing meet to the millimetre, so leave nothing between them.
    on = (-0.02 <= along) & (along <= long + 0.02) & (left <= side) & (side <= right)
    steps = max(steps, 1)
    up = np.clip(np.floor(along / long * steps + 0.5), 0, steps) / steps
    left, right = reach(up)
    share = (side - left) / (right - left)
    low, top = (h[0] + (h[1] - h[0]) * share for h in high)
    return on, low + (top - low) * up


def on_stones(row, x, z):
    """The same for a row of stones beside a stair."""
    corners, low, high, stones = row
    (ax, az), (bx, bz), _, (dx, dz) = corners
    on = np.all([(b[0] - a[0]) * (z - a[1]) >= (b[1] - a[1]) * (x - a[0])
                 for a, b in zip(corners, np.roll(corners, -1, 0))], 0)
    along = lambda x, z: (x - ax) * (dz - az) - (z - az) * (dx - ax)
    up = np.clip(np.floor(along(x, z) / along(bx, bz) * stones), 0, stones - 1)
    return on, low + (high - low) * (up + 0.5) / stones


def lay(grid, y, things, on):
    """Put stairs or stones on the ground, and say in which cells they are. Where two lie
    over each other the first one counts, as in the game."""
    y, stone = y.copy(), np.zeros(y.shape, bool)
    for thing in things:
        ends = np.vstack(thing[:2] if on is on_stair else thing[0])
        box, _ = near(grid, [ends.min(0), ends.max(0)], 6.0, False)
        r, c = np.mgrid[box]
        there, top = on(thing, grid.x0 + (c + 0.5) * CELL, grid.z0 + (r + 0.5) * CELL)
        there &= ~stone[box]
        y[box][there] = top[there]
        stone[box] |= there
    return y, stone


def high_steps(ground, p, q):
    """On which ways from p to q a foot meets a step that is too high. The middles of two
    cells can be two steps apart, where the last tread of a stair meets another stair."""
    if not len(p):
        return np.zeros(0, bool)
    share = np.linspace(0, 1, 26)
    x, z = (p[:, k, None] + (q - p)[:, k, None] * share for k in (0, 1))
    y = ground.heights(np.stack([x.ravel(), z.ravel()], 1)).reshape(x.shape)
    for stair in reversed(list(stairs())):
        there, top = on_stair(stair, x, z)
        y = np.where(there, top, y)
    return abs(np.diff(y)).max(1) > STEP_M


def beside(axis):
    """Every cell with the next one down the rows, or along the columns."""
    one = [slice(None), slice(None)]
    other = list(one)
    one[axis], other[axis] = slice(None, -1), slice(1, None)
    return tuple(one), tuple(other)


def near(grid, outline, reach, closed=True):
    """The cells with their middle within `reach` of a line, or of a convex outline."""
    points = np.array(outline, float)
    lo, hi = points.min(0) - reach, points.max(0) + reach
    c0, c1 = (int((v - grid.x0) / CELL) for v in (lo[0], hi[0]))
    r0, r1 = (int((v - grid.z0) / CELL) for v in (lo[1], hi[1]))
    box = np.s_[max(r0, 0):min(r1 + 1, grid.h), max(c0, 0):min(c1 + 1, grid.w)]
    z, x = np.mgrid[box]
    x, z = grid.x0 + (x + 0.5) * CELL, grid.z0 + (z + 0.5) * CELL
    away, sides = np.full(x.shape, np.inf), []
    for a, b in zip(points, np.roll(points, -1, 0) if closed else points[1:]):
        run = b - a
        t = np.clip(((x - a[0]) * run[0] + (z - a[1]) * run[1]) / (run @ run), 0, 1)
        away = np.minimum(away, np.hypot(x - a[0] - t * run[0], z - a[1] - t * run[1]))
        sides.append(run[0] * (z - a[1]) - run[1] * (x - a[0]) > 0)
    inside = closed and (np.all(sides, 0) | ~np.any(sides, 0))
    return box, (away < reach) | inside


def beside_the_walls():
    lines = [line for path in SOLIDS for line in path.read_text().splitlines()[1:]]
    rows = [list(map(float, line.split("\t"))) for line in lines]
    return [list(zip(row[::2], row[1::2])) for row in rows]


def stone(grid, walls, open_):
    """The lines of the walls, each as far as its stone goes."""
    longer = []
    for k, wall in enumerate(walls):
        line = [tuple(p) for p in wall]
        for end, before in (0, 1), (-1, -2):
            run = math.dist(line[end], line[before])
            past = tuple(p + (p - q) * MEETS_M / run for p, q in zip(line[end], line[before]))
            others = [part for n, other in enumerate(walls) if n != k for part in zip(other, other[1:])]
            if any(not open_[grid.cell(*p)] or min(beside_line(p, *part) for part in others) < MEETS_M
                   for p in (line[end], past)):
                line[end] = past
        longer.append(line)
    return longer


def beside_line(p, a, b):
    run = [b[0] - a[0], b[1] - a[1]]
    t = ((p[0] - a[0]) * run[0] + (p[1] - a[1]) * run[1]) / (run[0]**2 + run[1]**2)
    t = min(1.0, max(0.0, t))
    return math.hypot(p[0] - a[0] - t * run[0], p[1] - a[1] - t * run[1])


def closed_ground(grid, ground, y, rows, steps, open_):
    """Where a body cannot be, and where nobody should stand, of what is open in the
    level city."""
    closed, taken = np.zeros((2, grid.h, grid.w), bool)
    margin = STANDING_COLLISION_CLEARANCE - AGENT_RADIUS
    solids = [(wall, WALL_HALF_M, False) for wall in stone(grid, ground.walls, open_)]
    solids += [(b, 0.0, True) for b in beside_the_walls()]
    solids += [([(x, z), (x + 0.01, z)], HEAP_M, False) for x, z in HEAPS]
    for outline, half, outlined in solids:
        for mask, more in (closed, 0.0), (taken, margin):
            box, hit = near(grid, outline, half + AGENT_RADIUS + more, outlined)
            mask[box] |= hit

    bare, edge = np.zeros((2, grid.h, grid.w), bool)
    for axis in 0, 1:
        a, b = beside(axis)
        high = (abs(y[a] - y[b]) > STEP_M) & ~(rows[a] & rows[b])
        both = np.argwhere(high & steps[a] & steps[b])
        middle = lambda cells: np.array((grid.x0, grid.z0)) + (cells[:, ::-1] + 0.5) * CELL
        high[tuple(both.T)] = high_steps(ground, middle(both), middle(both + np.eye(2, dtype=int)[axis]))
        for mask, where in (bare, high & ~closed[a] & ~closed[b]), (edge, high & (rows[a] != rows[b])):
            mask[a] |= where
            mask[b] |= where
    if bare.any():
        closed |= ndimage.distance_transform_edt(~bare) * CELL < AGENT_RADIUS
    # Nobody walks on the stones beside a stair, also where they are no higher than it, nor
    # right beside them where they are.
    closed |= rows | edge
    slope = np.hypot(*(ndimage.uniform_filter1d(np.gradient(y, CELL, axis=k), 5, axis=k) for k in (0, 1)))
    return closed, taken | closed | (slope > STANDING_GRADE), bare


# --------------------------------------------------------------------------- #
# Ways over the cells
# --------------------------------------------------------------------------- #
@njit(cache=True)
def _spread(open_, sources):
    """How far every cell is from the nearest source, and which one that is."""
    h, w = open_.shape
    far, whose = np.full((h, w), np.inf), np.full((h, w), -1)
    heap = [(0.0, 0, 0)]
    heap.pop()
    for k in range(len(sources)):
        r, c = sources[k]
        if open_[r, c] and whose[r, c] < 0:
            far[r, c], whose[r, c] = 0.0, k
            heapq.heappush(heap, (0.0, r, c))
    while heap:
        d, r, c = heapq.heappop(heap)
        if d > far[r, c]:
            continue
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                p, q = r + dr, c + dc
                if not (0 <= p < h and 0 <= q < w and open_[p, q] and open_[r, q] and open_[p, c]):
                    continue
                n = d + CELL * math.sqrt(dr * dr + dc * dc)
                if n < far[p, q] - 1e-9:
                    far[p, q], whose[p, q] = n, whose[r, c]
                    heapq.heappush(heap, (n, p, q))
    return far, whose


@njit(cache=True)
def _cells(open_, r0, c0, r1, c1, limit):
    """The cells of the shortest way, or none when it is longer than the limit."""
    pad = int(limit / CELL) + 2
    top, left = max(0, min(r0, r1) - pad), max(0, min(c0, c1) - pad)
    h, w = min(open_.shape[0], max(r0, r1) + pad) - top, min(open_.shape[1], max(c0, c1) + pad) - left
    far, came = np.full((h, w), np.inf), np.full((h, w), -1)
    far[r0 - top, c0 - left] = 0.0
    heap, way = [(0.0, 0.0, r0 - top, c0 - left)], [(r1, c1)]
    r1, c1 = r1 - top, c1 - left
    while heap:
        _, d, r, c = heapq.heappop(heap)
        if (r, c) == (r1, c1):
            while came[r, c] >= 0:
                r, c = came[r, c] // w, came[r, c] % w
                way.append((r + top, c + left))
            return way[::-1]
        if d > far[r, c]:
            continue
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                p, q = r + dr, c + dc
                if not (0 <= p < h and 0 <= q < w):
                    continue
                if not (open_[p + top, q + left] and open_[r + top, q + left] and open_[p + top, c + left]):
                    continue
                n = d + CELL * math.sqrt(dr * dr + dc * dc)
                left_m = CELL * math.hypot(p - r1, q - c1)
                if n < far[p, q] - 1e-9 and n + left_m <= limit:
                    far[p, q], came[p, q] = n, r * w + c
                    heapq.heappush(heap, (n + left_m, n, p, q))
    way.pop()
    return way


def length(way):
    return sum(math.dist(a, b) for a, b in zip(way, way[1:]))


def shortest(surface, a, b, limit):
    """The corners of the shortest way from a to b that a body can walk, or None."""
    if segment_exact(surface, a, b):
        return [a, b]
    # A place between two cells is in both of them.
    if not (segment_exact(surface, a, a) and segment_exact(surface, b, b)):
        return None
    (r0, c0), (r1, c1) = surface.grid.cell(*a), surface.grid.cell(*b)
    cells = _cells(surface.main, r0, c0, r1, c1, limit + 1.0)
    if not cells:
        return None
    points = [a, *(surface.grid.world(*cell) for cell in cells), b]
    way, anchor = [a], 0
    for k in range(1, len(points)):
        if not segment_exact(surface, points[anchor], points[k]):
            assert k > anchor + 1, (a, b)
            anchor = k - 1
            way.append(points[anchor])
    way = [p for p, q in zip(way, [None, *way]) if p != q]
    if way[-1] != b:
        way.append(b)
    return way if length(way) <= limit else None


# --------------------------------------------------------------------------- #
# The graph
# --------------------------------------------------------------------------- #
class Graph:
    """The nodes and links of the city while they are laid."""

    def __init__(self, doc, surface, was):
        self.surface, self.start = surface, doc["reference"]["forecourt"]
        self.nodes = [tuple(p) for p in doc["nodes"]]
        self.edges, self.spare = [], []
        self.people = from_people(surface.grid, surface.main, was)
        # The ways round people that the streets of before had, by their ends, and those of now.
        self.led = {(tuple(way[0]), tuple(way[-1])): way for way in was.get("leaf_ways", ())} if was else {}
        self.leads = {}
        self.at_the_ends_m = 2.5  # so near an end of a way people cannot be kept off

    def way(self, a, b, limit, surface=None, far=None):
        """The corners of the shortest way between two nodes, or None if it is over the limit. If it
        would go over places where people stood, take one that does not. The next bake takes the
        same one again, for then other people stand there."""
        surface, ends = surface or self.surface, (self.nodes[a], self.nodes[b])
        way = shortest(surface, *ends, limit)
        if not way:
            return None
        before = self.led.get(ends)
        if before and all(segment_exact(surface, p, q) for p, q in zip(before, before[1:])):
            way = [tuple(corner) for corner in before]
        elif over_people(surface.grid, self.people, way):
            run = length(way)
            way = self.out_in_the_street(surface, ends, limit, far or max(run + FURTHER_M, run * FURTHER)) or way
        else:
            return way
        self.leads[ends] = way
        return way

    def out_in_the_street(self, surface, ends, limit, far):
        """The corners of a short way, or None if it is over the limit. One that keeps off the places
        where people stand may be as long as `far`. It is looked for a cell from the walls, or it
        would have a corner at every step along one that is not straight in the grid."""
        near = door_props.round_about(surface.grid, ends, self.at_the_ends_m)
        off, close = (self.people > away for away in (LOOK_M, PEOPLE_M))
        roomy = ndimage.binary_erosion(surface.main, np.ones((3, 3), bool))
        for look, pull, most in (off & roomy, close, far), (off, close, far), (roomy, True, limit):
            way = shortest(Surface(surface.grid, surface.main & (near | look)), *ends, most)
            if way:
                ground = Surface(surface.grid, surface.main & (near | pull))
                return straight(way, lambda a, b: segment_exact(ground, a, b))
        return None

    def lay(self, a, b, way, inner=(), join=False, use_all=False):
        """Link two nodes along a way, with the inner nodes or spare ones on it. If it is to join the
        others it takes the nodes that lie on it already, and if it is to `use_all` of the inner ones
        it has shorter steps, so that none is left to be put elsewhere."""
        inner, at = list(inner), a
        runs = [math.dist(p, q) for p, q in zip(way, way[1:])]
        parts = [max(1, math.ceil((run - 1e-7) / LANE_M)) for run in runs]
        while use_all and sum(parts) <= len(inner):
            k = max(range(len(parts)), key=lambda k: runs[k] / parts[k])
            parts[k] += 1
        here, known = {}, set()
        if join:
            known = {frozenset(edge[:2]) for edge in self.edges}
            here = {self.nodes[n]: n for n in sorted({n for pair in known for n in pair}, reverse=True)}
        for k, (p, q) in enumerate(zip(way, way[1:])):
            steps = parts[k]
            for step in range(1, steps + 1):
                n = b
                if k + 2 < len(way) or step < steps:
                    point = tuple(round(u + (v - u) * step / steps, 8) for u, v in zip(p, q))
                    if point in here:
                        n = here[point]
                    elif inner or self.spare:
                        n = inner.pop(0) if inner else heapq.heappop(self.spare)
                        self.nodes[n] = point
                    else:
                        n = len(self.nodes)
                        self.nodes.append(point)
                if n != at and frozenset((at, n)) not in known:
                    self.edges.append((at, n))
                at = n
        for n in inner:
            heapq.heappush(self.spare, n)

    def move_off(self, n):
        """Take a node to the nearest open cell on its own side of the walls."""
        x, z = self.nodes[n]
        r, c = self.surface.grid.cell(x, z)
        r0, c0 = max(0, r - 12), max(0, c - 12)
        cells = np.argwhere(self.surface.main[r0:r + 13, c0:c + 13]) + (r0, c0)
        places = {self.surface.grid.world(*cell) for cell in cells} - set(self.nodes)
        places = sorted((math.dist((x, z), p), p) for p in places)
        ways = self.surface.ways
        place = next((p for _, p in places if not any(between(way, x, z, *p) for way in ways)), None)
        if place:
            self.nodes[n] = place
        return place is not None


def lay_again(doc, graph):
    """The links of the level city that the ground lets be."""
    roofs = json.loads((WORLD / "shelters.json").read_text())["shelters"]
    pinned = {d["node"] for d in doc["places"] + doc["sites"] + doc["doors"]} | {graph.start}
    pinned |= {roof["route_node"] for roof in roofs}
    pinned |= {ward["node"] for ward in json.loads((WORLD / "places.json").read_text())["wards"]}
    is_open = lambda n: segment_exact(graph.surface, graph.nodes[n], graph.nodes[n])
    kept, broken, moved = [], [], {}
    for n in range(doc["endpoint_nodes"]):
        if not is_open(n):
            old = graph.nodes[n]
            if graph.move_off(n):
                moved[n] = math.dist(old, graph.nodes[n])
    for chain in chains(doc):
        whole = all(segment_exact(graph.surface, graph.nodes[a], graph.nodes[b]) for a, b in zip(chain, chain[1:]))
        (kept if whole else broken).append(chain)
    for chain in kept:
        graph.edges += zip(chain, chain[1:])
    taken = []
    for a, *inner, b in broken:
        run = length([doc["nodes"][n] for n in (a, *inner, b)])
        way = graph.way(a, b, run + AGAIN_M) if is_open(a) and is_open(b) else None
        if way:
            graph.lay(a, b, way, inner)
        else:
            taken.append((a, b))
            for n in inner:
                heapq.heappush(graph.spare, n)
    log(f"links: {len(kept)} as they were, {len(broken) - len(taken)} laid again, {len(taken)} taken out")
    log(f"nodes moved off a wall: {len(moved)}, at most {max(moved.values(), default=0):.2f} m")
    return pinned


def pinned_nodes(doc, graph):
    """The nodes that something else than the streets has the number of."""
    roofs = json.loads((WORLD / "shelters.json").read_text())["shelters"]
    pinned = {d["node"] for d in doc["places"] + doc["sites"] + doc["doors"]} | {graph.start}
    pinned |= {roof["route_node"] for roof in roofs}
    return pinned | {ward["node"] for ward in json.loads((WORLD / "places.json").read_text())["wards"]}


def name_of(n, doc):
    """What a node is there for, and where it is."""
    names = [at.get("name") or at.get("building") for at in doc["doors"] + doc["places"] + doc["sites"] if at["node"] == n]
    return f"{' and '.join(names) or 'node'} {n} at ({doc['nodes'][n][0]:.1f}, {doc['nodes'][n][1]:.1f})"


def stop(nodes, why, doc):
    """End the bake with the names of all that is wrong, if anything is."""
    if nodes:
        raise SystemExit(f"{why} {'; '.join(name_of(n, doc) for n in sorted(nodes))}")


def lay_shut(doc, surface, outside):
    """Something new stands in the way, and nothing is gone. Lay again what it shuts of the streets,
    from the last node before it to the first after it where one can go round, and leave all the rest
    as it lies: every other link, and every number. `outside` is the ground without the rooms."""
    graph = Graph(doc, surface, doc)
    graph.at_the_ends_m = 0.6
    pinned = pinned_nodes(doc, graph)
    clear = lambda a, b: segment_exact(surface, graph.nodes[a], graph.nodes[b])
    ends = {n for chain in chains(doc, fixed=pinned) for n in (chain[0], chain[-1])}
    stop([n for n in pinned if not clear(n, n)], "something shuts", doc)
    moved = [n for n in sorted(ends) if not clear(n, n) and graph.move_off(n)]

    def way(chain, i, j, more=0.0):
        run = length([doc["nodes"][n] for n in chain[i : j + 1]])
        ends, limit = (chain[i], chain[j]), max(run * ABOUT + ABOUT_M, run + more)
        if not all(clear(n, n) for n in ends):
            return None
        return graph.way(*ends, limit, outside, limit) or graph.way(*ends, limit, None, limit)

    def round_it(chain):
        """The stretches of a chain that are laid again, or None if there is no way."""
        end, low, spans = len(chain) - 1, 0, []
        while True:
            shut = next((k for k in range(low, end) if not clear(chain[k], chain[k + 1])), None)
            if shut is None:
                return spans
            i, j = shut, shut + 1
            found = way(chain, i, j)
            while not found and (i, j) != (low, end):
                i, j = max(i - 1, low), min(j + 1, end)
                found = way(chain, i, j)
            if not found:
                found = way(chain, 0, end, AGAIN_M)
                return [(0, end, found)] if found else None
            spans.append((i, j, found))
            low = j

    whole = again = 0
    taken = []
    for chain in chains(doc, fixed=pinned):
        spans = round_it(chain)
        if spans is None:
            taken.append(chain)
            for n in chain[1:-1]:
                heapq.heappush(graph.spare, n)
            continue
        at = 0
        for i, j, found in (*spans, (len(chain) - 1, None, None)):
            graph.edges += zip(chain[at:i], chain[at + 1 : i + 1])
            if found:
                graph.lay(chain[i], chain[j], found, chain[i + 1 : j], use_all=True)
                at = j
        whole += not spans
        again += len(spans)
    log(f"links: {whole} as they were, {again} places where something is gone round, {len(taken)} taken out")
    log(f"nodes moved off what shuts them: {len(moved)}")
    # A door behind a new fence can have a long way to its gate.
    while True:
        there = Links(graph.nodes, graph.edges).reached(graph.start)
        n = min(pinned - there, default=None)
        if n is None:
            break
        near = sorted(there, key=lambda m: (math.dist(graph.nodes[m], graph.nodes[n]), m))[:24]
        ways = [(length(found), m, found) for m in near if (found := graph.way(m, n, LED_M))]
        if not ways:
            stop([n], f"no way of {LED_M:.0f} m leads to", doc)
        run, m, found = min(ways)
        graph.lay(m, n, found)
        log(f"  led to the streets anew, by {run:.0f} m: {name_of(n, doc)}")
    kept = doc.get("kept_ways", [])
    use_up(graph, lay_lost(doc, graph, pinned, outside, doc))
    doc["kept_ways"] = kept + doc["kept_ways"]
    return graph


def as_before(doc, graph, width):
    """The links for the file: those that were there in the order that they had, and then the new."""
    now = {frozenset(edge) for edge in graph.edges}
    same = [(a, b) for a, b, _ in doc["edges"] if frozenset((a, b)) in now]
    new = sorted((min(edge), max(edge)) for edge in now - {frozenset(edge) for edge in same})
    return [[a, b, width(graph.nodes[a], graph.nodes[b])] for a, b in same + new]


def past_the_rooms(plan, streets):
    """The streets without what lies within the walls of a room."""
    grid, within = streets.grid, Image.new("L", (streets.grid.w, streets.grid.h), 0)
    for house in plan["buildings"]:
        if house["id"] in ROOMS:
            ImageDraw.Draw(within).polygon([grid.to_px(p) for p in house["polygon"]], fill=1)
    return Surface(grid, streets.main & (np.array(within) == 0))


def mend(doc, graph, pinned, steps, surface, was):
    """Add links over the surface where the graph sends people a long way round: where a
    wall took a link out, and where the graph of the level city has a gap of its own."""
    now = Links(graph.nodes, graph.edges)
    loose = [n for n in range(doc["endpoint_nodes"]) if not now.near[n]]
    linked = sorted(n for n in {*now.near, *(n for n in loose if n in pinned)} if now.near[n] or n in pinned)
    far, whose = _spread(surface.main, np.array([surface.grid.cell(*graph.nodes[n]) for n in linked]))
    pairs = {}
    for axis in 0, 1:
        a, b = beside(axis)
        meet = (whose[a] >= 0) & (whose[b] >= 0) & (whose[a] != whose[b])
        some = (whose[a][meet], whose[b][meet], (far[a] + far[b])[meet], steps[a][meet])
        for p, q, run, stair in zip(*(v.tolist() for v in some)):
            key = (min(p, q), max(p, q), stair)
            pairs[key] = min(run + CELL, pairs.get(key, math.inf))
    count = runs = 0
    node = {tuple(p): n for n, p in enumerate(doc["nodes"])}
    for points in KEPT:
        for point in points:
            if point not in node:
                node[point] = len(graph.nodes)
                graph.nodes.append(point)
        for ends in zip(points, points[1:]):
            p, q = (node[end] for end in ends)
            way = shortest(surface, graph.nodes[p], graph.nodes[q], math.dist(*ends) * 1.2 + 1)
            assert way, f"something shuts the way {ends}"
            now.add(p, q, length(way))
            graph.lay(p, q, way)
    for run, p, q, stair in sorted((run, linked[p], linked[q], stair) for (p, q, stair), run in pairs.items()):
        limit = run + STAIR_SLACK_M if stair else TIMES * run + SLACK_M
        if now.between(p, q, limit) <= limit:
            continue
        way = graph.way(p, q, run * 1.1 + 1, surface)
        assert way, (graph.nodes[p], graph.nodes[q], run)
        now.add(p, q, length(way))
        graph.lay(p, q, way)
        count, runs = count + 1, runs + length(way)
    log(f"links added: {count}, {runs:.0f} m")
    return lay_lost(doc, graph, pinned, surface, was)


def lay_lost(doc, graph, pinned, surface, was):
    """Lay the ways of before that the streets have lost, and tell which nodes nothing leads to."""
    # Out in the street if there is room, and not along the wall where people stand.

    def find(p, q, limit, far, way):
        ends = [graph.nodes[n] for n in (p, q)]
        if way:
            way = [ends[0], *map(tuple, way[1:-1]), ends[1]]
            if all(segment_exact(surface, u, v) for u, v in zip(way, way[1:])):
                return way
        return graph.out_in_the_street(surface, ends, limit, far) or shortest(surface, *ends, limit)

    lay = lambda p, q, way: graph.lay(p, q, way, join=True)
    sees = lambda a, b: segment_exact(surface, a, b)
    doc["kept_ways"] = keep_ways(was, graph.nodes, lambda: graph.edges, graph.start, find, lay, sees, log)

    # A street node that nothing leads to any more is as spare as those between them.
    reached = Links(graph.nodes, graph.edges).reached(graph.start)
    lost = [n for n in range(len(graph.nodes)) if n not in reached]
    assert not pinned & set(lost), [n for n in lost if n in pinned]
    graph.edges = [e for e in graph.edges if e[0] in reached]
    return lost


def see_rooms(graph):
    """A foot of a stair or a post in the street joins the graph in a straight walk to
    one of its nodes. Lay one where a wall took the last of them out of sight."""
    linked = sorted({n for edge in graph.edges for n in edge})
    for room in json.loads((WORLD / "rooms.json").read_text())["nodes"]:
        x, y, z = room["at"]
        if y > 0.99:
            continue
        near = sorted((math.dist((x, z), graph.nodes[n]), n) for n in linked)
        near = [n for away, n in near if away <= 30.0]
        if any(segment_exact(graph.surface, (x, z), graph.nodes[n]) for n in near):
            continue
        ways = [(shortest(graph.surface, graph.nodes[n], (x, z), 30.0), n) for n in near[:16]]
        if not any(way for way, _ in ways):
            raise SystemExit(f"nobody in the streets can come to {room['id']} at ({x:.1f}, {z:.1f})")
        _, *way, n = min((length(way), *way[:-1], n) for way, n in ways if way)
        graph.nodes.append(way[-1])
        graph.lay(n, len(graph.nodes) - 1, way)
        log(f"a node at {way[-1]} for {room['id']}")


def reach_everywhere(graph):
    """Whoever stands off the graph walks to one of the nodes nearest as the crow flies.
    Beside a wall all of those can lie past it, so give such a place a node of its own."""
    grid, main = graph.surface.grid, graph.surface.main
    r, c = (v.ravel() for v in np.mgrid[0:grid.h:2, 0:grid.w:2])
    r, c = r[main[r, c]], c[main[r, c]]
    places = np.stack([grid.x0 + (c + 0.5) * CELL, grid.z0 + (r + 0.5) * CELL], 1)
    added = 0
    while True:
        far, whose = _spread(main, np.array([grid.cell(*p) for p in graph.nodes]))
        _, tried = cKDTree(np.array(graph.nodes)).query(places, TRIED)
        lost = np.zeros((grid.h // 2 + 1, grid.w // 2 + 1), bool)
        lost[r // 2, c // 2] = ~((tried == whose[r, c][:, None]).any(1) & (far[r, c] <= REACH_M))
        parts, count = ndimage.label(lost, np.ones((3, 3)))
        if not count:
            log(f"nodes added where all the nearest lie past a wall: {added}")
            return
        for k in range(1, count + 1):
            cells = np.argwhere(parts == k) * 2
            middle = cells[((cells - cells.mean(0))**2).sum(1).argmin()]
            place, n = grid.world(*middle), int(whose[tuple(middle)])
            graph.nodes.append(place)
            way = graph.way(n, len(graph.nodes) - 1, far[tuple(middle)] * 1.1 + 1)
            graph.lay(n, len(graph.nodes) - 1, way)
            added += 1


def use_up(graph, lost):
    """Put every node that is left over in the middle of a long link, so that no
    walk can begin at a node that leads nowhere."""
    longest = [(-math.dist(graph.nodes[a], graph.nodes[b]), a, b) for a, b in graph.edges]
    heapq.heapify(longest)
    for n in lost:
        run, a, b = heapq.heappop(longest)
        graph.nodes[n] = tuple(round((u + v) / 2, 8) for u, v in zip(graph.nodes[a], graph.nodes[b]))
        for end in a, b:
            heapq.heappush(longest, (run / 2, *sorted((end, n))))
    graph.edges, graph.spare = [(a, b) for _, a, b in longest], []
    if lost:
        log(f"nodes left over, now in the middle of a link: {len(lost)}")


def bake(opened_only=False, shut_only=False):
    plan = json.loads(PLAN_PATH.read_text())
    doc = json.loads((WORLD / "navigation.json").read_text())
    grid = Grid(plan)
    ground = Ground(TERRAIN, SQUARES, CORNER)
    y, rows = lay(grid, heights(ground, grid), shoulders(), on_stones)
    y, steps = lay(grid, y, stairs(), on_stair)
    rows &= ~steps
    solid = footprints(plan)
    level = {nave: build_walkable(plan, grid, nave=nave, footprints=solid) for nave in (False, True)}
    closed, taken, bare = closed_ground(grid, ground, y, rows, steps, level[False])
    # A pair of places meets on a stair if it does so within a stride of one.
    steps = ndimage.distance_transform_edt(~steps) * CELL < 1.0
    forecourt = grid.cell(*doc["nodes"][doc["reference"]["forecourt"]])

    def surface(nave):
        free = level[nave] & ~closed
        parts, _ = ndimage.label(free)
        main = parts == parts[forecourt]
        log(f"open to a body: {main.sum() * CELL**2 / 1e4:.1f} ha, cut off {(free & ~main).sum() * CELL**2:.0f} m2")
        return Surface(grid, main)

    # What stands beside the doors, as in the level city. What a wall took a door from is let be.
    was = json.loads((OUT / "navigation.json").read_text()) if (OUT / "navigation.json").exists() else None
    stood_on = ground_of(OUT / "navigation.bin", grid)
    streets = surface(False)
    kept = door_props.kept(ROOT, grid, stands_of(doc), doc) + list(door_props.by_the_ways(grid, KEPT))
    main, cleared, yielded = door_props.put_out(streets.main, grid, door_props.things(ROOT, True), kept, was, log)
    shut, streets = streets.main & ~main, Surface(grid, main)

    def whole():
        ground = surface(True)
        return Surface(grid, ground.main & ~shut)

    if opened_only:
        raw, hashes = bits(whole())
        doc = json.loads((OUT / "navigation.json").read_text())
        doc["cleared_props"], doc["props_for_homes"] = cleared, yielded
        only_opened((OUT / "navigation.bin").read_bytes(), raw, doc, hashes)
        return files(doc, raw)
    streets.ways = [(*a, *b) for wall in ground.walls for a, b in zip(wall, wall[1:])]
    if (bare & streets.main).any():
        log(f"the ground steps without a wall in {(bare & streets.main).sum()} open cells")
    if shut_only:
        doc = json.loads((OUT / "navigation.json").read_text())
        graph = lay_shut(doc, streets, past_the_rooms(plan, streets))
        pinned = pinned_nodes(doc, graph)
    else:
        graph = Graph(doc, streets, was)
        pinned = lay_again(doc, graph)
        use_up(graph, mend(doc, graph, pinned, steps, past_the_rooms(plan, streets), was))
        doc["laid"] = len(graph.nodes)
    see_rooms(graph)
    reach_everywhere(graph)
    astray = [n for n in pinned if math.dist(graph.nodes[n], doc["nodes"][n]) > 1.3]
    assert not astray, astray

    width = corridor(streets)
    for a, b in graph.edges:
        assert segment_exact(streets, graph.nodes[a], graph.nodes[b]), (a, b)
    raw, hashes = bits(whole())
    doc["cleared_props"], doc["props_for_homes"] = cleared, yielded
    doc["leaf_ways"] = (doc.get("leaf_ways", []) if shut_only else []) + list(graph.leads.values())
    doc["generated_by"] = "scripts/terrain/bake_terrace_navigation.py"
    doc["ground"] = "terraces"
    doc["edges"] = as_before(doc if shut_only else {"edges": []}, graph, width)
    doc["nodes"] = [list(p) for p in graph.nodes]
    doc["grid"]["bitset_file"] = "terraces/navigation.bin"
    doc["grid"].update(hashes)
    doc["resident_places"] = bake_resident_places(plan, streets, doc, ROOT, taken, was, stood_on)
    log(f"houses that have lost their people: {', '.join(without_people(was, doc)) or 'none'}")
    patches = doc["resident_places"]["patches"]
    log(f"{len(doc['nodes'])} nodes, {len(doc['edges'])} edges, {len(patches)} resident patches "
        f"with {sum(p['capacity'] for p in patches)} spots, {len(doc['resident_places']['shelter_spots'])} under roofs")
    return files(doc, raw)


def bits(surface):
    """The ground as it lies in the file, and the two numbers that the streets know it by."""
    raw = np.packbits(surface.main.reshape(-1)).tobytes()
    fnv = 14695981039346656037
    for byte in raw:
        fnv = ((fnv ^ byte) * 1099511628211) & 0xFFFFFFFFFFFFFFFF
    return raw, {"bitset_sha256": hashlib.sha256(raw).hexdigest(), "bitset_fnv1a": fnv}


def files(doc, raw):
    return {"navigation.json": (json.dumps(doc, separators=(",", ":")) + "\n").encode(), "navigation.bin": raw}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--opened-only", action="store_true")
    parser.add_argument("--shut-only", action="store_true")
    options = parser.parse_args()
    made = bake(options.opened_only, options.shut_only)
    if options.check:
        wrong = [name for name, raw in made.items() if (OUT / name).read_bytes() != raw]
        sys.exit(f"not what the script makes: {wrong}" if wrong else 0)
    OUT.mkdir(exist_ok=True)
    for name, raw in made.items():
        (OUT / name).write_bytes(raw)


if __name__ == "__main__":
    main()
