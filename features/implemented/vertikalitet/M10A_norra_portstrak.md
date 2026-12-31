Status: 2026-12-30 · **Klar i develop:** portvägen innanför Stone Gate (50) och murarmästarens gata (51), sedda i spelet i båda städerna och mätta.
**Byggt ovanpå 56, inte sett i spelet (2026-12-31):** bågen `north_east_arc` och ringgatan innanför muren, `north_inner_wall` och `east_inner_wall`. Se "Bågen och ringgatan" nedan.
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
  Alla har minst 60 cm mer fritt än regeln kräver till närmaste väg och ståplats, i båda städernas nät. De är nya hinder, får kollision och går med i den andra bakningen (`features/implemented/gangvagarna_bakas_om.md`).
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

## Bågen och ringgatan, `north_east_arc`, `north_inner_wall` och `east_inner_wall`

80 fronter på 79 hus, i sex filer. Bågen är delad på mitten, för en fil får ha högst 60 000 trianglar, och ringgatans två sträckor lika så, för en fil får ha högst 45 meshar. Ringgatan har redan platserna vid murens fot (M15) och tolv
fronter mitt emot dem (M15C); här är resten av husen längs den.

**Bågen klär en människa från topp till tå.** Längs den bor, i den ordning man går från Fabric Way, två mössmakare, en strumpmakare, en skräddarlärling, en saxsmed och två skomakare. Det är
**läst** (`assets/world/homes.json`, `lore/characters`). Sakerna är **påhittade** där inget annat står.

| Fil | Hus och vägg | Vem | Vad |
|---|---|---|---|
| `north_east_arc` | `omb_f0255`, 2 | Sible Rusk, 33, mössmakare | **En rad trähuvuden på bjälken,** med näsa men utan ansikte, i nya mössor: luvor med hängande spets, platta, huvor med lång svans. De bara huvudena är sålda |
| `north_east_arc` | `omb_i0551`, 2 | Clemence Mere, 34, mössmakare | **Hennes hyrda pall hissad i en bom,** med fler knutar än det behövs. Att pallen är hyrd står i texten om henne |
| `north_east_arc` | `omb_f0258`, 0 | Sibbe Thorn, 68, strumpmakare | **Ett ben stort som en karl** på en stång, rött från ena hållet och vitt från det andra |
| `north_east_arc` | `omb_f0263`, 2 | Aubin Quern, 12, skräddarlärling | **Ett lapptäcke av spillbitar,** två gånger tre meter, på en stång från fjärde våningen. Tyget är det nya som släpper igenom ljus |
| `north_arc_upper` | `omb_f0274`, 0 | Ewart Ashe, 81, skomakare | **Skor som ingen har hämtat,** par vid par på spikar längs bjälken. De äldsta har fått dammets färg |
| `north_arc_upper` | `omb_f0268`, `omb_f0275`, `omb_f0279` | Hamel Rud, saxsmed; Hamel Fitch, ljusmakare; Segwin Fenn, skomakare | knivar, ljus och hudar under utskjuten |
| `north_inner_wall` | `omb_i0404`, 3 och 0 | Rohese Varn, 49, lappar kläder | **Huset lagat som en rock:** där putsen har fallit har hon sytt på fyrkanter av gammalt tyg med tråd tjock som ett finger |
| `north_inner_wall` | `omb_i0246`, 3, mitt emot Stone Gate | Idonea Nett, 22, strumpmakare | **Nio par strumpor på en stång som ser ut att gå,** alla på väg mot porten |
| `north_inner_wall` | `omb_i0421`, 3 | Averil Toll, sju år, springflicka | **Fynden på snören** under gaveln: skal, en hästsko, en sked, glas. Muggen som de större tog hänger högst upp, där hon inte når |
| `north_inner_wall` | `omb_i0342`, 2 | Gile Wren, 13, skomakarlärling | skor under utskjuten |
| `east_inner_wall` | `omb_i0506`, 2 | Clemence Quern, 70, osthandlare | **Halva våningen är en osthylla** mot gatan, med hela ostar på högkant bakom ribbor. Några är sålda |
| `east_inner_wall` | `omb_i0207`, 0 | Ede Clove, 22, vaktar Stone House | **Järngaller för alla fönster,** de enda på gatan, och taxan i bild för den som inte kan läsa: ett bröd, en filt, ett ljus och den öppna dörren, och hur många pennies. Att hon anslår fasta avgifter och driver in skulder är läst |
| `east_inner_wall` | `omb_i0271`, 0 | Gile Rud, 74, milisman | **Vassrör i gaveln, som en orgel** på båda sidor om luckan. Att han har en vasspipa i ärmen är läst |
| `east_inner_wall` | `omb_i0126`, 0 | Jonet Skell, 41, sagoberättare | **En duk med sex bilder** rakt ut över gatan, målad på båda sidor: solen, tornet, skeppet, vargen, kronan och den som sover |
| `east_ring_lower` | `omb_i0573`, 3 | Sible Ashe, 19, slaktare | en halv oxe i bommen |
| `east_inner_wall` | `omb_i0210`, `omb_i0458`, `omb_i0445` | Rohese Marle, rotemästare; Renn Fitch, Grigor Rook | sköld, örter, pannor |
| `east_ring_lower` | `omb_i0315`, `omb_i0166`, `omb_i0469` | Jonet Bram, Aldith Pell, Tobin Skell | kvastar, kakor, hudar |

Resten av husen är tallys vanliga verktyg: utskjut, bodar, luckor, lyftbommar och skyltar. Där ingen bor lovar huset inget yrke.

* **Trappan, galleriet och tvättlinorna i utkastet fanns redan.** Trappan mellan `omb_f0261` och `omb_i0551` är stadens gårdstrappa på vägg 3 på `omb_f0261`, galleriet vid (230,5; −10) kommer ur
  `galleries.rs`, och de tre linorna (`f0269`–`f0273`, `f0270`–`f0274`, `f0275`–`f0276`) ur `build_laundry_lines`. De följer marken i båda städerna, och tvätten har redan det genomlysta tyget. Fronterna lämnar plats
  för dem (`kept` i `streets.py`).
* **Inga nya hinder.** Allt hänger minst 2,6 m över gatan, 3,5 m där laster går under, eller ligger plant mot väggen. Näten behöver inte bakas om.
* **Inga nya materialsorter, inga nya bilder, inga högre hus, inga nya personer.**
* **Formerna** ligger i `scripts/tally/northside.py`, husen i `NORTHSIDE` i `streets.py`, och marken i `scripts/tally/ground/`. `opposite.py` och `fronts.py` har fått fem rader som låter en modul lägga till egna våningar och en egen
  enkel form.
* **Spak:** `CATHEDRAL_NO_FRONTS=north_east_arc,north_arc_upper,north_inner_wall,north_ring_lower,east_inner_wall,east_ring_lower`.

| Fil | Fronter | Trianglar nära | På håll | Med markens del |
|---|---:|---:|---:|---:|
| `north_east_arc` | 16 | 31 733 | 1 913 | 36 481 |
| `north_arc_upper` | 15 | 40 080 | 2 471 | 44 344 |
| `north_inner_wall`, norra halvan i öster | 10 | 19 864 | 1 021 | 22 118 |
| `north_ring_lower`, södra halvan i öster | 12 | 21 920 | 1 202 | 26 346 |
| `east_inner_wall`, östra halvan i norr | 14 | 23 108 | 1 220 | 26 606 |
| `east_ring_lower`, västra halvan i norr | 13 | 21 734 | 1 101 | 23 964 |

Den enkla formen tar över 92 m från mitten av varje bit på bågen och 95 m på ringgatan. De egna sakerna finns i den också.

**Räknat i provet på det byggda spelet (2026-12-31, i molnet):** 4 100 meshar i staden mot 3 934 i 56, och taket är 5 000. Från Wickmarket syns 2 842 526 trianglar, 1 178 fler än i 56, och från The Cut 1 988 741, 177 färre. Fronterna i norr
syns alltså knappt från någon av de två platserna där farten mäts. Hindren är orörda. Hela sviten är
grön. Inget är sett eller mätt i spelet; formerna är dömda på bilder ur Blender, alla tolv i den klättrande staden, nära och på håll, och två av dem i den platta.

## Ur utkastet från 2026-12-19

| Då | Nu |
|---|---|
| Kartblad över X06, X07, X08 och ansatsen från Stone Gate | **Ersatt** av räkningen ovan, på båda städernas nät |
| Trappa mellan `omb_f0261` och `omb_i0551`, galleri vid (230,5; −10), tre tvättlinor mellan `f0269` och `f0276` | **Fanns redan** i staden, i båda städerna, när bågen byggdes 2026-12-31. Se "Bågen och ringgatan" |
| Bevara Coswalds polygon, kran, skydd och angöring | **Gäller** |
| Lämna X09:s fond och alla sju Seven Lofts fasta | **Gäller** |
| Beskriv när ett lyft eller en sidogata först går att läsa från ögonhöjd | **Gäller som mått på bilderna:** linsen syns från porten, stenblocket och ruinens takstolar från Coswalds gård |
| Låt en oberoende läsare välja sned infart och retur före bilderna | **Gäller,** vid bilderna i spelet |
