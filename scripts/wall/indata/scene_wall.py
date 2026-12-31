# Muren i bilden: byggd med scripts/wall, skuggad, och lagd med fackens lyft. Körs av look.py.
import importlib.util
import os

sys.path[:0] = [str(ROOT / "scripts/wall"), str(ROOT / "scripts/gates")]
import wall_build as wb  # noqa: E402
import wall_parts as wp  # noqa: E402
import wall_plan as pl  # noqa: E402

def _of(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m

shade = _of("tally_pack", ROOT / "scripts/tally/pack.py").shade
lit = _of("gates_packer", ROOT / "scripts/gates/packer.py").lit
import wall_pack as wk  # noqa: E402
city["slate"] = material("slate", linear((0.72, 0.75, 0.78)), T / "ombreval_slate.png", both=True)
STUFF = dict(wall=city["limestone"], cut=own["cut"], stone=city["fieldstone"], slate=city["slate"], oak=own["oak"], iron=own["iron"], dark=own["dark"], rope=own["rope"], sack=own["sack"], tile=own["tile"], plaster=city["plaster"], paving=city["paving"])
RAYS, CROWN, FAR, OLD = int(os.environ.get("RAYS", "14")), os.environ.get("CROWN", "yes") == "yes", os.environ.get("FAR") == "yes", os.environ.get("OLD") == "yes"
AT_ = np.array(MID)


def lift_of(piece):
    """The line that the wall follows, by the ends of its bays."""
    a, d, _, _ = pl.side(piece.edge)
    us = piece.u0 + piece.bay * np.arange(piece.count + 1)
    q = a + d * us[:, None]
    ys = ground(q[:, 0], q[:, 1]) - BASE
    return lambda p: np.interp((p[:, 0] - a[0]) * d[0] + (p[:, 2] - a[1]) * d[1], us, ys)


def put(name, near, far, over, lift, after=lambda made, before: None):
    made = wb.made(near)
    before = {m: a["c"][:, :3].copy() for m, a in made.items()}
    if FAR:
        plain = wb.made(far)
        lit(made, plain, RAYS, shade, [over])
        made = plain
    elif RAYS:
        shade(made, RAYS, near=[over])
        after(made, before)
    for m, a in made.items():
        if m == "wall":
            a["c"][:, :3] *= wp.parts.LIMESTONE.astype(a["c"].dtype)
        wb.packed(a)
        c = a["c"][:, :3].astype(float).copy()
        p = a["p"].astype(float).copy()
        p[:, 1] += lift(p)
        p -= (PLACE[0], 0, PLACE[1])
        o = mesh(f"{name} {m}", p, a["n"].astype(float), a["uv"].astype(float), c, a["i"].astype(int), STUFF[m])


def slab_(q, y0, y1, m, span):
    for a, b, ya, yb in q:
        long = np.hypot(*(b - a))
        p = np.array([(a[0] - PLACE[0], ya + y0, a[1] - PLACE[1]), (b[0] - PLACE[0], yb + y0, b[1] - PLACE[1]), (b[0] - PLACE[0], yb + y1, b[1] - PLACE[1]), (a[0] - PLACE[0], ya + y1, a[1] - PLACE[1])])
        mesh("wall slab", p, None, np.array([(0, -y0), (long, -y0), (long, -y1), (0, -y1)]) / span, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), m)


for piece in pl.pieces():
    if np.hypot(*(piece.middle - AT_)) > 135:
        continue
    lift = lift_of(piece)
    if not OLD:
        put(piece.name, wb.near(piece, CROWN), wb.far(piece, CROWN) if FAR else None, wk.walk(piece), lift)
    a, d, _, n = pl.side(piece.edge)
    for i in range(piece.count):
        u, v = piece.u0 + piece.bay * i, piece.u0 + piece.bay * (i + 1)
        ya, yb = (float(ground(*(a + d * e))) - BASE for e in (u, v))
        for half, y0, y1, m, span in ((1.6, -1.0, 14.0, city["limestone"], 7.0),) * OLD + ((2.35, 14.0, 14.24, city["paving"], 4.0),):
            q = [(a + d * u + n * half, a + d * v + n * half, ya, yb), (a + d * u - n * half, a + d * v - n * half, ya, yb)]
            slab_(q, y0, y1, m, span)
            for y in (y0, y1):
                c = [a + d * u + n * half, a + d * v + n * half, a + d * v - n * half, a + d * u - n * half]
                p = np.array([(e[0] - PLACE[0], h + y, e[1] - PLACE[1]) for e, h in zip(c, (ya, yb, yb, ya))])
                mesh("walk", p, None, np.array(c) / span, np.ones((4, 3)), np.array([(0, 1, 2), (0, 2, 3)]), m)
for t in wb.TOWERS:
    if np.hypot(*(t.middle - AT_)) > 140:
        continue
    y = float(ground(*t.middle)) - BASE
    ring = [t.middle + np.array(c) * pl.REACH for c in ((0, -1), (1, 0), (0, 1), (-1, 0))]
    if OLD:
        slab_([(p, q, y, y) for p, q in zip(ring, ring[1:] + ring[:1])], -1.0, t.high, city["limestone"], 7.0)
    else:
        put(t.name, wb.tower(t), wb.far_tower(t) if FAR else None, wk.eaves(t), lambda p, y=y: np.full(len(p), y))
    eaves = [np.array((*(t.middle + np.array(c) * 6.65 * 2**0.5), t.high - 0.05)) for c in ((0, -1), (1, 0), (0, 1), (-1, 0))]
    tip = np.array((*t.middle, t.high + 5.15))
    for p, q in zip(eaves, eaves[1:] + eaves[:1]):
        c = np.array([(e[0] - PLACE[0], e[2] + y, e[1] - PLACE[1]) for e in (p, q, tip)])
        mesh("tower roof", c, None, np.array([(0, 0), (13.3, 0), (6.65, -8.4)]) / 7, np.ones((3, 3)), np.array([(0, 1, 2)]), city["slate"])

# Tornet vid Reed Postern, med stadens fönster och tak.
if np.hypot(*(wb.Postern.middle - AT_)) < 140 and not OLD:
    import wall_postern as po
    t = wb.Postern(); y = float(LIFTS[t.house]) - BASE
    put(t.name, wb.postern(t), wb.far_postern(t) if FAR else None, (np.zeros((3, 3)), np.array([(0, 1, 2)])), lambda p, y=y: np.full(len(p), y), lambda made, before: po.used_to_the_dark(t, made, before))
    # Dess dörr: LEAF=yes står öppen, som på dagen, och LEAF=no är stängd.
    own_, turned = po.Leaf(t), os.environ.get("LEAF", "yes") == "yes"
    made = wb.made((po.far_leaf if FAR else po.leaf)(t))
    for a in made.values():
        for key in "pn":
            a[key] = (own_.opened(a[key]) if turned else a[key]) + (own_.hinge() if key == "p" else 0)
    over_ = [(a["p"], a["i"]) for a in wb.made(wb.postern(t)).values()]
    before = {m: a["c"][:, :3].copy() for m, a in made.items()}
    shade(made, RAYS, near=over_)
    po.used_to_the_dark(t, made, before)
    for m, a in made.items():
        wb.packed(a)
        mesh(f"leaf {m}", a["p"].astype(float) + (-PLACE[0], y, -PLACE[1]), a["n"].astype(float), a["uv"].astype(float), a["c"][:, :3].astype(float), a["i"].astype(int), STUFF[m])
    lay = lambda name, q, uv, tone, m: mesh(name, np.array([(c[0] - PLACE[0], c[1] + y, c[2] - PLACE[1]) for c in q]), None, np.array(uv), np.full((4, 3), tone), np.array([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)]), m)
    for e, s, long, row, rise in t.sides():
        for u, v, wide, high, kind in row:
            lay("pane", [s.at(u + a * wide / 2, v + b * high / 2, -0.19) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 0), (wide, 0), (wide, high), (0, high)], 0.35 if kind == "door" else 0.7, own["oak"] if kind == "door" else own["glass"])
    r = [np.array(c) for c in t.ring]; f = next(e for e, *_, rise in t.sides() if rise); rise = max(x[4] for x in t.sides()); a, b, c, d = (r[(f + j) % 4] for j in range(4))
    r0, r1 = (a + b) / 2 + (0, t.eave + rise, 0), (c + d) / 2 + (0, t.eave + rise, 0)
    for p, q in ((a, d), (b, c)):
        o = (p + q) / 2 - (r0 + r1) / 2; o[1] = 0; o *= 0.55 / np.linalg.norm(o); lay("reed roof", [p + o + (0, t.eave - 0.2, 0), q + o + (0, t.eave - 0.2, 0), r1, r0], [(0, 0), (3.4, 0), (3.4, -1.7), (0, -1.7)], 1.0, city["slate"])

# Åkrarna eller stranden utanför.
for e in range(len(pl.RING)):
    a, d, long, n = pl.side(e)
    if min(np.hypot(*(a + d * u - AT_)) for u in np.linspace(0, long, 30)) > 120:
        continue
    tint = (2.2, 1.9, 1.4) if e in (4, 5) else (3.4, 2.6, 1.0)
    q = [a - n * 9 - d * 60, a - n * 9 + d * (long + 60), a - n * 220 + d * (long + 60), a - n * 220 - d * 60]
    y = float(ground(*(a + d * np.clip((AT_ - a) @ d, 0, long)))) - BASE
    p = np.array([(c[0] - PLACE[0], y + h, c[1] - PLACE[1]) for c, h in zip(q, (0.02, 0.02, 1.5, 1.5))])
    mesh("fields", p, None, np.array(q) / 7, np.full((4, 3), tint), np.array([(0, 1, 2), (0, 2, 3), (0, 2, 1), (0, 3, 2)]), city["yard_ground"])
