Status: 2026-12-24 · Djuren är levererade till 42, och vagnen därefter. Räknat och läst, inte byggt eller sett i spelet.

# Djuren ska se ut som djur

Bild och orkestratorn 2026-12-24: oxen på Tallage ser ut som en myrslok framifrån (för lång nos, inga ögon), hästarna framför
vagnarna är från förr, och duvorna är bjärt vitblå. Modellera dem med samma omsorg som folket.

Så är det i dag:

- **Hästen** (`src/smart_actors/road_carts/horse.rs`) är sexton lösa delar av rör och bollar i starka färger, och lederna är öppna.
- **Oxarna** (`ox` i `scripts/tally/square.py`) står stilla. Huvudet är ett rör som smalnar av, och ögat är en prick i sidan.
- **Duvorna** (`src/smart_actors/pigeons/model.rs`) har rätt form, men en ljus blågrå rygg som blir nästan vit i sol.

## Vad som ska komma

- **D1 Hästen:** en tung körhäst, 1,58 m över manken, med riktigt skelett: skulderblad, armbåge, framknä, has, kota och hov. Man,
  svans och hovskägg. Bogträ med lokor, sadelgjord, bakrem och träns i läder. En brun och en borstig grå, en för varje
  vägfölje.
- **D2 Oxarna:** kort bred skalle med bred mule, ögon som syns, horn, lös halshud och höftknölar. En svart och en ljus, som på
  lorebilden. De idisslar, viftar på öronen och slår med svansen.
- **D3 Gången:** fyrtakt som i dag, och hoven står stilla mot marken. Skulderbladet glider, framknät viks framåt och hasen
  bakåt, kotan ger efter och huvudet nickar.
- **D4 Duvorna:** skiffergrå rygg, dov grön hals och dova röda ben. Den djärva duvan är mörkast och störst och har tofs.
- **D5 Vagnen** (`scripts/animals/wagon.py`, från orkestratorn 2026-12-24): brädor mellan lutande stolpar, järnskodda hjul
  med tolv ekrar, axlar med navringar och sprintar, skaklar av ask med kedjor till selen, en smörjpyts under bakaxeln. Lasten
  är sydda säckar, en ullbal och tygrullar, surrade med rep i sidorna. **Samma mått och samma spår som förut.**

## Krav

- **Inte fler nät än i dag.** Hästen är ett skinnat nät i stället för sexton. Oxarna är två nät i stället för ett, för de har
  var sitt skelett och var sin päls. Flaket, sidorna och axlarna är ett nät i stället för fem, så med
  en vagn i staden är det arton nät färre än förut.
- **Ingen kollision ändras,** inte heller måtten som folks räkneverk för vagnarna räknar med: hästen går 0,92 till 3,32 m bakom
  köpmannen, och skaklarnas fäste sitter kvar.
- Inga ändringar i simuleringen eller sparningarna.
- Modeller och bilder görs med skript i repot (`scripts/animals`). Inget laddas ner. Binära filer i LFS.
- Dämpade färger som på lorebilderna `the_tallage_001.png` och `the_tally_bridge_001.png`.
- Proven i `tests/supply_chain_host_tests.rs` ska hålla utan lägre krav.

## Efter det här

- Folk rundar vagnen efter `PARTS` i simuleringens `wagon.rs`. Ändras måtten där eller här ska de ändras tillsammans.
- Hundarna är redan omgjorda. Grisar, katter, råttor, höna, korpar och svalor är inte granskade.
