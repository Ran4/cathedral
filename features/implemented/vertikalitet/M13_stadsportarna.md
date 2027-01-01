Status: 2027-01-02 · **Inne i develop** sedan 2026-12-31 (bygge 54). Kvar: mäta Stone Gate från samma ställe som de andra portarna. 0,34 ms i valvet, gränsen är 0,2, men grafikkortet tog lika lång tid med och utan portarna.

Läget 2026-12-31: **River Gate, Stone Gate, Wool Gate och Harne Gate är i develop (53),** och hällarna och slaglisten i 54. Mätt per port: 0,0, +0,3, +0,1 och 0,0 ms. **Stone Gate är över gränsen 0,2 inne i valvet** (0,34 ± 0,10) och släpptes in som undantag. Att göra den lättare är kvar. Reed Postern har en egen spec, `features/implemented/reed_postern.md`, och en gång med en dörr sedan 58 (byggt, inte sett i spelet).

# M13 · Stadsportarna, River Gate först

I dag är fyra av stadens fem portar samma lådor: två släta torn och en slät stenlåda mellan dem på 8,5 meters höjd.
River Gate får den första riktiga formen. Den görs av delar som de andra portarna kan ta med egna mått.

## Vilka portar det gäller

| Port | Mitt | Passage | Torn | Låda över | Blad | Bom |
|---|---|---:|---:|---|---|---|
| River Gate | (−353,5; −94,5) | 33 m | 2 | ja | två, 16,4 m var | ja |
| Stone Gate | (346,5; 94,5) | 24 m | 2 | ja | två, 11,9 m var | nej |
| Wool Gate | (−24,5; 357) | 14 m | 2 | ja | **inga** | nej |
| Harne Gate | (10,5; −465,5) | 14 m | 2 | ja | **inga** | nej |
| Reed Postern | (−318,5; −374,5) | 0 m, sedan 58 en gång på 2,6 m genom tornet | 1 | nej | inga, sedan 58 ett på 2,1 m | nej |

* **Lådorna** kommer ur en enda lista, `build_gatehouses` i `src/city/mod.rs`. **Tornen** är vanliga hus i planen
  (`gate_wool_1` och så vidare) med takfoten på 20 m, Reed Posterns på 17 m.
* **Bladen** i River Gate och Stone Gate görs av samma funktion, `spawn_paired_leaves` i `src/city/gates.rs`, bara olika långa.
* **Wool Gate och Harne Gate är öppna hål dygnet runt.** Vakterna står där, men det finns inget att stänga.
* **Genom Reed Postern går ingen väg för vagnar.** Tornet står mitt i öppningen i muren, och provet i `src/city/wall_ground/tests/ring.rs`
  håller fast det (`blocked_by`). Till och med 57 var tornet helt. Sedan 58 går det att gå genom det till fots.

## Delarna

De ligger i `scripts/gates/parts.py` och tar måtten ur en `Gate`: passagens bredd, djupet, tornens plan, bladens längd och höjd,
valvens vederlag och pilhöjd. X går från utsidan mot staden och Z längs muren, så att samma del passar alla väderstreck.

| Del | Vad den gör | Vad porten bestämmer |
|---|---|---|
| Valv | flackt stickbågigt valv av huggna stenar i två eller tre ordningar, med undersida, sot och murfyllning | bredd, vederlag, pilhöjd, antal ordningar, ett eller två valv |
| Blad | ekplankor av olika bredd, sparkbräder, järnband, nitar, dragstag, hjul och en liten dörr | längd, höjd, om dörren finns och var |
| Järn och bom | skarvad bom, band och kedjor genom valvet | om den finns, höjderna |
| Krön | bröstvärn med igenmurade krön, rasade och lagade delar, brädor, takfot och lastlucka | antal krön, vilka som rasat, var luckan sitter |
| Torn | väggar och gavlar av olika murlag, hörnstenar, gluggar och list. Staden lägger taket och skorstenarna och hänger fönster och dörrar som förut | planen, takfoten, var gluggarna sitter |
| Mark | tröskel med hjulspår och bågarna efter bladens hjul, i en egen kopia av torgens sten (`tally::Stuff::flags`). Den mörknar i regn, och gatukoden tar den inte | körfälten, hur ljusa hällarna är |
| Stadsmuren | där den slutar intill en port får den tornens sten, hörnkedjor och kragstenar, 3 cm utanför den gamla | var änden är, hur långt stenen går innan den är som murens |

**Upprepningen på tornen:** väggens bild är 5 m hög, och på en 20 m hög vägg syns den som fyra vågräta band. Nu delas väggen i
murlag på två till fem skift. Varje lag tas från ett eget ställe i bilden, och skarven ligger alltid i en fog.

**Sotet:** regnet har dragit ut det under gluggarna i svaga ränder. Ljuset i muren intill ett hål mäts en bit ut från väggen, för
annars ligger mätpunkten bakom sidostenarna och rutan blir svart.

**Murstumparna i Stone Gate och River Gate är borta** (2026-12-29). Båda portarna ligger i ett hörn av muren, och öppningen skars bara
ut på den ena sidan av hörnet. `bays_in_a_gate` i `src/city/mod.rs` lämnar de två första facken på nästa sida obyggda, hela, så att
alla andra fack ligger där de låg. Stone Gate gick från 13,4 till 24 m och River Gate från 24,9 till 33 m.

**Muren vid Wool Gate** går förbi bakom båda tornen, 17,5 m närmare staden än portens mitt. Stenen övergår i den gamla murens på 16
till 18 m. Hela muren i den nya stenen är ett eget steg (54).

## River Gate

**Loren:** "the broadest working gate, with paired leaves, a porter wicket, toll shelter, dung ruts, and room for one cart to wait
while another passes" (`lore/places/00_city_plan.md`). Porten stängs vid högvatten, och resan ska synligt förlora floden där.

* **Två valv.** Ett lågt mot floden, från 2,95 m vid tornen till 7,1 m i mitten, som bladen stänger mot. Ett högt mot staden,
  från 8,2 till 11,0 m, som de öppnas under.
* **Bladen** är lika långa, höga och tjocka som förut, med samma gångjärn. Södra bladet har bärarnas dörr. Den är en bild och
  går inte att öppna. Bredvid den står tullens kritstreck.
* **Bommen** är tre skarvade stockar i fyra kedjor som går upp i valvet.
* **Magasinet** står på en bröstvärn som murats igen. Några krön har rasat och lagats med småsten. En lastlucka hänger över gatan.
* **Sidorna:** tullens lucka i norra väggen och högvattnets märken i den södra, utan att något står ut i vägen.
* **Marken:** en nött tröskel med spår för två vagnar, och bågarna som hjulen under bladen har slitit.
* **Vem:** Colm Bram (`p00ad`) vaktar, Tobin Tarn (`ebhid`) bär otullade knyten efter mörkret, och Gile of Harne (`hgiha`) äter där.

**Får inte ändras:** gångjärnen, bladens yttre mått, bommens höjder, tiderna och ljuden, `DynamicBarrier`, noderna, platserna
där folk står, regnskyddet i valvet och eldkorgen. Inget nytt hinder under 1,81 m.

**Krav**

* Högst 30 000 trianglar nära och 2 000 på håll. Högst 0,2 ms per bildruta, mätt med och utan spaken i samma jobb.
* Inga nya materialsorter.
* Sedd i spelet öppen, halvvägs och stängd, från gatan och från kajen, i båda städerna.
* Bladen och bommen går fritt från valven i hela rörelsen, med ett motfall i provet.

**Spakar:** `CATHEDRAL_OLD_GATES=1` ritar lådorna och bladen som förut, för att mäta. `CATHEDRAL_RIVER_GATE=0.5` håller bladen
halvvägs, för att titta: 1 är öppen och 0 är stängd. Hindret och klockan bryr sig inte om den.

## Stone Gate

**Loren:** "The largest timber cannot pass under a decorative barbican full of sharp turns. The defense therefore uses paired outer and
inner doors with a straight but steeply controlled throat. A side wicket and inspection shelter keep foot traffic away from moving
loads." (`lore/places/03_new_places_and_infrastructure.md`)

* **Ett valv** rakt igenom, från 8,6 till 11,0 m, kalkat vitt på undersidan. Inget hänger under det.
* **Bladen** är de som klockan stänger i dag, med samma mått. Över dem är det öppet, så de har spikar på överkanten.
* **Ytterbladen** gjordes för en belägring. De ligger uppfällda mot tornens utsida och går inte att stänga. Stensättarna ritar valv i
  krita på det ena.
* **Kalken** ligger på allt som vagnarna går förbi, tjockast längst ner. **Virket** har skrapat sig genom den, och längs väggarna sitter
  slitna ekbalkar.
* **Krönet** är öppet, med tinnar och en rad skottgluggar på utsidan.
* **Till fots:** ett tak på konsoler, en sidodörr som är en bild, räknebrädan och ramarna som blocken mäts mot.
* **Marken:** räfflad sten där vagnarna bromsar, och hjulspår där de kör i spelet. Kalkdammet på gatan är gators (1096).

Räknat: 20 950 trianglar nära och 706 på håll. Bladen och spikarna går fria i hela svängen. Inget under 1,81 m står ut mer än 19 cm från
väggen. Ytterbladen täcker åtta av tornens fönster mot landet.

## De andra portarna: ett eget drag var

| Port | Loren | Eget drag | Trianglar nära / på håll |
|---|---|---|---:|
| **Stone Gate** (se ovan) | "The largest timber cannot pass under a decorative barbican … paired outer and inner doors … a side wicket and inspection shelter" | Ett enda högt valv, vitt av kalk och skrapat av långt timmer. Avvisarstenar vid hörnen. Ett andra par blad som står öppet på utsidan | 24 000 / 710 |
| **Wool Gate** | "Two squat towers … broad enough for guard rooms and upper storage", och en ficka där packdjuren räknas | Ett ullmagasin i korsvirke och lertegel över ett brett valv, med säckar i luckorna. En bricka på snöre för varje packtåg som är inne. Väggarna är mörka av ullfett där djuren går. Colm Vells (`p00a8`) flyttade korg hänger i lyftkroken. Gallret hänger uppe i valvet | 23 200 / 810 |
| **Harne Gate** | Bud, forbönder och gårdarna i öster. Vägen gör en krök, och husen lutar sig mot muren | Den äldsta porten: en hög spetsbåge på en fot av gråsten, trasiga tinnar, och vaktens stuga på muren med rök ur skorstenen och tvätt på lina. Renn Skell (`hrnsk`) vill hellre vara forman, och har ritat vagnar och hundar i krita. De 48 gnistor hen är skyldig på tärning är ristade i muren mittemot. Bommarna står resta vid sidorna | 15 800 / 590 |
| **Reed Postern** | "A work entrance in flood-scarred masonry", för bärare och begravningar | En smal, stängd dörr i tornets båda sidor, med vattenlinjer efter gamla floder. Sedan 58 en välvd gång i stället (`features/implemented/reed_postern.md`) | 5 500 / 500 |

River Gate har 27 600 nära och 690 på håll. Talen är räknade ur formen, utom Reed Posterns som är en uppskattning.

**Bara en port åt gången är nära.** Det är minst 280 m mellan två portar, och den enkla formen tar över långt före det. Alla fem
kostar alltså högst 30 000 trianglar för den man står vid, och under 5 000 för de andra tillsammans.

**Hinder:** inget av detta behöver ett nytt hinder under 1,81 m, utom två saker:

* **Wool Gate och Harne Gate på natten.** Användaren sa ja till att de stängs 2026-12-30. De får inga blad: fällgallren går
  ner. Nätet behöver inte bakas om. Se `features/implemented/portarna_pa_natten.md`.
* **En öppen Reed Postern.** Användaren sa ja 2026-12-31, och den är byggd till 58. Tornets kropp är delad, men nätet behövde inte dras
  igenom: ingen i staden har någon väg eller plats utanför muren. Se `features/implemented/reed_postern.md`.

## Vad Stone Gate kostar inne i valvet (räknat 2026-12-31)

Mätningen av 53 gav 0,34 ± 0,10 ms i Stone Gates valv, mot gränsen 0,2. **Formen förklarar det inte, så den är inte ändrad.** Räknat ur
`gates.bin` och koden, med formen som den är nu (slaglisten och hällarna från 54 är med). Inget är kört i spelet:

| Från platserna som mättes | River, gatan | **Stone, valvet** | Wool, gatan | Harne, gatan |
|---|---:|---:|---:|---:|
| Mätt, ms | 0,0 | **0,34** | 0,1 | 0,0 |
| Hörn i den nära formen | 46 964 | **40 764** | 29 713 | 23 806 |
| Slag av material | 11 | **9** | 11 | 10 |
| Extra lager på skärmen mot lådorna | 0,19 | **0,23** | 0 | 0 |
| Solens skuggkartor mot lådorna, miljoner texlar | −2 | **−7** | −9 | −4 |

* **River Gate har mer av nästan allt och mättes till 0,0.** Bara de extra lagren är en aning fler i Stone Gate, för att bladen står närmare.
* **Hörnen är värda omkring 0,015 ms** av grafikkortets tid, med priset från 47 (0,57 ms för 5,4 miljoner). Fler satser kan ge högst
  omkring 0,06 (0,004 per sats).
* **Bara Stone Gate mättes inne i valvet.** De tre andra mättes från gatan, 32 till 33 m från mitten.
* **Fyra varv räcker inte.** Med fem portplatser i jobbet visar någon av dem ett så stort tal av en slump ungefär en gång på fem.
* Det som går att ta bort utan att det syns är de mörka skivorna bakom bladens brädor, 0,14 lager. River Gate har likadana.

**Att göra på datorn:** läs först nattens egna loggar för `tp 331 0.95 95 -90 -14` (raderna `[sets]`, grafikkortets tid, och 52 mot
`utanportar`, som båda saknar de nya portarna). Räcker det inte: `scripts/integr/indata/portvalven.json`, alla fyra från samma ställe i åtta varv.

## Ordning

1. River Gate, Stone Gate, Wool Gate och Harne Gate till 53, i en packning (orkestratorn, 2026-12-29).
2. Reed Postern som en port som går att öppna till 58 (användaren, 2026-12-31).
