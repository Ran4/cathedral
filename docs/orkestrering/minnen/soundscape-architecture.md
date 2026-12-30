---
name: soundscape-architecture
description: "src/soundscape.rs holds all 53 more_sounds routes; place beds bind to areas.json, bells are assembled patterns, drive has a `bell` action"
metadata: 
  node_type: memory
  type: project
  originSessionId: 555ba799-c9d0-4c0f-b952-62a2e91a8e52
  modified: 2026-07-22T21:24:38.828Z
---

`src/soundscape.rs` is the single home for every reviewed sound in
`features/more_sounds/` — 53 routes as of 2026-07-22, when the last 18 landed
(`features/implemented/named_place_soundscapes.md`). The shortlist and catalog
JSONs are asserted against the code by a unit test, so flipping
`implemented_in_game` and adding a route must happen together.

Three things a future session would otherwise re-derive:

- **Place beds bind to `assets/world/areas.json`**, embedded with `include_str!`
  and parsed by `cathedral_sim::AreaMap` at startup (`AREA_BEDS`,
  `AreaBedGeometry`). The emitter is the point of the area nearest the listener
  — a clamp, so it *is* the listener when inside — which is why one bed can be
  the kilometre-long `the_cut` and another the 12 m `gaunt_passage`. Never
  hand-copy area coordinates into this file; the drift is the bug.
- **Bells are patterns, not recordings** (`lore/second_sun/design/06` §1): one
  stroke per bell, sequences assembled with 20–40 ms of seeded jitter and never
  pitch-shifted, because the player is meant to *count* them. The Scold's
  curfew has a real clock trigger; its summons and Smallvoice's name-knell wait
  on the proclamation/burial transactions the sim does not model.
- **`CATHEDRAL_DRIVE` has `bell curfew | summons | knell <years>`**, and beds
  log `[soundscape] bed in: <area>` — that plus `key KeyT` twice (60× clock) is
  how to verify any hour-gated audio. See [[cathedral-drive-verification]].

Two bugs here were found only by driving the running game, not by reading it:
the Snuffing spans midnight so a `(day, office)` edge rings curfew twice, and
the round parks workers on a nav node ~1 m inside a place box with an 8 m
leash, so strict containment reports an empty tavern.
