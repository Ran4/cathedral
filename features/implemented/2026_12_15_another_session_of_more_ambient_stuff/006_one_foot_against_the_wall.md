Status: Implemented and verified (2026-12-19)

# 6. One foot against the wall

*People stop being mannequins* · M · [Article n6](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n6) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/006.webp)

In the lanes around Bellfounders’ Yard, let one lingering resident in
three lean against the wall with arms folded and one sole flat against
the plaster. Have them watch a passerby and push off when spoken to or
when they start walking. Keep their simulated position unchanged.

## Starting conditions

The round already knows who is lingering and who owns each spot. The
opening cast of 520 has no generated residents by default. Use the
ordinary crowd option for the 1,000 residents of n6. Keep the case,
working people, regular well keepers and every route. The drawing shows
a street, then the same gesture close up. At the corner the face has
already turned. From the side one can see a raised heel, toe down the
wall, and the other shoe out on the paving.

The spot's yaw describes the street normal. Its position has been
rounded to a 0.25 m grid. On the yard and nearby frontages the centres
are about 1.09–1.40 m off the building, before the mover's 0.15 m
arrival tolerance. A person coming back may still face along the lane.
The spot's building is the support. A home address is optional and its
door can be on another edge. The ground storey stays on the cadastral
line even beneath jetties. The yard ranges have stone walls. The lanes
also have plaster over a stone plinth.

## Street and timing

- Take the named yard and the lanes within 30 m of its drawn perimeter
  during High Wick, Waning and Lamplight. At night a household's own
  retirement takes precedence. Require a present, settled resident at
  their occupied frontage in `Lingering`, with no new destination.
  Leave shelter, errands, explicit walks, custody, work and evening
  `Resting` to their existing owners.
- Count the people along each side of the yard. Aim for one in three
  in the street, including people who drew awkward spots. Pick stable
  neighbours independently of the camera and rendering order. Prefer
  ground-floor plaster and use solid stone where the street has it.
  Stay on the same frontage. Leave a person upright if a wall
  cannot safely take their weight. Never put someone in the way of a
  door, sign, stack of goods, sill or moving shutter.
- In about a second turn out, step back, settle the shoulders, lift a
  knee and bring the sole flat to the wall. Bend the supporting knee
  enough to plant the other foot. Let the tunic clear the knee, keep
  the hat clear and breathe against the wall. Reuse #4's fold across
  the ribs. Watch a passerby with the head, keeping both shoulders in
  contact. Speech, directed attention and real hand activity win.
- A call to one resident releases that person. Use the round's real
  interruption, including for typed speech whose addressee was chosen
  by sustained focus. An overheard line must not clear the whole lane.
  Push off, put the shoe down, step out and return the arms. Check the
  first stride and turn after a local change of place. Clear all pose
  state on a new world. Hand back to #11 before a door crossing.
- Pose only the puppet and its visual anchors. Keep the authoritative
  position, root, movement samples, reservations, hearing and reach.
  Do not borrow the joints of #5's seated workers, #7's cane or peg,
  a gesture, a lantern, an offer or a carried load.

## Acceptance

Use the real city plan, opening layout, collision, navigation, generated
cast and articulated meshes. Check the ratio on the occupied streets,
both builds, oblique walls and obstructed spots. Measure the shoulder
cloth, both ends of each sole and the hand positions through a hold.
Compare the unmodified root, actual simulation and visible focus. Follow
an ordinary address and a departure, including release into walking,
and verify that changing viewing distance leaves no misplaced foot.

In the shared hidden, silent debug build start a clear Waning with the
fake backend, real case and private data. Discard a warm-up. Inspect a
street group, both approaches, the sole in profile, the same resident
after a spoken line and the return to standing or walking. Match each
image with the clock and resident record. Exclude obscured, blank,
mistimed and repeated frames.

## Reproducing the checks

The host test filter `wall_rest::` covers the built city, street counts,
propagated body meshes, activity priorities, a typed greeting and a real
local walk through to its new reservation. The simulation fixtures open
the installed case with the nine regular well keepers and ordinary work
assignments. Only the renderer's copy is cropped. The greeting test can
write a camera plan to an empty private temporary directory named by
`CATHEDRAL_6_EVIDENCE_DIR`. It exports no saved game.

Match `CATHEDRAL_DRIVE_RESIDENT_EVIDENCE=1` and
`CATHEDRAL_DRIVE_WALL_REST=1` readings by virtual time. Check visibility
in the image before counting anyone.

## Verification on 2026-12-19

`ambient-006-game-20261219-02` passed on `ad8f4de` (code `da75864`).
All eight cases and 140 targeted workspace regressions passed. The
manual release benchmark stayed ignored. Run 02 repeated both suites
after run 01's log parser missed results split over two lines.

- Of 399 spots, 306 had usable walls. These included 29 on plaster,
  66 under jetties and 40 needing a small sideways step. Collision
  rays at 0.35 and 1.32 m found the wall within 1 mm. The mesh checks
  on both body shapes found shoulder cloth and both ends of each sole
  within 1 mm of their surfaces. Head tracking kept the root fixed and
  the wrists crossed in front of the ribs.
- Of 38 people lingering in the opening, 29 had safe walls and 12 leaned
  (31.6%). The four sides had 4 of 12, 4 of 11, 4 of 12 and 0 of 3.
  All three on the last side lacked clearance. Reversing the cast
  order kept the same people.
- Both rounds kept all nine well keepers. Tests covered seats, stick,
  peg, wheel, lanterns, doors, signs, shutters, gestures, loads, offers,
  turning, the 4 m and 20 m limits, distance changes and a new world.

### Street review

The 40% service ran one hidden, silent debug build with the fake backend
and empty read-only save directories. Each clear Highmarket run waited
32 simulated seconds and for the city to come online, then discarded a
warm-up. Times are from the day 2 clock matched to each 1920 × 1080 view.

- At 07:16:03 the standard Dayspring town had zero extra residents
  (520 characters, 514 enrolled, no wall poses). Only the two Waning
  runs set `CATHEDRAL_EXTRA_NPCS=1000` (1,520 characters, 1,514 enrolled).
- In run 02 (480 seconds per day) `x00274` stepped back at 16:44:53
  and settled against the oblique stone workshop by 16:52:31.
  Head yaw changed from −0.61 to +0.67 radians on opposite approaches.
  The profile at 17:10:24 showed the lifted heel, toe down the wall
  and the other boot on the ground. In five views the pelvis stayed
  1.103 m from the root. Shoulder, heel, toe and planted sole readings
  were all within 0.021 mm of contact.
- Sustained attention directed “Good afternoon.” to `x00274`. At
  17:23:41 the arms were down and the shoe had left the wall. At
  17:28:48 both legs were straight and ordinary idle arms had resumed.
  All eight captures kept the same spot and simulation position
  `[145.875, 0.91, -392.125]`, zero speed and no pending waypoints.
  The host test also confirmed only the listener released the pose.

### The bend and the walk

The stone workshop was in deep shade and hid two neighbours in the
long view. `ambient-006-street-20261219-03` passed with the same
verified executable and 510 seconds per day.

- At 16:42:46 the bend showed `x00509` leaning with `x00742` standing
  behind. At 16:47:50 the shoulders rested against plaster between
  two windows, the sole against the stone plinth. The root stayed
  at `[141.125, 0.91, -402.125]` in both views.
- At 16:55:41 four idlers were visible down the open street. `x00323`
  leaned on the yard wall. `x00979`, `x00764` and `x00407` stood upright.
  The corner hid `x00969`. From the opposite end at 17:00:14 the head
  of `x00323` had turned from +0.97 to −1.11 radians. The boot held.
- `x00323` was braced at 17:23:34, walking at 2.1 m/s with arms free
  at 17:25:32 and standing at the next spot at 17:27:31. At 17:30:00
  the resident was turning back to the wall there. Only the walk
  changed z, from −358.375 to −356.375 m. The host test followed the
  departure at 51.00 s through 20 frames of 50 ms and checked ownership
  of `rp_named_bellfounders_1_e1_c2_s11`.
