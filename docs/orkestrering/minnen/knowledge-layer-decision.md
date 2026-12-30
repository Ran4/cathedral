---
name: knowledge-layer-decision
description: "2026-08-30: facts + rumour propagation ship as ONE feature (features/knowledge_and_rumor/) built END-TO-END FIRST, before any quest; the spec rewrite (M0 mouth test, ward-air propagation, arm_actor narrowed to goal) and the salience/topic axis + the LLM mint path; + 2026-09-02 readiness review: seams verified, but the knell has NO sim seam, the custody commit is not a World::emit event, and the raise_word occasion gate is near always-on; + 2026-09-03/04: M0 the mouth test EXECUTED and PASSED on 88 live calls (winner v2_structural; the spec's own prose FAILED), the build plan written to features/knowledge_and_rumor/plan/, and moonshot's retired kimi-k2.5 default fixed; + 2026-09-05: M1/M2 reviewed+committed, M3 committed UNREVIEWED, M4/M5 not started — pickup instructions are at the top of the repo CLAUDE.md"
metadata:
  type: project
---

**Decision (2026-08-30, user's call):** the shared knowledge layer ships **both halves together** —
`features/knowledge_and_rumor/` (`README.md`, `01_facts.md`, `02_rumor_pollen.md`). `rumors.md` was
`git mv`'d in and is now the transport chapter, not an independent backlog item. All three quest
specs (bale, Marenstide knell, drainage votes) are **blocked on it**. Rejected alternative: an
interim fact-only layer with a deterministic gossip roll standing in for propagation, upgraded later.

**Decision (2026-08-30, later the same day, user's call):** the mechanic is **built end-to-end
first**, all six milestones, on the base game's own arrests/knells/market talk as content — and the
three quest specs are then **rewritten against what actually shipped**. Their READMEs carry a
"STALE WHERE IT TOUCHES KNOWLEDGE" banner; do not reconcile them until the layer lands. Reason: a
knowledge layer designed against three quests at once becomes the union of three quests' needs.

**The idea:** *a fact is the noun, pollen is the transport.* One `Fact` with a stable id; `holds()`
checks the fact's `seeded` set (hops 0, no garble, no decay) then the pollen store (hops n, garbles,
decays). Pollen carries a `FactId` + garble seed rather than an inline proposition — that is the
amendment that lets authored, sealed quest knowledge ride gossip rails without being gossip.

**Why quest knowledge cannot be a memory — verified in code, not assumed:**
- `state.memories` is durable but **LLM-erasable**; `turn.j2` tells every model to `forget` stale
  entries, and `actions.rs:2603` is the *only* production writer.
- `state.goal` seeds from `sheet.goal` (`character.rs:527`); only `actions.rs:2325` writes it after.
- **Neither has a sim-side setter** — hence `World::arm_actor`. **Narrowed 2026-08-30 to
  `arm_actor(id, goal)`**: seeding a *memory* is a trapdoor, since `forget` on turn one can make a
  quest unwinnable with no error anywhere. Private knowledge is a **fact with a one-person `seeded`
  set and an `own` string** — re-derived every turn, un-forgettable, invalidatable by the sim.
- `Character::remember_percept` writes to **`recent_history`**, not memories, despite the name.
- The right pattern is `notices.rs`: `carries()` is a derived per-turn predicate and the prompt says
  "treat it as reputation, **not as your own memory**". Facts copy that idiom exactly.

**Anti-leak rule:** `FactSource` (why a fact is true) renders nowhere — no prompt, projection, log or
journal. In a quest that field is usually the answer the player is hunting.

**Standing situation is free:** `core_character_description` is in every prompt always, so authored
cast already discuss their own secrets pre-quest with zero work. Only *dated* episodic setup needs an
arming phase — and arming should put things in the world (items, goals, round legs, real errands)
rather than in anyone's head.

**The spec rewrite (2026-08-30), the parts not derivable from a code read:**
- **The load-bearing risk is confabulation, not parroting.** `turn.j2` has no "do not invent" rule
  about world facts (its only one, line 196, is about verbs). If a non-holder answers with a
  confident invented name, holding a fact and not holding one look identical from the player's
  chair and the whole feature is invisible. Hence the **ignorance rule** (say so plainly, and name
  who would know — directional ignorance is a lead, a dead end is a wall) and **M0, the mouth
  test**: a throwaway spike against a *live* provider via `cathedral-headless --one-shot FILE`,
  before any store code. It is the go/no-go.
- **Propagation redesigned for the crowd knob.** `World::neighbours_by_distance` (`world.rs:478`) is
  a linear scan, no spatial grid; person-to-person proximity hops are O(carriers × N) and
  `config.ron` already ships `extra_ambient_npcs: 1000`. Replaced by two layers: **the ward's air**
  (8 wards, `BTreeMap<(PlanningWard, FactId), Drift>`, deposit+pickup+cooling O(1) on the round's
  own ladder poll, `round.rs:7400` `run_ladder`, already jittered 1–6 s per person) plus
  **stage-local mouth-to-mouth** inside `attention::on_stage`'s existing scan, so the wave is
  granular only where it can be seen.
- **The earlier draft's cited seam did not exist**: "the scheduler's per-poll distance pass" —
  `scheduler.rs` is the LLM turn scheduler and has no distance pass.
- **Merge rule** (new, and it is the player's main verb): fewer hops replaces the view, equal hops
  does not flip, more hops only warms, hops-0 is immovable. That is what makes beating your own
  garbled story to a ward *stick*.
- **Cold ≠ forgotten**: heat gates volunteering, not knowing; a faded fact stays in the store and is
  re-seated by relevance. Dropping cold tokens reads as amnesia and gets blamed on the LLM.
- **Sheet selection is relevance-first, heat-second** — "hottest token" is a gossip rule and the
  wrong one for interrogation, which is what every quest here is.
- **`FactView` is deltas, not text** (subject/place override + day offset): a String per holding is
  a megabyte at 20,000 carriers, and deltas are what make walk-the-chain a reconstruction.
- **Walk the chain promoted from "child" to M3** — garbling without a way to check is the game lying
  to the player.
- **Cadence target, stated as a number so knobs derive from it**: a fact minted at the Wickmarket is
  said in the Weigh Ward within ~one office (5–12 real min at `seconds_per_day: 3600`), every ward
  inside a game day. **Now a band** — see salience below.

**Salience — the third axis (added 2026-08-30, on the user's "infidelity spreads like wildfire, a
wickmarket squabble doesn't"):**
- The gap was exact: the pickup roll was `hash(fact, actor, stir) < curiosity_of(actor) × air.heat`,
  where the `fact` term supplied **hash entropy only**, no probability. Every fact crossed the city
  at one speed. Roll gains a third factor, `× salience(fact, actor)`, clamped once at the end.
- **Salience is not heat, and minting the juicy one hotter is the wrong fix.** Heat = *is this
  current*, decays. Salience = *is this worth repeating at all*, **never decays**. They multiply.
  The one-line design statement, and a test: **a cold scandal out-travels a fresh squabble.**
- **The number is never on the fact.** A closed `Topic` enum of nine (`Bed`, `Blood`, `Law`, `Omen`,
  `Stranger`, `Coin`, `Bread`, `Craft`, `Talk`) tags the fact; the numbers live in
  `assets/world/salience.json`. Base `1.00` is *defined* as the pre-existing cadence target, so
  nothing agreed gets re-tuned, and **every band `1.0` reproduces the pre-salience run exactly** —
  the flat-table identity, which is the regression guard.
- **Salience is a spread rate, never an importance ranking.** `bale.promise` is `Talk` (0.15) and
  goes nowhere — *that is why that quest is hard*. Dull facts reach the player via relevance
  selection (being asked for), never by being given a high band. This is the mistake the vocabulary
  exists to make visible.
- **Affinity** (topic × the listener's trade) folds the old "the poor carry it furthest" child into
  one table row (no occupation → ×1.4 on everything). `Bed` × `domestic_servant`/`laundress`/
  `tavern_worker`/`sex_worker`/`water_and_bath_worker` ×1.6 — the trades that are inside other
  people's rooms; `domestic_servant` is the commonest occupation in the cast (46). Precedent for
  named occupation sets already exists three times over: `notices::LAW_OCCUPATIONS`,
  `attention::RESERVED_TRADES`, `round::TRADE_OCCUPATIONS`.
- **Damping**: the subject never picks it up; anyone sharing the subject's `homes.json` door ×0.15.
  Result worth going to look at: **the last people to hear a scandal are the ones who live with it.**
- **Hedge erosion (M3)**: salience shortens the hop→phrasing ladder, so a top-band fact at 4 hops is
  still said as "they say" while a bottom-band one at 2 is already "third-hand". Zero new state,
  applies to every fact, and is the cheapest answer to the perceptibility risk. **Magnitude drift**
  (forty pounds becomes a hundred, biased upward by salience) is deliberately a *child*, not M3 — it
  needs a fact to carry a number and most don't.
- Milestones: base bands in **M2** (they change the roll the cadence is measured on — not later),
  hedge erosion **M3**, `put_it_about` **M4**, affinity + damping **M5**.

**The LLM mint path (same session). Facts previously spawned only two ways** — authored JSON and
minting at the `World::emit` whitelist. There was no LLM route, and `pass_word(fact)` was
ambiguously doing two jobs. Resolved into **three routes** and, after two rounds of cutting,
**exactly one new verb**:
- **`raise_word { topic, said }`** = coin a proposition. The only path by which a model creates a
  fact. Named after `raise_notice` (both bring an attributable, contestable object into the city).
  **Never `raise_fact`** — the model must not be told it is handling *facts*, since the feature turns
  on the gap between true and claimed; `word` is the city's register, `Fact` stays an internal type
  name no prompt says. `put_it_about` (a British idiom) and `spread_fact` were rejected.
- **Repetition and re-heating get no verb.** Warm carriers already deposit automatically on the
  ladder poll; and re-heating is a *consequence*, not a decision — so a relevance-seated fact
  re-heats on a speaking turn, sim-side, bounded to just above `VOLUNTEER_HEAT`. That rule hands the
  player the best verb in the feature for free: **asking about a dead story is what revives it.**
- **The occasion gate** answers "how does the model know when?" structurally rather than by prompt
  wishing: `raise_word` is in the verb list ONLY when, since the actor's last turn, somebody asserted
  something they do not `holds()`, or a percept reached them that minted no fact. Same discipline as
  `draw_mark`/`raise_notice`. Backstops: one raise per actor per office, and a
  `(topic, subject, place, day)` collision reject. It will under-fire; that is correct, coded mints
  are the staple.
- **The model picks the topic, never the number.** Rejected the obvious "let the LLM rate
  sauciness": self-reported importance inflates — everything a model just chose to say feels worth
  saying — and a free float is the tuning surface the spec refuses on principle. Topic is a
  *classification* with an external check. Slogan: **the mouth says what kind of thing it is; the
  city decides how far that kind of thing travels.**
- Guardrails = the safety argument: `source` is always `FactSource::Claimed(speaker)` (**a model can
  mint claims, never truths** — one invariant, one test walking every action-reachable mint);
  `seeded` is the speaker alone; `decays: true` forced; garble mask is the topic default;
  `subject` resolves only to actors already on the speaker's sheet; **an unknown topic tag falls back
  to `Talk`, the dullest band, so the failure direction is downward.** Costs no tokens — rides a turn
  already paid for.
- Falls out for free, and is a real verb: **the player cannot set the salience of their own lie** —
  the *hearer* classifies it. To spread something, make it sound like a scandal to the person in
  front of you; to bury it, tell it to someone who hears it as a trade matter.

**Readiness review (2026-09-02, spec unchanged, nothing implemented):** ~25 cited seams checked
against the code; all resolve within a few lines of the stated numbers. Corrections an implementer
needs and the spec does not have:
- **The knell has no sim seam.** `BellPattern::NameKnell` is host soundscape only (`src/soundscape.rs`
  never talks to the engine; `src/drive.rs:206` says the name-knell "waits on events nothing yet
  raises"), and the sim's own `emit_bell` is an `EngineMessage::Sound` to the player alone, not a
  `DomainEvent`. Minting from the knell (M2) needs a new host→engine bell command carrying the
  years. Suggested: swap M2's pair to custody commit + accepted sale (`Sale` events already carry
  `recipient_ids`), knell moves to M5 beside bells-as-amplifiers, which needs that command anyway.
- **The custody commit is not a `World::emit` event either.** `Custody::commit` (custody.rs:455)
  returns released holders; `announce_commitment` in engine.rs writes percept lines. The mint hook
  goes there, with hops-0 from `characters_within` at the station. `recipient_ids`-for-free is only
  true of speech, sounds and item/sale events.
- **The `raise_word` occasion gate is near always-on as written.** Inbox and recent_history are
  `Vec<String>`; "asserted something they do not hold" reduces to "a speech line matched no held
  fact", which is nearly all speech, and "a percept that minted no fact" is nearly every percept
  (30 `notify_percept` call sites). Decide before M4: narrow to speech addressed to the actor that
  seated no held fact, drop the percept leg, or accept that the per-office cap does the bounding.
- **Unknown-people rule unaddressed.** `perception::identify` renders anyone outside `knows` as
  "a stranger (id …)"; a fact subject the holder does not know, or a garble-swapped subject, must
  render through it (or the swap draws from the holder's `knows`), or names leak.
- **The player is not in the round** (`run_ladder` iterates `round.people`, never the player), so
  M4's player-as-carrier pickup needs its own seat — the stage scan at engine.rs:1413 is the natural
  one.
- Text nits: JSON example and prose say topic `word`, the enum says `Talk`; the deposit formula uses
  `talkativeness`, which does not exist (`curiosity_of` is the number); `GarbleMask`/`FactSource`
  variants, `GameDays`, `AreaId` are undefined (areas are `String` ids with no adjacency data, so
  "adjacent area" = next `NearestArea`); `Townsperson.home` is an `Option<Vec3>` point, not a door
  id, so "same household door" = equal home point. `holds()` collides in the ear with
  `Character::holds()` (hands) and the `you_hold` block.
- The numbers (VOLUNTEER_HEAT, pickup base, cooling, caps) are deliberately unstated; the M2
  derivation must account for pickup rolls being keyed on `stir`, which bumps only when a deposit
  *raises* the air, so the effective roll rate is set by the hourly cooling step, not the 1–6 s poll.
- M0 can start today: `cathedral-headless --one-shot FILE` prints the raw completion and
  `prompt_playgound/.env` is present. Golden fixtures: 27 files, one ignored regenerate test.

**M0 — the mouth test: GO (2026-09-03/04, executed, evidence kept).** 88 live one-shot calls
(`--one-shot` sends a file verbatim; the 22 golden prompt fixtures ARE real ~10 KB sheets, so no exporter
was needed) over three competing candidate wordings, scored blind. Evidence and the whole record:
`features/knowledge_and_rumor/m0_evidence/` (NOTES.md is the justification for every shipped string).

- **Winner `v2_structural`**, the only variant meeting all three thresholds and the only one with **zero
  invented specifics in 22 replies**. Its load-bearing clause is the one no other variant had: *a sheet with
  no what_you_know on it means nobody has told you anything — that empty place is itself an answer*, which
  buys the spec's `what_you_do_not_know` counter-block for free with no new block.
- **The spec's own prose lost.** `v1_spec` (01_facts.md's three sentences, verbatim) scored 3/5 on the
  go/no-go and **regressed against the no-prose placebo** — it pushed a witness into disowning what she saw.
  Do not assume a spec's prose is shippable because it is well argued; measure it.
- **`v3_register` (shortest) failed parroting by its own thesis**: hand a model phrases and it lifts them —
  four holders returned one sentence four times — and it fabricated *corroboration* ("half the quarter saw
  it"), which is worse than a wrong detail because it makes a rumour feel verified.
- **The go/no-go is provider-independent** (5/5 on kimi-k3 AND gpt-5.6-luna, and 5/5 again when the paragraph
  was moved to its real shipping position). **Parroting is NOT**: 7/8 on moonshot vs **4/8 on openai** with
  byte-identical sheets, because openai's replies are terser (138 B vs 204 B) so the shared fact+hedge core is
  the whole reply. **Prose cannot close risk 2** — the hop-rung split and M3's garbling must.
- Findings no wording can fix: **the adjacent-ask dead end** (0 of 3 variants gave the fact they held when
  asked about the thing standing beside it — belongs to M1 relevance selection, and it is the interrogation
  shape all three quests are made of); the hedge ladder collapsing hops 2/3/4 into one rung; and
  **`raise_word` suppression** — both providers reached for the ignorance rule instead of the verb on a live
  occasion, so the two paragraphs compete (M4 must re-measure with an unrelated fence example, since M0's
  with-occasion probe was contaminated: the fence's example line WAS the right answer byte-for-byte).

**Tooling defect found and fixed en route (f56a2c3):** moonshot's default `kimi-k2.5` is retired upstream —
every default-model call 404s. Default is now `kimi-k3` ($3/$15 per 1M, 5× the old price; `kimi-k2.6` at
$0.95/$4.00 is the near-price successor), and `PRICING` gained a row per served model because one unpriced
model makes the *whole* run cost `None`.

**The build plan is written and lives at `features/knowledge_and_rumor/plan/`** (00_decisions, 01_api,
02_numbers, 03_assets, M1–M5; ~8.6k lines), produced by an 11-agent code recon → three competing plans →
three judges → sectioned write-out. Measurement-first plan won. Its decisions that override the spec text:
mints go at `announce_commitment` + `raise_notice` (NOT the knell, which has no sim seam, and NOT a
`World::emit` interception); `said`/`own` are **templates** (`{subject}`/`{place}`/`{day}`) rendered through
one observer-aware `render_line`, which is what stops names leaking to people who do not know them (no NPC
ever learns a name at runtime — `actions.rs:554` writes `knows` only for non-LLM observers); `stir` is bumped
by the cooling sweep on a fixed half-game-hour grid so the roll rate is derivable; a baked 2.25 KB `WardGrid`
built *by calling* `crowd::nearest_ward` replaces its 321-mark scan; every deadline in game-days, never real
seconds.

**BUILD STATE (2026-09-05, handed off mid-build).** The pickup instructions live at the TOP of the repo's
`CLAUDE.md` — that is the entry point, then `features/knowledge_and_rumor/plan/README.md`. Commits:
`18bd26d` the one golden bless (alone), `0504d29` M1, `44d717d` M2, `a1381b1` M3 **marked UNREVIEWED in
its own commit message**. M4 and M5 not started; an M4 attempt was interrupted mid-edit and fully removed.

- **M1 and M2 were reviewed and each review found a real blocker in green code** — the transferable
  lesson, and it is now written into CLAUDE.md: a passing suite is not evidence a promise is kept. M1
  evicted on heat-at-learn rather than derived heat; M2's *cold scandal out-travels a fresh squabble*
  test backdated the ward's air but not the fact, so its witnesses re-heated it on the next poll and the
  spec's headline assertion passed while testing nothing. M2's slow end also summed warm mouth-hours at
  0.5 gh right endpoints while the window is 0.145 gh long, printing 0.000 all day.
- **M3 is committed unreviewed** — the one loose end. It is where a garbled subject could put a name in
  front of a reader who does not know that person.
- **M2's measured band is a baseline, not a test to re-bless**: `pollen_cadence.rs` must keep passing
  unmodified. No constant moved in M1–M3.
- **The plan's gate as first written could not pass**: `clippy -D warnings` exits 101 on nine sites
  predating the feature. Corrected everywhere to a delta against HEAD. Same for `cargo fmt`, which
  formats tree-wide (601 pre-existing hunks) regardless of the file list — use `rustfmt` per file.
- **Fable 5.1 ran out of usage credits mid-build**, killing every review agent pinned to it; and session
  usage limits interrupted the work three times, once leaving a half-built M4 in the tree. Do not let a
  long unattended chain start a build phase on an unreviewed base.
- Two live-provider jobs are still owed and both append to `m0_evidence/NOTES.md`: M3's Q4 parroting
  re-measurement (deferred, so that threshold stands failed at 3/8 on openai) and M4's uncontaminated
  topic-choice probe (M0's was worthless — the verb fence's own example was byte-for-byte the right
  answer, so risk 4's safety argument is still unevidenced).

Related: [[quest-forty-pounds-over]], [[gdd-one-bell-is-not-a-name]], [[law-and-order-status]].
