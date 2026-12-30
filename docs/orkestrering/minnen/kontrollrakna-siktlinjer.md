---
name: kontrollrakna-siktlinjer
description: "Ett siktlinjetal ur Blender blev 98 % i stället för 79 %, för nätet \"church rose\" rymmer två fönster; ta mitt och radie ur Rust-koden och räkna en blick för hand innan talet skrivs ut"
metadata:
  node_type: memory
  type: project
  originSessionId: 0b320419-6aa7-4e3d-ab2a-7eb16dfe5a67
  modified: 2026-12-29T07:36:41.716Z
---

2026-12-29 räknade jag hur mycket av katedralens stora rosfönster som syns från Wickmarket när `omb_f0059` sänks till två våningar. Talet blev 98 % och stod i lägesfilen och i specen. Rätt tal är 79 %. Mätcirkelns mitt togs ur nätets ytterkanter, men nätet `church rose` rymmer också det lilla fönstret i gaveln, så cirkeln låg 5 m för högt.

**Why:** en granskare som räknade en enda blick för hand (ögats höjd, nocken, rosens nederkant) såg direkt att 100 % var omöjligt. Räkningen i Blender såg rimlig ut och bilden bekräftade att det var bättre än förut, så inget annat fångade felet.

**How to apply:** ta mitt och radie ur koden (`src/city/cathedral/rose.rs`: `GREAT_ROSE` 32,5 och 6,97, `GABLE_ROSE` 48,2 och 2,5), aldrig ur ett näts ytterkanter. Räkna en blick för hand mot nockens höjd innan ett siktlinjetal lämnas till någon. Skriptet `underlag/evidence/tally/f0059/sikt.py` är rättat. Se [[leta-hal-med-stralar]] och [[prova-det-som-syns]].
