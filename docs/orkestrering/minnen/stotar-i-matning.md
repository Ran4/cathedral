---
name: stotar-i-matning
description: "2026-12-26 — bildrutan blir en tredjedel långsammare några sekunder i taget; det är trådar som slåss om processorns sex stora kärnor, inte mer arbete i spelet; att binda till dem gör det värre"
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-26T03:35:49.337Z
---

I mätnatten 2026-12-26 var 25 % av tvåsekundersfönstren mer än 20 % långsammare. Alla delar av bildrutan blev lika mycket långsammare (1,35 gånger) med lika många kärnor i bruk, så spelet gjorde inte mer. Prövat bredvid spelet på samma dator (i5-13600KF, 6 stora och 8 små kärnor): arbete i minnet tar 1,5 gånger så lång tid på en liten kärna, och två trådar som delar en stor får knappt mer än halva var. Värmen (85–91 grader) hade inget samband. Att det är just det som hände i spelet den natten är troligt men inte visat.

**Why:** utan det ser man skillnader på 0,5 ms mellan varv och letar efter dem i koden. Att binda trådarna med `taskset -c 0-11` prövades och gjorde dem långsammare (2,25 mot 1,20), för de fick dela kärna.

**How to apply:** läs mätningar med `scripts/perf_places.py` (till bygge 49), som stryker sådana fönster med hjälp av fältet `machine` i `perf_stages.jsonl`. En måttstock som bara räknar märker inte en liten kärna om den går i SHA-enheten, och inte en delad om stegen väntar på varandra. Se [[mat-farten-fore-develop]] och [[hornen-ar-langt-bort]].
