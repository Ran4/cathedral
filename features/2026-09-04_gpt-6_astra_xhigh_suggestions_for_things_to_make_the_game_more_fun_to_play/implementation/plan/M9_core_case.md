Status: Implemented (2026-12-14). A fresh world opens with the shipped case, `assets/world/alibi_in_stone.json`, by default (`KnowledgeSettings::default` and `default_config.ron`, so the shipped `config.ron` needs no change); an empty `CATHEDRAL_CASE_PACKS=` opens the city without it, as `cathedral-headless` and the test configs do. The pack dates its history from the opening day: the incident's facts, Odo's and Lise's accounts already lodged with Segwin Mott (now a major, posted to the toll-house bench) and his docket copies of them, Warin held at the toll-house on the recorded finding until the Waning after the opening, the pledge, the false release and the counterfoil as readable documents, the packet and the pledged tools in the loft rack, Corin's Lamplight errand, and seven matters Mott reviews. The machinery it needed is general: a pack history (pre-lodged accounts, memories, standing leave, a hold seeded on recorded grounds), findings that want every point, comparisons of two named things, things in hands with keepers who take them back, leave on a full finding that passes an owner but no lock (a LEAVE row on the Case tab), an Ask that hands over what that leave covers or lends a paper the matter's comparison needs, an issuer who carries out his own order, a finding's order raised even past the ward's warrant ceiling, and a zero-leash post that stands its person on its own point, apart from everyone else. The dev fixture is `assets/world/dev_findings.json` over `dev_rooms.json`; saves are checkpoint format 7, so older slots are refused. Verified under the capped worker: `cargo test --workspace` green on the final code (2149 passed, 9 manual tests ignored), golden prompts byte-identical, every dev pack deciding with the case loaded and absent, lockstep twins saved before the retrieval (warned and not), between lodging and review and 30 m into the escort, and five route scenarios on the shipped city with the fake provider. Headless drives on the fake backend showed checks 1–5 on screen: the main path to Warin's release on the recall and Corin seized by the guard who reached him and committed to the Stone House; the clearing by the two cry witnesses alone, with no order; reviews missed, then a desk search on the finding's leave and the packet taken; missed reviews read off the accounts lodged before the opening; and loads mid-escort, between the missed reviews and the hold's end, and late, each giving one commit, one discharge and one packet. Measured: the case adds at most 2 KiB to a fresh engine's public snapshot (1,109 bytes when first measured, pinned by a test), which is already 217,377 bytes without it; only `build_world`'s canary (137,169 bytes) is held to 160 KiB. Still owed, and for a person: check 6, the developer's play-through, and a look with live LLM cognition. Deferred: a search that finds nothing records no account, so an empty rack is not among the desk's grounds; a lent paper reaches the player as handed over, with no word that it is lent; and M7's and M8's other leftovers stand (the court stair outside every shelter, which M11 put under a private one, the ask in the last lift's first half minute, the player taken only by an officer who meets them, nobody taken before the next bell after a failed search or escort). To play it: `cargo run`, walk to the Tallage toll-house, talk to Segwin Mott at his bench and Odo Trask at the counter, and follow the matters on the journal's Case tab (J); the first reviews ring at High Wick on day 3, about 72 minutes in at 1×.

# M9 — The core case (D01 review point)

From: old M15 incident and cast ([archive](archive/M15_incident_and_cast.md)), M16 core investigation
([archive](archive/M16_investigation_and_public_review.md)) and the core of M18
([archive](archive/M18_lasting_consequences.md)). R9 in [PLAN_REVIEW](PLAN_REVIEW.md). Entry: M8.

The quest becomes playable from a fresh world to Warin's release and Corin's guard-executed arrest. This is the D01
review point: the developer plays it before alternatives are built. [CASE_CONTRACT](CASE_CONTRACT.md) is the content
contract; [CASE_CHECKLIST](CASE_CHECKLIST.md) is the outcome list.

## Scope

- **One established history (D02).** A case pack installs the cast roles, the crime's fixed history, the documents
  (pledge, false release, counterfoil), Odo's E01 account and Lise's deposition when the world is created, with the
  incident's calendar anchor resolved and stored then. Restore never seeds (D02); a late developer start advances from
  the same anchor rather than creating a new one. As built, the anchor is the opening day (`days_from_opening`),
  resolved into absolute dates at install and saved, so a load or a world run on keeps it; there is no separate
  late-start lever, and a fresh world opened on a later `start_day` dates the history from that day.
- **Cast.** Corin, Lise, Odo, Warin, Averil, Gile and Mott, with Mott promoted to a major. Ordinary work continues
  around the incident.
- **Warin's hold.** Warin is held at the Tallage station on recorded grounds with a game-time expiry (M7), not through
  the Stone House "prisoner" circumstance. Deferring the review cannot extend it.
- **The packet.** In the loft rack at opening; Corin's Lamplight retrieval is an M6 dated errand that a learned
  warning can change.
- **Core routes** ([CASE_CONTRACT](CASE_CONTRACT.md) playthroughs 1, 2 and 5): early physical recovery with the
  wallet chain; Warin cleared by the two independent cry witnesses with no Corin case; and the late wallet-then-desk
  route after missing retrieval and review.
- **Core consequences.** Warin's actual release, the order against Corin executed by guards (M7), and the packet's
  custody and return.
- Content lives in data. The no-case-IDs grep stays clean.

## Not in scope

Private admission, hush, restitution, sponsorship, E13 surveillance, the favour and reopening (all M10).

## Dev fixture (D01) and lockstep (D06)

The M4–M7 dev fixtures keep passing with the case pack loaded and with it absent. Lockstep scenarios at the decisive
boundaries: before retrieval, between lodging and review, and with Corin's arrest in progress.

## Acceptance (player-visible)

1. From a fresh world, the main path plays to Warin's release and Corin's arrest by a guard who actually reached him.
2. Clearing Warin with the two cry witnesses alone is a complete, acknowledged outcome.
3. A player who misses retrieval and the review still reaches a lawful desk search and the packet.
4. A review the player misses decides on what was lodged, including what NPCs lodged themselves (the
   accounts the pack lodges before the opening; nobody but the player lodges in play).
5. Saving and loading at each decisive boundary duplicates no object, payment, hearing or arrest.
6. The developer plays it and their notes drive revisions before M10.

Edge cases worth reusing: [VERIFICATION](VERIFICATION.md) V64–V66 and V71, and archive V61–V63 (one established
history, operative papers, a stable cast in the city).
