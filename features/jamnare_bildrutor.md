# Jämnare bildrutor: simuleringens tick och hacket i den klättrande staden

Status: pågår. Punkt 1 till 3 är skrivna 2026-12-24 men inte provade i spelet. Att rättningen av hacket ger
samma stad är visat i cathedral-headless. **Att det var köpen som var hacket i mätningen är inte visat:** en
förutsägelse om det höll inte, och natten till 2026-12-25 avgör. Hittad samma dag i integrs fartmätning
`measure-1d-f2-36e`, när figurernas nya kroppar mättes. Allt gäller spelet både med och utan dem.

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
* **Prövat, men inte visat:** att just köpen är hacken i mätningen. Den körningen var på dag 0, mätningen på
  dag 2 med ärendet i sten. En körning med rätt dag skulle ge köp inom en halv sekund från hacken i ett av
  varven. Det gjorde den inte:

  | Förutsagt | 44,7 | 51,0 | 55,0 | 59,0 | 63,0 | 67,0 | 71,1 |
  |---|---|---|---|---|---|---|---|
  | Köp | 43,75 | 49,95 | inget | 58,45 | 62,50 | 66,55 | 70,60 |

  Två saker sågs först efteråt och räknas därför inte som bevis. Tiderna var omräknade en sekund fel, för staden
  står still tills startbilden har tonat bort (`FADE_SECONDS` i `src/opening.rs`). Med det rättat ligger alla sex
  köpen inom 0,4 s från de sex hacken i ett annat av varven, `nya-med-2`, som inte heller har något vid 55.
* **Avgörs i natt, i spelet,** med samma manus före (`ba834f0`) och efter (`4c17b33`). Visat om hacken på över
  25 ms finns i den klättrande staden före och är borta efter. Finns de kvar är orsaken en annan.
* **Läst i koden:** samma kopia gjordes vid varuköp, färdigt arbete, hushållens avräkning, vagnarnas last och
  avtalens betalning, och vid lagerpåfyllningen klockan 5 en gång per stånd i samma bildruta.
* **Den platta staden är inte fri från det.** Under samma 100 s såldes ingenting där, varken på dag 0 eller dag 2,
  och då finns inga kopior. Men koden är densamma, så varje köp där borde ge samma hack.
* **Uteslutet:** gissningen om misslyckade vägsökningar. Hundarna, som vilar just 4 s efter en, är räknade mot
  de riktiga näten: de söker högst 1 100 rutor åt gången de första 90 sekunderna.

Nu läggs bara det som de inblandade bär undan, och läggs tillbaka om köpet faller (`World::all_or_nothing`).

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
   `law`, `rumours`, `round`, `turns`, `publishing`, `hand-over`), och `perf_frames.jsonl` har dem för varje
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
