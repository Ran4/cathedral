Status: Beslutad 2026-12-26 (943, orkestratorn) · del 1: rad 1 och 2 är skrivna till bygge 51 men inte byggda, rad 3 är kvar · del 2 pågår hos bellstand · ersätter uppdragstexten från 2026-12-19

# M1A · Hus som bildar olika gaturum

Texten från 2026-12-19 skrevs före terrasserna och fronterna och bad först om en inventering av alla vanliga hus. Den behövs
inte längre: räkningen nedan säger var arbetet gör nytta.

**Räknat 2026-12-26.** Staden har 1 043 vanliga hus med fyra hörn. 178 av dem har en front, på tio gator. Alla 1 043 får sitt
tak ur samma funktion, `add_building_roof` i `src/city/mod.rs`: ett rakt sadeltak med en skorsten, ibland två.

## 1 · Fronter där folk går, närmast katedralen först

Samma verktyg och samma regler som på de andra gatorna, se [M5A](M5A_ostra_husrader.md).

| Ordning | Gata | Passager per dag | Hus utan front | Vad som syns |
|---|---|---:|---:|---|
| 1 | `fabric_south_cross`, längs Gradines östra sida | 119 | 16 | husen mitt emot katedralen: finare, med knoppar, spetsiga fönster och fanor |
| 2 | `fabric_way`, den övre delen vid katedralen | 80 | 11 | stenhuggarna och muraren. De första 55 metrarna från Stone Gate är [M10A](M10A_norra_portstrak.md) |
| 3 | The Cut, båda ändarna, den södra först | 51 | 21 | |

**De släta långsidorna** där en front slutar tas med: några bjälkar till, en stötta eller en vedtrave. The Cuts södra ände är först.

**Godkännande.** Förhandsbild av den första gatan till orkestratorn före koden. Därefter samma väg som de andra gatorna: räknade
regler, prov, bygge, bilder ur spelet i båda städerna, och högst 60 000 trianglar och 0,2 ms per gata.

### Skrivet 2026-12-27: husen runt Gradine, stora trappan och övre Fabric Way

Gren `vertical/t10-gradine`. **Räknat och ritat i Blender. Inte byggt, inte sett i spelet, farten inte mätt.**

| Fil i `assets/places` | Vad | Väggar | Trianglar nära | På håll |
|---|---|---:|---:|---:|
| `fabric_south_cross` | gatan längs torgets östra sida, tre meter lägre | 16 | 43 866 | 2 481 |
| `gradine` | sidorna som tre av husen har mot torget | 5 | 14 806 | 803 |
| `great_stair` | husen vid stora trappan, från Wickmarket upp till krönet | 8 | 20 587 | 1 055 |
| `fabric_way_upper` | Fabric Way ovanför tanners del | 10 | 25 815 | 1 552 |

**Det som är nytt mot de andra gatorna**

- **Finare hus runt torget** (`scripts/tally/chapter.py`): mörk ek, knoppar på gavlarna, spetsiga fönster, små snidade bågar under dem, burspråk med egen spira.
- **Fronter på flera väggar av samma hus.** `omb_f0059`, `f0421` och `f0423` har tre, för de syns från alla håll. Där väggen inte bär en front får den några bjälkar (`scripts/tally/sides.py`).
- **Putsen har stadens egen färg för huset** (`city_wash` i `fronts.py`), så att man känner igen det. De äldre gatorna har kvar sina kalkfärger.
- **Fyra fanor på torget** och ingen vid trappan. Stora fanor på stänger längs trappan, som i loren, är en egen uppgift.
- **Elva lyktor** och nio i bodarna, släckta klockan 21 som de andra.

**Vem som bor där, och vad som syns**

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0418` | Jonet Kett, bencher | bänkens lilla fana |
| `omb_f0420` | Aubin Rasp, ljusstöpare | ljus i par |
| `omb_f0426` | Clemence Pike, bencher, de licensierade pilgrimsbäddarna | nyckel på skylten, priserna i krita vid dörren |
| `omb_f0428` | Conny säljer fisk | torkad fisk |
| `omb_f0429` | Jonet Pike i stenbrottet | en sten i lyftbommen |
| `omb_f0430` | Tobin Tarn bär hudar | våta hudar över en stång |
| `omb_f0421`, `omb_f0427` | handelshus, ingen bor där | pilgrimsmärken av tenn på mörkt tyg |
| `omb_f0059` | handelshus, ingen bor där | ljus åt dem som går upp till katedralen |
| `omb_f0073`, `omb_f0074` | Gile Fitch och Gude Marle, stenhuggare | mallar hos Gile, klubbor och mejslar hos Gude |
| `omb_f0080` | Bertran Brant, murare | vattenpass och lod |
| `omb_f0079` | Ewart Brant, vaxarbetare | vaxkakor på snören |
| `omb_f0081` | Ansel Dask, ugnsdräng | järn och pipor |

**Att veta:** `omb_f0059` skymmer kupolen från Wickmarket redan i dag. Fronten gör det omkring en meter bredare åt trappan men inte högre. Om
användaren väljer att sänka huset till två våningar måste fronten göras om.

**Kvar:** The Cuts södra ände (tabellen `cut_to_old_sluice` i `streets.py` är skriven men marken inte mätt), sedan den norra.

## 2 · Taken

Från Gradine, Bellstand och de stora trapporna ser man ner på taken. Där ska de sluta se ut som klossar: kvistar med lucka på
magasinen, tvärgavlar och fönsterkvistar på handelshusen, avvalmade gavlar, nockar som svackar lite och skorstenar i grupp.

**Krav (bild, 945):** ingen nock högre än i dag, inget tak som sticker ut genom grannens, regnet slutar vid de nya ytorna, och
den enklare formen på håll (`src/city/afar.rs`) har samma siluett. Först ett prov med tio till femton hus som syns från Gradines
kant, med samma vy före och efter.

## Det som utgår

Indragna bottenvåningar och flyttade fasader, eftersom näten är frysta. Högre hus, efter användarens beslut.
