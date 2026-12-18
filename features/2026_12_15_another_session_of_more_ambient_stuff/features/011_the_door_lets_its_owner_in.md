Status: Code ready (2026-12-19). Pair 24. Pending the shared build, tests and visual verification. Keep queued until acceptance.

# 11. The door lets its owner in

*Doors, windows and what leaks out* · L · [Article n11](../index.html#n11) · [Sketch](../sketches/011.webp)

After Lamplight, let Grigor Vell walk home along Fabric Way. His door
swings inward, he steps inside and the latch falls behind him. Leave
the step empty all night. At the Kindling he comes out again.

Give residents in every ward the same passage through their own doors.

## What exists on `0f1ae5a`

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

## Implementation and pending verification

The city registers one hinged mesh per usable address. All leaves share
its geometry. The host samples the read-only `Round::home_rest` decision,
queues simultaneous walkers by door, and restores the original movement
sample before each reconciliation. A steady sleeper costs no hinge or
puppet transform writes from this module. The doorstep lasts 1.13 m
behind the façade. The planks swing 89° in 0.65 s and shut in 0.55 s.
The iron pin falls 107 ms after wood contact. Six excluded addresses
keep their existing structures and ordinary outdoor actors.

The `home_doors` filter selects three checkpoint tests, two geometry
tests, four presentation and path tests and two offline sound tests.
No execution results yet. Supplement with the existing `hungry_ox`,
`a_keyholder_through_a_locked_door_is_named_and_not_the_key`,
`the_o_key_opens_and_l_without_a_fitting_key_toasts_the_reason` and
`h_at_an_owned_door_asks_leave` regressions.

For the shared job set `CATHEDRAL_11_EVIDENCE_DIR` to a new private
directory under the job's temporary root before running the checkpoint
tests. The normal case and full opening cast produce `step11`, `night11`
and `dawn11`. A second opening with 1,600 generated inhabitants produces
`shared11`, the two residents' IDs, a measured lead time and a camera
with a clear line down the lane. The private drive reads copies of these
four fixtures. It takes ordinary frames at rest and triggers the short
crossing frames on the rendered pose, recording clock, angle, body and
label state. This observer is available only in an explicitly enabled
debug drive with a hidden window and fake backend.

## Focused acceptance

- Use the filter `home_doors` in the shared capped job. Join
  every registered threshold to the rendered plan and nav data. Check
  the six exclusions, a raised sill, hinge direction, clearance, dark
  backing, no duplicate panel and no idle mesh writes. Exercise the
  actual Bevy rig, labels, focus, watch and light cleanup through both
  crossings. Decode and mix the real foot and latch samples offline.
  Measure timing, source, range, ducking and one closure for overlapping
  crossings. Turn away and back without replaying the entrance.
- Check a named call just inside and outside 20 m of the real actor.
  A reply while hidden must not restore focus or a positive sighting.
  Check existing notices and chalk, denied access and a genuine unlock
  toast. Lise Copp retains the Tallage service door. Corin's private
  desk key grants no household access. No domestic crossing spends a
  key or announces an unlock.
- Follow Grigor from an ordinary day 2 Lamplight start with the shipped
  case, full seed, navigation, player at (0, 0.91, 95), fake backend,
  3,600 s per day and clear weather. Verify the 520 characters, 514
  enrolled, all nine regular well assignments and Bertran (`g5brt`) at
  the Ox pot as in #99. Check the live evening choice. Grigor is eligible
  for the 15% tavern roll. If diverted, follow him home at curfew.
  Record the actual walk from spawn, the last metres on Fabric Way,
  arrival, midnight, a restore and the first outbound steps after
  05:00. Accelerate only the wait between events. Check speech in a
  separate branch of the same state. Never place the porter by hand.
- Sample Ansel Hobbe at Three-Curb (Fabric, 3818), Renna Tapster by
  Step Cistern (Bell and Sluice, 3181) and the two Reed addresses.
  Renna works at the Bellstand through Snuffing. Her sleep leg runs
  from 02:00 to 07:00, so she should still be inside when Grigor leaves.
  Check Ansel Quern's oven as the negative case. In a second full-seed
  setup add residents through the normal generator. Select real shared
  housing, a path around a corner, a distant resting spot and a bedless
  neighbour. Check staggered entries and exits, a mid-sleep conversation,
  an interruption and no stolen roles or lost reservations.
- Use one silent hidden drive of the shared debug binary. Export only
  the four temporary test checkpoints above. Isolate logs and settings,
  bind private fixtures read-only
  over both save roots, block networking and issue no save. Use
  `CATHEDRAL_HEADLESS=1`, `CATHEDRAL_FAKE_BACKEND=1`, `CATHEDRAL_DRIVE`,
  `CATHEDRAL_DRIVE_RESIDENT_EVIDENCE=1` and `WINIT_X11_SCALE_FACTOR=1`
  in the clean process environment.
  Allow 32 simulated seconds for startup, confirm online, discard a
  warm-up capture, then load the short approaches at normal speed.
  From (300.17, 0.91, 98.93), yaw −175.8°, pitch −5°, compare approach,
  open leaf and stride, shut empty step, pre-dawn, emerging face and
  departure. Add an oblique view at a shared address and the unchanged
  oven. Record actual office, time, actor, leaf and label state alongside
  1920 × 1080 frames at scale 1. Reject black, duplicate or mistimed
  evidence. Run builds, tests and drive only through `cathedral-alibi-build`.
