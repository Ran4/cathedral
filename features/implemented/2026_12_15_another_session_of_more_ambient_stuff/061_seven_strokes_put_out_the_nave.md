Status: Implemented and verified (2026-12-18)

# 61. Seven strokes put out the nave

*Rites and small superstitions* · S · Sound · [Article n61](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n61) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/061.webp)

At the Snuffing, extinguish the Lanthorn’s five chandeliers one per
stroke, starting by the west doors. Let an unseen snuffer knock on bronze.
Take the side lights on the sixth stroke and the spotlights on the seventh.

Leave one candle on the high altar. Dim the Rose with the night and
bring the lights back in reverse order at the Kindling.

## What goes dark

The west doors stand at positive Z. Keep the existing five hangers and
light positions. Give each a bronze hoop and pale tapers so that the
unlit crown still hangs in front of the next, burning one, as in the
sketch. Switch the visible flames and their light together. Leave one
wax pillar burning on the gold tabernacle, with its own small pool of
warm light. Nothing in this rite obstructs the floor or moves a door.
The congregation, routes and navigation are separate work in #66.

| Seconds from the office | Snuffing at 21:00 | Kindling at 05:00 |
|---|---|---|
| 0 | West crown, Z 56 | Oculus and altar spots |
| 3 | Crown at 32 | All ten side lights |
| 6 | Crown at 8 | Crown at −72 |
| 9 | Crown at −52 | Crown at −52 |
| 12 | Choir crown, Z −72 | Crown at 8 |
| 15 | All ten side lights | Crown at 32 |
| 18 | Oculus and altar spots | West crown, Z 56 |

Use the sim's three-second bell interval. The Kindling itself rings
twice. The lighters keep that pace for five more steps without adding
any bells. A change of clock speed during the rite must leave the
strokes already heard in place. Midnight continues the same night.
On startup or load, show the current lights immediately and silently.
Never queue missed sounds on a jump. Without the clock, keep the
cathedral's usual daytime lighting.

Keep the authored intensity, colour, range and individual shadow gates
of each light. Only the Rose follows the smooth day brightness. Read
its original emission as the daylight value and add the existing
lightning pulse independently. Let the glass return to the correct
strength for the hour as the flash fades. Keep the sun, moon, exposure,
ambient fill, coloured aisle glass and outdoor lights as they are.

## The unseen snuffer

On each live evening stroke, let one short metallic tap sound overhead,
following the crowns from the doors to the choir. The last two taps
serve the aisles and the altar. Use a single local sound, with a bright
attack and inharmonic bronze ringing that dies well before the next
stroke. It belongs inside the Lanthorn and ducks under conversation.
No new sim sound, percept, character or public peal. Morning is quiet.

## Checks

- Drive the built fixtures from a real world clock. Check every boundary
  in both directions, the night over midnight and the Watch, rate changes,
  missing time, skipped frames, and loading halfway through. Check the
  steady altar flame, individual shadow settings and unaffected lights.
- Check the Rose's material in daylight, twilight, darkness, a lightning
  flash and its recovery. Inspect the decoded tap and the spatial mix
  in memory, including placement, falloff, ducking and silent restarts.
- Use two short, private, muted 1× starts from Lamplight and the Watch
  on the integrated debug game. Discard the first capture of each.
  Compare the same west-to-choir view before, partway through and after
  each sequence. Inspect the surviving candle and the west Rose, using
  the recorded clock at each capture to identify the actual phase.

## Result

The five crowns share bronze hoops, wax tapers and flame meshes. Each
flame group switches with its point light. Two further switches control
the aisles and spots. The altar candle stays lit independently. The
Rose follows the clock under the existing lightning pulse. No changes
to doors, collision, routes, population or the number of office bells.

### Checks on de1a773

The 40% worker built the integrated game in
`ambient-066-064-061-075-20261218-02`. All 55 selected game tests
passed, including all nine under `nave::tests::`. The five scene tests
checked the actual fixtures at all 14 boundaries, midnight, the Watch,
a speed change, restart, load, rewind, shadow gates and the Rose's
recovery after lightning. Three simulator clock tests also passed.

The four sound tests traced all seven evening contacts to their positions
and checked silence at dawn, outside and on reload. They decoded the
26,460 mono samples at 22,050 Hz, checked the 90 ms lead-in, the attack
at 473, 1,257 and 2,611 Hz and the silent tail. In the 44,100 Hz stereo
memory mix, the distant attack measured 5–7% of the near level and the
speech-ducked attack 23–25%. Panning, gain recovery and final silence
passed without opening an output device.

### Visual review

Both hidden, muted runs used clear weather, the fake backend and a
432-second day at 1×. After discarding one warm-up per run, all 36
1920 × 1080 captures had distinct, nonblank centres. Both save directories
stayed empty. The table pairs the fixed west view with the recorded
game clock. The numbers count burning crowns, from the choir outwards.

| Evening frame | Day 2 | Lit | Morning frame | Day 3 | Lit |
|---|---|---:|---|---|---:|
| nave01 | 20:52:45 | 5 | nave00 | 04:54:56 | 0 |
| nave02 | 21:06:53 | 4 | nave01 | 05:09:07 | 0 |
| nave03 | 21:20:38 | 2 | nave02 | 05:23:14 | 1 |
| nave04 | 21:34:46 | 1 | nave03 | 05:36:27 | 2 |
| nave05 | 21:48:38 | 0 | nave04 | 05:50:44 | 4 |
| nave06 | 22:02:30 | 0 | nave05 | 06:04:49 | 5 |

Evening `nave03` shows the two choir crowns burning beyond three dark
ones as in the sketch. By `nave06`, 0.75 seconds after stroke seven,
the warm reflections on the side chapel and canopy had disappeared.
From `nave05` to `nave06`, peak red fell from 67 to 16 in a 9 × 9 patch
at (927, 739) on the canopy. It held at 191 out of 255 in the 7 × 7
patch at (927, 777) on the flame.
The lone flame is a tiny point from the doors, clear in the altar
close-ups at 23:43:34 and 04:49:06. The Rose dimmed from 20:13:42 to
23:56:26 and brightened from 04:35:58 to 08:09:31. Coloured aisle
glass and moonlight remain visible at night.

The camera sampled steps 1, 3, 4, 5 and 7 at dusk and 1, 3, 4, 6
and 7 at dawn. The scene tests distinguish the steps between captures.
