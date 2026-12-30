---
name: leta-hal-med-stralar
description: "Ett rum som ser rätt ut i förhandsbild kan läcka i spelet - skjut strålar från ögonhöjd med bortvända sidor överhoppade, det hittar varje springa på sekunder"
metadata:
  node_type: memory
  type: project
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-29T10:43:07.951Z
---

The Hungry Ox såg rätt ut i Blender, men i spelet såg man himmel och tomt hus genom ett dussin springor (786, 792, 2026-12-25). En egen strålsökare hittade alla på fem sekunder: 19 000 av en miljon blickar läckte, efter rättningen 19.

**Why:** Blender ritar baksidor, spelet hoppar över dem. Och gallringen "vad ingen ser" i bakningen frågade varje triangel från några få punkter, så bitar som bara syns i en springa kastades. Förhandsbilden visar inget av det från de vyer man råkar välja.

**How to apply:** `underlag/evidence/hungry-ox/fonster/hal.py` (med `stral.c`, cc och ctypes, en tråd) tar formen, bakningen eller den packade filen. En blick läcker om den lämnar huset på annat ställe än genom ett hål i stadens vägg utan att ha mött en framsida. Samma sak räknar ytor av olika material i samma plan, det som flimrar. För hus som man ser utifrån finns `underlag/evidence/skinners/stralar` (`holes.py`, sedan `genom.py` för bara det man ser rakt igenom, och `cop.py` för ytor i samma plan). I Skinners' Court hittade de 2026-12-26 himmel genom två hus som var godkända i förhandsbild, så kör dem före leverans, inte efter. Provet `the_room_has_no_holes` i `src/city/hungry_ox/tests.rs` är mallen för fler rum. Räkna rutnätsblickar aldrig exakt mot en diagonal mellan två trianglar, där missar strålen. Se [[rum-med-bakat-ljus]] och [[bevy-relief-och-baksidor]].

**Samma sak gäller prov om tak och regn** (2026-12-29): `the_rain_ends_over_the_loft` föll i 52 fast taket var rätt, för det räknade nätets *hörn*. De flesta sitter i nocken, på kupor och på teglet utanför gaveln. Skjut lodräta strålar över ytan i stället (`tiles_over` i `src/city/drapers/loft/tests.rs`), och räkna provet i Python mot packfilen före leverans, med motfall. Se [[prova-det-som-syns]].

**Tak, 2026-12-29:** strålar rakt uppifrån missar steg i rännor och glipor under krön (The old Gaunt house i bygge 51). Sök snett, från 15 grader och uppåt, och spara strålarna oavrundade, annars pekar spårningen fel. Sökaren: `~/tmp/cathedralbevy/underlag/evidence/taken/vindar/stralar.py` (alla 1 076 tak på ungefär tre minuter; kontroll med `--gamla`). Något som ser nedsjunket ut kan också vara en ljus kind på en kvist i samma tegel som taket.
