# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy==2.5.5", "pillow"]
# ///
"""Make the limestone of the Lanthorn: worn ashlar, 9.6 m to the tile, seamless both ways."""
import argparse, subprocess
from pathlib import Path
from struct import pack
import numpy as np

N, SPAN = 2048, 9.6


def make(seed=39011):
    r = np.random.default_rng(seed)
    f32 = np.float32

    def noise(w, h=None):
        """Smooth noise with whole periods across the tile."""
        h = h or w
        a = r.uniform(-1, 1, (h, w)).astype(f32)
        x, y = np.arange(N, dtype=f32) * w / N, np.arange(N, dtype=f32) * h / N
        ix, iy = x.astype(int), y.astype(int)
        s = lambda t: t * t * (3 - 2 * t)
        tx, ty = s(x - ix), s(y - iy)
        row = a[:, ix % w] * (1 - tx) + a[:, (ix + 1) % w] * tx
        return row[iy % h] * (1 - ty[:, None]) + row[(iy + 1) % h] * ty[:, None]

    # Courses of 0.30 to 0.58 m, stones of 0.4 to 1.3 m.
    hs = []
    while sum(hs) < SPAN - 0.3:
        hs.append(r.choice([0.30, 0.34, 0.38, 0.42, 0.46, 0.52, 0.58], p=[0.1, 0.16, 0.22, 0.2, 0.16, 0.1, 0.06]))
    hs = np.array(hs) * SPAN / sum(hs)
    edge = np.concatenate([[0], np.cumsum(hs)])
    yy = (np.arange(N) + 0.5) * SPAN / N
    xx = (np.arange(N) + 0.5) * SPAN / N
    wob_y = 0.006 * noise(24, 60) + 0.003 * noise(120)
    wob_x = 0.006 * noise(60, 24) + 0.003 * noise(120)
    X = (xx[None, :] + wob_x) % SPAN
    Y = (yy[:, None] + wob_y) % SPAN
    row = np.clip(np.searchsorted(edge, Y, side="right") - 1, 0, len(hs) - 1)
    near = np.full((N, N), 9.0, f32)
    sid = np.zeros((N, N), int)
    count = 0
    dy = np.minimum(Y - edge[row], edge[row + 1] - Y)
    toptop = Y - edge[row]
    for k, h in enumerate(hs):
        ls = []
        while sum(ls) < SPAN - 0.35:
            ls.append(r.uniform(0.95, 2.4) * min(h, 0.5) + 0.12)
        ls = np.array(ls) * SPAN / sum(ls)
        cuts = np.concatenate([[0], np.cumsum(ls)])
        off = r.uniform(0, SPAN)
        mask = row == k
        x = (X[mask] + off) % SPAN
        c = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, len(ls) - 1)
        near[mask] = np.minimum(x - cuts[c], cuts[c + 1] - x)
        sid[mask] = count + c
        count += len(ls)
    joint = np.minimum(near, dy)
    rag = 0.0035 * noise(300) + 0.003 * noise(700)
    j = joint + rag
    mortar = np.clip(1 - (j - 0.004) / 0.005, 0, 1)
    worn = np.clip(1 - (j - 0.008) / 0.045, 0, 1)

    # One stone from different depths of the quarry: the lightness differs, hardly the hue.
    light = np.clip(r.normal(0, 0.042, count), -0.09, 0.09) + r.choice([0, 0.09, -0.12], count, p=[0.9, 0.05, 0.05])
    warm = np.clip(r.normal(0, 0.011, count), -0.02, 0.026)
    tone = np.array([193, 182, 160], f32) * (1 + light[:, None]) * np.stack([1 + warm, np.ones(count), 1 - 1.6 * warm], 1)
    rgb = tone[sid].astype(f32)

    cloud = 0.5 * noise(7) + 0.3 * noise(17) + 0.2 * noise(41)
    grain = 0.45 * noise(128) + 0.35 * noise(400) + 0.35 * noise(1024)
    bed = noise(16, 220) * 0.6 + noise(40, 512) * 0.4            # the bedding of the stone
    pit = np.clip(noise(340) * 0.6 + noise(760) * 0.6 - 0.42, 0, 1) * 2.2 * (r.uniform(0.2, 1, count).astype(f32))[sid]
    shade = 1 + 0.055 * cloud + 0.05 * grain + 0.035 * bed * (r.uniform(0, 1.6, count).astype(f32))[sid]
    shade -= 0.23 * pit
    shade -= 0.11 * worn  # darker at the edges, where water stands
    shade += 0.05 * np.clip(1 - np.abs(toptop - 0.022) / 0.012, 0, 1) * (1 - mortar)  # a light upper edge
    rgb *= shade[..., None]
    lime = np.array([176, 168, 150], f32) * (1 + 0.08 * grain + 0.06 * cloud)[..., None]
    gone = np.clip(noise(26) * 0.9 + noise(60) * 0.7 - 0.1, 0, 1)  # weathered joints
    lime *= (1 - 0.42 * gone - 0.14)[..., None]
    rgb = rgb * (1 - mortar[..., None]) + lime * mortar[..., None]
    # Faint upright runs. The large stains are painted into the mesh, see `weather`.
    run = np.clip(noise(90, 6) * 0.4 + noise(37, 4) * 0.5 + 0.45 * cloud + 0.1 * grain, -0.3, 1)
    rgb *= (1 - 0.10 * run)[..., None]
    lichen = np.clip(noise(34) + 0.8 * noise(90) + 0.4 * grain - 0.95, 0, 1) * 1.2
    rgb = rgb * (1 - 0.3 * lichen[..., None]) + np.array([150, 150, 128], f32) * 0.3 * lichen[..., None]

    return np.uint8(np.clip(rgb + 0.5, 0, 255))


def ktx2(rgb):
    """RGBA8 with the whole mip chain, averaged in linear light. Takes three channels or four."""
    data = rgb if rgb.shape[2] == 4 else np.dstack([rgb, np.full(rgb.shape[:2], 255, np.uint8)])
    light = data.astype(np.float32) / 255
    light[..., :3] **= 2.2
    levels = []
    while True:
        out = light.copy()
        out[..., :3] **= 1 / 2.2
        raw = np.uint8(np.clip(out * 255 + 0.5, 0, 255)).tobytes()
        levels.append((subprocess.check_output(["zstd", "-q", "-T2", "-19", "-c"], input=raw), len(raw)))
        n = light.shape[0]
        if n == 1:
            break
        light = light.reshape(n // 2, 2, n // 2, 2, 4).mean(axis=(1, 3))
    size = rgb.shape[0]
    dfd = pack("<IIHH4B4B8B", 92, 0, 2, 88, 1, 1, 2, 0, *([0] * 4), 4, *([0] * 7))
    for k, kind in enumerate([0, 1, 2, 31]):
        dfd += pack("<HBBIII", 8 * k, 7, kind, 0, 0, 255)
    after = 80 + 24 * len(levels)
    head = b"\xabKTX 20\xbb\r\n\x1a\n" + pack("<13I2Q", 43, 1, size, size, 0, 0, 1, len(levels), 2, after, len(dfd), 0, 0, 0, 0)
    index, pixels = b"", b""
    for blob, raw in reversed(levels):
        index = pack("<QQQ", after + len(dfd) + len(pixels), len(blob), raw) + index
        pixels += blob
    return head + index + dfd + pixels


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path)
    p.add_argument("--png", type=Path)
    a = p.parse_args()
    rgb = make()
    if a.png:
        from PIL import Image
        Image.fromarray(rgb).save(a.png)
    a.out.write_bytes(ktx2(rgb))
    print("mean", rgb.reshape(-1, 3).mean(0), "bytes", a.out.stat().st_size)
