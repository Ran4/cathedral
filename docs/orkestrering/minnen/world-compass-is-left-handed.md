---
name: world-compass-is-left-handed
description: "The world compass (north=+x, east=-z) is left-handed, so the city map cannot be north-up AND east-right AND unmirrored; map renders north-up with \"east\" on the LEFT"
metadata: 
  node_type: memory
  type: project
  originSessionId: b24327f2-7724-4338-be89-91ad83a34f4d
  modified: 2026-07-19T20:44:45.288Z
---

`assets/world/areas.json` declares `north:"+x", east:"-z", up:"+y"`. That frame is
**left-handed**: East × North = (0,0,-1) × (1,0,0) = **-Y (down)**, where a real
compass gives +Y. Consequence: no projection of the XZ plane can be north-up,
east-right *and* orientation-preserving at once — pick two.

Resolved 2026-07-19: keep true geometry and east-right, drop **north-up**.
`generate_top_down_map.py::screen` is `(x, z) -> (-z, x)` (Jacobian det +1).
**North points DOWN on the map.** That is intentional, not a bug.

Why that branch: the original mirrored plan was `(-z, -x)`. There are two ways
to un-mirror it — flip horizontally `(z, -x)` (keeps north-up, reverses
left/right) or flip vertically `(-z, x)` (keeps left/right, north goes down).
The horizontal flip was tried first and the user rejected it: it moved every
landmark across the plan (Wickmarket jumped from left to right, the Lanthorn's
nave opening flipped). A vertical flip preserves every left-right relationship,
so the city's familiar layout survives. **If the map orientation is ever
revisited, reach for the vertical flip — left/right layout is what the user
notices, north-up is not.**

Also note: increasing `controller.yaw` turns the player **left** (forward is
`from_rotation_y(yaw) * NEG_Z`, and the right vector is `from_rotation_y(yaw) * X`),
so `apply_mouse_look` correctly does `yaw -= delta.x`. A "Fix map" commit once
flipped this to `+=` to make the marker agree, which inverted mouse look; the
marker was then mirrored to compensate, leaving both wrong.

**Why:** the mirrored map and the inverted look each look like a one-character
sign bug, so they invite compensating fixes in the wrong file that cancel out
locally and stay broken globally.

**How to apply:** never flip a sign in `map::marker_rotation` or
`controller::apply_mouse_look` to make the minimap "look right". Derive it:
forward `(x,z) = (-sin yaw, -cos yaw)` -> screen `(-z, x) = (cos yaw, -sin yaw)`,
so `marker_rotation = 90° - yaw`. `src/map.rs` has
`projection_is_not_a_reflection` (Jacobian determinant) and
`walking_forward_moves_the_marker_the_way_it_points` guarding this. Changing the
projection means re-running `generate_top_down_map.py`, then
`render_map_texture.py`, then copying VX0/VX1/VY0/VY1 into `src/map.rs` — and
regenerating `generate_ward_map.py` plus the lore preview PNG. See
[[city-map-feature]].
