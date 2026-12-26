Status: 2026-12-26 · **Förslag, väntar på ja.** En förhandsbild finns, ingen spelkod är skriven. Gren: `vertical/t10-sodra-gardar`, ovanpå develop `6c9bc5f` (47).
Utkastet från 2026-12-19 ligger på `vertical/m5b-sydgardar` och är skrivet före terrasserna. Det som gäller av det står sist här.

# M5B · Gränden på muren

**En gränd av de södra bakgatorna, inte alla:** `river_west_lane` från korsningen vid (−300; 98) till korsningen vid (−300; 45), med de tre husen
`omb_f0361`, `omb_f0362` och `omb_f0363` på ena sidan och fyra hus nedanför på den andra.

I den klättrande staden går gränden uppför en trappa på 32 steg och sedan längs krönet av en mur, sex meter över gatan nedanför. Där uppe står i dag tre
släta hus. Trappan och murarna är byggda och bra, det är husen som saknas.

## Varför just den

Räknat på alla vägar som 519 personer går en vanlig dag, på de nya näten till 48. De mest gångna 50 metrarna av varje gata söder om The Cut:

| Gata | Klättrande: passager, personer | Platt: passager, personer | |
|---|---|---|---|
| **Gränden, `river_west_lane`** | **25, 9** | **184, 65** | |
| `south_inner_wall` vid samma korsning | 21, 9 | 205, 65 | går förbi nedanför gränden |
| Gården bakom de tre husen | 32, 11 | 6, 5 | steg två |
| `river_ward_cross` | 12, 4 | 279, 81 | har bara tre låga magasin och ett handelshus intill |
| `river_cartway` | 29, 9 | 151, 40 | vägen från River Gate, utanför den här specen |
| `reed_route` | 71, 24 | 41, 24 | mest gången i den klättrande, men hör till Reed och The Hungry Ox. **Mitt förslag till nästa efter den här** |

**De södra bakgatorna är lite gångna i den klättrande staden,** jämfört med 52 passager på Harne Road. Det som talar för gränden är att den syns: från nedre
gatan, från båda trapporna och från korsningen, i båda städerna.

## Vad som byggs

Tre personer bor i de tre husen, och det får avgöra hur de ser ut. **Tvätterskan är mjölnarens dotter**, och deras hus står bredvid varandra.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0361`, tre våningar | Ansel of Salorge, köpman | **Ett lyfthus.** En gång av ek går ut från våning ett, över trappan, till ett brädhus på två stolpar som står på murkrönet. Därifrån hänger ett fat över nedre gatan. Bara i den klättrande staden |
| `omb_f0362`, tre våningar | Ede Hobbe, tvätterska | **Ett öppet torkgalleri** under gaveln, med lakan mellan stolparna och över räcket. Vid väggen bänk, baljor och ved |
| `omb_f0363`, en våning | Bertran Hobbe, mjölnare | **Ett mjölloft:** gaveln bärs ut, klädd i bräder, med lucka, bom och bal. Tunnor vid väggen |
| `omb_f0355`, `omb_f0356`, `omb_i0162`, `omb_i0198` | repslagare, magasin, saltarbetare, verkstad | Fronter som på de andra gatorna, för den som ser ner från muren eller kommer nedre gatan |

* **Fronterna** är tallys verktyg (`scripts/tally`, M5A) med en ny rad i `streets.py`. Lyfthuset och galleriet är nya och ligger i `scripts/tally/lane.py`.
* **I den platta staden** finns ingen mur att stå på. Där får köpmannens hus ett vanligt utskjut, och resten är lika.
* **Inga nya materialsorter, inga högre hus, inga nya personer.** Egen spak: `CATHEDRAL_NO_FRONTS=river_west_lane`.

| | Platt | Klättrande | En östergata (46) |
|---|---|---|---|
| Trianglar nära | 15 332 | 17 960 | 51 523–59 094 |
| Trianglar på håll, från 90 m | 654 | 1 120 | 3 479–4 165 |
| Mätt kostnad | inte mätt | inte mätt | 0,16–0,19 ms |

## Vad som är fryst efter nätbaket

* **Fryst:** nätens noder, dörrar, hem och invånarplatser, murarna och trapporna (`terrain/walls.tsv`, `stairs.tsv`), husens plan och de 2 595 hindren.
* **Gränden behöver inget av det.** Allt nytt som inte står vid väggen hänger minst 2,6 m över marken. Lyfthusets stolpar står på murkrönet, där ingen kan gå.
* **Ett undantag att bestämma:** bänken, baljorna, veden och tunnorna vid väggen, högst 0,85 m ut. Allt fast under 2,5 m ska ha kollision, så de är nya hinder.
  De står inte i någon väg eller på någon invånarplats. Antingen går de med i den andra bakningen till 49, eller så utgår de.
* **Fritt över trappan** under lyfthuset: omkring 5,5 m, och 3,7 m intill stolparna där strävorna går ner.

## Ordning

1. Ja eller nej till förhandsbilden.
2. Spelkoden: raden i `src/city/fronts.rs`, lyfthuset som egen del, kroppar för stolparna, prov, packfil en gång.
3. Mätning med och utan spaken i samma jobb.
4. Steg två, egen omgång: gården mellan de tre husen och tullmagasinet, dit alla tre dörrarna vetter.

## Ur utkastet från 2026-12-19

| Då | Nu |
|---|---|
| En låg, omgärdad arbetsgård i kilen mellan de tre gatorna | **Överspelat.** I den klättrande staden går två murar genom kilen, med 3 till 6 m fall |
| En fri korsning där ett lass kan svänga | **Överspelat** i den klättrande staden: tre av fyra vägar från korsningen är trappor |
| Den smala springan mellan `f0362` och `f0363` är en enkelpassage utan graf | **Ändrat.** I den klättrande staden går 26 passager om dagen där. Inget får sticka ut i den |
| Behåll kupolglimten från `river_ward_cross` | **Gäller.** Inget hus blir högre |
| Lämna tullmagasinet, kajen, Gaunt och Tanner | **Gäller** |
| Skydda vägen för Petronel Kerns grisar till Bertran och Renn Crake | **Gäller.** Deras väg är inte omräknad på de nya näten |
