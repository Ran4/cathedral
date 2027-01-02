#!/usr/bin/env python3
"""Write `crates/cathedral-sim/src/evening/rooms.rs`: where one can sit, stand and dance in the
games room and the dance hall of the Hungry Ox, from `assets/places/ox_rooms/*.tsv`.

    python3 scripts/hungry_ox/rooms/evening_seats.py          # write it
    python3 scripts/hungry_ox/rooms/evening_seats.py --check  # say whether it is up to date
"""
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "crates/cathedral-sim/src/evening/rooms.rs"
# The house is turned so much.
C, S = math.cos(math.radians(5)), math.sin(math.radians(5))


def rows(room):
    for line in (ROOT / f"assets/places/ox_rooms/{room}.tsv").read_text().splitlines():
        cells = line.split("\t")
        if cells[0] == "spot":
            yield cells[1], [float(c) for c in cells[2:]]


def things(room):
    for line in (ROOT / f"assets/places/ox_rooms/{room}.tsv").read_text().splitlines():
        cells = line.split("\t")
        if cells[0] == "thing":
            low, top, *points = map(float, cells[1:])
            yield low, top, list(zip(points[::2], points[1::2]))


def within(at, shape):
    inside = False
    for (ax, ay), (bx, by) in zip(shape, shape[1:] + shape[:1]):
        if (ay > at[1]) != (by > at[1]) and at[0] < (bx - ax) * (at[1] - ay) / (by - ay) + ax:
            inside = not inside
    return inside


def n(x):
    text = f"{round(x, 4) + 0.0:g}"
    return text if "." in text else text + ".0"


def written():
    out = [
        "//! Where one can sit, stand and dance in the two new rooms of the evening. Written by",
        "//! `scripts/hungry_ox/rooms/evening_seats.py`.",
        "use super::seats::{dance, sit, stand};",
        "use crate::round::ox_room::Spot;",
        "",
    ]
    for room in ("games", "dance"):
        seats, stands, works = [], [], []
        tables = list(things(room))
        for kind, (u, v, looks, su, sv, high) in rows(room):
            if kind == "sit":
                # Straight ahead of whoever sits there.
                way = math.radians(looks)
                u_, v_ = su + 0.42 * math.sin(way), sv + 0.42 * math.cos(way)
                # The things lie along the axes of the city, from the corner of the house.
                ahead = (C * u_ + S * v_, C * v_ - S * u_)
                table = any(0.6 <= top <= 0.9 and within(ahead, shape) for _, top, shape in tables)
                seats.append((u, v, su, sv, looks, high, table))
            elif kind == "stand":
                stands.append((u, v, looks))
            else:
                works.append((u, v, looks, high))
        name = room.upper()
        out.append(f"pub const {name}_SEATS: [Spot; {len(seats)}] = [")
        for u, v, su, sv, looks, high, table in seats:
            out.append(
                f"    sit([{n(round(u, 3))}, {n(round(v, 3))}], [{n(su)}, {n(sv)}], {n(looks % 360)}, {n(high)}, "
                f"{'true' if table else 'false'}),"
            )
        out.append("];")
        out.append(f"pub const {name}_STANDS: [Spot; {len(stands)}] = [")
        for u, v, looks in stands:
            out.append(f"    stand([{n(round(u, 3))}, {n(round(v, 3))}], {n(looks % 360)}),")
        out.append("];")
        if works:
            out.append("/// On the platform of the musicians.")
            out.append(f"pub const {name}_PLATFORM: [Spot; {len(works)}] = [")
            for u, v, looks, high in works:
                out.append(f"    dance([{n(round(u, 3))}, {n(round(v, 3))}], {n(looks % 360)}, {n(high)}),")
            out.append("];")
        out.append("")
    return "\n".join(out).rstrip() + "\n"


if __name__ == "__main__":
    text = written()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text() == text else "rooms.rs is not up to date")
    OUT.write_text(text)
