Status: 2026-12-30 · **Klar i develop:** gränden på muren och Maren's Slip (50), River Cartway och gården bakom tullmagasinet (51), oxen och seglet omgjorda (52). Sedda i spelet i båda städerna och mätta.
Utkastet från 2026-12-19 ligger på `vertical/m5b-sydgardar` och är skrivet före terrasserna. Det som gäller av det står sist här.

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
| Trianglar nära | 17 026 | 19 654 | 51 523–59 094 |
| Trianglar på håll, från 90 m | 654 | 1 100 | 3 479–4 165 |
| Mätt kostnad | inte mätt | inte mätt | 0,16–0,19 ms |

## Vad som är fryst efter nätbaket

* **Fryst:** nätens noder, dörrar, hem och invånarplatser, murarna och trapporna (`terrain/walls.tsv`, `stairs.tsv`), husens plan och de 2 595 hindren.
* **Gränden behöver inget av det.** Allt nytt som inte står vid väggen hänger minst 2,6 m över marken. Lyfthusets stolpar står på murkrönet, där ingen kan gå.
* **Ett undantag:** bänken, baljorna, veden och tunnorna vid väggen, högst 0,85 m ut, är nya hinder. De har kollision och står inte i någon väg eller på någon
  invånarplats (räknat på båda städernas nät, 47 och 48). De går med i den andra bakningen (`features/implemented/gangvagarna_bakas_om.md`).
* **Nockpannorna på lyfthuset** ligger med fötterna nere i taket på båda sidor (`seated_ridge` i `scripts/tally/frame.py`, som gavlarna på alla gator använder från 51). I den första packningen hängde de 3 till 5 cm över det, och eftersom spelet inte
  ritar baksidor såg man himlen genom själva pannan från trappans fot (998). Rättat till 50.
* **Fritt över trappan** under lyfthuset: omkring 5,5 m, och 3,7 m intill stolparna där strävorna går ner.

## Så är det byggt

* **En rad i `STREETS`** i `src/city/fronts.rs` och en i `RULES` i dess prov. Allt annat är samma kod som de andra gatorna.
* **Lyfthuset** är ett eget stycke som bara finns i den klättrande staden. Tre kroppar i `assets/places/river_west_lane.tsv` stoppar den som kommer åt
  stolparna, och under taket är det torrt. Provet `the_hoist_stands_on_the_wall_of_the_terrace` vaktar att det står på muren och att fatet hänger högt.
* **Galleriets två fönster** sitter i husets egen vägg, bakom lakanen. Rummen bakom dem går in genom hålet som våningen fyller, så provet
  `the_glass_is_in_the_frames` har en egen regel för dem. För alla andra fönster är kravet detsamma som förut.

## Kvar

1. Bygge, prov och bilder i spelet.
2. Mätning med och utan `CATHEDRAL_NO_FRONTS=river_west_lane` i samma jobb. Gränsen är 0,2 ms.
3. ~~Steg två: gården mellan de tre husen och tullmagasinet.~~ Skriven, se nedan.

# Maren's Slip

`reed_route` i planen: den branta vägen från Reed Postern upp till Maren's Green. Hamnens bärare går här med fisk och korgar, och de döda bärs hem den vägen.
Orkestratorn gav den utan förhandsbild (873). **Byggd i 50,** och bild har sagt ja till den i spelet (995, 998).

**Bara backen är med,** från (−306; −361) till (−281; −330). De övre 60 metrarna går mellan Alder Moorings och Eel Bridge, som redan är byggda (M6B). Reed Postern
hör till muren.

| Sträcka | Klättrande: passager, personer | Platt: passager, personer |
|---|---|---|
| Backen, nedre delen | 6–12, 2–4 | 23–36, 6–8 |
| Backen, vid svängen | 16–31, 5–10 | 25–37, 8–9 |
| Vid Alder Moorings (redan byggt) | 59–73, 23–24 | 38–129, 20–24 |

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0128`, en våning | Averil Skell, 52, röker ål och lånar ut pengar | **Ett rökloft:** sotiga bräder, en öppen lucka med ålar på stänger och spjälor överst där röken går ut. Tre ställ med ål på väggen. De var först för orange och såg ut som morötter; sedan bilds svar (916) är de mörkbruna med blank rygg, och några hänger snett |
| `omb_f0369`, två våningar | Gile Tarn, 63, garvare med trasig höft | **Ett torkloft:** höga bräder på tappar från stolpe till stolpe, några rader öppna, och hudar på tork bakom. Två hudar är uppspända i ramar på väggen. Nedanför en bänk, där Old Nan sitter med honom på kvällen, och ett barkfat |
| `omb_f0167`, en våning | Warin Underbridge, 27, kör åt andra och vill ha en egen kärra | **Kärran som inte är färdig:** ett hjul i lyftbommen, ett mot väggen, och flaket på ända bredvid |
| `omb_f0129`, tre våningar | Ingen. Handel | **Båtsmännens stänger** i repöglor under första våningen, med järn på fötterna, en bod och rep i bommen |
| `omb_f0130`, två våningar | Ingen. Handel | En vanlig front med bod och en korg i bommen |

* **De tre båtshakarna över dörren** hos Gile och de tomma krokarna hos Averil sitter på andra väggar och är orörda.
* **Gränden är smal,** 6,9 m mellan `omb_f0128` och `omb_f0130`. Fronterna går högst 1,25 m ut, så minst 3,9 m himmel blir kvar.
* **Averil har inget på marken.** Där är det fritt bara 20–25 cm ut från väggen, för alla går tätt förbi. Ålarna hänger platt på den.
* **Fyra nya hinder,** hos Gile och Warin. De står inte i någon väg eller på någon invånarplats (räknat på näten till 47 och 48, båda städerna) och går med i den
  andra bakningen.
* **Formerna** ligger i `scripts/tally/slip.py`. Inga nya materialsorter. Egen spak: `CATHEDRAL_NO_FRONTS=reed_route`.

| | Platt | Klättrande |
|---|---|---|
| Trianglar nära | 15 046 | 15 046 |
| Trianglar på håll, från 90 m | 466 | 466 |
| Mätt kostnad | inte mätt | inte mätt |

# Gården bakom tullmagasinet

Steg två för gränden på muren: baksidan av samma tre hus. Alla tre dörrarna vetter hit, så det är här de boende går ut och in. Orkestratorn bad om de två mest
gångna som återstod (svar på 910). **Finns i bygge 51.**

Räknat på näten i bygge 49: **32 passager av 11 personer i den klättrande staden,** 6 av 5 i den platta. Det är flest av allt som återstod söder om The Cut.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0361`, tre våningar | Ansel of Salorge, 33, köpman | **Ett öppet varugalleri:** småtunnor och balar ovanför räcket och ett rött tyg att titta på. Runt hörnet står **två tunnor under ett gammalt segel, surrat med rep,** de två av tio som inte kommer till vågen |
| `omb_f0362`, tre våningar | Ede Hobbe, 24, tvätterska | **Hamels stövlar** på en hylla vid dörren och **hans åra** på andra sidan. Han for till Salorge för två vintrar sedan, och ingen har flyttat dem |
| `omb_f0363`, en våning | Bertran Hobbe, 49, mjölnare, Edes far | **En utsliten kvarnsten** mot väggen vid dörren |
| `omb_f0451`, en våning | Ingen. Magasin | Ny takfot, inget annat |

* **Gången går tätt intill väggarna,** så allt utom tunnorna hänger platt. Tunnorna står i hörnet mellan två hus, 12 cm längre från vägen än provet kräver.
* **Husen har två fronter,** en mot gränden och en hit, som huset mellan Cinder Row och the Needle. Väggarna är 13 till 16 m isär.
* **Tvättlinan** från Edes hus till magasinet hänger kvar där den var.
* Egen spak: `CATHEDRAL_NO_FRONTS=bonded_yard`.

# River Cartway

`river_cartway` i planen: vägen från River Gate upp till The Cut. Allt gods från kajerna går den här vägen. **Finns i bygge 51.**

Räknat på näten i bygge 49: 29 passager av 9 personer i den klättrande staden, 151 av 40 i den platta.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0082`, två våningar | Corin Skell, 57, vaktmästare vid Bellstand, med ett knä som är slut | **Ett grovt handrep** i järnringar från dörren till hörnet. Vaktens hillebarder i ett ställ (en är ute), **rullan** med en pinne för varje man, och lyktor som väntar på kvällen |
| `omb_f0085`, två våningar | Corin Kern, 44, säsongsarbetare i ett delat hushåll | **En öppen svalgång med sängarna på vädring** över räcket. På en stolpe hänger rocken med den röda lappen på vänster ärm |
| `omb_f0087`, två våningar | Dunstan Rill, 23, repslagare | **Nya rep i härvor längs hela fronten,** och hjulet som tvinnar garnet vid väggen |
| `omb_f0090`, två våningar | Ewart Sedge, 35, köttförsäljare | **En halv oxe i lyftbommen,** två meter lång, med revbenen mot dem som kommer från porten, huggkubben, och korgen med det trasiga handtaget. Skinkor och lök under våningen |
| `omb_i0177`, två våningar | Aldith Skep, 76, fiskgumma som slutat | **Tre bärkorgar** som staplats undan, och en pall med ett enda äpple kvar att sälja |
| `omb_f0084`, `f0091` | Ingen. Verkstäder | Tunnband och en tunna i bommen. Smidda verktyg under den skylt med hammare som redan fanns |
| `omb_f0083`, `f0086`, `f0088`, `f0089`, `f0092` | Ingen. Magasin och handel | Bodar, balar, korg och rep i bommarna |

* **Vaktmästarens långa sida** mot River Gate, det första man ser av gatan, har fått bjälkar (`beside` i `streets.py`).
* **Balkongen på `omb_f0082`** som staden själv hängde upp försvinner, för fronten tar den väggen.
* **Lasten** hänger minst 4,2 m över gatan (kravet är 3,5 m).
* Egen spak: `CATHEDRAL_NO_FRONTS=river_cartway`.

| | Gården, båda städerna | River Cartway, båda städerna |
|---|---|---|
| Trianglar nära | 13 833 | 33 040 |
| Trianglar på håll, från 90 m | 264 | 1 379 |
| Mätt kostnad | inte mätt | inte mätt |

**Formerna** ligger i `scripts/tally/cartway.py`. Inga nya materialsorter.

# De sju sista bakgatorna

**Status 2026-12-31:** formgivna och packade i molnet ovanpå bygge 56. Ritade i Blender, **inte sedda i spelet och inte mätta.** De går in i bygge 57.

Varje gata har en egen rad i `BACK` i `scripts/tally/streets.py` och en egen fil i `assets/places`. Det som bara de som bor där skulle ha ligger i
`scripts/tally/backlanes.py`. Personerna och deras hus är **lästa** (`assets/world/homes.json`, `lore/characters`). Sakerna är **påhittade** där inget annat
står. Hus som inte nämns har vanliga fronter med last, bod eller svalgång efter vad huset är till för.

| Gata | Hus | Vem | Vad man ser |
|---|---|---|---|
| `reed_cross` | `omb_f0453` | Ansel of Harne, 27, visar pilgrimer runt | Den gamla slussen målad i fem fält mellan stolparna. I ett av valven finns vatten och en hatt, och en gul hand pekar dit. Handen har pekat på ett annat valv förut, och där syns den blekt |
| | `omb_f0454` | Krog, ingen boende | Gaveln av ett stort fat inbyggd i väggen, med ett fönster i och en tapp under |
| | `omb_f0455` | Tam Rud, 29, valkare | En gul dörr högst upp som alltid står öppen, och fyra trappsteg från den rakt upp i luften |
| | `omb_f0456` | Krog, ingen boende | Stamgästernas muggar på krokar under bjälken, en färg var |
| `river_east_lane` | `omb_f0366` | Ewart Lark, 18, hjulmakarlärling | Fällgar på formen: sex ribbor böjda i ånga runt pinnar, den ena utanför den andra som en regnbåge i trä. Den innersta är svart av ålder, den yttersta nyhuggen. En har slagit upp sig och pekar ut i gatan |
| | `omb_f0367` | Ansel of the Sluice, 31, utropare | En liten blå och gul predikstol framför fönstret, med ett tak som kastar rösten ner i gatan |
| | `omb_f0364` | Ewart Fitch, 27, dödgrävare | Församlingens bår på väggen, för den får inte plats i kyrkan, och bårtäcket på tork över den |
| `eelback` | `omb_f0169` | Tobin Alder, 17, båtfolk som hatar vattnet | En skorsten av nio bottenlösa krus på varandra. Vasstängerna över dörren fanns redan |
| | `omb_f0168`, `f0169` | Förråd, och Tobin | Tre spant ur en gammal pråm som stöttor mellan husen, högt över gränden |
| `cut_south_mid` | `omb_i0276` | Bertran Skell, 46, slaktarmästare | Horn av oxar på rad under första våningen, och det största med pannan i gaveln |
| | `omb_i0476` | Jos Rook, 70, ugnsarbetare som letar efter den som äger en höna | Ett litet hönshus på väggen med stege ner mot gatan. Hönan tittar ut |
| `river_ward_cross` | `omb_f0443` | Aubin Wren, 60, gör balkar, skålar och vikter | Fem vågar som hänger i varandra från gaveln, och varje är i jämvikt |
| | `omb_f0444` | Förråd | En slana för säckar från luckan snett ner över hela fronten |
| | `omb_i0507`, `i0232` | Gile Ashe, 10, och Clemence Husk, 40, båda med en lerfågel i fickan | De andra lerfåglarna i rad på bjälken, en av dem blå. En har flugit till Clemences hus |
| `cut_south_west` | `omb_f0449` | Ewart Tarn, 58, stadens vägare som ser allt sämre | Fronten i breda svarta och vita bräder, så att Ewart hittar hem |
| | `omb_f0359` | Dunstan Skell, 50, lånar ut pengar | En kista med tre lås i fyra kedjor över gatan, där hela kvarteret ser att ingen tar ner den |
| | `omb_f0447` | Ede Sedge, 37, säljer fisk, nötskal på ett snöre om handleden | Resten av nötskalen: en gardin framför hela fronten |
| `west_cut_link` | `omb_f0337` | Sibbe Hobbe, 41, bryggare | Den nya rökgången i tegel på stenar ut ur våningen, den som bräckte valvet hos bagaren Ansel Quern. Vid dörren tavlan med alla som är skyldiga |
| | `omb_f0339` | Petronel Crake, 47, ljusstöpare | Karet som skållade maken för fyra vintrar sedan, vänt upp och ner till tak över dörren |
| | `omb_f0347` | Gile Hobbe, 38, slipar linser | En blank tennplåt på arm vid varje fönster som kastar in ljuset |
| | `omb_f0341` | Rohese Crake, 17, lyktändare | Lyktor under första våningen |

**Hus utan egen form, med avsikt:** Corin Copp (`omb_f0442`) misstänks i fallet som följer med spelet, så huset antyder ingenting. Noll Mott (`omb_i0028`)
slaktar i smyg och har ingen skylt. Averil Quern (`omb_f0346`) och Jos Skep (`omb_f0336`) har vanliga hus.
Hos Jonet Galt (`omb_i0181`) går stadens egen gårdstrappa upp till en dörr i andra våningen. Fronten börjar därför först över den, med en svalgång där det hänger lin.
**Utan front:** `omb_f0338` och `omb_f0343` på `west_cut_link`. De har en våning, och golvet ligger nästan en meter under gatan i den klättrande staden, så
en front skulle hänga i huvudhöjd.

* **Inga nya hinder.** Allt som sticker ut hänger minst 2,6 m över gatan eller ligger inom 16 cm från väggen. Näten behöver inte bakas om.
* **Inget nytt material, ingen ny textur, inget högre hus, ingen ny person.**
* **Stadens egna tvättlinor, skyltar, tunnor, en gårdstrappa och en lyftbom** sitter kvar där de satt. Fönster och knän är flyttade undan (`kept` och `taken`).
* **Nytt fält i verktyget:** `tight` i `fronts.py` gör ett tak smalare där två sneda hus möts. Det är tomt på alla andra gator, och de 75 andra är oförändrade
  (`prov/samma.py`).
* **Spak:** `CATHEDRAL_NO_FRONTS=reed_cross,river_east_lane,eelback,cut_south_mid,river_ward_cross,cut_south_west,west_cut_link`.

| Fil | Trianglar nära | På håll, från 90 m |
|---|---:|---:|
| `reed_cross` | 8 487 | 448 |
| `river_east_lane` | 14 340 | 655 |
| `eelback` | 6 457 | 354 |
| `cut_south_mid` | 10 869 | 469 |
| `river_ward_cross` | 18 083 | 1 028 |
| `cut_south_west` | 31 888 | 1 248 |
| `west_cut_link` | 20 372 | 1 158 |

**Räknat ur spelets former i molnet:** 4 070 meshar (bygge 56: 3 934). Med de enkla formerna ritas 2 839 164 trianglar från Wickmarket (56: 2 841 348) och
1 984 698 från The Cut (56: 1 988 918), alltså inga fler än förut från de två mätplatserna. Tretton fönster till lyser på kvällen fast ingen bor i huset.
Taken i `roofs.tsv` är omräknade med `scripts/roofs/plan.py`: 46 hus har fått en front, och 34 grannar har fått tegel från en annan bränning.

## Hur mycket det gås på de södra bakgatorna

`south_inner_wall` och `tanners_slip` byggdes i andra delar, och de andra sju är byggda här ovanför. I ordning efter passager i den klättrande staden (näten i bygge 49, de mest gångna 50 metrarna av varje gata):

| Gata | Klättrande: passager, personer | Platt: passager, personer | |
|---|---|---|---|
| `reed_cross` | 22, 10 | 53, 31 | |
| `south_inner_wall` | 21, 9 | 205, 65 | går längs stadsmuren |
| `eelback` | 18, 24 | 11, 3 | bakom Eel Bridge |
| `cut_south_mid` | 13, 13 | 3, 1 | |
| `river_ward_cross` | 12, 4 | 279, 81 | bara tre låga magasin och ett handelshus |
| `tanners_slip` | 8, 3 | 64, 31 | husen är redan byggda (Tanners' Slip) |
| `cut_south_west`, `river_east_lane`, `west_cut_link` | 7, 7 och 3 | 105, 28 och 116 | |

# Ur utkastet från 2026-12-19

| Då | Nu |
|---|---|
| En låg, omgärdad arbetsgård i kilen mellan de tre gatorna | **Överspelat.** I den klättrande staden går två murar genom kilen, med 3 till 6 m fall |
| En fri korsning där ett lass kan svänga | **Överspelat** i den klättrande staden: tre av fyra vägar från korsningen är trappor |
| Den smala springan mellan `f0362` och `f0363` är en enkelpassage utan graf | **Ändrat.** I den klättrande staden går 26 passager om dagen där. Inget får sticka ut i den |
| Behåll kupolglimten från `river_ward_cross` | **Gäller.** Inget hus blir högre |
| Lämna tullmagasinet, kajen, Gaunt och Tanner | **Gäller** |
| Skydda vägen för Petronel Kerns grisar till Bertran och Renn Crake | **Gäller.** Deras väg är inte omräknad på de nya näten |
