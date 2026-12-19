Status: Implemented and verified (2026-12-19)

# 12. The candle goes up to bed

*Doors, windows and what leaks out* · M · [Article n12](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n12) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/012.webp)

After Lamplight, light the downstairs windows of occupied homes one
household at a time. Around the Snuffing, let each light go out, appear
upstairs a little later and fade as the household settles. Leave empty
houses dark.

## Baseline on `1fd5169`

The drawing pairs a lit casement, a dark pane below it and an empty
neighbour. Fabric Way has exactly that view. Grigor Vell (`p000v`)
lives behind door 939 on edge 2 of `omb_f0063`. The two casements
beside his door align within 0.16 m along the wall. The storehouse next
door (`omb_f0062`) has windows but no resident in the opening cast.

The street already has actual wall cuts, mullions and 1.5 m deep
chambers with five shaded faces. Glass blends at 0.06 alpha within
12 m and is opaque by 22 m. The unlit room used to stay tan all night.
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

## Implementation in `ff051c5`

The tiled meshes carry an aperture number and local room coordinates.
Both materials keep their original handle from daylight through night.
They read the same fixed-size buffer, with one entry per pane plus the
daylight level. Light is added inside the fog calculation's input, so it
does not shine through closed timber. Occupancy comes from the live home
places matched to unique navigation points. The clock and that registry
are sufficient to reconstruct an evening after a load.

## Verification on `b1b6acc`

The shared capped run `ambient-005-007-012-045-game-20261219-08` passed
all three `city::window_candles::tests` cases (22/22 host tests), 5/5
route tests and 139/139 regression tests, including doors and shutters.

* `each_evening_has_a_dark_stair_interval_and_a_gentle_snuff` checked
  the timing, the dark gap and the fade to zero.
* `generated_housemates_share_a_real_door_but_keep_their_own_hours`
  added 96 townspeople. Of 610 enrolled, 487 had homes. Behind a shared
  door, one household's window lit while the other's was still dark.
* `fabric_way_on_the_shipped_clock` used the full start with all nine
  well keepers. It confirmed the 413 addresses, checked the glass and
  five-sided rooms, and recorded Grigor at door 939 (`AtDoor`) at
  21:13:45.6 on his ordinary walk home.
  Restoring `rise12` reproduced the light buffer byte for byte. The
  first advancing tick updated that same buffer. The upper light was
  fading at 21:46 and out by 22:15.

The hidden, silent drive loaded private test copies of `supper12`,
`turn12`, `rise12` and `night12` in that order. The engine confirmed
all four loads and read the glass shader without shader or GPU errors.
After discarding the warm-up I inspected 12 distinct 1920 × 1080 frames.
All times below come from day 2 image metadata at 1× in clear weather
with normal night exposure.

| Fabric Way, one fixed street view | Time | Warm pixels downstairs / upstairs |
| --- | --- | ---: |
| `day` | 12:19:41 | 0 / 0 |
| `lower` | 21:09:40 | 4119 / 0 |
| `approach`, `threshold`, `latch` | 21:13:36, 21:13:56, 21:14:12 | 4121 / 0 each |
| `stairs` | 21:21:51 | 0 / 0 |
| `upper` | 21:27:47 | 0 / 5227 |
| `night` | 22:17:00 | 0 / 0 |

Both measured windows of empty `omb_f0062` stayed at zero throughout.
Grigor's lantern and #11's light on the threshold remained distinct
from the downstairs candle as he walked in. Household timing allows
the room to be lit before his arrival. The last doorway frame shows
him entering. The stair gap and bedroom light followed in continuous
play after loading `rise12`, without another load or camera move.

At 20:32:33 the close view (about 4.5 m) showed dark mullions in front
of the warm recessed room. Across the Wickmarket (about 27 m, beyond
the glass transition), `omb_f0057` showed 363 / 0 at 20:31:48, 0 / 656
at 21:08:52 and 0 / 0 at 22:17:46. The counts measure lit areas in
different-sized window crops. Shared households and single-storey
homes were covered by tests. The pictures cover one clear evening.
