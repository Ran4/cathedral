Status: 2026-12-29 · Tre gator finns i develop sedan 46: `harne_road`, `east_cut_to_bell` och `east_residential_1`, högst 0,19 ms var. Tre till finns sedan 49: `crookneck`, `bellfounder_spur` och `maren_to_bell`, högst 0,12 ms på grafikkortet. Yrkena på de äldre gatorna är skrivna till 50. Utkastet från 2026-12-19 står kvar längre ner.

# M5A · Från bostadsrad till öppen verkstadsgata

## Val och plan · 2026-12-25 · tally

**Läge:** byggd, mätt och godkänd i bygge 46 (783, 787). Varje gata kostar 0,16–0,19 ms sedd från sig själv. Till bygge 47 är
brädorna mellan bjälkarna mörkbruna i stället för svarta (`brown_between_joists` i `src/city/fronts.rs`), på alla gator med
fronter. Den ändringen är inte byggd än. Gren: `vertical/t10-ostrader`.

**Så blev valet.** Räknat på alla vägar som 519 personer går på en dag i den klättrande staden (1 346 gånger, i snitt per
sträcka):

| Gata | Passager per dag | Olika personer | Mellan väggarna | Hus med front |
|---|---|---|---|---|
| `harne_road` | 52 | 74 | 9,9 m | 28 av 32, fyra har en våning |
| `east_cut_to_bell` | 49 | 68 | 8,4 m | 26 av 26 |
| `east_residential_1` | 12 | 29 | 7,2 m | 23 av 23 |
| `east_residential_2` | 11 | 9 | | väljs bort |

De två första är de mest gångna i öster och går från The Cut till Bellstand och vidare till Harne Gate. Den tredje är den mest
gångna av utkastets egna två.

**Verktyget.** Fronterna från The Cut är gjorda om så att en gata är en tabell i `scripts/tally/streets.py`. The Cut blir hörn
för hörn likadan som i bygge 45. Inga nya materialsorter, inga nya hus och inga högre hus.

**Regler för de smala gatorna:**

1. Fronten går högst 1,5 m ut (1,7 på `harne_road`, 1,2 på `east_residential_1`), så att minst 4,8 m himmel blir kvar.
2. Under 2,6 m står inget längre ut än 16 cm. Portar, dörrar, noder och gångar rörs inte.
3. Gallerier, tvättlinor, butiksskyltar och lastbjälkar som redan sitter där får vara kvar, och fronten lämnar plats åt dem.
4. Förebilden är Cinder Row: ljus puts med få bjälkar, tunga konsoler, valv i sockeln och grova bjälkar tvärs över gatan.
5. Högst 60 000 trianglar per gata, och gärna under 50 000.
6. Två hus bredvid varandra har aldrig samma kombination av bod, port och burspråk. Bara två som inte har något av dem får stå
   intill varandra.

**Så är det byggt:**

* **En spak per gata.** `CATHEDRAL_NO_FRONTS=harne_road,east_cut_to_bell` bygger de gatorna som förut, i alla delar: väggar,
  fönster, ljus, regn, tvätt och gångar. `all` gäller också The Cut. För gott lyfts en gata ur med sin rad i `STREETS` i
  `src/city/fronts.rs`.
* **Väggen bakom fronten ritas inte.** Den gamla gatuväggen med sitt korsvirke har ett hål från första våningens golv till
  takfoten (`fronts::open`). Under fronten står väggen och dess stolpar kvar. Det gäller The Cut också.
* **En enklare form på håll** (`scripts/tally/far.py`) tar över ungefär 90 meter från mitten av varje sträcka.
* **De två täckta gångarna**, vid `omb_f0180` och `omb_f0385`, har väggar av samma ek och puts. Golv, steg, tak och kollision är
  stadens egna, och väggarna fyller samma lådor som förut (prov i `spans/tests.rs`).
* **Båda städerna har samma fronter.** Det som står på marken görs för var och en.

| Gata | Trianglar nära | På håll | Gammal gatuvägg, före → efter |
|---|---|---|---|
| `east_cut_to_bell` | 57 897 | 3 840 | 1 738 → 1 358 |
| `harne_road` | 59 094 | 4 165 | 1 568 → 1 330 |
| `east_residential_1` | 51 523 | 3 479 | 1 436 → 1 144 |
| The Cut | 105 540 | – | 1 652 → 1 362 |

## Regel för gatorna som är kvar: huset ser ut som de som bor där

Beslutad av orkestratorn 2026-12-26 (873). Gäller varje gata som får fronter efter det.

1. **Slå upp vem som bor i varje hus innan tabellen skrivs.** `assets/world/homes.json` säger huset, `lore/characters` säger vem det är: yrke, släkt, vad
   personen vill. `use` i `lore/places/ombreval_buildings.json` säger vad ett hus utan boende är till för.
2. **Ett till tre hus på varje gata får en form som bara den personen behöver,** något man ser på håll. Tvätterskan har ett öppet galleri med lakan,
   köpmannen ett lyfthus, mjölnaren ett loft med bom. En målad skylt räcker inte.
3. **De andra husen får det vanliga verktyget,** men last, bod och saker vid väggen följer yrket. Rep hänger hos repslagaren, inte hos skomakaren.
4. **Släkt och grannar får synas:** dottern bor bredvid sin far, och förrådet bredvid den som använder det.
5. **Inget hus lovar ett yrke som ingen där har,** och inget motsäger lore.
6. **Specen har tabellen Hus, Vem, Vad** för hela gatan. Leveransen säger vilka hus som har fått sin form av vem.

Reglerna för mått, trianglar och kollision är desamma som förut.

## Tre gator till · 2026-12-26 · tally

**Läge:** skrivna på `vertical/t10-ostrader-2`, ovanpå `vertical/t10-cut-norr`. **Inte byggda, inte sedda i spelet, farten inte mätt.** Orkestratorn gav
dem utan förhandsbild, så bilderna kommer med leveransen.

**Valet** följer samma räkning av passager i den klättrande staden. `apse_lane` (47 om dagen) och `bell_way` (17) gås mer än den sista, men har
bara två och tre hus längs sig.

| Gata | Passager per dag | Olika personer | Mellan väggarna | Hus med front |
|---|---|---|---|---|
| `crookneck`, Crookneck Lane | 29 | 66 | 7,6 m | 16 av 16 |
| `bellfounder_spur`, förbi klockgjutarna | 24 | 36 | 8,4 m | 23 av 24 |
| `maren_to_bell`, från Saint Maren till Bellstand | 13 | 22 | 7,9 m | 17 av 17 |

| Gata | Trianglar nära | På håll | Nät |
|---|---|---|---|
| `crookneck` | 40 900 | 2 865 | 12 |
| `bellfounder_spur` | 38 713 | 2 126 | 38 |
| `maren_to_bell` | 37 832 | 2 304 | 24 |

**Reglerna är desamma som ovan.** Det som är nytt:

* **Hus med en våning bär ut sin gavel,** som på The Cut bortom bron. Sex av husen på `bellfounder_spur` har en våning.
* **Två nygjutna klockor** hänger i lastbjälkar vid klockgjutarnas gata, 3,5 m över den.
* **Husen visar vem som bor där** (`scripts/tally/trades.py`), efter `homes.json` och karaktärsbladen. Se tabellen nedan.
* **Säckar och korgar vid dörrarna lämnas i fred:** ingen bod och ingen port hamnar bakom dem (`taken`). På de tre första gatorna gjorde de det på
  två ställen.
* **Tre täckta gångar** får väggar av samma ek och puts, en över varje gata.
* **Katten på Crookneck Lane har kvar sina platser.** `omb_f0164` får ingen bod och ingen port, och markisen vid dörren hänger kvar under fronten.
* **Låga gaveltak faller åt sidan i en fri ände.** Där inget lika högt hus står intill stack hörnet annars upp över husets eget tak som en lös skiva
  (`House.bare` och `pent` i `scripts/tally/fronts.py`). Här gäller det `omb_i0376`, `omb_f0320`, `omb_f0204` och `omb_f0214`.
* **`omb_f0331` har ingen front.** Den täckta gången vid `f0332` går tätt framför dess hörn.

| Hus | Vem | Vad fronten visar |
|---|---|---|
| `omb_f0149` | Dunstan Hobbe, byggmästare | en bunt plankor i lastbjälken |
| `omb_f0150` | Gile Crake, lagar broar | plankor och en stege upplagda under utkragningen |
| `omb_f0152` | Cobb Threefinger, smed | skylt med hammare, tänger, hästskor, kedja och spade |
| `omb_f0157` | Bertran Stott, murare | ett hugget block i lastbjälken |
| `omb_i0376` | Gile Brant, gatsopare | tre kvastar |
| `omb_f0315` | Sibbe Quern, brunnsvakt vid brunnen utanför | nya rep i rullar, och ett slitet |
| `omb_f0316` | Bertran Pike, passar badkaren | linne på tork |
| `omb_f0319` | Havise Rill, hjälper till i ett matstånd | skinkor, lök och örter |
| `omb_f0332` | Gude Dask, First Seat | en lång tygvåd från översta våningen |
| `omb_f0335` | Gile Rasp, milisman | spjut och sköld |
| `omb_f0203` | Bertran Clove, bryggare | skylt med ölstop och ett fat i lastbjälken |
| `omb_f0206` | Sibbe Tarn, sätter tunnband | tunnband i olika storlek |
| `omb_f0214` | Ede Pell, lykttändare | tre lyktor, släckta |

En gårdsarbetare (`f0151`), en ugnsarbetare (`f0155`), en som tjänar i ett stall (`f0159`) och en dassrensare (`f0317`) bor också här. Deras hus visar inget yrke.

## Yrkena på gatorna som redan var inne · 2026-12-26 · tally

**Husen ser ut som de som bor där** (orkestratorns regel, efter wickmarkets förslag). Orkestratorn sa ja till de äldre gatorna, till 50. Vem som har
dörren står i `assets/world/homes.json`, och yrket i bladen under `lore/characters`. Formerna finns i `scripts/tally/trades.py`, och vem som hänger ut
vad i fältet `trades` i `scripts/tally/streets.py`.

| Gata | Hus | Vem | Vad fronten visar |
|---|---|---|---|
| The Cut | `omb_f0048` | Hamel of the Reach, bänkledamot | bänkens tygvåd, mindre än First Seats |
| | `omb_f0006` | Rohese Sedge, bänkledamot | samma tygvåd |
| | `omb_f0008` | Warin Bluehand, färgare | garnhärvor, blå av vejde och röda av krapp |
| | `omb_f0007` | Grigor Ashe, salthandlare | saltsäckar i lastbjälken |
| | `omb_f0040` | Renn Skep, gammal roddare | åror och båtshake |
| | `omb_f0038` | Averil Husk, fiskerska | fisk på tork |
| | `omb_f0014` | Petronel Mere, tunnbindare | ett fat i lastbjälken och skylt med hammare |
| | `omb_f0045` | Ansel Wren, gör baljor | tre baljor |
| | `omb_f0015` | Noll Rook, gör fat | tre kaggar i slingor |
| Mot Bellstand | `omb_f0186` | Hamel Sark, kock | slevar, panna och gryta |
| | `omb_f0192` | Averil Stott, gammal portvakt | spjut och sköld |
| | `omb_f0176` | Renn Tarn, kyrkvaktare | ljus i par |
| | `omb_f0199` | Colm Dask, skomakarlärling | skor och stövlar |
| | `omb_f0181` | Rohese Fitch, krukmakare | fyra krukor |
| | `omb_f0197` | Clemence Galt, kryddor | påsar, peppar och vitlök |
| Första bostadsgatan | `omb_f0377` | Ansel Rasp, hjulmakarlärling | ett kärrhjul |
| | `omb_f0382` | Sible Vell, låssmed | en stor nyckel och tre lås |
| | `omb_f0378` | Corin Hobbe, knivsmed | knivar och en sax |
| | `omb_f0394` | Havise Kett, säljer ägg | ägg på snören och en korg |
| | `omb_f0393` | Ede Brant, säljer mjölk | ok med två spannar |
| | `omb_f0380` | Colm Fenn, säljer frukt | äpplen och päron på snören |
| Cinder Row | `omb_f0146` | Petronel of the Row, bänkledamot | bänkens tygvåd |

**Osanne Sedge (`omb_f0044`) visar med flit ingenting.** Hon sköter pantdisken på Tallage, och där hänger de tre kulorna redan över gatudörren
(`src/city/tallage.rs`). Samma skylt på hennes hem skulle leda den som löser alibit till fel hus.

**Harne Road och The Needle har inga yrken att visa.** På Harne Road bor bara tjänstefolk och springbarn, och i The Needle ingen.

**Låga gaveltak faller åt sidan i en fri ände,** som på de nya gatorna: fyra hörn på The Cut, fyra mot Bellstand, två på Harne Road och två på första
bostadsgatan.

**På The Cut norr** bor två till. Rohese Ashe, saltfaktor (`omb_f0004`), har två saltpåsar under utkragningen i gränden. Lise Copp (`omb_f0005`) äger
pantbanken och visar ingenting, av samma skäl som Osanne.

## Lyktor på kvällen · 2026-12-26 · tally

Klockan 19:30 var gatorna nästan svarta, fast fönstren var tända, och de öppna bodarna var mörkast (bild, 930). Nu hänger det
lyktor på The Cut och på de sex östra gatorna med fronter. Cinder Row har sina eldar.

* **På järnarm, tre eller fyra per gata och sju på klockgjutarnas, som är längst,** där någon skulle ha en: vid krogen, brunnen, bryggaren, de stora portarna, och där en
  gata börjar eller slutar. De hänger minst 2,68 m över gatan i båda städerna.
* **I var tredje öppen bod** en liten under överliggaren, ovanför varorna och innanför bodens ram.
* **De tänds i skymningen** med Wickmarkets lyktor och **släcks när the Snuffing ringer klockan 21.** Efter tre minuter är alla ute.
* **Alla glas lyser, men bara de åtta närmaste kameran kastar ljus,** utan skugga. Därför kostar det lika mycket hur många
  lyktor gatan än har. Den sista av de åtta tonar ut innan nästa tar över, som fönstren gör.

| Gata | På arm | I bodar |
|---|---:|---:|
| `the_cut` | 4 | 11 av 34 |
| `cut_to_shambles` | 3 | 3 av 12 |
| `east_cut_to_bell` | 4 | 6 av 17 |
| `harne_road` | 4 | 7 av 22 |
| `east_residential_1` | 4 | 5 av 15 |
| `crookneck` | 3 | 4 av 11 |
| `bellfounder_spur` | 7 | 3 av 10 |
| `maren_to_bell` | 3 | 3 av 9 |

**Så är de gjorda.** `scripts/tally/lanterns.py` har en tabell med hus och önskat ställe på väggen, tar den närmaste plats där
inget annat hänger och skriver `assets/places/lanterns.tsv`. `src/city/hung_lanterns.rs` ritar dem i två nät per gata och tänder
dem, med Wickmarkets glas, vaxljus och styrka. Ingen ny materialsort. **Spaken är `CATHEDRAL_NO_LANTERNS=harne_road,the_cut`,**
eller `all`. Kvällen ritas i förväg med `look.py --sun lamplight`, och `--lanterns no` tar bort dem.

## Utkastet från 2026-12-19

**Område.** `east_residential_1` och `east_residential_2` fram till
`east_wall_road`. Utgå från X01 och X02. Undanta Bellstand, Ilvane,
namngivna gjuterier, klockgrändens fond och M1A:s själva husval. X03
på `bellfounder_spur` är motprov. Läs bara M5A och gemensam metod i
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/KVARTER.md`. Utgå från Cinder Rows
verkliga öppningar, Draper's Reach med ljus på djupet och Coswalds
bärande arbetsvåning, se respektive rubrik i
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/PLATSER.md`. Uttrycket här ska komma
från bostad och verkstad.

**Första leverans.** Lämna två måttsatta följder av rum, minst tre
sektioner per följd. Redovisa hus, kant, s, XZ, fri höjd och bredd,
siktmål, beslag, öppningar, infästningar och faktisk användning.
Stäm av mot M2:s karta över valda hus innan en form låses.

* Följ X01 (161,517 / −132,045) 32,59 m mellan `omb_f0383` och
  `omb_f0387` förbi 0384/0388 och vidare mot 0386/0389. Bredden är
  ofta 7,20 m. Vid X01_2 går mätstrålen ända till `omb_i0058`.
  Kan en gående hitta och använda sidodjupet? Visa vad som bär över
  öppningen och vad man ser först när man vänder in.
* Följ X02 (235,106 / −236,686) från 81,06 m mellan träffar till
  7,90 m vid `omb_f0290` och `omb_f0294`. Låt öppet gårdsarbete
  motivera en del av ytan. Pröva större omformning av kanten så
  verkstadens ingång får djup, försnävning och en tydlig ljussida.
  Behåll sikt och lastväg. X02_1 passerar vid `omb_f0405`. Kontrollera
  den nya sektionen och H15 innan fästen väljs.

**Bygg och följ upp.** Samma ägare från kartläggning till verifierat
resultat har denna spec, `/home/ran/src/rust/cathedralbevy/src/city/east_frontages.rs` och
`/home/ran/src/rust/cathedralbevy/src/city/east_frontages/` med egna prov. M2 ensam för in
gemensamma anrop. Avtala nödvändiga väggsnitt, kontakt med verkligt
väggliv, regn och eventuell ny mark före kod. Inget ingrepp i
`house_forms`, planfiler eller andra platsmoduler. Kontrollera belastning,
sikt på väg ut och tillbaka, skydd och skugga även i sidoljus. Låt
mark, sockel, tröskel och undersida bilda ett rum som faktiskt kan
beträdas. Ingen standardpassage att upprepa längs varje husrad.

Prova X01/X02 i gångläge, H01, H03 och H07. Skydda tvätt och balkong
i H05, dörr, kritvägg, skylt, service och gångbarhet vid möte. Kontrollera
nya kroppar, glipor, ledig luckbåge, sparläge, batcher och bildkostnad.
Låt en annan granskare gå H16 tillbaka, jämföra X03 och välja en egen
passage från en bostadsdörr. Rätta efter blind jämförelse i ögonhöjd.

Bilder och gångmått finns i `/tmp/cathedral-vertical-20261219-smRFIY/dev/cathedral-vyer-street01-ZvBuyZHd`
och `/tmp/cathedral-vertical-20261219-smRFIY/dev/sektioner-x.tsv`. En stråle i plan visar inte fri väg.
Endast M2 kör verifiering, spel och eventuell senare bakning.

## Första kartläggning · 2026-12-19 · par 32

**Beslutsläge.** Köad. Måtten nedan beskriver den tidigare gatan. M1A:s
faktiska husval och M2:s integrerade karta och omprov återstår. Inga
byggytor, fästen, ändrade gränser eller prototypmått är valda. Ingen
spelkod, körning eller bakning i detta led. Bara X01 och X02 är försök.

* Egen arbetskopia på `6f7ed5a` är
  `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader`.
  Aktuell husplan och gatulinjer kommer från
  `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/lore/places/ombreval_buildings.json`.
  De rekonstruerade A-raderna i
  `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/M5A-mark-A.tsv`
  ger markkanter, hörn och dörrnoder. En närmaste kant kan dela den
  träffade ändpunkten med långsidan. Följ båda ändarna längs hela överlappet.
* För befintliga kroppar och vägar används
  `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/assets/world/collision_footprints.json`,
  `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/assets/world/navigation.json` och
  `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/assets/world/navigation.bin`.
  Ståplatsernas förbindelser finns i det rekonstruerade utdraget
  `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/M5A-staplatser.tsv`.
* Hänvisningarna till bilder och gångmått i uppdragstexten ovan är historiska.
  De ursprungliga gångtabellerna och sparlägena saknas i den återställda
  bildbasen. Rekonstruerade vypositioner och snitt finns i
  `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/M5A-vyer.tsv` och
  `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/M5A-snitt.tsv`.
  Bildregistret `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/bildbas/register.tsv`
  skiljer fem styrkta byteoriginal från 17 bevarade visningsbilder.
  Registrets sökvägar avser arkivet. Bildkopiorna finns under
  `/home/ran/tmp/cathedralbevy/underlag/evidence/v5a/bildbas/`.
  Vid den tidigare granskningen av 22 utvalda M0-bilder var det morgon
  i X01–X03, H01, H03 och H05, mitt på dagen i H07, H15 och H16.
  20 med kropp Y 0,902 och öga
  Y 1,552. H03 och H05 behöver sparad kropp. H16 är en förskjuten
  retur över en del av H01. Övriga returer nedan är läsning av plan och
  omvänd bildföljd. Verkliga steg med vänd blick återstår hos M2.
* XZ i meter, +X norr och −Z öster. `f0388` betyder `omb_f0388`,
  motsvarande för `i`. `k1/6,40` betyder kant 1, nollbaserat, s 6,40
  från ursprunglig kantstart. D avser dörrnod. t från första gångläget
  längs blicken, w positivt åt höger. Vid retur minskar t.
  Vänster/höger i tabellerna avser respektive angiven framriktning.
  Asterisk på en station betyder kompletterande plansnitt utan bild.

**Läs snitten som förprov.** V + H är avstånden tvärs blicken till första
husplan vid fot och öga, inklusive fasadplanet över ett hål. Motsvarande
markprismor träffas där. Dörrens smyg går vidare 0,12 och glaset 0,15.
Foder, beslag, stolpar, last och människor prövas särskilt. Mitt är
intervallets längd mellan första hinder utvidgade med spelarens axelräta
halvmått 0,35 + 0,002 per världsled. Det ger ett tak för rörelsen på just
den linjen. 3,15 och 6,30 anger väggavstånd strax över banden i gamla
husskalet. Höjd avser lägsta kända fasta täckning över mittlinjen från
mark Y 0. Öppet betyder ingen korsande kropp funnen där i hus- och
galleriplanen. Kontrollera även tyg, skylt, rep, utsprång och hänglast.

Himmel är 180° minus största höjdvinkel på var sida i ögats tvärplan,
uppskattat från äldre utkragningar och vanliga sadeltak med takfot
och vindskiva. Under galleriet täcks lodlinjen.
Skorstenar, tvätt, övriga detaljer och specialbyggnader behöver jämföras
i bild. En smal kil kan ge en stor vinkel i precis ett snitt. Mät också
synlig himmel ett steg på var sida. För siktmål används husens
planhörn och 70° vertikalt synfält vid 16∶9, cirka ±51° i ögonplanet.
Angivna passager av bildkant eller hörn är söklägen för omprovet.
Skilj första synliga kant från första igenkänning med folk i vägen.

### X01 · från skugga förbi magasinet till kröken

`east_residential_1`, 17,35° fram, −162,65° åter. Stenstråk 3,80.
Skugga vid nyckelskylten och en tvättlina i ljus, ljus duk på andra
sidan, tät träundersida, en ljus skåra till höger och till sist ljuset
över stenarna framför den mörka svängen. De gående döljer periodvis
hela botten av motivet. Låt det låga ljuset och den synliga gaveln
leda vidare även när man väljer bort sidovägen.

| Station, t | Kropp X / Z | V hus k/s · H hus k/s | V + H | Mitt | 3,15 / 6,30 | Höjd · himmel |
|---|---|---|---|---|---|---|
| X01 0 | 161,517 / −132,045 | f0383 k2/2,99 · f0387 k0/2,72 | 3,60 + 3,60 | 6,32 | 6,86 / 6,52 | öppet · 27° |
| X01_1 10,93 | 158,257 / −142,478 | f0384 k2/2,36 · f0388 k0/2,87 | 3,60 + 3,60 | 6,32 | 7,20 / 7,20 | öppet · 57° |
| Galleri* 18,75 | 155,93 / −149,94 | f0385 k2/8,32 · f0388 k0/10,68 | 3,60 + 3,60 | 6,32 | 6,86 / 6,52 | 4,42 · täckt |
| X01_2 21,73 | 155,037 / −152,783 | f0385 k2/5,34 · i0058 k0/9,83 | 3,60 + 34,72 | 37,44 | 37,64 / 36,96 | öppet · 81° i kilen |
| X01_3 32,59 | 151,797 / −163,152 | f0386 k2/6,25 · f0389 k0/10,22 | 3,60 + 3,60 | 6,32 | 6,86 / 6,52 | öppet · 31° |

**Upplag och entréer.** Skydda tvätten f0387–0383 vid t 2,64,
fästen Y 4,00 och 4,30. Galleriet står redan tvärs gatan före springan.
Upplagen möter f0385 k2 vid (152,49 / −148,87) och f0388 k0 vid
(159,36 / −151,01). Däcket går ungefär t 17,50–20,00, Y 4,42–4,68,
skiffertaket t 17,20–20,30 med krön Y 7,17. Vid omprov ska hela
däcksänden och bröstningen jämföras mot överfönstren s 8,71 på f0385
och 8,97 på f0388, inklusive utkragning och fönsterbänk. Deras projektioner
ligger nära eller inne i upplaget. M1A/M2 avgör kontakten. Inget dubbelt
galleri eller nytt stöd i springan.

Bevara D2193 f0383 k2 med skylt, D2194 f0384 k2 med duk och säckar,
D2195 f0385 k0, D2196 f0386 k3 och angöringen till D2200 f0387 k3.
Magasinets D2201 f0388 k0 s 6,54 och handelsbodens D2202 f0389 k0
s 5,90 ligger på var sin sida om avstickaren längs samma gatufront.
Båda har fasta blad i denna bas. Dörröppningarnas mitt lämnar
bilden vid t 11,71 respektive 25,38, från andra hållet först D2202
vid t 31,17 och sedan D2201 vid t 17,50. Behåll låda och säckar vid
D2202, tillgång till D2203 på f0390 och utblick mot f0391 k3
s 0,37. Bevara ljus över kröken från båda gångkanterna.

#### Sväng vid X01_2 · −72,65° in, 107,35° ut

| Station, w | Kropp X / Z | V hus k/s · H hus k/s vid ingång | V + H | Mitt | 3,15 / 6,30 | Höjd · himmel |
|---|---|---|---|---|---|---|
| Springa* 10 | 164,58 / −155,77 | f0389 k3/8,82 · f0388 k1/6,40 | 0,648 + 0,587 | 0,353 | 1,235 / 1,235 | öppet · 2,3° |
| Gård* 25 | 178,90 / −160,24 | i0505 k3/8,72 · i0237 k1/1,52 | 3,88 + 11,89 | 14,89 | 15,77 / 15,77 | öppet · 97° |

* f0388 k1 från (158,648 / −153,296) till (170,659 / −157,049),
  s 0–12,584. Mitt emot löper f0389 k3 baklänges s 15,223–2,639
  från (158,280 / −154,474). k0 på f0389 delar hörnet. Hela
  överlappet t 21,14–22,37, w 3,60–16,18 har 1,2346 m mellan väggar.
  På vänster sida fortsätter k3 till w 18,82. Mellan vindskiva och
  taksprång återstår i plan cirka 1,2346 − 0,32 − 0,55 = 0,365 m.
* Högst 0,5346 (cirka 0,53) för kroppsmitt före snedställning och marginal.
  Projektionen
  0,352 × (0,9545 + 0,2983) tar 0,441 på varje sida. Vid w 10 återstår
  0,207 åt vänster och 0,146 åt höger på den valda linjen. Endast en
  i taget. Vänta på gatusidan eller ute på gården efter båda hörnen,
  utanför väg till ståplatser. Springorna f0387–0388 (0,828) och
  f0389–0390 (0,614) är smalare än spelarens svep på 0,882.
* Skydda f0388 k1 nedre fönster s 4,04 och 8,35, övre 4,47 och 8,20.
  f0389 k3 har nedre s 3,47 / 7,32 / 11,25, övre 3,56 / 7,90 / 11,23
  och tredje 4,00 / 7,84 / 11,56. Luckor vid 7,32 och 7,90. Den nedre
  vid w 11,50, (165,82 / −156,83), sveper Y 1,56–2,54. Gångjärn
  0,145 ut plus blad 0,52 × 0,78 ger ungefär 0,551 vid rät vinkel.
  Det når in i spelarens axelhöjd. Mät även bänkens 0,14 utsprång
  vid Y 1,455–1,545. Håll hela slaget fritt under eskort, vila,
  omslag och återgång. Ingen ny arm, stolpe, pall eller överbyggnad här.

**Fem ståplatser.** f0388 k2 har längd 13,074, nedre fönster
s 4,05 / 8,56 och övre 4,61 / 8,75. Skydda kontakten mellan
väggen och `rp_omb_f0388_e2_c0` på k2, s cirka
1,63 / 3,45 / 5,51 / 7,40 / 9,46. Från (172,375 / −155,875) går
grafvägen via (170,875 / −157,625), (165,875 / −156,375) och
(158,125 / −153,625) till nod 9045 (157,875 / −153,375).
Vid mellanpunkten närmast luckan är väggavståndet 0,451. En spelare
exakt på den linjen har cirka 0,010 kvar före beslag. Behåll hela
förbindelsen inklusive 9044 och 9046. Jämför NPC och spelare separat.

**När ser man in?** Gatans två hörn försvinner ur rakt-fram-bilden
vid t 18,24 och 19,48, på retur vid t 25,27 och 24,03. Vrid blicken
åt höger på väg ut och vänster på väg tillbaka. Genom springan kan
samma punkt på i0058 k0 s 9,83 ses omkring t 21,07–22,45. Först
skymtar vägg. Vid w cirka 8,47 öppnas sikten till fönstret s 7,84.
D2683 på s 5,71 kommer fram kant–mitt–kant vid w 12,39 / 13,12 /
13,61. Mitten lämnar bilden vid w 31,31 om man går rakt. Se även
bostaden i0237 D3222 snett åt höger när den kortare väggen tar slut.
På återvägen ska f0385 synas mellan hörnen före valet av nästa
gaturiktning. Jämför samma blick från båda sidor av den fria bredden.

**Gångförslag för omprov.** Följ X01_2 via (177,95 / −159,94),
(177,09 / −152,62), (181,92 / −132,13), (163,31 / −126,32) till X01,
cirka 78 m runt magasinsparet. Vägen passerar bakom f0388 och f0387
och går ut förbi gaveln vid D2200. Den kan även tas utifrån om
någon är på väg genom springan. I nuvarande bakade 0,25 m-rutnät
ligger stickprov längs linjen på gångyta. Utvidgade husplan lämnar
passage. Gå hela vägen och vänd med last och folk. Kontrollera även
f0387 k2/k3, bostadsplatserna vid i0237, sidan mot i0505 och trappan
bortom. Inget fäste i utfyllnadshusen. Detta är en möjlig omväg på
befintlig mark, ännu ingen verifierad ny väg. Kontrollera särskilt
lyftet över f0387 k3 s 6,49. Äldre beräkning ger hängpunkt i plan
(170,44 / −130,04), lastens underkant Y 4,95.

### X02 · korsningen och ingången till verkstaden

`east_wall_road`, −8,75° fram och 171,25° åter. Stenstråk 4,50 korsar
`east_residential_2` med 3,80 vid nod 198 (237,875 / −254,875),
t cirka 18,40. Den bara marken vid starten hör redan till
`north_east_parish`. Lämna kyrkans sida, korsningen, sikten över den
och möjligheten att vända med last öppna. Hög sten till vänster,
det låga taket i skugga till höger och den ljusa fortsättningen
längs husen är värdefulla. Behåll riktningen mot f0296 k2 s 3,97.
På returen möter mittstrålen `reserve_church_north_east` k0 s 13,24
bara 7,96 m bortom X02.

| Station, t | Kropp X / Z | V hus k/s · H hus k/s | V + H | Mitt | 3,15 / 6,30 | Höjd · himmel |
|---|---|---|---|---|---|---|
| X02 0 | 235,106 / −236,686 | i0397 k3/1,12 · f0399 k1/2,68 | 34,63 + 46,43 | 80,19 | 80,37 / 79,68 | öppet · 151° |
| X02_1 11,20 | 236,810 / −247,753 | f0405 k3/7,24 · f0401 k1/8,31 | 25,07 + 25,14 | 49,35 | 49,87 / 49,53 | öppet · 141° |
| X02_2 22,26 | 238,494 / −258,687 | f0406 k2/3,33 · f0404 k1/0,46 | 46,88 + 20,56 | 64,39 | 67,10 / 66,76 | öppet · 150° |
| Låga huset* 29,50 | 239,59 / −265,84 | f0290 k2/5,43 · f0293 k0/5,55 | 3,95 + 3,95 | 7,10 | 7,90 / 23,92 | öppet · 71° |
| X02_3 33,26 | 240,167 / −269,556 | f0290 k2/1,67 · f0294 k0/0,88 | 3,95 + 3,95 | 7,10 | 7,90 / 7,90 | öppet · 51° |

**Var smalnar gatan?** Redan från X02_2 fyller mynningen vyn. Högra
väggen börjar vid t 23,95 på f0293, vänstra vid t 27,55 på f0290.
På högersidan slutar f0293 vid t 31,73 och f0294 tar vid t 32,38.
Över Y 6,30 i det extra snittet träffas nästa vägg på f0404.
Sadeltaket på det låga huset finns emellan. Bevara ljus över den
sidan. Mellan f0294 k2 och f0404 k1 är det som minst 0,587.
Lämna även den vinklade förbindelsen D1812 f0293 k2 till D2290
f0404 k1 samt D1815 f0294 k1 fria.

**D1806 är en genomgående länk.** f0290 k3 löper från (235,391 /
−264,521) till (224,748 / −266,158), längd 10,769. Dörrens mitt
s 5,384 är (230,07 / −265,34), nod 1806 (229,875 / −264,625)
ligger 0,74 ut och 0,08 i kantriktningen. Verklig öppning
s 4,709–6,059, Y 0–2,50. Behåll stensteget ut 0,38 till Y 0,095,
överstycket till Y 2,64 med halvbredd 0,795, indraget, bladets 89°
inåt, handtag, ljus och bakomliggande rum med 1,68 djup från sätet.
Kontrollera detta med aktuellt blad och verklig mark.

* f0290 k3 har i den äldre planen nedre fönster s 3,75 / 7,30,
  Y 1,54–2,56 och övre s 3,68 / 7,51, Y 4,525–5,875. Nuvarande
  gråsten har inga luckblad här. Pröva likväl luckslag enligt slutlig
  öppningsplan. Räkna även med fönsterbänk och utsprång. Gamla
  taksprånget 0,55 når ungefär Y 6,30 vid ytterkant.
* Tunna s 3,24 vid (232,10 / −264,47) och låda s 7,77 vid
  (227,62 / −265,16) står 0,55 ut från väggen. Nod 8787 ligger bara
  cirka 0,38 från lådans centrum. Jämför faktisk visuell överlappning
  med oförändrad bas, även när kartan ger fri passage. Håll även hela
  sträckan fram till steget fri när någon står i dörren.
* Från k3 till närmaste kant på bostadsgatans beläggning minskar det
  vinkelräta avståndet från 6,94 över 6,03 vid dörren till 5,13.
  Hörnet mot k2 har 1,70 till beläggningen på huvudstråket.
  Dra ifrån angöringen, sikt, möte och svängrum innan någon yta bedöms.
* Följ 6028 → 198 → 6029–6032 och båda anslutningarna 6040 och
  6055 via 198 → 302 → 6664–6669. Från 302 går 6677 → 6678 →
  1806 → 8787 → 1810 → 1809, vidare via 8797–8800 till D2291
  eller via 8796 mot D1807. Behåll också fem platser vardera på
  f0405 k0 och k2 med gångvägar till 2291 respektive 6671.

**Två ståplatser.** f0290 k2 har längd 7,371 med fönster på s 3,91
nere och 3,50 uppe. `rp_omb_f0290_e2_c0` på k2, s 1,49 och 3,55,
(237,625 / −270,125) och (237,125 / −268,125), ansluter till 6032.
Hemvägen från första går via (236,125 / −265,125) och (235,625 /
−264,125) till 1806. Följer spelarens mitt exakt de raka NPC-länkarna
skär linjen det utvidgade hörnet över cirka 0,31 respektive 0,18 m före
och efter den andra brytpunkten. Det är en skillnad mellan kroppar
att följa upp på basen. Prova även egen rundning från X02_3 via
(236,59 / −262,76) och (229,76 / −263,31) till 1806. Den håller
över 1,2 m kvar till utvidgat hus på de två första delarna före sista
angöringen. Gå båda vägar, väj för mötande och vänd utanför dörrbladet.

**Två sätt att hitta dörren.** Från X02 ligger öppningen redan inom
bild cirka 19° åt vänster. Den lämnar bilden kant–mitt–kant vid
t 19,49 / 20,04 / 20,58. Vid X02_2 krävs en vänstervridning.
På returen från X02_3 skymmer k2 tills k3 passeras vid t 27,55.
Vänd sedan tillbaka mot k3. Från H01 öppnar f0293:s hörn i stället
sikten till samma dörr vid t 6,65 / 7,58 / 8,50 längs H01.
Mitt i smygen på 0,12 djup nås omkring 8,17. Vid sned blick
kan den stängda dörrens handtag döljas av närmaste smyg ända till
cirka 22,8. Gå åt sidan vid korsningen. Jämför när spelaren faktiskt
kan skilja dörren från D2291 på den andra verkstaden längre fram.

### Vad de två försöken behöver visa

Tre lästa original ger olika ledning för östra stadens torra gårdar,
åkarfolk, hushåll och mindre metallhantverk.

* I `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/lore/inspiration_images/places/cinder_row/cinder_row_001.png`
  läses arbetet genom den tjocka stenkanten, det öppna väggpartiet,
  den utställda luckan och ljuset på arbetsytan innanför. Behåll
  tröskelns djup även när man passerar tätt intill från sidan.
* I `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/lore/inspiration_images/places/the_drapers_reach/the_drapers_reach_001.png`
  skiljer en sned ljusstrimma den mörka, täckta kanten från rummet
  längre in. Använd dagsljus genom en verklig öppning till gården.
* I `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/lore/inspiration_images/places/coswalds_yard/coswalds_yard_001.png`
  går det att följa lasten från hög gavel över strävor ned i stenfot
  och se förbi den låga bänken. Låt det som förvaras torrt och det
  som måste kunna köras in ta olika plats i sektionen.

**X01, hushållens baksida.** Undersök den öppnare gården utanför
magasinets bakre hörn först. Från X01_2 är vid w 25 bara t cirka
20,82–22,59 synligt mellan de två hörnen, kring (178,90 / −160,24).
Se om en kant av en ljus, öppen lastplats kan anas där utan att ta
bort sikten till i0058. När man har passerat skåran ska det gå att
välja mellan att fortsätta till bostaden och att svänga runt magasinet.
Pröva en högre torr avsats för sortering av hushållens leveranser
med tillträde från gårdens breda sida. Jämför med en lägre avtrappning
där varorna lämnas och gången fortsätter i marknivå. Låt den som tar
nivåskillnaden se tillbaka mot den smala vägen, med synlig undersida,
upplag på sten och öppet ljus över mötesytan. Håll de fem platserna
och stråket framför dem fria. Avvisa en lösning som gör springan till
enda väg förbi ett nytt hinder eller skymmer ljuset när man går förbi.

**X02, verkstadens arbetsgård.** Undersök sidan bortom D1806 mot
k0 utanför f0290. Vid k3 s 9,00 (226,50 / −265,89) går redan
8787–1810 bara 0,61 ut från väggen. Bostadsgatans kant ligger drygt
5,4 m bort. Den befintliga vägen behöver följas förbi hela hörnet.
Pröva om en kort fristående sidolänga kan fånga upp den sneda
gatulinjen, med en öppen plats för tillpassning av vagnsbeslag, dagsljus vid
arbetsbänken och torr förvaring ett steg upp på insidan. Ett avskuret
hörn kan ge vägen till D1806 en tydlig inramning från båda gatorna.
Jämför med en indragen länga som ger större vändrum
framför verkstaden. Låt den som går under tak se vidare till lastvägen
och den ljusa låga sidan. Avvisa båda om gångtrafik tvingas över
lastytan eller ingången försvinner tidigare. Ny tvärbro skulle stänga
ljussidan och saknar andra höga upplaget vid f0293.

På båda platserna ska dörr och fönster finnas kvar i faktiskt skuren
vägg. Låt en eventuell ny arbetsöppning gå genom den egna längan med
riktigt golv, innerkant och genomlysning. Bevara befintliga dörrars
funktion. Inga nya låtsasingångar, skyltmål eller NPC-mål. Följ
bärningen från last över bjälke och sträva till nött stenfot, avsluta
gruset i fog mot tröskeln och led dropp utanför gång och väntplatser.
En användbar avsats måste ha verkligt stöd, fri undersida och säker
återväg. Pröva med M2 även när ytan är liten.

### Närliggande gångvyer och motprov

* **H01 → H01_2**, 80° från (266 / −251,4). Skuggig infart mellan
  f0401 k2 s 3,01 och f0404 k0 s 0,84. Bredd 7,20, kroppsmitt
  6,39, övre 6,52 / 5,84. Efter 12,53 m är träffarna 89,75 isär
  vid (253,661 / −253,577), efter 25,73 m 101,85 vid
  (240,663 / −255,869). Bevara sikt både tvärs korsningen och till
  låga f0293. Återvänd hela vägen med −100°.
* **H15**, (220 / −254), 98° och −82°. Tvärmåttet 54,15 säger lite
  om f0405. Mittstrålen når k3 s 5,78 efter 7,58 m. D2291 sitter
  på s 7,876 vid (211,83 / −250,96). X02_1 skär nära dörrkanten
  på s 7,24. Bevara fri sikt till dörr och takkant i H15 samt mot
  f0293 vid vändning. M1A prövar ny gavel på f0404 och indragen
  tredje våning med sidotak från Y 6,47 på f0405. Utfallet är öppet.
  Jämför med befintliga två våningar och kontrollera V04/V05 vid
  (205,60 / −253,04) med M2.
* **H03**, (193 / −79), −137° och 43°. f0378 k0 s 6,27 mot
  f0377 k2 s 3,14. Sned bredd 6,39 + 0,86, normal 7,20,
  för mitt 6,26 varav 0,37 åt höger. Bevara kritläget som faktiskt
  visas vid bostad `p007h` D2180, lådor, lucka och vyn mot trappan,
  stenhus och nästa gavel. Även D2181 på f0378 k2 ska nås.
  Vänd från den ljusa öppningen mot f0279 k2 och gå in mot kritväggen.
* **H05**, (182 / −275), 71° och −109°. Strålen på 35,72 mellan
  i0203 och i0185 missar tvätten. Cirka 8,59 m fram ligger linan
  vid (173,41 / −276,44) över gatan, mellan f0409 k2 och f0413 k0,
  fästhöjder cirka 4,00 och 3,90. Bevara båda ändarna, hela tygets
  rörelse, ljuset mellan husen, balkongdjup, utsprång, luckor och
  galleri längre fram. Behåll D2295 och D2304. På vägen tillbaka
  ska tvätten träda fram ur skuggan under galleriet i riktning mot f0401.
* **H07 → H07_1**, 71° och −109°, (160 / −283) till
  (146,513 / −287,643). 7,21 mellan f0411 k2 s 10,87 och
  f0414 k0 s 6,04. Efter 14,26 m f0412 mot f0415. Gå under
  f0411–f0415, bevara D2299 och verkstadsvaror. Behåll fond
  och handlingsutrymme för `named_bellfounders_5` k2 D655.
  På återvägen jämför när tunnan och säckarna vid D2299 går att
  urskilja mellan galleriet och tvätten.
* **H16 → H16_1**, annan granskare, −100° från (253 / −254) till
  (265,995 / −251,707). Mitt på dagen går 90,19 över i 7,20 med
  2,16 / 5,04 efter 13,20 m. Kontrollera ved och lådor vid D2290
  (`p00a7`), stöveln vid D2258 på f0401 k1, galleriet f0401–0403
  och tvätt f0402–0399. Jämför mot 80° efter vändning. Slutpunkten
  avviker 0,31 i Z från H01.
* **X03 → X03_3**, enbart motprov på `bellfounder_spur`. −74,36°
  till (225,003 / −400,540) och 105,64° tillbaka, 32,66 m.
  8,40 blir 25,30 i X03_2, där högra strålen når i0355 men spelarens
  svep når f0331 redan efter 3,87. Jämför befintlig mörk passage
  mot starkt ljus, balkong och låga i0271 med X01. En ny identisk
  följd i öster faller i jämförelsen. Ingen ändring här, vid
  Bellstand, Ilvane, gjuterierna eller klockgrändens fond.

### Överlämning före måttsatt prototyp

| Part | Ansvar och underlag för nästa beslut |
|---|---|
| M1A | Husens skal, öppningar, utkragningar, gavel, tak och höjdval. Lämna faktiskt utfall även för oförändrade värdar, särskilt f0385/0388 vid galleriet, f0388/0389 vid springan, f0290 k2/k3, f0293/0294 och f0401/0404/0405. |
| M2 | Samordna slutlig öppningsplan, kontroll av närliggande tjänster, ståplatser, fri volym, mark, eventuell bakning och regn. Enda ägare av gemensamma anrop och körningar. Jämför samma bas med och utan M5A. |
| M5A | Bara yttre rumsförsök vid gårdssidan utanför f0388 k2 och utanför f0290 k3 mot k0. Skydda varje befintligt hörn, dörr, upplag och väg. Ingen byggyta tilldelad ännu. |

Använd `HouseForms::get` för ändrade hus och `face_at(id, kant, s, Y)`
även för oförändrade hus. Övre bandet gäller på våningsgränsen.
Pröva hela kontaktytan över alla berörda band mot slutliga skärningar
efter `refine_openings` och `homes.mark`. Vid `None`, kantöverskridande,
hål eller delvis saknat upplag utgår hela beroende delen. Ett mittprov
räcker inte. Pröva separat foder, luckslag i mellanlägen, fönsterrum
1,50 bakom glas, karm, takfot, sidotak, skugga, rörlig last, balkong,
linor och skyltarm. En part per skarvsida. Inga ändringar av
`house_forms`, andra platser, husplan, simulering eller registrering.

Nästa underlag till M2 efter faktiska husval och omprov är måttsatt
plan och snitt per alternativ med hus, k, s-intervall, XZ-hörn,
Y under/över, bärning, öppning, dörrnod, gång- och siktyta samt
motsvarande bild i båda riktningar. Lokal analyscommit före inkoppling
och kod. Invänta separat samordning. Nu ändras bara
`/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/features/vertikalitet/M5A_ostra_husrader.md`.
Planerade sökvägar för senare egen kod och egna prov är
`/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/src/city/east_frontages.rs`
och `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/src/city/east_frontages/`.

### Prov att samordna med M2 · ännu inte utförda

1. **Rörelse och kontakt.** Sammanhängande gång i båda riktningar,
   med sidosteg från båda kanterna. Jämför före, vid och efter varje
   siktgräns i små steg. Anteckna första och sista igenkänning med
   verkligt XZ, öga, vinkel och synlig del. Mät fri väg för kropp
   ±(0,35 / 0,90 / 0,35), marginal 0,002 vid 120 Hz, uppsteg högst
   0,22. Prova snett, stopp, vändning, hopp, 8/12 m/s, mötande,
   kö vid dörr, hund, grepp och eskort. Kontrollera alla 5 + 2 platser
   både upptagna och tomma, hela vägen ut och hem. Utlös luckorna
   inom 15 m och passera 20 m igen. Mät genom hela slaget åt båda håll.
   Skilj basens egna klippningar från förändring. Jämför
   `swept_aabb_cannot_enter_a_rotated_prism`,
   `clearance_follows_the_rake_the_skew_and_the_body_through_a_turn`
   och `actual_ground_floors_at_boot_and_shoulder_height_clear_the_moving_shutters_and_doors`.
2. **Interaktion.** Prova D1806 vid ankomst, under dörrens rörelse och
   vid avfärd. H03 med och utan krita. Bekräfta att föremål, sikt,
   handtag och handel fungerar i fri luft och inte genom bjälklag
   eller vägg. Följ service och båda gamla vägarna till jämförelserummet.
   Kontrollera `the_door_you_see_is_the_door_you_walk_to`,
   `the_actual_house_cuts_yield_one_leaf_per_door_and_no_leaf_at_the_six_exceptions`,
   `the_public_way_is_longer_than_the_hoist` samt proven för
   `shutters`, `marks`, `shop_signs`, `window_candles` och `laundry`.
3. **Mark och sparning.** M2 jämför ordnade `solid_footprints_in_band`
   för Y 0,01–1,81 mot oförändrad bas. Stöd, trappa eller ändrad
   markkontur kräver särskilt beslut, isolerad kontrollbakning och
   ombakning hos M2 med granskning av konturer, celler, grafkanter,
   dörrar, hem, ståplatser och skydd. Varje skillnad måste förklaras.
   Följ `graph_matches_bitset`, `roads_are_walkable_end_to_end`,
   `every_named_place_is_reachable`, `every_door_is_reachable`,
   `resident_bake_capacity_connections_spacing_and_optional_metadata`
   och `slow::no_walkable_cell_is_solid`. Ladda privata kopior av
   gamla och nya lägen även på, under, bredvid och på väg genom
   ändrad yta. Kontrollera stöd, nåbar sida och pågående rutt vid
   varm och kall laddning. Följ
   `a_save_in_the_service_doorway_walks_on_identically` och
   `the_shipped_city_round_trips_through_a_save_slot_unchanged`.
4. **Ljus och väder.** Morgon, sidoljus, middag, skymning och regn.
   Pröva skugga samt regnträff, material, väta, dropp och hörbart
   skydd på båda sidor om takkant och i öppen springa. Mät ovanpå
   och under samma XZ. Kontrollera exakt öppning även när 2 m-rastret
   träffar grannens tak. Följ `named_cover_probes_and_open_square_are_classified`.
5. **Bildkritik och kostnad.** Bara M2 via ordinarie tjänst under
   40 %-taket enligt
   `/home/ran/tmp/cathedralbevy/vertikalitet/m5a-ostrader/features/vertikalitet/KORNING.md`.
   Privat, dolt och tyst. Jämför samma kropp, trafik och ljus i
   1920 × 1080. Ta om H03/H05 med `spara=1`. Kontrollera laddat
   motiv och separera uppvärmning, skymda bilder och dubbletter.
   Låt annan granskare gå H16, X03 och från egen vald bostadsdörr
   i blind A/B-ordning, med oförändrad ordning inom varje gång.
   Dokumentera försämringar per steg före avkodning, rätta och ta om.
   Använd inga reserverade slutsträckor. Redovisa trianglar, solider,
   material och batcher, `batched_city_keeps_render_entity_count_bounded`
   under 4 000 samt synliga byten vid vändning. Mät H01 två varv
   utan bildtagning under mätningen. Separera start och första dyra
   bild, rapportera p50/p95/p99, max, antal och andel över 100 ms.
