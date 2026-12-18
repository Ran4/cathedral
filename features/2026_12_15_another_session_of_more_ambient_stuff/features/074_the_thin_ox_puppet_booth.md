Status: Code and focused tests ready (2026-12-18). Shared build, test runs and pedestrian screenshots pending.

# 74. The thin ox puppet booth

*Small dramas, no quests* · M · [Article n74](../index.html#n74) · [Sketch](../sketches/074.webp)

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

Rue ordinarily works at the Tallage. His street walk to the Wickmarket
is about 717 m by the Chain Bridge side of town, through the turn at
(−17.375, 294.125), down the Approach and on past the booth. His
journey from the charnel door is longer. Give only him the Highmarket
assignment starting at High Wick and retain it at the Waning change
of leg. Keep his other days and his sleep leg, real hunger, shelter
and conversations. Leave the nine keepers, Nan and Corin's water
deliveries and their late shadow game on their own rounds.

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

## Shared verification plan

* Cover all seven weekdays and offices, opening and packing up, a
  whole exchange, movement and actual tool contact, a second coat
  during an interruption, a clean return and loading during play.
  Check the mesh bounds and pedestrian sight lines on the baked map.
* Keep squeak, wooden blows and laughter local to this stage. Decode
  the mono samples and check playback position, range, onset, speech
  gain and interruption without an output device. Preserve the town
  bells and the Hungry Ox's own mix.
* Walk the full fresh city on day 2 with the shipped case, normal
  keepers, food, weather and 3,600 s day. Measure Rue's actual passage
  and departure. Inspect the approach, both blows, the solitary ox
  and the return from a standing player's view in the shared hidden,
  silent debug build. Use private data and record the clock with the
  frames.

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
