"""Paint an animal: every dot of its picture knows where on the body it lies, so that the coat runs on
over the seams of the charts. Numpy only.
"""
import numpy as np

from shapes import smoothstep as ss
from skin import noise


def spots(mesh, animal):
    """For each dot of the sheet: the place on the body, the way out, its chart and where on it."""
    W, H = animal.SHEET
    P, N, UV = np.zeros((H, W, 3)), np.zeros((H, W, 3)), np.zeros((H, W, 2))
    names = list(animal.BOXES)
    chart = np.full((H, W), -1)
    px = np.zeros((len(mesh.P), 2))
    which = np.array([names.index(c) for c in mesh.chart])
    for k, name in enumerate(names):
        x0, y0, x1, y1 = animal.BOXES[name]
        m = which == k
        px[m] = [x0, y0] + mesh.uv[m] * [x1 - x0, y1 - y0]
    for t in mesh.T:
        a, b, c = px[t]
        area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(area) < 1e-9:
            continue
        lo = np.maximum(np.floor(np.minimum(np.minimum(a, b), c) - 1.2), 0).astype(int)
        hi = np.minimum(np.ceil(np.maximum(np.maximum(a, b), c) + 1.2), [W - 1, H - 1]).astype(int)
        gx, gy = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
        x, y = gx + 0.5, gy + 0.5
        u = ((b[0] - x) * (c[1] - y) - (c[0] - x) * (b[1] - y)) / area
        v = ((c[0] - x) * (a[1] - y) - (a[0] - x) * (c[1] - y)) / area
        w = 1 - u - v
        # A dot just outside a triangle takes its edge, so that nothing bare shows along a seam.
        pad = 1.6 / max(np.sqrt(abs(area)), 1.0)
        ok = (u > -pad) & (v > -pad) & (w > -pad)
        inside = (u >= 0) & (v >= 0) & (w >= 0)
        here = chart[gy, gx]
        sure = P[gy, gx, 0] != 0
        ok &= (here < 0) | inside & ~sure | inside
        if not ok.any():
            continue
        q = np.stack([u[ok], v[ok], w[ok]], 1)
        P[gy[ok], gx[ok]] = q @ mesh.P[t]
        N[gy[ok], gx[ok]] = q @ mesh.N[t]
        UV[gy[ok], gx[ok]] = q @ mesh.uv[t]
        chart[gy[ok], gx[ok]] = which[t[0]]
    return P, N, UV, chart, names


def hollow(field, P, N):
    """How open a place lies, 0 to 1: creases, the inside of the thighs and what is under the belly."""
    open_ = np.ones(len(P))
    for s, much in ((0.012, 0.16), (0.03, 0.20), (0.07, 0.24), (0.15, 0.22)):
        open_ -= np.clip(s - field(P + N * s), 0, None) / s * much
    return np.clip(open_, 0.12, 1)


def hair(uv, size, seed=0, long=22.0, fine=300.0):
    """Short hair along a chart: `size` is the chart in metres."""
    a, b = uv[:, 0] * size[0], uv[:, 1] * size[1]
    lean = 0.010 * noise(np.stack([a * 9, b * 9], 1), seed)
    lock = noise(np.stack([a * long * 0.45, (b + lean) * fine * 0.22], 1), seed + 1)
    strand = noise(np.stack([a * long, (b + lean) * fine * 0.6], 1), seed + 2)
    thin = noise(np.stack([a * long * 1.7, (b + lean) * fine], 1), seed + 3)
    return 0.30 * lock + 0.40 * strand + 0.30 * thin


def locks(uv, across, seed=0):
    """Long hair: strands that run the whole way down, across is how many there are."""
    a, b = uv.T
    bend = 0.25 * noise(np.stack([a * across / 9, b * 2.2], 1), seed)
    x = a * across + bend * 4
    return 0.45 * noise(np.stack([x / 3.0, b * 1.4], 1), seed + 1) + 0.35 * noise(np.stack([x, b * 2.5], 1), seed + 2) + 0.20 * noise(np.stack([x * 2.6, b * 5], 1), seed + 3)


def mix(a, b, t):
    t = np.asarray(t, float)[..., None]
    return np.asarray(a, float) * (1 - t) + np.asarray(b, float) * t


def leather(uv, P, dark=(54, 41, 32), pale=(98, 79, 61), size=(0.5, 0.05)):
    grain = noise(P * 260, 3) * 0.5 + noise(P * 90, 4) * 0.5
    edge = np.abs(uv[:, 1] - 0.5) * 2
    worn = ss(0.62, 0.95, edge) * 0.35 + 0.25 * np.clip(noise(P * 24, 5), 0, 1) + 0.10 * grain
    c = mix(dark, pale, np.clip(worn, 0, 1))
    stitch = (np.abs(edge - 0.66) < 0.07) & ((uv[:, 0] * size[0] * 95) % 1 < 0.55)
    c = mix(c, (138, 118, 88), 0.55 * stitch)
    crack = ss(0.55, 0.9, noise(np.stack([uv[:, 0] * 70, uv[:, 1] * 3], 1), 6)) * 0.30
    return c * (1 + 0.10 * grain - crack)[:, None]


def wood(uv, P):
    ring = noise(np.stack([uv[:, 0] * 5, uv[:, 1] * 34], 1), 7) * 0.6 + noise(np.stack([uv[:, 0] * 14, uv[:, 1] * 90], 1), 8) * 0.4
    return mix((96, 74, 52), (134, 108, 78), 0.5 + 0.5 * ring) * (0.92 + 0.12 * noise(P * 30, 9))[:, None]


def iron(uv, P):
    rust = np.clip(noise(P * 45, 10) * 0.8 + 0.1, 0, 1)
    return mix((66, 63, 60), (96, 62, 42), rust * 0.6) * (0.95 + 0.14 * noise(P * 160, 11))[:, None]


def felt(uv, P):
    thread = np.sin(uv[:, 0] * 420) * np.sin(uv[:, 1] * 120)
    return mix((112, 98, 78), (86, 74, 60), 0.5 + 0.4 * noise(P * 18, 12)) * (1 + 0.07 * thread + 0.06 * noise(P * 200, 13))[:, None]


def eye(uv, iris=(52, 33, 20)):
    d = (uv - 0.5) * 2
    r = np.hypot(d[:, 0], d[:, 1])
    c = mix(iris, (24, 17, 13), ss(0.45, 0.95, r))
    c = mix(c, (9, 8, 9), 1 - ss(0.75, 1.0, np.hypot(d[:, 0] / 0.55, d[:, 1] / 0.30)))
    # The sky in it: a wide faint one above, and a small bright one.
    c = mix(c, (96, 104, 112), 0.55 * ss(0.10, 0.45, -d[:, 1]) * (1 - ss(0.55, 0.85, r)))
    return mix(c, (236, 238, 238), 1 - ss(0.07, 0.13, np.hypot(d[:, 0] + 0.20, d[:, 1] + 0.32)))


def paint(mesh, animal, look):
    """The sheet of one animal, in sRGB, 0 to 255."""
    W, H = animal.SHEET
    P, N, UV, chart, names = spots(mesh, animal)
    out = np.tile(np.array(look.under, float), (H, W, 1))
    N /= np.maximum(np.linalg.norm(N, axis=2, keepdims=True), 1e-9)
    skins = [names.index(c) for c in animal.SKINS]
    # Where straps and hair lie on the skin they shade it, and press the coat flat.
    lies = np.isin(mesh.chart, animal.LIES)
    over = mesh.P[lies]
    for k, name in enumerate(names):
        m = chart == k
        if not m.any():
            continue
        p, n, uv = P[m], N[m], UV[m]
        light = hollow(animal.field, p, n) if name != "eye" else np.ones(len(p))
        light = np.where(p[:, 1] < 0.015, np.maximum(light, 0.85), light)  # the edge of a hoof is not a hollow
        c = look.colour(name, p, n, uv)
        if k in skins and len(over):
            near = np.full(len(p), 9.0)
            q = np.column_stack([np.abs(p[:, 0]), p[:, 1:]])
            o = np.unique(np.round(np.column_stack([np.abs(over[:, 0]), over[:, 1:]]) / 0.012), axis=0) * 0.012
            for i in range(0, len(q), 4000):
                near[i : i + 4000] = np.sqrt(((q[i : i + 4000, None] - o[None]) ** 2).sum(2).min(1))
            light = light * (1 - 0.38 * np.exp(-((near / 0.026) ** 2)))
        out[m] = c * (0.40 + 0.60 * light)[:, None]
    # Let the edges of the charts run out over what is bare, for the smaller copies of the picture.
    bare = chart < 0
    for _ in range(6):
        if not bare.any():
            break
        total, count = np.zeros_like(out), np.zeros((H, W, 1))
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            full = ~np.roll(bare, (dy, dx), (0, 1))
            total += np.roll(out, (dy, dx), (0, 1)) * full[..., None]
            count += full[..., None]
        grow = bare & (count[..., 0] > 0)
        out[grow] = total[grow] / count[grow]
        bare &= ~grow
    return np.uint8(np.clip(out, 0, 255))
