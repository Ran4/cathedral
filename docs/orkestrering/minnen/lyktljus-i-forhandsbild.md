---
name: lyktljus-i-forhandsbild
description: "Hur Blender-förhandsbilder av kvällsljus ska kalibreras mot spelet (lumen till watt), och varför lyktor ger så svagt sken på gatan"
metadata:
  node_type: memory
  type: reference
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-26T05:08:42.464Z
---

Mätt 2026-12-24 på The Wickmarket mot kvällsbilder ur bygge 40f.

- Spelets exponering är fast, ev100 12,8. En punktlampa med I lumen motsvaras i Blender av I / (1,2 · 2^12,8) watt, alltså I × 1,17e-4. Med gissade watt blev förhandsbilden fem gånger för ljus.
- Torgens gatsten kastar bara tillbaka omkring 5 % av ljuset. En lykta på 2,5 miljoner lumen på 3,2 m syns därför knappt på marken, medan ett ansikte en meter från en lykta på 3 miljoner redan är nära vitt. Styrkan får följa höjden.
- 20 000 lumen, som de gamla passagelyktorna i `src/city/spans/bridges.rs` har, syns inte alls i spelet. The Needles lykta var för svag i Blender med 350 000 och blev godkänd i spelet med 900 000 (820, 836). Skinners' Court fick 700 000 per lykta och 1 500 000 för kölnan (2026-12-26, inte sett i spelet än).
- Lorens guldpölar är spegling i våt sten, inte diffust ljus.

**How to apply:** kalibrera först mot en spelbild (inverterad ACES-kurva), ändra lumen sedan. Se också [[blankt-under-tak-ser-ut-som-sno]] och [[bevy-relief-och-baksidor]].
