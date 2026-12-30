FIG, FOLK = np.random.default_rng(12), {}
CLASSES = ("merchant", "craftsman", "laborer", "craftsman", "merchant", "laborer", "poor", "notable")


def part_of(name, picture):
    if name not in FOLK:
        FOLK[name] = dict(np.load(Path(OPT["folk"]) / f"{name}.npz")), material("folk " + name, (1, 1, 1), Path(OPT["folk"]) / f"{picture}.png", both=True)
    return FOLK[name]


def figure(x, z, y, yaw, tall):
    """One of the folk of the game, with the arms down and the hands before them (scripts/drapers/look.py)."""
    r = FIG
    dress = f"{CLASSES[int(r.integers(len(CLASSES)))]}_{'fm'[int(r.random() < 0.6)]}"
    a, m = part_of(dress, dress)
    p, w = a["p"].astype(float), a["w"] / 255.0
    q = np.zeros_like(p)
    bend = [r.uniform(0.2, 1.3) for _ in range(2)]

    def turned(v, about, axis, angle):
        v = v - about
        c, s = cos(angle), sin(angle)
        i, j = [(1, 2), (2, 0), (0, 1)][axis]
        out = v.copy()
        out[:, i], out[:, j] = c * v[:, i] - s * v[:, j], s * v[:, i] + c * v[:, j]
        return out + about

    for joint in range(int(a["j"].max()) + 1):
        share = (w * (a["j"] == joint)).sum(1)
        v = p
        if joint in (2, 3, 4, 5):
            side = -1 if joint % 2 == 0 else 1
            shoulder, elbow = np.array([side * 0.17, 0.43, 0.0]), np.array([side * 0.325, 0.19, 0.0])
            if joint in (4, 5):
                v = turned(v, elbow, 0, bend[(side + 1) // 2])
            v = turned(v, shoulder, 2, -side * 0.42)
            v = turned(v, shoulder, 0, 0.25)
        q += v * share[:, None]
    dye = lambda: np.array([(0.16, 0.10, 0.06), (0.09, 0.11, 0.15), (0.22, 0.07, 0.05), (0.13, 0.13, 0.08), (0.28, 0.20, 0.11), (0.07, 0.07, 0.08), (0.20, 0.15, 0.10)][int(r.integers(7))]) * 1.9
    parts = [(q + (0, 0.91, 0), a, m, dye())]
    head = int(r.integers(38))
    a, m = part_of(f"head_{head:02}", f"head_{head:02}")
    parts.append((a["p"] + (0, 0.91 + 0.575, 0), a, m, np.ones(3)))
    a, m = part_of(f"hat_{('coif', 'knotted', 'hood', 'rolled', 'straw', 'brim')[int(r.integers(6))]}", "hats")
    parts.append((a["p"] + (0, 0.91 + 0.575, 0), a, m, dye()))
    c, s = cos(yaw), sin(yaw)
    for v, a, m, tint in parts:
        v, n = v * tall, a["n"]
        spin = lambda t: np.stack([t[:, 0] * c + t[:, 2] * s, t[:, 1], -t[:, 0] * s + t[:, 2] * c], 1)
        mesh("folk", spin(v) + (x - PLACE[0], y, z - PLACE[1]), spin(n), a["uv"], np.ones((len(v), 3)) * 0.8 * tint, a["i"], m)


if OPT["folk"]:
    # Those who have their places here, and some on their way through.
    for x, z, yaw in ((-350.9, -109.9, 0.2), (-346.9, -109.9, -0.3), (-345.9, -79.4, 3.0), (-355.0, -108.6, 1.9), (-349.4, -99.2, 1.5), (-357.6, -92.0, -1.5), (-341.2, -88.7, 1.4), (-352.0, -84.5, 0.6),
                      (-340.1, -118.6, 1.6), (-340.1, -70.6, 1.5), (-368.0, -97.6, 1.4), (-333.4, -95.1, -1.4), (-372.5, -89.5, -1.7)):
        figure(x, z, float(ground(max(x, -361.5), z)) - BASE - (0.0 if x > -365 else 0.09), yaw, FIG.uniform(0.94, 1.05))
