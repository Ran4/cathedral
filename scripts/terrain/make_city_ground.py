# /// script
# requires-python = ">=3.10"
# dependencies = ["numpy>=1.21", "scipy>=1.8"]
# ///
"""Make the ground of the terraced city from its design, or check what is there.

    make_city_ground.py DESIGN            write city.bin, edges.tsv, walls.tsv and readings.tsv
    make_city_ground.py DESIGN --check    compare the four files with the design
    make_city_ground.py DESIGN --stairs   write walls.tsv alone, after a change in stairs.tsv
    make_city_ground.py DESIGN --around=X,Z
                                          find the ground anew near this place alone, after a
                                          small change there, and keep the rest as it is. It
                                          can be given more than once

DESIGN is a directory with terrass-v2d.json (heights in cells of one metre),
murlinjer-v2d.json (the lines of the retaining walls) and utanfor-v2.json (heights
beyond the cells). README.md tells what the made files are.
"""
import argparse
import base64
import itertools
import json
import math
import sys
import zlib
from pathlib import Path

import numpy as np
from scipy import ndimage, sparse
from scipy.sparse.csgraph import connected_components
from scipy.sparse.linalg import splu

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "crates/cathedral-sim/src/terrain"
FIELD, WALLS, BEYOND = "terrass-v2d.json", "murlinjer-v2d.json", "utanfor-v2.json"

# The nets, as in terrain.rs.
NETS, STEP, ORIGIN, COUNT, DATUM_M = 4, 3.0, (-406.0, -504.0), (266, 301), 15.0
# A point takes the net of the nearest cell in sight, at most this far off.
SIGHT_M = 3.6
# How far a wall hides what is past its ends.
PAST_M = 0.75
ROUNDS = 3
# Farther than this from a small change the ground stays the same.
AROUND_M = 12.0
# The head of the great stair before the church, and the level there.
GREAT_STAIR, CHURCH_M = (0.0, 155.6), 30.0
# Controls that stay as they are after a small change: net, x, z and height. The ground
# under a house is of no use to anyone, but there are 28 cm between two houses here, and
# the two nets that meet there came apart.
HELD = ((1, -289.0, -264.0, 3.901), (1, -289.0, -261.0, 3.746))
# Terraces this close must not pull at the same controls.
REACH = 6
BLOCKS, SEAM = (6, 3, 1), 1.0
# A net can follow this slope between two blocks without giving way.
GRADE = 0.3
# A higher step between two cells is a wall.
WALL_M = 0.45
STAIR, HOUSE = 2, 255
# The start of the draw that shares out the nets. Of the first six it leaves the least
# clash with this design.
SEED = 4
# The bank of the river is exactly this high for x up to -400, whatever the net.
# A point there reads these first controls along x and no other.
BANK_M, BANK_KNOTS = 0.355, 4
# A wall leaves this much room beside a stair that goes through it, for the post at
# its end, and no part of a wall is shorter than the second.
POST_M, LEAST_M = 0.31, 0.65
# Every cell with the next one along X, and along Z.
PAIRS = (((slice(None, -1), slice(None)), (slice(1, None), slice(None))),
         ((slice(None), slice(None, -1)), (slice(None), slice(1, None))))


class Design:
    def __init__(self, directory):
        raw = json.loads((directory / FIELD).read_bytes())
        self.lo = (raw["x0"], raw["z0"])
        self.shape = (raw["nx"], raw["nz"])
        unpack = lambda key, kind: np.frombuffer(zlib.decompress(base64.b85decode(raw[key])), kind)
        self.y = unpack("hojd", "<i2").reshape(self.shape) / 1000.0
        kind = unpack("art", "u1").reshape(self.shape)
        self.house, self.stair = kind == HOUSE, kind == STAIR
        # The cathedral has a floor that people walk on. Under every other house the
        # ground is of no use to anyone.
        number, _ = ndimage.label(self.house)
        self.covered = self.house & (number != number[self.cell(0, 0)])
        # Two cells out from a house is where its walls and its door meet the ground.
        self.foot = ndimage.binary_dilation(self.house, iterations=2) & ~self.house
        self.beyond = np.array(json.loads((directory / BEYOND).read_bytes()))
        height = lambda x, z: self.y[self.cell(x, z)]
        walls = json.loads((directory / WALLS).read_bytes())
        # A cell with its middle right on a line is on the higher side of it.
        self.walls = [low_side_left([p[:2] for p in wall["p"]], height) for wall in walls]

    def cell(self, x, z):
        """The nearest cell. Beyond the cells that is one at their edge."""
        i = np.clip(np.floor(np.asarray(x) - self.lo[0]).astype(int), 0, self.shape[0] - 1)
        j = np.clip(np.floor(np.asarray(z) - self.lo[1]).astype(int), 0, self.shape[1] - 1)
        return i, j

    def middles(self):
        i, j = np.indices(self.shape)
        return i.ravel() + self.lo[0] + 0.5, j.ravel() + self.lo[1] + 0.5


def low_side_left(points, height):
    """Turn a wall so that the lower ground is on the left of the way. On a way
    along [ux, uz] that is towards [uz, -ux], as terrain.rs has it."""
    drop = 0.0
    for a, b in zip(points, points[1:]):
        run = math.dist(a, b)
        side = ((b[1] - a[1]) / run, (a[0] - b[0]) / run)
        t = (np.arange(int(run * 2) + 1) + 0.5) / (int(run * 2) + 1)
        x, z = (a[k] + (b[k] - a[k]) * t for k in (0, 1))
        left, right = (height(x + s * side[0], z + s * side[1]) for s in (0.8, -0.8))
        drop += float((right - left).mean()) * run
    return points if drop > 0 else points[::-1]


def ends_of(walls):
    """Every stretch of the walls as ax, az, bx, bz. Here a wall goes on past its two
    ends. It often ends at a house, and there the cells behind the front count too."""
    ends = []
    for wall in walls:
        ways = [np.array([*a, *b]) for a, b in zip(wall, wall[1:])]
        for way, at, away in (ways[0], 0, 1), (ways[-1], 2, -1):
            run = way[2:] - way[:2]
            way[at:at + 2] -= away * PAST_M * run / math.sqrt((run**2).sum())
        ends += ways
    return np.array(ends)


def between(ends, px, pz, qx, qz):
    """Whether a stretch of wall stands between p and q. All may be arrays."""
    ax, az, bx, bz = ends
    turn = lambda ox, oz, x, z, tx, tz: (x - ox) * (tz - oz) - (z - oz) * (tx - ox)
    # A point that is right on a line is on its right, so that nothing slips through.
    return (((turn(ax, az, bx, bz, px, pz) < 0) != (turn(ax, az, bx, bz, qx, qz) < 0))
            & ((turn(px, pz, qx, qz, ax, az) < 0) != (turn(px, pz, qx, qz, bx, bz) < 0)))


def divided(design):
    """For each of PAIRS, the cells that have a wall between them."""
    x, z = (v.reshape(design.shape) for v in design.middles())
    found = [np.zeros(design.y[a].shape, bool) for a, b in PAIRS]
    for way in ends_of(design.walls):
        lo, hi = design.cell(*np.minimum(way[:2], way[2:]) - 1.5), design.cell(*np.maximum(way[:2], way[2:]) + 1.5)
        box = tuple(slice(p, q + 1) for p, q in zip(lo, hi))
        for hit, (a, b) in zip(found, PAIRS):
            part = hit[box]
            here = tuple(slice(None, n) for n in part.shape)
            part |= between(way, x[a][box][here], z[a][box][here], x[b][box][here], z[b][box][here])
    return found


def blocks(design):
    """Number the cells by block. No wall divides a block, and none goes round
    the end of a wall: such a block is cut smaller until it does not."""
    y, size = design.y, np.full(design.shape, BLOCKS[0])
    number = np.arange(y.size).reshape(y.shape)
    i, j = np.indices(y.shape)
    walls = divided(design)
    for smaller in (*BLOCKS[1:], None):
        square = (size * 1000 + i // size) * 1000 + j // size
        ends = [[], []]
        for (a, b), wall in zip(PAIRS, walls):
            joined = (square[a] == square[b]) & ~wall & (abs(y[b] - y[a]) <= WALL_M)
            ends[0].append(number[a][joined])
            ends[1].append(number[b][joined])
        ends = [np.concatenate(e) for e in ends]
        graph = sparse.coo_matrix((np.ones(len(ends[0])), ends), (y.size, y.size))
        count, block = connected_components(graph, directed=False)
        block = block.reshape(y.shape)
        round_an_end = [block[a][(block[a] == block[b]) & wall] for (a, b), wall in zip(PAIRS, walls)]
        size[np.isin(block, np.concatenate(round_an_end))] = smaller or 1
    return count, block


def share_out(design):
    """Give every place one of the nets. A control reaches six metres, so two
    places that are close and far apart in height should not share one. The
    blocks change nets until it is good."""
    y = design.y
    count, block = blocks(design)

    # What is under a house does not count. The ground at its foot does, most of all.
    trust = np.where(design.stair, 0.5, 1.0) * np.where(design.foot, 3, 1) * ~design.house
    clash = sparse.csr_matrix((count, count))
    for i in range(0, REACH + 1):
        for j in range(-REACH, REACH + 1):
            away = math.hypot(i, j)
            if away > REACH or i == 0 and j <= 0:
                continue
            a = (slice(None, -i or None), slice(max(0, -j), min(0, -j) or None))
            b = (slice(i, None), slice(max(0, j), min(0, j) or None))
            part = block[a] != block[b]
            gap = abs(y[a] - y[b])[part] - GRADE * away
            cost = np.maximum(gap, 0) ** 2 * (1 - away / (REACH + 1)) * np.minimum(trust[a], trust[b])[part]
            if away == 1:  # neighbours that agree are better in one net, and those that do not never
                cost = np.where(trust[a][part] * trust[b][part] == 0, 0, np.where(gap < 0, -SEAM, 10 * gap))
            some = cost != 0
            clash = clash + sparse.csr_matrix((cost[some], (block[a][part][some], block[b][part][some])), clash.shape)
    clash = (clash + clash.T).tocsr()

    random = np.random.default_rng(SEED)
    net = random.integers(0, NETS, count)
    near = [(clash.indices[p:q], clash.data[p:q]) for p, q in zip(clash.indptr, clash.indptr[1:])]
    for heat in [*np.geomspace(20, 0.02, 1000), 0, 0, 0]:
        for k, luck in zip(random.permutation(count), random.random((count, NETS))):
            beside, cost = near[k]
            cost = np.bincount(net[beside], cost, NETS)
            # Gumbel's trick draws a net with the chance that its cost gives it.
            net[k] = (cost - heat * -np.log(-np.log(luck))).argmin()
    drawn = sparse.csr_matrix(net[:, None] == np.arange(NETS))
    left = clash.multiply(drawn @ drawn.T)
    print(f"{count} blocks, clash {left.data[left.data > 0].sum() / 2:.0f}")
    # A front cuts through a cell, so that cell goes with the open ground outside.
    net = net[block]
    outside = ndimage.distance_transform_edt(design.house, return_distances=False, return_indices=True)
    net = net[tuple(outside)]
    seen = Seen(design.walls, design.lo, design.shape)
    for i, j in np.argwhere(design.house & ndimage.binary_dilation(~design.house, iterations=2)):
        at = seen.cell(i + design.lo[0] + 0.5, j + design.lo[1] + 0.5, ~design.house)
        net[i, j] = net[at] if at else net[i, j]
    return net


def basis(v, axis):
    u = (np.asarray(v, float) - ORIGIN[axis]) / STEP
    knot = np.floor(u).astype(int)
    t = u - knot
    r = 1 - t
    weights = [r**3 / 6, (3 * t**3 - 6 * t**2 + 4) / 6, (-3 * t**3 + 3 * t**2 + 3 * t + 1) / 6, t**3 / 6]
    return knot[:, None] + np.arange(-1, 3), np.stack(weights, 1)


def stencil(x, z):
    """The sixteen controls of each point in one net, and their weights."""
    (i, a), (j, b) = basis(x, 0), basis(z, 1)
    at = (i[:, :, None] * COUNT[1] + j[:, None, :]).reshape(-1, 16)
    return at, (a[:, :, None] * b[:, None, :]).reshape(-1, 16)


def equations(design, label, trust):
    """What the controls of all nets should fulfil, as a system for least squares.
    Its first rows are the cells. The two nets at a seam must agree along it."""
    size = COUNT[0] * COUNT[1]
    rows, wanted = [], []

    def add(parts, weight, y):
        count = len(y)
        data, column = [], []
        for net, sign, (at, share) in parts:
            data.append((share * (sign * weight)[:, None]).ravel())
            column.append((at + np.asarray(net)[:, None] * size).ravel())
        row = np.tile(np.repeat(np.arange(count), 16), len(parts))
        shape = (count, NETS * size)
        rows.append(sparse.csr_matrix((np.concatenate(data), (row, np.concatenate(column))), shape))
        wanted.append(y * weight)

    x, z = design.middles()
    add([(label.ravel(), 1, stencil(x, z))], trust.ravel(), design.y.ravel())

    bx, bz, by = design.beyond.T
    inside = (bx >= -402.5) & (bx <= 385) & (bz >= -500) & (bz <= 390)
    bx, bz, by = bx[inside], bz[inside], by[inside]
    add([(label[design.cell(bx, bz)], 1, stencil(np.minimum(bx, 384.99), np.minimum(bz, 389.99)))],
        np.full(len(by), 2.0), by)

    number = np.arange(label.size).reshape(label.shape)
    for (a, b), wall in zip(PAIRS, divided(design)):
        seam = (label[a] != label[b]) & ~wall & ~design.covered[a] & ~design.covered[b]
        one, other = number[a][seam], number[b][seam]
        middle = [(v[one] + v[other]) / 2 for v in (x, z)]
        along = [(v[other] - v[one]) / 2 for v in (z, x)]
        for t in (-0.7, 0.0, 0.7):
            here = stencil(*(m + t * s for m, s in zip(middle, along)))
            add([(label[a][seam], 1, here), (label[b][seam], -1, here)], np.full(len(one), 60.0), np.zeros(len(one)))

    bend = lambda n: sparse.diags([1, -2, 1], [0, 1, 2], shape=(n - 2, n))
    stiff = sparse.vstack([sparse.kron(bend(COUNT[0]), sparse.eye(COUNT[1])),
                           sparse.kron(sparse.eye(COUNT[0]), bend(COUNT[1]))])
    rows.append(sparse.block_diag([stiff] * NETS) * 0.05)
    # A net with nothing of its own nearby follows the others.
    pair = sparse.eye(size) * 0.02
    for k in range(NETS):
        other = (k + 1) % NETS
        rows.append(sparse.hstack([pair if n == k else -pair if n == other else pair * 0 for n in range(NETS)]))
    wanted += [np.zeros(r.shape[0]) for r in rows[len(wanted):]]
    return sparse.vstack(rows).tocsr(), np.concatenate(wanted)


def settle(design, label, kept=None, around=()):
    """Fit, then ask again with what is still missing at the foot of the houses. With the
    nets that there are kept, only the controls around some places are found anew."""
    trust = np.where(design.foot & ~design.stair, 3.0, np.where(design.covered, 0.05, 1.0))
    # No net bends from the level of the church into its great stair within a metre. The
    # level is seen, and what lies under the uppermost steps is not.
    x, z = (v.reshape(design.shape) for v in design.middles())
    near = np.hypot(x - GREAT_STAIR[0], z - GREAT_STAIR[1]) < AROUND_M
    church = near & (abs(design.y - CHURCH_M) < 1e-6) & ~design.house & ~design.stair
    trust[church & ndimage.binary_dilation(design.stair, iterations=2)] = 25.0
    # Beside the stones the ground is seen, in a strip along the walls.
    under = ndimage.binary_erosion(design.stair, [[1], [1], [1]])
    trust[under & ndimage.binary_dilation(church, iterations=3)] = 0.02
    trust[near & ~church & ~design.house & ~design.stair] = 4.0
    system, wanted = equations(design, label, trust)
    size = COUNT[0] * COUNT[1]
    found, free = np.zeros(NETS * size), np.ones(NETS * size, bool)
    if kept is not None:
        found = kept / 1000 + DATUM_M
        at = [o + STEP * k for o, k in zip(ORIGIN, np.divmod(np.arange(size), COUNT[1]))]
        free = np.tile(np.any([np.hypot(at[0] - a, at[1] - b) < AROUND_M for a, b in around], 0), NETS)
    held = system @ np.where(free, 0, found)
    part = system.tocsc()[:, np.flatnonzero(free)].tocsr()
    solver = splu((part.T @ part).tocsc(), "MMD_AT_PLUS_A", 0.0, options={"SymmetricMode": True})
    cells, asked = system[:label.size], design.y.copy()
    for _ in range(ROUNDS):
        wanted[:label.size] = (trust * asked).ravel()
        found[free] = solver.solve(part.T @ (wanted - held))
        off = (cells @ found).reshape(design.shape) / trust - design.y
        asked = np.where(design.foot, np.clip(asked - off, design.y - 0.2, design.y + 0.2), asked)
    nets = np.round((found - DATUM_M) * 1000).astype(int)
    nets.reshape(NETS, *COUNT)[:, :BANK_KNOTS] = round((BANK_M - DATUM_M) * 1000)
    return nets


class Seen:
    """Finds the nearest cell whose middle is in sight, past every wall."""

    def __init__(self, walls, lo, shape):
        self.lo, self.shape, self.bins = lo, shape, {}
        for way in ends_of(walls).tolist():
            spans = [range(math.floor((min(p, q) - SIGHT_M) / 8), math.floor((max(p, q) + SIGHT_M) / 8) + 1)
                     for p, q in zip(way[:2], way[2:])]
            for square in itertools.product(*spans):
                self.bins.setdefault(square, []).append(way)

    def cell(self, x, z, allowed=None):
        at = [min(n - 1, max(0, math.floor(v - o))) for v, o, n in zip((x, z), self.lo, self.shape)]
        ways = self.bins.get((math.floor(x / 8), math.floor(z / 8)), ())
        if not ways and allowed is None:
            return tuple(at)
        near = []
        for i, j in itertools.product(*(range(max(0, k - 2), min(n, k + 3)) for k, n in zip(at, self.shape))):
            mx, mz = i + self.lo[0] + 0.5, j + self.lo[1] + 0.5
            near.append(((mx - x)**2 + (mz - z)**2, i, j, mx, mz))
        for _, i, j, mx, mz in sorted(near):
            if (allowed is None or allowed[i, j]) and not any(between(way, x, z, mx, mz) for way in ways):
                return i, j
        return tuple(at) if allowed is None else None


class Ground:
    """The made files, read as terrain.rs reads them."""

    def __init__(self, directory, shape, lo):
        raw = (directory / "city.bin").read_bytes()
        size = NETS * COUNT[0] * COUNT[1] * 2
        self.nets = np.frombuffer(raw[:size], "<i2").reshape(NETS, -1)
        packed = np.frombuffer(raw[size:], "u1").reshape(shape[0], -1)
        self.label = np.stack([packed >> (2 * k) & 3 for k in range(4)], 2).reshape(shape)
        read = lambda name: [[tuple(map(float, p.split(","))) for p in line.split("\t")]
                             for line in (directory / name).read_text().splitlines()[1:]]
        # Where the ground steps, and what is built there: a stair opens a wall.
        self.edges, self.walls = read("edges.tsv"), read("walls.tsv")
        self.seen = Seen(self.edges, lo, shape)

    def net(self, x, z):
        return self.label[self.seen.cell(x, z)]

    def heights(self, points):
        points = np.asarray(points, float)
        nets = np.array([self.net(x, z) for x, z in points.tolist()])
        at, share = stencil(points[:, 0], points[:, 1])
        return (self.nets[nets[:, None], at] * share).sum(1) / 1000 + DATUM_M


def lines(walls):
    rows = ["\t".join(f"{x:g},{z:g}" for x, z in wall) for wall in walls]
    return "\n".join(["x,z of every corner, with the lower ground on the left", *rows]) + "\n"


def stairs():
    """Every stair as its foot, its head, its steps, and how far it goes to the left and to
    the right of the line between the two, at the foot and at the head."""
    rows = [line.split("\t") for line in (OUT / "stairs.tsv").read_text().splitlines()[1:]]
    for row in rows:
        ax, az, bx, bz, steps, *sides = map(float, row[:9])
        yield (ax, az), (bx, bz), steps, sides


def within(limits, p, q):
    """From where to where on the way from p to q it is within all the limits, as shares.
    A limit is how much of either coordinate may add up to how much."""
    enters, leaves = 0.0, 1.0
    for x, z, most in limits:
        s, t = (most - x * a - z * b for a, b in (p, q))
        if s < 0 and t < 0:
            return 1.0, 0.0
        if s < 0:
            enters = max(enters, s / (s - t))
        elif t < 0:
            leaves = min(leaves, s / (s - t))
    return enters, leaves


def opened(walls):
    """The walls without what stands in a stair or on its landing. A stair opens only
    a wall that it goes through or that ends inside it, not one that it follows or that
    ends at its side. A landing has no steps."""
    for foot, head, steps, (left, right, up_left, up_right) in stairs():
        long = math.dist(foot, head)
        way = [(head[k] - foot[k]) / long for k in (0, 1)]
        ax, az = foot
        room, edge = (POST_M, 0.1) if steps == 0 else (0.0, 0.4)
        widens = (up_left - left) / long, (up_right - right) / long
        around = lambda along, side: ((-1, 0, along), (1, 0, long + along),
                                      (widens[0], -1, side - left), (-widens[1], 1, side + right))
        parts = []
        for wall in walls:
            part = [wall[0]]
            for a, b in zip(wall, wall[1:]):
                p, q = ([(x - ax) * way[0] + (z - az) * way[1], (z - az) * way[0] - (x - ax) * way[1]] for x, z in (a, b))
                middle = within(around(-0.1, -edge), p, q)
                follows = steps > 0 and abs(q[0] - p[0]) > 0.7 * math.dist(a, b)
                ends = [end for end, corner in ((p, a), (q, b)) if corner in (wall[0], wall[-1])]
                ends = any(within(around(-0.1, -0.1), end, end)[1] for end in ends)
                enters, leaves = within(around(room, POST_M), p, q)
                if (middle[1] > middle[0] or ends) and not follows:
                    at = [tuple(round(a[k] + (b[k] - a[k]) * share, 3) for k in (0, 1)) for share in (enters, leaves)]
                    parts.append(part + [at[0]] * (enters > 0))
                    part = [at[1]] * (leaves < 1)
                part.append(b)
            parts.append(part)
        walls = []
        for part in parts:
            while len(part) > 1 and min(math.dist(*part[:2]), math.dist(*part[-2:])) < LEAST_M:
                part = part[1:] if math.dist(*part[:2]) < LEAST_M else part[:-1]
            walls += [part] * (len(part) > 1)
    # Two edges are part of another one. There is one wall there.
    ways = [{frozenset(map(tuple, way)) for way in zip(wall, wall[1:])} for wall in walls]
    return [wall for wall, own in zip(walls, ways) if not any(own < other for other in ways)]


def write(design, around):
    if around:
        there = Ground(OUT, design.shape, design.lo)
        label = there.label.astype(int)
        nets = settle(design, label, there.nets.ravel(), around)
        for net, x, z, height in HELD:
            i, j = (round((v - o) / STEP) for v, o in zip((x, z), ORIGIN))
            nets.reshape(NETS, *COUNT)[net, i, j] = round((height - DATUM_M) * 1000)
    else:
        label = share_out(design)
        nets = settle(design, label)
    if abs(nets).max() > 32767:
        sys.exit(f"a control does not fit in sixteen bits: {abs(nets).max()} mm")
    packed = sum(label[:, k::4].astype(np.uint8) << (2 * k) for k in range(4))
    (OUT / "city.bin").write_bytes(nets.astype("<i2").tobytes() + packed.tobytes())
    (OUT / "edges.tsv").write_text(lines(design.walls))


def readings(design, ground):
    """Places for the test in Rust, with the height in the design and the one read
    from the nets: every so many open cells, then below and above every wall."""
    x, z = design.middles()
    points = np.stack([x, z], 1)[np.flatnonzero(~(design.house | design.stair))[::397]].tolist()
    for wall in ground.edges:
        a, b = max(zip(wall, wall[1:]), key=lambda way: math.dist(*way))
        off = 0.3 / math.dist(a, b)
        points += [((a[0] + b[0]) / 2 + s * (b[1] - a[1]), (a[1] + b[1]) / 2 - s * (b[0] - a[0])) for s in (off, -off)]
    points = np.round(points, 3)
    rows = [f"{x:g}\t{z:g}\t{design.y[ground.seen.cell(x, z)]:.3f}\t{y:.4f}"
            for (x, z), y in zip(points.tolist(), ground.heights(points))]
    return "\n".join(["x\tz\tdesign\tread", *rows]) + "\n"


def report(design, ground):
    x, z = design.middles()
    chosen = np.flatnonzero(~(design.house | design.stair))
    off = ground.heights(np.stack([x, z], 1)[chosen]) - design.y.ravel()[chosen]
    size = np.sort(abs(off))
    at = lambda share: size[int(share * (len(size) - 1))]
    past = [100 * (size > limit).mean() for limit in (.05, .15)]
    print(f"open cells {len(size)}: median {at(.5):.3f}, 90 % {at(.9):.3f}, 99 % {at(.99):.3f}, "
          f"largest {size[-1]:.2f} m; above 5 cm {past[0]:.1f} %, above 15 cm {past[1]:.2f} %")
    worst = chosen[np.argsort(-abs(off))[:12]]
    print("largest at", [(float(x[k]), float(z[k])) for k in worst])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("design", type=Path)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--stairs", action="store_true")
    parser.add_argument("--around", action="append", default=[], metavar="X,Z",
                        type=lambda text: tuple(map(float, text.split(","))))
    options = parser.parse_args()
    design = Design(options.design)
    if not options.check and not options.stairs:
        write(design, options.around)
    if not options.check:
        (OUT / "walls.tsv").write_text(lines(opened(design.walls)))
    if options.stairs:
        return
    ground = Ground(OUT, design.shape, design.lo)
    table, wanted = OUT / "readings.tsv", readings(design, ground)
    if not options.check:
        table.write_text(wanted)
    elif (table.read_text() != wanted or (OUT / "edges.tsv").read_text() != lines(design.walls)
          or (OUT / "walls.tsv").read_text() != lines(opened(design.walls))):
        sys.exit("the files are not from this design")
    report(design, ground)


if __name__ == "__main__":
    main()
