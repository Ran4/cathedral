---
name: rats-feature-status
description: rats M0+M2 shipped 2026-08-01 (colonies + nightly boil + rat_swarm percept); M1 audio still ungated; night ground renders black — the M3 blocker
metadata: 
  node_type: memory
  type: project
  originSessionId: b1e35bcb-b6c7-4894-bfed-d44a93b8ee54
  modified: 2026-08-01T07:47:20.564Z
---

features/rats.md M0+M2 shipped 2026-08-01 on branch slunga/rats (4 commits, 94c3dd8..f89848f), built ESPFEIT-style with one subagent per milestone plus a mutation-testing adversarial review.

- `src/city/vermin.rs` on the [[soundscape-architecture]]-adjacent smoke/mesh_batch seam: 50 rats + 100 baked boil rats, one entity, one batched mesh; waypoints/darts validated nav ∧ ¬collision (never a collider). `EngineCommand::WorldSound` now exists beside `DebugSound` — the proper non-debug unattributed world-sound path.
- The Old Sluice anchor is as-built (−213.5, −400): the doc's (−213, −427) sat inside the sluice's solid shell (areas.json block z −448..−406).
- Swarm percept re-arms every **30 game-minutes**, not "a few": at 5 min one bystander NPC ate 24/28 prompts of a 60× run (2.5× the Night Office's daily budget). The arithmetic lives on `SWARM_PERCEPT_INTERVAL_MINUTES`.
- **Open**: `assets/sounds/rat_swarm.mp3` not generated (M1 wholly unstarted — `scripts/generate_sounds.py` will produce it from the catalog row's sfx_prompt, missing asset degrades to one ERROR line); M3 cats parked.
- **Night ground renders black** in this build — a boiling colony is invisible at midnight (proven by a same-vantage Shambles day/dusk control). First thing to fix if M3 or any night-visible feature lands.
- Drive-script gotcha that cost a whole verification run: §3 vantages stand at larger z than their anchors, so `tp ... 180` faces AWAY from every colony — yaw 0. And 60× needs ~35 s wall to reach the Snuffing from the Dayspring start, not 8.

2026-08-01 (branch slunga/make_the_rat_models_a_lot): the three-quad tent became a real model — ~95-vertex lofted hull (8 stations × 6 sectors) + ears/eyes/legs/full-length tail, all still written per frame into the one batch by `push_rat`; gait = stretch/squat/bob + diagonal-pair leg scurry + tail whip, paused rats get a gated sniff nose-lift. `RAT_VERTICES` is the counting tests' multiplier (debug-asserted in push_rat). Coat had to be DARK (≈0.05 linear): mid vertex colours read as bone-white in full sun. Winding invariant kept as face-normal-vs-stored-normal agreement over every triangle.

**Why:** the seam, the budget number and the two verification traps are exactly what a future animals/vermin session re-derives expensively.
**How to apply:** copy the vermin.rs pattern for any drawn-never-simulated creature layer; route new world-caused percepts through `WorldSound`, never `DebugSound`; check quad winding with a normals test up front (the bb616d1 class — masked by double_sided).
