"""The two oxen of the Tallage: a black one with a brown back, and a pale one with a dark neck."""
import numpy as np

from coat import eye, hair, locks, mix
from ox import EYE, FACE, FORE_X, HIND_X, NOSTRIL
from shapes import smoothstep as ss
from skin import noise

SIZES = dict(trunk=(2.32, 1.35), neck=(0.68, 0.95), head=(0.65, 0.62), foreleg=(0.90, 0.40), hindleg=(1.02, 0.48), ear=(0.21, 0.20), tail=(0.90, 0.14))


class Coat:
    def __init__(self, base, back, belly, dark, ring, nose, horn, tuft, seed, shade=0.0):
        self.base, self.back, self.belly, self.dark = base, back, belly, dark
        self.ring, self.nose, self.horn, self.tuft, self.seed, self.shade = ring, nose, horn, tuft, seed, shade
        self.under = tuple(0.6 * v for v in base)

    def colour(self, name, P, N, uv):
        seed = self.seed
        if name == "eye":
            return eye(uv, (46, 31, 21))
        if name == "horn":
            s = uv[:, 0]
            grain = noise(np.column_stack([s * 5, uv[:, 1] * 26]), seed + 1) * 0.5 + noise(np.column_stack([s * 60, uv[:, 1] * 3]), seed + 2) * 0.5 * ss(0.6, 0.1, s)
            c = mix(self.horn, (44, 38, 34), ss(0.60, 0.88, s + 0.04 * grain))
            c = mix(c, tuple(0.72 * v for v in self.horn), ss(0.14, 0.0, s))
            return c * (1 + 0.14 * grain)[:, None]
        if name in ("tuft", "curls"):
            at = uv[:, ::-1] if name == "tuft" else uv
            s = locks(at, 46 if name == "tuft" else 40, seed + 60)
            if name == "curls":
                bend = noise(at * [7, 3], seed + 63)
                s = 0.45 * s + 0.35 * noise(np.column_stack([at[:, 0] * 26 + 2.2 * bend, at[:, 1] * 5 + 1.5 * bend]), seed + 64) + 0.2 * bend
            c = mix(self.tuft, tuple(min(1.5 * v + 12, 255) for v in self.tuft), np.clip(0.35 + 0.7 * s, 0, 1))
            return c * (1 + 0.40 * s)[:, None]
        x, y, z = np.abs(P[:, 0]), P[:, 1], P[:, 2]
        A = np.column_stack([x, y, z])
        blot = noise(A * 4.5, seed + 1) * 0.6 + noise(A * 11, seed + 2) * 0.4
        c = mix(self.base, self.back, ss(0.13, 0.03, x + 0.03 * blot) * ss(1.24, 1.34, y) * (z > -1.0) * 0.8)
        c = mix(c, self.belly, 0.6 * ss(0.92, 0.68, y + 0.05 * blot) * ss(0.42, 0.62, y))
        # The neck and the shoulders are darker than the ribs, as on every ox of the old kind.
        fore = ss(-0.25, -0.70, z + 0.05 * blot)
        c = mix(c, self.dark, self.shade * np.clip(fore * ss(0.45, 0.80, y) + 0.8 * ss(0.62, 0.40, y), 0, 1))
        f, v, _ = FACE.local(A)
        if name == "head":
            n = f + 0.015 * blot
            c = mix(c, self.ring, 0.85 * np.exp(-(((n - 0.405) / 0.030) ** 2)))
            wet = ss(0.425, 0.450, f + 0.30 * np.clip(-v - 0.02, 0, 0.2)) * (v > -0.075)
            pores = noise(A * 210, seed + 4)
            c = np.where((wet > 0)[:, None], mix(c, np.array(self.nose) * (1 + 0.16 * pores)[:, None], wet), c)
            c = mix(c, self.ring, 0.6 * ss(0.42, 0.46, f) * ss(-0.070, -0.095, v))
            near = np.linalg.norm(A - EYE, axis=1)
            c = mix(c, self.ring, 0.30 * ss(0.066, 0.044, near) * ss(0.026, 0.038, near))
            c = mix(c, (30, 25, 23), 0.85 * ss(0.034, 0.024, near))
            c = mix(c, (12, 9, 9), ss(0.034, 0.018, np.linalg.norm((A - NOSTRIL - [0.012, 0.002, -0.022]) / [1.0, 0.8, 1.2], axis=1)))
            mouth = np.abs(v + 0.052 - 0.16 * (f - 0.40)) + 0.5 * np.maximum(0, 0.385 - f)
            c = mix(c, (26, 21, 20), 0.8 * ss(0.007, 0.002, mouth) * ss(0.030, 0.060, x))
        if name == "ear":
            pale = ss(0.16, 0.02, np.abs(uv[:, 1] - 0.75) - 0.10)
            c = np.where((uv[:, 1] > 0.5)[:, None], mix(self.dark, self.ring, 0.75 * pale * (0.8 + 0.4 * noise(uv * [8, 60], seed + 5))), c)
        toe = np.where(z < 0.1, -0.705, 0.725)
        inside = (y < 0.080) & (np.hypot(x - np.where(z < 0.1, FORE_X, HIND_X), z - toe) < 0.120)
        horn = mix((50, 44, 39), (78, 69, 58), 0.5 + 0.5 * noise(np.column_stack([y * 140, x * 8, z * 8]), seed + 9))
        s = hair(uv, SIZES.get(name, (1, 1)), seed + 20, long=17.0, fine=230.0)
        c = c * (1 + 0.19 * s + 0.08 * blot)[:, None]
        c = np.where(inside[:, None], horn, c)
        # Dung and mud on the thighs, the knees and the belly.
        dirt = ss(0.50, 0.05, y) * (0.28 + 0.45 * noise(A * 14, seed + 11)) + 0.55 * ss(0.30, 0.60, z) * ss(1.05, 0.70, y) * np.clip(noise(A * 8, seed + 12), 0, 1)
        return mix(c, (92, 79, 62), np.clip(dirt, 0, 0.6))


BLACK = Coat(base=(50, 43, 39), back=(84, 66, 50), belly=(62, 53, 46), dark=(36, 32, 31), ring=(128, 116, 100), nose=(38, 34, 35), horn=(168, 155, 128), tuft=(46, 38, 34), seed=500, shade=0.7)
PALE = Coat(base=(142, 129, 111), back=(156, 144, 126), belly=(160, 149, 131), dark=(92, 82, 73), ring=(176, 165, 146), nose=(52, 46, 46), horn=(176, 163, 136), tuft=(96, 82, 68), seed=700, shade=0.62)
COATS = dict(black=BLACK, pale=PALE)
