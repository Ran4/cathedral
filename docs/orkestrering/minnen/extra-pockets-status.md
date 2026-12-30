---
name: extra-pockets-status
description: Body-pocket feature M0-M4 done 2026-07-24 — slots/verbs/poop clock/urgency/inventory screen; sounds generated; M5 intimacy parked
metadata: 
  node_type: memory
  type: project
  originSessionId: 5e2344cd-9652-45e9-8ae6-baa2ad8f82d8
  modified: 2026-07-25T16:39:17.556Z
---

`features/implemented/extra_pockets.md` M0–M4 shipped 2026-07-24 (implementation
notes at the bottom of that doc are authoritative). Key shapes: pocketed unit =
reservation like offers (`pocketed_quantity` in `uncommitted_quantity`);
`BodySlot` mouth/butt/frontbutt, capacity 2/cavity; `ItemSize`
palmable/handheld/bulky on the catalog; `condition=wet|poopstained` valid on any
kind via `UNIVERSAL_CONDITIONS` + `World::restamp_metadata` stack-forker; gut =
engine digest pass (hash-timed, game-clock), `StatusKind::Urgency` quantized
1/16; six verbs pocket_item/retrieve_item/swallow/spit/gargle/expel with error
codes slot_full/not_pocketed/too_big/wrong_slot/nothing_to_expel; verb docs
prompt-gated on `has_pockets`. Player: `I` toggles
`src/smart_actors/inventory_ui.rs` "Pack and pockets" (cursor release,
right-click context menus, drive-clickable Names). Gude Quern (p004q) authored
with a spark in her cheek. Sound rows gulp/spit/gargle/soft_report exist but
mp3s NOT generated (fail dark). `features/intimacy.md` parked, not started.
Player seed `frontbutt: false` — flip in seed.json to test.

Amended 2026-07-25: witnesses now come in two rings —
`POCKET_PLAIN_SIGHT_RADIUS_M` (4 m) gets the explicit, deliberately crude line
("hitched up their clothes and pushed an apple up their arse" / "up their cunt"
for the frontbutt; "pulled an apple out of their arse" on the way out), everyone
else out to `HEARING_RADIUS_M` keeps the item-blind line
(`deliver_pocket_percept` in actions.rs). The user rejected period euphemism
twice as "not clear enough" — bluntness beats the compliance worry the design
doc raised, so don't soften these strings back. Lower-slot acts also record
their plain-sight watchers in `DomainEvent.witness_ids`, and
`Engine::nudge_pocket_witness` hands the nearest one the priority turn (mouth
acts nudge nobody). `counted_phrase` gained "an" before vowels. turn.j2 states
the 4 m rule → golden fixtures re-blessed (`cargo test -p
cathedral-sim --test golden_prompts -- --ignored`).

**Staining stays stool-gated** — an unconditional butt stamp was tried and
reverted the same day at the user's call: what fouls a thing is the company it
keeps in the slot, not the cavity itself. Don't "fix" this again.

Related: [[law-and-order-status]] (notices raised mechanically on witnessed
spit/expel), [[food-and-items-design]] (eat starts the gut clock; ale-sets-
drunkenness still deferred), [[lore-items-wave]].
