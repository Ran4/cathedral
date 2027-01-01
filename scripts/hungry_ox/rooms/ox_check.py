"""Look for what is wrong with a room, without its light. It takes a few seconds.

    blender --background --python scripts/hungry_ox/rooms/ox_check.py -- ROOM [--city terraces]

It says how many triangles each material has, where one could see out of the room between two things, what sticks out
through a wall, where a door does not open or cannot be walked through, and which places of `r.spot` nobody can come to. The
last line says whether all is well.
"""
import sys
from pathlib import Path

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
import plan  # noqa: E402
from shell import HOUSE, build  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
NAME, CITY = ARGS[0], ARGS[ARGS.index("--city") + 1] if "--city" in ARGS else "level"
room, module = build(NAME, CITY)
k, spec, wrong = room.always, room.spec, []
parts = {name: b.arrays() for name, b in k.batches.items() if b.i and name not in ("flame", "blaze")}
made = {name: len(a["i"]) for name, a in parts.items()}
print("triangles:", ", ".join(f"{name} {n}" for name, n in sorted(made.items(), key=lambda e: -e[1])), "=", sum(made.values()))
print(f"lamps {len(k.lights)}, lit in the evening {len(room.evening.lights)}, fires {len(k.fires)}, solids {len(k.solids)}, places {len(k.spots)}")
flat = lambda p: np.stack([(np.asarray(p, float) - HOUSE.o) @ HOUSE.x, np.asarray(p, float)[..., 1], (np.asarray(p, float) - HOUSE.o) @ HOUSE.z], -1)

# --- What sticks out -----------------------------------------------------------------------------------------------
# The corner stones of the store go into its wall.
DEEP = 0.5 if spec.more else 0.06
holes = []
for w in room.w.values():
    for key, a, b, lo, hi, _ in w.holes:
        q = flat([w.f.at(x, y, z) for x in (a - 0.2, b + 0.2) for y in (lo - 0.3, hi + 0.25) for z in (0.0, -0.5)])
        holes.append((q.min(0), q.max(0)))
for name, a in parts.items():
    q = flat(a["p"])
    out = np.ones(len(q), bool)
    for k_, (u0, u1, v0, v1) in enumerate(room.floors):
        out &= ~((q[:, 0] > u0 - DEEP) & (q[:, 0] < u1 + 0.06) & (q[:, 2] > v0 - 0.06) & (q[:, 2] < v1 + (DEEP if k_ else 0.06)) & (q[:, 1] > -0.1) & (q[:, 1] < spec.high + 0.1))
    for lo, hi in holes:
        out &= ~((q >= lo - 1e-3) & (q <= hi + 1e-3)).all(1)
    if out.any():
        far = q[out]
        wrong.append(f"{out.sum()} corners of {name} are outside the room, as at U {far[0][0]:.2f}, {far[0][1]:.2f} up, V {far[0][2]:.2f}")

# --- Whether one sees out ------------------------------------------------------------------------------------------
first, corner, face = 0, [], []
for a in parts.values():
    corner.append(a["p"].astype(float))
    face.append(a["i"].astype(int) + first)
    first += len(a["p"])
tree = BVHTree.FromPolygons(np.concatenate(corner).tolist(), np.concatenate(face).tolist())
r = np.random.default_rng(3)
gone = []
for u0, u1, v0, v1 in room.floors:
    n = 200_000
    start = np.stack([r.uniform(u0 + 0.3, u1 - 0.3, n), r.uniform(0.9, 1.9, n), r.uniform(v0 + 0.3, v1 - 0.3, n)], 1)
    ways = r.normal(size=(n, 3))
    world = HOUSE.o + start[:, :1] * HOUSE.x + start[:, 1:2] * HOUSE.y + start[:, 2:] * HOUSE.z
    turned = ways[:, :1] * HOUSE.x + ways[:, 1:2] * HOUSE.y + ways[:, 2:] * HOUSE.z
    for j, (p, d) in enumerate(zip(world.tolist(), turned.tolist())):
        if tree.ray_cast(Vector(p), Vector(d), 60.0)[0] is None:
            gone.append((start[j], ways[j]))
leaks = {}
for p, d in gone:
    # Where it goes out through the box of the room.
    best = None
    for side, w in room.w.items():
        o = flat(w.f.o)
        z = np.array([w.f.z @ HOUSE.x, 0, w.f.z @ HOUSE.z])
        x = np.array([w.f.x @ HOUSE.x, 0, w.f.x @ HOUSE.z])
        if d @ z < -1e-9:
            t = ((o - p) @ z) / (d @ z)
            at = p + d * t
            along = (at - o) @ x
            if t > 0 and -0.01 <= along <= w.long + 0.01 and (best is None or t < best[0]):
                best = (t, side, along, at[1])
    if d[1] > 0 and (best is None or best[3] > spec.high):
        best = (0, "the ceiling", 0, 0)
        at = p + d * (spec.high - p[1]) / d[1]
        best = (0, "the ceiling", at[0], at[2])
    elif d[1] < 0 and (best is None or best[3] < 0):
        at = p - d * p[1] / d[1]
        best = (0, "the floor", at[0], at[2])
    if best is None:
        continue
    _, side, x, y = best
    if side in room.w and any(a - 0.03 <= x <= b + 0.03 and lo - 0.06 <= y <= hi + 0.06 for _, a, b, lo, hi, _ in room.w[side].holes):
        continue
    leaks.setdefault(side, []).append((x, y))
for side, them in leaks.items():
    them = np.array(them)
    if len(them) >= 3:
        c = np.median(them, 0)
        wrong.append(f"one sees out through {side} in {len(them)} of {n} ways, as at {c[0]:.2f}, {c[1]:.2f}" + (" (U, V)" if side.startswith("the ") else " (along it, up)"))

# --- Whether the doors open ----------------------------------------------------------------------------------------
for key, door, *_ in room.leaves():
    if plan.into(door) != NAME:
        continue
    most, blocks = door.hinge[1], None
    for step in range(0, 25):
        angle = most * step / 24
        p, q = (np.array(e) for e in plan.leaf(key, angle))
        line = p + (q - p) * np.linspace(0.05, 1.0, 20)[:, None]
        for ring, low, high in k.solids:
            if high < 0.02 or low > door.high:
                continue
            c = flat([(x, 0, z) for x, z in np.asarray(ring, float).reshape(-1, 2)])[:, [0, 2]]
            a, b = c, np.roll(c, -1, 0)
            s = ((b - a)[:, 0] * (line[:, None, 1] - a[:, 1]) - (b - a)[:, 1] * (line[:, None, 0] - a[:, 0]))
            if ((s > 1e-4).all(1) | (s < -1e-4).all(1)).any() and blocks is None:
                blocks = angle, c.mean(0)
    if blocks:
        wrong.append(f"the door {key} meets something solid at {blocks[0]:.0f} degrees of {most}, at U {blocks[1][0]:.2f}, V {blocks[1][1]:.2f}")

# --- Whether one can walk there ------------------------------------------------------------------------------------
STEP, BODY, UP = 0.05, 0.27, 0.33
u0, u1, v0, v1 = (f(b[j] for b in room.floors) for j, f in enumerate((min, max, min, max)))
us, vs = np.arange(u0 - 0.5, u1 + 0.5, STEP), np.arange(v0 - 0.5, v1 + 0.5, STEP)
U, V = np.meshgrid(us, vs, indexing="ij")
free = np.zeros(U.shape, bool)
for a, b, c, d in room.floors:
    free |= (U > a + BODY) & (U < b - BODY) & (V > c + BODY) & (V < d - BODY)
if spec.more:
    a, b, c, d = spec.more
    free |= (U > a + BODY) & (U < b + 1.0) & (V > c + BODY) & (V < d - BODY)
inside = free.copy()
doors = {}
for w in room.w.values():
    for key, a, b, lo, hi, _ in w.holes:
        if key not in ("window", "hatch"):
            x0, x1 = (flat(w.f.at(x, 0, z))[[0, 2]] for x, z in ((a, 0.45), (b, -0.45)))
            lo_, hi_ = np.minimum(x0, x1), np.maximum(x0, x1)
            doors[key] = (lo_ + hi_) / 2
            narrow = 0 if abs(w.f.x @ HOUSE.x) > 0.5 else 1
            m = np.zeros(2)
            m[narrow] = BODY
            free |= (U > lo_[0] + m[0]) & (U < hi_[0] - m[0]) & (V > lo_[1] + m[1]) & (V < hi_[1] - m[1])
for it in k.solids:
    ring, low, high = it
    if low > 1.75 or high < UP or any(it is step for step in room.stairs):
        continue
    q = flat([(x, 0, z) for x, z in np.asarray(ring, float).reshape(-1, 2)])[:, [0, 2]]
    if ((q[1] - q[0])[0] * (q[2] - q[1])[1] - (q[1] - q[0])[1] * (q[2] - q[1])[0]) < 0:
        q = q[::-1]
    d = np.full(U.shape, -1e9)
    for a, b in zip(q, np.roll(q, -1, 0)):
        e = (b - a) / max(np.linalg.norm(b - a), 1e-9)
        d = np.maximum(d, (U - a[0]) * e[1] - (V - a[1]) * e[0])
    free &= d > BODY
reach = {}
for key, at in doors.items():
    i, j = (int(round((at[0] - us[0]) / STEP)), int(round((at[1] - vs[0]) / STEP)))
    near = np.argwhere(free[max(i - 3, 0):i + 4, max(j - 3, 0):j + 4])
    if not len(near):
        wrong.append(f"something stands in the door {key}")
        continue
    i, j = near[len(near) // 2] + (max(i - 3, 0), max(j - 3, 0))
    seen, todo = np.zeros(free.shape, bool), [(i, j)]
    seen[i, j] = True
    while todo:
        i, j = todo.pop()
        for a, b in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
            if 0 <= a < free.shape[0] and 0 <= b < free.shape[1] and free[a, b] and not seen[a, b]:
                seen[a, b] = True
                todo.append((a, b))
    reach[key] = seen
if reach:
    keys = list(reach)
    for key in keys[1:]:
        if not (reach[key] & reach[keys[0]] & inside).any():
            wrong.append(f"one cannot walk from the door {keys[0]} to the door {key}")
    first = reach[keys[0]]
    print(f"one can walk over {(first & inside).sum() * STEP**2:.1f} of {inside.sum() * STEP**2:.1f} square metres, {((free & inside & ~first).sum()) * STEP**2:.1f} are shut off")
    for what, u, v, *_ in k.spots:
        i, j = int(round((u - us[0]) / STEP)), int(round((v - vs[0]) / STEP))
        near = first[max(i - 2, 0):i + 3, max(j - 2, 0):j + 3]
        if not near.any():
            wrong.append(f"nobody can come to the place for {what} at U {u:.2f}, V {v:.2f}")
for it in wrong:
    print("WRONG:", it)
print("all is well" if not wrong else f"{len(wrong)} things are wrong")
