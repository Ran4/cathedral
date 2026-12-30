# Bygge 55 · ringen innanför stadsmuren · integrs lista

Uppdraget: `/home/ran/tmp/cathedralbevy/underlag/state/opus-orkester/uppdrag/55.md`. Underlag: leverans 1159 och `game-0-53d-k-kvarteren` (52 bilder).

**Bellstand:** norr och öster. **Wickmarket:** söder och väster. Återkommande delar vid muren med olika innehåll.

**Grund:** `vertical/t0-bygge-55` läggs på 54 när 54:s svit är grön. Inte lagd än. 55 lägger hinder vid muren, så det blir en export och en bakning till, efter 54:s.

## Ur leveranserna 1160–1163

- **Bilder i 55:** samma 52 kameror som i 53 (`/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/bild/62-bygge-54/jobb53-kvarteren.json`), så att varje plats kan läggas bredvid.
- **Delarna** (1161): bellstand skriver dem en gång på `vertical/t10-murfot-55`, första versionen 2026-12-30 12:00. En fil per sträcka i `assets/places`, `CATHEDRAL_NO_FRONTS=NAMN` mäter var och en.
- **Gatan i väster** (1160, 1162) går genom och utanför muren mellan x 175 och −119. Gator flyttar in den efter 2026-12-30 22:00. **Ändras punkterna i `ombreval_buildings.json` krävs orkestratorns ja**, och då ändras minikarta och stegljud.
- **Vagnar** (1163): ingen vagnsväg vid 54:s tre fält. Minst 2,4 m fritt där folk går igenom.

## Ur 1184, 1186 och 1187

- **Gatan i väster:** `43e01b13908d4f852662e6a423fa6bac87a6da54` på `vertical/t10-vastergatan-55`. **Vänta:** gator gör om de två bilderna i `assets/city` efter mätningen och skriver en ny SHA. Prov: `the_street_within_the_west_wall_is_within_it`, `terrain_trial/land/tests.rs`.
- **Krock i `lengths()` i `src/city/fronts.rs`** mellan bellstand och tally: ta tallys villkor (alla delar på samma sträcka).
- `YARDS` är en lista med fast antal: bellstands 13 rader sist, wickmarkets efter, talet i `[Street; 18]` ändras. Wickmarket har två sträckor med 20 000 trianglar som behöver en egen gräns.

## Ur 1200 (wickmarket)

`682b963d` på `vertical/t10-murfot-soder-55`: 19 sträckor, WIP, **slå inte in**. Fyra personer börjar dagen i det nya (`e7mil`, `p006x`, `p007o`, `c3wnk`): folk måste ha det i bakningen till 55.

## Ur 1212 och 1213

Bellstand: `1064fa1` på `vertical/t10-murfot-55` (WIP). Bellstands 14 och wickmarkets 12 ytor står i `scripts/gator/plots.tsv` i var sin gren. **Ingen har prövat dem mot varandra eller mot tallys:** kör `mask.py --plots` på den sammanslagna filen.
