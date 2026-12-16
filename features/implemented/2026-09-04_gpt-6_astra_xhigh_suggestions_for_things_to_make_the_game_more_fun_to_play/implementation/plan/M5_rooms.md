Status: Implemented (2026-11-26) on a dev building in the Bell and Sluice yard (`assets/world/rooms.json`, drawn by `src/city/dev_house.rs`) and its pack `assets/world/dev_rooms.json` (`CATHEDRAL_CASE_PACKS=world/dev_rooms.json` loads it for one run), which posts three people and puts the hall key in the player's hand. The player walks up its stair (the controller now steps up 0.22 m) and posted NPCs climb it on a rooms layer appended after the baked street graph. Each door is open, closed or locked; O opens or shuts the nearest within 2 m, L locks or unlocks it with a held key of its pattern, and every refusal toasts its reason. A keyless walker reroutes round a locked door or stands at it; a keyholder passes and leaves it locked. Speech, actor sounds, the stage, rumour, hands and offers stop at floors and shut doors; bells do not. An escort keeps both bodies on the stair's surface. A swallowed key comes back as the same item. Door states are saved; saves are format 3, so older slots are refused. Verified under the capped worker: `cargo test --workspace` green on the final code (1915 passed, 9 manual tests ignored), golden prompts byte-identical and the snapshot canary passing. Named tests cover all seven checks, including a lockstep twin restored with doors locked, open and closed, a real slot save and load that puts the doors and their leaves back, and real-engine runs of the stair escort and the swallowed key. The rebake changed only bitset cells under the building (1,748 → 1,767 footprints); no node was renumbered, so no pin moved, and crowd placement is unchanged (1000/1000, 2000/2000, 9072/20000). No costs were measured. No game run was made: the GPU driver has refused them since 2026-11-24. Still owed, after a reboot: every on-screen look, in two headless drives written to the worker's jobs directory and never run (`claude-m5-accept-a` for checks 1–4, `claude-m5-accept-b` for 5 and 6). Deferred: an upstairs NPC is sheltered by its round but its prompt still says it is exposed to the rain, and the dev pack's rain check cannot fail because no shelter lies within reach of the building; a target behind a shut door or a floor is refused as "more than 20 metres away"; the prompt's nearby dogs ignore walls; the focus line offers `O: open` on a locked door and `L: lock` on an open one, which the engine refuses; a second case pack posting the same person silently overwrites the first; the stair foot joins the street graph at one node, so some walkers from beside the building loop several hundred metres to reach it; no test fails without the round's same-room arrival and stay-upstairs rules.

# M5 — Rooms: floors, doors, locks, senses

From: old M4 layered navigation ([archive](archive/M4_layered_navigation.md)), M5 perception's space filter
([archive](archive/M5_perception_and_observations.md)) and M6's physical access
([archive](archive/M6_access_and_permissions.md)). R5 in [PLAN_REVIEW](PLAN_REVIEW.md). Entry: M4.

The quest needs a few authored upper rooms that people actually walk, with doors that matter and walls that stop
sound. The gaps are real: the player controller has no step-up, nav is 2D at `WALK_Y` (about 60 sites), the escort
ignores y (`custody.rs`), and no door or lock state exists.

## Scope

- **Floors.** Player step-up on stairs; y-aware navigation for NPCs; an escort that keeps both bodies on the stair and
  the floor they are on.
- **A dev building (Q2).** A separate two-storey building with a stair, upper rooms and a locked door, not the
  Tallage (which comes at M8). Ground-only routes elsewhere keep working.
- **Doors and locks.** Open/closed/locked state per threshold that nav, collision and senses all read. An NPC
  reroutes around a locked door or, holding the key, unlocks it. Keys are non-stackable items matching a lock
  pattern; possession is separate from permission (see [OWNERSHIP_AND_GATES](OWNERSHIP_AND_GATES.md)). As built,
  only the player operates a door, nav reads only Locked (a keyholding NPC passes and leaves it locked), and only a
  key in hand counts, not a pocketed, offered or swallowed one.
- **Senses.** One space/portal filter for hearing and sight: a street NPC no longer overhears upstairs, and a closed
  door blocks what it should.
- **Fix: `GutEntry`** keeps the `ItemId` of non-stackable items, so a swallowed key comes back as the same key.

Q1 (D08): systems are finished on dev fixtures before case authoring. Q4: the case's private route stays upstairs.

## Not in scope

Route certification, a shared spatial crate, crossing yielding, a capability registry, loans and copies, an
observation archive tier, swept continuity, the host line-of-sight ray (M10).

## Dev fixture (D01) and lockstep (D06)

The dev building with two NPC posts upstairs and one locked room. Lockstep: save with a door locked, one open and a
key in someone's pocket; the restored run routes the same way.

## Acceptance (player-visible)

1. Walk up the dev building's stair without flying; an NPC walks up the same stair to their post.
2. Lock the door on an NPC's round: they go around it, or unlock it if they hold the key.
3. A conversation upstairs behind a closed door is not heard by someone in the street below; someone in the same room
   hears it.
4. A guard escorts a person down the stair without either clipping through the floor.
5. Swallow a key and recover it: the same key opens its lock; a key of another pattern does not.
6. Save with doors in mixed states, load: the same doors are open, closed and locked.
7. After the nav rebake, ground-floor routes, places, homes and shelters still work (re-pin them).

Edge cases worth reusing: archive V19 (L-corners, landings, low headroom, overlapping rooms), V22 (perception across
floors and doors), V26 (wrong, borrowed, swallowed keys), V29 (a door closed during traversal).
