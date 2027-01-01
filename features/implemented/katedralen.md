Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41 (det sista). Kvar: bilder på håll i 59:s natt.

# Katedralen (The Lanthorn)

Användaren 2026-12-23: "För katedralen ser fan bajs ut. Den borde få sig en egen session bara att
göra den snygg och bra." Och om första förslaget till rosen: "Jag tycker inte om alla hålen i stora
fönstret, gör om detta. Mer färglatt också, som det var i förra, kolla de färgerna."

Förlaga: `lore/inspiration_images/places/the_lanthorn/the_lanthorn_001.png` (utsidan) och
`the_lanthorn_002.png` (insidan). Rosens färger kommer från `assets/textures/rose_window.png`.

## Beslut

- Rosen och de andra fönstren har färgstarkt glas även utifrån på dagen, fast loren säger mörkt.
  Det omöjliga ljuset syns bara inifrån, som färgfläckar på golvet när solen står rätt.
- Norrtornet är ofärdigt med ställningar. Korparna och Tobin bor kvar där.
- Gångnätet är fryst. Pelare och bänkar flyttas, inte noderna.
- Högst 0,5 ms mer per bildruta. Utsidan mättes till 0,3–0,4 ms på grafikkortet. Insidan kostar grafikkortet 0,7–1,2 ms
  mer, men bildrutan blir 3–5 ms kortare vid och i kyrkan, så den fick gå in.

## Var arbetet ligger

- Gren `vertical/t8-katedral`, arbetskopia `~/tmp/cathedralbevy/vertikalitet/t8-katedral`.
- Rummet: `src/city/cathedral/inside.rs` och `vault.rs`. Glas och ljus: `src/scene/nave/stains.rs` och
  `candles.rs`.
- Figurerna: `src/city/cathedral/saint.rs`. Huggverktygen i `carve.rs` används av hela staden.
- Slöjan i porten: `src/scene/veil.rs`. Den har dimmans täthet på håll och är borta när någon går in. Från 138 m
  tar den över rummet och är stängd vid 165 m, för längre bort än så räknar motorn inga skuggor inne i kyrkan.
- Var rummet ritas: `src/scene/glimpse.rs`. Bara där det syns genom porten, och inte alls från håll.
- Stenbilderna: `scripts/generate_lanthorn_limestone.py` (`--kind out`, `within` eller `vault`).
- Tre bilder i `assets/textures` är original till packade bilder och ska ligga kvar vid en städning: `cathedral_floor.png`
  (`lanthorn_floor.ktx2`), `rose_window.png` (`lanthorn_rose.ktx2`, och `scripts/trace_rose_tracery.py` läser den) och
  `ombreval_slate.png` (`lanthorn_slate.ktx2`, och stadens tak använder den som den är).
- Bilder ur spelet: `~/tmp/cathedralbevy/visning/katedral`.

## Delar

- **K1 Västfronten:** klar 2026-12-23.
- **K2 Hela utsidan** (långhus, strävbågar, tvärskepp, kupol, kor): klar 2026-12-23.
- **K3 Insidan** (valv, sidoskepp, absid, stengolv, glas som följer dagen, ljus på natten): klar 2026-12-24.
- **K4 Småfel på nära håll:** klar 2026-12-24.
  - Ute: ljudöppningarna i sydtornet, korets yttersta fönster och strävpelare, ställningsrören, kolonnernas baser.
  - Figurerna på nära håll, 36 ute och 20 inne: ansikten, kronor, skägg, veck, ärmar och skor.
  - Inne: större och jämnare stenblock, kalkade valv utan rutnät.
  - Porten på håll: inga vita bitar, ingen ljus kant i dimma, mörk när rummet inte längre syns.
  - Rummet ritas bara där det syns.
  - Golvet i mittskeppet är fritt för församlingen, x ±11,5 och z 35–71. Ett prov vaktar det.

- **K5 Utsidan på långt håll:** byggd 2026-12-31, inte sedd i spelet. Från 250 m, mätt till kyrkans mitt, ritas stenen ur en andra huggning med
  samma verktyg men färre hörn: det som skiljer mindre än 6 cm huggs inte alls. `carved_for_afar` i `src/city/cathedral/mod.rs`, `coarse` i `carve.rs`.
  - Ändras något på utsidan följer den andra huggningen med av sig själv. Ett nytt verktyg med många små ytor ska titta på `is_coarse`.
  - Rosen har en egen glesare teckning, `far` i `rose_tracery.json`. `scripts/trace_rose_tracery.py` skriver båda.
  - `CATHEDRAL_FINE_EVERYWHERE=3` visar den fina huggningen på alla håll. Räkningen och bilderna: `scripts/afar/README.md`.

## Budget

| Trianglar, provloggen i bygge 34 och sista omgångens skillnad | Antal | Tak i proven |
|---|---|---|
| Ute | 536 356 | 540 000 |
| Rummet | 436 331 | 450 000 |
| Allt inne, med lampor och glas | 478 001 | 480 000 |

Lägg inte till något, ute eller inne, utan att ta bort något annat.

## Medvetet lämnat

- **Den andra solen** genom rosen, som loren berättar om. Den syns inte inifrån. Rosen lyser i full färg ändå.
- **Byggplatsen inne** i `the_lanthorn_002.png`: ställningar, lyftkran, stenblock och kärror. Mittskeppet ska vara
  fritt för församlingen.
- **Ljuset inne** är jämnare än i loren, utan solstrålar i luften. Användaren ville ha mer dagsljus.
- **Fasaden är slätare än i loren,** med färre små spiror och jämnare sten. Triangelbudgeten är nästan slut.
- **Små figurer högt upp,** i portarnas bågar, galleriet och tornen, är kantiga och saknar ansikten.
- **Porten på mer än 165 m** är en jämn mörk yta. Rummet innanför ritas inte.
- **Bildspråken Målad kalk och Blyglas** är inte granskade för katedralen.
- **Enstaka ljusa bildpunkter** i hårfina skarvar, högst sex i en bild.
