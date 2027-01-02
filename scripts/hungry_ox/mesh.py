"""Meshes that carry their light in their corners: divided for it, and joined again where nobody would see it.

A mesh is a dict of p, n, uv, c (corners) and i (faces). `divide` halves long sides until the corners stand close
enough for any light, and remembers every halving. When the light is known, `join` undoes those that made no
difference to the picture. `weld` puts corners together that are alike.
"""
import numpy as np

# The light lies in the corners, so no side is longer than this when it is worked out.
FINE = dict(stone=0.30, plaster=0.34, oak=0.50, apron=0.6)
# Two pictures that differ by less than this (of 255) in the light between two corners are one.
STEP = 4.3


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def divide(a, most, flames, touches=()):
    """Halve the longest side of every triangle that has one over `most`, or over a third of the way to the nearest of
    the `flames`. A narrow one may be longer. Near one of the `touches`, each a place, how far about it and the longest side
    there, all are small, for the shadow of what stands there. Gives the halvings: the face, its two halves, the new corner and
    the two that it lies between. `a["i"]` has every face there ever was, and `a["leaf"]` tells which are left."""
    i, leaf = a["i"].astype(int), np.ones(len(a["i"]), bool)
    cuts, todo = [], np.arange(len(i))
    while len(todo):
        t = a["p"][i[todo]]
        long = np.linalg.norm(t - np.roll(t, -1, 1), axis=2)
        k = long.argmax(1)
        high = np.linalg.norm(np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]), axis=1) / long.max(1)
        middle = t.mean(1)
        far = np.min([np.linalg.norm(middle - f, axis=1) for f in flames], axis=0)
        side = np.clip(0.34 * far, 0.07, most)
        side = np.where(high < 0.07, 2.6 * side, side)
        cut = long.max(1) > side
        if touches:
            # Here each side is asked by itself, so that both faces that share one do the same with it, and no light jumps there.
            ask = (t + np.roll(t, -1, 1)) / 2
            limit = np.full(long.shape, np.inf)
            for p, about, small in touches:
                limit = np.minimum(limit, small + 0.8 * np.maximum(0, np.linalg.norm(ask - p, axis=2) - about))
            over = np.where(long > limit, long, 0)
            near = (over.max(1) > 0) & ~cut
            k = np.where(near, over.argmax(1), k)
            cut |= near
        todo, k = todo[cut], k[cut]
        if not len(todo):
            break
        x, y, z = (i[todo, (k + s) % 3] for s in range(3))
        new = len(a["p"]) + np.arange(len(todo))
        for key in ("p", "n", "uv", "c"):
            half = (a[key][x] + a[key][y]) / 2
            if key == "n":
                half /= np.maximum(np.linalg.norm(half, axis=1, keepdims=True), 1e-9)
            a[key] = np.concatenate([a[key], half.astype(a[key].dtype)])
        first = len(i)
        n = len(todo)
        i = np.concatenate([i, np.stack([x, new, z], 1), np.stack([new, y, z], 1)])
        leaf[todo] = False
        leaf = np.concatenate([leaf, np.ones(2 * n, bool)])
        cuts.append(np.stack([todo, first + np.arange(n), first + n + np.arange(n), new, x, y], 1))
        todo = np.arange(first, first + 2 * n)
    a["i"], a["leaf"] = i, leaf
    return np.concatenate(cuts) if cuts else np.zeros((0, 6), int)


def join(a, cuts, pictures, step=STEP):
    """Undo the halvings that change none of the `pictures` (what is seen in each corner, 0 to 1) by a step."""
    leaf = a["leaf"].copy()
    off = np.zeros(len(leaf))
    for face, one, two, new, x, y in cuts[::-1]:
        e = max(np.abs(q[new] - (q[x] + q[y]) / 2).max() for q in pictures) * 255 + max(off[one], off[two])
        if leaf[one] and leaf[two] and e <= step:
            leaf[one] = leaf[two] = False
            leaf[face] = True
            off[face] = e
        else:
            off[face] = 1e9
    return a["i"][leaf]


def weld(a, keys):
    """One corner for all that are alike in `keys`."""
    # Colours are alike when they look alike, and the eye tells dark ones apart by less.
    step = dict(p=lambda v: v / 2e-4, uv=lambda v: v / 2e-3)
    row = np.concatenate([np.round(step.get(k, lambda v: np.cbrt(v) * 160)(a[k])) for k in keys], 1).astype(np.int64)
    _, first, back = np.unique(row, axis=0, return_index=True, return_inverse=True)
    i = back.ravel()[a["i"].astype(int)]
    i = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 2] != i[:, 0])]
    used, i = np.unique(i, return_inverse=True)
    out = {k: v[first[used]] for k, v in a.items() if k not in ("i", "leaf")}
    out["i"] = i.reshape(-1, 3).astype(np.uint32)
    return out
