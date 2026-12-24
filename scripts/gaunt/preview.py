"""Draw Gaunt Passage from the packed files, lit about as the game lights it: the sky by what
was baked, the lamps without shadows, no bounces, the exposure and the tone curve of the game.

    blender -b -t 2 --python scripts/gaunt/preview.py -- OUT_DIRECTORY PNG_DIRECTORY [--night] [NAME ...]

PNG_DIRECTORY has the pictures as paint.py --png leaves them. It is a sketch and no proof: the
houses outside are boxes, and only the game shows the game.
"""
import argparse
import struct
import sys
from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
ROOT = HERE.parents[1]
from lamps import DAY, LAMPS, SPOTS, WARM  # noqa: E402

EXPOSURE = 1 / (1.2 * 2**12.8)
CAMERAS = {      # eye, turn from -Z to the left and up in degrees, height of the field of view
    "lore": ((-158.75, 1.60, 0.15), -11.5, 1.5, 45),
    "midja": ((-158.6, 1.55, 6.5), -2, 1, 50),
    "gallret": ((-158.4, 1.55, 13.0), -8, 0, 55),
    "knaet": ((-158.1, 1.55, 23.6), 0, 2, 55),
    "garden": ((-170.6, 1.55, 27.6), -74, 2, 50),
    "gatan": ((-160.2, 1.55, -20.6), 176, 1, 50),
    "bakat": ((-160.2, 1.55, -13.2), 170, 0, 55),
    "kedjan": ((-159.85, 1.50, -14.35), 8, -19, 34),
    "arkaden": ((-165.2, 1.55, 26.5), -88, 1, 50),
    "karran": ((-160.2, 1.55, -6.1), -42, -2, 55),
}


def unpack(path):
    raw = path.read_bytes()
    assert raw[:8] == b"GAUNT\x03\0\0"
    count, at = struct.unpack_from("<I", raw, 8)[0], 12
    for _ in range(count):
        name = raw[at:at + 8].rstrip(b"\0").decode()
        n, m = struct.unpack_from("<II", raw, at + 8)
        rows = np.frombuffer(raw, "<f4", n * 18, at + 16).reshape(n, 18)
        tri = np.frombuffer(raw, "<u4", m * 3, at + 16 + n * 72).reshape(m, 3)
        at += 16 + n * 72 + m * 12
        yield name, rows, tri


def turn(p):
    p = np.asarray(p, float)
    return np.stack([p[..., 0] + 158, -p[..., 2], p[..., 1]], -1)


def material(name, png, colour, rough, spec, scale=(1, 1), relief=None, wet=None, glow=None, sky=(1.25, 1.5, 1.95)):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nodes, link = mat.node_tree.nodes, mat.node_tree.links.new
    nodes.clear()
    out, add = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeAddShader")
    body, shine = nodes.new("ShaderNodeBsdfPrincipled"), nodes.new("ShaderNodeEmission")
    body.inputs["Roughness"].default_value = rough
    body.inputs["Specular IOR Level"].default_value = spec
    base = nodes.new("ShaderNodeVertexColor")
    base.layer_name = "tone"
    tint = nodes.new("ShaderNodeMix")
    tint.data_type, tint.blend_type = "RGBA", "MULTIPLY"
    tint.inputs[0].default_value = 1
    tint.clamp_result = False
    tint.inputs[6].default_value = (*colour, 1)
    link(base.outputs[0], tint.inputs[7])
    last = tint.outputs[2]
    if png:
        uv = nodes.new("ShaderNodeMapping")
        uv.inputs["Scale"].default_value = (*scale, 1)
        where = nodes.new("ShaderNodeUVMap")
        link(where.outputs[0], uv.inputs[0])
        pic = nodes.new("ShaderNodeTexImage")
        pic.image = bpy.data.images.load(str(png))
        link(uv.outputs[0], pic.inputs[0])
        more = nodes.new("ShaderNodeMix")
        more.data_type, more.blend_type = "RGBA", "MULTIPLY"
        more.inputs[0].default_value = 1
        more.clamp_result = False
        link(last, more.inputs[6]), link(pic.outputs[0], more.inputs[7])
        last = more.outputs[2]
        if relief:
            bump = nodes.new("ShaderNodeTexImage")
            bump.image = bpy.data.images.load(str(relief))
            bump.image.colorspace_settings.name = "Non-Color"
            link(uv.outputs[0], bump.inputs[0])
            way = nodes.new("ShaderNodeNormalMap")
            way.uv_map = "UVMap"
            link(bump.outputs[0], way.inputs["Color"])
            link(way.outputs[0], body.inputs["Normal"])
        if wet:
            pool = nodes.new("ShaderNodeTexImage")
            pool.image = bpy.data.images.load(str(wet))
            pool.image.colorspace_settings.name = "Non-Color"
            link(uv.outputs[0], pool.inputs[0])
            part = nodes.new("ShaderNodeSeparateColor")
            link(pool.outputs[0], part.inputs[0]), link(part.outputs[1], body.inputs["Roughness"])
    link(last, body.inputs["Base Color"])
    seen = nodes.new("ShaderNodeVertexColor")
    seen.layer_name = "sky"
    lit = nodes.new("ShaderNodeMix")
    lit.data_type, lit.blend_type = "RGBA", "MULTIPLY"
    lit.inputs[0].default_value = 1
    lit.clamp_result = False
    link(last, lit.inputs[6]), link(seen.outputs[0], lit.inputs[7])
    tone = nodes.new("ShaderNodeMix")
    tone.data_type, tone.blend_type = "RGBA", "MULTIPLY"
    tone.inputs[0].default_value = 1
    tone.clamp_result = False
    tone.inputs[7].default_value = (*np.full(3, 1 / np.pi), 1)
    link(lit.outputs[2], tone.inputs[6])
    link(tone.outputs[2], shine.inputs[0])
    if glow:
        tone.inputs[7].default_value = (*glow, 1)
        link(base.outputs[0], tone.inputs[6])
    link(body.outputs[0], add.inputs[0]), link(shine.outputs[0], add.inputs[1]), link(add.outputs[0], out.inputs[0])
    return mat


SKY_NOW = [np.ones(3)]


def mesh(name, p, t, uv, tone, sky, mat, n=None, glow=0.0, day=0.0):
    glow, day = np.broadcast_to(glow, len(p)), np.broadcast_to(day, len(p))
    m = bpy.data.meshes.new(name)
    m.from_pydata(turn(p).tolist(), [], t.tolist())
    layer = m.uv_layers.new(name="UVMap")
    corners = np.asarray(uv)[t.reshape(-1)].copy()
    corners[:, 1] = 1 - corners[:, 1]
    layer.data.foreach_set("uv", corners.reshape(-1).astype(np.float32))
    for key, value in (("tone", tone), ("sky", (np.asarray(sky)[:, None] * SKY_NOW[0] + (np.asarray(glow)[:, None] * np.array(WARM) + np.asarray(day)[:, None] * np.array(DAY)) * EXPOSURE * np.pi))):
        a = m.color_attributes.new(key, "FLOAT_COLOR", "POINT")
        a.data.foreach_set("color", np.concatenate([value, np.ones((len(p), 1))], 1).reshape(-1).astype(np.float32))
    m.polygons.foreach_set("use_smooth", np.ones(len(t), bool))
    if n is not None:
        m.normals_split_custom_set_from_vertices(np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1).tolist())
    m.materials.append(mat)
    o = bpy.data.objects.new(name, m)
    bpy.context.scene.collection.objects.link(o)
    return o


def aces(x):
    a = np.array([[0.59719, 0.35458, 0.04823], [0.07600, 0.90834, 0.01566], [0.02840, 0.13383, 0.83777]])
    c = np.array([[1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]])
    v = x @ a.T
    v = (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081)
    v = np.clip(v @ c.T, 0, 1)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * v**(1 / 2.4) - 0.055)


def town(png, night):
    """The street outside as the player sees it past the gate, in boxes."""
    tex = ROOT / "assets/textures"
    sky = (0.38, 0.62, 1.13) if night else (2.09, 2.24, 2.52)
    half = material("half", tex / "ombreval_half_timber.png", (0.62, 0.58, 0.50), 0.9, 0.2, sky=sky)
    field = material("field", tex / "ombreval_fieldstone.png", (1.6, 1.55, 1.45), 0.9, 0.2, sky=sky)
    plaster = material("plaster", tex / "ombreval_plaster.png", (0.70, 0.62, 0.45), 0.9, 0.2, sky=sky)
    yard = material("yard", tex / "ombreval_yard_ground.png", (0.34, 0.32, 0.25), 0.97, 0.2, sky=sky)
    roof = material("roof", tex / "ombreval_terracotta.png", (0.56, 0.45, 0.34), 0.9, 0.2, sky=sky)

    def house(ring, y0, y1, mat, tile=7.0, peak=None):
        ring = np.asarray(ring, float)
        for i in range(len(ring)):
            a, c = ring[i], ring[(i + 1) % len(ring)]
            long = np.linalg.norm(c - a)
            p = [(a[0], y0, a[1]), (c[0], y0, c[1]), (c[0], y1, c[1]), (a[0], y1, a[1])]
            mesh("w", np.array(p), np.array([(0, 1, 2), (0, 2, 3)]), np.array([(0, -y0 / tile), (long / tile, -y0 / tile), (long / tile, -y1 / tile), (0, -y1 / tile)]),
                 np.ones((4, 3)), np.full(4, 0.55), mat)
        c = ring.mean(0)
        for i in range(len(ring)):
            a, d = ring[i] + (ring[i] - c) * 0.05, ring[(i + 1) % len(ring)] + (ring[(i + 1) % len(ring)] - c) * 0.05
            mesh("r", np.array([(a[0], y1, a[1]), (d[0], y1, d[1]), (c[0], y1 + (peak or 0.01), c[1])]), np.array([(0, 1, 2)]), np.array([(0, 0), (1.5, 0), (0.7, -1)]),
                 np.ones((3, 3)), np.full(3, 0.9), roof)
    house([(-176.827, -31.937), (-167.495, -35.27), (-163.34, -23.636), (-172.672, -20.303)], -0.2, 13, half, 6, 3)
    house([(-158.2, -38.2), (-149.8, -41.2), (-145.7, -30.0), (-154.3, -27.0)], -0.2, 10, half, 6, 3)
    house([(-164.8, -50.2), (-156.2, -53.3), (-152.0, -41.7), (-160.5, -38.6)], -0.2, 10, plaster, 7, 3)
    house([(-180.8, -49.9), (-169.4, -55.0), (-166.0, -47.2), (-177.3, -42.1)], -0.2, 13, half, 6, 3)
    house([(-169, -61), (-152, -68), (-156, -75), (-172, -70)], -0.2, 13, plaster, 7, 3)
    house([(-178.824, -4.236), (-160.868, -5.491), (-158.776, 24.436), (-176.732, 25.691)], -0.6, 9.9, plaster, 7, 4)
    top = 3.9
    for a, c, y0, y1 in (((-166.8, -15.9), (-121.8, -15.9), top, 13.1), ((-157.8, 26.1), (-157.8, -5.9), top, 13.1), ((-157.8, -5.9), (-166.8, -5.9), top, 13.1),
                         ((-166.8, -5.9), (-166.8, -15.9), -0.3, 13.1), ((-166.8, 26.1), (-157.8, 26.1), top, 13.1), ((-166.8, 32.1), (-166.8, 27.28), -0.3, 13.1), ((-166.8, 27.28), (-166.8, 26.1), top, 13.1),
                         ((-166.8, -15.9), (-162.0, -15.9), -0.3, top), ((-158.1, -15.9), (-121.8, -15.9), -0.3, top), ((-162.0, -15.9), (-158.1, -15.9), top - 0.1, top + 0.1)):
        long = np.hypot(c[0] - a[0], c[1] - a[1])
        mesh("g", np.array([(a[0], y0, a[1]), (c[0], y0, c[1]), (c[0], y1, c[1]), (a[0], y1, a[1])]), np.array([(0, 1, 2), (0, 2, 3)]),
             np.array([(0, -y0 / 7), (long / 7, -y0 / 7), (long / 7, -y1 / 7), (0, -y1 / 7)]), np.ones((4, 3)), np.full(4, 0.5), field)
    mesh("t", np.array([(-166.8, 13.1, -15.9), (-121.8, 13.1, -15.9), (-121.8, 13.1, 32.1), (-157.8, 13.1, 32.1), (-157.8, 13.1, -5.9), (-166.8, 13.1, -5.9)]),
         np.array([(0, 1, 5), (1, 4, 5), (1, 2, 4), (2, 3, 4)]), np.zeros((6, 2)), np.ones((6, 3)), np.ones(6), roof)
    g = 60.0
    mesh("ground", np.array([(-158 - g, -0.035, -g), (-158 + g, -0.035, -g), (-158 + g, -0.035, g), (-158 - g, -0.035, g)]), np.array([(0, 2, 1), (0, 3, 2)]),
         np.array([(0, 0), (2 * g / 6, 0), (2 * g / 6, 2 * g / 6), (0, 2 * g / 6)]), np.ones((4, 3)), np.full(4, 0.85), yard)
    # Somebody on the way, for the scale.
    cloth = material("cloth", None, (0.07, 0.065, 0.055), 0.9, 0.2, sky=sky)
    for x, z in ((-160.9, -17.4), (-160.2, -19.5)):
        t = np.linspace(0, 2 * np.pi, 13)
        prof = [(0.17, 0.0), (0.24, 0.5), (0.20, 1.0), (0.23, 1.35), (0.09, 1.48), (0.11, 1.62), (0.09, 1.75), (0.0, 1.78)]
        p = np.array([[(x + r * np.cos(a), y, z + 0.7 * r * np.sin(a)) for r, y in prof] for a in t])
        k = np.arange(13 * 8).reshape(13, 8)
        tri = np.stack([k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, :-1], k[1:, 1:], k[:-1, 1:]], -1).reshape(-1, 3)
        mesh("man", p.reshape(-1, 3), tri, np.zeros((104, 2)), np.ones((104, 3)), np.full(104, 0.6), cloth)


def main(options):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = options.samples
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 0
    scene.render.threads_mode, scene.render.threads = "FIXED", 2
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    back = world.node_tree.nodes["Background"]
    night = options.night
    SKY_NOW[0] = np.array((0.38, 0.62, 1.13) if night else (2.09, 2.24, 2.52))
    back.inputs[0].default_value = (0.02, 0.03, 0.06, 1) if night else (0.62, 0.86, 1.25, 1)
    world.cycles_visibility.diffuse = world.cycles_visibility.glossy = False
    png = options.png
    tex = ROOT / "assets/textures"
    sky = (0.38, 0.62, 1.13) if night else (2.09, 2.24, 2.52)
    mats = {
        "salt": material("salt", png / "gaunt_salt_wall.png", (1, 1, 1), 0.93, 0.2, relief=png / "gaunt_salt_wall_relief.png", sky=sky),
        "stone": material("stone", png / "gaunt_stone.png", (1, 1, 1), 0.92, 0.2, relief=png / "gaunt_stone_relief.png", sky=sky),
        "field": material("field2", tex / "ombreval_fieldstone.png", (0.477, 0.434, 0.381), 0.91, 0.28, sky=sky),
        "floor": material("floor", png / "gaunt_floor.png", (1, 1, 1), 0.5, 0.5, relief=png / "gaunt_floor_relief.png", wet=png / "gaunt_floor_wet.png", sky=sky),
        "timber": material("timber", tex / "ombreval_timber.png", (1, 1, 1), 0.85, 0.25, sky=sky),
        "slate": material("slate", tex / "ombreval_slate.png", (0.48, 0.52, 0.57), 0.8, 0.28, sky=sky),
        "cloth": material("cloth2", tex / "ombreval_canvas.png", (1, 1, 1), 0.95, 0.15, sky=sky),
        "plain": material("plain", None, (1, 1, 1), 0.55, 0.4, sky=sky),
        "iron": material("iron", None, (1, 1, 1), 0.75, 0.4, sky=sky),
        "glass": material("glass", None, (0.02, 0.015, 0.01), 0.4, 0.1, glow=(9.0, 4.4, 1.3)),
    }
    for name, rows, tri in unpack(ROOT / "assets/places/gaunt.bin"):
        o = mesh(name, rows[:, :3], tri, rows[:, 10:12], rows[:, 12:15], rows[:, 15], mats[name], rows[:, 3:6], rows[:, 16], rows[:, 17] * (0.0 if night else 1.0))
        o.visible_shadow = name != "glass"
    town(png, night)
    if not night:
        sun = bpy.data.lights.new("sun", "SUN")
        sun.energy, sun.angle, sun.color = 100_000 * EXPOSURE, 0.009, (1.0, 0.93, 0.82)
        o = bpy.data.objects.new("sun", sun)
        way = np.array([-0.50, 0.62, 0.36])      # to the sun, X Y Z: past noon, over Ferrant's roof
        from mathutils import Vector
        o.rotation_euler = Vector((way[0], -way[2], way[1])).to_track_quat("Z", "Y").to_euler()
        scene.collection.objects.link(o)
    for at, lumens, colour, reach in LAMPS:
        lamp = bpy.data.lights.new("lamp", "POINT")
        lamp.energy, lamp.color, lamp.shadow_soft_size = lumens * EXPOSURE, colour, 0.05
        lamp.use_shadow = False
        o = bpy.data.objects.new("lamp", lamp)
        o.location = turn(at)
        scene.collection.objects.link(o)
    for at, to, lumens, colour, angle, reach in SPOTS:
        if night:
            continue
        lamp = bpy.data.lights.new("spot", "SPOT")
        lamp.energy, lamp.color, lamp.shadow_soft_size = lumens * EXPOSURE, colour, 0.3
        lamp.spot_size, lamp.spot_blend, lamp.use_shadow = 2 * angle, 0.7, False
        o = bpy.data.objects.new("spot", lamp)
        from mathutils import Vector
        a, c = turn(at), turn(to)
        o.location = a
        o.rotation_euler = Vector(a - c).to_track_quat("Z", "Y").to_euler()
        scene.collection.objects.link(o)
    camera = bpy.data.cameras.new("eye")
    eye = bpy.data.objects.new("eye", camera)
    scene.collection.objects.link(eye)
    scene.camera = eye
    camera.sensor_fit, camera.clip_start = "VERTICAL", 0.05
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_depth = "32"
    options.out.mkdir(parents=True, exist_ok=True)
    for name in options.names or CAMERAS:
        at, yaw, pitch, fov = CAMERAS[name]
        wide = (1200, 800) if name == "lore" else (1280, 720)
        scene.render.resolution_x, scene.render.resolution_y = (int(v * options.scale) for v in wide)
        eye.location = turn(at)
        eye.rotation_euler = (np.radians(90 + pitch), 0, np.radians(yaw))
        camera.angle = np.radians(fov)
        path = options.out / f"{name}{'-natt' if night else ''}"
        scene.render.filepath = str(path) + ".exr"
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(str(path) + ".exr")
        w, h = image.size
        data = np.empty(w * h * 4, np.float32)
        image.pixels.foreach_get(data)
        rgb = aces(data.reshape(h, w, 4)[..., :3].astype(float))
        done = bpy.data.images.new(name, w, h)
        done.colorspace_settings.name = "Non-Color"
        done.pixels.foreach_set(np.concatenate([rgb, np.ones((h, w, 1))], -1).reshape(-1).astype(np.float32))
        done.filepath_raw, done.file_format = str(path) + ".png", "PNG"
        done.save()
        Path(str(path) + ".exr").unlink()
        print("drew", path, flush=True)


if __name__ == "__main__":
    q = argparse.ArgumentParser(description=__doc__)
    q.add_argument("out", type=Path)
    q.add_argument("png", type=Path)
    q.add_argument("names", nargs="*")
    q.add_argument("--night", action="store_true")
    q.add_argument("--samples", type=int, default=24)
    q.add_argument("--scale", type=float, default=1.0)
    main(q.parse_args(sys.argv[sys.argv.index("--") + 1:]))
