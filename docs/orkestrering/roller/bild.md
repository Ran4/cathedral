# bild · överlämning · 2026-12-30

**Rollen:** ser varje bild av staden och säger ja eller nej innan något går till `develop`. Äger allt ljus, himlen och vädret.
**Läs först `scripts/bild/README.md`.** Där står hur en bild döms, hela listan över vad som fäller den, och kamerorna.

## 1. Det jag äger

| I repot | Vad |
|---|---|
| `scripts/bild/` | måttstocken, 18 fasta kameror, 184 färdiga körningar, tolv facitbilder och tre verktyg (`ark.py`, `mat.py`, `ton.py`) |
| `src/weather/render.rs` | himlen, solen, molnen, diset och skuggljuset. `DAY_SHADE` 9 600, `NIGHT_SHADE` 5 000, `LOW_SUN` (1,12; 0,98; 0,91) |
| `src/weather/render/moon.rs`, `cover.rs`, `materials.rs`, `mod.rs` | månen, var regnet slutar, våta ytor, väderklockan |
| `scripts/sky/clouds.py` | gör `assets/textures/fair_clouds.ktx2` (LFS). Spak: `CATHEDRAL_BARE_SKY=1` |
| `src/city/rye.rs`, `src/city/rye/` | rågen, landsvägarna och fälten utanför muren |
| `src/city/route_boards.rs` | de fyra kartorna över vägarna, med en lykta var |
| `src/terrain_trial.rs`, `src/terrain_trial/` | den gamla bildvärden, bara för prov. Ska bort, se 3 C |

Exponeringen, `ev100` 12,8, står i `src/controller.rs`. Gatlyktorna (`src/city/hung_lanterns.rs`) är tallys, men ljusstyrkan dömer jag.

## 2. Läget

- **`vertical/t0-bild-overlamning`, `1392d0493011b84038a4a5044324f89e4e766fbf`:** bara `scripts/bild`, ovanpå bygge 54 (`59a8464`). Allt är incheckat.
- **Himlen, kartorna och rågen ligger redan i 54.** Alla tre är godkända efter bilder ur spelet.
- **`vertical/t0-utan-bildvard`, `3c0877f`:** tar bort bildvärden. Från 2026-12-23, måste göras om på ny bas.

## 3. Det som är kvar

### A. Bygge 54, som går vidare på ägarens dator

JA redan, efter bilder ur spelet: kyrkans gård, fälten i väster, stadsmuren, muren och gavlarna vid Dawn Bearer, gatan med `omb_f0290` till
`0295`, brädorna i gränderna, kartorna med sina lyktor, rågen, himlen, och att nätmönstret är borta när gatornas fronter byter form.
Nackarna, kjolarna och ärendena längs The Cut har också fått JA. **54 är färdigdömt. Bara farten är kvar att mäta.**

### B. Bygge 55, vid murens fot

Ringgatan innanför stadsmuren är tom. Användarens klagomål: "the same houses splattered about with not much interesting between each".
**Ta om samma 52 kameror** (`kv-…` i `korningar.tsv`, namn `kvarteren-dag-1000`) och lägg dem bredvid bilderna från 53.

- **Värst, i ordning:** `kv-N-01`, `S-07`, `O-07`, `O-03`, `N-07`, `O-08`, `S-04`, `N-02`, `V-03`, `N-08`. Wickmarket har söder, väster, `N-01` och `N-02`.
  Bellstand har resten av norr och öster.
- **Bra som de är, rör inte:** `OB-01`, `OM-01`, `OM-04`, `OM-05`, `S-09`, `S-10`, `S-13`, `N-04`, `N-10`, `N-11`, `OB-03`, `V-10`.
- **`V-04` till `V-08` står utanför muren** och räknas inte. Nya lägen står i wickmarkets spec på `vertical/t10-murfot-soder-55`.
- **Måttet:** det är 30 till 34 m mellan mur och hus. Låt skjul, odlingar och stängsel ta 10 till 20 m av bredden, så att det blir en
  gata. Högst 60 m tomt i sträck. **Något över huvudet gör mest nytta per meter.**
- **Säg nej till samma idé två gånger.** I 54 hade två roller bikupor i en mur. Bina hör till kyrkans gård, stängerna och bron till väster.

### C. Bildvärden bort

`src/terrain_trial` ritar bilder inifrån proven och ersätts av `CATHEDRAL_DRIVE`. **Ta bort den först när ingen körning använder den**
(`z-utveckling` gjorde det till och med 51). Gör om `3c0877f` på ny bas i stället för att slå in den. Spelet ändras inte, bara proven.

### D. Sett, men inte beställt

- Rummet innanför hemdörren på Fabric Way var kolsvart när dörren öppnades, fast fönstret bredvid lyser. Till 59 har väggarna, golvet och taket
  där inne samma eldsken som rummen bakom rutorna, så länge dörren står öppen i mörkret (`firelit_room` i `src/city/home_doors.rs`). Inte sett i
  spelet. Bilden: Grigor Vell (`p000v`) går hem till nod 939 (300,4; 102,4) klockan 18. Stå 3 till 5 m framför dörren.
- **The Cut behöver folk som står** (till 55, folk. Inne i 55:s nät, inte sett i spelet. Räknat: någon närmare än 30 m i varje bild). I 54 går i medel tre av de extra på gatan, men oftast mer än 30 m bort. Ställ två små grupper vid
  bodarna på norra sidan, x omkring −203, vid z 110 till 125 och 160 till 175. Mål: någon närmare än 30 m i två av tre bilder från `cut-syd`,
  `tp -212.9 0.91 97.1 180 3`, och `cut-mitt`, `tp -212.9 0.91 150 180 3`, klockan 10 till 11 med 1 000 extra.
- **Diset i klart väder är för mörkt** (orkestratorn 2026-12-30, till 55 eller senare). Från tornen ligger det som ett gråblått band, 154, 171, 182
  av 255 mot 193, 209, 221 på himlen ovanför. Det ska vara nästan himlens färg vid horisonten. Felet är äldre än molnen.
  **Orsak:** en fast färg, `Color::srgb(0.67, 0.75, 0.79)`, i `compose_environment` i `src/weather/render.rs`. **Pröva först** omkring 1,45 gånger
  så mycket ljus, `(0.79, 0.88, 0.93)`, bara när solen står högt och molnen är få. Talet är uppskattat, inte prövat.
  **Se upp:** molnens färg räknas ur samma tal (`lit_clouds`), tak och hus på håll blir också ljusare, och kvällens dis är redan godkänt.
  Jämför `him-torn-vast-dag`, `him-torn-ost-dag`, `sken-1955` och `bort-1935` före och efter.
- **Diset strax efter solnedgången** går från mörkblått till rosa i en smal, lodrät zon när man ser åt sydväst från ett torn (`sken-2005`). Den är lika
  bred i 53 och 54, omkring 400 av 1 920 bildpunkter. **Rättat i 55** (`e7f72a17`, `GOLD_SPREADS_DEG` och `GOLD_THINS` i `src/weather/render.rs`):
  räknat 598 bildpunkter mot 501. Bilden ur spelet är kvar att ta. `CATHEDRAL_DARK_HAZE=1` ger det gamla att jämföra med.
- Edes röda märke på stängerna i väster var för starkt. Till 59: `RUDDLE = vec(0.098, 0.034, 0.025)` i `scripts/west/poles.py`, packat. Det röda är
  0,58 av vad det var, formen är densamma. Inte sett i spelet: `tp` till räcket vid (186; 319), mitt på dagen.
- Lyktorna i Tanners' Slip släcks också klockan 21 (användaren, 2026-12-31). Inte sett i spelet.

## 4. I molnet

- **Allt i `scripts/bild` går att köra med `uv`** och läser inget utanför repot.
- **`scripts/sky/clouds.py`** behöver numpy, numba och kommandot `zstd`. Bilden är klar, så det behövs bara om molnen ska ändras.
- **Prov för min kod:** `cargo test --workspace weather`, och samma sak med `rye` och `route_boards`, ett filter i taget.
- **Förslag dömer man på Blender-bilder** (`look.py` i varje mapp, Blender 5.3.1, Cycles på processorn). Det räcker för form och läge.
- **Slutdomen kräver bilder ur spelet,** och de måste komma från en dator med grafikkort: JPEG, 1280 bred, omkring 150 kB. Kör raden ur
  `korningar.tsv` med `CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1`.
- **Utan sådana bilder: skriv "inte sett i spelet"** och ge inget ja till `develop`.
- **Spelet utan grafikkort är oprövat.** Mesas lavapipe kan kanske rita det. Lämpligt första prov: en enda bild av `kv-OM-03` bredvid
  `facit/54-kyrkans-gard-dag.jpg`. Farten kan aldrig mätas så.

## Det här fäller en bild, i korthet

Himmel genom något som ska vara tätt. Något som svävar. Flimmer, prickar eller hopp. Helt svart eller helt vitt. Något otänt som lyser på
natten. Mark på natten utanför 12 till 25 av 255. En vågrät linje på himlen. Regn under tak. En plats som inte går att känna igen, eller
som bara håller i den ena staden.

## Beslut som gäller

- Inga nya materialsorter. Inga nya personer. Inga högre hus. Högst 0,2 ms per bildruta och plats.
- Skymningen är aldrig mörkare än natten med måne. Inget extra ljus i gränderna.
- Gatlyktorna brinner från skymningen till 21:00.

## 5. Fällor

1. **Fältstenen är gulare i spelet än i Blender.** Två platser fick fel färg på sina murar samma dag.
2. **Blender visar baksidor, spelet gör det inte.** Hål i tak och gavlar syns först i spelet.
3. **0,6 på skärmen är omkring 0,35 i koden.** Räkna alltid om till linjärt ljus.
4. **Färgat glas framför en mur är mörkt,** för ljuset går igenom det två gånger.
5. **Stadens egna fönster sitter 15 cm in.** En slät enkel vägg på håll täcker dem.
6. **Dag 2 börjar med våta gator,** och `weather clear` torkar dem inte. Ta torra bilder på dag 3.
7. **Spelaren går 8 m i sekunden.** `hold KeyW 2` är 16 meter.
8. **Säg inte att en bild är sedd på ett litet ark.** Jag har haft fel tre gånger av det skälet.
9. **Rita den klättrande staden först,** och kontrollera sedan den platta.
10. **Lyktor och eldar lyser bara framåt om ljuset står framför dem.** Kontrollera att det egna rummet inte blir svart.
