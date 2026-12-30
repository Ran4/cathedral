# Överlämning · wickmarket · murens fot i söder, väster och nordvästra hörnet (bygge 55, M15B)

2026-12-30 09:30. **Kort:** sju platser och tio sträckor emellan är skrivna, räknade i båda städerna och ritade i Blender minst en gång. **Kvar:** rita om åtta rättelser, få bilds dom, packa på riktigt, baka gångnätet, köra Rust-proven. Inget är kompilerat, provkört, sett i spelet eller mätt. Jag har inget kvar i 54.

## 1. Vad jag äger

| Fil | Vad |
|---|---|
| `scripts/tally/wallfoot_south.py` | hela formen: alla platser, nära och på håll |
| `scripts/tally/streets.py`, `SOUTH_WALL` | de 19 sträckorna: namn, mitt, hus, ruta |
| `scripts/tally/ground/wall_*.json` | marken under dem, mätt av `ground.py` |
| `scripts/murfot_soder/` | alla prov och ritverktyg. Börja med `README.md` där |
| `scripts/gator/plots.tsv`, raderna under `# wickmarket` | tolv ytor där gatstenen ska sluta |
| `src/city/fronts.rs`, mina 19 rader i `YARDS` | kopplar filerna till spelet |
| `src/city/fronts/tests.rs` | 19 rader i `PLACES` och nio vägar i `one_goes_in_at_the_gates_by_the_wall` |
| `features/vertikalitet/M15B_murens_fot_soder.md` | specen: platserna, vem, loren, måtten, sträckorna |

**Delat med bellstand, ändra inte utan att säga till:** `scripts/tally/wallfoot.py` (skjul, stängsel, trappa, strävpelare).
**Klart sedan tidigare och i develop:** Wickmarket med torget (`scripts/wickmarket`), The Hungry Ox (`scripts/hungry_ox`), Cinder Row, Skinners' Court (`scripts/skinners`) och södra handelsgårdarna. Inget är kvar där.

## 2. Läget

- **Gren `vertical/t10-murfot-soder-55`, SHA `a865dbd3c7a31aeb1e3d148e13c487589cdc1971`.** Allt är incheckat utom utkasten i `assets/places/wall_*.bin`, som ska packas om ändå.
- **Bellstands `9e5445f`** (`vertical/t10-murfot-55`) är inslagen. **54 är inte inslaget.**
- **Grenen går inte att kompilera än:** `fronts.rs` läser in filerna `wall_*.bin` och `.tsv`, som inte finns förrän de är packade.

## 3. Kvar, i ordning

**Godkänt av orkestratorn 2026-12-29: alla sju platser.** "Kärran i kedja bakom galler, avtalet på varje bjälke och kroken som är tom är precis rätt sorts saker." Bild har inte sett förslaget än.

| | Plats | Filer | Bild i Blender |
|---:|---|---|---|
| 1 | Det gamla Stone House, stallet och bommen | `wall_river`, `wall_loads` | bra. Rita om för kopparkittel och segel |
| 2 | Säckarna och arrendena | `wall_slips`, `wall_sacks` | rita om: linet såg ut som en damm, säckarna som fanor |
| 3 | Barkkvarnen | `wall_bark` | bra. Rita om för barkens ändar och oxens ring |
| 4 | Stöttorna över gränden | `wall_shores` | bra |
| 5 | Renns torra rum, båten | `wall_boat` | bra. Brädornas färg är dämpad efteråt |
| 6 | Packsadlarna | `wall_saddles` | **rita om:** platsen är vänd mot muren, för gatan går där |
| 7 | Handkärrans hus | `wall_barrow` | klar |
| – | De tio emellan | `reed watch yarn byre corner west mended alley ovens stair` | aldrig ritade i Blender, bara i `fort.py` |

Räcker tiden inte stryks 7, 6, 5. Bildblad: `scripts/murfot_soder/indata/ritat-i-blender-2026-12-30.jpg` (före rättelserna) och `efter-rattelserna-snabbritare.jpg`.

1. **Slå in 54** (`vertical/t0-bygge-54`), som har stadsmuren, gators ytor och nya gator. Krock väntas i `plots.tsv`: behåll allas rader. Slå också in gators `vertical/t10-vastergatan-55` (`43e01b1`), gatans nya linje i väster.
2. **Rita om** och skicka förslaget till bild: en rad per plats med det man ser. `forslagsblad.py` gör bladet.
3. **Efter ja:** `lista.sh STRÄCKA hel` för alla 19. Checka in `assets/places/wall_*.bin` och `.tsv`.
4. **Kör `provrader.py`** och jämför med `PLACES`. Kör sedan `cargo test` på `city::fronts`, `city::roofs` och `weather`.
5. **Gångnätet bakas om** med mina hinder: `indata/hinder-55-soder-form.tsv`, 224 i varje stad, eller ur `.tsv`-filerna. Alla heter `thing`. **Till dess är `what_stands_on_the_street_is_in_nobodys_way` röd,** för 65 hinder i den klättrande staden och 61 i den platta står närmare gånglinjerna än nätet tillåter. Sänk inte kravet.
6. **Kör `scripts/gator/mask.py`** efter bakningen, en gång för alla.
7. **Mät** med `CATHEDRAL_NO_FRONTS=wall_river` och så vidare. Högst 0,2 ms per plats.

**Måtten som gäller:** högst 15 000 trianglar nära och 1 000 på håll per sträcka, inget längre än 45 m från sträckans mitt, 3,2 m fritt där vagnar går, inga nya personer, materialsorter eller högre hus, och allt ska hålla i båda städerna. Störst nära är `wall_slips` med 14 421, störst på håll `wall_sacks` med 952.

**Kameror:** `indata/kameror-55-soder.tsv`, 18 stycken med timme. En per plats är märkt VYN SOM AVGÖR. Bild tar dessutom om sina 52 (`kv-…`), där mina viktigaste är `kv-S-07` (−336; −58,3), `kv-N-01` (319; 293), `kv-S-04` (−332; −232) och `kv-V-03` (182; 338). **`kv-V-03` till `V-08` står i eller utanför muren.** Nya lägen: (182,4; 333,6), (126,4; 331,6), (70,3; 333,4), (14,2; 333,6), (−41,9; 333,4), (−98,1; 332,4), alla mot söder.

**Lovat andra:**
- **Folk:** de som börjar dagen närmast mina saker är `p006x` (0,50 m), `fc2hb` (0,88), `g5brt` (0,92) och `p0046` (0,99). `e7mil` börjar i stallets tomma fack, som därför måste förbli tomt. Gärna ett ärende till sadlarna, för dit går ingen i dag.
- **Maren** planerar fronter på hus mitt emot (1234). Ja till alla på min sida. Hen ska låta vägg 0 på `omb_i0520` vara, där mina tvättlinor sitter vid z 32,9 och 37,8, och inte ha något utskjutande på vägg 0 på `omb_i0319` och `omb_f0252`, där stöttorna trycker.
- **Tanners:** gaveln, takkanten och bjälkhålen i stadsmuren hör till Stone House. `HOUSE` (39,3 till 54,5) och `HIGH` 3,05 får inte ändras.

## 4. Så gör man om det i molnet

Kommandona står i `scripts/murfot_soder/README.md`. Python körs med `uv` (numpy, scipy, shapely, pillow). Blender är **5.3.1**, ritar på processorn (Cycles, 14 samples) och behöver inget grafikkort.

- **Inget i `scripts/murfot_soder` läser utanför repot.** Utdata hamnar i `/tmp/murfot_soder` (ändra med `MURFOT_UT`).
- **Ritarens målade bilder** görs av `scripts/coswald/paint.py --png` och `scripts/tally/paint.py --png`. **Inte provat på en ren maskin.** Ändras `.ktx2`-filer av det, återställ dem med `git checkout`.
- **Stadsmuren i bilderna** kommer ur `scripts/wall`, som finns först när 54 är inslaget. Utan den ritas platserna utan mur.
- **LFS behövs** för bilderna i `assets/textures`.
- **Provat från repots mapp här, 2026-12-30:** alla Pythonprov, `marknat.py` och `fort.py`. Utfall: inga fel, utom de väntade i `gang.py` och två kända beröringar med murens pelare i `krock.py` (stallets tak går runt en pelare, en stängselstolpe står vid en annan). **Inte körda i sin nya form:** `rita.sh`, `lista.sh`, `allt.sh`, `par.py` och `forslagsblad.py`.
- **Tid här med en tråd:** packa som utkast och rita fyra bilder tar omkring två minuter per sträcka. Packning på riktigt har jag inte tagit tid på.

## 5. Fällor

1. **Fältstenen (`k.stone`) är inte densamma i spelet.** Den får tonen från huset som gården räknas från och en gulare bild. `its_own_stone` räknar bort det i mina filer. **Blender visar därför min sten lite för blå, och bellstands delar i norr saknar rättelsen** (samma funktion går att flytta till `wallfoot.place`). För att se rätt i Blender: låt `look.py` använda `wall_stone` ur `scripts/gator/paint.py --only wall_stone --png`, uv gånger 1,5, och `3.5 * gator.look(hus)["stone"]` i stället för (3,35; 3,35; 3,25).
2. **Marken bredvid gatan ligger 3,5 cm under gatan,** gårdar i planen 1,2 cm över. `Foot.y` räknar med det första. Kvarnen står på garvarnas gård, så oxens ring frågar `parish.laid`.
3. **Spelet lägger gatsten inom 9 m från varje gata,** rakt genom odlingar. Blender visar det inte. Därför finns `plots.tsv`.
4. **Från vilken sida ser man den?** I den klättrande staden står terrassräcken på oväntade ställen. Lägg kameran på gatan, inte mitt emot platsen.
5. **Ett hus får stå för bara en gård** i `YARDS`. Fronter på samma hus går bra.
6. **Den enkla formen tar vid 95 m från sträckans mitt,** på en enda bildruta. Rita båda från samma kamera (`fort.py … afar`), annars hoppar färg och höjd.
7. **Färg över 4 kapas** utan varning. Kör `farg.py`.
8. **Spelet ritar inte ytor bakifrån,** utom i `plaster` och `cloth`. `fort.py` gör likadant.
9. **`--draft` skriver till samma fil som en riktig packning,** och inget i filen säger vilket det är. Packa om före leverans.
10. **Fyra saker såg rätt ut i snabbritaren och fel i Blender:** linet, säckarna, kitteln och barken. Lita inte på den för färg och tyg.
