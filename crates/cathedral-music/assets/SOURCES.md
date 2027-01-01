# Where the bow strokes come from

`scripts/music/strokes.py` cuts both files out of free recordings, and says what is in them. The pages were read on 2027-01-01.

| File | Who plays | Source | Licence, in its own words |
|---|---|---|---|
| `learner.strokes` | A beginner on a quarter-size violin | BigSoundBank 1559 to 1562, [Violin exercise, beginner](https://bigsoundbank.com/violin-exercise-beginner-1-s1561.html), by Joseph Sardin | "CC0 (public domain): Free and royalty-free" |
| `fiddler.strokes` | A trained violinist, in a room without an echo | University of Iowa [Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html), violin 2012 | "may be downloaded and used for any projects, without restrictions" |

They are not in Git LFS, so that the crate can be built and tested without fetching anything.
