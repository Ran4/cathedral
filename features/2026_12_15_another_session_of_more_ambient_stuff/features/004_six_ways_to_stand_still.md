Status: Code ready (2026-12-19). Shared build, tests and street-level review pending.

# 4. Six ways to stand still

*People stop being mannequins* · S · [Article n4](../index.html#n4) · [Sketch](../sketches/004.webp)

Give standing residents six ways to rest their arms. In the Tallage,
let Ewart Tarn hook his thumbs in his belt and the bench sergeant clasp
his hands behind his back. In Coswald’s Yard, let Tobin Hobbe tuck each
hand into the opposite sleeve. Make room for gestures and carried goods.

## What the street sees

Follow the sketch from left to right. Judge the hands against the belt,
ribs and cuffs of the moving body at conversation distance.

| Stance | Silhouette and contact |
|---|---|
| Belt | Elbows out, wrists apart, thumbs hooked at the belt and fingers down. Ewart Tarn, the official weigher (`fe2tn`), favours this. |
| Belly | Low, rounded arms. A merchant rests one hand over the other in front of the belly. |
| Behind | Shoulders open, hands together behind the waist. Check the back of a free bench sergeant, including Segwin Mott (`p00a3`) at the Tallage. |
| Heart | One hand high on the chest and the other down at the hip. Leave a triangle of daylight on the low side. |
| Ribs | Forearms across the ribs at different heights, palms around the opposite arms. A pauper holds herself warm. |
| Sleeves | Two low, nearly parallel folds of cloth. Sixteen-year-old Tobin Hobbe (`bt4hb`) hides each hand inside the opposite cuff. His sleeves stay down when he walks or reaches. Other carpenters keep their bare forearms. |

Pick a pair of favourites from the resident's dress class and stable id.
Vary the timing independently over the crowd. About once a minute, let
the hands come free and settle again, including at the cycle boundary.
Keep Tobin recognisable throughout. Use the existing presentation clock
and close-range idle layer. Preserve breathing, glances, weight shifts,
stride, stature, faces and the distant pose budget.

Both hands are needed. Yield to walking, speech, gestures, dance, carrying
and reaching, including a handover, arrest or sale. Leave the treadwheel,
the Needle, the pillory, cradles, procession, lanterns and stamping children
their poses. The men at the Hungry Ox keep their pots and their glance.
Segwin starts the shipped case with half the brass catch in hand. Let him
keep it. Check the empty-handed stance separately. Change no inventory,
routes, case data, world clock or save format.

## Acceptance

- Check the named sheets, all outfit classes, repeatability, variation
  between neighbours and transitions in both directions. Measure the
  articulated hands in torso space and check the sleeve openings.
- Exercise the real Bevy pose and hand systems. Check held and offered
  props through a change of favourite, release and return to idle, and
  check gestures and movement against the same rig.
- In the shared hidden debug build, discard a warm-up, then inspect
  street-level front, oblique and rear views. Check the hands in motion,
  Tobin in Coswald's Yard, a visible load and the Tallage. Use the full
  town, fake backend and private run data. Record the actual clock and
  exclude blank, duplicate and obscured views.

## Implementation and review

The close-range pose layer picks two favourites per person. Every
53–67 seconds the shoulders open and the hands settle again. Tobin
switches which wrist is uppermost. Only his forearms get the flared
cloth cuffs. The skin turns at the wrist independently of the prop
anchors. Ordinary glances can continue through the fold.

The six tests under `smart_actors::body::idle_arms::tests` use the
Lowmarket opening with the shipped case and all nine well keepers.
The Bevy checks read the actual joints, hand meshes and prop parents.
The optional private checkpoint for the hidden drive waits for the
weigher, scaffold worker and Jos Fitch to stop at their regular posts.
No actor is moved to make a photograph.

Review Fitch from behind on the Gradine, then Tarn and the traders
at the Tallage. Compare Tarn's first view with the return visit.
Look for Mott's catch, the open side of the hand-on-heart pose and
the crossed forearms of a pauper. In Coswald's Yard follow Tobin's
wrists up to the two cuffs and compare his father's bare forearms.
Use the recorded pose weight, load, stride and clock at each shot
to tell a settled stance from a step or a hand still on its way.
