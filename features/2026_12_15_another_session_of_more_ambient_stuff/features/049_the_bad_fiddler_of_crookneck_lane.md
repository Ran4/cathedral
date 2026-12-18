Status: Code and tests ready (2026-12-18). Shared build and verification pending.

# 49. The bad fiddler of Crookneck Lane

*The city by ear* · S · Sound · [Article n49](../index.html#n49) · [Sketch](../sketches/049.webp)

At Lamplight let someone above Crookneck Lane practise the same eight
bars on a rebec, stumble at the same note and set the roof cat off.

After four days the fiddler gets past the note. After eight they play
the whole tune cleanly and someone across the lane applauds.

## What the player hears

Play *One More Turn*, an original eight-bar air in 6/8. The first bar returns in the
second half. The trouble is the leap from A up to high D at the start
of bar four. Keep the notes, metre and location recognisable as the bow
steadies. The day comes from the world clock, measured from the configured
opening day (Highmarket, day 2 in the shipped game). Missing an evening
doesn't hold the player back. No visit count, weekly reset or save data.

| Days elapsed | Shipped days | Take |
| --- | --- | --- |
| 0–1 | 2–3 | Overshoot the high D, scrape and stop. The roof cat joins in. |
| 2–3 | 4–5 | Steadier opening, still flat on that same D. The cat answers again. |
| 4–5 | 6–7 | Get past the leap and through bar six before giving up. |
| 6–7 | 8–9 | Reach the end with a sour note in the cadence. |
| 8 onward | 10 onward | Play all eight bars cleanly. After the last bow lifts, one neighbour claps. |

Use the upstairs window at (115, 6, −10) on the side of `omb_f0164`
and the existing Crookneck roof sound position for the cat. The applause
comes from the opposite frontage of `omb_f0156`. Give each source its
own spatial position, attenuation and the ordinary one-shot dialogue duck.
Keep this in the soundscape. No new actors, routes, visuals or sim cues.

## Timing and checks

- Three starts at 18:35, 19:25 and 20:15 in Lamplight. Allow three town
  minutes to receive the clock reading at high speed. Consume each start
  once, even outside the 36 m earshot. Don't play missed attempts on
  arrival or pile performances up during fast-forward. Discard the old
  performance on a world load.
- Synthesise and cache wordless mono PCM locally on demand. Time the
  cat against the broken note and the claps against the end of the actual
  music in audio samples, independently of world clock speed.
- Exercise the production scheduler with the shipped clock and navigation
  data. Decode the audio and measure the changing pitch and phrasing,
  false starts, cat contour, final cadence, handclaps and headroom.
  Mix the spatial sources into an in-memory stereo iterator and measure
  direction, distance, timing, dialogue duck and recovery. No output
  device, game process, images or save files.

## Verification handoff

Run `cargo test --workspace --locked soundscape::fiddler::tests::` in
the shared `cathedral-alibi-build` job. All six tests are device-free.

- `five_takes_clear_high_d_then_tune_the_cadence` and
  `cat_over_the_scrape_and_four_claps_after_the_release` reproduce and
  decode the seven 22,050 Hz sources. The scrape lasts to 4.20 s, the
  cat enters at 4.00 s, the last bow lifts at 9.60 s and clapping begins
  at 10.00 s.
- `three_starts_per_lamplight_and_two_days_per_take` and
  `late_arrival_fast_forward_and_world_replacement` cover the clock,
  caching, the ordinary cat timer, skipped starts, 60× speed and loads.
- `stereo_positions_and_falloff_on_crookneck_lane` and
  `stereo_dialogue_duck_and_recovery` read both channels of a 44,100 Hz
  Rodio mixer fed by the scheduled spatial players and Bevy's live
  one-shot gains.
