# Snabbare simulering, med samma stad

Status: 2027-01-01 · **Klar i molnet, inte mätt i spelet.** Skötsel från orkestratorns lista (arbete 10), ovanpå develop
(`e31abc24`). Den bygger vidare på [jamnare_bildrutor.md](jamnare_bildrutor.md).

Simuleringen av stadens folk tar omkring en tredjedel av tiden mot förut med 1 000 extra invånare, och mindre än hälften utan
dem. Ingen gör något annat än förut, i någon av städerna.

## Tiderna

Mätt med `cathedral-headless` i molnet (fyra kärnor, release), dag 2, klart väder. Spelet på datorn är byggt på ett annat sätt och
har ett grafikkort att vänta på, så räkna inte om talen till bildrutor.

**Ett steg av staden** (0,05 s, allt som görs i det), medel i ms, medianen av tre körningar:

| | Före | Efter |
|---|---|---|
| Klättrande staden, mitt på dagen, 1 000 extra | @A1 | @A2 |
| Platta staden, mitt på dagen, 1 000 extra | @B1 | @B2 |
| Klättrande staden, kväll, 1 000 extra | @C1 | @C2 |
| Klättrande staden, mitt på dagen, inga extra | @D1 | @D2 |

**Som i spelet,** 116 steg i sekunden i den klättrande staden, 1 000 extra, 25 s. De flesta stegen ligger mellan två rundor, så
medianen är vad simuleringen kostar i en vanlig bildruta, och 95 % vad den kostar i en med en runda:

| ms | Medel | Median | 95 % | 99 % | Längsta efter det första |
|---|---|---|---|---|---|
| Före | @E |
| Efter | @F |

Det första steget är längst (@G ms) och görs bakom den mörka bilden när spelet börjar.

## Vad som tog tiden

Stickprov på processortiden: rundan (`round::tick`) var 83 % av ett steg, och de extra invånarnas del av den 47. I de långa
stegen var det nästan bara vägsökning.

1. **Att slå upp personer.** En runda frågar efter någon tiotusentals gånger, och varje fråga letade sig ned genom ett träd.
   Nu ligger personerna i en rad i ordning efter id, med en liten tabell som säger var (`ById`, `by_id.rs`). Den går igenom i
   samma ordning som trädet, skrivs ut och sparas likadant. Ett id delar också sin text med sina kopior (`ids.rs`). **Det gav
   mest, omkring 40 %.**
2. **De som bara står.** Nästan alla extra invånare står vid sitt hus i nästan varje runda. Rundan tog ändå ut var och en, frågade
   allt och lade tillbaka dem. Nu frågas först om det finns något att göra (`is_at_rest` i `round/residents.rs`). När de går upp
   och lägger sig räknas en gång om dygnet, och under vilket tak de står bara för den som är i närheten av ett. **Från 2,2 till
   1,4 ms.**
3. **Vägsökningen,** som gör de långa stegen. Om en sträcka är fri räknas utan att skriva upp och sortera var den korsar
   rutorna. En sökning bland husen torkar inte rent 60 000 rutor först. Tabellerna över hur långt det är från en plats till alla
   andra räknas utan sorterad kö.

## Att staden är densamma

* **24 körningar före och efter, 12 i varje stad:** start vid alla sju dygnets tider med 1 000 extra invånare, regn, ingen extra,
  snabbspolning, och samtal med den låtsade språkmodellen. Allt som skrivs ut är lika, tecken för tecken: 74 884 steg med en
  kontrollsumma över allt som spelet får veta, och 372 kontrollsummor över allt som en sparning innehåller.
* **Ett helt dygn i varje stad** med 400 extra och nattens eftertanke: @H
* Samma program två gånger ger samma kontrollsummor, så jämförelsen säger något.
* **Prov:** `whoever_is_passed_over_would_have_done_nothing` låter två städer gå sida vid sida, en där alla tas ut och en där de som
  vilar hoppas över. `it_answers_as_a_btree_map_does`, `a_walk_is_open_just_where_the_sorted_crossings_say_so` och
  `the_rows_give_every_bit_that_a_heap_gives` jämför det nya med det gamla sättet.
* Sparningar har samma form, så de som finns går att ladda.

## Att tänka på

* **Nytt i `residents::tick` ska också in i `is_at_rest`,** annars hoppas den över som borde göra det nya. Provet ovan ser en del av det.
* `ById` är dyr att lägga in nya i, för alla efter flyttas. `Residents::people` är därför kvar som träd: där tas varje person ut
  och läggs tillbaka.

## Att mäta själv

`cathedral-headless --fake --watch-clock 0.007 --frame-rate 116 --extra-ambient 1000` skriver `[cost]`-rader: medel, median, 95 och 99 %
för varje del av ett steg, och de tolv längsta stegen. `--trace-work` skriver nu också `told`, kontrollsumman över allt som spelet har
fått veta sedan start: är den lika före och efter en ändring ser ingen någon skillnad.

## Kvar

* **Mätning i spelet,** med nästa gemensamma natt.
* De längsta stegen är nu @I ms, och det är flera som ger sig av i samma runda. Att sprida ut dem skulle ändra när folk går.
* Tabellerna över avstånd räknas fortfarande första gången någon frågar, 0,5 ms var.
