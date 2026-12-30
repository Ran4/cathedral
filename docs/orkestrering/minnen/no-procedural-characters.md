---
name: no-procedural-characters
description: "The cast is fixed and hand-authored — never spawn random/dynamic NPCs, not even for outside-world traders"
metadata: 
  node_type: memory
  type: project
  originSessionId: 146eb582-68e1-4615-a6b7-616bb803173f
  modified: 2026-07-19T22:08:41.388Z
---

The city's cast is a fixed, hand-authored roster. Never add procedurally generated
or randomly spawned characters, and never make "the outside world" a generator of
anonymous people.

New characters are fine — e.g. carters/traders who come in through the gates with
carts — but they must be the *same named people every run*, authored like the rest
of the cast (see [[food-and-items-design]] M5, the supply chain).

**Why:** the game's texture depends on the player recognising individuals; a
randomly-populated market breaks that and also breaks the "unknown people" rule the
sim uses for strangers.

**How to apply:** when designing supply-chain / countryside / market features, author
a small fixed roster of outside traders with schedules, rather than a spawner. The
player should be able to learn their names and see them return.

Design shape the user gave (2026-07-19): outside businesspeople come in through the
**gates** and sell at **markets near two or more of the gates**.

Follow-up correction (2026-07-20), worth remembering: a first draft leaned on the
existing `farmer`/`cargo_worker` cast to minimise new characters, and Rasmus pushed
back — *"can't we have like, merchants?"*. **Optimising for fewest-new-characters was
the wrong objective.** He wants the arrivals to be businesspeople with capital, stock,
credit and opinions, not peasants hauling sacks. Authoring 5-6 good new characters is
cheap next to the texture they buy; the `merchant` occupation and the Crake/Skell
trading dynasty were already in the lore waiting for it.
