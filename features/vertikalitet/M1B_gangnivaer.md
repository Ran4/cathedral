Status: Köad 2026-12-19 · ⟨par 29⟩ · förstudie på bb7abe8 klar. Mått för avstämning med M1A och M2. Spelkod, ombakningsbeslut, gångprov och integration återstår.

Gången under Bellfoots trappa, med valvet mot torget, står i [M9C](M9C_bellfoot.md). Trappan själv står kvar här.

# M1B · Sammanhängande gångnivåer

Samma ägare följer gångnivåer från analys till verifierat resultat. Utgå från
originalspecen och aktuell develop. Kartlägg hur spelare, invånare, rutter,
kollisionsband och befintliga flervåningsrum hanterar höjd och passage under.

**Första leverans.** Beskriv här två byggbara sektioner med mått, anslutningar,
höjdvinst, fri höjd och reservväg. Pröva vad som krävs för att gå upp, vidare
och ner samt för att samtidigt passera under. Redovisa vem som kan använda
vilken nivå, påverkan på sikt, dörrar, service, sparning och kostnad. Ange
testfall och risker för befintligt marknät. Stäm av mot förstudien och dess
promenadvyer innan spelkod ändras.

**Därefter.** Äg lösningen för gångbara nivåer och dess egna tester. Husvolymer,
tak och platsernas utformning tillhör andra. Bestäm verklig sträcka och gränssnitt
med integratören, som äger gemensam inkoppling, delade filer, eventuell ombakning,
kö, byggjobb och slutkontroll.

**Godkännande.** Visa en obruten promenad i båda riktningarna med ordinarie
kontroller, även under nivån och via reservvägen. Kontrollera att avsedd trafik
når sina mål, att höjdlager hålls isär och att levererade trappor, kanter och
tjänster fungerar. Rätta fynd efter oberoende granskning. Registrera vad som
återstår tills resultatet är integrerat och verifierat.

## Beslut att ta före bygge

1. **Bellfoot först.** Gör trappans mitt lika framkomlig som dess högra sida. Låt
   spelaren gå vidare från den stumma tornväggen, se torget från sidan och välja
   väg tillbaka. Samma markexport bör räcka. Går något nytt stöd ned i gångbandet
   måste det flyttas eller redovisas för M2 före bygge.
2. **Gradines flank mot Cinder för störst räckvidd.** Två skilda trappfötter mellan
   västinfarten och vägen mot Tallage. Sträckan märks från startstråket, ovanför
   stånden och när man går mellan verkstad och handelshus. Rekommendera en gemensam
   provbakning. Behåll Bellfoot som fristående leverans om mark eller sparningar
   inte klarar den. Inga låtsastrappor på kvarvarande gångbara celler.

Måtten nedan är projekterade från plan, byggkod, kollisionsavtryck och gångkarta.
Bildserierna visar utgångsläget. Nya vyer och framkomlighet behöver bevisas i spel.
Alla mått i meter i dagens värld, XZ i plan, +X norr, +Z väster, Y upp. Y för en
gångyta betyder fotsula. Talpar skrivs (X / Z). Äldre leveranser kan ha koordinater
från tiden före stadens krympning.

## 1 · Bellfoot, en slinga runt det ljusa schaktet

**Felet går att lokalisera.** På X 40,50 går P03 från Z −155,20 till −162,948
(kropp 0,902 → 3,462). P04 från −175,86 stannar vid −164,052 (9,612 → 4,077).
Fortsatt gång ger noll i båda fallen. Det är exakt de två sidorna av stolpe 329,
X 40,10–40,50 och Z −163,70…−163,30, utökade med 0,352. Stenöverliggaren till
X 40,65 syns i ansiktet men saknar egen box. På X 41,40 klarar P06/P07 hela
0,902 ↔ 9,612 utan flyg. P06 slutar mot sten. Den ritade övre vaktdörren ligger
bakom fasadplanet Z −176,50. P08 visar även att bottenvåningens portik har en
bakvägg. Ingen av dörrbilderna är en genväg till tornets dörr på motsatt sida.

**Loppet.** Behåll X 38,95–42,05, fot Z −158,00, första plan Y 0,10 och
stigningen 0,205. Behåll steg 0–15 med djup 0,42 och samma nosar, inklusive
de tio avtrycken 330–339 i den ordnade exporten. Föreslagen fortsättning

| Del | Z i uppförsriktning | Ovansida Y och anslutning |
|---|---|---|
| Steg 16–19 | −164,72 → −166,00 | 4 × 0,32 i plan till sista steg 3,995 |
| Mellanplan 20 | −166,00 → −168,00 | 4,20. Tvärgång till X 32,15 över portiken, undersida 3,95 på befintlig mur |
| Steg 21–41 | −168,00 → −174,72 | 21 × 0,32 i plan, sista steg 8,505 |
| Tornplan 42 | −174,72 → −176,50 | 8,71. Djup 1,78 mot tidigare 0,86. Fortsätt i −X till X 32,15 |
| Yttre retur | −174,72 → −168,00 | 22 fall à 0,205 till 4,20 med 21 mellanliggande plansteg. X 32,15–34,45 |

Gå upp på huvudloppet, vänd längs tornet, se ned mot utroparen och torgets
folkliv genom en öppen överdel av räcket. Följ murens utsida ned, korsa vid
Y 4,20 och återta nedre loppet. Omvänt kan man välja utsidan redan på mellanplanet.
Gemensam fot, två vägar mellan planen. Den gamla raka vägen ned är alltid öppen.
Låt kalkstensvangens avslut, slitna hörn och en svängande trähandledare visa vägen
åt sidan före stenen. Behåll stängd vaktpanel inom tornets väggzon efter avstämning.

* Sänk högra stolpens topp från 3,85 till undersidan av steg 12 vid 2,26 med
  oförändrat XZ och plats i byggordningen. Avsluta huvud, överliggare och knästräva
  vid stenribban X 38,72. Bär tillbaka änden till mellanplanet med en längsgående
  balk ovan brädtaket. Kontrollera båda bindbjälkarna mot nya undersidor. Låt
  torgets ljus fortsätta in över den låga muren. Inget trä genom gångvolymen.
* Stäm synlig undersida mot box. I dag är stegen 0,66 tjocka på bild och 0,30
  i fysiken. Vid steg 10 börjar fri mark enligt exporten redan vid underkant 1,85.
  Tunna lokalt till exempelvis 0,23 där (1,92 fritt). Bevara sidopassagen mellan
  Z −162,23 och −163,30, endast 0,366 kvar för kroppens mitt i trängsta snittet.
  Detta är ingen huvudväg. Pröva även fotsten, lykta, låda och säckar i närbild.
* Räkna 0,15 per räcke inom bredden. Fritt 2,80 i huvudloppet, 2,00 i returen,
  1,70 över mellanplanet. Håll minst 1,25 fritt i djupled för sidovändningen
  uppe efter väggzon och räcke. Lämna öppningar i räckena vid alla byten.
  Skydda tornfönstret vid X ≈42,25, Y 8,35 genom indrag av däckets innerhörn
  vid X >41,55, Z <−176,25. Reservera 0,35 längs väggen för bleck och panel.
* Under returen bär stenkonsoler från muren vid X 34,45 och tornet över hörnet
  vid X 33,80. Håll minst 3,20 fritt över markstråket X 31–34, Z −175…−158
  (816 av 816 cellcentra gångbara). Gå under på X 33, vik mot X 26 vid Z −173,5
  före Colms sten. Plan reserv vid X 28. Bevara Bell Way och noderna 565, 566,
  4669. Ingen ny pelare på marken eller täckning av hela ljusspringan.
* I portiken är väggavståndet 4,80, kroppens spelrum 4,096 före föremål.
  Brädtakets undersida är 3,15, bindbjälkarna börjar på 2,88 och lyktorna
  hänger lägre. Behåll den fria linjen X 37,50 från −174,40 till −154 och
  den befintliga växlingen från skugga till ljust torg i P01, P01_1 och P01_2.

**Bellfoot · genomförd del 2026-12-20.** På `e0c3cbf` når spelaren vaktplanet
på Y 8,71 längs både X 40,50 och X 41,40. Stolpen vid (40,30 / −163,50)
slutar under steg 12 på Y 2,26. Stenribban och längsbalken bär överliggaren.
Murarna, stolparna och de tio nedersta stegen behåller sina 14 markavtryck
i samma ordning. Ett indrag lämnar tornfönstret fritt. Bommen markerar den
stängda vaktpanelen. Tornets entré ligger kvar på motsatt sida. Från
mellanplanet på Y 4,20 leder en tvärgång i ek till 21 yttre trästeg.
Stenkonsoler, snedsträvor och vangstycken bär trappan över den fria markvägen.
I −51r gick spelaren hela slingan åt båda håll utan flyg (BA och BB). I −52r
gick spelaren tre gånger fram och tillbaka genom portiken på X 37,50 i skyfall.
Efter omtaget syns avtaget tidigare vid de nötta räckeshörnen, särskilt på
X 41,40. Slitaget på trästegen gör dem lättare att skilja åt uppifrån. Rakt
framifrån kan tvärräcket ännu se ut som ett stopp.
Däcket i P13 och andra trästeget i P21 skymmer namn bakom massivt material.
P21_1 och öppna räckesfack behåller fri sikt. Vi behåller den avskärmade
nattlyktan med 2,20 m räckvidd (−49r, `e0c3cbf`). Uppför syns tre steg i P87.
Nedför i P88 är två tydliga, det tredje svagt och planet mörkt. I −54r gav
2,24 m (−53r, `50ea2a6`) något tydligare första fotfäste i båda riktningarna
men en skarpare rund ljuskant. Ingen av de två läsarna hittade ut på planet
tidigare. Från marken syntes varken bart glas eller ljus genom balken.
Båda versionerna har 10 746 trianglar och 248 solider i trappan inklusive
båda murarna. Lyktan i nedersta stolpens järnband tillför separat 68 trianglar
i befintliga material och ingen ny solid. I −54r var medianen för bildtiden
över nio mätfönster per version 96,04 ms vid 2,20 m och 96,50 ms vid 2,24 m.
Se samlad acceptans på `82d1af7` under Bellfoot i
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/M2_samordning.md`. Gradines bro, mark, regnytor,
sparprov och gemensamma bakning återstår.

## 2 · Gradine, från stenfot till sned träbro

G05 visar verkstadens ensamma fönsteraxel och G06 handelshusets två med luckor
nedtill. G07 och G08 går på tvären framför dem med himmel och stånd i sidoljus.
Låt spelaren välja mellan ett skuggigt stråk i samma riktning och att stiga över
handeln för att se torget, arbetet vid fönstren och vägen vidare. G09 ger riktningen
mot rosen. Där syns bara en del av den genom en öppning. Kontrollera sikt igen
från mark och från ovan när motivet är laddat.

* Från västinfarten vid (−10 / 155,50) går en bred stentrappa i −X till −17,36.
  23 steg à 0,18 upp och 0,32 i plan till Y 4,14. Hela foten är sluten inom
  X −17,36…−10 och Z 154,30–156,70. Vänd på ett 2,40 brett plan X −19,76…−17,36,
  fortsätt i +Z till gången längs verkstaden på Z 158,50–160,90. Lämna ljus mellan
  trappryggen och huset. Den tidigare tänkta foten på Z 159,70 träffade G07.
* Följ gången till (−25,50 / 159,70). Den sneda bron går till (−37,25 / 162,38),
  12,05 lång. Håll ±1,20 i Z och 0,15 per räcke, alltså 2,10 fritt på rak del
  och ca 2,05 vinkelrätt på bron. Bär med parvisa synliga träfackverk i sidorna,
  tvärbjälkar och konsoler från bärande väggfält. Håll öppet för blicken mellan
  strävorna. Däck med balkar högst 0,44 djupt i spännvidden. Minst 3,70 fritt
  över X −34…−28, stöd vid husen tidigast Y 2,70. Inga pelare i stråket.
* Handelshusets utsiktsplan X −44…−37,25, Z 161,18–163,58. Sväng ned i −Z på
  X −41. Från mark vid Z 154,14 räknat blir det 22 plansteg à 0,32 och 23 steg
  à 0,18 inklusive anslutningen till planet. Sluten stenfot under de första 14,
  X −42,20…−39,80, Z 154,14–158,62. Steg 15 börjar på Y 2,70 med minst 2,40
  under. Bär övre loppet mellan sten och landning. G06 får stå kvar under det.
* Gå under snedbron i båda riktningarna mellan Z 145 och 177 på X −31
  (6 m reserverat, 3 072 av 3 072 gångbara cellcentra). Förbind även dörr 2566
  med 3820 via 9326–9328. Markvägen längs husen X −47…−5, Z 159–161 är fri
  i dagens karta (1 344 av 1 344). Reserv utanför båda fötterna på Z 150–153
  (2 016 av 2 016), mot nod 118 och Tallage. Lämna västinfartens 7 m, duvorna
  på (0 / 129), processionen X 1,55, entrén, statyerna och kyrkans silhuett fria.

## Reservation för M1A och anrop från M2

Nollbaserad kant i planens ordning. s längs ursprungskanten från första hörnet,
d utåt normalt från markväggen. Klipp s vid exakt hörn. Fria Y gäller den
gångbara delen i planen ovan. På trappor följer frihöjden 2,35 varje steg.

| Hus, kant, första hörn | Reserverat s | Fästen s | Fästen Y | Gångyta → fri till | Befintlig dörr |
|---|---|---|---|---|---|
| `omb_i0499`, 1, (−26,241 / 162,604) | 0–9,1240 | 0,85 och 7,90 | 2,70–3,90 | 4,14 → 6,49 | kant 3, nod 3820 |
| `omb_i0027`, 1, (−45,811 / 166,500) | 1,70–9,5761 | 2,20, 4,90 och 8,35 | 2,70–3,90 | 4,14 → 6,49 | kant 2, nod 2566 |
| `named_bellstand_tower`, 2, (55,80 / −176,50) | 13,70–22 | 15,80, 19,50 och 21,40 | 8,10–8,50 | 8,71 → 11,06 | kant 0, nod 656 |

* På båda korsvirkeshusen ligger fästena i sten vid d 0 och vid d 0,34 ovan
  Y 3,15. Sätt an mot verkligt väggliv och håll fönster, beslag och hela luckslag
  fria. Gångdäcket vid 0499 börjar som närmast vid d 1,378. Vid 0027 ger även
  det korta bandet 6,30–6,75 utkragning. Takfoten är vid d 0,68 + 0,55 = 1,23
  och Y ≈6,32. Behåll taket. Närmaste däckshörn (−37,25 / 163,58) ligger vid
  d 1,820. Det ger 0,590 i sidled och 0,196 kvar efter marginal 0,352 i båda
  axlarna. Gårdstrappan runt kant 0 och dess landning vid s 4,58–6,42,
  Y 3,15 behålls. Ingen koppling runt hörnet.
* M1A bevarar reserverad fasad, ger verkliga väggliv, takfall och nock, behåller
  markprismornas XZ och ordning och lägger höjdprismor helt över 1,81 utanför
  gångvolym. Vid konflikt omprövas form eller läge före bygge. Flytta även
  kollisionsgräns, skorsten, rök, djur, väggutrustning, ljus och regn med ändrat tak.
* M1B äger `city::walking_levels` med egna prov. M2 läser `reserved_edge` och
  `intersects_clearance` före formval. Kontrollera konvexa XZ-delar och slutna
  Y-intervall även vid kontakt, sväng och stegsvep. `bellfoot` ersätter gamla
  stolpar till och med övre vaktdörrens beslag i `build_bellfoot_passage` på
  samma plats i ordningen. Behåll brädor, murar, nedre dörr, ljus och anslag.
  `gradine` anropas en gång därefter vid godkänd markändring. Hämta alla
  `face_at(id, kant, s, y)` före första byggdel, även på oförändrade värdar.
  Vid saknat fäste måste formen omprövas. M2 styr gemensamma anrop, material,
  övrig stad, väder via `rain_surface`, styrenhet, simulering, bakning och körning.

## Vad som redan fungerar och var gränsen går

* Stadens 1 108 huspolygoner ger normalt full kollision upp till nock, med
  separata utkragningar i bilden. Lanthorn har egen scen. Eel Bridges huskropp
  är solid från 4,25, mälteriet från 3,80. Gatugallerierna har kolliderande
  platta 4,42–4,68 mellan dekorativa väggar. Gårdstrapporna har endast landning
  med kollision. Balkonger och nordtornets ställning saknar gångkedja.
  The Cuts marklyft 0,25, kant 0,24, ramper 1,675 och sexstegslopp vid fem
  vattenstrappor hör till en enda lokal markprofil. Ett högsta Y per XZ skulle
  lyfta även den som går under en bro.
* M5/M8 har fyra rum och sex trösklar. Utvecklarhusets 18 steg à 0,175/0,28
  når 3,15. Tallages butik på 0,175 når loft 3,325, tjänstedörr, jämförelserum
  och taktäckt gårdstrappa. Skydda lås, hissens tidsförsprång och den långa
  allmänna vägen runt kvarteret. Låt även Gaunt och Ilvane behålla sina trånga
  ljusöppningar för M3A/B. Ett mörkt väggstopp som A09_1 är inget gångbevis.
* Bilderna av Bellfoot och Bellstand motiverar det diagonala stenloppet och
  en utsida som låter folk se ned på torget. Från Gradine, Cinder Row och Eel
  Bridge kommer sidoljus, arbetsöppningar, kraftiga snedstöd och läsbara ändar.
  Bevara smedjans öppningar, tork- och handelsstråken vid Draper's Reach och
  Wickmarket samt fiskespöets verkliga sill och sikt från båda håll vid Eel.
  Där skulle en trappa in i den redan solida bron kräva nytt skal och nya
  målpunkter. Needle har 1,20 stenremsa och mer fri mark intill. Bedöm verklig
  bredd och sikt mot ljus, även i H01–H03, inte efter beläggningens färg.

### Fötter, tjänster och regn

Spelaren går i 120 Hz med svept kropp ±(0,35 / 0,90 / 0,35), marginal 0,002.
Efter stillastående är kropp Y ungefär golv +0,902 och öga +1,552. `step_up`
övervinner högst 0,22 vid markkontakt och hinder. Nedför verkar tyngdkraften.
Vid 8 och 12 m/s kan flera steg passeras i luften. Prova stopp, tvärvändning,
diagonal, hopp och fall i verklig fart. Skarvar får inte ge dubbla stighöjder.
Sikta på synligt räcke minst 1,30 över intilliggande steg (hopptopp ca 1,11),
sammanhängande även vid svängar. Förankra låg ända i högre vang över markbandet
på Bellfoot och låt de nedersta stegen vara öppna. Inga osynliga förlängningar.
Vid oavsiktliga språng nedför prövas först lopp och vilplan. Eventuell lokal
nedstegshjälp bara med M2, aldrig en ändring av all stadens gravitation.

* **Första etappens övre gång är för spelaren.** Invånare, handlare, vakter,
  hundar, vagnar och följen fortsätter på marken vid sim-Y 0,91. Behåll
  Bellfoot 562, Bellstand 481, Colms sten 568, straffstock, duvor, klockan
  Scold, vädersällskap och försäljning samt Gradine 467. Ingen ny tjänst eller
  obligatorisk uppgift uppe. Gatuvägen förblir tillgänglig utan trappor.
* Om ett senare uppdrag behöver en invånare uppe krävs avsiktligt mål och
  tredimensionella noder via `NavData::with_rooms`. Fötterna måste på fri mark
  ha en exakt rak länk till en gatunod inom 30 m. `cuts_through` hindrar genvägar
  gatunivå–rum–gatunivå. Nya noder ändrar sparningsfingeravtrycket.
* Gatan under och däcket över kan ligga på samma XZ. `hands_meet` tillämpar
  våningsgränsen 2,50 endast om en part känns igen av `layer_node`. På öppen
  trappa behövs separat kontroll mot mellanliggande golv för föremål inom
  4 m, grepp, erbjudanden och brott. Prova särskilt steg 10–19, där avstånd
  ensamt inte räcker. M2 kontrollerar även krita, dörrhandtag, vakteskort,
  siktrapport och NPC-mål. Kropp bakom däck ska vara skymd, person genom
  öppet räcke synlig. Samtal genom fri luft kan höras även mellan nivåer.
* Simuleringens `Shelter::contains` läser endast XZ. `cover_label` kan ge
  skydd på en öppen övervåning vid Bellfoot och inget under Gradines nya bro.
  Renderingens 2 m-raster lägger i dag ett tak på 8,20 över X 28,30–43,80,
  Z −176…−158. Skydd för lyssnaren kräver Y under träffhöjd minus 0,15.
  M2 ersätter rektangeln först när både befintliga och nya faktiska ytor,
  hål, kanter och överlapp täcks. Jämför samma XZ på mark, trappa och plan
  med kroppens respektive kamerans Y. Öppet uppe ska vara vått, täckt nere
  torrt. Använd höjdmedveten kontroll för spelarens simbesked separat från
  NPC:s 18 skyddsplatser. Behåll inbjudan #100 i själva portiken under 3,15
  och Wickmarkets brödköp. Kontrollera slagregn, takdropp, skuggor och lyktor.

### Mark och sparningar

Bandet 0,01–1,81 är inklusivt. `solid_footprints_in_band` ger först boxar,
sedan prismor i ordning. Även ett överlappande extra stöd ändrar exporten.
Mål för Bellfoot är exakt samma 1 848 avtryck, inklusive 326–339. Jämför
hela följden före och efter. Inga undantag i exporten eller dynamiska
ersättningar för permanent byggnad.

Vid Gradine upptar stenfötterna 28,416 m². På befintligt 0,25-raster ligger
290 + 170 gångbara cellcentra i rektanglarna före ny rasterisering och
erosion 0,35. Det är inte slutlig kartdiff. Närmaste grafkanter är 10,125 och
9,675 bort. Ingen av 10 215 kanter eller invånarnas bakade hem- och grafvägar
korsar rektanglarna utvidgade 0,35. Detta talar för bibehållna index, utan att
garantera dem. Raka fria förflyttningar och sparade delsträckor kan ändå påverkas.

1. M2 tar en isolerad export av verklig kollision och bakar hela navigeringen
   inklusive gångbredder och invånarplatser, sedan platser och hem. Använd
   godkänd exportväg utan manuella ignorerade tester. Kontrollera varje ändrad
   cell per ägare, en sammanhängande yta, även katedralens mittgång. Jämför
   10 169 gatunoder, alla kanter, 1 101 dörrar inklusive kantval, 70 platser,
   29 skydd med verkliga ruttpunkter, 413 hem, ståplatser och fasta spelreferenser.
2. Format 8 och `geometry_fingerprint` måste stämma för befintliga sparningar.
   Jämför ordnade nod-XZ, rums-Y, platsnamn och noder, hus-ID och dörrnoder,
   invånarfältens ID och antal platser, antal skyddspunkter, trösklar, möbel-ID,
   områden och skydd. Bitkarta, alla kanter och själva kollisionsvärlden täcks
   inte av summan. En ombakning med identiska index och fingeravtryck kan alltså
   fungera. Förskjutna index kräver omtag eller uttrycklig verifierad migrering.
   Behåll `RestoreError::Geometry` och den levande staden vid nekad laddning.
3. M2 provar privata sparningar från bb7abe8 vid båda stolpstoppen, högre steg,
   i nya fundament, i flyg och med en rutt tvärs igenom. Kontrollera spelare,
   NPC, hund, rörelseväg och grepp även när laddning accepteras. Vid konflikt
   krävs säker korrigering av berörd position till samma nåbara sida och ny
   väg till bevarat mål, annars omprövas geometrin. Kontrollera både startladdning
   och laddning i spel samt nya tur- och retursparningar uppe och nere.

### Verifiering vid samordnad integration

* Egna mått-, kontakt- och motprov mot verkliga hus, avtryck och bitkarta.
  Därefter helstadens `built_collision_world`, även prismor och dörrbarriärer.
  `the_step_up_climbs_a_stair_riser_and_refuses_a_kerb` är ett enstaka steg.
  Återprova `the_player_walks_up_the_dev_stair_without_flying`,
  `the_player_walks_to_the_comparison_room_from_the_square_and_from_the_court`
  och `the_public_way_is_longer_than_the_hoist`.
* Kontrollera `the_cut_collides_exactly_the_riser_and_the_bollards`,
  `slow::no_walkable_cell_is_solid`, `graph_matches_bitset`,
  `every_named_place_is_reachable`, `every_door_is_reachable`,
  `roads_are_walkable_end_to_end`, `lanes_clear_the_walls_between_their_vertices`,
  `the_door_you_see_is_the_door_you_walk_to`, `named_cover_probes_and_open_square_are_classified`,
  `the_shipped_highmarket_walks_in_under_real_rain_and_trades_again`,
  `square_sees_the_lit_bell_at_rest_and_at_all_nine_muted_contacts` och
  `a_save_of_another_version_or_city_or_with_a_body_nowhere_is_refused`.
* Matcha P01–P04, P06–P08, B01–B03, G01–G02, G05–G09 och L01.
  Upprepa P03/P04 och P06/P07 på exakt X 40,50 och 41,40. Båda ska utan
  sidokorrigering nå övre planet och gå tillbaka. Gå även hela slingorna,
  under och runt, i båda riktningarna. Bara startpositionen får sättas direkt.
  Spara verkliga lägen, fri höjd, laddat motiv och gångläge. Uteslut uppvärmning,
  upprepade stoppbilder som framsteg och HUD-namn som bevis för sikt.
* Återanvänd material och sammanför fasta delar i maskor. Mät antal trianglar,
  batcher, solider och tid för svep, sikt och bildruta på samma promenad.
  `batched_city_keeps_render_entity_count_bounded` fångar bara en del av kostnaden.
  Inga nya ljuskällor behövs för att läsa formerna. Endast integratörens privata,
  tysta körningar under ordinarie CPU-tak. Oberoende granskning före godkännande.
