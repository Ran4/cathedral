Status: Implemented (2026-12-16). Before the developer plays, eight fixes, each with a test: the focus line offers H only where asking could give leave (not once an owner has withdrawn it, nor where the owner never gives it, such as the private desk); a broken-off watch reads naturally; a successful reply, such as an admission's two accounts, is no longer cut at 300 characters; a favour being carried reads `UNDER WAY`; a brokered agreement's pill reads `Bring them to agree`; each withheld matter says in one line whose agreement lodging it breaks; a refused voice selection toasts only its reason; and the Tallage court stair and landing are under their roof, for the sim (a private shelter) and for the host's rain. That shelter row changes the geometry fingerprint, so every save made before it is refused as "the city has been rebuilt" (no format bump; still format 8). `cathedral-headless` gains `--load SLOT` and `--coherence`. Verified under the capped worker on the fake backend, headless, besides `cargo test --workspace` (2,208 passed, every lockstep twin among them): check 2, M9's main path driven to Corin seized and committed to the Stone House, each once, with screenshots; check 3, three fresh fake days and two days on from each of two played slots, all coherent (no order stuck, nothing in two places, nothing reseeded, no agreement decided twice), the admission slot's order walked to COMMITTED with nobody playing; check 4, frame and sim cost against `36b1443` at +0 and +2,000 residents, relative under the cap, with two small regressions explained (the tour's frame +2.0% and +2.7% from M5–M8's code and geometry, and the case's own sim pump +4.2% at +0); and check 5, a save at each of ten decisive boundaries carried on correctly in a fresh process. Owed, and for a person: check 1, the developer's playtest (the [Playtest guide](#playtest-guide-check-1) below), a look with live LLM cognition and voice, and, if wanted, the uncapped perf look under check 4; [Not built](#not-built) lists what is left.

# M11 — Playtest and release

From: old M19, shrunk ([archive](archive/M19_acceptance_and_release.md)). R11 in [PLAN_REVIEW](PLAN_REVIEW.md).
Entry: M10.

Show that the finished quest is sound when played, and record what it costs.

## Scope

- **Developer playtests** across the routes in [CASE_CHECKLIST](CASE_CHECKLIST.md), by keyboard, typing and voice.
  [PLAYER_EXPERIENCE](PLAYER_EXPERIENCE.md) has the revision criteria.
- **One headless drive run of the main path** (`CATHEDRAL_HEADLESS=1`), with screenshots at the decisive moments.
- **A multi-day fake run** (`cathedral-headless --fake` with the case pack) over several game days.
- **Performance:** `scripts/perf_suite.sh` at the default city and at +2,000 residents, compared with the pre-quest baseline.
- **Lockstep scenarios** at the decisive boundaries all pass.
- **Bookkeeping.** Update the plan's status, move the feature to `features/implemented/` and update
  `features/order.json`.

## Not in scope

Frozen budgets, the 20,000-resident gate, an accessibility matrix, a release record.

## Acceptance (player-visible)

1. The developer plays the main path and at least two alternatives without help, and can explain what supports
   each finding.
2. The headless drive run of the main path reaches Corin's arrest, and its screenshots show it.
3. The multi-day fake run ends with a coherent city: no stuck guard, no duplicated item or payment, no reseeded case.
4. Frame cost at default and +2,000 residents is reported against the baseline, and any regression is explained.
5. Save → load at every decisive boundary continues correctly in a fresh process.

## As built

M11 adds no authoritative state, verb, event, checkpoint format, dev fixture or lockstep twin: the eight fixes the
status line lists, each with a test, two `cathedral-headless` flags, and the runs the status line reports, all through
the capped worker (40% of one core) on the fake backend, headless. Bookkeeping: the plan's status lines,
[CASE_CHECKLIST](CASE_CHECKLIST.md)'s ticks and `features/order.json` are updated; the folder itself moves to
`features/implemented/` after the milestone's commit, since the worker's runner and job scripts live in it.

### `cathedral-headless --load` and `--coherence`

`--load SLOT` continues from `saves/SLOT.save` (relative to the working directory, where the game writes) instead of
a fresh world, restored as the game restores it, and prints `[load] slot SLOT: <label>`. Its preconditions:

- save the slot at 1×: the restored clock keeps the T key's scale, while `--watch-clock` counts the CLI's own
  3600 s days;
- a restore installs nothing and keeps the saved world, its time and its weather, so the flags that shape or poke
  a fresh world are refused beside it: `--cases`, `--extra-ambient`, `--know-everybody`, `--seconds-per-day`,
  `--start-day`, `--start-office`, `--weather`, `--say` (spoken from the fresh spawn), `--trace-knowledge` and
  `--pollen-seed`; `--facts` is still read, because the fact catalog is not saved.

`--coherence` (it needs `--watch-clock`, and caps the step at 0.4 s so escorts and errands are really walked) checks
the world after every poll and ends with one line:

```
[coherence] N polls, day D1 <office> to day D2 <office> (G game days); matters M (F found); agreements A (k kept, b broken); orders O (<state> n, …); held H; items I; stuck s, in two places t, reseeded r, decided twice d
```

then up to ten `[coherence] FAULT …` lines, and exits non-zero on any fault. F counts the matters whose last review
found them in full; a review that came up short is not one. Stuck is an order on a live notice in
Issued through Escorting whose last step is more than a game day old (Suspended is the law's own stated wait and is
not policed), or Seized/Escorting with no custody record for it, or one officer on two such orders, on two polls
running. In two places is `World::check_invariants`. Reseeded compares the matters and the decided agreements with
the run's start. Decided twice is an agreement that, once kept or broken, is ever seen in another state: only
`agreements::tick` decides one, only while it is accepted, and pays it in the same step, so a second decision would
pay it twice. (The M11 runs were also checked from stderr: each `[agreement] <id> kept|broken` line appeared once.)

### What the runs cover

The fresh multi-day run has no player: it exercises the clock, the rounds, the night office, the reviews on what the
pack lodged, the hold's date, orders and custody, but asks, lodges, tells and agrees nothing, so no agreement is taken
up and none falls due. The two runs carried on from played slots, the main path's end and the restitution agreed with
the admission lodged, add a paid agreement and an order walked to the Stone House with nobody playing.

Check 5's ten boundaries are: before the retrieval, unwarned and warned; lodged before review; mid-escort; the hush
before its deadline; the favour mid-carry; mid-watch; a reopened matter (dev packs `dev_rooms` and `dev_orders`); a
day on after Lise withdraws her leave; and the restitution agreed with the admission lodged, before its bells. Each
was saved in one process and carried on in a fresh one, where nothing that had happened before the save happened
again. M9's two routes across a load that are not boundaries were not rerun.

### Check 4: performance against the pre-quest baseline

The baseline is `36b1443` ("Establish Alibi M0 baseline", 2026-09-07), built from `git archive` inside `target/`
with today's dev profile and its LFS textures and sounds replaced by this checkout's (only `city_map.png` differs).
Each side ran on its own tree's assets, from a scratch working directory holding only its own `default_config.ron`
(so this checkout's git-ignored `config.ron`, with its 1,000 extra residents, was never read), with
`CATHEDRAL_EXTRA_NPCS` set to 0 or 2000. The drives were the TOUR and stand-still of `scripts/perf_suite_headless.sh`,
each begun with `weather clear`, at 1920×1080 on three arms (base; HEAD with `CATHEDRAL_CASE_PACKS=` empty, "nocase";
HEAD with the case) at +0 and +2,000 residents, twice in alternating order, and `cathedral-headless --stage
--trace-motion` measured the sim. The cap applies to both sides, so every figure is relative: absolute frame times are
the cap's, and the GPU idles in a low-power state at the 5–7 fps the cap allows, so GPU pass times are not comparable
and the pipeline counters are reported instead. A change counts only if it is beyond both arms' round-to-round
noise in both rounds. Mean of two rounds, ratio to base in brackets:

| Run | base | nocase | case |
|---|---|---|---|
| +0 tour, CPU p50 (ms) | 94.9 | 96.8 (1.02, regression) | 93.1 (0.98) |
| +0 stand, CPU p50 (ms) | 95.6 | 95.2 (1.00) | 94.9 (0.99) |
| +2000 tour, CPU p50 (ms) | 183.8 | 188.8 (1.03, regression) | 190.0 (1.03; within noise of nocase) |
| +2000 stand, CPU p50 (ms) | 187.1 | 188.0 (1.00) | 185.6 (0.99) |
| sim mean pump (ms), +0 | 3.40 | 3.30 (0.97, an improvement) | 3.44 (1.04 of nocase, regression) |
| sim mean pump (ms), +2000 | 34.17 | 34.42 (1.01) | 34.64 (1.01) |

CPU p95 and p99 and the engine-pump probe are within noise everywhere. GPU work (vertex and fragment invocations,
clipper in and out) is 1.00–1.02× base standing still and 1.02–1.10× on the tour. Entities: 18,140 → 18,237 →
18,243 at +0, and 70,645 → 70,742 → 70,748 at +2,000, where every arm placed all 2,000 residents.

- **The tour's frame cost, base → nocase (+2.0% at +0, +2.7% at +2,000)**, is code plus geometry: the M5 dev rooms
  building and M8's Tallage court, stair and roof are in view, 97 more entities, and small rises spread over several
  systems with no single cause (smoke, controller, body pose and vermin at +0; the engine pump +1.6 ms, within its own
  noise, at +2,000). Standing still shows no change.
- **The case's own sim cost at +0 (+4.2%, 0.14 ms a poll)** is its per-poll work: nine matters, the agreements, the
  hold's order and custody, and the case's posted people. At +2,000 it is within noise.

An uncapped look needs the cap gone and each side on its own defaults. Outside the worker, with its queue idle, in
this checkout and in a checkout of `36b1443` with its LFS files: move any `config.ron` aside, so that each reads its
own `default_config.ron` (the game reads `config.ron` first, and this checkout's asks for 1,000 extra residents),
then `cargo build --release`, `CATHEDRAL_EXTRA_NPCS=0 bash scripts/perf_suite_headless.sh <tag>` and
`CATHEDRAL_EXTRA_NPCS=2000 bash scripts/perf_suite_headless.sh <tag>2000` (with `CATHEDRAL_CASE_PACKS=` for the no-case
arm). The suite's drives leave the weather to the default timeline, where the measured ones began with `weather
clear`. For the sim, from each checkout's root:
`target/release/cathedral-headless --fake --stage --weather clear --extra-ambient N --start-day 2 --watch-clock 0.25
--trace-motion` (with `--cases assets/world/alibi_in_stone.json` for the case arm).

## Playtest guide (check 1)

Check 1 is the developer's, by keyboard, typing and voice. This guide names neither the culprit nor which accounts
suffice.

### Part A: read before playing

- `cargo run`. The case is on by default, and a fresh world opens at Dayspring on day 2.
- Keys: **J** opens the journal, and its **Case** tab is the record. **T** cycles 1×, 10× and 60× (a game hour is
  150 s at 1×). **F6** saves and **F9** loads. **Enter** types to whoever you face, **V** is the microphone, **Esc**
  opens the settings (speech-to-text and voices) and **X** cycles the NPC voices. **I** is the inventory. The line
  under the crosshair names whom you face, and **U**, **H**, **O** and **L** when they apply; at a crowded spot, step
  round until it names the one you mean.
- The one pointer: talk to the people at the Tallage toll-house.
- As you play, note what [PLAYER_EXPERIENCE](PLAYER_EXPERIENCE.md)'s revision checklist asks for: your goal, where
  you hesitated, what help you wanted, and your own explanation of each finding.
- A route counts toward check 1 only if you played it before reading Part B.

### Part B: read after free play, or when stuck

What each thing needs:

- **Ask:** face the person, then the matter's Ask button on the Case tab, or type a question to them.
- **An owner's leave:** H, with the owner in earshot. The rack's lasts an hour; then U opens it.
- **Examine:** within 4 m of the examiner, who must be standing, with each thing in your hands or theirs.
- **Pick and lodge:** pick accounts on the Case tab, then lodge with the reviewer in earshot, before their bell.
- **Watching the Lamplight carry:** see the take at the rack, then keep the carrier within 30 m and 35°, with no
  wall between and no journal, inventory or menu open, until it is put away.
- **Bargains:** offered once the payer learns what was logged.
- **The favour:** hold out one whole thing to the one who owes it.
- **Door leave:** H at the door; it can be withdrawn.
- **A finding's leave:** 72 hours (three days) on what it names.
- **Reopening:** lodge more on a matter that came up short.
- **The surety:** when Warin's hold runs out on its date he and Averil are each told the surety's terms; the Case
  tab shows nothing of it.

How to read what supports a finding: under each matter, the LODGED rows are what the reviewer read, and each
account's source says "saw it themselves" or "had it from X". "Reviewed at …" gives the full finding, or "Not
established…" with what it is "Still wanting". Below come LEAVE ON THE FINDING, and the ORDER lines with each dated
step.

Also owed: a look with live LLM cognition and voice. If this folder has moved to `features/implemented/` before the
playtest, its notes and revisions go in a new file under `features/`, since implemented records are not rewritten.

## Not built

Left documented, from M7–M10 and from M11's own runs:

- a search that finds nothing records no account, so an empty rack is no ground for the desk;
- the player is taken only by an officer who meets them;
- nobody is taken before the next bell after a failed search or escort;
- redeeming the tools, which therefore never leave Lise's pledge;
- Corin's repayment demand after a breach;
- anything the player sees of a surety (it is two percepts);
- the "alibi corrected" and "opportunity" findings and the hoist tenders' testimony ([CASE_CHECKLIST](CASE_CHECKLIST.md));
- a spot of his own for Corin: the case pins only the people it posts, so through the morning somebody else can stand
  where he works at the Tallage and take the crosshair (check 5's boundary 2 met it twice at his spot).
