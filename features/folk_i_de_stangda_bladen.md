Status: 2026-12-31 · **Rättat på grenen `claude/project-thread-8vd5z6`,** i egna commits ovanpå portarna på natten. Går in efter 55. Inte sett i spelet.
**Sparningar från 55 går inte att ladda i det här bygget,** i någon av städerna.

# Folk står i de stängda portbladen

River Gate och Stone Gate har blad som är stängda från 21 till 7. Simuleringen visste inget om dem, så några stod mitt i träet
på natten. Felet är äldre än bygge 55. Det hittades när Wool Gate och Harne Gate fick galler (`portarna_pa_natten.md`), där ingen står i vägen.

## Så var det

Ett dygn i varje stad i bygge 55 (`1fdfe43d`), med simuleringen utan spel, dag 2 och dag 5:

* **Stone Gate:** två soldater, `p00ae` på (347,7, 92,7) och `p00ag` på (346,6, 96,8), stod där hela natten i båda städerna. Bladen hänger på x 346,5.
* **Regn före klockan 7:** andra sökte skydd i samma valv, i bladen eller utanför dem. I staden som klättrar dag 5 var det åtta till i Stone Gate
  och nio i River Gate. I den platta var det sex till i vardera.
* **Lantern Road-vagnen** gick ut genom Stone Gate klockan 19.52 i den platta staden och 20.04 i den som klättrar. Hade den blivit mer än en timme
  sen hade den gått genom de stängda bladen. Det hände inte i någon körning.
* 19 av de extra invånarnas platser låg där bladen svänger.

## Så är det nu

**Måtten står på ett ställe,** `crates/cathedral-sim/src/gate_leaves.rs`: gångjärnen, hur långa bladen är och åt vilket håll de svänger. Spelets prov jämför
dem med bladen som ritas. Bakningen har samma mått i `scripts/gate_leaves.py`, och ett prov går igenom varje bakad plats.

* **Vakterna** (`p00a7`, `p00ae` och `p00ag` i Stone Gate, `p00ad` i River Gate) har sin post under valvet, innanför bladen och mellan deras två bågar.
  Dit går också den som blir förd till porten av lagen, och den som får för sig att gå dit.
* **Regnskyddet i de två valven** gäller från 7 till 21. Den som står där när klockan ringer 21 går därifrån. Wool Gate och Harne Gate ger skydd hela dygnet, för deras galler går ner utanför platserna.
* **De extra invånarna** har inga platser där bladen går eller utanför dem. 19 platser är borta i varje stad: 8 854 av 8 873 är kvar i den platta och 7 124 av 7 143 i den som klättrar.
* **Ingen ger sig av genom stängda blad.** `Outer Serle wharves` ligger utanför River Gate. På natten får den som vill dit veta att porten är stängd till Dayspring,
  och den som är på väg när det ringer 21 får veta att den kom för sent.
* **Bladen väntar.** De svänger inte mot någon som står i vägen, inte heller spelaren, och de stänger inte ute någon som står precis utanför. Efter The Watch, klockan 24, väntar de bara på spelaren.
* **Stone Gate väntar på Lantern Road-vagnen** när den är närmare än 60 meter, och öppnar igen om den redan har stängt. Det gäller till The Watch.
* **Hindret** slås inte på så länge spelaren står där det skulle stå.
* Petronel och grisarna står i River Gate på dagen, som förut.

## De fem luckorna i den platta staden

Rättade i samma bakning. Fem brädor kring (158–190; 304–325) är 10 centimeter tjocka och står snett. De föll mellan bakningens rutor på 25 centimeter. Genom en av dem,
hinder 3418, kunde någon verkligen gå. Bakningen stänger nu varje ruta som ett så tunt hinder går genom (`between_the_rows` i `scripts/bake_navigation.py`): tolv rutor i varje stad.
Hindren, formerna och vägarna är oförändrade.

## Kvar

* Titta i spelet, en natt i Stone Gate: soldaterna innanför bladen, och bladen när de väntar på vagnen.
* Eldkorgarna i de två portarna (`src/city/gate_fires.rs`, Stone Gate x 348,4 och River Gate x −355,4) brinner utanför de stängda bladen. Det är inte ändrat.
