"""Draw hands, skirts, or figures that the game has posed, without a graphics card.

    blender --background --python scripts/figures/look.py -- hands OUT.png [--src DIR] [--only rest,gripping]
    blender --background --python scripts/figures/look.py -- dresses OUT.png laborer f [--turns 20,160]
    blender --background --python scripts/figures/look.py -- scene OUT.png FILE --cam X,Y,Z --at X,Y,Z [--mm 50]

`hands` models every hand anew with the hand.py of DIR, so that two versions can be laid side by side.
`dresses` sets the six cuts of a class beside each other, as clothes.py makes them.
`scene` draws what the game itself has made of somebody, as the tests write it down
(`src/smart_actors/body/figures/sketch.rs`). One of each craft, three seconds into the work, seen from
where they stand and looking to -z, with the hips at the origin:

    FIGURES_OUT=/tmp/w cargo test --workspace --bin cathedralbevy -- --ignored pictures_of_the_work

Only the outside of a triangle is drawn, as in the game: Blender would show both.
"""

import argparse
import json
import subprocess
import sys
from pathlib import Path
from struct import unpack_from

import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def picture(path):
    """The largest level of one of our own ktx2 files, as Blender wants it."""
    data = Path(path).read_bytes()
    wide, high = unpack_from("<2I", data, 20)
    at, long, whole = unpack_from("<3Q", data, 80)
    raw = subprocess.run(["zstd", "-d", "-q", "-c"], input=data[at : at + long], stdout=subprocess.PIPE, check=True).stdout
    return np.frombuffer(raw, "u1").reshape(high, wide, 4)


def image(name, pixels):
    """Rows from the top, 0..255."""
    high, wide = pixels.shape[:2]
    im = bpy.data.images.new(name, wide, high)
    full = np.ones((high, wide, 4), "f4")
    full[..., :3] = pixels[..., :3] / 255.0
    im.pixels.foreach_set(full[::-1].ravel())
    im.pack()
    return im


def material(name, im, colour=(1, 1, 1), rough=0.85):
    """The picture times the colour of the vertices times one colour, and nothing from behind."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, link = m.node_tree.nodes, m.node_tree.links
    shade, out = n["Principled BSDF"], n["Material Output"]
    shade.inputs["Roughness"].default_value = rough
    shade.inputs["Specular IOR Level"].default_value = 0.25
    tint = n.new("ShaderNodeVectorMath")
    tint.operation = "MULTIPLY"
    at = n.new("ShaderNodeAttribute")
    at.attribute_name = "c"
    tint.inputs[1].default_value = colour
    link.new(at.outputs["Color"], tint.inputs[0])
    last = tint
    if im is not None:
        tex = n.new("ShaderNodeTexImage")
        tex.image = im
        both = n.new("ShaderNodeVectorMath")
        both.operation = "MULTIPLY"
        link.new(tex.outputs["Color"], both.inputs[0])
        link.new(tint.outputs[0], both.inputs[1])
        last = both
    link.new(last.outputs[0], shade.inputs["Base Color"])
    clear, mix, geo = n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader"), n.new("ShaderNodeNewGeometry")
    link.new(geo.outputs["Backfacing"], mix.inputs[0])
    link.new(shade.outputs[0], mix.inputs[1])
    link.new(clear.outputs[0], mix.inputs[2])
    link.new(mix.outputs[0], out.inputs["Surface"])
    return m


def put(name, P, T, N, uv, c, mat, move=None):
    """A mesh in the game's axes, in metres. Blender has z up."""
    me = bpy.data.meshes.new(name)
    P, N = np.asarray(P, float), np.asarray(N, float)
    P, N = P[:, [0, 2, 1]] * [1, -1, 1], N[:, [0, 2, 1]] * [1, -1, 1]
    me.from_pydata(P.tolist(), [], np.asarray(T).tolist())
    layer = me.uv_layers.new(name="uv")
    loops = np.asarray(T).ravel()
    layer.data.foreach_set("uv", (np.asarray(uv)[loops] * [1, -1] + [0, 1]).ravel().astype("f4"))
    col = me.attributes.new("c", "FLOAT_COLOR", "POINT")
    full = np.ones((len(P), 4), "f4")
    full[:, : np.shape(c)[1]] = c
    col.data.foreach_set("color", full.ravel())
    me.polygons.foreach_set("use_smooth", np.ones(len(T), bool))
    me.normals_split_custom_set_from_vertices(N.tolist())
    ob = bpy.data.objects.new(name, me)
    me.materials.append(mat)
    if move is not None:
        ob.location = (move[0], -move[2], move[1])
    bpy.context.collection.objects.link(ob)
    return ob


def begin(size, samples, sky=0.55):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.render.resolution_x, s.render.resolution_y = size
    s.view_settings.view_transform = "Standard"
    s.world = bpy.data.worlds.new("sky")
    s.world.use_nodes = True
    s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.62, 0.70, 0.80, 1)
    s.world.node_tree.nodes["Background"].inputs[1].default_value = sky
    sun = bpy.data.lights.new("sun", "SUN")
    sun.energy, sun.angle = 3.0, 0.02
    sun.color = (1.0, 0.94, 0.84)
    ob = bpy.data.objects.new("sun", sun)
    s.collection.objects.link(ob)
    ob.rotation_euler = Vector((0.55, -0.85, 1.0)).to_track_quat("Z", "Y").to_euler()
    return s, ob


def camera(at, to, mm=None, wide=None):
    """Both in the game's axes. With `wide` it has no perspective and is so many metres across."""
    flip = lambda p: Vector((p[0], -p[2], p[1]))
    cam = bpy.data.cameras.new("eye")
    if wide:
        cam.type, cam.ortho_scale = "ORTHO", wide
    else:
        cam.lens = mm
    cam.clip_start = 0.01
    ob = bpy.data.objects.new("eye", cam)
    ob.location = flip(at)
    ob.rotation_euler = (flip(to) - flip(at)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(ob)
    bpy.context.scene.camera = ob


def draw(out):
    bpy.context.scene.render.filepath = str(Path(out).resolve())
    bpy.ops.render.render(write_still=True)
    print("drew", out)


def hands(a):
    src = Path(a.src).resolve() if a.src else HERE
    sys.path[:0] = [str(src), str(src.parent)]
    import hand
    import skin_paint

    names = a.only.split(",") if a.only else ["rest", *hand.BUSY]
    views = [float(v) for v in a.turns.split(",")]
    step = (0.15, 0.235)
    size = (int(a.scale * len(names)), int(a.scale * len(views) * step[1] / step[0]))
    _, sun = begin(size, a.samples)
    skin = image("skin", skin_paint.paint_hands())
    mat = material("skin", skin, (0.62, 0.42, 0.31) if not a.plain else (1, 1, 1), 0.6)
    if a.plain:
        mat = material("clay", None, (0.55, 0.52, 0.48), 0.8)
    for i, name in enumerate(names):
        mesh, c = hand.hand(a.detail, doing=None if name == "rest" else name)
        print(name, len(mesh.T), "triangles,", len(mesh.P), "corners")
        for j, turn in enumerate(views):
            s, k = np.sin(np.radians(turn)), np.cos(np.radians(turn))
            R = np.array([[k, 0, s], [0, 1, 0], [-s, 0, k]])
            put(f"{name} {turn}", mesh.P @ R.T / 1000, mesh.T, mesh.N @ R.T, mesh.uv, c, mat, (i * step[0], -j * step[1], 0))
    mid = ((len(names) - 1) * step[0] / 2, -(len(views) - 1) * step[1] / 2 - 0.075, 0)
    camera((mid[0], mid[1], 2.0), mid, wide=max(len(names) * step[0], len(views) * step[1]))
    draw(a.out)


def dresses(a):
    """The six cuts of a class beside each other, as they stand."""
    sys.path[:0] = [str(HERE), str(HERE.parent)]
    import clothes

    male = a.build == "m"
    views = [float(v) for v in a.turns.split(",")]
    step, high = 0.72, 1.62
    size = (int(a.scale * step * 6), int(a.scale * high * len(views)))
    begin(size, a.samples)
    mat = material("cloth", image("cloth", picture(ROOT / f"assets/textures/npc/clothes/{a.name}_{a.build}.ktx2")))
    linear = lambda v: np.where(np.array(v) / 255 <= 0.04045, np.array(v) / 255 / 12.92, ((np.array(v) / 255 + 0.055) / 1.055) ** 2.4)
    dyes = [linear(v) / linear([182] * 3) for v in ([182] * 3, [118, 92, 74], [84, 92, 104], [150, 118, 96], [158, 148, 128], [150, 118, 96])]
    body = clothes.build(a.name, male, a.detail, a.shape)
    for k in range(6):
        P, T, N, uv, w, kind = clothes.tailor(body, a.name, male, k)
        P, N, _ = clothes.pose(P, N, w, **clothes.at_ease(male))
        for j, turn in enumerate(views):
            s, c = np.sin(np.radians(turn)), np.cos(np.radians(turn))
            R = np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
            put(f"{k} {turn}", P @ R.T / 1000, T, N @ R.T, uv, np.array(dyes)[kind % 8], mat, (k * step, -j * high, 0))
    mid = (2.5 * step, -(len(views) - 1) * high / 2 - 0.15, 0)
    camera((mid[0], mid[1], 8.0), mid, wide=max(6 * step, len(views) * high))
    draw(a.out)


def scene(a):
    """Parts one after another: a line of JSON and then the numbers that it speaks of."""
    data = Path(a.file).read_bytes()
    at, parts = 0, []
    while at < len(data):
        end = data.index(b"\n", at)
        head = json.loads(data[at:end])
        at = end + 1
        part = {}
        for key, kind, per in (("P", "<f4", 3), ("N", "<f4", 3), ("uv", "<f4", 2), ("c", "<f4", 3), ("T", "<u4", 3)):
            count = head["triangles"] if key == "T" else head["points"]
            part[key] = np.frombuffer(data, kind, count * per, at).reshape(count, per)
            at += 4 * count * per
        parts.append((head, part))
    size = tuple(int(v) for v in a.size.split("x"))
    begin(size, a.samples)
    drawn, mats = {}, {}
    for head, p in parts:
        name = head["picture"]
        key = (name, head.get("rough", 0.85))
        if key not in mats:
            if name and name not in drawn:
                drawn[name] = image(name, picture(ROOT / "assets" / name))
            mats[key] = material(name or "plain", drawn.get(name), rough=key[1])
        put(head["name"], p["P"], p["T"], p["N"], p["uv"], p["c"], mats[key])
    if a.ground is not None:
        g = a.ground
        put("ground", [[-60, g, -60], [60, g, -60], [60, g, 60], [-60, g, 60]], [[0, 3, 2], [0, 2, 1]], [[0, 1, 0]] * 4, [[0, 0]] * 4, [[0.21, 0.19, 0.17]] * 4, material("earth", None))
    three = lambda text: tuple(float(v) for v in text.split(","))
    for k, (eye, to) in enumerate(zip(a.cam, a.at)):
        camera(three(eye), three(to), a.mm, a.wide)
        out = Path(a.out)
        draw(out if len(a.cam) == 1 else out.with_stem(f"{out.stem}_{k}"))


def main(argv):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(required=True)
    q = sub.add_parser("hands")
    q.add_argument("out")
    q.add_argument("--src")
    q.add_argument("--only")
    q.add_argument("--turns", default="0,90,180,-90")
    q.add_argument("--detail", default="near")
    q.add_argument("--plain", action="store_true")
    q.add_argument("--scale", type=int, default=300)
    q.add_argument("--samples", type=int, default=24)
    q.set_defaults(run=hands)
    q = sub.add_parser("dresses")
    q.add_argument("out")
    q.add_argument("name")
    q.add_argument("build", choices="fm")
    q.add_argument("--turns", default="0")
    q.add_argument("--detail", default="near")
    q.add_argument("--shape", default="grown")
    q.add_argument("--scale", type=int, default=400)
    q.add_argument("--samples", type=int, default=12)
    q.set_defaults(run=dresses)
    q = sub.add_parser("scene")
    q.add_argument("out")
    q.add_argument("file")
    q.add_argument("--cam", action="append", required=True)
    q.add_argument("--at", action="append", required=True)
    q.add_argument("--mm", type=float, default=50)
    q.add_argument("--wide", type=float)
    q.add_argument("--ground", type=float)
    q.add_argument("--size", default="1120x630")
    q.add_argument("--samples", type=int, default=24)
    q.set_defaults(run=scene)
    a = p.parse_args(argv)
    a.run(a)


main(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
