Status: 2026-12-29 · Hallarna finns i develop (47), sedda i spelet i båda städerna och godkända. Folk går genom dem sedan 48. Kvar: torkloftet, ritat som förhandsbild och väntar på ja, och samma fläck i fack efter fack i putsen. Kartläggningen från 2026-12-19 finns kvar i incheckningen `30b22b0`.

# M8A · Draper's Reach, tyghallarna mellan Wickmarket och Coswalds gård

Facit är `lore/inspiration_images/places/the_drapers_reach/the_drapers_reach_001.png`: en lång öppen timmerhall
med takstolar man ser underifrån, gatan öppen till vänster, hängande tyger i ockra, krapp och vejde till höger,
rullar i travar, den fasta järnalnen på sin bänk och våta hällar. Loren står i
`lore/places/02_canonical_gazetteer.md` under The Draper's Reach.

## Specen från 2026-12-19 mot dagens kod

**Gäller:** husens mått, dörrarna, vägtavlan på hall 4, saxskylten på hall 2, handeln vid nod 539 och att två korta
öppna gårdar bryter av taken. Vagnarna går tätt förbi hall 1.

**Överspelat:** valet mellan förslag A och B. Det som byggs är en blandning: hallen ligger till hälften innanför
husets gamla vägg och till hälften utanför. Bildmappen under `/tmp` är borta. Kamerorna D01–D19 visar den gamla gatan.

**Nytt sedan dess:** den klättrande staden. Marken framför hallarna ligger mellan 0,3 m under och 0,9 m över husens
egen höjd, som står i `src/city/foundations/houses.tsv`.

## Vad som byggs

Mått i varje halls eget system: s längs framsidan från hörnet närmast Wickmarket, d ut från dagens vägg.

| Hall | Vad | Från d till d | Dragbjälkens höjd |
|---|---|---|---|
| 1 | Takstolshall med öppen gavel mot Wickmarket. Stolparna står i den gamla vägglinjen, för Bredes vagn går 1,1 m utanför | −6,4 till 0 | 3,85 m |
| 2 | Det slutna ullagret. Två låga arkader, och mellan dem en stenvägg med dörren och saxen | −5,0 till 0 | tak på 3,0 m |
| 3 | Takstolshall med järnalnen. Den slutar i gården där vagnarna står | −3,0 till 3,4 | 4,1 m |
| 4 | Två låga arkader, och mellan dem väggen med vägtavlan | −5,0 till 0 | tak på 3,0 m |
| 5 | Den bredaste takstolshallen, under torkloftets spjälor | −3,0 till 4,6 | 4,1 m |
| 6 | Takstolshall i linje med hall 5, så att man ser 50 m. Trappa mot loftet, och en bro över gränden till hall 5 | −4,4 till 2,4 | 4,4 m |

* **Husen bakom** får dras in till hallens inre vägg och ritas om med egna väggar, tak, kupor och fönster. Plan, nock och
  dörrar är som förut.
* **Spår efter Hammering:** inget tak är lagat med samma tegel som grannens, det finns enstaka nya bindbjälkar med
  kraftiga stag, och hagelskadade halvor av taken är lägre uppbyggda igen.
* **Höjden:** det som står på marken följer gatan i den klättrande staden, och det som sitter i huset följer huset. Hur
  mycket varje hörn lyfts räknas i `scripts/drapers` och följer med i filen.

## Torkloftet, till bygge 52

**Läge 2026-12-29: orkestratorn har sagt ja till formen och till att bron flyttas upp (1016). Spelkoden är skriven men inte byggd.** Gren:
`vertical/t10-torkloft`. Formen ligger i `scripts/drapers/loft.py`, spelkoden i `src/city/drapers/loft.rs`.

Loren: "Above is the tenter loft, reached by stairs at both ends. Louvres overlook the gallery. An overhead bridge at the north end joins the neighbouring
block. Cloth work ends at dusk; light in the loft after dark is visible from Coswald's Yard."

| Del | Vad |
|---|---|
| **Loftet** | I våningen där spjälorna redan sitter i hall 5 och 6, 6,46 m över hallens golv, öppet upp till nocken. Hall 5 är 27 × 13 m, hall 6 är 23 × 10,6 m |
| **Trapporna** | Sex steg längs väggen i galleriet, en dörr i stenmuren, och 25 steg i mörkret mellan två brädväggar. En i var ände: hall 5 mot Wickmarket, hall 6 mot Coswalds gård |
| **Tygerna** | Korta våder på stång vid spjälorna, fem meter långa våder under nocken, och tyg spänt på ramar mellan stolparna |
| **Ljuset** | Solen faller in i ränder genom spjälorna. Nya spjälor i varannan bakvägg och i gavlarna, för luften ska gå igenom och det blir för mörkt annars |
| **Bron** | Samma bro som i dag men 2,84 m högre upp, så att den går mellan loften. Öppna gluggar i stället för fönster. 6,1 m fritt under den, förut 3,3 |
| **Mot gården** | En lykta vid spjälorna i hall 6 syns från Coswalds gård efter mörkrets inbrott |

* **Trapporna står i vägen för ingen,** räknat på båda städernas nät: minst 2,1 m fritt utöver kravet till närmaste gångväg, 3,4 m till närmaste ståplats.
  Motfall: tre meter längre ut stänger trappan i hall 5 en gångväg.
* **Bara spelaren går upp.** Näten, noderna och personerna rörs inte.
* **Det som försvinner:** första bordet i hall 5, där trappan börjar, och den långa trappan i hall 6 som inte gick att gå i. Där står en hylla med tyg.
* **Trianglar:** 47 744 i loftet, i tio nät som bara ritas när man är där uppe. På nära håll utifrån är hallarna 210 168, mot 210 349 förut: 1 440 för
  spjälorna, och mindre tyg och ett bord mindre. På långt håll 24 893 (krav: högst 25 000).
* **Ljuset på dagen:** golven är 29 till 33 av 255 i skuggan i förhandsbilderna, och 24 på bron. Lyktorna tänds 18:03, när solens ränder är på väg bort.
* **Inga nya material.** Spjälorna måste kasta skugga, och det gör bara den enkla stommen i dag.
* **Hemligheten:** loren har loftet som mötesplats på dagen. I bortre änden av hall 6 står en bänk och två balar kring en kista. Ingen text säger varför.
* **Väntar:** flykten över taken. Från spjälorna är det 1,8 m ner till galleriets tak, som är brantare än man kan gå på.

**Kraven från orkestratorn, och hur de hålls:**

| Krav | Hur |
|---|---|
| Ingen som arbetar i hall 5 tappar sitt bord | `p006l` och `p006d` står vid bordet mitt i hallen. Bordet som försvann användes av ingen. Provet `nobody_who_works_in_the_fifth_hall_loses_their_table` |
| Bron stänger inte gränden | 6,16 m fritt i den platta staden och minst 5,78 i den klättrande, mot 3,32 förut. Solen når lika mycket av marken som förut (39,8 procent mot 40,0, snitt 07 till 19). Provet `the_bridge_is_high_over_the_lane` |
| Man kommer upp, över och ner i båda städerna och fastnar inte | Provet `one_can_go_up_over_the_bridge_and_down_again` låter en kropp gå överallt, och kräver en väg ut från varje plats. **Tyget stoppar ingen:** man går rakt igenom det |
| Inga hål | `the_loft_has_no_holes`: strålar åt alla håll från femton platser i varje loft |
| Högst 0,2 ms från gatan | Loftet ritas bara för den som är där uppe, på bron eller inom tre meter från en av dörrarna. Spaken är `CATHEDRAL_NO_LOFT=1` |

* **Hinder:** huskropparna i hall 5 och 6 var massiva. Nu är de väggar, golv, tak och ett trappschakt, men lika täta nere vid marken som förut.
* **Steget mellan loften:** i den klättrande staden ligger hall 5 20 cm högre än hall 6, så det är ett steg upp vid brons ena ände.
* **Regnet** slutar på takens tegel och på brons tak.
* **Brons tak** låg åt fel håll i formen, inne i hall 6, där ingen såg det. Nu ligger det över gränden. Takkupans tak hängde ner i loftet och slutar nu vid
  innertaket (`only_over` i `tools.py`).
* **Ny packning:** `pack.py` med `--only 5,6` packar hallen och loftet tillsammans, på en minut var. `write.py` skriver först de sex hallarna och sedan de två loften.

## Vad som är fryst

* Näten, noderna, dörrarna, ståplatserna och vagnvägarna. 34 ståplatser hamnar under tak. Bara spelaren kommer in
  innanför de gamla vägglinjerna (`src/city/carved.rs`).
* Allt fast under 2,5 m har kollision och står fritt från gånglinjer, vagnar, ståplatser och de boendes egna vägar till och
  från sina platser. Räknat i båda städerna med dagens form: inget står i vägen.
* Högst 0,2 ms mer per bildruta, och inga egna materialsorter: allt är `StandardMaterial`.

## Nära och på håll

* **En enkel stomme av alla sex hallarna ritas alltid** och kastar ensam skugga: väggar, tak, golv, och stolpar, bjälkar och
  strävor som släta lådor. De ligger strax innanför det fina, så ingen ser dem på nära håll.
* **Fasade kanter, stenar och tyger med veck** ritas inom 60 till 68 m från husets mitt. På längre håll hänger en slät våd i
  samma färg där tyget hängde.
* **Bord, hyllor, varor och järn** ritas inom 46 till 52 m.
* **Golven inne i hallarna** har en egen jämn yta som möter gatan vid alla öppna kanter. Marken under de gamla husen har steg
  som ingen såg förut, upp till 17 cm. I den klättrande staden slutar gatorna vid husens gamla väggar, så golvet måste
  täcka allt innanför dem. Provet `there_is_a_floor_everywhere_within_the_old_walls` vaktar det.
  Golvet är en skiva med sidor som går ner i marken, annars ser man in under det där gatan ligger lägre. Provet
  `nobody_looks_in_under_the_floors` tittar efter det längs varje kant.

## Vad den kostar, räknat

| | Dagens sex hus | Nära | På håll |
|---|---|---|---|
| Trianglar | 18 000 | 207 591 | **24 900** (krav: högst 25 000) |
| Hörn | omkring 36 000 | 295 803 | |
| Trianglar i solens skuggor | högst 18 000 | 21 685 | 21 685 |
| Nät att rita | i stadens rutor | 8 för hela gatan och 5 per hall | 8 och 1 per hall |

**Material:** inga nya materialsorter. Fyra egna `StandardMaterial` (ek, kläde, hällar och en gemensam bild för småsaker).
Puts, sten, fältsten, tegel, glas och lyktor är Wickmarkets.

Dagens hus är räknade med `scripts/gator/town.py`, som följer `src/city/mod.rs`. Vad det blir i ms vet vi först när spelet har
mätts.

## Var allt finns

| Fil i `scripts/drapers` | Vad |
|---|---|
| `ground.py` | skriver markens höjder i den klättrande staden till `ground.npz`, som inte checkas in |
| `reach.py` | hallarnas lägen och mått |
| `tools.py` | tyg i längder, rullar, vikta stackar, balar, järnalnen, vagnar, spjälor, krokiga timmer |
| `gallery.py` | stolpar, takstolar, tak, golv och kantsten |
| `halls.py` | de sex hallarna |
| `form.py`, `pack.py` | sätter ihop och räknar, tar bort det ingen ser, bakar skuggan |
| `write.py` | skriver `assets/places/drapers.bin`, som `src/city/drapers/pack.rs` läser |
| `paint.py` | kläde, ek, hällar och bilden för småsaker |
| `look.py` | ritar platsen i sin gata i någon av städerna |

```sh
uv run scripts/drapers/ground.py
uv run --no-project --with numpy --with pillow python scripts/drapers/paint.py [--png TEX]
blender --background --threads 2 --python scripts/drapers/pack.py -- SKUGGAD.npz [--draft] [--only 3,5]
uv run scripts/drapers/write.py SKUGGAD.npz
blender --background --threads 2 --python scripts/drapers/look.py -- BILDER lore street5 far --pack SKUGGAD.npz --tex TEX:ANDRA --city terraces [--plain]
```

Alla sex hallarna tar omkring sex minuter att skugga. `--plain` visar den enkla stommen.

| I spelet | Vad |
|---|---|
| `src/city/drapers.rs` | ritar, stoppar kroppar, regnets tak, lyktor och skorstenar |
| `src/city/carved.rs` | sex rader: var husen är öppna i dag men hela i näten |
| `src/city/drapers/loft.rs` | torkloftet: när det ritas, regnets tak, spaken. Proven ligger i `loft/tests.rs` |
| `src/city/drapers/tests.rs` | gånglinjer, ståplatser, golv, instängda hörn, regn, ljus och trianglar |
| `crates/cathedral-sim/src/round/standing.rs` | en rad i `THINGS`: ingen får sin plats i hörnstolpen vid nod 539 |

## Kvar

1. Bygge, hela sviten och bilder ur spelet i båda städerna: dag, kväll och regn.
2. Fartmätning: högst 0,2 ms.
3. Näten: noderna och posterna står i [gangvagarna_bakas_om.md](../gangvagarna_bakas_om.md).
4. Torkloftet: bygge 52, sedan bilder ur spelet och en mätning från gatan med och utan `CATHEDRAL_NO_LOFT=1`.
