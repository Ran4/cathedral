Status: 2026-12-29 · **Spelkoden skriven till bygge 51, inte byggd.** Beställt av orkestratorn 2026-12-29. Gren: `vertical/t10-51-f0059`.

# M1D · Fanor längs stora trappan på Bellday

**På Bellday, veckans helgdag, hänger åtta stora fanor på höga stänger längs trappan från Wickmarket upp till Gradine.** Alla andra dagar står murarna tomma.

Förebilden är `lore/inspiration_images/places/the_gradine/the_gradine_001.png`. Den visar festen Ambrellestide med gillenas fanor, utan läsbara ord. Loren säger
inget om fanor på Bellday. Det är orkestratorns beslut, och det syns varje vecka i stället för en gång om året.

## Var de står

| x; z | Färg | Plats |
|---|---|---|
| −4,0; 160,2 | blå | övre loppet, västra muren, vid krönet |
| −4,0; 166,0 | blekblå | västra muren |
| −4,0; 171,0 | röd | västra muren |
| −4,0; 175,3 | blå | västra muren, vid foten |
| 4,0; 160,0 | guld | övre loppet, östra muren, vid krönet |
| 4,24; 177,7 | vit | östra muren, vid foten |
| −5,4; 213,2 | guld | nedre loppet, högra muren |
| −5,18; 210,9 | blå | nedre loppet, högra muren |

Mitt på den östra muren står ingen: där skjuter fronten på `omb_f0060` ut.

- **Stången** är 6,3 m över steget och står i muren, där ingen kan gå. Den har tvärslå, snören och förgylld knopp.
- **Tyget** är 1,1 × 2,95 m med guldkant, en stjärna med åtta strålar och tre romber. Det är alltid en enda stjärna: kyrkan tillåter ingen bild av två ljus.
- **Vinden** lyfter tyget, högst 13 grader. I lugnt väder hänger det rakt.
- **Rosen är fri** mellan dem, både från trappan och från Wickmarket.

## Hur

- `scripts/tally/banners.py` gör näten: `assets/places/stair_banners.bin`. Platserna står i `stair_banners.tsv`.
- `src/city/stair_banners.rs` ställer ut dem i den klättrande staden, visar dem från midnatt till midnatt på Bellday och rör tyget. Mönstret är stenen i Coswald's
  Yard (`yard_capital.rs`), som byts efter veckodag.
- **Den platta staden har inga.** Där finns ingen trappa och ingen mur att ställa dem i.
- Stadens egna material (`timber` och `canvas`), inga nya hinder, inga ändringar i näten.

## Så tittar man

Ett nytt spel börjar på dag 2, så den första Bellday kommer efter knappt fem speldygn: nästan fem timmar i vanlig fart, fem minuter på 60×. Med
`config.ron: smart_actors.clock.start_day: 0` börjar spelet på en Bellday.
