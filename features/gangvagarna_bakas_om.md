Status: PLAN 2026-12-24, besluten är tagna. Inget är bakat. Bakningen görs när Bellfoot, Eel Bridge, The Cut och Draper's
Reach är inne, inte före. Steg 0a är skrivet, resten av steg 0 kan göras redan nu.

# Baka om gångvägarna, en gång i båda städerna

Gångnäten säger var folk får gå och stå. De har varit frysta medan platserna byggs, så att sparningarna håller. Därför
finns det ställen där spelaren kan gå men inte folk: Saint Marens kyrkogård och snart Bellfoot-gången. Det omvända finns
också: på 846 m² i och tätt runt platsernas nya stenar, bord och stolpar säger näten att det går att gå.

Planen är att samla allt, baka en gång och sedan frysa näten igen. Kommandona står i `scripts/terrain/README.md`,
"After a change". Här står ordningen, vad som måste följa med och vad som kan gå sönder.

## Torrkörningen

Räknad 2026-12-24 i en kopia av staden, utan spel och utan att röra `assets/world`.

**Kontroll:** oförändrad stad ger exakt dagens filer i båda städerna. En bakning drar alltså inte in något gammalt.

| | Dagens hinder, platt | Dagens hinder, klättrande | Även Bellfoot och kyrkogården öppna, platt | Samma, klättrande |
|---|---|---|---|---|
| Noder i nätet | 10 169 → 10 170 | 14 369 → 14 373 | → 10 193 | → 14 423 |
| **Noder som får ett annat nummer** | **9 684** | **12 565** | **9 786** | **13 986** |
| Hem vars dörr får nytt nummer, av 413 | 413 | 413 | 412 | 412 |
| Dörrar som hamnar på en annan vägg | 0 | 0 | 0 | 0 |
| Namngivna platser som flyttar | 0 | 0 | 2 | 2 |
| Folk som får en ny egen plats, av 955 platser | 0 | 0 | 1 | 1 |
| Invånarnas platser | 9 154 → 9 152 | 7 281 → 7 279 | → 9 148 | → 7 263 |
| Vägar mellan de 70 platserna som ändras mer än 1 m, av 2 415 | 134 | 246 | 394 | 639 |
| Största ändring mellan alibits poster och hem | 0,7 m | 2,3 m | 0,7 m | 14 m |

**Slutsats: för folk ändras nästan ingenting, men nästan alla nummer ändras.** En enda ny sten vid The Tallage räcker, för
noderna numreras i den ordning de hittas. Arbetet ligger i att få numren att följa med.

Hindren är hämtade ur platsernas packar, inte ur en riktig export. Kyrkans strävpelare och en del gravar saknas, och
Bellfoots andra öppning ligger 0,4 m fel. Talen blir därför inte exakt dessa.

## Vad som är fastnålat

| Vad | Var | Vid bakningen |
|---|---|---|
| Dörrarna till 413 hem | `homes.json`: `door_node`, `edge`, `point` | Sätts om ur husets egen dörr. **Kör inte `bake_homes.py`**, det flyttar tre personer till andra hus |
| 70 platser och 8 stadsdelar | `places.json`: `node` | `bake_places.py` |
| 29 regnskydd | `shelters.json`: `route_node` | Inget skript finns. 27 hittar sin gamla punkt. `tallage_court_stair` (2,5 m bort) och `saint_marens_porch` (12,4 m) väljs för hand |
| Invånarnas platser | i nätet, namngivna efter hus och vägg | Följer med. Antalen i `.claude/rules/THE_CROWD_KNOB.md` skrivs om |
| Vagnarnas spår | `cart_road.rs`, koordinater | Följer inte med. Prövas mot hindren, se steg 0a |
| Alibits poster | `alibi_in_stone.json` och `rooms.json`, koordinater | Alla går fortfarande att stå på. Tiderna prövas i spelet |
| Tre länkar vid pantbanken | `LINKS` i `bake_navigation.py` | Anges med nodens exakta punkt. Flyttar noden stannar skriptet |
| Stånd som står på en annan plats i den klättrande staden | `MOVED` i `bake_terrace_navigation.py` | Flyttar bara ståndets egen ruta. Wickmarket flyttar även det som står runt om |
| 17 nodnummer i proven | 9 filer med prov | 14 av dem pekar på en annan punkt efteråt |
| Slitaget på gatorna | `scripts/gator/mask.py` läser länkar och dörrar | Bilderna görs om |

## Vad som håller platserna stängda i dag

* **`src/city/carved.rs`** har en rad för varje hus med ett rum: Gaunt, Old Sluice, Bellstand och Saint Maren. Exporten
  skriver dem hela. **Så länge raden finns kvar öppnar ingen bakning rummet.** `GONE` i samma fil gäller kyrkans gamla torn.
* **Bellfoot** får en hjälpare som sätter tillbaka de hela murarna. Den tas bort.
* **Coswald, Wickmarket, Tally, plattformen och Draper's Reach** har hjälpare som tar bort det nya. De blir verkningslösa av
  sig själva.
* **Draper's Reach** har dessutom sex rader i `CARVED`, `hall!(0)` till `hall!(5)`, och en rad i `THINGS` i
  `crates/cathedral-sim/src/round/standing.rs` för hörnstolpen vid nod 539. Se avsnittet om hallarna nedan.
* **Saint Marens grindstolpar** och Ilvanes stenar läggs till efter `build_city` och syns inte i exporten. Grindstolparna
  måste flyttas in om folk ska gå genom grinden. Ilvanes kan ligga kvar i marginalen vid väggen.

## Draper's Reach: noder och poster i hallarna

I dag går folk på gatan utanför, och bara spelaren kommer in under taken. Allt nedan ryms mellan stolpar, bord och hyllor
som de står i `assets/places/drapers.bin`. Måtten är räknade 2026-12-25 på formen, inte provade i nätet. Koordinaterna är
(x; z) i planen och desamma i båda städerna.

**Noder.** Tas de sex raderna i `CARVED` bort skriver exporten hallarnas egna hinder, och bakningen hittar golvet själv.
Kontrollera att varje gång får en sammanhängande rad noder och hänger ihop med gatan:

| Hall | Mittgång, från Wickmarkets håll | Fritt åt var sida | Där gången möter gatan |
|---|---|---|---|
| 1 | (24,6; 259,1) till (44,5; 245,7) | 1,2 m | båda gavlarna, och mellan stolparna 4, 11, 15 och 21 m in |
| 2, västra arkaden | (52,1; 248,7) till (60,1; 242,5) | 0,5 m | mellan stolparna mot gatan |
| 2, östra arkaden | (64,2; 239,3) till (72,0; 233,2) | 0,6 m | mellan stolparna mot gatan |
| 3 | (79,5; 236,4) till (100,7; 218,0) | 0,9 m | båda gavlarna, och 7, 11, 21 och 24 m in |
| 4, västra arkaden | omkring 2,3 m innanför husets framsida, 0 till 9,7 m in | omkring 0,8 m | västra gaveln och mellan stolparna |
| 4, östra arkaden | samma, 19,3 till 29 m in | omkring 0,8 m | östra gaveln och mellan stolparna |
| 5 | (137,5; 205,0) till (158,4; 188,0) | 1,2 m | båda gavlarna, och 1, 11 och 20 m in |
| 6 | (161,8; 185,5) till (180,8; 172,6) | 1,1 m | båda gavlarna och mellan alla stolpar |

Arkaderna i hall 2 är smalast. Agentens radie är 0,35 m, så där går en i taget.

**Poster.** Platser att stå på, för dem som redan arbetar vid The Draper's Reach. Inga nya personer:

| Post | Plats | Varför |
|---|---|---|
| Järnalnen, hall 3 | (83,0; 233,6) | lorens mittpunkt: tyg mäts inför köparen |
| Sträckborden, hall 5 | (142,3; 202,1) och (152,6; 193,7) | klipper och sträcker mitt i längsta hallen |
| Dörren med saxen, hall 2 | (60,5; 239,0) | ullagret lämnar ut |
| Vägtavlan, hall 4 | (119,2; 212,4) | läser vagnarnas vägar |
| Räknestugan, hall 1 | (38,3; 251,4) | betalning |
| Trappans fot, hall 6 | (181,7; 175,0) | väktare, och vägen upp när loftet byggs |

**Ståplatser för invånarna.** 34 av dagens platser ligger redan under de nya taken, utanför de gamla väggarna. När hallarna
öppnas flyttar de som bakningen lägger "vid väggen" in till hallarnas bakvägg. Räkna att antalet inte sjunker.

**Efteråt:** ta bort raden i `THINGS` och undantaget för `CORNER_POST` i `src/city/drapers/tests.rs`, för då känner nätet
stolpen. Torkloftet och bron är ett eget steg och får egna noder på ett eget lager.

## Beslut

Tagna av orkestratorn 2026-12-24:

1. **Folk får gå in** i Bellfoot, på kyrkogården, så att vakter kan följa efter, och i passagen vid Bellstands torn. Hörnen
   vid Old Sluice och Gaunts rum förblir spelarens.
2. **Platsen "Saint Maren's church" ligger kvar** vid dagens punkt, (−117,875; −257,125). Annars hoppar den 33 m, in bland
   gravarna, och de som ska till kyrkan med den. Skriptet får en rad som håller den där.
3. **Gamla sparningar ska fortsätta att ladda.** Kraven står i nästa avsnitt.
4. **Bakningen väntar** på Bellfoot, Eel Bridge, The Cut och Draper's Reach.

## Gamla sparningar

En sparning bär ett avtryck av sin stad: alla noders lägen, platser, dörrar, skydd och invånarnas platser, och i den
klättrande staden även länkar och murar. Utan åtgärd **nekas alla äldre sparningar i båda städerna**, med orden "the city
has been rebuilt since this save was made". Spelet går vidare utan att krascha.

**De går troligen att rädda.** Läst i koden, inte provat: ingenting i en sparning är ett nodnummer. Folk, vägar, hem och
stånd sparas som punkter. Undantaget är extra invånare (`extra_ambient_npcs` över 0), som sparas med radnummer.

**Krav.** Bakningen går inte in förrän alla fyra är uppfyllda, i båda städerna:

| Krav | Prov | Motfall som måste falla |
|---|---|---|
| En sparning från före bakningen laddar. De två avtrycken från 2026-12-24 släpps in, inga andra | `fran37.save` från varje stad, som är en riktig sparning ur spelet | ett okänt avtryck nekas |
| Ingen går genom något som har kommit till. Alla pågående vägar läggs om när en sådan sparning laddas | ingen går på stängd mark under det första dygnet efter laddningen | samma sparning med de gamla vägarna kvar |
| Ingen står fast. Den som står där det nu är stängt flyttas till närmaste öppna punkt | alla kommer till sin nästa post, och `--coherence` är tyst i ett dygn | en person inne i en ny sten som inte flyttas |
| En sparning med extra invånare laddar också, för platserna slås upp efter namn i stället för rad | 1 000 extra invånare står på en plats med samma namn som före | samma sparning läst efter radnummer |

Går det sista inte att lösa nekas bara sådana sparningar, med samma ord som i dag, och det skrivs här.

## Ordning

**0. Nu, utan att röra näten:**

* **a. Vagnen vid Coswald's Yard.** *Skrivet 2026-12-24, inte byggt.* Lantern Roads vagn körde genom det nya där, i båda
  städerna, för spåren prövades bara mot det frysta nätet. Den kör nu på gatan bredvid gården.
  `the_wagons_go_through_nothing_that_stands_in_the_streets` håller alla vagnsdagar mot hela den byggda staden, i båda
  städerna, så att nästa plats inte gör om det.
* **b.** Nodnumren i de nio provfilerna ersätts med punkter eller platsnamn.
* **c.** Ett skript som sätter om `homes.json` och `shelters.json`. På dagens nät ska det ge dagens filer.
* **d.** `bake_terrace_navigation.py` flyttar allt som Wickmarket flyttar.
* **e.** Övergången för sparningarna, med kraven ovan.

**1. Lås platserna.** Alla grenar som ändrar något fast är inne. Därefter ändrar ingen ett hinder förrän steg 6 är klart.

**2. Exporten** (integr). Ta först bort raderna i `CARVED` för rummen som öppnas, `GONE` och Bellfoots hjälpare, och flytta in
grindstolparna. Jämför den nya filen med den gamla: bara platsernas egna hinder får skilja.

**3. Den platta staden:** `bake_navigation.py --check`, `bake_places.py`, skriptet från 0c, och de två skydden för hand. Skriv
in länken mellan trappans stolpar i Bellfoot i `LINKS`. Valvet mot torget får en länk av sig självt, det får inte stolparna.

**4. Den klättrande staden:** `bake_terrace_navigation.py`. Har marken, en mur eller en trappa ändrats görs steg 6–8 i README:n
först.

**5. Efterräkning:** torrkörningens jämförelse igen, vagnarnas spår, allas egna platser, de nya avtrycken i provet, antalen i
`THE_CROWD_KNOB.md` och gatornas slitage.

**6. Allt i en incheckning.** Nya nät med gamla nålar skickar folk till fel hus, upp till 900 m bort. Det hände 2026-07-28.

**7. Prövning** (integr): hela sviten, även de långsamma och de två ignorerade proven nedan, alibits tre dygn med
`--coherence` i båda städerna, räkningen av köp och vagnmöten, `prova.sh`, och bilder där folk går genom de nya öppningarna.

Själva bakningen tar omkring en minut per stad och 1,2 GB minne.

## Prov som vaktar

| Prov | Vad det fångar |
|---|---|
| `the_cut_collides_exactly_the_riser_and_the_bollards` | Hindren i staden är inte de som näten bakades av |
| `bake_is_reproducible` och `the_streets_are_what_the_tables_of_today_make` (ignorerade, körs för hand) | Näten är inte vad skripten gör |
| `every_baked_nav_pin_still_resolves_to_the_point_it_was_baked_against` | Hem, platser och skydd med gamla nummer |
| `the_door_you_see_is_the_door_you_walk_to` | Dörren i spelet och dörren i nätet är olika |
| `the_terraced_city_keeps_every_number_of_the_level_one` | De två städerna numrerar olika |
| `every_run_is_open_to_the_whole_team_in_both_cities` | Vagnarnas spår är stängda i nätet |
| `the_wagons_go_through_nothing_that_stands_in_the_streets` | En ny plats står i vagnarnas väg, även utan bakning |
| `nobody_has_their_place_in_the_way_of_the_wagons` | Någon får sin plats i vagnens väg |
| `navigation_the_saves_of_both_cities_still_load` | Avtrycket är nytt. Ska falla, och ändras med avsikt |

Omkring 50 provfiler läser näten. Platsernas ägare får de som faller, och inget krav sänks för att näten är nya.

## Vad som skulle stoppa bakningen

* En oförändrad stad ger inte längre samma filer.
* En dörr byter vägg, ett hem blir utan dörr, eller en plats flyttar mer än 1 m utan beslut.
* Någon hinner inte till sin post i alibits tre dygn, eller blir stående.
* Köpen minskar med mer än någon procent, eller en vagn når inte fram i tid.

Skripten till torrkörningen ligger i `/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/t3c/09-baka-om`.
