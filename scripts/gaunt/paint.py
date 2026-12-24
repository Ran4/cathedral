# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Paint the surfaces of Gaunt Passage: the rubble of its walls, the wall that the salt has
pushed out, and the wet floor. Each has a picture of its colour and one of its relief, and
the floor one of where it is wet. Nothing is downloaded.

    uv run --script scripts/gaunt/paint.py [--png DIRECTORY] [stone|salt|floor ...]
"""
import argparse
import subprocess
from pathlib import Path
from struct import pack

import numpy as np

import plan

OUT = Path(__file__).resolve().parents[2] / "assets/textures"
F = np.float32


class Sheet:
    """A picture of `w` by `h` pixels over `wide` by `high` metres. Row 0 is the top."""

    def __init__(self, w, h, wide, high, seed):
        self.w, self.h, self.wide, self.high = w, h, wide, high
        self.r = np.random.default_rng(seed)
        self.x = (np.arange(w, dtype=F) + 0.5) * wide / w
        self.y = (np.arange(h, dtype=F) + 0.5) * high / h

    def noise(self, across, down=None):
        """Smooth noise with waves of this many metres, whole ones over the picture."""
        nx = max(1, round(self.wide / across))
        ny = max(1, round(self.high / (down or across)))
        a = self.r.uniform(-1, 1, (ny, nx)).astype(F)
        x, y = np.arange(self.w, dtype=F) * nx / self.w, np.arange(self.h, dtype=F) * ny / self.h
        ix, iy = x.astype(int), y.astype(int)
        s = lambda t: t * t * (3 - 2 * t)
        tx, ty = s(x - ix), s(y - iy)
        row = a[:, ix % nx] * (1 - tx) + a[:, (ix + 1) % nx] * tx
        return row[iy % ny] * (1 - ty[:, None]) + row[(iy + 1) % ny] * ty[:, None]

    def clouds(self, *scales):
        total = sum(0.62**k for k in range(len(scales)))
        return sum(0.62**k * self.noise(s) for k, s in enumerate(scales)) / total

    def stones(self, courses, lengths, wobble):
        """Rubble in courses. Gives the way to the nearest joint, the number of the stone at
        every pixel and how many there are."""
        hs = []
        while sum(hs) < self.high - courses[0] * 0.6:
            hs.append(self.r.uniform(*courses))
        edge = np.concatenate([[0], np.cumsum(np.array(hs) * self.high / sum(hs))])
        X, Y = self.x[None], self.y[:, None]
        if hasattr(self, "place"):      # upright courses whatever the wall does
            X, Y = self.place[..., 2] - self.place[..., 2].min(), self.high - 0.6 - self.place[..., 1]
        X = (X + wobble * (self.noise(0.26) + 0.6 * self.noise(0.10) + 0.35 * self.noise(0.04))) % self.wide
        Y = (Y + wobble * (self.noise(0.34, 0.15) + 0.6 * self.noise(0.09) + 0.35 * self.noise(0.04))) % self.high
        row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(hs) - 1)
        up = np.minimum(Y - edge[row], edge[row + 1] - Y)
        near, sid, count = np.full(X.shape, 9.0, F), np.zeros(X.shape, np.int32), 0
        for k in range(len(hs)):
            ls = []
            while sum(ls) < self.wide - lengths[0] * 0.6:
                ls.append(self.r.uniform(*lengths) * (0.75 + 0.5 * self.r.random()))
            cuts = np.concatenate([[0], np.cumsum(np.array(ls) * self.wide / sum(ls))])
            here = row == k
            x = (X[here] + self.r.uniform(0, self.wide)) % self.wide
            c = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, len(ls) - 1)
            near[here] = np.minimum(x - cuts[c], cuts[c + 1] - x)
            sid[here] = count + c
            count += len(ls)
        # Worn corners: both distances small counts as nearer.
        a, b = np.maximum(near, 0), np.maximum(up, 0)
        k = 0.045
        joint = np.minimum(a, b) - np.maximum(k - np.abs(a - b), 0)**2 / (4 * k)
        return joint, sid, count


class Hull(Sheet):
    """A sheet spread over a bulging wall. Its noise is that of the places in the room, so
    nothing is drawn out where the wall turns away. `place` is [row, column, 3] in metres."""

    def __init__(self, w, h, wide, high, seed, place):
        super().__init__(w, h, wide, high, seed)
        self.place = place.astype(F)

    def noise(self, across, down=None):
        down = down or across
        n = 32      # after so many waves it begins again
        a = self.r.uniform(-1, 1, (n, n, n)).astype(F)
        at = self.place / np.array([across, down, across], F) + self.r.uniform(0, n, 3).astype(F)
        i = np.floor(at).astype(np.int32)
        t = at - i
        t = t * t * (3 - 2 * t)
        out = np.zeros(t.shape[:2], F)
        for c in range(8):
            k = [(c >> b) & 1 for b in range(3)]
            w = np.ones(t.shape[:2], F)
            for b in range(3):
                w *= t[..., b] if k[b] else 1 - t[..., b]
            out += w * a[(i[..., 0] + k[0]) % n, (i[..., 1] + k[1]) % n, (i[..., 2] + k[2]) % n]
        return out


def step(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a * (1 - t[..., None]) + b * t[..., None]


def relief(height, sheet, wraps=(True, True)):
    """The picture of the normals of a height in metres: green is up in the picture. Edges are
    worn round and never steep, or every stone has a black line drawn round it."""
    reach = max(1, round(0.006 * sheet.w / sheet.wide))
    for axis in (0, 1):
        for _ in range(2):
            height = sum(np.roll(height, k, axis) if wraps[1 - axis] else
                         np.take(height, np.clip(np.arange(height.shape[axis]) - k, 0, height.shape[axis] - 1), axis)
                         for k in range(-reach, reach + 1)) / (2 * reach + 1)
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * sheet.w / (2 * sheet.wide)
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * sheet.h / (2 * sheet.high)
    if not wraps[0]:
        dx[:, [0, -1]] = 0
    if not wraps[1]:
        dy[[0, -1]] = 0
    soft = 1 / np.sqrt(1 + (dx * dx + dy * dy) / 0.50**2)
    dx, dy = dx * soft, dy * soft
    n = np.stack([-dx, dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return np.uint8(np.clip(n * 127.5 + 128, 0, 255))


def rubble(sheet, joint, sid, count, proud=0.011, bricks=0.0):
    """Colour and height of ochre rubble in lime."""
    r = sheet.r
    ragged = joint + 0.010 * sheet.noise(0.035) + 0.006 * sheet.noise(0.014)
    face = step(ragged, 0.001, 0.022)
    light = np.clip(r.normal(0, 0.11, count), -0.24, 0.24)
    warm = np.clip(r.normal(0, 0.03, count), -0.07, 0.07)
    tone = np.array([123, 104, 81], F) * (1 + light[:, None]) * np.stack(
        [1 + warm, np.ones(count), 1 - 1.5 * warm], 1)
    tone[r.random(count) < bricks] *= np.array([1.05, 0.93, 0.86], F)
    grain = sheet.clouds(0.05, 0.022, 0.011)
    cloud = sheet.clouds(1.3, 0.5, 0.2)
    rgb = tone[sid].astype(F) * (1 + 0.30 * grain + 0.24 * cloud)[..., None]
    lime = np.array([138, 124, 103], F) * (1 + 0.20 * grain + 0.12 * cloud)[..., None]
    gone = step(sheet.clouds(0.7, 0.25), -0.05, 0.45)
    lime *= (1 - 0.30 * gone)[..., None]
    rgb = mix(lime, rgb, face)
    rgb *= (1 - 0.13 * (1 - step(joint, 0.012, 0.050)) * face)[..., None]
    pock = step(sheet.noise(0.045) * 0.6 + sheet.noise(0.018) * 0.6, 0.42, 0.80) * face
    rgb *= (1 - 0.30 * pock)[..., None]
    tilt = r.normal(0, 0.007, count).astype(F)[sid]
    height = face * (proud + tilt) + 0.0045 * grain * (0.4 + face) - 0.006 * gone * (1 - face)
    height += 0.006 * sheet.noise(0.12) * face + 0.003 * sheet.noise(0.05) * face - 0.005 * pock
    return rgb, height


def stone():
    s = Sheet(2048, 2048, 5.0, 5.0, 811)
    joint, sid, count = s.stones((0.10, 0.21), (0.13, 0.46), 0.030)
    rgb, height = rubble(s, joint, sid, count, 0.010, 0.10)
    # What is left of the old render: brown, and the stones are faint in it.
    left = step(s.clouds(1.25, 0.45, 0.15, 0.05), -0.04, 0.12)
    cloud, grain = s.clouds(0.9, 0.3, 0.1), s.clouds(0.05, 0.02, 0.01)
    earth = np.array([127, 102, 74], F) * (1 + 0.24 * cloud + 0.24 * grain)[..., None]
    earth *= (1 - 0.16 * (1 - step(joint, 0.0, 0.04)))[..., None]
    rgb = mix(rgb, earth, 0.88 * left)
    height = height * (1 - 0.62 * left) + left * (0.013 + 0.004 * cloud + 0.003 * grain)
    # A breath of salt here and there, as in every wall of this house.
    bloom = step(s.clouds(1.4, 0.5, 0.16, 0.05), 0.12, 0.55) * 0.42
    rgb = mix(rgb, np.array([176, 168, 152], F) * (1 + 0.1 * s.noise(0.02))[..., None], bloom)
    damp = step(s.clouds(2.5, 0.9), 0.1, 0.6)
    rgb *= (1 - 0.22 * damp)[..., None]
    return {"gaunt_stone": (rgb, True), "gaunt_stone_relief": (relief(height, s), False)}


def z_of(sheet):
    """Which Z of the room is under every pixel."""
    return sheet.place[..., 2]


def salt():
    s = Sheet(4096, 2048, plan.salt_metres(), plan.SALT_ARC, 47)
    # Which place of the wall is under every pixel.
    along = np.linspace(*plan.SALT, 4000)
    z = np.interp((np.arange(s.w) + 0.5) / s.w, plan.salt_along(along), along)
    foot = -0.45
    y = np.linspace(foot, plan.HOUSE, 500)
    zz, yy = np.meshgrid(z, y, indexing="ij")
    out = plan.belly(zz, yy)
    arc = np.concatenate([np.zeros((len(zz), 1)), np.cumsum(np.hypot(np.diff(out, axis=1), np.diff(yy, axis=1)), 1)], 1)
    up = (s.high - s.y).astype(float)
    Y, D = np.empty((s.h, len(zz)), F), np.empty((s.h, len(zz)), F)
    for i in range(len(zz)):
        Y[:, i], D[:, i] = np.interp(up, arc[i], y), np.interp(up, arc[i], out[i])
    s = Hull(s.w, s.h, s.wide, s.high, 47, np.stack([D, Y, np.broadcast_to(z, Y.shape)], -1))

    joint, sid, count = s.stones((0.14, 0.26), (0.20, 0.55), 0.022)
    rgb, height = rubble(s, joint, sid, count)
    grain = s.clouds(0.045, 0.02, 0.01)
    cloud = s.clouds(1.1, 0.45, 0.18, 0.07)
    # On the bellies the old render still holds: brown, pitted, with the stones faint in it.
    render = step(D + 0.10 * cloud, 0.10, 0.30)
    flaked = step(s.clouds(0.8, 0.3, 0.1), 0.26, 0.40)
    render *= 1 - 0.85 * flaked
    earth = np.array([139, 123, 103], F) * (1 + 0.26 * cloud + 0.20 * grain)[..., None]
    earth *= (1 + 0.10 * s.noise(0.35, 0.9))[..., None]
    pit = step(s.noise(0.035) * 0.6 + s.noise(0.016) * 0.6, 0.36, 0.72)
    pit *= 0.35 + 0.65 * step(s.noise(0.5), -0.3, 0.4)
    earth *= (1 - 0.24 * pit)[..., None]
    fault = np.abs(s.noise(0.9) + 0.45 * s.noise(0.3) + 0.16 * s.noise(0.08))
    crack = (1 - step(fault, 0.003, 0.018)) * step(s.noise(0.8), 0.15, 0.55)
    earth *= (1 - 0.26 * crack)[..., None]
    # Where it is thin the stones beneath still show.
    earth *= (1 - 0.13 * (1 - step(joint, 0.0, 0.035)) * step(s.noise(0.7), -0.2, 0.3))[..., None]
    rgb = mix(rgb, earth, render)
    height = height * (1 - 0.60 * render) + render * (0.012 + 0.004 * cloud - 0.007 * pit - 0.012 * crack + 0.002 * grain)

    # The salt comes out where the wall is wet and runs down from there.
    under = np.gradient(D, axis=0)          # grows downwards: the wall leans in
    under = step(-under * s.h / s.high, 0.15, 0.9) * step(D, 0.03, 0.2)
    low = step(2.35 - Y + 0.7 * cloud, 0.0, 0.9) * step(Y - 0.02 + 0.25 * cloud, 0.0, 0.5)
    source = 0.9 * step(cloud + 0.75 * under + 0.10 * s.noise(0.05), 0.28, 0.80)
    # From the lowest part of every belly it runs all the way to the floor.
    rim = step(under, 0.25, 0.8) * step(D, 0.02, 0.12) * step(2.35 - Y, 0.0, 0.5)
    source = np.maximum(source, rim * step(s.clouds(0.30, 0.11), -0.05, 0.30))
    # It has broken out in the middle of the bellies too, in a few large patches.
    patch = step(s.clouds(0.75, 0.28, 0.10, 0.04) + 0.22 * np.exp(-((z_of(s) + 5.6) / 0.8)**2), 0.12, 0.48) * step(D, 0.25, 0.5) * step(3.1 - Y, 0.0, 0.5)
    source = np.maximum(source, 0.95 * patch)
    # Between the bellies it is thickest.
    lobes = np.sort([d * np.clip(1 - ((z - zc) / a)**2, 0, 1) for zc, _, a, _, d in plan.BELLIES], 0)
    crease = step(lobes[-2] / np.maximum(lobes[-1], 0.2), 0.55, 1.0).astype(F)[None] * step(D, 0.1, 0.3)
    source = np.maximum(source, 0.8 * crease * step(cloud + 0.3, 0.0, 0.6))
    run = s.noise(0.16, 6.0) * 0.60 + s.noise(0.055, 3.5) * 0.55 + s.noise(0.022, 1.6) * 0.40
    # On the straight wall it stands in runs, a hand wide or less, with bare stone between.
    streak = step(run + 0.60 * s.clouds(0.7, 0.25, 0.09), -0.62, 0.34)
    source = np.maximum(source, step(low + 0.50 * s.clouds(0.6, 0.2, 0.07), 0.18, 1.05) * (0.46 + 0.54 * streak))
    source *= 1 - 0.38 * (1 - streak) * (1 - step(D, 0.10, 0.30))
    fade = 0.007 * np.exp(-4.4 * np.clip(run, -0.6, 1.0)) + 0.0003
    # A few thin runs start high on the bellies.
    spots = step(s.noise(0.09), 0.62, 0.8) * step(D, 0.15, 0.4) * step(s.noise(0.7), 0.0, 0.4)
    source = np.maximum(source, 0.75 * spots)
    wet = np.empty_like(source)
    level = np.zeros(s.w, F)
    for j in range(s.h):
        level = np.maximum(source[j], level - fade[j])
        wet[j] = level
    crust = np.clip(wet * (0.80 + 0.95 * s.clouds(0.30, 0.13, 0.05, 0.018)), 0, 1)
    crust = step(crust, 0.12, 0.95) * (1 - 0.06 * (1 - step(joint, 0.0, 0.03)) * (1 - render))
    white = np.array([222, 218, 208], F) * (1 + 0.10 * grain + 0.07 * cloud)[..., None]
    grey = np.array([176, 167, 150], F) * (1 + 0.12 * grain)[..., None]
    rgb = mix(rgb, grey, step(crust, 0.03, 0.50) * 0.68)
    rgb = mix(rgb, white, step(crust, 0.38, 1.0) * 0.86)
    # A crust fills the joints and has a face of its own.
    thick = step(crust, 0.25, 0.9)
    height = height * (1 - 0.80 * thick) + thick * (0.020 + 0.007 * s.noise(0.09, 0.30) + 0.006 * s.noise(0.035, 0.10) + 0.003 * s.noise(0.014))
    # Damp and dark along the foot, and in the shade right under the bellies.
    damp = step(0.34 - Y + 0.16 * cloud, 0, 0.4) * (1 - 0.92 * step(crust, 0.05, 0.5))
    rgb *= 1 - np.array([0.40, 0.44, 0.50], F) * damp[..., None]
    return {"gaunt_salt_wall": (rgb, True), "gaunt_salt_wall_relief": (relief(height, s, (False, False)), False)}


FLOOR = (20.0, 5.6)     # metres along the passage, where the picture repeats, and across it


def floor():
    s = Sheet(4096, 1024, *FLOOR, 1203)
    # The rows lie across the way, as horses want them: turn the sheet for the stones.
    t = Sheet(1024, 4096, FLOOR[1], FLOOR[0], 1204)
    joint, sid, count = t.stones((0.40, 0.74), (0.42, 0.98), 0.042)
    joint, sid = joint.T, sid.T
    r = s.r
    grain, cloud = s.clouds(0.05, 0.02, 0.01), s.clouds(1.5, 0.5, 0.2)
    face = step(joint + 0.006 * s.noise(0.05) + 0.004 * s.noise(0.02), 0.002, 0.020)
    light = np.clip(r.normal(0, 0.075, count), -0.16, 0.18)
    warm = np.clip(r.normal(0, 0.018, count), -0.04, 0.04)
    tone = np.array([101, 101, 101], F) * (1 + light[:, None]) * np.stack([1 + warm, np.ones(count), 1 - warm], 1)
    rgb = tone[sid].astype(F) * (1 + 0.20 * grain + 0.14 * cloud)[..., None]
    mud = np.array([58, 47, 35], F) * (1 + 0.25 * grain)[..., None]
    rgb = mix(mud, rgb, face)
    dome = np.minimum(joint, 0.11) / 0.11
    height = 0.020 * np.sqrt(np.clip(dome, 0, 1)) + 0.004 * grain * face + r.normal(0, 0.004, count).astype(F)[sid] * face
    # The slabs are split, not sawn: they ripple, and some have cracked across.
    height += (0.006 * s.noise(0.24) + 0.0045 * s.noise(0.085, 0.06) + 0.0022 * s.noise(0.035)) * face
    fault = np.abs(s.noise(0.8) + 0.4 * s.noise(0.25) + 0.15 * s.noise(0.07))
    crack = (1 - step(fault, 0.003, 0.014)) * step(s.noise(0.7), 0.25, 0.6) * face
    height -= 0.006 * crack
    rgb *= (1 - 0.28 * crack)[..., None]
    across = s.y[:, None] / s.high        # 0 at the wall with the salt, 1 at the other
    # Wear: feet and wheels keep the middle clean and hollow.
    worn = np.exp(-((across - 0.55) / 0.26)**2)
    rough = 0.42 + 0.10 * grain + 0.10 * cloud - 0.13 * worn
    puddle = step(cloud + 0.25 * worn - 0.35 * dome * 0.4, 0.12, 0.42)
    rough = rough * (1 - puddle) + 0.26 * puddle
    rough = np.where(face < 0.5, np.maximum(rough, 0.30), rough)
    height *= 1 - 0.55 * puddle
    rgb *= (1 - 0.30 * puddle)[..., None]
    # Chaff and dirt against the walls, and the salt that is spilt under the sacks.
    dirt = step(np.abs(across - 0.52) - 0.33 + 0.16 * s.clouds(0.8, 0.3, 0.1), 0.0, 0.14)
    # Before the sacks by the post it is all trodden mud and straw.
    here = (s.x[None] - plan.SACKS_Z + 0.5 * s.clouds(1.2, 0.4)) % s.wide
    here = np.minimum(here, s.wide - here)
    pen = step(1.75 - here, 0.0, 0.7) * step(0.66 - across + 0.22 * s.clouds(0.9, 0.3, 0.1), 0.0, 0.22)
    dirt = np.maximum(dirt, pen * step(s.clouds(0.5, 0.17, 0.06), -0.42, 0.10))
    rgb = mix(rgb, np.array([84, 66, 45], F) * (1 + 0.4 * grain)[..., None], 0.75 * dirt)
    straw = np.zeros_like(across + s.x[None])
    for _ in range(5200):
        x0, y0 = r.uniform(0, s.w), r.uniform(0, s.h)
        turn, long = r.uniform(0, np.pi), r.uniform(8, 26)
        k = np.arange(int(long))
        xs, ys = (x0 + k * np.cos(turn)).astype(int) % s.w, (y0 + k * np.sin(turn)).astype(int)
        ok = (ys >= 0) & (ys < s.h)
        straw[ys[ok], xs[ok]] = r.uniform(0.5, 1)
    straw *= step(dirt + 0.18, 0.2, 0.6)
    rgb = mix(rgb, np.array([150, 122, 74], F), 0.8 * straw)
    spilt = step(0.19 - across + 0.24 * s.clouds(1.1, 0.4, 0.13, 0.05), 0.0, 0.16)
    crumbs = step(s.noise(0.03) + 0.5 * s.noise(0.014), 0.42, 0.8) * step(0.52 - across + 0.2 * cloud, 0, 0.25)
    white = np.clip(spilt * (0.72 + 0.5 * s.clouds(0.12, 0.04)) + 0.6 * crumbs, 0, 1)
    rgb = mix(rgb, np.array([205, 201, 190], F) * (1 + 0.10 * grain)[..., None], white)
    rough = np.clip(rough + 0.45 * dirt + 0.55 * white + 0.3 * straw, 0.07, 0.95)
    height += 0.010 * spilt + 0.004 * dirt + 0.003 * straw
    gloss = np.stack([np.full_like(rough, 255), rough * 255, np.zeros_like(rough)], -1)
    return {"gaunt_floor": (rgb, True), "gaunt_floor_relief": (relief(height, s, (True, False)), False),
            "gaunt_floor_wet": (gloss, False)}


def ktx2(picture, colour):
    """RGBA8 with the whole mip chain; colours are averaged in linear light."""
    data = np.dstack([picture, np.full(picture.shape[:2], 255, np.uint8)])
    light = data.astype(F) / 255
    if colour:
        light[..., :3] **= 2.2
    levels = []
    while True:
        out = light.copy()
        if colour:
            out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        levels.append((subprocess.check_output(["zstd", "-q", "-T2", "-15", "-c"], input=raw), len(raw)))
        h, w = light.shape[:2]
        if h == w == 1:
            break
        if h > 1:
            light = light.reshape(h // 2, 2, w, 4).mean(1)
        if w > 1:
            light = light.reshape(light.shape[0], w // 2, 2, 4).mean(2)
    h, w = picture.shape[:2]
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2 if colour else 1, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31 if colour else 15]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(levels)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q", 43 if colour else 37, 1, w, h, 0, 0, 1, len(levels), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(levels):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("which", nargs="*", default=["stone", "salt", "floor"])
    p.add_argument("--png", type=Path, help="write PNG pictures here too")
    a = p.parse_args()
    for which in a.which:
        for name, (picture, colour) in {"stone": stone, "salt": salt, "floor": floor}[which]().items():
            picture = np.uint8(np.clip(picture + 0.5 if picture.dtype != np.uint8 else picture, 0, 255))
            (OUT / f"{name}.ktx2").write_bytes(ktx2(picture, colour))
            if a.png:
                from PIL import Image
                a.png.mkdir(parents=True, exist_ok=True)
                Image.fromarray(picture).save(a.png / f"{name}.png")
            print(name, picture.shape, "mean", picture.reshape(-1, 3).mean(0).round(), (OUT / f"{name}.ktx2").stat().st_size)
