# cathedral-sim — the authoritative character simulation

The world, the prompt format, the action parser and the NPC turn scheduler.
Pure: no clock, no threads, no network, no filesystem, no Bevy. It is driven by
one call — `Engine::poll(now, commands) -> Vec<EngineMessage>` — and it reaches
the outside world only through the `Cognition` / `Transcription` / `Tts` traits,
whose results come back as plain values. That is what lets the same engine run
inside the game (`src/smart_actors/local_engine.rs`) and inside the headless
runner (`cargo run -p cathedral-backends --bin cathedral-headless -- --fake`),
and what makes every test here deterministic and offline.

This crate is the port of the old Python sidecar (`prompt_playgound/server.py`,
`sim.py`, `prompt.py`, `scheduler.py`), which is deleted. Where a behaviour
looks arbitrary, it is usually Python's, preserved on purpose — the comments say
which line it came from.

## How a turn works

NPCs near the player take autonomous turns in a significance-weighted stream;
anyone the player cannot see, hear or talk to enters it only when speech or a
nearby event wakes them (see *Who gets an idle turn* below). Each turn:

1. `prompt::render_prompt_and_drain` renders the character's full sheet
   (backstory, location, visible people, held items, memories, goal) plus a
   `since_your_last_turn` section drained from that character's **inbox**. The
   sheet is markdown (`**you_hold**:` over `- fzbn9 fish` bullets — about half
   the tokens of the JSON it replaced); the template is
   `assets/prompts/turn.j2`; the strings are `assets/prompts/strings.toml`.
   Nothing about the LLM text format lives anywhere else.
2. The prompt goes to the provider as one stateless call — no provider-side chat
   history. Each character carries a bounded `recent_history`
   (`RECENT_HISTORY_MAX_ENTRIES` = 32 entries) of received speech, heard sound
   percepts, and its own lines; a line repeating the newest entry coalesces
   into it with a running count (`… (3 times now)`), so a percept barrage
   cannot flush real dialogue out of the window. The two fields never
   overlap: a percept is *pending* while unread, appears once as
   `since_your_last_turn`, and graduates into `recent_history` when that turn
   **succeeds** (a failed turn re-queues it as new). `memories` and `goal` are
   the only durable state, so the prompt tells the model to use
   `remember`/`forget` deliberately.
3. The reply is parsed as `VERB {json}` lines (`prompt::parse_reply`) and each
   action is applied to the world (`apply_action`).

Invalid reply lines and failed actions become `system:` lines in the actor's own
inbox, so the model can self-correct next turn (and are echoed as
`EngineMessage::Diagnostic`).

**Hearing** has one authoritative recipient calculation within 20 m (full 3D
distance, inclusive boundary, stable `(distance, id)` ordering). Every recipient
id is retained in the structured event the game consumes; LLM-controlled
recipients additionally get a prose inbox line. The player is never scheduled, so
his inbox never accumulates. Fresh player speech queues its probable addressee
in a protected FIFO reaction lane: NPC-to-NPC handoffs cannot overwrite it, and
background speech outside the player's earshot cannot hold its completed reply.

**Conversation continuity (`conversation.rs`).** Typed and transcribed speech
use one policy: an unambiguous initial vocative or open group cue, sustained
gaze (0.65 s, with samples at most 1 s apart), the player's warm exchange,
a recent NPC invitation, then the nearest listener. Every candidate must still
be present and inside the utterance's physical hearing set. Player engagement
owns the exchange; another NPC addressing the player cannot take it over.
Reciprocal speech keeps the chosen exchange warm for 30 s; unaccepted invitations
last 10 s. Movement and the stage keep their existing conversation protection.

The host sends `PlayerAttention` after focus updates and before forwarding typed
speech, and `PlayerUtteranceStarted` on microphone onset for both STT backends.
`PlayerAudioBegin` provides a fallback capture for streamed/headless hosts.
The utterance carries frozen attention through STT; a monotonic utterance token
prevents old completions from replacing a newer player choice, including group
speech handled at the same poll time. At most eight onset captures survive for
120 s; cancellation, silent audio and failures release them. Hearing continues
to use the existing recording position semantics and the listeners present at
delivery. Extremely delayed captures discard their attention evidence.

Each delivered speech percept includes its own `[Conversation: ...]` suffix,
using `strings.toml`'s conversation prose. It follows that line through inbox,
retry and history, never through a rendering of current partner state. Names
use the hearer's perspective; an unseen target's id is omitted, and newcomers
receive no earlier dialogue or claim to have witnessed it. Prior-witness memory
is capped at 128 ids; omitted witnesses receive the conservative newcomer label.
Group cues give the nearest LLM listener a protected reaction and everyone else
an ordinary, ungated handoff, so one `wait` cannot swallow a group question and
a fresh player follow-up can preempt the remaining group turns.

The language cues are intentionally conservative English prefixes: initial
`Name,` / `Name:` or common `Name can/do/are you...` forms, and explicit openings
such as `Does anyone...`, `Everyone,` or `Both of you,`. First names must identify
one listener unambiguously. Quoted, reported and noninitial name mentions do not
redirect. Other phrasing remains a model judgment; an unnamed acceptance of an
interjection needs sustained gaze to reliably switch an established exchange.
There is no provider classification call or mechanical ban on bystander speech.

**Unknown people.** Each character has a `knows` set of character ids. People
outside it render as `(unknown - you don't know the name of this person)` in
`you_see` and as `a stranger (id <id>)` in heard events. `perception::identify`
is the single place this perspective rendering happens. There is no introduction
verb: characters introduce themselves in speech. A human observer who hears a
speaker say their own full name learns that identity in `knows`; NPC listeners
keep introduced names as memories (the prompt tells them to).

For the shipped cast, the player begins knowing all major/minor figures by
reputation and no ambient names. `PlayerKnowledge::Everyone` is retained for
headless/developer use (`cathedral-headless --know-everybody`). Provider requests
cap output at 1,200 / 700 / 350 tokens for major / minor / ambient turns.
Significance itself never enters the prompt.

## Who gets an idle turn (`attention.rs`)

Three lanes select the next actor, and only one of them is a clock:

| Lane | Fires because | Gated? |
|---|---|---|
| player reaction | the player spoke | never |
| priority slot | an addressed `say` or an audible sound reached them | never |
| round robin | time passed | **yes** |

The round robin is restricted to the **stage**: the LLM actors within
`radius_m` (32 m, wider than the 20 m hearing radius on purpose) of the player,
nearest first, capped at `max_actors` (6), plus whoever the player is currently
in an exchange with — a partner keeps a reserved seat for 30 s after the last
targeted line either of them addressed to the other, so backing out of the radius
mid-sentence does not cut them off. The engine recomputes it once per poll, next
to `floor_busy` and for the same reason (D20).

Alone in a field this costs **nothing**; before the gate the rotation spent ~1,100
provider calls an hour regardless of where the player stood. Ambient NPCs remain
reachable by speech and by sound anywhere in the city — those lanes are ungated,
and they are the only way an ambient NPC ever thought in the first place.

Two further gates ride on the round robin, both in `attention.rs` and both
`config.ron`-revertible under `idle_cognition`. **`Novelty`** (`require_news`)
demands that something have *happened* to an on-stage actor since their last turn
— a non-empty inbox, or a changed set of ids within their 20 m — because a turn
that ends in `wait {}` changes nothing and would only buy another one.
**`CuriosityConfig`** (`curiosity`, `curiosity_scale`) then asks whether they are
someone who would *say* anything about it: derived from the lore sheet's age,
trade and standing, overridable by an authored `curiosity` in the character's own
JSON, and calibrated so ~20% of the people you walk past think about you at all.
Curiosity applies **only** to the changed-context branch — a non-empty inbox is
never rolled — so an aloof NPC never opens, but always answers. The roll is a pure
hash of `(actor, context, meeting)` and never a fresh draw: the engine polls at
60 Hz, and a re-drawn 20% is a certainty within a frame.

The weights change meaning with the gate, so there are two orders.
`background_turn_order` (Major ×4 / Minor ×1 / **Ambient ×0**) answers "who, out
of 500 people, deserves scarce global compute?". `stage_turn_order` (Major 3 /
Minor 2 / **Ambient 1**) answers "who, out of the six people in front of the
player, thinks next?" — where the ambient market crowd *is* the scene, and the
completion caps above keep their turns cheap instead. `EngineConfig::idle_mode`
picks one at construction and defaults to `All`, so the tests and the headless
runner keep exercising the full cast without faking proximity;
`config.ron: idle_cognition.mode` puts the game on `"stage"`, and
`cathedral-headless --stage` opts in when the gate itself is under test.

No idle turn starts while the player is composing an utterance — microphone hot,
STT in flight, or inside the router's grace window (`SpeechRouter::player_composing`).
The scheduler cannot preempt a provider call once it is out, so the only way to
keep the player's words from queueing behind two seconds of some irrelevant NPC's
thinking is to not start that turn. The protected reaction lane is the one
exception and still fires immediately.

**Known consequence.** With the gate in and nothing behind it, the city outside
the stage stops moving: no errands, no autonomous movement, no gossip. That is
the accepted trade, and it promotes the non-LLM behavior layer from a
nice-to-have to a dependency.

## Actions

One action per line, `VERB {json args}`, optional `# comment` after. Omitting a
key and passing `null` mean the same thing. `item_id` takes ids only — a name
like `"fish"` is an error, never a fallback.

- `say {"target": "<id>", "text": "..."}` — an LLM target's inbox gets "said to
  you", LLM bystanders get "said to X". Omitted/null `target` broadcasts within
  20 m. An invalid or out-of-range explicit target is an error and never falls
  back to broadcast.
- `offer_item {"item_id": "<id>", "target": "<id>"}` — offer a held item; it
  stays in the giver's `holds` until accepted. Omitted/null `target` = broadcast
  (anyone within 4 m may accept, first wins). Re-offering replaces the pending
  offer, and a nearby jilted target gets a `retract_offer` event.
- `accept_offered_item {"item_id": "<id>"}` — take an item offered to you (or
  broadcast) by someone still within 4 m; moves it giver → you, clears the offer.
- `decline_offer {"item_id": "<id>"}` — turn down an offer targeted at you; the
  giver keeps the item. Broadcast offers can only be ignored.
- `retract_offer {"item_id": "<id>"}` — withdraw your own pending offer.
- `eat {"item_id": "<id>"}` — consume one uncommitted unit of a held edible
  stack. Offers and transform reservations remain promises: if no unit is free,
  eating fails with `item_committed` until the offer is retracted or replaced.
- `make_sound {"sound": "<id>"}` — freely make a bodily noise from
  `assets/sounds/catalog.toml`; only rows with `actor_emittable = true`.
  Sounds requiring objects or fixtures come from the simulation actions that
  use them; gargling requires the `gargle` action with a mouthful of drink.
- `go_to {"place_id": "<pl_…>"}` / `go_to {"person": "<id>"}` — set a travel
  *intent*; it moves nobody (M5, `features/implemented/movement/05_the_llm_seam.md`). The
  behaviour ladder (`round.rs`) walks it as a rung between thirsty and the
  round; the intent expires on a route-derived real-seconds budget and the
  pressing needs preempt it — arrival and every lapse are percepts, and both
  grant the priority-lane nudge an addressed `say` gets. `place_id` takes an
  opaque handle from the sheet's `places_you_know` (the per-actor wayfinding
  whitelist in `CharacterState.places_known`, resolved against
  `World.places` — see `places.rs`); a person target must currently be in
  `you_see`, and losing sight degrades the follow to their last-seen spot.
  Errors: `unknown_place`, `no_route` (`too_far` is reserved until the hunger
  need exists).
- `stop {}` — abandon the current `go_to`; self-initiated, so no percept.
- `tell_way {"person": "<id>", "place_id": "<pl_…>"}` — teach someone within
  earshot a way you hold: the id is written into *their* `places_known` (the
  sheet is the model's memory) and one inbox line tells them. Targeted, never
  broadcast; eavesdroppers learn nothing.
- `point_on_map {"place_id": "<pl_…>"}` — lay a finger on the map that the player
  holds out, on a place you know; the player has it on their map, and its name.
  Listed only for a reader of the map (below).
- `agree_to_meet {"place_id": "<pl_…>", "when": "now|<an office>"}` — promise the
  player to be at a place at a bell, from the Kindling to Lamplight. Only a promise
  made with this verb takes them there.
- `recount {}` — put what you just told the player about a matter on record as
  your account of it (see Inquiries below). It takes no arguments: it records
  the inquiry facts seated on this turn's sheet, so a reply cannot recount what
  its speaker does not hold. The row is listed only for a holder who is asked
  within the player's earshot, and the verb is refused without a `say` in the
  same reply.
- `remember` / `forget` / `set_goal` — the durable state. `set_goal
  {"goal": null}` clears it back to the `"None"` sentinel.
- `wait {}` — deliberately take no world action when speaking would only repeat
  the recent history. Scheduler `wait`s are not appended to the transcript.

Pending offers live in `World.offers` (item id → giver/target) and are rendered
on the sheet every turn as `you_offer` / `offered_to_you`, because inbox events
alone would be forgotten. Offer inbox events are past-tense history with no
accept hint — they can be stale by the time they are read (someone earlier in the
round may have taken a broadcast offer); the accept syntax appears only in
`offered_to_you`, which is always current. Full design:
`features/implemented/giving_things.md`.

A targeted offer also ends **by itself** when the two drift more than
`OFFER_LAPSE_RADIUS_M` (20 m) apart: `actions::lapse_distant_offers`, swept once
per `Engine::poll`, emits a `lapse_offer` world event and tells both parties why
(`features/implemented/offer_lapse.md`). It is not a verb — no reply can ask for
it — because past 20 m neither party *can* answer an offer that accept and
decline both need 4 m for, and the units stay committed against eating or
selling until something resolves it. Broadcast offers never lapse: they name
nobody to drift from.

## The map in the player's hand (`city_map.rs`)

`World.city_map` has what the player holds out: the map up or away, the finger on it, whoever last
pointed back, and the meetings. The host tells it (`PlayerMap`, `PlayerMapFinger`, and `PlayerMapOver`
for the name under a finger that is not laid down, which nobody but the player sees) and gets
`EngineMessage::CityMap` back when something in it has changed.

- **Readers** are at most three people with a model, within a hand's reach and on the same side of the
  wall. They are told where the finger lies, in `since_your_last_turn`, with the player's words or when it
  is lifted, at the latest 4 s after it was laid down. Then the one the player faces gets a turn even if nobody said
  anything. A finger that lay for less than half a second only passed by. To see a place on the map is
  to know the way there, as with `tell_way`.
- **The finger** means the nearest named place: on it within 25 m, else near it. Homes are never named.
- **The prompt** has `map_before_you` and the two verbs only for a reader, and `agree_to_meet` for one
  more game hour after the map is gone. Without a map it is the same as before, byte for byte
  (`the_sheet_has_the_map_only_while_it_is_held_out`).
- **A meeting** is one for each person, and a new one takes the place of the old. The round walks it
  right after the dated errand: they set off in time to be there at the bell, wait two game hours, and turn to the
  player who comes within 12 m. Curfew, custody, an order, food and water go before it. It is saved (checkpoint
  format 9); the map and the finger are not, so a load puts the map away.

`FakeCognition` points when it is asked where a place is, and agrees when it is asked to meet here.

## The player's lantern (`player_lantern.rs`)

`World.player_lantern` has where the player's own lantern is (at the belt, in the hand, or standing somewhere) and whether it
burns. The host plays it and tells (`EngineCommand::PlayerLantern`), and gets `EngineMessage::PlayerLantern` back when something in
it has changed. `LanternView.acts` counts what the host has told, so that it knows an old answer from a new one.

- **The prompt** says that the player holds a lantern, and whether it burns, to whoever stands within a hand's reach of it. Until
  the player has taken it up once, every sheet is the same as before, byte for byte.
- **`give_light {}`** is listed for those of them who have a flame of their own (they are out after dark, when people carry lanterns,
  or sit in the Hungry Ox), and only while the player's is out. They may say no. The flame is then the host's to keep: a run or a
  storm puts it out there.
- It is saved (checkpoint format 9). One that has stood somewhere since before the last morning is back at the belt, unlit, when it
  is asked for from afar.

`FakeCognition` gives a light when it is asked for one.

## The room above the Ox (`tenancy.rs` and its neighbours)

The player can rent a room over the taproom from Bertran (`g5brt`). `World.tenancy` has all of it, and the host gets it as
`EngineMessage::Lodging` when something in it has changed. Without Bertran or the door `ox_chamber_door` there is no
tenancy, and no prompt has a word of it. `features/implemented/eget_rum.md` tells what the player sees.

- **`tenancy.rs`**: the price, the lease, the key and the reckoning. `tenancy::chance` says what one press does where the player
  stands, in words, and `tenancy::act` does that and nothing else, so a new dealing goes into both. Times are in game days,
  and the rent falls due in the tick, never in `act`.
- **`arrears.rs`**: what comes of rent that is not paid. `arrears::stage` is worked out from `Lease::late`. The days stand still in custody.
- **`neighbours.rs`**: the four who sleep up there, how well they know the lodger, and the homecomings that they heard.
- **`slate.rs`**: who owes Bertran for ale, and getting it out of them.
- **`callers.rs`**: Nan and Clemence Pike, who come about the room on their own feet. What takes somebody there is `callers::called`,
  which the round asks before its own legs, as it does `arrears::called_up`.
- **`keepsakes.rs`**: what lies about in the room, and where on the surfaces that `rooms.json` has there. The candles too.
- **`sleep.rs`**: the night lived through. The host polls at `STEP_SECONDS` for as long as it lasts, and a thing that is to wake the player calls
  `World::rouse`.
- **Prompts**: `let_room` is listed for Bertran alone while the room is free and the player is by him, `pay_tab` for somebody who
  owes him while the player is after it. The paragraphs are theirs alone. Everybody else's sheet is the same as before, byte for byte.
- `tenancy::stage` is for scripted runs (`CATHEDRAL_DRIVE`'s `room`).

Everything works without a model: the lines are in these files. It is saved (checkpoint format 9).

## A long evening at the Ox (`evening.rs` and `evening/`)

From the Lamplight bell to the Watch (18 to 02) guests come to the Hungry Ox, and the player can sit down among them. `World.evening` has all of
it, and the host gets it as `EngineMessage::Evening` when something in it has changed. `features/vardshuskvallen.md` tells what the player
sees, and who builds what.

- **`evening.rs`** is the only file that the engine, the round and the prompt know. Each part has a file with the same few functions (`chances`, `act`,
  `tick`, `briefing`, `offers`, `take_up`, `view`, `stage`), and is called from there alone. A part never touches the engine or the round.
- **Places**: a part sends somebody to a seat or a spot of the floor with `evening::send` and lets them go with `let_go`, and the round
  does the walking, the turning and the sitting down (rung 8⅕, after hunger and curfew, which ask for the place first). The later in `Part` comes
  first, and whoever is let go by one part goes back to where another has them. At 02 all places are cleared. `is_there` says that somebody has come.
- **Keys**: `chances` says what E, H, P and the wheel do where the player is, one thing for each key. `act` does that and nothing else. The room
  above has P and H before the evening has.
- **Prompts**: `briefing` says what is so and never gives a sentence to repeat. `offers` lists what somebody may do now with the verb
  `join_in {"what": …}`, which is in their prompt only then. Whoever has no part in the evening has the same prompt as before, byte for byte.
- **`seats.rs`**: the 65 places and the tables that they belong to, the player's own, and who sits at their table (`company`). The seats of the new rooms are
  `rooms.rs`, which `scripts/hungry_ox/rooms/evening_seats.py` writes.
- **`guests.rs`**: who comes tonight, for how long, and who moves over to the player's table.
- **`ale.rs`**: how much somebody has in them. `swallow` is the one way in. Whoever is not `GROWN` gets nothing of it, and no part asks them to
  drink ale or to play. Tib and Ansel Mott, who are in the house every evening, sit on the bench by the dancing floor.
- **`ring.rs`**: the ring dance. Three times in an evening, and when somebody asks them for a tune for the feet, the four of the house go over to
  the platform of the dance hall and some of the guests get up after them. What the feet do is `ring/dances.rs`: each of the three tunes has a
  `Dance`, and `Dance::at` says for any second of the tune how far the ring has turned, how wide it is, where each foot is and how high everybody
  is raised. `step` lays everybody where it has them, one tick ahead, because the game draws a body where it was a tick ago. The player's body
  is the game's, and it reads the same `View`, so a change to a dance moves all of them, and the sounds of their shoes. A stamp of the player counts
  within `IN_TIME_S` of the beat, and whoever misses it is laughed at. None of it waits for the model: whoever is nearest holds out a hand
  to the player once each time that they dance, and `offers` lets others get up, ask, or let go.
- `evening::lot` is the chance of an evening: the same number whenever it is asked for, so nothing of it is saved.
- `evening::stage` is for scripted runs (`CATHEDRAL_DRIVE`'s `evening`).

All of it goes without a model. New fields are `serde(default)`, so a save from before them loads.

## Inquiries (`inquiry.rs`)

A **case pack** (`EngineConfig.case_packs`; `cathedral-headless --cases FILE`)
lays facts, retellings and inquiries over a fresh world. `inquiry::install`
checks every cross-reference before it touches anything, and a refusal stops
`Engine::new` with a sentence naming the field and the id. A restore installs
nothing: the rules an inquiry is judged by are saved with it. The development
pack is `assets/world/dev_cases.json`; nothing loads it by default. The game
host lays the shipped case, `assets/world/alibi_in_stone.json`, over every fresh
world (`KnowledgeSettings::default`); `cathedral-headless` and the tests'
configs install none unless told to.

An **account** is a row on the player's own receipt
(`knowledge.player_learned[fact].accounts`), one per speaker, and
`knowledge::recount` is its only writer. The `recount {}` verb after a typed or
spoken question and `EngineCommand::PlayerAsk` (the Case tab's control, where
nobody speaks) both end there, and so does the player's own account of a watch
they held (M10), where the player is the speaker and no earshot is asked. A
receipt with accounts is never evicted. An account's sentence names its day as
a date (`on day 3`), so two taken on different days read alike exactly when
they agree.

`EngineCommand::PlayerLodge` copies picked accounts to the inquiry's reviewer,
who must be within earshot, and dates a review at the next ringing of the
reviewer's office. `inquiry::hold_reviews` runs every poll and holds a due
review once, whether or not the player is there; clearing the saved date is the
guard, so neither a rate change nor a restore repeats or skips it. `evaluate`
reads only the lodged copies. Distinct traceable origins are sources, so two
retellings of one witness count once, and accounts of one fact that disagree
need a first-hand one to settle them. Dated observations and identified objects
are not evaluated yet. `every_fact` also wants an account of each listed fact
that traces back to somebody who was there (`Support::Unaccounted(n)`).
`EngineMessage::Case` carries the whole record to the host whenever it changes.

**A finding's word.** An inquiry's `word` row (`Inquiry.word`: `said`, and
`own` exactly when the finding orders somebody, or recalls an order against
somebody, who is then its subject) is put about by its first full finding,
after the order and the recall (`inquiry::put_word_about`): the fact
`<inquiry id>.word`, `Topic::Law` news minted where the reviewer stands, so it
is in that ward's air. The reviewer is seeded with it, and so is the subject,
in their `own` words, when they are one of the people it is told to: the
lodged accounts' speakers (never the player) and the recalled order's subject.
The rest of those learn it at one remove from the reviewer. A later full
review mints nothing; a short one says nothing. Words and the examinations'
results are the facts installed only in play: no fact row takes their ids, no
inquiry lists a word, and `offered_when` and `withdraw_when` may wait on
either.

**A history.** With `days_from_opening`, a pack's fact days and held dates
count from the day the world opens, and a fact dated after it is refused.
`memories` go into `state.memories`, private and never facts, and `grants` are
standing leave on an owned piece. An inquiry's `lodged` rows are accounts
lodged before the opening, each a witness's own (its speaker is seeded with
the fact; a retelling is refused), with a review dated at the next ringing of
`review_office`, or with `review_after` at the first one after that office. A
`held` row seats the subject at a registered station from `since` until
`until` (a ringing of the review office) on those grounds: the finding is read
at `since`, `Notices::raise_order` raises the notice, `Order::held` logs it
issued and committed, and `Custody::seed_held` records the hold off the
custody ceiling. It ends on its own date, not at a review: the order is
discharged as "the hold ran out", whatever review falls then. A held row's
`surety` (`by`, somebody other than the subject, and `terms`, which name
nobody) rides on `Order.surety`; when the hold runs out on its date, the
subject and the sponsor each get a percept with the terms, naming the other as
they know them, and nobody is held again for it. Install
validates every row first, then lays things, resolves handles, pushes methods
and inquiries, and seeds held matters last.

**A bell breaks a talk.** A round leg or the lamp beat that comes due while its
owner is held in conversation gets one `system:` excuse-yourself line, and the
body walks on the next cadence. The hold records what was owed when it began
(`Round.owed_at_hold`, saved with the round: the leg's destination and whether
the lamp window was open), so a duty already owed then still waits, across any
bell that starts no new leg or names the same place again. Those who work in an
open house have a place of their own at their post, by the hour
(`round/at_work.rs`), and a bell that changes only that breaks a talk too. Stock visits and
production stay paused by talk on purpose.

**Between the bells.** A leg changes only when a bell rings, so thirty of the cast go out from
half past eight to noon and from one to three (`round/outings.rs`). The hour says which stop
somebody is bound for, so nothing of it is saved and the legs stay as they are: whoever asks
the round where somebody is due still gets the post. Only a bearer who is late goes on to the
works, which the saved walk tells; what they bear (`Round::loads`) is for the eye alone. Needs, rain, the law and a talk come
before it, a stop breaks no talk, and whoever is out looks for food from the post.

## Two cities, one plane (`nav/terraces.rs`, `terrain.rs`)

The game has the city twice, on terraces that climb 30 m to the cathedral, which is
the default, and on level ground. **The simulation is flat in both.** A position's
`y` is the height over the street at that point, `WALK_Y` for whoever stands in it,
and on the rooms layer the height over the floor of the house. No rule here knows how
high a street lies, and distances, hearing and routes are those of the plane.

The host adds the height when it draws, and takes it off what it sends here. Both pass
through `src/ground.rs`, by way of `src/smart_actors/local_engine.rs`. A new message goes
into `Ground::raise_all`, whose `match` has no wildcard, so the compiler asks for it. A
new command with a place in it has to be lowered in `local_engine.rs`, and nothing asks
for that.

What differs is the street graph. `NavData::terraced()` is baked by itself
(`scripts/terrain/README.md`) and is closed at the walls and open at the stairs. Every
node of the level city keeps its number, so homes, places and shelters are shared.
`cathedral-headless` runs it, and `--city level` the other.

**The tests walk in both.** In this crate a file of tests about streets is taken in twice,
the second time in a module with `climbing` in its name, and `NavData::for_tests(module_path!())`
gives each its city. The files under `tests/` that walk are taken in again by
`tests/climbing_tests.rs`, and ask `streets()`. So a new test in one of these files runs in both
by itself; a number that differs is told apart by `nav.is_terraced()`. The scenes in
`cathedral-backends/tests/checkpoints` and `pollen_cadence.rs` play in the city that climbs, and
those listed in an `on_level_ground![…]` in the level one as well, among the slow tests.
`checkpoints/whole_day.rs` walks the whole cast through a Highmarket in both, against the
walls, the lines at the stalls and wells, the wagon and the rain.

**A wall between two terraces stops hands and not voices.** `World::wall_between(a, b)` is
asked in plan, wherever the ground falls a metre or more between the two, and is always
false in the level city. What takes a hand asks it, through
`actions::require_no_wall_between` or `within_hands_reach`: an offer and its acceptance, a
seizure, a hold on a prisoner. So do the steps behind an escort and a walk that is to end
at a person. Speech and sounds do not: one hears and is heard over the wall. A new verb
that takes a hand has to ask as well.

A checkpoint carries `terraced`, and `RestoreError::City` refuses it in the other city.
The walls are part of its geometry fingerprint, as the graph is. The host keeps the
saves of the two apart, and tells who asks for one of the other's how to start that city
(`cathedral_backends::save`).

The street dogs are saved whole, but where one belongs is read from `dogs::PACK` again: a
dog whose place or leash has changed since the save starts at the new place (`dogs::rehome`).

**The city's gates are shut from the Snuffing to Dayspring** (`Office::gates_are_shut`). The leaves
of the Stone Gate and the River Gate are drawn and moved by the host, but where they go is known
here (`gate_leaves.rs`): nobody has a place in their way or outside them, and the watch, prisoners
and whoever has a `go_to` there end at the post under the vault within. The place node itself lies
in the shut leaves, and only the wagons and the swine use it, by day. The two vaults shelter nobody
at night (`offices` in `shelters.json`). A new place, stand or shelter by a gate has to pass
`gate_leaves::leave_room`.

## Rooms (`rooms.rs`)

`assets/world/rooms.json` is a small authored layer of rooms off the walk
plane: spaces (boxes), nodes at body height, edges and thresholds. It holds two
buildings, the dev building in Bell and Sluice (the `dev_` spaces) and the
Tallage pawnshop (M8), whose shop stands a step up off the square, so its
ground floor is on the layer too. `NavData::with_rooms` appends the nodes after
every baked node with real y, and links each one on the walk plane (a stair's
foot, or a street post such as "the hoist yard") to its nearest street node
over clear ground; one that cannot link refuses the layer by its id. Several
feet make no shortcut: a search that starts in the street never steps from the
layer down to the street again, so ground routes and distances are bare nav's
and streets never cut through a building, while a walk that begins upstairs
comes down whichever stair it likes. Every doorway is off the plane, so the
bitset, the bake and every ground route never meet a door.
`Rooms::layer_node(p)` is the one "on the layer" predicate (`None` on the walk
plane; otherwise a node on p's own storey, so the shop and the loft over it,
one space, never stand for each other), numbered in the street graph as
`NavData::on_layer(p)`; movement, round connectors, arrival and the escort all
ask it, and the host asks it with no graph. Outside every space is street, the
stairs and the gallery included.

A round leg's `at` may name a rooms node by its id ("the pledge loft", "the
comparison room") once places and sites have been tried. Inside a space,
`World::cover_label` reads "a roof", so the sheet's weather line, the inspector
and `World::is_sheltered` never tell somebody indoors that it rains on them.
The court stair and its landing are not a space (one there would take in the
court door's outer side probe); their roof is the private shelter
`tallage_court_stair` in `shelters.json`, which `cover_label` reads as any
shelter and which nobody is ever sent to.

**Doors.** `World::door_states` (saved, seeded once from rooms.json by
`Engine::new`, never on a restore) holds each threshold as open, closed or
locked, and goes out on the `PublicSnapshot`. Only the player's hand changes
it: `rooms::operate_door`, reached by `EngineCommand::PlayerDoor`, is not a
verb and nobody else has the hand. The one other writer is `things::tick`,
which shuts an owned door left open to a player with no leave to pass it
(M10, under **Owners and leave**). It needs reach (2 m, same floor), refuses
to shut or lock a door on a body standing in it, takes a key to lock or
unlock, and asks an owned door's owner for leave to open or unlock it; every
refusal names its reason. Open and closed doors never stop an
NPC, and NPC passage never changes a door. A locked door stops a walker
without a key at the node before it, and they reroute (`reroute_avoiding`, the
Needle's code) or stand while the ladder retries. A keyholder passes, an
`unlock_door` world event is heard on both sides of the door, and the door
stays locked. An officer out on an order passes the same way with no key
(`orders::may_open`; the event names no key).

**Keys** are non-stackable `key` items whose `metadata.pattern` names the lock.
`World::usable_key` checks possession only: a held, uncommitted key of the
pattern, whoever it came from. Pocketed, offered and swallowed keys do not
count; a swallowed key comes back as the same `ItemId`, in the butt slot. The
door's refusal names a fitting key that is only held out in an offer or
riding in a body slot, and what frees it. Permission is not the key's: an
owner's leave to pass a door is a `things::Grant`, asked of the player alone.

**Senses.** The one neighbour scan keeps a candidate in another space than
the origin's only within the radius measured out through the open doorways
between them (`Rooms::sound_path`; `World::hears_between` holds a pair to
`HEARING_RADIUS_M` that way). The street is one place to a sound made in it,
but a sound made indoors that gets out into it goes no further in, so no
building hears another, nor reaches into it, across the street. Speech,
gestures, actor sounds, the stage, mint and pollen stop at floors and shut
doors, and so does the face-to-face percept of a ward notice
(`notices::confront`). World sounds with no actor (bells) use
`characters_within_through_walls`. Who is seen (the prompt's people list,
gesture and sound witnesses) goes through the same scan; only the `sees()`
view-cone rule is unchanged (the host line-of-sight ray is M10). Hands keep
the same walls: offering, accepting, declining, `spit`, `seize` and `grab`
refuse anyone a floor or a shut door away, and up on the layer anyone a
storey above or below (`Rooms::hands_meet`); into another space a hand goes
round by the open doorways, 4 m at most that way, never through the wall
beside one. An offer is listed as acceptable (`offered_to_you`, the novelty
hash, the host's offer card) only where that hand reaches.

**Furniture.** rooms.json also lists furniture (M6): a box in one space, the
point `at` where a hand uses it, and an optional lock pattern. Every box sits
above the walk band, so the bake never sees one; the host draws and collides
them. `Rooms::reaches` is the one reach test: the piece's own space, the same
floor, and `FURNITURE_REACH_M` (3 m) of `at` in the plane, so nobody reaches
through a wall. `Rooms::furniture_in_reach(p)` is the nearest piece that
reaches, and a desk refuses a missing key in a door's words (`no_key_reason`).

A case pack may also `post` people (a place plus a round leg), hand out
`keys` and put `sparks` in purses (`World::credit_sparks`, merged into the
holder's stack); `assets/world/dev_rooms.json` is the layer's development pack. A post
must lie within the round's 6 m arrival radius of the node a walk to it ends
at, or the pack is refused. A person posted on several legs has a row for
each, all naming one place, and one `RoundEdit` (its `also`) moves them all.
A round's walk ends on the street node nearest its place, and the leash's
wander and social pull aim at nodes too, so everyone at one place stands on
one node; a zero leash pins its holder where the walk ends, and that walk
goes on to the place's own point, so a post a few metres off a node is stood
on apart from whoever stands at the node. A post's `leash_m` (every row of one
person's alike) sets their round's leash as its `RoundEdit` lands, which is how
the case pins its bench sergeant to his bench and a city without it leaves him
his beat.

## The top of the wall (`wall_top.rs`, `round/wall_guard.rs`)

From the Stone Gate to the tower at the Harne Gate one can walk on the wall of the city, through seven towers
(`features/uppe_pa_stadsmuren.md`). The way is on the rooms layer. `scripts/wall/wall_nodes.py` writes its nodes, all with
ids on `wall_` or with one of three names, last into `rooms.json`; run it again after a change to `scripts/wall/wall_way.py`.
Two stairs link it to the streets, at the Stone Gate and on the north wall. The walk plane and the bake know nothing of it.
To the sim the wall stands 14.24 m over a flat city, and the host raises who is up there by the line of the wall.

An ordinary voice goes no farther than `VOICE_CARRIES_UP_M` (8 m) up or down, so the street and the walk do not hear each
other, and nobody in the street thinks that the player is near who is up there. A `say` with `how: shouting` gets there
(`World::characters_within_a_shout`), and so do bells. The towers' rooms and the boarded corner are under a roof
(`World::is_sheltered`).

A round leg with `"doing": "patrol"` at such a place makes its holder go to and fro between the two `ENDS`. Only the wall
captain, Rohese Bram (`p00a4`), has one. Where she is bound follows from where she is and what she is under way to, so the
save has nothing new of it; at an end she leaves on the half hour. Food, sleep, the law and errands go before it, and she
comes down by a stair for them; at a meal office she stays at her table until she is full (`eats`), or she would turn on the
stair for the next bite. In rain she stands under the roof in the corner. Whoever talks with her up there has her
company (`keep_company`): she stands while they stand and comes after when they go, and nothing of that holds her in the street.
Her prompt says that she is up there, with the nearest of `from_the_wall` in `assets/prompts/strings.toml`. All of that is
drawn in the game, so change it with the city.

## Things (`things.rs`)

`World.things` says what lies where, and is saved. An item is in exactly one
place: one character's `holds` (a pocket is a reservation on them) or
`Things.placed` (item → furniture id), and `check_invariants` refuses one in
both or neither. `World::put_in` takes a whole, free stack only, so a pocketed
key or an offered coin must be taken out or taken back first; `take_out` keeps
the `ItemId`, merging a stackable into the hand's stack of the same stuff and
putting anything else at `holds[0]`, where the hands show it. A placed item is
on no `PublicSnapshot`, and an `ItemWith` fact about it is dropped for good.

**Owners and leave.** `owners` gives a piece's owner and how many game hours
their leave lasts (`None`: never searched). `may_open` asks in order: the piece
exists; the hand reaches it; it is unowned, the actor's, or covered by their
live `Grant` for that piece (`things::owner_consents`); and a held key fits its
lock. A grant never opens a lock. `take`, `put` and `ask_leave` (the player's
`EngineCommand::PlayerFurniture`; not verbs) ask it again as they commit, so
leave that ran out or a step away refuses the act itself. `ask_leave` needs
the owner present and in the player's earshot, except to hear that they never
give leave or have withdrawn it, and replaces that person's leave for the
piece; a lapsed grant is kept so a refusal can say when it ran out. A refusal
says "ask leave" only of an owner who gives it.
An owner row or a grant may name a door instead (`door` in the pack): its
leave is leave to pass, and `rooms::operate_door` opens or unlocks an owned
door for the player only through `owner_consents`; closing, locking, every
NPC's walk and an order's entry ask nothing. An owner's `withdraw_when` facts
withdraw the player's leave for good once the owner holds one (`things::tick`
writes a `Grant` with `withdrawn`, dated now, whether or not the player had
asked or when their leave ran out; asking never replaces it, and the refusal
says since when), and an
owned door left open to a player with no live leave is shut on the next poll
unless somebody stands in its doorway. `EngineMessage::Things.door_leave`
names the owned door in the player's reach they may not pass now, and
`FurnitureHere.ask_leave` says the same of the piece in reach, for the host's
"H: ask leave", only while asking could help (`things::leave_to_ask`): not
when the owner never gives leave or has withdrawn it, though pressing H still
gives the refusal. A thing whose keeper owns the
piece it lies in is taken out by the keeper alone.
A take or put is a `take_thing` / `put_thing` world event, with the thing and
the piece in its `text`, for everyone in earshot; it mints nothing, and an
acting NPC remembers its own act. `texts` holds each document's title and
body wherever it lies. `EngineMessage::Things` (hot) carries the player's
papers and the piece in reach, with what lies in it or `may_open`'s refusal.

**Telling.** `inquiry::tell` (`EngineCommand::PlayerTell`, the Case tab's
tell control) hands picked accounts out of the player's notes to someone
present and in earshot. Each is learned one remove past the player's receipt,
from the player, at a heat that never cools: inquiry facts are standing, so
nothing told is news or spreads by air. A telling that changes nothing is
refused.

**Examinations.** A pack's `examinations` rows become `Things.methods`: an
examiner, two item kinds, game minutes, and a result fact that nobody holds
(and no fact row backs) until a comparison is held; at least one inquiry lists
it, and its examiner counts toward the `sources_needed` those may ask. A row
may name the two very things instead of kinds (`things: [a, b]`,
`How::CompareThese`): it matches only those, each whole and free in the
player's hands or the examiner's own, so a lookalike never does.
`things::examine` (`EngineCommand::PlayerExamine`) starts one on two things
the player holds whole and free, with the examiner within arm's reach,
standing and not already at one. The ladder then holds them still
(`Decision::Examine`: below the needs, the curfew and the flinch, above
`go_to`). `things::tick` breaks it off (`End::BrokenOff`, minting nothing) when
either is gone, their hands no longer meet or an object leaves the player's
hands whole; at its due time it installs the result seeded to the examiner and
recounts it as the examiner's account on the player's record (`End::Held`).
Setting `end` is the once-only guard. `EngineMessage::Case.examinations` lists
each one, under way, held or broken off, as what the examiner is doing and did.

**Things in hands, keepers and leave on a finding.** A pack's thing lies `in` a
piece or is `held_by` somebody, and may name a `keeper` (`Things.keepers`):
`things::tick` has the keeper accept any live offer of it held out to them, in
code and with no turn, so a lent paper or a pledge comes home; it does so
before comparisons are settled, so a thing handed back to a keeper who is
comparing it stays in the comparison. An inquiry's
`search` (a piece, or one of the pack's things, for so many hours) gives the
player leave once its finding is full: `things::leave_on_finding`, derived and
never stored, running from the review that found it. It passes `may_open`'s
owner check, never a lock, and once lapsed says when it ran out. Asked about the
matter within arm's reach (`inquiry::ask`), a person hands over, under live
leave, the thing it covers from their hands, or the key in their hands to a
locked piece of theirs it covers (kept back, saying so, while they carry
their errand's thing to that piece, so it never strands in their hands for
want of the key), and lends any paper they keep that a named
comparison of the matter needs, unless the comparison is theirs to make, saying
it is to be held out to them again. Each is a `take_thing` event, and Ask is
refused only with neither an account nor anything to hand; under leave that has
run out, it says so in `may_open`'s words. `CaseInquiry.warrant` shows the leave under its matter.

**Walks.** A pack row may teach a walk instead (`How::Walk`: what it is called
and its stops, rooms node ids, the last of them where it starts and ends),
timed by the Tallage hoist. Asked at its start, as the round counts somebody
at a post (`round::at_post`), while a lift still leaves today, the examiner
waits there (`Run::Walk { passed: None }`, shown as waiting, not under way),
held by the same rung. On the first poll in a lift's first half minute, with the
player in earshot, `tick` lays one path from where they wait back to the start
and on through every stop (`round::set_route`), and a stop counts once they
come within 1 m of it, in order. The walk is the examination's, not the
round's: whatever walk of its own the round had them on stops short where they
set off (`round::leave_to_their_walk`), so a line exchanged or an errand
lapsing on the way leaves them walking, and only `tick` ends it. It is held
only if they are back at the start with `hoist::SPARE_MINUTES` of the lift to
go and the player in earshot. A stop never reached (a locked door turns them
round), a late return, being called away while waiting or walking, or a player
who missed either end breaks it off with the reason.
`assets/world/dev_tallage.json` is the walk's pack: the pawnshop's assistant
walks the upper way, and the player holds the `pledge` key that locks the
service door.

**The hoist** (`hoist.rs`) is pure functions of the day fraction, so nothing
is saved and the HUD clock times it: thirty 22-minute cycles from 07:00 to
18:00 (12 minutes up, 2 held at the hatch, 6 down, 2 at rest), the last lift
leaving at 17:38. `lift` is the minutes since the load left the stone while it
rises, `height` (0..=1) poses it in the host, and `lifts_again` says whether a
walk may still be asked for today.

**Dated errands.** A pack's `errands` row is dated at install to the next
ringing of its office and lives for that office: its actor takes an item out of
one piece and puts it in another. The rung (`ErrandWalk` / `ErrandAct`: below
the needs, the flinch and `go_to`, above the lamp beat and the round) walks them
to the piece and calls `errand_act` there. Once the item is in their hands, the
walks thirst and hunger would make wait for the put (M10, as an escort's
do), so a favour called in at the dinner hour is carried before the dinner;
eating what they hold still happens, but never the errand's own thing
(`held_edible`), so a favour's bowl of stew is carried, not eaten, and is food
again once the errand is over. Carrying is read off their hands and
the destination off what they know: once they hold `warned.fact` the item goes
to `warned.put_in`, so a warning only in the player's notes changes nothing.
Each move is its world event. A refused or impossible move ends the errand
with the actor's memory of why, and so does a take whose destination locks
against every key they hold, which would only strand the item in their
hands; `tick` ends one still undone when its office does. A talk holds an errand, and one whose office rings mid-talk gets
the one excuse turn (`OwedAtHold.errand`).

**Watching an errand (M10).** The sim cannot see; the host can. `EngineMessage::Things.watch`
names whom the host is to sample the player's sight of (`things::watch_target`: the carrier
of the watch under way, else whoever on a live errand stands nearest the player), and the
host answers with `EngineCommand::PlayerSight { actor_id, sighting }` (`Seen`, `Walled`,
`Away`), which `things::sighted` keeps in `Things.sight` at command time. A take made while
the last sample has its carrier `Seen` begins `Things.watch`, and so does the first `Seen`
of a carrier still within reach of the piece they just took the thing from, since the
host samples the body it shows, which arrives a poll or more after the take (never after a
watch of that thing was broken off, nor for a favour's carry); the first sample of them not
`Seen`, or of anybody else, breaks it off at once in what the player saw ("… passed behind
a wall; the … was out of sight through that interval, so its identity is unverified"),
and so does the thing leaving the carrier's whole hands or the errand ending with no
put (`tick`). The put holds it. Held where the errand meant the thing to go (`to`, not a
warning's `put_in`), an errand
with `watched` installs that standing fact, about its actor, seeded to the player alone, and
`knowledge::recount` gives the player their own account, origin the player: a matter may
list it, with the player its one witness. `tick` forgets the sample whenever there is
nobody to watch. No samples, no watch, so `cathedral-headless` and `NullSight` watch
nothing. The sample and the watch are saved. The game's camera decides the
sample (`targeting::sighting`: within 30 m and 35° of where it looks, `Walled`
when a collider or a shut door's barrier stands short of the body), and says
nothing after a load until the restored player and body are in place.

`World.things` and `OwedAtHold.errand` are saved, and a walk under way with
them, and with M9's keepers, searches and every-fact matters saves were
checkpoint format 7; M10 makes them 8, which refuses any older slot on its
header ("from another build of the game"). The street graph, places, doors, resident spots,
shelters, areas and the rooms layer with its furniture are in
the geometry fingerprint, so a slot saved before a rebuild is refused ("the
city has been rebuilt since this save was made") and the running city carries
on. Only `inquiry::install`, from `Engine::new`, writes their rows, so a
restore seeds nothing. `dev_rooms.json` furnishes the dev hall with `owners`,
`things`, `errands` and `examinations`.

## Orders and agreements (`orders.rs`, `agreements.rs`)

**The warrant is the order.** `WardNotice.order` replaced the warrant flag: a
notice whose order is not discharged is `Rung::Warranted`, a discharged one
warrants nothing more, and the order's state is the last entry of its log (ten
`OrderState`s, at most 16 entries). A *cried* order is a summons unanswered at
its bell (`issue_warrants`); every officer of the law holds it, and a hold on
it keeps M5's keeper, fee and ceiling. A
*finding* order comes from a full finding whose inquiry has an `order` row
(`orders::issue`, from `hold_reviews`): a notice the reviewer raises against
the subject through `Notices::raise_order`, which a ward already carrying all
the warrants it can still takes, held at first by the reviewer alone, who
carries it out themselves if they pursue; a full finding that
already recalls the inquiry stops it, and a matter orders once, whatever is
lodged after its full finding. Hearsay never hardens: `raise_notice`
raises hearsay when anybody but the raiser and the accused told the raiser
anything in the game hour before the turn's prompt was built
(`knowledge::told_lately_about`, read only off the sim's records: an
assertion to their face, a claim coined on somebody's say-so, a holding about
the accused at one remove or more, or another's ward word about them), or
when the raiser perceived the accused, through no shut door, neither when
that prompt was built nor when it lands (`World::seen_this_turn`); one's own
word never counts; another's counts whether or not it is still on the ward;
being wronged excuses not seeing, never being told. `issue_warrants` skips
it, so a rumour can bring a summons and no more. The issuer settling a standing finding's word recalls the order rather
than removing it, and it never expires undischarged.

**Receipt and recall by earshot.** `orders::relay`, first in `orders::tick`,
passes a finding order from any present holder to law within
`HEARING_RADIUS_M` and through no shut door, never to its subject, one mouth a
poll. `Order.received` maps each holder to whether they have heard it
recalled; a later finding's `recalls` row sets its reviewer's bit, the recall
travels the same way, and it never reverts. Holding it unrecalled
(`orders::holds`) is the one test for carrying the word, for the sheet's
`word_in_the_ward` and `confront`, and for `seize`'s warrant door
(`notices::warrant_against`). An officer who has not heard the recall still
acts on the order.

**Pursuit.** `orders::tick(world, &round, now)` runs after `things::tick` and
pursues every order not discharged; only a holder in `PURSUING_OCCUPATIONS`
is sent. Where to look is `Round::leads_of`: the subject's current leg, their
other legs, then home, never where they stand. Rung 8⅛ (`orders::lead_point`:
below the needs, a comparison and `go_to`, above a dated errand) walks the
officer to the front lead as an `ErrandWalk`; `round::at_post` (radius, floor
and room, the test rung 9 also uses) says it was reached, and `lead_due` (the
route budget) that it was not. A free holder who senses the subject closes on
them, says `SEIZING_WORDS` to them through `say` (nobody is taken in silence)
and takes them in charge for the Stone House; from then the custody record is
the order's state. Out of his sense, he keeps the encounter while his chase
lasts, and nobody else takes it from him meanwhile; an officer taken off the
order stops it. An escort that comes apart stands its officer down until the
next bell, when the search starts from where it did. Nobody keeping a cell at
their post is sent or goes after the subject; they tell an officer on it
within earshot where they saw them, and the spot stays where it was said.
Each D07 situation logs its own outcome, and each step prints
`[orders] notice N STATE — note`, whose notes name places, never people; only
an encounter, or a release on a recall, buys the officer a turn.

**Grounded holds.** A hold whose notice carries a finding's order
(`orders::grounds`) skips the custody ceiling and ends when the review's
office next rings. Sooner, only its issuer within earshot may release it,
which recalls the order, or somebody who has heard the order recalled frees
the prisoner (`orders::tick`). A pack's `held` matter is such a hold at a
station; the law at that station's post does not keep it. The ward's line and
the relayed word say it is held on a finding, and the prisoner's sheet and the
sentence lines say until when, with the review's day when that is not today.
An NPC escort commits once its officer is within `PLACE_ARRIVE_RADIUS_M` of
the station, and at the Stone House the prisoner is stood inside, in the next
free cell.

**Agreements.** A pack's `agreements` rows go into `World.agreements`. A row
with `offered_when` starts `Unoffered`, is never published, and is refused as
no such agreement; `agreements::tick` offers it once its payer holds one of
those facts, and that state write is the latch. `agreements::accept`
(`EngineCommand::PlayerAgree`) takes a row up: with the player a party, beside
the other party, in earshot; between two of the cast, beside the payer, whose
consent that is, and the payee is told. It puts the payer's sparks by: a
fourth commitment, `World::agreed_quantity`, counted wherever offers,
transforms and pockets are, so no purchase, offer, fee or second agreement can
spend them. An `upfront` row, whose payee must be the player, pays instead, on
a staged clone while the row is still offered, and is later decided without
moving anything. A row falls due
at the next ringing of its office, or, if a matter it `withhold`s awaits a
later review, at the first ringing at or after that review. A row whose payer
`admits` a fact counts them among that fact's witnesses at install, and so
does one that `owns` to a deed (`{fact, said, own}`: a standing fact about
them that nobody holds until they own to it); agreeing, they learn the
admitted fact at hops 0 from nobody, and the owned one is installed seeded to
them in their own words, and they `knowledge::recount` each to the player.
Unless they held the admitted fact already: told it, they keep it at their
hops, which is no source, and own to nothing. `agreements::tick` decides each once at its office, and the
state write is the guard. Kept pays over on a staged clone through
`transfer_item_quantity`. `withhold` lists matters the player, the payee, is
to keep back: `inquiry::lodge` into one, or `inquiry::tell` of a fact one
lists to anybody but the payer, writes `breached` (`agreements::breach`),
which the lodge's or the telling's reply says, and
a breached row is broken by its payee when it falls due, after that poll's
reviews. A resident's sparks an agreement paid them are theirs, and so is
what a pack's `sparks` row put in their purse: the night's household
settlement shares out neither (`agreements::paid_to`,
`Round::protect_pack_sparks`). Broken (breached, or the payment failed) frees the sparks and tells
the wronged party; with an `if_broken`, it raises their word against the
breaker as a ward notice.

**Favours.** A row with `carry` (a piece of furniture, nobody's or its
payer's) is a favour: no sparks, the player its payee, nothing upfront,
withheld or admitted, and a payer whose round the city walks. Calling it in
(`accept`) needs the payer in earshot, not held, on no errand and within
hands' reach, and a live offer from the player to them of one whole thing of
a kind that does not stack and that nobody keeps. Until then such an offer
is not on the payer's sheet and they can neither accept nor decline it
(`agreements::held_for_a_favour`); anything else the player holds out to
them is theirs to take or turn down as ever, and a call-in passes it over
for the thing a favour carries. The payer takes it through
`accept_offered_item`, and a `things::Errand` from and to that piece, live
from now until the end of the office's next ringing, has rung 8¼ walk them
there and `errand_act` put it in. `Agreement.carried` is the thing.
`agreements::tick` decides an accepted favour once no errand of its payer
carries it: kept if `Things.placed` has it in the piece, otherwise broken by
the payer, who keeps what they held when the errand lapsed. A second call-in
is refused, "that favour has been called in already".

`EngineMessage::Case` carries the player's finding orders, each step dated,
every agreement once offered (between two of the cast too, "{Payer} pays
{payee} — …"), each with its other party as the player knows them
(`other_party`: the payee when the player pays, the payer when the player is
paid, none between two of the cast; a projection, never saved), when it
falls due (or that the player breached it
and it breaks then), whether it is a favour, the matters it withholds and the
facts whose telling would breach it now, and the player's watch, as an examination whose examiner
is "You". Orders and agreements are
saved, which made saves checkpoint format 5 (M10's agreement fields, 8), and
only `Engine::new` installs a pack's rows. `assets/world/dev_orders.json` is
the development pack, laid over `dev_rooms.json`, and
`assets/world/dev_aftermath.json` M10's, laid over it too.

## The scratched board (`merels.rs`)

A game of nine men's morris lies where The Cut leaves The Tallage
(`features/implemented/kvarnspelet.md`). The player has the pebbles and the street has the
tiles. `World::merels` holds it, and `merels::board` has the one set of rules:
the player's hand (`EngineCommand::PlayerMerels`), the street's own game, the
answers and the looking ahead (`merels::mind`) all go through it.

- **Who answers is somebody.** Nothing on the stone moves while the player is
  within 15 m. Once they are not, `merels::tick` picks one of `REGULARS` near
  the stone who has nothing better to do, the round walks them there
  (`round::Decision::WalkToStone`), and they bend down and play. They turn round
  if the player comes back first. `REGULARS` also says how many turns ahead each
  looks. Nobody plays on a schedule while the player is not in the game: then the
  stone shows a game from `merels::street` by the clock, free of charge.
- **The rules are for people to read, and how they explain them is up to
  them.** `assets/prompts/strings.toml: [merels]` has the notes that a sheet
  gets as `the_scratched_board`, when somebody has just mentioned the game in
  their hearing or when the player is at the stone in their sight. They are the
  same for all who get them, and a test holds them against the rules in the
  code. They are written so that nobody can say them as they stand: a whole
  sentence there comes back word for word out of the model. So give nobody a
  line to say, a rule to begin with or the rule that a move broke. What the
  sheet may have is what somebody would see: what stands on the stone, whose
  turn it is, which men are free to take, and what the player has just tried
  that did not count. The user has asked for this (2027-01-01). After a change
  there, `cargo run -p cathedral-backends --example merels_told` hears a real
  model explain the game, for some two cents. A sheet without the game is as it
  was before, to the letter.
- **The player is told no rule.** A refusal says only that it was no move, and
  the nearest who saw it gets a turn to say why, at most once in 30 seconds.
  Keep it so: the user has asked for it.

## Data, not code

The data files below are the single source of truth for what would otherwise be
strings baked into Rust. The host reads them and passes strings to this crate:

| File | Owns |
|---|---|
| `assets/prompts/turn.j2` | the turn prompt (minijinja) |
| `assets/prompts/strings.toml` | the sheet's micro-strings |
| `assets/sounds/catalog.toml` | the sound catalog: percepts, radii, and the `sfx_prompt` `scripts/generate_sounds.py` synthesizes each asset from |
| `assets/world/items.json` | item kinds, metadata domains, display names, prices, and satiety |
| `assets/world/food.json` | market listings/restock, named counters, stock plans, transforms, working capital, and historical stock |
| `assets/world/rounds.json` | ordinary daily rounds plus fixed road-party schedules, manifests, wallet floats, and routes |
| `assets/world/seed.json` | Shared items and the player record. |
| `assets/world/areas.json` | named world geography: coordinate axes, stable IDs, prompt labels, and non-overlapping box unions used for containment and nearest-area descriptions |
| `assets/world/rooms.json` | the rooms layer: the dev building's and the Tallage pawnshop's spaces, nodes, street posts, edges, doors with their locks, and furniture (embedded as `rooms::ROOMS_JSON`) |
| `assets/world/terraces/navigation.json`, `.bin` | the street graph of the city that climbs, baked by itself (embedded, read by `NavData::terraced()`) |
| `src/terrain/city.bin`, `*.tsv` | the ground of that city, its walls and its stairs (embedded, read by `terrain::city`). `scripts/terrain/README.md` says which are made and which are written by hand |
| `lore/characters/**/*.json` | The authored cast (some 500 NPCs; one JSON per character), significance/status metadata, relationships, memories, items and canonical spawn transforms. Sorted relative paths seed the significance-aware turn order. |
| `lore/core_lore/occupations.json` | Occupation display names, locations and valid character titles. |

The loaders take `&str`, never a path: the host reads the file, or the crate embeds it.

## Where the time goes

Most of a tick goes to some 1 500 people, twenty times a second. `World::characters` is a `ById` and not a
`BTreeMap` (`by_id.rs`): gone through in the same order, looked up in without a search, and slow only to put somebody new
into. Use it as a `BTreeMap`; it has no `entry`. Most residents only stand there, and `round/residents.rs` passes over them:
what is new in its `tick` has to be asked for in `is_at_rest` too. What was measured is in
`features/implemented/snabbare_simulering.md`, and `cathedral-headless --frame-rate 116` measures it again.

## Tests

`cargo test -p cathedral-sim`. All offline, all deterministic — `FakeCognition`
parses the *rendered* prompt's markdown sheet (the `**you**` line and the
`**since_your_last_turn**` section), so a renderer that drifts breaks the
end-to-end test instead of silently passing.

`tests/golden_prompts.rs` is the byte-diff that pins the prompt. Its scenario
worlds were generated from Python HEAD; the prompt bytes are **blessed** — the
Rust renderer is the truth, and the sheet has rendered as markdown (not JSON)
since the token-cost change of 2026-07. They remain the witness that the prompt
still says what it said — change one only when you have decided to change the
prompt, via the ignored `regenerate_golden_fixtures` test.

## Known gaps (intentional, for now)

- Some verbs from the original prompt sketch are not implemented (`eat` and,
  since M5, `go_to` are) — characters may narrate world changes the sim does
  not model.
- Memory/goal hygiene is prompt-enforced only: the prompt tells characters to
  record outcomes the turn they happen, forget superseded memories, and
  clear/replace achieved goals. Nothing in the sim guarantees it.
- Recent history is a bounded short-term aid, not durable memory.
- `Sight` (occlusion, NPC-eye screenshots) is plumbed as a trait but stubbed:
  `line_of_sight` always returns true and `npc_pov_frame` always returns `None`.
  Watching an errand (M10) does not use it: the host's camera answers with
  `EngineCommand::PlayerSight`, and without samples nothing is watched.
