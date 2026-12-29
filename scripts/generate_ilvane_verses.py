# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow", "scipy"]
# ///
"""Cut the strokes round the squint of the anchoress: one for each verse she and those before her have
paid for honest news, five and five.

    uv run scripts/generate_ilvane_verses.py assets/textures [--png DIRECTORY]

The picture has sixteen groups of strokes, four to a side, each cut into the stone with its own relief: four that
are all but worn away, five of middle age, four new ones with a pale edge, and three by children. Without
--png it also writes `src/city/ilvane/verses.rs`, which says where on the wall each group is. They are
cut in the face of a stone and never across a joint, close by the opening and fewer farther out."""
import argparse, subprocess
from pathlib import Path

import numpy as np
from scipy import ndimage

from generate_ilvane_stone import ashlar_stones, bytes_, ktx2, relief

f32 = np.float32
# Four by four groups, each in a square of so many metres.
SIDE, CELL_M = 4, 0.1536
OLD, MIDDLE, NEW, CHILD = range(0, 4), range(4, 9), range(9, 13), range(13, 16)
# As in `cell.rs`: the picture of the ashlar on the last wall begins here, and is so large.
SHIFT, ASHLAR_M = (0.37, 0.58), 5.4
SQUINT = ((9.97, 10.63), (1.40, 1.72))
# What lies before the wall there: the shelf, the opening with its sides, and the long stones over it.
TAKEN = [((9.84, 10.76), (1.27, 1.44)), ((9.93, 10.67), (1.36, 1.76)), ((9.66, 10.83), (1.70, 2.10)),
         # And where people chalk, which is left to them (`chalk_lies_on_stone`).
         ((9.365 - 0.19, 9.615 + 0.19), (1.46 - 0.19, 1.46 + 0.19))]
# The putlog hole, and the stones of the corner.
WALL = ((8.75, 11.08), (0.50, 2.12))


def blot(n, seed, wave):
    """Smooth noise from -1 to 1 over a square of n pixels."""
    a = np.random.default_rng(seed).normal(0, 1, (n, n)).astype(f32)
    a = ndimage.gaussian_filter(a, wave, mode="wrap")
    return a / (3 * a.std())


def group(kind, seed, n):
    """How deep one group is cut, in metres, and how pale its edges are."""
    r = np.random.default_rng(seed)
    y, x = (np.mgrid[0:n, 0:n].astype(f32) + 0.5) / n * CELL_M - CELL_M / 2
    y = -y
    child = kind == "child"
    count = 5 if r.random() < 0.8 and not child else int(r.integers(3, 6))
    lines, gap = [], r.uniform(0.0140, 0.0170)
    for k in range(min(count, 4)):
        long = r.uniform(0.050, 0.064) if not child else r.uniform(0.026, 0.052)
        at = (k - 1.5) * gap + r.normal(0, 0.0012 if not child else 0.0032)
        foot = -0.030 + r.normal(0, 0.003 if not child else 0.007)
        slant = r.normal(0.06, 0.035 if not child else 0.16)
        lines.append(((at, foot + long), (at - slant * long, foot), r.normal(0, 0.0012)))
    if count == 5:
        lines.append(((-0.034, r.uniform(-0.016, -0.006)), (0.034, r.uniform(0.008, 0.020)), r.normal(0, 0.0015)))
    rough, fine = blot(n, seed + 100, n / 45), blot(n, seed + 200, n / 130)
    deep = np.zeros((n, n), f32)
    pale = np.zeros((n, n), f32)
    most = dict(old=0.0011, middle=0.0024, new=0.0032, child=0.0017)[kind]
    for (ax, ay), (bx, by), bow in lines:
        dx, dy = bx - ax, by - ay
        long = np.hypot(dx, dy)
        t = ((x - ax) * dx + (y - ay) * dy) / long**2
        s = np.clip(t, 0, 1)
        side = ((x - ax) * dy - (y - ay) * dx) / long + bow * np.sin(np.pi * s) + 0.0006 * rough
        off = np.hypot(side, np.maximum(np.abs(t - 0.5) - 0.5, 0) * long)
        # The point goes in with a blow and leaves in a scratch.
        half = r.uniform(0.0022, 0.0030) * (0.35 + 0.65 * np.clip((1.02 - s) / 0.45, 0, 1) ** 0.7) * np.clip(0.4 + s / 0.10, 0, 1)
        half = half * (1 + 0.35 * rough + 0.25 * fine) * (0.8 if child else 1)
        cut = np.clip(1 - off / np.maximum(half, 1e-5), 0, 1)
        deep = np.maximum(deep, most * cut**0.8 * r.uniform(0.75, 1.1))
        # Its edges have broken away, more on the side that the hammer came from.
        edge = np.clip(1 - np.abs(off - half * 1.15) / 0.0014, 0, 1) * np.where(side > 0, 1.0, 0.25)
        pale = np.maximum(pale, edge * np.clip(0.75 + 1.1 * rough + 0.6 * fine, 0, 1))
    if kind in ("old", "middle"):
        # Hands, cloth and weather have rubbed it down, and parts of it are gone.
        keep = np.clip((0.68 if kind == "middle" else 0.34) + 1.25 * blot(n, seed + 300, n / 9) + 0.35 * rough, 0, 1)
        deep = ndimage.gaussian_filter(deep, (0.0006 if kind == "middle" else 0.0013) / CELL_M * n) * keep
        pale = pale * keep * (0.35 if kind == "middle" else 0.0)
    return deep, pale * (0.55 if child else 1), most


def sheet(n=1024):
    """The colour with how much of it there is, and the relief."""
    m = n // SIDE
    rgba, high = np.zeros((n, n, 4), f32), np.zeros((n, n), f32)
    kinds = ["old"] * len(OLD) + ["middle"] * len(MIDDLE) + ["new"] * len(NEW) + ["child"] * len(CHILD)
    for k, kind in enumerate(kinds):
        deep, pale, most = group(kind, 7100 + 13 * k, m)
        there = {"old": 0.60, "middle": 0.80, "new": 0.92, "child": 0.76}[kind]
        dark = np.clip(deep / most * 1.5, 0, 1) * there
        light = pale * {"old": 0, "middle": 0.28, "new": 0.66, "child": 0.38}[kind] * (1 - np.clip(deep / most * 2.5, 0, 1))
        a = np.clip(dark + light, 0, 1)
        # The bottom is in shade, and soot has settled in it. The broken edge has the colour of clean stone.
        floor = np.array([54, 46, 37], f32) + (np.array([86, 76, 62], f32) - np.array([54, 46, 37], f32)) * (1 - np.clip(deep / most, 0, 1))[..., None]
        rgb = (floor * dark[..., None] + np.array([178, 166, 143], f32) * light[..., None]) / np.maximum(a, 1e-4)[..., None]
        # What cannot be seen has the colour of its neighbours, or a dark seam shows from afar.
        rgb = np.where(a[..., None] > 0.01, rgb, np.array([92, 82, 68], f32))
        i, j = divmod(k, SIDE)
        part = np.s_[i * m:(i + 1) * m, j * m:(j + 1) * m]
        rgba[part] = np.dstack([rgb, a * 255])
        high[part] = 0.0003 * pale - deep
    return rgba, relief(high, SIDE * CELL_M, 1.0)


def places(seed=211):
    """Where on the wall each group is: along it, up, how large, how turned, and which one it is."""
    _, sid, _, joint, _, _ = ashlar_stones()
    n = sid.shape[0]
    pixel = lambda v: (np.round(np.asarray(v) % 1 * n - 0.5).astype(int)) % n

    def on_one_stone(u, y, half):
        us, ys = np.meshgrid(np.linspace(-half[0], half[0], 11) + u, np.linspace(-half[1], half[1], 9) + y)
        i, j = pixel(SHIFT[1] - ys / ASHLAR_M), pixel(SHIFT[0] + us / ASHLAR_M)
        return (sid[i, j] == sid[i[0, 0], j[0, 0]]).all() and joint[i, j].min() > 0.005

    r = np.random.default_rng(seed)
    found = []

    def put(u, y, spacing, half, size, which):
        clear = all(not (a[0] - half[0] < u < a[1] + half[0] and b[0] - half[1] < y < b[1] + half[1]) for a, b in TAKEN)
        inside = WALL[0][0] + half[0] < u < WALL[0][1] - half[0] and WALL[1][0] < y < WALL[1][1] - half[1]
        if clear and inside and all(np.hypot((u - p[0]), 1.1 * (y - p[1])) > (spacing + p[5]) / 2 for p in found) and on_one_stone(u, y, half):
            found.append((u, y, size, r.normal(0, 0.05), which, spacing))

    # The children come first, for they are low down where nobody else cuts.
    for _ in range(4000):
        if len(found) < 8:
            put(r.normal(10.28, 0.26), r.uniform(0.62, 0.96), 0.125, (0.034, 0.030), r.uniform(0.80, 1.0), int(r.choice(CHILD)))
    for _ in range(30000):
        u, y = r.uniform(*WALL[0]), r.uniform(0.98, WALL[1][1])
        away = np.hypot(max(SQUINT[0][0] - u, u - SQUINT[0][1], 0), max(SQUINT[1][0] - y, y - SQUINT[1][1], 0))
        if r.random() > np.exp(-((away / 0.46) ** 2.4)):
            continue
        # The first had the best places. The newest had to go where there was room.
        ages = [0.42, 0.38, 0.20] if away < 0.3 else [0.28, 0.32, 0.40]
        which = int(r.choice([OLD, MIDDLE, NEW][r.choice(3, p=ages)]))
        size = r.uniform(0.70, 0.92)
        put(u, y, 0.057 + 0.32 * (away / 0.7) ** 2.3, (0.036 * size, 0.033 * size), size, which)
    return [p[:5] for p in found]


def table(found):
    rows = "".join(f"    ([{u:.3f}, {y:.3f}], {size:.2f}, {turn:.3f}, [{k % SIDE}., {k // SIDE}.]),\n" for u, y, size, turn, k in found)
    return f'''//! Where the strokes round the squint are cut. `scripts/generate_ilvane_verses.py` wrote this
//! together with their picture.

/// So many groups to a side of the picture, and how large the square of each is, in metres.
pub(super) const SIDE: f32 = {SIDE}.;
pub(super) const CELL_M: f32 = {CELL_M};

/// The middle of a group along the wall and up, its size, how it is turned, and its column and row
/// in the picture.
pub(super) const VERSES: [([f32; 2], f32, f32, [f32; 2]); {len(found)}] = [
{rows}];
'''


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    p.add_argument("--png", type=Path, help="write plain pictures there instead")
    a = p.parse_args()
    rgba, bumps = sheet()
    found = places()
    print(len(found), "groups")
    pictures = [("", bytes_(rgba), False), ("_relief", bytes_((bumps * 0.5 + 0.5) * 255), True)]
    for end, data, linear in pictures:
        if a.png:
            from PIL import Image
            Image.fromarray(data).save(a.png / f"ilvane_verses{end}.png")
        else:
            (a.out / f"ilvane_verses{end}.ktx2").write_bytes(ktx2(data, linear))
    if a.png:
        (a.png / "verses.rs").write_text(table(found))
    else:
        to = Path(__file__).parent.parent / "src/city/ilvane/verses.rs"
        to.write_text(table(found))
        subprocess.run(["rustfmt", "--edition", "2024", to], check=True)


if __name__ == "__main__":
    main()
