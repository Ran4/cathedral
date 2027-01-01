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
| Klättrande staden, mitt på dagen, 1 000 extra | 3,53 | 1,24 |
| Platta staden, mitt på dagen, 1 000 extra | 3,45 | 1,17 |
| Klättrande staden, kväll, 1 000 extra | 3,20 | 0,99 |
| Klättrande staden, mitt på dagen, inga extra | 0,95 | 0,43 |

**Som i spelet,** 116 steg i sekunden i den klättrande staden, 1 000 extra, 25 s. De flesta stegen ligger mellan två rundor, så
medianen är vad simuleringen kostar i en vanlig bildruta, och 95 % vad den kostar i en med en runda:

| ms | Medel | Median | 95 % | 99 % | Längsta rundan |
|---|---|---|---|---|---|
| Före | 0,70 | 0,11 | 2,90 | 6,23 | 13,4 |
| Efter | 0,26 | 0,05 | 0,79 | 2,69 | 7,5 |
| Före, inga extra | 0,25 | 0,05 | 0,54 | 3,37 | 10,8 |
| Efter, inga extra | 0,12 | 0,03 | 0,20 | 1,88 | 6,8 |

Det allra första steget är längst, 38 ms förut och 25 nu. Det görs innan den mörka bilden vid starten tonar bort (läst i koden).
När spelaren sover lever spelet natten så fort det hinner, så den bör också gå fortare. Det är inte prövat.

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
  snabbspolning, och samtal med den låtsade språkmodellen. Allt som skrivs ut är lika, tecken för tecken, utom räknarna för hur
  mycket arbete som gjordes: 74 884 steg, en kontrollsumma över allt som spelet får veta, och 372 över allt som en sparning innehåller.
* **Ett helt dygn i varje stad** med 400 extra och nattens eftertanke är lika på samma sätt, 72 000 steg och 360 kontrollsummor var.
* **Ihop med spelmännens gren** (`cf01173c`, med rättningen av platserna under tak i regn) är samma 24 körningar lika med och utan
  det här. Staden där är en annan än i develop, så den är jämförd med sig själv.
* Samma program två gånger ger samma kontrollsummor, så jämförelsen säger något.
* **Prov:** `whoever_is_passed_over_would_have_done_nothing` låter två städer gå sida vid sida, en där alla tas ut och en där de som
  vilar hoppas över. `it_answers_as_a_btree_map_does`, `a_walk_is_open_just_where_the_sorted_crossings_say_so` och
  `the_rows_give_every_bit_that_a_heap_gives` jämför det nya med det gamla sättet.
* **En sparning från develop** (`e31abc24`, skriven av `cathedral-headless`, en per stad) går att ladda och går vidare likadant,
  2 160 steg i varje. Ingen sparning ur spelet självt är prövad.
* Simuleringens prov: 2 501 vardagsprov och 73 långsamma, inga fel. Spelet och dess prov går att bygga, men spelets egna prov är inte
  körda, för de behöver bilderna och formerna ur LFS.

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
* De längsta rundorna tar nu 4 till 8 ms. Då ger sig flera av i samma runda, och att sprida ut dem skulle ändra när folk går.
* Tabellerna över avstånd räknas fortfarande första gången någon frågar, 0,5 ms var.
