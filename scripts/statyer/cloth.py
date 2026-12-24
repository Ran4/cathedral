"""Cloth laid over the bodies by Blender's own simulation, in metres of a person's size.

A garment is a sheet of rows and columns that begins in pleats, held along its seams. What it
falls into are true folds: they hang from where they are held, lie on what they meet and break
on the ground.
"""

import time

import bpy
import numpy as np


def to_blender(P):
    return np.column_stack([P[:, 0], -P[:, 2], P[:, 1]]) / 1000


def from_blender(P):
    return np.column_stack([P[:, 0], P[:, 2], -P[:, 1]]) * 1000


def sheet(rows, cols, closed):
    i = np.arange(rows * cols).reshape(rows, cols)
    j = np.roll(i, -1, 1) if closed else i[:, 1:]
    i = i if closed else i[:, :-1]
    return np.stack([i[:-1], i[1:], j[1:], j[:-1]], -1).reshape(-1, 4)


def solid(name, V, T, friction=12.0, outer=0.004):
    m = bpy.data.meshes.new(name)
    m.from_pydata(to_blender(np.asarray(V)).tolist(), [], np.asarray(T).tolist())
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    o.modifiers.new("collision", "COLLISION")
    o.collision.thickness_outer, o.collision.thickness_inner = outer, 0.02
    o.collision.cloth_friction = friction
    return o


def wind(way, strength, noise, seed=1):
    from mathutils import Vector

    w = bpy.data.objects.new("wind", None)
    bpy.context.collection.objects.link(w)
    bpy.context.view_layer.objects.active = w
    bpy.ops.object.forcefield_toggle()
    w.field.type, w.field.strength, w.field.noise, w.field.seed = "WIND", strength, noise, seed
    to = to_blender(np.array([way], float))[0]
    w.rotation_mode = "QUATERNION"
    w.rotation_quaternion = Vector(to).to_track_quat("Z", "Y")
    return w


def drape(name, V, Q, held, frames, mass=0.25, bend=0.4, tension=20.0, quality=8, apart=0.004, air=1.5, moving=None, longer=0.0):
    """Lets the sheet fall for so many frames. `held` is 1 where it is pinned."""
    m = bpy.data.meshes.new(name)
    m.from_pydata(to_blender(V).tolist(), [], np.asarray(Q).tolist())
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    g = o.vertex_groups.new(name="held")
    for w in np.unique(np.round(held, 2)):
        if w > 0:
            g.add(np.flatnonzero(np.round(held, 2) == w).tolist(), float(w), "REPLACE")
    if moving is not None:  # pins that travel to their place in the first half
        o.shape_key_add(name="Basis")
        k = o.shape_key_add(name="there")
        k.data.foreach_set("co", to_blender(moving).ravel().astype(np.float32))
        k.value = 0.0
        k.keyframe_insert("value", frame=1)
        k.value = 1.0
        k.keyframe_insert("value", frame=max(2, frames // 2))
    c = o.modifiers.new("cloth", "CLOTH")
    s, k = c.settings, c.collision_settings
    s.quality, s.mass, s.air_damping = quality, mass, air
    s.tension_stiffness = s.compression_stiffness = tension
    s.shear_stiffness, s.bending_stiffness = tension * 0.4, bend
    s.tension_damping = s.compression_damping = s.shear_damping = 8.0
    s.vertex_group_mass, s.pin_stiffness = "held", 1.0
    s.shrink_min = -longer  # the cloth gives by so much
    k.distance_min, k.collision_quality = apart, 3
    k.use_self_collision, k.self_distance_min = True, apart
    c.point_cache.frame_start, c.point_cache.frame_end = 1, frames
    scene, t = bpy.context.scene, time.time()
    scene.frame_start, scene.frame_end = 1, frames
    for f in range(1, frames + 1):
        scene.frame_set(f)
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    out = np.empty(len(V) * 3, np.float32)
    e.data.vertices.foreach_get("co", out)
    print(name, len(V), "points,", frames, "frames,", round(time.time() - t, 1), "s", flush=True)
    bpy.data.objects.remove(o)
    out = from_blender(out.reshape(-1, 3).astype(float))
    if np.abs(out - V).max() > 900:
        raise SystemExit(f"{name} flew apart: it began inside something it lies on")
    return out


def pleats(count, seed, uneven=0.45):
    """Turns 0..1 round a garment into a wave from -1 to 1, each pleat of a width of its own."""
    r = np.random.default_rng(seed)
    w = 1 + uneven * r.uniform(-1, 1, count)
    at = np.concatenate([[0], np.cumsum(w)]) / w.sum()
    tall = 1 + 0.35 * r.uniform(-1, 1, count)

    def wave(u):
        k = np.clip(np.searchsorted(at, u % 1.0, side="right") - 1, 0, count - 1)
        t = (u % 1.0 - at[k]) / (at[k + 1] - at[k])
        return (1 - 2 * np.abs(2 * t - 1) ** 1.3) * tall[k]

    return wave


def smoothed(V, Q, times, amount=0.5, keep=None):
    """Evens out the last wrinkles of the simulation, along the edges of the sheet."""
    E = np.concatenate([Q[:, [0, 1]], Q[:, [1, 2]], Q[:, [2, 3]], Q[:, [3, 0]]])
    E = np.unique(np.sort(E, 1), axis=0)
    n = np.bincount(E.ravel(), minlength=len(V))[:, None]
    for k in range(times):
        s = np.zeros_like(V)
        np.add.at(s, E[:, 0], V[E[:, 1]])
        np.add.at(s, E[:, 1], V[E[:, 0]])
        way = amount if k % 2 == 0 else -amount * 1.04  # in and out again, so that nothing shrinks
        move = way * (s / np.maximum(n, 1) - V)
        V = V + (move if keep is None else move * (1 - keep)[:, None])
    return V
