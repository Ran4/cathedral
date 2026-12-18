Status: Implemented and verified (2026-12-18)

# 46. This week’s tune

*The city by ear* · S · Sound · [Article n46](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n46) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/046.webp)

Let a wordless tune spread a ward a day. On Bellday someone in the Reed
Ward hums it. On Second a porter at the Tallage knows it, and by Highmarket
so does a chandler. Let it reach the Bellstand by the end of the week.

Hear the tune occasionally from people standing nearby, in different
voices. Leave Cinder Row out of its travels.

## What the player hears

The same short phrase turns up in **one ward each day**. The first three
stops and the last follow n46. Take the intervening streets through the
cloth halls and Coswald’s Yard, then past the Lanthorn on the way east.

| Day | Ward | Listen near |
| --- | --- | --- |
| Bellday | Reed | Maren’s Green |
| Second | Weigh | The Tallage |
| Highmarket | Wick | The Wickmarket chandlers |
| Fourth | Cloth | Draper’s Reach |
| Fifth | Wallwright | Coswald’s Yard |
| Lowmarket | Fabric | Ford Well |
| Seventh | Bell and Sluice | The Bellstand |

Use the singer’s current position and the scaled ward bounds from
`scripts/bake_places.py`. Resolve overlaps by nearest centre, including
Cinder in the comparison so its streets stay quiet. Outside the bounds
there is no singer. Only start a phrase from Dayspring through Lamplight
(07:00–21:00, end excluded), once the world clock has reported.

Each Bellday brings another of three original tunes. Keep the tune’s
intervals and rhythm recognizable across a low and a high humming voice.
Give the notes soft attacks, linked pitch slides, a breath and a trailing
release. Synthesise six short mono PCM clips locally as needed and reuse
them. No recorded words, external services or asset downloads.

## Playback and checks

- The body sound scan picks the nearest standing person within 10 m in
  3D. Give them 2–6 seconds. Walking away cancels the wait. Allow 90–150
  real seconds before picking anyone again, 240–330 for that same singer.
  Keep the shared 12-second gap between hums, coughs and yawns.
- Emit one spatial phrase at the person’s head. Yield to conversation
  through the existing one-shot mix. Keep this entirely in presentation.
  No new residents, jobs, routes, sim messages, save data or pigeon cues.
- In deterministic tests, check all seven stops against shipped locations,
  Cinder and overlaps, silent hours, the week rollover, close and distant
  bodies, motion and cooldowns. Decode the actual sources, check pitch
  contours, voice colour and headroom, and mix samples through a dialogue
  duck and recovery without opening any sound device. No screenshots.

## Result

The 40% worker completed `ambient-046-audio-20261218-01` on
`5316fca20791b78a6195c0549c53de76aa6481de` with exit code 0.
The locked offline workspace run selected the `cathedralbevy` binary and
`soundscape::weekly_tune::tests::`. All six named tests passed in 0.60 s,
with none ignored. The game stayed closed and no audio device was opened.
All six clips are generated in memory and need no LFS objects.

- `six_decoded_hums_carry_the_notes_breath_and_two_voice_colours`
  decoded all six 22,050 Hz mono sources and checked each note, the
  110 ms breath, attacks, releases, level and second harmonic.
- `seven_shipped_stops_share_a_tune_until_bellday_and_cinder_stays_quiet`
  checked the seven baked places and the three-week cycle, including
  the pitch of each new week's first cached phrase.
- `only_the_singers_ward_and_the_four_daylight_offices_can_start_a_hum`
  checked every office and the two sides of the Cinder and Wick boundary.
- `walking_leaving_earshot_or_changing_day_cancels_the_wait` checked
  motion, the missing clock, day changes and the 10 m limit in 3D.
- `a_cough_holds_the_floor_then_two_neighbours_take_turns_on_long_cooldowns`
  exercised the body scheduler at normal and accelerated city time.
  The cough reserved 12 seconds, then two voices took turns and the first
  voice reused its clip.
- `offline_stereo_mix_pans_falls_with_distance_and_ducks_then_recovers`
  read 50 ms blocks from a 44,100 Hz Rodio stereo mixer while the game's
  one-shot system controlled the spatial sink. Changing sides swapped
  channels. At 9 m the measured level was 4.5–8.5% of the 1 m level.
  Conversation took the level down to 6–12% before it recovered above 85%.
