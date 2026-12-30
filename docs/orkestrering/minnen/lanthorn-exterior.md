---
name: lanthorn-exterior
description: "The Lanthorn outside and inside (src/city/cathedral, branch vertical/t8-katedral, from 2026-12-23): the user's decisions, why indoor stone turned blue, and how to preview the Rust geometry in Blender without a build"
metadata:
  node_type: memory
  type: project
  originSessionId: c84311f5-1a18-4b24-b0e1-ab8f3484e513
  modified: 2026-12-26T04:50:49.788Z
---

The user said on 2026-12-23 that the cathedral looked awful and gave it a session of its own (role "katedral"). Decisions of theirs that override the lore: the Great Rose shows its full colours from outside by day (the old rose_window.png), no small round rings in its tracery, and the other windows share its blue. The impossible light still shows only from within.

**Why:** the lore says dark glass from outside; the user's words go first.

**How to apply:** keep the outside rose the same picture as inside. Under 2.5 m nothing solid may pass z 81.42, or the walking net has to be rebaked and saves break.

Previewing without cargo: `~/tmp/cathedralbevy/underlag/evidence/katedral/rust-modell` runs the module's Rust source as JavaScript (`node exportera.js`, `node prov.js` for triangle counts, walkers' limit, nav cells, view of the rose), then `till_npz.py` and `rita.py` draw it in Blender. It knows only a subset of Rust: no struct update syntax, no `..=` slices. Use two threads under nice -n 19 and never while a build compiles. Blender draws the stone much darker than the game. See [[staden-ska-klattra]].

Outside and inside are in develop since 2026-12-24 (717bb64). Indoor surfaces turn blue because Bevy's environment map and ambient light know of no roof: the materials need an occlusion texture, reflectance 0 and `fog_enabled: false`. The camera's exposure is fixed for the street (ev100 12.8), so indoor lights take tens of millions of lumens. The game's sun stands before the west front at noon, not in the evening, so the Great Rose colours the floor only around 12. `rita_inne.py` draws the room with the game's lamps. The lore's second sun, seen only through the rose from within, is not in the game yet.

Learned on 2026-12-24:
- Sun shadows end 320 m from the eye. Beyond that the sun shines through every roof, so a room seen through a door from afar has a white floor. `scene/veil.rs` closes the west door before that.
- `fog_enabled: false` indoors makes the open door hang in the fog as a box when seen from the street. Same file.
- `VisibilityRange` counts from the entity's origin, which for the church is its middle, not the door. `scene/glimpse.rs` hides the room by what shows through the door.
- Ambient light by night is 5000 cd/m2 (bild's choice). Indoor stone lets in a thirty-fourth, `indoors_shade.png`.
- The nave floor within x ±11.5, z 35–71 stays empty: the Bellday congregation is to stand there (446).
- The translator does not find type errors. A reader acting as compiler found two E0689 (a method called on a bare float literal), so have one read before each delivery. It does not see an integer where a float belongs either (`lerp(b, 1)`). It divides integers as floats: `(i / 83)` in `scatter` of `maren/yard.rs` put the small gravestones in the wrong places until the source was patched on its way in (2026-12-26, copy in `underlag/evidence/maren/grav`).
- K1–K4 are done. The last round (`9799af2`, delivery 512) waits for build 37, and then the orchestrator moves `features/katedralen.md` to `features/implemented/`. The spec lists what is left out on purpose. The room has room for only some 2,000 more triangles, floor and lamps counted.
