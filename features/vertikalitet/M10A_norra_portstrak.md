Status: 2026-12-26 · **Orkestratorn har sagt ja till formen (906) och bild med tre krav (909). Spelkoden är skriven till bygge 50, inte byggd.** Gren: `vertical/t10-norrport`, ovanpå `vertical/t0-bygge-50`.
**2026-12-27: `north_cross_2` är skriven till bygge 51, inte byggd.** Gren: `vertical/t10-north-cross-2`. Se avsnittet "Murarmästarens gata" nedan.
Utkastet från 2026-12-19 ligger på `vertical/m10a-norrport` och är skrivet före terrasserna. Det som gäller av det står sist här.

# M10A · Portvägen, från Stone Gate ner till Coswalds gård

**De första 55 metrarna av Fabric Way,** från porten vid (333; 95) till gården vid (274; 100): elva hus, fem på vänster hand när man kommer in och sex på
höger. Här kommer all sten, all kalk och allt långt virke in i staden, och Lantern Road från Ostrelle. I dag är det elva släta väggar.

Regeln i `M5B_sodra_gardar.md` gäller: huset ser ut som den som bor där.

## Varför just den

Räknat på alla vägar som stadens personer går en vanlig dag, på näten till 48. Tvärsnitt över gatan, i medeltal, med alla linjer längs väggarna inräknade.

| Gata | Klättrande: passager, personer | Platt: passager, personer | Ihop |
|---|---|---|---|
| **Portvägen,** Fabric Way X 278 till 325 | 14, 5 | **110, 33** | **124** |
| `north_east_arc`, norra delen | 22, 12 | 67, 23 | 89 |
| `north_east_arc`, södra delen | 46, 22 | 31, 13 | 77 |
| `north_cross_2`, X 260 till 312 | **33, 8** | 28, 7 | 61 |
| `stone_west_spur`, som mest | 3, 4 | 32, 11 | 35 |

* **Resten av Fabric Way är mest gången av allt i norr** (94 och 216 passager), men där står Coswalds gård, som är klar och ska vara orörd.
* **I den klättrande staden ensam** har `north_cross_2` och södra delen av `north_east_arc` fler än portvägen. Det som ändå talar för portvägen är att den är
  stadens norra ingång, att den syns från hela Coswalds gård och att vagnarna går där.
* **Mitt förslag till nästa:** `north_cross_2`, gatan bakom de tre verkstäderna. Där bor murarmästaren Hamel Stott (`omb_f0372`).

## Vad som byggs

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0061`, två våningar, först innanför porten | Sible Wren, mästare som slipar linser | **Glasvåningen.** Hon lever på dagsljus: fönster från hörn till hörn, också i gaveln mot porten, och ett runt öga högst upp. En stor lins i mässingsring hänger på en arm och syns från porten. Små linser hänger under utskjuten |
| `omb_f0062`, tre våningar | Magasin | Stor port och en lyftbom med långt virke |
| `omb_f0063`, två våningar | Grigor Vell, bärare, i ett delat hushåll av arbetare | Två gavlar. Bärmesar, rep och tvätt under utskjuten. Ingen bod, för de har inget att sälja |
| `omb_f0064`, två våningar | Bertran Crake, en av kvarterets två bencher | **Den halva ruinen.** Han kom hem till sin farbrors hus, "half fallen and half claimed", och processar om väggarna. Halva huset står. Andra halvan är bara stolpar, avbrutna bjälkar och takstolar under ett gammalt segel, och hålls av stöttor av nytt virke med domstolens märke i rödockra |
| `omb_f0065`, en våning, närmast gården | Magasin | Kalk i en korg i lyftbommen |
| `omb_f0066`, två våningar | Aldith Sedge, sex år, springflicka | En bänk, och **linan med korgen** från hennes fönster |
| `omb_f0067`, två våningar | Betriss Skell, som sitter i Stone House | **Igenspikat.** Alla luckor är stängda med en planka över, och boden är igenbrädad från marken till överliggaren |
| `omb_f0068`, två våningar | Sible Sedge, Aldiths mor, springflicka på äldre dagar | Korgar under utskjuten, och linans andra ände. Den går över det stängda huset |
| `omb_f0069`, två våningar | Verkstad, ingen bor där | Verktyg under utskjuten och hammaren på skylten |
| `omb_f0070`, en våning | Verkstad, ingen bor där | Murarnas mallar på väggen, sten på marken |
| `omb_f0071`, tre våningar, närmast gården | Verkstad, ingen bor där | Stor port, ett stenblock i lyftbommen, mallar. Hamel Stott bor i huset bakom |

**En stötta av ek** går över gatan mellan `f0063` och `f0069`, sex meter upp. Sådana hör till stadens lagade hus sedan haglet.

* **Tre hus har fått sin form av den som bor där:** Sible Wrens, Bertran Crakes och Betriss Skells. Linan hör till Aldith och hennes mor.
* **Fronterna** är tallys verktyg (`scripts/tally`) med en ny rad i `streets.py`. Glasvåningen, ruinen, luckorna, linan och mallarna är nya och ligger i
  `scripts/tally/portway.py`.
* **Inga nya materialsorter, inga högre hus, inga nya personer.** Egen spak: `CATHEDRAL_NO_FRONTS=fabric_way`.

| | Platt | Klättrande | Harne Road (46) |
|---|---|---|---|
| Hus | 11 | 11 | 28 |
| Trianglar nära | 20 418 | 20 418 | 51 523–59 094 på östergatorna |
| Trianglar på håll, från 90 m | 1 213 | 1 213 | 3 479–4 165 |
| Mätt kostnad | inte mätt | inte mätt | 0,16–0,19 ms |

## Vad som är fryst

* **Fryst:** nätens noder, dörrar, hem och invånarplatser, husens plan, Coswalds polygon, kran och skydd, och Stone Gate.
* **På vänster hand går folk 20 till 60 cm från väggen.** Där står ingenting på marken. Stöttorna under ruinen är inte tjockare än 16 cm och ligger mot väggen.
* **På höger hand** finns elva ståplatser drygt en meter från väggarna. Mellan dem står fem saker tätt mot väggen: en bänk, lådor, sten, en balja och en vedtrave.
  Alla har minst 60 cm mer fritt än regeln kräver till närmaste väg och ståplats, i båda städernas nät. De är nya hinder, får kollision och går med i den andra bakningen (`features/gangvagarna_bakas_om.md`).
* **Fritt över vagnarna:** minst 5,5 m under stöttan. Linan med korgen hänger 1,9 m från väggen, utanför vagnarnas väg.

## Prov

* `nobody_looks_into_the_houses_within_the_gate`: från gatans mitt ser ingen hålet i väggen bakom våningarna, inte heller genom ruinen. Utan bräderna och mörkret bakom dem faller det.
* Gatan har en rad i `RULES` i `src/city/fronts/tests.rs` och går genom alla prov som gäller de andra gatorna.
* `fabric_way_on_the_shipped_clock` följer nu Grigor Vells två fönster i fronten, för de gamla på övervåningen finns inte längre.

## Kvar

1. Bygge, prov och bilder i spelet, dag, kväll, natt och regn i båda städerna.
2. Mätning med och utan `CATHEDRAL_NO_FRONTS=fabric_way` i samma jobb. Gränsen är 0,2 ms.
3. `north_cross_2`, efter sista biten mot Bellstand (`M9D_sista_biten_mot_bellstand.md`).

## Murarmästarens gata, `north_cross_2`

Gatan bakom de tre verkstäderna, från (315; 56) till (255; 74) och vidare mot (220; 56). Hus står på bara ena sidan. På andra sidan är verkstädernas baksidor, och förbi
dem dyker kranen i Coswalds gård upp. 28 passager om dagen i den klättrande staden, 24 i den platta.

Förut var det en lång låg mur utan något på. **Kranens ögonblick är orört:** allt nytt står på motsatta sidan.

| Hus och vägg | Vem | Vad |
|---|---|---|
| `omb_f0372`, vägg 0, tre våningar | **Hamel Stott** (`b4hst`), murarmästare och murarnas föreståndare | **Ett lod från nocken ner längs hela fronten,** med en sten stor som ett huvud. Hen "hold a grudge as straight as a plumb-line". Kragstenar bär utskjuten där andra hus har ek, och dörren har en rad huggna stenar över sig |
| `omb_f0371`, vägg 0, en våning | Ingen, verkstad. Här är den Hamels kalkbod | **Räknestickor höga som en vuxen,** var och en i ett snöre från sin pinne, med skåror långa som en hand i grupper om fem, och en lucka för kalken. Dottern Sibbe (`b1sbb`) för räkningen över kalkvagnarna, för hennes far kan inte läsa en vanlig räknesticka längre |
| `omb_f0370`, vägg 0, en våning | **Segwin Thorn** (`p0061`), nio år, springer ärenden | **Kvarterets långa brandstege** på krokar under takfoten, 9 m, och två brandhakar under den. Kolteckningar i barnhöjd: kranen med karlen i hjulet, en häst med för många ben, och nyckeln som Segwin letar efter |
| `omb_f0373`, vägg 0, en våning | Ingen, handel | Två bodar, mejslar under skärmen |
| `omb_f0374`, vägg 0, två våningar | Ingen, handel | Port och rep |
| `omb_i0564`, vägg 2, två våningar | Ingen, handel | Bod, och plank i lyftbommen |

* **Att kalkboden är Hamels** är mitt antagande. Loren säger att kalkvagnarna står "in your own yard", och huset ligger vägg i vägg med hans. Ingen annan bor där.
* **Stegen är kvarterets och inte husets.** Loren släcker eld med hakar, stegar, hinkar och sand (`lore/places/03_new_places_and_infrastructure.md`), och det här är det första huset innanför porten.
  Bild bad om något platt på den långa vita väggen (992). Allt på den ligger högst 13 cm ut.
* **Hemligheten är kvar:** ingen text i spelet säger varför stickorna är så stora.
* **`omb_f0375` och `omb_f0376`** hör till vägen till Ilvane (982).
* **De två låga husen har ingen front.** Takfoten sitter på 3,6 m, och marken stiger 0,7 m längs den ena, så en skärm hade hängt för lågt. Staden bygger husen som förut och sakerna sitter
  platt på muren, på samma sätt som gårdarna innanför Wool Gate.
* **Formerna** ligger i `scripts/tally/warden.py`, raderna `WARDEN` och `SHED` i `streets.py`. Egen spak: `CATHEDRAL_NO_FRONTS=north_cross_2,north_cross_yards`.

| | Båda städerna |
|---|---|
| Trianglar nära | 8 590 i fronterna, 1 923 på de låga husen |
| Trianglar på håll, från 90 m | 422 och 14 |
| Lägst över marken | 2,64 m |
| Mätt kostnad | inte mätt, gränsen är 0,2 ms |

**Prov:** `nothing_on_the_shed_of_the_warden_is_over_a_window`, och raden i `RULES`. Provet för gårdarna vid Wool Gate gäller nu en gård av två.

**Kvar:** bygge, bilder i spelet och mätning.

## Ur utkastet från 2026-12-19

| Då | Nu |
|---|---|
| Kartblad över X06, X07, X08 och ansatsen från Stone Gate | **Ersatt** av räkningen ovan, på båda städernas nät |
| Trappa mellan `omb_f0261` och `omb_i0551`, galleri vid (230,5; −10), tre tvättlinor mellan `f0269` och `f0276` | **Väntar.** Måtten gäller den platta staden före terrasserna och måste göras om när `north_east_arc` byggs |
| Bevara Coswalds polygon, kran, skydd och angöring | **Gäller** |
| Lämna X09:s fond och alla sju Seven Lofts fasta | **Gäller** |
| Beskriv när ett lyft eller en sidogata först går att läsa från ögonhöjd | **Gäller som mått på bilderna:** linsen syns från porten, stenblocket och ruinens takstolar från Coswalds gård |
| Låt en oberoende läsare välja sned infart och retur före bilderna | **Gäller,** vid bilderna i spelet |
