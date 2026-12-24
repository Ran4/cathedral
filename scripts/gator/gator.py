"""The numbers of src/city/gator.rs, for the pictures of look.py. Rust has the last word."""

# What a plastered wall gives back, in linear light, and how many of ten houses have it.
WASHES = [
    ((0.285, 0.252, 0.200), 7),     # old white lime
    ((0.240, 0.202, 0.148), 6),     # cream, yellowed
    ((0.205, 0.190, 0.162), 6),     # grey lime
    ((0.150, 0.118, 0.084), 4),     # umber
    ((0.160, 0.122, 0.080), 3),     # dirty yellow
    ((0.115, 0.100, 0.083), 3),     # smoke
    ((0.240, 0.158, 0.070), 2.4),     # ochre
    ((0.205, 0.112, 0.072), 1.6),     # brick dust in the lime
    ((0.138, 0.152, 0.090), 1.6),     # green earth
]
# The plaster as it is, its picture times its colour.
PLASTER = (0.370, 0.297, 0.178)
OAKS = [((0.034, 0.026, 0.020), 4), ((0.058, 0.043, 0.031), 5), ((0.092, 0.080, 0.066), 5), ((0.128, 0.118, 0.103), 3)]
TIMBER = (0.0270, 0.0160, 0.0090)
# Times the tiles as they are.
ROOFS = [((1.00, 1.02, 1.02), 4), ((0.90, 1.25, 1.50), 4), ((1.45, 2.00, 2.40), 3), ((0.78, 1.40, 1.50), 3), ((0.52, 0.70, 0.88), 3), ((1.40, 1.35, 1.25), 2)]
KEPT = 0.32
U32 = 0xFFFFFFFF


def stable(text):
    h = 2166136261
    for b in text.encode():
        h = ((h ^ b) * 16777619) & U32
    return h


def share(h, salt):
    """A number from 0 to 1 out of a hash, another for every salt."""
    v = (h ^ (salt * 0x9E3779B9 & U32)) & U32
    v = ((v ^ (v >> 15)) * 0x85EBCA6B) & U32
    v = ((v ^ (v >> 13)) * 0xC2B2AE35) & U32
    return ((v ^ (v >> 16)) & 0xFFFF) / 65536


def pick(table, u):
    u *= sum(weight for _, weight in table)
    for value, weight in table:
        if u < weight:
            return value
        u -= weight
    return table[-1][0]


def luminance(colour):
    return 0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]


def look(house):
    h = stable(house["id"])
    kept = share(h, 12) < KEPT
    light = 0.86 + 0.28 * share(h, 2) + (0.14 if kept else 0)
    wash = pick(WASHES, share(h, 1))
    oak = pick(OAKS, share(h, 3))
    if luminance(oak) >= 0.5 * light * luminance(wash):
        oak = OAKS[0][0]
    stone, warm = 0.80 + 0.32 * share(h, 5), 0.94 + 0.12 * share(h, 6)
    roof, dim = pick(ROOFS, share(h, 7)), 0.85 + 0.35 * share(h, 8)
    working = house["use"] in ("storage", "workshop", "industrial")
    age = 0.02 + 0.14 * share(h, 4) if kept else (0.46 if working else 0.34) + 0.52 * share(h, 4)
    return dict(
        wash=tuple(light * w / p for w, p in zip(wash, PLASTER)),
        oak=tuple((0.85 + 0.3 * share(h, 9)) * o / t for o, t in zip(oak, TIMBER)),
        stone=(stone * 1.04 * warm, stone, stone * 0.94 / warm),
        roof=tuple(dim * r for r in roof),
        age=age)


# How far down the water runs from the eaves and from a sill, and how far beside it.
EAVES_RUN, SILL_RUN, BESIDE, RUN_MOST = 1.1, 1.7, 0.12, 1.8


def shift(a, d):
    return (a[0] * 0.137 + a[1] * 0.291) % 1.0, (a[0] * 0.219 - a[1] * 0.173) % 1.0


def rows(low, high, cuts, more=()):
    levels = sorted({low, high, *(min(high, max(low, y)) for y in more), *(y for c in cuts for y in c[2:4])})
    out = [levels[0]]
    for y in levels[1:]:
        if y - out[-1] >= 0.005:
            out.append(y)
    return list(zip(out, out[1:]))


def plain_pieces(long, low, high, cuts):
    if not cuts:
        knee = min(low + 2.8, high)
        spans = [(low, knee), (knee, high)]
        return [((0, long, a, b), (0,) * 4) for a, b in spans if b - a > 0.005]
    out = []
    for a, b in rows(low, high, cuts):
        x = 0.0
        for c in sorted(c for c in cuts if c[2] <= (a + b) / 2 <= c[3]):
            if c[0] - x > 0.005:
                out.append(((x, c[0], a, b), (0,) * 4))
            x = max(x, c[1])
        if long - x > 0.005:
            out.append(((x, long, a, b), (0,) * 4))
    return out


def wall_pieces(long, low, high, cuts, last):
    sills = [c for c in cuts if c[4] == "window" and c[2] > low + 0.05]

    def over(middle):
        return sorted(c for c in sills if c[2] - SILL_RUN < middle < c[2])

    def run(x, y, middle):
        wet = [RUN_MOST * (1 - abs(x - (x0 + x1) / 2) / ((x1 - x0) / 2 + BESIDE) - (sill - y) / SILL_RUN)
               for x0, x1, sill, _, _ in over(middle)]
        eaves = min(1, 1 - (high - y) / EAVES_RUN) if last else -1
        return max(wet + [0.75 * eaves] if eaves >= 0 else wet, default=0.0)

    out = []
    for a, b in rows(low, high, cuts, [c[2] - SILL_RUN for c in sills] + ([high - EAVES_RUN] if last else [])):
        middle = (a + b) / 2
        here = sorted(c for c in cuts if c[2] <= middle <= c[3])
        marks = {0.0, long, *(x for c in here for x in c[:2])}
        wet = over(middle)
        marks |= {(c[0] + c[1]) / 2 for c in wet} | {(a_[1] + b_[0]) / 2 for a_, b_ in zip(wet, wet[1:])}
        marks = sorted(marks)
        for x0, x1 in zip(marks, marks[1:]):
            if x1 - x0 < 0.005 or any(c[0] - 1e-4 <= x0 and x1 <= c[1] + 1e-4 for c in here):
                continue
            out.append(((x0, x1, a, b), tuple(run(x, y, middle) for x, y in ((x0, a), (x1, a), (x1, b), (x0, b)))))
    return out
