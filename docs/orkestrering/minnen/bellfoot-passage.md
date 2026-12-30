---
name: bellfoot-passage
description: Bellfoot Passage rebuilt as a covered way beneath the Bellstand tower stair; and the collider→nav rebake workflow
metadata: 
  node_type: memory
  type: project
  originSessionId: 0bd26cb7-49f4-4b22-84d2-5aceb1e9700d
  modified: 2026-07-19T14:51:09.032Z
---

Bellfoot Passage (place 49, sim area `bellfoot_passage` = box x[49,61] z[-254,-242], anchor (55,-248) at the Bellstand tower's NW stair foot) was rebuilt 2026-07-19. The old `build_bellstand_stair` was a handful of floating diagonal limestone slabs starting 3 m off the ground — the user flagged it didn't match `lore/inspiration_images/places/bellfoot_passage/`.

Replaced by `build_bellfoot_passage` in `src/city/mod.rs` (called from `build_city` alongside the other `&mut Assets<Mesh>` stages, not from `build_named_details`). It builds a stone porch projecting north from the tower's north face (z=-257.5) into the square: solid west wall + low east spandrel, boarded dark_wood soffit on joists + heavy oak tie-beams, a monumental raking limestone external stair (~43 treads, from ground foot at (59.7,-238.5) up to an upper watch door landing ~y8.6, with soffit/stringers/handrail/balusters), timber mouth posts+lintel+knee-braces, a wall papered with proud cloth_ochre notice boards, two always-lit hanging lanterns + a bracket lantern, market clutter, and a tower-base plinth. Axis-aligned; local `ab()` helper appends AABB boxes; raked pieces use `Quat::from_rotation_arc(Vec3::NEG_Z, dir)`.

**Gotcha — adding ground-level colliders requires a nav re-bake.** New solids overlapping the walk band [0.01,1.81] make `city::tests::no_walkable_cell_is_solid` fail, because the committed nav artifact (`assets/world/navigation.{json,bin}`) is baked offline and didn't know about them. Fix (documented at mod.rs ~7369):
1. `cargo test --bin cathedralbevy export_collision_footprints -- --ignored --nocapture` → rewrites `assets/world/collision_footprints.json`.
2. `uv run scripts/bake_navigation.py` → re-bakes navigation.{json,bin} (deterministic; sha stable).
The `bake_is_reproducible` ignored test does `git diff --quiet` vs HEAD, so it only passes once the regenerated assets are committed — a working-tree failure there is expected, not a real drift. Put stair/landing colliders that float above the band only (like `add_yard_stair`) if you want to keep nav honest without a rebake. See [[graphics-overhaul-status]].

The stair was rebuilt once more 2026-07-19 after the user saw it in daylight: v1 was thin tread-caps floating 0.34 m over a smooth dark_wood soffit slab (a hollow **wooden-ramp** look). v2 is a **solid stone flight** — filled step blocks (each from tread_y-0.66 up to tread_y; 0.66 > rise 0.205 so adjacent blocks overlap in Y = provably solid, no gap), flanked by rotated-box stone stringer parapets, with a broad bottom step; all limestone, no wood. Porch floor darkened to [0.58,0.56,0.53] so it stops reading as a fresh slab. NOT yet visually confirmed in daylight (see below).

Verifying in-game is flaky here and got worse: Bevy 0.19 `bevy_pbr::atmosphere::environment.rs:116` panics on `unwrap()` at startup intermittently (hits the untouched binary too — not our bug). Worse, after ~15 launch/kill cycles in one turn the game stopped launching at all (empty logs, no session dir) — GPU/X resources exhausted; needs a long idle to recover. Practical tips: the direct binary `./target/debug/cathedralbevy` launches more reliably but defaults its asset root to `target/debug/assets` — set `BEVY_ASSET_ROOT=<project root>` (NOT a symlink into it — the symlink correlated with launch failures) so city textures load. Don't loop more than ~3 times; hand back to the user, whose machine renders fine.
