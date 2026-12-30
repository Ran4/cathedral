---
name: street-dogs
description: "Street dogs shipped 2026-07-31 — sim-owned non-cognitive wanderers on their own hot channel, dogs_nearby prompt section, lofted quadruped puppets"
metadata: 
  node_type: memory
  type: project
  originSessionId: 31c475bf-5db4-41fd-a661-adaccfa4510d
  modified: 2026-07-31T18:53:25.057Z
---

Street dogs (features/implemented/dogs.md) shipped 2026-07-31 on branch slunga/add_dogs.
Ten hand-authored dogs (crates/cathedral-sim/src/dogs.rs PACK) wander hashed-deterministic
leashes around the market-bark anchors; NPC sheets list them unconditionally as
`**dogs_nearby**` (under you_see, 20 m, description prose only — no id, no name, no knows
gating), with a `{% if has_dogs %}` explainer in turn.j2.

**Why this shape:** the ask was "NPCs must always see them", so unlike [[rats]] (render-only
by design) dogs live in the sim — but as the RoadCart/Lamp seam, NOT characters: no roster,
no scheduler, not in characters_within or context_hash, so zero tokens; poses on their own
20 Hz `EngineMessage::Dogs` (whole-pack republish), never the cold snapshot, never a
world_revision bump.

**How to apply:** any future non-person world entity (cats, livestock) should copy this seam.
Gotchas: adding a Sheet field needs the two inline PromptStrings fixtures in prompt/mod.rs
updated; turn.j2 inserts must keep `{% endif %}` flush against the next paragraph or every
golden fixture bleeds; body.rs loft/Ring/Caps/merge_meshes are pub(super) now; the dog rig
hangs from a frame child at −0.91 (WALK_Y) with build scale on the frame. Levers:
none — `dogs_enabled`/`CATHEDRAL_NO_DOGS` were removed 2026-08-15 (branch slunga/ta_bort_dogs_enabled_från_config,, "The dogs are not a setting"); the pack is always on wherever there is a nav graph. Tests: tests/dogs_tests.rs.
