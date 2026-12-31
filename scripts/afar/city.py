"""The city as `src/city/afar/dump.rs` has written it: what is drawn from a place, and what that costs."""
import json
import re
from functools import cached_property
from pathlib import Path

import numpy as np

# Where the frame time was measured: the feet, how high the eye is over them, and the way it looks in degrees.
EYE_M = 1.65
VIEWS = {
    "wickmarket": ((-17.4, 262.0), (0.0, -4.0)),
    "the_cut": ((-215.5, -166.0), (180.0, 7.0)),
    "TK05": ((-38.0, 108.0), (135.0, 0.0)),
    "TK07": ((2.0, 173.0), (180.0, -10.0)),
}


class City:
    def __init__(self, folder):
        folder = Path(folder)
        self.things = [json.loads(line) for line in open(folder / "things.jsonl")]
        self.data = np.memmap(folder / "meshes.bin", np.uint8, "r")
        things = self.things
        self.place = np.array([t["place"] for t in things], np.float64).reshape(-1, 4, 4).transpose(0, 2, 1)
        self.low, self.high = (np.array([t[k] for t in things], np.float64) for k in ("low", "high"))
        never = [0, 0, 1e9, 1e9]
        self.margins = np.array([t["range"]["margins"] if t["range"] else never for t in things], np.float64)
        self.by_middle = np.array([bool(t["range"] and t["range"]["by_middle"]) for t in things])
        self.faces = np.array([t["mesh"][2] // 3 for t in things])
        self.hidden = np.array([t["hidden"] for t in things])
        self.shadow = np.array([t["shadow"] for t in things])
        self.names = [t["name"] for t in things]

    def mesh(self, k):
        """Corners as nine numbers, place, normal and colour, and the triangles."""
        at, corners, indices = self.things[k]["mesh"]
        told = np.frombuffer(self.data, np.float32, corners * 9, at).reshape(-1, 9)
        faces = np.frombuffer(self.data, np.uint32, indices, at + corners * 36).reshape(-1, 3)
        return told, faces

    @cached_property
    def middle(self):
        low, high = self.low, self.high
        return np.einsum("nij,nj->ni", self.place[:, :3], np.c_[(low + high) / 2, np.ones(len(low))])

    @cached_property
    def reach(self):
        return np.einsum("nij,nj->ni", np.abs(self.place[:, :3, :3]), (self.high - self.low) / 2)

    def away(self, eye):
        return np.linalg.norm(np.where(self.by_middle[:, None], self.middle, self.place[:, :3, 3]) - eye, axis=1)

    def shown(self, eye):
        """Which form of each thing is drawn from here, wherever one looks."""
        away = self.away(eye)
        return (away >= self.margins[:, 0]) & (away < np.maximum(self.margins[:, 3], self.margins[:, 2] + 1e-9)) & ~self.hidden

    def within(self, planes):
        """Those whose box reaches into the planes, each a direction and a number."""
        keep = np.ones(len(self.faces), bool)
        for plane in planes:
            keep &= self.middle @ plane[:3] + plane[3] + self.reach @ np.abs(plane[:3]) > 0
        return keep


def plain(name):
    """The name of a thing without its tile and its form."""
    return re.sub(r" \[.*?\]|( from)? far away|,? from afar", "", name)


class Eye:
    def __init__(self, at, yaw, pitch, wide=16, high=9, lens=70.0):
        yaw, pitch = np.radians([yaw, pitch])
        turn = np.array([[np.cos(yaw), 0, np.sin(yaw)], [0, 1, 0], [-np.sin(yaw), 0, np.cos(yaw)]])
        turn = turn @ np.array([[1, 0, 0], [0, np.cos(pitch), -np.sin(pitch)], [0, np.sin(pitch), np.cos(pitch)]])
        self.at, self.turn = np.asarray(at, float), turn
        look = np.eye(4)
        look[:3, :3], look[:3, 3] = turn.T, -turn.T @ self.at
        f = 1 / np.tan(np.radians(lens) / 2)
        self.across, self.up = wide / high / f, 1 / f
        lens = np.zeros((4, 4))
        lens[0, 0], lens[1, 1], lens[2, 3], lens[3, 2] = 1 / self.across, f, 0.05, -1
        self.clip = lens @ look

    def planes(self):
        x, y, _, w = self.clip
        planes = np.array([w + x, w - x, w + y, w - y])
        return planes / np.linalg.norm(planes[:, :3], axis=1, keepdims=True)


def sun(hour):
    """The way to the sun, as src/scene.rs has it at this latitude in summer."""
    lat, tilt = np.radians(48), np.radians(23.44)
    a = (hour / 24 - 0.5) * 2 * np.pi
    up = np.sin(lat) * np.sin(tilt) + np.cos(lat) * np.cos(tilt) * np.cos(a)
    way = np.array([-np.cos(tilt) * np.sin(a), up, (np.sin(lat) * up - np.sin(tilt)) / np.cos(lat)])
    return way / np.linalg.norm(way)


def cascades(eye, light, first=14.0, last=320.0):
    """The four boxes that the shadow maps cover, as planes that a thing reaches into. It throws a shadow from wherever
    it stands towards the sun, so there is no plane on that side."""
    far = first * (last / first) ** (np.arange(4) / 3)
    near = np.r_[0.1, far[:-1] * 0.8]
    forward, right, up = -eye.turn[:, 2], eye.turn[:, 0], eye.turn[:, 1]
    x = np.cross((0, 1, 0), light)
    x /= np.linalg.norm(x)
    y = np.cross(light, x)
    axes = np.stack([x, y, light])
    for n, f in zip(near, far):
        corners = np.array([eye.at + forward * d + right * i * d * eye.across + up * j * d * eye.up
                            for d in (n, f) for i in (-1, 1) for j in (-1, 1)])
        size = np.ceil(max(np.linalg.norm(corners[0] - corners[7]), np.linalg.norm(corners[4] - corners[7])))
        seen = corners @ axes.T
        middle = (seen.min(0) + seen.max(0)) / 2
        planes = [np.r_[s * axes[k], -s * middle[k] + size / 2] for k in (0, 1) for s in (1, -1)]
        planes.append(np.r_[axes[2], -seen[:, 2].min()])
        yield np.array(planes)
