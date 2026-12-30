Status: 2026-12-30 · **alla tolv husen är godkända som idéer (1234), formen är skriven och räknad och ritas i Blender.** Inget är packat slutligt,
kompilerat, provkört, mätt eller sett i spelet.

# M15C · Tolv fronter mitt emot muren

M15 och M15B fyller remsan mellan gatan och stadsmuren. Här får husen på andra sidan gatan fronter, tolv hus i sju filer. Varje hus har **en** sak som man
minns, och den hör ihop med platsen mitt emot eller med den som bor där.

## Husen

Personerna och deras hus är **lästa** (`assets/world/homes.json`, `lore/characters`), liksom husens användning (`lore/places/ombreval_buildings.json`).
Sakerna är **påhittade** där inget annat står.

| | Fil | Hus och väggar | Mitt emot | Det man ser | Vem |
|---:|---|---|---|---|---|
| 1 | `across_masons` | `omb_f0246` 1, 2 | murarna | nio tomma murbrukshinkar på ett rep i bommen, grå av gammal kalk | ingen boende, handel |
| 2 | `across_kiln` | `omb_i0358` 2, 3 | hjulen, ugnen | övervåningen klädd med felbrända takpannor, en färg per bränning | verkstad. Hamel Ashe, 53, tegelmakare (`omb_i0153`), och Segwin Toll, 75, ugnsarbetare (`omb_i0043`), bor intill |
| 3 | `across_kiln` | `omb_i0240` 2, 3 | ugnen, milisen | hela övervåningen är ett öppet galleri fullt av kluven ved. I ett fack har någon börjat ta | förråd. Havise Skell vill ha torr ved till bränningen |
| 4 | `across_kiln` | `omb_i0566` 2, 3 | milisen | tre vadderade rockar på en stång genom ärmarna, som tre karlar på rad, vända mot övningsplatsen | Corin Bram, 42, legosoldat |
| 5 | `across_moulds` | `omb_i0015` 0, 1 | klockformarna | bod nere, två våningar igenslagna med gamla luckor från andra hus. Ingen passar sitt fönster | ingen boende, handel |
| 6 | `across_river_gates` | `omb_i0088` 0, 1 | trädgården | en ruska på en lång stång ut över gatan, och slingerväxter som en tjock rock över ena halvan av fronten | krog i planen, utan namn |
| 7 | `across_river_gates` | `omb_i0254` 0, 1 | flodportarna | lakan på fem stänger rakt ut ur fönstren, på två våningar | Lise Pike, 36, tvätterska. Linan i slussluckorna mitt emot är också hennes |
| 8 | `across_loads` | `omb_i0261` 0, 1 | Stone House | en lucka så full att balarna buktar ut och hålls av rep, och en bal till i bommen | ingen boende, handel |
| 9 | `across_loads` | `omb_i0520` 1, 3 | Stone House, kärran | ett rött burspråk med brädor framtill och fönster bara åt sidorna | Renn Crake, 24, fraktmäklare. Vakar över facken som hyrs ut |
| 10 | `across_sacks` | `omb_i0263` 2, 3 | arrendena | tio barntavlor med samma ros i krita. Den sista är en katt | Grigor Kern, 25, informator, fattig |
| 11 | `across_sacks` | `omb_i0016` 2, 1 | säckarna | två säckar i bommen, en full säck på väg upp genom en fallucka mot gatan, och en bred vitkalkad list runt hörnet som ingen råtta kommer förbi | förråd |
| 12 | `across_bark` | `omb_i0007` 0, 1 | barkkvarnen | fronten färgad röd av barkdamm, puts, timmer och markis, med ett blekt fält med skarp kant på var sida om fönsterparen, där luckorna brukar stå öppna | industri i planen |

## Mot det som står mitt emot

Kontrollerat 2026-12-30 i `wallfoot_north.py` och `wallfoot_south.py`, för de fyra som kunde likna något (2, 3, 6 och 7):

* **2, pannorna:** ugnen har krus och en rad pannor på tork, ingen vägg av dem. Hjulen har inget av det.
* **3, veden:** vid ugnen ligger en låg vedtrave och ris. Granskaren vill att riset stryks, så att galleriet är vedplatsen man minns.
* **6, ruskan och bladen:** trädgården har bönor på låga störar. Ingen annan ruska finns på gatan. En finns vid Bellstand (`approach.py`), och det är det
  vanliga tecknet för öl.
* **7, lakanen:** luckorna har tvätt på linor mellan stolpar. Det är samma tvätterska, och de två hör ihop. Hos mig är allt vitt och hänger ut ur huset.
* **Fästen:** linorna över gatan går till `omb_i0428`, `omb_i0519`, `omb_i0166`, `omb_i0106`, `omb_i0439`, `omb_i0492` och till vägg 0 på `omb_i0520`. Ingen av dem är en vägg med
  front här. Stöttorna trycker mot `omb_i0319` och `omb_f0252`.
* **Färgerna:** luckorna på 5 har varken rött eller grönt, för de färgerna har båten i söder. Rockarna på 4 är vita, bruna och grå, för pålarna på övningsplatsen är
  målade i klara färger.

## Hur det är gjort

* **Det egna:** `scripts/tally/opposite.py`. **Husen:** `ACROSS` i `scripts/tally/streets.py`. **Marken:** `scripts/tally/ground/across_*.json`.
* **Rita och kontrollera:** `scripts/maren/allt.sh` (packar och ritar, `dag` tar den timme då solen når platsen) och `scripts/maren/spegel.py` (Rustprovens regler på
  packen).
* **Inga hinder.** Allt som sticker ut hänger minst 2,6 m över gatan, eller ligger plant mot väggen. Näten behöver inte bakas om för fronterna.
* **Ingen ny materialsort, ingen ny textur, inget högre hus, ingen ny person.**
* **Enkel form** från 95 m. Det egna finns med där också: vedens yta, luckornas färg, bladen med hål för fönstren, lakanen, rockarna, balarna, och
  pannorna i fält med sina fönster. Färgerna på det är mätta mot den nära formen i Blender på dagen.
* **Spak:** `CATHEDRAL_NO_FRONTS=across_masons,across_kiln,across_moulds,across_river_gates,across_loads,across_sacks,across_bark`. Varje fil hör till en plats eller två som man ser
  tillsammans, så att den kan mätas med dem.

## Räknat

Trianglar utan markens del, med `scripts/tally/fronts.py`. Taket är 15 000 nära och 1 000 på håll, samma som för sträckorna vid muren.

| Fil | Nära | På håll |
|---|---:|---:|
| `across_masons` | 4 613 | 235 |
| `across_kiln` | 14 622 | 595 |
| `across_moulds` | 5 464 | 273 |
| `across_river_gates` | 13 142 | 764 |
| `across_loads` | 11 656 | 411 |
| `across_sacks` | 8 953 | 523 |
| `across_bark` | 5 188 | 310 |

## Kvar

1. Den platta staden, lyktljuset och den enkla formen på håll i bild. Formen på dagen i den klättrande staden har granskarens ja för alla tolv (2026-12-30).
2. Packade slutligt 2026-12-30. Ändras formen: `pack.py -- --fronts across_NAMN` utan `--draft`, och sedan `scripts/tally/feet.py across_NAMN`.
3. Raderna i Rust (`src/city/fronts.rs`, `src/city/fronts/tests.rs`, `src/city/window_candles/tests.rs`), som tråden som slår ihop 55 skriver efter underlag härifrån.
4. `scripts/roofs/plan.py`, efter alla fronter i 55.
5. Sviten, bilder ur spelet och fartmätning, högst 0,2 ms per plats tillsammans med det som står vid muren.
