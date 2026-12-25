"""The covered ways that the city has from house to house over a street, in the oak and the plaster of the fronts.

The game builds them (`src/city/spans/galleries.rs`): the floor, the steps, the walls on both sides and a
hood of slate. Where both houses have a front, these walls take the place of its own. They are as long,
as high and as thick, and go up as steeply, and the floor, the steps and what stops a body are left as
they were.
"""
import numpy as np

from kit import UP, Kit, unit, vec

# The numbers of `galleries.rs`.
FLOOR_Y, FLOOR_THICK, LEVEL_M, RISER, OVER_STEPS = 4.55, 0.26, 0.25, 0.18, 0.10
OUT, THICK, PARAPET, ROOF = 1.13, 0.24, (0.125, 1.975), 2.35 - 0.16 / 2
UNDER_STEPS = (-0.34, -0.08)


def stable(text):
    h = 2166136261
    for b in text.encode():
        h = (h ^ b) * 16777619 & 0xFFFFFFFF
    return h


def inside(p, ring):
    odd = False
    for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
        if (z0 > p[1]) != (z1 > p[1]) and p[0] < (x1 - x0) * (p[1] - z0) / (z1 - z0) + x0:
            odd = not odd
    return odd


def over(road, buildings):
    """The covered ways over a road (`plan_galleries`): where the middle of each is, which way the street
    goes there, how long it is, and the houses at its far and its near end."""
    if not 2.0 <= road["width_m"] <= 5.5:
        return []
    found = []
    points = np.array(road["points"], float)
    for n, (a, b) in enumerate(zip(points, points[1:])):
        long = float(np.linalg.norm(b - a))
        h = stable(f"gallery-{road['id']}-{n}")
        if long < 12.0 or h % 2:
            continue
        middle = a + (b - a) * (0.3 + h % 41 / 100)
        street = (b - a) / long
        across = np.array((-street[1], street[0]))

        def seat(side):
            for more in (0.7, 1.6, 2.6):
                at = middle + across * side * (road["width_m"] / 2 + more)
                for q in buildings:
                    if q["levels"] >= 2 and q["use"] != "bridge" and inside(at, q["polygon"]):
                        return more, q["id"]
            return None

        far, near = seat(1), seat(-1)
        if far and near:
            found.append(dict(
                at=[round(float(x), 4) for x in middle + across * (far[0] - near[0]) / 2], street=[round(float(x), 6) for x in street],
                span=road["width_m"] + far[0] + near[0] + 1.6, homes=[far[1], near[1]],
            ))
    return found


class Way:
    """One of them, in a city: `lifts` are how high its houses stand there."""

    def __init__(self, found, lifts, zero, middle):
        self.at0 = np.array(found["at"]) - middle
        self.street = unit(np.array(found["street"], float))
        self.across = np.array((-self.street[1], self.street[0]))
        self.half = found["span"] / 2
        far, near = (lift + FLOOR_Y for lift in lifts)
        self.ends = ((far + near) / 2,) * 2 if abs(far - near) <= LEVEL_M else (near, far)
        self.climbs = self.ends[0] != self.ends[1]
        # Heights count from the floor of the house that it belongs to.
        self.zero = zero

    def base(self, a):
        near, far = self.ends
        return near + (far - near) * (a + self.half) / (2 * self.half) + (OVER_STEPS if self.climbs else 0.0) - self.zero

    def at(self, a, y, d):
        x, z = self.at0 + self.across * a + self.street * d
        return vec(x, self.base(a) + y, z)


def build(way, wall, simple=False):
    """The two walls. `wall` is how far from the middle the houses begin."""
    k = Kit(77)
    foot = UNDER_STEPS[1] - OVER_STEPS if way.climbs else PARAPET[0]
    head = PARAPET[1]
    reach = min(way.half, wall + 0.4)
    count = max(4, round(2 * reach / 1.2))
    posts = np.linspace(-reach, reach, count + 1)
    oak, lime = vec(0.40, 0.33, 0.25), vec(0.86, 0.84, 0.80)
    x, z = vec(way.across[0], 0, way.across[1]), vec(way.street[0], 0, way.street[1])

    def quad(m, tone, corners, normal, long=1):
        m.brush, m.shift = np.asarray(tone, float), k.r.uniform(0, 1, 2)
        m.quad(*(way.at(*q) for q in corners), normal=normal, long=long)

    for turn in (-1, 1):
        d = turn * (OUT + THICK / 2)
        inner = turn * (OUT - THICK / 2)
        face = z * turn
        for a, b in zip(posts, posts[1:]) if not simple else ((-reach, reach),):
            quad(k.plaster, lime * k.r.uniform(0.92, 1.04), ((a, foot, d - turn * 0.045), (b, foot, d - turn * 0.045), (b, head, d - turn * 0.045), (a, head, d - turn * 0.045)), face)
        for low, high, deep in ((foot, foot + 0.26, 0.0), (0.96, 1.10, 0.012), (head - 0.19, head, 0.0)):
            tone = oak * k.r.uniform(0.9, 1.08)
            e = d - turn * deep
            quad(k.oak, tone, ((-reach, low, e), (reach, low, e), (reach, high, e), (-reach, high, e)), face, 0)
            if not simple:
                back = d - turn * 0.05
                quad(k.oak, tone * 0.6, ((-reach, low, e), (reach, low, e), (reach, low, back), (-reach, low, back)), -UP, 0)
                quad(k.oak, tone * 1.05, ((-reach, high, e), (reach, high, e), (reach, high, back), (-reach, high, back)), UP, 0)
        for a in posts:
            tone = oak * k.r.uniform(0.88, 1.1)
            e = d - turn * 0.006
            quad(k.oak, tone, ((a - 0.08, foot, e), (a + 0.08, foot, e), (a + 0.08, ROOF, e), (a - 0.08, ROOF, e)), face)
            if not simple:
                for way_, u in ((-1, a - 0.08), (1, a + 0.08)):
                    quad(k.oak, tone * 0.8, ((u, foot, e), (u, foot, d - turn * 0.13), (u, ROOF, d - turn * 0.13), (u, ROOF, e)), x * way_)
        if not simple:
            # A brace in the first and in the last panel, and the boards on the inside.
            for a, b in ((posts[1] - 0.08, posts[0] + 0.08), (posts[-2] + 0.08, posts[-1] - 0.08)):
                e = d - turn * 0.02
                way_ = 0.14 * np.sign(b - a)
                quad(k.oak, oak * 0.95, ((a, foot + 0.26, e), (a + way_, foot + 0.26, e), (b, 0.96, e), (b - way_, 0.96, e)), face)
            quad(k.oak, oak * 0.6, ((-reach, foot, inner), (reach, foot, inner), (reach, head, inner), (-reach, head, inner)), -face, 0)
            quad(k.oak, oak * 0.9, ((-reach, head, inner), (reach, head, inner), (reach, head, d), (-reach, head, d)), UP, 0)
    return k
