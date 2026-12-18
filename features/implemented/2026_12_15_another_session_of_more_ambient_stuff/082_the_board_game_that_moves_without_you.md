Status: Implemented and verified (2026-12-18)

# 82. The board game that moves without you

*What yesterday left behind* · S · [Article n82](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n82) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/082.webp)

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

## Implementation and verification

`city::morris` draws the scratches on the existing flag and reuses 18 piece
entities. On departure it replays the score up to the latest bell. The
paving, navigation and save format are unchanged.

The shared 40% worker built `23f4b62` and captured the board in
`ambient-070-081-082-083-20261218-01`. A compile error in a #81 test
blocked that job's tests. After the test-only fix, the worker retained the
same game binary and images. All 29 game tests passed on `413f842` in
`ambient-070-081-082-083-20261218-02`, including all four
`city::morris::tests::` cases.

The tests replayed all 90 turns and checked 18 distinct positions, captures,
the three-day cycle, midnight, Watch and the 05:00 reset. Live piece poses
and visibility held at 14.999 m and 15 m, including the 9–12–15 diagonal,
and advanced at 15.001 m. Missed bells and a world load also passed. The
geometry check placed all 16 cuts and both piece shapes on one paving flag.

One hidden, silent run with the fake backend yielded seven distinct
1920 × 1080 frames after warm-up. All were inspected at the recorded
game times below. A separate colour check compared each point with its
surrounding stone in the five fixed close views. All 120 readings agreed
with the expected white, red and empty points.

| Day | Game time | View | Observation |
| --- | --- | --- | --- |
| 2 | 07:17:12 | `bollard` | The entire board lies beside the east Tallage bollard. |
| 2 | 07:18:04 | `dayspring` | Seven white pebbles, seven red chips and ten empty points. |
| 2 | 12:32:15 | `held` | All 24 points stayed the same across the noon bell while the player remained near. |
| 2 | 12:34:09 | `walked` | The player walked away along the Cut. |
| 2 | 12:36:19 | `back` | Still High Wick. White moved G7 to G4 and D6 to D5. Red moved B2 to B4. Only those six points changed. |
| 2 | 18:43:00 | `lamplight` | Five white against seven red. The red chips are faint in the deep shade. |
| 3 | 08:08:34 | `next_day` | A new game with crossing mills at A4 and F4. |

The walk demonstrates the change on return. The tests establish the exact
distance threshold and cover the positions outside these views.
