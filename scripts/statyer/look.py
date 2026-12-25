"""Pictures while the work goes on: a mesh in clay from a few sides. Runs in Blender."""

import bpy
import numpy as np


def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def add(name, V, T, colour=(0.5, 0.5, 0.48), smooth=True, both=None):
    m = bpy.data.meshes.new(name)
    m.from_pydata(np.asarray(V).tolist(), [], np.asarray(T).tolist())
    if smooth:
        m.polygons.foreach_set("use_smooth", [True] * len(m.polygons))
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    k = bpy.data.materials.new(name)
    k.use_nodes = True
    k.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*colour, 1)
    k.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.75
    m.materials.append(k)
    return o


def shoot(path, views, size, middle, tall, samples=16):
    """Orthographic views side by side: each is the way the camera looks, in x, y, f."""
    from mathutils import Matrix, Vector

    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples, s.cycles.use_denoising, s.cycles.max_bounces = samples, True, 3
    s.render.resolution_x, s.render.resolution_y = size
    s.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.65, 0.8, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.55
    s.world = world
    cam = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    cam.data.type, cam.data.ortho_scale, cam.data.clip_end = "ORTHO", tall * max(1, size[0] / size[1]), 1e5
    bpy.context.collection.objects.link(cam)
    s.camera = cam
    sun = bpy.data.objects.new("s", bpy.data.lights.new("s", "SUN"))
    sun.data.energy, sun.data.angle = 3.2, 0.03
    bpy.context.collection.objects.link(sun)
    out = []
    for k, way in enumerate(views):
        z = -Vector(way).normalized()
        x = Vector((0, 1, 0)).cross(z).normalized()
        y = z.cross(x)
        R = Matrix((x, y, z)).transposed()
        cam.matrix_world = Matrix.Translation(Vector(middle) + z * tall * 3) @ R.to_4x4()
        light = (z * 0.55 + x * -0.65 + y * 0.75).normalized()
        sun.matrix_world = light.to_track_quat("Z", "Y").to_matrix().to_4x4()
        s.render.filepath = f"{path}-{k}.png"
        bpy.ops.render.render(write_still=True)
        out.append(s.render.filepath)
    return out
