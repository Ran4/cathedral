---
name: folk-i-bakade-rum-blir-bla
description: I ett rum med bakat ljus (unlit) blir personerna blå av himlens skuggljus; ge dem en kopia av materialet med occlusion_texture i stället för att dämpa hela bilden
metadata:
  node_type: memory
  type: project
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-26T04:49:02.139Z
---

2026-12-26, The Hungry Ox i bygge 48a: rummet är olyst med bakat ljus, men folket fick `GlobalAmbientLight` och stod blå bland stearinljusen. Rättat i `50fa7f3` (`src/smart_actors/body/firelight.rs`): den som är inne bär en tvilling av varje material, samma sort, med en 1×1-bild som `occlusion_texture` (tar bort omgivningsljuset, inte lamporna) och svag varm `emissive`. Tre PointLight utan skuggor ger resten.

**Why:** katedralens sätt (`is_indoors` i `src/weather/cover.rs`) dämpar allt kameran ser, så gatan i dörrarna blir svart, och utifrån är folket ändå blått. occlusion och emissive ändrar ingen pipeline-nyckel i Bevy 0.19.

**How to apply:** varje nytt öppet rum med bakat ljus behöver samma sak när folk går in, t.ex. Draper's Reach och Cinder Row. En ny tvilling måste vara klar i renderaren innan den bärs, annars försvinner delen en bildruta. Se [[rum-med-bakat-ljus]] och [[materialsorter-kostar-per-grupp]].
