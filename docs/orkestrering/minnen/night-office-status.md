---
name: night-office-status
description: "Movement M6 (the Night Office) shipped 2026-07-26 — the second cognition lane, set_round, ward moods; movement is now complete and the folder moved to features/implemented/"
metadata: 
  node_type: memory
  type: project
  originSessionId: 36a33ea3-d935-422b-b531-d4b1b8f9498d
  modified: 2026-07-26T08:09:00.013Z
---

Movement **M6 — The Night Office** was implemented on 2026-07-26, which completes the movement
feature: `features/movement/` is now `features/implemented/movement/`, and every
`features/movement/...` citation in the source doc comments was rewritten to the new path.

What shipped, and the decisions worth not re-deriving:

- **`crates/cathedral-sim/src/night.rs`** is the lane. `Cognition::request_night` is a *separate
  trait method* because it had to be a separate *capacity* — `HttpCognition` holds two `AtomicBool`
  slots. The trait default **refuses**, deliberately: a backend without a second slot must never be
  handed night work through the player's one.
- **The gate** yields on four things (player owed a reply / speaking / a line presenting / anyone on
  stage). The stage scan is only computed when `NightOffice::wants_slot` says a reflection is owed.
  It is asked **only under `IdleCognitionMode::Stage`** — `All` means the host has no real player
  (the headless "player" is a fixture inside the cast and would block every night forever).
- **Bedtimes** come from `Round::bedtime` (earliest unconditional `sleep` leg), so the stagger is
  free. Ward batches ring at the Snuffing. Rule 3 is a `day` stamp: stale entries drop silently.
- **`set_round`** is an intent like `go_to` — the verb records `CharacterState::round_edit`, and
  `round::tick`'s `apply_round_edits` carries it out. It is **not** listed in `turn.j2` (night-only),
  takes `place_id` (not the spec's pre-M5 `"gaunt_passage"`), and names legs **from 1** because
  `**your_round**` now renders `- leg 2 — …`.
- **Ambients** get `Round::reroll_ambient_evenings` — zero tokens, ~15% take the evening at a tavern,
  `Townsperson::evening_seed` restores the authored evening so it is a nightly choice not a drift.
- Shipped numbers: **30 majors + 8 wards = 38 calls a game day**, not the spec's 39.

Verify with `--fake --night-office --start-office waning --seconds-per-day 300 --watch-clock 0.6`
(reports `38 reflected, 0 dropped`), and in game by flying away from the cast (night runs) versus
standing at spawn (it prints `[night] standing down (somebody is on stage with the player)`).

See [[movement-feature-status]], which this supersedes.
