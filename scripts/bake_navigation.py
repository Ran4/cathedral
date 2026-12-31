# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "scipy"]
# ///
"""Bake the Ombreval navigation artifact from the authoritative cadastral plan.

Produces two checked-in files that the sim loads as `&str` / `&[u8]` (exactly
like `areas.json`), never touching the filesystem itself:

    assets/world/navigation.json   the street graph, places, sites and doors
    assets/world/navigation.bin    the walkable bitset (main component only)

The bake is deterministic: no RNG, sorted iteration, quarter-metre grid. Running
it twice on the same plan yields byte-identical output (`bake_is_reproducible`).

The places, homes and shelters hold numbers of these nodes, and the streets of the city
that climbs are made from these. So a node keeps the number that it has in the file that
is written over (`nav_numbers.py`): that file is a source of the bake as well. "After a
change" in scripts/terrain/README.md has the order of the bakes.

    bake_navigation.py --opened-only   when something that stood in the way is gone: the ground alone

People go round the things that stand beside the doors as well, though nothing there stops the
player. Where one of them would shut the way, it is not put out (`door_props.py`).

Design: features/implemented/movement/02_navigation.md. The load-bearing rules:

  * "roads win" is *not* a blind carve. A road cell under a ground-level solid
    stays blocked (you cannot walk through a house); the passages stay open
    because their covering structures — the three bridges and the malt-house —
    are *overhead* (their collider starts at y>=3.8), so their footprints are
    never subtracted. This keeps the walkable surface in agreement with
    `CollisionWorld` at walk height, which `no_walkable_cell_is_solid` proves.
  * A road centreline is a schematic hint, not gospel: several cut straight
    through a solid building (St Maren's, storage bays). Every graph edge is
    therefore validated against the walkable bitset and, where the straight line
    is blocked, re-routed around the obstacle with a windowed grid A*. So every
    edge lies on walkable ground (`graph_matches_bitset`) and the roads remain
    traversable end to end (`roads_are_walkable_end_to_end`).
  * The door on a building is the render's `stable_hash`-chosen edge, but chosen
    only among edges you can actually stand at — midpoint + 0.8 m outward on
    walkable ground — tie-broken by the same hash. The chosen edge index is
    baked so `add_facade_openings` renders the *same* door the sim walks to. A
    door that hangs already stays, while one can still stand before it.
"""

import hashlib
import heapq
import json
import math
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
from scipy.spatial import cKDTree

import door_props
from bake_resident_places import segment_exact
from nav_links import ABOUT, ABOUT_M, FURTHER, FURTHER_M, LOOK_M, PEOPLE_M, Before
from nav_links import from_people, ground_of, keep_ways, over_people

ROOT = Path(__file__).resolve().parent.parent
PLAN_PATH = ROOT / "lore/places/ombreval_buildings.json"
COLLISION_PATH = ROOT / "assets/world/collision_footprints.json"
OUT_JSON = ROOT / "assets/world/navigation.json"
OUT_BIN = ROOT / "assets/world/navigation.bin"

CELL = 0.25            # metres per grid cell
AGENT_RADIUS = 0.35    # matches PLAYER_HALF_SIZE.x in controller.rs
WELD_M = 0.75          # coincident graph vertices within this distance are one
DOOR_STAND_M = 0.8     # how far outside the threshold a person waits at a door
DOOR_MIN_EDGE_M = 3.2  # add_facade_openings skips edges shorter than this
# Two corners of each floor in the Lanthorn that is open to local walks: the runner from
# the west doors to the middle of the nave, and the nave between its piers, short of the
# leaves of the doors. Both end between two cells. `nave_door` in the sim says the same.
NAVE_FLOORS = [((-3.75, 29), (3.75, 81.5)), ((-11.5, 34), (11.5, 71.5))]
FORECOURT_XZ = (0.0, 95.0)  # PLAYER_SPAWN — a guaranteed-walkable reference

# Buildings add_facade_openings (city/mod.rs) renders NO door for, so the bake
# must not emit one either — the sim's door has to be the door the player sees.
#   * named_lanthorn: its cathedral interior is built by scene.rs (CathedralPlugin),
#     not build_city, so its colliders are absent from the collision export and its
#     front doors are baked there too, not by add_facade_openings. Its footprint is
#     subtracted explicitly for street routing. Only the local walking surface
#     extends through the open west doors, after the street graph is fixed.
#   * named_malt_house and the three `use == "bridge"` buildings: overhead scenery.
#     "roads win" leaves the ground *under* them walkable (their collider starts
#     above head height), so choose_door_edge would otherwise bake a door standing
#     on open ground beneath a structure with no threshold the player can see. The
#     malt-house is matched by id (its `use` is "trade", not "bridge"); the bridges
#     by `use`, mirroring add_facade_openings' `use_name == "bridge"` check exactly.
SKIP_DOOR_IDS = {"named_lanthorn", "named_malt_house"}
# Places whose anchor sits deep inside a large footprint (the Lanthorn nave is
# ~44 m from its nearest wall) still resolve to the nearest walkable apron.
PLACE_SNAP_M = 60.0
# Lanes that meet on the ground but that no road draws and no leaf happens to
# walk. Each leaf joins whatever node is nearest when its turn comes, so two
# lanes a few metres apart can otherwise meet only round a block: M8's court
# walls left these two so, and walkers went hundreds of metres about. Each is
# a pair of nodes the graph already has, by position, joined along walkable
# ground after every leaf, so no node before them is renumbered.
LINKS = [
    # Lise Copp's pawnshop, across the square, to the Tallage.
    ((-196.875, 33.125), (-214.625, 63.625)),
    # The pawnshop, round the shop's corner, to the lane by Ferrant's.
    ((-196.875, 33.125), (-177.875, 17.375)),
    # The foot of that lane, to the lane west to the Cut.
    ((-167.125, -16.375), (-176.875, -14.875)),
]
# Ways through what was opened after the plan was drawn, where people pass and do not only have
# business, or where a yard is deeper than people walk off the streets. Each is a row of points
# with nothing between one and the next. An end that is no node yet is led to the nearest one,
# round whatever stands between. A way is left out for as long as something shuts it.
# A room that is a cul-de-sac needs none: people walk thirty metres off the streets on their own.
WAYS = {
    # In at the gate and round the church, to where people walk to the ends of its yard on their own.
    "Saint Maren's churchyard": [(-178.625, -271.875), (-169.125, -271.875), (-159.875, -271.625), (-159.125, -272.875),
                                 (-158.875, -279.375), (-154.875, -285.125)],
    # Under the long roofs of the Draper's Reach, from gable to gable between the posts and the wares.
    "The first cloth hall": [(24.6, 259.1), (44.5, 245.7)],
    "The third cloth hall": [(79.5, 236.4), (100.7, 218.0)],
    "The fifth cloth hall": [(137.5, 205.0), (158.4, 188.0)],
    "The sixth cloth hall": [(161.8, 185.5), (180.8, 172.6)],
    # Into Bellfoot Passage from the square by the mouth of it, round the end of the wall.
    "Bellfoot mouth": [(25.875, -174.125), (33.625, -163.875), (34.375, -162.875), (35.125, -162.875), (35.625, -163.125),
                       (35.875, -167.125)],
    # And from the middle of the square in by the arch, and out by the gate and over the yard behind the
    # tower. Nobody who waits there stands on it (`THROUGH` in src/city/bellfoot_wait/aisles.rs has the same line). The
    # arch comes first: it makes the node between the two, which the gate begins at.
    "Bellfoot arch": [(25.875, -174.125), (31.625, -168.125), (34.875, -168.125), (37.375, -168.375), (35.875, -167.125)],
    "Bellfoot gate": [(37.375, -168.375), (40.375, -168.875), (41.875, -168.875), (68.875, -159.125)],
}
# These end at their last point. Led on from there, the way round the church would come out
# again on the far side, and people would take the church for a street. The one into the passage
# would go straight through the arch, over those who wait there.
CULS_DE_SAC = {"Saint Maren's churchyard", "Bellfoot mouth"}
# These are laid before the places are led to a street, and the place in the passage is led to one
# by them. The rest come after the doors, which keep the ways that they had.
FIRST = {"Bellfoot mouth", "Bellfoot arch"}


def log(msg):
    print(msg, file=sys.stderr)


# --------------------------------------------------------------------------- #
# Geometry helpers
# --------------------------------------------------------------------------- #
def signed_area(poly):
    """Matches plan::signed_area — same winding sign the render's door uses."""
    return 0.5 * sum(a[0] * b[1] - b[0] * a[1]
                     for a, b in zip(poly, poly[1:] + poly[:1]))


def stable_hash(text):
    """FNV-1a, byte-identical to stable_hash in src/city/mod.rs:1949."""
    h = 2166136261
    for byte in text.encode():
        h = ((h ^ byte) * 16777619) & 0xFFFFFFFF
    return h


# --------------------------------------------------------------------------- #
# The walkable surface
# --------------------------------------------------------------------------- #
class Grid:
    cell_m = CELL

    def __init__(self, plan):
        xs = [p[0] for p in plan["wall_polygon_xz"]]
        zs = [p[1] for p in plan["wall_polygon_xz"]]
        margin = 8.0
        self.x0 = min(xs) - margin
        self.z0 = min(zs) - margin
        self.w = int((max(xs) + margin - self.x0) / CELL) + 1
        self.h = int((max(zs) + margin - self.z0) / CELL) + 1

    def to_px(self, p):
        return ((p[0] - self.x0) / CELL, (p[1] - self.z0) / CELL)

    def cell(self, x, z):
        """World -> (row, col). Row indexes z, col indexes x."""
        return (int((z - self.z0) / CELL), int((x - self.x0) / CELL))

    def world(self, row, col):
        """(row, col) -> the world XZ of the cell centre."""
        return (round(self.x0 + (col + 0.5) * CELL, 4),
                round(self.z0 + (row + 0.5) * CELL, 4))

    def in_bounds(self, row, col):
        return 0 <= row < self.h and 0 <= col < self.w


def collision_footprints():
    if not COLLISION_PATH.exists():
        raise SystemExit(
            f"{COLLISION_PATH.relative_to(ROOT)} is missing; regenerate it with\n"
            "  cargo test export_collision_footprints -- --ignored --nocapture"
        )
    return json.loads(COLLISION_PATH.read_text())["footprints"]


def not_exported(terraced):
    """What the places say stands in the streets and yards and the export has not: the crown of a tree
    over the heads of people, and what only the terraced city has. The tests of the places let nobody
    walk there, so people go round it. "thing" in assets/places, with the cities of each as a number."""
    known = {tuple(sorted((round(x, 1), round(z, 1)) for x, z in ring)) for ring in collision_footprints()}
    rings = []
    for table in sorted((ROOT / "assets/places").glob("*.tsv")):
        for row in table.read_text().splitlines():
            word, *told = row.split("\t")
            if word != "thing" or not int(told[1]) & (2 if terraced else 1):
                continue
            ring = [(float(x), float(z)) for x, z in zip(told[4::2], told[5::2])]
            near = {tuple(sorted((round(x + dx, 1), round(z + dz, 1)) for x, z in ring))
                    for dx in (-0.02, 0, 0.02) for dz in (-0.02, 0, 0.02)}
            if not near & known:
                rings.append(ring)
    return rings


def whole_houses(plan):
    """The plan of every house that stands on the ground, in the numbers of the export."""
    solid = (b for b in plan["buildings"] if b["id"] not in SKIP_DOOR_IDS and b.get("use") != "bridge")
    return [[[float(str(np.float32(v))) for v in point] for point in b["polygon"]] for b in solid]


def between_the_rows(footprints, grid):
    """What is thinner than a cell and stands askew can fall between two rows of them, and then people went
    through a fence. No step from cell to cell goes over its middle without one that is within half a cell of it."""
    met = np.zeros((grid.h, grid.w), bool)
    for poly in footprints:
        ring = np.array(poly)
        along = np.roll(ring, -1, 0) - ring
        long = np.hypot(*along.T)
        if len(ring) < 3 or not long.min() > 0:
            continue
        across = (ring @ np.stack([-along[:, 1], along[:, 0]])) / long
        if np.ptp(across, 0).min() >= CELL:
            continue
        low, high = grid.cell(*(ring.min(0) - CELL)), grid.cell(*(ring.max(0) + CELL))
        rows, cols = np.mgrid[max(0, low[0]):min(grid.h, high[0] + 1), max(0, low[1]):min(grid.w, high[1] + 1)]
        at = np.stack([grid.x0 + (cols + .5) * CELL, grid.z0 + (rows + .5) * CELL], -1)
        near = np.full(rows.shape, np.inf)
        for corner, side, m in zip(ring, along, long):
            t = np.clip((at - corner) @ side / m ** 2, 0, 1)
            near = np.minimum(near, np.hypot(*np.moveaxis(at - corner - t[..., None] * side, -1, 0)))
        met[rows[near <= CELL / 2], cols[near <= CELL / 2]] = True
    return met


def build_walkable(plan, grid, *, nave=False, footprints=None):
    """inside_wall minus every collider that stops the player at walking height,
    eroded by the agent radius, reduced to the single main component.

    The obstacle set is the game's own `CollisionWorld`, exported footprint by
    footprint (`assets/world/collision_footprints.json`). Taking the real
    colliders rather than re-deriving them from the plan is what keeps the
    walkable surface an exact complement of what stops the player, wall thickness,
    towers, gatehouses, bridge piers and all — and it makes "roads win" automatic:
    an overhead structure's collider starts above head height, so it is absent
    from the export and the covered way beneath it stays open."""
    if footprints is None:
        footprints = collision_footprints() + not_exported(False)

    img = Image.new("L", (grid.w, grid.h), 0)
    draw = ImageDraw.Draw(img)
    draw.polygon([grid.to_px(p) for p in plan["wall_polygon_xz"]], fill=255)
    for poly in footprints:
        if len(poly) >= 3:
            draw.polygon([grid.to_px(p) for p in poly], fill=0)
    # The cathedral is built by CathedralPlugin, not build_city, so its interior
    # colliders are not in the export; subtract its footprint here.
    lanthorn = next(b for b in plan["buildings"] if b["id"] == "named_lanthorn")
    # scene.rs: the 7.6 m processional runner, down to mid-nave, fits
    # between the leaves of the 10 m west opening at z=80. Preserve any
    # exported obstacles, then erode and flood-fill as for every other walk.
    boxes = [tuple(map(int, (*grid.to_px(a), *grid.to_px(b)))) for a, b in NAVE_FLOORS if nave]
    floors = [img.crop(box) for box in boxes]
    draw.polygon([grid.to_px(p) for p in lanthorn["polygon"]], fill=0)
    for floor, box in zip(floors, boxes):
        img.paste(floor, box)

    free = np.array(img) > 0
    log(f"free (inside wall minus {len(footprints)} collider footprints): "
        f"{free.sum() * CELL * CELL / 1e4:.1f} ha")

    # Distance-transform erosion keeps a cell iff the nearest obstacle is at
    # least the agent radius away — gentler and more accurate than a disc.
    dist = ndimage.distance_transform_edt(free) * CELL
    walk = dist >= AGENT_RADIUS
    walk &= ~between_the_rows(footprints, grid)

    labels, n = ndimage.label(walk)
    sizes = ndimage.sum(walk, labels, range(1, n + 1))
    main_label = int(np.argmax(sizes)) + 1
    main = labels == main_label
    log(f"walkable {walk.sum() * CELL * CELL / 1e4:.1f} ha; "
        f"main component {main.sum() * CELL * CELL / 1e4:.1f} ha "
        f"({100 * main.sum() / walk.sum():.1f}%), {n} components")
    return main


# --------------------------------------------------------------------------- #
# Bitset queries and windowed grid A*
# --------------------------------------------------------------------------- #
class Surface:
    def __init__(self, grid, main):
        self.grid = grid
        self.main = main  # (h, w) bool

    def walkable_cell(self, row, col):
        return self.grid.in_bounds(row, col) and bool(self.main[row, col])

    def walkable_point(self, x, z):
        row, col = self.grid.cell(x, z)
        return self.walkable_cell(row, col)

    def snap(self, x, z, max_r_m=30.0):
        """Nearest walkable cell centre to a world point, ring search outward."""
        row, col = self.grid.cell(x, z)
        if self.walkable_cell(row, col):
            return (row, col)
        best = None
        best_d2 = None
        for rad in range(1, int(max_r_m / CELL) + 1):
            lo_r, hi_r = row - rad, row + rad
            lo_c, hi_c = col - rad, col + rad
            for rr in range(lo_r, hi_r + 1):
                for cc in range(lo_c, hi_c + 1):
                    if abs(rr - row) != rad and abs(cc - col) != rad:
                        continue  # ring perimeter only
                    if self.walkable_cell(rr, cc):
                        d2 = (rr - row) ** 2 + (cc - col) ** 2
                        if best_d2 is None or d2 < best_d2:
                            best_d2, best = d2, (rr, cc)
            if best is not None:
                return best
        return None

    def segment_walkable(self, a_cell, b_cell):
        """Every cell the straight line between the two cell centres passes
        through is walkable, and the line never squeezes diagonally past a
        blocked corner. Sampled at a quarter-cell in *world* space with the same
        floor(point) convention the runtime uses. Rejecting the corner graze is
        what keeps every edge's midpoint on walkable ground under one rule
        (`graph_matches_bitset`) — a lattice-corner midpoint means the line
        clipped a blocked cell's corner, and an agent with radius could not."""
        ax, az = self.grid.world(*a_cell)
        bx, bz = self.grid.world(*b_cell)
        steps = int(math.ceil(math.hypot(bx - ax, bz - az) / (CELL / 4)))
        if steps == 0:
            return self.walkable_point(ax, az)
        prev = None
        for i in range(steps + 1):
            t = i / steps
            row, col = self.grid.cell(ax + (bx - ax) * t, az + (bz - az) * t)
            if not self.walkable_cell(row, col):
                return False
            if prev is not None:
                pr, pc = prev
                if row != pr and col != pc:  # diagonal step: check both shoulders
                    if not (self.walkable_cell(pr, col) and self.walkable_cell(row, pc)):
                        return False
            prev = (row, col)
        return True

    def astar(self, a_cell, b_cell, margin_cells=64):
        """Grid A* confined to the segment's bbox + margin. Returns a cell path
        or None. The bitset is one component, so widening the window always
        eventually succeeds; the margin just keeps the common case cheap."""
        (r0, c0), (r1, c1) = a_cell, b_cell
        for margin in (margin_cells, margin_cells * 4, max(self.grid.h, self.grid.w)):
            lo_r = max(0, min(r0, r1) - margin)
            hi_r = min(self.grid.h - 1, max(r0, r1) + margin)
            lo_c = max(0, min(c0, c1) - margin)
            hi_c = min(self.grid.w - 1, max(c0, c1) + margin)
            path = self._astar_window(a_cell, b_cell, lo_r, hi_r, lo_c, hi_c)
            if path is not None:
                return path
        return None

    def _astar_window(self, a_cell, b_cell, lo_r, hi_r, lo_c, hi_c):
        main = self.main
        SQRT2 = math.sqrt(2)

        def h(r, c):
            return math.hypot(r - b_cell[0], c - b_cell[1])

        open_heap = [(h(*a_cell), 0.0, a_cell)]
        came = {}
        g = {a_cell: 0.0}
        neigh = ((-1, 0, 1.0), (1, 0, 1.0), (0, -1, 1.0), (0, 1, 1.0),
                 (-1, -1, SQRT2), (-1, 1, SQRT2), (1, -1, SQRT2), (1, 1, SQRT2))
        while open_heap:
            _, gc, cur = heapq.heappop(open_heap)
            if cur == b_cell:
                path = [cur]
                while cur in came:
                    cur = came[cur]
                    path.append(cur)
                return path[::-1]
            if gc > g.get(cur, float("inf")):
                continue
            cr, cc = cur
            for dr, dc, cost in neigh:
                nr, nc = cr + dr, cc + dc
                if not (lo_r <= nr <= hi_r and lo_c <= nc <= hi_c):
                    continue
                if not main[nr, nc]:
                    continue
                if dr != 0 and dc != 0 and not (main[cr, nc] and main[nr, cc]):
                    continue  # no corner-cutting through a diagonal pinch
                ng = gc + cost
                if ng < g.get((nr, nc), float("inf")):
                    g[(nr, nc)] = ng
                    came[(nr, nc)] = cur
                    heapq.heappush(open_heap, (ng + h(nr, nc), ng, (nr, nc)))
        return None

    def string_pull(self, cells):
        """Reduce an A* cell path to the fewest waypoints whose straight links
        are all walkable (greedy line-of-sight)."""
        if len(cells) <= 2:
            return list(cells)
        out = [cells[0]]
        anchor = 0
        i = 1
        while i < len(cells):
            if not self.segment_walkable(cells[anchor], cells[i]):
                out.append(cells[i - 1])
                anchor = i - 1
            i += 1
        out.append(cells[-1])
        # drop consecutive duplicates
        pruned = [out[0]]
        for c in out[1:]:
            if c != pruned[-1]:
                pruned.append(c)
        return pruned


# --------------------------------------------------------------------------- #
# The street graph
# --------------------------------------------------------------------------- #
class Graph:
    def __init__(self, surface):
        self.surface = surface
        self.nodes = []                 # list[(x, z)]
        self.node_at = {}               # (row, col) -> node index
        self.adj = {}                   # node -> dict[node] = half_width
        self._kdt = None
        self.people = None              # how far each cell is from where somebody stood
        self.roomy = None               # what of the ground has all the cells round it open
        self.led = {}                   # (leaf, which time it is asked for) -> the way that it had
        self.leads = []                 # and the ways of now, in the order that they were laid
        self.asked = Counter()          # how many times each leaf has been asked for
        self.before = None              # the streets of before

    def add_node_cell(self, cell):
        if cell in self.node_at:
            return self.node_at[cell]
        idx = len(self.nodes)
        self.nodes.append(self.surface.grid.world(*cell))
        self.node_at[cell] = idx
        self.adj[idx] = {}
        return idx

    def add_node_point(self, x, z):
        cell = self.surface.snap(x, z)
        if cell is None:
            return None
        return self.add_node_cell(cell)

    def link(self, a, b, half_width):
        if a == b:
            return
        prev = self.adj[a].get(b)
        hw = half_width if prev is None else max(prev, half_width)
        self.adj[a][b] = hw
        self.adj[b][a] = hw

    def connect_cells(self, a_cell, b_cell, half_width):
        """Add an edge between two cells whose straight link may be blocked; the
        grid A* + string-pull inserts intermediate nodes so every emitted edge
        lies on walkable ground."""
        a = self.add_node_cell(a_cell)
        if self.surface.segment_walkable(a_cell, b_cell):
            b = self.add_node_cell(b_cell)
            self.link(a, b, half_width)
            return b
        path = self.surface.astar(a_cell, b_cell)
        if path is None:
            return None
        waypoints = self.surface.string_pull(path)
        prev = a
        prev_cell = a_cell
        for cell in waypoints[1:]:
            nxt = self.add_node_cell(cell)
            # width narrows to a walkable default on a detour we invented
            self.link(prev, nxt, min(half_width, 0.6))
            prev, prev_cell = nxt, cell
        return prev

    def components(self):
        seen = {}
        comp = 0
        for start in range(len(self.nodes)):
            if start in seen:
                continue
            stack = [start]
            seen[start] = comp
            while stack:
                u = stack.pop()
                for v in self.adj[u]:
                    if v not in seen:
                        seen[v] = comp
                        stack.append(v)
            comp += 1
        return seen, comp

    def kdtree(self):
        if self._kdt is None or self._kdt.n != len(self.nodes):
            self._kdt = cKDTree(np.array(self.nodes))
        return self._kdt

    def nearest_reachable_node(self, x, z, k=12):
        """Nearest existing node whose straight link from (x,z) is walkable."""
        cell = self.surface.snap(x, z)
        if cell is None:
            return None
        tree = self.kdtree()
        k = min(k, len(self.nodes))
        _, idxs = tree.query([x, z], k=k)
        for idx in np.atleast_1d(idxs):
            n_cell = self.surface.grid.cell(*self.nodes[int(idx)])
            if self.surface.segment_walkable(cell, n_cell):
                return int(idx)
        return None

    def attach_leaf(self, x, z, half_width=0.6, max_r_m=30.0):
        """Add a leaf node at (x,z) joined to the graph, routing around any
        obstacle between the leaf and its street. Returns the leaf node index."""
        cell = self.surface.snap(x, z, max_r_m)
        if cell is None:
            return None
        leaf = self.add_node_cell(cell)
        target = self.nearest_reachable_node(*self.nodes[leaf])
        if target is not None and target != leaf:
            self.link(leaf, target, half_width)
            return leaf
        # The way that it had, for as long as nothing shuts it. One and the same cell can be asked
        # for twice, by a place and by a plot.
        clear = lambda way: way and way[-1] in self.node_at and all(map(self.surface.segment_walkable, way, way[1:]))
        way, first = self.led.get((cell, self.asked[cell])), not self.asked[cell]
        self.asked[cell] += 1
        if not clear(way):
            # Else to the nearest node by distance.
            _, idxs = self.kdtree().query(self.nodes[leaf], k=min(24, len(self.nodes)))
            ends = (self.surface.grid.cell(*self.nodes[int(idx)]) for idx in np.atleast_1d(idxs) if int(idx) != leaf)
            way = next(filter(None, (self.way_to(cell, end) for end in ends)), None)
            if way and first and self.before:
                # A file of before this was written down does not say to which node it was led.
                sees = lambda a, b: segment_exact(self.surface, a, b)
                run = sum(map(math.dist, way, way[1:])) * CELL
                had = self.before.way(cell, self.node_at, sees, max(run + FURTHER_M, run * FURTHER))
                way = had if clear(had) else way
        if way:
            self.leads.append(way)
            for a, b in zip(way, way[1:]):
                self.connect_cells(a, b, half_width if len(way) == 2 else min(half_width, 0.6))
        return leaf

    def way_to(self, a_cell, b_cell):
        """The corners of a way to the street, or None. The shortest runs along the walls where one
        cannot go straight. If it goes over places where people stood, take one that does not."""
        if self.surface.segment_walkable(a_cell, b_cell):
            return [a_cell, b_cell]
        shortest = self.surface.astar(a_cell, b_cell)
        if not shortest:
            return None
        way, grid = self.surface.string_pull(shortest), self.surface.grid
        if self.people is None or not over_people(grid, self.people, [grid.world(*cell) for cell in way]):
            return way
        run = length(shortest)
        return self.out_in_the_street(a_cell, b_cell, run * ABOUT + ABOUT_M, max(run + FURTHER_M, run * FURTHER)) or way

    def out_in_the_street(self, a_cell, b_cell, limit, far):
        """The corners of a short way, or None if it is over the limit. One that keeps off the places
        where people stand may be as long as `far`. It is looked for a cell from the walls, or it
        would have a corner at every step along one that is not straight in the grid."""
        grid, main = self.surface.grid, self.surface.main
        near = door_props.round_about(grid, [grid.world(*cell) for cell in (a_cell, b_cell)], 2.5)
        around = round(far / CELL / 2)
        lo, hi = np.minimum(a_cell, b_cell) - around, np.maximum(a_cell, b_cell) + around
        lo, hi = np.maximum(lo, 0), np.minimum(hi, (grid.h - 1, grid.w - 1))
        off, close = (self.people > away for away in (LOOK_M, PEOPLE_M))
        for look, pull, most in (off & self.roomy, close, far), (off, close, far), (self.roomy, True, limit):
            path = Surface(grid, main & (near | look))._astar_window(a_cell, b_cell, lo[0], hi[0], lo[1], hi[1])
            if path and length(path) <= most:
                return Surface(grid, main & (near | pull)).string_pull(path)
        return None


def length(cells):
    return sum(math.dist(a, b) for a, b in zip(cells, cells[1:])) * CELL


def segment_intersections(a0, a1, b0, b1):
    """Interior crossing point of segments a0-a1 and b0-b1, or None."""
    r = (a1[0] - a0[0], a1[1] - a0[1])
    s = (b1[0] - b0[0], b1[1] - b0[1])
    denom = r[0] * s[1] - r[1] * s[0]
    if abs(denom) < 1e-9:
        return None
    qp = (b0[0] - a0[0], b0[1] - a0[1])
    t = (qp[0] * s[1] - qp[1] * s[0]) / denom
    u = (qp[0] * r[1] - qp[1] * r[0]) / denom
    eps = 1e-6
    if eps < t < 1 - eps and eps < u < 1 - eps:
        return (a0[0] + t * r[0], a0[1] + t * r[1])
    return None


def build_graph(plan, surface):
    """Split the 49 road polylines at their geometric crossings, weld coincident
    vertices, snap everything to walkable ground, and emit a validated graph."""
    # 1. Flatten roads into segments carrying their corridor half-width.
    segments = []  # (p, q, half_width)
    for r in plan["roads"]:
        pts = r["points"]
        hw = r["width_m"] / 2.0
        for p, q in zip(pts, pts[1:]):
            segments.append((tuple(p), tuple(q), hw))

    # 2. Cut every segment at crossings with every other segment.
    split_pts = [[] for _ in segments]
    for i in range(len(segments)):
        ai, bi, _ = segments[i]
        for j in range(i + 1, len(segments)):
            aj, bj, _ = segments[j]
            x = segment_intersections(ai, bi, aj, bj)
            if x is not None:
                split_pts[i].append(x)
                split_pts[j].append(x)

    graph = Graph(surface)
    # 3. Emit each sub-segment as a validated (possibly re-routed) edge.
    for i, (a, b, hw) in enumerate(segments):
        chain = [a] + sorted(split_pts[i],
                             key=lambda p: (p[0] - a[0]) ** 2 + (p[1] - a[1]) ** 2) + [b]
        prev_cell = None
        for point in chain:
            cell = surface.snap(*point)
            if cell is None:
                prev_cell = None
                continue
            if prev_cell is not None and cell != prev_cell:
                graph.connect_cells(prev_cell, cell, hw)
            else:
                graph.add_node_cell(cell)
            prev_cell = cell

    # 4. Weld nodes closer than WELD_M by connecting them (union without
    #    collapsing — keeps the graph planar and reproducible).
    if graph.nodes:
        tree = cKDTree(np.array(graph.nodes))
        for a, b in sorted(tree.query_pairs(WELD_M)):
            if surface.segment_walkable(surface.grid.cell(*graph.nodes[a]),
                                        surface.grid.cell(*graph.nodes[b])):
                graph.link(a, b, 0.6)

    # 5. Repair connectivity: bridge any stray component into the main one along
    #    walkable ground. The bitset is a single region, so this always closes.
    _bridge_components(graph, surface)
    return graph


def _bridge_components(graph, surface):
    seen, ncomp = graph.components()
    if ncomp <= 1:
        log(f"street graph: {len(graph.nodes)} nodes, already connected")
        return
    # main = the component with the most nodes
    counts = {}
    for c in seen.values():
        counts[c] = counts.get(c, 0) + 1
    main_comp = max(counts, key=counts.get)
    # Snapshot main-component nodes into a KD-tree; connect_cells will grow the
    # node list, so build the tree once over the originals.
    main_nodes = sorted(n for n, c in seen.items() if c == main_comp)
    main_tree = cKDTree(np.array([graph.nodes[n] for n in main_nodes]))
    members_by_comp = {}
    for n, c in seen.items():
        if c != main_comp:
            members_by_comp.setdefault(c, []).append(n)
    for comp in sorted(members_by_comp):
        members = sorted(members_by_comp[comp])
        best = None
        for m in members:
            d, j = main_tree.query(graph.nodes[m])
            if best is None or d < best[0]:
                best = (d, m, main_nodes[int(j)])
        if best is not None:
            _, m, idx = best
            graph.connect_cells(surface.grid.cell(*graph.nodes[m]),
                                surface.grid.cell(*graph.nodes[idx]), 0.6)
    seen, ncomp = graph.components()
    log(f"street graph: {len(graph.nodes)} nodes after bridging, "
        f"{ncomp} component(s)")


# --------------------------------------------------------------------------- #
# Doors — the render's edge, chosen for reachability
# --------------------------------------------------------------------------- #
def choose_door_edge(building, surface, hangs=None):
    """Return (edge_index, stand_point) for the building's door, or None. The door stays in the
    edge where it `hangs` for as long as one can stand there: the landings of the city that climbs
    were made for it.

    Reproduces add_facade_openings' geometry: only edges >= DOOR_MIN_EDGE_M can
    carry a door, the outward normal follows the polygon winding, and among the
    edges you can actually stand at the choice is stable_hash % len(candidates).
    """
    poly = building["polygon"]
    n = len(poly)
    orientation = 1.0 if signed_area(poly) >= 0 else -1.0
    candidates = []
    for i in range(n):
        a = poly[i]
        b = poly[(i + 1) % n]
        ex, ez = b[0] - a[0], b[1] - a[1]
        length = math.hypot(ex, ez)
        if length < DOOR_MIN_EDGE_M:
            continue
        nx, nz = ez / length, -ex / length
        if orientation < 0:
            nx, nz = -nx, -nz
        mx, mz = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        stand = (mx + DOOR_STAND_M * nx, mz + DOOR_STAND_M * nz)
        if surface.walkable_point(*stand):
            candidates.append((i, stand))
    if not candidates:
        return None
    for candidate in candidates:
        if candidate[0] == hangs:
            return candidate
    pick = stable_hash(building["id"]) % len(candidates)
    return candidates[pick]


# --------------------------------------------------------------------------- #
# Bake
# --------------------------------------------------------------------------- #
def with_things(plan, grid, stands, doc):
    """The ground of the streets with the things beside the doors on it, what they take of it, and
    what the file of the streets has to say of those that had to yield."""
    bare = build_walkable(plan, grid)
    kept = door_props.kept(ROOT, grid, stands, doc) + list(door_props.by_the_ways(grid, WAYS.values()))
    main, cleared, yielded = door_props.put_out(bare, grid, door_props.things(ROOT, False), kept, doc, log)
    return main, bare & ~main, {"cleared_props": cleared, "props_for_homes": yielded}


def stands_of(doc):
    """Where one stands before every door of an earlier bake."""
    return [doc["nodes"][door["node"]] for door in doc["doors"]]


def walkable_bitset(plan, grid, shut):
    """Local walks can use the aisle. Keep street widths, named places
    (including the outside congregation), graph indices and spots on the
    original street surface, so no through route or saved index moves."""
    main = build_walkable(plan, grid, nave=True) & ~shut
    raw = np.packbits(main.reshape(-1)).tobytes()  # row-major, MSB first
    # A non-cryptographic FNV-1a the sim suite can recompute with no dependency.
    fnv = 14695981039346656037
    for byte in raw:
        fnv = ((fnv ^ byte) * 1099511628211) & 0xFFFFFFFFFFFFFFFF
    return raw, {"bitset_sha256": hashlib.sha256(raw).hexdigest(), "bitset_fnv1a": fnv}


def only_opened(old, raw, doc, hashes):
    """Something that stood in the way is gone. Every street, door and place of before is as good
    as it was, so this changes nothing but the ground: no number gets another place, and the saves
    still load. Where a cell has shut, or the old ground is not that of the file, it stops."""
    if hashlib.sha256(old).hexdigest() != doc["grid"]["bitset_sha256"]:
        raise SystemExit("the ground is not that of the streets; run the full bake")
    was, now = (np.unpackbits(np.frombuffer(b, np.uint8), count=doc["grid"]["bitset_bits"]) for b in (old, raw))
    if (was > now).any():
        raise SystemExit(f"{(was > now).sum()} cells have shut; run the full bake")
    row, col = np.divmod(np.flatnonzero(now > was), doc["grid"]["w"])
    tens = {(int(x), int(z)) for x, z in zip((doc["grid"]["x0"] + col * CELL) // 10 * 10,
                                            (doc["grid"]["z0"] + row * CELL) // 10 * 10)}
    log(f"opened: {len(row)} cells, {len(row) * CELL**2:.0f} m2, in the tens of metres from {sorted(tens)}")
    doc["grid"].update(hashes)


def bake():
    plan = json.loads(PLAN_PATH.read_text())
    grid = Grid(plan)
    log(f"grid {grid.w} x {grid.h} = {grid.w * grid.h / 1e6:.1f}M cells @ {CELL} m")

    if "--opened-only" in sys.argv:
        doc = json.loads(OUT_JSON.read_text())
        _, shut, told = with_things(plan, grid, stands_of(doc), doc)
        doc.update(told)
        raw, hashes = walkable_bitset(plan, grid, shut)
        only_opened(OUT_BIN.read_bytes(), raw, doc, hashes)
        OUT_BIN.write_bytes(raw)
        OUT_JSON.write_text(json.dumps(doc, separators=(",", ":")) + "\n")
        return

    if "--nave-only" in sys.argv:
        # Reproduce just the final surface when no street geometry changed.
        doc = json.loads(OUT_JSON.read_text())
        streets, shut, _ = with_things(plan, grid, stands_of(doc), doc)
        raw, hashes = walkable_bitset(plan, grid, shut)
        old = OUT_BIN.read_bytes()
        new, was = (np.unpackbits(np.frombuffer(b, np.uint8), count=grid.w * grid.h) for b in (raw, old))
        streets = streets.reshape(-1)
        nave = (new > 0) & ~streets
        if ((was > 0) & ~nave != streets).any() or hashlib.sha256(old).hexdigest() != doc["grid"]["bitset_sha256"]:
            raise SystemExit("Street surface changed; run the full navigation bake")
        doc["grid"].update(hashes)
        OUT_BIN.write_bytes(raw)
        OUT_JSON.write_text(json.dumps(doc, separators=(",", ":")) + "\n")
        return

    if "--resident-places-only" in sys.argv or "--route-clearance-only" in sys.argv:
        # Add/rebuild optional resident metadata without changing street graph,
        # widths or bitset. The full bake below emits the same metadata.
        doc = json.loads(OUT_JSON.read_text())
        main, _, _ = with_things(plan, grid, stands_of(doc), doc)
        if "--route-clearance-only" in sys.argv:
            from bake_route_clearance import refine_routes
            measurements = refine_routes(Surface(grid, main), doc)
            if '--route-report' in sys.argv:
                index = sys.argv.index('--route-report') + 1
                if index >= len(sys.argv):
                    raise SystemExit('--route-report needs an output path')
                Path(sys.argv[index]).write_text(json.dumps(measurements, indent=2) + '\n')
            log(f"route clearance: {measurements['edges']} edges, {len(measurements['repaired_edges'])} repairs")
        from bake_resident_places import bake_resident_places
        doc["resident_places"] = bake_resident_places(plan, Surface(grid, main), doc, ROOT, old=dict(doc))
        OUT_JSON.write_text(json.dumps(doc, separators=(",", ":")) + "\n")
        patches = doc["resident_places"]["patches"]
        log(f"resident places: {len(patches)} patches, {sum(p['capacity'] for p in patches)} spots")
        return

    # A door is chosen before anything stands beside it, for that stands where the door is.
    old = json.loads(OUT_JSON.read_text()) if OUT_JSON.exists() else None
    stood_on = ground_of(OUT_BIN, grid)
    hang = {d["building"]: d["edge"] for d in old["doors"]} if old else {}
    bare = Surface(grid, build_walkable(plan, grid))
    chosen = {}
    for b in sorted(plan["buildings"], key=lambda b: b["id"]):
        if b["id"] in SKIP_DOOR_IDS or b.get("use") == "bridge":
            continue  # renderer draws no door here (Lanthorn, malt-house, bridges)
        chosen[b["id"]] = choose_door_edge(b, bare, hang.get(b["id"]))
    main, shut_by_things, told = with_things(plan, grid, [c[1] for c in chosen.values() if c], old)
    surface = Surface(grid, main)

    # The roads of the plan keep out of the houses, also where one has a room that is open: a road
    # drawn across Saint Maren's would go in at the gate of its yard, and out again. What leads
    # through a house is in `WAYS`.
    streets = build_walkable(plan, grid, footprints=collision_footprints() + not_exported(False) + whole_houses(plan))
    streets = door_props.largest(streets & main)
    graph = build_graph(plan, Surface(grid, streets))
    graph.surface = surface
    graph.people = from_people(grid, main, old)
    graph.roomy = ndimage.binary_erosion(main, np.ones((3, 3), bool))
    graph.before = Before(old, grid) if old else None
    times = Counter()
    for way in old.get("leaf_ways", ()) if old else ():
        way = [grid.cell(*corner) for corner in way]
        graph.led[way[0], times[way[0]]] = way
        times[way[0]] += 1

    # A place stays where it was for as long as one can stand there, also when ground is opened
    # nearer to the middle of it. Whoever goes to the church stands before it and not among the
    # graves of its yard, and the saves hold the points where people work, wait and are held.
    stood = {(kind, p["name"]): old["nodes"][p["node"]]
             for kind in ("places", "sites") for p in (old[kind] if old else ())}

    def stays(kind, name, anchor):
        at = stood.get((kind, name))
        return at if at and surface.walkable_point(*at) else anchor

    shut = []

    def lay_ways(names):
        for name, way in WAYS.items():
            if name not in names:
                continue
            cells = [grid.cell(*point) for point in way]
            stretches = list(zip(cells, cells[1:]))
            if not all(surface.segment_walkable(*stretch) for stretch in stretches):
                shut.append(name)
                continue
            for end in cells[:1] if name in CULS_DE_SAC else (cells[0], cells[-1]):
                if end not in graph.node_at:
                    graph.attach_leaf(*grid.world(*end))
                assert graph.adj[graph.node_at[end]], f"{name} is led to no street"
            for stretch in stretches:
                graph.connect_cells(*stretch, 0.6)

    lay_ways(FIRST)
    led = {WAYS[name][-1] for name in FIRST - set(shut)}

    # Places — the 69 named_place_index anchors, snapped to walkable ground.
    places = []
    unreachable = []
    for p in sorted(plan["named_place_index"], key=lambda p: p["number"]):
        at = stays("places", p["name"], p["anchor"])
        if tuple(at) in led:
            node = graph.node_at[grid.cell(*at)]
        else:
            node = graph.attach_leaf(*at, max_r_m=PLACE_SNAP_M)
        if node is None:
            unreachable.append(p["name"])
            continue
        places.append({"name": p["name"], "node": node, "kind": p["kind"]})
    if unreachable:
        log(f"WARNING: {len(unreachable)} places did not snap: {unreachable}")

    # Sites — polygons; attach their centroid (free movement inside is M2+).
    sites = []
    for s in sorted(plan["sites"], key=lambda s: s["id"]):
        cx = sum(p[0] for p in s["polygon"]) / len(s["polygon"])
        cz = sum(p[1] for p in s["polygon"]) / len(s["polygon"])
        node = graph.attach_leaf(*stays("sites", s["name"], (cx, cz)), max_r_m=PLACE_SNAP_M)
        if node is not None:
            sites.append({"id": s["id"], "name": s["name"], "node": node})

    # Doors — one per building that has a reachable, render-eligible edge.
    doors = []
    door_far = 0
    for building, choice in chosen.items():
        if choice is None:
            door_far += 1
            continue
        edge_index, stand = choice
        node = graph.attach_leaf(*stand)
        if node is None:
            door_far += 1
            continue
        doors.append({"building": building, "edge": edge_index, "node": node})
    log(f"doors: {len(doors)} reachable, {door_far} with no stand-able edge")

    forecourt = graph.attach_leaf(*FORECOURT_XZ)

    for ends in LINKS:
        if not all(main[grid.cell(*end)] for end in ends):
            log(f"a link left out, for something shuts an end of it: {ends}")
            continue
        for end in ends:
            if grid.cell(*end) not in graph.node_at:
                graph.attach_leaf(*end)
        a, b = (graph.node_at[grid.cell(*end)] for end in ends)
        assert all(graph.nodes[n] == end for n, end in zip((a, b), ends)), ends
        graph.connect_cells(grid.cell(*graph.nodes[a]), grid.cell(*graph.nodes[b]), 0.6)

    lay_ways(set(WAYS) - FIRST)
    if shut:
        log(f"ways left out, for something shuts them: {', '.join(shut)}")


    def find(p, q, limit, far, way):
        ends = [graph.nodes[n] for n in (p, q)]
        if way:
            way = [ends[0], *map(tuple, way[1:-1]), ends[1]]
            if all(surface.segment_walkable(grid.cell(*u), grid.cell(*v)) for u, v in zip(way, way[1:])):
                return way
        a, b = (grid.cell(*end) for end in ends)
        # Out in the street if there is room, and not along the wall where people stand.
        cells = graph.out_in_the_street(a, b, limit, far)
        if not cells:
            path = surface.astar(a, b)
            cells = surface.string_pull(path) if path and length(path) <= limit else ()
        return [grid.world(*cell) for cell in cells]

    def lay(p, q, way):
        for u, v in zip(way, way[1:]):
            graph.connect_cells(grid.cell(*u), grid.cell(*v), 0.6)

    edges = lambda: ((a, b) for a in graph.adj for b in graph.adj[a])
    sees = lambda a, b: surface.segment_walkable(grid.cell(*a), grid.cell(*b))
    kept_ways = keep_ways(old, graph.nodes, edges, forecourt, find, lay, sees, log)

    # self-check: every emitted edge must lie on walkable ground
    if "--check" in sys.argv:
        seg_bad = 0
        mid_bad = 0
        for a in graph.adj:
            for b in graph.adj[a]:
                if a >= b:
                    continue
                ac = grid.cell(*graph.nodes[a])
                bc = grid.cell(*graph.nodes[b])
                if not surface.segment_walkable(ac, bc):
                    seg_bad += 1
                mx = (graph.nodes[a][0] + graph.nodes[b][0]) / 2
                mz = (graph.nodes[a][1] + graph.nodes[b][1]) / 2
                if not surface.walkable_point(mx, mz):
                    mid_bad += 1
        log(f"SELF-CHECK: {seg_bad} edges fail segment_walkable, "
            f"{mid_bad} fail midpoint")

    raw, hashes = walkable_bitset(plan, grid, shut_by_things)
    OUT_BIN.write_bytes(raw)

    edges = []
    for a in sorted(graph.adj):
        for b, hw in sorted(graph.adj[a].items()):
            if a < b:
                edges.append([a, b, round(hw, 3)])

    doc = {
        "schema_version": 1,
        "generated_by": "scripts/bake_navigation.py",
        "source_seed": plan["seed"],
        "grid": {
            "x0": round(grid.x0, 4),
            "z0": round(grid.z0, 4),
            "cell_m": CELL,
            "w": grid.w,
            "h": grid.h,
            "agent_radius_m": AGENT_RADIUS,
            "bitset_file": "navigation.bin",
            "bitset_bits": grid.w * grid.h,
            **hashes,
        },
        "nodes": [[round(x, 4), round(z, 4)] for x, z in graph.nodes],
        "edges": edges,
        "places": places,
        "sites": sites,
        "doors": doors,
        "reference": {"forecourt": forecourt},
        **told,
        "kept_ways": kept_ways,
        "leaf_ways": [[grid.world(*cell) for cell in way] for way in graph.leads],
    }
    from bake_route_clearance import refine_routes
    refine_routes(surface, doc)
    from bake_resident_places import bake_resident_places, without_people
    doc["resident_places"] = bake_resident_places(plan, surface, doc, ROOT, old=old, before=stood_on)
    patches = doc["resident_places"]["patches"]
    log(f"resident places: {len(patches)} patches, {sum(p['capacity'] for p in patches)} spots")
    log(f"houses that have lost their people: {', '.join(without_people(old, doc)) or 'none'}")
    if old:
        from nav_numbers import keep_numbers, moved
        keep_numbers(doc, old)
        log(f"numbers with another place than before: {len(moved(old, doc))}")
    OUT_JSON.write_text(json.dumps(doc, separators=(",", ":"), sort_keys=False) + "\n")
    log(f"wrote {OUT_JSON.relative_to(ROOT)} "
        f"({len(graph.nodes)} nodes, {len(edges)} edges, {len(places)} places, "
        f"{len(sites)} sites, {len(doors)} doors)")
    log(f"wrote {OUT_BIN.relative_to(ROOT)} ({len(raw)} bytes, sha {hashes['bitset_sha256'][:12]})")


if __name__ == "__main__":
    bake()
