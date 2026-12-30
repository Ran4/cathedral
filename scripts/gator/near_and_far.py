# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""The wall under the Dawn Bearer from straight before it, near and far form, with the shade that is in the packed file. How light is each thing?

    uv run --script scripts/gator/near_and_far.py [PICTURE.png]

The simple form takes over at once at 95 m, so each light should be between 0.9 and 1.1 of the near one. `MEANS` in
scripts/tally/trialwall.py has its colours: times near / far, and then `pack.py -- --fronts dawn_bearer_wall --far`.
"""
import sys
from pathlib import Path
from struct import unpack_from

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/tally"))
sys.dont_write_bytecode = True
import fronts, streets, trialwall, far
A = {**far.ALBEDO, "dark": far.DARK, "plaster": fronts.PLASTER, "oak": np.array((.12, .085, .055)), "tile": np.array((.20, .10, .06))}
data = (ROOT / "assets/places/dawn_bearer_wall.bin").read_bytes(); mid = np.array(unpack_from("<2f", data, 8)); n = unpack_from("<I", data, 28)[0]; at = 32
made = [m for m in fronts.build(streets.STREETS["dawn_bearer_wall"]) if m[1] == fronts.TERRACES]; H = {m[0].house: m[0] for m in made}
S = 40; L = np.array((.2126, .7152, .0722)); lines = trialwall.LINES
sun = np.array([-.35, .75, .55]); sun /= np.linalg.norm(sun)
buf = {(f, st): None for f in (0, 1) for st in range(3)}
def layer(st):
    (ax, az), (bx, bz) = lines[st:st + 2]; w = int(np.hypot(bx - ax, bz - az) * S); return [np.full((int(9.5 * S), w), -9.), np.zeros((int(9.5 * S), w, 3))]
for k in buf: buf[k] = layer(k[1])
for _ in range(n):
    house = data[at:at+16].rstrip(b"\0").decode(); _, _, _, _, near, fr, *rows = unpack_from("<10I", data, at + 32); at += 88 + 4 * sum(c * w for c, w in zip(rows, (4, 6, 7, 5)))
    h = H[house]
    for k in range(near + fr):
        b = data[at:at+8].rstrip(b"\0").decode(); c, i = unpack_from("<2I", data, at + 8); at += 16
        p = np.frombuffer(data, "<f4", c * 3, at).reshape(-1, 3).astype(float); nr = np.frombuffer(data, "i1", c * 4, at + c * 12).reshape(-1, 4)[:, :3] / 127
        col = np.frombuffer(data, "u1", c * 4, at + c * 28).reshape(-1, 4)[:, :3] / 255 * 4; ix = np.frombuffer(data, "<u4", i, at + c * 32).reshape(-1, 3); at += c * 32 + i * 4
        for st in range(3):
            s = trialwall.wall(h, st); lift = h.under["lift"] - 13.6; d = p - s.o; u, o, y = d @ s.along, d @ s.out, p[:, 1] + lift; Z, C = buf[(int(k >= near), st)]
            light = .42 + .75 * np.maximum(0, np.stack([nr @ s.along, nr[:, 1], nr @ s.out], 1) @ sun); c3 = col * A.get(b, np.array((.3,) * 3)) * light[:, None]
            for t in ix:
                if nr[t].mean(0) @ s.out < .02 or abs(o[t]).max() > 2.2: continue
                q = np.stack([u[t] * S, (9.5 - y[t]) * S], 1); lo, hi = np.maximum(np.floor(q.min(0)).astype(int), 0), np.minimum(np.ceil(q.max(0)).astype(int) + 1, (Z.shape[1], Z.shape[0]))
                if (hi <= lo).any(): continue
                gx, gy = np.meshgrid(np.arange(lo[0], hi[0]) + .5, np.arange(lo[1], hi[1]) + .5); e = lambda a, b_: (b_[0] - a[0]) * (gy - a[1]) - (b_[1] - a[1]) * (gx - a[0])
                w0, w1, w2 = e(q[1], q[2]), e(q[2], q[0]), e(q[0], q[1]); ar = w0 + w1 + w2
                if abs(ar.flat[0]) < 1e-9: continue
                inn = ((w0 >= 0) & (w1 >= 0) & (w2 >= 0)) | ((w0 <= 0) & (w1 <= 0) & (w2 <= 0)); W3 = np.stack([w0, w1, w2], -1) / ar[..., None]
                z = W3 @ o[t]; zz, cc = Z[lo[1]:hi[1], lo[0]:hi[0]], C[lo[1]:hi[1], lo[0]:hi[0]]; m = inn & (z > zz); zz[m] = z[m]; cc[m] = (W3 @ c3[t])[m]
def mean(f, st, a, b, y0, y1, hit=True):
    Z, C = buf[(f, st)]; sl = (slice(int((9.5 - y1) * S), int((9.5 - y0) * S)), slice(int(a * S), int(b * S))); z, c = Z[sl], C[sl]; m = z > -5
    return (c[m].mean(0) if m.any() else np.full(3, np.nan)), m.mean()
def tell(n, st, a, b, y0, y1):
    (p, i), (q, j) = mean(0, st, a, b, y0, y1), mean(1, st, a, b, y0, y1)
    print(f"{n:22} near {np.round(p, 4)} ({i:.2f}) far {np.round(q, 4)} ({j:.2f}) far/near {np.round(q / p, 2)} light {q @ L / (p @ L):.2f}")
for n_, (st, a, b, soil, top, what) in enumerate(trialwall.BAYS):
    g = soil - 13.6; foot = g + trialwall.LOW + .16
    if what == "lights":
        for i, kind in zip((-1, 0, 1), trialwall.LIGHTS[n_]):
            c = (a + b) / 2 + i * 1.95; tell(f"{n_} {(kind if isinstance(kind, str) else kind[4]) if kind else 'empty'}: pane", st, c - .56, c + .56, foot + .05, foot + 1.6); tell("     all of it", st, c - .84, c + .84, foot, foot + 2.7); tell("     stone beside it", st, c + .65, c + .84, foot, foot + 1.5)
        tell("     roof", st, a + .8, b - .8, top - 13.6 - 1.2, top - 13.6 + .1)
    else: tell(f"{n_} {what}", st, a, b, g + 1.9, top - 13.6 + .2)
if len(sys.argv) < 2:
    sys.exit()
from PIL import Image
rows_ = [np.concatenate([np.clip(buf[(f, st)][1] * 1.6, 0, 1) ** (1 / 2.2) for f in (0, 1)], 0) for st in range(3)]; w = max(r.shape[1] for r in rows_)
Image.fromarray((np.concatenate([np.pad(r, ((0, 6), (0, w - r.shape[1]), (0, 0)), constant_values=.15) for r in rows_], 0) * 255).astype(np.uint8)).save(sys.argv[1])
