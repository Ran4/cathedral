---
name: law-and-order-status
description: "features/law_and_order.md M0-M4d done 2026-07-26 (summons/warrant, custody+escort, NPC arrests, the grab+tether, the struggle); M4e half built, M5 Stone House not started"
metadata: 
  node_type: memory
  type: project
  originSessionId: e9f26046-8f31-4fe2-a86a-2de9d0c56caf
  modified: 2026-07-26T18:41:48.663Z
---

features/law_and_order.md M0–M3 implemented 2026-07-24 (M4 "the stone" deliberately not started):

- **M0**: `Engine::player_offer_reply` (engine.rs) — PlayerAccept/PlayerDecline now `prioritize` the offerer (resolved from `World.offers` *before* apply, since accept removes the offer).
- **M1**: turn.j2 memory guidance — "an accepted offer is not yet a paid one"; golden fixtures regenerated (`cargo test … -- --ignored`).
- **M2**: rounds.json routes for p009x/p009z/p00a3 (sergeant beats over the four squares), fo6gl (Odo Trask at "Tallage toll-house"), hrnsk + p00a7/p00a8/p00ad/p00ah (five gate keepers, `doing: "stand"`); `workplaces["bailiff_and_gaoler"]` → "Bellstand watch-bell tower". Every new route id must be in the pinned list in round/tests.rs (`the_round_content_parses_and_every_destination_resolves`). Route overrides replace the archetype's leash/curfew_exempt — re-declare `curfew_exempt` or lose it.
- **M3**: `crates/cathedral-sim/src/notices.rs` — `World.notices`, law-only `raise_notice` verb (gate = `LAW_OCCUPATIONS` by lore occupation_id), carrier fan-out (law always, citizens via deterministic hash vs `curiosity_of`; authored `curiosity: Some(0.0/1.0)` makes tests exact), `word_in_the_ward` sheet section + `has_notices`/`has_law_verbs` turn.j2 gates (non-law prompts byte-identical → fixtures untouched), settle hook in `accept_offered_item` (accused→wronged or accused→any law officer), `confront()` + `expire()` ticked in Engine::poll. Decay: `NOTICE_LIFE_GAME_DAYS = 20.0` (user raised from 2 — restitution should be the only quick way out); undated notices (clock-less worlds) never decay.

- **M3.5** (2026-07-26, commit 9869fb3): `settle_notice {"notice_id": N}` — clearing a word is a chosen act by the law cast or the wronged party, never a side effect. `settle_on_transfer` gone; `settle_on_return` (the named `taken` handed back, and the player-as-wronged) + `restitution_candidates` (percept + priority turn, settles nothing) replace it. Bribery = taking the purse and not calling the verb.
- **M4a–M4d DONE 2026-07-26**; M4e half. Full handover in the spec's "What is built, as of 2026-07-26" section under M4 — read that, not this line, before continuing. Key facts a future session will want: `Notices::raise` now returns `Option<u64>` (refused when all 8 slots are warrants — warrants are never evicted by gossip); `WardNotice::line()` carries the rung, so a plain notice's text is unchanged and old assertions still pass; new `crates/cathedral-sim/src/custody.rs` owns `World.custody`; `seize` needs a `say` in the same turn, enforced through `World::spoke_this_turn`, which the scheduler clears before each reply; confinement needs **two** guards (`round::decide` rung 0 *and* the `go_to` verb); the grab reflex and strain meter are host-side in `src/smart_actors/custody.rs` and the tether clamps the **desired** position before `move_aabb`, never the resolved one; the struggle's modifiers are ONE function (`custody::grip_strength`, read as `strain_seconds` for the player's meter and `break_free_chance` for the NPC roll) — don't reintroduce a second copy host-side.
- **Verifying custody in-game**: `CATHEDRAL_DRIVE` gained `seize <officer>` / `seize <officer> -> <target>` (the `->` is required because display names contain spaces). The stand-in *teleports the officer to arm's reach first* — `tick_custody` frees anyone whose escort is >20 m off and the player covers that in under 3 s, so a seizure staged from across the city dissolves on the next poll and shows nothing.
- **The grab reflex needs `CustodyRecord.closing`, and it is a latch, not a distance.** Reach is 3 m and the leash is 8, so "at reach while outside the leash" is nowhere at all — by the time the officer can grab you, you are back inside. The sim latches `closing` when the separation passes the leash and clears it when a hand lands. Do not "simplify" it back into a distance comparison: that silently makes standing still after straying a free move.
- **M5 — the Stone House** (designed, not started): eight `prisoner`-circumstance characters (p005c/p0056/p0055/p005f/p0059/p005a/p0057/p00b0) already say they are held on Stone House rations and are spawned walking free — the gaol's cast exists. Moved to the Bellstand under the watch-bell; `lore/core_lore/secular_government.md` edited 2026-07-26 so the river-gate house was condemned in the Hammering and the name outlived it. `confined` is one state on both sides of the door (the movement ladder would otherwise walk a thirsty inmate to a cistern).

**Why:** the percept-on-arrival (not just the sheet section) is load-bearing — `context_hash` ignores notices, so only a non-empty inbox admits the idle turn a confrontation needs.

**How to apply:** to extend (M4, or new notice sources), raise through `world.notices.raise` + `notices::carrier_ids` fan-out; keep notice prose id-free (the "unknown people" rule) — ids live only in the private accused/wronged fields. Related: [[movement-feature-status]], [[food-and-items-design]].

M4 and M5 followed on 2026-07-26 — see [[stone-house-m5]].
