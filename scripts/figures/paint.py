"""Paint one head: the portrait from the front, and its own skin and hair where no portrait reaches."""

import bpy
import numpy as np

import hair as locks_of
from field import Head, cast, gradient, smoothstep
from surface import (
    AXIS_F, EAR_BOX, EYE_BOX, HAIR_BOX, MOUTH_BOX, NECK_Y, PLAIN_BOX, SIZE, SKIN_ROWS,
    V_FOOT, V_TOP, ear_relief, gather, skin_uv,
)


def load(path):
    image = bpy.data.images.load(str(path))
    w, h = image.size
    pixels = np.empty(w * h * 4, np.float32)
    image.pixels.foreach_get(pixels)
    bpy.data.images.remove(image)
    return pixels.reshape(h, w, 4)[::-1, :, :3].astype(float) * 255


def blur(a, sigma, wrap=False):
    """Gaussian along both axes of the first two dimensions."""
    r = max(1, int(np.ceil(3 * sigma)))
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    for axis in (0, 1):
        n = a.shape[axis]
        i = np.arange(-r, n + r)
        i = i % n if wrap and axis == 1 else np.clip(i, 0, n - 1)
        b = np.take(a, i, axis=axis)
        out = np.zeros_like(a)
        for j, w in enumerate(k):
            out += w * np.take(b, np.arange(j, j + n), axis=axis)
        a = out
    return a


def shrink_blur(a, sigma):
    """A wide blur done on a smaller picture."""
    step = max(1, int(sigma / 4))
    if step == 1:
        return blur(a, sigma)
    h, w = a.shape[:2]
    small = blur(a, step * 0.6)[::step, ::step]
    small = blur(small, sigma / step)
    return resize(small, h, w, step)


def resize(a, h, w, step=None):
    y = np.arange(h) / step if step else (np.arange(h) + 0.5) * a.shape[0] / h - 0.5
    x = np.arange(w) / step if step else (np.arange(w) + 0.5) * a.shape[1] / w - 0.5
    return sample(a, *np.meshgrid(x, y))


def sample(a, x, y):
    h, w = a.shape[:2]
    x, y = np.clip(x, 0, w - 1.001), np.clip(y, 0, h - 1.001)
    i, j = x.astype(int), y.astype(int)
    s, t = x - i, y - j
    i1, j1 = np.minimum(i + 1, w - 1), np.minimum(j + 1, h - 1)
    if a.ndim == 3:
        s, t = s[..., None], t[..., None]
    return (a[j, i] * (1 - s) + a[j, i1] * s) * (1 - t) + (a[j1, i] * (1 - s) + a[j1, i1] * s) * t


def spread_colour(colour, weight):
    """Let the known colours run out over the unknown, nearest first."""
    out = colour * weight[..., None]
    have = weight.copy()
    for sigma in (2, 4, 8, 16, 32, 64, 110):
        w = shrink_blur(weight, sigma)
        c = shrink_blur(colour * weight[..., None], sigma)
        more = np.minimum(1 - have, np.clip(w / 0.25, 0, 1) if sigma < 110 else 1.0)
        out += more[..., None] * c / np.maximum(w, 1e-5)[..., None]
        have += more
    return out


def streaks(r, h, w, across, along, wrap=True):
    """Noise drawn out into strands, running down the picture."""
    total = np.zeros((h, w))
    for scale, weight in ((1.0, 0.45), (2.1, 0.35), (4.3, 0.3)):
        n, m = max(2, int(w / across * scale)), max(2, int(h / along * scale**0.5))
        a = r.normal(0, 1, (m + 1, n))
        a = np.concatenate([a, a[:, :1]], 1) if wrap else np.concatenate([a, a[:, -1:]], 1)
        y, x = np.mgrid[:h, :w]
        total += weight * sample(a, x / w * n, y / h * m)
    return total / 0.65


def combed(h, r, P, N, where):
    """Strands along the way the hair is combed, for a picture whose points lie at P on the head."""
    way = locks_of.combed(h)
    grains = [(size, weight, r.normal(0, 1, (40, 40, 40))) for size, weight in ((1.5, 0.30), (2.8, 0.40), (6.0, 0.45))]

    def noise(Q):
        total = np.zeros(len(Q))
        for size, weight, cells in grains:
            i = np.floor(Q / size).astype(int)
            t = Q / size - i
            for corner in np.ndindex(2, 2, 2):
                share = np.prod(np.where(corner, t, 1 - t), axis=1)
                total += weight * share * cells[tuple(((i + corner) % 40).T)]
        return total

    total = noise(P[where])
    for step in (1.8, -1.8):
        Q = P[where]
        for _ in range(22):
            at = (skin_uv(Q) * SIZE - 0.5).T
            Q, n = sample(P, *at), sample(N, *at)
            d = locks_of.flow(h, way, Q)
            Q = Q + step * locks_of.unit(d - n * (d * n).sum(1, keepdims=True))
            total += noise(Q)
    lines = np.zeros(P.shape[:2])
    lines[where] = 0.75 * total / total.std()
    return lines


def grain(r, h, w, size):
    return blur(r.normal(0, 1, (h, w)), size, wrap=True) * size * 3.5


# The people of the city, on the whole: the skin the sitters are drawn towards, and the colours
# of eyes among them, for every painting has the same grey-brown.
SKIN = np.array([150.0, 117.0, 84.0])
# The old paintings are brown all over, and so is the hair of the old in them. How far each has
# gone grey: hair the colour of the skin looks like no hair at all.
GREY = {2: 1.0, 6: 1.0, 11: 1.0, 19: 0.6, 37: 0.6, 16: 0.5, 22: 0.55}
EYES = [(92, 70, 46), (84, 88, 84), (104, 84, 52), (70, 86, 100), (72, 54, 38), (98, 96, 70)]


def even_light(portrait, head):
    """Take out most of the painter's own light and shade, for the game has a sun of its own."""
    y, x = np.mgrid[:256, :256]
    ys, ws = head.outline
    half = np.interp(head.Y(np.arange(256)), ys, ws, left=0, right=0) / head.sx
    inside = (np.abs(x - head.cx) < half[:, None] - 6).astype(float)
    grey = portrait.mean(2)
    low = blur(grey * inside, 13) / np.maximum(blur(inside, 13), 1e-3)
    mirror = sample(low, 2 * head.cx - x, y.astype(float))
    out = portrait * (1 + 0.85 * (np.clip(0.5 * (low + mirror) / np.maximum(low, 1), 0.7, 1.5) - 1))[..., None]
    # Then the shading that is the same on both sides, over the bare skin alone.
    line = np.interp(head.Y(np.arange(256)), head.hairline[::-1, 1], head.hairline[::-1, 0], left=head.hairline[-1, 0], right=0) / head.sx
    skin = inside * (np.abs(x - head.cx) < np.minimum(line, half - 8)[:, None])
    if head.beard:
        skin = skin * (y < head.ey - (head.nose_foot + 4) / head.sy)
    soft = blur(skin, 5) * skin
    grey = out.mean(2)
    low = blur(grey * skin, 20) / np.maximum(blur(skin, 20), 1e-3)
    level = np.median(low[skin > 0])
    out = out * (1 + 0.6 * soft * (np.clip(level / np.maximum(low, 1), 0.7, 1.6) - 1))[..., None]
    # Out towards the ears the painter's shadow is all there is. The game makes it black, so lift it.
    beside = soft * smoothstep(34, 52, np.abs(x - head.cx)) * (y > head.ey + 4)
    grey = out.mean(2)
    near = blur(grey * skin, 8) / np.maximum(blur(skin, 8), 1e-3)
    out = out * (1 + 0.8 * beside * (np.clip(level / np.maximum(near, 1), 0.85, 1.9) - 1))[..., None]
    # Bring sallow and flushed sitters halfway to the common skin, and quiet the children's rouge.
    tone = np.median(out[skin > 0], axis=0)
    shift = (SKIN / tone) ** 0.5
    out = out * (1 + (shift / (shift @ [0.3, 0.6, 0.1]) - 1) * inside[..., None])
    if head.child:
        chroma = out / np.maximum(out.mean(2, keepdims=True), 1)
        wide = blur(chroma * skin[..., None], 9) / np.maximum(blur(skin, 9), 1e-3)[..., None]
        calm = np.median(chroma[skin > 0], axis=0)
        out = out * (1 + 0.6 * soft[..., None] * (calm / np.maximum(wide, 0.2) - 1))
    return np.clip(0.6 * out + 0.4 * blur(out, 0.8), 0, 255)


def hoary(colour, how_far, tone):
    """The same light and dark, without the brown. What would still pass for skin goes a little darker."""
    light = colour @ [0.30, 0.59, 0.11]
    skin = tone @ [0.30, 0.59, 0.11]
    lift = 0.98 if np.median(light) > 0.95 * skin else 0.92
    grey = light[..., None] * np.array([1.015, 1.0, 0.965]) * lift
    return colour + (grey - colour) * np.asarray(how_far)[..., None]


def paint(index, folder):
    h = Head(index)
    r = np.random.default_rng(700 + index)
    portrait = even_light(load(folder / f"face_{index:02}.png"), h)

    # Where on the head each point of the picture lies, reckoned on a coarser grid.
    gh, gw = SKIN_ROWS // 2, SIZE // 2
    col = (np.arange(gw) + 0.5) * 2
    row = (np.arange(gh) + 0.5) * 2
    u = np.clip((col - 1) / (SIZE - 2), 0, 1) * 2 - 1
    around = np.sign(u) * gather(np.abs(u)) * np.pi
    v = V_TOP - row / SKIN_ROWS * (V_TOP - V_FOOT)
    A, V = np.meshgrid(around, v)
    A, V = A.ravel(), V.ravel()
    lift = np.where(V > 20, (V - 20) / 95, 0)
    O = np.column_stack([np.zeros(len(A)), np.minimum(V, 20), np.full(len(A), AXIS_F)])
    D = np.column_stack([np.cos(lift) * np.sin(A), np.sin(lift), np.cos(lift) * np.cos(A)])
    P = O + D * cast(h.field, O, D, 150, 3, 60, 12)[:, None]
    N = gradient(h.field, P, 0.6)
    depth = h.hair_depth(P)
    thick = h.hair(P)
    beard = h.beard_depth(P)
    Q = P + N * h.growth(P)[:, None]
    grid = lambda a: resize(a.reshape(gh, gw, *a.shape[1:]), SKIN_ROWS, SIZE)
    Q, N, depth, beard, P = grid(Q), grid(N), grid(depth), grid(beard), grid(P)

    # The portrait, laid on from the front.
    x, y = Q[..., 0], Q[..., 1]
    px, py = x / h.sx + h.cx, h.ey - y / h.sy
    shown = sample(portrait, px, py)
    facing = N[..., 2] / np.maximum(np.linalg.norm(N, axis=-1), 1e-6)
    ys, ws = h.outline
    edge = np.interp(y, ys, ws, left=0, right=0)
    edge = np.where((y < h.ear_top + 5) & (y > h.ear_foot - 5), np.minimum(edge, h.cheek + 1), edge)
    within = smoothstep(3.0, 9.0, edge - np.abs(x)) * (Q[..., 2] > 0) * smoothstep(h.chin - 4, h.chin + 5, y)
    known = smoothstep(0.30, 0.72, facing) * within
    # Skin painted at a slant is all shadow, but slanting hair is still the sitter's colour.
    locks = smoothstep(0.14, 0.40, facing) * within
    nose = (np.abs(x - h.nose_x) < h.nose_w + 3) & (y < 4) & (y > h.nose_foot - 3) & (Q[..., 2] > 70)
    known = np.where(nose, 1.0, known)

    # What the rest is made of.
    ragged = (0.5 if h.cut in ("parted", "back") else 1.3) * streaks(r, SKIN_ROWS, SIZE, 3.0, 10)  # no hairline is drawn with a ruler
    hairy = smoothstep(-2.0, 3.5, depth + ragged)
    src = lambda m, seen=known: spread_colour(shown, seen * m)
    skin = src((depth < -4) * (beard < 0.15) * 1.0)
    cheeks = (known > 0.9) & (depth < -4) & (beard < 0.1) & (np.abs(x) > 22) & (y < -10)
    tone = np.median(shown[cheeks], axis=0) * 0.6 + np.average(shown[(known > 0.9) & (depth < -4) & (beard < 0.1)], axis=0) * 0.4
    # Away from the face the skin settles to the sitter's own tone, a shade darker in the neck.
    far = smoothstep(45, 80, 70 * np.abs(np.arctan2(P[..., 0], P[..., 2] + 5))) * (0.8 - 0.3 * bool(h.beard))
    far = np.maximum(far, 0.8 * smoothstep(h.chin + 12, h.chin - 25, P[..., 1]))
    skin = skin * (1 - far[..., None]) + tone * [0.93, 0.925, 0.92] * far[..., None]
    mottle = grain(r, SKIN_ROWS, SIZE, 1.1) * 0.020 + grain(r, SKIN_ROWS, SIZE, 5) * 0.018
    skin = skin * (1 + mottle)[..., None]

    strands = shown[(locks > 0.9) & (depth > 4)]
    grey = strands.mean(1)
    dark, mid, light = (strands[np.abs(grey - q) <= max(1.5, np.ptp(grey) * 0.03)].mean(0) for q in np.percentile(grey, (8, 50, 90)))
    drawn = h.cut in ("parted", "back") or locks_of.combed(h) == "back"  # back from the face, to a knot or not
    hair = src((depth > 3) * 1.0, locks)
    hair = hair * 0.45 + mid * 0.55
    if drawn:
        lines = combed(h, r, P, N, depth > -8)
    else:
        lines = streaks(r, SKIN_ROWS, SIZE, 2.8, 9 if h.cut == "cropped" else 20)
    tint = np.where(lines[..., None] < 0, (dark - mid) * -np.clip(lines, -1.6, 0)[..., None], (light - mid) * np.clip(lines, 0, 1.6)[..., None])
    hair = hair + tint * (0.42 if drawn else 0.5)

    fill = skin * (1 - hairy[..., None]) + hair * hairy[..., None]
    if h.beard:
        chin = src((beard > 0.6) * 1.0)
        bristle = streaks(r, SKIN_ROWS, SIZE, 2.6, 8)
        # It thins out down the throat, and is gone before the collar.
        beard = beard * smoothstep(h.chin - 24, h.chin - 5, P[..., 1])
        b = (beard * min(1.0, 0.55 + h.beard * 0.5))[..., None]
        fill = fill * (1 - b) + chin * (1 + 0.10 * np.clip(bristle, -2, 2))[..., None] * b
    # Old men's crowns show through; the parting does too.
    if h.cut == "thin":
        bald = smoothstep(70, 100, P[..., 1])[..., None] * 0.45
        fill = fill * (1 - bald) + tone * [1.02, 0.98, 0.94] * bald
    if h.cut == "parted":
        # With a plait on either side it goes on down to the nape, where the picture is too coarse for more
        # than a hint of it.
        back = smoothstep(-40, -15, P[..., 2])
        if locks_of.combed(h) == "plaits":
            back = np.maximum(back, 0.3)
        line = (np.exp(-((P[..., 0] / 1.5) ** 2)) * back * (hairy > 0.5))[..., None] * (1 - known[..., None])
        fill = fill * (1 - 0.6 * line) + tone * 0.85 * 0.6 * line
    body = shown * known[..., None] + fill * (1 - known[..., None])
    grey = GREY.get(index, 0.0)
    if np.linalg.norm(mid - tone) < 40:
        grey = max(grey, 0.8)
    if grey:
        old = np.maximum(hairy, smoothstep(0.15, 0.6, beard) if h.beard else 0)
        body = hoary(body, grey * old, tone)
        dark, mid, light = (hoary(c[None], np.array([grey]), tone)[0] for c in (dark, mid, light))

    out = np.zeros((SIZE, SIZE, 3))
    out[:SKIN_ROWS] = body
    out[SKIN_ROWS:] = tone * 0.8

    def patch(box, margin=4):
        x0, y0, x1, y1 = box
        yy, xx = np.mgrid[y0 - margin : y1 + margin, x0 - margin : x1 + margin]
        keep = (yy >= SKIN_ROWS) & (yy < SIZE) & (xx >= 0) & (xx < SIZE)
        u, v = (xx + 0.5 - x0) / (x1 - x0), (yy + 0.5 - y0) / (y1 - y0)

        def put(c):
            out[yy[keep], xx[keep]] = c[keep]

        return np.clip(u, 0, 1), np.clip(v, 0, 1), put

    u, v, put = patch(HAIR_BOX)
    lines = 0.6 * streaks(r, u.shape[1], u.shape[0], 2.6, 90, wrap=False).T
    tint = np.where(lines[..., None] < 0, (dark - mid) * -np.clip(lines, -1.6, 0)[..., None], (light - mid) * np.clip(lines, 0, 1.6)[..., None])
    put((mid + tint) * (1 - 0.18 * np.cos(v * 2 * np.pi * 3))[..., None])

    u, v, put = patch(EAR_BOX)
    p = np.stack([(u - 0.03) * 0.70, (1 - v - 0.03) / 0.94], -1)
    high, t = ear_relief(p)
    # Hollows are darker than what stands out, and the bowl darkest of all.
    shade = 1 + 0.055 * np.clip(blur(high, 1.2) - blur(high, 7), -5, 3) + 0.03 * np.clip(high, -8, 0)
    ear = tone * [0.985, 0.94, 0.91]
    put(ear * np.clip(shade, 0.35, 1.12)[..., None] ** [0.8, 1.0, 1.05] * (1 + 0.02 * r.normal(0, 1, shade.shape))[..., None])

    # The eye: white, iris, pupil and one small light, in the portrait's own colours.
    cx, cy, ir = zip(*[(h.cx + e["centre"][0] / h.sx, h.ey - e["centre"][1] / h.sy, e["iris"] / h.sx) for e in h.eyes])
    ring = lambda k, a, b, lo, hi: np.median(
        [sample(portrait, np.array([cx[k] + ir[k] * q * np.cos(w)]), np.array([cy[k] + ir[k] * q * np.sin(w)]))[0]
         for q in np.linspace(a, b, 4) for w in np.radians(np.linspace(lo, hi, 9))], axis=0)
    iris = np.mean([ring(k, 0.45, 0.75, 20, 160) for k in (0, 1)], axis=0)
    iris = 0.4 * iris + 0.6 * np.array(EYES[(index * 7 + 3) % len(EYES)], float)
    white = np.max([ring(0, 1.35, 1.7, 160, 185), ring(1, 1.35, 1.7, -5, 20)], axis=0)
    white = 0.4 * white + 0.6 * np.array([186, 172, 150.0])
    u, v, put = patch(EYE_BOX)
    ex, ey = (u - 0.5) * 40, (0.5 - v) * 24
    rad = np.mean([e["iris"] for e in h.eyes])
    d = np.hypot(ex, ey) / rad
    turn = np.arctan2(ey, ex)
    rays = np.interp(turn, np.linspace(-np.pi, np.pi, 90), np.append(w := r.normal(0, 1, 89), w[0]))
    c = white * (1 - 0.22 * smoothstep(1.2, 2.7, d))[..., None]
    c = c * (1 - 0.42 * smoothstep(0.5, 6.5, ey) - 0.12 * smoothstep(-3, -9, ey))[..., None]
    c = c * (1 + np.array([0.04, -0.05, -0.05]) * smoothstep(1.6, 2.8, d)[..., None])  # red towards the corners
    inner = (0.75 * iris + 0.25 * iris.mean()) * (0.90 + 0.09 * rays * smoothstep(0.35, 0.8, d) - 0.25 * smoothstep(0.75, 1.0, d) + 0.18 * smoothstep(0, -4, ey))[..., None]
    c = c + (inner - c) * smoothstep(1.06, 0.92, d)[..., None]
    c = c * (1 - 0.35 * np.exp(-(((d - 0.98) / 0.09) ** 2)))[..., None]
    c = c + (np.array([22, 18, 16.0]) - c) * smoothstep(0.46, 0.34, d)[..., None]
    c = c * (1 - 0.35 * smoothstep(1.0, 6.5, ey) * (d < 1.05))[..., None]  # the shadow of the lid
    spark = np.exp(-(((ex + 1.6) / 1.0) ** 2) - ((ey - 1.7) / 1.0) ** 2)
    put(c + (np.array([225, 222, 214.0]) - c) * 0.75 * spark[..., None])

    u, v, put = patch(MOUTH_BOX)
    put(np.array([58, 26, 22.0]) * (1 - 0.6 * np.sin(np.pi * v))[..., None])
    u, v, put = patch(PLAIN_BOX, 3)
    put(tone * [0.95, 0.92, 0.90] * (1 + 0.03 * r.normal(0, 1, u.shape))[..., None])
    return np.clip(out, 0, 255).astype(np.uint8), dict(tone=tone, hair=mid)


def save(path, picture):
    h, w = picture.shape[:2]
    image = bpy.data.images.new("out", w, h, alpha=False)
    image.pixels.foreach_set(np.dstack([picture[::-1] / 255, np.ones((h, w))]).astype(np.float32).ravel())
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    bpy.data.images.remove(image)
