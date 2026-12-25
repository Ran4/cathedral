Status: 2026-12-24 · Finns i develop, sedd i spelet och godkänd. Den omarbetade stenen (`ca8a10a`) är sedd i bygge 38 och var för ljus. Den mörkare och varmare tonen och de slutna hällarna är sedda bara i Blender och går till bygge 39.

# M3B · Det enda levande fönstret vid Ilvane

Facit är `lore/inspiration_images/places/the_ilvane_chapel/the_ilvane_chapel_001.png`
och Ilvane i `lore/places/02_canonical_gazetteer.md`. Den som kommer längs gränden ska
känna igen bilden i ögonhöjd: den höga muren med igenmurade spetsbågar i flera murplan,
järnkorset, det enda lilla gallret med sin nötta hylla i brösthöjd, de lutande stöden och
den våta stenläggningen.

Den här versionen ersätter den från 2026-12-19, som skrevs för den platta staden. Den och
dess kod, som aldrig byggdes, ligger kvar på `vertical/m3b-ilvane`.

## Vad som gäller, och vad som är överspelat

| Från 2026-12-19 | I dag |
|---|---|
| Husens plan, norrmurens glugg, noderna 721, 642, 555 och 559, de fyra ställen där man kritar | Gäller. Allt är oförändrat |
| Inget får stå längre ut än där folk går | Gäller. Ingen går närmare muren än en kvarts meter, och ingen fast sak under 2,5 m når längre ut |
| Torr gata | Överspelat. Bilden har våt sten, och uppdraget säger våt |
| Husens höjd oförändrad | Överspelat. Bildens mur är minst åtta meter. Orkestratorn har godkänt ny taklinje 2026-12-24 |
| `adapt_openings` och `wall_cuts` | Överspelat. `build_buildings` hoppar över väggar, fönster och tak på de två husen och `ilvane` hugger dem |
| Bildmapparna under /tmp | Borta |

## Marken

Kapellet står på 20,40 m i den klättrande staden och cellen på 19,70. I den platta står
bägge på 0. Längs gluggens mur är gatan jämn på 7 cm när. Runt kapellet går den från 0,54 m
under golvet i nordöst till 0,58 över i sydöst, så murarna går en meter ner.
Stenläggningen frågar `View::ground` om höjden i varje hörn.

## Vad som står där

Allt mäts på norrmuren från väster, som man ser den: 0 vid hörnet mot kapellet, 19 m i öster.

| Plats | Vad |
|---|---|
| 0–3 m | Gammal mur med en liten igenmurad båge under ett brädtak. På den en timmervåning som kragar ut 36 cm på krokiga konsoler, 5,2 m över gatan |
| 3–11,75 m | Gaveln på en gammal flygel, 13,4 m hög, med en jättebåge i fyra led. I den en igenmurad port, och i porten en igenmurad dörr |
| 8,15–11,75 m | Den sista muren, slät, med korset, loftets förbommade fönster och gluggen på 10,3 m. Den ligger i solidens plan, för där kritar man |
| 11,75–19 m | Ett lågt skjul av fältsten, 42 cm indraget, med strävor och ett lutande stöd på en stolpe |

Bakom gluggen finns ett riktigt rum med ett ljus. Dame Aldith står 3,5 m in, där hon alltid
har stått, och syns genom gallret för den som står rätt. Rummets sten vet att det finns ett
tak, och ljusets räckvidd slutar innanför muren.

Ingenting av detta tonas bort på avstånd. Spelets övertoning (`VisibilityRange`) mäter till nätets
nollpunkt, och här är den mitt i staden. I bygge 36 ritades därför varken korset, gallret,
rummet, hällarna eller löven. Provet `whoever_stands_in_the_lane_sees_all_of_it` vaktar det.

**Hällarna** läggs en och en ur tabellen `courses.rs`, som skriptet skriver tillsammans med bilden.
Vid kanten finns en sten eller inte, men ingen är genomskinlig. Spelet ritar djupet före färgen,
och det steget ser inte genomskinligheten i nätets hörn: i bygge 36 blev varje utelämnad sten ett
hål ut i himlen. Pölarna speglar på dagen och nästan inte alls på natten (`mirror_by_day`).

**Stenens ljushet** är mätt i spelets bilder mot loren (0–255), i `I30`. I bygge 38 var den slät mur
92 mot 80 och igenmurning 100 mot 75. Texturerna är därefter en dryg fjärdedel mörkare och något
varmare, och det väntade är 80 och 75. Rött delat med blått ska bli omkring 1,36, mot lorens 1,30–1,42.

Kapellet är mittskepp (16,5 m) och två sidoskepp (6,75 m under takfoten, som förut), murat
på alla sidor. Västporten har fyra led och en manshög mur tvärs över. Sprickor, ankarjärn,
bomhål, sotrinnor, klängväxter, lappade och insjunkna tak och saknade krönstenar säger att
det är gammalt och övergivet.

**Sikten mot katedralen är räknad** i bägge städerna med alla hus emellan: från Wickmarket,
Bellstand, Gradinen, Coswalds gård och varje trappa skyms ingenting mer än förut. Från gatan
strax nordost om kapellet, omkring (159, −78), skyms en del, och därför är kapellet lägre än
de 20 m som först var tänkta. Kupolen syns över taket.

## Kod

| Fil | Vad |
|---|---|
| `src/city/ilvane.rs` | material, solider, ljuset, det som läggs i världen |
| `src/city/ilvane/cell.rs` | norrmuren, gluggen, rummet, timmervåningen, skjulet |
| `src/city/ilvane/chapel.rs` | kapellet |
| `src/city/ilvane/lane.rs` | hällar, löv, ogräs, klängväxter, korgen, solider vid muren |
| `assets/shaders/ilvane_flags.wgsl` | hällarna ger på dagen och på natten tillbaka mer av ljuset i skuggan, som gatorna gör, så att skarven mellan dem inte syns. Kyrkogården vid Saint Maren (gräset och gången) ritas med samma |
| `src/city/ilvane/courses.rs` | var varje häll ligger i bilden, skriven av skriptet |
| `src/city/ilvane/stone.rs` | murarnas verktyg, ovanpå katedralens `carve.rs` |
| `scripts/generate_ilvane_stone.py` | alla åtta texturerna, i LFS |

I `src/city/mod.rs` finns bara inkopplingen. De tre gamla lådorna är borta, och karnerhusets
dörr står kvar i `build_charnel_door`. Katten i Crookneck Lane sitter på gavelns toppsten.
Cellen har den enda skorstenen.

## Kvar

* Bygge och bilder av rättningarna och av den omarbetade stenen (integr, bild).
* Farten: högst 0,2 ms mer per bildruta på platsen.
* Regnkartan räknar fortfarande med det gamla lägre taket. Regnet syns inte inne i huset, men
  stänken på taket saknas.
