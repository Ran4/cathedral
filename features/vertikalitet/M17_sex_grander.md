Status: 2027-01-01 · **byggt och provkört i molnet, ritat i Blender och ur stadens färdiga former. Inte sett i spelet, inte mätt.** Ligger ovanpå bygge 58
(`ae17abf1`).

# M17 · De sista släta väggarna i sex gränder

Sex gränder mellan kvarteren hade hus utan front inom sex meter från gatan. Här får de våningar som skjuter ut, bodar, svalgångar och färg, och elva av husen får en
egen stor sak som hör ihop med den som bor där.

| Gata | Var | Väggar |
|---|---|---:|
| `maren_north_lane` | från Maren's Slip förbi dödgrävaren till muren i norr | 10 |
| `loft_lane` | från västra muren förbi Seven Lofts | 13 |
| `stone_west_spur` | från Fabric Way upp till Seven Lofts | 4 |
| `sluice_lane` | från Old Sluice ner till muren | 3 |
| `shambles_lane` | bakom Shambles | 4 |
| `west_cut_link` | från Fabric Way till The Cut. Filen fanns (M5B), fyra väggar är nya | 4 |

Det är 38 väggar på 38 hus. 32 av husen hade ingen front alls. Sex hade en på en annan vägg (`omb_f0233`, `f0235`, `f0242`, `f0243`, `f0244` och `f0349`), så att man såg en slät
baksida från gränden.

## Hus, vem, vad

Personerna, deras hem och deras vanor är **lästa** (`assets/world/homes.json`, `lore/characters`). Sakerna är **påhittade**.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0460` | Noll Fitch, 57, dödgrävare. Alla ska få ett namn och en klocka | **Gaveln är klädd med gamla gravbrädor,** med den runda änden nedåt. Överst sitter en ny, och den är tom |
| `omb_f0461` | Jos Rasp, 50, tar det arbete som finns. Nykomling, med torra skämt | **Ett lejon som är målat precis till hälften.** En krog beställde det som skylt och betalade halva. Huvudet har alltså färg, och bakdelen är bara ritad i kol på nya brädor |
| `omb_f0462` | Bertran Rook, 51, säsongsarbetare, säger lite och ser på händer | **Två snidade armar med upprullade blå ärmar bär upp våningen.** På vänster hand saknas en fingertopp |
| `omb_i0475` | Bertran Rusk, 63, bärare. Korgen är fodrad med randigt tyg | **Burspråket är hans bärkorg,** flätad, med randigt foder och bärremmar över takfoten |
| `omb_f0236` | Rohese Pell, 16, syr. Vänster arm är svag | **En trådrulle stor som en tunna,** med nålen kvar i den blå tråden. Korgen med sömnaden hänger i ett rep och en lika tung sten i ett annat, så att hon drar upp den med en hand |
| `omb_f0239` | Ingen bor här. Huset är en handel | **Tyg i alla färger mellan stolparna,** från rött till violett |
| `omb_f0247` | Lise Kern, 26, mäter tyg och har sot på knogarna | **En aln i rött och vitt så hög som huset,** och ett stycke tyg bredvid som är en hand för kort. Felet är märkt med rött |
| `omb_i0552` | Gile Thorn, 56, änkling, bär hudar | **En oxhud spänd i en ram av slanor** som står upp över takfoten |
| `omb_f0466` | Renn Rud, 27, arbetar vid ugnen och rullar ärmarna olika högt | **Svalgången har fyra rullgardiner i fyra färger,** alla olika högt uppdragna |
| `omb_f0468` | Krog vid Old Sluice. Ingen bor här | **Gäddan som växer var gång den berättas:** en målad träfisk längs hela fronten, skarvad två gånger |
| `omb_i0569` | Osanne Rasp, 16, syr. Har ont i en tand | **Burspråket är den svullna kinden,** med en duk knuten om och två öron av knuten på taket |

De andra husen har vanliga fronter ur gatornas verktyg: bod, balkar, burspråk, luckor, varor i bommen. Ingen av dem lovar ett yrke som ingen där har. `omb_f0242`, där Idonea
Pell säljer mat utan tillstånd, har med flit ingen skylt.

**Mot listan över samma idé två gånger:** närmast kommer gardinen av nötskal och det stora benet i bygge 57, och de står 430 och 530 m bort. Tyg på tork, korgar och skyltar finns på
andra gator också, men inget av det är gjort som här. Inga nya småsaker på bjälken under våningen. Här satt först ett
solur och ett hjul i rött och vitt. De är utbytta, för `omb_f0404` i öster (M5D) har ett solur och `omb_i0497` vid katedralen (M1E) ett hjul i samma färger.

## Hur det är gjort

* **Det egna:** `scripts/tally/sixlanes.py`. **Husen:** `SIXLANES` och sista raderna i `west_cut_link` i `scripts/tally/streets.py`. **Marken:** `scripts/tally/ground/`.
* **Tillägg i gemensamma skript:**
  * `flush` i `fronts.py` och `far.py`: ett lågt hus där gatan ligger en meter över golvet får brädgaveln på väggen, för under en utskjutande skulle ingen komma fram. Det gäller `omb_f0236`,
    `omb_f0338` och `omb_f0343`.
  * `lane.py` känner rullgardinerna.
  * `scripts/roofs/plan.py` ger inte längre en lägre takdel åt ett hus med front på båda gavlarna. Ingen sådan front fanns förut. Samma skript tar nu nio sekunder i stället för två och en
    halv minut (`city.py`), med samma tabell ut.
* De 99 andra raderna i `streets.STREETS` ger samma former som förut, och så gör de tio husen som fanns i `west_cut_link` (`prov/samma.py`).
* **Inga hinder.** Allt som sticker ut hänger minst 2,6 m över gatan eller ligger plant mot väggen. Gångvägarna bakas inte om.
* **Ingen ny materialsort, ingen ny textur, inget högre hus, ingen ny person.**
* **Enkel form** från 90 m från mitten av varje gata, med alla de elva sakerna.
* **Spak:** `CATHEDRAL_NO_FRONTS=maren_north_lane,loft_lane,stone_west_spur,sluice_lane,shambles_lane`. `west_cut_link` går att stänga av för sig, men då går även de tio gamla husen.
* **Färgen:** det enkla materialet rymmer högst 0,32 rött, 0,28 grönt och 0,24 blått. En ljusare färg blir mörkare i `sixlanes.plain` och behåller sin ton, annars drar guld åt grönt.
* **Packa om:** `blender --background --python scripts/tally/pack.py -- --fronts GATA`, och sedan `scripts/tally/feet.py GATA`.

## Räknat

| Gata | Trianglar nära | På håll |
|---|---:|---:|
| `maren_north_lane` | 27 171 | 1 424 |
| `loft_lane` | 23 468 | 1 427 |
| `west_cut_link`, alla fjorton väggarna | 24 178 | 1 354 |
| `stone_west_spur` | 16 032 | 415 |
| `shambles_lane` | 8 108 | 478 |
| `sluice_lane` | 6 696 | 354 |

Taken är 60 000 nära och 5 000 på håll för en gata.

Hela staden, räknad av spelets egna prov på samma kod, utan och med de fem nya filerna:

| Vad | Utan | Med | Tak |
|---|---:|---:|---:|
| Trianglar i bild från Wickmarket | 2 838 252 | 2 837 667 | 3 230 000 |
| Trianglar i bild från The Cut | 1 986 565 | 1 986 674 | 2 320 000 |
| Meshar | 4 305 | 4 395 | 5 000 |

Prov som körts i molnet på den slutliga koden: 95 om fronter, tak, ljus, svalgångar och trianglar, 304 om det som står på, hänger på eller går längs husen
(katter, råttor, skyltar, märken, lyktor, regn, gatsten med mera), 2 långsamma om gångytan och trängseln, och 30 om vagnarna vid loften: alla gröna. Ett prov, om mått på bilden på
vägtavlorna, gick inte att köra, för bilden bakas in i bygget och var inte hämtad hit. Den är inte ändrad. Resten av sviten är inte körd: den hör till hopslagningen. Efter att lejonet och trådrullen kom
dit är bara den första gruppen och räkningen av meshar körda igen (96, gröna).

## Kameror

Höjden är över gatan, så raderna går i båda städerna. Bäst ljus på lejonet är 09:30 till 12:00.

| Vad | `tp` |
|---|---|
| Gravbrädorna, `omb_f0460` | `tp -125.20 0.95 -304.11 49.6 29.8` |
| Lejonet, `omb_f0461` | `tp -121.09 0.95 -315.50 52.1 34.7` |
| Armarna, `omb_f0462` | `tp -115.52 0.95 -331.76 94.4 12.8` |
| Korgen, `omb_i0475` | `tp -120.20 0.95 -338.82 -39.2 17.3` |
| Trådrullen, `omb_f0236` | `tp 123.51 0.95 295.91 175.6 12.5` |
| Det färgade tyget, `omb_f0239` | `tp 160.71 0.95 285.72 3.5 32.4` |
| `loft_lane` mot väster | `tp 152.0 0.95 289.0 -65 8` |
| `loft_lane` mot öster | `tp 180.0 0.95 275.0 112 8` |
| Alnen, `omb_f0247` | `tp 306.44 0.95 146.77 22.3 29.8` |
| Oxhuden, `omb_i0552` | `tp 278.76 0.95 174.06 46.6 22.5` |
| Rullgardinerna, `omb_f0466` | `tp -187.03 0.95 -372.09 -68.0 31.9` |
| Gäddan, `omb_f0468` | `tp -201.87 0.95 -385.32 -68.8 18.7` |
| Den svullna kinden, `omb_i0569` | `tp -160.76 0.95 227.78 -161.7 23.3` |
| Brädgaveln på väggen, `omb_f0338` | `tp -56.90 0.95 293.72 165.4 3.8` |

## Vid hopslagningen

Tal som ska läggas ihop, här mot bygge 58:

| Var | 58 | Här |
|---|---:|---:|
| `STREETS` i `fronts.rs`, `RULES` i `fronts/tests.rs` | 52 | 57 |
| `gables` i `a_low_house_carries_out_its_gable_alone` | 52 | 59 |
| Låga hus i samma prov | 49 | 56 |
| Skyltar under fronter (`only_one_sign_hung_in_a_front`) | 13 | 14 |
| Svalgångar (`the_glass_is_in_the_frames`) | 11 | 14 |
| Ljus sent (`a_light_to_the_yard_does_not_count_over_the_cut`) | 173 | 188 |
| Hus med två fronter, i `every_front_hangs_on_its_house_and_is_no_higher` | | fem nya rader med 2, och `omb_f0244` har nu 3 |
| `west_cut_link` i `RULES` | `[6, 4]` hus | `[9, 5]` hus, och högre tal för rutor och trianglar |

Listorna i `a_street_can_be_left_out` och `a_front_has_the_colour_of_its_house` får fem rader var.

**`roofs.tsv` ska räknas om med `scripts/roofs/plan.py`, inte slås ihop, och först efter `git lfs pull -I "assets/places/*.bin"`.** Skriptet läser i packarna vilka hus som någon annan
bygger. Utan de riktiga filerna får de sex tyghallarna egna rader. Det hände i bygge 57: raderna låg i tabellen men spelet använder dem inte, och här är de borta igen.

## Kvar

1. Bilder ur spelet, dag, kväll och regn, i båda städerna.
2. Fartmätning tillsammans med bygge 59: högst 0,2 ms per plats, med spaken ovan.
