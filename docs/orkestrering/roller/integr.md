# integr · bygger, provar, fotograferar, mäter och slår ihop

Skrivet 2026-12-30 09:25. "Användarens dator" är den maskin med grafikkort där allt hittills har körts. En "leverans" är en ägares gren och SHA med en beskrivning.

**Orden:** maren, tally, bellstand, wickmarket, gator, tanners, bild och folk är roller, alltså andra sessioner som äger var sin del av staden. Bild granskar bilder. Folk äger gångvägarna. "Mesh" är en 3D-form i spelet. "Gångvägar" är filerna `navigation.json` och `.bin` som folk går efter.

## 1. Vad jag äger

Ingen del av staden. Jag är den enda som slår ihop ägarnas grenar till ett bygge och den enda som kör cargo och spelet på användarens dator.

| I repot | Gör |
|---|---|
| `scripts/integr/` (bara på min gren) | mallarna för svit, release, bilder, export och mätning, vakterna, avläsningen, planerna för 53 till 55. Börja med `README.md` där |
| `scripts/provspel/` | `prova.sh` (röktest: upp och ner för stora trappan till fots), `byt_program.sh`, `spela.sh` och anvisningen till användaren |
| `scripts/capped_verification/` | byggtjänsten på användarens dator, med tak för processorn |
| `assets/places/roofs.tsv` | räknas om av mig en gång per bygge, sist: `uv run --script scripts/roofs/plan.py` |

## 2. Läget

**Grenarna måste pushas av samordnaren innan någon i molnet kan läsa dem.** SHA:erna gäller efter det. Klockan 09:23 fanns bara develop och en äldre 54 på GitHub.

| Bygge | Gren | SHA | Läge |
|---|---|---|---|
| **develop** | `develop` | `afde54b5` | bygge 52 och ElevenLabs-rösterna. Provspelet är releasen av `85b592e7`, samma spel |
| **53** | `vertical/t0-53-till-develop-3` | `c2e07412` | stadsportarna, rågen, diset, ärenden. Svit grön (3 666), `prova.sh` grön, bild har sagt ja. **Väntar bara på fartmätningen** i natt |
| **54** | `vertical/t0-bygge-54` | `59a8464e` | allt planerat är inne utom det i avsnitt 3. Senaste körningen: 3 641 gröna. **Tre prov är väntat röda tills nya gångvägar är bakade:** `the_cut_collides_exactly_the_riser_and_the_bollards`, `everybody_walks_round_what_stands_here` och `what_stands_on_the_street_is_in_nobodys_way`, och det långsamma `no_walkable_cell_is_solid`. Allt annat rött är ett fel. Stadsmuren är grön, gators väggar byggs nu |
| **55** | `claude/project-thread-lpwqsx` | `0dc20ab1` | skapat från `3e8892b` (54). Murens fot på 32 platser, tolv fronter mitt emot med sina tak, folk vid bodarna i The Cut, gatan innanför västra muren, ljusare dis, nya gångvägar och gatubilder. 3 924 mesh-entiteter, 3 228 386 trianglar från Wickmarket (tak 3 230 000). Riktade prov gröna till `b78eae26`, hela sviten körs. Kvar: natprov, nattens bilder (`scripts/bild/indata/korningar-55.tsv`), `prova.sh` och fartmätning |
| Mina skript | `vertical/t0-overlamning-integr` | `408afbf5` | ovanpå develop, rör inget i spelet |

Inget är oincheckat hos mig.

## 3. Vad som är kvar

**Görs här av mig och folk, inte av projektet: 54 och nattens mätning.**

1. **Folks nya gångvägar** på exporten av hinder från 08:53 (3 113 hinder). Sedan `scripts/gator/mask.py` och hela sviten.
2. **Före 15:00:** maren ändrar ruinens sten, eldstaden och Edes märke. Tally ändrar gårdsmurens ton och brunnens hällar, och lägger in fronter på `omb_f0290` till `0295`. Bild har sagt ja till allt, med exakta tal.
3. **Bilder** av stadsmuren (tas nu), gators väggar, den stora trappans nya sten, himlen och kartorna. Bild dömer. Kameror: `indata/54/`. (`indata/` är alltid `scripts/integr/indata/` på min gren.)
4. **`roofs.tsv`,** ny export (ska vara lika med den från 08:53), svit, natprov, release, `prova.sh`.
5. **I natt 01:00 till 05:45:** mät 53, starten, ärendena, taken från 52, sist 54. Rader: `indata/53/matning53.json`. Planen för 54: `indata/54/LAS_MIG.md`.
6. **53 till develop** om mätningen håller, sedan 54 natten efter.

**Tas över av projektet: 55 och senare.** Ringen innanför stadsmuren, fjorton platser, och fronter på tolv hus mitt emot.

| Gren (alla halvfärdiga) | Ägare |
|---|---|
| `vertical/t10-murfot-55` | bellstand, norr och öster |
| `vertical/t10-murfot-soder-55` | wickmarket, söder och väster |
| `vertical/t10-vastergatan-55` | gator, gatan i väster |
| `vertical/t10-mittemot-55` | maren, tolv hus |

- **Börja med `indata/55/1160-…md`:** bilds tio värsta platser i ordning, vad som inte får röras och måttet att sikta på. Sedan uppdraget `55.md`, ägarnas planer (`1172`, `1177`), mina anteckningar (`LAS_MIG.md`, delvis äldre SHA:er än grenarna) och de 52 kamerorna (`jobb53-kvarteren.json`). Sökvägar som börjar med `/home/ran` i dem finns inte i molnet.
- **Taket på 4 000 mesh-entiteter** (`batched_city_keeps_render_entity_count_bounded`): bygge 54 har 3 776, och bygge 55 har 3 924 med murens fot och fronterna mitt emot (provkört 2026-12-30 på `665764f9`, med provpackade former för 16 av de 32 platserna). Varje material på en plats är ett nät, nära och på håll var för sig. På håll läggs lika mörka material ihop till ett (`afar::dyed`, talen ur `scripts/tally/tints.py`). Varje ägare måste skriva hur många hen lägger till.
- **Ny bakning i 54 och i 55 gör att äldre sparningar nekas.** Användaren har godkänt det. Skriv det i anvisningen.

## 4. Hela kedjan, och var den kan göras

| Steg | Kommando eller skript | Molnet | Användarens dator |
|---|---|---|---|
| 1. Slå ihop | `git merge` av ägarens SHA. Krock: behåll båda sidorna. Kontrollera sha256 på varje `.bin` och `.ktx2` mot leveransen (`indata/54/packfiler-sha256.json` har husen och platserna, inte allt) | **ja** | ja |
| 2. Bygg | `cargo test --workspace --locked --no-run` | **ja** | ja |
| 3. Prov | `cargo test --workspace --locked --no-fail-fast`, sedan samma med `-- --ignored slow::` | **ja,** med `RUST_TEST_THREADS=2` | ja |
| 4. Exportera hinder | `cargo test --workspace --locked -- --ignored --exact city::tests::export_collision_footprints`. Skriver `assets/world/collision_footprints.json` och `door_props.json` | **ja** | ja |
| 5. Baka gångvägar | I byggets gren, skripten finns först i 54. Nya hinder: `uv run --script scripts/shut_streets.py` (lägger om bara det som stängs). Flyttade hus eller dörrar: hela kedjan under "After a change" i `scripts/terrain/README.md`. Sist `uv run --script scripts/gator/mask.py` | **ja** | ja |
| 6. Natprov | `target/debug/cathedral-headless --fake --city STAD ARGUMENT` efter steg 2, sex rader i `indata/53/natprov-rader.tsv` (kolumn 3 är staden, 4 argumenten). Kör också develop och jämför rad för rad: det gamla resultatet finns inte i repot | **ja** | ja |
| 7. Bilder ur spelet | `CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE='…'`, 1920x1080, rader i `indata/` | nej, kräver grafikkort | **bara här** |
| 8. Release | `cargo build --release --locked`, från noll 4 till 6 minuter på 16 trådar | går att bygga, men programmet duger inte som provspel | **bara här** |
| 9. Röktest | `scripts/provspel/prova.sh` | nej | **bara här** |
| 10. Fartmätning | release, 1 000 extra invånare, fyra varv, spak på och av i samma jobb, orörd dator | nej | **bara här** |
| 11. Byt provspelet | `scripts/provspel/byt_program.sh`, aldrig medan någon spelar | nej | **bara här** |

**Ett bygge går in i develop när** sviten är grön på exakt den SHA:n, och steg 6, 7, 9 och 10 är klara och bild har sagt ja. Bara `features/` får skilja sig från det som provades. Annars körs sviten om. **Bara samordnaren flyttar develop.**

**Molnet, det jag vet och det jag tror:**
- **Vet:** Rust 1.96.0, Bevy 0.19.0, `uv` och LFS-filerna behövs. **`git lfs pull` hämtar 0,95 GB av kontots 10 GiB i månaden,** så låt bara byggtråden göra det. Andra tar det de behöver med `--include`. Byggmappen blir 6,5 GB. Proven går utan internet och utan fönster. Bygget tog här som mest 10 GB minne på 8 trådar, och proven **17 GB på 5 trådar.**
- **Tror, inte provat:** `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=2` ryms i 15 GB. Räkna med 30 till 60 minuter första gången. Ubuntu behöver `g++ pkg-config libasound2-dev libudev-dev libx11-dev libxkbcommon-dev libwayland-dev`. Bilder med mjukvarurendering går kanske att få men säger inget om färg eller fart.
- **Kör alltid `--workspace`,** aldrig `-p` för ett ensamt paket: då byggs allt om. **Kör aldrig `--include-ignored`** eller `--ignored` utan namn: några skriver över filer, och ett anropar en betaltjänst.
- **Rött prov:** `failures.py LOGG` ger hela listan, `panik.py LOGG 900` felen (den missar prov som skriver egen text). Båda i `scripts/integr/avlasning/` på min gren. Kör de fallna en gång till med en tråd. Ägaren rättar, inte den som bygger. Sänk aldrig ett krav.

**Mätningens gränser:** 0,2 ms per ändring och plats, 0,3 för ärendena. Räkna bara de fönster där andra program tar under 2 kärnor, för användaren kör ofta annat på samma dator. Taken från 52 fick gå in fast de låg över gränsen på två platser, `TK05` och `TK07`. Det är samordnarens medvetna undantag, och de mäts om i natt.

## 5. Fällor

1. **Utseende först, hinder sist.** Varje nytt hinder kräver export, bakning och svit igen. Prova hindren i en egen gren samma dag, inte vid midnatt.
2. **Läs röda prov ur listan `failures:` i slutet av loggen,** inte ur raderna med `FAILED`: prov som skriver ut egen text göms där.
3. **`assets/city/streets_*.ktx2` och shadern `street_ground.wgsl` hör ihop** och görs om efter varje bakning. Ta aldrig en grens egen bild för sig.
4. **En grön sammanslagning kan vara fel ändå:** `STREETS` och `YARDS` i `src/city/fronts.rs` och `RULES` i dess `tests.rs` har fasta längder, och flera prov räknar gator, gavlar och ljus.
5. **Användaren spelar när som helst.** Prova att vakten verkligen stänger spelet. Min gjorde inte det förrän i dag.
6. **Jämför aldrig två mätjobb med varandra,** bara med och utan i samma jobb.
7. **`weather clear` torkar inte gatorna.** Dag 2 börjar våt.
8. **En timme i spelet är 150 s.** Från 21:00 till 23:30 är det 375 s. Med 60 gånger fart 2,5 s per timme.
9. **Användarens nycklar, sparningar och inställningar rörs aldrig.** Allt i spelet provas med låtsasröster.
10. **Program (`*-program`) raderas efter tre dagar** på användarens dator. Allt går att bygga om ur sin SHA.
