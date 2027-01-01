Status: Implemented and verified (2026-12-19)

# 74. The thin ox puppet booth

*Small dramas, no quests* · M · [Article n74](index.html#n74) · [Sketch](sketches/074.webp)

On Highmarket, from High Wick through the Waning, set up a narrow
striped booth where the West Approach meets the Wickmarket.

Let a boatman and a fat butcher fight over a very thin ox. Give each
blow a wooden clack. When a grey Custody coat passes, drop both
puppets out of sight until the coast is clear.

## On the paving

The WEST APPROACH runs down X −17.5 between Z 294 and 248.5. Its
seven-metre ribbon meets the west edge of the market at about Z 273.2.
Stand the booth at (−22.45, 271.25), looking across the road towards
+X, clear of the cartway, the turn to Wick North and the two nearby
stalls. Keep its temporary barrier with the show. Leave the permanent
street graph, the cistern and the central bread and provisions pitches
alone. Open on the city's Highmarket at High Wick (12:00), play across
the Waning bell and pack up at Lamplight (18:00). Wait for a real clock.

Follow the sketch's red and linen stripes, scalloped valance, peaked
roof, pale backing and dark sill. At eye level the blue boatman's oar
and the pot-bellied butcher's cleaver meet above a narrow ribbed ox
with four spindly legs, horns and a pale muzzle. Give the men separate
wind-ups, lunges and recoils. The ox jumps at the blows. Vary the
spacing of the blows, leave a beat for laughter, then repeat. Run
the action in elapsed seconds so a faster town clock still gives
one wooden clack per visible contact.

## A coat goes by

Use the actual street positions of Idonea Crake (`a7pcr`), Tilman Rue
(`ar5tl`) and Sible Mott (`az2sm`). At the approach of any one, cut
the sound and pull both men and their tools below the sill. The ox
stays up alone. Wait for the last coat to clear the pitch before
raising the pair and starting a new exchange. A load or a closed
market must leave no queued blows or lingering laughter.

Rue ordinarily works at the Tallage. With a noon departure he came
no closer than 272.54 m to the booth. On Highmarket only,
he now goes home for dinner at High Wick and sets off for market at
the Waning. He turns onto the West Approach by the Chain Bridge and
walks past the booth. His other days, sleep, speed and needs are
unchanged. Guard orders, shelter and conversations still take priority.
The other two clerks keep their rounds.

In the city that climbs, the way to market comes down the great stair
and ends short of the booth, so nobody ever came near it. Since
2027-01-01 Rue there first walks the West Approach to its end and goes
back to the market at half past five. Rue passes the booth at 17:00 and
at 17:34, 4 m from it. This was tried in the simulation, not seen in the
game.

## Performance

The booth and each of the five moving pieces use one painted mesh.
An 8.4 s exchange starts with a reed squeak at 0.55 s. The oar leads
at 1.40 s, the cleaver at 3.20 and 4.60 s, the oar at 5.55 s. A
three-breath laugh starts at 6.15 s. Each clack and its visible
contact use the same beat. The three mono sounds originate at the
playing board, carry 16 m and follow the existing speech gain.

At 7 m a coat silences the booth and the men drop in 0.24 s. The
pair stays hidden until every coat has been beyond 8 m for 0.65 s.
They rise in 0.53 s. The first new sound is the squeak.

## Verification

The 40% worker passed all 33 simulation cases in
`ambient-091-074-099-all-20261218-02` at `0b972e9`. The game build
there stopped on a type error in #91. After that fix,
`ambient-091-074-099-game-20261218-03` at `e53345c` confirmed the
unchanged simulation inputs and exports, passed all 34 game tests and
built the debug game. The two route tests and eight game tests for
this booth all passed.

* The shipped Dayspring case ran on day 2 with 520 characters, all
  nine ordinary well keepers, normal food and weather and a 3,600 s
  day. Rue left home at 15:01 with both needs at 255, walking at
  2.1 m/s. He covered 879.6 m to enter the 7 m zone at 17:51,
  came within 4.61 m and cleared 8 m after 5.6 s. Nan and Corin
  delivered water from Step Cistern and reached both pitches. The
  separate #98 walks also passed, including one count in clear weather.
* Tests checked all weekdays and offices, the barrier and both street
  sight lines. The tool tips met at each of four clacks per exchange
  for two exchanges. A second clerk kept the men hidden. The sound tests
  decoded all three 22,050 Hz mono takes and checked six cues, their
  position and range, speech ducking and recovery, silence on approach
  and cleanup on loading or closing. The stereo mix ran in memory.
  The Scold and Hungry Ox tests passed alongside it.
* Inspected 28 distinct 1920 × 1080 frames after a discarded warm-up
  in the hidden, silent game with the fake backend. The paving was
  empty at 07:14:02. The private checkpoint captured Rue's actual
  turn at 17:47:12. At 17:48:43 all three figures were on stage.
  In `pass04` the pair began to drop at 6.95 m. Only the ox stayed up
  through `pass05`–`pass13`. Rue briefly crossed the sight line in
  `pass07`. The pair began rising in `pass14` at 9.19 m and were back in
  `after` at 17:55:15.
* The ten close views ran from 17:56:04 to 17:58:43 at normal speed.
  Despite the low backlight, the faces, ribs, oar and cleaver were
  distinct. `play03` and `play06` show the wind-ups. In `play08` and
  `play09` the men lunge from opposite sides and the ox tips each way.
  The stills fall between sound cues. The contact and playback tests
  establish the exact timing.

## Repeating the check

Use the workspace filter `puppet_booth::` with `--nocapture` in the
capped worker. The full walk can export a private checkpoint just
after the turn when `CATHEDRAL_74_EVIDENCE_DIR` names an existing
temporary directory. The test prints `PUPPET_74_FIXTURES`. Load that
copy with the integrated debug game, with saves mounted read-only.
At (−13.35, 272.60), compare the empty morning paving with the open
booth, Rue's crossing and the return. Move to (−19.50, 271.25) to
inspect both faces, the thin ox and the strokes. Check the actual
day and office, the nearest clerk, distance, lift and beat on each
frame. Recheck the existing Scold and one-shadow tests alongside it.
