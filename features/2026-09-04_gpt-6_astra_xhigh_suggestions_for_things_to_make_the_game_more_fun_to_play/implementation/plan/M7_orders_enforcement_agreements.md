Status: Implemented (2026-12-11). A full finding that names a subject issues an order, carried on the ward notice, to its reviewer alone; the order, and a later finding's recall, pass from officer to officer by word of mouth. A guard who has it searches the places the law knows, seizes the subject, through a locked door if need be, and walks them to the Stone House, where they are held until the review's office rings. The Case tab dates every step and toasts new ones. An agreement taken up there puts the payer's sparks by, and at its office pays once or breaks with its stated word. NPC escorts now commit on arrival. The dev pack is `assets/world/dev_orders.json`, laid over `dev_rooms.json`; saves are checkpoint format 5, so older slots are refused. Verified under the capped worker: `cargo test --workspace` green on the final code (2056 passed, 9 manual tests ignored), golden prompts byte-identical, and fourteen headless drives. On screen: the whole of checks 1, 5 and 6, and six of check 2's situations (interrupted, locked, competing duty, the law holding as many as it can, recall, already held). The absent and stale situations and checks 3 and 4 rest on named tests. No costs were measured. Still owed, and for a person: the arrest watched with live LLM officers, since every drive used the fake backend. Deferred: the one-use favour, and agreements between two of the cast, which nobody can take up yet (both M10, whose restitution needs the second); a full finding refused because the ward already carries as many warrants as it can never gives its order later (M9's order should know); after a search that found nothing or an escort that came apart, nobody is taken before the next bell; and the player has no round, so is taken only by an officer who meets them.

# M7 — Orders, enforcement, agreements

From: old M11 orders ([archive](archive/M11_orders_and_dispositions.md)), M12 enforcement
([archive](archive/M12_dynamic_enforcement.md)) and M8's agreements; replaces
[archive/LAW_PROTOCOL.md](archive/LAW_PROTOCOL.md). R7 in [PLAN_REVIEW](PLAN_REVIEW.md). Entry: M6.

D07: a finding produces an order, and the ordinary city carries it out. Pursuit is the one genuinely missing piece:
nobody searches for a warrant subject today.

## Scope

- **Orders on the shipped law.** Extend `WardNotice`/`CustodyRecord`; don't add nine record types. The order becomes
  the warrant rung (Q7): every warrant is pursued, and one discharged warrants nothing more.
- **Explicit states.** An order-state enum for D07's ten states: issued, received, assigned, searching, encountered,
  seized, escorting, committed, suspended, discharged.
- **Pursuit.** A small service on `take_into_charge`. An officer who has received the order searches known leads
  (last sighting, home, workplace, a report), never the subject's live position; an empty address is a failed lead.
  Then seize, escort and commit through the existing custody code.
- **Holds.** Holds grounded in an order or finding run on game-day expiry (Q8). Ordinary custody keeps its
  240 s/360 s release and the city-wide cap of 4. As built, only a finding's order grounds a hold: one on a summons
  that hardened at its bell keeps the ordinary release.
- **Recalls** travel to officers the way the order did (Q9), so a distant guard can still act on stale orders.
- **Locked premises.** An officer holding a delivered order may open a locked door (M5) to execute it (D07).
- **Agreements.** One small record (payer, payee, purpose, terms, deadline, state) for hush and restitution. Funds
  are reserved on acceptance and paid once; kept or breached is decided at the deadline. As built, the player is one
  of the parties, and the one-use favour, which has no payment to make, waits for M10.
- **Fix: hearsay stays hearsay.** An LLM `raise_notice` without first-hand knowledge stays hearsay, and hearsay cannot
  climb to an executable warrant (today it can, through `summon` → `issue_warrants`). As built, a word naming an
  accused is first-hand only if nobody but the raiser and the accused told the raiser anything in the game hour before
  the turn's prompt was built, and the raiser either had the accused in earshot, through no shut door, then or when the
  word lands, or is the one wronged; "told" is read off what the sim records, so talk merely overheard does not count.
- **Fix: who may release.** Release and settlement of grounded holds are limited to a finding or the issuer (today the
  single `is_law` gate lets the victim or a witness free a prisoner).

## Not in scope

Fairness queues, intake reservations, rosters, mandates and tombstones, an order registry, a separate quest police
service.

## Dev fixture (D01) and lockstep (D06)

A dev finding against a dev subject who is elsewhere in the city, plus a dev agreement. Lockstep: save with a guard
mid-escort and an agreement pending; the restored run commits once and pays once.

## Acceptance (player-visible)

1. A finding issues an order while the subject is across the city; a guard learns it, searches, finds, seizes,
   escorts and commits them, and the hold lasts until the review. The status list shows each state as it happens.
2. D07's eight situations each end in a defined, visible outcome: the subject is absent; the guard's information is
   stale; the journey is interrupted; the premises are locked; the guard has a competing duty; no officer is
   available; the finding is corrected (recall); the subject is already held for another matter.
3. A rumour can bring a summons but never an executable warrant.
4. The victim or a witness cannot release a grounded hold; the issuer or a finding can.
5. An agreement kept pays exactly once; breached, its stated consequence follows; a reload pays nothing twice.
6. Save with a guard mid-escort, load: the escort continues and commits once.

Edge cases worth reusing: archive V47–V55 (recall in transit, a second ground, intake races, release while a door is
blocked) and V36 (two agreements competing for the same funds).
