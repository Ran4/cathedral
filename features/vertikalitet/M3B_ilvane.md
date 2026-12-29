Status: 2026-12-24 · Finns i develop, sedd i spelet och godkänd. Den omarbetade stenen (`ca8a10a`) är sedd i bygge 38 och var för ljus. Den mörkare och varmare tonen och de slutna hällarna är sedda bara i Blender och går till bygge 39. **2026-12-29:** husen på vägen dit är skrivna till 51 på `vertical/t10-cut-green`, inte byggda.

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

## Vägen dit

**Skrivet till 51 den 2026-12-29, inte byggt.** Orkestratorn sade ja till formen. Punkt 6 i bilds promenad (954): från Fabric Way till
kapellet gick man mellan stora grå stenhus med likadana fönster i rutnät. Gren `vertical/t10-cut-green`.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0376`, verkstad | ingen bor där | 16 m bred front i två halvor mot Fabric Way, med huggen sten i bommen. Wallwright Ward lever av sten, kalk och virke |
| `omb_f0375`, verkstad | ingen bor där | front längs gränden, plank i bommen |
| `omb_i0300`, lager | ingen bor där | front där gränderna möts, ett fat i bommen |
| `omb_i0022`, bostad | Sef Rud, 10 år, springpojke som ska hålla en bunt stickor torr | **stickved i fyra buntar** under utkragningen, med blå snören som det hen har i håret. Burspråk |
| `omb_i0001`, bostad | Lise Brant, 2 år, pilgrim | **fem kappor i rad,** från den längsta till den minsta. Den sista är röd och har tappat en knapp. En port till gården |
| `omb_i0379`, bostad | Renna Marle, vekepräst som ammar | **en kort loftgång med en vagga** som hänger från bjälken, och långa lindor på tork |

* **Bara en person står skriven på vart och ett av de tre bostadshusen.** Därför säger husen något om just dem.
* **`omb_i0379` har ingen front.** Hörnet på `omb_i0001` står en meter från väggen, så loftgången tar bara den fria halvan.
* **Inga bodar** på de tre bostadshusen, för ingen där säljer något.
* **Inget nytt på marken.** Folk går 0,2 till 0,5 m från väggarna.
* **Form:** raderna `ILVANE` och `NURSERY` i `scripts/tally/streets.py`. Filerna blir `way_to_ilvane` och `ilvane_nursery`.
* **Trianglar:** 15 244 nära i vardera staden och 736 på håll, från 95 m.
* **Lyktor:** tre på arm och en i loftgången.

## Kvar

* Bygge och bilder av rättningarna och av den omarbetade stenen (integr, bild).
* Farten: högst 0,2 ms mer per bildruta på platsen.
* Regnkartan räknar fortfarande med det gamla lägre taket. Regnet syns inte inne i huset, men
  stänken på taket saknas.

## Småfel rättade till 52

Skrivet 2026-12-29, inte byggt. Sett i bilderna av bygge 50.

* **Hällarnas kant var en svart hackig trappa** ute mot gatan. Varje hörn sänks nu för sig, så att de yttersta går ner i jorden.
* **Stenarna vid strävans fot såg ut som säckar.** De är kantigare.

## Ett streck för varje vers, till 52

Skrivet 2026-12-29 efter orkestratorns ja (1047), inte byggt.

Den som kommer till gluggen med en ärlig nyhet får en vers, och har alltid ristat ett streck i muren för den, fem och
fem. **Att de ristas är vår tolkning.** Loren säger att Dame Aldith betalar nyheter med verser, att barnen också gör det,
och att cellen har varit bebodd utan avbrott sedan F.211.

* **54 grupper,** hälften inom 35 cm från gluggen och bara fyra längre bort än 70. Åtta av dem är barnens och sitter längst ner.
* **Tre åldrar:** de äldsta är nästan utslitna, de nya har ljus kant. Djupet ligger i en egen relief, så solen avgör vad som syns.
* **De ligger på en sten var, aldrig över en fog.** Skriptet läser fogarna ur samma bild som muren har.
* **Kritans plats är fri.** Spelaren kan krita egna streck till vänster om gluggen (`chalk_lies_on_stone`).
* **Kostar** 108 trianglar, ett nät och två små bilder.
* **Filer:** `scripts/generate_ilvane_verses.py` gör bilderna och `src/city/ilvane/verses.rs`. `verses` i `cell.rs` lägger dem på muren.
