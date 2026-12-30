Status: 2026-12-30 · skrivet till bygge 54. Provbakat på spelets egen lista och kört två gånger: först var 13 prov röda, sedan 5. Bakningen är omgjord efter det. Den riktiga bakningen görs 2026-12-30 efter 22:00.

# Folk går runt sakerna vid dörrarna

Vid ungefär varannan dörr står det en tunna, en låda, säckar eller ved. De är inga hinder i spelet, och gångnätet har aldrig vetat om dem. När de extra invånarna fick ärenden i 53 såg man folk gå rakt igenom
tunnan på Fabric Way (1166).

## Så fungerar det

* **Spelet skriver var sakerna står.** Provet `export_collision_footprints` skriver också `assets/world/door_props.json`: varje sak med sina fyra hörn, lästa ur det som ritas.
* **Båda bakningarna leder folk runt dem** (`scripts/door_props.py`), en halv meter från saken där det går, annars 35 cm som från en vägg.
* **Vägen går före saken.** En sak som skulle stänga en gränd, en dörr eller en plats, eller lämna mindre än 1,6 m till väggen mitt emot, ställs inte ut i den staden. Namnet står i `cleared_props` i stadens
  `navigation.json`, så nät och saker kan inte skilja sig åt. Detsamma gäller sex saker som står där vagnar, folk eller grisar går tätt förbi (`NOT_THERE`), för det vet bakningen inte själv.
* **Ett hus får behålla platsen där dess folk står.** Annars går dess dörr inte att öppna. En sak som tar husets två sista platser, eller sikten mellan dem, får stå kvar bara om folk kan gå närmare den. Annars ställs
  den inte ut. De sakerna står också i `props_for_homes` och viker även i nästa bakning, tills någon tar bort namnet. Allt annat prövas på nytt varje gång. Bakningen skriver ut vilka hus som ändå har blivit av med sitt folk.
* **Tre tunnor står alltid ute:** två som katterna sitter på och hönans i Gaunt Passage. Där får folk gå ända ned till 20 cm från tunnan. Stänger en av dem vägen stannar bakningen.
* **Bara det som stängs läggs om** (`scripts/shut_streets.py`). Bakningen tar gatorna som de är och leder folk runt varje sak på några meter när. Ingen annan väg och inget annat nummer ändras, så folk går dit de gick.
  Längsta omvägen mellan två dörrar är 10 m i den platta staden och 13 i den klättrande. Alla hus har kvar sitt folk.
* **Det gamla ligger kvar också i en hel bakning, så länge inget stänger det.** Det gäller vägen från varje dörr och plats, platserna där folk står och grupperna längs trappan och Fabric Way. Ingen får en plats där ingen stod förut, om inte
  marken har öppnats där: bakningen vet inte allt som står i staden, till exempel gödselhögarna. En grupp som har förlorat sin plats flyttar några steg.
* **En väg som en tunna stänger läggs om** (`scripts/nav_links.py`), i stället för att folk får gå runt kvarteret. Den går ute i gatan om det går, för den kortaste går längs väggen, över platserna där andra står.
  Vägarna sparas hörn för hörn (`kept_ways`, `leaf_ways`), så att nästa bakning lägger dem likadant.
* **Fyra gränder skulle annars bli tomma** (1222). Där står några korta brädor platt mot väggen i stället (`stand_boards`). De sticker ut 9 cm och tar ingen plats, så näten vet inte om dem.
* **Spelaren går igenom som förut.** Sakerna är fortfarande inga hinder i `CollisionWorld`.
* **Den vilsna hönan** (`src/city/missing_hen.rs`) står på tunnornas lock. Hon frågar nu om marken från platsen bredvid tunnan, för under den är den stängd.

## När något ändras

Flyttar en dörr så flyttar tunnan med. Provet `the_table_of_the_streets_has_what_stands_beside_the_doors` faller då, och exporten och bakningen görs om: "After a change" i `scripts/terrain/README.md`.
