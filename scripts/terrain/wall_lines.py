"""Make the lines of the terrace walls ready to build on.

The lines come from heights in cells of one metre, so they have spurs, remnants
of a metre and corners that no mason would lay. `tidy` gives the same walls as
lines that src/city/terrace_wall.rs can build: joined where one wall goes on as
another, with long straight parts, and out to the houses they end at. `take_sides`
then moves the cells that such a straight part has left on its other side.

A line is a list of (x, z) with the lower ground on the left of the way: on a way
along [ux, uz] that is towards [uz, -ux]. Heights are asked once in every cell, in
its middle, and cells lie on whole metres.
"""
import math

import numpy as np

# A higher step between two cells is a wall.
WALL_M = 0.45
# So near a line the ground is the one this far out on the same side of it, as in
# make_city_ground.py. All of a step has to be that near to the line of its wall.
BESIDE_M = 0.8
# The ground beside a new line may be so much higher or lower than at the step.
LEVEL_M = 0.35
# One coping stone. Shorter parts are only kept where nothing else will do.
STONE_M = 1.1
# Two corners closer than this leave no inner side between them.
SHORT_M = 0.65
# An end that stops this far from a house goes on to it.
GAP_M = 1.05
# From here to a house the mason still can get by.
CLEAR_M = 0.6
SQUARE = math.cos(math.radians(91))


def way(a, b):
    run = math.dist(a, b)
    return ((b[0] - a[0]) / run, (b[1] - a[1]) / run)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1]


def length(line):
    return sum(math.dist(a, b) for a, b in zip(line, line[1:]))


def key(point):
    return round(point[0], 2), round(point[1], 2)


def beside(points, a, b):
    """How far points are from a straight part, and on which side: above zero on
    the left, where the lower ground is."""
    a, u = np.asarray(a, float), np.subtract(b, a)
    off = points - a
    t = np.clip(off @ u / (u @ u), 0, 1)
    return np.hypot(*(off - t[:, None] * u).T), off @ np.array([u[1], -u[0]]) / math.hypot(*u)


class Houses:
    def __init__(self, polygons):
        self.rings = [np.asarray(p, float) for p in polygons]
        self.boxes = np.array([[*r.min(0), *r.max(0)] for r in self.rings])

    def near(self, point, reach):
        """The nearest place on a house and how far it is, zero inside one."""
        x, z = point
        lo_x, lo_z, hi_x, hi_z = self.boxes.T
        best = (math.inf, None)
        for k in np.flatnonzero((lo_x - reach <= x) & (x <= hi_x + reach) & (lo_z - reach <= z) & (z <= hi_z + reach)):
            a = self.rings[k]
            u = np.roll(a, -1, 0) - a
            t = np.clip(((point - a) * u).sum(1) / (u * u).sum(1), 0, 1)
            at = a + u * t[:, None]
            away = np.hypot(*(at - point).T)
            i = int(away.argmin())
            found = 0.0 if inside(a, np.array([point]))[0] else float(away[i])
            if found < best[0]:
                best = (found, tuple(at[i]))
        return best

    def hit(self, start, u, reach):
        """How far on from a place outside the houses a way meets one of them."""
        first = math.inf
        for (lo_x, lo_z, hi_x, hi_z), ring in zip(self.boxes, self.rings):
            if not (lo_x - reach <= start[0] <= hi_x + reach and lo_z - reach <= start[1] <= hi_z + reach):
                continue
            for a, b in zip(ring, np.roll(ring, -1, 0)):
                v, off = b - a, a - start
                across = u[0] * v[1] - u[1] * v[0]
                if across == 0:
                    continue
                s = (off[0] * v[1] - off[1] * v[0]) / across
                t = (off[0] * u[1] - off[1] * u[0]) / across
                if -1e-6 <= s < first and -1e-6 <= t <= 1 + 1e-6:
                    first = s
        return first


def inside(ring, points):
    found = np.zeros(len(points), bool)
    x, z = points.T
    for a, b in zip(ring, np.roll(ring, -1, 0)):
        if a[1] != b[1]:
            found ^= ((a[1] > z) != (b[1] > z)) & (x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0])
    return found


class Steps:
    """Every step between two cells that needs a wall: both ends of the edge between
    them and the heights of the lower and the higher one. Those under a house are
    not seen."""

    def __init__(self, lines, houses, height):
        self.height = height
        points = np.array([p for line in lines for p in line])
        lo, hi = np.floor(points.min(0)) - 4, np.ceil(points.max(0)) + 4
        x, z = (np.arange(a, b) + 0.5 for a, b in zip(lo, hi))
        grid = np.stack(np.meshgrid(x, z, indexing="ij"), 2)
        y = height(grid[..., 0], grid[..., 1])
        covered = np.zeros(y.shape, bool)
        for ring in houses.rings:
            i0, j0 = np.maximum(np.floor(ring.min(0) - lo).astype(int), 0)
            i1, j1 = np.maximum(np.ceil(ring.max(0) - lo).astype(int) + 1, 0)
            part = grid[i0:i1, j0:j1]
            if part.size:
                covered[i0:i1, j0:j1] |= inside(ring, part.reshape(-1, 2)).reshape(part.shape[:2])
        ends, levels = [], []
        for a, b, edge in (((slice(None, -1), slice(None)), (slice(1, None), slice(None)), (0, 0.5)),
                           ((slice(None), slice(None, -1)), (slice(None), slice(1, None)), (0.5, 0))):
            wall = (abs(y[a] - y[b]) > WALL_M) & ~(covered[a] | covered[b])
            middle = (grid[a][wall] + grid[b][wall]) / 2
            ends.append(np.stack([middle - edge, middle + edge], 1))
            levels.append(np.sort(np.stack([y[a][wall], y[b][wall]], 1), 1))
        self.ends, self.levels = np.concatenate(ends), np.concatenate(levels)
        self.middles = self.ends.mean(1)
        # A few have no wall in the lines that came. No new line has to have one.
        kept = self.held(lines)
        self.without = self.middles[~kept]
        self.ends, self.levels, self.middles = self.ends[kept], self.levels[kept], self.middles[kept]

    def held_by(self, some, a, b):
        """Which of some steps a straight part stands for."""
        u = way(a, b)
        ends = self.ends[some]
        far = np.maximum(beside(ends[:, 0], a, b)[0], beside(ends[:, 1], a, b)[0])
        t = np.clip((self.middles[some] - a) @ np.array(u), 0, math.dist(a, b))
        foot = np.asarray(a) + t[:, None] * u
        out = np.array([u[1], -u[0]]) * BESIDE_M
        beside_it = np.stack([self.height(*(foot + out).T), self.height(*(foot - out).T)], 1)
        level = abs(beside_it - self.levels[some]).max(1) < LEVEL_M
        return (far < BESIDE_M) & level

    def held(self, lines):
        done = np.zeros(len(self.ends), bool)
        for line in lines:
            for a, b in zip(line, line[1:]):
                lo, hi = np.minimum(a, b) - 1, np.maximum(a, b) + 1
                some = np.flatnonzero(((self.middles >= lo) & (self.middles <= hi)).all(1) & ~done)
                done[some] = self.held_by(some, a, b)
        return done


def nearest(points, lines):
    """For each point the number of the nearest line."""
    away = np.full(len(points), math.inf)
    which = np.full(len(points), -1)
    for number, line in enumerate(lines):
        for a, b in zip(line, line[1:]):
            lo, hi = np.minimum(a, b) - 2, np.maximum(a, b) + 2
            some = np.flatnonzero(((points >= lo) & (points <= hi)).all(1))
            far = beside(points[some], a, b)[0]
            closer = far < away[some]
            away[some[closer]], which[some[closer]] = far[closer], number
    return which


def join(lines):
    """Where two lines meet head to tail they are one. Where three meet, the high
    wall goes on as the one that holds the same upper ground, on its right, and the
    third ends against them. Returns the places where lines still end so."""
    lines = [list(line) for line in lines]
    while True:
        ends = {}
        for number, line in enumerate(lines):
            for end in (0, -1):
                ends.setdefault(key(line[end]), []).append((number, end))
        best = None
        for place, here in ends.items():
            for tail, e in here:
                for head, f in here:
                    if e != -1 or f != 0 or tail == head:
                        continue
                    u, v = way(*lines[tail][-2:]), way(*lines[head][:2])
                    if dot(u, v) < SQUARE:
                        continue
                    # The two that keep to the right lie furthest round to it.
                    turn = math.atan2(u[0] * v[1] - u[1] * v[0], dot(u, v))
                    rank = (len(here), -turn if len(here) > 2 else 0.0)
                    if best is None or rank < best[0]:
                        best = (rank, tail, head)
        if best is None:
            return lines
        _, tail, head = best
        lines[tail] = lines[tail] + lines[head][1:]
        del lines[head]


def without_spikes(line):
    """A line without the places where it goes out and back the same way, as it does
    to touch a house."""
    same = lambda back: len(out) >= back and math.dist(out[-1], out[-back]) < 0.05
    out = []
    for p in line:
        out.append(p)
        while same(2) or same(3):
            del out[-1 if math.dist(out[-1], out[-2]) < 0.05 else -2:]
    return out


def straighten(line, steps, own, houses):
    """The fewest straight parts between corners of the line that still stand for
    its own steps. Short parts and sharp corners cost more than any number of others."""
    line = without_spikes(line)
    count = len(line)
    if count < 3:
        return line
    # The part of the line that each step belongs to.
    away = np.stack([beside(steps.middles[own], a, b)[0] for a, b in zip(line, line[1:])])
    owner = away.argmin(0)
    room = [houses.near(p, 2.0)[0] for p in line]

    def cost(i, j):
        a, b = line[i], line[j]
        run = math.dist(a, b)
        if run < 0.05:
            return None
        if j > i + 1:
            if beside(np.array(line[i + 1:j]), a, b)[0].max() > BESIDE_M:
                return None
            if not steps.held_by(own[(owner >= i) & (owner < j)], a, b).all():
                return None
            least = min(CLEAR_M, *room[i:j + 1])
            for t in np.arange(0.5, run, 0.5) / run:
                spot = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                if houses.near(spot, 1.0)[0] < least - 0.01:
                    return None
        return 1.0 + (20.0 if run < STONE_M else 0.0)

    price = {(i, j): c for i in range(count) for j in range(i + 1, count) if (c := cost(i, j)) is not None}
    best = {}
    for (i, j), c in sorted(price.items(), key=lambda item: item[0][1]):
        if i == 0:
            best[i, j] = (c, None)
            continue
        for h in range(i):
            if (h, i) not in best:
                continue
            bend = dot(way(line[h], line[i]), way(line[i], line[j]))
            total = best[h, i][0] + c + (50.0 if bend < SQUARE else 0.0) + (1.0 - bend) * 0.5
            if (i, j) not in best or total < best[i, j][0]:
                best[i, j] = (total, h)
    last = min((k for k in best if k[1] == count - 1), key=lambda k: best[k][0])
    path = [last[1], last[0]]
    while best[last][1] is not None:
        last = (best[last][1], last[0])
        path.append(last[0])
    return [line[k] for k in reversed(path)]


def drop_spurs(lines, steps):
    """Take out what is no longer than two stones, ends in the open and stands for
    nothing that the other lines do not."""
    lines = list(lines)
    number = 0
    while number < len(lines):
        line = lines[number]
        others = lines[:number] + lines[number + 1:]
        ends = [key(other[end]) for other in others for end in (0, -1)]
        if length(line) < 2 * STONE_M and any(key(line[end]) not in ends for end in (0, -1)):
            middle = np.mean(line, 0)
            own = np.flatnonzero(np.hypot(*(steps.middles - middle).T) < length(line) / 2 + 1)
            left = np.zeros(len(own), bool)
            for a, b in zip(line, line[1:]):
                left |= steps.held_by(own, a, b)
            for a, b in ((a, b) for other in others for a, b in zip(other, other[1:])):
                if left.any() and beside(middle[None], a, b)[0][0] < 4:
                    left &= ~steps.held_by(own, a, b)
            if not left.any():
                lines = others
                continue
        number += 1
    return lines


def fold(lines):
    """No wall turns back on itself in one corner. Two walls meet there instead."""
    out = []
    for line in lines:
        start = 0
        for k in range(1, len(line) - 1):
            if dot(way(line[k - 1], line[k]), way(line[k], line[k + 1])) < SQUARE:
                out.append(line[start:k + 1])
                start = k
        out.append(line[start:])
    return out


def meet(lines):
    """An end that lay on a line before that was straightened goes on to it, or back."""
    lines = [list(line) for line in lines]
    for number, line in enumerate(lines):
        for end in (0, -1):
            here = np.array([line[end]])
            best = (BESIDE_M, None)
            for k, other in enumerate(lines):
                if k == number:
                    continue
                if any(math.dist(line[end], other[e]) < 0.02 for e in (0, -1)):
                    best = (0, None)
                    break
                for a, b in zip(other, other[1:]):
                    away = beside(here, a, b)[0][0]
                    if away < best[0]:
                        best = (away, (a, b))
            if best[1] is None:
                continue
            a, b = best[1]
            next_to = line[1] if end == 0 else line[-2]
            u, v = way(next_to, line[end]), way(a, b)
            across = u[0] * v[1] - u[1] * v[0]
            run = math.dist(next_to, line[end])
            s = ((a[0] - next_to[0]) * v[1] - (a[1] - next_to[1]) * v[0]) / across if abs(across) > 0.4 else -1
            if 0.5 < s and abs(s - run) < 1.5 * BESIDE_M:
                spot = (next_to[0] + u[0] * s, next_to[1] + u[1] * s)
            else:
                t = min(1.0, max(0.0, dot((line[end][0] - a[0], line[end][1] - a[1]), v) / math.dist(a, b)))
                spot = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            if math.dist(spot, next_to) > 0.5:
                line[end] = spot
    return lines


def reach_houses(lines, houses):
    """Ends close to a house go on to its wall: straight on if that is not far, and
    else by the shortest way."""
    lines = [list(line) for line in lines]
    ends = [key(line[end]) for line in lines for end in (0, -1)]
    for line in lines:
        for end in (0, -1):
            away, spot = houses.near(line[end], GAP_M)
            if ends.count(key(line[end])) > 1 or not 0.005 < away <= GAP_M:
                continue
            next_to = line[1] if end == 0 else line[-2]
            u = way(next_to, line[end])
            on = houses.hit(line[end], u, 3.0)
            if on <= 1.5 * away + 0.1:
                spot = (line[end][0] + u[0] * on, line[end][1] + u[1] * on)
            line[end] = spot
    return lines


def lengthen(lines, houses):
    """What still is shorter than a stone grows at its free ends, away from other lines."""
    lines = [list(line) for line in lines]
    ends = [key(line[end]) for line in lines for end in (0, -1)]
    for number, line in enumerate(lines):
        lack = STONE_M + 0.1 - length(line)
        if lack <= 0:
            continue
        others = [part for other in lines[:number] + lines[number + 1:] for part in zip(other, other[1:])]
        free = [end for end in (0, -1) if ends.count(key(line[end])) == 1 and houses.near(line[end], 1.5)[0] > 1.0
                and all(beside(np.array([line[end]]), a, b)[0][0] > lack + 0.1 for a, b in others)]
        if not free:
            continue
        for end in free:
            u = way(line[1], line[0]) if end == 0 else way(line[-2], line[-1])
            line[end] = (line[end][0] + u[0] * lack / len(free), line[end][1] + u[1] * lack / len(free))
    return lines


def bend(line):
    """The sharpest corner of a line, as the cosine of its turn."""
    return min((dot(way(a, b), way(b, c)) for a, b, c in zip(line, line[1:], line[2:])), default=1.0)


def blunt(line, steps):
    """A line without parts that are too short. At an end the corner next to it goes,
    and elsewhere the two corners become one, or either of them goes: what leaves the
    line standing for the same steps if anything does, and else the first."""
    line = list(line)
    k = 0
    while len(line) > 2 and k < len(line) - 1:
        a, b = line[k], line[k + 1]
        if math.dist(a, b) >= SHORT_M:
            k += 1
            continue
        between = [] if k == 0 or k == len(line) - 2 else [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)]
        tries = [line[:k] + between + line[k + 2:]] if between else []
        tries += [line[:k + 1] + line[k + 2:], line[:k] + line[k + 1:]][:: 1 if k < len(line) - 2 else -1]
        near = np.flatnonzero(np.hypot(*(steps.middles - a).T) < 30)
        def held(way_on):
            done = np.zeros(len(near), bool)
            for p, q in zip(way_on, way_on[1:]):
                done |= steps.held_by(near, p, q)
            return done
        now = held(line)
        sharpest = min(SQUARE, bend(line))
        tries = [new for new in tries if min(map(math.dist, new, new[1:])) > 0.05 and bend(new) >= sharpest]
        if not tries:
            k += 1
            continue
        line = min(tries, key=lambda new: (now & ~held(new)).any())
        k = max(k - 1, 0)
    return line


def trim(lines):
    """An end that goes no more than two stones past another line stops at it."""
    lines = [list(line) for line in lines]
    for number, line in enumerate(lines):
        for end in (0, -1):
            on = line if end == 0 else line[::-1]
            gone, cut = 0.0, None
            for k, (a, b) in enumerate(zip(on, on[1:])):
                run, u = math.dist(a, b), way(a, b)
                for other in lines[:number] + lines[number + 1:]:
                    for c, d in zip(other, other[1:]):
                        if min(c[0], d[0]) > max(a[0], b[0]) or max(c[0], d[0]) < min(a[0], b[0]):
                            continue
                        v, off = (d[0] - c[0], d[1] - c[1]), (c[0] - a[0], c[1] - a[1])
                        across = u[0] * v[1] - u[1] * v[0]
                        if abs(across) < 1e-9:
                            continue
                        s, t = (off[0] * v[1] - off[1] * v[0]) / across, (off[0] * u[1] - off[1] * u[0]) / across
                        if 0.02 < s < run - 0.02 and 0 <= t <= 1 and 0.02 < gone + s < 2 * STONE_M:
                            if cut is None or gone + s > cut[0]:
                                cut = (gone + s, k, (a[0] + u[0] * s, a[1] + u[1] * s))
                gone += run
                if gone > 2 * STONE_M:
                    break
            if cut and length(line) - cut[0] > 0.5:
                on = [cut[2]] + on[cut[1] + 1:]
                line = on if end == 0 else on[::-1]
                lines[number] = line
    return lines


def low_left(lines, height):
    """A line with the higher ground on its left for most of the way is turned round."""
    out = []
    for line in lines:
        fall = 0.0
        for a, b in zip(line, line[1:]):
            u, run = way(a, b), math.dist(a, b)
            t = (np.arange(max(1, int(run / 0.5))) + 0.5) * run / max(1, int(run / 0.5))
            x, z = a[0] + u[0] * t, a[1] + u[1] * t
            aside = BESIDE_M * u[1], -BESIDE_M * u[0]
            fall += run * (height(x - aside[0], z - aside[1]) - height(x + aside[0], z + aside[1])).mean()
        out.append(line if fall >= 0 else line[::-1])
    return out


def crossed(a, b, p, q):
    """Whether the part from a to b lies between each p and its q."""
    def turn(o, u, to):
        u, to = u - o, to - o
        return u[..., 0] * to[..., 1] - u[..., 1] * to[..., 0]

    a, b = np.asarray(a, float), np.asarray(b, float)
    return ((turn(a, b, p) < 0) != (turn(a, b, q) < 0)) & ((turn(p, q, a) < 0) != (turn(p, q, b) < 0))


def take_sides(y, origin, lines, fixed):
    """The heights of the cells once the lines have moved. A straight line leaves the
    corners of some cells' steps on its other side. Such a cell now is part of the
    terrace that it lies on, unless it is `fixed`, as a house or a stair is.
    `y[i, j]` is the cell from `origin` plus i and j on."""
    y = y.copy()
    middle = np.stack(np.indices(y.shape), 2) + np.asarray(origin, float) + 0.5
    pairs = (((slice(None, -1), slice(None)), (slice(1, None), slice(None))),
             ((slice(None), slice(None, -1)), (slice(None), slice(1, None))))
    wall = [np.zeros(y[a].shape, bool) for a, _ in pairs]
    near = np.full(y.shape, math.inf)
    for line in lines:
        for a, b in zip(line, line[1:]):
            lo = np.maximum(np.floor(np.minimum(a, b) - origin).astype(int) - 3, 0)
            hi = np.floor(np.maximum(a, b) - origin).astype(int) + 4
            box = (slice(lo[0], hi[0]), slice(lo[1], hi[1]))
            part = middle[box]
            near[box] = np.minimum(near[box], beside(part.reshape(-1, 2), a, b)[0].reshape(part.shape[:2]))
            for hit, (p, q) in zip(wall, pairs):
                hit[box][:part.shape[0], :part.shape[1]] |= crossed(a, b, middle[p][box], middle[q][box])
    for _ in range(3):
        best, taken = np.full(y.shape, -1.0), y.copy()
        for hit, (p, q) in zip(wall, pairs):
            open_step = (abs(y[p] - y[q]) > WALL_M) & ~hit & ~(fixed[p] | fixed[q])
            for here, there in ((p, q), (q, p)):
                change = open_step & (near[here] < 1.0) & (near[there] > near[here]) & (near[there] > best[here])
                taken[here][change], best[here][change] = y[there][change], near[there][change]
        y = taken
    return y


def tidy(walls, houses, height):
    """The walls as lines to build on. `houses` are rings of corners and `height`
    takes arrays of x and z."""
    houses = Houses(houses)
    lines = [[tuple(map(float, p)) for p in wall] for wall in walls if length(wall) > 0.05]
    steps = Steps(lines, houses, height)
    lines = join(drop_spurs(lines, steps))
    owner = nearest(steps.middles, lines)
    lines = [straighten(line, steps, np.flatnonzero(owner == k), houses) for k, line in enumerate(lines)]
    lines = low_left(trim(meet(lines)), height)
    lines = fold(join(drop_spurs(lines, steps)))
    lines = [blunt(line, steps) for line in reach_houses(lines, houses)]
    lines = lengthen(reach_houses(lines, houses), houses)
    # What is left of a stub goes, and the line that it stood at takes its place.
    lines = reach_houses([line for line in lines if length(line) >= SHORT_M], houses)
    return [[(round(float(x), 3), round(float(z), 3)) for x, z in line] for line in lines]
