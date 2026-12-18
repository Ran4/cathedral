Status: Implemented and verified (2026-12-18)

# 40. The bold pigeon of the Bellstand

*Animals and green things* · S · [Article n40](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n40) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/040.webp)

Let two dozen pigeons peck at the paving around the Bellstand and the
Gradine. They part around walking feet. Run at them and they take flight
with a clatter, circle once and settle behind the runner.

One pigeon with a bad foot stays on the ground. It walks up to the nearest
hand holding bread, whether yours or one of the four children’s.

## Encounter

- Split the two dozen between the Bellstand and the Gradine, twelve on
  each. Put the Bellstand flock by the Harne Road end of the crier’s
  platform near (24.5, −177), clear of Bellfoot. Use the open centre of the
  Gradine near (0, 129). Set their toes on the actual flags or cobbles.
  Keep to Dayspring, High Wick and Waning, from 07:00 until 18:00.
- Vary the grey mantles, dark double wing bars, head bobs, short walks
  and pecks. The one bold bird at the Bellstand has a blue mantle, a
  green throat, a little crest and a curled red foot. Give it an uneven
  step and a raised head when it reaches the hand. It never takes off.
- A walker within 1.2 m parts the birds on either side. Use actual
  grounded movement, including the distance covered between frames.
  Walking at 8 m/s, flying, teleporting and a held key against a wall
  must not cause a flush. Running into the group at 12 m/s lifts the
  whole local flock except the bold bird. Vary takeoff and wing strokes,
  bank through one circuit, then fan out and land behind the runner on
  clear paving. Resume pecking where they land. Allow a new flush on a
  later pass.
- Play the existing `snd_242_gradine_pigeon_flush` once at the rising
  flock through the spatial soundscape, with its normal speech ducking.
  The turn, descent, walking and the bird left behind are silent.
- Follow the nearest visible loaf on this patch. Read the actual world
  grip of a carried or offered prop, including the four children’s scaled
  hands. The first-person player has no rendered hand. Read their selected
  open stack or standing offer at the live player position. Ignore bread
  on boards, in pockets, in transit or hidden with its owner. Never assign
  a child a route, move a hand, exchange a loaf or write simulation state.
- Keep each flock in a reusable, culled mesh batch. Reset the encounter
  on load. Leave other birds, lanterns and the humming cue alone.

## Result

`71ad79e` adds two reusable flocks, one grounded bread seeker, the
spatial wingbeat and timed drive chords. The 40% worker built the
integrated `91454d2` in `ambient-040-046-053-055-20261218-01`.
All 86 selected game tests passed, including all nine for #40.

- Tests traced 11 and 12 fliers over the shipped navigation surface.
  In three directions per square each made one turn and landed behind
  the runner. Tests also covered hours, culling, geometry and rearming.
- Bread was checked in tests only. The real town and the grips of
  Segwin Rook, Ib Quern, Tib Sedge and Tib Thorn covered nearest loaf,
  hidden hands, offers, transfer, player selection and pockets. Only
  rendered poses moved near the bird. Routes stayed intact.
- Offline decoding and mixing verified the shipped MP3, one source
  at takeoff, 24 m range and gain from 0.62 to 0.11–0.15 after 300 ms
  of speech, then 0.53–0.58 after 1.1 s of recovery.

I inspected all 12 distinct 1920 × 1080 frames from `40-squares` after
warm-up. The hidden, silent run used the fake backend and masked saves.
All checks passed in clear weather on day 2 at 1×.

At both sites `hold-sim KeyW 0.30` parted birds at 8.00 m/s without
flight. From the same start `hold-sim ShiftLeft+KeyW 0.34` triggered
one flush. Speeds are from the controller. WALK covers both gaits.

- Bellstand had twelve at 12:15:26, still grounded at 12:15:50.
  The flock rose at 12.00 m/s. The close view caught a wing at the
  edge. At 12:17:56 the birds banked above the lone blue bird.
  They came down around it at 12:18:49. At 12:20:12 I counted twelve
  on the paving again.
- Gradine had twelve at 12:20:53, walking aside at 12:21:17. They
  flushed at 10.13 m/s during acceleration. Barred wings filled the
  view at 12:22:56. Only shadows crossed the flags beneath them at
  12:23:24 and 12:23:54. All twelve were down at 12:25:20.
