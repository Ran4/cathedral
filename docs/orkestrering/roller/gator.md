# Överlämning · gator (marken, putsen, väggarna) · 2026-12-30 09:22

Jag har gjort det som drar ned hela staden: vad marken mellan husen är, husens puts och sten, terrassmurarna, och hur fort staden startar och ritas. Spec: `features/implemented/vertikalitet/M12_gator_och_puts.md` och `features/implemented/vertikalitet/M5C_cut_till_wickmarket.md`.

**Staden finns i två versioner på samma plan:** `terraces` klättrar 30 m och är standard, `level` är platt. Allt ska stämma i båda. +x är norr, −z är öster. Yaw 0 ser mot −z, −90 mot +x.

## 1. Vad jag äger

| Fil | Vad den gör |
|---|---|
| `src/city/gator.rs`, `gator/tests.rs` | Vilken puts, sten och färg varje hus och mark får, av ett tal ur husets id |
| `src/city/street_ground.rs` och mappen | Gatornas nät: körbanan i The Cut, trapporna, terrasserna |
| `src/city/terrace_wall.rs` | Murarna mellan terrasserna |
| `src/city/paving.rs`, `paving/laid.tsv` (bara i 55-grenen) | Gator som spelet lägger på en annan linje än planen |
| `src/city/afar.rs` | Enklare hus på håll |
| `src/opening.rs`, `src/materials.rs` | Startens ordning, och bilderna till grafikkortet |
| `assets/shaders/street_ground.wgsl`, `walls.wgsl` | Hur mark och väggar ser ut, torra och våta |
| `assets/city/streets_level.ktx2`, `streets_terraces.ktx2` | Vad som ligger var mellan husen, en punkt per halvmeter. Skrivs av `mask.py` |
| `assets/textures/street_stone`, `street_relief`, `wall_weather`, `wall_stone` (`.ktx2`) | Bilderna till dem. Skrivs av `paint.py` |
| `scripts/gator/mask.py`, `plots.py`, `plots.tsv` | Gatubilderna. `plots.tsv` har öppna ytor där gatstenen slutar, en rad per yta och ägare |
| `scripts/gator/look.py`, `town.py`, `terraces.py`, `gator.py`, `laid.py` | Ritar en gata med spelets egna skuggare, utan spelet |
| `scripts/gator/read_shaders.py`, `check_pack.py`, `near_and_far.py`, `look_in.py` | Kontroller, se avsnitt 4 |
| `scripts/tally/trialwall.py`, `westway.py` och raderna `WEST` och `DAWN` i `streets.py` | Formerna till muren och gatan i 54. Resten av `scripts/tally` är tallys |
| `assets/places/dawn_bearer_wall.bin`, `cinder_west_cross.bin` | De packade formerna |
| `scripts/perf_places.py`, `perf_start.py` | Läser en fartmätning plats för plats, och starten steg för steg |

## 2. Läget

| Gren | SHA | Vad |
|---|---|---|
| `vertical/t10-ytor-54` | `7a80e9b1` | Öppna ytor. **Inne i 54** |
| `vertical/t10-vaggar-54` | `7ecffba981c78777ced3c0456818ed6068ee8b1e` | 54 punkt 6, med rättningarna efter första provkörningen. **Levererad 09:45 till integr**, ligger ovanpå 54 (`db0e2ee`) |
| `vertical/t10-vastergatan-55` | `1b5218e64e51ccc044d82f35ba676c09b124ea81` | Gatan i väster till 55, med hela 54 och väggarna inslagna. Här ligger också kontrollerna i avsnitt 4 |

Allt är incheckat. **Väggarna är kompilerade och provkörda en gång: fem prov var röda och är rättade, men rättningen är inte kompilerad.** De är inte sedda i spelet och inte mätta. Gatan i väster är bara skriven och läst, och grenen saknar rättningarna ovan: slå in 54 i den först.

## 3. Vad som är kvar, i ordning

### A. 54 punkt 6: muren under statyn och gavlarna mot Wickmarket
Godkänd som förslag av orkestratorn och av bild (den som dömer bilderna) 2026-12-30. Bilds ändringar är gjorda. Integr bygger den på användarens dator. Kvar är att rätta det som blir rött, och bilds dom i spelet.

- **Vad:** fronter på tretton husväggar längs gatan `cinder_west_cross`, från (−213; 182) till (−45; 231), och nio fack på terrassmuren från (−111; 194) till (−33; 220): glasmästarnas rutor, en tom ram för tre pinade gesäller, ett vattensprutande odjur och en ljusstöparskylt. Alla terrassmurar har fått husens sten. Inga nya hinder.
- **Prov:** talen som räknades för hand (gavlar, skyltar, gallerier, kvällsljus, husens färg) var gröna i första körningen.
- **Kameror** (`tp x höjd z yaw pitch`, bara den klättrande staden): `ner-014` = `-161.7 0.91 197.4 -109.7 3`, `ner-015` = `-110.1 0.91 209.9 -90 3`, `ner-016` = `-59.1 0.91 226.2 -113.2 3`. Muren klockan 12, 16, 20 och 23:30 och i regn. Den stora trappan på dagen och i regn.
- **Det fäller:** glas som är ljusare än muren på natten, färger som hoppar vid 95 m, en ram som inte går att förstå som tom, eller en mur som är mörkare än förut. Stenens medelvärde är 0,0666 före och 0,0674 efter, räknat på bilderna.
- **Fart:** högst 0,2 ms per plats. Spakar: `CATHEDRAL_NO_FRONTS=cinder_west_cross` och `CATHEDRAL_NO_FRONTS=dawn_bearer_wall`.

### B. Gatubilderna efter bakningen av 54
`uv run --script scripts/gator/mask.py`, en gång efter att folk har bakat näten. Integr har tagit på sig det. Annars är `the_stone_ends_at_open_ground` och `the_pictures_of_the_streets_fit_the_plan` röda.

### C. 55: gatan i väster innanför muren
Ringgatan `west_inner_wall` går i planen genom stadsmuren. Spelet lägger den nu innanför, enligt `src/city/paving/laid.tsv`: 4,0 m bred, 3,4 m vid tornen på x 0 och 111, och 2,0 m mellan x −93 och −125, där `omb_i0492` står nära. Wickmarket har godkänt linjen och planerat sina platser efter den.

1. **Gör om gatubilderna** på grenen (`mask.py`, sedan `mask.py --check`) och checka in dem. De är inte omgjorda, så två prov är röda tills dess.
2. **Bygg och kör** `city::paving`, `city::gator`, `terrain_trial` och `weather`. Nytt prov: `the_street_within_the_west_wall_is_within_it`. Osäkrast: `draped_paving_keeps_its_plan_and_lies_on_the_one_ground`.
3. **Slå in ytorna:** bellstand har 14 rader i `plots.tsv` på `vertical/t10-murfot-55` och wickmarket 12 på `vertical/t10-murfot-soder-55`. Behåll allas rader. Jag har provat alla 33 tillsammans mot gatans nya linje: inget krockar.
4. **Kör `mask.py` igen** efter bakningen av 55.
5. Kartan i spelet (M och hörnet) har bara hus, trappor och murar, inga gator, så där syntes felet aldrig. Det fanns i stadsplanen i `lore/places`
   (den som README visar) och i kartan över vakterna. Till 59 ritar `scripts/generate_top_down_map.py` gatorna efter `laid.tsv`.
   Planens egna tal i `ombreval_buildings.json` är oförändrade, och bilden `ombreval_top_down_map_preview.png` är inte ritad om.

### D. Väntar på mätningar från användarens dator
- **Starten:** målet är under 5 s, och den var 7,0 s i release i bygge 50. Två steg ligger i develop sedan 52. Behåll det första om det ger minst 0,3 s varmt. Spakar för jämförelsen: `CATHEDRAL_LATE_SKY=1` och `CATHEDRAL_KEEP_PICTURES=1`.
- **Packade bilder (BC7):** 899 MB på kortet kan bli 277. Beslutet väntar på `pictures up` och `meshes up` i `[start]`-raden: tar näten tiden ger det nästan inget. Läs `features/implemented/farten_tillbaka.md`.
- **Sparningen:** `pump: saving` med 1 000 extra personer. Mer än 10 ms tas upp igen (`features/implemented/jamnare_bildrutor.md`).
- **Gränserna i `perf_places.py`** är satta utan spelet: 15 % för klockan, 25 % för delad kärna, en tiondel på små kärnor. Justera dem efter första jobbet.

## 4. Så gör man om det i molnet

**Installera:** `git lfs pull` (alla `.ktx2`, `.bin` och `.png`), `uv`, Blender **5.3.1** och `mesa-vulkan-drivers`, som ger Vulkan utan grafikkort. Python-paketen står överst i varje skript, och `uv` hämtar dem (numpy 2.5.5, pillow, wgpu 0.33.0, scipy, shapely). **Mina skript läser inget utanför repot.** `--tex` är en mapp som skripten själva fyller. Mina bilder och förslag ligger bara på användarens dator.

```sh
# Ytorna: 1 s. Bilderna: 2 min. Med PNG och NPY för förhandsbilden.
uv run --script scripts/gator/mask.py --plots
uv run --script scripts/gator/mask.py --png /tmp/tex
uv run --script scripts/gator/paint.py --only-png --png /tmp/tex
# Rita marken med spelets skuggare. Första gången tar stenen en minut till. Vyerna står i look.py.
LP_NUM_THREADS=4 uv run --script scripts/gator/look.py /tmp/ut --tex /tmp/tex --size 800x450 --far 90 plotyard
uv run --script scripts/gator/read_shaders.py            # efter varje ändring i en skuggare
# En front: reglerna, packningen (1-3 min), marken under sakerna, kontrollerna
uv run --no-project --with numpy python scripts/tally/fronts.py cinder_west_cross
blender --background --threads 1 --python-exit-code 7 --python scripts/tally/pack.py -- --fronts cinder_west_cross
uv run scripts/tally/feet.py cinder_west_cross
uv run --script scripts/gator/check_pack.py cinder_west_cross washed
uv run --script scripts/gator/look_in.py cinder_west_cross
uv run --script scripts/gator/near_and_far.py /tmp/nara-och-hall.png    # bara dawn_bearer_wall
uv run --script scripts/roofs/plan.py                    # 1 min, efter nya eller ändrade fronter
# Rita gatan och muren. Vy = namn=x,z,yaw,pitch,bildvinkel
blender --background --threads 3 --python scripts/tally/look.py -- /tmp/ut mitt=-87.0,217.5,16,10,62 --street cinder_west_cross --with dawn_bearer_wall --city terraces --ground scripts/gator/indata/ground_cut_to_wickmarket.npz --around 110 --hour 16
```

`look.py` i `scripts/tally` tar också `--tex` (PNG-kopior av stadens bilder, se tallys överlämning) och `--wall` (`wall_stone_0.png` från `paint.py`). Kommandot ovan har jag inte kört utan dem. Kommandona i det här avsnittet är körda på användarens dator, aldrig på en maskin utan grafikkort.

## 5. Fällor

1. **Skuggaren och de två gatubilderna hör ihop.** Med ny `street_ground.wgsl` och gamla bilder ser hela stadens jord grävd ut.
2. **Kör inte `mask.py` utan `--plots` eller `--check`** om du bara vill titta. Den skriver över bilderna.
3. **Slå aldrig ihop grenar medan en packning går i samma mapp.** Skripten läses under tiden.
4. **Git slår tyst ihop lika tal.** Två grenar som båda höjer `[Street; 26]` till 27 ska bli 28. Leta efter sådana efter varje sammanslagning.
5. **Den enkla formen tar över tvärt.** Mät dess färger i packfilen, inte i en bild tagen nära och underifrån.
6. **Rött i `look.py` betyder oftast bara väggen som fronten tar bort.** `look_in.py` avgör om man ser in.
7. **Husnamn i en packfil får vara högst 16 tecken.**
8. **Inga nya materialsorter.** En egen sort kostade 1 ms. Använd `Over<E>` i `src/materials.rs`.
9. **Fältstenen är gulare i spelet än i Blender,** enligt bild. Döm sten i spelet.
10. **Jämför aldrig två mätjobb.** Mät med och utan spak i samma jobb.
11. **En väggs X (`u`, `along`) går åt vänster för den som står framför den.** Bokstäver och annat med en rätt sida blir spegelvända om de ritas rakt av. Använd `read` i `westway.py`, och rita alltid text i Blender.
12. **`scripts/roofs/plan.py` läser alla `assets/places/*.bin`.** Är de bara pekare skriver den en annan `roofs.tsv` utan att säga till. Hämta filerna först, eller återställ med `git checkout`.
