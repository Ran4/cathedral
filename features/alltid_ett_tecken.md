Status: förslag från 2026-12-30, väntar tills användaren säger till. Inget är byggt. Görs tidigast efter bygge 53.

# Den man talar till ger alltid ett tecken

I slutprovet av rösterna 2026-12-30 sa spelaren en mening till Renna Tapster, med blicken på henne. Hon fick sin tur direkt, men
språkmodellen svarade `wait {}`, och efter det följer ingen ny tur. Hon svarade av en slump 45 s senare. Då hade hon gått 17,8 m bort
och hördes knappt.

Det berodde på tre saker: taligenkänningen hörde "men" i stället för "then", meningen var ingen fråga, och prompten säger bara
tydligt att man ska svara på *frågor*.

| Tilltalet var | Fick en tur | Svarade i den | Teg |
|---|---:|---:|---:|
| Tydligt: namn, blick eller pågående samtal | 33 | 32 | 1 |
| Bara närmast, utan annat tecken | 11 | 7 | 4 |

Slutprovet och fyra av användarens spel i december 2026. 26 av de 33 är testfrågor med namn först, så siffran är osäker.

## Förslag

1. **Prompten:** den som spelaren tydligt vänder sig till ger alltid ett tecken i samma tur, några ord eller en gest, också när
   det inte är en fråga. Är det oklart ställer hen en kort motfråga. Kostar inga fler anrop.
2. **Ett skyddsnät:** ger turen inget som syns eller hörs får personen **en** tur till, med en rad om att spelaren väntar på svar.
   Högst en gång per tilltal. Svaret kommer då efter omkring 4–5 s, räknat och inte mätt.
   * Turen avgörs i `crates/cathedral-sim/src/scheduler.rs`, där `wait` i dag bara hoppas över. Hur tydligt tilltalet var finns i
     `conversation.rs` (`AddressEvidence`) och måste följa med dit.
3. **Bara vid tydligt tilltal.** Annars svarar främlingar på allt som mikrofonen hör i rummet.

## Klart när

* en uppmaning, en kommentar och en felhörd mening får ett tecken inom 5 s från den som spelaren tittar på,
* den som bara står närmast får fortfarande tiga,
* de låsta promptproven är gjorda om och sviten är grön.
