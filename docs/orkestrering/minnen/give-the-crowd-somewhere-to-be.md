---
name: give-the-crowd-somewhere-to-be
description: "Crowd M1–M5 shipped 2026-08-09/10 — spread, no-trade quarter, wide leash, doors as homes, office lag; plus the two perf findings and the open ends"
metadata: 
  node_type: memory
  type: project
  originSessionId: 09fae648-2dd6-42d3-a7a0-5b8973c93c7c
  modified: 2026-08-09T23:43:24.169Z
---

`features/implemented/give_the_crowd_somewhere_to_be.md` — all five milestones shipped
2026-08-09/10 (commits `0730814` M1 … `def45cd` close-out), one subagent per milestone. It fixes
what the `extra_ambient_npcs` knob produced ([[crowd-knob]]): a traffic jam, not a population.

- **M1** `crowd.rs spread_over_walkable`: 8 polar draws inside a **12 m** disc off the anchor
  node, rejection-tested against the walkable bitset (was a 1.6 m jitter). Anchored to a node on
  purpose — `route_between` snaps endpoints to the nearest node, so a uniform bitset sample would
  seal bodies in pockets the graph never enters.
- **M2** a **quarter** of the crowd gets `occupation_id`/`title`/`rank` = null + a support
  circumstance (the `no_fixed_trade/` shape). No archetype → no legs → they loiter. Reads Poor,
  curiosity mean 0.232 vs 0.118, and `vessel_of(None)` keeps them out of the well queues.
  `lore.rs SUPPORT_CIRCUMSTANCES` is the validator's own list, extracted so the two cannot drift.
- **M3** per-person leash **15–40 m** (`crowd_leash_m`, `Round::seed` enrolment branch only).
  Census reads a generated post as `max(leash, 9 m)` — **not** the spec's `min`, which is the flat
  9 m written a longer way. `wander_target` attempts 4→8 for generated only. Added "rung 10½":
  a *legless* generated citizen past their leash walks back.
- **M4** every citizen **with a trade** takes the nearest `nav::Door` under an occupancy cap;
  point rides on new `LoreProfile.home_point_m`. The **pauper quarter gets no door** — `bake_homes.py`
  refuses a bed to anyone carrying `pauper` and every M2 support entry has it. `planning_ward` is
  the door's, not a hash. Ward map = the 413 baked homes read sideways (95.7% vs authored).
- **M5** `Townsperson.leg_lag_share` (0..25% of an office), read at rung 9 **and the census**.
  A *share of an office in game time*, not seconds — a real-seconds hold gets multiplied by the
  T-key 60× and means something different at every `seconds_per_day`. Pure function of the clock,
  so no day-boundary or crossing-event bookkeeping. Curfew deliberately not lagged.

**Two performance findings worth remembering:**
1. `Round::seed` rebuilt each person's place whitelist with two **full registry scans**
   (`coarse()`, `ward_places()`). Fine at 514×491; 20,514×15,078 twice once the crowd filed homes.
   Hoisted out of the loop — startup at 20,000 went 7.12 s → 5.53 s, a game day 1020 s → 583 s.
   `PlaceRegistry::owner_of_home` was also an O(entries) scan; now a reverse map.
2. **`settle_households` is superlinear and nobody has looked at it**: 2.6 ms at 500 residents,
   27 ms at 2,000, **2.97 s at 20,000**. Not M4's doing (the crowd was always `Resident`). Its
   `world.clone()` is only 36 ms of that — the cost is the per-resident wallet reads. Look at this
   before trying to make 20,000 playable.

**Still open** (in the spec's "What this does not fix"): 23 workplaces is still 23 workplaces
(wants `rounds.json` authoring); the well queues are still unbounded (M2 only took the pauper
quarter out of them); frame cost unchanged.

**Method note:** every milestone's own section in the spec carries an "Implemented" record with
the real measurements and every deviation. Read those before touching this code — several spec
claims did not survive contact (curiosity ≈0.30 is the *top* of the band not the middle;
`at_post` at High Wick *falls* after M4 and that is correct).
