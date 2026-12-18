Status: Implemented and verified (2026-12-18)

# 64. Three poles over the door

*Rites and small superstitions* · S · [Article n64](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n64) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/064.webp)

Hang five river poles above the Alder Moorings’ door on Maren’s Slip,
one for each boatman the family has buried. The oldest is black and cracked.

Give other Reed Ward doors one or three poles. Leave the iron brackets
over Averil Skell’s door empty.

## Which doors

The family hangs its dead over the cart entrance on the Green side
(`lore/families/family_alder.md`, “The Moorings, bay by bay” and “The
dead, and the poles over the door”). The plan has four warehouse ranges
and no separate cart gate. Use the existing door of range 2. It faces
the Green, directly across the last stretch of Maren’s Slip. A person
standing on `reed_route` at (−249.15, −292.95) faces its lintel almost
squarely. Keep the other three warehouse doors bare.

Use the baked homes of neighbouring boat families. Averil is the fish
smoker `g2rhs` by the Reed Postern. Her market pitch and her daughter’s
house are different places.

| Door | Building | Baked edge | Poles |
| --- | --- | ---: | ---: |
| Alder Moorings | `named_moorings_2` | 2 | 5 |
| Averil Skell | `omb_f0128` | 3 | 0 |
| Gile Tarn | `omb_f0369` | 0 | 3 |
| Idonea Tarn | `omb_i0389` | 3 | 3 |
| Wyn Alder | `omb_i0135` | 2 | 3 |
| Tobin Alder | `omb_f0169` | 0 | 1 |
| Ewart Alder | `omb_i0209` | 0 | 1 |
| Renn Hobbe | `omb_i0575` | 2 | 1 |

## At street level

* Centre a pair of iron straps on each actual door edge. Turn the hooks
  up under the shafts and leave all three pairs of hooks open at Averil’s.
  Stagger the ends of the roughly five-metre poles, with forked iron shoes
  as in the sketch. Work up from pale wood to the black, visibly split
  oldest shaft at the top of the Moorings rack.
* Keep the poles clear of the lintel, window heads and moving shutters.
  Leave room behind them for the projecting timber frame. The two houses
  with overhanging upper storeys take a single low row under the soffit.
  Avoid shop signs and awnings. Keep existing buildings and fittings.
* Add the geometry once in the street prop batches, independent of the
  random doorstep clutter. No collision, navigation, simulation, sound,
  save or interaction changes.

## Acceptance

Run `city::reed_poles::tests::` in the integrated build. The tests slice
the tiled wood and iron over the actual doors, count separate shafts
as seen from below, and check contact with each hook. They check the
recess and exposed grain of the black pole, the openings, the height
under the jetties and the walkable approach to each door.

Use one hidden run with the fixed afternoon sun, no actors or weather
simulation and no save writer. Discard the warm-up. Check ten distinct
1920 × 1080 frames with the player on foot.

* From the Slip, check the approach to the warehouse. At 3.8 m, count
  five poles and look for the forks and gaps. At 1.88 m, look up at
  the split in the black wood.
* Approach Averil’s door obliquely to see through the three empty pairs
  of hooks. Check all six neighbouring doors, particularly the narrow
  view down Ewart’s lane and the single row under Tobin’s overhang.

## Verification on 2026-12-18

The 40% worker ran `ambient-066-064-061-075-20261218-02` on integrated
revision `de1a7732053068b89629052e6da3d87dbe5da857`. All 55 selected game
tests passed, including all three under `city::reed_poles::tests::`.

* `street_batches_match_the_warehouse_and_actual_household_doors`
  found the 17 shafts on the eight baked door edges. Both sets of seats
  meet the poles within 2 mm. Averil’s irons have no wood across them.
* `the_slip_and_the_shipped_lanes_have_a_clear_approach_below_the_racks`
  checked the walk from the street to each threshold, the Moorings yard
  and the clearances around windows, doors and overhanging storeys.
* `the_oldest_pole_has_a_black_surface_and_an_open_split_facing_the_street`
  checked the black outer faces, recessed cut and exposed lip.

Inspected ten distinct 1920 × 1080 views on foot after discarding the
warm-up. The hidden, silent run used the fake backend, static daylight
and an empty, read-only save directory. In `slip` the rack is visible
across the street. In `moorings` two upright iron straps carry five
staggered shafts clear of the shutters. The facade is in shadow. Looking
up in `split` shows the jagged line of exposed grain across the black
shaft. In `skell_empty` the wall is visible between the two sets of
three open hooks.

`gile_three`, `wyn_three` and `idonea_three` each show three forked
ends. `tobin_one` shows the single shaft tucked below the overhang.
`ewart_lane` shows both supports from underneath in the narrow gap
between houses. `hobbe_one` shows one pole clear of both windows.
