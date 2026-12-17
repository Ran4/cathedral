Status: Code and five tests ready (2026-12-17). Integrated build, tests and visual verification pending.

# 16. Shutters open a hand’s breadth

*Doors, windows and what leaks out* · S · [Article n16](../index.html#n16) · [Sketch](../sketches/016.webp)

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

## Verification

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
