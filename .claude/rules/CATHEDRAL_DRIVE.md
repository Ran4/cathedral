To verify a change in a running game do NOT use xdotool/XTEST (winit never sees synthetic core events).

Instead script the game from the inside with
`CATHEDRAL_DRIVE`, a `;`-separated action list env argument.
The game runs windowed 1280x720, executes the actions (~0.5 s apart),
prints a `[drive] 3.2s key Escape` evidence line per action to stdout,
and exits on its own — no `pkill` needed.

**Add `CATHEDRAL_HEADLESS=1` to every drive run you start on someone else's
desktop** — which is to say, all of them. The window is created but never
mapped: it renders the real frame, `shot` captures it as usual, and nothing
appears on screen, takes the keyboard focus, confines the pointer or makes a
sound. Everything below behaves identically; there is no second code path.

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; tp 0 40 200 180 -12; sleep 2; shot skyline; quit' cargo run
```

A run opens in the city that climbs to the cathedral, unless `config.ron` names the
level one. The heights in a `tp` are over the street, so the places in this file hold
in both. Where an example needs the level city, `CATHEDRAL_CITY=level` stands before
it. The times of day given for what people do were read in the level city. Ways there
are up to twice as long, so people may come and go at other hours in the one that
climbs. Name the city yourself in a script whose pictures or times are to be compared.

What headless changes, and why:

- The window is unmapped, so X refuses to confine the cursor to it. One
  `Unable to grab cursor: … not viewable` ERROR at startup (and one per menu
  that recaptures) is that refusal, and is the mechanism working — the game's
  own `grab_mode` stays `Locked`, so `Enter`, `E` and the menus gate on input
  exactly as they do windowed. That lasts until an overlay has been open: the
  journal releases the cursor, the recapture on closing it is refused, and
  bevy_winit then leaves `grab_mode` released, so `Enter` no longer opens the
  chat box, and `mouse Right`, the brackets and the keys U, H, O, L, Y, N, R and
  F do nothing for the rest of the run, without a word. The pockets that `KeyU`
  opens on a piece of furniture are such an overlay; its refusal, a toast, is
  not. A headless script does its typing, its doors, its offers and its asking of
  leave before it opens the first one. The overlays' own keys (I, J, M, Escape)
  go on working, and `key KeyI` before a piece the hand may open shows what lies
  in it as well.
- Winit's X11 backend reports *raw* mouse motion to unfocused clients too, so
  `mouse_look` ignores motion while the window is hidden. Without that, the
  camera would be swung around by whatever the real mouse is doing in another
  window and a `shot` would face somewhere nobody chose.
- Audio is dropped (no `AudioPlugin`), because a run you cannot see is one you
  do not want to hear. That also silences the soundscape's playback systems and
  their `[soundscape] bed in: …` lines, and turns the handful of ungated sound
  loads into `Could not find an asset loader matching: … sounds/*.wav` errors —
  both expected. The cloud voices cost money, so a run that nobody hears starts
  with them off. For a run that is *about* sound, add
  `CATHEDRAL_HEADLESS_AUDIO=1` to keep the lot.
- The app ticks `Continuous` rather than dropping to the unfocused 60 Hz, so a
  headless run keeps a played one's pace.

The rendered frame is the GPU's, not a software fallback, and screenshots come
out at the same physical size as a visible drive window (the logical 1280x720
times the display's scale factor — 1493x840 here; `CATHEDRAL_DRIVE_RES` still
sets the logical size). A headless run needs an X display to connect to (`DISPLAY`
must be set); it just never puts anything on it.

Actions (each fires ~0.5 s after the previous):

- `key <KeyCode>` — press a key, e.g. `key Escape`, `key KeyZ`, `key F5`.
  `key KeyJ` opens/closes the journal of words the player has heard. It shows
  each mouth, place, day and distance of telling, plus repeat/ward counts and
  any live standing words. Scroll the entries with the mouse wheel; `click
  Journal close` also closes it. Map, inventory and chat cannot open over the
  journal; Esc takes over with settings and closes it.
- `hold <KeyCode> <seconds>` — hold a key down, e.g. `hold KeyW 20` walks
  forward for 20 s; the next action fires after release. Caveat: a window
  focus loss mid-hold releases all keys (Bevy clears `ButtonInput` on
  `KeyboardFocusLost`), so don't click other windows during a scripted hold.
- `type <text>` — inject text into the Enter chat box as a raw keyboard message
  (`;` cannot appear in the text).
- `click <Name substring>` — case-insensitive match on a UI element's `Name`.
- `mouse <Left|Right|Middle>` — press a mouse button for one frame. `mouse Right`
  holds the quickbar's selected item (`key Digit2` selects slot 2) out to
  whoever the crosshair rests on within reach, as a right-click does; like
  Enter, it does nothing once an overlay has been open in a headless run.
- `wheel <lines>` — turn the mouse wheel that many lines toward the end of what
  is on show (negative: back toward its start); `wheel 1000` reaches the foot
  of the journal's Case page.

- `shot <name>` — capture a PNG to `logs/latest_session/screenshots/<name>.png`.
- `map point <place>` / `map point <x> <z>` / `map lift` — lay the player's finger on the map in their
  hand (`features/implemented/fysisk_karta.md`), on a named place or on a spot of the plan, or lift it. `map point`
  takes the map up if it is away. `key KeyM` takes it up and puts it away, and Escape puts it away. In a headless run the real
  mouse does not move the finger, and `mouse Left` lays it where it is. The map is held and is no overlay:
  the cursor stays grabbed, so `Enter`, walking and the rest go on as before with it up.
  The one you talk to has to be within 4 m. The fake answers a question
  for a place with a finger, and agrees to `Will you meet me here now?`:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=120 \
    CATHEDRAL_DRIVE='wait-online; weather clear; frame Ilse 1.7; key KeyM; sleep 1; shot map_up; map point The Tallage; sleep 1; shot map_point; map lift; key Enter; type Where is the Bellstand?; key Enter; sleep 8; shot map_answer; map point The Wickmarket; key Enter; type Will you meet me here now?; key Enter; sleep 8; shot map_promise; key KeyM; sleep 1; shot map_away; quit' cargo run
  ```
- `sleep <seconds>` — wait on real elapsed time.
- `sleep-sim <seconds>` — wait for that much existing virtual simulation time.
  This does not advance, accelerate, or unpause the clock. Use it for timed
  resident captures when hidden GPU frame pacing varies. Both waits require a
  finite nonnegative duration. Set the existing drive timeout generously for
  slow renders; a paused simulation intentionally leaves `sleep-sim` waiting.
- For population verification, `CATHEDRAL_DRIVE_RESIDENT_EVIDENCE=1` writes a
  sibling JSON at each `shot` request with authoritative generated positions,
  presence, needs, resident status, speed/path state, and current virtual/game
  clock. It reads live state without moving actors. Image completion is
  asynchronous; these are request-time observations. A single speed/path/cause
  record does not establish displacement; compare positions across observations.
- `wait-online` — block until the actor engine is ready and the opening picture
  has gone (30 s timeout). The game opens behind that dark picture until every
  material in the city can be drawn: a second or two, and longer the first time a
  new version runs. The clock and the people stand still behind it, and the player
  cannot move. Without `wait-online` first, a `shot` shows the picture. The
  `[start]` line in `logs.jsonl` has every step of the start in ms from the first line of
  the game, and the `[opening]` lines, which count from the first frame after the city is
  built, say in which frame it could first be drawn and how
  long it was up. `scripts/perf_start.py SESSION` tells how long the whole wait was.
- `seed-fact <fact_id> [-> <ward>]` — tell the player an authored `facts.json`
  row so its receipt can be read without waiting for the city's next event.
  Without a ward it comes at one remove from a nearby mouth when one is
  present, through the real merge and receipt path. Both shipped handles,
  `ashe.salt.short` and `vell.stall.pitch`, work. With a ward (e.g. `wick` or
  `bell_and_sluice`) it goes into that ward's air so a pickup can be watched;
  it does not immediately give the player a receipt. An unknown fact or ward
  is diagnosed and skipped.
- `raise-word <who> -> <topic> <said>` — start a word by a named mouth, with
  the player at the head of its chain. The explicit arrow preserves display
  names with spaces; the first word after it is the topic, the rest is the
  sentence. Topics are `bed blood law omen stranger coin bread craft talk`;
  an unrecognised tag falls back to `talk`. This stages what a scripted run
  cannot otherwise request from an LLM: it bypasses the occasion gate and
  office cap, while using the same claim constructor and its guardrails.
  A handle matching nobody is logged and skipped rather than a fault.
- `sound <sound_id>` — emit a catalog world sound, e.g. `sound town_bell` (the
  stand-in trigger for world causes the sim lacks).
- `bell curfew | summons | knell <years>` — ring one of the two civic bells
  from its own tower: the Scold at the Bellstand, Maren Smallvoice at Saint
  Maren's. Patterns are assembled from a single stroke, so `bell knell 17`
  really rings seventeen countable strokes three seconds apart. Each peal
  prints `[bell] smallvoice knell: 17 strokes at 3.00s` to stdout and
  `logs.jsonl`. The Scold's *curfew* also has a real trigger (the clock's
  edge into the Snuffing, once a day); this action is the stand-in for the
  funeral and proclamation transactions the sim does not model yet.
- `seize <officer>` / `seize <officer> -> <target>` — stage an arrest
  (`features/implemented/law_and_order.md` M4): the named officer takes somebody in charge
  for the nearest station, defaulting to the player. Both handles resolve by
  display name first (may contain spaces) then by actor id, exactly as `status`
  does — hence the explicit `->`, since `seize Havise Ashe` is one handle and
  not two. Every judgement above `seize` is
  deliberately an LLM's, but an order is carried out in code (the orders pack
  below seizes in a scripted run); this is the quick way to look at the
  tether, the grab reflex and the strain meter. It
  goes through the same code a real seizure does, minus that verb's
  preconditions, and prints `[smart actors] <officer> takes <who> in charge for
  <station>`. The officer is first placed at arm's reach of the target, because
  custody whose escort is more than 20 m off is released on the next poll — so
  seizing from across the city would show nothing at all. A handle matching
  nobody is logged and skipped — not a fault.
- `commit [<name-or-id>]` — finish the escort at the Stone House
  (`features/implemented/law_and_order.md` M5), defaulting to the player.
  Custody commits on *arrival*: an NPC seized by the stand-in is committed when
  the escort reaches the station it picked, and the player only by walking
  there, so this is how a scripted run sees the inside of the gaol — the
  booking, the posted fee, the bell you are told you go at, and what walking out
  of it costs. It forces the Stone House rather than whatever posting the seizure
  picked (that is the thing being looked at), then runs the same
  `Custody::commit` and arrival announcement a real arrival does. Refused, with
  a logged reason, if nobody has them in charge — `seize` first. Prints
  `[smart actors] <who> is committed to The Stone House`.

  The whole scene, including the fifth door out:

  ```sh
  CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE='wait-online; \
    tp 44.5 1 -207.2 90; key Quote; seize Ede Clove; sleep 2; commit; \
    sleep 2; shot cell; hold KeyW 3; sleep 3; shot walked_out; quit' cargo run
  ```

  `key Quote` turns flying back off after the `tp` — **flying is not custody**,
  so a still-flying player is never tethered and never walks out of anything.
- `chalk <kind> -> <anchor handle>` / `scrub <anchor handle>` — put chalk on
  the city, or wipe it off (`features/implemented/chalking_the_walls.md` M2). The explicit
  `->` for the same reason `seize` has one: both handles may contain spaces.
  Kinds are `chalk_cross`, `well_tally`, `ward_sign`; the anchor resolves as a
  person's household door first (by display name, then by actor id), then as a
  registered place name (`chalk well_tally -> Ford Well`). `scrub` wipes the
  nearest live mark on that anchor. Both are authored to the *player's* hand,
  which is the case worth eyeballing — a forged cross refuses a stall exactly
  as hard as the ward's own, because nothing that reads a mark asks who drew
  it. Each prints `[smart actors] the player chalks <label> on <anchor>`.

  These reach any anchor in the city from anywhere, with no preconditions. To
  drive the *player's* own hand instead — the pen, the reach check, the sign
  picker and the HUD prompt — stand within 2 m of a door or a named place and
  `hold KeyC 2` (`key KeyG` steps to the next legal sign, where there is one);
  that goes through `draw_mark` and can be refused, which is the point of it.
  Otherwise drawing is an LLM's judgement and the ward's own cross needs an aged
  unsettled notice. A chalked square, in daylight:

  ```sh
  CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE='wait-online; \
    key KeyT; key KeyT; key KeyT; weather clear; \
    chalk ward_sign -> The Wickmarket; sleep 30; \
    tp -17.375 0.95 246.8 180 -45; sleep 1; shot chalked; \
    scrub The Wickmarket; sleep 1; shot scrubbed; quit' cargo run
  ```

  Three `key KeyT` presses and a `sleep 30` are what get you out of the dawn
  half-dark; a mark in a narrow lane at Dayspring is genuinely unphotographable.
  A mark is 34 cm across, so shoot from **1–2 m**, not from across the square.

- `status <name-or-id> <kind> <value>` — set a carriage body status so a
  drunk/weary walk can be eyeballed, e.g. `status Ilse drunkenness 0.8` or
  `status p006v weariness 1`. The target is resolved by display name first (may
  contain spaces), then by the actor id the HUD shows for strangers (`id p006v`).
  Kinds are `drunkenness`, `weariness` and `urgency`; value is a `0..=1` float. A handle
  matching nobody is logged (`logs.jsonl` source `engine`, and stderr) and
  skipped — not a fault. The stand-in for the ale the sim does not model yet
  (npc_bodies M5).
- `tp <x> <y> <z> [yaw_deg [pitch_deg]]` — teleport the player and aim the view
  (yaw 0 looks toward -Z, positive pitch looks up); switches to flying so an
  elevated vantage holds for a `shot`. `y` is the height over the street at that
  point, so a script fits both cities (`CATHEDRAL_CITY` below).
- `stone <point>` / `stone middle` — hang right over the game scratched in the
  stone where The Cut leaves The Tallage (`features/implemented/kvarnspelet.md`), with the
  crosshair on that point of it. The points are named as on paper, `A7` to `G1`:
  A is towards The Cut, and 7 towards the bollard. It hangs the body as near as
  the kerb and the bollard let it, in either city, so a height is not asked for. The player has the pebbles: `key KeyE`
  lays one, lifts one, puts it down or takes a tile, and `hold KeyE 2` over the
  middle sweeps the stone. The line under the crosshair says what the hand does,
  and a toast says so when it was no move. Nobody answers within 15 m, so a
  script has to go away and come back, and give somebody time to walk there:
  some ten seconds by day, minutes late at night. In the first minutes of a
  Dayspring start the people who play are still on their way in. The
  `[merels] …` lines in `logs.jsonl` say who answered and how, and who was on the
  way and did not come. Press E before any overlay, like the other gameplay keys:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=900 \
    CATHEDRAL_DRIVE='wait-online; weather clear; sleep-sim 300; stone middle; hold KeyE 2; stone D6; shot aimed; key KeyE; sleep 1; tp -207.35 0.91 22.86 90 -62; shot laid; tp -168 0.91 22.86 90; sleep-sim 60; tp -207.35 0.91 22.86 90 -62; sleep 1; shot answered; quit' cargo run
  ```
- `room let` / `room late <days>` / `room licence` / `room linen` — the short way to what the room above The Hungry Ox
  (below) takes the player days for. `let` puts its key in the hand, with the first week on the slate, wherever the two of
  them stand. After that, `late 2.5` makes the rent so many days overdue (from 2 it stands in chalk on the door, from 3
  the lock is turned as soon as the player is out of the room), `licence` hangs the ward's licence by the door and `linen`
  lays Nan's washing on the stool. The `[lodging] …` lines in `logs.jsonl` say what was done, or why not.
- `evening <part> <what>` — the short way to something of a long evening at The Hungry Ox (`features/vardshuskvallen.md`), from
  Lamplight (18:00) to 02:00. `evening guests now` has all of tonight's guests set out for their seats at once, `evening seats 3` has the player sit down on seat 3
  of the long table (0 to 22 are in the taproom, 23 to 45 in Ede Rook's room, 46 to 64 by the dancing floor; `tp` into the house first), and
  `evening ale 0.5` has the player drunk so much, from 0 to 1. By hand, E sits down on the nearest seat, and the keys that one walks with, or P, get
  up. The `[evening] …` lines in `logs.jsonl` say who came, moved over and went home.
  From a Dayspring start to the long table, with the company that comes over, and up again (not run yet when this was written):

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=400 \
    CATHEDRAL_DRIVE='wait-online; weather clear; key KeyT; key KeyT; sleep-sim 29; key KeyT; evening guests now; sleep-sim 150; \
    tp -229.375 0.91 -328.125 7 -12; key Quote; sleep 1; key KeyE; sleep 2; shot sits; sleep-sim 60; shot company; \
    key KeyW; sleep 2; shot up; quit' cargo run
  ```

  The ring dance in the dance hall (`features/vardshuskvallen.md` §6): `evening ring now` has the four of the house on the platform there and up to
  seven of the city before it at once, who take hands and dance, `evening ring now The Dry Race` the same to another of the three tunes for it
  (`The Butchers' Ox`, `The Dry Race`, `The Water Knows One`), `evening ring ask` has somebody near the player hold out their hand, and
  `evening ring join` puts the player in between two of them. By hand, E takes the hand or steps in, Space or E stamps, and P or the keys that one
  walks with let go. Without a script they dance at about 19:55, 22:35 and 00:20, or up to twenty minutes later. From the hall and from within the ring, in the
  evening that `evening` needs (not run yet when this was written):

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=200 \
    CATHEDRAL_DRIVE='wait-online; key KeyT; key KeyT; sleep-sim 30; key KeyT; tp -242.15 1.65 -329.76 17 -4; key Quote; evening ring now; sleep 14; shot ring; \
    evening ring join; sleep 6; shot in_the_ring; key Space; sleep 4; shot stamped; key KeyP; sleep 1; shot let_go; quit' cargo run
  ```
- `frame <name-or-id> [distance [bearing_deg]]` — photograph a named actor:
  stand off their *front* by `distance` metres (default 2.6) at eye height and
  look back at them. The handle is a case-insensitive substring of the display
  name (spaces allowed) or an exact actor id. The bearing walks the camera
  around them — 0° dead ahead, 90° to their left, 180° behind — so one script
  captures a body from every side without knowing which way it happens to be
  turned. The cast walks, so expect ~1 m of drift per action gap: shoot from
  4 m+ and skip the `sleep`. A handle matching nobody is logged and skipped.
  The name over them is drawn only where the camera sees them past the walls and
  the shut doors, or within some ten seconds of words between them and the player.
  Of names that lie on top of each other only the nearest is drawn.
- `frame @resident-moving`, `frame @resident-lingering`,
  `frame @resident-sheltered`, and `frame @resident-resting` select the nearest
  present resident in that authoritative state; `frame @last` follows the actor last framed. These use
  the same camera operation and log the selected id. They move only the player
  camera. A moving selector means an admitted optional route, not a measured
  displacement; inspect paired evidence for that claim.
- `lantern up` / `lit` / `down` / `out` / `away` — do with the player's own lantern (`src/lantern.rs`) what Q does: into the left
  hand, burning, on the ground before the feet, blown out, back at the belt. `lit` takes it up as well and needs no fire near by,
  which Q does: `key KeyQ` beside a brazier, a street lamp or a candle is the real way, and `hold KeyQ 1` blows it out and hangs
  it up. Its light is off by day, so a picture of it is taken after dark, and a street is darkest after 21:00, when the lamps
  are put out. A flame takes some two seconds to grow. A run puts it out too, but a script holds only one key at a time and cannot
  run. To lay its shadows beside none, `CATHEDRAL_LANTERN_SHADOWS=0`. In the lane north of Saint Maren's, held and then set down:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=120 \
    CATHEDRAL_DRIVE='wait-online; weather clear; key KeyT; key KeyT; sleep-sim 38; key KeyT; tp -126.3 0.91 -306 -20 -10; key Quote; \
    lantern lit; sleep 4; shot lantern_held; lantern down; sleep 2; shot lantern_down; quit' cargo run
  ```
- `save <slot>` — checkpoint the whole city into `saves/terraces/<slot>.save`, or
  `saves/<slot>.save` in the level city, as the F6 quicksave does (slot `quick`). The pump captures after its next poll and a
  worker thread writes the file, so leave a few seconds before `quit`; the
  `[save] slot …` lines in `logs.jsonl` give the capture/encode/write times and
  the size. `CATHEDRAL_LOAD=<slot>` starts the next run from that slot instead
  of a fresh world (same clock, same people, the player where they stood); an
  unreadable or incompatible slot logs an `ERROR` and starts fresh. Two
  processes prove it:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
    CATHEDRAL_DRIVE='wait-online; tp 0 1 120 180; sleep 5; save smoke; sleep 5; quit' cargo run
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_LOAD=smoke \
    CATHEDRAL_DRIVE='wait-online; sleep 3; shot loaded; quit' cargo run
  ```
- `load <slot>` — replace the running city with that save, as the F9
  quickload does (slot `quick`; the Esc menu's `click Load slot <slot>` is the
  third way). The save thread reads it, then the engines swap between two
  polls: the clock, the cast and the player go back to the save, and the HUD,
  speech and puppets of the replaced world are dropped. The opening picture
  covers the change for a second or two. Allow a few seconds;
  the `[save] slot …: loaded …` line gives the read/decode and main-thread
  times. A missing or damaged slot toasts the reason and the city carries on. For
  a slot that only the other city has, the reason names the `CATHEDRAL_CITY` to
  start it with.
  One process, a save and a load:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=120 \
    CATHEDRAL_DRIVE='wait-online; tp 0 1 120 180; sleep 3; save here; sleep 5; \
    key KeyT; key KeyT; tp 60 1 200 0; sleep 10; shot before_load; \
    load here; sleep 5; shot after_load; quit' cargo run
  ```
- `dream` — fall asleep where the player stands and dream of being a raven (`features/implemented/korpdrommen.md`), without a
  bed and on any night. Black for 2.6 s, then some 210 s in the air, and the bell. The sim stands still, so `sleep-sim`
  counts none of it in the city. `dream fly flock`, `shores`, `nest`, `window` or `<x> <y> <z>` lets the raven fly by itself: after the
  other ravens and into the rose, from wedge to wedge until the tower comes down, after what glimmers and home to
  the nest with it, or to the one lit window. `dream at <x> <y> <z> [yaw [pitch]]` puts it there, in the air, with `tp`'s yaw and `y`.
  `key Escape` wakes, and `hold KeyW 5` beats the wings. The `[dream]` lines in `logs.jsonl` say when it began and ended, and how.
  Everything on the screen but the dream is put away, and the old sounds are silent until one wakes. The fall of the tower, which
  takes half a minute to bring about, and the flock's way into the glass, which takes two:

  ```sh
  CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=300 \
    CATHEDRAL_DRIVE='wait-online; dream; sleep 5; shot rail; dream fly shores; sleep 12; shot wedge; \
    sleep 20; shot falls; key Escape; sleep 3; dream; dream fly flock; sleep 115; shot glass; sleep 12; shot awake; quit' cargo run
  ```
- `quit` — exit immediately.

Without a trailing `quit` the game exits ~2 s after the last action; a watchdog
aborts after `CATHEDRAL_DRIVE_TIMEOUT` seconds (default 60). The `[drive]` lines
are also mirrored into the session's `logs/latest_session/logs.jsonl` (source
`"drive"`).

Journal examples — each uses the real GPU without mapping a window:

```sh
# An attributed receipt on screen, then close and recapture the cursor.
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; seed-fact ashe.salt.short; sleep 2; key KeyJ; sleep 1; shot journal; key KeyJ; quit' cargo run

# Tell Ilse the scripted lie; the fake reply raises a word from that occasion.
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=90 \
  CATHEDRAL_DRIVE='wait-online; frame Ilse 3; sleep 1; key Enter; type Grigor Ashe gave me short measure at the salt cellars yesterday; key Enter; sleep 12; shot lie_told; key KeyJ; sleep 1; shot lie_journal; quit' cargo run

# The direct poke shows the standing line without waiting for a fake turn.
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; raise-word Ilse -> bed the reeve wife was at the Bellstand after curfew; sleep 3; shot stake_line; quit' cargo run

# A ward-air pickup at 60×; an empty journal is a possible roll, not a failure.
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 \
  CATHEDRAL_DRIVE='wait-online; key KeyT; key KeyT; seed-fact ashe.salt.short -> wick; sleep 20; key KeyJ; sleep 1; shot picked_up; quit' cargo run
```

`journal.png` shows the attributed quote; `lie_told.png` and `stake_line.png`
show `A WORD OF YOURS IS GOING ROUND` and the named way to answer it.
`frame Ilse 3` guarantees a hearer nearby for the lie. The air example is a
probabilistic look: player curiosity is 0.35 per stir, and at 60× it shows
pickups within a ward rather than travel across the city. Each new run moves
`logs/latest_session`, so earlier shots stay under their own session directory.

The journal's second page is the Case tab: the matters before the player, the
accounts people have given of each, and a REQUESTS list. A fresh city opens
with the shipped case, `world/alibi_in_stone.json` (the default
`config.ron: smart_actors.knowledge.case_packs`), and an empty
`CATHEDRAL_CASE_PACKS=` opens one with none. `CATHEDRAL_CASE_PACKS` takes
comma-separated paths under `assets/` and replaces `config.ron:
smart_actors.knowledge.case_packs` for one run. `world/dev_cases.json` is the
development pack: two matters, `dev_scaffold` and `dev_barrow`, which Ewart
Toll (`bn9et`) reviews at High Wick, with Clemence Limeburn (`b6clm`) and Ewart
Crake (`b5ewk`) to ask. A pack the loader refuses leaves the cast offline with
its reason on the HUD. The page's buttons:

- `click Journal tab: Case` / `click Journal tab: Words` — turn the page. The
  Case page takes presses only while it is the one on show.
- `click Case ask: <inquiry id>` — ask whoever the crosshair rests on about the
  matter. Nobody speaks; their account appears under it. `frame <id> 3` first
  and ask within a second or two, because the cast walks.
- `click Case account: <fact id> <speaker id>` — pick an account for lodging,
  or put it back, e.g. `click Case account: dev.scaffold b6clm`.
- `click Case lodge: <inquiry id>` — lodge that matter's picks with its
  reviewer, who must be within earshot (`frame bn9et 3`). The review is held at
  the reviewer's next bell whether or not the player is there.
- `click Case tell: <inquiry id>` — tell whoever the crosshair rests on that
  matter's picked accounts (M6). They hold each from then on as the player
  told it; a telling that changes nothing is refused, and the picks are kept.
- `click Case examine` (the button reads `Ask X to examine or demonstrate`)
  — ask whoever the crosshair rests on, within arm's reach (4 m) and
  standing, to compare two things you carry by a way a pack taught them, or,
  failing that, to walk the way a pack taught them while the Tallage hoist
  lifts (below). The list shows it `UNDER WAY` while it runs (a walk is
  `ACCEPTED` while it waits for the hoist), `DONE` with
  their account among the matter's accounts, or `BROKEN OFF` with the reason
  (a step out of reach, a paper out of your hands, a stop never reached),
  which gives nothing.
- `click Case agree: <agreement id>` — take up an agreement the AGREEMENTS
  block offers (its `Agree to this` button, `Bring them to agree` on a row
  between two of the cast, shown while it is offered), with
  its other party in earshot (`frame e7mil 3`). The payer's sparks are put by
  until its office; a refusal toasts why (`… has not got 3 sparks to put by`).
  An `upfront` row pays on agreeing instead, and a row between two of the
  cast is taken up beside its payer. Under each row is when it falls due. A
  favour's button reads `Call in this favour`: hold one whole thing that does
  not stack out to its giver first (`mouse Right`, before any overlay), then
  click it with them within reach; they carry it to the piece it names, and
  a second call-in is refused.


A typed question records the same account as the ask button; the fake only
answers a line that has a question mark. `type Will you fetch the reeve?` gets
a promise, which REQUESTS lists as `SAID — words only`, beside `PENDING`,
`ACCEPTED`, `UNDER WAY`, `DONE` and `BROKEN OFF` rows for what was asked of
the city. The page is long, so a tall `CATHEDRAL_DRIVE_RES` gets all of it into
one shot:

```sh
# Ask by typing and by the button, lodge both accounts, read the finding after the bell.
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=300 \
  CATHEDRAL_CASE_PACKS=world/dev_cases.json CATHEDRAL_DRIVE_RES=1280x1800 \
  CATHEDRAL_DRIVE='wait-online; frame b6clm 3; key Enter; type What happened to the scaffold?; key Enter; sleep-sim 12; key Enter; type Will you fetch the reeve?; key Enter; sleep-sim 12; key KeyJ; click Journal tab: Case; sleep 1; frame b5ewk 3; sleep 1; click Case ask: dev_scaffold; sleep 1; shot accounts; frame bn9et 3; sleep 1; click Case account: dev.scaffold b6clm; click Case account: dev.scaffold b5ewk; click Case lodge: dev_scaffold; sleep 1; shot lodged; key KeyT; key KeyT; sleep-sim 13; key KeyT; sleep 1; shot finding; quit' cargo run
```

`sleep-sim 13` at 60× carries a Dayspring start past High Wick. The fake
backend also transcribes whatever the room's microphone picks up as `What's
your name?`, so a stray question from the player can appear in such a run.

Example — open the settings menu, switch the STT pill, close it, exit:

```sh
CATHEDRAL_DRIVE='wait-online; key Escape; shot menu_open; click Local Canary-Qwen; shot stt_switched; key Escape; shot menu_closed; quit' cargo run
```

Example — hear four named places and both bells (`[soundscape] bed in: <area>`
lines name whichever place bed is playing):

```sh
CATHEDRAL_DRIVE='wait-online; tp -214 3 140 0; sleep 3; tp -155 3 16 0; sleep 3; \
  weather rain 0.7; tp 100 3 214 0; sleep 3; weather timeline; \
  bell knell 17; sleep 4; bell summons; sleep 3; quit' cargo run
```

Pressing `key KeyT` twice puts the clock at 60×, which is how to reach an
hour-gated bed (the Wickmarket at Lamplight, Maren's Green at the Kindling) or
the daily curfew without waiting out a real hour.

The rooms layer (M5) has two buildings, the dev building and the Tallage
pawnshop (below). The dev building is a two-storey block in the Bell and
Sluice yard by the east curtain wall, x 172..184, z -462..-454, with a stair
rising north along its west face to a gallery and two upper rooms. Its doors
are `dev_door_a` (the gallery door; the hall key fits it), `dev_door_b` (the
north gallery door; no lock) and `dev_door_c` (the inner door, between the
hall and the inner chamber; the loft key fits it, and it starts locked).
`tp 171.0 0.91 -453.3 -90; key Quote` stands you at the stair foot facing up
it, on foot. Within 2 m of a door on its floor, `key KeyO` opens or closes it
and `key KeyL` locks or unlocks it; the focus line says which, and a refusal
toasts its reason (`no key you hold fits the inner door`). A door a pack
gives an owner opens or unlocks to you only on the owner's live leave: with
no piece of furniture in reach, `key KeyH` asks the owner, who must be in
earshot (the focus line adds ` · H: ask leave` while it is wanting and the
owner still gives it), and once the owner withdraws it for good the focus line
drops H, and O and H are both refused as withdrawn.
`CATHEDRAL_CASE_PACKS=world/dev_rooms.json` posts three people there for their

Dayspring leg — Renna Stott (`p00ao`) in the hall, and through the Waning too
so that Lamplight finds her at the shelf, Gude Tarn (`p009h`, who
holds the loft key) behind the inner door, Jonet Skell (`p009g`) in the yard
to its north — and puts the hall key in your hand. Like every case pack it
needs the knowledge layer on, as it is by default. A keyless walker turned
back by a locked door waits at the node before it and goes round; a
keyholder's leaf swings open while they stand in the doorway, and the lock
still stops you.

The hall's furniture (M6) is the shelf, the desk and the chest. Within 3 m of
a piece and in its room, the focus line offers `U: look in the shelf` (only
when it has nothing else to say), plus ` · H: ask leave` while the piece is
shut to you and asking could open it (never at a piece whose owner gives no
leave, such as the desk, nor once leave is withdrawn). `key KeyU` opens the I-screen with an `In the shelf` section, or
toasts why not (`your leave covers the chest, not the desk`); `key KeyH` asks
the owner, who must be in earshot, and the leave covers that one piece for
the owner's hours and never opens a lock. In the section, `click Inv item:
deed of the yard` then `click Inv action: Take`; while a piece is on show a
carried tile offers `Inv action: Put in the shelf`, and a carried paper offers
`Inv action: Read` first. The read view stands in place of the sections:
`key PageDown` / `key PageUp` or the wheel scroll it, `click Inv read: back`
returns to the sections, and `key KeyI` closes the screen with the paper kept
open, so the next `key KeyI` opens it where it was left (`key KeyU` shows the
piece instead, and `Read` opens the paper at its place). The city runs on
throughout. Another person's take or put is a toast (`… puts the packet sealed
with a red cross in the desk`). `world/dev_rooms.json` lays the packet and the
letter on the shelf, which is nobody's, and the deed in the chest. Renna owns
the chest (an hour's leave) and the desk (locked, her key, never searched),
and at Lamplight she carries the packet from the shelf to the desk, or to the
chest once told Jonet's warning (`click Case ask: dev_hall_papers` facing
Jonet, pick it, `click Case tell: dev_hall_papers` facing Renna). Jonet
compares the letter and the deed in 20 game minutes. On foot before each piece:

```sh
tp 182.85 4.06 -456.3 0 -8; key Quote     # the shelf
tp 176.6 4.06 -456.3 0 -35; key Quote     # the chest
tp 176.3 4.06 -455.6 180 -30; key Quote   # the desk
tp 172.8 4.06 -456.0 -90 -12; key Quote   # the hall's south end, looking up it
```

All five gates of the city are shut from the Snuffing to Dayspring (21:00 to 07:00). The Wool Gate and the Harne Gate have grates, which
come down in 5.5 s of real time, whatever the clock's pace. Outside one of them, within 8 m, `key KeyO` calls the
watch, who lifts it (7 s) until you are in: like the other gameplay keys it wants the cursor, so press it before any overlay. The `[gates]
the grate of the … goes up` lines in `logs.jsonl` say when. The Reed Postern is a passage through its tower with a door at its outer end,
that opens and shuts in 2.5 s: O outside it, within 8 m, knocks, and the watch turns the key 1.1 s later. By day it waits for whoever stands in
its way (`[gates] the door of the Reed Postern opens` / `shuts`). Each from the street and from outside:

```sh
tp -24.5 0.91 345 180; key Quote     # the Wool Gate, from the street
tp -24.5 0.91 364 0; key Quote       # and from outside
tp 10.5 0.91 -455 0; key Quote       # the Harne Gate, from the street
tp 10.5 0.91 -474.5 180; key Quote   # and from outside
tp -304.6 0.91 -376.2 97; key Quote  # the Reed Postern, from the street
tp -333.4 0.91 -372.7 -83; key Quote # and from outside
```

One can walk on the wall of the city from the Stone Gate to the tower at the Harne Gate, through seven towers
(`features/uppe_pa_stadsmuren.md`). A stair goes up by the Stone Gate and another on the north wall. The gate at the foot of
each is open from 07:00 to 21:00. After that, O within 8 m asks the watch, and from above it opens by itself. The wall captain
Rohese Bram (`p00a4`) goes to and fro up there by day, and in the rain she stands under the roof in the corner. 15.15 is the
height of a body up there, in both cities:

```sh
tp 348.2 0.91 46.5 3; key Quote       # the foot of the stair by the Stone Gate
tp 330.5 0.91 -298.2 3; key Quote     # and of the one on the north wall
tp 351.7 15.15 55 30 -8; key Quote    # along the wall, with the cathedral
tp 349 15.15 -5.5 0; key Quote        # before the first tower door
tp 283 15.15 -463.2 78; key Quote     # under the roof in the north-east corner
tp 50 15.15 -469 100 -6; key Quote    # the end, at the tower of the Harne Gate
```

With the shipped 3600 s day a game hour is 150 s at 1×, 15 s at 10× and
2.5 s at 60×, and `sleep-sim` counts unscaled seconds. Nobody walks faster at
60×: a whole Lamplight passes in 7.5 s there, so watch an errand at 1×.

The Tallage pawnshop (M8) is two properties that meet only upstairs, on the
square's north side at x -196.3..-181.3, z 19.6..46.6. The pawnshop, plaster
and timber over stone, has a shop one step up behind its street door
(`tallage_shop_door`, shut, no lock), the pawn counter, and a stone stair up
to the pledge loft (the pledge rack and the private desk). Through the party
wall the service door (`tallage_service_door`, shut; the `pledge` key fits
it) gives on to the comparison room (the comparison table) in the stone house
behind, whose court door (`tallage_court_door`, open, so a cry at the table
is heard in the court) lets out on to a covered stone stair down into the
court. Four walls close that court, so on foot the street door and the court
stair are some 250 m apart: west along the front, round the toll-house and
down the Gaunt-salt lane. Nobody's walk from street to street goes through
the house. NPCs pass shut unlocked doors; you press O, within 2 m of the
doorway's middle. In the shipped case the service door is Lise Copp's: O
opens it to you only on her leave, a day's, which `key KeyH` asks from the
loft side, where her counter is in earshot, and which she withdraws for good
once she knows of the catch or a finding against Corin.
 A cry at the table goes out by the court door and carries
as far as it would that way round, so not to the hoist yard; the street joins
no two buildings, so with the street door open the shop still does not hear
the room, nor reach into it. On foot:

```sh
tp -197.9 0.91 35 -90; key Quote      # before the street door (O opens it)
tp -193.5 1.1 44.3 35; key Quote      # behind the pawn counter, facing the door
tp -189.75 1.1 42.9 0; key Quote      # the shop stair's foot, facing up it
tp -189.95 4.24 33.2 -90; key Quote   # the loft side of the service door
tp -180.55 4.24 31.6 0; key Quote     # the court landing, facing down the stair
tp -209 3 39.8 -90 12                 # the hoist, from the square in front
```

The hoist on the front keeps the clock (`cathedral_sim::hoist`): from 07:00 to
18:00 a load leaves the loading stone every 22 clock minutes, rises for 12
(30 s at 1×) to the hatch, hangs there 2, comes down in 6 and rests 2; the
last lift leaves at 17:38. Twelve `sleep-sim 5; shot` steps at 1× cover a
cycle. Lise Copp (`fl5cp`) keeps the pawn counter; Osanne Sedge (`p004s`) the
counter's end until High Wick, then the pledge loft, then the comparison room
at the Waning; the salt-porter Cobb Hobbe (`fc2hb`) carries for the
comparison room at Dayspring and goes home at High Wick; Hamel Clove
(`p000s`) and Dunstan Galt (`p000r`) keep the hoist yard and the loading stone
from the Kindling, so both are at the hoist before its first lift (on a fresh
Dayspring start they walk in late that first morning, as the whole cast does).
Watch them at 1×: from the Dayspring start Lise and Osanne
come in at the street door, and so does the porter, who that first morning
comes from home rather than from his work in Gaunt Passage, up through the
loft and the service door; from Gaunt Passage he climbs the court stair. At
High Wick he goes home the nearer way, back down through the shop.
On the Lowmarket (day 5, `config.ron: smart_actors.clock.start_day`) the
Lantern Road cart (`rlant`, `clant`) stands at the Tallage.

`CATHEDRAL_CASE_PACKS=world/dev_tallage.json` lays the matter `dev_hoist`
over it (Ewart Toll reviews it at the Waning, on two sources), seeds both
tenders with the hoist's steady running, and puts the `pledge` key in your
hand. `click Case examine` facing Osanne at the counter's end asks her to walk
the upper way: she waits for the next lift, sets off as the load leaves the
stone, goes up through the service door to the comparison room and back, and
is held only if she passes every stop, is back with 8 s of the lift to spare,
and you are in earshot both as she goes and as she comes back. Stand inside
the shop, not outside its shut door:

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=1800 \
  CATHEDRAL_CASE_PACKS=world/dev_tallage.json \
  CATHEDRAL_DRIVE='wait-online; weather clear; sleep-sim 420; tp -192.4 1.1 44.3 -90 -5; key Quote; key KeyJ; click Journal tab: Case; click Case examine; sleep 3; shot asked; key KeyJ; sleep-sim 8; shot gone; sleep-sim 90; key KeyJ; sleep 2; shot record; quit' cargo run
```

`sleep-sim 420` lets her reach the counter's end from wherever Dayspring
found her; she then waits up to a whole cycle for the next lift. In one run
she was asked at 09:55, set off at 09:56 and was held at 10:02, and the
`[things] p004s's walk …` lines in `logs.jsonl` say when. To see a walk broken
off, lock the service door first, before any overlay (`tp -189.95 4.24 33.2
-90; key Quote; key KeyL`): asked at 09:58, after that lift had gone, she set
off at 10:18, was turned round in the loft, and the row read `BROKEN OFF …
they turned back before the end` at 10:23.

The Hungry Ox has a loft over its taproom (`features/implemented/eget_rum.md`), and at the end of it behind a red door the room that
Bertran (`g5brt`) lets. It is in the same place in both cities. Every key here wants the cursor, so press it before any
overlay, and with the map away. On foot:

```sh
tp -238.28 0.91 -348.67 -85; key Quote      # the foot of the stair, from the passage
tp -236.01 4.81 -342.85 -175 -2; key Quote  # the corridor, from the head of the stair
tp -233.76 4.81 -332.60 -97 -2; key Quote   # round the corner, to the red door
tp -231.10 4.81 -333.09 -175 -12; key Quote # before the door (O opens it, L locks it)
tp -232.09 4.81 -332.95 -179; key Quote     # before the licence, once there is one
tp -230.54 4.81 -331.28 -168 -11; key Quote # the room, from the door
tp -229.80 4.81 -328.03 114 -38; key Quote  # by the bed (P lies down)
tp -230.22 4.81 -330.00 97 -41; key Quote   # by the chest (U looks in)
tp -228.99 4.81 -328.50 -85 -28; key Quote  # before the table
tp -229.21 4.81 -329.89 -124 -44; key Quote # the stool with the linen
tp -220.91 0.91 -332.52 104 28; key Quote   # its window, from the street
```

Within 4 m of Bertran, `key KeyP` asks about the room, takes it, pays and pays ahead, and `key KeyH` does the other thing
that there is to do: fetch one's things after the lock was turned, or ask who owes him for ale. The line under the crosshair says what each
does and what it costs. He answers with lines of his own, also without a model. Whoever owes him is asked with P too, and so is Nan (`e9nan`).

By the bed P lies down, the wheel or the brackets choose the bell to wake at, and P again shuts the eyes. The night then goes by in some seconds of
real time, whatever the pace of the clock: give it `sleep 20`. But the first night in the room has the dream of the raven before it
(`dream` above), and so has about every third after that, for up to 210 s. `sleep 8; key Escape; sleep 3; key KeyP` wakes from the
dream, still on the pillow, and goes to sleep again without one.
On waking the city is saved in the slot `room`. In the room, a digit key holds something out, the crosshair says where it would stand,
`mouse Right` sets it down, `wheel 1` turns it, U takes it up again, and P lights or blows out a candle.

From the Dayspring start, a room with everything in it, a night, and the morning:

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=300 \
  CATHEDRAL_DRIVE='wait-online; weather clear; room let; room licence; room linen; sleep 2; \
  tp -233.76 4.81 -332.60 -97 -2; key Quote; sleep 1; shot red_door; tp -231.10 4.81 -333.09 -175 -12; key Quote; sleep 1; key KeyO; sleep 2; shot door_open; \
  tp -230.54 4.81 -331.28 -168 -11; key Quote; sleep 1; shot room_day; tp -229.21 4.81 -329.89 -124 -44; key Quote; sleep 1; shot linen; \
  key KeyT; key KeyT; sleep-sim 38; key KeyT; tp -230.54 4.81 -331.28 -168 -11; key Quote; sleep 1; shot room_night; \
  tp -229.80 4.81 -328.03 114 -38; key Quote; sleep 1; shot by_the_bed; key KeyP; sleep 3; shot on_the_pillow; key KeyP; \
  sleep 8; key Escape; sleep 3; key KeyP; sleep 20; shot morning; quit' cargo run
```

The four who sleep up there come up the stair at two in the morning and are out in the street again by half past seven. Between those, `tp -230.77 4.81 -340.89 -135 -34` looks down on Gude Mere (`p001l`) in her bed.

Round the taproom and on the loft the Hungry Ox has eleven rooms more (`features/vardshuskvallen.md`, part 9), in the same places in both cities.
Downstairs are the kitchen, the store, the dancing floor, Ede Rook's room and the brewhouse, and upstairs a second corridor that goes west from
the first, with the orange, the lilac and the long white room, and from the first corridor the brown room and the closet. Their doors
have no locks. Most are shut until somebody goes through, and O opens them. The door at the head of the stair is nailed up for good, and the line under the crosshair says so. A room is drawn only for whoever
can look into it, through one open way after the other, so a picture from a place inside a wall shows nothing. What burns there at any hour
is a few lanterns and the fires, and from the dusk on the candles are lit as well. On foot:

```sh
tp -230.00 1.65 -338.30 -74 -29; key Quote         # the kitchen, to its hearth
tp -234.97 1.03 -350.97 -161 -4; key Quote         # the store behind it, from the passage
tp -242.15 1.65 -329.76 17 -4; key Quote           # the dancing floor, to where the musicians stand
tp -240.07 1.03 -339.83 139 -24; key Quote         # Ede Rook's room, over the table for dice
tp -243.43 1.03 -347.82 55 -10; key Quote          # the brewhouse, to its copper
tp -236.33 4.81 -336.07 95 -4; key Quote           # the west corridor, from the head of the stair
tp -244.71 4.81 -335.51 103 -25; key Quote         # and its seat in the window
tp -245.91 4.81 -337.76 -48 -11; key Quote         # the orange room
tp -240.18 4.81 -338.82 44 -19; key Quote          # the lilac room
tp -242.36 4.81 -333.86 -177 -7; key Quote         # the long white room with nine beds
tp -235.52 4.81 -327.98 52 -17; key Quote          # the brown room, to its bed
tp -236.14 4.81 -332.85 39 -15; key Quote          # the closet
```

The orders pack (M7) goes over the rooms pack, in this order:
`CATHEDRAL_CASE_PACKS=world/dev_rooms.json,world/dev_orders.json` (a person
has one post, and it posts nobody the rooms pack does). Ewart Toll (`bn9et`)
reviews `dev_handcart` at the Tallage at Dayspring on Segwin Sedge's
(`p004x`) one account, and its full finding orders Gude Tarn (`p009h`) taken
to the Stone House. The Stone keeper Ede Clove (`p009w`) reviews
`dev_handcart_found` at the Waning on Noll Skell's (`p008d`), and its finding
recalls that order. The pack also offers two agreements, each taken up beside
its payer: `dev_debt`, the miller (`e7mil`) paying you 3 sparks at the Waning,
and `dev_hush`, Jonet (`p009g`) paying 2 at the Waning so long as you lodge
nothing more on the handcart before then. Lodging anyway breaks it, and her
word against you stands on the HUD.

`CATHEDRAL_CASE_PACKS=world/dev_rooms.json,world/dev_aftermath.json` is M10's
pack. Tell the milk seller Renna Fitch (`p008y`) Jonet's warning and she
offers her hush (two sparks paid on agreeing) and her amends to the
cheesemonger Clemence Quern (`p0091`), taken up beside Renna. Once the First
Seat (`p009p`) finds the matter, its word offers Clemence's favour (carried to
the hall's shelf) and withdraws her leave to pass `dev_door_b`, which she owns.


Under its matter an order reads `ORDER against <subject> — <STATE> —
<officer>`, then one dated line per step (`SEARCHING — 14:05 on day 3 —
through the inner door, under the order`), and each new step is toasted.
REQUESTS gains a row per order (`PENDING` while issued, received or
suspended, `UNDER WAY` from assigned to escorting, `ACCEPTED` committed,
`DONE` discharged) and a row per agreement (`PENDING` offered, `ACCEPTED`
made, `UNDER WAY` a favour called in, `DONE` kept, `BROKEN OFF` broken), and an
AGREEMENTS block lists the agreements with `Agree to this` (`Bring them to
agree` between two of the cast) beside any still offered.

No drive action stages an order: a finding gives it at the reviewer's bell.
Lodge on day 2, run at 60× to just short of day 3's Dayspring, and watch at
1×, because the law walks at its own pace. In one run the order went from
mouth to mouth to a wall guard by 10:00; he walked to the dev building, went
through the locked inner door at 14:05 and seized Gude there, and committed
her at the Stone House at 15:32, held until the next Dayspring. Who gets the
word, and when, changes from run to run: in another a guard had it at 10:56,
met her outside at 15:08 and committed her at 16:26. Those were runs in the
level city, and the waits below are timed for its longer ways. It takes about 35
minutes of real time under the build cap:

```sh
CATHEDRAL_CITY=level CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=3000 \
  CATHEDRAL_CASE_PACKS=world/dev_rooms.json,world/dev_orders.json CATHEDRAL_DRIVE_RES=1280x1800 \
  CATHEDRAL_DRIVE='wait-online; weather clear; shot warm; key KeyJ; click Journal tab: Case; frame p004x 3; sleep 1; click Case ask: dev_handcart; frame p004x 3 90; sleep 1; click Case ask: dev_handcart; frame p004x 3 270; sleep 1; click Case ask: dev_handcart; sleep 2; click Case account: dev.handcart p004x; frame bn9et 3; sleep 1; click Case lodge: dev_handcart; sleep 1; frame e7mil 3; sleep 1; click Case agree: dev_debt; sleep 2; shot lodged; key KeyT; key KeyT; sleep-sim 58; key KeyT; sleep-sim 70; shot issued; sleep-sim 1250; shot escorting; sleep-sim 350; shot committed; key KeyJ; frame p009h 3; sleep 1; shot in_the_cell; key KeyJ; click Journal tab: Case; key KeyT; key KeyT; sleep-sim 40; key KeyT; sleep 2; shot discharged; quit' cargo run
```

`Case ask` asks whoever the crosshair rests on, and a camera framed against a
wall finds nobody; the broker stands among the Tallage's timbers, so the run
asks him from three sides. `sleep-sim 58` at 60× from a lodging at about
07:10 stops near 06:35, so the review is held at 1×; one second of
`sleep-sim` there is 24 game minutes.

The other D07 situations are staged with the stand-ins once the order is
assigned: `seize <the order's officer> -> <anyone>` calls him away, four
seizures fill the city's cap (SUSPENDED, the law holds as many as it can),
and `seize <another officer> -> p009h` holds Gude for another matter
(SUSPENDED, already held). Lodging `dev_handcart_found` with Ede Clove on the
order's own morning recalls it at the Waning. In the level city every way to the
dev building passes the Stone House, so the recall meets the guard walking Gude in, or
finds her in the cell, and frees her (DISCHARGED, recalled); a recall held
earlier in the day would reach him on his way out and stand him down.

In the shipped case Corin Copp (`fc9rn`) carries the pledge packet from the
loft rack to the private desk at Lamplight, and the camera decides whether you
see him (within 30 m and 35° of where it looks, no wall or shut door between).
A take made in sight starts a watch on the Case tab; the put holds it, giving
you your own lodgeable account (`DONE — You watched …`), and a wall, a glance
away, an open journal or a handoff breaks it off (`BROKEN OFF — … passed
behind a wall …`). From eye A, at the loft's south end, every step is seen;
from eye B in the comparison room (`tp -187.25 4.235 31.25 142 -2`, with the
service door open on Lise's leave) the carry passes behind a wall. From a
Dayspring start:

```sh
CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_TIMEOUT=3000 \\
  CATHEDRAL_DRIVE_RES=1280x1800 \\
  CATHEDRAL_DRIVE='wait-online; shot warm; weather clear; key KeyT; key KeyT; sleep-sim 26.5; key KeyT; sleep 1; tp -194.5 4.235 30.25 182 -4; key Quote; sleep-sim 150; key KeyJ; click Journal tab: Case; sleep 1; shot watched; wheel 1000; sleep 1; shot watched_end; quit' cargo run
```

`CATHEDRAL_SHOT=<name> cargo run` is shorthand for a single
`wait-online; sleep 2; shot <name>; quit` — pair it with `CATHEDRAL_HEADLESS=1` and one
command gets you a screenshot with nothing on screen at all. For runs without
network/API keys set
`smart_actors.fake_backend: true` in config.ron — or export
`CATHEDRAL_FAKE_BACKEND=1`, which forces it without editing the file.
Other perf/dev env levers: `CATHEDRAL_HEADLESS=1` (never map the window; see
the top of this file) and its `CATHEDRAL_HEADLESS_AUDIO=1` companion,
`CATHEDRAL_PERF=1` (frame-time recording +
vsync off; see `features/implemented/performance_improvements/findings.md`. A drive that goes from `tp` to
`tp`, with some fifteen seconds at each, is read place by place with `scripts/perf_places.py SESSION`: the
frame, what the passes and the shadow maps take of the graphics card, and which seconds do not count because
the computer itself was slow),
`CATHEDRAL_CITY=level` (the city on level ground, in place of `terraces`, the one
that climbs; `config.ron: city` for one run. The level one has its saves in `saves`,
the other in `saves/terraces`; `scripts/provspel/prova.sh` takes a built game up and
down the great stair on foot),
`CATHEDRAL_WHOLE_SHADOWS=1` (within the cathedral and the Hungry Ox, draw into the shadow maps also
what casts no shadow in sight, for measuring and for laying two pictures side by side; `sun` or `lamps`
for those alone, and `ox` only within the Hungry Ox),
`CATHEDRAL_BANKS_IN_RAIN=1` (march through the two fog banks in thin mist and in the rain of
`weather rain` too, as before, to measure what it takes) and `CATHEDRAL_NO_VOLUMETRIC_FOG=1`
(never, not even in fog),
`CATHEDRAL_BARE_SKY=1` (for measuring, or to lay two pictures side by side: a clear sky is empty, without the clouds of
`scripts/sky/clouds.py`, and the two grey sheets are drawn under any sky, as before. The line `[weather] CATHEDRAL_BARE_SKY` in the log
says that it took),
`CATHEDRAL_DARK_HAZE=1` (to lay two pictures side by side: the haze of a fair day is as dark as before, from a tower a band between
the city and the sky, and the gold in it after sunset as narrow. The line `[weather] CATHEDRAL_DARK_HAZE` in the log says that it took),
`CATHEDRAL_FAIR_HAZE=1.25` (to try how light the haze of a fair day is to be: so many times the light that it had, from 1 to 2, where the
game has 1.44. The line `[weather] CATHEDRAL_FAIR_HAZE` in the log says that it took),
`CATHEDRAL_NAMESAKE=1` (make certain that a shadow view of the sun gets the number of the
camera, as chance may do at any start: all shadows are to stay) and `CATHEDRAL_NAMESAKE=stay`
(leave it so, and whatever is only drawn near by, as people are, loses its shadow: what Bevy
does without `src/scene/namesake.rs`; look towards the sun or across it, for with a low sun
behind you the wrong place is so near that people keep theirs; the log says when it took),
`CATHEDRAL_SPENT_VIEWS=1` (for measuring only, and nothing looks different: a lamp with shadows that is hidden keeps its
six shadow views, and the renderer goes through them in every frame, as Bevy does without `src/scene/spent.rs`. The lantern
of the player burns behind the opening picture, so that is every run. With `CATHEDRAL_PERF` the line `[sets]` in the log
says how many `views of lamps` there are, and the line `[shadows] CATHEDRAL_SPENT_VIEWS` says that it took),
`CATHEDRAL_DRIVE_RES=1920x1080` (drive window resolution — a drive window asks
to be non-resizable, which on a tiling WM does not always get you the size you
asked for but does stop it changing between runs; check the PNG's dimensions
before comparing two shots pixel for pixel),
`CATHEDRAL_NO_ACTORS=1` / `CATHEDRAL_NO_WEATHER=1` (ablation),
`CATHEDRAL_NO_VOICE_DIRECTIONS=1` (the cloud voices all speak in their ordinary tone, as before, and the prompt does not name `how`),
`CATHEDRAL_PLAIN_MATERIALS=1` (for measuring only, and ugly: the streets, walls, roofs,
Ilvane's flags and the turf of Saint Maren's keep the plain `StandardMaterial` they were built
in, on the same shapes; `=2` leaves the kinds `Ground`, `Walls` and `Flags` unregistered as
well. A line that begins `[gator] CATHEDRAL_PLAIN_MATERIALS` in the log says that it took),
`CATHEDRAL_OWN_GROUPS=1` and `CATHEDRAL_OWN_MATERIALS=1` (for measuring only, and nothing looks
different: the first gives every material of those kinds a bind group of its own, and the
second every kind of ground and of wall a material of its own, also where one does for
several. The line `[gator] … kinds of ground in … materials` in the log says what a run has),
`CATHEDRAL_COARSE_STONE=1` (for looking only: the stone of the common houses has the picture of the fieldstone
as before, three times as coarse, to lay two pictures side by side),
`CATHEDRAL_NO_RUTS=1` (for measuring only: the streets without the ruts of the wagons, the lime under the Stone Gate and the ground
trodden to earth before the gates of the Cut; the slabs of the Cut and of Tanners' Slip stay),
`CATHEDRAL_NO_LANTERNS=harne_road,the_cut` (leaves out the lanterns of the streets with these files, on
iron arms and in the stalls, `src/city/hung_lanterns.rs`, to measure what they cost; `maps` for those by the maps of the roads, `all` for every one. They burn from
the dusk to 21:00, as those of Tanners' Slip do, so a picture of them is taken between 19:30 and 20:55),
`CATHEDRAL_NO_FRONTS=harne_road,the_cut` (builds the streets with these files in `assets/places`
without the fronts of `src/city/fronts.rs`, as they were before, to measure what each costs; `all` for every one),
`CATHEDRAL_PLAIN_ROOFS=1` (for measuring only, or to lay two pictures side by side: every ordinary house has the plain gable of
`add_building_roof` in place of its own roof, `src/city/roofs.rs`, and all have the tiles that they had. The rain falls as before, too),
`CATHEDRAL_NO_SHEER=1` (for measuring, or to lay two pictures side by side: no light goes through the awnings, the washing, the sails and
the banners, as before) and `CATHEDRAL_SHEER=0.3` (to try another strength than the 0.4 of `src/city/sheer.rs`, from 0 to 0.7. The line
`[sheer]` in the log says which it is, and how many meshes the light goes through),
`CATHEDRAL_NO_TANNERS=1` (for measuring only: the houses of Tanners' Slip and their lanterns are not drawn, but still stop
whoever walks into them. The line `[tanners]` in the log says that it took),
`CATHEDRAL_NO_LOFT=1` (for measuring only: the tenter loft over the fifth and sixth cloth halls is not drawn, nor the louvres before it.
What stops a body there stops it all the same. The line `[loft]` in the log says that it took),
`CATHEDRAL_NO_OX_ROOMS=1` (for measuring only: the eleven rooms behind the public room and on the loft of the Hungry Ox are not drawn, nor
their doors. What stops a body there stops it all the same. The line `[ox]` in the log says that it took),
`CATHEDRAL_OLD_GATES=1` (for measuring, or to lay two pictures side by side: the great gates are the plain boxes and planks that they were,
`src/city/gates/works.rs`. What stops a body is the same with it and without. The line `[gates]` in the log says that it took),
`CATHEDRAL_OLD_WALL=1` (the same for the wall of the city and its towers, `src/city/wall_stone.rs`. The line `[wall]` in the log says that it took. The Reed Postern
is walled up then),
`CATHEDRAL_RIVER_GATE=0.5` and `CATHEDRAL_STONE_GATE=0.5` (for looking only: the leaves of that gate are held half open. 1 is open, and 0 is
shut, at the River Gate with the bar down. What stops a body, the sounds and the clock do not ask),
`CATHEDRAL_WOOL_GATE=0` and `CATHEDRAL_HARNE_GATE=0` (the same for the grates of those two, `src/city/gates/grates.rs`, but what stops a body
goes with them, as it does with `CATHEDRAL_REED_POSTERN=0`, the door of the Reed Postern, `src/city/gates/postern.rs`),
`CATHEDRAL_NO_GREEN=1` (draws nothing of the new houses and the wares on Maren's Green, `src/city/green.rs`, to measure
what they cost. Their solids stay, and so does the hole in the wall of the warehouse),
`CATHEDRAL_NO_WEST=1` (draws nothing of the ruin, the bridge and the poles on the open plots inside the western wall,
`src/city/west_field.rs`, to measure what they cost. Their solids stay. The fronts about them have `CATHEDRAL_NO_FRONTS=west_field`),
`CATHEDRAL_OWN_LAYOUTS=1` (for measuring only, and nothing looks different: each mesh of the
city tells only what it needs of its corners, so that the renderer has more sets to prepare. With
`CATHEDRAL_PERF` a line `[sets]` in the log says every fifth second how many there are),
`CATHEDRAL_OWN_CLOTHES=1` (the same for what people wear: each of the sixteen materials of their
clothes and hats has a bind group of its own. The line `[figures]` in the log says which it is),
`CATHEDRAL_FINE_EVERYWHERE=1` (for measuring only: no mesh of the city has a simple shape from 120 m on,
`src/city/afar.rs`; `=2` takes back only what came last, the ground in larger pieces and what the
builders of the houses say is small, and `=3` only the Lanthorn, which has its finely cut stone and scaffold also from
250 m on. The line `[afar]` in the log says how many have one, and which it is),
`CATHEDRAL_NO_SKINNERS=1` (for measuring only: Skinners' Court and Malt Passage are not drawn, nor their lights. What stops a body
there stops it all the same),
`CATHEDRAL_ALL_TANGENTS=1` (for measuring only, and nothing looks different: the meshes of the
places keep their tangents also where no relief asks for them. The line `[tangents]` in the log is
missing then),
`CATHEDRAL_FOUR_BUILDERS=1` (for measuring only: four threads build the programs of the graphics card at the start, as
Bevy has it, and not twelve. Only the first run of a new version has many to build),
`CATHEDRAL_LATE_SKY=1` (for measuring only, and nothing looks different: the renderer is not told from its first frame on
that the camera gets the light of the sky, which comes most of a second later, and builds the programs of the whole view
twice. `src/opening.rs`. A line that begins `[opening] the programs are not told` in the log says that it took),
`CATHEDRAL_KEEP_PICTURES=1` (for measuring only, and nothing looks different: the renderer gets a copy of every picture and
the game keeps its own, most of a gigabyte, `src/materials.rs`. The line `[pictures]` in the log says that it took),
`CATHEDRAL_EXTRA_NPCS=n` (`config.ron: smart_actors.extra_ambient_npcs` for one
run — n generated ambient citizens spread over the walkable city, 0..=20000, on
top of the ~500 authored ones; 0 is the shipped city. Measured on this machine
in the level city at 1280x720: p50 frame 7.2 ms at 0, 9.4 at 500, 16.8 at 2000, 36 at 5000 and
204 at 20000, where the engine pump — the sim, not the puppets — is 179 ms of
it. `cathedral-headless --extra-ambient n` is the same knob with no renderer in
the way),
`CATHEDRAL_ALL_LABELS=1` (for measuring only, and nothing looks different: everybody in the city has a name and three
dots on the screen, hidden, and so has every box of the `B` layer. Bevy lays out hidden nodes too, in every frame.
Without it only who is within some 40 m has a label, `src/smart_actors/actors.rs`. The line `[labels]` in the log says
that it took),
`CATHEDRAL_NO_WORK_POSES=1` (for measuring: those who work in the open houses of Cinder Row and the Draper's Reach
stand there with their hands at the belt, as before, and without tools, `src/smart_actors/body/at_work.rs`. The line
`[work]` in the log says that it took),
`CATHEDRAL_NO_FOOTING=1` (for measuring: everybody stands straight on both legs, as before, and not in one of the five ways of
`src/smart_actors/body/footing.rs`. The line `[footing]` in the log says that it took),
`CATHEDRAL_LANTERN_SHADOWS=0` (for measuring, or to lay two pictures side by side: the lantern in the player's hand throws no
shadows, and its shadow map is not drawn),
`CATHEDRAL_NO_LOADS=1` (for measuring: those who bring planks, sacks and pails from Coswald's Yard to the works go with
empty hands, `src/smart_actors/body/loads.rs`. The line `[loads]` in the log says that it took),
`CATHEDRAL_NO_MUSIC=1` (the four at the Hungry Ox and Colm Sedge with his hurdy-gurdy stand there and are silent, and nobody is told that
they could play. The line `[music]` in the log says that it took; `cathedral-headless` has it too),
`CATHEDRAL_NO_VISITS=1` (for measuring: none of the extra residents goes on an errand between the bells, and none of those who
stand together changes places with a neighbour, `crates/cathedral-sim/src/round/residents/visits.rs` and `turns.rs`; `cathedral-headless` has it too. The line `[visits]` in the log says that it took),
`CATHEDRAL_SKY_WITHIN=1` (for measuring only: those in the room of the Hungry Ox keep the blue light of the sky,
and the room has no lamps for them, `src/smart_actors/body/firelight.rs`),
`CATHEDRAL_BODY_LINEUP=1` (stand four ranks of puppets on the open paving
before the west front, in the authored rest pose and untouched by the sim, for
A/B-ing the NPC models themselves: 14 for the clothes at z 100, 7 outfit
classes × 2 builds, viewed with `tp 0 0.95 96.6 180` or from behind with
`tp 0 0.95 103.4 0`; the 38 heads bare at z 93 (`face_00`–`18`) and 89.5
(`19`–`37`), 0.62 m apart from x −5.58, and the nine hats on two heads each at
z 86. `CATHEDRAL_BODY_LINEUP=6` adds five more ranks of clothes behind the first, at z 104 to 120, to
show the ways in which people of one class dress. Heads and hats face the noon sun, so stand at z + 1.8 with yaw 0:
`tp -4.34 0.95 94.6 0` has the first five. `tp` sets the body, and the eyes are
0.65 m above it, so 0.95 looks a grown person in the eye). NOTE: drive scripts exercise
the real handlers, so e.g. clicking a backend pill persists to config.ron —
back it up first if that matters.
