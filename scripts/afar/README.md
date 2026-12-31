# Vad staden kostar att rita, och hur den ser ut på håll

Räknar och ritar stadens riktiga former i molnet, utan grafikkort och utan att starta spelet. Regeln för formerna på håll står i
`src/city/afar.rs`, och provet som håller gränserna heter `the_city_is_drawn_in_fewer_corners_from_where_it_was_measured`.

```sh
# 1. Skriv ut staden: 15 sekunder och 0,7 GB när proven är byggda. Spakarna gäller här också, till exempel CATHEDRAL_FAR_WALLS=1
mkdir -p /tmp/afar/ny
AFAR_OUT=/tmp/afar/ny cargo test --bin cathedralbevy -- --ignored --exact city::afar::dump::write_the_city

# 2. Räkna: trianglar för ögat, därav i den enkla formen, för de fyra skuggkartorna, och antalet meshar
uv run --with numpy scripts/afar/cost.py /tmp/afar/ny wickmarket

# 3. Rita, i kortets egna former. --zoom förstorar en del av bilden, --fine ritar allt som nära
uv run --with numpy --with pillow --with zstandard scripts/afar/look.py ut.png /tmp/afar/ny wickmarket --zoom 0.3,0,0.7,0.45

# 4. Lägg en saks två former bredvid varandra där de byter plats, och räkna skillnaden
uv run --with numpy --with pillow --with zstandard scripts/afar/swap.py par.png /tmp/afar/ny 12.6 "Saint Maren's blocks"

# 5. Lägg två städer bredvid varandra från samma öga, till exempel före och efter en ändring. `church` vänder sig mot katedralen
mkdir -p /tmp/afar/par
uv run --with numpy --with pillow --with zstandard scripts/afar/pair.py /tmp/afar/par /tmp/afar/bas /tmp/afar/ny vaster:-247.2,47.6,1.65,church,8:12.6

# 6. Räkna två städer från mätplanens kameror, till tabellen i MATPLAN.md
uv run --with numpy scripts/afar/table.py /tmp/afar/ny /tmp/afar/spak

# 7. Vad en mesh har som aldrig syns från en plats
uv run --with numpy scripts/afar/pixels.py /tmp/afar/ny wickmarket
```

Platserna är `wickmarket` och `the_cut`, där gränserna gäller, `TK05` och `TK07`, där taken mättes, eller `X,Z,ÖVER_MARKEN,YAW,PITCH`.

* **Gäller den klättrande staden.** Provet och gränserna gör också det.
* **Ritaren är enkel.** Varje material har sin bilds medelfärg, solen har en skugga, och det finns varken dis, relief eller kantutjämning
  över tiden. Fel i formen syns därför bättre här än i spelet. Flimmer när man går syns inte alls här.
* **Det räknade är lite lägre än provets tal** (3 224 933 mot 3 228 386 i bygge 55). Lådorna runt sakerna räknas på olika sätt.
* **Rummet i Hungry Ox räknas med,** omkring 83 000 trianglar från Wickmarket, både här och i provet. I spelet göms det för den som inte ser in.

Mätplanen för en natt på datorn är [MATPLAN.md](MATPLAN.md), med raderna i `matning.tsv`, `matkameror.tsv` och `bilder.tsv`.

Rosens glesare teckning för långt håll görs av `scripts/trace_rose_tracery.py`, som skriver båda i samma fil.
