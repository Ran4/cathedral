---
name: crowd-knob
description: "extra_ambient_npcs (0..=20000) added 2026-08-09 — generated ambient crowd, the measured frame cost per count, and the two caps that had to move"
metadata: 
  node_type: memory
  type: project
  originSessionId: 333a40db-c800-44a5-8729-289912c9404a
  modified: 2026-08-09T13:02:29.790Z
---

`config.ron: smart_actors.extra_ambient_npcs` (0..=20000, default 0;
`CATHEDRAL_EXTRA_NPCS=n` per run; `cathedral-headless --extra-ambient n` for the
sim alone) generates that many ambient citizens over the walkable nav graph.
Built 2026-08-09 on branch `develop`, uncommitted at the user's request.

Generator is `crates/cathedral-sim/src/crowd.rs` — pure, deterministic
(splitmix64 over the index; a plain FNV-1a was tried first and its weak low bits
gave 500 people only 171 distinct names). Ids are `x00000`… — **six** characters,
so they cannot collide with a five-character lore id. New `LoreProfile.generated`
flag marks them; it is read in exactly one place, `Round::seed`'s well-keeper
pick, which otherwise hands an authored post to whichever ambient body stands
nearest a curb.

Measured at 1280x720 on this machine (p50 frame / engine-pump share):

| extra | p50 | entities | note |
|---|---|---|---|
| 0 | 7.2 ms | 17,990 | shipped city |
| 500 | 9.4 ms | 31,154 | |
| 2000 | 16.8 ms | 70,630 | ~60 fps, still playable |
| 5000 | 36 ms | 149,554 | |
| 20000 | 204 ms | 544,208 | pump alone 179 ms; command queue overflows |

~26 ECS entities per NPC. Past ~2000 the bottleneck is the **engine pump (the
sim)**, not the puppets — body-pose LOD and the 150 m dither fade already handle
the render side.

**The gotcha worth remembering:** `src/smart_actors/model.rs` carries sanity
ceilings on the projection (`MAX_ACTORS` was 1,024, `MAX_ITEMS` 4,096). They are
not decoration — above them every snapshot is rejected with "malformed snapshot:
snapshot contains too many actors" and the city renders its buildings and *none*
of its people, with no other symptom. Both are now expressed as
`base + MAX_EXTRA_AMBIENT_NPCS` so they cannot drift.

See [[no-procedural-characters]] — the authored cast is still fixed; this knob is
explicitly a crowd experiment beside it, not a change to the cast.
Perf context: [[performance-overhaul-2026-07]]. Run it with [[headless-drive-runs]].
