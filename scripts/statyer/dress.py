"""What the two statues wear."""

import numpy as np

import cloth
from field import cast, smoothstep, union

WAIST, ARMPIT = 1078.0, 1318.0


def round_radius(field, y, turns, centre, far=420.0):
    """How far out the body reaches at each height and turn, bridged over its hollows."""
    Y, A = np.meshgrid(y, turns, indexing="ij")
    way = np.column_stack([np.sin(A.ravel()), np.zeros(A.size), np.cos(A.ravel())])
    at = np.column_stack([np.full(A.size, centre[0]), Y.ravel(), np.full(A.size, centre[1])])
    r = cast(field, at, way, far, 0.0, 70, 10).reshape(Y.shape)
    # The hull of each level: cloth does not follow the body in between two legs.
    d = np.cos(turns[:, None] - turns[None])
    hull = np.empty_like(r)
    for k, row in enumerate(r):
        reach = (row[None] * d).max(1)  # how far it goes each way
        with np.errstate(divide="ignore"):
            hull[k] = np.where(d > 0.05, reach[None] / np.maximum(d, 0.05), 1e9).min(1)
    return hull


def gown(body, cols, seed, pleat_count=25, hem=205.0, train=0.0):
    """A sleeveless gown: gathered under a girdle, two sheets pinned over the shoulders."""
    turns = np.linspace(0, 2 * np.pi, cols, endpoint=False)
    u = turns / (2 * np.pi)
    step = 2 * np.pi * hem * 1.75 / cols
    down = np.linspace(WAIST, 2.0, int((WAIST) / step) + 1)
    up = np.linspace(ARMPIT, WAIST, int((ARMPIT - WAIST) / step) + 1)[:-1]
    top_rows = 11
    fold = cloth.pleats(pleat_count, seed)
    still = lambda P: union(body.torso(P), body.legs(P), 46)
    y = np.concatenate([up, down])
    r = round_radius(still, y, turns, (0.0, 0.0))
    below = y <= WAIST
    r[below] = np.maximum.accumulate(r[below], axis=0)
    t = np.clip((WAIST - y) / WAIST, 0, 1)[:, None]
    flare = 128 + (hem - 128) * t**0.75
    r = np.where(below[:, None], np.maximum(r, flare * (1 - 0.07 * np.abs(np.cos(turns)))), r)
    deep = np.where(below[:, None], 5 + 34 * smoothstep(0.0, 0.75, t), 5 + 9 * smoothstep(WAIST, WAIST + 90, y)[:, None])
    r = r + 7 + deep + deep * fold(u)[None]
    P = np.stack([np.sin(turns) * r, np.repeat(y[:, None], cols, 1), np.cos(turns) * r], -1)
    # Over the arms the sheet parts: a front and a back that meet along the shoulders.
    first = P[0]
    side = np.abs(np.sin(turns)) > 0.93
    front = np.cos(turns) > 0
    x1 = first[:, 0] * 0.80
    drop = np.where(front, 78.0, 34.0) * np.clip(1 - (np.abs(x1) / 66) ** 2.2, 0, 1)
    over = np.column_stack([x1, np.full(cols, 1700.0), np.full(cols, -12.0)])
    crest = 1700 - (300 * 1.0) + 0 * x1
    top = cast(body.torso, np.column_stack([x1, np.full(cols, 1200.0), np.full(cols, -12.0)]), np.tile([0, 1.0, 0], (cols, 1)), 330.0, 0.0, 60, 10) + 1200
    neck = np.abs(x1) < 66
    top = np.where(neck, np.interp(np.abs(x1), [0, 66], [1412, 1424]), top) - drop
    end = np.column_stack([x1, top + 6, np.full(cols, -12.0)])
    s = np.where(front, 1.0, -1.0)
    out = cast(body.torso, np.column_stack([x1, np.minimum(top, 1405), np.full(cols, -12.0)]), np.column_stack([0 * x1, 0 * x1, s]), 170.0, 0.0, 50, 10)
    end[:, 2] = np.where(neck, -12 + s * (out + 8), -12 + s * 3)
    rows = []
    for k in range(top_rows, 0, -1):
        q = k / top_rows
        mid = first * (1 - q) + end * q
        o = np.column_stack([mid[:, 0], np.minimum(mid[:, 1], 1400), np.full(cols, -12.0)])
        reach = cast(body.torso, o, np.column_stack([0 * x1, 0 * x1, s]), 200.0, 0.0, 50, 10)
        lie = -12 + s * (reach + 10 + 7 * fold(u) * (1 - q))
        mid[:, 2] = np.where(s > 0, np.maximum(mid[:, 2], lie), np.minimum(mid[:, 2], lie)) if q < 0.8 else mid[:, 2]
        rows.append(mid)
    rows[0] = end
    P = np.concatenate([np.stack(rows), P])
    n = len(P)
    Q = cloth.sheet(n, cols, True)
    row, col = Q[:, 0] // cols, Q[:, 0] % cols
    Q = Q[~((row < top_rows) & (side[col] | side[(col + 1) % cols]))]
    held = np.zeros((n, cols))
    held[0, ~side] = 1
    waist = top_rows + len(up)
    held[waist] = 1
    used = np.zeros(n * cols, bool)
    used[Q.ravel()] = True
    number = np.cumsum(used) - 1
    return P.reshape(-1, 3)[used], number[Q], held.ravel()[used], waist


def along(points, n):
    """Even steps along a smooth line through the points, and the way it goes there."""
    p = np.asarray(points, float)
    t = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    m = np.gradient(p, t, axis=0)
    q = np.linspace(0, t[-1], n)
    k = np.clip(np.searchsorted(t, q, side="right") - 1, 0, len(p) - 2)
    h = (t[k + 1] - t[k])[:, None]
    s = ((q - t[k]) / h[:, 0])[:, None]
    out = (2 * s**3 - 3 * s**2 + 1) * p[k] + (s**3 - 2 * s**2 + s) * h * m[k] + (3 * s**2 - 2 * s**3) * p[k + 1] + (s**3 - s**2) * h * m[k + 1]
    way = np.gradient(out, axis=0)
    return out, way / np.linalg.norm(way, axis=1, keepdims=True)


def reach_of(V, bins=72, level=30.0):
    """How far a finished garment stands out, by height and turn, to lay the next one over it."""
    a = np.floor((np.arctan2(V[:, 0], V[:, 2]) / (2 * np.pi) % 1.0) * bins).astype(int) % bins
    y = np.clip((V[:, 1] / level).astype(int), 0, 79)
    far = np.zeros((80, bins))
    np.maximum.at(far, (y, a), np.hypot(V[:, 0], V[:, 2]))
    for _ in range(2):
        far = np.maximum.reduce([far, np.roll(far, 1, 1), np.roll(far, -1, 1), np.roll(far, 1, 0), np.roll(far, -1, 0)])
    return lambda y, a: far[np.clip((np.asarray(y) / level).astype(int), 0, 79), np.floor((np.asarray(a) / (2 * np.pi) % 1.0) * bins).astype(int) % bins]


def mantle(top, reach, cols, seed, folds=17, foot=14.0, open_from=98.0, open_to=262.0, hem=238.0):
    """A cloak pinned along a line over the shoulders, falling open round the back."""
    line, way = along(top, cols)
    u = np.linspace(0, 1, cols)
    turns = np.radians(open_from + (open_to - open_from) * u)
    wave = cloth.pleats(folds, seed)(u * 0.9999)
    step = 11.5
    rows = int(1400 / step)
    out = np.column_stack([line[:, 0], np.zeros(cols), line[:, 2] + 14])
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    P = np.empty((rows, cols, 3))
    for k in range(rows):
        t = k / (rows - 1)
        y = line[:, 1] * (1 - t) + foot * t
        s = smoothstep(0, 0.30, t)
        r = np.maximum(hem * (0.62 + 0.38 * t), reach(y, turns) + 9) + 6
        r = np.convolve(np.pad(r, 6, "edge"), np.ones(13) / 13, "valid")
        low = np.column_stack([np.sin(turns) * r, y, np.cos(turns) * r])
        at = np.column_stack([line[:, 0], y, line[:, 2]]) * (1 - s) + low * s
        n = out * (1 - s) + np.column_stack([np.sin(turns), 0 * u, np.cos(turns)]) * s
        P[k] = at + n * ((8 + 36 * smoothstep(0, 0.7, t)) * (1 + wave))[:, None]
    held = np.zeros((rows, cols))
    held[0] = 1
    return P.reshape(-1, 3), cloth.sheet(rows, cols, False), held.ravel()


def fall(top, out, long, inside, folds=5, seed=0, cols=81, rows=46):
    """The end of a cloak laid over an arm, shaped by hand: it goes over from the side of the body
    and hangs outside in a few long folds that widen downwards, to a hem in zigzag."""
    line, way = along(top, cols)
    u = np.linspace(0, 1, cols)
    r = np.random.default_rng(seed)
    broad = 1 + 0.35 * r.uniform(-1, 1, folds)
    at = np.concatenate([[0], np.cumsum(broad)]) / broad.sum()
    phase = np.interp(u, at, np.arange(folds + 1))
    ridge, side = np.cos(2 * np.pi * phase), np.sin(2 * np.pi * phase)
    ridge = np.sign(ridge) * np.abs(ridge) ** 0.75
    out = np.asarray(out, float) / np.linalg.norm(out)
    up = np.array([0.0, 1.0, 0.0])
    over = 44.0
    bend = np.linspace(-np.pi / 2, np.pi / 2, 11)
    P = []
    for t in np.linspace(1, 0, int(rows * 0.45))[:-1]:  # up along the inner side
        deep = 3 + 10 * smoothstep(0, 0.6, t)
        P.append(line - out * (over + deep * (1 + ridge))[:, None] - up * (t * inside * (1 + 0.05 * ridge))[:, None])
    for a in bend:
        P.append(line + (out * np.sin(a) + up * np.cos(a)) * (over + 3 * (1 + ridge))[:, None])
    for t in np.linspace(0, 1, rows)[1:]:
        deep = 3 + 21 * smoothstep(0, 0.55, t)
        turn = 0.24 * smoothstep(0.1, 0.8, t) * side / folds * np.linalg.norm(line[-1] - line[0])
        gather = (0.5 - u) * 34 * t
        sag = 7 * np.exp(-((t - 0.13) / 0.07) ** 2) * np.sin(np.pi * u) + 5 * np.exp(-((t - 0.27) / 0.08) ** 2) * np.sin(np.pi * u)
        y = t * long * (1 + 0.24 * (0.5 - u) + 0.055 * ridge * smoothstep(0.3, 1, t))
        P.append(line + out * (over + deep * (1 + ridge) + sag)[:, None] - up * y[:, None] + way * (turn + gather)[:, None] - np.array([0, 0, 1.0]) * 26 * t**2)
    return np.array(P).reshape(-1, 3), cloth.sheet(len(P), cols, False)


def sleeve(arm, radii, cols, seed, folds=7, long=1.0, deep=8.0):
    """A wide sleeve round an arm, from the shoulder to past the wrist."""
    line, way = along(arm, int(long * np.linalg.norm(np.diff(arm, axis=0), axis=1).sum() / 10.5))
    n = len(line)
    a = np.linspace(0, 2 * np.pi, cols, endpoint=False)
    wave = cloth.pleats(folds, seed)(a / (2 * np.pi))
    x = np.array([0.0, 0.0, 1.0])
    P = np.empty((n, cols, 3))
    for k in range(n):
        x = x - way[k] * (x @ way[k])
        x /= np.linalg.norm(x)
        y = np.cross(way[k], x)
        t = k / (n - 1)
        r = np.interp(t, np.linspace(0, 1, len(radii)), radii) + deep * (0.4 + 0.6 * t) * wave
        P[k] = line[k] + (np.cos(a) * r)[:, None] * x + (np.sin(a) * r)[:, None] * y
    held = np.zeros((n, cols))
    held[:3] = 1
    return P.reshape(-1, 3), cloth.sheet(n, cols, True), held.ravel()


def veil(body, reach, cols, seed, crown=1764.0, folds=11, front=1428.0, side=1330.0, back=1200.0, step=8.0):
    """A thin cloth over the head, close to the face and in folds beside and behind it."""
    turns = np.linspace(0, 2 * np.pi, cols, endpoint=False)
    wave = cloth.pleats(folds, seed)(turns / (2 * np.pi))
    ahead = np.maximum(np.cos(turns), 0)
    calm = smoothstep(0.55, 0.90, np.cos(turns))  # no folds before the face
    end = np.where(np.cos(turns) > 0, side + (front - side) * smoothstep(0.35, 0.80, ahead), side + (back - side) * smoothstep(0, 0.8, -np.cos(turns)))
    end = end + 34 * wave * smoothstep(0.2, -0.3, np.cos(turns))  # an uneven hem behind
    end = end - 42 * np.exp(-((np.sin(turns) / 0.26) ** 2)) * (np.cos(turns) > 0)
    heights = np.arange(crown - 46, back - 60, -step)
    still = lambda P: np.minimum(body.skull(P), body.torso(P))
    r = round_radius(still, heights, turns, (0.0, -6.0), 300.0)
    worn = np.array([reach(np.full(cols, y), turns) for y in heights])
    r = np.where(heights[:, None] < 1470, np.maximum(r, worn + 12), r)
    r = np.maximum.accumulate(r, axis=0)
    low = np.clip((crown - heights) / 330, 0, 1)[:, None]
    deep = (3 + (19 + 15 * smoothstep(0.1, -0.5, np.cos(turns))) * smoothstep(0.15, 0.9, low)) * (1 - 0.93 * calm)
    r = r + 5 + deep * (1 + wave)
    rows = len(heights)
    q = np.linspace(0, 1, rows)[:, None]
    y = heights[0] - (heights[0] - end) * q  # each line of the cloth has its own length
    R = np.empty((rows, cols))
    for k in range(cols):
        R[:, k] = np.interp(-y[:, k], -heights, r[:, k])
    P = np.stack([np.sin(turns) * R, y, -6 + np.cos(turns) * R], -1)
    held = np.zeros((rows, cols))
    held[0] = 1
    # The crown lies still on the head. So close together its points could not be simulated.
    top = np.array([crown + 4, crown + 1, crown - 5, crown - 13, crown - 23, crown - 34])
    on = np.sqrt(np.clip((crown + 5 - top) / (crown + 5 - heights[0]), 0, 1))
    cap = np.stack([np.column_stack([P[0, :, 0] * s, np.full(cols, h), -6 + (P[0, :, 2] + 6) * s]) for s, h in zip(on, top)])
    return P.reshape(-1, 3), cloth.sheet(rows, cols, True), held.ravel(), cap.reshape(-1, 3)
