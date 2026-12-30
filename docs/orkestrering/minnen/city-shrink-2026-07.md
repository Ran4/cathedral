---
name: city-shrink-2026-07
description: The city was shrunk 0.7x per axis (1200x1000 -> 840x700 m) in July 2026; how the transform works and what must stay in sync
metadata: 
  node_type: memory
  type: project
  originSessionId: 482ad943-6b2d-4d00-bce6-2f7bea4984fb
  modified: 2026-07-24T14:22:05.496Z
---

2026-07-24: Ombreval shrunk to ~840×700 m (wall x[-357,353.5], z[-472.5,339.5]).
1,108 buildings (65 named + 1,043 unnamed; was 2,566), 72 fixtures, 49 roads,
69 marks. Cross-town routes ~45-55% of old (Wickmarket→Bellstand 1140→507 m).
SAME DAY, close-tightening: the precinct is no longer the 158×225 m rect but a
6 m apron following the cathedral's cross outline (PRECINCT_APRON in
shrink_transform.py; west side held at z=104 so the Gradine still meets open
steps); statue courts r 20→14; service ring hugs the apron (east lane still
bulges to (90,-70) around the chapter house); accept_building gained fixture
clearance; infill attempts 45k. Cathedral-wall→nearest-house now mean 16 m
(was ~37) — the fabric hems the Lanthorn in.

**How:** `scripts/shrink_transform.py` + sidecar `lore/places/shrink_transform.json`
(imported by the generator). Positions ×0.7 about the origin; the sacred core
(Lanthorn, Gradine, statue courts, precinct, service-ring roads, Ford Well,
player spawn (0,0.91,95)) is IDENTITY; rigid named clusters translate by
−0.3·anchor (maren/shambles/tallage anchored ON the Cut x=−305→−213.5); the
Draper's Reach ring (cloth halls, tenterhook, masons+coswald+45 m shift,
glaziers) is hand-authored overrides. Building sizes never scale. The legacy
coordinate tables in generate_top_down_map.py are pre-shrink design coords —
the transform applies at consumption; new coordinates come from the sidecar's
`resolved` tables.

**Why:** walks took 10+ min; user wanted 0.7× axes, same house sizes, fewer
ordinary houses, smaller markets.

**How to apply:**
- Any new hard-coded world coordinate must match the sidecar class of the
  object it hugs (core=identity / cluster delta / ×0.7) — never blind-scale.
- Roads must END on shared junction vertices near the core; un-roaded gaps get
  packed with infill and sever the center crossing (crookneck→(90,−70),
  fabric_way→(78,95), fabric_south_cross ties were the fix).
- USE_WEIGHTS got +2 residential per ward and street-trade conversion 0.28
  (was 0.38) so bake_homes still finds ~420 residential doors for the cast.
- bake_homes now excludes rounds.json road_parties explicitly.
- nav node indices renumber EVERY bake: shelters.json route_node re-pick +
  round/tests.rs probe node (currently 2863) must follow.
- Majors may spawn INSIDE named buildings (anchoress, nave, chapter/Gaunt
  house) — never snap them to walkable; only non-majors carry the 1.49 m
  clearance contract (plan.rs test).
- [[performance-overhaul-2026-07]] perf baselines reset (perf_suite waypoints
  moved); features/implemented docs keep pre-shrink coords (note in
  features/AGENTS.md). road_supply_routes.png board art kept (stale but
  stylized). bake_is_reproducible passes only after the work is committed.
