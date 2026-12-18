Status: Code and focused tests ready (2026-12-18). Shared build, test run and visual review pending.

# 61. Seven strokes put out the nave

*Rites and small superstitions* · S · [Article n61](../index.html#n61) · [Sketch](../sketches/061.webp)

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

The filter `nave::tests::` selects five scene and clock tests and four
sound tests. The audio checks decode the actual clip and run the spatial
player through a memory mixer. No output device is involved.

For the two visual checks use a clear 432-second day. Start on day 2 at
18:00 and day 3 at 02:00. In each run the first change falls 54 seconds
after the start, the last at 72 seconds. Check the west view against the
sketch on the third or fourth step. Compare the same side chapel, altar
and Rose before and after the rite.
