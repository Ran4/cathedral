Status: 2026-12-24 · Utsidan (`83785cc`) och insidan (`a8945d1`) finns i develop, i båda städerna. Småfelen (K4)
återstår, på grenen `vertical/t8-katedral`.

# Katedralen (The Lanthorn)

Användaren 2026-12-23: "För katedralen ser fan bajs ut. Den borde få sig en egen session bara att
göra den snygg och bra." Och om första förslaget till rosen: "Jag tycker inte om alla hålen i stora
fönstret, gör om detta. Mer färglatt också, som det var i förra, kolla de färgerna."

Förlaga: `lore/inspiration_images/places/the_lanthorn/the_lanthorn_001.png` (utsidan) och
`the_lanthorn_002.png` (insidan). Rosens färger kommer från `assets/textures/rose_window.png`.

## Beslut

- Rosen och de andra fönstren har färgstarkt glas även utifrån på dagen, fast loren säger mörkt.
  Det omöjliga ljuset och den andra solen syns bara inifrån.
- Norrtornet är ofärdigt med ställningar. Korparna och Tobin bor kvar där.
- Gångnätet är fryst. Pelare och bänkar flyttas, inte noderna.
- Högst 0,5 ms mer per bildruta. Utsidan mättes till 0,3–0,4 ms på grafikkortet. Insidan kostar grafikkortet 0,7–1,2 ms
  mer, men bildrutan blir 3–5 ms kortare vid och i kyrkan, så den fick gå in.

## Var arbetet ligger

- Gren `vertical/t8-katedral`, arbetskopia `~/tmp/cathedralbevy/vertikalitet/t8-katedral`.
- Rummet: `src/city/cathedral/inside.rs` och `vault.rs`. Glas och ljus: `src/scene/nave/stains.rs` och
  `candles.rs`.
- Slöjan i porten: `src/scene/veil.rs`. Den döljer rummet i dimma och regn på håll och är borta när någon går in.
- Bilder ur spelet: `~/tmp/cathedralbevy/visning/katedral`.

## Delar

- **K1 Västfronten:** klar 2026-12-23.
- **K2 Hela utsidan** (långhus, strävbågar, tvärskepp, kupol, kor): klar 2026-12-23.
- **K3 Insidan** (valv, sidoskepp, absid, stengolv, glas som följer dagen, ljus på natten): klar 2026-12-24.
- **K4 Småfel på nära håll** ur bildgranskningen: ljudöppningarna i sydtornet, korets yttersta
  fönster och strävpelare, ställningsrör genom stenen, kolonnernas baser, figurerna över sidodörrarna.
  Ur granskningen av insidan: valvens stenblock är för små och rutiga, figurerna vid huvudporten saknar ansikten
  på nära håll, vita bitar högst upp i portens bågar, en ljus kant runt porten i morgondimma, och rummet ritas på
  längre håll än det syns.
