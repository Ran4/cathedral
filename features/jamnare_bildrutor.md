# Jämnare bildrutor: simuleringens tick och hacket i den klättrande staden

Status: punkt 1 till 3 är i develop. **Köpen var hacket, visat i spelet natten till 2026-12-25:** 4 till 5 bildrutor
per varv över 25 ms före rättningen och 0 efter. **Pumpens toppar över 12 ms är nästan borta i 45:** 40 bildrutor på fyra varv
blev 3, och pumpens medel gick från 2,05 till 1,17 ms (754). **I regn var rundan sju gånger dyrare** (766). Orsaken är funnen och
rättad till 46, inte byggd, se "Regnet". Hittad 2026-12-24 i integrs fartmätning `measure-1d-f2-36e`,
när figurernas nya kroppar mättes. Allt gäller spelet både med och utan dem.

## Hackets orsak

**Varje matköp kopierade hela världen två gånger**, med alla 1 500 personer och allt de bär, vet och minns.
Ett köp ska gå igenom helt eller inte alls, och därför gjordes det på en kopia som sedan bytte plats med
världen: en gång i `try_purchase` och en gång till i `World::market_sale`. En kund betjänas på 4,0 s.

* **Läst i loggarna:** hacken börjar klockan 12:08 i spelet och kommer sedan oftast med 4,0 s mellanrum i alla
  fyra varven. I 26 av de 27 hacken skickas också en ny ögonblicksbild av staden, som efter ett köp.
* **Räknat i cathedral-headless** (100 s, 1 000 extra invånare, Bellday): nio köp i den klättrande staden, det
  första 12:14, oftast med 4,05 s mellanrum. De nio stegen är de enda med kopior av världen, två i varje, och de
  tyngsta av 2 002: 244 000 minnestilldelningar mot som mest 42 000 i något annat. Efter rättningen är det noll
  kopior och 28 000 tilldelningar, som i varje steg med en ögonblicksbild, och hela staden är densamma.
* **Räknat i cathedral-headless, ett helt dygn** (den klättrande staden, 1 000 extra invånare, 72 000 steg):
  133 steg gjorde kopior av världen, 123 av dem två. Lagerpåfyllningen klockan 5 gjorde fjorton i samma steg,
  med 1 575 000 tilldelningar. Efter rättningen är det noll kopior och som mest 44 000 tilldelningar i ett
  steg. Staden är densamma hela dygnet, och allt annat i utskriften också.
* **Visat i spelet,** natten till 2026-12-25 (`measure-n1-hacket-klattrande`, leverans 739), den klättrande staden, samma
  manus, tre varv av varje. Bildrutor där pumpen tar över 25 ms: 5, 4 och 5 per varv före (`ba834f0`), med 4,0 till 4,1 s
  mellan köpen, och 0, 0 och 0 efter (`4c17b33`). På Wickmarket och The Cut har 38 till 43 0 till 2 på sex varv, mot 78 i 36g.
* **Prövat före natten:** en körning med rätt dag skulle ge köp inom en halv sekund från hacken i ett av varven. Det gjorde
  den inte:

  | Förutsagt | 44,7 | 51,0 | 55,0 | 59,0 | 63,0 | 67,0 | 71,1 |
  |---|---|---|---|---|---|---|---|
  | Köp | 43,75 | 49,95 | inget | 58,45 | 62,50 | 66,55 | 70,60 |

  Två saker sågs först efteråt och räknas därför inte som bevis. Tiderna var omräknade en sekund fel, för staden
  står still tills startbilden har tonat bort (`FADE_SECONDS` i `src/opening.rs`). Med det rättat ligger alla sex
  köpen inom 0,4 s från de sex hacken i ett annat av varven, `nya-med-2`, som inte heller har något vid 55.
* **Läst i koden:** samma kopia gjordes vid varuköp, färdigt arbete, hushållens avräkning, vagnarnas last och
  avtalens betalning, och vid lagerpåfyllningen klockan 5 en gång per stånd i samma bildruta.
* **Den platta staden är inte fri från det.** Under samma 100 s såldes ingenting där, varken på dag 0 eller dag 2,
  och då finns inga kopior. Men koden är densamma, så varje köp där borde ge samma hack.
* **Uteslutet:** gissningen om misslyckade vägsökningar. Hundarna, som vilar just 4 s efter en, är räknade mot
  de riktiga näten: de söker högst 1 100 rutor åt gången de första 90 sekunderna.

Nu läggs bara det som de inblandade bär undan, och läggs tillbaka om köpet faller (`World::all_or_nothing`).

## Topparna över 12 ms

Natten till 2026-12-25 hade 43 på sex varv **117 bildrutor där pumpen tog över 12 ms i den klättrande staden,** som mest 24,6,
och 11 i den platta, som mest 14,8. Proberna i `perf_frames.jsonl` säger att det är rundan i alla utom en:

| Vad som gör toppen | Klättrande | Platta | Rättat |
|---|---|---|---|
| Ett köp: rundan tar 13 till 21 ms i stället för 5 | 78 | 0 | ja |
| Jonet Ashe letar efter en väg ut | 0 | 10 | ja |
| En lång runda (8 till 9 ms) och en ny ögonblicksbild (4 ms) i samma bildruta | 37 | 0 | delvis |
| Annat | 2 | 1 | nej |

**1. Köpen, därför är den klättrande staden värre.** Efter varje köp gick spelet igenom allt som någon i staden bär, för att se att
inget hade förlorats (`World::assert_invariants`), och för varje sak frågade det alla 1 500 om deras fickor. Där säljs mat med
fyra sekunders mellanrum hela mätningen. I den platta säljs ingenting då, men ett köp där kostar lika mycket.

* **Mätt i cathedral-headless** (43, samma förmiddag, 1 000 extra): kontrollen körs 15 gånger på 15 köp och tar 8,3 till 23 ms,
  oftast 15. Den körningen gick med lägsta prioritet på en upptagen dator, så talen är i överkant. Köpen ligger på samma
  sekunder som topparna i spelet.
* **Samma kontroll kördes när någon hade smält en måltid,** 7 gånger på 100 s, 8 ms eller mer varje gång. Det ligger i delen
  `turns`, i båda städerna.
* **Rättat:** efter en affär ser spelet bara efter vad de inblandade bär. Hela staden kontrolleras när den byggs, när en
  sparning laddas, överallt där enhetsproven gör en affär, och i spelet på tre sällsynta ställen: vid lagerpåfyllningen klockan 5,
  när ett erbjudande förfaller och när någon lämnar över en sak på en fråga. Då frågas bara ägaren om fickorna.

**2. Jonet Ashe, i den platta staden.** Hen (`p0011`) börjar dagen på en gård vid (−250,5; −340,0), och ingen av de sexton närmaste
gatunoderna nås därifrån inom 30 m. Var tredje sekund eller så provade spelet 17 vägar som alla misslyckades, 19 534 rutor, hela
dagen. Tio av de elva topparna ligger på de sekunderna.

* **Rättat:** gatorna ändras aldrig, så svaret för en plats utan väg ut sparas (`NavData::dead_ends`).
* **Hen kommer loss.** Den sjuttonde noden går att nå, 21,7 m bort, så nu prövas de 32 närmaste. Hen säljer på torgen som
  hen ska, så den platta staden är inte densamma som förut. Prövat på all gångbar mark, var 1,5:e meter: 19 av 143 485 punkter
  i den platta får en väg de inte hade, i sex gårdar, och **ingen av 140 268 i den klättrande.** 307 punkter i den platta når
  ingen nod alls.

**3. Rundans vanliga 5 ms.** Räknat med stickprov på processortiden i cathedral-headless (613 prov i rundan): **det mesta är att
jämföra personernas id som text.** Staden ligger i kartor med id som nyckel, och varje uppslag jämför strängar som ligger på
var sin plats i minnet. `memcmp` ensam är 33 %.

* **Rättat i `ids.rs`:** ett id bär sina första åtta tecken som ett tal, och nästan inget id är längre. Ordningen, hashen, utskriften
  och sparningen är desamma som för texten, för staden går igenom sina kartor i den ordningen och slår sina tärningar med hashen.
* **Mätt i 45:** en runda tar oftast 3,4 ms, förut omkring 5. Det gäller alla delar av pumpen, inte bara rundan.
* **Kvar som är dyrt:** `optional_capacity` 17 % av rundan, `run_ladder` 14, `project` 12, `decay_needs` 12, `tick_intents` 9. Två av
  dem finns bara med extra invånare.

**4. Avståndstabellerna.** Första gången någon ska säga hur långt det är till en plats räknas en tabell över hela staden, 0,8 ms, och
ibland elva i samma steg. De sparas sedan. Det ligger i `turns` och ger sällan en topp över 12 ms. Inte rättat.

**Efter 1 till 3, mätt i spelet 2026-12-25** (`measure-45-spakar`, den klättrande staden, 1 000 extra, fyra varv på tre platser,
leverans 754): bildrutor över 12 ms från pumpen gick från 40 i 44 till 3 i 45. Räknas inte de tre första sekunderna efter varje
förflyttning är det en enda, 12,3 ms: en lång runda (8,2) och en ny ögonblicksbild (3,8) i samma bildruta. 45 och 44 är byggda på
olika sätt och mätta vid olika tider, men skillnaden är för stor för att bero på det.

## Regnet

**I regn tog en runda 20 till 26 ms i stället för 3,7, så länge det regnade** (766, Wickmarket, 1 000 extra). Det är inte nytt i 45.

**Orsaken:** den som är ute utan tak väljer skydd vid varje beslut, var annan till var sjätte sekund. Varje gång sökte spelet en väg
genom hela staden till alla 28 skydd, och räknade vilka av 1 500 som stod under vart och ett. Bara skydd inom 130 m kan väljas. Mer
än hälften har inget så nära och frågade därför om igen så länge det regnade.

| Räknat i cathedral-headless på 45, den klättrande staden, per steg | Torrt | Regn |
|---|---|---|
| Vägsökningar, de första 5 s | 4,5 | 152 |
| Noder som de öppnade | 12 800 | 323 000 |
| Vägsökningar, 5 till 60 s | 0,9 | 30 |
| Noder | 2 200 | 72 000 |

Stickprov på processortiden (494 i rundan, regn): valet av skydd är 87 %, varav sökningarna 51 och räkningen av folk 36.

**Rättat, till 46, inte byggt:**

* Sökningen ger upp när varje väg som är kvar är längre än 130 m (`NavData::route_nodes_within`). En person öppnar då 146 noder i
  stället för 54 000.
* Folk räknas bara under de tak som ligger inom räckhåll, oftast inget eller ett i stället för 28.
* En extra invånare räknar varje tak en gång, inte en gång för varje plats under det.

**Valet är detsamma.** Ett tak som hoppas över hade ändå fallit på avståndet. Räknat mot den gamla sökningen från 120 platser till
alla 28 skydd, i båda städernas nät.

**Prov:** `rain_costs_the_round_little_more_than_a_dry_day` räknar noder och folk per steg i regn mot torrt, med 1 000 extra.
`navigation_a_search_gives_up_at_its_limit_and_not_before` jämför de två sökningarna.

## Kvar

**Möjligt senare, behövs inte nu** (orkestratorns beslut 2026-12-25):

* **Ögonblicksbilden i bildrutan efter rundan,** som rörelsen redan görs. Det är bilden av staden som simuleringen skickar till
  det som ritas, inte en sparning. Den tog 4 ms i utvecklingsbygget. I release tar den omkring 2,6 ms, ungefär varannan sekund,
  och bildrutan blir inte längre av den (50, leverans 1022). Där är det rundan som är kvar av topparna.
* **Sparningen** är något annat. Spelet sparar bara med F6 eller i ett manus, aldrig av sig självt. Kopian av
  staden tas på huvudtråden. Den tog oftast 2,3 till 5 ms i utvecklingsbygget, då kontrollsumman över gatunätet räknades om varje gång
  (till och med 51). Med `CATHEDRAL_PERF` står den som `pump: saving` i `perf_frames.jsonl`. Den
  delas inte upp på flera bildrutor (orkestratorns beslut 2026-12-29), om den inte tar mer än 10 ms med 1 000 extra invånare.
* **Avståndstabellerna** i förväg i stället för första gången någon frågar. De gav de längsta `turns` i 45, 10,0 ms.
* **Full optimering av simuleringen** (`opt-level = 3`, incheckningen `50a33e7` på `vertical/t3c-jonet-och-opt`). Den är inte med
  i 45, så vinsten ovan är nådd utan den. Den ger alla program nya filnamn och kostar omkring 28 GB i byggytorna.

## Vad som händer

Medianen är bra, men bildrutorna är ojämna. Simuleringen tickar 20 gånger i sekunden, och hela ticken
görs på huvudtråden i en enda bildruta (`pump_local_engine` i `src/smart_actors/local_engine.rs`).
Vid 8,6 ms per bildruta är det var sjätte. Vid 60 Hz blir det var tredje.

I den klättrande staden finns dessutom ett hack på omkring 28 ms var fjärde till sjätte sekund.

## Siffror

Wickmarket kl. 12, 1 000 extra invånare, 1280 × 720, vsync av. Sex ostörda varv i den platta staden och
fyra i den klättrande. Fram till 33 s är inte med i bildrutorna, till 20 s inte i pumpens.

| | Platta | Klättrande |
|---|---|---|
| Median | 8,4–9,0 ms | 8,6–9,0 ms |
| 95:e percentilen | 11,9–13,6 ms | 12,7–13,2 ms |
| 99:e percentilen | 14,7–16,3 ms | 16,7–17,0 ms |
| Den tyngsta sjättedelen av bildrutorna, i snitt | 11,6–13,1 ms | 12,7–14,6 ms |
| Pumpen, snitt över alla bildrutor | 1,4–1,6 ms | 1,6–1,7 ms (två varv) |
| Pumpens värsta bildruta i varje femsekundersfönster | oftast 9–11 ms, som mest 24 | **27–37 ms** på torget |

* **Takten syns i bildtiderna.** En bildruta liknar den sjätte före sig (samband 0,31 till 0,48 i de sex
  platta varven) men inte de däremellan (oftast under 0,2).
* **I bildrutor över 20 ms är pumpen den största enskilda posten**, 7 till 9 ms i snitt.
* **Utan tick kostar pumpen ungefär 0,5 till 0,8 ms.** En vanlig tick bör då ligga kring 5 till 6 ms.
  Det är räknat ur snittet, inte mätt.

**Hacket i den klättrande staden:** pumpen tar 27 till 37 ms, oftast 28 till 30, och bildrutan blir 35 till
45 ms. Det börjar omkring 50 s in i alla fyra varven, ett par sekunder efter att spelaren flyttats till
(−17,4, 262). Där är det oftast omkring 6 s emellan, och efter flytten till (17, 273) 4,0 till 4,3 s. Under de
15 sekunderna före, vid (−17,4, 236), finns det inte. Alla varv följer samma manus, så det kan bero på
klockslaget lika gärna som på platsen. I den platta staden finns det inte alls.

## Förslag till ordning

1. **Hacket.** Skrivet, se ovan.
2. **Tid på delarna av en tick.** Skrivet. Med `CATHEDRAL_PERF` har varje del en egen prob (`pump: movement`,
   `law`, `rumours`, `round`, `turns`, `publishing`, `hand-over`, och `saving` när någon sparar), och `perf_frames.jsonl` har dem för varje
   bildruta. Tiden mellan två bildrutor delas i väntan på renderartråden, överlämningen och resten.
3. **Rörelsen och rundan i var sin bildruta.** Skrivet. Efter ett steg väntar rundan till nästa bildruta, när
   spelet ritar fler än 43 i sekunden. Räknat vid 116: förut 69 av 386 rundor i samma bildruta som ett steg,
   nu ingen, och lika många rundor.
4. **Räcker inte det:** flytta ticken från huvudtråden, eller dela rundans genomgångar av alla invånare på
   flera bildrutor. Det är ett större ingrepp. Simuleringen har ingen egen klocka, inga trådar och inga
   filer, vilket talar för det första.

## Klart när

* Ingen bildruta på Wickmarket i den klättrande staden får mer än 12 ms från pumpen efter de första 20 s.
* Den tyngsta sjättedelen av bildrutorna ligger högst 2 ms över medianen i den platta staden.
* Samma simulering som förut: `cathedral-headless --fake` ger samma utskrift för samma start, eller så står det
  i specen vad som ändrats och varför. **Ändrat med avsikt:** i spelet kommer rundan ibland en bildruta senare
  (punkt 3). `cathedral-headless` går i steg om 0,05 s och ska ge exakt samma stad.

Gränserna är ett förslag från den som mätte. Sätt om dem när delarna är kända.

## Så räknas det utan att ta tid

`cathedral-headless --watch-clock 0.0278 --press-time 2.1,2.6,14.9 --extra-ambient 1000 --weather clear --trace-work`
går igenom samma förmiddag som mätningens manus. Varje steg får en `[work]`-rad: kopior av världen, vägsökningar
och vad de öppnade, och minnestilldelningar. `[work-state]` är en summa av hela staden var tionde sekund. Är de
lika i två byggen spelar de samma stad.

## Så räknades det

`underlag/evidence/figurer/verkstad/toppar.py SESSION ...` ger median, percentiler och sambanden för ett varv
och säger om det stördes utifrån. Två varv i mätningen (`med-1`, `med-2`) gjorde det och är inte med ovan.
Pumpens värden står i spelets logg (`[engine pump]`, var femte sekund) och på `[spike]`-raderna i `logs.jsonl`.
