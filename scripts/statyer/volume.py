"""Distance fields into meshes, by OpenVDB. Runs in Blender's Python."""

import numpy as np
import openvdb


def turn(axis, degrees):
    """A turn about x, y or f, by the right hand."""
    a, k = np.radians(degrees), "xyf".index(axis)
    c, s = np.cos(a), np.sin(a)
    i, j = (k + 1) % 3, (k + 2) % 3
    R = np.eye(3)
    R[i, i], R[i, j], R[j, i], R[j, j] = c, -s, s, c
    return R


def frame(down, palm):
    """The turn that lays a hand's fingers along `down` with its palm towards `palm`."""
    y = -np.asarray(down, float) / np.linalg.norm(down)
    f = np.asarray(palm, float) - y * (y @ np.asarray(palm, float))
    f /= np.linalg.norm(f)
    return np.column_stack([np.cross(y, f), y, f])


def mesh(field, lo, hi, step, adaptivity=0.0, block=12, slack=1.7):
    """The surface of a field between two corners. Blocks far from it are never worked out."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    count = np.ceil((hi - lo) / (step * block)).astype(int)
    size = step * block
    grid = np.stack(np.meshgrid(*[np.arange(n) for n in count], indexing="ij"), -1).reshape(-1, 3)
    middle = field(lo + (grid + 0.5) * size)
    near = np.abs(middle) < size * np.sqrt(3) / 2 * slack
    A = np.empty(count * block, np.float32)
    for (i, j, k), m in zip(grid[~near], middle[~near]):
        A[i * block : (i + 1) * block, j * block : (j + 1) * block, k * block : (k + 1) * block] = np.sign(m) * step * 3
    inside = np.stack(np.meshgrid(*[np.arange(block)] * 3, indexing="ij"), -1).reshape(-1, 3) * step
    chosen = grid[near]
    for at in range(0, len(chosen), 64):
        part = chosen[at : at + 64]
        P = (lo + part[:, None] * size + inside[None]).reshape(-1, 3)
        D = np.clip(field(P), -3 * step, 3 * step).reshape(len(part), block, block, block)
        for (i, j, k), d in zip(part, D):
            A[i * block : (i + 1) * block, j * block : (j + 1) * block, k * block : (k + 1) * block] = d
    g = openvdb.FloatGrid(3 * step)
    g.copyFromArray(A)
    V, T, Q = g.convertToPolygons(isovalue=0.0, adaptivity=adaptivity)
    T = np.concatenate([np.asarray(T, int).reshape(-1, 3), np.asarray(Q, int).reshape(-1, 4)[:, [0, 1, 2]], np.asarray(Q, int).reshape(-1, 4)[:, [0, 2, 3]]])
    V = np.asarray(V, float) * step + lo
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
    if np.einsum("ij,ij->i", a, np.cross(b, c)).sum() < 0:  # outwards
        T = T[:, ::-1]
    return V, T
