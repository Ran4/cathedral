Status: Implemented and verified (2026-12-18)

# 26. The oven opens in the dark

*Work you can watch* · S · Animation · [Article n26](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n26) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/026.webp)

Give Ansel Quern’s common oven near the Wool Gate a half-door and a dim glow.
From the Watch until Dayspring, the iron door scrapes open. For five seconds,
orange light falls on the cobbles and outlines Averil when she is at the door.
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

## Verification plan

- Run the filter `oven::tests::` through `cathedral-alibi-build`.
  Exercise the shipped building, home, work site and bake job, the
  Watch/Kindling boundary, Dayspring shutoff, Bellday, explicit work
  override, reload, cadence and one scrape per opening. Check the
  generated waveform and spatial mix offline with no audio device.
- In the integrated debug build use a private, hidden, muted fake-backend
  drive. Discard a warm-up frame before the Watch on day 2.
  Face the doorstep from (−92.65, 0.98, 327.10) at yaw 59.5°. Compare the same
  lane view with the fire banked, open and banked again, including spill
  on the paving, and inspect the half-door and arch from
  (−94.70, 1.04, 323.82) at yaw 115.9°. Check
  the cold door after Dayspring. Record clock and image evidence, reject
  black or duplicate captures and keep the player's saves untouched.

## Result

`src/city/oven.rs` and `src/soundscape/oven.rs` share one fire. The iron
door, orange light and one scrape per opening within 20 m work without
a bake job. Only the loaves require it. Averil’s routine is unchanged.

- `ambient-026-027-20261218-03` ran `cargo test --workspace` on
  `fae5729` at 40% CPU. 2,219 passed, 44 ignored, 0 failed. All 80
  required tests passed, including all eight oven tests. PCM, spatial
  range and speech ducking were checked offline.
- The first drive missed the opening during warm-up.
  `ambient-021-026-030-20261218-02` reused the first build (`3d6236f`)
  and warmed up during Snuffing. Without bread at 03:25, 03:51 and 04:15,
  mean 8-bit red at the mouth (888, 446, 70 × 50) rose and fell from
  0 → 249.4 → 0. On the cobbles (870, 840, 260 × 100) it went from
  0 → 14.4 → 0. The oven was cold at 07:53.
- Job 03 placed only Bertran at his counter with four sacks of flour in
  a private world. Averil bought all four for 20 sparks and stood at
  (−95.88, 324.88) at 02:00. Four `bake_loaves` jobs each consumed one
  sack and produced five loaves.
- In the matching drive, `route` shows Averil carrying flour at 16:58.
  On day 3, `ready` shows her by the banked fire at 03:10. She moved
  away during the first opening. `batch` shows the loaves at 03:21.
  At 04:04, `close` shows Averil’s profile outlined in orange beside
  the open oven and her shadow on the paving. All eight captures were
  distinct at 1920 × 1080. The hidden, muted fake-backend drives left
  private save directories empty.

### Ordinary supply

`ambient-026-20261218-04` traced day 2 at 07:00 to day 3 at 07:00.
Bertran bought three measures of grain but passed the Wool Gate at
2.10 m/s. Milling requires stopping within 6 m. Averil’s flour errand
expired at Lamplight. `ambient-026-20261218-05` extended the same start
through day 4 at 07:00. On the second afternoon Bertran stayed outside
the work radius during Waning. Averil reached the door both mornings,
but neither day yielded flour, a flour sale or a bake. The oven still
opens without visible loaves. The economy was left unchanged.
