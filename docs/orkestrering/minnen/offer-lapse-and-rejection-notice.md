---
name: offer-lapse-and-rejection-notice
description: Targeted offers now lapse past 20 m and rejections get their own HUD notice with a reason (2026-07-25)
metadata: 
  node_type: memory
  type: project
  originSessionId: 8922ccaa-80d6-4554-92d3-c5b5d3a98012
  modified: 2026-07-25T17:34:47.011Z
---

Built 2026-07-25, spec written up as `features/implemented/offer_lapse.md`
(which also amends `giving_things.md` Decision 2, "offers persist, no
auto-expiry" — no longer true for targeted offers).

- **Sim:** `OFFER_LAPSE_RADIUS_M = 20 m` and `actions::lapse_distant_offers`,
  swept once per `Engine::poll` right after the command loop. Targeted offers
  only (broadcasts name nobody to drift from), both parties present, strictly
  greater than 20 m. Emits a new `lapse_offer` world event to both parties and
  nobody else. **Not a verb** and **no priority nudge** — a lapse fires exactly
  when the stage gate is right to leave the giver unprompted.
- **Host:** `SmartActorHudState.offer_outcome`, its own 8 s slot rendered by
  `OfferOutcomeText` at 65 % height in OFFLINE red, two lines (headline +
  cause). `describe_offer_rejection` in `src/smart_actors/mod.rs` claims
  `decline_offer` / `lapse_offer` whenever the player is one of the two parties
  and suppresses the toast for them; a decline between two NPCs still toasts.
  `retract_offer` deliberately left on the toast.
- Why it mattered: walking away didn't resolve an offer, it made it
  *unresolvable* (accept and decline both need 4 m), and offered units stay
  committed — so a forgotten offer silently locked a stack. See
  [[extra-pockets-status]], [[npc-bodies-status]] (the held-out arm is
  snapshot-driven, so it lowers on its own when the offer leaves).

**Testing this area:** `src/smart_actors/mod.rs` tests gained
`ready_fake_plugin_app()` (the whole plugin on fake backends) plus a
`#[cfg(test)] LocalEngine::world_mut()` hook — that pair lets a test stage sim
state and then assert on real HUD strings, which is the only way to cover the
engine-message → HUD wire. Note `c0prs` renders as "spark", not "copper coin".

**Drive-mode reality check (2026-07-25):** 6 of 8 launches hit the known
`bevy_pbr atmosphere environment.rs:116` panic (reproduces at HEAD — confirmed
by stashing), one launched but spawned the player just over 20 m from Ilse so
the scripted offer failed, and one ran its whole script yet created no session
dir. Verify visually via the user's machine; see [[bellfoot-passage]] for the
same warning.
