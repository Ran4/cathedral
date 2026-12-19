Status: Code and tests ready (2026-12-19). Pair 27. Awaiting the shared
build, test run and visual acceptance. Keep queued until verified.

# 12. The candle goes up to bed

*Doors, windows and what leaks out* · M · [Article n12](../index.html#n12) · [Sketch](../sketches/012.webp)

After Lamplight, light the downstairs windows of occupied homes one
household at a time. Around the Snuffing, let each light go out, appear
upstairs a little later and fade as the household settles. Leave empty
houses dark.

## What exists on `1fd5169`

The drawing pairs a lit casement, a dark pane below it and an empty
neighbour. Fabric Way has exactly that view. Grigor Vell (`p000v`)
lives behind door 939 on edge 2 of `omb_f0063`. The two casements
beside his door align within 0.16 m along the wall. The storehouse next
door (`omb_f0062`) has windows but no resident in the opening cast.

The street already has actual wall cuts, mullions and 1.5 m deep
chambers with five shaded faces. Glass blends at 0.06 alpha within
12 m and is opaque by 22 m. The unlit room stays tan all night.
Shutters can close across the pane (#16). #11 has a separate recess,
hinge, reflected light on moving timber and a small pool below the
window. The earlier neighbour-lighting suggestion never shipped.

I compared the baked home register, door nodes and the plan's window
rules on 2026-12-19. These are counts from the data, before a game run.

| Opening population | Count |
| --- | ---: |
| Housed people with matching building, edge, node and point | 413 |
| Distinct houses in those entries | 413 |
| People marked bedless | 101 |
| Housed addresses with a corresponding pair of windows somewhere on the house | 364 |
| Single-storey homes | 49 |
| Houses with glass on both storeys of the door façade | 242 |
| Possible generated addresses, including 356 in the register | 937 |

## Light seen from the street

* Join the **live** home places to the exact navigation doors. A
  household keeps its address while its owner is walking or at work.
  Occupation, a passing actor, an unassigned resident patch or a
  nearby door cannot light a room. Take the census when the world
  arrives and repeat it on replacement, even at the same clock time.
  Include real generated residents. Give households behind one door
  separate timings and share the available bays without summing light.
* Use the ground floor and **one** storey above. Pair openings on the
  same face through the jitter and jetty. Let the lit room be brighter
  than the neighbouring panes. Use actual openings only, including
  single-storey houses where the story ends downstairs. Keep the rest
  of a tall building dark. The grade follows the building's base.
* A stable household rhythm with a little nightly variation lights
  downstairs during the first hour after Lamplight (18:00). Ease out
  around the Snuffing (21:00). Leave a distinct dark interval for the
  stairs. Light the bedroom about ten game minutes after the lower
  light starts to leave. Hold for a short while, fade gently and go
  completely out well before midnight. Use the actual clock so a
  pause, speed change, new day or restored game needs no replay.
* Share one light sample between glass and its recessed room. Keep
  the dark and light gradients inside the chamber and let the warm
  patch waver gently. Retain the daylight palette, near transparency,
  reflections, distance fade, fog and the opaque view down a lane.
  Take the daylight out of empty rooms at night. Keep tiled geometry
  fixed and reuse the same material pipelines through every change.
  No new world lights, changes to exposure, door or shutter animation,
  lanterns, weather, the simulation, saves or world data.

## Acceptance

Use the `window_candles` game tests. Check emitted panes against
chambers across tile boundaries, an overhang and a single-storey house.
Check phase order, actual darkness, different households, stable
restores and buffer updates. Verify both the shipped city and a city
with real generated housemates. Use the full seed, cases, nav and all
nine well keepers. Never place actors by hand.

In the shared capped job only, export private test checkpoints for one
hidden, silent drive. Use the fake backend, 1920 × 1080 at scale 1,
clear weather, unmodified night brightness and an expendable warm-up.
Look across Fabric Way from street height with Grigor's door, both
storeys and the empty neighbour in frame. Compare daylight, downstairs,
the stair interval, upstairs and night without moving the camera.
Watch a real change after restoring and look across the Wickmarket
from beyond 22 m as well. Check the actual clocks and load receipts,
discard blank or repeated captures and inspect the pixels. Leave the
queue and ticket move for acceptance with the integrator.

## Implementation and planned evidence

The tiled meshes carry an aperture number and local room coordinates.
Both materials keep their original handle from daylight through night.
They read the same fixed-size buffer, with one entry per pane plus the
daylight level. Light is added inside the fog calculation's input, so it
does not shine through closed timber. Occupancy comes from the live home
places matched to unique navigation points. The clock and that registry
are sufficient to reconstruct an evening after a load.

The three `city::window_candles::tests` cases cover the curve, a start
with 96 extra townspeople, and the full opening cast on its actual route.
Only `fabric_way_on_the_shipped_clock` accepts the optional private
`CATHEDRAL_12_EVIDENCE_DIR`. Its four checkpoints are taken in order
on day 2 at 1×. No game save command is needed. The test reloads the
third checkpoint, checks the restored light bytes and checks the first
fresh upload on the same handle.

| Target checkpoint | Purpose in the hidden drive |
| --- | --- |
| `supper12` 20:30 | Downstairs glass across the Wickmarket and a close look into Grigor's room |
| `turn12` 21:07 | Bedroom glass across the market, then Grigor's ground floor and his return |
| `rise12` 21:20 | Both rooms dark, then the upper room lighting in continuous play |
| `night12` 22:15 | All the candles out on both streets |

These are planned times. The drive starts at High Wick for the discarded
warm-up and daylight comparison. Read the actual times from the image
metadata and check the rendered panes before marking this complete.
