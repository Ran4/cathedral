Status: 2026-12-26 · **Bakat, prövat och i develop sedan bygge 48** (`44c4d5c`), i båda städerna. Tre dygn med alibit utan fel, och köpen är 621 och 675 mot 624 och 676 före.
Sparningar från före bakningen nekas. Bellfoot-gången, Maren's Green och Skinners' Court väntar på den andra bakningen, steg 10.

# Baka om gångvägarna, en gång i båda städerna

Gångnäten säger var folk får gå och stå. De var frysta medan platserna byggdes, så att sparningarna höll. Därför fanns det ställen där spelaren kunde gå men
inte folk, som Saint Marens kyrkogård, och på 846 m² i och tätt runt platsernas nya stenar, bord och stolpar sade näten att det gick att gå.

Planen var att samla allt, baka en gång och sedan frysa näten igen. Kommandona står i `scripts/terrain/README.md`,
"After a change". Här står ordningen, vad som måste följa med och vad som kan gå sönder.

## Vad som ändrades

Räknat 2026-12-26 på de färdiga näten mot dem som var före. Öppna är nu Saint Marens kyrkogård, tornet vid Bellstand, gästrummet i The Hungry Ox, de sex
hallarna i Draper's Reach och verkstäderna på Cinder Row. Hindren blev 2 595 i stället för 1 848.

**Kontroller:** med de nya reglerna gav dagens stad exakt dagens sju filer, när raderna för hallarna i `WAYS` var borta. En andra körning på den bakade
staden ger samma filer igen, i en kopia. Skriptet för den klättrande staden säger detsamma med `--check`.

| | Platt | Klättrande |
|---|---|---|
| Noder i nätet | 10 169 → 10 232 | 14 369 → 14 484 |
| **Nummer som får en annan plats** | **73** (utan regeln omkring 9 800) | samma 73 |
| Nummer som koden, proven, hemmen, platserna eller skydden använder | 0 | 0 |
| Hem med ny dörr, av 413, och hus med ny dörr, av 1 101 | 0 | 0 |
| Platser som flyttar, av 70 | 0 | 0 |
| Stånd och diskar, folks startpunkter och poster i koden som blir stängda | 0 | 0 |
| Vagnarnas spår som blir stängda, av 11 | 0 | 0 |
| Invånarnas platser | 9 154 → 9 105 | 7 281 → 7 214 |
| Väntplatser under tak | 159, alla kvar | 136, alla kvar |
| Vägar mellan de 70 platserna som ändras mer än 1 m, av 2 415 | 215 | 245 |
| Störst åt vardera hållet | Tenter Cistern till The masons' lodge 632 → 125 m, genom hallarna. 2 m längre | 7 m kortare, 5 m längre |

**`homes.json`, `places.json` och `shelters.json` är oförändrade,** så varken numren i proven eller tabellerna behövde skrivas om.

**Vägarna längs hallarnas gångar,** av 33 740 från hem och platser till de 70 platserna: hall 1 har 43 i den platta staden och 432 i den klättrande, hall 3
295 och 74, hall 5 635 och 0, hall 6 10 och 36. Genom kyrkan, tornet och krogen går ingen.

**Ett hus har ingen dörr som går upp längre:** `omb_f0145` på Cinder Row. Ingen bor där, och invånarnas platser framför det är borta.

## Reglerna i skripten

* **Numren står kvar** (`scripts/nav_numbers.py`). En nod som ligger där en låg förut får sitt gamla nummer. Förut numrerades de
  i den ordning de hittades, och då räckte en ny sten vid The Tallage för att flytta nästan alla. Den fil som skrivs över är
  alltså en källa för bakningen.
* **Platserna står kvar.** En namngiven plats behåller sin punkt så länge man kan stå där, även när mark öppnas närmare dess
  mitt. Det är beslut 2 nedan, för alla platser: annars hade också Bellstands torn flyttat.
* **Dörrarna hänger kvar.** Ett hus behåller sin dörr på samma vägg så länge den går att nå, även när mark öppnas vid en annan.
* **Gatorna håller sig utanför husen.** De läggs på en yta där alla hus är hela, även de som har fått rum. Annars drogs en gata
  ur planen in genom kyrkogårdens grind och ut igen.
* **Vägar över öppen mark står kvar** (`KEPT` i `bake_terrace_navigation.py`). Skriptet för den klättrande staden lägger bara till en länk där vägen runt är mer än en och
  en halv gång så lång, plus 30 m. När hallarna öppnades blev vägen runt precis så kort, och den första bakningen lade inte igen tre vägar, den värsta över Coswald's
  Yard: 53 m blev 93, för 23 personer. Bara provet av den längsta omvägen blev rött, och det av ett annat skäl.
* **Väntplatser under tak står kvar** så länge man kan stå där, för reglerna i Bellfoot räknar dem med nummer.
* **Vägar genom det som öppnats** står i tabellen `WAYS` i `bake_navigation.py`. Bakningen lägger annars bara noder längs planens
  gator, så en öppnad gång blir gångbar men ingen går där. En väg som något stänger lämnas ute och skrivs i loggen. **Efter
  bakningen ska den listan vara tom.** Rum där folk bara har ett ärende behöver ingen väg, för alla hittar själva 30 m från gatan.
  I dag har den fem rader: kyrkogården och hall 1, 3, 5 och 6. Kyrkogården står också i `CULS_DE_SAC`: den vägen slutar vid sin sista
  punkt, för annars leds den vidare ut på andra sidan och folk går genom kyrkan.

## Vad som är fastnålat

| Vad | Var | Vid bakningen |
|---|---|---|
| Dörrarna till 413 hem | `homes.json` | Oförändrade. `bake_homes.py --doors` slår upp dem igen om något skiljer. **Utan `--doors` flyttar skriptet tre personer till andra hus** |
| 70 platser och 8 stadsdelar | `places.json` | Oförändrade. `bake_places.py` körs ändå |
| 29 regnskydd | `shelters.json` | Oförändrade. `nav_numbers.py GAMMAL_FIL` säger om något skydds nod har flyttat |
| Invånarnas platser | i nätet, namngivna efter hus och vägg | Följer med. Antalen i `.claude/rules/THE_CROWD_KNOB.md` skrivs om |
| Vagnarnas spår | `cart_road.rs`, koordinater | Följer inte med, men inget blir stängt |
| Alibits poster | `alibi_in_stone.json` och `rooms.json`, koordinater | Alla går fortfarande att stå på. Tiderna prövas i spelet |
| Tre länkar vid pantbanken | `LINKS` i `bake_navigation.py` | Anges med nodens exakta punkt. Flyttar noden stannar skriptet |
| Det som står på en annan plats i den klättrande staden | `MOVED` och `MOVED_FROM` i `bake_terrace_navigation.py` | Ståndet före trappan, och bänken under porten på Wickmarket |
| Nodnummer i koden | 20 filer, även `bellfoot_wait.rs` som styr regnet i Bellfoot | Inget får en annan plats. `nav_numbers.py GAMMAL_FIL` skriver ut de rader som skulle beröras |
| Slitaget på gatorna | `scripts/gator/mask.py` läser länkar och dörrar | Bilderna görs om |

## Vad som är öppet efter bakningen, och vad som inte är det

* **`src/city/carved.rs`** har en rad för varje hus med ett rum där bara spelaren går in, och exporten skriver dem hela. Kvar är
  Gaunts hus och Old Sluice. Till 49 kommer tre saker tillbaka fram till den andra bakningen, alla från Maren's Green och Cinder Row: raden för magasinet,
  `GONE` med en bropelare i det, och `MOVED` med nio saker på gatan som har flyttat sig.
* **Bellfoot-gången förblir spelarens i den här bakningen** (`WALLED` i samma fil: båda murarna skrivs hela). Reglerna för dem som väntar
  ut regnet där (`bellfoot_wait.rs`) räknar med en enda väg in. Öppnas valvet och grinden utan nya regler kan folk låsa fast varandra där.
  Det är ett eget steg, se sist i Ordning.
* **Det som stod utanför exporten** är nu med i `build_city`: Saint Marens grindstolpar, det som verkstäderna på Cinder Row har ställt ut,
  och Bellfoots två korgar och låda, som har fått kroppar.
* **Ilvanes stenar** och Aldermoorings efterläggningar ligger kvar utanför. Deras egna prov visar att ingen går där.
* **Golven.** I den klättrande staden ligger golven i hallarna och verkstäderna 18 cm under till 26 cm över marken. `Ground` i `src/ground.rs`
  har dem som stenar (`Stone`), hämtade ur platsernas packar genom `city::laid_floors`.

## Draper's Reach: noder och poster i hallarna

I dag går folk på gatan utanför, och bara spelaren kommer in under taken. Allt nedan ryms mellan stolpar, bord och hyllor
som de står i `assets/places/drapers.bin`. Måtten är räknade 2026-12-25 på formen, inte provade i nätet. Koordinaterna är
(x; z) i planen och desamma i båda städerna.

**Noder.** Exporten skriver hallarnas egna hinder, och bakningen hittar golvet själv. Mittgången i hall 1, 3, 5 och 6 får noder genom `WAYS` och hänger
ihop med gatan i båda ändar. Arkaderna i hall 2 och 4 får inga, för dit går man bara i ett ärende och hittar själv från gatan:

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

**Poster.** Vem som ska stå var, och på vilken punkt, står i "Vem som går in i rummen" nedan.

**Ståplatser för invånarna.** Bakningen lägger dem 1,25 m utanför husets vägg i planen, och den väggen flyttar inte. De som låg i vägen för stolparna,
varorna eller de nya vägarna försvinner. Vid de sex hallarna går de från 151 till 112 i den platta staden och från 117 till 83 i den klättrande.
De används bara med extra invånare. Ska folk stå längs bakväggarna inne i hallarna behöver skriptet en egen regel.

Raden för hallarnas hörnstolpe i `THINGS` är borta, för nu känner nätet stolpen. Torkloftet och bron är ett eget steg och får egna noder
på ett eget lager.

## Beslut

Tagna av orkestratorn 2026-12-24:

1. **Folk får gå in** på kyrkogården, så att vakter kan följa efter, och i passagen vid Bellstands torn. Hörnen
   vid Old Sluice och Gaunts rum förblir spelarens. **Bellfoot-gången är också spelarens i den här bakningen** (ändrat 2026-12-26) och öppnas i
   den andra, se steg 10.
2. **Platsen "Saint Maren's church" ligger kvar** vid dagens punkt, (−117,875; −257,125). Annars hoppar den 33 m, in bland
   gravarna, och de som ska till kyrkan med den. Skriptet får en rad som håller den där.
3. **Gamla sparningar behöver inte ladda** (användaren, 2026-12-26). Kravet från 2026-12-24 är struket.
4. **Bakningen väntar** på Bellfoot, Eel Bridge, The Cut och Draper's Reach.
5. **Folk får gå in i The Hungry Ox** (2026-12-25). De 28 som i dag står i gränden bakom får sina platser i gästrummet.

## The Hungry Ox: gästerna kommer in

Gästrummet finns sedan 46 (`vertikalitet/M8B_hungry_ox.md`). Före bakningen kunde bara spelaren gå in,
och krogens 28 stod i gränden utanför tre öppna fack. Räknat på rummets egna hinder med nätets kropp på 0,35 m: 73 m²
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

**Det som hör till:**

* **Golvet, att sitta och regnet** är i 47. `OX_FLOORS` i `src/ground.rs` har gången, stegen och rummet, `round/ox_room.rs` 23 platser att sitta
  på, och den som är i rummet räknas som under tak. Ingen går in förrän nätet leder dit.
* **Invånarna.** Platsgruppen `rp_named_hungry_ox_e1_c0` (fem platser, bara med extra invånare) har krogen som hem. Oxdörren är
  ingen hemdörr längre, så de står kvar ute om natten. Bakningen ändrar inte det, för dörren hänger kvar. Ett annat hem är kvar att göra.
* **Platsen "The Hungry Ox"** ligger kvar vid nod 530, så att köp, skydd och vägar dit inte flyttar. Skyddet `hungry_ox_hearth`
  räknar 12 platser och är orört.
* **#099** utlöses utanför oxdörren när någon är hemma. Sorlet spelas därifrån och når 22 m. Med gäster inne ska det komma ur rummet.

## Cinder Row: glasmästarna vid ugnen och bordet

Skrivet av maren 2026-12-25. Cinder Row byggs till 47 (`vertikalitet/M6A_needle_cinder.md`): sju öppna verkstäder i `omb_f0143`, `omb_f0144`
och `omb_f0145`. Sedan bakningen kan folk gå in, men ingen har någon post där än. De som arbetar här står på gatan, vid nod 541 ("Cinder Row").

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
| Den som blyar rutan, mellan bordet och väggen | (−92,85; 163,05) **går inte att stå på i näten** | gatan |
| Den som ser på eller köper, på gatusidan | (−91,36; 162,85) | bordet. Bara 0,29 m fritt till vagnarnas väg, så inte för någon som står kvar |
| Bordets norra ände | (−91,92; 164,39) | bordet |
| Vid stafflet med den stora rutan | (−92,96; 163,37) **går inte att stå på**. I stället (−92,625; 164,625), drygt en meter från rutan | rutan |

**Vem som ska stå var** står i "Vem som går in i rummen" nedan. Där har Dunstan Crake och Ansel Vell bytt rum mot marens första förslag.

**Det som hör till:** raderna i `CARVED` är borta, golven finns i `Ground`, och det som står på gatan (`fronts::stand`) är med i exporten.
Posterna är kvar att göra.

* **Rummen är 2,3 m djupa.** Nätets kropp på 0,35 m får plats framför härden, men två kan inte mötas där inne.

## Vem som går in i rummen

**Läge 2026-12-26: beslutat och skrivet, på `vertical/t3c-rummen` till bygge 49.** Inte byggt eller provkört än. Bladen för alla glasmästare, tyghandlare, vävare och sömmare och alla som hör till Saint Maren's är lästa, och en granskare
har försökt fälla tabellen. Inga nya personer, och ingen byter hem.

**23 personer kan få en egen plats i eller vid rummen, på samma gata där de redan arbetar.** Alla punkter är öppna i dagens nät i båda städerna, så den delen behöver
ingen ny bakning.

### Egen plats, med samma arbetsplats som i dag

Dagsarbetare går hem 12–15 och är lediga på Bellday. Tyghandlarna är borta på marknadsdagar som i dag.

| Rum | Vem | När | Punkt (X; Z) | Gör |
|---|---|---|---|---|
| Cinder Row `f0144`, Sparrs | Ansel Vell (`p004j`), glasmästare | 05–12, 15–18 | (−94,47; 158,47) | stora härden |
| | Ede Pike (`p004i`), glasarbetare | samma | (−93,97; 159,57) | skär och blyar vid bänken |
| | Jonet Sparr (`cj9sp`), mästaren | 05–07 | (−94,87; 155,45) | tänder andra härden |
| | | 07–18, alla dagar utom 12–15 på Highmarket | (−91,92; 164,39), på gatan | tar emot vid bordets ände |
| | Rohese Sparr (`c7kbd`), glasmålare | 05–12 | (−92,625; 164,625), på gatan | målar vid stafflet |
| | | 15–18 | (−94,87; 155,45) | bränner i andra härden |
| Cinder Row `f0143`, Crakes | Dunstan Crake (`c3wnk`), mästaren | 05–12, 15–18 | (−74,29; 172,40) | egen ugn |
| | Tobin Crake (`c5tbo`), lärling | samma | (−75,41; 171,85) | bänken. Aldrig vid elden |
| Cinder Row `f0145` | Ewart Bram (`p007t`), låssmed | samma | (−95,61; 149,90) | filar vid liten eld |
| Hall 3 | Ewart Skell (`e1skl`), tyghandlare | **bara 05–12,** inte på Bellday | (83,125; 234,125) | mäter vid järnalnen |
| | Rohese Pell (`p002l`), sömmerska | 05–12, 15–18 | (79,7; 235,1) | linnebänken |
| Hall 1, sedan hall 3 | Rohese Skell (`e2rhs`), mäter tyg | 05–12, sedan 12–18 | (38,3; 251,4), sedan alnens västra ände (82,2; 235,4) | räkenskaper, sedan mäter |
| Hall 1 | Osanne Mott (`p0068`), skräddare, och Aubin Quern (`p006k`), skräddarlärling | 05–12, 15–18 | (30,8; 253,5) och (31,7; 252,9) | bänken |
| Hall 2 | Lise Kern (`p004k`), mäter tyg | 05–18 | (60,5; 239,0), på gatan | lämnar ut ull vid dörren med saxen |
| Hall 4 | Clemence Mere (`p0069`) och Idonea Nett (`p006a`), mössor och hosor | 05–12, 15–18 | (126,6; 211,1) och (128,8; 209,1) | säljer i östra arkaden |
| | Rohese Varn (`p006e`), lagar kläder | samma | (119,2; 212,4), på gatan | läser vägtavlan |
| Hall 5 | Sible Toll (`p006d`) och Noll Thorn (`p006l`), skärare och lärling | samma | (142,3; 202,1) och (141,4; 203,9) | första sträckbordet |
| | Hamel Rud (`p006j`) och Havise Skep (`p006h`), skärare och lärling | samma | (152,6; 193,7) och (151,7; 195,6) | andra sträckbordet |
| Kyrkogården | Ewart Fitch (`a8ewf`), dödgrävare | 05–18, alla dagar | (−149,6; −286,6) | gräver, vid gravens långsida. Punkten blev (−150,125; −286,625) |
| | Noll Fitch (`ax5nf`), kyrkvaktmästare | 05–12, 12–15, 15–18, alla dagar | (−149,4; −288,4), klockstapeln (−149,0; −278,0), bendörren mot torget (−190,3; −248,6) | gräver, står vid klockan, kritar tavlan. Punkterna vid graven och bendörren blev (−151,875; −287,375) och (−190,375; −248,125) |
| | Warin Skell (`p004g`), bär de döda | 05–18, alla dagar | (−174,5; −272,4) | väntar under grindens tak |

* **Crake och Vell har bytt rum mot marens första förslag.** Sparrs och Crakes är gatans två rivaler. Med det gamla förslaget stod Dunstan Crake i rummet bakom Jonet Sparrs bord, och
  lärlingen Tobin fyra meter från Rohese Sparr. De två vänder bort huvudet när de är inom sex meter från varandra (`averted_gaze.rs`), så Rohese hade målat med bortvänt ansikte.
* **Ingen av de två väverskorna passar i hallarna.** Clemence Hobbe (`e5hob`) har fyra vävstolar i utbyggnaden över The Needle och köper i smyg ull som Ewart Skell inte får höra om. Osanne Pike
  (`p002m`) är gravid och har feber, och känner två av dem som står kvar på gården. I hallarna finns ingen vävstol. Båda står kvar där de står i dag.
* **Flera känner inte varandra** enligt bladen, fast de skulle arbeta ihop: Jonet Sparr och de två vid hennes härd, skräddaren och lärlingen, och paren vid sträckborden. Antingen får de lära känna varandra
  i bladen, eller så förblir de främlingar för varandra i samtal. Familjen Sparrs text säger att de tar in folk utifrån, bland dem en Vell.

### Vad som händer på gatan

| Plats | Klockan | Vid gatuposten i dag | Kvar där | Egen plats | Varav under tak |
|---|---|---:|---:|---:|---:|
| Cinder Row | 05, vardagar | 26 | 19 | 7 | 6 |
| | 07 / 15, vardagar | 26 | 19 | 7 | 5 / 6 |
| | 12 | 1 | 0 | 1 | 0 |
| The Draper's Reach | 05 och 07, vanliga dagar | 22 | 9 | 13 | 11 |
| | 07, marknadsdagar | 20 | 9 | 11 | 10 |
| | 15, vanliga dagar | 22 | 10 | 12 | 10 |
| | 12, vanliga dagar | 4 | 2 | 2 | 1 |
| Gränden utanför kyrkogården | 05–18 | 2 | **0** | 2 | 0 |
| Saint Marens norra port | 05–18 | 2 | 1 | 1 | 1 |

* **Cinder Row och The Draper's Reach mår bra av det.** Där står i dag 26 och 22 personer inom fem meter från en enda punkt. Ingen annan plats i staden mister någon.
* **Gränden vid kyrkogården blir tom.** Folk går igenom den, men den är ingen plats att vara på. De två hör till gården innanför.
* **Hall 2:s arkader blir utan folk** tills vidare. I hall 6 står bara Ansel of Brede.
* **Kvar på gatan:** krukmakarna, för ingen av härdarna är en brännugn. Målarna och linssliparna behöver ingen eld.

### Står på fel plats enligt sitt eget blad

De här arbetar i dag någon annanstans än där bladet säger. **Beslut 2026-12-26: de fyra första byter i 49.** De andra fem väntar till 50.

| Vem | Bladet | I dag | Ändring | Mister någon, klockan 07 på vanliga dagar |
|---|---|---|---|---|
| **Renn Hobbe** (`a9rnh`), präst | Saint Maren of the Reeds | The Lanthorn | lägg till `Saint Maren's church` för `candor_cleric`. Flyttar ingen annan. Står då vid norra porten | The Lanthorn 12 → 11 |
| **Petronel Rud** (`p002w`), smedslärling | smed i Cinder Ward, 190 m från Cinder Row | Coswald's Yard, 450 m bort | lägg till `Cinder Row` för `smith`. Warin Brant (`p002x`), gammal mästare, följer med och står på gatan | Coswald's Yard 29 → 27 |
| **Sven** (`sv3n1`), smedslärling | smedja på Cinder Row | Coswald's Yard | egna ben i mallen (`only_for`) | Coswald's Yard 27 → 26 |
| **Ansel of Brede** (`ecbrd`), ullbonde | säljer ull under The Draper's Reach | The Wool Gate | samma, till hall 6 (175,6; 179,3) | The Wool Gate 10 → 9 |
| Averil Nett (`bn7an`), sömmerska och bisittare | tyggatorna | The Tallage | egna förmiddagar i hall 3 | The Tallage 39 → 38 |
| Nan of Salorge (`dnnsl`), kock | lagar mat åt tygfolket | The Bellstand | egna ben, till hall 5 | The Bellstand 18 → 17 |
| Tilman Rue (`ar5tl`), spanar åt Custody | Saint Marens bendörr | The Tallage | egna ben, men Highmarkets dockteater behöver Tilman på Wickmarket | The Tallage 39 → 38 |
| Ansel och Averil Hobbe (`a4anh`, `a6avh`), ringare | The Lanthorns torn | The Bellstand | `The Lanthorn` för `bell_ringer` ställer dem bland de bedjande i långhuset. Tornet har ingen plats än | The Bellstand 18 → 16 |

**De fyra:** kyrkan får sin präst, och `f0145` blir smedja med Sven vid mittersta härden och Petronel vid den södra. Härdarna är öppna kolbäddar, rätt för en smed.
Ansel of Brede säljer sin ull i hall 6. Sven och Ansel har egna ronder i `rounds.json`. Den som laddar en sparning från 48 har dem kvar på de gamla platserna, för ronden sparas.

**De fem som väntar:** Nan of Salorge är reservsäljare vid Bell and Ladle, Tilman Rue behövs på Wickmarket för dockteatern, tornet har ingen plats för ringarna, och
Averil Nett skulle behöva halva dagar.

**Får de en egen rond i stället faller prov med avsikt:** listan över egna ronder i `round/tests.rs`, och för Tilman Rue `checkpoints/puppet_booth.rs`.

### Så fungerar koden

Tabellen och uppslagningen står i `crates/cathedral-sim/src/round/at_work.rs`. Där finns de punkter och riktningar som gäller, på nätets rutor.

* **Posten är kvar.** Ronden slutar som förut vid gatunoden, så sparningar laddas. `Round::fixed_place` får klockslaget och ger punkten, som för krogen och de bedjande.
* **Klockslagen:** Ewart Skell väver och säljer inom 6 och 8 m från gatuposten 12–18. Därför har han alnen bara på förmiddagen, och Rohese Skell tar över den klockan 12.
  Byter punkten medan någon är på väg går den promenaden klart, och nästa beslut siktar om.
* **Långt från posten,** upp till 124 m att gå: lagens folk (`leads_of`), folkräkningen och vägen tillbaka från brunnen (`service_sources`) frågar tabellen.
* **Regnet:** den som har arbete under tak stannar där, eller går dit, och får höra att det är tak över dem. De som står ute går undan om
  det finns ett tak inom 130 m från dem eller från gatuposten. Runt Cinder Row finns inget sådant, så Jonet och Rohese Sparr står kvar i regnet, som hela gatan gör i dag.
* **Strövare** väljer ingen plats inom 1,5 m från en punkt i tabellen.
* **Köpen:** hall 1 och kyrkogårdens grind ligger närmare ett stånd än gatuposten gör. Därför letar den som är inom 20 m från sitt arbete efter bröd och sill från gatuposten,
  som förut. Annars hade nya köpare kommit till stånden varje morgon. Warin Skell kan ändå bli en ny köpare av sill: på vägen hem klockan 12 går Warin nu förbi Maren's Green.
* **Samtal:** alla ser mot sitt arbete. Den som spelaren talar med vänder sig om, och sedan tillbaka. Byter en klocka punkten men inte posten avslutar den samtalet, som andra klockor gör.
* **Platsens namn:** i prompten heter rummet till exempel "The third cloth hall of the Draper's Reach". `areas.json` är orörd, för platsernas ljud och sparningarnas avtryck hänger på den.
* **Bönesorlet** vid Saint Maren's räknar inte längre dem som gräver. Rutan i `soundscape.rs` slutar vid långhusets södra vägg.
* **Prov:** `round/city_tests.rs` (öppet, nåbart, fritt från vagnar, gång och varandra, regn, lag, räkning, brunn, riktning, i båda städerna) och
  `checkpoints/at_work.rs` (en hel arbetsdag med sparning, regn och byte av plats klockan 12).

**Sakerna i rummen:** maren gör den öppna graven med spade och städet i `f0145`, drapers mössorna och hosorna på borden i hall 4. Graven är 2,0 × 0,7 m med mitten i
(−150,25; −287,5), och jordhögen ligger på sidan mot −Z.

**I den platta staden kommer några sent på eftermiddagen,** räknat på vägarna: Havise Skep, Hamel Rud och Warin Brant går omkring 900 m hemifrån klockan 15 och är framme strax före 18.
De två första gör så redan i dag. I den klättrande är den längsta vägen 525 m.

**Inte prövat:** hur köpen påverkas i hela staden, och hur det ser ut. Jonet och Rohese Sparr står 0,7 m från varandra på gatan, vilket kan se trångt ut.

## Gamla sparningar

En sparning bär ett avtryck av sin stad. Skiljer det sig nekas den, med orden "the city has been rebuilt since this save was
made". Så blir det med alla sparningar från före bakningen. Koden som släppte in dem är borttagen (`EARLIER`, `stand_on_new_ground` och
deras prov). Kvar är hundarnas nya vägval: en hund vars väg är stängd går runt, i båda städerna.

## Ordning

Steg 1 till 7 är gjorda 2026-12-26 och står kvar för den andra bakningen.

**1. Koden.** Se "Vad som är öppet efter bakningen".

**2. Lås platserna.** De ska vara i develop. Därefter ändrar ingen ett hinder förrän steg 7 är klart.

**3. Exporten** (integr, i en låda, på grenen). Jämför den nya filen med den gamla: bara platsernas egna hinder får skilja.

**4. Den platta staden:** spara undan den gamla `navigation.json`, kör `bake_navigation.py`, `bake_places.py`, `bake_homes.py --doors` och
`nav_numbers.py GAMMAL_FIL`. **Inför ett nytt försök läggs båda städernas gamla `navigation.json` tillbaka.** Skripten läser dem, så det som ett
felaktigt försök flyttade blir annars kvar där.

**5. Den klättrande staden:** `bake_terrace_navigation.py`. Har marken, en mur eller en trappa ändrats görs steg 6–8 i README:n
först. The Hungry Ox står i `ROOMS`, så att ingen lägger en gata genom gästrummet.

**6. Efterräkning och tal:**

* jämförelserna under "Vad som ändrades" igen, och `tappade2.py` i båda städerna: ingen dörr får ha längre till en annan om marken däremellan är öppen
* de två avtrycken i `navigation_the_saves_of_both_cities_still_load` och det ena i
  `a_save_of_the_level_city_has_the_number_of_its_streets_and_names_no_city`. `avtryck.py` räknar ut dem ur filerna, se sist
* antalen i `THE_CROWD_KNOB.md`, och i proven: platser med eget hus och hur många som är längre bort än 20 m (7 065 och 26), hus med dörr som går upp
  (987, varav 930 för invånarna) och cellerna i varje rum (`ROOMS` i `street_surface/tests/city.rs`)
* gatornas slitage: `uv run --script scripts/gator/mask.py`

**7. Allt i en incheckning.** Nya nät med gamla nålar skickar folk till fel hus, upp till 900 m bort. Det hände 2026-07-28.

**8. Prövning** (integr): hela sviten, även de långsamma, alibits tre dygn med `--coherence` i båda städerna, räkningen av köp och
vagnmöten, `prova.sh`, och bilder där folk går genom de nya öppningarna.

**9. Folk in i rummen:** skrivet, till 49 ("Vem som går in i rummen"). Det behövde ingen ny bakning. De 28 i The Hungry Ox går in
av sig själva när nätet leder dit.

**10. Den andra bakningen** (beslut 2026-12-26). Den blir billig, för numren och platserna står kvar också då, men den nekar sparningarna en gång
till. Fyra saker går med. Vem som går in i de rum som redan är öppna står i "Vem som går in i rummen", och det kan göras före den här bakningen:

* **Bellfoot för folk,** ett eget steg i den: nya regler för dem som väntar ut regnet, för tre vägar in, bort med `WALLED` och två vägar i `WAYS`.
* **Maren's Green:** fiskhallen, rökerierna, magasinets port och det som står ute på torget (`vertikalitet/M9A_eel_green_maren.md`). Till dess
  går den som ska fram till någon rakt igenom dem. Hunden Pip har fått 14 m koppel och når inte husen (`vertical/t3c-pip`), men 38 av de 65 lösa
  sakerna står innanför det. När nätet känner dem går Pip runt. Provet där Pip följer den som bär sill går då genom ett fiskbord och får en annan väg.
* **Skinners' Court** (`vertikalitet/M7B_skinners_malt.md`).
* **Tanners' Slip** (`vertikalitet/M6B_tanners_alder.md`), när platsen är inne: tretton nya byggnader på fältet, som inte finns i planen. Till dess går
  den som ska fram till någon rakt igenom dem. **Hindren** ställs efter `build_city` och ska då med i exporten. **Dörrar och poster:** inga nya
  dörrar och inga nya personer. Husens dörrar är bara bilder. De tre garvarna och Cobb Hawser står kvar där de står. Garvarna kan få poster vid bänken i
  det öppna arbetsrummet och vid karen i skjulet, som båda går att gå in i.

Själva bakningen tar omkring en minut per stad och 1,2 GB minne, på en tråd.

## En andra bakning

Beslut av orkestratorn 2026-12-26: det som byggs till 49 väntar på en bakning till, tillsammans med Skinners' Court. Samma ordning som ovan. Här står vad som
ska med i den och vad som då ändras i koden.

### Maren's Green (maren)

Skrivet 2026-12-26. Byggs till 49 (`vertikalitet/M9A_eel_green_maren.md`). Mått i planen (X; Z), samma i båda städerna.

| Hinder | Var | I dag |
|---|---|---|
| Fiskhallen med lofterna | X −238 till −222, Z −241 till −231. Tredje loftet slutar vid Z −234,6 | bar mark, gångbar i nätet |
| Rökerierna | X −233,4 till −222, Z −231 till −221 | bar mark, gångbar |
| Sju rökställ, ett brädtak och 60 bord, korgar, lårar och tunnor | hela torget, i `assets/places/green.bin` | bara tre stolprader ur planen, utan kropp |
| Magasinets rum bakom porten | `named_moorings_3`, 19,9–28,1 m längs östra väggen, 8,4 m in | helt hus |

**Inget av det står i en väg, på en ståplats eller där någon säljer** (räknat på båda näten, provet `everybody_walks_and_stands_where_they_did`).
Den som lämnar vägen, till exempel för att gå fram till spelaren, kan däremot gå rakt genom husen tills nätet vet om dem. Hunden Pip får 14 m koppel
tills dess och når inte husen, men väl en del av borden och korgarna (`vertical/t3c-pip`, folk).

**Vid bakningen:**

* Raden för `named_moorings_3` i `CARVED` tas bort, annars förblir rummet stängt. Med den går `GONE`, fältet `by`, `green::OPEN`, `green::own` och raden om
  `carved::CARVED` i `green/tests.rs`.
* `green::stand` läggs till efter `build_city` och syns inte i exporten. Den måste in före, som `fronts::stand` på Cinder Row.
* **Golv.** Fiskhallens golv ligger 0,50 m över torget, med tre steg framför (X −231,8 till −228,4, Z −242 till −241). Magasinets golv är jämnt med torget,
  0,25 m över husets eget golv i den klättrande staden. Båda behöver en rad i `src/ground.rs`.
* **Platser att stå på:** i hallen vid eldarna (−230,6; −237,6) och (−224,0; −238,0), vid rensbordet (−226,1; −239,0), och i magasinet vid stegen
  (−242,0; −260,5) och innanför porten (−239,5; −261,7).

### Graven och städet (maren)

Skrivet 2026-12-26. Byggs till 49. De som ska stå där har sina punkter i `crates/cathedral-sim/src/round/at_work.rs` (folk).

| Hinder | Var (X; Z) | Närmaste punkt |
|---|---|---|
| Öppen grav på Saint Marens kyrkogård, 85 cm djup | −151,25 till −149,25; −287,85 till −287,15 | Ewart Fitch 0,52 m, Noll Fitch 0,63 m |
| Jordhögen med spaden | −151,06 till −149,35; −289,12 till −288,12 | Noll Fitch 1,1 m |
| Städet på sin stubbe i smedjan, det mittersta rummet i `omb_f0145` | omkring (−96,13; 148,07), en halv meter i fyrkant | Sven 0,93 m |

**Vid bakningen:** `maren::dig` och `fronts::set_down` läggs till efter `build_city` och syns inte i exporten. Gravens hinder flyttas till `street_solids`, och ordet
`later` i `assets/places/cinder_row.tsv` blir `shell` (`scripts/tally/glaziers.py`). `maren::dig` tas sedan bort, och `fronts::set_down` när inte heller någon annan gata har
rader som heter `later` (gränden under The Cut, sist i filen).

**Nio glasramar och kolhögar på Cinder Row** har flyttat sig sedan bakningen, högst 17 cm, när ramarna slutade gå genom varandra. `MOVED` i `carved.rs` ger
exporten de gamla hörnen. Listan töms före bakningen, annars skrivs de gamla platserna in igen.

### Innanför Wool Gate (maren)

Skrivet 2026-12-26. Byggs till 50 eller 51 (`vertikalitet/M10B_vastra_handelsgardar.md`). Alla heter `later` i `assets/places/wool_yards.tsv`, med eget mått för varje stad.

| Hinder | Var (X; Z) | Fritt till närmaste väg eller ståplats |
|---|---|---|
| Kvarnvingen på sina stöd, framför `omb_f0336` | −31,4 till −27,8; 299,8 till 302,5 | 1,40 m |
| Två kvarnstenar | −30,0 till −28,6; 303,2 till 305,2 | 1,71 m |
| Ullbryggan, stolpen med ringar och höhäcken, framför `omb_i0245` | −33,3 till −31,3; 319,7 till 326,1 | 1,14 m |
| Loftgångens fyra stolpar, framför `omb_f0230` | X −10,3 till −9,8; Z 304,3, 306,6, 308,6 och 310,9 | 0,35 m |
| Edes tre ställ och karet, vid väggen av `omb_f0231` | 1,4 till 11,4; 311,2 till 311,9 | 0,27 m |

**Vid bakningen:** `later` blir `thing` (`stops` i `scripts/tally/approach.py`), och `put` i `src/city/fronts/works.rs` tar dem då med i `build_city`.

### Mitt emot rökerierna (maren)

Skrivet 2026-12-29. Byggs till 51 (`vertikalitet/M9A_eel_green_maren.md`, steg 3). Alla heter `later` i `assets/places/green_stores.tsv`, med eget mått för varje stad.

| Hinder | Var (X; Z) | Höjd | Fritt till närmaste väg eller ståplats |
|---|---|---|---|
| Tre vedtravar längs `omb_f0020` | −241,1 till −239,3, −239,4 till −235,3 och −231,5 till −229,8; Z −208,9 till −208,3 | 1,8, 1,4 och 1,3 m | 0,25 m |
| Huggkubben, samma vägg | −234,7 till −234,1; −209,0 till −208,5 | 0,5 m, och yxan till 1,0 | 0,22 m |
| Två fat vid `omb_i0389` | −261,7 till −260,3; −229,6 till −228,5 | 0,8 och 0,7 m | 0,27 m |

**Vid bakningen:** som innanför Wool Gate. `baked=False` tas bort från `STORES` i `scripts/tally/streets.py`, och filen packas om.

### Skinners' Court och Malt Passage: hindren till den andra bakningen

Gården var öppen mark när näten bakades. Husen och bodarna står där nu, men i näten är omkring 4 940 rutor (300 m²) under dem
fortfarande gångbara. Ingen länk, vagnväg, post, invånarplats eller invånares regnplats ligger där (`skinners::tests`). Den som strosar fritt
mellan två punkter kan ändå gå genom en vägg tills näten är bakade igen.

Kropparna ligger i `assets/places/skinners.bin` och ställs av `skinners::spawn`, så exporten får med dem av sig själv. Talen är X och Z
i planen.

| Hinder | Var | Mått |
|---|---|---|
| Torkloftet | hörnet (121,2; 125,4), vridet 14° | 10 × 4,3 m. De främre 2,3 m är en öppen valvgång bakom fyra stenstolpar, stängd i båda ändar |
| Hörnhuset | X 114,8–121,2, Z 120,5–132,0 | 6,4 × 11,5 m |
| Tornet | X 118,4–122,6, Z 103,7–108,4 | 4,2 × 4,7 m |
| Gångens och trappavsatsens stolpar | X 118,7, 121,1 och 123,5, Z 114,7–117,1 | sex stycken, 0,3 m |
| Trappan | X 123,6–129,6, Z 114,6–116,3 | under steget går ingen in |
| Infartens två väggar | mellan gården och Malt Passage, 10 m djupa | 4,2 och 1,3 m tjocka, med 5,25 m öppning emellan |
| Spannmålsboden | X 147,35–157,4, Z 119,4–126,55 | 10,1 × 7,2 m. En av spelets gamla stolpar under mälteriet står inne i hörnet |
| Kölnan | X 151,2–156,4, Z 88,9–93,3 | 5,2 × 4,4 m, eldhålet mot norr, veden, säckarna och kornet bredvid |
| Mälteriets stolpar | sex vid Z 87 och 105, sex vid Z 114,6 och 119,9 | 0,5–0,6 m |
| Brädväggar och räcken | Z 114,6: X 148,4–153,2 och 158,0–162,8. Z 107–108: X 143,0–151,3 och 157,0–160,6 | 0,2 m tjocka |
| Löst: bänkar, fyra spännramar, kar, tunnor, korgar, säckar, korn | intill väggarna | högst 2,6 m |

* **Öppningar som folk ska få:** valvgången under loftet, gången under den täckta bron, infarten (öppen redan i dag) och den lagda
  vägen från Malt Passage till eldstaden, X 151,5–157 mellan räckena.
* **Trappan och loftgången** är bara för den som spelar. Inga noder läggs där uppe.
* **De namngivnas regnplatser** väljs i nätet, inom 6 m från (149; 104,5) under mälteriet. Till dess får omkring två av hundra sin plats i
  brädräcket vid Z 107. Bakningen rättar det, för platsen måste vara gångbar.
* **Efter den andra bakningen:** `skinners::tests::before_the_work` och `skinners::tests::stands_at` tas bort, och de två rader i
  `src/city/mod.rs` som anropar dem.
* Räknat, inte provat: hindren stänger in en enda gångbar ruta, 0,25 m bred, under loftet. Det är lika i båda städerna.

## The Hungry Ox och Draper's Reach: svar på deras önskemål

* **The Hungry Ox behöver inga egna noder.** Alla 29 sittplatser och nio provade punkter i rummet nås från gatunoderna i båda
  städerna, omkring 16 m som mest. Oftast står man drygt en halvmeter bakom sin plats. Längsta klivet är 1,7 m, till väggbänkens
  mitt. *Omräknat 2026-12-25: den första räkningen hade platserna två meter fel.*
* **Hallarna** har vägar i `WAYS`, i hall 1, 3, 5 och 6. I den platta staden blir det en stor genväg: där slutar en
  gata 2 m från nästa, och det var 420 m att gå runt hall 3. Den klättrande staden lagar sådana luckor i sin bakning.

## Den platta stadens luckor

På 64 ställen möts två gator utan länk: de ligger högst 12 m isär och ser varandra, men det är mer än 90 m att gå, ofta över 800. Den
klättrande staden har ett, på 101 m, för den lagar sina i bakningen. **Beslut 2026-12-26: de lagas inte i den här bakningen.** Det ändrar folks
vägar och tider i hela den platta staden, och då går det inte att se vad själva bakningen gör. Samma kod kan laga dem för sig efteråt.

## Prov som vaktar

| Prov | Vad det fångar |
|---|---|
| `the_cut_collides_exactly_the_riser_and_the_bollards` | Hindren i staden är inte de som näten bakades av |
| Skripten en gång till i en kopia av den bakade staden, före incheckningen (folk). Ersätter `bake_is_reproducible`, som skriver om filerna och inte får köras | Den platta stadens nät är inte vad skriptet gör |
| `bake_terrace_navigation.py --check` (folk). Den skriver inget, och `the_streets_are_what_the_tables_of_today_make` gör detsamma | Den klättrande stadens nät är inte vad skriptet gör |
| `every_baked_nav_pin_still_resolves_to_the_point_it_was_baked_against` | Hem, platser och skydd med gamla nummer |
| `the_door_you_see_is_the_door_you_walk_to` | Dörren i spelet och dörren i nätet är olika |
| `the_terraced_city_keeps_every_number_of_the_level_one` | De två städerna numrerar olika |
| `every_run_is_open_to_the_whole_team_in_both_cities` | Vagnarnas spår är stängda i nätet |
| `the_wagons_go_through_nothing_that_stands_in_the_streets` | En ny plats står i vagnarnas väg, även utan bakning |
| `nobody_has_their_place_in_the_way_of_the_wagons` | Någon får sin plats i vagnens väg |
| `navigation_the_saves_of_both_cities_still_load` | Avtrycket är nytt. Ska falla, och ändras med avsikt |

Omkring 50 provfiler läser näten. Platsernas ägare får de som faller, och inget krav sänks för att näten är nya.

## Vad som skulle stoppa bakningen

* Skripten en gång till på den bakade staden ger inte samma filer.
* Loggen nämner en väg som något stänger.
* En dörr byter vägg, ett hem blir utan dörr, eller en plats flyttar mer än 1 m utan beslut.
* Någon hinner inte till sin post i alibits tre dygn, eller blir stående.
* Köpen minskar med mer än någon procent, eller en vagn når inte fram i tid.

Skripten till jämförelserna ligger i `/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/t3c/09-baka-om` och `/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/t3c/14-natbak`:
`baka.sh` är hela bakningen, `avtryck.py` räknar avtrycken, `gangar.py` och `ronder.py` säger vem som går genom hallarna och när.

## Till den andra bakningen: gränden under The Cut (tally)

Skrivet 2026-12-26. Byggs till 49 (`vertikalitet/M7A_the_cut.md`). **Bara den klättrande staden:** i den platta finns ingen gränd, så exporten av hinder
och den platta stadens nät ändras inte. Allt står i `assets/places/cut_to_shambles.tsv`. Raderna heter `later` och ställs ut av `fronts::set_down`,
efter `build_city`, så de syns inte i exporten.

| Hinder | Var (X; Z) | Höjd |
|---|---|---|
| Bänk vid väggen till `omb_f0002` | −225,14 till −224,86; 150,90 till 152,18 | 0,5 m |
| Två tunnor och en balja vid `omb_f0001` | −225,13 till −224,49; 170,71 till 172,62 | 0,8 m |
| Två tunnor och en balja vid terrassmuren, mitt emot `omb_f0004` | −222,50 till −221,39; 128,96 till 130,29 | 0,8 m |
| Vedtrave vid terrassmuren, mitt emot `omb_f0005` | −221,89 till −221,38; 115,50 till 116,98 | 0,9 m |

**Inget av det står i en väg, på en ståplats eller för en dörr** (räknat på den klättrande stadens nät: minst 8 cm mer än regeln kräver till närmaste
gånglinje, som går längs husen vid bänken). Den som lämnar vägen kan gå rakt igenom dem tills nätet vet om dem.

**Vid bakningen:** ta bort `baked=False` för gatan i `scripts/tally/streets.py` och packa om, så blir ordet `thing` och `fronts::stand` ställer ut dem i
`build_city`. `fronts::set_down` kan tas bort först när inga rader heter `later` längre. `bake_terrace_navigation.py` läser den platta stadens hinder, och där finns de inte. `MOVED` räcker inte, för den flyttar bara det
som redan står där. Lägg till dem i `footprints()`, före `return made`, annars förblir golvet under dem gångbart:

```python
for line in (ROOT / "assets/places/cut_to_shambles.tsv").read_text().splitlines():
    word, _, _, _, _, *ring = line.split("\t")
    if word in ("thing", "later"):
        made.append([(float(x), float(z)) for x, z in zip(ring[::2], ring[1::2])])
```

## Till den andra bakningen: gränden på muren (wickmarket)

Skrivet 2026-12-26. Byggs till 50, eller 49 om det hinner (`vertikalitet/M5B_sodra_gardar.md`). **Båda städerna,** på samma ställen.

| Hinder, vid väggen mot gränden | Var (X; Z) | Höjd |
|---|---|---|
| Bänk, `omb_f0362` | −296,79 till −296,49; 64,67 till 65,96 | 0,5 m |
| Två baljor, `omb_f0362` | −297,12 till −296,52; 66,24 till 67,49 | 0,6 m |
| Vedtrave, `omb_f0362` | −297,07 till −296,54; 59,91 till 61,41 | 0,9 m |
| Två tunnor och en balja, `omb_f0363` | −297,28 till −296,64; 54,79 till 56,67 | 0,8 m |

**Inget av det står i en väg eller på en invånarplats** (räknat på näten till 47 och 48, båda städerna: minst 15 cm mer än regeln kräver).

**Vid bakningen:** raderna heter `later` i `assets/places/river_west_lane.tsv` och ställs ut av `fronts::set_down`, efter `build_city`, så de syns inte i
exporten. Gatan har `baked=False` i `scripts/tally/streets.py`. Ta bort den raden och packa om, så blir ordet `thing` och `fronts::stand` ställer ut dem i
`build_city`. Den klättrande stadens skript läser den platta stadens hinder, och där står de på samma ställen, så inget mer behövs.

**Lyfthusets stolpar behöver inget.** De står bara i den klättrande staden, på krönet av terrassmuren vid (−301,9; 77,2), där nätet redan är stängt.

## Till den andra bakningen: Maren's Slip (wickmarket)

Skrivet 2026-12-26. Byggs samtidigt som gränden på muren (`vertikalitet/M5B_sodra_gardar.md`). **Båda städerna,** på samma ställen.

| Hinder, vid väggen | Var (X; Z) | Höjd |
|---|---|---|
| Kärrans flak på ända, `omb_f0167` | −276,87 till −275,49; −334,75 till −333,48 | 2,5 m |
| Kärrhjul mot väggen, `omb_f0167` | −277,72 till −276,67; −335,44 till −334,62 | 1,1 m |
| Bänk, `omb_f0369` | −292,57 till −292,12; −325,52 till −324,21 | 0,5 m |
| Tunna, `omb_f0369` | −291,18 till −290,48; −335,81 till −335,11 | 0,8 m |

**Inget av det står i en väg eller på en invånarplats** (räknat på näten till 47 och 48, båda städerna: minst 4 cm mer än regeln kräver, vid flaket).

**Vid bakningen:** som för gränden på muren. Raderna heter `later` i `assets/places/reed_route.tsv`, och gatan har `baked=False` i `scripts/tally/streets.py`.

## Till den andra bakningen: gården bakom tullmagasinet och River Cartway (wickmarket)

Skrivet 2026-12-26 (`vertikalitet/M5B_sodra_gardar.md`). **Båda städerna,** på samma ställen.

| Hinder, vid väggen | Var (X; Z) | Höjd |
|---|---|---|
| Två tunnor under ett segel, `omb_f0361` | −283,42 till −281,62; 69,63 till 70,60 | 1,1 m |
| Bänk, `omb_f0085` | −311,18 till −309,88; −86,53 till −86,17 | 0,5 m |
| Pall med korg, `omb_i0177` | −292,33 till −291,82; −100,92 till −100,50 | 0,6 m |
| Tre bärkorgar, `omb_i0177` | −293,76 till −292,85; −100,90 till −100,36 | 0,7 m |
| Huggkubbe och korg, `omb_f0090` | −277,07 till −276,00; −85,14 till −84,52 | 0,9 m |
| Repslagarens hjul, `omb_f0087` | −274,16 till −272,91; −95,97 till −95,33 | 1,5 m |

**Inget av det står i en väg eller på en invånarplats** (räknat på näten i bygge 49, båda städerna: minst 12 cm mer än regeln kräver på gården och 62 cm på
River Cartway).

**Vid bakningen:** som för gränden på muren. Raderna heter `later` i `assets/places/bonded_yard.tsv` och `river_cartway.tsv`, och gatorna har `baked=False` i
`scripts/tally/streets.py`.

## Till den andra bakningen: portvägen innanför Stone Gate (tanners)

Skrivet 2026-12-26. Byggs till 50 (`vertikalitet/M10A_norra_portstrak.md`). Lika i båda städerna, bara höjden skiljer. Raderna heter `later` i
`assets/places/fabric_way.tsv` och ställs ut av `fronts::set_down`, efter `build_city`, så de syns inte i exporten.

| Hinder | Var (X; Z) | Höjd |
|---|---|---|
| Bänk vid väggen till `omb_f0066` | 321,77 till 323,07; 91,10 till 91,48 | 0,5 m |
| Två lårar vid `omb_f0069` | 294,35 till 295,45; 93,15 till 93,87 | 1,2 m |
| Huggna block vid `omb_f0070` | 284,10 till 284,79; 93,92 till 94,32 | 0,3 m |
| Balja vid `omb_f0071` | 276,66 till 277,15; 94,50 till 94,99 | 0,5 m |
| Virke vid `omb_f0071` | 275,05 till 276,58; 94,65 till 95,27 | 0,9 m |

Allt står på den norra sidan, där ingen har sin gånglinje längs väggen. Räknat på båda näten: varje linje och ståplats har minst 0,60 m mer fritt än provet
`what_stands_on_the_street_is_in_nobodys_way` kräver. Vagnen på Lantern Road med dem som leder hästen går 7 cm från blocken, och
längre från allt annat. Stöttorna under `omb_f0064` ligger inom 16 cm från väggen och är inget hinder.

**Vid bakningen** blir `later` till `thing`: `baked=False` tas bort från `PORT` i `scripts/tally/streets.py`, och gatan packas om.
