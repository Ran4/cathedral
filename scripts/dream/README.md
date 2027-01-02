# Korpdrömmen: ljuden, och drömmen som film utan spelet

Drömmen står i [features/implemented/korpdrommen.md](../../features/implemented/korpdrommen.md). Här är det som behövs för att göra dess ljud, och för att se den i
molnet, utan grafikkort och utan att starta spelet.

```sh
# Ljuden. De är brus och sinustoner, inget är inspelat. Samma skript ger alltid samma filer
uv run --with numpy scripts/dream/sounds.py assets/sounds/dream

# 1. Skriv ut staden, och medelfärgen på bilderna den är målad med (0,7 GB)
mkdir -p /tmp/afar/ny
AFAR_OUT=/tmp/afar/ny cargo test --bin cathedralbevy -- --ignored --exact city::afar::dump::write_the_city
uv run --with numpy --with pillow --with zstandard scripts/dream/means.py /tmp/afar/ny

# 2. Dröm i den staden och skriv ned var allt är, tio gånger i sekunden (en halv minut, 1 GB). DREAM_STEPS=2 ger femton
mkdir -p /tmp/film
DREAM_FILM=/tmp/film cargo test --bin cathedralbevy -- --ignored --exact dream::tests::film::write_the_film

# 3. Rita. Programmet hör inte till något bygge, så det läggs i examples/ så länge det används. Checka inte in det där
apt-get install -y mesa-vulkan-drivers
mkdir -p examples && cp scripts/dream/draw.rs examples/ && cargo build --locked --example draw
WGPU_BACKEND=vulkan BEVY_ASSET_ROOT=$PWD target/debug/examples/draw /tmp/afar/ny /tmp/film /tmp/ut 960 540 falls:0:200:10

# 4. Det som hörs i samma scen, och ihop med bilderna
uv run --no-project --with numpy scripts/dream/mix.py /tmp/film falls:0:200 /tmp/falls.wav
ffmpeg -framerate 10 -start_number 0 -i /tmp/ut/falls_%04d.png -i /tmp/falls.wav -pix_fmt yuv420p -shortest /tmp/falls.mp4
```

Det tredje ger en bild i taget ur en scen: `SCEN:FRÅN:TILL:STEG`, räknat i den scenens bildrutor. Programmet tar 45 sekunder att starta och sedan
omkring 6 sekunder per bild i 960 × 540. Scenerna är `sits` och `flies` (räcket, och ut över staden), `dives` (ner mot katedralens tak och upp igen), `shores` (stöttorna, med korpens
ögon), `falls` (samma ras från torget), `steals` (det som glimmar, och hem till boet), `home` (till det tända fönstret) och `flock` och `glass`
(med flocken, och in i rosfönstret).

Korparna för sig, på nära håll och utan staden, ritar `raven.rs` på samma sätt: lägg den i `examples/`, bygg, och ge den
`raven UT BREDD HÖJD SCEN:STIL`, där stilen är `dream` eller `day`. Det tar en halv minut för alla bilder. Om ett program slutar med "Illegal
instruction" när maskinen har bytts: ta bort `~/.cache/mesa_shader_cache*`.

* **Samma skugga som i spelet.** Bilderna ritas med spelets egen `art_style.wgsl` och med de tal som drömmen ger den.
* **Inte samma ytor.** Varje material i staden har sin bilds medelfärg, utan relief. Ljuset är solens och himlens, utan stadens lampor.
  Folk, vagnar och djur är inte med, för de är inte med i den utskrivna staden.
* **Farten säger inget.** Hur fort drömmen går i spelet mäts bara på en dator med grafikkort.
