---
name: performance-overhaul-2026-07
description: "Overnight perf overhaul 2026-07-23 — tour p99 35→18ms, 39%→2% frames over budget; tooling (CATHEDRAL_PERF, perf_suite.sh); what remains for 1500 NPCs"
metadata: 
  node_type: memory
  type: project
  originSessionId: 10b780de-94cb-4ff3-adf8-d61ef3f8314d
  modified: 2026-07-22T23:38:46.410Z
---

The 2026-07-23 overnight performance session (findings + numbers in
`features/performance_improvements/findings.md`): steady-state tour went from
p50 13.5 / p95 28.7 / 39% frames over 16.7 ms to p50 ~7 / p95 ~14.7 / ~2% at
1080p. The four load-bearing fixes: the inverted `update_wet_materials`
throttle (10 Hz whole-city material invalidation — the main stutter), city
mega-batches split into 128 m tiles in `spawn_batch` (culling finally works;
entity-count test raised to <4,000), interior cathedral shadow lights gated
by player distance (`InteriorShadowLight` — they cost 20 aux render views
≈5 ms render-thread CPU citywide), and whole-cast change-detection gating
(reconcile/hands/gesture on `mirror.is_changed()`, compare-before-assign
everywhere — beware Bevy's `Mut` auto-deref-flagging trap when passing
`&mut Mut<T>` as `&mut T`).

**Why:** the frame was CPU-shaped, not GPU-shaped (RTX 4070 has huge headroom
at 1080p); invalidation churn, not draw cost, caused the stutter.

**How to apply:** measure with `CATHEDRAL_PERF=1` (+`scripts/perf_suite.sh`,
`scripts/perf_report.py`; `[engine pump]`/`[bridge drain]`/`[body pose]`
rolling lines in logs.jsonl). Env levers: `CATHEDRAL_FAKE_BACKEND`,
`CATHEDRAL_NO_ACTORS`, `CATHEDRAL_NO_WEATHER`, `CATHEDRAL_DRIVE_RES`, drive
`hold KeyW 20`. Direct-binary runs need `BEVY_ASSET_ROOT=$PWD` and the
screen must not blank (`xset s off -dpms`) or frames pin at exactly 1000 ms.
Remaining for 1500 NPCs (in order): sim-side spatial grid for the O(N)
scans in `Engine::poll` (still spikes 5–6 ms on turn processing), flatten
the 18–19-entity puppet, pool the 2-per-NPC UI label nodes. Related:
[[movement-feature-status]], [[graphics-overhaul-status]].
