"""Draws the statues as the game will show them, from the street and from afar.

blender -b -t 2 --python scripts/statyer/preview.py -- MODELS PICTURES OUT [--old FILE] VIEW ...

MODELS holds NAME-model.npz, PICTURES the PNG files of surfaces.py. With --old the first statues
stand there instead, from a file of triangles.
"""

import argparse
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

SUN = Vector((-0.62, 0.66, 0.42)).normalized()  # towards the sun, about noon
AT = {"dawn": (-72.0, 190.0), "seraph": (72.0, 190.0)}
# Eye and aim about the foot of a statue, how wide the picture is in degrees, its size and which model.
VIEWS = {
    "nara": ((-6.6, 1.65, -11.5), (0.4, 11.0, 0), 74, (900, 1200), "near"),
    "nara-bak": ((7.0, 1.65, 12.0), (-0.2, 11.5, 0), 74, (900, 1200), "near"),
    "sockel": ((-5.6, 1.65, -7.2), (0.2, 2.2, -0.6), 62, (1280, 800), "near"),
    "ansikte": ((-3.0, 14.0, -12.0), (0.1, 22.0, 0), 34, (900, 1000), "near"),
    "byst": ((2.6, 19.0, -14.0), (0.0, 21.5, 0), 42, (1000, 1000), "near"),
    "rygg": ((-7.0, 20.0, 15.0), (0.0, 20.5, 0), 48, (1000, 1000), "near"),
    "150": ((-30.0, 6.0, 147.0), (0.0, 15.0, 0), 16, (700, 900), "mid"),
    "150-fram": ((40.0, 6.0, -145.0), (0.0, 15.0, 0), 16, (700, 900), "mid"),
    "400": ((-120.0, 12.0, 382.0), (0.0, 15.0, 0), 7, (500, 700), "far"),
}


def picture(nodes, path, colour):
    n = nodes.new("ShaderNodeTexImage")
    n.image = bpy.data.images.load(str(path))
    if not colour:
        n.image.colorspace_settings.name = "Non-Color"
    return n


def material(name, folder, base, metal, rough, light=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, link = m.node_tree.nodes, m.node_tree.links.new
    p = nodes["Principled BSDF"]
    p.inputs["Metallic"].default_value, p.inputs["Roughness"].default_value = metal, rough
    if light:
        p.inputs["Emission Color"].default_value, p.inputs["Emission Strength"].default_value = (*light[:3], 1), light[3]
        return m
    c = nodes.new("ShaderNodeVertexColor")
    c.layer_name = "years"
    if base:
        a, r = picture(nodes, folder / f"{base}.png", True), picture(nodes, folder / f"{base}_relief.png", False)
        x = nodes.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        x.inputs["Factor"].default_value = 1.0
        link(c.outputs["Color"], x.inputs["A"])
        link(a.outputs["Color"], x.inputs["B"])
        g = nodes.new("ShaderNodeVectorMath")
        g.operation = "SCALE"
        g.inputs["Scale"].default_value = 1.28
        link(x.outputs["Result"], g.inputs[0])
        link(g.outputs[0], p.inputs["Base Color"])
        n = nodes.new("ShaderNodeNormalMap")
        link(r.outputs["Color"], n.inputs["Color"])
        link(n.outputs["Normal"], p.inputs["Normal"])
    else:
        link(c.outputs["Color"], p.inputs["Base Color"])
    return m


def put(name, q, mat, at):
    m = bpy.data.meshes.new(name)
    m.from_pydata((q["V"] + [at[0], 0, at[1]]).tolist(), [], q["T"].tolist())
    m.polygons.foreach_set("use_smooth", [True] * len(m.polygons))
    corner = q["T"].ravel()
    a = m.color_attributes.new("years", "FLOAT_COLOR", "CORNER")
    a.data.foreach_set("color", np.column_stack([q["C"][:, :3], np.ones(len(q["C"]))])[corner].ravel().astype(np.float32))
    u = m.uv_layers.new(name="uv")
    u.data.foreach_set("uv", (q["uv"] * [1, -1])[corner].ravel().astype(np.float32))
    m.normals_split_custom_set(q["N"][corner].tolist())
    m.materials.append(mat)
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    return o


def plain(name, colour, metal=0.0, rough=0.9, glow=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes["Principled BSDF"]
    p.inputs["Base Color"].default_value = (*colour, 1)
    p.inputs["Metallic"].default_value, p.inputs["Roughness"].default_value = metal, rough
    if glow:
        p.inputs["Emission Color"].default_value, p.inputs["Emission Strength"].default_value = (*glow[:3], 1), glow[3]
    return m


def solid(name, V, T, mat):
    m = bpy.data.meshes.new(name)
    m.from_pydata(np.asarray(V, float).tolist(), [], np.asarray(T).tolist())
    m.materials.append(mat)
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)


def box(name, lo, hi, mat):
    x, y, z = zip(lo, hi)
    V = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    solid(name, V, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], mat)


def person(folder, x, z, tall, turn, mats):
    """Somebody to measure by: the Seraph's gown and veil, at the size they were sewn."""
    c, s = np.cos(np.radians(turn)), np.sin(np.radians(turn))
    for name, mat in zip(("gown", "sleeves", "veil"), mats):
        q = np.load(folder / f"seraph-{name}.npz")
        V = q["V"] * tall / 1754
        P = np.column_stack([x + V[:, 0] * c + V[:, 2] * s, V[:, 1], z + V[:, 2] * c - V[:, 0] * s])
        solid(name, P, q["Q"], mat)
        o = bpy.context.collection.objects[-1]
        o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))


def main(argv):
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("models", type=Path)
    a.add_argument("pictures", type=Path)
    a.add_argument("out", type=Path)
    a.add_argument("views", nargs="+")
    a.add_argument("--who", default="dawn")
    a.add_argument("--old", type=Path)
    a.add_argument("--samples", type=int, default=48)
    a.add_argument("--scale", type=float, default=1.0)
    a = a.parse_args(argv)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine, s.cycles.samples, s.cycles.use_denoising = "CYCLES", a.samples, True
    s.view_settings.view_transform = "AgX"
    s.view_settings.look = "AgX - Medium High Contrast"
    w = s.world = bpy.data.worlds.new("sky")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.42, 0.60, 0.86, 1)
    w.node_tree.nodes["Background"].inputs[1].default_value = 1.0
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.data.angle, sun.data.color = 5.2, 0.012, (1.0, 0.93, 0.82)
    sun.matrix_world = SUN.to_track_quat("Z", "Y").to_matrix().to_4x4()
    bpy.context.collection.objects.link(sun)
    solid("street", [(-900, 0, -900), (900, 0, -900), (900, 0, 900), (-900, 0, 900)], [(0, 3, 2, 1)], plain("street", (0.17, 0.14, 0.105)))
    wall, roof = plain("wall", (0.50, 0.43, 0.30)), plain("roof", (0.20, 0.09, 0.06))
    for x, z, w_, d in ((-19, -9, 9, 13), (18.5, 4, 8, 15), (-17, 17, 9, 10), (16, -19, 10, 9)):
        box("house", (x - w_ / 2, 0, z - d / 2), (x + w_ / 2, 8.6, z + d / 2), wall)
        box("eaves", (x - w_ / 2 - 0.4, 8.6, z - d / 2 - 0.4), (x + w_ / 2 + 0.4, 9.2, z + d / 2 + 0.4), roof)
    dyed = [plain(f"dyed {k}", c) for k, c in enumerate([(0.16, 0.10, 0.07), (0.10, 0.13, 0.10), (0.28, 0.20, 0.11), (0.42, 0.37, 0.28), (0.20, 0.07, 0.05)])]
    for k, (x, z, tall, turn) in enumerate(((-4.4, -6.3, 1.66, 150), (4.9, -5.7, 1.72, 20), (5.9, 4.8, 1.62, 200), (-5.4, 6.2, 1.70, 70), (-3.4, -6.9, 1.22, 200))):
        person(a.models, x, z, tall, turn, (dyed[k % 3], dyed[k % 3], dyed[3 + k % 2]))
    cam = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    cam.data.clip_end = 3000
    bpy.context.collection.objects.link(cam)
    s.camera = cam
    stood = []
    if a.old:
        z = np.load(a.old)
        mats = {
            "bronze": plain("b", (0.0130, 0.0331, 0.0242) if a.who == "dawn" else (0.0044, 0.0055, 0.0055), 0.88 if a.who == "dawn" else 0.82, 0.42 if a.who == "dawn" else 0.5),
            "gold": plain("g", (0.83, 0.30, 0.013), 0.95, 0.24), "stone": plain("s", (0.296, 0.243, 0.162)),
            "light": plain("l", (1, 0.5, 0.1), 0, 0.5, (1.0, 0.36, 0.05, 3.4)),
        }
        for k in z.files:
            who, kind = k.split("/")
            if who == a.who:
                P = z[k].reshape(-1, 3)
                solid(k, P, np.arange(len(P)).reshape(-1, 3), mats[kind])
    else:
        z = np.load(a.models / f"{a.who}-model.npz")
        mats = {
            "bronze": material("bronze", a.pictures, "statue_bronze", 0.22, 0.56), "gold": material("gold", a.pictures, None, 0.75, 0.38),
            "stone": material("stone", a.pictures, "statue_stone", 0.0, 0.88), "mortar": material("mortar", a.pictures, None, 0.0, 1.0),
            "light": material("light", a.pictures, None, 0, 0.5, (1.0, 0.36, 0.05, 3.4)),
        }
    for name in a.views:
        eye, aim, wide, size, level = VIEWS[name]
        if not a.old:
            for o in stood:
                bpy.data.objects.remove(o)
            stood = []
            for kind, mat in mats.items():
                use = next((l for l in (level, "mid", "near") if f"{kind}/{l}/V" in z.files), None)
                if use and not (kind == "mortar" and level != "near"):
                    stood.append(put(kind, {k: z[f"{kind}/{use}/{k}"] for k in ("V", "N", "C", "uv", "T")}, mat, (0, 0)))
        back = (Vector(eye) - Vector(aim)).normalized()
        x = Vector((0, 1, 0)).cross(back).normalized()
        cam.matrix_world = Matrix.Translation(Vector(eye)) @ Matrix((x, back.cross(x), back)).transposed().to_4x4()
        cam.data.sensor_fit, cam.data.angle = "VERTICAL" if size[1] > size[0] else "HORIZONTAL", np.radians(wide)
        s.render.resolution_x, s.render.resolution_y = (int(q * a.scale) for q in size)
        s.render.filepath = str(a.out / f"{a.who}-{name}{'-forr' if a.old else ''}.png")
        bpy.ops.render.render(write_still=True)
        print("drew", s.render.filepath, flush=True)


main(sys.argv[sys.argv.index("--") + 1 :])
