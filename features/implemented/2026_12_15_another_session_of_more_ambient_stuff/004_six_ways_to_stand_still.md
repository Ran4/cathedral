Status: Implemented and verified (2026-12-19)

# 4. Six ways to stand still

*People stop being mannequins* · S · Animation · [Article n4](../../2026_12_15_another_session_of_more_ambient_stuff/index.html#n4) · [Sketch](../../2026_12_15_another_session_of_more_ambient_stuff/sketches/004.webp)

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
All six passed with and without photo export and again in the workspace
run `ambient-011-002-004-037-game-20261219-06` on `ceaa877` (40% worker).
The 85 related game tests passed. The ordinary workspace run had 2,480
passes, no failures and 44 skipped tests.

The rigs check Tarn’s belt, both directions of the sergeant’s switch,
and the finger vertices inside the opposite cuff in both of Tobin’s
folds. The handover follows Mott’s actual `catch_half` item through
Tobin’s left grip, right-hand offer and release in renderer snapshots.
Other checks cover firewood, blanket, pail, gestures, speech, sale,
arrest grip, dance, stride, distance, stamping children and tavern pots.

### Street review

Jobs 05–07 used the same hidden, silent debug build from 04 (`4ece17c`),
fake backend, 1920×1080 at 1× and private data. Subsequent code changes
were tests and removal of the unused `Caps::TOP`. At the first Lowmarket
checkpoint 43 people shared Tarn’s spot in the Tallage and 11 shared
Tobin’s in Coswald’s Yard. We discarded those overlapping views and
used ordinary stops at separate homes. No routes or positions changed.

| Stance | Job, day and time | What was visible |
|---|---|---|
| Belt | 06, day 3 07:17:33 | `tenter` shows Cobb at work on Tenterhook Lane, elbows out, hands apart at the belt. |
| Belly | 06, day 7 06:30:59 | In `trader`, Sibbe Rusk rests one hand over the other low in front. |
| Behind | 06, day 7 06:32:54 | `behind` shows Sibbe Husk (`p0009`) from the rear, hands together below the belt. |
| Heart | 06, day 7 06:29:32 | In the shaded `weigher` view Tarn has one hand on his chest and the other at his hip. |
| Ribs | 06, day 7 06:34:44 and 06:35:35 | `ribs` and `folded` show Sibbe Stott and Ansel of Harne with opposite forearms uppermost. |
| Sleeves | 07, day 5 13:03:56 and 13:04:40 | At Tobin’s own door, `folded` and `hem` show the wrists between the flared cuffs with the fingers tucked inside. |

Tobin kept walking from 06:37:02 to 06:40:14 on Bellday, leaving job 06
one pose short. `ambient-011-002-004-037-sleeves-20261219-07` completed
the six-pose check. Each counted view has full idle reach, no stride,
load or offer. On Lowmarket, the noon start shows his loose hands from
front, side and rear at 12:19:14–12:20:48. With the unchanged private
`rim` checkpoint from #97 (520 people, 514 on the round), `lift` at
13:03:19 shows the wrists crossing at 0.68 reach. After the fold, he
walks away at 13:05:18 with reach back at zero. The camera clipped
through him in `elbow`, which was excluded.

In 06, `father` shows Dunstan’s bare forearms at 06:36:34 on day 7.
Both Hungry Ox regulars hold their pots in `ox` on day 3 at 00:39:29.
In 05, `catch` shows Mott holding the brass half at the Tallage on
day 5 at 10:55:27 (carry 1, idle reach 0).
