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

* **`src/city/carved.rs`** har en rad för varje hus med ett rum: Gaunt, Old Sluice, Bellstand och Saint Maren, och snart
  The Hungry Ox. Exporten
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
5. **Folk får gå in i The Hungry Ox** (2026-12-25). De 28 som i dag står i gränden bakom får sina platser i gästrummet.

## The Hungry Ox: gästerna kommer in

Gästrummet byggs till 45 eller 46 (`vertikalitet/M8B_hungry_ox.md`). Fram till bakningen är det bara spelaren som kan gå in,
och krogens 28 står i gränden utanför tre öppna fack. Räknat på rummets egna hinder med nätets kropp på 0,35 m: 73 m²
går att gå på i ett enda stycke, och gången från oxdörren, dörren mot The Cut, fack ett och fack tre når alla dit.

**Noder** (X; Z, samma i båda städerna):

| Var | Punkt | Var | Punkt |
|---|---|---|---|
| Gången, tre stycken | (−238,533; −350,405), (−237,966; −343,930), (−237,374; −337,156) | Innanför dörren mot The Cut | (−228,214; −331,131) |
| Rummets dörr | (−237,069; −333,669) | På gården utanför den | (−225,823; −331,340) |
| Mitt i rummet | (−235,473; −331,500) | Fack ett, inne och ute | (−234,089; −325,999), (−233,914; −324,007) |
| Vid tappen | (−231,819; −333,325) | Fack tre, inne och ute | (−227,863; −326,544), (−227,688; −324,552) |
| Vid långbordets ände | (−232,135; −329,483) | Oxdörren | nod 718 finns redan |

Fack två fylls av grytan. Det är en disk, ingen väg.

**Sittplatser: 29,** på 0,42–0,46 m höjd. `scripts/hungry_ox/form.py` ger alla punkter (`seats`):

| Var | Platser | Hur man når dem |
|---|---|---|
| Långbordet mitt i rummet | 5 pallar, 4 på bänken | från gången runt bordet |
| Bordet närmast dörren mot The Cut | 2 pallar | |
| Bordet till vänster om det | 2 pallar, 3 på bänken | |
| Bordet längs västra väggen | 3 pallar, 4 på väggbänken | de två innersta kliver in längs bänken, 1,3 m från gångbar mark |
| Bänken vid elden | 2, varav en är Cobb Hawsers | |
| Bänkarna i gången | 4 | för dem som väntar |

**Poster för de 28:**

| Vem | Antal | Post |
|---|---|---|
| Bertran of the Ox (`g5brt`) | 1 | bakom grytan i fack två, (−233,060; −326,290), vänd mot gränden. Köpare i gränden når honom som i dag |
| Kockarna `p001m`, `p001k`, `p001l` | 3 | vid elden, vid luckan till köket och vid grytan |
| Krogfolket `p001e`, `p001d`, `p001g`, `p001c` | 4 | rör sig mellan tappen och borden |
| Bryggarna `p001w`, `dsbhb`, `p001v`, `p001x` | 4 | vid tunnorna |
| Gycklarna `p009f`, `p009g`, `p009h`, `p009i`, `p009j`, `p009m`, `p009n`, `p009o` | 8 | en sjunger vid mittstolpen, de andra sitter vid långbordet |
| `p00aj`, `p00ak`, `p00al`, `p00am`, `p00an`, `p00ao`, `p00ap`, `p00aq` | 8 | vid de tre andra borden |

**Som det är skrivet:** 15 av husets folk sitter på egna platser, 12 står vid sitt arbete och Bertran säljer. Sångerskan Petronel Ashe
(`p009i`) står vid stolpen och Ede Rook (`p009f`) sitter. Åtta platser är gästernas. Den som kommer tar nästa som ingen är vid,
och när rummet är fullt står resten i gränden. De fem som inte har någon säng (`p00ak` till `p00ao`) sitter kvar hela natten. Ewart Alder och Renn
of the Slip behåller sina platser under oxen.

**Det här måste göras samtidigt:**

* Krogens rad i `CARVED` tas bort, annars förblir rummet stängt i nätet.
* **Golvet** (skrivet, inte byggt). I den klättrande staden ligger rummet 0,60 m över husets golv, och gången har fyra steg på 0,15.
  `OX_FLOORS` i `src/ground.rs` har tre vridna lådor: gången, stegen och rummet.
* **Invånarna.** Platsgruppen `rp_named_hungry_ox_e1_c0` (fem platser, bara med extra invånare) har krogen som hem. Oxdörren är
  ingen hemdörr längre, så de står kvar ute om natten. Vid bakningen får de ett annat hem.
* **Att sitta** (skrivet, inte byggt). `round/ox_room.rs` har 23 platser att sitta på, och en plats hör till rummet och inte till
  en person. Koden gör ingenting förrän nätet leder in i rummet, så den kan ligga i spelet före bakningen.
* **Regn** (skrivet, inte byggt). Den som är inne i rummet räknas som under tak och går inte ut för att söka skydd.
* **Platsen "The Hungry Ox"** ligger kvar vid nod 530, så att köp, skydd och vägar dit inte flyttar. Skyddet `hungry_ox_hearth`
  räknar 12 platser och ska räkna rummet också.
* **#099** utlöses utanför oxdörren när någon är hemma. Sorlet spelas därifrån och når 22 m. Med gäster inne ska det komma ur rummet.

## Cinder Row: glasmästarna vid ugnen och bordet

Skrivet av maren 2026-12-25. Cinder Row byggs till 47 (`vertikalitet/M6A_needle_cinder.md`): sju öppna verkstäder i `omb_f0143`, `omb_f0144`
och `omb_f0145`. **Fram till bakningen kan bara spelaren gå in.** De som arbetar här står i dag på gatan, vid nod 541 ("Cinder Row").

**Platser** (X; Z, samma i båda städerna). Alla härdar och bänkar nås från gatan av en kropp på 0,35 m, räknat i Python på rummens egna
hinder och på det som står utanför. Den som arbetar vid härden ser in i elden.

| Var | Vid härden | Vid bänken | I valvet |
|---|---|---|---|
| `f0144`, den stora ässjan närmast bordet | (−94,47; 158,47) | (−93,97; 159,57) | (−93,65; 158,97) |
| `f0144`, den andra | (−94,87; 155,45) | | (−94,08; 155,75) |
| `f0145`, under träbjälken | (−95,61; 149,90) | | (−94,82; 150,20) |
| `f0145`, mitten | (−96,00; 146,98) | | (−95,20; 147,33) |
| `f0145`, den södra | (−96,39; 144,05) | | (−95,60; 144,35) |
| `f0143`, den stora på andra sidan gatan | (−74,29; 172,40) | (−75,41; 171,85) | (−75,16; 172,62) |
| `f0143`, under träbjälken | (−76,87; 170,04) | | (−77,67; 170,33) |

| Vid bordet på gatan | Punkt | Vänd mot |
|---|---|---|
| Den som blyar rutan, mellan bordet och väggen | (−92,85; 163,05) | gatan |
| Den som ser på eller köper, på gatusidan | (−91,36; 162,85) | bordet. Bara 0,29 m fritt till vagnarnas väg, så inte för någon som står kvar |
| Bordets norra ände | (−91,92; 164,39) | bordet |
| Vid stafflet med den stora rutan | (−92,96; 163,37) | rutan |

**Förslag på vem.** Glasmästare arbetar enligt `rounds.json` på Cinder Row eller i skråets hus. Den som har skråhuset som plats ska stå kvar där.

| Vem | Post |
|---|---|
| Dunstan Crake (`c3wnk`), mästare | den stora ässjan i `f0144` |
| Tobin Crake (`c5tbo`), lärling | bänken i samma rum |
| Jonet Sparr (`cj9sp`), mästare | bordet på gatan, mellan bordet och väggen. Bara hennes rond i `rounds.json` nämner Cinder Row vid namn |
| Rohese Sparr (`c7kbd`), gesäll | stafflet |
| Ansel Vell (`p004j`), mästare | den stora ässjan i `f0143` |
| Ede Pike (`p004i`), gesäll | bänken i samma rum |

De fem mindre eldarna är över. Målare, krukmakare, instrumentmakare och finsmeder har också Cinder Row som arbetsplats, så de kan stå där.

**Det här måste göras samtidigt:**

* **Raderna i `CARVED` för `omb_f0143`, `omb_f0144` och `omb_f0145` tas bort,** annars förblir rummen stängda i nätet.
* **Golvet.** I den klättrande staden ligger golven 4–13 cm över marken vid platserna i tabellen (räknat). Utan en rad i `HOUSES` i
  `src/ground.rs` sjunker fötterna så mycket. Husen är vridna 7–8° och `f0143` mer, så raden behöver samma vridna låda som The Hungry Ox.
* **Det som står på gatan** läggs till efter `build_city` (`fronts::stand`) och syns inte i exporten, precis som Saint Marens grindstolpar.
  Det står i ingens väg i dagens nät. **Vid bakningen måste det med,** annars kan nya vägar och platser hamna i bordet och lårarna.
* **Rummen är 2,3 m djupa.** Nätets kropp på 0,35 m får plats framför härden, men två kan inte mötas där inne.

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
| f | Att sitta på en plats, för gästerna i The Hungry Ox | skrivet på `vertical/t3c-krogens-gaster`, inte byggt |
| g | Golvet under folk i The Hungry Ox | skrivet på samma gren, inte byggt |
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

**7. Prövning** (integr): hela sviten, även de långsamma, alibits tre dygn med
`--coherence` i båda städerna, räkningen av köp och vagnmöten, `prova.sh`, `fran37.save` i båda, och bilder där folk går
genom de nya öppningarna.

**8. Folk in i rummen,** i en egen incheckning när näten är godkända: posterna i hallarna. De 28 i The Hungry Ox går in av sig
själva när nätet leder dit, även i gamla sparningar, för posten i gränden är densamma. Hallarnas folk i en gammal sparning behåller
sina gamla poster.

Själva bakningen tar omkring en minut per stad och 1,2 GB minne.

**En andra bakning blir billig.** Numren och platserna står kvar även då, och sparningarna följer med om de nya avtrycken läggs i
`EARLIER`. Needle, Skinners Court och torkloftet i Draper's Reach behöver därför inte vara klara nu.

## The Hungry Ox och Draper's Reach: svar på deras önskemål

* **The Hungry Ox behöver inga egna noder.** Alla 29 sittplatser och nio provade punkter i rummet nås från gatunoderna i båda
  städerna, omkring 16 m som mest. Oftast står man drygt en halvmeter bakom sin plats. Längsta klivet är 1,7 m, till väggbänkens
  mitt. *Omräknat 2026-12-25: den första räkningen hade platserna två meter fel.*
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
| Skripten en gång till i en kopia av staden, före incheckningen (folk). Ersätter `bake_is_reproducible` och `the_streets_are_what_the_tables_of_today_make`, som skriver om filerna och inte får köras | Näten är inte vad skripten gör |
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

## Till den andra bakningen: gränden under The Cut (tally)

Skrivet 2026-12-26. Byggs till 49 (`vertikalitet/M7A_the_cut.md`). **Bara den klättrande staden:** i den platta finns ingen gränd, så exporten av hinder
och den platta stadens nät ändras inte. Allt står i `assets/places/cut_to_shambles.tsv` och ställs ut av `fronts::stand`.

| Hinder | Var (X; Z) | Höjd |
|---|---|---|
| Bänk vid väggen till `omb_f0002` | −225,14 till −224,86; 150,90 till 152,18 | 0,5 m |
| Två tunnor och en balja vid `omb_f0001` | −225,13 till −224,49; 170,71 till 172,62 | 0,8 m |
| Två tunnor och en balja vid terrassmuren, mitt emot `omb_f0004` | −222,50 till −221,39; 128,96 till 130,29 | 0,8 m |
| Vedtrave vid terrassmuren, mitt emot `omb_f0005` | −221,89 till −221,38; 115,50 till 116,98 | 0,9 m |

**Inget av det står i en väg, på en ståplats eller för en dörr** (räknat på den klättrande stadens nät: minst 8 cm mer än regeln kräver till närmaste
gånglinje, som går längs husen vid bänken). Den som lämnar vägen kan gå rakt igenom dem tills nätet vet om dem.

**Vid bakningen:** `bake_terrace_navigation.py` läser den platta stadens hinder, och där finns de inte. `MOVED` räcker inte, för den flyttar bara det
som redan står där. Lägg till dem i `footprints()`, före `return made`, annars förblir golvet under dem gångbart:

```python
for line in (ROOT / "assets/places/cut_to_shambles.tsv").read_text().splitlines():
    word, _, _, _, _, *ring = line.split("\t")
    if word == "thing":
        made.append([(float(x), float(z)) for x, z in zip(ring[::2], ring[1::2])])
```

## Till den andra bakningen: gränden på muren (wickmarket)

Skrivet 2026-12-26. Byggs till 50, eller 49 om det hinner (`vertikalitet/M5B_sodra_gardar.md`). **Båda städerna,** på samma ställen. Allt står i
`assets/places/river_west_lane.tsv` och ställs ut av `fronts::stand`, alltså efter `build_city`.

| Hinder, vid väggen mot gränden | Var (X; Z) | Höjd |
|---|---|---|
| Bänk, `omb_f0362` | −296,79 till −296,49; 64,67 till 65,96 | 0,5 m |
| Två baljor, `omb_f0362` | −297,12 till −296,52; 66,24 till 67,49 | 0,6 m |
| Vedtrave, `omb_f0362` | −297,07 till −296,54; 59,91 till 61,41 | 0,9 m |
| Två tunnor och en balja, `omb_f0363` | −297,28 till −296,64; 54,79 till 56,67 | 0,8 m |

**Inget av det står i en väg eller på en invånarplats** (räknat på näten till 47 och 48, båda städerna: minst 15 cm mer än regeln kräver).

**Lyfthusets stolpar behöver inget.** De står bara i den klättrande staden, på krönet av terrassmuren vid (−301,9; 77,2), där nätet redan är stängt.

**Vid bakningen:** samma tillägg som för gränden under The Cut, men filen har rader för båda städerna. Tredje fältet är 1 för den platta och 2 för den
klättrande. Den platta stadens export av hinder görs av `build_city` och har dem inte, så de läggs till där också:

```python
def standing(city):
    """What people have put out by their walls: 1 is the level city, 2 the one that climbs."""
    for name in ("cut_to_shambles", "river_west_lane"):
        for line in (ROOT / f"assets/places/{name}.tsv").read_text().splitlines():
            word, _, cities, _, _, *ring = line.split("\t")
            if word == "thing" and int(cities) & city:
                yield [(float(x), float(z)) for x, z in zip(ring[::2], ring[1::2])]
```
