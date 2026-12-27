Status: Förhandsbild pågår sedan 2026-12-26 på `vertical/t10-taken` (bellstand), till bygge 51. Ingen spelkod skriven · del 2 av [M1A](M1A_husformer.md)

# M1C · Taken

Alla 1 043 vanliga hus får i dag samma tak ur `add_building_roof`: ett rakt sadeltak med en skorsten, ibland två. Från Gradine,
Lanthorn, Bellstand och de stora trapporna ser man ner på dem hela tiden, och då ser de ut som klossar. Två stora hus är värre än så:
The Gaunts har ett platt lock, och Tallages magasin ett enda tak som är nästan lika platt (954, punkt 11).

## Vad som ska synas

Husets slag säger vilken form det får, den som bor där ändrar den, och husets nummer avgör resten.

| Hus | Tak |
|---|---|
| Magasin | lucka med bom över gatan, och låga ventiler av brädor på baksidan |
| Handelshus | tvärgavel mot gatan, eller två till tre fönsterkvistar |
| Verkstäder | långt lågt ljusinsläpp, eller en lucka |
| Bostäder | en eller två små kvistar, några utan |
| Värdshus och härbärgen | som handelshusen, oftare avvalmade, med tre pipor |
| Den som behöver ljus (väv, söm, skrivare, glas) | en rad fönster längs takfallet |
| Den som har stor eld (bagare, smed, bryggare, krukmakare) | tre pipor i grupp |
| Den som torkar (skinn, tvätt, fisk, rep) | öppna spjälor på baksidan |
| Murare, timmermän, köpmän och ämbetsfolk | välskött: nästan rak nock, inga lagningar |
| Daglönare, skräpsamlare och pilgrimer | mer svacka och fler lagade ställen |

* **Avvalmade gavlar** på en tredjedel av husen, mest bostäder, verkstäder och värdshus.
* **Nocken hänger** 4–26 cm mellan gavlarna. Vid gavlarna är den lika hög som i dag.
* **Lagade ställen:** några skift tegel av annan bränning, utan mossa.
* **Trettio namngivna hus** som ingen har byggt för hand och som har samma raka tak får det också: magasin, verkstäder och handelshus.
* **Tallages magasin:** tre sadeltak bredvid varandra med rännor emellan, lika höga som dagens nock.
* **The Gaunts:** fem sadeltak nedsänkta bakom murkrönet. Murarna är lika höga som i dag, så från gatan syns ingen skillnad. Två skorstenar
  är nya och når 1,2 m över murkrönet. **Orkestratorn avgör om de får stå kvar.**

## Regler

1. **Ingen nock högre än i dag** (användaren: husen får inte bli högre). Kvistar och tvärgavlar når högst nio tiondelar av takets höjd,
   och skorstenarna är inte högre än dagens.
2. **Inget tak genom grannens.** Allt nytt ligger innanför dagens takfot, utom bommen över en lucka. Där en grannes takfot når in under
   en kvist ritas den inte.
3. **Hus med front** (tally): nocken är rak och på dagens höjd 1,5 m in från en gavel med front. Ett hus med front på långsidan har ingen
   svacka alls. Ingen avvalmad gavel på en vägg med front, och inget som sticker upp närmare än 2 m från den. `fronts::on_street` säger vilka.
4. **Samma siluett på håll.** Bara det som är platt mot en vägg eller ett tak utelämnas bortom 120 m: karmar, lagade ställen, listen under
   en skorstens krön och små nockpannor. Kvistarna, gavlarna och skorstenarna finns kvar i båda formerna.
5. **Ingen ny kollision och inga nya materialsorter.** Krocken går som i dag till husets gamla nock. Den som flyger landar därför strax
   ovanför The Gaunts nya tak.
6. **Regnet slutar på de nya ytorna.**
7. **Högst 0,3 ms** i de värsta vyerna, mätt med och utan i samma jobb.

## Så byggs det i spelet

* **`src/city/roofs.rs`**, med prov i `src/city/roofs/tests.rs`. `Form::of(building)` räknar ut takets form ur planen, utan att rita. Samma form
  ritar taket, säger var nocken och skorstenarna är och hur högt taket är på en plats. `scripts/roofs/form.py` är förlagan.
* **`add_building_roof`** finns kvar för dem som bara frågar efter dagens höjd (fronterna, krocken).
* **Ritas i stadens egna nät:** tegel och skiffer i `roofs`, gavlar och pipor i `walls`, virke i `frames`, rutor i `windows`. Då kommer inget
  nytt ting till. Det små ritas med `MeshData::finely`, som `afar.rs` redan utelämnar på håll.
* **Regnet:** `cover.rs` räknar i dag med ett platt lock per hus, en bit över takfoten. Det frågar i stället formen om höjden, i rutor som
  `fronts::Roofs`.
* **Katternas platser** på nocken (`cats/perches.rs`) och röken (`smoke.rs`) får sina punkter ur samma form.
* **En rad hos gator:** `Before::dress` ger hela taket en ålder. Den behöver låta bli de lagade ställena, annars växer det mossa på dem.
* **Spak:** `CATHEDRAL_PLAIN_ROOFS=1` ritar dagens tak.

## Prov

* Ingen punkt på något tak är högre än dagens, för alla hus och i båda städerna.
* Inget nytt ligger inom en grannes takfot, och inget närmare än 2 m från en vägg med front. Motfall: samma hus utan regeln faller.
* Alla ytor är vända mot ljuset, och ingen kvist har ett hål. Strålar från gatan och från Gradine möter alltid en framsida.
* Den enkla formen och den fulla har samma kontur sedd från åtta håll, på några centimeter när.
* Regnet slutar på den yta som ritas, på en punkt per kvadratmeter tak.
* Virket i väggarna kommer inte upp genom de nya taken (`no_timber_comes_up_through_a_roof…` ställs om till de nya).
* Katterna och röken rör vid nocken och piporna.

## Trianglar

Räknat 2026-12-27 ur förhandsbildens form, med tallys nya fronter vid Gradine inräknade.

| | Hus | I dag | Nära | På håll |
|---|---:|---:|---:|---:|
| Vanliga hus | 1 043 | 38 174 | 186 857 | 107 587 |
| Namngivna hus med samma raka tak | 30 | 1 236 | 10 001 | 5 317 |
| Tallages magasin | 1 | 34 | 716 | 418 |
| The Gaunts | 1 | 10 | 750 | 450 |

Det ger 1 346 fönsterkvistar, 178 tvärgavlar, 290 luckor, 142 fönsterrader, 210 ventiler av spjälor och 346 hus med avvalmad gavel.

## Ordning

1. Prov med femton hus som syns från Gradines västra halva, samma vy före och efter, till orkestratorn och bild. Tallys sjutton hus med
   front är inte bland dem.
2. Samma vyer från Lanthorn (954) och T04 över hela staden. Ritade 2026-12-27.
3. Spelkod, prov och leverans till 51, tidigast efter ett ja på bilderna. Husen närmast katedralen går först om kostnaden inte räcker till alla.
