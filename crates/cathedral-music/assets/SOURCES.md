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
| `clap_*` | "One single person clapping their hands together on the beat of a slow song, eight separate single claps with a clear pause between each, bare hands, close, dry wooden room, no music, no voices, nobody else" (two people, prompt influence 0.3) |
| `applause_room` | "Twenty guests in a small wooden medieval tavern applauding after a song…" |
| `applause_square` | "Five people in a market square clapping…" |

The names of the takes say the note that came out, not always the one that was asked for. The rattle of the hurdy-gurdy
is its lowest drone without its low notes, let through at each jerk of the wheel.

## The songs

`takes/voices/` has ten songs without a band from ElevenLabs Music (`eleven_music_v2_5`, 15 credits a second), sung to the words of the lore.
The model makes a melody of its own. `scripts/music/voices.py` finds every syllable (wav2vec2) and moves its vowel to its beat and its pitch
with the vocoder WORLD, evens out how loud the syllables are, and writes `sung/TUNE.WHO.sung`, which is all that the game reads: the notes that were sung
to, and an mp3. Of 942 notes of the three who sing by themselves 904 are within a third of a semitone, and 1,127 of 1,176 of the guests. Most of the others are the very shortest. If a note is moved a test says so, and the
script has to be run again. It costs nothing, for the takes stay as they are.

All of them were asked for like this, with the range and the pace of the tune and with the words as lyrics: "Unaccompanied solo folk song, entirely a
cappella. … an old English boatmen's hauling song in D Dorian with a wide rising and falling melody that climbs to A4, C5 and D5, 120 beats per minute, one clear note
to each syllable, straight tone, crisp words. Solo voice only from first to last, dry close recording with no room sound." What stands for the dots is the voice:

| Takes | Who |
|---|---|
| `petronel_*` | "One young grown woman with a bright, strong, earthy tavern voice, singing high in her chest voice" (Rasmus heard `petronel_water_1` and said go on; the others are brought to its colour) |
| `gude` | "One grown woman of forty-five with a dark, husky, warm alto voice, singing the low harmony part" |
| `colm_*` | "One old man of sixty with a worn, warm, rough baritone voice, a street storyteller" |
| `guest_1` | "One big stout boatman of forty with a loud, rough, untrained bass-baritone voice, singing along heartily in a tavern" |
| `guest_2` | "One thin young man of twenty-five with a plain, nasal, untrained tenor voice, singing along cheerfully in a tavern" |

The model sings lower than it is asked to. For `petronel_three` and `colm_three` it took "at the very top of her range". The seven guests are
`guest_1` twice, `guest_2`, Colm, Gude twice and Petronel, with longer and shorter throats, a little late and a little off. Each has a file of their own, for
each is heard from where they sit: the first four from men, the others from women and children.
