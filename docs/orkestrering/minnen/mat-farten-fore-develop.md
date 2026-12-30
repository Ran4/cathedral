---
name: mat-farten-fore-develop
description: "2026-12-25 — bygge 39 gick in omätt och kostade 1,3 ms överallt; mät i samma jobb före develop, jämför aldrig två mätjobb, spak per ändring"
metadata:
  node_type: memory
  type: feedback
  originSessionId: cad58060-f536-411c-9979-805e8544927e
  modified: 2026-12-25T15:27:09.713Z
---

Bygge 39–43 gick in i develop utan att farten mättes, och natten till 2026-12-25 visade det sig att spelet blivit 2–2,5 ms långsammare per bildruta (39 ensamt +1,2–1,5). Orsakerna tog ett dygn att hitta: egna materialsorter utan gemensam bindning, och hörn från nya platser som ritas i full detalj bortom 120 m.

**Why:** användaren ser farten direkt, och en kostnad är lätt att hitta i det bygge där den kommer men dyr att leta efter fem byggen senare.

**How to apply:** varje plats eller materialändring får en egen spak (env) och mäts i samma jobb med och utan, högst 0,2 ms per plats, innan den går in. Jämför aldrig tal ur två olika mätjobb: användarens webbläsare tar 15–30 % av grafikkortet på dagen, och det har redan gett en falsk vinst på 2–3 ms. Nya platser: inga nya materialsorter, enkel form på håll. Läget står i features/farten_tillbaka.md. Se [[staden-ska-klattra]] och [[performance-overhaul-2026-07]].
