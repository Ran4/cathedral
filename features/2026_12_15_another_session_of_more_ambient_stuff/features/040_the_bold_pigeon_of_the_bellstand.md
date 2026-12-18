Status: In progress (2026-12-18). Code, nine focused tests and a private drive are ready. The shared build, test run and visual verification are pending.

# 40. The bold pigeon of the Bellstand

*Animals and green things* · S · [Article n40](../index.html#n40) · [Sketch](../sketches/040.webp)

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

## Verification plan

- Check the real day offices and the clear ground at both sites. Cover
  slow approach, fast crossings at a long frame interval, no false
  launches, one circuit and a landing behind the runner. Check one
  spatial sound per takeoff and the mix under speech without an audio
  device. Exercise both flocks and their rendered geometry.
- Use the shipped town and its ordinary hand reconciliation to check
  Segwin Rook, Ib Quern, Tib Sedge and Tib Thorn. Exercise showing,
  pocketing, offering, losing and changing the nearest loaf. Keep the
  full cast for any route simulation, with the original well keepers.
- Run the `pigeon` filter plus the soundscape asset and manifest checks.
  The flight test follows the birds over the shipped navigation surface.
  The audio test decodes the shipped MP3 and measures its gain through
  speech onset and release without opening a device.
- Use one silent hidden drive at High Wick on day 2, with saves masked.
  After the warm-up, start 3.4 m south of each flock, face north and
  leave flight mode. Use `hold-sim KeyW 0.30`, return to the start, then
  use `hold-sim ShiftLeft+KeyW 0.34`. Both go through normal controller
  input with the same virtual clock as movement. Record six views at
  each site, from rest and walking through takeoff, turn and landing.
  Compare the lone bird on the flags at the Bellstand with the empty
  patch on the Gradine. Check the actual clocks, movement and distinct
  lit 1920 × 1080 frames.
