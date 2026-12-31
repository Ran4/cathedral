# En natt med det genomlysta tyget på Rasmus dator

Skriven 2026-12-31 i molnet. **Inget här är kört.** Raderna går i en enda natt med resten av bygge 56: `scripts/bild/natten-56/KORPLAN.md`. Kamerorna är uträknade ur stadens hinder i båda städerna, inte sedda i spelet: ögat står fritt, vägen till duken är fri och hindren släpper fram solen eller skymmer den. Taksprång och bjälkar är inte med i den räkningen.

Bygget är spetsen på `claude/project-thread-2u6mn1` (kod 55, `3b9ddc79`, och tyget ovanpå). Före och efter är **samma program**: `CATHEDRAL_NO_SHEER=1` ger staden som den var. Reglerna för natten är de i `scripts/bild/natten-55/KORPLAN.md` på `claude/project-thread-3ckfl1`, och jobben därifrån kan läsa båda tabellerna här om sökvägarna och SHA byts.

| Steg | Fil | Tid |
|---|---|---:|
| 1. Bygg i release | | 10 min |
| 2. Fartmätning, fyra varv, vartannat baklänges | `matning.tsv` | 20 min |
| 3. Bilder, 22 rader, 214 st | `bilder.tsv` | 1 h |

Räcker inte natten: ta raderna uppifrån, de viktigaste står först.

## Titta efter

| Bild | Ska synas | Fel är |
|---|---|---|
| `*-sol`, `cut-under` | duken lyser underifrån i sin egen färg, omkring tre gånger ljusare än i `-fore`. Skuggan av grannens markis syns på den | jämnt grå, vit, eller svarta ränder tvärs över duken. Ränder betyder att den ena duken skuggar den andra: höj `BEHIND_M` i `src/city/sheer.rs` |
| `*-skugga` | nästan som i `-fore`, omkring en fjärdedel ljusare | att den lyser fast huset står emellan |
| `tvatt-sol` | lakanet lyser, och vecken syns | en vit yta utan veck |
| `madrasser` | som i `-fore` | att de lyser. Rocken på stolpen är tunn och får lysa lite |
| `torget`, `cut-*`, `gata` | markiserna uppifrån och från sidan nästan som förut, säckar och rep precis som förut | smutsiga dukar på solsidan |
| `regn-*` | dukarna blir mörka och våta som förut | att de är torra |
| `lykta-*`, 19:42 | duken över lyktan lyser varmt, en femtedel mörkare underifrån än i `-fore` | svart, eller att den lyser utan lykta |
| `fana-*`, dag 7 är Bellday | fanan lyser mot solen, bilden på den syns åt rätt håll | att båda sidornas bilder syns i varandra |

`eftermiddag-klattrande-03` och `-055` är samma bilder med mindre och mer ljus genom duken. Spelet har 0,4. Välj, och ändra bara `THROUGH`.

Loggen ska ha raden `[sheer] light goes through N meshes of thin cloth: 0.4`. I `-fore` står `[sheer] no light goes through the cloth`.

## Fart

- `med` mot `utan`, i samma jobb, på fem ställen: Wickmarket, The Cut från två håll, rakt under två markiser i The Cut, och under en på Wickmarket. De två sista fyller mest av bilden med duk och är värst. `python3 scripts/perf_places.py SESSION`.
- **Gräns: 0,2 ms** på Wickmarket och i The Cut, som för en ny plats.
- **Starten:** `spel.sh` ger varje körning en tom cache, så varje start är kall. `python3 scripts/perf_start.py KÖRNING…` jämför `med` och `utan`. Tyget har egna program på grafikkortet, så de första sekunderna kan bli längre.
- Meshar och trianglar är lika många som i 55 (räknat i provsviten: 3 924, och 3 228 386 från Wickmarket).
