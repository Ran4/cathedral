Status: Code and four focused tests ready (2026-12-18). Waiting for the
shared capped build, test run and visual review on develop.

# 82. The board game that moves without you

*What yesterday left behind* · S · [Article n82](../index.html#n82) · [Sketch](../sketches/082.webp)

Scratch a nine men’s morris board into a flag beside the east bollard
where the Cut leaves the Tallage. Use white pebbles and chips of red
tile for the pieces.

Let the position advance between bells while the player is more than
15 metres away. White is losing by Lamplight. Start a new game in
the morning.

## The stone and the game

The east bollard at the Tallage end of the middle reach stands at
(-208.50, 22.40) in XZ. Put the centre at (-208.08, 22.86), on the first strip
behind it. The outer square is 42 cm across. Fit the corners and the pieces
inside one flag of the existing paving texture. Three fine, uneven square cuts
meet four short cross-strokes at the side midpoints. Leave the centre open.
Rounded chalk-white pebbles and angular pieces of broken red tile sit on the
24 points. Keep the scene unattended. Add no floor, collider, nav data,
interaction prompt, actor or save field.

Write three alternating scores from an empty board, white first. Each side
places nine men, then slides along a single line to an adjacent empty point.
A newly closed mill takes one opposing man, sparing mills while other targets
exist. Show the positions after turns 15, 18, 21, 24, 27 and 30. Three different
men move from Dayspring to High Wick. By Lamplight white has fewer men in
every game. The player observes the games and never has to take a turn.

| Bell | Position |
| --- | --- |
| Kindling 05:00 | 1, new game in progress |
| Dayspring 07:00 | 2, all men played |
| High Wick 12:00 | 3 |
| Waning 15:00 | 4 |
| Lamplight 18:00 | 5, white behind |
| Snuffing 21:00 | 6, held across midnight and Watch until 05:00 |

Use the live world clock, cycling games every three days. On first valid
time or world replacement, show that world's position. After that, hold it
while the player is within 15 m of the centre in XZ, including exactly 15 m
and even when facing away. On leaving, take the current position in one step
even if several bells passed. Returning within the same office preserves it.

## Acceptance

* Replay all three scores against the board graph. Check captures, legal
  moves, six distinct playable pictures per day and white's evening deficit.
* Check the drawn board against the real raised margin and bollard. Exercise
  live piece transforms and visibility over the 15 m boundary, a missed bell,
  overnight, a load and a three-day cycle.
* In the shared hidden build, frame the bollard and flag together. Compare a
  fixed close view before and after a bell while staying near, then again at
  the same office after going beyond 15 m and returning. Check shot clocks
  and individual occupied points, then compare dusk and the next morning.

The test filter is `city::morris::tests::`. On the default day 2 opening,
the Dayspring and watched High Wick pictures should match. After the walk,
look for white G7 to G4 and D6 to D5, and red B2 to B4. At Lamplight the
count is five white to seven red. At Dayspring on day 3, look for the
crossing mills at A4 and F4.
