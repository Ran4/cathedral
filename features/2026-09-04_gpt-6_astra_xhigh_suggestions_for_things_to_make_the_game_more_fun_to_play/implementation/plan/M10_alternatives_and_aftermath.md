Status: Implemented (2026-12-15). The shipped case, `assets/world/alibi_in_stone.json`, now offers the alternatives: Corin's hush (eight sparks paid on agreeing, broken at the High Wick that reviews the theft and the shove by a sealed lodge of any matter it withholds or by telling what one turns on to anybody but Corin, and not by Odo asked or answering); his restitution to Warin (eight sparks at the Waning), on which he owns in his own words to what was said at the table and what he did, so that `alibi.admitted` is found on that and Odo's account and orders him taken, while, told it first, he owns to nothing and it rests on one source; Warin's one-use favour once a finding frees him; `alibi.handled`, found on the player's own account of watching Corin's Lamplight carry; Lise's day's leave to pass the service door, withdrawn for good once she learns of the catch or a finding against Corin; the words four findings put about; and Averil's surety when Warin's hold runs out on its date. The machinery is general and passed first on `assets/world/dev_aftermath.json` over `dev_rooms.json`: agreements that wait unoffered for a fact, are made between two of the cast, pay upfront, withhold several matters until their reviews, are breached by a lodge or a telling and carry an admission; one-use favours; finding words; owners' doors, leave to pass and its withdrawal; a keeper's own piece; a saved watch of a dated errand, fed by the host camera's sight samples (`EngineCommand::PlayerSight`, `targeting::sighting`), broken off by a wall, a glance away or a handoff and held into the player's own lodgeable account; sureties; the Case tab's due dates, brokered and favour rows, watch row and what a lodge would break; H at an owned door; and the drive verbs `mouse` and `wheel`. M9's lent paper now says it is lent, and an Ask under a lapsed leave says it ran out. Saves are checkpoint format 8, so older slots are refused. Verified under the capped worker with the fake provider: `cargo test --workspace` green on the final tree (2203 passed, 9 manual tests ignored) with the golden prompts unchanged, including route tests for [CASE_CONTRACT](CASE_CONTRACT.md) playthroughs 3, 4, 6, 7 and 8 on the shipped city and 9 as a save at each of M10's boundaries after which nothing is paid, moved, heard or taken twice; check 6 on `dev_rooms` + `dev_orders`; lockstep for an agreement before its deadline, a favour mid-carry, surveillance mid-observation and a reopened inquiry; host tests for the wall, an open journal and a load mid-watch; and the two fixed eyes on Corin's carry in `src/city/tallage.rs` (from A every step from rack to desk is seen; from B the first unseen step is walled). Headless drives on the fake backend showed checks 1–5 on the shipped city, across loads too: the restitution paid and the admission heard once, and its order carried out; the hush paid, then broken by a sealed lodge or kept with Odo asked; the carry watched from eye A (`DONE — You watched …`), broken off from eye B (`BROKEN OFF — … passed behind a wall …`) and missed with the journal open; the favour called in with a held-out wallet and kept, once; and, a day on, Lise's door and the asking refused as withdrawn and a resident never told the admission repeating it. Measured: the case adds 1,110 bytes to a fresh engine's public snapshot, M10's share 1 byte; every pack together lists 26 facts under inquiry, under the new `INQUIRY_FACTS_MAX` of 32. Still owed, and for a person: the developer's play-through and a look with live LLM cognition. Deferred: a redemption of the tools; Corin's repayment demand after a breach; anything the player sees of a surety (it is two percepts); and wording for M11's playtest (a favour being carried reads ACCEPTED, a brokered row's pill says "Agree to this", "Lodging this breaks" repeats the hush's whole terms under each of its seven matters, a broken-off watch says "the notary's seal's identity", the focus line still offers H after Lise withdraws, and a toast cuts a two-account admission reply at 300 characters; each fixed in M11). M7's to M9's other leftovers stand: the court stair and landing outside every space and shelter (M11 put them under a private shelter and the host's rain cover; they are still in no space), a search that finds nothing recording no account, the player taken only by an officer who meets them, and nobody taken before the next bell after a failed search or escort.

# M10 — Alternatives and aftermath

From: old M17 alternatives ([archive](archive/M17_alternatives_and_recovery.md)), the rest of M18
([archive](archive/M18_lasting_consequences.md)) and the host line-of-sight ray. R10 in
[PLAN_REVIEW](PLAN_REVIEW.md). Entry: M9.

Every GDD route becomes reachable, in reduced form where the review said so, and the consequences outlast the case.

## Scope

- **Private admission.** A voluntary confirmed admission with an independently supplied detail ("Leave the pledge" /
  "Then neither"), delivered under seal. A detail established as leaked defeats it; the physical chain stays
  available.
- **Hush and restitution** as M7 agreements with distinct parties: hush is Corin → player, restitution is
  Corin → Warin. Sealed delivery to Mott breaks the hush terms.
- **The four GDD side routes (Q12)**, in reduced form:
  - sponsorship as an effect of Warin's release (as built, a surety: when his hold runs out on its own date, he and
    Averil are each told its terms; a release by a finding or a recall tells nobody);
  - E13 surveillance, with a host line-of-sight ray for continuous observation (a wall or exchange breaks it);
  - Warin's cart favour as a one-use agreement (as built, he carries one whole thing the player holds out to him to
    the comparison table);
  - the not-supplied admission detail.
- **Entry grants and revocation** (deferred from M6, whose leave covers searching one piece of furniture until it
  runs out). An owner's consent to enter a named scope, such as an access point, and its withdrawal by that owner;
  revocation and expiry are honoured when the act commits. M6's grant record is widened, not joined by a second
  store. Lise's passage access is the first caller.
- **Reopening.** A closed inquiry reopens on new evidence without reseeding or resetting other outcomes; a corrected
  finding recalls its order (M7). As built, this is M4's: another account lodged on a matter found short dates its
  second review.
- **Aftermath.** Relationships and later dialogue follow what each person learned; Lise may grant or restrict passage
  access (the entry grants above); the tools return only on genuine redemption or a valid release. As built, nothing
  redeems or releases them: they stay pledged, and the findings say so.

## Not in scope

Disclosure-history diagnostics, relay windows, an adversarial matrix, a universal reputation score.

## Dev fixture (D01) and lockstep (D06)

Agreements, surveillance and reopening first pass on the dev fixtures. Lockstep scenarios: an agreement before its
deadline, surveillance mid-observation, and a reopened inquiry.

## Acceptance (player-visible)

1. [CASE_CONTRACT](CASE_CONTRACT.md) playthroughs 3, 4, 6, 7, 8 and 9 each play through.
2. Accepting hush pays eight sparks once, and a sealed submission to Mott breaks it; Odo speaking does not.
3. Watching Corin at Lamplight: losing sight behind a wall breaks continuity, and the record says so.
4. Warin's favour can be redeemed once on its stated terms.
5. Returning a day later, and again after a load, people act on what they learned: guards, Lise's access, gossip.
6. A corrected finding reaches the officers by travelling, and a distant guard may still act on the old order.

Edge cases worth reusing: [VERIFICATION](VERIFICATION.md) V67–V74.
