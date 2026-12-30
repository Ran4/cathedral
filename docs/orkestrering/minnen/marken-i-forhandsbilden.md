---
name: marken-i-forhandsbilden
description: "Förhandsbilden visar bar jord på öppna ytor där spelet lägger gatsten upp till 9 m från gatans kant; marken bredvid gatan ligger dessutom 3,5 cm under den"
metadata:
  node_type: memory
  type: project
  originSessionId: 29febfe3-f0a6-4532-aae9-df991c0d5671
  modified: 2026-12-30T05:23:50.033Z
---

Fälten i väster i bygge 54 (2026-12-30, leverans 1209): kålsängar och en ruin ritades på jord i Blender, men `scripts/gator/mask.py` lägger sten hela vägen till 5,5 m från gatans kant och tonar ut den till 9 m. Rännstenen gick på insidan av ruinens mur, och det som stod på höjden 0 svävade 3,5 cm (`src/city/paving.rs` lägger jorden på -0,035).

**Why:** `look.py` ritar allt utanför gatan som jord, och räkningen på packen prövar bara den egna formen. En läsare som fick frågan "vad ställer spelet självt ut här som förhandsbilden inte visar?" hittade det på åtta minuter, tillsammans med en vedtrave framför en bod.

**How to apply:** ställ den frågan till en läsande granskare innan formen packas. Håll murar utanför gatans halva bredd, räkna höjder från -0,035, och be gator lägga in ytan i masken om något ska växa där. `mask.py` körs efter varje bakning av näten. Se [[grannarna-i-forhandsbilden]] och [[prova-det-som-syns]].
