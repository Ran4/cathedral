Status: 2026-12-24 · Klar och i develop sedan bygge 36, med rättelser i 37. De två sista småfelen, strecken i taket och grindens kedja, är rättade på `vertical/t10-gaunt` till bygge 39 och ännu inte sedda i spelet. Farten är inte mätt. Den äldre lösningen på `vertical/m3a-gaunt` är överspelad.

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

* **Ljuset.** Fyra lyktor brinner dygnet runt. Kallt dagsljus faller in genom valvet i öster och följer
  klockan. Det studsade ljuset är bakat i modellens hörn, för spelets himmelsljus vet inte om att det finns
  ett tak. På natten når mindre av himlen den våta stenen vid mynningarna.
* **Taket** har tre lager som måste ligga i den här ordningen: brädorna (högst 3,760 m), en mörk skiva
  (3,766 m) och golven i de målade rummen bakom fönstren en våning upp (3,775 m). Ligger skivan ovanför
  rummen lyser de genom springorna. Skivan hör till stenens nät för att den ska kasta skugga, annars
  kommer solen in under takfoten och ritar en strimma på golvet.

## Vad som är klart

| Vad | Hur det är visat |
|---|---|
| Rummet som i loren: bjälkar, sex bukter, saltrinningar, hängande säckar, kärra, lyktor, våta hällar, ljust valv | Bilder ur spelet i båda städerna mitt på dagen (36 och 37), och kvällen i den klättrande staden (36) |
| Ingen fastnar och ingen kommer förbi grinden, i någon av städerna | `nobody_is_caught_in_the_room_or_gets_out_by_the_gate`, och en gång till fots i den klättrande staden (36) |
| Gränden är lika fri som förut för alla som går där | `the_way_through_the_lane_is_as_free_as_it_was` |
| Alibits platser ser varandra som förut, och hallen ser inte gatan i öster. Nytt är att knäet längst ner i gränden syns från skrivarens plats på gården | `the_case_next_door_sees_and_hears_what_it_did` |
| Regnet slutar vid taket över gränden | `the_lane_is_dry_under_its_roof_and_nowhere_else` |
| Spara och ladda i båda städerna | `prova.sh` på bygge 37. En sparning från före hallen är inte prövad, men det som sparningen jämför mot (nät, rum, områden och regnskydd) är inte ändrat |

## Var allt finns

| Vad | Var |
|---|---|
| Inkoppling, ljus, material | `src/city/gaunt.rs` |
| Kollision | `src/city/gaunt/solids.rs` |
| Prov | `src/city/gaunt/tests.rs` |
| Himmel och studsat ljus under tak | `assets/shaders/gaunt.wgsl` |
| Mått, form, texturer, bakat ljus | `scripts/gaunt` (`plan.py`, `build_gaunt.py`, `shapes.py`, `paint.py`, `lamps.py`) |
| Förhandsbild och hålprov i Blender | `scripts/gaunt/preview.py`, `scripts/gaunt/holes.py` |

Så görs modellen om, i den här ordningen. Kör inget av det under en fartmätning, och checka in `.ktx2` och
`.bin` först när de ska levereras, för varje version laddas upp:

```sh
uv run --script scripts/gaunt/paint.py --png UTKORG
blender -b -t 2 --python scripts/gaunt/build_gaunt.py
blender -b -t 2 --python scripts/gaunt/holes.py
blender -b -t 2 --python scripts/gaunt/preview.py -- BILDER UTKORG lore
```

## Kvar som förut

Dörrarna 681 och 683, noderna 332 och 522, tunnan och hönan (−158,375 / 13,625), katten, råttorna, regnskyddet
med tolv platser, saltbäraren Cobb Hobbe och hörseln på 20 m.

## Kvar

1. **Farten.** 108 000 trianglar i tio nät, varav tre kastar skugga, och fem ljus utan skugga. Gränsen är
   0,2 ms per bildruta på platsen. Är det för dyrt är säckarna det första att förenkla.
2. **Se strecken och kedjan i spelet:** `G02` och `G06` i bygge 39. Kedjan hänger på hallens sida av grinden.
   På nära håll syns den från (−159,85, 1,50, −14,35), vriden 8 grader åt vänster och 19 nedåt.
3. **Om någon vill närmare loren:** saltmuren och golvet vid valvet är mörkare än i bilden. Ett starkare
   dagsljus i bakningen är provat och gav nästan ingenting.

## Småfel rättade till 52

Skrivet 2026-12-29, inte byggt. Sett i bilderna av bygge 50.

* **En grå list stack ut genom vänstra väggen,** en halv meter upp längs hela gången. Det var stenlisten under doktor
  Ferrants puts, som skjuter ut 4,5 cm där stenväggen står 3,5 cm utanför. Den slutar nu där stenen börjar
  (`CLAD` och `stop` i `src/city/gaunt.rs`), och ett prov håller den borta.
* **Väggens fot lyste** i arkaden. Bakningen såg himlen under golvet, och i staden som klättrar ligger golvet lite lägre.
  `under_the_floor` i `build_gaunt.py` ger det som är under golvet samma ljus som väggen ovanför.
* **Säckarna var släta ägg.** De har veck från knuten, krage, snöre och sömmar.

Trianglar: 111 330, förut 108 134.
