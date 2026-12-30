---
name: npc-bodies-status
description: NPC bodies feature (puppet + pose pipeline + gesture verb + statuses + M6 remodel) — fully implemented and reviewed
metadata: 
  node_type: memory
  type: project
  originSessionId: 3d24f9ec-ab99-48a0-b76a-be055e451ae5
  modified: 2026-07-27T08:45:11.692Z
---

`features/implemented/npc_bodies.md` — all milestones M0–M5 implemented and adversarially
reviewed 2026-07-19 (built with multi-agent workflows; each milestone verified, whole-feature
review found only 1 low cosmetic bug, fixed). The lilac capsule NPCs are gone. Bodies are
**textured** (generated `assets/textures/npc/` outfit cloths + 24 gpt-image-2 faces).

What shipped, and the seams later work builds on:

- **M0 puppet**: articulated ~11-part body (`src/smart_actors/body.rs`), `BodyRig` on the root,
  bounded shared handles (11 meshes + 59 materials for all 514 actors — batching holds).
  Sim seam `AppearanceSnapshot { build, outfit, headgear, palette_seed, bespoke }`
  (`crates/cathedral-sim/src/appearance.rs`), composed deterministically (FNV-1a per-id) from
  occupation/rank/circumstances. Faction never influences dress (would leak the secret societies).
  The named majors carry `bespoke_appearance` in their lore JSON (was `appearance_key`, now gone).
- **M1 gait**: L0 walk + L1 idle + turn lean + LOD tiers (A<40m all layers / B 40–120 / C >120).
  This finished movement M7's gait — see [[movement-feature-status]]. Retuned sim `GAIT_CADENCE`
  1.4→0.67. Pose cost ~56µs/frame vs 500µs budget.
- **M2 hands** (`src/smart_actors/hands.rs`): items in hands, offer/accept/decline choreography;
  the above-head offer fan is DELETED (don't resurrect OfferAnchor). New presentation-only
  `stall_sale` sim event (emits no percepts, no handoff — proven by test).
- **M3 reflex**: host-only gaze/head-tracking + talk gesticulation (L4), zero sim state/percepts.
- **M4 gesture verb**: `gesture {"kind","to"}` with 8 kinds, `crates/cathedral-sim/src/gesture.rs`
  catalog, percepts w/ unknown-people naming, `EngineMessage::Gesture`, `ActorSnapshot.active_gesture`.
  Goldens re-blessed ONCE (the one gesture line in `turn.j2`). Host reuses
  `BodyPoseState::start_gesture` (from M2's nod/shake).
- **M5 carriage**: `StatusKind {Drunkenness, Weariness}` on `CharacterState.statuses`, crosses on
  `ActorSnapshot.statuses`. Drunk/weary reshape the walk WITHOUT moving the path. Debug hooks:
  headless `--status Name=kind:value` and drive action `status <name> <kind> <value>`.
  The ale/tavern path that would SET drunkenness is deferred to food_and_items M5 —
  see [[food-and-items-design]] — when it lands it writes one float and the body already knows what to do.

- **M6 remodel** (branch `better-3d-models`, merged into develop 2026-07-27 as 244792a): new
  proportional skeleton laid out from human anthropometry for 1.71 m (ovoid skull half-axes replace
  HEAD_RADIUS/HEAD_SCALE/HEAD_LIFT; longer limbs; joint Ys derived from segment lengths), surface
  normal maps (`scripts/generate_npc_surface_maps.py` → `assets/textures/npc/*_normal.png`), drive
  `frame <actor>` photo action, and `CATHEDRAL_BODY_LINEUP=1` (14-puppet rank at (0,100), view
  `tp 0 1.35 96.6 180`). Merge conflict vs the jails commit resolved by exporting root-local
  `body::SHOULDER_ROOT_Y = TORSO_JOINT_Y + SHOULDER_Y` for hands.rs's custody grip (the new
  SHOULDER_Y is torso-local; the grip test needs the expected point composed exactly as
  `upper_arm_of` does or it fails by one float ulp).

Known v1 limits (in the spec's risk section): uncovered heads read bald from behind (face is a
front-hemisphere decal); low-poly skinned glTF is the documented upgrade path (pose math is
representation-independent); drunk LANE_JITTER path-weave left unimplemented (would change witnessable
positions). M4+M5 were uncommitted in the working tree at hand-off (M0–M3 committed at 7d31c6c).
