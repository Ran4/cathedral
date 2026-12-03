Status: Implemented (2026-11-26) on the dev pack `assets/world/dev_cases.json` (two matters; off by default, `CATHEDRAL_CASE_PACKS=world/dev_cases.json` loads it for one run). The journal's Case tab lists each matter with the accounts given of it, asked by typing, voice or the tab's ask control; picks, a lodge control and the city's refusal reasons; the dated review's partial or full finding; and a REQUESTS list. New accounts and reviews are toasted over whichever page is open. A bell now breaks a talk for a round leg or the lamp beat that came due during it, and the player's caption counts only hearers looking their way. Verified under the capped worker: `cargo test --workspace` green on the final code (1880 passed, 9 manual tests ignored), and a headless drive of the dev pack on 2026-11-23 whose Case tab showed checks 1–5 and 7. One account came by typing and one by the control, each with its speaker and time. A one-witness bundle got a partial finding wanting only an independent source, and two retellings of one witness counted as one source. Both reviews were held while the Words tab was open across the city; the overlay's notice line said there that a review was held, and the Case tab reported both afterwards. Lodging the second witness gave the authored full finding. A promise was listed as `SAID — words only` with nothing done. After loading a save made between lodging and review, each matter was reviewed once with the same finding. Check 6 is the pin tests (a pinned receipt outlives 70 later ones and the Case message still lists it); check 8 is the loader tests and `cathedral-headless --cases` refusing seven broken packs with a readable reason. No costs were measured. Still owed, after a reboot (the GPU driver has refused game runs since 2026-11-24): an on-screen look at what the review fixes changed after that drive, which tests pin: account rows dated `on day N` (the dev pack's mistaken barrow retelling reads `on day -1`) and the caption `heard by N people looking your way`. A spoken question takes the typed line's path and was not driven separately. Deferred: SAID rows come from a plain match on "i will", "i'll" or "i shall" in any heard line, so overheard lines can crowd the 12-row list until M7's orders; the loader does not yet refuse a fact listed twice in one inquiry or the player as reviewer, witness or subject, nor say which of several packs it refused; no test pins the Case record's use of the unknown-people rule, which M9's real cast will exercise. A loaded matter is listed from world creation; M9 decides how a case becomes known. Other deliberate limits are noted under Scope. Saves are format 2, so older slots are refused.

# M4 — Accounts, inquiries and findings (the first playable dev case)

From: old M9 ([archive](archive/M9_inquiries_and_evidence.md)), the core of old M10
([archive](archive/M10_conversation_and_interface.md)), M8's review trigger and M13's pack loader. R4 in
[PLAN_REVIEW](PLAN_REVIEW.md). Entry: M3.

The first thing a human can play: question two witnesses in a small dev case, lodge what they said, and get a
finding at a dated review whether or not the player attends. Provenance already exists (`Held{hops,from}`); what is
missing is a deterministic way to ask, evidence the player cannot lose, and a bundle evaluator.

## Scope

- **Asking.** An explicit "ask about" control (as built, one per matter on the Case tab, asking whoever the crosshair
  rests on), and one NPC verb, `recount {}`, which takes no argument and records the inquiry facts seated on the
  speaker's sheet, so a spoken answer mints the same receipt as the control (D04). A model cannot recount what the
  speaker does not hold.
- **Evidence the player keeps.** Evidence records extend `knowledge.player_learned`: each receipt carries `accounts`,
  one per speaker, and a receipt with accounts is the pin; the knowledge README says quests own no receipt store of
  their own. A pinned account survives the 6-holdings / 64-receipts caps.
- **Inquiries and findings.** Lodge a bundle with a reviewer. The evaluator applies data rules (independent origins,
  dated observation, identified object, confirmed account, contradiction) bound to one actor/object/incident/interval,
  and returns a partial or full finding. Missing-link text names only what the lodged bundle lacks, never unlodged
  evidence or a suspect (D04). Two retellings of one witness are one origin. As built, it applies independent
  origins, confirmed account (`recount`) and contradiction, bound by incident (an inquiry's fact list); dated
  observation, identified object and actor/object/interval binding wait for M6 and M9.
- **The dated review.** A review at a calendar office: lodging dates it at the next ringing of the reviewer's office,
  and the engine holds it on that poll (`inquiry::hold_reviews`), not through the reviewer's round. It happens with
  what was lodged whether or not the player is there; the result reaches the Case tab.
- **Interface (D04/D05).** A request-status list showing a spoken intention, a pending request, an accepted
  undertaking, work in progress and a completed or interrupted action; an NPC's "I will…" looks different from a
  committed action. As built, the rows are SAID, PENDING, ACCEPTED, DONE and BROKEN OFF; work in progress (UNDER WAY)
  arrived with M6's comparisons. A lodge panel, a Case tab, preserved drafts and specific refusal reasons. Open panels
  show change notices; events missed while reading land in the Case tab. Nothing pauses.
- **Case packs.** A loader that refuses bad cross-references with a readable error. The game host reads case packs
  (`smart_actors.knowledge.case_packs`), which carry their own fact rows, so `fact_packs` stays headless-only. Packs
  seed only on a fresh world, never on restore (D02).
- **Conversation obligations (Q13).** Scheduled round legs, appointments and duties break a player conversation after
  one excuse-yourself turn. As built, a round leg or the lamp beat that comes due during the talk breaks it; a leg
  already owed when the talk began still waits, or everybody met away from their post would walk off; stock visits
  and production stay paused by talk; and M4 has no appointment, because the review is not a physical meeting.
- **Fix: "heard by N".** The badge (`hud.rs`) counts only listeners who can see the speaker (`heard by N people
  looking your way`).

Q3 (D08): no early real-case slice; dev mini-cases until M9.

## Not in scope

A typed binding engine or strategy DSL, an observation archive tier, dictation purpose binding, the record delta
protocol, generic authoring tooling, accessibility matrices.

## Dev fixture (D01) and lockstep (D06)

Two dev disputes with different shapes: one cleared by two independent witnesses with no offender, and one with a
correlated-rumour trap (two people repeating one witness) and a corrected statement. No Alibi cast or IDs. Lockstep:
save between lodging and the review; the restored run reaches the same finding once.

## Acceptance (player-visible)

1. Ask two witnesses about the dev incident by typing, voice or the control; each account appears in the Case tab
   with its speaker and time.
2. Lodge both: the review gives the full finding. Lodge one: a partial finding that names only the missing kind of
   support.
3. Lodge two retellings of the same witness: they count as one source.
4. Spend the review's office reading the journal elsewhere: the review still happens, and the Case tab reports its
   real outcome afterwards.
5. An NPC saying "I will fetch the reeve" shows as an intention, not a completed action.
6. Hear many other rumours: the pinned accounts are still there.
7. Save between lodging and review, load: the review happens once with the same finding.
8. A pack with a dangling reference is refused at load with a readable reason.

Edge cases worth reusing: archive V38–V42 (remove each support; cross-case mixing; hidden-cause noninterference;
autonomous NPC lodging; amended findings) and V43–V46 (input parity; stale draft; unknown off-stage result).
