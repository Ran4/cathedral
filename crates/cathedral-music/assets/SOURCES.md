# Where the sounds of the instruments come from

Rasmus asked for it on 2027-01-01: every note and every stroke is made with ElevenLabs, by the model
`eleven_text_to_sound_v3`, and the code puts them together after the notes of the tunes. `takes/` has the files as the
service gave them (mp3, 44.1 kHz, in Git LFS). `scripts/music/takes.py` measures them, cuts them, brings them to one
strength and writes the packs, `*.notes`, which are all that the game reads. The packs are not in Git LFS, so that the
crate can be built and tested without fetching anything.

Asked for a scale or for several notes the model glides or plays one of them only. Asked for **one single note that is
named** it gives one steady note, most often that one within a third of a semitone, and now and then another or the same
in another octave. What it is off is measured and taken away.

| Takes | What was asked for (prompt influence 0.7) |
|---|---|
| `fiddle_*` | "One single smooth bow stroke on a medieval fiddle with gut strings, experienced player, one steady note, no melody. Note E4. Close-mic, completely dry" |
| `fiddle_high` | "Beginner violin student practising a slow scale on the high E string, from C5 up to G5 and down, one short separate scratchy bow stroke per note, pauses between notes, close-mic, completely dry" (from the fiddler over Crookneck Lane; no other wording gave high notes) |
| `pipe_*` | "One single steady note on a small wooden whistle flute, straight tone, no melody, no glide. Note D5. Close-mic, completely dry" |
| `wheel_*` | "One single long held note on the melody string of a hurdy-gurdy, steady turning wheel, no drone, no melody. Note A4. Close-mic, completely dry" |
| `drone_*` | "One single long low held note on one drone string of a hurdy-gurdy, steady turning wheel, no melody, no rhythm. Note E2. Close-mic, completely dry" |
| `gittern_*` | "One single plucked note on a small lute with gut strings, then silence. Note D4. Close-mic, completely dry" |
| `tabor_*` | "One single strong stroke with a wooden stick on a small medieval tabor drum…", "One single soft tap with a wooden stick on a small medieval tabor drum…" |
| `timbrel_*` | Single taps on a small medieval tambourine with a few brass jingles |
| `claps_*` | "About ten people clapping their hands together in time to a song…" |
| `applause_room` | "Twenty guests in a small wooden medieval tavern applauding after a song…" |
| `applause_square` | "Five people in a market square clapping…" |

The names of the takes say the note that came out, not always the one that was asked for. The rattle of the hurdy-gurdy
is its lowest drone without its low notes, let through at each jerk of the wheel.
