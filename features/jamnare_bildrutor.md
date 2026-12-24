# Jämnare bildrutor: simuleringens tick och hacket i den klättrande staden

Status: inte påbörjad. Hittad 2026-12-24 i integrs fartmätning `measure-1d-f2-36e`, när figurernas
nya kroppar mättes. Allt nedan gäller spelet både med och utan dem.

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

1. **Hacket först.** Det är det enda här som säkert tappar bildrutor vid 60 Hz. Sök efter något som kommer
   tillbaka efter 4 till 6 s och är dyrt bara i den klättrande staden. En gissning att börja med är någon som
   om och om igen söker en väg som inte finns, för en sådan sökning går igenom hela gångnätet, och
   `LADDER_DECISION_MAX_SECONDS` är 6. Det är inte prövat.
2. **Ta tid på delarna av en tick:** rörelsen (`tick_movement`), rundan (`round::tick`), lagen, ryktena och
   scenen. I dag finns bara summan. Dela också upp steget "between frames" i `src/perf/stages.rs` i väntan på
   renderartråden och själva överlämningen. Utan det går det inte att säga vilken tråd som bromsar.
3. **Låt inte rörelsen och rundan hamna i samma bildruta.** Båda går 20 gånger i sekunden men på var sin klocka
   (`movement_now` och `next_round_tick_at`), så ibland sammanfaller de och ibland inte.
4. **Räcker inte det:** flytta ticken från huvudtråden, eller dela rundans genomgångar av alla invånare på
   flera bildrutor. Det är ett större ingrepp. Simuleringen har ingen egen klocka, inga trådar och inga
   filer, vilket talar för det första.

## Klart när

* Ingen bildruta på Wickmarket i den klättrande staden får mer än 12 ms från pumpen efter de första 20 s.
* Den tyngsta sjättedelen av bildrutorna ligger högst 2 ms över medianen i den platta staden.
* Samma simulering som förut: `cathedral-headless --fake` ger samma utskrift för samma start, eller så står det
  i specen vad som ändrats och varför.

Gränserna är ett förslag från den som mätte. Sätt om dem när delarna är kända.

## Så räknades det

`underlag/evidence/figurer/verkstad/toppar.py SESSION ...` ger median, percentiler och sambanden för ett varv
och säger om det stördes utifrån. Två varv i mätningen (`med-1`, `med-2`) gjorde det och är inte med ovan.
Pumpens värden står i spelets logg (`[engine pump]`, var femte sekund) och på `[spike]`-raderna i `logs.jsonl`.
