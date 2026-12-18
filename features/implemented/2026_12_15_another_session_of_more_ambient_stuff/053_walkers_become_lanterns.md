Status: Implemented and verified (2026-12-18)

# 53. Walkers become lanterns

*Night, wind and weather* · S · [Article n53](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n53) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/053.webp)

Give walkers with a free right hand a horn lantern after dark. Let it
swing with each stride, casting a small yellow pool around their legs.
Put the light away when they stop at home.

Watch the Hungry Ox empty at the Snuffing. Follow the lights along the
Cut as the crowd thins and a lone walker comes towards you.

## What the walker carries

The street lamps already follow the lamplighter. The chandlers' wax is
stock, carried in the same way as other goods. Leave both alone. Give a
walking puppet a separate lantern when the clock is present and brightness
falls to 0.22 or lower. This covers late Lamplight, the Snuffing and the
Watch, including a bright full moon. Put it away at dawn and as the stride
settles. A movement sample can outlive its walk, so use the animated gait
and its existing timeout. A stationary turn of Noll's wheel is work.

Hang a loop from the right palm, with a pitched cap, narrow dark corner
posts and warm horn panes at knee height. Let the usual arm swing carry
the light. Keep it clear of the hem and scale the whole assembly with the
rig, including the children. The left arm can still support a bundle of
wood or hold a loaf. Give way immediately to a real offer, a sale, custody
or a gesture using the right arm. Wait for the reach to relax. A lantern
has no item ID and never enters the handover, bread or inventory queries.

## Light on the street

Share the geometry and materials. The nearest six carriers to the camera
cast short-range, shadowless point lights from inside the panes. More
distant walkers have the same bright panes and a soft, additive pool on
the ground. Keep the pool level through the swing and on the lifted
margin of the Cut. Reassign the budget as the viewer or the crowd moves.
Retire all parts with their owner. Keep this entirely in the renderer.
Leave the routes, clock, weather and #52's exposure and moonlight alone.

## Acceptance

- Drive real Bevy bodies through a stride and a stop, checking hand contact,
  hem and knee clearance, child size and the location of the light. Check
  for stale lights when the camera moves, a carrier disappears or dawn
  arrives. Cover a crowd beyond the six-light limit. The renderer tests
  use the shipped characters and their goods with direct movement samples.
  Only the full city in the visual checks runs the routes.
- Exercise the usual hands and pose systems with real held goods, a right
  hand offer and release, a sale, a grip and the operator at the wheel.
  Check both night phases and the brightness transition with the sim clock.
- In the shared hidden debug build, use ordinary city starts in clear
  weather on days 2 and 16. Look along the Cut by the Hungry Ox, then
  follow a moving walker at street level. Compare the swing and the pools
  on stone under full and new moons. Check the actual clock and movement
  in the capture records. In a private headless debug drive with the fake
  backend, `CATHEDRAL_DRIVE_LANTERNS=1` records the carrier count and the
  poses of up to six point lights at each shot. No staged crowd, save or
  route changes.

## Result

The lantern follows the existing right-hand joint and yields to the hands
and pose systems. The six nearest carriers cast light from their wicks.
The rest carry the same panes with a level pool under the swinging wick.
The renderer adds no goods, save state or changes to the city simulation.

The 40% worker built `91454d2` in `ambient-040-046-053-055-20261218-01`.
All 86 selected tests passed, including all seven in
`smart_actors::body::lanterns::tests`. They cover grip and clearance on
adult and child rigs, real loads, sales and offers, gestures, Noll's wheel,
both moons, stopping, stale poses, dawn, light reassignment and cleanup.

Visual review covered four silent, hidden city starts on the same binary,
with 40 distinct 1920 × 1080 captures after warm-up. Every sample recorded
six point lights and 12–44 other lanterns across the active city.

- During the Snuffing the Cut was blue under the full moon on day 2 and
  dark at new moon on day 16. The Ox view was quiet. The `rasp` pair
  showed several walkers and separate moving pools. Wyn Alder (`gw4ld`)
  walked 2.835 m and 2.415 m respectively. The wick moved 0.119 m and
  0.354 m along the body's fore-and-aft axis.
- `ambient-053-grip-20261218-02` showed Pike holding the loop in his
  right hand with the knife still in his left. Between 21:43:59 and
  21:44:28 six-year-old Petronel walked 1.31 m. The wick swung 0.190 m and sat
  0.371–0.376 m above the street, compared with about 0.56 m for Pike.
- Two immediate close-ups after camera jumps on day 16 (`grip` in
  `53-dark` and `snap` in `53-grip`) showed bright panes without spill.
  The settled views showed light on cloth and stone. In
  `ambient-053-still-20261218-03` the camera stayed fixed after warm-up.
  Between 21:39:07 and 21:40:11 Pike advanced 2.64 m, the wick swung 0.284 m
  and the light remained visible down to 2.23 m horizontal distance.
  Two 72 × 48 paving samples at (728, 774) and (1068, 968) changed from
  mean RGB values of 0.080 and 0 to 0 and 0.044. Both went dark once
  Pike left the frame. The captures isolate the missing spill to the
  immediate camera cuts observed here. They do not establish its cause.
