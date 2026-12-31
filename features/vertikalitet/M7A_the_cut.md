Status: 2026-12-31 · **Hela gatan är i develop,** ändarna sedan 51. I 54 rör sig alltid minst två av de extra invånarna på den, i snitt 3,2, mot ingen i 53. Kvar till 55: folk som står vid bodarna i mitten och söder, som är öppna men tomma.

# M7A · The Cut, resten av gatan

Facit är `lore/inspiration_images/places/the_cut/the_cut_001.png`. Den som står på gatan och ser längs den ska känna
igen den: en rak klyfta mellan utkragade korsvirkeshus på grova knän, lastarmar med hängande balar, markiser i låg höjd
och en bro av timmer högt över vagnarna. Bron och torget är klara i `M7A_tallage_tally_cut.md`. Marken är gators
(`M12_gator_och_puts.md`), med lera, hällar och hjulspår, och ändras inte.

## Vad som skiljer i dag

| | Loren | Spelet |
|---|---|---|
| Mellan husen | 12–14 m, och smalare uppåt | 23,4 m, lika brett uppåt. Halvtimmerhusen går ut 0,34 m per våning |
| Fasaderna | djupa utkragningar på knän, gavlar mot gatan, burspråk | släta väggar med tunna reglar |
| Över gatan | lastarmar, balar, två broar, markiser i rad | himmel |
| Bottenvåningen | valvportar, bodar, öppna luckor | sten med små fönster |

## Vad som inte får ändras

* **Husen blir inte högre.** Användaren har sagt nej till fler våningar och vill ha liv ovanför huvudet i stället
  (2026-07-18). Takfot och nock är husens egna. Klyftan får komma av bredden.
* **Noder, dörrar, ramper, vattentrappor, kantsten, luckor och invånarnas platser.** Gångfilerna går 0–0,3 m från många
  av fasaderna, så ingen stolpe får stå på banken. Allt nytt börjar 2,6 m över marken eller högre, eller är en list
  närmare väggen än 16 cm.
* **Långsikten.** Man ska se gatan i hela dess längd, och Tally Bridge i änden.
* Högst 0,2 ms mer per bildruta från någon plats på gatan.

## Två städer, två höjder

I den platta staden står alla hus på gatans höjd. **I den klättrande ligger de västra husen upp till 4,1 m
under gatan,** bakom en stödmur, och de östra 0,1 till 1,2 m över den vid Z 106 till 220. Samma front passar därför inte i båda. Varje front görs våning för våning, och spelet börjar utkragningen på
den lägsta våning som har 2,6 m fritt under sig. Knäna sitter under den våningen, i båda städerna.

## Var

**Först Z −173 till 0**, 170 m med 26 hus och gatans högsta, fyra våningar vid Z −135 till −88:

* västra sidan `omb_f0019` till `omb_f0006`, 14 hus med fasad på X −225,2
* östra sidan `omb_f0048` till `omb_f0037`, 12 hus med fasad på X −201,8

**Sedan Z 106 till 180**, `omb_f0005`–`0001` och `omb_f0036`–`0031`. De är lägre, en till tre våningar. Resten av gatan, mot
Old Sluice och Chain Bridge, får vänta. Den hör ihop med Maren's Green och Hungry Ox.

## Vad som byggs

1. **Fronterna.** En utkragad front på varje hus med två våningar eller fler: 1,0 till 2,4 m ut på synliga knän, i ek och
   putsade fack som på Tally Bridge, med gavel mot gatan där husets egen nock räcker till. Mellan överväggarna blir det
   18 till 20 m i stället för 23,4.
2. **Lastarmar.** Åtta till tio, 4 till 5 m ut, med balar, korgar och tunnor i nät. Lasten hänger minst 3,5 m över gatan,
   som lastarmarna i resten av staden.
3. **Markiser** av segelduk och grovt tyg i rad längs bodarna, med nederkanten minst 2,6 m över banken.
4. **Två broar av timmer** tvärs över, minst 5,5 m över gatan, där husen på båda sidor har tre våningar eller fler.
   Ungefärliga lägen är Z −118 och Z −50. I den klättrande staden är husen 4 m olika höga, så bron ligger rakt och
   möter fasaderna där den kommer.
5. **Bottenvåningen:** valv av huggen sten runt de portar som finns, bodluckor och lyktor, allt inom 16 cm från väggen.

## Vad som måste lämna plats

Markiser, balkonger, lastarmar, tvättlinor och skyltar sätts i dag ut av gemensamma byggare i `src/city/mod.rs`,
`spans/hoists.rs`, `laundry.rs` och `shop_signs.rs`. På de här 26 husen ska de stå över, så att inget hamnar dubbelt.
Fönster bakom en front muras igen som på magasinet (`tally::wall_up`). Då måste nattens ljus i fönstren följa med till
fronten. Väggarna är gators och behåller sin puts och smuts.

## Hur det görs

Formen görs i `scripts/tally` med samma verktyg som bron och packas i en egen fil. Spelet lyfter varje hus front till husets
golv och slår ihop dem till ett fåtal nät per 60 m gata. Bortom omkring 150 m räcker en enklare front. Budget: 110 000
trianglar för 26 hus.

## Prov

* Allt nytt under 2,6 m över marken är inom 16 cm från väggen, i båda städerna, mätt mot marken under varje front.
* Lasterna hänger minst 3,5 m över gatan och broarna minst 5,5 m.
* Ingen front, arm eller markis går in i en annan, i grannhuset eller i en trappa över gården.
* Varje fönster som lyser på natten finns på en vägg man ser.
* Regnet slutar på fronternas tak.
* De befintliga proven för gatan: `the_cut_*`, `every_cut_kerb_break_is_at_a_real_cut_facing_door`,
  `everybody_walks_upright_under_the_bridges_of_the_city` och `every_load_hangs_clear_of_the_street_under_it`.

## Ordning

1. Mät marken från Z −175 och norrut i den klättrande staden, och pröva en front i tre bredder.
2. Förhandsbild från (−213,5; −165) mot bron, bredvid loren, i båda städernas höjder.
3. Fronterna i spelet, med prov och leverans.
4. Lastarmar, markiser och broar.
5. Z 106 till 180.

## Beslut efter första granskningen, 2026-12-24

**Spelet i dag, räknat:** 13 av de 26 husen kragar redan ut runt om, med tak på den översta ringen. 91 av 101 fönster mot gatan
hamnar bakom en front. Fyra balkonger (`f0011` två, `f0017`, `f0037`), en markis (`f0018`) och en skylt (`f0010`) sitter i vägen.
Lastarmar, tvättlinor, katter, fåglar, lyktor och skorstenar träffar inget av husen på gatusidan.

1. **Husen med front får inga egna utkragningar.** Då är taket det som formen räknar med, och aldrig högre än i dag.
2. **En modul, `src/city/cut_fronts.rs`,** svarar på tre frågor: bär huset en front, vilken vägg är gatans, och vilka fönster är täckta.
   Utkragningar, halmtak, skyltar, markiser, balkonger, fönster och regnkarta frågar den.
3. **Marken är terräng och bank.** `cut_ground.json` saknade banken på 0,25 m i den klättrande staden. Provet i Rust mäter mot
   stadens egna höjder och inte mot filen.
4. **Broarna hålls 5,5 m över körbanan och 5,0 m över bankerna,** med en dörr i var ände och 1,9 m fritt över däcket. Båda
   hamnar mellan hus med fyra våningar, Z −124 till −95. Går det inte blir det en bro.
5. **Det som följer huset lyfts med huset, det som står vid marken lyfts med marken.** Portar och bodar blir egna stycken.
6. **Grannars tak får inte gå genom varandra.** Varje sida får sitt eget utsprång.
7. **Fönstren lyser på natten.** Frontens fönster skrivs i filen och byggs med stadens eget fönster, så att ljusen följer med.

**I bilden, i den här ordningen:** ljusare stolpar (skuggan mäts en bit in från ändarna), mörk botten bakom bräder och bjälkar,
utkragning på olika höjd med grova knän på de höga husen, breda hus som två smala, lastarmar mot himlen på båda sidor,
grå markiser mitt över bodarna, och färre luckor och kryss.

## Som det blev, 2026-12-24

* **Fronterna** står i `src/city/fronts.rs` och formen i `scripts/tally/fronts.py` med tabellen i `streets.py`, som också har gatorna i öster: 26 hus, 105 540 trianglar och 34 nät per stad.
* **En timmerbro i stället för två,** vid Z −119. Bara tre hus i väster har fyra våningar. Vid Z −48 håller en grov bjälke isär
  två hus.
* **Tretton lastarmar.** De sju i väster, som är den låga sidan i den klättrande staden, reser sig 2,6 m och bär mer av höjden.
  Där hänger också åtta av de tio målade skyltarna.
* **Huset längst fram i lorens utsnitt,** `f0047`, har flagnad puts och två luckor på gaveln åt söder.
* **Lyktor är inte med.** Ljuset på kvällen kommer ur fönstren.
* **Ljus på varje våning, till bygge 44.** I 43 lyste bara den lägsta raden, och den ser man från sidan när man går längs
  gatan. Nu har varje våning i en front ett starkt ljus där någon bor. Där tre gavlar i rad skulle vara mörka mot gatan
  sitter någon uppe och räknar i det huset, och går hem vid klockan 21 (`window_candles.rs`, `clerks`). Ett brett hus har
  två gavlar och ser ut som två. I spelets vanliga läge lyser 16 av de 26 husen, med 1 000 extra 20 (bygge 45).
* **Stenlisten under putsen slutar vid portar och bodar,** på alla sex putsade hus som har sådana (`fronts::stops`).
* **Ingen front har kollision.** Under 2,6 m är allt inom 16 cm från väggen. Den som flyger kan alltså flyga igenom dem.
* **Markiserna stoppar inte regnet,** det gör bara taken och brons däck.

Det som går att gå vidare med: Z 106 till 180, lyktor vid bodarna, och varor och folk under markiserna.

## Z 106 till 180, plan 2026-12-26

**Läge:** gren `vertical/t10-cut-norr` ovanpå `vertical/t0-47`. Tabellen heter `cut_to_shambles` i `scripts/tally/streets.py`.
Förhandsbilden (847) fick ja 2026-12-26, och spelkoden är skriven till bygge 49. **Inte byggd, inte sedd i spelet, farten inte mätt.**

**Husen är lägre än längre ned på gatan,** och tre av elva har bara en våning:

| Väster (X −225,2) | Våningar | Golv under gatan, klättrande stad | Öster (X −201,8) | Våningar |
|---|---|---|---|---|
| `omb_f0005` bostad | 3 | 1,3–2,2 m | `omb_f0036` handel | 3 |
| `omb_f0004` bostad | 2 | 2,0–2,4 m | `omb_f0035` verkstad | 3 |
| `omb_f0003` handel | 1 | 2,5–2,9 m | `omb_f0034` lager | 1 |
| `omb_f0002` handel | 2 | 3,1–3,5 m | `omb_f0033` handel | 1 |
| `omb_f0001` lager | 3 | 3,9–4,3 m | `omb_f0032` handel | 2 |
| | | | `omb_f0031` handel | 2 |

**I den klättrande staden står de västra husen i en egen gränd** 4 till 6 m bred, bakom gatans räcke. Den som går på gatan ser
rakt in i deras övervåningar. Fronterna bärs ut över gränden och når aldrig räcket. Lastarmarna når ut till det, och lasten
hänger 3,5 m över gatan, inte över gränden.

**Så byggs den:**

1. **Samma form och regler som de östra gatorna:** högst 2,3 m ut, inget lägre än 2,6 m längre ut än 16 cm, inga lika grannar,
   samma fronter i båda städerna, egen spak och en enkel form på håll.
2. **Ensvåningshusen bär ut sin gavel.** De blir inte högre: takfot och nock är husets egna. Gaveln går 1 till 2 m ut på bjälkar
   och är klädd med grå bräder, med ett fönster, eller en stängd lucka under lastarmen. Utan dem blir det ett hål på 25 m i
   östra raden.
3. **Sju lastarmar.** Repslagarbanan ligger strax bakom de östra husen (`ropewalk_cut` i `lore/places/01_spatial_index.md`),
   så två av armarna bär repringar.
4. **En grov bjälke** tvärs över vid Z 123, mellan `f0005` och `f0035`. Ingen timmerbro här: den skulle skymma Tally Bridge
   för den som kommer från Shambles.
5. **Balkongen på `f0031` och markisen på `f0003`** ersätts av fronten, som på resten av gatan.

6. **Gränden är bebodd, bara i den klättrande staden** (`scripts/tally/yard.py`): en bänk vid `f0002`, fyra tunnor, två baljor och en
   vedtrave intill väggarna, och två tvättlinor under utkragningarna på `f0004` och `f0001`. Tvätten hänger minst 2,6 m över gränden.
   Tunnorna, bänken och veden stoppar en kropp men står inte i någons väg. Nätet känner dem först efter den andra bakningen
   (`../gangvagarna_bakas_om.md`).

**Räknat:** 31 228 trianglar i den platta staden och 33 967 i den klättrande, 1 923 på håll. De östra gatorna har 51 000 till 59 000 och
kostar 0,16 till 0,19 ms.

**I spelkoden:**

* En rad i `STREETS` i `src/city/fronts.rs`. Spaken är `CATHEDRAL_NO_FRONTS=cut_to_shambles`.
* `fronts::depth` räknar gaveln på ett hus utan övervåning från takfoten och inte från marken. I dag frågar ingen om sådana hus: tvätten och
  lastarmarna hoppar över hus med färre än två våningar.
* Väggen på ett sådant hus är hel. Bara en front med våningar gör hål i den.
* Prov: `a_low_house_carries_out_its_gable_alone` och `the_lane_has_its_things_where_there_is_a_lane`, och gatans tal i `RULES` och i
  `window_candles/tests.rs`.
