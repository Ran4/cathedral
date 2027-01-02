---
name: huset-visar-vem-som-bor-dar
description: "Regel för gatorna som är kvar (orkestratorn 2026-12-26) — slå upp de boende före formen, och ge ett till tre hus per gata en form som bara den personen behöver"
metadata:
  node_type: memory
  type: feedback
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-29T17:55:50.647Z
---

När en gata får fronter: slå först upp vem som bor i varje hus (`assets/world/homes.json` → `lore/characters`), och låt yrket och livet synas i husets form, inte bara på en skylt. Tvätterskan har galleri med lakan, garvaren torkloft, karrodrängen en kärra som inte är färdig. Regeln står i `features/implemented/vertikalitet/M5A_ostra_husrader.md` och `M5B_sodra_gardar.md`.

**Why:** orkestratorn kallade det den bästa idén på länge och gjorde den till regel (svar på 873). Loren för platsen ger ofta mer än husets `use`: Maren's Slip blev båtarnas gata.

**How to apply:** tabellen Hus, Vem, Vad i specen före formen. Räkna fritt utrymme vid väggen innan något ställs på marken; på smala gator finns bara 20 cm, så det får hänga platt. Nya hinder heter `thing` (`later` togs bort 2026-12-29). Ett tak som bara finns i en stad fäller två regnprov i `src/weather`. Se [[rita-den-klattrande-staden-forst]] och [[nav-bake-chain]].

**Sök på personens namn och hus i `features/implemented/vertikalitet`, `scripts` och de andras grenar innan formen väljs.** 2026-12-29 (planen för 55) hade tre av nio platser redan gjorts för samma personer: Warins kärra, Gile Tarns bänk och Ede Fenns ljus. Räkna också med siktlinje från en riktig kamera att platsen syns från gatan; tre gjorde det inte.
