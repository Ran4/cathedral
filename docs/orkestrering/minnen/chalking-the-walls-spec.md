---
name: chalking-the-walls-spec
description: "chalking_the_walls M0–M4 shipped 2026-08-01/02, plus M3b (the player's own hand) 2026-08-02 — and the two durable findings: no in-code credit path outside round::try_purchase, and PublicSnapshot's 160 KiB bound has little headroom"
metadata: 
  node_type: memory
  type: project
  originSessionId: ba7c602f-c4e1-4016-894e-44a539ced4a9
  modified: 2026-08-02T14:30:49.620Z
---

Chalk marks as authoritative sim state that cheap rules write and read. Specced 2026-08-01 (slunga
design session), M0–M4 shipped 2026-08-01/02, now `features/implemented/chalking_the_walls.md`.

**M3 shipped only half its own last bullet.** The spec said "player draw *and* scrub as
press-and-hold"; only scrub was built — no draw variant on `ChalkIntent`, no draw command on the
bridge, so the pen the player is seeded with (`seed.json`, `chalk1`) had no verb attached and the
only things you could do with it were the `extra_pockets` slot verbs. Closed 2026-08-02 as **M3b**:
hold `C` to draw, `G` to step to the next legal sign, `EngineCommand::PlayerDrawMark` through the
real `draw_mark` verb. Worth remembering when auditing any other "as built" section in that file —
check the bullets against the code, not against the prose.

**The seam runs both ways.** The sim cannot publish a mark's *orientation* (a `PlaceEntry` is a
walkable point; the host owns geometry) — and the host cannot work out *which door is within arm's
reach*, because no place entry ever crosses the seam. Hence `EngineMessage::ChalkStanding`, a second
change-gated hot channel modelled exactly on `LawStanding`, including carrying prose (the anchor
label applies the unknown-people rule sim-side, as `PlayerCustody::officer_name` does).

Two findings from the design session that outlive the feature:

- **There is no non-LLM credit/unpaid-sale path in `actions.rs`.** Character-to-character selling is
  entirely LLM-mediated (`you_sell` price list on the sheet + `offer_item`/`accept_offered_item`).
  The *only* code-driven, zero-token purchase is `round::try_purchase` (round.rs ~6398), the bread
  round's NPC stall sale, whose caller already has a graceful `None` arm. Any future feature that
  wants to gate commerce in code must go there — and must add an anti-re-queue stamp, because the
  refused buyer's default behaviour is to re-evaluate and queue straight back up.
- **`PublicSnapshot` has ~little headroom.** The 160 KiB assertion in
  `cathedral-backends/src/world_data.rs` (test `full_roster_prompts_and_public_snapshot_remain_bounded`)
  was already raised from 128 KiB, and it only prints the size on *failure*. Any feature adding
  `World` state must measure before choosing a cap. It fails late and in the backend crate, not in
  cathedral-sim.

Also confirmed useful as templates: `dogs.rs` (sim-owned non-cognitive layer + conditional prompt
section) and `weather.rs`'s `ShelterMap::is_sheltered` (`shelters.json` loads in **both** hosts, so
shelter-aware logic is headless-provable).

Related: [[lore-items-wave]], [[rats-feature-status]], [[slunga-project]],
[[worktree-builds-fill-the-disk]].
