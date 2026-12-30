---
name: city-map-feature
description: In-game minimap + M-toggled fullscreen city map with B-gated click-to-teleport; baked PNG + duplicated transform constants
metadata: 
  node_type: memory
  type: project
  originSessionId: a3f17ff3-efab-4513-824d-dbfc1d523056
  modified: 2026-07-19T17:53:03.715Z
---

Added 2026-07-19: an in-game city map (`src/map.rs`, `MapPlugin`).

- **Minimap** bottom-right (~1/6 vw), always on; **M** toggles a fullscreen map
  (gated off while chat/settings open; auto-closes if settings open). A red
  dot+arrow "you are here" marker tracks player pos and yaw on both.
- **Click-to-teleport** on the fullscreen map is gated on the **B area overlay**
  being on (that IS "debug mode" here — no separate flag). Target resolves:
  snap to a named place within 20 m, else the exact clicked point if
  `is_walkable`, else nearest graph node within 8 m, else ignore. Always lands on
  the baked walkable surface, so never inside a building. Reuses the
  `TeleportPlayer` message (engages flight, like the drive `tp`).
- The map is a **baked PNG** `assets/textures/city_map.png`, rendered from
  `lore/places/ombreval_top_down_map.svg` by `scripts/render_map_texture.py`
  (uv+cairosvg) — **buildings only, transparent background** ("houses floating"),
  no ground/walls/river/labels; cropped to the footprint bounding box. Re-run
  that script if the SVG or city geometry changes; it prints the VX0..VY1 crop
  constants to copy into `src/map.rs`. Minimap has a dark panel behind it;
  fullscreen floats the houses on the dimmed backdrop.
- Teleport uses `TeleportPlayer { fly }` — the map's click-to-travel sets
  `fly: false` (land walking); the drive `tp` sets `fly: true` (elevated vantage).
- **Fixed 2026-07-19 while building this:** the horizontal mouse-look was
  inverted (`controller.rs mouse_look` had `yaw -= delta.x`; now `+=`). The
  minimap arrow (verified correct against the world in all 4 directions) exposed
  it — moving the mouse right had turned the view left.
- **Gotcha:** the world↔map transform (viewBox crop `VX0..VY1` under
  `screen(x,z)=(-z,-x)`) is duplicated in the Python script AND `src/map.rs` —
  keep them identical or the marker/click math desyncs from the image. A
  `#[test]` pins the four Rust constants; another asserts every resolved teleport
  target is walkable. Exposed `AreaDebugState`/`ChatInputState` as `pub` for this.
- Bevy 0.19 quirks used: `RelativeCursorPosition.normalized` is **centred**
  (-0.5..0.5), not 0..1; `BorderRadius` is a `Node` field, not a component;
  `UiTransform`/`Val2` for the rotating marker. Related: [[graphics-overhaul-status]].
