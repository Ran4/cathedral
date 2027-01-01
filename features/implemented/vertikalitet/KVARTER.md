Status: 2027-01-02 · Historik. Arbetet är klart, se [vertikalitet.md](../vertikalitet.md). Så stod det 2026-12-19: M0 inventerat. M1A och M2 först. M5 godkänt för kartläggning. M10 kräver separat köbeslut.

# Gatorna mellan platserna

Läs den egna gruppen nedan och gå dess sträckor. Korta vägen tvärs en
gård, ankomsten från en arbetsgata och återvägen genom en gränd räknas
lika mycket som en torgentré. Utgå från nuvarande
`/home/ran/src/rust/cathedralbevy/lore/places/ombreval_buildings.json` och de verkliga spelbilderna.
Planen använder meter och nollbaserade kanter. +X norr, −Z öster.
X01–X10 är **vynamn**, samtliga startar i gångläge.

## Två olika problem

**Husens upprepning.** M1A:s inventering vid `ed23188` omfattar 468 gatuhus
och 575 utfyllnadshus. 490 har samma utkragning 0,34 och 0,68 m runtom.
Av 1 043 sadeltak ligger 1 040 inom 30–40°. På 405 av 468 gatuhus
vänder gaveln mot vägen. Planen ger 120 överlappande väggpar strax över
Y 6,30. Undersök de 479 möjliga takmötena i tre dimensioner innan ett
möte klassas som fel. M1A väljer verkliga volymer för hela rader med
hänsyn till lägre grannar, dörr, ljus, takriktning och inpassning. Lås
skyddade lägen. Öppning i väggen, indragen våning med sidotak och
genomblick under ett hus ger olika verkan även vid samma nockhöjd.

**Rummet mellan husen.** H01 vidgar sig från 7,20 m mellan väggarna
till ett fält efter ungefär 12,5 m gång. Smal beläggning fortsätter i
N01 mitt i ett rum på cirka 55 m, medan H12 på samma stråk bara har
3,20 m vägg till vägg och cirka 2,22 m för kroppsmitt. En ny nock löser
inte skillnaden. Pröva omställda volymer, gårdsflyglar, förskjutna
hörn, indragna bottenvåningar, låga arbetstak och nya kanter där det
finns plats. Låt öppna ytor motiveras av vändning, handel, samling, ljus
eller sikt till ett mål. Gå bredvid stenstråket också.

### Gemensam metod för M5 och M10

1. Kartlägg utrymmet först. Bind formen efter M1A:s första omprov. Läs av
   `HouseForms` och stadens ordinarie öppningsplan. Varje platsägare lämnar
   en lista över exakt hus, s-intervall, XZ, Y, infästning, fritt utrymme,
   vy och berörda dörrar till M2 **före** utformning. Tilldela bara en
   ägare per sida av en skarv. Befintliga markavtryck är utgångspunkten.
   Ändrade tomter, genvägar, nya uthus på mark eller flyttade fasader
   kan gå långt efter separat beslut och egen navigeringskontroll.
2. Rita tre tvärsnitt per stråk, även där det öppnar sig och vid smalaste
   hörnet. Mät första vägg i gatuplanet och vid ögonhöjd, lägsta
   undersida, väggliv över 3,15 och 6,30, fri väg med kropp, hur mycket himmel man ser,
   första och sista steget där nästa mål går att känna igen.
   Jämför verkliga kroppslägen. `/tmp/cathedral-vertical-20261219-smRFIY/dev/sections.tsv` och
   `/tmp/cathedral-vertical-20261219-smRFIY/dev/sektioner-x.tsv` är enkla strålar
   tvärs kameran mot huspolygoner. De bortser från bl.a. broar, valv,
   vagnar och övervåningar. M1A:s tvärsnitt följer vägens normal. Därför
   anges exempelvis 55,39 respektive 55,21 i N01.
3. Prova först två olika gatusekvenser i varje område. Lös bärning,
   takmöte, dränering, föremålens fästen och övergång till mark i samma
   sektion. Låt kalkstensfot bli nött vid steg, gårdsgrus nå fram till
   kantsten, fogar följa lasten och torra fickor ligga under taket.
   Kontrollera regn, kväll, skuggor och mötande kroppar. Bevara befintliga
   öppna ytor där gående behöver överblick över en korsning.
4. Återanvänd beräkning av grannkontakt, fri volym, skurna väggar, tak,
   batchning och avståndsvisning. Låt yrke, läge och närmaste siktmål styra
   vad som ska byggas. Håll tillbaka upprepade övergångar av samma höjd
   och samma bredd. X01 och X03 visar redan snarlika täckta tvärgångar.
   Ett lyckat prov får spridas först efter bildkritik på en ny gata.

## M5 · första två fristående försök

**M5A, östra bostadsraderna.** Föreslagen modul `east_frontages`,
lokala prov med samma namn. Avgränsa till `east_residential_1` och
`east_residential_2` samt övergången till `east_wall_road`. Undanta
Bellstand, Ilvane och namngivna gjuterier. Mät mellan de två gavlarna i
H03, H01:s skuggiga infart och H15 mot `omb_f0405`. Behåll H05:s
tvätt och balkongdjup. X01 går 32,59 m mellan fasadrader på 7,20 m. Vid
X01_2 går mätstrålen genom ett hål åt höger och når `omb_i0058`
på 34,72 m. Pröva vad en gående faktiskt kan nå genom öppningen. Det mörka planet leder förbi en täckt gång till en ljus krök.
Pröva en djup sidoficka och en avtrappning som gör det möjligt att läsa
både vart man går och vad som händer i huset. I X02 går man från ett
bart förfält (81,06 m mellan träffar) in mellan husen (7,90 m) på 33,26 m. Låt en sidolänga
före mynningen fånga upp gatulinjen. Bevara en tydlig ljussida.
Nyckelprov H01 → H01_2 och X01/X02. Annan granskare går H16 tillbaka
och X03 längs `bellfounder_spur`, där liknande överbyggnad i starkt
motljus riskerar att ge samma rum en andra gång.

**M5B, södra tvärgatorna.** Föreslagen modul `river_courts`,
`river_west_lane` och delen av `river_ward_cross` på sidan
X < −270. Avsluta före Cut, Gaunt, Shambles och Tanner. X04 går 33,05 m
från en jordyta genom ett löst huspar till kupolglimten. I X05 ser man
från en lång skuggig husrad över en nästan tom korsning med ett fristående
korsvirkeshus och en svart gavel. H04 går i samma riktning. Låt entrésidan
få ett lägre, omgärdat arbetsrum med en sned passage, håll motstående
korsning öppen för utblick och vändning. Mät hur mötande kan passera
gårdsstängningen även när någon står i dörren. Prova X04 och H04. Granska
X05 omvänt och ta ett nytt tvärsteg ut på hjulspåret. H08 på andra sidan
Cut förblir ett oändrat jämförelsemotiv för M2, inte en del av byggytan.

Avståndet mellan ingreppen medger egna planer, tester och moduler.
A och B rör aldrig varandras vyer. M2 granskar hur vardera ansluter
till den vanliga husformen och tar ett område i taget genom markkontroll.

## M10 · spridning efter jämförelse

**M10A, norra portstråken.** Egen modul `north_workyards`. H06,
X06–X08 på `north_east_arc`, `north_cross_2` och `stone_west_spur`,
utanför Coswalds polygon. X06 går 32,66 m mellan puts och upprepade
svarta socklar med en verklig gårdstrappa i slutet. Två mellanbilder
skymdes av gående. Återuppta på X06_3 och ta om delsträckan. På X07
kommer kranhjulet fram från sidan efter den långa låga väggen. Bevara
tidpunkten då man ser lyftet. Bryt väggen med en arbetsöppning, rikta
angöring och skydd mot den, låt kortsidan ta upp höjdskillnaden.
X08_2–X08_3 visar ytterligare en ljus gavelrad framför en stor mörk,
jämnhög fond. Låt övergången kulminera i timmermagasinens olika höjder,
med en lägre ankomstsida att orientera sig efter. Stäm av mot
`named_seven_lofts_1` till `named_seven_lofts_7` innan ingrepp. Prova
X06 och X08, låt annan granskare gå H06 och X07 mot gården med last.

**M10B, handelsgårdarna i väster.** Egen modul `west_cloth_yards`.
Avgränsa `west_residential_1`, `west_residential_2` och `wick_north`
mot de redan låsta tyghallarna och marknaden. H02 går i ett cirka 36 m
brett rum. X09 går 33,12 m mot två gula gavlar och en svart fond i
vinkel, X10 mynnar rakt mot samma typ av fristående timmerhus. Ge
gårdsdjup bakom en smalare entré och rum för byte mellan upplag och
hem. Låt ett lågt hus få vara kvar nära ett högt, med takfot som skyddar
gårdsarbetet och sidoljus vid tröskeln. Prova H02 och X09 från båda håll.
Granska X10 och ny infart från lyftloftet. X09:s fond får inte ändras
samtidigt från norr. Låt M2 låsa magasinens volymer under parallellt
arbete och pröva eventuell ändring av deras fond separat efteråt.

## M12 · utanför de valda motiven

Mät den sammanlagda effekten av M1A och de lokala ombyggnaderna. Följ
samma 49 vägar som i M1A:s kartläggning, tvärs vägmitt med 2 m mellan
prov från första metern. Jämför de 691 tidigare exponerade vanliga husen
och fånga nytillkomna. Redovisa per distrikt vilka hus och markytor som
spelaren faktiskt passerar, med kvarvarande långsträckta upprepningar,
bredd, ljus, takmöten, återkommande överbyggnader och övergivna ytor.
Ett hus som ändrats bakom en skymmande fasad är ingen belagd förbättring.

* Följ minst en obruten provpromenad per distrikt. Ta dessutom svagaste
  kvarvarande likformiga husraden och största oförklarade tomrummet i
  varje väderstreck. Välj ur plan och resultat före sista korrigering.
  Kontrollera i bägge riktningarna med en person vid öppningarna.
* Jämför övergångar i stället för enbart toppmotiven. Ta verkstad till
  bostad, torg till passage, trappa till bakväg och gatans mörka kant
  tillbaka mot ett riktmärke. Efter 20–40 m ska en oberoende granskare
  kunna beskriva en verklig rumslig skillnad och hitta ut igen.
  Låt avsiktligt obrutna perspektiv som Cut och processionsrummet behålla
  sin längd. Återställ lugn om samma växel lagts i varje kvarter.
* En utebliven skillnad i flera distrikt går tillbaka till hus- eller
  gaturumsägaren med före/efter och ny mätpunkt. Ett tappat siktmål,
  en oläslig passage eller ett klippande tak rättas vid källan även när
  antalet nya former är högt. Följ upp med kostnad, byggordning, äldre
  sparningar och egen ny promenad. De fyra separata slutstråken används
  först efter den genomgången.
