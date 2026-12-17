Status: Implemented and verified (2026-12-17)

# 16. Shutters open a hand’s breadth

*Doors, windows and what leaks out* · S · Animation · [Article n16](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n16) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/016.webp)

As an officer walks a prisoner down the street, nearby households draw their
shutters one after another. Each leaves a hand-wide dark gap. The street
returns to normal behind the pair. The player can watch from either side
of the arrest, at any hour.

## Behaviour

- Read the live `InCharge` records created by `seize` and both participants'
  current positions. This covers NPCs, the player, handovers and an escort
  already underway on load. A grip is optional. Release, escape, commitment
  at any post or loss of the pair ends the reaction. Ignore existing inmates.
- Measure horizontal distance from the window to the nearer person. At
  ≤15 m wait 0.08–0.63 s, seeded per window. Ease the paired leaves about
  fixed vertical hinges over 0.9 s to **15° from shut**, as in sketch 016.
  The free edges leave about 7 cm of clear space.
  Keep the pose through the 15–20 m band. Once all escorts are ≥20 m away
  or gone, cancel pending starts and ease back to the folded-open rest pose.
  A reversal during the swing must be continuous.
- In `src/city/shutters.rs`, replace the one or two stationary panels in
  the door mesh with n10’s paired movable leaves. Keep the same shuttered
  openings, including projecting storeys, and retain panes, rooms, sills
  and doors. Set the jambs far enough out to clear the timber framing.
  Batch by area and update geometry only while leaves move.
  No timetable, sound, new actors, dialogue, collision or simulation changes.

## Verification plan

- Run the filter `city::shutters::tests::` through `cathedral-alibi-build`.
  Cover live custody changes, both ends of a moving pair, distance thresholds,
  overlapping escorts, stagger, reversal, return and hinge geometry. Check
  that idle and settled shutters leave mesh assets alone.
- In the shared debug build use a hidden, silent drive with the fake backend
  and isolated saves and logs. Compare four views of the Step Cistern keeper’s
  arrest from (32.5, 1.3, −230.5) before seizure, mid-swing, at the narrow
  gap and once the escort has walked on.
- Check the opposite façade of `omb_i0217` from (18, 0.91, −208) as the
  player is arrested and then committed. Compare both storeys and a window
  without shutters. Inspect a close-up for the slot, fixed hinges and any
  duplicate leaves. The final pose should match the first.

## Result

Pairs pivot on fixed jambs. All shutters in a 128 m tile share one mesh.
Only moving leaves update their vertices and normals.

- The 40% worker built `7607a8d` in `ambient-001-003-013-016-20261217-01`.
  The custody test initially lacked an item owner. It now loads the full
  cast. In `ambient-001-003-013-016-20261217-03` at `6b6f99e`, all five
  shutter tests passed, including the 15° stop and 6–9 cm clearance between
  leaves. The focused run had 105 passes, no failures and one skipped manual
  timing test.
- Inspected nine captures from `ambient-003-013-016-20261217-02` using the
  same binary in clear Dayspring light (07:11–07:23). Havise Ashe took
  Aubin Dask in charge for the Bellstand. Compared with `npc_before`,
  `npc_swing` shows the upper pair turning first. Three pairs narrow to
  slits in `npc_peek` and fold back against the wall in `npc_past`.
- Ede Clove took the player in charge. In `swing` the upper leaves turn
  while the ground-floor pane is still fully visible. `close` shows one
  slit without duplicate leaves.
  After the scripted Stone House commitment the camera returned to the
  same façade. The leaves reopened. The HUD reports escape because the
  player was outside the gaol.

### Visible pane pixels

Counted pixels with 8-bit red ≥ 25 to distinguish warm glass from dark timber
in the 1493 × 840 PNGs. Coordinates start at zero and x ranges include both
ends. The geometry test measures the physical gap.

| Job and window | x | y | `before` | `swing` | `peek` | `after` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 01 ground floor | 1065–1155 | 521 | 53 | 15 | 6 | — |
| 02 ground floor | 1075–1157 | 579 | 55 | 55 | 6 | 55 |
| 02 unshuttered upper window | 1037–1122 | 304 | 73 | 73 | 73 | 73 |

Job 01 caught the swing later. Its `npc_before` preceded city rendering and
`after` faced away. Job 02 added a warm-up shot and restored the camera.
