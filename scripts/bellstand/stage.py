"""The stage on which a place is drawn with Blender: the light, the stuff, the houses and the ground of both cities.

`view.py` of a place puts its own options first and then takes all of this in:

    ... -- OUT VIEW [VIEW ...] [--city terraces] [--sun morning|noon|evening|grey] [--half] --tex DIRECTORY
        [--ground FILE.npz] [--near FILE.npz] [--church DIRECTORY] [--pack FILE] [--town DIRECTORY]

`--tex` has the pictures of the game as PNG, `--ground` the heights of the city that climbs as x0, z0, step and h in
rows along X, `--near` the same in a finer net round the place, `--church` the meshes of the Lanthorn, and `--town` is
scripts/gator, which knows the houses. The light is about that of the game, as in scripts/coswald/look.py.
"""
import json
import sys
from math import atan2, cos, degrees, hypot, pi, radians, sin
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
ARGS = sys.argv[sys.argv.index("--") + 1:]
OPT = dict(city="level", sun="noon", tex="", ground="", near="", church="", half=False, pack="", town=str(ROOT / "scripts/gator"))
NAMES = []
while ARGS:
    word = ARGS.pop(0)
    if word == "--half":
        OPT["half"] = True
    elif word.startswith("--"):
        OPT[word[2:]] = ARGS.pop(0)
    else:
        NAMES.append(word)
OUT = Path(NAMES.pop(0))
OUT.mkdir(parents=True, exist_ok=True)
sys.dont_write_bytecode = True
sys.path[:0] = [OPT["town"], str(ROOT / "scripts/bellstand"), str(ROOT / "scripts/coswald")]
import town as gators  # noqa: E402


def towards(eye, there, pitch, angle, high=None):
    """Eye and what it looks at in the plan, how far up, and the angle from top to bottom."""
    return eye, (degrees(atan2(eye[0] - there[0], eye[1] - there[1])), pitch), angle, high


for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
scene = bpy.context.scene


def place(p):
    return Vector((p[0], -p[2], p[1]))


# The light of the sun on a wall that looks south at noon, and of the sky on any wall. Both were
# measured in a picture from the game (scripts/sluice/look.py).
SUN = dict(morning=(1.0, 0.86, 0.64), noon=(1.03, 0.91, 0.73), evening=(1.0, 0.72, 0.42), grey=(0.05, 0.05, 0.05))[OPT["sun"]]
SKY = dict(morning=(0.72, 0.80, 0.98), noon=(0.97, 1.06, 1.28), evening=(0.55, 0.62, 0.78), grey=(1.05, 1.1, 1.2))[OPT["sun"]]


def curve(x):
    """The tone curve that the game draws with (ACES), to sRGB."""
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = np.clip((v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081) @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def linear(c):
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)


def mirrored(slope, reflectance, rough):
    """The share of the light in the shade that a surface mirrors to an eye: `ambient_light` and `F_AB` of
    `bevy_pbr`. `slope` is the sine of the angle that the eye sees it at."""
    x, y, z, w = 1 - rough, 0.0425 - 0.0275 * rough, 1.04 - 0.572 * rough, 0.022 * rough - 0.04
    a = min(x * x, 2 ** (-9.28 * slope)) * x + y
    front = 0.16 * reflectance**2
    return (front * max(z - 1.04 * a, 5e-5) + max(w + 1.04 * a, 5e-5)) * min(1, 3 * 50 * 0.33 * front)


def material(name, tint, picture=None, relief=None, wet=None, alpha=False, rough=0.9, glow=0.0, both=False, mirror=0.2):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    # `mirror` is the reflectance of the material in the game.
    p.inputs["Specular IOR Level"].default_value = 2 * mirror**2
    colour = n.new("ShaderNodeRGB")
    colour.outputs[0].default_value = (*tint, 1)
    corner = n.new("ShaderNodeVertexColor")
    corner.layer_name = "Col"

    def times(a, b):
        x = n.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        x.inputs["Factor"].default_value = 1
        x.clamp_result = False
        l.new(a, x.inputs["A"])
        l.new(b, x.inputs["B"])
        return x.outputs["Result"]

    def image(path, plain=False):
        t = n.new("ShaderNodeTexImage")
        t.image = bpy.data.images.load(str(path), check_existing=True)
        if plain:
            t.image.colorspace_settings.name = "Non-Color"
        return t

    last = times(colour.outputs[0], corner.outputs[0])
    if picture:
        t = image(picture)
        last = times(last, t.outputs[0])
        if alpha:
            seen = n.new("ShaderNodeMath")
            seen.operation = "MULTIPLY"
            l.new(t.outputs["Alpha"], seen.inputs[0])
            l.new(corner.outputs["Alpha"], seen.inputs[1])
            l.new(seen.outputs[0], p.inputs["Alpha"])
    if relief:
        bump = n.new("ShaderNodeNormalMap")
        l.new(image(relief, True).outputs[0], bump.inputs["Color"])
        l.new(bump.outputs[0], p.inputs["Normal"])
    if wet:
        part = n.new("ShaderNodeSeparateColor")
        l.new(image(wet, True).outputs[0], part.inputs[0])
        l.new(part.outputs[1], p.inputs["Roughness"])
    l.new(last, p.inputs["Base Color"])
    sky = n.new("ShaderNodeRGB")
    sky.outputs[0].default_value = (*((glow,) * 3 if glow else SKY), 1)
    if wet:
        # What is smooth mirrors the light of the shade, and the more the flatter one looks at it.
        there, dot, ramp, share = (n.new("ShaderNode" + kind) for kind in ("NewGeometry", "VectorMath", "ValToRGB", "Math"))
        dot.operation, share.operation = "DOT_PRODUCT", "LESS_THAN"
        l.new(there.outputs["Normal"], dot.inputs[0])
        l.new(there.outputs["Incoming"], dot.inputs[1])
        l.new(dot.outputs["Value"], ramp.inputs[0])
        stops = ramp.color_ramp.elements
        for x in (0.02, 0.05, 0.09, 0.14, 0.2, 0.3, 0.45, 0.7):
            stops.new(x)
        for stop in stops:
            v = mirrored(stop.position, mirror, 0.045)
            stop.color = (v, v, v, 1)
        l.new(part.outputs[1], share.inputs[0])
        share.inputs[1].default_value = 0.3
        sum_ = n.new("ShaderNodeMix")
        sum_.data_type, sum_.blend_type, sum_.clamp_result = "RGBA", "ADD", False
        l.new(share.outputs[0], sum_.inputs["Factor"])
        l.new(last, sum_.inputs["A"])
        l.new(ramp.outputs[0], sum_.inputs["B"])
        last = sum_.outputs["Result"]
    l.new(times(last, sky.outputs[0]), p.inputs["Emission Color"])
    p.inputs["Emission Strength"].default_value = 1
    if not both:
        # The game leaves out the backs of faces.
        side, none, pick = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader")
        l.new(side.outputs["Backfacing"], pick.inputs[0])
        l.new(p.outputs[0], pick.inputs[1])
        l.new(none.outputs[0], pick.inputs[2])
        l.new(pick.outputs[0], n["Material Output"].inputs[0])
    return m


def mesh(name, p, n, uv, c, i, m):
    me = bpy.data.meshes.new(name)
    v = np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
    me.vertices.add(len(v))
    me.vertices.foreach_set("co", v.astype(np.float32).ravel())
    me.loops.add(i.size)
    me.loops.foreach_set("vertex_index", i.astype(np.int32).ravel())
    me.polygons.add(len(i))
    me.polygons.foreach_set("loop_start", np.arange(0, i.size, 3, dtype=np.int32))
    me.update(calc_edges=True)
    t = uv[i.ravel()].astype(np.float32).copy()
    t[:, 1] = 1 - t[:, 1]
    me.uv_layers.new(name="UV").data.foreach_set("uv", t.ravel())
    col = me.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    col.data.foreach_set("color", (c if c.shape[1] == 4 else np.pad(c, ((0, 0), (0, 1)), constant_values=1)).astype(np.float32).ravel())
    if n is not None:
        me.normals_split_custom_set_from_vertices(np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1).tolist())
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    me.materials.append(m)
    return o


T = ROOT / "assets/textures"
RAW = Path(OPT["tex"])
city = {k: material(k, linear(c), T / f"ombreval_{k}.png", both=True) for k, c in dict(
    timber=(0.72, 0.65, 0.56), plaster=(0.86, 0.81, 0.70), terracotta=(0.78, 0.70, 0.62), fieldstone=(0.72, 0.69, 0.65), slate=(0.72, 0.75, 0.78),
    paving=(0.78, 0.75, 0.69), cobbles=(0.72, 0.70, 0.66), yard_ground=(0.62, 0.60, 0.54), limestone=(0.90, 0.87, 0.80),
    linen=(0.93, 0.92, 0.88), canvas=(0.92, 0.90, 0.86)).items()}
dark = dict(doors=material("doors", linear((0.075, 0.045, 0.028)), both=True), glass=material("panes", linear((0.08, 0.10, 0.115)), rough=0.28, both=True))
raw = lambda name: RAW / f"{name}.png"
# As in bell_square.rs.
own = dict(
    stone=material("stone", (1, 1, 1), raw("bellstand_stone"), raw("bellstand_stone_relief")),
    rubble=material("rubble", (1, 1, 1), raw("gaunt_stone"), raw("gaunt_stone_relief")),
    fine=material("fine", (0.56, 0.555, 0.57), raw("coswald_stone"), raw("coswald_stone_relief")),
    oak=material("oak", (0.98, 0.91, 0.83), raw("coswald_oak"), raw("coswald_oak_relief")),
    slate=material("slate", (1, 1, 1), raw("lanthorn_slate"), mirror=0.1),
    tile=material("tile", (0.62, 0.72, 0.82), raw("coswald_tile"), raw("coswald_tile_relief"), mirror=0.1),
    iron=material("iron", linear((0.055, 0.06, 0.06)), rough=0.68), glass=material("glass", linear((0.05, 0.06, 0.065)), rough=0.3),
    glow=material("glow", (1.0, 0.62, 0.25), glow=2.5), paper=material("paper", (0.40, 0.345, 0.255)), rope=city["linen"],
    lime=material("lime", linear((0.86, 0.81, 0.70)), T / "ombreval_plaster.png"),
)

def heights(path):
    return np.load(path) if path and OPT["city"] == "terraces" else None


grid, near = heights(OPT["ground"]), heights(OPT["near"])
LIFTS = {line.split("\t")[0]: float(line.split("\t")[1]) for line in (ROOT / "src/city/foundations/houses.tsv").read_text().splitlines()[1:]}


def read(g, x, z):
    """Heights between the points of a net, and whether the net goes so far."""
    h = g["h"]
    u, v = (x - g["x0"]) / g["step"], (z - g["z0"]) / g["step"]
    has = (u >= 0) & (v >= 0) & (u <= h.shape[0] - 1) & (v <= h.shape[1] - 1)
    u, v = np.clip(u, 0, h.shape[0] - 1.001), np.clip(v, 0, h.shape[1] - 1.001)
    i, j = u.astype(int), v.astype(int)
    a, b = u - i, v - j
    return (h[i, j] * (1 - a) + h[i + 1, j] * a) * (1 - b) + (h[i, j + 1] * (1 - a) + h[i + 1, j + 1] * a) * b, has


def ground(x, z):
    """World height at a point of the plan, as many at a time as wanted."""
    x, z = np.asarray(x, float), np.asarray(z, float)
    if grid is None:
        return np.zeros(np.broadcast(x, z).shape)
    high, _ = read(grid, x, z)
    if near is not None:
        fine, has = read(near, x, z)
        high = np.where(has, fine, high)
    return high


def lifted(house):
    return LIFTS.get(house, 0.0) if grid is not None else 0.0


def read_pack(place, base, stuff):
    """The meshes of a place, as the game reads them. `base` is how high it stands, or a function that has the heights
    of the corners by the name of a batch and where they are."""
    data = Path(OPT["pack"]).read_bytes()
    batches, _ = unpack_from("<2I", data, 8)
    at = 16

    def take(kind, *shape):
        nonlocal at
        a = np.frombuffer(data, kind, int(np.prod(shape)), at).reshape(shape)
        at += a.nbytes
        return a

    for _ in range(batches):
        name = take("S8", 1)[0].decode()
        count, corners = take("<u4", 2)
        p = take("<f4", count, 3).copy()
        n = take("i1", count, 4)[:, :3] / 127
        take("i1", count, 4)
        uv, c = take("<f4", count, 2), take("u1", count, 4) / 255 * 4.0
        i = take("<u4", corners // 3, 3)
        p += (place[0], 0, place[1])
        p[:, 1] += base(name, p) if callable(base) else base
        mesh(name, p, n, uv, c, i, stuff[name])


def houses(middle, far, but=()):
    """The town round a place, by scripts/gator, without some of its houses."""

    class Town(gators.Town):
        def house(self, house):
            if house["id"] in but:
                return
            first = {k: len(m.rows) for k, m in self.m.items()}
            super().house(house)
            lift = lifted(house["id"])
            if not lift:
                return
            for k, m in self.m.items():
                for r in range(first.get(k, 0), len(m.rows)):
                    row = m.rows[r]
                    m.rows[r] = (row[0], row[1] + lift, *row[2:])
            # Its base, down the slope.
            if house["use"] != "bridge" and house["id"] != "named_malt_house":
                stone = self.mesh("fieldstone")
                stone.colour = (2.6, 2.5, 2.4, 1)
                for _, a, d, n, long in self.edges([tuple(p) for p in house["polygon"]]):
                    b = a + d * long
                    stone.quad([(a[0], lift - 4, a[1]), (b[0], lift - 4, b[1]), (b[0], lift, b[1]), (a[0], lift, a[1])], (n[0], 0, n[1]), [(0, 4 / 7), (long / 7, 4 / 7), (long / 7, 0), (0, 0)])

        def streets(self, middle, far):
            pass

    town = Town(tuple(middle), far, True)
    skin = dict(plaster="plaster", fieldstone="fieldstone", limestone="limestone", terracotta="terracotta", slate="slate", sills="timber", framing="timber")
    for name, m in town.m.items():
        a = m.array()
        if len(a):
            mesh("town " + name, a[:, :3], None, a[:, 6:8], np.clip(a[:, 10:14], 0, 8) * (1, 1, 1, 0) + (0, 0, 0, 1), np.arange(len(a)).reshape(-1, 3), dark.get(name) or city[skin[name]])


def inside(ring, spot):
    """Which of the points lie in a polygon."""
    out = np.zeros(len(spot), bool)
    for (x0, z0), (x1, z1) in zip(ring, ring[1:] + ring[:1]):
        cross = (spot[:, 1] < z0) != (spot[:, 1] < z1)
        out ^= cross & (spot[:, 0] < (x1 - x0) * (spot[:, 1] - z0) / ((z1 - z0) or 1e-9) + x0)
    return out


def soil(x, z, step=1.0, hole=None):
    """The ground from `x[0]` to `x[1]` and so on. `hole` is where a finer piece of it lies."""
    plan = gators.PLAN
    xs, zs = np.arange(x[0], x[1], step), np.arange(z[0], z[1], step)
    X, Z = np.meshgrid(xs + step / 2, zs + step / 2, indexing="ij")
    spot = np.stack([X.ravel(), Z.ravel()], 1)
    kind = np.zeros(len(spot), int)
    for s in plan["sites"]:
        if s["kind"] in ("square", "monument", "precinct") and s["id"] != "lanthorn_precinct":
            kind[inside(s["polygon"], spot)] = 2
    for r in plan["roads"]:
        for a, b in zip(r["points"], r["points"][1:]):
            a, b = np.array(a, float), np.array(b, float)
            t = np.clip(((spot - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
            kind[np.linalg.norm(spot - a - t[:, None] * (b - a), axis=1) < r["width_m"] / 2 + 0.3] = 1
    if hole:
        (hx0, hx1), (hz0, hz1) = hole
        kind[(spot[:, 0] > hx0) & (spot[:, 0] < hx1) & (spot[:, 1] > hz0) & (spot[:, 1] < hz1)] = -1
    kind = kind.reshape(X.shape)
    gx, gz = np.meshgrid(np.append(xs, xs[-1] + step), np.append(zs, zs[-1] + step), indexing="ij")
    top = np.stack([gx, ground(gx, gz), gz], -1).reshape(-1, 3)
    k = np.arange(gx.size).reshape(gx.shape)
    for which, name, tone in ((0, "yard_ground", (0.9, 0.86, 0.80)), (1, "cobbles", (0.75, 0.72, 0.66)), (2, "paving", (0.60, 0.57, 0.52))):
        i, j = np.nonzero(kind == which)
        a, b, c, d = k[i, j], k[i + 1, j], k[i + 1, j + 1], k[i, j + 1]
        tri = np.concatenate([np.stack([a, d, c], 1), np.stack([a, c, b], 1)])
        if len(tri):
            mesh("ground " + name, top, None, top[:, [0, 2]] / 6.0, np.ones_like(top) * tone, tri, city[name])


def terraces(x, z):
    """The walls between the terraces, with a breast of stone along the edge."""
    if grid is None:
        return
    p, uv, c, i = [], [], [], []
    for row in (ROOT / "crates/cathedral-sim/src/terrain/walls.tsv").read_text().splitlines()[1:]:
        line = [np.array([float(v) for v in corner.split(",")]) for corner in row.split("\t")]
        run = 0.0
        for a, b in zip(line, line[1:]):
            long = np.linalg.norm(b - a)
            if long < 1e-3 or not (x[0] < a[0] < x[1] and z[0] < a[1] < z[1]):
                continue
            d = (b - a) / long
            # The lower ground is on the left of a line, by scripts/terrain/README.md. Ask both sides.
            n = np.array([d[1], -d[0]])
            count = max(1, int(np.ceil(long / 1.0)))
            for k in range(count):
                q0, q1 = a + d * long * k / count, a + d * long * (k + 1) / count
                sides = [[float(ground(*(q + n * s * 0.75))) for q in (q0, q1)] for s in (-1, 1)]
                s = -1 if sum(sides[0]) < sum(sides[1]) else 1
                low, high = sides[0 if s < 0 else 1], sides[1 if s < 0 else 0]
                first, off = len(p), n * s
                for (q, lo, hi, r) in ((q0, low[0], high[0], run + long * k / count), (q1, low[1], high[1], run + long * (k + 1) / count)):
                    front, back = q + off * 0.32, q - off * 0.05
                    p.extend([(front[0], lo - 0.4, front[1]), (front[0], hi + 0.95, front[1]), (back[0], hi + 0.95, back[1]), (back[0], hi - 0.3, back[1])])
                    uv.extend([(r / 5, -lo / 5), (r / 5, -(hi + 0.95) / 5), (r / 5, -(hi + 1.3) / 5), (r / 5, -(hi - 0.3) / 5)])
                    c.extend([(1.2, 1.15, 1.1), (1.9, 1.85, 1.75), (2.0, 1.95, 1.85), (1.5, 1.45, 1.4)])
                for m in range(3):
                    i.extend([(first + m, first + m + 1, first + 4 + m + 1), (first + m, first + 4 + m + 1, first + 4 + m)])
            run += long
    if p:
        mesh("terrace walls", np.array(p), None, np.array(uv), np.array(c), np.array(i), city["fieldstone"])


def box(x, y, z, m, tint=(1, 1, 1), tile=5.0, lift=0.0):
    out, uv, idx = [], [], []
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    for f in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        first = len(out)
        for v in f:
            u, h, w = c[v]
            out.append((u, h + lift, w))
            uv.append(((u + w) / tile, -h / tile if f not in ((2, 3, 7, 6), (0, 4, 5, 1)) else w / tile))
        idx += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
    p = np.array(out)
    mesh("box", p, None, np.array(uv), np.ones_like(p) * tint, np.array(idx), m)


def church():
    """The Lanthorn, on its own floor."""
    if not OPT["church"]:
        return
    lift = 30.0 if grid is not None else 0.0
    tone = dict(stone=(0.46, 0.43, 0.37), norr=(0.46, 0.43, 0.37), thin=(0.44, 0.41, 0.36), lead=(0.16, 0.17, 0.19), glass=(0.05, 0.06, 0.09))
    for name, c in tone.items():
        file = Path(OPT["church"]) / f"{name}.npz"
        if file.exists():
            a = np.load(file)
            mesh("church " + name, a["pos"] + (0, lift, 0), None, a["uv"], np.ones_like(a["pos"]), a["idx"], material("church " + name, c))


def lamps(where):
    """Flames, each as (place in the world, lumens, reach). At noon a watt is as many lumens as this in the picture."""
    for i, (at, lumens, _) in enumerate(where):
        light = bpy.data.lights.new(f"flame {i}", "POINT")
        light.energy, light.color, light.shadow_soft_size, light.use_shadow = lumens * 1.17e-4, (1.0, 0.56, 0.24), 0.1, False
        o = bpy.data.objects.new(f"flame {i}", light)
        scene.collection.objects.link(o)
        o.location = place(at)


def people(crowd):
    """Posts, for the scale of it: (x, z) or (x, z, height over the street)."""
    folk = material("folk", (0.10, 0.075, 0.055))
    for x, z, *up_ in crowd:
        y = float(ground(x, z)) + (up_[0] if up_ else 0)
        for r, h, up in ((0.21, 1.38, 0.69), (0.115, 0.25, 1.52)):
            bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=h, location=place((x, y + up, z)), vertices=12)
            bpy.context.object.data.materials.append(folk)


def sunlight(hour):
    lat, decl, h = radians(48), radians(23.44), (hour / 24 - 0.5) * 2 * pi
    up = sin(lat) * sin(decl) + cos(lat) * cos(decl) * cos(h)
    return (-cos(decl) * sin(h), max(up, -0.15), (sin(lat) * up - sin(decl)) / cos(lat))


def shoot(views, base=0.0):
    """Light the stage and draw what was asked for. `base` is under the views that have a height of their own."""
    hour = dict(morning=8.0, noon=12.0, evening=17.6, grey=13.5)[OPT["sun"]]
    lamp = bpy.data.lights.new("sun", "SUN")
    # The noon sun stands so high that a wall gets no more than this share of it.
    lamp.energy, lamp.color, lamp.angle = pi / 0.416, SUN, 0.009 if OPT["sun"] != "grey" else 0.3
    o = bpy.data.objects.new("sun", lamp)
    scene.collection.objects.link(o)
    o.rotation_euler = place(sunlight(hour)).to_track_quat("Z", "Y").to_euler()
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    back = world.node_tree.nodes["Background"]
    back.inputs[0].default_value = (*(0.62 * v for v in ((0.52, 0.72, 0.88) if OPT["sun"] != "grey" else (0.9, 0.95, 1.0))), 1)
    world.cycles_visibility.diffuse = False
    scene.render.engine = "CYCLES"
    scene.cycles.device, scene.cycles.samples, scene.cycles.use_denoising = "CPU", 14, True
    scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces, scene.cycles.transparent_max_bounces = 4, 0, 1, 6
    scene.render.image_settings.file_format, scene.render.image_settings.color_depth = "OPEN_EXR", "32"
    for name in NAMES:
        (x, z), (yaw, pitch), angle, high = views[name]
        y = high + base if high else float(ground(x, z)) + 1.56
        a, b = radians(yaw), radians(pitch)
        gaze = (-sin(a) * cos(b), sin(b), -cos(a) * cos(b))
        cam = bpy.data.cameras.new(name)
        o = bpy.data.objects.new(name, cam)
        scene.collection.objects.link(o)
        scene.camera = o
        o.location, o.rotation_euler = place((x, y, z)), place(gaze).to_track_quat("-Z", "Y").to_euler()
        cam.sensor_fit, cam.angle, cam.clip_end = "VERTICAL", radians(angle), 2000
        scene.render.resolution_x, scene.render.resolution_y = (1152, 768) if name.startswith("lore") else (1120, 630)
        scene.render.resolution_percentage = 60 if OPT["half"] else 100
        path = str(OUT / f"{name}-{OPT['city']}-{OPT['sun']}")
        scene.render.filepath = path + ".exr"
        bpy.ops.render.render(write_still=True)
        raw_ = bpy.data.images.load(path + ".exr")
        w, h = raw_.size
        light = np.empty(w * h * 4, np.float32)
        raw_.pixels.foreach_get(light)
        done = bpy.data.images.new(name, w, h)
        done.colorspace_settings.name = "Non-Color"
        done.pixels.foreach_set(np.concatenate([curve(light.reshape(-1, 4)[:, :3].astype(float)), np.ones((w * h, 1))], 1).ravel().astype(np.float32))
        done.filepath_raw, done.file_format = path + ".png", "PNG"
        done.save()
        Path(path + ".exr").unlink()
        print("drew", path + ".png")
