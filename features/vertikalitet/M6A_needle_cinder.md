Status: 2026-12-26 · Finns i develop (47), sedd i spelet i båda städerna och godkänd. Kostar grafikkortet 0,08 ms (Cinder Row) och 0,06 (The Needle). Rättat till 49 på `vertical/t10-cinder-48`, inte byggt: glasramar som står i varandra, kolen på nära håll, bruket mellan valvens stenar, fönstrets rutmönster, och elden som räknas om varje bildruta. Kartläggningen från 2026-12-19 står längre ner och gäller måtten.

# M6A · The Needle och Cinder Row

## Så görs de · 2026-12-25 · maren

Båda gatorna är tabeller i gatumallen i `scripts/tally/streets.py`, bredvid The Cut och de östra gatorna
([M5A](M5A_ostra_husrader.md)). Mallen gör våningarna, gavlarna, bodarna, bjälken över gatan och den enkla formen på
håll. Det som bara finns här ligger i två egna filer.

| Gata | Hus med front | Mellan väggarna | Trianglar nära | På håll |
|---|---|---|---|---|
| `cinder_row` | `f0137` f0142 f0143 f0144 f0145 f0146 f0147 | 9,4 m | 31 700 | 1 740 |
| `needle` | `f0136` `f0137` | 3,2 m | 9 500 platt, 10 500 klättrande | 320 |

**Cinder Row** (`scripts/tally/glaziers.py`, `src/city/fronts/works.rs`)

* **Sju öppna verkstäder** i `f0143`, `f0144` och `f0145`: fem i stenvalv, två under en träbjälke. **Spelaren kan gå in.** Rummen är
  2,3 m djupa, och i den klättrande staden ligger golvet upp till ett steg över gatan. Stenen går upp till våningen ovanför.
* **Eldskenet är målat i rummets färger** (`hearth`), räknat från eldens plats. Det faller av fort, så att hörnen är mörka. Dagsljuset når
  inte in.
* **Lågorna rör sig.** Det är The Hungry Ox genomskinliga band (`hungry_ox/fire.rs`). Sedan 49 görs 72 färdiga nät per storlek när staden byggs, och varje
  eld byter mellan dem bara när någon ser den. Fem av eldarna lyser också ut på gatan med ett ljus utan skugga.
* **Smedjan** (till 49, inte byggd): i det mittersta rummet i `omb_f0145` står ett städ på en stubbe, med hammaren på. Rummen pekas ut av `smithies` i
  `streets.py`.
* **Träluckor** uppslagna mot väggen vid det stora valvet.
* **Glasmästarnas saker:** en glashylla på gaveln, ett staffli med en stor ruta, ett arbetsbord med lykta, lutade rutor, lårar med skärvor,
  tunnor, baljor, ved, kol, tegel och en handkärra. Allt har kollision och står i ingens väg i någon av städerna.
* **En bjälke över gatan** mellan `f0145` och `f0147`, med ett järnfat i kedjor.
* `f0148` får ingen front: en terrassmur står framför den. `f0173` är ett lagerhus av sten utan våningar att bära ut.

**The Needle** (`scripts/tally/alley.py`)

* **Två väggar tätt inpå:** sprucken puts som fallit av i tungor över små stenar, ett stort fält med bar sten på den höga väggen, stolpar
  som lutar, långa strävor och mossiga stenar vid foten. Allt ligger inom 16 cm från väggen, så ingen gång blir smalare.
* **Två dörrar som ingen öppnar**, den ena under ett litet spåntak, och en lykta som brinner dygnet runt och lyser på väggen och marken. Putsen har inga målade sprickor (819): där den gett sig ligger stenen bar.
* **Husen skuggar varandra.** Mallen räknar annars varje hus för sig, och då blir gränden ljus som en öppen gata.
* Slitsen mellan taken är omkring 20 cm som smalast.

**Mallen har fått nya val,** alla avstängda för de fyra gator som redan fanns: `works`, `stands`, `dish`, `lane` och `stones`.

**I spelet**

* **`f0137` har front på två väggar,** en på varje gata. Därför räknar `fronts.rs` nu med väggar och inte med hus.
* **Husets egen vägg är borta** ovanför 2,9 m där fronten har en egen vägg under våningarna. Annars sticker stadens korsvirke ut genom
  valven och putsen.
* **En lista bredvid nätet** (`assets/places/cinder_row.tsv`) säger var eldarna brinner, var deras ljus faller och vad som stoppar en kropp.
* **Folk går inte in** förrän näten bakas om. Glasmästarnas platser står i `features/gangvagarna_bakas_om.md`.
* **Inga nya materialsorter.** Tre nya `StandardMaterial` utan ljus: teglet i rummen, glöden och lyktornas lågor.


## Kartläggningen från 2026-12-19

**Första leverans.** Läs de två motiven mot normal ögonhöjd och gå
sträckorna i befintliga bilder. Lämna i denna spec en karta med minst tre
tvärsnitt per gata, från plan och verklig gång. Ange hus, nollbaserad
kant, s från första hörnet, XZ, fri bredd, sikt, dörr, last, ståplats,
möte och var arbetet syns från gatan. Separera fasta mått från ännu
okända väggliv, luckslag och takfall. Lämna M2 ett kort förslag på
saknade före-vyer med start, blick och gångtid åt båda håll.

* `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/lore/inspiration_images/places/the_needle/the_needle_001.png`.
  Från N01 (−104 / 173) mot nod 68 vid N04 ligger ungefär 55 respektive
  37 m mellan fasadträffar kring ett 1,20 m stråk. Gå 25,93 m till N01_2.
  Jämför med H11/H13. Pröva på ritning hur förskjutna husliv, bärande
  övervåningar, ljusremsa och korta mötesfickor kan göra trängseln verklig.
  Kartlägg signalens sikt, alla fyra mynningar, 14 m anspråksradie,
  väntande mötande och kärrans omväg. Behåll utblicken mellan
  `omb_f0138` och `omb_f0140` i H12. Spara N02/N03 åt annan granskare.
* `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/lore/inspiration_images/places/cinder_row/cinder_row_001.png`.
  Följ C01 från (−88,6 / 159) mot C02 och 9,40 m mellan `omb_f0147`
  och `omb_f0146`. Bevara favoritens små öppningar. Mät hur djupt
  arbetet går att se i C04–C06, var valv och hylla bär, och hur nött
  sten, ljus och verkstad kan växla över en längre gång. Skydda dörrar,
  flasksymbolen på `omb_f0144`, brett glas, röda rutan och kupolglimten
  i C01_2. C01_1 är skymd i M0. Granska från C03 och i C08:s kvällsljus.

**Ägare och nästa beslut.** Samma ägare behåller denna spec till verifiering
och får efter klartecken egna modeller och prov i de planerade filerna
`/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/src/city/needle_lane.rs` och
`/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/src/city/cinder_fronts.rs` med motsvarande undermappar.
Redovisa gemensamma hörn en gång. Avsluta före Gradine och Tallage.
Undanta hela Gradines gångvolym och fästhus `omb_i0499` och `omb_i0027`,
kattak, M5:s båda kartsnitt och andra platsägares väggar. Ändra inga
befintliga moduler, kartor eller kameror. M2 avtalar anrop och samordnar
väggsnitt, regn, mark, nav, sparningar och verifiering. Visa senare
fri gång och bärning även underifrån, dagsljus, regn och kostnad.

## Kartläggning 2026-12-19

**Varför trängseln försvinner.** Den 1,20 m breda stenremsan löper först genom ett 3,20 m brett rum. Framför 68 tappar den båda väggarna på några steg. De 55 metrarna är en sned mätning mellan två avlägsna hus i olika kvarter. Vid själva signalen kan de gående använda drygt två meter **på vardera sidan** om remsans mitt. Att ställa två murar 1,20 m isär där skulle skära av redan levererade rörelser. Undersök i första hand två förskjutna husändar på var sin sida om knäet, med en fri korsning emellan och korta reträtter vid infarten. På Cinder ger en verklig öppning i tjock sten mer än ännu en våning. Där finns plats för arbetsdjup inåt, mycket litet för en ny rad utvändiga föremål.

**Kort för M2 och M1A**

* Vid gång från H11 ligger de två sista hushörnen bara 0,45 m efter varandra. Väggarna går från 3,20 till drygt 57, sedan 55,39 vid N01 och 37,46 vid 68. I det avgränsade snittet återstår ungefär 159 m² efter ett grovt avdrag för rörelse och sikt. Ingen ny byggyta är godkänd. De största delarna löser varken huvudblicken eller båda mötena på egen hand.
* Kontrollera ljusremsan i H12, solen till kattunnan och kritans faktiska höjd på 68. Jämför f0144.3 och f0145.0 med Z61–Z64. Kontrollera C66 och C67 även vid foder, bleck, luckor och tak. f0145.1 och f0146.3 överlappar redan med 0,057 m i ett övre band i den gamla modellen.
* Bevara Cinders öppna väggar. I vanlig framåtblick syns som mest några få bildpunkter av bakväggen genom de befintliga öppningarna. Pröva synligt arbete framtill och ett djup som öppnar sig med steget åt sidan. i0320 styr när kupolen tittar fram. Vid brunnen kan spaden begränsa bärarna lika mycket som stolpen. Inga anspråk på grannarnas hus eller Gradine.

**Avgränsning efter besked.** Needle omfattar Burnt Courts sida mot 68 och tillfarterna i samma snitt. Håll hela gårdens verksamhet och vägen vidare från 542 fri. Skydda H12 med f0136, f0137, f0138 och f0140, kattgårdarnas f0144–f0147 samt kattens övriga stöd. Vid f0144 räknas hörn 0 (−107,184 / 162,880) en gång hos Cinder, inklusive ansatsen till sidogång A längs kant 0. Needle redovisar fri angöring dit. Inget fäste är taget. Stanna före Tallage. X −52 vid Z 155 är avstämningspunkt mot Gradine. Därefter gäller enbart sikt och fri angöring. Ingen trappa, förplats, i0027, i0499, annan M1- eller M5-yta eller grannvägg ingår. Blind granskning och de fyra slutsträckorna ligger utanför denna karta.

**Underlag.** Egen arbetskopia `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle`, gren `vertical/m6a-needle`. Enligt indexet vid kartläggningen 2026-12-19 kom M0-bilderna från spelkod `d0678bf`. Plan, gångceller, graf, dörrar, boende och kollisionskonturer har lästs i den egna revisionen. Historiken om vertikalitet före krympningen, rörelse M0–M7, invånare, väder, krita, Cut-kanten och de levererade vardagshändelserna anger vad som ska fungera. Måtten nedan kommer från den kartläggningen. Berättelsens stråk, bildens motiv, en möjlig gånglinje och en simulerad rutt är fyra olika slags belägg.

* `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/lore/places/ombreval_buildings.json` och `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/src/city/mod.rs` ger fastigheter, gatunät och hur M0 skär väggar, våningar och tak.
* `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/assets/world/navigation.json`, `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/assets/world/navigation.bin`, `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/assets/world/collision_footprints.json` och `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/assets/world/homes.json` ger förflyttning och ansatser. Strålarna nedan är egna snitt. I sektionstabellen från 2026-12-19 saknades dessa H-, N- och C-rader.
* Öga Y 1,552, kropp 0,902 i vila, nominellt Y 0,91 vid start. X ökar norrut och Z västerut. Vinklar i grader, yaw 0 mot −Z, +90 mot −X. XZ skrivs X / Z. Alla längder i meter. Hus utelämnar prefixet `omb_`. Punkter som `f0136.2` anger nollbaserad kant. s räknas från kantens första hörn i ursprungspolygonen, d vinkelrätt ut från muren.

### Vad promenaderna visar

I **Needle-motivet** vrider bäraren bördan undan väggen. Den blankaste stenen böjer undan för en sliten fotmur. Höger glugg sitter lågt, dörren mitt emot har annan höjd, bjälkändarna kommer i otakt under puts och trä. Mellan taken ryms ett smalt ljus. I slutet av gränden finns folk och last i arbete. Ta med växlingen mellan axel, takfot och nästa öppning till Ombreval. Låt F.371 synas i en ombyggd botten och avskavda hörn. Spara gluggen och pröva det dolda ärendet från båda håll.

I **Cinder-motivet** kan man följa det kalla bordet med bly och lösa glasbitar framför de mörkare, varma valven. Stenpelare tar lasten under snedställda trästöd. En last hänger från en riktig balk. Från gatan ser man olika långt in i varje rum och vidare mot en hög fond. Översätt detta till F.171 års sammanhängande botten av sten, lagat trä ovanför och de verkliga siktmålen här. Ingen anledning att upprepa förlagans broar över gatan. Tydligast samband med Burnt Court vore en följd av glasskärv, sortering och paketering som går att upptäcka i omvänd ordning.

| Öppen M0-serie | Iakttagelse vid vanlig gång | Det som saknas eller lätt försvinner |
|---|---|---|
| H11 → H11_1 → H11_2, 9,398 + 10,065 | Vid −92,27 / 187,43 syns först skugga och människor, sedan nära fönster, mörk vänsterundersida och solgavel med trappa. Vid −104,428 / 172,232 är båda nära väggarna borta. | Ingen övergång från den täta gatan till den platta ytan. Bevara ljuskilen i H12 och mellanrum under timret. |
| H13 tillbaka, 9,465 + 10,131 | Från −103,52 / 173,37 genom −97,608 / 180,761 till −91,279 / 188,672 kommer marknadsstånden fram och Dawn Bearers fot syns till vänster. | En tät skärm framför gattet skulle ta bort vägvalet i retur. |
| N01 → N01_1 → N01_2, 14,196 + 11,730 | Vid första steget fortsätter remsan ensam över mörk, plan mark. Vid andra läget, 0,95 från 68, erbjuder gränssnittet kritstreck. Till sist framträder vägdelning, ljus trappgavel och mörkt stenhus. | Upprepade gavlar, svag närskala och ingen avläsbar signalbärare. N04 har ljusare fond, förbipasserande Petronel och kritval, inget belägg för en redan skriven signal. |
| C03 → C04, två skilda blickar | Från −73 / 180 skymtar flaskan under gaveln. Från −92 / 163,5 syns turkos flaska mot rött, utskjutande skylt, lådor, trappsten, dörr och djup smyg. | Skyltens läsbarhet i båda riktningarna. Den stora öppna bakgrunden och mörka muren ger få ledtrådar till hantverket. |
| C01 → C01_1 → C01_2, 14,199 + 13,999 | Jonet Sparr och mörk sockel vid starten. En förbipasserande täcker mellanbilden. Sedan öppnar gatan sig mot tre små brunnstak, spaden och kupolen högt till höger. | Mellanbilden duger för sträckan, inte motivet. Behåll kupolens korta inträde efter hörnet och skalan hos brunnstaken. |
| C05, C06 | Små riktiga hål, luckor, förskjutet hörn och en tunn springa. C06 blickar förbi f0147 mot en annan husrad. | Arbetsbänk, verktyg och uppdelning mellan eld och kallt arbete är svåra att utläsa. Sockeln blir en sammanhängande mörk yta. |
| C02, C08 tillbaka | Hög timmervägg, rörelse, ljus öppning och Dawn Bearers lykta åt vänster. I regn 0,45 vid 18:38:22 står silhuetten kvar medan mark och nedre vägg är svåra att läsa. | Prova materialskillnader och ljus på smygen även med stängande luckor. C07 beskrevs som för mörk för motivbedömning och saknas i det återställda urvalet. |

Enligt gångprotokollen från 2026-12-19 hade H11–H13, N01 och C01 med steg samt C04 och C08 uppmätt kropp, gångläge och 520 personer i sparpunkten. N04, C02, C03, C05 och C06 hade bara kamerakommando. Samma start behöver mätas för nära bildpar. Gångprotokollen ingår inte i min återställda kopia.

De 20 bevarade visningsbilderna finns under `/home/ran/tmp/cathedralbevy/underlag/evidence/v6a/bildbas`. Använd `serie` och `namn` i `/home/ran/tmp/cathedralbevy/underlag/evidence/v6a/bildbas/M6A-M0.tsv`. Följ samma mappstruktur under respektive serie. Sökvägarna i kolumnerna `ursprung` och `kopia` är historiska.

### Tvärsnitt i ögonhöjd

Från angiven punkt går en stråle åt vardera sidan vinkelrätt mot blicken. Varje träff anger hus.kant, s, X / Z och avstånd från ögat. Sista kolumnen ger **vägg till vägg** och därefter **spännvidd för kroppens mitt** med M0:s exporterade hinder utvidgade 0,352 i vardera världsaxeln. På parallella väggar med enhetsnormal n försvinner 0,704 × (|nx| + |nz|). Vid hörn kan en helt annan kontur träffas först. Varken detta eller gångcellerna fångar utstickande föremål, trafik och öppna luckor. Vänster och höger byter plats på returen.

| Blick från X / Z, yaw | Vänster träff | Höger träff | Vägg / kroppsmitt |
|---|---|---|---|
| H12 −97,900 / 180,400, 38,66° | f0136.2 s5,62 · −99,14 / 181,39 · 1,58 | f0137.0 s6,72 · −96,64 / 179,39 · 1,62 | 3,200 / 2,210 |
| N01 −104 / 173, 39° | f0436.3 s3,22 · −118,37 / 184,64 · 18,49 | f0174.2 s6,71 · −75,33 / 149,78 · 36,90 | 55,388 / 54,397 |
| N01_1 −112,935 / 161,968, 39° | f0437.2 s2,24 · −136,13 / 180,75 · 29,84 | f0144.0 s5,07 · −107,85 / 157,85 · 6,54 | 36,380 / 35,366 |
| N04, 68 −113,375 / 161,125, 40° | f0437.2 s1,65 · −136,71 / 180,71 · 30,46 | f0144.0 s6,31 · −108,02 / 156,63 · 6,99 | 37,458 / 36,449 |
| N01_2 −120,317 / 152,852, 39° | i0384.3 s1,18 · −144,53 / 172,46 · 31,16 | f0146.3 s11,50 · −107,27 / 142,29 · 16,79 | 47,945 / 43,910 mot f0145 |
| C01 −88,6 / 159, 8° | f0144.2 s6,62 · −93,35 / 159,67 · 4,80 | förbi hörnet till f0427.0 s3,28 · 59,15 / 138,23 · 149,21 | 154,006 / 78,300 |
| Axel −89,367 / 154, 7,595° | f0144.2 s1,53 · −94,03 / 154,62 · 4,70 | f0174.2 s4,33 · −74,52 / 152,02 · 14,98 | 19,677 / 18,821 |
| Axel −89,900 / 150, 7,595° | f0145.2 s8,64 · −94,56 / 150,62 · 4,70 | f0174.3 s5,59 · −70,25 / 147,38 · 19,82 | 24,524 / 9,093 mot f0147 |
| C01_1 −90,576 / 144,940, 8° | f0145.2 s3,56 · −95,23 / 145,59 · 4,70 | f0147.0 s4,77 · −85,92 / 144,29 · 4,70 | 9,400 / 8,609 |
| 541 −90,875 / 143,625, 7,595° | f0145.2 s2,19 · −95,41 / 144,23 · 4,58 | f0147.0 s6,08 · −86,09 / 142,99 · 4,82 | 9,400 / 8,609 |
| C02 och C08 −91 / 140, −172° | f0147.0 s9,72 · −86,57 / 139,38 · 4,47 | f0146.2 s8,87 · −95,88 / 140,69 · 4,93 | 9,400 / 8,638 |
| C01_2 −92,524 / 131,077, 8° | f0138.2 s9,49 · −136,87 / 137,31 · 44,79 | förbi hörnet till f0422.0 s4,18 · 46,89 / 111,48 · 140,78 | 185,570 / 15,458 mot f0146 och i0320 |

N01 vinkelrätt mot den ritade vägen vid samma XZ ger 55,21. Vid C01_2 når kroppens mitt bara 4,205 åt vänster och 11,254 åt höger. Sprången i tabellen visar öppningar, inget mått på disponibel fastighet. På Cinders 6,00 breda sten ligger normalt 1,70 från stenkant till vardera huslivet i det täta snittet. Där står redan invånare.

**Där väggarna tar slut.** Mät från H11 längs 38,66°. H11_1 ligger 9,40 in. Vid 14,55 är avståndet fortfarande 3,20. Efter 14,62 passerar man hörn 2 på f0136. Vid 14,70 når vänsterstrålen ända till f0436.3 och bredden är redan 23,74. Efter 15,07 försvinner hörn 1 på f0137 till höger. Vid 15,12 är det 57,23 mellan väggarna och vid 15,62 är även kroppsmittens fria bredd över 55. Hela skiftet i ögonhöjd börjar vid −101,41 / 176,01 och tar **0,45 m** mellan de två hörnen. Det övre vänstra bandet ligger kvar till 15,30. N01 ligger ungefär 18,60 längs samma linje, 0,15 åt vänster. Arbeta med djupet som syns *förbi* dessa hörn. Båda hörnen själva är skyddade.

**Rytmen på Cinder.** På motsvarande längdskala från C01 vid 8° fyller f0144.2 den vänstra kanten fram till 6,62. I 6,62–7,99 öppnas A, därefter f0145.2. Till höger kommer f0147.0 in i det övre snittet redan vid 8,75 och i markplanet vid 9,43. Första sammanhängande tvärsnittet på 9,40 varar bara till 17,76. I 17,76–19,07 öppnas B, sedan återkommer 9,40 mot bostaden f0146.2 fram till 22,31. Vid 28,02 slutar också den väggen. C01_2 går bara 0,18 förbi. Titta tvärs in i varje sidogång och sedan på hur andra sidan försvinner vid returen. Den snabba växlingen hjälper till att hitta utan skyltar.

```text
Tvärsnitt M0 i m                 H12                                  C01_1
                          f0136.2   f0137.0                       f0145.2   f0147.0
Y  6,30+                     +0,68 | 2,52 | puts                     +0,68 | 8,04 | +0,68
Y  3,15+                     +0,34 | 2,86 | rak                      +0,34 | 8,72 | +0,34
Y  1,552 öga                 sten  | 3,20 | puts                     sten  | 9,40 | sten
Y  0 gång                        1,00 1,20 1,00                        1,70 6,00 1,70
                                   sliten sten                            bärväg
```

Höjderna följer gamla väggband före foder, bjälkar och tak. Vid N01 är mellanrummen ännu 54,56 och 53,74 i de två övre banden, vid N04 36,57 och 35,67. Längs C02 gäller 8,72 och 8,04 tills det lägre huset slutar. Redan vid Z 150 når f0147:s övervåning in över den öppna vyn, 8,04 mellan övre väggar. Det är en användbar växling att bevara. Väggens höjd vid takfoten / nockhöjd i M0 är ungefär f0136 13,05 / 17,25, f0137 9,90 / 13,62, f0138 9,90 / 14,02, f0140 13,05 / 16,55, f0144 6,75 / 10,39, f0145 9,90 / 14,10, f0146 6,75 / 10,70 och f0147 13,05 / 17,25. Fallande taksprång 0,55, gavelutsprång 0,32. Ingen av dessa siffror ger ett godkänt fäste.

**Befintligt material och stöd.** I M0 har f0136, f0138 och f0144–f0147 redan obruten sten mellan öppningarna till Y 3,15. Sedan kommer puts, verkliga timmerstycken, mörk undersida och bärbjälke per språng. f0137 har en lägre stensockel till Y 0,65 och rak puts ovanför. f0140 har sten hela vägen. Tak i bränt tegel på dessa åtta hus. Nedsmutsningen tonas redan bort upp till Y 2,80. Särskilj därför en sliten smygkant som bär händer eller last, sot under överstycket och en ljusare lagning på höjden. En ny jämnmörk rand skulle upprepa den befintliga effekten.

**Sikt i längdsnitt.** Från H12 ramar f0136.2 och f0137.0 in f0138.3 med trätrappan till vänster och f0140.3 i sten till höger. Mittstrålen 38,66° / +8° möter f0140.3 s7,63 vid −144,56 / 122,08, Y 12,05. I plan slutar f0140:s kontur vid 39,95°. Grannhuset f0139 börjar redan vid 42,09° och f0138 vid 42,11°. Dess övre vägg kommer till cirka 41,42°. Bara omkring 1,46° återstår mellan dessa väggprojektioner före tak och beslag. Följ 40,5°, 41° och 41,5° både vågrätt och vid +8° samt hela konturerna i H11_1, H12 och N01. Sista strålen kan redan gå i övervåningen. Bevara ljus och mörk gavel samtidigt.

```text
Längs 67 → 68, t=0 vid 68, u positivt åt höger. Projektion från H12.
t                             −15       −9       −3        0       +6
Y i mitten vid pitch +8°     2,92     3,76     4,60     5,03     5,87
u vid 41,42°                −0,46    −0,73    −1,01    −1,15    −1,42
u vid 39,95°                −0,21    −0,33    −0,45    −0,51    −0,64
u mot kattens sol 16:30        —        —       2,51    −0,54    −6,64
Y mot kattens sol 16:30        —        —       2,04     4,71    10,03
```

En balk över 68 kan alltså klara huvudhöjd men skära bort H12. Vid f0138.3 är s0,4–4,6 ett **synligt** lopp med elva steg, stigning 0,27 och två vangstycken. Bara avsatsen s5,50 d0,85, Y 3,15 ±0,055 har kollision av trappdelarna. Stolpar s4,72 och 6,27 d1,46 syns hela vägen ner. Överdörren har ingen ankomstnod. Lämna både undersidan, de tre ståplatserna s1,38 / 3,50 / 5,45 och anslutningen från 5009 i fred. Bottenentrén ligger på annan kant.

### Signal, väntan och sidovägar

Nod 68 ligger **inne i** Burnt Courts polygon med hörn −134,976 / 154,144, −109,872 / 156,341, −111,824 / 178,656, −136,928 / 176,459. Skydda både 68 och 542 och öppningen däremellan. Måttet 14 är simmens cirkel kring 68. Tabellen visar var de raka grafsträckorna korsar den, före sidoförskjutning och steglängd. Det är zoner att iaktta, inga nya målpunkter.

| Mynning från 68 | Första nod, X / Z, bakad halvbredd | Korsande kant vid radie 14, X / Z | Fortsättning |
|---|---|---|---|
| Wickmarket | 4997, −110,875 / 164,236, 3,653 | 4994–4995, −104,606 / 172,038 | 67 vid −90,875 / 189,125 och H13 |
| Tallage | 5003, −115,963 / 158,243, 4,000 | 5005–5006, −122,729 / 150,708 | 69 → 70 → 71 |
| Samma öppning | 5019, −115,875 / 158,325, 4,000 | 5021–5022, −122,699 / 150,682 | 311 vid −125,875 / 147,125 och vägen mot vågen |
| Burnt Court | 5023, −116,708 / 162,875, 4,000 | 542–7873, −124,827 / 169,178 | 5024 → 542 → 7873–7875 → 2383 |
| Cinder | 5025, −112,313 / 158,063, 4,000 | 1304–8493, −109,971 / 147,545 | 5026 → 5027 → 1304 → 8493 → 1311 runt f0146 till 1305 |
| Separat dörransats | Från 67, förbi 1277, 1280, 1279 och 1278 | 8475–1303, −99,661 / 163,940 | Återvändande gren innanför cirkeln, ingen ny kant till 68 |

```text
Gatunätets fem grenar från 68                        Längd, m
68 ┬─ 4997 … 67 … 1277 … 1278 … 8475 ─ 1303             68,08
   ├─ 5003 … 5009 … 5018 ─ 69                            65,86  ┐ samma
   ├─ 5019 … 5022 ─ 311                                  18,77  ┘ mynning
   ├─ 5023 ─ 5024 ─ 542 ─ 7873 … 7875 ─ 2383            27,06
   └─ 5025 … 5027 ─ 1304 ─ 8493 ─ 1311 … 8494 ─ 1305    38,09

Tvärs genom kvarteret i markplanet, utan sådan direktkant i gatunätet
1303 runt hörnet vid tunnan → längs f0144.0 → A mellan f0144 och f0145 → Cinder
1304 längs f0145.0 förbi lådan → runt hörnet → B mellan f0145 och f0146 → 541
```

Skissen skiljer grafgrenar från de två sidopassagerna i markplanet. Avstånd från 68 är 11,29 till 542 (−123,375 / 166,375), 13,33 till 1303 och 12,97 till 1304. Från 68 till 1303 träffar den raka linjen f0144.0 vid ungefär −107,33 / 161,81. En möjlig gång runt hörnet går via −108,8 / 164,5, −106 / 164 och −101 / 163,5. Behåll vägen runt tunnan och fram till hela tröskeln. Rakt mot 1304 finns däremot utrymme längs 5025–5027. Mellan 1303 och 1304 är det 81,04 på gatugrafen via 67 och 68. De båda smala hålen ut till Cinder är därför särskilt viktiga för den som går själv.

**Vem som väjer.** Vid inträde från utsidan i motsatt riktning (skalärprodukt < 0) väntar en gående vänd mot passagen. Följare och den som redan är inne kan fortsätta. Hållaren släpper vid stopp eller utträde enligt `World`. Vid 2,1 m/s tar det drygt 13 s att korsa cirkeln genom mitten. Efter 18 s försöker en vanlig gående hitta en väg runt noden. En exakt lokal väg kan tömmas för nytt försök. Det är ingen spärr för spelaren och ingen garanti om omledning. En stillastående vid 68 kan få sällskap inifrån gården eller av en boende vid 1304.

På den lästa gatudatan går 67–69 på 101,78 via 68. Utan 68 faller grafen i fyra delar med 37 (67, 1303), 10 101 (69, 311, 541), 12 (542) och 18 noder (1304, 1305). 69–311 kan gå runt via 70, 71, 114, 115 på 124,85. 67–69 saknar motsvarande väg. Simmen kan även fästa start och mål lokalt till närmaste nod. Kontrollera de verkliga fallen innan någon slutsats om omväg för en enskild invånare. M7:s äldre uppgift om fyra kanter med halvbredd 0,6 och dess syntetiska diamantprov räcker inte här.

**Fri rörelse.** På en rutt används vid en knut den mindre angränsande halvbredden minus 0,35, gånger en stabil andel 0,1–0,7 åt höger längs riktningsmedlet. Sista punkten nås exakt. Förskjutning kan halveras mot gångcellerna. Kring 68 ger detta upp till 2,31 genom svängen och 2,555 på ansatsen före undanmanöver (grannar inom 1,20, upp till 0,9 m/s i sidled). Bara de båda ytterlägena plus spelarkroppens projicerade bredd fordrar omkring 5,61 respektive 6,10. Mellan två parallella väggar 1,20 isär på diagonalen får spelaren 0,21 för kroppsmittens hela rörelse. En likadan barriär skulle även skära den tidigare dokumenterade passagen för Renn vid −114,78 / 161,99.

**Dimensionera för mötet där det sker.** Med t längs 67 → 68, nollpunkt vid 68 och u åt höger (grund för ytkartan nedan) får den största raka sidoförskjutningen från 67 cirka 0,64 vid t −16, 0,92 vid −15, 1,21 vid −14, 1,50 vid −13 och 1,79 vid −12. Det ger som rent räkneprov 2,27 → 2,83 → 3,41 → 3,99 → 4,57 för två ytterlägen inklusive kropp, utan extra utrymme för möte, väntan eller last. Utrymmet för en kortare förträngning ligger tidigt efter H12. Redan vid cirkeln behövs mer än H12:s gamla väggavstånd. Även där den gående ska känna trängsel kan det vara en **sned** blick mot ett hörn som förkortas medan den fria vägen viker förbi det.

| In mot cirkeln, största sidoförskjutning 0,7 | X / Z vid radie 14 | t / u | Konsekvens för en reträtt |
|---|---|---|---|
| 67 → 69 | −103,68 / 171,23 | −13,95 / +1,23 | Håll högersidan öppen även när någon står kvar. Väg mot 1303 bakom. |
| 69 → 67 | −124,47 / 152,59 | +13,60 / −3,31 | Skilj den väntande från utgående och låt ansatsen från 311 synas. |
| 311 → 67 | −124,45 / 152,56 | +13,61 / −3,27 | Samma väntzon som från 69, inte plats för två oberoende köer. |
| 2383 → 1305 | −123,04 / 171,26 | −1,84 / −13,88 | Kan komma in redan via 7874–7873. Spara hela 542-sidan. |
| 1305 → 2383 | −110,02 / 147,53 | +8,50 / +11,13 | Nära väggen och lådan vid 1304. Lämna ansats och inre sväng fria. |
| 67 → 1303 | −99,64 / 163,83 | −10,71 / +9,02 | Separat angöring kan också få vänta utanför bladet. |

Värdena interpolerar grafens förskjutna hörn före individuell väjning och avrundning till ett steg. Vid 2,1 m/s och 0,05 s motsvarar ett steg 0,105. Faktisk kö kan börja tidigare. Pröva avställning **utanför** den passerandes väg med en väntande, en följare och en mötande över minst ett helt anspråk. En spelare ska kunna kliva åt sidan utan att stänga en dörr, se nästa lediga steg och gå ut igen utan att backa genom den mötande. De båda räknevolymerna längre ned ligger på motsatt sida från inkommande högerspår och når inte båda väntzonerna. En nisch i endera volymen kan därför inte ensam räknas som löst möte.

**Två fingrar, #68.** Behåll rörelsen genom knäet på båda diagonalerna, längs (0,647 / 0,7625) åt båda håll. Inom ±2 längs vägen och −0,6 till +2,6 åt gångriktningens höger, med |riktningens projektion| ≥ 0,92, kan en gående med fri hand hälsa efter en riktig ansats. Lyft inom 1,12, håll inom 0,56, släpp på andra sidan eller senast efter 1,3 s. Två fingrar över vänster öga, murarens hand över båda. Bevara synen till ansikte, last, fötter och lykta. Inget extra lyft från tvärgående, stillastående, avbrott eller last. Tib sitter vid Wickmarketmynningen på −53,875 / 218,375, långt från 68.

**Krita och berättelse.** M0 visar kritvalet för The Needle (`pl_kq1k`). G växlar, C hålls 1,4 s, räckvidd 2,0. Kontrollera skrift, läsning inom 4,0 med sikttolerans 0,4 och borttagning inom räckhåll. En skymmande vägg ska hindra både läsning och borttagning. Ett ankare Y 0,91 söker vägg vid Y 1,46 i åtta riktningar inom 2,6. Närmaste av dessa mot markkonturerna går +X cirka 5,96. Därför väntas `marks::place` lägga märket vågrätt på Y 0,916, högt över stenen på Y 0,024. **Risk att kritan svävar**, måste verifieras med ett faktiskt streck och efter omladdning. Ingen ändring av gemensam placeringsregel. En ny vägg inom 2,6 skulle ändra var även äldre märken syns. Pröva bara efter särskilt besked från M2.

**Att se och att läsa.** Fria planstrålar *mot* 68 från 67 vid 38,78°, 69 vid −138,08°, 311 vid −138,24°, 542 vid −62,30° och 1304 vid 160,87°. Från 1303 skymmer f0144, från 541 f0145. Den som kommer ut ur en sidogång måste hitta nästa sväng. Mätt till 68 ligger H11 33,72 bort, H12 24,72, N01 15,13 och N62 9,75. På sådana avstånd bör man kunna läsa en vägg med igenmurat ljus eller en vinklad kant. Själva tecknet hör till de sista stegen. Med M0:s öga och bildformat skulle ett kritcentrum på Y 0,916 hamna vid ungefär (1120 / 1107) i N01_1, precis nedanför bilden trots att man står inom räckhåll. Vid N63 hamnar det mitt i bild (960 / 540), medan stenen vid samma XZ träffas kring (960 / 851). Jämför med sidoblick under gång, stanna sedan till, titta ned och prova den verkliga handen.

I berättelsen gömmer Ede sig bakom det igenmurade källarljuset. Den höga romben leder via saltgränden till Gaunt. Den låga leder tillbaka genom Tenterhook till Draper’s Reach. Romben vid dörren leder via Cut till Saint Maren efter en begravning. Överstruken betyder den att man går till ett vanligt mål utan att prova någon dörr. Lämna det som ett fynd för den som saktar in. Inget påmålat aktivt tecken, ingen utlovad ny handling, ingen samlingsplats vid signalen. En ficka ska låta någon vika undan, se den mötande och komma tillbaka på remsan.

### Dörrar, öppningar och vardagsrörelse

D anger centrum i fasadplanet. XZ efter noden är den separata punkt där fotgängaren når dörren. F anger s för fönster på bottenvåningen. † anger rörliga luckor. Alla åtta husen har egen dörrpunkt och `home_building` i boendeunderlaget. Bara f0146 av dem har även en namngiven adress i hemregistret. Fungerande dörr kräver rätt väggsnitt och händelse i spelet.

| Hus, bruk, kant och längd | D vid s och X / Z | Nod, X / Z och d | F på berörda kanter |
|---|---|---|---|
| f0136 verkstad .2 L10,667 | 5,333 · −99,315 / 181,168 | 1277 · −98,625 / 180,625 · 0,878 | .2 3,731 och 7,298 · .0 6,890 katt |
| f0137 handel .1 L9,605 | 4,803 · −96,677 / 171,654 | 1278 · −97,125 / 171,125 · 0,693 | .1 3,038 · .0 L12,782 vid 4,541† och 8,393† |
| f0138 handel .0 L13,132 | 6,566 · −145,867 / 141,476 | 1281 · −146,375 / 142,125 · 0,812 | .0 4,447† och 8,836 · .3 L9,471 vid 2,865† och 6,256 |
| f0140 verkstad .3 L8,905 | 4,453 · −142,201 / 119,952 | 1296 · −141,625 / 120,625 · 0,886 | Inget på .3 vid mark, låda s2,343 |
| f0144 verkstad .3 L14,135 | 7,068 · −100,179 / 161,945 | 1303 · −100,125 / 162,625 · 0,681 | .3 3,697† och 10,940 · .0 4,174 · .2 L7,974 vid 4,127 |
| f0145 verkstad .0 L9,769 | 4,884 · −108,253 / 148,662 | 1304 · −109,125 / 148,875 · 0,892 | .0 3,315 · .2 L9,769 vid 3,373† och 6,372 |
| f0146 bostad .1 L16,671 | 8,335 · −105,318 / 132,998 | 1305 · −105,375 / 132,125 · 0,873 | .1 4,459 och 12,561† · .2 L8,951 vid 4,417† |
| f0147 handel .2 L12,881 | 6,441 · −75,377 / 141,196 | 1312 · −74,625 / 141,125 · 0,755 | .2 4,165 och 8,821 · .0 L12,881 vid 4,609† och 8,588† |

**Vad som går att använda.** M0 skär dörrhål på 1,35 × 2,50. Trappstenens översida ligger på Y 0,095 med yttre kant d0,38. `homes.mark` behöver bevarat snitt, 0,45–1,10 framför dörren och högst 0,45 åt sidan. Behåll anslaget 0,12 innanför muren, bladets 89° inåt, handtag och fem mörka ytor till ytterligare 1,68 djup. Huset har fortfarande ett massivt markprisma. Man når noden och ser dörrbladet arbeta vid rätt ankomst. Ingen gång genom bostadens inre förutsätts. Genomgången till Cinder går **utmed** de fungerande dörrarna och runt hörnen.

**Avstämt med M2.** Vid avstämningen 2026-12-19 stämde förmätningen på `6f7ed5a` med kant, tröskelmitt, d, axel och beslag här. Det ursprungliga dörrprotokollet ingår inte i min kopia. Inget marklyft. Vartdera bladet har sex brädor över 1,34 × 2,405. Gångjärnet sitter 0,640 åt vänster sett utifrån och 0,154 innanför murplanet. Bevara hela svepet, inklusive brädornas bakre kant till cirka 1,47 innanför väggen, samt utrymme för hand och ring.

| Nod | Gångjärn X / Z | Stängt beslag X / Z, Y 1,175 | Boendes passage över stenen → inne, X / Z |
|---|---|---|---|
| 1303 | −100,83369 / 161,87743 | −99,69080 / 161,78557 | −100,124 / 161,938 → −100,274 / 160,818 |
| 1304 | −108,18516 / 148,00736 | −108,09331 / 149,15025 | −108,246 / 148,717 → −107,126 / 148,567 |

I #11 avgör faktisk hushållstillhörighet och vila när någon visas gå hem. Anslutningarna nedan är bakade vägar. `passage::connector` tar en fri direktsträcka när den finns. De tre ståplatserna på f0145.2 har alla en mur i vägen för ett rakt streck till 1304. Via första ståplatsen och hemvägen blir det cirka 21,45, 23,51 respektive 25,52 m. Behåll därför hela B även om ingen öppnar under en enskild kamerapromenad. På f0147.0 finns en väg på upp till 28,47 m mot gränsen 30 m i det befintliga provet.

En boende begär bladet nära noden (<1,25), väntar på öppningsgrad 0,88 och går 1,65 m/s via en punkt förskjuten 0,055 åt höger och 1,13 in. Bladet öppnar på 0,65 s och sluter på 0,55 s. Fötterna lyfts vid d0,57–0,33. Kontrollera återgång i omvänd riktning, kö, avbrott, ett enda fallande beslag, att namnet och fokus försvinner inne och att rörelsen återansluter till rätt person utanför. Vid 1303 passerar kroppens mitt nära kattens plats. Spara skymd bild som anmärkning och kontrollera fötter, katt och trappsten separat. En tom dörr har inget skäl att öppna sig för kameran.

* Från f0144.2 når två ståplatser s1,44 och 3,45 nod 5072. Hemvägen följer −92,625 / 161,375 runt hörnet till 1303. På .3 står ytterligare tre vid s1,37, 3,39 och 9,47 med anslutning till 8475. Lådorna står på .3 s5,00 och 9,48, d0,55. Lämna passagen mellan dem, förbi flaskan och vidare mot 74 öppen. Kontrollera även f0137:s skylt och säckar på .1 vid 1278.
* Från f0145.2 s1,48, 3,53 och 5,54 går man ut till 541. Vägen hem från −94,375 / 143,375 viker runt −95,375 / 141,625, genom **B** till −109,125 / 143,375, sedan via −109,375 / 143,875 till 1304. Låda på .0 s3,09 d0,55. Mellan fönsterrummets kind (s3,315 + 0,84) och dörrens smyg (s4,884 − 0,675) återstår bara **0,054** inuti. Ingen breddning där.
* Från f0146.2 s1,41, 3,42 och 5,44 går man till 5065 eller runt −96,875 / 131,375 mot 1305. På .1 finns ytterligare två platser vid s11,47 och 13,48, låda s6,51. Petronel of the Row (`bnpro`) har hem här. Skydda sista kanten 8494–1305, halvbredd 0,371, och 25,12 m runt huset från 1304. Ge bostaden ett annat uttryck än ugnsgårdarna.
* f0147.0 har s5,62, 7,63 och 9,40 till 7872. Hemvägen går längs .0, runt hörnet vid −85,375 / 149,625 till andra sidan. Håll även fyra platser på .1 mot 5064 och två på .2 mot 1312 fria. Ståplatserna längs Cinders närmaste sidor ligger omkring 1,14–1,37 ut från muren. Ingen ny arbetsbänk eller valvfot får ta dessa platser eller gångarna mellan dem.

**Sidospringorna.** Båda går i samma riktning, yaw −82,405° ut mot Cinder. Överlappet är 13,315 i båda fallen. Vid mark är de verkliga genvägar. Upptill finns redan en risk för genomskärning. Uppgifterna för de två övre banden gäller mellan väggliv, innan tak, beslag och regnkanter lagts till.

| Från Burnt Court | Kanter och läge i passagen | Mark / kroppsmitt | Y 3,15+ / 6,30–6,75 |
|---|---|---|---|
| A, förbi f0144.0 | f0144.1 s0,82–14,14 mot f0145.3, mitt vid s7 −101,391 / 153,368 | 1,3754 / 0,5845 | 0,6954 / 0,0154 |
| B, förbi f0145.0 | f0145.1 s0–13,32 mot f0146.3, mitt vid s7 −102,046 / 142,249 | 1,3035 / 0,5127 | 0,6235 / **−0,0565** |

* A har fönster s3,24, 7,09, 10,93 på f0144.1 mot luckor s4,50 och 9,22 på f0145.3. Vid Y 1,56 kan slaget nå 0,55 från ena sidan. B har ett lågt fönster s9,09 mot s4,20, 8,65 och 12,57 utan luckor. Invånarnas linje i B ligger delvis d0,455–0,472 från f0145.1, med omkring 0,06–0,08 till godo för en spelarkropp av samma centrum före utstick. Varken hylla eller ny sockel får sticka ut här.
* På nästa våning står s4,36 och 8,56 med luckor på f0145.1 mot s4,03 med luckor och s8,28 utan på f0146.3. Ett blad med bredd 0,52 på gångjärn d0,145 når 0,665 vid 90°, drygt 0,04 längre än mellanrummet. Redan övre väggbandet på ett tvåvåningshus har ett sista språng under taket. Kontrollera verkliga samtidiga beslag, bjälkar och hela takfallet med M2. A:s och B:s lägre takkanter når ned till ungefär Y 6,32 och 6,33. Ingen överbryggning, ny last eller egen korrigering av värdarna här.

**Två risker redan vid huvud och axel.** I A går C66 med d0,688 från f0144.1. Vid 90° når ett undre blad från f0145.3 till d0,825 räknat från motsatta muren. Från bladets underkant Y 1,56 har en 1,80 hög spelarkropp då högst 1,3754 − 0,5506 − 2 × 0,3954 ≈ **0,034** i sidomån för mitten i detta snitt. Prova kring s4,49, 5,35, 9,21 och 10,07 på f0144.1. Ögat kan hamna precis under bladet. Kontrollera även vyn från andra sidan under en eskort.

I B ligger blecken på f0145.1 s9,087 och f0146.3 s4,203 nästan mitt för varandra, Y 1,455–1,545. Kvar för kroppsmittens förflyttning där är cirka 0,233. Hemvägen passerar −99,954 / 142,152, d0,472 från f0145.1. En spelarkropp centrerad på den vägen går cirka **0,064 in i blecket**. C67 följer i stället d0,652. Dess mittblick från starten når Y 6,30 nära s4,81, där övre väggarna möts. Skilj på synlig genomskärning, NPC:ns egen kropp och verklig spelarkollision. Markexporten innehåller inte dessa bleck och rörliga blad. Pröva vid väggarna även om en mittgång ser ren ut.

### Från gata till arbetsrum

```text
ut mot boende                          mur d0             inåt i M0
luckans båge till d0,551               │                  tak Y3,01
                         Y2,56         ├── smyg ┐         ┌─────────┐
öga 1,552   ───────────────────────────┤   glas 0,15 in   │bakvägg  │
                         Y1,54    bleck└─┐     └─────────┤1,50 in  │
                                    d0,14│      kind 0,17└─────────┘ golv Y0,79
gång Y0       boendes stråk             sten              slutet husprisma
```

Hålet är 0,78 × 1,02 mellan Y 1,54 och 2,56. Spröjs 0,055, glas 0,15 in, fem invändiga ytor med bredd 1,68. Från glas till bakvägg 1,35. Avstånd upp till 12 ger alpha 0,06, från 22 är glaset tätt. Behåll kopplingen mellan ruta, rum, UV-plats, skuggpass och hushållets ljus. Bygg inget framför hela rutan som ersätter inblicken. Beslag på s ±0,43, d0,145 och bladlängd 0,406 behöver hela rörelsen från utfällt läge till 165° vid eskort, med glipan kvar. Kontrollera båda vägar genom 15 och 20 m, även en sparad eskort.

Följande är **övre gränser** i horisontalplanet, från väggen in. Låt a vara avståndet längs väggen från betraktarens fotpunkt till hålets mitt och d avståndet till väggen. Strålen genom hålets mitt når högst 0,84 d / |a|. En stråle som precis klarar den närmaste kanten når högst 1,23 d / (|a| − 0,39). Begränsa båda till 1,50 och kräv också fri passage genom smygen vid 0,15. Spröjs, foder, ljus, luckor och bildkant kan minska synligheten ytterligare. Streck betyder att mittstrålen stoppas av smygen.

| Öga och hål | Avstånd i plan till hålet | Mitt / bästa djup | Vad som kan läsas |
|---|---|---|---|
| C04 f0144.3 s3,697 vid −96,84 / 161,50 | 5,24 | 0,49 / 0,78 | En grund kant, blyprofil eller upprätt skiva kan fånga sidoljus. |
| C04 samma kant s10,940 vid −104,02 / 162,46 | 12,06 | — / 0,28 | Mestadels smyg bortom skylten. Siktets mitt går i muren vid s9,24. |
| C05 f0144.2 s4,127 | 6,00 | 1,50 / 1,50 | Vid bildens vänsterkant, bara del av rutan. |
| C05 f0145.2 s3,373 och 6,372 | 10,87 och 8,41 | 0,49 / 0,75 och 0,72 / 1,12 | Vid 6,372 ger en förflyttning mot C64 sikt ända in. C05:s mitt når i stället f0145.3 s0,54. |
| C05 in i A, f0145.3 s4,497 | 10,40 | — / 0,39 | Nästa fönster s9,215 skyms av f0144. Spara sidoljuset och gången. |
| C06 f0147.0 s4,609 vid −85,90 / 144,45 | 6,76 | 0,77 / 1,22 | Långt till vänster. C65 från 541 har 1,50 tillgängligt. Mitt i C06 syns i stället f0174.3 vid s4,58, 18,69 bort. |

På 4,60 från muren når en stråle över hålets nedre kant ungefär Y 1,536 på bakväggen. Med bleckets översida på Y 1,545 stiger gränsen till cirka 1,543. En låg skärbänk i den kammaren syns därför knappast ens rakt framifrån. Första prövningen bör jämföra höga, lutande paket med synliga nederstöd mot **ett separat lägre arbetshål** mellan obrutna murdelar. I det senare fallet behöver M2 pröva ny öppning, rum och befintligt fönster tillsammans. Valvstenar ska bära mot anfang och hela murpelare ner i sockeln. Hylla med ändar i smygarna eller knän som verkligen når muren, botten under verktygen och mörkt avslut på alla sneda blickar. Spelaren står på gatan. Ingen ny bärande spelyta eller handel ingår.

**Vad som hinner synas under vanlig gång.** Jag har även skurit samma strålar mot **bildkanterna** längs C01 vid oförändrad blick, yaw 8° och pitch +4°. Prova strålar som passerar hålet på Y 1,80, klipp mot smyg och rummets sidor, uteslut spröjsen vid 0,12 och begränsa avståndet till hålets mitt i plan till 12. Sampla längs gatan var 0,01. Intervallen nedan anger gång från C01 i meter då någon sådan stråle i bilden kan nå det angivna djupet. Den sista kolumnen anger största möjliga spännvidd i bild vid det bakre djupet. Ett beslag, en lucka eller en människa kan ta bort hela inblicken.

| Fönster | Djup 0,75 | Djup 1,50 | Högst vid 1,50 |
|---|---|---|---|
| f0144.2 s4,127 | utanför bilden från start | utanför | 0 px |
| f0145.2 s6,372 | 3,14–7,85 | 7,08–7,26 | 9 px längst till vänster |
| f0147.0 s4,609 | 6,07–10,49 | 9,85–9,89 | 2 px längst till höger |
| f0145.2 s3,373 | 6,17–10,87 | 10,09–10,27 | 9 px längst till vänster |
| f0147.0 s8,588 | 10,00–14,45 | 13,81–13,84 | 2 px längst till höger |

Vid C64 och C65 kan motsvarande spännvidd på bakväggen bli cirka 65 och 100 bildpunkter före spröjs. Även en naturlig blick bara 10° åt vänster medan man går rakt fram ger ungefär 1,75 m att upptäcka bakväggen bakom f0145.2 s6,372. **Låt hantverket börja i smygen.** Lägg det som måste uppfattas i farten inom första halva till trekvarts metern och före den mörka bakgrunden. Den längre inblicken blir belöningen för en blick åt sidan och ett steg ur strömmen. Ge returen ett eget motiv, exempelvis den bärande kanten under ett lutande paket som först visade sin smala glasrand.

**Vad som återstår i väggen.** På f0145.2 upptar de två befintliga rummen s2,533–4,213 och 5,532–7,212. Bara 1,319 återstår däremellan före krav på bärande sidor. Ytterdelarna på 2,533 och 2,557 gränsar direkt till B och A. På f0144.2 lämnar rummet s3,287–4,967 ändfält om 3,287 och 3,007 intill A respektive flaskhörnet. På f0147.0 ligger rummen vid s3,769–5,449 och 7,748–9,428 med 2,299 emellan. Här måste även handelns bruk, skuggning och motsatta luckor stämma. Måtten är gränser före hörnförband, överliggare, regn och foder. De ger inget tillstånd att ta upp ett valv. f0146 lämnas som bostad.

### Levande spår som redan har en plats

**Sol och fri höjd skär varandra.** Räkna från tassarna +0,18 i Y med solriktningen i `solar_direction` och ljusets verkliga sikte på (0 / 0 / 40). XZ-förändring för varje meter uppåt är ungefär (+0,632 / +0,274) vid 09:45, (−0,336 / +0,341) vid 13:15 och (−1,598 / −0,161) vid 16:30. Den sista strålen går från tunnan rakt genom snittet t 0 vid **X −113,79 Y 4,71 Z 161,46**, u −0,54. Strax ovanför ligger H12:s kil vid Y 5,03. Längre in mot gården är strålen vid X −122,09 Y 9,90 Z 160,63. Undanta hela linjen för kropp, bjälkar, tak och skuggkastande detaljer. De två enkla räkneexemplen nedan missar samtliga tre strålar i plan. Den verkliga geometrin behöver ändå prövas med spelets ljus och skuggor.

* På f0144.3 ligger flaskans mitt vid D, d0,76 Y 2,78. Den dubbelsidiga 0,72 breda tavlan når Y 2,42–3,14, armen d1,18 vid Y 3,35. Kontrollera förstärkningen från Y 2,92 genom första utkragningen. Bevara både avståndsblicken från C03 och den nära från C04. Den röda skyltbottnen är ett eget motiv. Från C03 är det 32,13 till tavlans mitt, som ger en kontur ungefär 14 bildpunkter bred, från C04 8,12 och cirka 66 bildpunkter. På N62:s retur försvinner dörrmitten ur bild åt vänster medan hörnet ännu skymmer den. Själva skylten kan precis titta fram i vänster bildkant efter cirka 12,5 m. För att se andra sidan längs den gåendes väg, vrid blicken mot −78° från −108,8 / 164,5. Motsvarande naturlig blick från B vid −109,7 / 143,5 till 1304 är cirka −164°. Jämför fria hörn och skymmande lådor.
* Katten i #41 följer i torrt väder sin dygnsrytm. 05:00–12:00 f0144:s steg −99,835 / 162,106 Y 0,095, 12:00–15:00 f0136.0 s6,890 d0,26 vid −109,644 / 187,438 Y 1,54 på konsol till d0,45, 15:00–18:00 tunnan f0144.0 s0,90 d0,55 vid −107,849 / 162,060 Y 0,805. Dagtid i nederbörd på steget under f0437.2:s markis vid −135,145 / 180,612. Nattetid vid f0436:s nock nära −124,03 / 180,27 Y 11,02. Skydda tassarnas faktiska underlag, fri sikt, sollinjer 09:45, 13:15 och 16:30, regnskydd och växling utom synhåll.
* Tjugo svalor #37 över Burnt Court. Hög bana kring −123,4 / 166,4 Y 20, radier X 7,6 och Z 10,2. Inför regn kring −125,4 / 166,4 med X 3,9 och Z 9,4, Y ungefär 1,30–2,18 före undanmanöver över huvuden. Bevara även nedstigningen och korpens bana vid −91 / 143,5 Y 31. Konturer i markbandet säger inget om flygrummet.
* Vid 541 har Jonet Sparr (`cj9sp`) ärende i sin rond. Befintliga arbetsljud har ugn vid −91 / 143,5 Y 1,2, dämpad bakom luckor, och sortering vid −123,4 / 166,4. Ljudet anger verksamhet, inget tilldelat ugnsnummer eller nytt yrke i ett visst hus. Pröva sotad sten i den varma, skärmade delen, sand och släckvatten nära, bränsle skilt från elden. Kallare bly, penslar och packat glas vid fasaden. Håll eldarna kalla under Ambrellestides morgon.
* Three-Curb har en brunn med tre mynningar, skilda tak, stolpar, rep och korsande hinkar. Planmått 10 × 10 kring −91,7 / 116,2, synlig stenplan 9 × 9 Y 0,06. Skydda noder 582–584, brunnsfolk och ansatser. #72 flyttar hög, spade och spår vid 03:00 mellan −98,83 / 119,72, −103,77 / 129,87 intill Petronel och −84,75 / 128,60. Håll alla tre lägen och spåren över gatan fria.

### Längre vägval, bärlast och sikt mot Gradine

**Tre jämförbara promenader på ritning.** Från −17,5 / 248,5 till −213,5 / 70 strax före stånden vid Tallage. Summera raka delsträckor nedan. Minsta radie är kortaste plana avstånd från hela linjen till någon kant i de 1 848 exporterade markkonturerna. Gångbiten längs centrum har även avlästs med högst 0,02 mellan sampel. Dessa linjer prövar planens möjligheter. De är varken registrerade rutter, förslag att flytta NPC:er eller uppmätt spelgång med last.

```text
Gemensamt för gång     start → −21/240 → −48/240 → −52,5/217
Needle     291,73 m    → −91/189 → −113,4/161 → −157,5/112 → −170/98,5 → slutdel
Cinder     342,12 m    → −75/198 → −81,5/194 → −81,5/180 → −85,5/171 → −87,5/168
                      → −92,524/131,077 → −95,5/122 → −96/113 → −87/102 → −112/98 → −154/94,5 → slutdel
Slutdel                −178/97,5 → −200/96 → −213,5/89 → mål
Kärra      457,39 m    start → −21,5/261 → −21,5/267 → −17,5/294 → −84/297,5
                      → −126/293,9 → −132/296 → −138/299 → −168/300 → −176,5/285
                      → −213,5/273 → −213,5/105 → mål
```

* Minsta radier 1,32 vid f0141, 1,24 vid tullhuset respektive 2,69 vid f0057. Needle är gångväg. Låt kärran ta västra vägen till Cut. Vägens ritade axel går genom ett stånd nära Z 262 och `reserve_church_west_cut` vid −154 / 291,5, därav böjarna. Kontrollera verkligt hjulspår, höjd, kant, möte och sväng senare. `STONE_TALLAGE` går via −183 / 98,5, −199 / 95,5 och −212 / 83, utanför signalen. Inga nya vagnsanrop.
* På **gatugrafen** har bara 66–71 via 67, 68, 69 och 70 längden 176,99. Mellan platsnoderna 14 och 479 tar kortaste grafvägen 716,92 och passerar inte 68. Äldre löfte om genväg avser i första hand möjligheten för den gående att välja mellan vägarna.
* **Brett glas** bärs för hand av två från glasmästarnas gille. Skilj plats 543 (−91,875 / 220,125) från dörr 685 (−101,875 / 251,125). 543 ligger bara cirka 0,30 från husets mur trots gångbit. Låt bärarna börja utanför tröskeln. Den korta sidan via −115 / 253,23 och passagen mellan gillet och f0434 ger bara cirka 1,0 till närmaste vägg vid −119,86 / 215. En längre kontrollinje från −102 / 252,5 via −89 / 252,5, −88,56 / 261,5, −79 / 267, −72 / 267, −73 / 278, −58 / 277, −50 / 275, −50 / 256, −50 / 241, −46 / 216 och −56 / 205 når Cinders provlinje vid −75 / 198. Fram till −52 / 155 med fortsättningen nedan blir den längre linjen 344,33. Minsta radie före Cinder cirka 1,59 vid −88,63 / 260,07. Pröva avhämtning och vändning separat i det fria. Denna linje säger inget om vilken last som går igenom gillets dörr.
* Cinders planaxel −48 / 204 → −87,5 / 168 skär Dawn Bearers fot kring −67,97 / 185,8. Vid −94,5 / 115,5 → −74,6 / 80 går den på bara 0,21 från en brunnsmynning. På provlinjen ovan finns från −87,5 / 168 till C01_2 minst 4,60 och vid brunnarna 2,17 till registrerade hinder. Närmaste **synliga** takstolpe vid −93,79 / 117,13 sänker marginalen till cirka 1,87 räknat med stolpens halva diagonal. Ta med även takens undersidor, rep, skuldror, möte och spade. Som storleksprov ryms ett tänkt omslutande mått 2,40 × 1,20 för last och bärare i en svängcirkel med radie 1,34, men 3,60 × 1,60 kräver 1,97. Det senare får ingen säker fri sväng vid stolpen. Inga givna lastmått har hittats.
* Fortsätt kontrollinjen från −87 / 102 via −70 / 105 till **−52 / 155**. Sista benet har radie 4,45 vid f0174. På ritningen fortsätter själva Cinder via −74,6 / 80 till −52 / 122. Den är en annan infart än `tallage_to_gradine`, vars nod 118 ligger vid −51,875 / 155,125. 541–80 går 166,23 på gatudatan, tillbaka via 74 och sedan 75–79 med halvbredd ned till 0,35 vid brunnen. Den verkliga processionen med kvastar #67 vid Gradine är ett särskilt regressionsprov. Ingen styrkt spelmekanik för dessa glasskivor. Bevaka ansatsen mot 467, fri undersida 3,70 vid grannens bro och fortsatt framkomlighet utan att sätta något där.

**Kring brunnen med två bärare.** Jämför på ritning delen C01_2 → −87 / 102 ovan med en kort dubbel sväng via −95,5 / 122 → −95,25 / 119,5 → −96,8 / 116 → −96,8 / 113. Pröva samtidigt #72:s tre högplaceringar, konservativ radie 1,30 från respektive centrum. Noderna 582–584 kan vara upptagna. Gångcellerna är fria längs båda mittlinjerna.

| Mått, m | Linjen ovan | Dubbel sväng |
|---|---:|---:|
| Längd mellan samma punkter | 32,78 | 33,63 |
| Minsta radie till markkontur | 2,17 | 2,10 |
| Till takstolpe med hörnen medräknade | 1,87 | 2,19 |
| Till högens yttergräns vid f0173 | 1,90 | 2,06 |
| Till närmaste brunnsnod, 584 | 1,92 | 2,42 |
| Till takens omskrivna cirklar i plan, radie 2,50 | 0,60 | 0,59 |

På den andra linjen får den större tänkta lasten i bästa fall knappt en decimeter till godo vid högen. En enkel förskjutning en meter bort från stolpen minskar i stället marginalen till högen till 0,90. Inte ens den mindre lasten kan antas gå fri i höjd med takkanterna. Kontrollera lastens nederkant, överkant, bärarnas händer, höjden vid den upphöjda stenplanen och verklig kö innan någon gånglinje bedöms användbar. Ingen av linjerna utgör förslag till ändrad väg för någon invånare.

**Tre olika ljusmål.** C02 och C08 ser tillbaka mot Dawn Bearer vid −72 / 190, yaw cirka −159°, nära 13° till vänster om blickens mitt. Behåll lyktan över taklinjen.

**Kupolens inträde från C01.** Halv ellipsoid med centrum 0 / −23, Y 39, radie 22,50 och topp Y 64. Från C01 och C01_1 möter riktningen till toppen f0147 i markplanets kontur vid 11,35 respektive 8,01. Mot utkragningen på verklig höjd blir det 10,94 och 7,43. Följ längdskalan från C01 vid 8° även mellan de sparade stegen.

| Gång, m | Öga X / Z | Vad som händer med strålen mot toppen i M0:s väggband |
|---|---|---|
| 16,74 | −90,93 / 142,42 | Fri från f0147:s övre hörn 1 vid −87,37 / 135,95, Y 3,99. Puts på i0320 står fortfarande i vägen. |
| 25,30 | −92,12 / 133,95 | Stryker i0320 hörn 3 vid −85,08 / 121,95, Y 6,33. En meter åt vänster ger 24,04 längs stråket, åt höger 26,56. |
| 28,20 | −92,524 / 131,077 | Från C01_2 är toppen 179,72 bort, yaw −30,99°, pitch +19,16°, cirka 39° åt höger i bilden. Över i0497 ligger strålen vid Y 21,53 över yttersta vägglivet, Y 21,83 över grundkonturen. |

Dessa är geometriska gränser före tak, foder och övriga föremål. Två punkter på kupolbågen vid −15,65 / −31,89 respektive +15,65 / −14,11, båda Y 54, rundar i0320 vid ungefär 22,52 respektive 27,41. Följ hela bågen och dess båda kanter genom verkliga steg och sidoförflyttning. En glimt som syns hela vägen har också tappat sin verkan. Begär siktkontroll hos M2 och M1A. Inget fäste på i0320 eller i0497.

**Röda rutan** är II-7 i stora västrosens låga norra del sedd *inifrån*, branden på Cinder Row F.171. I berättelsen rödfärgas molnen medan den grönvita skivan behåller sin färg. M0 har en texturerad ros med centrum X 0 Y 21,5 Z 78,83 och radie 7. Ingen separat aktiv II-7-ruta har identifierats. Från L02 vid 0 / 30 går strålarna genom hela norra halvan vidare mot X ≥ 0. Även från L03 vid 1,4 / 51 går den mest sydliga fortsättningen av dessa strålar vid Z 155 bara till X −3,83. Där ligger M6A långt åt sidan. Detta avgränsar två blickar, inte varje tänkbart läge i kyrkan. Låt M2 jämföra mörkt glas utifrån, därefter gryning genom västdörrarna, sned blick genom rött och sidogång över skeppet. Ingen verkstadslykta ska få ersätta denna kontroll.

### Hur mycket mark kan prövas?

**Inget nytt markavtryck är godkänt.** För att skilja stora mått i en vy från plats för en kropp har jag räknat gångbara cellcentra på 0,25 m rutnät. För Needle är origo 68, t längs 67 → 68 med enhetsriktning (−0,62639 / −0,77951), u åt höger. Fönster −18 ≤ t < 12 och −12 ≤ u < 12. För Cinder är origo −87,5 / 168 med yaw 7,595°, 0 ≤ t < 37 och −4,70 ≤ u < 4,70. Fönstren är mätområden, inte fastighetsgränser.

| Återstående gångbar yta, m² | Needle | Cinder |
|---|---:|---:|
| Före avdrag, 10 293 respektive 5 310 celler | 643,31 | 331,88 |
| Efter gatubredder, boende och uppskattade gånglinjer | 320,88 | 76,25 |
| Med hela grafens halvbredder reserverade i stället | 244,56 | 25,44 |
| Största sammanhängande del i sista raden | 117,19 | 8,94 |

Reservera unionen av alla vägsegment med halva ritade bredden, samtliga ståplatser och boendes graf- och hemvägar med radie 0,50. För grafkant med halvbredd h används först radie 0,50 + 0,70 × max(0, h − 0,35), sedan max(0,50, h) som känslighetsprov. Räkna delarna med fyra grannar per cell. Ett område utanför dessa stråk kan ändå behövas för möte, hushåll, djur, tjänster, sikt, sparade kroppar eller kringgående. Gårdens polygon täcker 287,38 av Needles första rad, cirkeln 483,06. De överlappar. Om bägge helt undantas från den bredare reservationens rest återstår 51,31, största del 30,56.

**Prövning med gårdens Needle-sida enligt beskedet.** Från 244,56 har jag dessutom räknat bort hela projektionen av svalornas båda ytterellipser, samt sektorer till gavlarna från H12 (32–52°), N01 (31,9–54,6°) och N04 (30,02–62,28°). Då återstår 173,31. Med en meters marginal till provgången runt 1303 och linjerna ut genom A och B samt fri kritradie 2,6 återstår cirka **159 m²**. Av detta ligger 70,5 utanför 14-meterscirkeln. Variera metern mellan 0,50 och 1,50 och totalen går från 166 till 154. Detta är en grov sållning. Den ersätter ingen kontroll av passagerna i full höjd eller av fri angöring från alla håll.

```text
t från 68 mot Tallage        −18…−12     −12…−6      −6…+6      +6…+12
vänster kvar, m²              43,19       46,00        7,31        2,75
höger kvar, m²                13,50        6,12        4,00       36,25
                               H11 ut   sidogång     542 ⇄ 68      mot 311
```

De två största delarna är ungefär 94 m² till vänster **före** knäet och 37 m² till höger **efter**. För att pröva storleksordning har jag lagt två räkneexempel i detta lokala koordinatsystem, utan att välja tomter. En rektangel 6 × 4 vid t −9,94 u −7,99 och en 3,5 × 3 vid t +9,47 u +6,97 ger 383 respektive 167 cellcentra, alla i återstoden. Den första motsvarar cirka 151 m³ vid två våningar om 3,15. Men mittpunkten skyms av f0136 i H12 och ligger 56° åt vänster i N01. Bara kanten syns från cirka 35° där, den läses bättre från returen. Den andra syns ungefär 12–21° till höger i N01 och 27–49° i N04, sedan lämnar den bilden. **Två sådana fristående lådor skulle ännu lämna signalen på ett öppet fält.** Måtten prövar skala och vinkel. Varken placering, tak, kollision eller nya fästen följer av dem.

### Alternativ inför avstämning

Jämför varje alternativ i båda riktningarna med samma fyra frågor. Hur tidigt upptäcks nästa rum i ögonhöjd? Vem kan vika undan eller lägga ned last? Vad bär och tar regn? Vilken dörr, sikt eller annan befintlig funktion hamnar i risk?

| Grepp att pröva | Rum och upptäckt | Rörelse och stöd | Avgörande risk |
|---|---|---|---|
| Needle, bara övre fasader | Rikare takrytm men fortfarande över 53 vid N01. | Ingen ny grund. Kräver verkliga fästen och obruten lastväg. | Går inte att motivera flera meter fritt hängande över den tomma marken. Svagt vid gång, använd som jämförelse. |
| Needle, förskjutna husändar | Brandmur med bruten sockel och bebyggt djup från gårdssidan, lägre sorteringsrum med sida åt passagen, tätare övervåning mot andra utfarten. Ge en glimt av bjälklag underifrån, sedan gård och svalhimmel, sedan den mörka stenfonden. | Sten till mark, tvärvägg, syll, snedsträva och bjälke tillbaka i stommen. Pröva indrag i husändarna vid de två yttre väntlägena nära 4994 respektive 5006/5022. Låt även den som bär se ut och backa till fri mark. | Behöver ny markprövning. Skydda hela 68, ansatsen till 542, 1303 och 1304 samt ljusspringan. Om volymerna bara läses i sidoblick behöver husändarnas riktning omprövas. |
| Needle, gårdsnivå och kort strupe | En äldre, högre arbetsgård med stödmur kan förklara ett nött lägre stråk och en sned källarglugg. Ge trängsel under en kort del av tillfarten med fria sidofickor utanför strupen. | Pröva först i sektion mot den befintliga gångnivån. Förhöjning kräver slutna sidor, verklig bärning, nåbar återväg och avrinning. En riktig enmansbredd kräver ny kontroll av alla körfält. | Högst risk för nivåfel, regn, igenmurad sidodörr, sparningar och vinkelfel i gesten. Ingen sänkning, upphöjning eller antagen flytt av rörelser nu. |
| Cinder, arbeta genom befintliga små hål | Skilj den torra packningen vid flaskan från kall skärning längre ned och avskärmat varmt djup på andra sidan. Hög glaskant och verktyg nära ljuset, arbetsrester längre in. | Behåll varje spröjs, hyllknä, tröskel och rörlig lucka. Uppåtstående gods måste vila mot botten och stöd. | En bänk lågt i standardrummet blir osynlig. Kontrollera snett, nära, i regn och med släckta ljus. |
| Cinder, ett djupt arbetsvalv och gles motsida | Undersök ett oanvänt murfält intill en verklig verkstadsruta, med lägre öppning och förskjutet inre rum. Låt ansiktshöjd, arbetsyta och skuggad bakvägg avlösa varandra. Motsatt handel får smal packhylla och avvikande djup. | Lämna avlastande mur på båda sidor om hålet, riktig intrados, mörka returer och inkilad hylla. Bevara A, B, ståplatser och de ursprungliga öppningarna samtidigt. | Kräver M2:s samordnade väggsnitt och kontroll av glas, ljus och täthet. Överge fältet om det tränger in i ett rum, en dörr eller ett beslag. |
| Cinder, rad av förgårdar eller gata med bro | Stor verkan från håll men döljer flera av favoritens egna öppningar och blir lätt samma upprepade mall. | Kräver fristående stöd i de smala randytorna, regnupptag och verklig åtkomst om den ser gångbar ut. | Skulle ta boendes platser, bärares sväng eller kupolens inträde. Lägst prioritet. |

Mest värda fortsatt undersökning är **förskjutna byggnadskroppar med genomgående tillfarter** och **små bevarade hål i kombination med ett djupare arbetsrum**. Undersök om en kortare passage före knäet kan bli trängre där den faktiska gångbredden tillåter det. Låt den som lämnar stråket upptäcka sorteringen, den som går igenom läsa nästa ljus och den som kommer tillbaka hitta tröskeln på skyltens andra sida. Behåll mörka och tomma partier mellan arbetsställena.

### Öppna vyer som behöver finnas före husbytet

Ursprungliga starter finns i `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/features/vertikalitet/kameror.tsv`. Upprepa först H11 och H13 genom samma 1,06 + 1,14 s vid 38,66° / +3° respektive −141,34° / +4°, med H12 stilla vid +8°. N01 har 39° / +2° i 1,66 + 1,30 s, N04 40° / +4°. C01 har 8° / +4° i 1,70 + 1,60 s. Bedöm även C02 och C08 vid −172° / +6°, C03 vid 47° / +4° och C04–C06 vid 83° / +5°, 71° / +7° och −83° / +5°. Se till att trafiken får röra sig mellan stegen.

Förslagen i `/home/ran/tmp/cathedralbevy/vertikalitet/M6A-forevyer.tsv` och `/home/ran/tmp/cathedralbevy/vertikalitet/M6A-sidopassager.tsv` är lämnade till M2 genom orkestratören. Nedan återges de tio egna platsvyerna och M2:s fem kompletteringar från 2026-12-19. Det egna registret `/home/ran/tmp/cathedralbevy/underlag/evidence/v6a/M6A-provplan.tsv` är rekonstruerat ur tabellen nedan. M2:s ursprungliga tabell ingår inte i min kopia. Alla i gångläge, start med kropps-Y 0,91, `spara=1`, W i angivna simsekunder, utan omstart mellan stegen. Ordinarie 1920 × 1080 med 70° vertikalt synfält. Prioritera den skymda mellanbilden, returen, signalen, sidogångarna och båda trösklarna. Inga nya bilder eller stopp påstås verifierade här.

| Vy | Serie, X / Z | Yaw / pitch | W, s | Bedöm i följd |
|---|---|---|---|---|
| N61 | noon01 −97,9 / 180,4 | 38,66 / +18 | 0,55 + 0,70 | Från H12 under bjälkarna, glipa, takens undersidor, båda fonderna. |
| N62 | noon01 −119,9 / 153,88 | −138,13 / +3 | 1,05 + 0,95 | Tillbaka över 68. Läs vägen till 542, hörnet framför dörren och gattet mellan f0136 och f0137. |
| N63 | noon01 −112,375 / 162,375 | 38,66 / −21,7 | still | 1,60 från signalen. Blick mot kritans förväntade höjd. Jämför med riktig markering i eget försök. |
| C61 | day01 −90,576 / 144,94 | 8 / +4 | still | Omprov av C01_1, två socklar och vägen vidare mot brunnen före kupolglimten. |
| C62 | day01 −92,524 / 131,077 | −172 / +4 | 1,05 + 1,30 + 1,05 | Från kupolglimten förbi 541 tillbaka till knäet, arbetsdjup, bärare och Dawn Bearer. |
| C63 | noon01 −92 / 163,5 | 83,85 / +5 | 0,72 | Läs flaskan från sidan och hur lådan lämnar plats. Till noden är det 8,17. Mät var kroppen faktiskt stannar. |
| C64 | noon01 −90 / 150 | 71,53 / +7 | 0,28 | Mot f0145.2 s6,372. När syns underkanten, arbetsföremålen och rummet bakom? |
| C65 | noon01 −90,875 / 143,625 | −99,38 / +7 | 0,28 | Från 541 mot f0147.0 s4,609. Jämför motsatt lucka, sidoljus och närgräns. |
| C66 | noon01 −110,014 / 154,518 | −82,4054 / +12 | 0,90 + 1,25 | Genom A ut på Cinder. Skuldra, lucka, ljus och fri väg ut över hörnet. |
| C67 | noon01 −93,125 / 141,06 | 97,5946 / +23 | 1,05 + 1,25 | Genom B tillbaka mot 1304. Övre mötet, takfall och boendes väg under. |
| Z61 | day01 −98,289 / 165,5271 | 27,8195 / −6 | 0,30 | Ansats 1303, hela bladet, beslag, flaska och katt på trappstenen. |
| Z62 | day01 −100,125 / 162,625 | 4,54 / −42 | still | Vid 1303. Fötter, hand, tröskel och katt när morgonen är torr. |
| Z63 | day01 −111,8349 / 150,552 | −62,1805 / −6 | 0,30 | Samma kontroll av ansats och blad vid 1304. |
| Z64 | day01 −109,125 / 148,875 | −76,2764 / −27 | still | Vid 1304. Nedre smyg, beslag och tröskel. |
| Z65 | noon01 −111,5651 / 190,7039 | −30,4655 / +3 | still | Kattens fönster på f0136.0 under torr High Wick. |

**Vad som ryms i Z-bilderna.** Projektion från nominell ögonhöjd, bildpunkter räknade från övre vänstra hörnet utan hänsyn till skymmande föremål. Z61 och Z63 börjar vid d3,80 och s = D − 1,40. Dörrens övre mittpunkt bör hamna vid (960 / 272), stängt beslag (1058 / 532), tröskelmitt (960 / 729). Z62 ger beslag (1414 / 307), tröskel (960 / 866) och tassar (1150 / 972). Z64 ger beslag (1353 / 471), tröskel (960 / 1010). Redan 0,15 närmare flyttar den senare till ungefär y 1097, utanför bilden. Varken Z62 eller Z64 täcker hela höjden. Z65 siktar nära (960 / 546) på Y 1,72. Kontrollera alltid verkligt öga, vinkel och synlig trappsten. En stillbild säger inget om ett helt dörrslag.

### Att stämma av när huskartan finns

1. **Värdarna.** Begär M2:s faktiska väggband, foder, luckslag, takfall, taksprång och bjälkar för de åtta husen i dörrtabellen samt tillräcklig siktkontroll av i0320 och i0497. Bevara både fönster, beslag och hela verksamheten vid f0144–f0147. Inga ändringar på kattens markis eller tak. Klarlägg särskilt överlappet i B, restspalten i A och avståndet mellan dörr och rum på f0145.0. Pröva tätare byggnad på ritning först mot denna karta och grannarnas besked.
2. **Fästena.** Använd `face_at(id, edge, s, y)` även på skyddade hus. `get` omfattar bara ändrade hus. Högre band gäller vid skifte. `None` utanför kant eller i öppning betyder att fästet saknas. Kontrollera alla ändar före bygge, även i hörn. Återfall aldrig till en uppskattad gammal vägg. Följ lasten genom balk, knä, infästning, sten och mark. Prova snett underifrån utan flytande beslag, dold bas, öppna baksidor eller falsk avsats.
3. **Väggsnitt och hushåll.** Samordna genom M2. `refine_openings` före skärning, `homes.mark` före `for_each_band` där detta används. Samma omräkning för smyg, glas, bakomliggande rum, båda luckor, dörr, ljus och `candles.record`. Jämför 988 blad och 364 hem med fönsterpar samt 49 med bara nedervåning. Bevara väggens skugga och uppdatera inget enbart i en synlig yta.
4. **Regn och höjd.** Pröva tätt tak, ovansida, mörk undersida och verkligt dropp längs fria hörn. Kontrollera `roof_y_at`, `cover_label`, väta, regnskugga, rök, djur och angöring under varje språng. Ett skärmtak som ser användbart ut behöver ge rätt skydd. Jämför också öppen himmel utanför. Ingen ny takgång, trappa eller ståyta ingår i denna fas.
5. **Mark och ansvar.** Skilj på synlig förtjockning inåt och ändrat markprisma. Utgångsläget är oförändrade XZ-konturer i hela exportbandet Y 0,01–1,81 och fri kropp även direkt under överhängen. En tillkommande byggnad som tar mark kräver uttryckligt besked om avtryck, fast kollision, gångdata, väder och äldre sparningar. Gör inga anspråk på de sållade ytorna. Ingen egen ändring av graf, höjder, kritplacering, väggsnitt, gemensamma anrop eller bakning.

### Förslag till verifiering efter klartecken

Följande är kontrollbehov för M2, ännu ingen låst provordning. **Inga egna körningar har gjorts.** Skilj på vad som syns, kan nås till fots, bär en kropp eller ett föremål och går att påverka. Ta med minst ett dåligt utfall och upprepa den sträckan efter rättelse.

* **Signal och väntan.** Gå 67 ↔ 311, 67 ↔ 70 och tvärs 5024 ↔ 5026. Pröva längs mittlinjen och vid andel 0,1, 0,4 och 0,7. Kräv ett lyft per genomgång i vardera riktning och inga på tvärgångarna. Kontrollera de två gesterna och återgång med last, avbrott och en väntande. Tidigare leverans #68 följde dag 2 vid Dayspring med Dunstan Hook på ordinarie väg och två särskilda mål för Jonet Quern och Renn i `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/src/smart_actors/body/needle/posts.json`. Dessa är provpersoner i just den körningen. Jämför också vanlig trafik utan provmålen, 18 s väntan och väg från hus till gård under anspråket.
* **Kritan.** I privat prov vid N63 med penna och lagligt val, följ spelarens egen handling genom `key KeyG` vid behov och `hold KeyC 2`. Se att strecket sitter på något, går att läsa och ta bort där det syns och bevarar läget vid återladdning. Pröva också utom räckhåll och med skymmande hörn. Ett direkt skriptat streck kan kontrollera återgivning men förbigår handens villkor.
* **Kropp och boende.** Prova hela vägen 68 ↔ 542, runt hörnet till 1303, genom A och B åt båda håll, från alla berörda ståplatser till egen dörr och därifrån ut igen. Följ Petronel vid 1305. Runda ytterhörnen snett och med sidosteg. Pröva vanlig gång 8 m/s och löpning 12 m/s, höjd 1,80 och högsta gångsteg 0,22. Läs var spelaren faktiskt kommer fram, även vid ändrad bildfrekvens. Jämför trappsten med stängt, halvöppet, fullt öppet och åter stängt blad under en verklig boendes vila och återkomst.
* **Gatan i bruk.** Torr morgon, High Wick, Waning, regn och kväll. Följ katt och svalor, skyltens båda sidor, gårdsarbete, högen i tre lägen och samtliga brunnsmynningar. Prova luckor före, under och efter eskort, ljus i rätt bostad även efter omladdning och inblick i släckt rum. Jämför bred last med fri skulderhöjd och verklig sväng hela vägen vid Dawn Bearer och Three-Curb till avstämningspunkten. Separat bevakning av #67 på Fourth och Seventh vid Waning 15:00–18:00 med fyra kvastar, fyra avvisningar och pilgrimens väntan. Det är grannens befintliga rörelse.
* **Sparning och gångdata.** Med privat kopia av äldre sparning vid 68, 1303, 1304 och en pågående delväg genom berörd yta, prova start, laddning i spel, fortsatt gång och ny sparning. Kontrollera kropp, stöd, delmål och sista dörransats. I format 8 räcker inte samma `geometry_fingerprint` (M0 1941529049057589207) för att visa oförändrade gångceller, grafkanter, dörrkant eller verklig kollision. Om separat jämförelse av bakning senare godkänns ska M2 stämma av varje 0,25 m-cell, 10 169 noder, 10 215 kanter, 1 101 dörrar, 70 platser, 23 områdespunkter, 29 skydd, 413 hem, 2 664 grupper av ståplatser och 159 skyddspunkter, även deras innehåll och identiteter. Redovisa varje differens och ägare.

**Berörda befintliga prov.** Leta efter följande namn i den integrerade revisionen. De täcker olika delar av kedjan. Varken ett syntetiskt väntprov eller en godkänd dörrlista visar gång med ny geometri.

| Område | Prov och grupper |
|---|---|
| Gatudata och kontakt | `graph_matches_bitset`, `roads_are_walkable_end_to_end`, `every_named_place_is_reachable`, `every_door_is_reachable`, `slow::no_walkable_cell_is_solid`, `the_door_you_see_is_the_door_you_walk_to`, `every_building_collider_starts_at_its_visible_facades` |
| Anspråk och gest | `an_opposing_walker_waits_at_the_needles_mouth`, `a_long_wait_takes_the_long_way_round`, `both_approaches_and_the_two_side_streets_use_the_baked_lanes`, `full_opening_walks_bow_in_both_directions_and_release_their_hands` |
| Kritan | `a_mark_with_no_wall_near_it_lies_flat_on_the_paving`, `a_wall_between_the_crosshair_and_a_mark_blocks_read_and_scrub`. Jämför också verklig stenhöjd. |
| Dörrar och ljus | `the_actual_house_cuts_yield_one_leaf_per_door_and_no_leaf_at_the_six_exceptions`, `all_baked_frontages_join_their_own_door_without_cutting_a_corner`, `the_same_rig_steps_inside_loses_its_label_light_and_focus_then_walks_out`, `generated_housemates_share_a_real_door_but_keep_their_own_hours` |
| Fasad och omgivning | `street_batches_put_two_faces_over_each_selected_door`, `both_boards_turn_outwards_about_fixed_jambs_and_stop_at_fifteen_degrees`, `all_twenty_five_perches_have_support_and_the_expected_sun_or_shelter`, `all_three_low_runs_clear_the_city_and_rise_over_a_passer_by` |
| Brunn, gräns och sparning | `three_frontages_leave_the_well_streets_and_resident_paths_clear`, `three_curb_conflict_jerks_once_then_holds`, `procession_four_walks_and_four_refusals_on_both_wanings`, `a_save_in_the_service_doorway_walks_on_identically`, `a_save_of_another_version_or_city_or_with_a_body_nowhere_is_refused` |

**Körning och jämförelse hos M2.** Använd endast `cathedral-alibi-build` med 40 % av en kärna via `/home/ran/src/rust/cathedralbevy/scripts/capped_verification/worker.py` från `/home/ran/src/rust/cathedralbevy`. Se `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/CLAUDE.md` och `/home/ran/tmp/cathedralbevy/vertikalitet/m6a-needle/features/vertikalitet/KORNING.md`. Bara integratören får skicka jobb. Lås revision, anrop, underlag och kameror under jobb. Använd uv och föreskriven arbetsmiljö, `DISPLAY=:0`, `WINIT_UNIX_BACKEND=x11`, `XDG_RUNTIME_DIR=/run/user/1000`, `BEVY_ASSET_ROOT=$PWD`, `CATHEDRAL_HEADLESS=1`, `CATHEDRAL_FAKE_BACKEND=1`, `WINIT_X11_SCALE_FACTOR=1` och `CATHEDRAL_DRIVE`. Med `bwrap` utan nät eller ljudserver, TTS av, helt dolt, privata inställningar, loggar och sparningar utan åtkomst till användarens data eller verkliga inmatningar. Ordinarie kontroll `cargo test --workspace`, vid acceptans även enbart `cargo test --workspace -- --ignored slow::` för den långsamma gruppen.

* Invänta aktörer och två uppvärmningsbilder efter lång start. Redovisa första dyra bilden separat. Granska motiv, laddade ytor, utsnitt och skymmande personer. Behåll märkning för skymt, mörkt, fel motiv, stopp och oavsiktliga dubbletter. Kräv samma gångläge, högst 0,75 i XZ, 0,15 i Y och 0,1° skillnad. Markera rörelse under 0,10, över tio spelminuters skillnad och skillnad i väta över 0,10. Begär närmare par vid smala öppningar. Om stoppet skiljer, redovisa gångresultat och ta matchade bilder för sig.
* Jämför två mätvarv mot den historiska M0-serien `perf01` (saknas i min kopia) samt om möjligt upprepad vanlig gång H11 → N01 och längs C01 på båda revisionerna. Inga bilder under mätfönstret. Följ p50, p95, p99, max, antal och andel över 100 ms. Jämför även förändring i trianglar, material, skuggor, ljus, solider och batcher. Håll `batched_city_keeps_render_entity_count_bounded` under 4 000. Kontrollera hopp mot angränsande 128 m-rutor vid X −128 och Z 128, synlighet av fönsterrum vid 120/150, smådetaljer vid 330/390 och fönster med karmar vid 430/490 räknat från rutans mitt. Glaset växlar redan vid 12/22 till själva rutan. Ingen egen uppdatering per bildruta är motiverad av kartan.

**Arbetslogg 2026-12-19, svensk tid.** Cirka 21:01–21:53, 52 min för bildläsning, karta och avstämningar. Före-vyer 21:06, komplettering för sidogångarna 21:11. M2:s 15 öppna rader för stråket stämmer med tabellen ovan. Båda originalbilderna har samma SHA-256 som respektive LFS-post i 49fd250. Ingen byggtid, spelkörning eller väntan på byggkö.

**Överlämning.** Vänta på M2:s huskarta och orkestratörens återupptagning före beslut om form, mått, provordning, mark, fästen eller analyscommit. Endast kartläggning. Ingen modell, inkoppling eller gemensam ändring har gjorts.
