---
name: starten-hela-vantan
description: "starttiden följs som hela väntan från processens start (scripts/perf_start.py), inte som [opening]; var tiden går och vad som redan är undersökt"
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-26T07:23:55.908Z
---

Beslut 2026-12-26: talet som följs för spelets start är **hela väntan från processens start tills staden syns**, kallt och varmt, läst med `scripts/perf_start.py`. `[opening]` i loggen räknar först när staden redan är byggd och ser bara sista halvan (47 kallt: 11,8 s mot 6,3).

**Why:** starten hade blivit 3,7 s längre mellan bygge 38 och 47 utan att det syntes i talet man läste.

**How to apply:** jämför bara inom samma mätjobb, och kör mätningen med `RUST_LIB_BACKTRACE=0` som provspelet, annars sparar wgpu en stackspårning vid varje lås. Antalet byggtrådar följer jobbets tak, så tjänsten visar mindre av vinsten än användarens egen start. Marken i den klättrande staden (1,3 s) är undersökt i leverans 929: snabbare kod före bakad fil. Uppdelningen per steg står i 914. Se [[mat-farten-fore-develop]] och [[stotar-i-matning]].
