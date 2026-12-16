Status: Implemented (2026-12-03) on M5's dev building and its pack `assets/world/dev_rooms.json` (`CATHEDRAL_CASE_PACKS=world/dev_rooms.json` loads it for one run). The upper hall has a shelf, a locked desk and a chest (`assets/world/rooms.json`), drawn and collided; every box is above the walk band, so nothing was rebaked. A thing lies in one place, a hand or a piece of furniture, under one `ItemId`, and only a whole, free stack is put down, so a pocketed key is still taken out first (`features/keys_and_locked_places.md`). Within 3 m and in the same room, U looks in the piece or toasts why not, H asks its owner's leave, and the I-screen takes and puts. A held document reads in a scrolling view while the city runs, and opens again where it was left. Renna owns the chest, searched by an hour's leave, and the locked desk, never searched; leave covers one piece until it runs out and never opens a lock, and reach, leave and the lock are asked again as the hand moves. Posted to the hall through the Waning as well as Dayspring, she is at the shelf when Lamplight rings, fetches the packet and puts it in the desk; told Jonet's warning first, with the Case tab's tell control, she puts it in the chest, and a warning only in the player's notes changes nothing. A player in earshot is toasted each move. Asked from the Case tab, Jonet compares the letter and the deed for twenty game minutes where she stands: held, it is her account under the dev inquiry; broken off by a step out of reach or a paper leaving the hand, it is nothing, and the tab lists it UNDER WAY, DONE or BROKEN OFF. `World.things` and the round's errand hold are saved; saves are format 4, so older slots are refused. Verified under the capped worker: `cargo test --workspace` green on the final code (1967 passed, 9 manual tests ignored), golden prompts byte-identical and the snapshot canary passing. Named tests cover all six checks, check 4 also from where the keeper's own round leaves her, and among them lockstep twins restored with a shelved item and a grant, with the errand pending and mid-carry (the packet moves once and is never duplicated), and with a comparison under way. A `cathedral-headless` run of the dev pack had Renna at her hall post through the Waning and stepping to the desk at Lamplight. No costs were measured. No game run was made: the GPU driver has refused them since 2026-11-24. Still owed, after a reboot: every on-screen look, in three headless drives written to the worker's jobs directory and never run (`claude-m6-accept-a` for checks 1–3, `claude-m6-accept-b` for check 4 unwarned and check 6, `claude-m6-accept-c` for check 4 warned and check 5); they predate the review fixes, so re-read them first. Deferred, and now in those milestones' scope: the stand-in demonstration, to M8 beside the hoist (Q10, V35), since it has no player request and no recorded result before then; entry grants and revocation, to M10, their first caller (a grant's scope is one piece of furniture until then). The focus line offers H on the desk too, which its owner refuses (M11 stopped offering it); a comparison checks its two things every poll rather than reserving them; the loader accepts a second comparison row for an examiner and pair of kinds that already have one, which is never used; and no test pins where the comparison and errand rungs sit in the ladder, which M7's rungs must keep.

# M6 — Things in places

From: old M7 objects ([archive](archive/M7_objects_and_examinations.md)), M6's grants
([archive](archive/M6_access_and_permissions.md)) and M8's dated errands
([archive](archive/M8_activities_and_appointments.md)). R6 in [PLAN_REVIEW](PLAN_REVIEW.md). Entry: M5.

Items exist only in hands today. This milestone puts them on shelves and in desks, makes papers readable, lets an
owner grant a search, and lets an NPC move an item on a schedule.

## Scope

- **Containers.** Shelves, chests, racks and desks in M5's rooms; take, put and look-in. An item has one location:
  a hand, a pocket or a container.
- **Documents.** A document item with readable text and a read panel that keeps its position and never pauses (D05).
- **Examinations.** A data table of (method, object kinds) → result, carried out by an examiner over time. A completed
  examination mints a receipt in the Case tab; an interrupted one gives none.
- **Grants with expiry.** Consent to enter or search a named scope, given by the owner, checked when the act commits.
  Searching outside the scope or after expiry is refused with a reason. As built, the scope is one piece of furniture;
  entry grants and revocation moved to [M10](M10_alternatives_and_aftermath.md).
- **Dated errands.** An NPC moves an item at a calendar office (e.g. Lamplight). A warning they actually received can
  change the errand; one the player only wrote in notes cannot. The stand-in demonstration that reuses the errand moved
  to [M8](M8_tallage_district.md).

## Not in scope

Object lineage, presentation descriptors, signed receipts, loans, authenticated copies, the activity kernel, a
strategy DSL, an entitlement economy.

## Dev fixture (D01) and lockstep (D06)

In the M5 dev building: a shelf with a marked item, a locked desk, a dev document and a keeper who moves the item at
Lamplight. Lockstep: save with the item on the shelf and the errand pending; the restored run moves it once.

## Acceptance (player-visible)

1. Look in the shelf, find the marked item, take it.
2. Read the dev document while the city keeps running; close it and reopen at the same place.
3. Ask the owner for consent to search the chest: the chest search succeeds, the desk search is refused as outside the
   grant, and after the grant expires the chest is refused too.
4. At Lamplight the keeper carries the item from the shelf to the desk; warned first, he does something else, and a
   player watching sees which.
5. An examiner compares two objects; the completed result appears in the Case tab, an interrupted one does not.
6. Save with the errand pending, load: the item moves once and is never duplicated.

Edge cases worth reusing: archive V30 (one identity across transfer, swallow and save), V31 (interrupted comparison),
V35 (a demonstration whose stand-in skips a step; now M8's), V37 (only received warnings change behaviour).
