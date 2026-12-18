Status: Code and tests ready (2026-12-18). Shared build and verification pending.

# 46. This week’s tune

*The city by ear* · S · Sound · [Article n46](../index.html#n46) · [Sketch](../sketches/046.webp)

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

## Verification handoff

Run `cargo test --workspace --locked soundscape::weekly_tune::tests::`
in the shared `cathedral-alibi-build` job. The six tests use the baked
navigation points and Bevy’s body scheduler. The stereo test feeds a real
spatial player into Rodio’s in-memory mixer at 44,100 Hz and reads both
channels while the production one-shot system controls the sink. Rodio is
the version already locked for Bevy, exposed directly for tests only.
All six 22,050 Hz source clips are generated in memory. There are no new
LFS objects to upload.
