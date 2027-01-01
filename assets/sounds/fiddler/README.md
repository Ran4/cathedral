# The learner over Crookneck Lane

What the fiddler in the open window plays, each take as one file, and what the lane answers. Compiled into the game by
`src/soundscape/fiddler/recording.rs`. They are in Git LFS: `git lfs pull --include="assets/sounds/fiddler/*"` (570 kB) before
building the game or running its tests `soundscape::fiddler`.

| File | Day | What is in it |
|---|---|---|
| `sharp.mp3` | 2 | Two bars. The leap to the high D goes too far, and the bow slips |
| `flat.mp3` | 4 | Two bars. The leap falls short, and the bow slips |
| `six_bars.mp3` | 6 | Six bars of eight |
| `sour_ending.mp3` | 8 | All eight, and the last note is too low |
| `clean.mp3` | 10 | All eight |
| `cat_sharp.mp3`, `cat_flat.mp3` | 2, 4 | A cat on the roof, from 4.0 s |
| `claps.mp3` | 10 | One pair of hands, four claps from 10.0 s |

All of them start with the first stroke of the bow, so they are started together. 48 kHz, mono, MP3 of variable rate
(`ffmpeg -ac 1 -codec:a libmp3lame -q:a 2`).

## Where they come from

Made on 2027-01-01 with ElevenLabs, model `eleven_text_to_sound_v3`, on the developer's own account. The service made 34 short
sounds: single strokes on a violin, a bow that slips, a cat, hands. A program cut 79 strokes out of them, brought each to its
pitch and put them together after the notes of `cathedral_music::Tune::OneMoreTurn`, with the small room and the echo of the
lane. The developer chose this one by ear out of four.

The raw sounds, the prompts, the table of every note and the program are in the project's files, not in the repository:
`/mnt/project-files/fiolspelaren-elevenlabs-delar.zip` (12 MB). The files here are its `ut/`.
