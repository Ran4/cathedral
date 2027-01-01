# Överlämning · tally · 2026-12-30

Jag bygger husfronterna längs gatorna (utkragade våningar, gavlar, bodar, bommar) och platserna Tally Bridge, Tallage och den lilla kyrkans gård. **Till 55 har jag inget tilldelat.** Det som är kvar av 54 lämnas här, inte i molnet. Avsnitt 3 har kända brister och ett förslag på nästa gator, inget av det är godkänt.

## 1. Vad jag äger

| Var i repot | Vad det gör |
|---|---|
| `scripts/tally/README.md` | **börja här:** varje skript, och steg för steg hur en ny gata med fronter görs |
| `scripts/tally/fronts.py` | ritar en front och kontrollerar den. Känner ingen plats |
| `scripts/tally/streets.py` | en rad per gata: hus, vägg, mått, vad som hänger där. Delas med bellstand, wickmarket och maren |
| `scripts/tally/far.py` | den enkla formen på håll. `SEEN` är uppmätta färger, så att bytet inte syns som ett hopp i ljus |
| `scripts/tally/parish.py` | kyrkans gård i nordost: murar, grind, bikupor, äppelträd, vedskjul, brunn |
| `scripts/tally/pack.py`, `look.py` | packar till `assets/places/GATA.bin` + `.tsv`, och ritar i Blender med spelets ljus |
| `scripts/tally/ground.py`, `feet.py` | mäter marken vid husen, och tar ner fötter som svävar över jorden |
| `scripts/tally/lanterns.py` | gatornas lyktor, till `assets/places/lanterns.tsv` |
| `scripts/tally/prov/`, `indata/` | räknade speglar av Rust-proven, och det som skripten förut läste utanför repot |
| `src/city/fronts.rs`, `src/city/fronts/` | läser packen, bygger väggar, hål, tak och hinder. `STREETS` har gatorna, `YARDS` gårdarna |
| `src/city/fronts/tests.rs` | `RULES`: en post per gata med de tal som proven kräver |
| `src/city/hung_lanterns.rs`, `src/city/tally.rs` | lyktorna, och bron med vågen |
| `clerks` i `src/city/window_candles.rs` | vem som sitter uppe sent, så att aldrig tre gavlar i rad är mörka |
| `assets/places/*.bin` | packade fronter (LFS), en per rad i `STREETS` och `YARDS` |

Specar: `features/implemented/vertikalitet/M7A_tallage_tally_cut.md`, `features/implemented/vertikalitet/M7A_the_cut.md`, och i `features/implemented/vertikalitet/` även `M5A_ostra_husrader.md` (regeln "boende före form"), `M5B`, `M5D_kyrkans_gard.md`, `M1A_husformer.md`.

## 2. Läget

| Gren | SHA | Vad |
|---|---|---|
| `vertical/t10-54-oster` | `07b23b5` | allt mitt. Ligger på bygge 54 som det var `066e22f` |
| `vertical/t10-54-byte` | `379a376` | formbytet. Redan inne i 54 |

**Redan inne i 54:** formbytet i ett steg (1230) och kyrkans gård (1233). Integr har byggt båda utan fel, och bild har sett dem i spelet och sagt ja (1243).

**Levererat i dag (1250), men inte byggt eller sett i spelet när det här skrevs:**

- **Gården:** murarna i husens ton (`STONE`, `MOSSY` i `parish.py`), mörkare hällar runt brunnen. Bilds ändring 4 och 5 i 1243. Inga hinder är ändrade.
- **Fronter på `omb_f0290` till `0295`,** gatan från gården till stadsmuren (`east_wall_road`). Ja från orkestratorn (svar på 1241) och bild (1243). Inga nya hinder, så ingen ny bakning.

**Farten i 54 är inte mätt.** Gränsen är 0,2 ms per plats. Mät med `CATHEDRAL_NO_FRONTS=parish_close` och `=east_wall_road`, med och utan i samma jobb.

## 3. Kvar

**Kända brister, ingen har bestämt om de ska rättas:**
1. **Kvällsljuset vid formbytet:** den enkla formen är upp till 20–30 % ljusare än den nära på den sida kvällssolen når. Rättat i `far.py` efter mätningen, men inte ritat om. Kamera `2-kvall` i `scripts/tally/indata/kameror-2.tsv`.
2. **`bury` i `pack.py`** tar bort 44 ytor för mycket på tre gator med `full=True`. Små springor i trä, ingen har klagat.
3. **Skjulets tak på kyrkans gård** har 3 cm marginal i `the_rain_ends_on_the_streets_of_both_cities`. Sänk eller flytta det inte utan att räkna om.
4. **Den enda öppna boden** på `east_wall_road` har varor men ingen säljare, som på flera andra gator.

**Förslag på nästa gator (inte godkänt).** 304 av 1 043 vanliga hus har en front. Användarens första klagomål är att husen är lika varandra. Flest hus utan front per väg i planen: `east_wall_road` 31, `north_east_arc` 30, `north_inner_wall` 25, `east_inner_wall` 19, `east_residential_2` 18, `south_service` 17, `wick_north` 15, `loft_lane` 13, `west_cut_link` 13, `maren_north_lane` 12. Maren har tolv av husen vid muren (hens egen fil). Fråga samordnaren innan du börjar.

**Krav på varje ny gata:** slå upp vem som bor där först (`assets/world/homes.json` och `lore/characters`), ingen ny person, inget högre hus, minst 2,6 m fritt under allt som sticker ut, 3,5 m under en last, 5,5 m över vagnar. Högst 60 000 trianglar nära och 5 000 på håll per stad. Inga nya materialsorter. Visa bilder i båda städerna före spelkoden.

## 4. Så gör man om det i molnet

Blender **5.3.1**, `uv`, och `git lfs pull`. Inget grafikkort behövs: Blender kör Cycles på processorn. Packning av en gata tar 1–2 minuter med två trådar, en bild ungefär 40 sekunder.

```sh
G=east_wall_road; P="uv run --no-project --with numpy --with pillow python -B"
uv run scripts/tally/ground.py $G                            # numpy, scipy, shapely, pillow
$P scripts/tally/fronts.py $G                                # inga rader med WRONG
blender --background --threads 2 --python scripts/tally/pack.py -- --fronts $G     # --draft fort, --far bara enkla formen
uv run scripts/tally/feet.py $G                              # alltid efter en hel packning
blender --background --threads 2 --python scripts/tally/look.py -- /tmp/ut on-40 back-90 --street $G \
  --tex scripts/tally/indata --city terraces --ground scripts/tally/indata/hojder_klattrande_ost.npz
$P scripts/tally/prov/regler.py $G                           # talen till RULES
$P scripts/tally/prov/uppesitt.py                            # talet i window_candles/tests.rs
uv run --script scripts/roofs/plan.py                        # taken bakom nya fronter, 1,5 minut
```

- **Egen kamera:** `namn=x,z,yaw,pitch,vinkel` i stället för `on-40`. Yaw 0 ser mot −z. Fler lägen: `--sun evening|grey|lamplight`, `--city level` (utan `--ground`), `--bare yes` (utan fronter), `--with parish_close`.
- **Annan del av staden:** `uv run scripts/tally/prov/hojder.py UT.npz X0 Z0 X1 Z1` gör höjdfilen. Den i `indata` täcker x 170 till 330, z −330 till −160.
- **Utanför repot läses inget längre.** Bilderna till `--tex` och höjderna ligger i `scripts/tally/indata`, under 1 MB var. Kamerorna och gårdens 38 hinder ligger också där.
- **I Rust, för en ny gata:** en rad i `STREETS`, en i `RULES`, namnet i `a_street_can_be_left_out` och `a_front_has_the_colour_of_its_house`, låga hus i `a_low_house_carries_out_its_gable_alone` och talet i `a_light_to_the_yard_does_not_count_over_the_cut`.

## 5. Fällor

1. **Jorden bredvid en gata ligger 3,5 cm under planens mark i spelet,** och gatsten går 5,5–9 m ut från gatan. Blender visar inget av det. Kör `feet.py`, och skriv in öppna ytor i `scripts/gator/plots.tsv`.
2. **Fältsten är mycket gulare i spelet än i Blender.** Ta tonen ur en bild från spelet.
3. **Ytor som ligger tätt blir svarta** när skuggan räknas i hörnen. Ge `probes` en bit ut (`close_stone` i `parish.py`). Kyrkmurens krön såg ut som tinnar tills det var gjort.
4. **Ett igenspikat hus har inga fönster,** så ingen kan sitta uppe där. Räkna med `uppesitt.py` innan du spikar igen något.
5. **Rita den klättrande staden först.** Den är spelets förval, och husen står på olika höjd där.
6. **Jämför aldrig ljus mellan två olika mätningar,** bara mellan två bilder ur samma vy.
7. **Allt som står på marken och är högre än 22 cm behöver ett hinder,** och hinder kräver att folks nät bakas om. Fronter utan `works` och `stands` lägger inte till något.
8. **`assets/places/*.bin` checkas in först vid leverans,** för varje version laddas upp till LFS.
9. **Kör aldrig `scripts/gator/mask.py` utan `--plots`** för att bara kontrollera: den skriver över två bilder i `assets/city`.
10. **Användaren spelar med 1 000 extra invånare.** Ta gatubilder med både 0 och 1 000.
