---
name: stone-house-m5
description: "law_and_order M4e + M5 (the Stone House gaol) shipped 2026-07-26 — the building, the eight inmates seeded into custody, commitment, the doors"
metadata: 
  node_type: memory
  type: project
  originSessionId: f1b50e1f-d160-478f-8081-d56b1fd634f2
  modified: 2026-07-26T21:38:28.264Z
---

`features/law_and_order.md` M4e and M5a–M5d shipped 2026-07-26, finishing the
feature except the gaol-door sound. See [[law-and-order-status]] for M0–M4d.

Load-bearing facts that are not obvious from the code:

- The Stone House is **hand-authored geometry** (`src/city/mod.rs::build_stone_house`,
  x 39–50, z −211.2…−203.2) and deliberately **not** in `ombreval_buildings.json`'s
  `buildings` array — that would render a solid parcel. Only its
  `named_place_index` anchor is authored there (#70 → `pl_kcdh`). Walls are the
  only colliders, so the nav bake leaves the interior walkable. The doorway has
  no leaf, or the room drops out of the walkable main component.
- The eight `prisoner`-circumstance characters are placed **at seed time** from
  the baked place point (`custody::seed_authored_inmates`, called last in
  `Round::seed`), not by editing their `spawn_location`. That keeps the coords
  tied to the bake and leaves `authored_spawns_cover_the_city_without_crowding`
  (max 4 NPCs per 20 m) untouched.
- `Custody::holds` is key presence, so **seeding somebody is confining them** —
  the two M4 guards (round.rs rung 0, `go_to`) needed no change.
- Three traps that bit and are now fixed, worth remembering because they will
  recur: `tick_custody`'s hold cap needs `!record.authored` or the cell empties
  every 6 minutes; `decay_needs` needs a custody exemption or the inmates starve
  (the lore's answer: Stone House rations); and **nothing else in the sim knows
  about custody** — `apply_intents`, stock plans and road parties all `set_route`
  without asking, so `follow_escorts` clears a committed body's intent and path
  every tick.
- `custody::keeps` (may I release them, 20 m earshot) is deliberately wider than
  `custody::kept_by` (am I keeping them — at the station). Earshot is not a post:
  the gaol is 19.5 m from the Bellstand tower where M2 anchored the bench.

Drive gained a `commit` action; see `.claude/rules/CATHEDRAL_DRIVE.md`. `tp`
engages flying and **flying is not custody**, so scripts must `key Quote` after
teleporting into the cell.
