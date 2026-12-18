Status: Implemented and verified (2026-12-18)

# 49. The bad fiddler of Crookneck Lane

*The city by ear* · S · Sound · [Article n49](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n49) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/049.webp)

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

## Result and audio verification

The module synthesises five takes, the cat and applause locally. The two
reply tracks have timed rests. The ordinary roof timer yields for 12 s.

The 40% worker completed `ambient-048-049-audio-20261218-01` on
`491e13f77f0d339aed5809f23b12b8eff6308dde` with exit code 0.
All 68 exact names passed once, none ignored. The manifest and log agree
on 4/4 in `49` and 2/2 in `49-mix`.

All seven scheduled WAVs reproduced byte for byte. Tests decoded their
22,050 Hz mono PCM. The log confirms bounds, without individual readings.

- `five_takes_clear_high_d_then_tune_the_cadence` measured 628–691 Hz
  then 537–570 Hz on the failed leap. Day 6 reached 576–599 Hz and
  lasted 7.20 s. The final note moved from within 4 Hz of 277 Hz to
  within 4 Hz of 294 Hz. All eight clean downbeats matched.
- `cat_over_the_scrape_and_four_claps_after_the_release` found the cat
  at 4.00 s over the scrape ending at 4.20 s. The call fell from above
  655 Hz to below 465 Hz. Four separate claps exceeded 0.075 RMS each,
  starting at 10.00 s after the 9.60 s tune.
- `three_starts_per_lamplight_and_two_days_per_take` checked 33 starts
  across eleven evenings, seven cached sources and no double cat call.
- `late_arrival_fast_forward_and_world_replacement` checked a missing
  clock, a listener 37 m overhead, skipped starts, a busy mix, cancellation
  on load and no overlap at 60×.
- `stereo_positions_and_falloff_on_crookneck_lane` found the replies
  panned opposite the bow at the baked lane point (114.125, 0.91, −9.125).
  At (133, 0.91, 7) the bow fell to 1.5–6% and the first clap below 22%.
- `stereo_dialogue_duck_and_recovery` measured 9–14% of normal level
  under speech, above 85% by 2.30 s and within 1% at the first clap.

Both stereo tests used 50 ms blocks from a 44,100 Hz in-memory Rodio
mix with live one-shot gains. No playback, game start, images or saves.
