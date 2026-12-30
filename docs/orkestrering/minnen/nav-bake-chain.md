---
name: nav-bake-chain
description: "The nav bake is a 4-step chain, not one script — places/homes/shelters pin node indices that silently rot"
metadata: 
  node_type: memory
  type: project
  originSessionId: 4f96c17c-c338-4e3e-b4fc-b2a05a959daf
  modified: 2026-07-28T22:43:19.347Z
---

Changing any collider means re-running the WHOLE chain, in order:

```sh
cargo test -p cathedralbevy export_collision_footprints -- --ignored --nocapture
uv run scripts/bake_navigation.py
uv run scripts/bake_places.py
uv run scripts/bake_homes.py
# then hand-edit assets/world/shelters.json — it has NO script
```

**Why:** `bake_navigation.py` renumbers the street graph (e.g. 472 -> 457 nodes),
and `places.json` (`node`), `homes.json` (`door_node`) and `shelters.json`
(`route_node`) all pin bare `usize` indices. After a renumber those indices stay
*valid* and merely mean somewhere else — up to 921 m away. Stopping at step 2
(2026-07-28) surfaced only as four oblique failures: "lanthorn_nave has no
walkable spread point", a shelter picking the wrong hearth, an inmate standing
on the street graph.

That is now guarded by
`round::tests::every_baked_nav_pin_still_resolves_to_the_point_it_was_baked_against`,
whose messages name the asset and the command — so trust the test, not this note.

Verify a bake is healthy by re-running it on the OLD footprints first: it should
reproduce the committed assets exactly.

Two long-standing drifts fixed while here: the Wickmarket bread awning (133 m)
and Maren's Green south awning (260 m) were both past `SHELTER_SEEK_RADIUS_M`,
i.e. unreachable as weather shelters, since an earlier un-followed bake.

Related: [[city-shrink-2026-07]] (re-pick nav node pins after every bake),
[[bellfoot-passage]] (the collider -> export -> bake workflow).
