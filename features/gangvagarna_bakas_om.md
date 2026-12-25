Status: 2026-12-25 · Förberett på `vertical/t3c-baka-om`: skripten är provkörda i kopior av båda städerna, och koden som tar
emot gamla sparningar är skriven men inte byggd. **Inget är bakat.** Bakningen görs när Draper's Reach och The Hungry Ox är inne
(ersätter punkt 4 under Beslut). Steg 0a finns i develop.

# Baka om gångvägarna, en gång i båda städerna

Gångnäten säger var folk får gå och stå. De har varit frysta medan platserna byggs, så att sparningarna håller. Därför
finns det ställen där spelaren kan gå men inte folk: Saint Marens kyrkogård och snart Bellfoot-gången. Det omvända finns
också: på 846 m² i och tätt runt platsernas nya stenar, bord och stolpar säger näten att det går att gå.

Planen är att samla allt, baka en gång och sedan frysa näten igen. Kommandona står i `scripts/terrain/README.md`,
"After a change". Här står ordningen, vad som måste följa med och vad som kan gå sönder.

## Torrkörningen

Räknad 2026-12-25 i kopior av staden, utan spel och utan att röra `assets/world`. Med dagens nya hinder, Bellfoot, Saint Marens
kyrkogård, tornet vid Bellstand och gästrummet i The Hungry Ox öppna. Draper's Reach är inte med, för hallarnas hinder finns inte
på disk än.

**Kontroll:** med de nya skripten ger dagens stad exakt dagens sju filer.

| | Platt | Klättrande |
|---|---|---|
| Noder i nätet | 10 169 → 10 215 | 14 369 → 14 455 |
| **Nummer bland dem som får en annan plats** | **171** (utan regeln omkring 9 800) | samma |
| Nummer som koden, proven, hemmen, platserna eller skydden använder | 0 | 0 |
| Hem med ny dörr, av 413 | 0 | 0 |
| Platser som flyttar, av 70 | 0 | 0 |
| Stånd och diskar, folks startpunkter och poster i koden som blir stängda | 0 | 0 |
| Vagnarnas spår som blir stängda, av 11 | 0 | 0 |
| Invånarnas platser | 9 154 → 9 142 | 7 281 → 7 248 |
| Vägar mellan de 70 platserna som ändras mer än 1 m, av 2 415 | 327 | 529 |
| Störst åt vardera hållet | 20 m kortare, 8 m längre | 20 m kortare, 44 m längre (Lodge Well till Coswald's Yard) |

**`homes.json`, `places.json` och `shelters.json` blir oförändrade.** Därför behövs varken nya nummer i proven eller nya tabeller.

Hindren är hämtade ur platsernas packar, inte ur en riktig export. Kyrkans strävpelare och en del gravar saknas, och
Bellfoots andra öppning ligger 0,4 m fel. Talen blir därför inte exakt dessa.

## Tre regler i skripten

* **Numren står kvar** (`scripts/nav_numbers.py`). En nod som ligger där en låg förut får sitt gamla nummer. Förut numrerades de
  i den ordning de hittades, och då räckte en ny sten vid The Tallage för att flytta nästan alla. Den fil som skrivs över är
  alltså en källa för bakningen.
* **Platserna står kvar.** En namngiven plats behåller sin punkt så länge man kan stå där, även när mark öppnas närmare dess
  mitt. Det är beslut 2 nedan, för alla platser: annars hade också Bellstands torn flyttat.
* **Vägar genom det som öppnats** står i tabellen `WAYS` i `bake_navigation.py`. Bakningen lägger annars bara noder längs planens
  gator, så en öppnad gång blir gångbar men ingen går där. En väg som något stänger lämnas ute och skrivs i loggen. **Efter
  bakningen ska den listan vara tom.** Rum där folk bara har ett ärende behöver ingen väg, för alla hittar själva 30 m från gatan.

## Vad som är fastnålat

| Vad | Var | Vid bakningen |
|---|---|---|
| Dörrarna till 413 hem | `homes.json` | Oförändrade i torrkörningen. `bake_homes.py --doors` slår upp dem igen om något skiljer. **Utan `--doors` flyttar skriptet tre personer till andra hus** |
| 70 platser och 8 stadsdelar | `places.json` | Oförändrade. `bake_places.py` körs ändå |
| 29 regnskydd | `shelters.json` | Oförändrade. `nav_numbers.py GAMMAL_FIL` säger om något skydds nod har flyttat |
| Invånarnas platser | i nätet, namngivna efter hus och vägg | Följer med. Antalen i `.claude/rules/THE_CROWD_KNOB.md` skrivs om |
| Vagnarnas spår | `cart_road.rs`, koordinater | Följer inte med, men inget blir stängt |
| Alibits poster | `alibi_in_stone.json` och `rooms.json`, koordinater | Alla går fortfarande att stå på. Tiderna prövas i spelet |
| Tre länkar vid pantbanken | `LINKS` i `bake_navigation.py` | Anges med nodens exakta punkt. Flyttar noden stannar skriptet |
| Det som står på en annan plats i den klättrande staden | `MOVED` och `MOVED_FROM` i `bake_terrace_navigation.py` | Ståndet före trappan, och bänken under porten på Wickmarket |
| Nodnummer i koden | 20 filer, även `bellfoot_wait.rs` som styr regnet i Bellfoot | Inget får en annan plats. `nav_numbers.py GAMMAL_FIL` skriver ut de rader som skulle beröras |
| Slitaget på gatorna | `scripts/gator/mask.py` läser länkar och dörrar | Bilderna görs om |

## Vad som håller platserna stängda i dag

* **`src/city/carved.rs`** har en rad för varje hus med ett rum: Gaunt, Old Sluice, Bellstand och Saint Maren. Exporten
  skriver dem hela. **Så länge raden finns kvar öppnar ingen bakning rummet.** `GONE` i samma fil gäller kyrkans gamla torn.
* **Bellfoot** får en hjälpare som sätter tillbaka de hela murarna. Den tas bort.
* **Coswald, Wickmarket, Tally och plattformen** har hjälpare som tar bort det nya. De blir verkningslösa av sig själva.
* **Saint Marens grindstolpar** och Ilvanes stenar läggs till efter `build_city` och syns inte i exporten. Grindstolparna
  måste flyttas in om folk ska gå genom grinden. Ilvanes kan ligga kvar i marginalen vid väggen.

## Beslut

Tagna av orkestratorn 2026-12-24:

1. **Folk får gå in** i Bellfoot, på kyrkogården, så att vakter kan följa efter, och i passagen vid Bellstands torn. Hörnen
   vid Old Sluice och Gaunts rum förblir spelarens.
2. **Platsen "Saint Maren's church" ligger kvar** vid dagens punkt, (−117,875; −257,125). Annars hoppar den 33 m, in bland
   gravarna, och de som ska till kyrkan med den. Skriptet får en rad som håller den där.
3. **Gamla sparningar ska fortsätta att ladda.** Kraven står i nästa avsnitt.
4. **Bakningen väntar** på Bellfoot, Eel Bridge, The Cut och Draper's Reach.

## Gamla sparningar

En sparning bär ett avtryck av sin stad. Skiljer det sig nekas den, med orden "the city has been rebuilt since this save was
made". **De två avtrycken från 2026-12-24 släpps nu in** (`EARLIER` i `checkpoint.rs`), och `Round::stand_on_new_ground` rättar det
som inte passar. Skrivet 2026-12-25, inte byggt.

**Därför är det så lite.** Ingen sparning innehåller ett nodnummer, och alla platser, hem, stånd och poster står kvar. Folk
prövar varje steg mot marken, så **ingen kan gå genom en ny sten ens med en gammal väg**: de stannar och väljer om inom sex
sekunder. Vägarna behöver alltså inte läggas om, som det stod här förut. Läst i koden, inte provat.

| Krav | Så löst | Prov och motfall |
|---|---|---|
| En sparning från före bakningen laddar | De två avtrycken släpps in, inga andra | Ett okänt avtryck nekas |
| Ingen går genom något som har kommit till | Folk stannar redan. Hundarna gjorde det inte: en hund vars väg är stängd väljer en ny, och i den platta staden prövas nu hela hundens väg, inte bara sista biten, och är den stängd går hunden runt | I sex minuter är ingen i en sten. Motfall: hundens sparade väg går tvärs över stenen |
| Ingen står fast | Den som står i en ny sten ställs bredvid, där gatorna går att nå. Det gäller också barn, vagnarnas folk och extra invånare | En person med arbete, ett barn och en invånare i varsin sten, eller i samma. De står bredvid, inte i varandra, och ingen annan har flyttats. Motfall: punkterna är stängda |
| En sparning med extra invånare laddar | De hittar sina platser efter namn. Den vars plats är borta får en annan i samma kvarter, eller den närmaste lediga | 150 invånare, raderna omkastade, ett kvarter och en plats borta. Motfall: samma sparning läst efter rad ger andra platser |

Provet är `a_save_from_before_a_bake_goes_on_where_stones_have_come_since`. Det ändrar nätet för hand, så det går att köra redan
före bakningen. **Vid bakningen** prövas också `fran37.save` från varje stad, som är riktiga sparningar ur spelet.

**Det här räddar koden inte:** en plats, ett hem eller en post som flyttar, en lykta eller ett stånd i en ny sten, eller områden i
`areas.json` i en annan ordning. Inget av det händer i torrkörningen. Händer det i den riktiga ska det lösas först.

## Ordning

**0. Nu, utan att röra näten.**

| | | Läge |
|---|---|---|
| a | Vagnen vid Coswald's Yard | i develop |
| b | Nodnumren i proven | behövs inte, numren står kvar |
| c | Hem och skydd | `bake_homes.py --doors`. Skydden behöver inget |
| d | Det som Wickmarket flyttar | skrivet |
| e | Övergången för sparningarna | skriven, inte byggd |
| f | Att sitta på en plats: i dag kan bara åtta namngivna sitta (`round/seated.rs`) | inte skrivet, behövs för gästerna i The Hungry Ox |
| g | Golvet under folk i The Hungry Ox: `HOUSES` i `src/ground.rs` tar bara raka lådor och huset är vridet 5° | inte skrivet |
| h | Torrkörning med hallarna när `assets/places/drapers.bin` finns | väntar på Draper's Reach |

**1. Lås platserna.** Alla grenar som ändrar något fast är inne. Därefter ändrar ingen ett hinder förrän steg 6 är klart.

**2. Exporten** (integr, efter att folk har gjort ändringarna i koden).

* Bort ur `CARVED`: Bellstands torn, Saint Maren, The Hungry Ox och de sex hallarna. **Gaunt och Old Sluice står kvar.** `GONE` tas bort.
* Bort: `before_the_arch`, `before_the_crier`, `before_the_work` och undantaget för Coswald i `no_walkable_cell_is_solid`.
* In i `build_city`: Saint Marens grindstolpar. Korgarna och lådan i Bellfoot får kroppar.
* Bort ur `THINGS` i `standing.rs`: hallarnas hörnstolpe vid nod 539.
* Jämför den nya filen med den gamla: bara platsernas egna hinder får skilja.

**3. Den platta staden:** spara undan den gamla `navigation.json`, kör `bake_navigation.py --check`, `bake_places.py`,
`bake_homes.py --doors` och `nav_numbers.py GAMMAL_FIL`. Hallarnas gångar läggs i `WAYS` först: 1 (24,6; 259,1)–(44,5; 245,7),
3 (79,5; 236,4)–(100,7; 218,0), 5 (137,5; 205,0)–(158,4; 188,0) och 6 (161,8; 185,5)–(180,8; 172,6). Gångarna i 3, 5 och 6 är
öppna redan i dag, för de ligger utanför husens gamla väggar.

**4. Den klättrande staden:** `bake_terrace_navigation.py`. Har marken, en mur eller en trappa ändrats görs steg 6–8 i README:n
först. The Hungry Ox står i `ROOMS`, så att ingen lägger en gata genom gästrummet. Utan det gjorde bakningen just det.

**5. Efterräkning:** torrkörningens jämförelser igen, allas egna platser, vägen Lodge Well till Coswald's Yard, och antalen i
`THE_CROWD_KNOB.md`. De två nya avtrycken i `navigation_the_saves_of_both_cities_still_load`. Ett nytt prov: allt som står på
Wickmarket är stängt även i den klättrande stadens nät. Gatornas slitage görs om (gator).

**6. Allt i en incheckning.** Nya nät med gamla nålar skickar folk till fel hus, upp till 900 m bort. Det hände 2026-07-28.

**7. Prövning** (integr): hela sviten, även de långsamma och de två ignorerade proven nedan, alibits tre dygn med
`--coherence` i båda städerna, räkningen av köp och vagnmöten, `prova.sh`, `fran37.save` i båda, och bilder där folk går
genom de nya öppningarna.

**8. Folk in i rummen,** i en egen incheckning när näten är godkända: de 28 i The Hungry Ox och posterna i hallarna. Gamla
sparningar behåller sina poster, så där står de 28 kvar i gränden.

Själva bakningen tar omkring en minut per stad och 1,2 GB minne.

**En andra bakning blir billig.** Numren och platserna står kvar även då, och sparningarna följer med om de nya avtrycken läggs i
`EARLIER`. Needle, Skinners Court och torkloftet i Draper's Reach behöver därför inte vara klara nu.

## The Hungry Ox och Draper's Reach: svar på deras önskemål

* **The Hungry Ox behöver inga egna noder.** Alla 29 sittplatser och nio provade punkter i rummet nås från gatunoderna i båda
  städerna, omkring 15 m som mest. Längsta klivet från gångbar mark till en sits är 1,6 m, till bänken i gången.
* **Hallarna** får vägar i `WAYS` om genomfart under taken önskas. I den platta staden blir det en stor genväg: där slutar en
  gata 2 m från nästa, och det är 420 m att gå runt hall 3. Den klättrande staden lagar sådana luckor i sin bakning.

## Att besluta

1. **Ska den platta stadens luckor lagas i samma bakning?** På 64 ställen möts två gator utan länk: de ligger högst 12 m isär och
   ser varandra, men det är mer än 90 m att gå, ofta över 800. Den klättrande staden har ett, på 101 m, för den lagar sina i
   bakningen. Samma kod kan laga den platta. **Förslag: nej, inte nu.** Det ändrar folks vägar och tider i hela den platta
   staden, och då går det inte att se vad själva bakningen gör. Det kan göras för sig efteråt.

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
