Status: Code and eight tests ready (2026-12-17). Shared build, test run and visual verification pending.

# 26. The oven opens in the dark

*Work you can watch* · S · [Article n26](../index.html#n26) · [Sketch](../sketches/026.webp)

Give Ansel Quern’s common oven near the Wool Gate a half-door and a dim glow.
From the Watch until Dayspring, an iron scrape and five seconds of brighter
orange light reveal Averil and the cobbles at irregular 30–60 second intervals.
Place the kneading sound at the same door on `omb_i0363`.

## Behaviour

- Replace just the full-height leaf in the existing opening on edge 3 of
  `omb_i0363`. Keep the sill, lintel and collision footprint. Above a shut
  planked half-door, give the room depth, an arched brick mouth and an iron
  oven door. Leave the top of the street door open. A low ember glow in the
  recess should be visible before the iron moves. The lane here is bare
  yard ground, so a small apron of setts meets the threshold.
- Use the same working mornings as the existing kneading and flour sack
  (Watch 02:00 through Kindling, ending at Dayspring 07:00, with the
  existing Bellday rest). Honour explicit baking activity when supplied.
  Keep the fire cold without a clock. Cancel the opening on leaving the
  shift or replacing the world.
- After 10 s of warming up, open for five unpaused seconds at a time.
  Leave 30–55 s shut (35–60 s between openings) independent of bell speed. Let the
  oven mouth and a single local orange point light rise and fall together.
  A single nearby iron scrape marks each opening. No extra actor sounds or
  percepts. Return to the dim recess between openings.
- The shared work site is Ansel's door node 3497, at (−95.875, 324.875).
  The kneading loop and flour sack moved about 26 m to this door and
  share it with the scrape. Keep the existing work override,
  distance falloff and speech ducking.
- Averil is the real `davqn` on her existing round. Show a batch inside
  only while her `bake_loaves` job is present during the shift. The
  common oven can warm even on a fresh start with no flour. Do not move
  or duplicate the baker, create items, change her route, the market,
  stock or the queue, or change simulation or save data.

## Verification

- Run the filter `oven::tests::` through `cathedral-alibi-build`.
  Exercise the shipped building, home, work site and bake job, the
  Watch/Kindling boundary, Dayspring shutoff, Bellday, explicit work
  override, reload, cadence and one scrape per opening. Check the
  generated waveform and spatial mix offline with no audio device.
- In the integrated debug build use a private, hidden, muted fake-backend
  drive on day 2 at the Watch, with a 180 s day. Discard a warm-up frame.
  Face the doorstep from (−92.65, 0.98, 327.10) at yaw 59.5°. Compare the same
  lane view with the fire banked, open and banked again, including spill
  on the paving, and inspect the half-door and arch from
  (−94.70, 1.04, 323.82) at yaw 115.9°. Check
  the cold door after Dayspring. Record clock and image evidence, reject
  black or duplicate captures and keep the player's saves untouched.
