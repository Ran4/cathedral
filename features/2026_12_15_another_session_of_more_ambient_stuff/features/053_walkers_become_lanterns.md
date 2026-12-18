Status: Code and tests ready (2026-12-18). Shared build, test run and visual review pending.

# 53. Walkers become lanterns

*Night, wind and weather* · S · [Article n53](../index.html#n53) · [Sketch](../sketches/053.webp)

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
