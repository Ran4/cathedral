Status: 2026-12-27 · **Spelkoden skriven till bygge 51, inte byggd.** Beställt av orkestratorn 2026-12-26 ur promenaden (954, punkt 7). Gren: `vertical/t10-mot-bellstand`, ovanpå portvägen (975).

# M9D · Sista biten mot Bellstand

**Vägen från `north_east_arc` vid (144; −105) till Bell Way vid (80; −147).** Man går mellan höga hus, svänger två gånger och får syn på klocktornet först i sista svängen.
Förut stod en slät rosa vägg med fem fönster framför tornet, och resten var lika släta.

Loren (`lore/places/04_routes_and_sightlines.md`): "they lose the watch tower after one turn and find the apse after the next". Tornet syns över husen i sista svängen, precis som
förut. Inget hus har blivit högre, och `omb_i0350` har takfoten mot vägen så att ingen gavel skymmer.

Regeln i `M5B_sodra_gardar.md` gäller: huset ser ut som den som bor där.

## Hus, vem, vad

| Hus och vägg | Vem | Vad |
|---|---|---|
| `omb_i0350`, vägg 3, tre våningar, framför tornet | **Avskrivarnas hus.** Ingen bor där. Loren: "chambers where an edict is copied before it is cried". Jos Brant (`hj6br`) ropar ut påbuden vid Bellstand "word for word as they are handed you" | Skrivrum på mellanvåningen. Under takfoten en öppen gång där nyskrivna ark hänger på tork i två rader. Nere en anslagsvägg av bräder med ark. På arken är det bara streck, ingen läsbar text |
| `omb_i0321`, vägg 3, tre våningar | Sibbe Dask (`p0090`), 64 år, säljer fjäderfä | **Duvslaget:** halva övervåningen är kalkade bräder med hål i fyra rader, hyllor och några duvor. Under utskjuten hänger plockade fåglar och två burar |
| `omb_i0186`, vägg 1, fyra våningar | Ewart Bram (`p007t`), låssmedsgesäll i ett delat hushåll | Härbärge med öppen svalgång högst upp, där de boendes tvätt hänger. En stor nyckel och tre lås under utskjuten |
| `omb_i0047`, vägg 3, fyra våningar | Ingen, magasin | Stor port, luckor rakt över varandra på varje våning och en bal i lyftbommen |
| `omb_i0002`, vägg 0, fyra våningar | Ingen, handel | Två bodar och en markis |
| `omb_i0020`, vägg 2, två våningar | Warin Quern (`p0097`), tio år, springer i en matbod i ett annat kvarter | Vanlig front med två gavlar. Den stänger bilden i första svängen |

**Tre hus har fått sin form av dem som är där:** avskrivarnas, Sibbe Dasks och härbärget.

**`omb_f0094` är inte med,** fast det stod i beställningen. Hörnet på `omb_i0407` står 1,5 meter framför dess vägg och har egna utskjutande våningar, så en ny utskjutning skulle gå
in i grannen. Huset behåller sin gamla.

## Hur

* Tallys verktyg (`scripts/tally`) med en ny rad, `TURN`, i `streets.py`. De nya formerna ligger i `scripts/tally/bellside.py`: arken på tork, anslagsväggen, duvslaget, burarna.
* **Husen står i vinkel mot varandra** och inte i rad längs en gata. Verktyget räknar varje hus från sin egen vägg, så det går bra. Avståndet mellan fronterna är räknat för sig.
* **Inga nya materialsorter, inga nya personer, inga nya hinder, inget på marken.** Egen spak: `CATHEDRAL_NO_FRONTS=bell_approach`.

| | Båda städerna |
|---|---|
| Trianglar nära | 19 172 |
| Trianglar på håll, från 90 m | 867 |
| Nät | 20 |
| Lägst över marken | 2,75 m |
| Mätt kostnad | inte mätt, gränsen är 0,2 ms |

**Folk går här** i den klättrande staden: 48 passager om dagen förbi `omb_i0047`, 41 genom trånga biten och 12 förbi anslagsväggen.

## Prov

* `nobody_looks_into_the_houses_on_the_way_to_the_bellstand`: ingen ser hålet i väggen bakom fronterna, inte heller genom den öppna gången. Utan bräderna i den faller det.
* Raden i `RULES`, och de två gångarna i `the_glass_is_in_the_frames`.

## Fryst

* Nätens noder och dörrar, invånarplatser, husens plan, Bellstands torg, Bellfoots gång och tornet.
* Siktlinjen till tornet över `omb_i0350`.

## Kvar

1. Bygge, prov och bilder i spelet, dag, kväll, natt och regn i båda städerna.
2. Mätning med och utan `CATHEDRAL_NO_FRONTS=bell_approach` i samma jobb.
