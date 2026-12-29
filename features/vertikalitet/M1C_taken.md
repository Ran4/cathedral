Status: Spelkoden är skriven till bygge 51 på `vertical/t10-taken` (bellstand), efter ja från orkestratorn och bild 2026-12-29. Inte byggd än · del 2 av [M1A](M1A_husformer.md)

# M1C · Taken

Alla 1 043 vanliga hus fick samma tak ur `add_building_roof`: ett rakt sadeltak med en skorsten, ibland två. Från Gradine, Lanthorn,
Bellstand och de stora trapporna ser man ner på dem hela tiden, och då såg de ut som klossar. Tre stora hus var värre än så: The Gaunts
hade ett platt lock, och Tallages magasin och tullhus var sitt tak som var nästan lika platt (954, punkt 11).

## Vad som ska synas

**Vart tredje hus har en annan form än ett vanligt sadeltak**, aldrig samma som grannen:

| Form | Vad det är |
|---|---|
| Tvärgavel | en gavel tvärs över huset, lika hög som taket, på hälften av husen rakt igenom så att den syns från båda sidor |
| Flygel | ena änden av huset har nocken på tvären, och resten av taket går in under den |
| Avtrappat | en del av huset har en lägre nock |
| Två tak | två sadeltak bredvid varandra med en ränna emellan, på djupa hus |
| Valmat | taket faller åt alla fyra håll |

* **Halvvalmade gavlar** på en tredjedel av husen, mest bostäder, verkstäder och värdshus. Valmen tar omkring halva gavelspetsen.
* **Nocken svackar** med husets ålder, den som ger mossan: några centimeter på ett välskött hus och upp till 60 cm på ett gammalt.
  Vid gavlarna är den lika hög som förut.
* **Teglet skiljer sig mellan grannar.** Färgerna är de sex som staden redan har. Varje hus får den som skiljer sig mest från grannarnas, och
  ett välskött hus får helst nytt tegel. På några gamla hus är ena sidan omlagd. Hus med front behåller sin färg, för fronten har samma.
* **Vad som står på taket** säger husets slag och den som bor där. Kvistarna är inte fler än i förhandsbilden som bild godkände (992).

| Hus | På taket |
|---|---|
| Magasin | lucka med bom över gatan, och låga ventiler av brädor på baksidan |
| Handelshus, värdshus och härbärgen | två till tre fönsterkvistar; den som eldar mycket har tre pipor |
| Verkstäder | långt lågt ljusinsläpp, eller en lucka |
| Bostäder | en eller två små kvistar, några utan |
| Den som behöver ljus (väv, söm, skrivare, glas) | en rad fönster längs takfallet |
| Den som torkar (skinn, tvätt, fisk, rep) | öppna spjälor på baksidan |
| Murare, timmermän, köpmän och ämbetsfolk | välskött: nästan rak nock, inga lagningar |
| Daglönare, skräpsamlare och pilgrimer | mer svacka och fler lagade ställen |

* **Trettio namngivna hus** som ingen har byggt för hand och som hade samma raka tak är med.
* **Tallages magasin:** tre sadeltak bredvid varandra. **Tallages tullhus:** två.
* **The Gaunts:** fem sadeltak nedsänkta bakom murkrönet, och två skorstenar. Murarna är lika höga som förut.

## Regler

1. **Ingen nock högre än förut** (användaren: husen får inte bli högre), och ingen skorsten heller, utom de två nya på The Gaunts.
2. **Inget tak genom grannens.** Allt nytt ligger innanför den gamla takfoten, utom bommen över en lucka. Finns det inte plats för den blir
   det fönster i stället.
3. **Hus med front** (tally): nocken är rak och på sin gamla höjd 1,5 m in från en gavel med front. Ett hus med front på långsidan har ingen
   svacka alls. Ingen valm på en vägg med front, och inget som sticker upp närmare än 2 m från den.
4. **Samma siluett på håll.** Bara brädor och karmar utelämnas bortom 120 m.
5. **Ingen ny kollision och inga nya materialsorter.** Krocken går som förut till husets gamla nock. Den som flyger landar därför strax
   ovanför ett lägre tak.
6. **Regnet slutar på de nya ytorna.** Takdropp räknas från takfoten.
7. **Högst 0,3 ms** i de värsta vyerna, mätt med och utan i samma jobb.

## Så är det byggt

* **`scripts/roofs/plan.py`** bestämmer varje hus tak och skriver `assets/places/roofs.tsv`: en rad för huset med de väggar som har front, en
  för varje tak och en för varje sak på det. `check.py` prövar reglerna och räknar trianglarna, och `draw.py` ritar förhandsbilder.
* **`src/city/roofs.rs`** läser tabellen och bygger samma former i stadens egna nät: tegel i `roofs`, gavlar och pipor i `walls`, virke och
  mörka rutor i `frames`. Inget nytt ting tillkommer.
* **`add_building_roof`** finns kvar för hus utan rad i tabellen, för krocken och för dem som bara frågar efter den gamla höjden.
* **En front som tabellen inte känner till** ger huset det gamla raka taket. Grenar kan alltså slås ihop i vilken ordning som helst, och
  `plan.py` körs om efteråt. Grenar som är på väg läggs till med `ROOFS_STREETS=<streets.py>`.
* **Regnet:** `cover.rs` frågar `roofs::Rain` om höjden på varje plats. Den som står under takfoten är fortfarande ute i regnet.
* **Lagade ställen** får sin ålder efter `gator::Before::dress`, så att det inte växer mossa på dem.
* **Spak:** `CATHEDRAL_PLAIN_ROOFS=1` ritar de gamla taken.

## Prov

`src/city/roofs/tests.rs`, för alla hus i tabellen:

* Ingen nock, takfot eller skorsten är högre eller når längre ut än på det gamla taket, och ingen bom är inne i en grannes hus.
* Alla ytor är vända utåt och ingen är tom.
* Ingen plats i huset är öppen mot himlen, och regnet slutar där teglet ritas. Motfall: det gamla platta locket.
* Bakom en front är taket som det var, 1,4 m in. Motfall: många av de andra väggarna har en valm eller en gavel där.
* En front som tabellen inte känner till ger huset det gamla taket.
* Samma eldstäder brinner som förut, och röken kommer ur piporna.
* Virket i väggarna kommer inte upp genom teglet.
* Nytt tegel har ingen mossa.

## Trianglar

Räknat 2026-12-29 ur tabellen.

| | Hus | Förut | Nära | På håll |
|---|---:|---:|---:|---:|
| Vanliga hus | 1 043 | 38 174 | 166 757 | 95 365 |
| Namngivna hus med samma raka tak | 30 | 1 236 | 8 577 | 4 605 |
| Tallages magasin | 1 | 34 | 660 | 366 |
| Tallages tullhus | 1 | 34 | 204 | 174 |
| The Gaunts | 1 | 10 | 702 | 460 |

Det är 139 hus med tvärgavel, 100 med flygel, 88 avtrappade, 54 valmade och 40 med två tak i rad, alltså 421. 316 har halvvalmade gavlar, en del av
dem på en flygel eller ett avtrappat tak. På taken står omkring 1 020 fönsterkvistar, 230 luckor, 100 fönsterrader och 140 ventiler av spjälor.

## Rättat till 52

Skrivet 2026-12-29 efter bilds dom över 51 (1060, 1065), inte byggt.

* **The old Gaunt house:** alla fem taken slutar nu på samma höjd. Förut låg två av rännorna i olika höjd, och genom steget såg man in under det
  högre taket. Under murens krön fanns också en öppen glipa på 8 cm runt hela huset.
* **De låga takljusen** har kinder och framkant av samma tegel som taket. Brädorna var upp till elva gånger ljusare än teglet, så från sidan
  syntes bara ett V. Det gäller alla 241 takljus på 209 hus.
* **Vindarna på Alder Moorings** har magasinens eget tegel, färg och mossa (`alder::tile_lofts`, `roofs::brush`).
* **Sökt på alla 1 076 taken** med 5,4 miljoner strålar från 15 grader och uppåt. Ingen annan springa hittades. Kontroll: Gaunt före rättningen
  gav 118 träffar på samma sökning, och nu 0.
* **Nya prov:** `nobody_sees_in_under_the_roofs_of_the_old_gaunt_house` och `a_low_light_is_hung_with_the_tiles_of_its_roof`.
* **Kör inte `plan.py` rakt av.** På den här grenen ändrar den hus vid Gradinen, för den känner inte till alla fronter. De två raderna för Gaunt är
  ändrade för hand, och skriptet ger samma rader.
