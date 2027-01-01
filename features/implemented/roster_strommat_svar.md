Status: klar 2027-01-01, byggd ovanpå bygge 58, på ett annat sätt än det som föreslogs. Rösten börjar inte medan svaret skrivs, för
det sparar bara 0,1 s. I stället skriver modellen svaret utan att tänka först, vilket sparar omkring 1 s. Mätt mot den riktiga modellen från
molnet. Inte hört i spelet.

# Kortare väntan på svaren

Förslaget (2026-12-30) var att skicka texten till ElevenLabs bit för bit, så att rösten börjar medan språkmodellen skriver. Först skulle
det mätas hur länge modellen väntar före sitt första ord och hur länge den sedan skriver.

## Vad mätningen visade

`scripts/first_word.py` skickar 30 riktiga prompter (de tjugo scenerna i `evaluate_conversation_continuity.py` och tio vanliga frågor) och
antecknar när varje bit av svaret kom. Tre gånger per prompt och modell, 360 svar, inga fel. Median i sekunder:

| | första ordet | första meningen hel | hela svaret | sparat om rösten börjar efter första meningen |
|---|---|---|---|---|
| gpt-6-luna | 1,61 | 1,83 | 1,90 | 0,08 |
| gpt-5.6-luna | 1,64 | 1,78 | 1,96 | 0,12 |
| gpt-6-luna utan betänketid | 0,67 | 0,82 | **0,93** | 0,10 |
| gpt-5.6-luna utan betänketid | 0,87 | 1,08 | 1,22 | 0,11 |

Nästan all väntan är före första ordet. Modellen skriver 70–90 ord för sig själv som aldrig visas, och sedan hela svaret på 0,3 s. Att skicka en
hel `say` så fort raden är klar, det säkra sättet, sparar 0,02 s: i 257 av 275 arkiverade svar kommer inget efter repliken.

## Är svaren lika bra?

- **Rätt att tala eller tiga:** gpt-6-luna 80 av 87, utan betänketid 82 av 87. gpt-5.6-luna 80 av 87, utan betänketid 67 av 87: då svarar den
  som står bredvid i stället för den som blev tillfrågad. Därför är gpt-6-luna förval.
- **Den som blev tillfrågad svarade** 63 gånger av 63 utan betänketid, med båda modellerna.
- **Om alla drag går utan betänketid** pratar folk mindre med varandra: 14 av 96 drag mot 29 av 96, i fyra körningar vardera av
  `cathedral-headless`. Därför är den borta bara när någon svarar spelaren.
- **Röstregin** (viska, trött, ropa) med prompter från den tråden, rätt av fem med och utan betänketid: viska 5 och 5, trött 5 och 5, i två scener
  vardera. Ropa 5 och 4 i den ena scenen, 5 och 1 i den andra. Den tråden ändrade då prompten och fick 5 av 5 och 20 av 20 utan betänketid.

Proven är få. De säger att inget är tydligt sämre, inte att svaren är lika i allt.

## Vad som är byggt

- `Cognition::request_answer` i `crates/cathedral-sim/src/traits.rs`: ett drag som spelaren väntar på. Schemaläggaren använder det för banan
  `PlayerReaction` och bara den. Den som slår in en `Cognition` måste skicka det vidare.
- `HttpCognition` skickar då `reasoning_effort`, enligt `LLM_ANSWER_EFFORT` i `prompt_playgound/.env`. Tom rad betyder `none` för gpt-6-luna och
  gpt-5.6-luna, och inget fält för andra modeller. `LLM_ANSWER_EFFORT=default` ger tillbaka betänketiden.
- OpenAI:s förval när `LLM_MODEL` är tom är `gpt-6-luna` i stället för `gpt-5.6-luna`. Det gäller alla drag, även natten.
  `LLM_MODEL=gpt-5.6-luna` ger tillbaka den gamla.

Samordnaren valde modellen och förvalet, inte Rasmus.

## Kvar att göra på datorn

- Lyssna i spelet: kommer svaret snabbare, och säger folk fortfarande rätt saker? De skrivna frågorna fick röst efter 2,6 s i median i slutprovet
  2026-12-30. Ungefär 1 s mindre är att vänta, men det är räknat och inte mätt.
- Mätningen gjordes i molnet. Från datorn kan nätet ta annan tid.

## Provat

1 814 vardagsprov och 38 långsamma i `cathedral-sim` och `cathedral-backends`, 0 röda. Tre korta körningar av `cathedral-headless` mot den riktiga
modellen med den färdiga koden: den tillfrågade svarade i alla tre. Spelet självt är inte byggt här, ingen fil i `src/` är ändrad. Hela sviten
körs när grenen slås ihop.
