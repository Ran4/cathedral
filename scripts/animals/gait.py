"""How the horse walks, for a look before the game has it. src/smart_actors/road_carts/horse.rs does the same.

Four beats: left hind, left fore, right hind, right fore. The hoof stands still on the street while
it bears, and the rest of the leg follows from there.
"""
import numpy as np

STRIDE, DUTY = 1.64, 0.64
BEAT = dict(fl=0.75, fr=0.25, hl=0.0, hr=0.5)


def rx(a):
    c, s = np.cos(a), np.sin(a)
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])


def rz(a):
    c, s = np.cos(a), np.sin(a)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def smooth(t):
    return t * t * (3 - 2 * t)


def turn_to(rest, now):
    """The turn about X that takes one direction (y, z) to another."""
    a = np.arctan2(rest[0] * now[1] - rest[1] * now[0], rest[0] * now[0] + rest[1] * now[1])
    return rx(a)


def bend(top, foot, a, b, way):
    """Where the joint between two bones goes. `way` is +1 for one that folds backwards."""
    d = foot - top
    long = np.linalg.norm(d)
    axis = d / long
    long = min(long, (a + b) * 0.9995)
    along = (a * a - b * b + long * long) / (2 * long)
    out = np.sqrt(max(a * a - along * along, 0))
    return top + axis * along + np.array([-axis[1], axis[0]]) * out * -way


def leg(animal, name, phase, walk, rise):
    """The four parts of one leg as (turn, place): upper, lower, cannon and hoof."""
    rear = name[0] == "h"
    joints = animal.HIND if rear else animal.FORE
    x = (animal.HIND_X if rear else animal.FORE_X) * (-1 if name[1] == "l" else 1)
    top, mid, low, fet, sole = (np.array(joints[k], float) for k in (("hip", "stifle", "hock", "fetlock", "hoof") if rear else ("blade", "elbow", "knee", "fetlock", "hoof")))
    p = (phase + BEAT[name]) % 1
    t = max((p - DUTY) / (1 - DUTY), 0)
    step = p - DUTY / 2 if p < DUTY else DUTY * (0.5 - smooth(t))
    sweep = STRIDE * step * walk
    up = np.sin(np.pi * t) ** 2 * walk
    high = (0.115 if rear else 0.135) * up
    # The foot tips over its toe as it leaves the ground, and reaches flat for the next step.
    tip = -walk * (1.05 * np.sin(np.pi * min(t / 0.70, 1)) ** 2 - 0.14 * np.sin(np.pi * max((t - 0.70) / 0.30, 0)))
    # A hind foot reaches further in under the belly than it is left behind.
    ground = sole + [0, sweep - (0.11 * walk if rear else 0)]
    # It rolls over the toe, which stays on the street until all of it is off.
    hoof = ground + [max(high, 0.115 * np.sin(max(-tip, 0))), 0]
    # Under the load the fetlock sinks a little.
    load = np.sin(np.pi * min(p / DUTY, 1)) * walk * (p < DUTY)
    pastern = fet - sole
    foot = rx(tip)[1:, 1:] @ pastern
    fetlock = hoof + foot + [-0.016 * load, 0.008 * load]
    body = np.array([rise, 0])
    # The hips go a little with the thigh.
    top_now = top + body + [0, 0.12 * sweep if rear else 0]
    if rear:
        # The thigh swings about the hip by a part of what the foot goes, and the stifle folds as the
        # foot is lifted. The hock does the rest.
        b, c = np.linalg.norm(low - mid), np.linalg.norm(fet - low)
        swing = -0.68 * sweep + 0.30 * up
        knee = top_now + rx(swing)[1:, 1:] @ (mid - top)
        reach = (b + c) * 0.992
        if np.linalg.norm(fetlock - knee) > reach:
            # The foot is further off than the leg is long from there, so the thigh follows it.
            knee = bend(top_now, fetlock, np.linalg.norm(mid - top), reach, -1)
        hock = bend(knee, fetlock, b, c, 1)
        parts = [(top_now, knee, top, mid), (knee, hock, mid, low), (hock, fetlock, low, fet)]
    else:
        # The elbow lies on the line from the fetlock to the top of the blade, which glides on the ribs.
        long, short = np.linalg.norm(fet - low) + np.linalg.norm(low - mid), np.linalg.norm(fet - mid)
        flat = ground + pastern + [-0.016 * load, 0.008 * load]
        line = top_now - flat
        rest_line = top - fet
        lean = np.arctan2(line[1], line[0]) - np.arctan2(rest_line[1], rest_line[0])
        elbow = flat + rx(lean)[1:, 1:] @ (mid - fet) * (1 + 0 * (long - short))
        elbow = elbow + [0.020 * up, 0]
        knee = bend(elbow, fetlock, np.linalg.norm(low - mid), np.linalg.norm(fet - low), -1)
        parts = [(top_now + (elbow - top_now) * (1 - np.linalg.norm(mid - top) / np.linalg.norm(elbow - top_now)), elbow, top, mid), (elbow, knee, mid, low), (knee, fetlock, low, fet)]
    out = []
    for a, b, a0, b0 in parts:
        out.append((turn_to(b0 - a0, b - a), np.array([x, *a])))
    return [out[0], out[1], out[2], (rx(tip), np.array([x, *hoof]))]


def joints(animal, phase, walk=1.0, clock=0.0):
    """A turn and a place for each joint, in the frame of the shafts."""
    beat = phase * 2 * np.pi
    rise = 0.014 * np.sin(beat * 2) * walk
    nod = 0.050 * np.cos(beat * 2 + 0.6) * walk
    rest = {k: np.array(v, float) for k, v in animal.REST.items()}
    out = {"body": (np.eye(3), np.array([0, rise, 0]))}

    def hang(name, under, turn):
        R, t = out[under]
        out[name] = (R @ turn, t + R @ (rest[name] - rest[under]))

    hang("neck", "body", rx(nod))
    hang("head", "neck", rx(-0.55 * nod))
    hang("jaw", "head", rx(0))
    for side in "lr":
        hang(f"ear_{side}", "head", rx(0))
    hang("tail", "body", rz(0.07 * np.sin(beat) * walk))
    hang("switch", "tail", rz(0.10 * np.sin(beat - 0.9) * walk))
    for name in animal.LEGS:
        upper, lower, cannon, hoof = leg(animal, name, phase, walk, rise)
        out[f"{name}_upper"], out[f"{name}_lower"], out[f"{name}_cannon"], out[f"{name}_hoof"] = upper, lower, cannon, hoof
    return out


def pose(animal, mesh, phase, walk=1.0):
    now = joints(animal, phase, walk)
    P, N = np.zeros_like(mesh.P), np.zeros_like(mesh.N)
    for name, k in animal.J.items():
        R, t = now[name]
        w = mesh.w[:, k : k + 1]
        P += w * ((mesh.P - animal.REST[name]) @ R.T + t)
        N += w * (mesh.N @ R.T)
    return P, N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
