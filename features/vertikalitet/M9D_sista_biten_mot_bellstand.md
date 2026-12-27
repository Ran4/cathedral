Status: 2026-12-27 · **Spec, inget ritat och inget räknat.** Beställt av orkestratorn 2026-12-26 ur promenaden (954, punkt 7). Till 51. Gren: `vertical/t10-norrport` tills en egen finns.

# M9D · Sista biten mot Bellstand

**Vägen från `north_east_arc` vid (144; −105) till Bell Way vid (80; −147).** Man går mellan höga hus, svänger två gånger och ska få syn på klocktornet först i sista svängen.
I dag står en slät rosa vägg med fem fönster framför tornet, och resten är lika släta.

Loren (`lore/places/04_routes_and_sightlines.md`): "they lose the watch tower after one turn and find the apse after the next". Tornet ska alltså synas över husen i sista
svängen, precis som i dag. Inget hus får bli högre.

Regeln i `M5B_sodra_gardar.md` gäller: huset ser ut som den som bor där.

## Vilka väggar man ser

Läst ur planen och ur bilderna `dag-1-upp-015` och `-016`. Väggens nummer är det i planen, och dörren sitter på en annan vägg i de flesta av husen.

| Ordning | Hus och vägg | Mått | Våningar | Var man ser den | Dörren |
|---:|---|---|---:|---|---|
| 1 | `omb_i0350`, vägg 3 | 13,0 m | 3 | rakt fram i sista svängen, framför tornet | vägg 1, mot torget |
| 2 | `omb_i0047`, vägg 3 | 13,4 m | 4 | till höger om den | vägg 0, i smygen mellan de två |
| 3 | `omb_i0002`, vägg 0 | 11,0 m | 4 | alldeles intill, i första svängen | vägg 3 |
| 4 | `omb_i0186`, vägg 1 | 10,2 m | 4 | till vänster i trånga biten | vägg 0 |
| 5 | `omb_i0321`, vägg 3 | 11,4 m | 3 | till höger i trånga biten | vägg 1 |
| 6 | `omb_f0094`, vägg 2 | 9,8 m | 2 | alldeles intill, i sista svängen | vägg 1 |
| 7 | `omb_i0020`, vägg 2 | 11,9 m | 2 | rakt fram i första svängen. Inte med i beställningen, men den stänger bilden `-015` | vägg 3 |

## Hus, vem, vad

| Hus | Vem | Vad |
|---|---|---|
| `omb_i0350`, handel, ingen bor där | **Avskrivarnas hus.** Loren: "chambers where an edict is copied before it is cried". Jos Brant (`hj6br`) ropar ut påbuden vid Bellstand "word for word as they are handed you" | Rad av skrivrum med fönster tätt, för de behöver ljus. Under takfoten en öppen gång där nyskrivna ark hänger på tork. Nere en väderskyddad anslagsvägg av bräder med ark i rader, och en bänk. Bara streck på arken, ingen läsbar text |
| `omb_i0047`, magasin, fyra våningar | Ingen | Stadens förråd: luckor rakt över varandra på varje våning, en lyftbom överst och en stor port. Det bryter rutnätet av likadana fönster |
| `omb_i0002`, handel, fyra våningar | Ingen | Vanlig front med bod |
| `omb_i0186`, bostad, fyra våningar | Ewart Bram (`p007t`), låssmedsgesäll i ett delat hushåll | Härbärge i flera våningar med svalgång. Galler för de nedre fönstren, nycklar och lås under utskjuten |
| `omb_i0321`, bostad, tre våningar | Sibbe Dask (`p0090`), 64 år, säljer fjäderfä, säger lite och tittar på folks händer | **Duvslag i gaveln** med hål och landningsbrädor, burar under utskjuten, plockade fåglar på stång |
| `omb_f0094`, handel, två våningar | Ingen | Vanlig front med bod och markis. Den står två meter från vägen, så inget får hänga lågt |
| `omb_i0020`, bostad, två våningar | `p0097`, slås upp innan den ritas | Bara om de sex blir klara |

**Två hus får sin form av den som bor där** (duvslaget och härbärget) och ett av det arbete som loren lägger där (avskrivarna).

## Hur

* Tallys verktyg (`scripts/tally`), två nya rader i `streets.py`: en för sista svängen (`i0350`, `i0047`, `f0094`) och en för trånga biten (`i0002`, `i0186`, `i0321`, `i0020`).
  Husen står inte i rad längs en gata, så först måste det räknas om verktygets regler för bredd och mitt håller. Gör de inte det blir det en egen fil, som Tanners' Slip.
* **Finns redan:** luckorna och lyftbommen (`arms`, `high`), svalgången (`airy`), nycklarna (`keys` i `trades.py`), bräderna med hål (`portway.py`).
* **Nytt:** ark på tork, anslagsväggen, duvslaget och burarna.
* Inga nya materialsorter, inga nya personer, inga nya yrken. Högst 60 000 trianglar nära per rad och 0,2 ms.

## Fryst

* Nätens noder och dörrar, invånarplatser, husens plan, Bellstands torg, Bellfoots gång och tornet.
* Siktlinjen till tornet över `omb_i0350`.

## Kvar

1. Räkna gånglinjer, ståplatser, marklutning och vad staden redan fäster på de sju väggarna, i båda städerna.
2. Rita `omb_i0350` och visa samma två bilder som i 954, före och efter.
3. De andra husen, spelkoden, proven, spegeln, en oberoende läsare.
4. Bygge, bilder dag, kväll, natt och regn, och mätning.
