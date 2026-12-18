Status: Implemented and verified (2026-12-18)

# 39. Petronel’s pigs know their doors

*Animals and green things* · S · [Article n39](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n39) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/039.webp)

Give Petronel Husk her own daily route. At Dayspring she heads for the
River Gate. At Lamplight nine pigs follow her into town in single file,
tracing her turns on the way to Chain Well.

Give each pig a different door along the route. Watch each one peel off,
stop and grunt at its own doorstep. Petronel reaches the well alone and
still has no home of her own.

## Starting point

Petronel Husk (`p007x`) is an authored thirty-year-old swineherd. Her
bedless entry already named Chain Well. The old animal worker round sent
her to the Harne Gate and her missing home dropped the evening leg.

## The walk

* Give only Petronel two daily posts with no wandering. At 07:00 she heads
  for the River Gate. At 18:00 she heads for Chain Well, including on
  Bellday. Keep her existing Weigh Ward spawn, the homeless register,
  all other schedules and restored positions. She must reach the gate
  herself. Keep the two new duties outdoors even in rain. An old saved
  Harne Gate round keeps its shelter decisions. If she misses the drive,
  no pigs should materialise elsewhere.
* The simulation chooses her street, lane and speed. The baked street route
  measures about 523 m before lane offsets. Record her actual steps in the
  host. Let the nine pigs emerge through the gate at walking intervals,
  follow round bends and stop with her. Send the rearmost pig off first so
  the rest keep their spacing. A look round cannot spin the file. A new
  world, discontinuity or missed walk must never drag it across town.
* Use nine different inhabited buildings. In walking order the households
  are `hewsk`, `p000a`, `fr9ck`, `e7mil`, `fc9rn`, `bnrse`, `bnawr`,
  `p004j` and `p002q`. Bind each to the same door used for the rendered
  frontage and the household. Route from the pig's own position over the
  eroded walk surface, including the last stride. Keep each side trip
  within 30 m. Some thresholds lie around a corner from the street.
* At the door the pig plants its feet, faces the leaf, lifts its snout and
  grunts. It stays there quietly while Petronel walks on alone. Clear the
  evening's bodies by the next round. No new actors, turns, saves, marks,
  blockers or changes to dogs, carts, trade or shared navigation.

## Bodies and sound

Use the closed lofts shared with the cart horse. Give the pigs low heavy
bellies, broad pink and russet backs, some with patches, pricked ears,
button eyes, blunt snouts with two nostrils, cloven feet and curled tails.
Drive the legs by distance travelled, with a quicker trot on the side
trip. Keep the grunt local and quiet under speech. A muted host must
still show the stop and the snout movement.

## Acceptance

* Step the real round and movement ticks from the shipped Weigh Ward
  spawn all the way out and back with the same actor and city.
  Check both posts, all nine positions in file, a turn, nine distinct
  departures, every swept step, each matching door and the empty finish.
  Check repeated days, a halt, a world replacement and an interrupted
  route. Exercise the rig and deterministic audio without an output device.
* In the shared hidden build use a private clear afternoon leading into
  Lamplight. Only the short visual runs start her on her daytime post,
  via a read-only private copy of her sheet. Discard a warm-up frame.
  Record the gate, the first bend, the tail pig breaking away and its
  arrival at the door. Check each frame's clock and reject blank or
  repeated views. Use the full route test for the other doors and well.

## Implementation

Only Petronel gets the two outdoor posts. Her sheet and spawn are unchanged.

The host starts the file only on Petronel's committed round walk from
the gate to the well. Each pig trails at a multiple of 1.70 m. The
turns use the nearest pass to an authored approach, then bounded local
navigation to the baked door. The two rear entrances have an extra
corner. One arrival component cues the spatial sound. The rig lifts
the snout on the same two beats, even with audio disabled.

## Verification

* `ambient-038-039-041-sim-20261218-01` passed 10/10 on the 40% worker,
  including destination resolution and rain behaviour with both rounds.
  The rain comparison reconstructs the former occupation legs in memory.
* The first test omitted Gile Dask, so the town moved Petronel to keep
  Chain Well at startup. The full town now picks all nine keepers and
  commits her first walk in the test. The smaller cast retains the keepers
  and must match the spawn, assignments and path.
* `ambient-039-052-20261218-02` at `41a32f1` passed all five `pigs` tests,
  including resets, gait, snout lift, grunt samples, range and speech
  ducking without playback. No player saves were used.

The continuous day 2 test used the shipped clock and weather. Petronel
walked 531.7 m from Weigh Ward in 260.0 s, waited at the gate until
Lamplight and reached Chain Well alone after another 524.4 m in 254.9 s.
At 20 Hz and 5 Hz every segment of each pig's path stayed on the walkable
grid. Each stopped at its resident's door node facing the rendered panel.
Departure times are simulation seconds since the Lamplight bell.

| Resident | Door | Departure (s) | Walk (m) | Home |
|---|---|---:|---:|---:|
| Corin Skell | `omb_f0082` | 17.4 | 21.13 | 18:10 |
| Corin Kern | `omb_f0085` | 26.5 | 25.48 | 18:14 |
| Renn Crake | `omb_i0520` | 73.1 | 22.90 | 18:32 |
| Bertran Hobbe | `omb_f0363` | 103.4 | 19.53 | 18:44 |
| Corin Copp | `omb_f0442` | 121.5 | 3.92 | 18:49 |
| Rohese Sedge | `omb_f0006` | 132.6 | 13.41 | 18:55 |
| Aubin Wren | `omb_f0443` | 152.9 | 12.17 | 19:03 |
| Ansel Vell | `omb_i0383` | 200.2 | 14.71 | 19:22 |
| Sibbe Rud | `omb_i0480` | 208.5 | 6.71 | 19:24 |

## Visual review

Inspected 22 distinct 1920×1080 frames after warm-up. Both hidden,
silent runs used the `ac1870e` binary, fake backend and a private day 2
start at the gate at 15:00. Clock times come from frame metadata.

* `ambient-038-039-041-052-20261218-01` (384 s/day, 13 frames). At
  17:45:13 she stands alone. Two pigs follow at 18:17:48, seven at
  18:33:12 and nine at 18:41:04. The line bends at 18:53:22–19:01:56.
  The alley is very dark and the first departure is at the frame edge.
* `ambient-039-052-20261218-02` (576 s/day, nine frames). With shadow
  maps off for detail, `before` shows all nine at 18:38:16. The spotted
  tail pig breaks away 89.00 s into the run, visible in `curve` at 18:44:21.
  It arrives at 96.49 s. In `nearing` at 19:02:55 it is already at Corin
  Skell's door. At 19:14:49 and 19:26:31 it stands facing the door.
* Both image audits passed. The second driver's final time check failed
  on the awk name `split`. `ambient-039-door-check-20261218-03` renamed
  that counter and passed on the same hash-checked logs with one full
  file, four departure views and two designated doorstep views.
