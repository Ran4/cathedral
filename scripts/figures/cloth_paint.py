"""Paint the clothes: one picture per class of dress and build, 1024 x 1024.

What is dyed is painted in neutral greys, for the game lays each person's colours over it. Leather,
linen, fur and rope carry their own. The folds come from the same relief that shapes the mesh, so
light and dark lie where the cloth goes out and in.
"""

import numpy as np

import skin_paint
from clothes import BELT, BOXES, SHOES, Cut, Figure, SIZE, UPPER, waves
from field import smoothstep
from paint import blur, grain, resize

NEUTRAL = 182.0
# The sun of the game draws colours out: these are paler than they should look.
LEATHER = np.array([92, 74, 58.0])
DARK_LEATHER = np.array([62, 50, 41.0])
# The leather on their feet beside that, men and women: a guard has it black, a merchant red, and a
# day labourer untreated.
TANNED = {name: [np.array(tone) for tone in tones] for name, tones in dict(
    cleric=((0.62, 0.60, 0.62), (0.70, 0.68, 0.68)), merchant=((0.84, 0.52, 0.45), (0.82, 0.55, 0.48)),
    craftsman=((0.86, 0.80, 0.76), (0.95, 0.95, 1.0)), laborer=((1.40, 1.22, 1.02), (1.30, 1.15, 1.0)),
    watch=((0.50, 0.47, 0.48), (0.50, 0.47, 0.48)), notable=((0.55, 0.34, 0.32), (0.60, 0.36, 0.34)),
    poor=((1.0, 1.0, 1.0), (1.10, 1.02, 0.95)),
).items()}
LINEN = np.array([156, 146, 127.0])
ROPE = np.array([150, 126, 88.0])
FUR = np.array([112, 95, 76.0])
MUD = np.array([0.62, 0.53, 0.42])


class Cloth:
    def __init__(self, name, male):
        self.cut = Cut(name, male)
        self.figure = Figure(self.cut, "near")
        self.r = np.random.default_rng(4000 + self.cut.seed)
        self.out = np.full((SIZE, SIZE, 3), NEUTRAL)

    def frame(self, box):
        x0, y0, x1, y1 = BOXES[box]
        u, v = np.meshgrid((np.arange(x1 - x0) + 0.5) / (x1 - x0), (np.arange(y1 - y0) + 0.5) / (y1 - y0))
        return u, v

    def put(self, box, picture):
        """With a margin round it, so that the smaller copies of the picture do not bleed."""
        x0, y0, x1, y1 = BOXES[box]
        h, w = picture.shape[:2]
        for m in range(4, -1, -1):
            ys, xs = np.clip(np.arange(-m, h + m), 0, h - 1), np.clip(np.arange(-m, w + m), 0, w - 1)
            Y, X = y0 + np.arange(-m, h + m), x0 + np.arange(-m, w + m)
            ok_y, ok_x = (Y >= 0) & (Y < SIZE), (X >= 0) & (X < SIZE)
            self.out[np.ix_(Y[ok_y], X[ok_x])] = picture[np.ix_(ys[ok_y], xs[ok_x])]
            if m == 4:
                break
        self.out[y0:y1, x0:x1] = picture

    # --- Surfaces -------------------------------------------------------------------------------

    def light(self, relief, wide=13, strength=0.034):
        """Hollows dark, ridges light, and a little sky from above."""
        hollow = relief - blur(relief, wide)
        close = relief - blur(relief, 3)
        above = np.gradient(blur(relief, 1.5), axis=0)
        return np.clip(1 + strength * np.clip(hollow, -14, 8) + 0.03 * np.clip(close, -4, 3) + 0.05 * np.clip(above, -2, 2), 0.36, 1.26)

    def weave(self, shape, coarse=1.0):
        h, w = shape
        r = self.r
        thread = np.repeat(r.normal(0, 1, (h, w // 6 + 1)), 6, axis=1)[:, :w] + np.repeat(r.normal(0, 1, (h // 6 + 1, w)), 6, axis=0)[:h]
        cloud = grain(r, h, w, 4) * 0.55 + resize(grain(r, h // 4, w // 4, 5), h, w) * 0.9
        return 1 + 0.020 * coarse * thread + 0.022 * r.normal(0, 1, shape) * coarse + 0.030 * cloud

    def dirt(self, shape, how_much):
        """Mud and grease in patches: `how_much` is where and how thick, 0..1."""
        h, w = shape
        patch = resize(grain(self.r, h // 5, w // 5, 3), h, w) * 0.5 + grain(self.r, h, w, 2) * 0.3
        k = np.clip(how_much * (1 + 0.8 * patch), 0, 0.9)[..., None]
        return 1 - k * (1 - MUD)

    def seam(self, distance, wide=1.6):
        """A stitched seam at distance 0 (pixels): a groove with a pale ridge beside it."""
        return 1 - 0.30 * np.exp(-((distance / wide) ** 2)) + 0.07 * np.exp(-(((np.abs(distance) - 3.2) / 1.4) ** 2))

    def stitches(self, along, distance, step=7.0):
        on = (np.sin(along * 2 * np.pi / step) > 0.1) & (np.abs(distance) < 0.9)
        return 1 - 0.22 * on

    def patches(self, u, v, count, size):
        """Mended places, sewn on in another piece of cloth."""
        h, w = u.shape
        out = np.ones(u.shape)
        for _ in range(count):
            cu, cv = self.r.uniform(0.1, 0.9), self.r.uniform(0.25, 0.85)
            a, b = self.r.uniform(0.7, 1.3) * size / w, self.r.uniform(0.7, 1.3) * size / h
            q = self.r.uniform(-0.3, 0.3)
            x, y = (u - cu) / a, (v - cv) / b
            x, y = x + q * y, y - q * x
            edge = np.maximum(np.abs(x), np.abs(y)) + 0.05 * np.sin(x * 5) + 0.04 * np.sin(y * 7 + 1)
            inside = smoothstep(1.03, 0.97, edge)
            tone = self.r.choice([0.80, 0.88, 1.12, 1.2])
            out *= 1 + inside * (tone - 1)
            rim = np.exp(-(((edge - 0.93) / 0.035) ** 2))
            out *= 1 - 0.30 * rim * (np.sin((x * a * w + y * b * h) * 1.1) > 0) - 0.14 * np.exp(-(((edge - 1.02) / 0.03) ** 2))
        return out

    # --- Pieces ---------------------------------------------------------------------------------

    def trunk(self):
        c, f = self.cut, self.figure
        u, v = self.frame("trunk")
        turn, y = (u * 2 - 1) * np.pi, 580 - v * 590
        relief = f.trunk_relief(turn, y)
        relief += 1.8 * smoothstep(40, 90, y) * smoothstep(330, 140, y) * waves(turn, c.seed + 11, (17, 23))
        k = self.light(relief) * self.weave(u.shape)
        w = u.shape[1]
        px = lambda t: (np.abs(turn) - t) / (2 * np.pi) * w
        k *= self.seam(px(np.pi / 2 + 0.12)) * self.stitches(y, px(np.pi / 2 + 0.12) - 4)
        # Shade under the arms and under the chin.
        k *= 1 - 0.22 * np.exp(-(((np.abs(turn) - 1.5) / 0.4) ** 2)) * smoothstep(200, 330, y) * smoothstep(470, 380, y)
        k *= 1 - 0.18 * smoothstep(505, 548, y)
        k *= self.seam((y - 543) * 0.45, 1.4)
        front = turn / (2 * np.pi) * w
        if c.quilt or c.name in ("merchant", "notable"):  # buttoned down the front
            k *= self.seam(np.where(y > BELT, front, 99))
            step = 34.0
            at = (y - BELT) % step - step / 2
            knob = np.exp(-(((front - 4) / 2.6) ** 2) - ((at * 0.45) / 2.6) ** 2) * (y > BELT + 20) * (y < 535)
            k = k * (1 + 0.45 * knob) * (1 - 0.35 * np.exp(-(((front - 4) / 3.6) ** 2) - ((at * 0.45 + 2.4) / 2.2) ** 2) * (y > BELT + 20) * (y < 535))
        elif not c.male:  # laced
            cross = np.minimum(np.abs((y / 26 + front / 14) % 1 - 0.5), np.abs((y / 26 - front / 14) % 1 - 0.5))
            lace = (np.abs(front) < 7) & (cross < 0.07) & (y > 150) & (y < 500)
            k *= np.where((np.abs(front) < 8) & (y > 150) & (y < 505), 0.72, 1.0) * np.where(lace, 1.55, 1.0)
        else:  # a slit at the neck
            k *= self.seam(np.where(y > 430, front, 99), 1.9)
        if c.name in ("poor", "laborer"):
            k *= self.patches(u, v, 3 if c.name == "poor" else 1, 34)
        picture = k[..., None] * NEUTRAL * self.dirt(u.shape, (0.34 if c.name in ("poor", "laborer", "craftsman") else 0.14) * (0.4 + 0.6 * smoothstep(400, 60, y)))
        self.put("trunk", picture)

    def skirt(self):
        c, f = self.cut, self.figure
        u, v = self.frame("skirt")
        turn = (u * 2 - 1) * np.pi
        end = f.hem(turn[0])
        y = BELT + 14 + (end - BELT - 14) * (np.clip(v / 0.97, 0, 1) ** 0.9)
        relief = f.skirt_radius(turn, y)[2]
        t = np.clip((BELT - y) / (BELT - c.hem), 0, 1)
        relief = relief + 3.0 * (0.4 + t) * waves(turn + 0.03 * np.sin(y / 70), c.seed + 21, (17, 26)) * (0.4 if c.quilt else 1)
        k = self.light(relief, 15, 0.030) * self.weave(u.shape)
        w, h = u.shape[1], u.shape[0]
        px = (np.abs(turn) - np.pi / 2 - 0.1) / (2 * np.pi) * w
        k *= self.seam(px)
        # The hem: folded up and sewn, worn pale along its edge.
        up = (y - end) * h / (BELT - c.hem)
        k *= self.seam(up - 11, 1.3) * self.stitches(u * w, up - 11, 6)
        k *= 1 + 0.14 * np.exp(-((up / 2.5) ** 2))
        k *= 1 - 0.20 * smoothstep(0.10, 0.0, t)  # under the belt
        if c.name in ("poor", "laborer"):
            k *= self.patches(u, v, 6 if c.name == "poor" else 2, 40)
        splash = smoothstep(260 if c.long else 420, 0, y - end) ** 2 * (0.62 if c.long else 0.30)
        if c.name in ("notable", "cleric", "merchant"):
            splash = splash * 0.6
        picture = k[..., None] * NEUTRAL * self.dirt(u.shape, splash + (0.12 if c.name in ("poor", "laborer", "craftsman") else 0.03))
        self.put("skirt", picture)

    def sleeve(self):
        c, f = self.cut, self.figure
        u, v = self.frame("sleeve")
        turn, s = (u * 2 - 1) * np.pi, v * 610 - 52
        relief = f.sleeve_relief(turn, s) + 1.4 * np.sin(s / 5 + 2 * np.sin(turn)) * np.exp(-(((s - UPPER) / 80) ** 2))
        k = self.light(relief, 9, 0.045) * self.weave(u.shape)
        w = u.shape[1]
        k *= self.seam(np.minimum(u, 1 - u) * w)
        k *= 1 + 0.5 * (self.seam((s - 2) * 0.45, 1.6) - 1)  # set into the shoulder
        # Painted down to the wrist, for those who roll theirs up as well: the roll hides the rest.
        end = 548.0
        k *= self.seam((s - end + 22) * 0.45, 1.3) * (1 + 0.12 * np.exp(-(((s - end) / 6) ** 2)))
        if c.name == "poor":
            k *= self.patches(u, v, 2, 26)
        grime = 0.25 * np.exp(-(((s - UPPER) / 60) ** 2)) * (np.cos(turn) < 0) + 0.35 * smoothstep(480, 548, s)
        picture = k[..., None] * NEUTRAL * self.dirt(u.shape, grime * (0.5 if c.name in ("notable", "cleric", "merchant") else 1) + 0.05)
        picture *= (1 - 0.55 * smoothstep(549, 553, s))[..., None]  # the last strip is the inside
        self.put("sleeve", picture)
        u, v = self.frame("roll")
        k = self.light(3 * np.sin(u * 60 + 3 * np.sin(v * 9)) * np.sin(v * np.pi), 6, 0.05) * self.weave(u.shape) * (1 - 0.35 * np.abs(v - 0.5) * 2)
        self.put("roll", k[..., None] * NEUTRAL * self.dirt(u.shape, 0.22 + 0 * u))

    def limbs(self):
        c = self.cut
        u, v = self.frame("forearm")
        work = {"laborer": 1.0, "craftsman": 0.9, "poor": 1.0, "watch": 0.5}.get(c.name, 0.2)
        self.put("forearm", skin_paint.forearm(self.r, u, v, c.male, work))

        u, v = self.frame("leg")
        turn, y = (u * 2 - 1) * np.pi, -40 - v * 790
        relief = 2.2 * (np.exp(-(((y + 475) / 45) ** 2)) + np.exp(-(((y + 790) / 50) ** 2))) * np.sin(y / 7 + np.sin(turn) * 1.5)
        relief += 1.6 * np.exp(-(((y + 440) / 70) ** 2)) * np.sin(y / 11 + turn * 2) + 4 * np.exp(-(((y + 432) / 30) ** 2)) * np.maximum(np.cos(turn), 0) ** 3
        k = self.light(relief, 8, 0.05) * self.weave(u.shape, 1.2)
        k *= self.seam(np.minimum(u, 1 - u) * u.shape[1])
        if c.name in ("poor", "laborer"):
            k *= self.patches(u, v, 2, 26)
        knee = 0.5 * np.exp(-(((y + 432) / 50) ** 2)) * np.maximum(np.cos(turn), 0) if c.name in ("poor", "laborer", "craftsman") else 0 * y
        base = np.array([150, 142, 128.0]) if c.long and not c.male else np.full(3, NEUTRAL)
        self.put("leg", k[..., None] * base * self.dirt(u.shape, knee + 0.5 * smoothstep(-600, -830, y) + 0.05))

    def hide(self, box, colour, worn, relief=None):
        """Leather: smooth, darkened by hands and grease, scuffed pale where it rubs."""
        u, v = self.frame(box)
        h, w = u.shape
        g = grain(self.r, h, w, 5) * 0.6 + grain(self.r, h, w, 1.3) * 0.35
        k = 1 + 0.07 * g + 0.03 * self.r.normal(0, 1, (h, w))
        scuff = np.clip(grain(self.r, h, w, 1.4) * 0.5 + grain(self.r, h, w, 6) * 0.5 - 0.75, 0, 1) * worn
        if relief is not None:
            k = k * self.light(relief, 9, 0.04)
        return u, v, k[..., None] * colour * (1 + 0.30 * scuff[..., None])

    def small_things(self):
        c = self.cut
        kind = SHOES[c.name][0 if c.male else 1]
        tanned = DARK_LEATHER * TANNED[c.name][0 if c.male else 1]
        u, v, p = self.hide("shoe", tanned, 1.0)
        h, w = u.shape
        sole = np.minimum(np.abs(u - 0.25), np.abs(u - 0.75)) * w
        p *= self.seam(sole, 2.2)[..., None]
        p *= np.where((u > 0.27) & (u < 0.73), 0.6, 1.0)[..., None]
        p *= self.seam((v - 0.45) * h + 12 * np.cos(u * 2 * np.pi), 1.5)[..., None]
        self.put("shoe", p * self.dirt(u.shape, 0.55 * smoothstep(0.0, 0.25, np.minimum(u, 1 - u))))
        u, v, p = self.hide("shaft", tanned * 1.12, 0.8)
        if kind in ("laced", "tall"):
            lace = np.abs((v * 7 + np.abs(u - 0.5) * 9) % 1 - 0.5) < 0.09
            p *= np.where(lace & (np.abs(u - 0.5) < 0.09), 1.7, 1.0)[..., None]
        self.put("shaft", p * self.dirt(u.shape, 0.35 * v))
        u, v, p = self.hide("pouch", LEATHER, 0.8)
        flap = v - 0.42 - 0.10 * np.cos((u * 2) * 2 * np.pi)
        p *= self.seam(flap * u.shape[0], 1.8)[..., None]
        self.put("pouch", p * (1 - 0.30 * smoothstep(0.6, 1.0, v))[..., None])
        u, v = self.frame("rope")
        twist = np.sin((u * u.shape[1] + v * 14) * 2 * np.pi / 12)
        self.put("rope", ROPE * (1 + 0.24 * twist + 0.05 * self.r.normal(0, 1, u.shape))[..., None])
        # A length of cloth wound round and round, creased along its way.
        u, v = self.frame("sash")
        crease = np.sin(v * 21 + 2.5 * np.sin(u * 17)) + 0.6 * np.sin(v * 37 + 3 * np.sin(u * 11 + 1))
        self.put("sash", ((1 + 0.10 * crease) * self.weave(u.shape, 0.8))[..., None] * NEUTRAL * self.dirt(u.shape, 0.06 + 0 * u))
        u, v = self.frame("collar")
        h, w = u.shape
        k = self.weave(u.shape, 0.8) * self.seam((0.95 - v) * h - 5, 1.1) * self.stitches(u * w, (0.95 - v) * h - 5, 5)
        k *= (1 - 0.14 * smoothstep(0.35, 0.0, v)) * (1 - 0.4 * smoothstep(0.975, 0.99, v))
        self.put("collar", k[..., None] * NEUTRAL * self.dirt(u.shape, 0.10 * smoothstep(0.3, 0.0, v) + 0.03))
        u, v, p = self.hide("belt", LEATHER * 0.92, 0.7)
        p *= (1 - 0.35 * np.exp(-(((np.abs(v - 0.5) - 0.42) / 0.06) ** 2)))[..., None]
        x, y = (u - 0.5) * u.shape[1], (v - 0.5) * u.shape[0]
        ring = np.abs(np.maximum(np.abs(x) / 11, np.abs(y) / 10) - 0.9) < 0.13
        pin = (np.abs(y) < 1.6) & (np.abs(x) < 11)
        holes = (np.hypot((x - 22) % 13 - 6.5, y) < 1.5) & (x > 14) & (x < 80)
        iron = np.array([128, 122, 110.0]) if c.name != "notable" else np.array([176, 142, 74.0])
        p = np.where((ring | pin)[..., None], iron * (1 + 0.25 * np.sin(x / 3 + y / 4))[..., None], p)
        self.put("belt", np.where(holes[..., None], p * 0.35, p))

    def apron(self):
        c = self.cut
        u, v = self.frame("apron")
        turn = (u * 2 - 1) * 0.9
        relief = 4.0 * smoothstep(0.25, 0.9, v) * waves(turn * 2, c.seed + 31, (4, 7)) + 1.8 * waves(turn * 3 + v, c.seed + 32, (6, 11)) * smoothstep(0.1, 0.5, v)
        h, w = u.shape
        edge = np.minimum(np.minimum(u, 1 - u) * w, (1 - v) * h)
        if c.apron == "leather":
            u, v, p = self.hide("apron", LEATHER * 1.05, 0.25, relief * 0.7)
            p *= self.seam(edge - 5, 1.2)[..., None] * self.stitches(u * w + v * h, edge - 5, 6)[..., None]
            burn = np.clip(grain(self.r, h, w, 7) - 0.5, 0, 1.2) * smoothstep(0.2, 0.6, v)
            p *= (1 - 0.16 * burn)[..., None]
            p *= (1 + 0.10 * resize(grain(self.r, h // 6, w // 10, 1.6), h, w))[..., None]
        else:
            k = self.light(relief, 11, 0.032) * self.weave((h, w), 1.1) * self.seam(edge - 6, 1.2)
            crease = np.minimum(np.abs(u - 0.33), np.abs(u - 0.67)) * w  # from lying folded
            k *= 1 - 0.07 * np.exp(-((crease / 1.6) ** 2))
            stain = np.clip(resize(grain(self.r, h // 3, w // 3, 5), h, w) - 0.35, 0, 1) * smoothstep(0.05, 0.4, v)
            p = k[..., None] * LINEN * (1 - stain[..., None] * [0.12, 0.17, 0.23]) * self.dirt((h, w), 0.5 * smoothstep(0.72, 1.0, v) + 0.16 * np.exp(-(((v - 0.35) / 0.2) ** 2)))
        self.put("apron", p)

    def cape(self):
        c = self.cut
        u, v = self.frame("cape")
        turn = (u * 2 - 1) * np.pi
        k = np.clip(v / 0.95, 0, 1)
        relief = (3 + 9 * k) * waves(turn, c.seed + 5, (7, 11), 0.8) * smoothstep(0.1, 0.7, k) + 2.4 * k * waves(turn, c.seed + 41, (15, 23))
        h, w = u.shape
        shade = self.light(relief, 13, 0.034) * self.weave((h, w)) * self.seam((0.95 - v) * h - 9, 1.3)
        if c.name == "poor":
            shade *= self.patches(u, v, 3, 34)
        shade = shade * (1 - 0.45 * smoothstep(0.985, 0.995, v))  # and here
        p = shade[..., None] * NEUTRAL * self.dirt((h, w), 0.30 * k + 0.04 if c.name == "poor" else 0.05 * k)
        if c.cape == "fur":
            tuft = blur(self.r.normal(0, 1, (h, w)), 1.0) * 3.2 + blur(self.r.normal(0, 1, (h, w)), 3) * 5
            fur = FUR * (1 + 0.16 * tuft)[..., None]
            band = np.maximum(smoothstep(0.145, 0.125, v), smoothstep(0.86, 0.88, v))[..., None]
            p = p * (1 - band) + fur * band
        self.put("cape", p)

    def paint(self):
        self.trunk()
        self.skirt()
        self.sleeve()
        self.limbs()
        self.small_things()
        if self.cut.apron:
            self.apron()
        if self.cut.cape:
            self.cape()
        return np.clip(self.out, 0, 255).astype(np.uint8)


def paint_clothes(name, male):
    return Cloth(name, male).paint()
