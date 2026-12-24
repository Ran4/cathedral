"""The two horses that draw the wagons: a bay, and a grey one."""
import numpy as np

from coat import eye, felt, hair, iron, leather, locks, mix, wood
from horse import EYE, FACE, FORE_X, HIND_X, NOSTRIL
from shapes import smoothstep as ss
from skin import noise, spots

SIZES = dict(trunk=(1.82, 1.15), neck=(0.86, 0.75), head=(0.74, 0.50), foreleg=(1.06, 0.36), hindleg=(1.16, 0.50), ear=(0.18, 0.16))


class Coat:
    def __init__(self, base, top, belly, points, mane, tips, star, dapple=0.0, seed=0):
        self.base, self.top, self.belly, self.points = base, top, belly, points
        self.mane, self.tips, self.star, self.dapple, self.seed = mane, tips, star, dapple, seed
        self.under = tuple(0.6 * v for v in base)

    def colour(self, name, P, N, uv):
        if name in ("leather", "wood", "iron", "cloth"):
            return dict(leather=leather, wood=wood, iron=iron, cloth=felt)[name](uv, P)
        if name == "eye":
            return eye(uv)
        if name in ("mane", "tail", "forelock", "feather"):
            across = dict(mane=150, tail=70, forelock=34, feather=60)[name]
            at = uv if name in ("mane", "forelock") else uv[:, ::-1] if name == "tail" else uv
            s = locks(at, across, self.seed + 60)
            down = at[:, 1]
            c = mix(self.mane, self.tips, np.clip(0.30 * down + 0.75 * s + 0.15, 0, 1))
            if name == "feather":
                c = mix(c, (92, 80, 64), 0.45 * down * (0.7 + 0.5 * noise(P * 30, 71)))
            return c * (1 + 0.55 * s)[:, None]
        x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
        A = np.column_stack([x, y, z])
        seed = self.seed
        blot = noise(A * 5.5, seed + 1) * 0.6 + noise(A * 13, seed + 2) * 0.4
        c = mix(self.base, self.top, ss(1.22, 1.52, y + 0.05 * blot) * 0.75)
        # Paler below, in the flank and inside the legs.
        c = mix(c, self.belly, np.clip(ss(1.02, 0.80, y + 0.05 * blot) * ss(0.62, 0.78, y) * 0.55 + 0.45 * np.exp(-(((y - 1.05) / 0.13) ** 2) - ((z - 0.27) / 0.12) ** 2), 0, 1))
        if self.dapple:
            wild = A + 0.012 * np.stack([noise(A * 21 + v, seed + 5) for v in (3, 11, 19)], 1)
            cell = ss(0.58, 0.30, spots(wild * 13.5, seed + 6))
            where = ss(0.76, 1.00, y) * ss(-0.98, -0.60, z) * (0.6 + 0.4 * ss(-0.5, 0.4, blot))
            c = c * (1 + self.dapple * where * (cell - 0.5))[:, None]
        # Dark legs.
        high = np.where(z < 0.1, 0.60, 0.70)
        c = mix(c, self.points, ss(high + 0.10, high - 0.16, y + 0.05 * blot) * 0.92)
        head = name == "head"
        f, v, _ = FACE.local(A)
        if head:
            c = mix(c, self.points, 0.88 * ss(0.44, 0.56, f + 0.02 * blot))
            pale = np.exp(-(((f - 0.47) / 0.05) ** 2)) * ss(0.03, -0.03, v)
            c = mix(c, self.belly, 0.45 * pale)
            near = np.linalg.norm(A - EYE, axis=1)
            c = mix(c, self.points, 0.80 * ss(0.050, 0.026, near))
            c = mix(c, (24, 17, 16), ss(0.027, 0.011, np.linalg.norm((A - NOSTRIL - [0.012, 0, -0.002]) / [1.0, 1.25, 0.9], axis=1)))
            mouth = np.abs(v + 0.047 - (f - 0.5) * 0.08) * (f > 0.50)
            c = mix(c, (34, 26, 25), 0.7 * ss(0.006, 0.001, np.where(f > 0.505, mouth, 1)) * (x > 0.012))
            if self.star:
                wide = 0.026 * np.sqrt(np.clip(1 - ((f - 0.150) / 0.060) ** 2, 0, 1)) * (1 + 0.35 * noise(A * 45, seed + 8))
                c = mix(c, (186, 176, 160), 0.9 * ss(0.004, -0.004, x - wide) * (v > 0.05) * (np.abs(f - 0.150) < 0.060))
        if name == "ear":
            inner = uv[:, 1] > 0.5
            c = mix(self.base, self.points, 0.55 * ss(0.55, 1.0, uv[:, 0]) + 0.10)
            dark = mix((58, 44, 38), self.belly, ss(0.16, 0.02, np.abs(uv[:, 1] - 0.75) - 0.10))
            c = np.where(inner[:, None], dark, c)
        # Hooves: horn with rings, a paler band under the hair, and the dirt of the street.
        toe = np.where(z < 0.1, -0.545, 0.680)
        inside = (y < 0.100) & (np.hypot(x - np.where(z < 0.1, FORE_X, HIND_X), z - toe) < 0.125)
        horn = mix((58, 51, 44), (82, 73, 60), 0.5 + 0.5 * noise(np.column_stack([y * 130, x * 6, z * 6]), seed + 9))
        horn = mix(horn, (104, 92, 75), 0.5 * ss(0.080, 0.098, y))
        s = hair(uv, SIZES.get(name, (1, 1)), seed + 20)
        c = c * (1 + 0.15 * s + 0.07 * blot)[:, None]
        c = np.where(inside[:, None], horn, c)
        dirt = np.clip(ss(0.55, 0.05, y) * (0.30 + 0.45 * noise(A * 16, seed + 11)) + 0.25 * ss(0.92, 0.76, y) * ss(0.66, 0.74, y) * np.clip(noise(A * 9, seed + 12), 0, 1), 0, 0.6)
        return mix(c, (98, 85, 68), dirt)


BAY = Coat(base=(95, 69, 51), top=(68, 50, 39), belly=(126, 101, 78), points=(43, 36, 33), mane=(31, 27, 26), tips=(70, 57, 47), star=True, seed=100)
GREY = Coat(base=(134, 129, 121), top=(112, 108, 103), belly=(158, 152, 142), points=(72, 67, 64), mane=(74, 70, 67), tips=(150, 144, 134), star=False, dapple=0.30, seed=300)
COATS = dict(bay=BAY, grey=GREY)
