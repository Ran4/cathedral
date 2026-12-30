Status: 2026-12-31 · **Hittat och räknat, inte rättat.** Görs nästa gång gångnäten bakas, för då går äldre sparningar ändå inte att ladda.

# Folk står i de stängda portbladen

River Gate och Stone Gate har blad som är stängda från 21 till 7. Simuleringen vet inget om dem, så några står mitt i träet
på natten. Felet är äldre än bygge 55. Det hittades när Wool Gate och Harne Gate fick galler (`portarna_pa_natten.md`), där ingen står i vägen.

## Räknat

Ett dygn i varje stad i bygge 55 (`1fdfe43d`), med simuleringen utan spel, dag 2 och dag 5:

* **Stone Gate:** två soldater, `p00ae` på (347,7, 92,7) och `p00ag` på (346,6, 96,8), står där hela natten i båda städerna. Bladen hänger på x 346,5.
* **Regn före klockan 7:** andra söker skydd i samma valv, i bladen eller utanför dem. I staden som klättrar dag 5 var det åtta till i Stone Gate
  och nio i River Gate. I den platta var det sex till i vardera.
* **Lantern Road-vagnen** gick ut genom Stone Gate klockan 19.52 i den platta staden och 20.04 i den som klättrar. Blir den mer än en timme
  sen går den genom de stängda bladen. Det har inte hänt i någon körning.

Inget av det är sett i spelet.

## Förslag

1. Flytta soldaternas två platser och skyddsplatserna till stadens sida, minst en halv meter innanför bladens väg när de svänger. Det är bara några meter.
2. Baka om näten i båda städerna, och lägg in ett prov: ingen plats att stå på ligger där bladen är eller går, och ingen utanför dem.
   Provet `nobody_has_a_way_beyond_a_grate` i `src/city/gates/grates/tests.rs` gör samma sak för gallren.
3. Låt bladen i Stone Gate vänta på en sen vagn, som gallret i Wool Gate gör (`wagon` i `src/city/gates/grates.rs`).
