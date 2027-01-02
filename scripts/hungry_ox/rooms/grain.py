"""Which piece of wood each thing in a room is made of.

`k.oak` has one picture, `ox_board` (`paint_board.py`), with eight kinds of wood side by side. What has been tinted at once is one piece of
timber. Here each gets a kind, and a place on it, so that no face of it lies over the edge to the next. Pieces that touch, and are
no timbers of the house, are one piece of furniture, and all of one wood.
"""
import numpy as np
from works import Marked

# The picture in metres, and how broad one kind is on it.
ACROSS, HIGH, COUNT = 3.0, 2.0, 8
BROAD = ACROSS / COUNT
# How often each is met, in the order of the picture: cleft oak, sawn oak, weathered, pine, smoked, silver oak, ash, elm. First what the
# house is built of, and then what was made to stand in it.
HOUSE_, THINGS = np.array((5, 5, 2, 0, 4, 3, 0, 0)), np.array((3, 4, 1, 3, 2, 2, 3, 3))


class Grain(Marked):
    def __init__(self, tile, kit):
        super().__init__(tile, kit)
        # For every corner, which timber it belongs to and which face. And what the timbers were shifted by.
        self.own, self.side, self.shifts, self.faces = [], [], [], 0
        # A room may say which kind it wants, by its number: `k.oak.kind = 3`, and None again after that.
        self.kind, self.kinds = None, []

    def face(self, *a, **more):
        before = len(self.p)
        super().face(*a, **more)
        if not self.shifts or not np.array_equal(self.shifts[-1], self.shift) or self.kinds[-1] != self.kind:
            self.shifts.append(np.array(self.shift, float))
            self.kinds.append(self.kind)
        self.faces += 1
        self.own += [len(self.shifts) - 1] * (len(self.p) - before)
        self.side += [self.faces] * (len(self.p) - before)

    def cut(self, corners, faces):
        super().cut(corners, faces)
        del self.own[corners:], self.side[corners:]

    def arrays(self):
        out = super().arrays()
        if len(self.p):
            out["uv"] = self.laid(np.array(self.p, float), np.array(self.uv, float)).astype(np.float32)
        return out

    def laid(self, p, uv):
        own, side = np.array(self.own[:len(p)]), np.array(self.side[:len(p)])
        uv = (uv - np.array(self.shifts)[own]) * self.tile
        order = np.argsort(own, kind="stable")
        ids, first = np.unique(own[order], return_index=True)
        groups = np.split(order, first[1:])
        lo, hi = (np.array([f(p[g], 0) for g in groups]) for f in (np.min, np.max))
        run = np.array([np.ptp(uv[g, 1]) for g in groups])
        # A timber of the house is long and heavy, or a board that one sees no thickness of. What touches, of all else, is one thing, as
        # long as that is no longer than a bed.
        size = np.sort(hi - lo, 1)
        flat = (size[:, 0] < 0.012) & (size[:, 1] > 0.15) & (size[:, 2] > 0.6)
        heavy = (run > 1.5) & (size[:, 1] > 0.10) | flat
        root, low, top = np.arange(len(groups)), lo.copy(), hi.copy()
        for a in np.flatnonzero(~heavy):
            for b in np.flatnonzero(~heavy & (lo < hi[a] + 0.006).all(1) & (hi > lo[a] - 0.006).all(1)):
                one, two = root[a], root[b]
                if one == two:
                    continue
                least, most = np.minimum(low[one], low[two]), np.maximum(top[one], top[two])
                if (most - least).max() < 2.2:
                    root[root == two] = one
                    low[one], top[one] = least, most
        # The boards of a floor are mostly of one tree.
        first_ = int(np.random.default_rng(int(abs(p).sum() * 10) % 2**32).choice((0, 1, 5)))
        out = np.empty_like(uv)
        for n, g in enumerate(groups):
            seed = np.random.default_rng((abs(int(self.shifts[ids[n]][0] * 1e9)), n))
            tree = np.random.default_rng((7, root[n], int(heavy[n])))
            share = HOUSE_ if heavy[n] else THINGS
            kind = self.kinds[ids[n]]
            if kind is None:
                kind = first_ if flat[n] and tree.random() < 0.6 else int(tree.choice(COUNT, p=share / share.sum()))
            # Its faces side by side, as they come round it. Where they do not all go on to the one board, the next begins at an edge.
            faces, at = np.unique(side[g], return_inverse=True)
            x = uv[g, 0]
            a, b = np.full(len(faces), np.inf), np.full(len(faces), -np.inf)
            np.minimum.at(a, at, x)
            np.maximum.at(b, at, x)
            move, start, end = np.zeros(len(faces)), None, None
            part = []
            for f in np.argsort(a, kind="stable"):
                if start is None or max(end, b[f]) - start > BROAD - 0.016:
                    part.append([start := a[f], end := b[f], [f]])
                else:
                    end = part[-1][1] = max(end, b[f])
                    part[-1][2].append(f)
            for start, end, them in part:
                free = max(0.0, BROAD - 0.016 - (end - start))
                move[them] = kind * BROAD + 0.008 + seed.uniform(0, 1) * free - start
            out[g, 0] = (x + move[at]) / ACROSS
            out[g, 1] = uv[g, 1] / HIGH + seed.uniform()
        return out
