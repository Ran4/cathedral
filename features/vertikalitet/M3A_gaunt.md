Status: 2026-12-24 · Byggs på `vertical/t10-gaunt`. Formen, texturerna och koden finns, bygget och bilderna ur spelet återstår. Den äldre lösningen på `vertical/m3a-gaunt` är överspelad.

# M3A · Gå genom salthusets mörka mitt

Facit är `lore/inspiration_images/places/gaunt_passage/gaunt_passage_001.png`: den låga täckta
gången under grova bjälkar, muren som buktar av salt, de hängande säckarna, kärran, lyktorna mot våt
gatsten och det ljusa valvet i andra änden. Loren om platsen står i
`lore/places/02_canonical_gazetteer.md` under Gaunt Passage.

## Vad som gäller

* **Rummet är hugget ur Gaunthusets bottenvåning.** Gränden mellan huset och doktor Ferrants är 3,1 m
  bred i öster, 1,3 m vid Z 20 och 0,98 m vid västra hörnet, och där ryms inte bildens rum. Loren säger
  att gången går *under* huset. Väggen vid X −157,8 är flyttad upp till 1,9 m in, och flygeln i öster är
  öppen ut till gatan. Övervåningarna och planen är som förut.
* **Nätet är fruset.** Folk går i gränden som i dag och bara spelaren kommer in i rummet. Allt fast under
  huvudhöjd står innanför husets gamla väggar. `src/city/carved.rs` säger vilka hus som är huggna, så
  att jämförelsen med `collision_footprints.json` och en ny export räknar huset som helt.
* **Bågen mot gatan i öster har en järngrind som aldrig öppnas.** Västra mynningen ligger på gården bakom
  pantlånaren, och alibigåtan kräver att vägen dit från gatudörren är lång
  (`city::tallage::tests::the_public_way_is_longer_than_the_hoist`). Med öppen båge blir den hälften så
  lång. Ljuset och blicken går igenom, ingen kropp. För spelets sikt är grinden lika tät som muren var.
* **Båda städerna.** Marken i gången ligger 14,20–14,52 m högt i den klättrande staden och husets golv på
  14,36 m. Nederdelen av allt följer marken. Under ett hus finns ingen gata, så rummet har egna golv där.
* **En avvikelse från loren:** genom den ljusa bågen ser man in i salthallen, som i bilden. Gazetteern vill
  att mitten inte syns från mynningarna. Gallret till källaren och västra mynningen är fortfarande dolda.

## Var allt finns

| Vad | Var |
|---|---|
| Inkoppling, ljus, material | `src/city/gaunt.rs` |
| Kollision | `src/city/gaunt/solids.rs` |
| Prov | `src/city/gaunt/tests.rs` |
| Himmel och studsat ljus under tak | `assets/shaders/gaunt.wgsl` |
| Mått, form, texturer, bakat ljus | `scripts/gaunt` (`plan.py`, `build_gaunt.py`, `shapes.py`, `paint.py`, `lamps.py`) |
| Förhandsbild och hålprov i Blender | `scripts/gaunt/preview.py`, `scripts/gaunt/holes.py` |

Så görs modellen om, i den här ordningen. Kör inget av det medan ett bygge kompilerar:

```sh
uv run --script scripts/gaunt/paint.py --png UTKORG
blender -b -t 2 --python scripts/gaunt/build_gaunt.py
blender -b -t 2 --python scripts/gaunt/holes.py
blender -b -t 2 --python scripts/gaunt/preview.py -- BILDER UTKORG lore
```

## Kvar som förut

Dörrarna 681 och 683, noderna 332 och 522, tunnan och hönan (−158,375 / 13,625), katten, råttorna, regnskyddet
med tolv platser, saltbäraren Cobb Hobbe och hörseln på 20 m.

## Återstår

1. Bygget och proven, i båda städerna.
2. Bilderna ur spelet bredvid loren, dag och kväll, och farten (högst 0,2 ms).
3. Rättelser efter bilderna.
