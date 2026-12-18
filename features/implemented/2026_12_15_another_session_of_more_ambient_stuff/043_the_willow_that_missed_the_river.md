Status: Implemented and verified (2026-12-18)

# 43. The willow that missed the river

*Animals and green things* · S · [Article n43](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n43) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/043.webp)

Set an old pollard willow beside the warehouse wall in the Alder Moorings
near Maren’s Green. Three limbs are grey and bare. The fourth trails green
leaves over the dry paving. Add a few fallen yellow leaves and three iron
mooring rings beside the tree.

Check the silhouette and the rings from the yard and in the light of the
Waning. Keep the existing walking routes clear.

## The dry yard

The gazetteer already gives the Alders their rings. Before this change
the renderer placed mooring rings only on the Cut. The tree stands on
the sunlit yard face of warehouse range 3. Measure 8.6 m from corner 0
towards corner 3 to find the root between two groups of resident standing
spots at about (−258, −278). The door is on a different face. The central
cart stand and the route from the Green stay open.

* From the yard, a flared foot and a scarred, swollen pollard head carry
  three distinct grey forks on the left and one long, living bough on the
  right. Let daylight through uneven strings of narrow green leaves.
  Their tips reach almost to the stones, beyond the resident spots.
* Scatter a few curled yellow leaves under that one bough. Hang two empty
  iron rings to the left of the trunk and one beyond the green tips,
  low on the masonry, with a staple over each open centre.
* Build once in a small city module. Keep the existing yard, collisions,
  navigation, simulation and clock. No water, extra tree, wind or interaction.

## Acceptance

The tree and eleven fallen leaves share one mesh. A second carries the
ironwork. Each hoop uses the same sweep as the branches so the iron forms
a continuous bar even at arm’s length. The Cut keeps its existing rings.

* Run the three `city::willow::tests` checks with the integrated build.
  They slice the rendered geometry to count limbs and ring openings,
  locate the low leaves, and compare the footprint to the baked lanes
  and paths between resident spots.
* On a clear Highmarket starting at 15:00, check the actual office and
  time for every view. Discard the first capture. Check the silhouette
  and all three rings from above the yard and at player height, then
  approach from the other side. Inspect the pair of staples to the left
  and the last ring beyond the green tips and yellow leaves up close.

## Result

The willow module builds one static pollard with 28 trailing shoots on
the living bough, eleven yellow leaves on the ground and three empty
hoops fixed to the warehouse. It adds no collision or movement and
leaves the yard, navigation and simulation unchanged.

* The 40% worker built `f0a41b4` in `ambient-028-035-036-043-20261218-01`.
  The ring and route checks passed. The first silhouette test counted
  the living bough twice where its tip bends down. The test now counts
  one rising bough at 3.00 m and checks both sides of the arch alongside
  three bare arms at 3.24 m. Only the test changed in `e49a821`.
  All three `city::willow::tests::` checks passed in the early stage of
  `ambient-028-035-043-20261218-02` on `a1b4a24`.
* Inspected five distinct 1920×1080 captures from the first job after
  discarding the warm-up. The game ran hidden and silent with the fake
  backend. On day 2, Highmarket, the Waning, both `yard` at 15:16 and
  `player` at 15:17 show the full silhouette and all three rings.
  At 15:18 `approach` separates the four limbs at the head, with the
  far ring hidden by foliage. The close views `left_rings` at 15:19
  and `leaves_and_ring` at 15:20 show the three open centres and their
  fixings, the low green tips and the fallen leaves on dry ground.
