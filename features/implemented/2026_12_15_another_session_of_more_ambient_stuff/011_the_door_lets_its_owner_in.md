Status: Implemented and verified (2026-12-19)

# 11. The door lets its owner in

*Doors, windows and what leaks out* · L · [Article n11](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n11) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/011.webp)

After Lamplight, let Grigor Vell walk home along Fabric Way. His door
swings inward, he steps inside and the latch falls behind him. Leave
the step empty all night. At the Kindling he comes out again.

Give residents in every ward the same passage through their own doors.

## Baseline at `0f1ae5a`

The drawing shows one metre of darkness behind a hinged plank door.
The city already cuts the hole and builds the jambs, step and lintel.
The leaf is still a fixed panel in “Ombreval doors”. The shutters moved
to a separate batch in #16. The earlier movement proposal for an
`Indoors` state never shipped. The rooms layer has working doors and
locks of its own. Leave those, the city gates and the gaol alone.

Grigor Vell is the porter **`p000v`**. His wharf round normally calls
for sleep at Lamplight (18:00) and work at Kindling (05:00). High Wick
puts him at the very same address for an idle break. He lives on Fabric
Way in **Wallwright Ward**, by the Stone Gate. The walk ends at node
939 (300.375, 102.375). The actual opening is on edge 2 of `omb_f0063`,
centred at (300.482, 103.123). Walking to the node still leaves him
about 0.76 m outside.

### Door inventory

Static comparison of the home register, navigation and building plan
on 2026-12-18, before any game or test run.

| Source | Addresses in the data | Candidates with a usable leaf |
| --- | ---: | ---: |
| Authored cast | 413 | 412 |
| Possible generated households | 937 | 931 |
| In both sets | 356 | 355 |
| Distinct addresses | 994 | 988 |

All 413 authored entries agree on building, edge, node and point. Each
has a different door. The 101 bedless entries have none. Of 2,664
resident patches, 2,155 have a home path. These include shops, lodgings,
workshops and taverns. A patch can also host somebody without a bed.
The table counts possible doors. Only the live cast determines occupancy.

Six addresses have a node but no clear passage for this scene. Keep
their occupants visible at their normal outdoor positions. Never lend
them the next door or play a latch there.

| Address | Node | What occupies the opening |
| --- | ---: | --- |
| `omb_i0363` | 3497 | Ansel Quern's 1.02 m half-door and working oven from #26. This affects `danqn` and a resident patch. |
| `named_ilvane_chapel` | 721 | Mortared chapel entrance |
| `named_anchorhold` | 642 | North squint and alms shelf |
| `gate_stone_1` | 639 | Stone Gate leaf pivot and barrier |
| `gate_river_1`, `gate_river_2` | 635, 636 | River Gate pivots and barrier |

The inventory test checks these counts against the actual ground-floor
openings. Skip missing, ambiguous or obstructed matches. The
raised Copp shop shell, its hoist hatch and the rooms beneath it provide
no household leaf. The shop's nav node 679 alone grants no passage.

## Who goes through

- Read the live engine after each poll. Resolve `world.places.home_of(id)`
  to the exact baked point, door node, building and edge. The 1,101 nav
  door points are distinct. Index them once. Each housemate keeps a
  personal place ID and an independent indoor state. A single physical
  leaf serves the household. Neither a surname, occupation, key, visitor,
  pig from #39 nor the nearest bystander confers membership.
- For the authored cast, require actual arrival in the same space and
  on the same level within the round's 3 m radius, stopped with no
  pending walk. Check the current leg (`is_home` and `Arrival::Sleep`)
  on the person's clock or an enforced return home under the city's
  curfew. Respect night trades, weekday changes, rerolled evenings and
  other lodgings. Gile's Bellfoot
  bed does not open his River Gate house. Leave actors visible during
  well duty, deliveries, arrests, escorts, orders, shelter and explicit
  travel. A pause on a path cannot start an entrance.
- Use a read-only view of the current round decision where needed.
  `bedtime` alone reports the earliest sleep leg and `leads_of` can
  fall back to home. Neither identifies a sleeper unaided. Keep the
  existing round, presence, movements, reservations, needs, checkpoints
  and messages unchanged. Avoid parsing prompt text or copying a schedule.
- For generated residents require `Resting`, a held spot and
  `resting_at_household_frontage` at the matching household. Respect
  individual evening (18:00–20:30) and morning (05:00–07:00) changes.
  Exclude `resting_without_home`, lingering, returning and sheltering.
  Of 7,087 potential spots on patches with homes, 6,914 are over 3 m
  from the node and 29 are over 20 m. Follow the verified connector
  from the occupied spot via the patch anchor and `home_path` to the
  door, in reverse on waking. Use a clear shorter segment when possible.
  The baked walk is bounded at 30 m. Never interpolate through a corner.
- At the Hungry Ox, Ewart Alder (`g4ewt`) and Renn of the Slip (`g8rnn`)
  remain visible with their pots at #99's jambs through the Snuffing,
  including midnight. Their visit ends at the Watch (02:00). Only their
  own Reed Ward doors, nodes 3167 and 3027, can admit them after arrival.
  Node 718 can serve an actual resident assigned to the Ox. Leave the
  sign, lamp, hush, looks, pot vendor and company count intact.

## What the player sees and hears

1. Keep the sequence in a dedicated host module, `home_doors`. Register
   the real opening at the city's leaf emission point. Retain the wall
   cut, 0.12 m recess, raised paving along the Cut, reveals and step.
   Replace only the selected static panels. Use a dark, shallow return
   deep enough for the moving leaf. Preserve #13's signs, #64's poles,
   chalk and every window, room, shutter and material input needed by #12.
   Update only moving door geometry and keep distant, settled tiles cheap.
2. Walk the existing puppet to its own step. Ease the leaf inward around
   a fixed jamb over about 0.6 s. Wait for shoulder clearance, step over
   the sill and walk about 1 m into shadow. Hide only after crossing.
   Shut behind the last crossing in about 0.5 s. Stagger simultaneous
   housemates, hold for the next person and reverse smoothly if necessary.
   On waking open first, show the same person inside, walk out facing
   the street, clear the leaf and merge into the live route.
3. In `ReconcileMirror`, apply the visual walk after `drive_npc_bodies`.
   The actor sets run after transform propagation. Keep leaf, body,
   visibility, labels and focus in step on the same presented frame,
   including the first frame back outside. Feed distance travelled into
   the existing gait. Keep stature, #2's face, #4's idle poses, real
   grips and #53's lantern rules. Never feed an offset back into the
   movement inbox.
   Keep the step empty through midnight. Ignore brief idle drift during
   the same sleep and a stationary reply from inside. Release for actual
   outside business. On a load, rewind or first view of an already
   sleeping household, settle silently with the door closed. Clear stale
   crossings on removal, interruption or world replacement.
4. Hide the root, carried props, shadows, lantern and pool, name and
   thinking dots together. Filter hidden anchors before the nearest-20
   label selection. Retain stranger rules and the 15/35 m label limits.
   No invisible focus (20 m), hand target or offer prompt (4 m), gaze
   or positive watch sighting (30 m). Preserve wall and overlay tests.
   Restore normal selection on emergence. Keep actual speech and
   replies available through the door, with no permanent nameplate.
5. Hearing still uses the actor's real position and the existing 20 m
   range. A distant frontage can be out of earshot from the door. Do
   not move the listener or extend hearing to compensate. Preserve the
   knowledge layer's 10 m idle gate, real inbox reactions, notices and
   chalk anchors. No new locks, keys, O/L/H actions, `unlock_door`
   toasts, percepts, inventory transfers or access through solid houses.
6. Time nearby shoe contacts to the steps, using the shipped `snd_001`
   at foot height. Close with one dull wood contact and a short iron
   catch at latch height per completed closure. The domestic sounds
   `snd_102` and `snd_103` are proposals. Prepare a small deterministic
   mono effect locally, independent of gaol and key-ring cues. Use
   spatial falloff (6 m for shoes, initially 12 m for the latch) and
   normal speech ducking. No repeat on a long frame, a reversal before
   contact, loading or coming into range. The visual timing must work
   without an audio device.

## Implementation

The city registers 988 hinged leaves with one shared mesh and a recessed,
dark backing. Each opens inward 89° in 0.65 s and closes in 0.55 s.
The existing puppet clears the sill and walks 1.13 m into the recess.
Housemates queue at the same hinge. The last crossing closes the door
and sounds the latch once. Loading a settled household is silent.

`Round::home_rest` reads the live round and held spot. The host's
`home_doors` module supplies only the last steps, the indoor interval
and the return to the route. It restores the underlying movement sample
before the next reconciliation. A sleeper stays present and can answer
speech at the original position. Body, lantern, name, focus, offer and
watch sight go away together. Keys, locks, chalk and notices stay with
their original systems.

At night the nearest two moving doors within 14 m can each cast a
1.9 m warm beam below the windows. The light fades with the swing,
distance and daylight. A second UV set carries the matching reflected
grain on the six street-facing plank fronts. The edge, hardware, gaps
and backing receive none of this extra colour. Idle and lit wood share
the same rendering pipeline from the first frame. This removes the
first-use switch to a lightmap that left a flat blue silhouette in
trial 09. The ordinary timber remains in place while the grain loads.
Two reusable materials share one reflection texture. They follow wet
wood and release the leaf to its original finish on closure, loss of
range or selection, interruption and reload. No window change for #12.

## Verification on 2026-12-19

The 40% worker completed `ambient-011-002-004-037-timber-20261219-10` on
`1fd5169`. All 113 selected tests passed, including 3 checkpoint tests,
104 host tests and 6 pose tests. The 16 for #11 comprised 3 checkpoint,
3 geometry, 8 presentation and 2 sound tests. The debug build succeeded
with the existing warning about unused performance counters. The earlier
workspace run in game-06 on `ceaa877` passed before the lighting changes.
The final run targeted the affected systems.

- Tested the real plan, navigation and registers against all six exceptions,
  raised steps and all 7,087 frontage paths, including 29 spots over 20 m
  from home. Tested the real rig in both directions, one latch for shared
  crossings, reversals, hiding and recovery, sight, offers and interaction.
  The original material returned on the first closed or out-of-range frame.
  The cold-start test decoded the shipped timber and measured linear red
  from 0.00857 to 0.06301 within one plank. Across 24 release and selection
  cycles the same two lit handles and one reflection texture served three
  nearby addresses. Daylight, wetness, shutters, lanterns and poses passed.
- The checkpoint rerun matched `ambient-011-002-004-037-sim-20261219-02`
  on `a8385b3` (64/64 across the simulation group after the rerun).
  The full opening had 520 characters, 514 on the round, all nine regular
  well keepers and Bertran at the Ox pot. Starting at Lamplight on day 2,
  Grigor walked 998.3 m to node 939, arriving at 21:14. He answered a
  named call without moving. The hearing check included him at 19.99 m
  and excluded him at 20.01 m. Ansel Hobbe reached Three-Curb. Renn and
  Ewart reached their Reed addresses at 02:43 and 02:52.
- Both outcomes for Renna used the same midnight checkpoint. With the
  player keeping Grigor on stage, Renna reached node 3181 at 02:53 and
  was still home at Kindling. With the stage clear the fake Night Office
  changed her sleep destination. She walked toward (−274.375, −177.875)
  without changing her home or triggering a false entry there.
- The offline mixer decoded the shipped `snd_001` steps and the 22,050 Hz
  mono latch. The iron pin follows wood contact by 107 ms. At 1 m the
  latch measured 0.0480 and 0.0307 stereo RMS, reversing on the opposite
  side and falling to 0.00076 and 0.00048 at 11.9 m. At 5.9 m the first
  channel for left and right steps measured 0.000236 and 0.000227.
  Outside 6 m for steps or 12 m for the latch there was no source.
  Speech reduced the two channels to 65% for steps and 38% for the latch.
  No audio device was used.

### Street inspection

Inspected all 17 distinct 1920 × 1080 captures from timber-10, excluding
one warm-up away from the door. The hidden, silent fake-backend drive
used the same cameras as leaf-09 and byte-identical copies of `step11`,
`night11`, `dawn11` and `shared11` from sim-02. Night brightness stayed
at 0.05 until the ordinary dawn transition. The times below come from
the captured game clock. There was no advance opening for the camera.

- **Fabric Way, day 2.** `approach11` shows the porter with his lantern
  at 21:13:11. In `swing11` at 21:13:41 the first sampled motion (20.1°)
  already shows grain, seams, dark straps and the ring. The free plank's
  median RGB rose from (0, 0, 0) in trial 09 to (27, 8, 1) in 10.
  The leaf narrowed through `wide11` (58.5°)
  to `enter11` (89°), partly obscured by Grigor. His body and label had
  disappeared in `clear11` at 21:14:17. The wood widened and dimmed in
  `closing11` (60.1°) and `last11` (16.0°). In `shut` the angle and both
  light contributions were zero. The projected samples caught all five
  failed views from 09 and found no blue silhouette in 10. At 89° in
  `clear11`, the same plank changed from (12, 24, 45) to (63, 27, 7).
  The neighbouring window stayed at median RGB (45, 30, 16).
- **Night and morning, day 3.** `midnight` at 00:38:44 and `dawn` at
  04:58:09 show no porter, lamp or name. The closed doorway is very dark.
  In `out11` at 05:00:25 the leaf is open, the porter is in deep shadow
  and the stranger label and offer identify `p000v`. In `leaving` at
  05:01:07 he strides away at the left edge with the lantern, door shut.
  The rig test also checks visibility and targeting throughout the crossing.
- **Other addresses.** In `ox` at 00:39:32 both #99 regulars hold their
  pots by the jambs. Unrelated names overlap in the background. In `oven`
  at 00:40:23 Ansel Quern remains selectable at the original half-door.
  The other five exceptions were checked against the actual mesh register.
- **Shared home, separate day 2 start.** The full seed plus 1,600 generated
  residents produced two personal home IDs and separate reservations at
  node 3039. Both residents are hidden in `together` at 05:01:57. The
  lantern in front belongs to passer-by `p0071`. Only `x01297` comes out
  in `resident11` at 05:03:32. In `apart` at 05:04:34 the leaf is shut
  and `x00063` is still hidden.
