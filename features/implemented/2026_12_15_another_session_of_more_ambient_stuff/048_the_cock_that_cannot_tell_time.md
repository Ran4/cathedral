Status: Implemented and verified (2026-12-18)

# 48. The cock that cannot tell time

*The city by ear* · S · Sound · [Article n48](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n48) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/048.webp)

Just before the Kindling bell at 05:00, let the cocks in the five hen
yards crow one after another across the dark city.

Every night at 02:40 the cock near Malt Passage starts early. Follow
it with a shutter banging, a shoe landing, an offended cluck and silence.

## What the player hears

Use the five existing daylight hen sources, even while their beds are
silent. Give each bird a consistent voice. Alternate a low, drawn-out crow
with a higher, quicker one as the call crosses the city.

| Watch, game time | Hen yard index | Nearest cue for the listener |
| --- | --- | --- |
| 02:40 | 2 | Malt Passage, with the angry reply |
| 04:35–04:40 | 3 | Reed Cistern |
| 04:40–04:45 | 0 | Off the precinct, towards the Bellstand |
| 04:45–04:50 | 2 | Malt Passage again, this time in turn |
| 04:50–04:55 | 4 | Stone Gate |
| 04:55–05:00 | 1 | Wool Gate |

Hash the day and yard into the first two minutes of each five-minute
slot. This leaves at least three game minutes between calls and before
Kindling. Use the projected Watch, including Bellday, and consume each
turn once even if the player is out of earshot. Do not replay old calls
on joining late, skipping time or loading a different world. Use game
time for the calls and elapsed seconds for the reply, so the shoe always
lands after the shutter even if the clock speed changes.

At 60× a single 20 Hz poll can cross the whole of 02:40. Accept the
crossing on the next reading. In the compressed dawn, consume a turn
that would overlap an audible bird. Never start a new one at Kindling.

## Sound and scope

- Make three original mono PCM sources locally and cache them on demand.
  Give both crows distinct syllable lengths, pitch bends and a rough,
  sustained last note. In one timed answer, let the wooden shutter rattle,
  the duller heel and sole land, then cut off a short indignant cluck.
  Leave air between the three sounds and silence at the end.
- Let calls carry 250 m. Keep the answer closer, within 160 m of yard 2.
  Its daytime anchor is about 82 m from the baked Malt Passage navigation
  point. The whole exchange should be audible from there. Use the existing
  spatial one-shot mix and yield to speech and microphone use.
- Register a private scheduler in the audio chain. Leave the daytime
  hens, bells, shared sound catalogue, residents and world state alone.
  No routes, new actors, visuals, services, downloads or save data.

## Verification

The 40% worker completed `ambient-048-049-audio-20261218-01` on
`491e13f77f0d339aed5809f23b12b8eff6308dde` with exit code 0.
The locked offline workspace job ran the `cathedralbevy` test binary
once. All 68 named tests passed in 5.19 s, including the eight under
`soundscape::cockcrow::tests::`. None were ignored. The game stayed
closed. No output device or save data was used.

### The two crows and the reply

- `two_decoded_crows_have_four_syllables_and_a_long_falling_note`
  decoded both original 22,050 Hz mono sources. It checked the four
  syllables, their pitches and overtones, the falling final note, the
  gaps, headroom and repeatable samples.
- `decoded_reply_has_a_wooden_rattle_a_duller_shoe_and_one_cut_off_cluck`
  decoded the third source. The shutter and latch, heel and sole, and
  short cluck each had their own resonances and pauses.

### Clock and yards

`each_watch_reaches_all_five_hen_yards_once_before_kindling_across_midnight`
used the shipped day 2 Dayspring clock and checked each player against
the corresponding daytime hen emitter. The early call came at 02:40 on
both days. The table shows when each call was first detected, with
readings every six seconds on the town clock. Day 7 is Bellday.

| Day | Reed Cistern | Bellstand | Malt Passage | Stone Gate | Wool Gate |
| --- | --- | --- | --- | --- | --- |
| 6 | 04:36:42 | 04:40:48 | 04:46:42 | 04:51:30 | 04:55:18 |
| 7 | 04:36:30 | 04:40:12 | 04:46:36 | 04:52:00 | 04:56:36 |

- `late_join_load_and_clock_gaps_do_not_replay_a_crow_or_leave_a_reply`
  checked missed turns and cancellation of an outstanding answer on load.
- `range_is_three_dimensional_and_turning_up_the_clock_does_not_rush_the_reply`
  checked the inclusive 250 m and 160 m limits and the cutoffs 0.1 m
  farther out. The reply still started 2.20 s after the cock at 60×.
- `at_sixty_times_speed_a_single_poll_can_cross_the_entire_wrong_minute`
  crossed 02:40 in one poll, kept the exchange in order and suppressed
  overlapping calls. Nothing carried over into Kindling.

### Listening at Malt Passage

`malt_passage_navigation_point_hears_crow_shutter_shoe_cluck_then_silence`
placed the listener at navigation node 548, (170.125, 0.91, 118.125),
**81.63 m** from hen yard 2 at (148.625, 1.0, 39.375). Both scheduled
players fed one 44,100 Hz stereo mixer in memory. Each reading is the
length of the left and right RMS pair for a 50 ms block. The test also
checked silence between sounds and after the cluck.

| Sound | Block start after 02:40 call | Stereo RMS |
| --- | --- | --- |
| Cock | 1.20 s | 0.039199434 |
| Shutter | 2.35 s | 0.014893407 |
| Shoe | 2.95 s | 0.012242536 |
| Cluck | 3.45 s | 0.016868949 |

`spatial_mix_pans_attenuates_and_ducks_both_players_then_recovers`
found that the left and right levels swapped when the listener crossed
the yard. At 155 m the crow measured about
4.1% of its level at 4 m and the reply about 1.7%. Sustained speech
reduced both to 16%. After a short interruption the level recovered
to within 1% of the reference by the shutter.
