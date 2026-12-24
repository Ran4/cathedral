Status: 2026-12-24 · Första omgången finns i develop (40) och är sedd i spelet. Andra omgången, med torgets högra sida, är levererad på vertical/t10-wickmarket men inte byggd eller sedd i spelet. Kvar: fartmätning.

# M11 steg 4 · The Wickmarket, ljusstöparnas torg

Facit: `lore/inspiration_images/places/the_wickmarket/the_wickmarket_001.png` (dagen) och `the_wickmarket_002.png`
(kvällen). Den som kommer från Wool Gate ska gå in under ett mörkt valv där en ljusstöpare har sitt bord, och se ut över
ett trångt torg: utkragade korsvirkesgavlar till vänster, ett högt gavelhus mitt i blicken, en gångbro mellan dem och
Lanthorns ros över taken.

## Specen mot koden i dag (2026-12-24)

**Gäller** ur `PLATSER.md`, M11 steg 4: klungor med verkliga gavlar och lagerdjup, ett lågt hörn där man ser ljusstöparens
arbetsplats, fri riktning mot Gradine, kvällsljus från arbetet och inte från himlen.

**Överspelat:** kamerorna W01–W12 pekar på dagens tomma torg. Bara de nya kamerorna i leveransen gäller.

**Marken** är plan på 14,00 m i den klättrande staden från X −46 till 18 och Z 223 till 272. Gatan från Wool Gate faller till
13,0 vid Z 284. Norr om torget står en stödmur, och den stora trappan har sin fot vid (−12; 223).

## Vad som är fryst och uppmätt

* Alla i arbete på torget står inom 5,9 m från nod 14 (−17,4; 248,4). Brödkön går från (−13,1; 249,9) mot X 8,5.
* Fyra dukar är skydd i simuleringen: bröd, proviant, ljus och husgeråd, X −27..−11, Z 244,6..257,3.
* Kortväga gång (högst 30 m) går rakt över alla gångbara rutor. Västra halvan, X under −27, är nästan oanvänd.
* Dockteatern står vid (−22,45; 271,25) och ska synas från (−19,5; 271,25) och (−13,35; 272,6).
* Bredes ekipage går i den klättrande staden från (11,5; 261,75) via (−12,25; 272,5) till (−16,5; 277,75).
* Idonea Pell säljer vid (6,1; 236,4), (20,1; 240,1) och (4,4; 248,6). Lyktor står vid (−7,3 och −22,9; 239,1 och 254,7).

## Vad som byggs

| Del | Var |
|---|---|
| Vaxporten, ett hus över gatan | X −22,7..−12,3, Z 278..284,5, fri höjd minst 3,6 m |
| Ljusstöparens plats | eldstad och bänk under ett skärmtak norr om porten, X −22,8..−19,6, Z 273,8..277,5. I den klättrande staden 1,05 m längre in |
| Hörnhuset | vid (−25,5; 271,4), två utkragade våningar över en eldstad på stolpar |
| Våghuset | mitt (−4,0; 234,7), 7,0 × 7,2 m och vridet 28°. Stenkammare och öppna stolpar, tre våningar, brant gavel och tre takkupor |
| Ljusstöparraden | norra huset X −35..−25, Z 237..244, öppet i botten. Södra huset X −38,5..−28,6, Z 246..257,4 |
| Gångbron | mellan raden och våghuset, däcket på 6,5 m |
| Stånden | dagens tolv och Osannes, samma fotavtryck och kollision, olika tak och varor |
| Husen till höger | två hus på stolpar över diskar, X −9,3..1,7, Z 260..265,9, med gavlarna mot porten. De sluter torget till höger om våghuset |
| Mellan stånden | tre bodar utan egen plats i planen, två vagnar, tunnor, korgar, och spillt vax och strå på stenen |
| Rök | skorstenarna, och ånga från fem grytor |

Formen görs i `scripts/wickmarket` och ligger packad i `assets/places/wickmarket.bin`, med ljus och rökhål i
`wickmarket.tsv` bredvid. `src/city/wickmarket.rs` läser dem.

## Krav

* Varje gata i båda näten är fri i den bredd folk går, och varje ståplats ovan är fri. Allt fast under 2,5 m har kollision.
* Inget under 2,6 m hänger ut över gångväg.
* Från nod 14 syns trappan upp mot Gradine och hela rosen i båda städerna.
* Högst 0,2 ms mer per bildruta. Skugga bara från stomme, tak och väggar.
* Gatans sten och husens puts hör till `M12_gator_och_puts.md`.

## Avvikelser

* Under Vaxporten skymmer våghuset och ett stånd en del av trappan i den klättrande staden. I den platta täcker gångbron
  nederkanten av rosen därifrån.

## Kvar

* Den andra omgången i spelet: ljuset på kvällen, ångan och de två husen till höger.
* Torgets sten kastar bara tillbaka omkring 5 % av ljuset (mätt i kvällsbilderna ur 40f). Lorens blanka guldpölar är våt sten, och det hör till gatorna.
