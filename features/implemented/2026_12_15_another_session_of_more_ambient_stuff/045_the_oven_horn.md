Status: Implemented and verified (2026-12-19)

# 45. The oven horn

*The city by ear* · S · Sound · [Article n45](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n45) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/045.webp)

Sound the common oven’s cow horn across the Wick Ward on baking days.
Give one long blast at 04:30 for people to bring their dough and two
short blasts at 06:30 when the loaves come out. Keep Bellday quiet.

## What the player hears

| Town time | Office | Call |
| --- | --- | --- |
| 04:30 | Watch | One rough, sustained 2.14 s note for the hot oven |
| 06:30 | Kindling | A 0.46 s blast, a 0.30 s breath and a 0.56 s blast |

Use the common oven's existing sound position at Ansel Quern's door,
node 3497 on edge 3 of `omb_i0363`. The current home for `danqn` is at
(−95.875, 324.875) in the Wick Ward. It already accounts for the city
shrink. Keep the horn at that door, 1.2 m up, even if Averil moves.
Give it 180 m of spatial carry. Keep the kneading, morning flour sack
and iron scrape at their existing 20 m and let the cocks and bells
keep their own turns.

- Use the oven's Watch and Kindling shift, including both market days
  and the existing explicit work override. No flour or active batch
  is required. Leave the half-door, seats, actors and routes alone.
- Observe forward crossings on the projected town clock. Allow a fast
  poll to step across a minute. Allow two 20 Hz polls, bounded to 1–3
  town minutes. Consume each call once even out of range.
  Never catch up on a missed morning, start with a call on first sight
  of the clock or repeat a call on pause or rewind. A world load stops
  the old horn and establishes a new starting reading.
- Synthesise the same cow horn locally for both calls. Let the pitch
  catch, waver and fall as the breath runs out. Keep the pair in one
  mono recording so its gap is independent of frame rate and clock speed.
  Like the oven scrape and the cocks, feed the generated clips directly
  into the soundscape's spatial one-shot mix. Cache each 22,050 Hz
  recording on first use. Speech and microphone use bring the horn down
  to 16% of its normal gain. No actor percepts, downloads or save state.

## Integrated audio verification

`ambient-005-007-012-045-game-20261219-08` on `b1b6acc` passed 22/22
host tests, including all 9 under `soundscape::oven::horn::tests::`,
and 139/139 regressions (6 oven, 2 oven door, 8 cockcrow).

From day 2 at 07:00, node 3497 gave both calls on days 3–6 and 8–9.
The horn stayed silent on Bellday and when work stopped or moved.
Both calls survived 72-second steps at 60×. Pauses, skips, clock gaps
and rewinds produced no repeats. Loading stopped the old horn.

All six readings in `horn-45.tsv` match `host.log` lines 876–890.
The decoded PCM repeated byte for byte. Note RMS excludes the first
50 ms and last 80 ms.

| Call | Sounding interval | Fundamental checked | Mono RMS |
| --- | --- | --- | --- |
| 04:30 | 0–2140 ms | 174 Hz | 0.4179 |
| 06:30 first | 0–460 ms | 177 Hz | 0.4118 |
| 06:30 second | 760–1320 ms | 172 Hz | 0.4152 |

Each note had two clear overtones and a falling release. At Wickmarket
(109.61 m), 50 ms stereo RMS at 60× was 0.012194 for the long note
and 0.011959, zero, 0.011996 across the pair. Both calls started at
180 m horizontally and vertically, neither at 180.1 m. The 180 m
level was 1.56% of that at 4 m. Channels swapped across the door.
Speech left 16.0% gain. It recovered to 89.7% after 1.10 s.

Horn and iron peaked together at 0.5320. The three local sounds kept
their 20 m settings, the Wool Gate cock kept its turn and a 06:30
work cue added one sack. Verification used a 44,100 Hz in-memory
mix without speaker playback, subjective listening or images.
