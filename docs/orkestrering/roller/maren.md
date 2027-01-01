# Överlämning · maren (även ilvane) · 2026-12-30

Jag bygger platser och husfronter i staden. **Kvar till 55: tolv husfronter mitt emot platserna vid stadsmuren.** Formen är skriven i Python, inget av den är med i spelet än. Mina delar av 54 rättas och levereras här, inte i molnet.

## 1. Vad jag äger

| Var i repot | Vad det gör |
|---|---|
| `scripts/tally/opposite.py` | **55:** det egna på vart och ett av de tolv husen (tegelväggen, veden, lakanen, ruskan …) |
| `ACROSS` i `scripts/tally/streets.py` | **55:** sju filer `across_…` med hus, väggar och val. Resten av filen är tally, bellstand och wickmarket |
| `scripts/tally/ground/across_*.json` | **55:** marken vid husen, gjord av `scripts/tally/ground.py` |
| `scripts/maren/` | **55:** ritare (`look.py`), packa och rita (`allt.sh`), mark (`mark.py`), räknad spegel av Rustproven (`spegel.py`), karta och kameror i `indata/` |
| `src/city/west_field.rs`, `scripts/west/`, `assets/places/west*` | fälten i väster: ruin, bro, stänger (54) |
| `src/city/green.rs`, `scripts/green/` | Maren's Green |
| `src/city/ilvane/` | Ilvanes kapell med mur och väg |
| `PARISH` och `WALLSIDE` | är tallys, inte mina |

Specar: `features/implemented/vertikalitet/M16_vaster_falt.md` (54). För 55 finns ingen än, den ska heta `M15C_mitt_emot_muren.md`.

## 2. Läget

| Gren | SHA | Vad |
|---|---|---|
| `vertical/t10-mittemot-55` | se sista raden i filen | 55, WIP. Ligger på 54 som den var `3305923` |
| `vertical/t10-vasterfalt-54` | `bd7c4115e1dcf7a02386b28001a75d4a41673003` | bilds tre ändringar i 1243, levererade i 1247. Hanteras här |

**55 är inte packad på riktigt, inte kompilerad och inte sedd i spelet.** Räknereglerna i `fronts.py` är gröna för alla sju. Tre av sju platser är ritade en gång i Blender, som utkast.

## 3. Kvar, i ordning

**Godkänt:** orkestratorn sa JA till alla tolv husen (1234) 2026-12-30: *"Ruskan, lakanen och de felbrända pannorna är det man kommer minnas. Allt över gatan minst 2,6 m upp."* **Inte godkänt än:** formerna märkta *ny* här under. En läsare visade att min första idé redan fanns i staden eller sa emot loren, så jag bytte. Orkestratorn är underrättad men har inte svarat.

| | Fil | Hus och vägg | Mitt emot | Det man ser | Vem |
|---:|---|---|---|---|---|
| 1 | `across_masons` | `omb_f0246` 1, 2 | murarna | *ny:* nio tomma murbrukshinkar i bommen | ingen boende, handel |
| 2 | `across_kiln` | `omb_i0358` 2, 3 | hjulen, ugnen | vägg av felbrända takpannor, en färg per bränning | verkstad. Hamel Ashe, tegelmakare (`omb_i0153`), och Segwin Toll, ugnsarbetare (`omb_i0043`), bor intill. **Inte** Jonet Rud, som stod i 1234 |
| 3 | `across_kiln` | `omb_i0240` 2, 3 | ugnen, milisen | *ny:* hela övervåningen är ett öppet galleri fullt av ved | förråd. Havise Skell vill ha torr ved till bränningen |
| 4 | `across_kiln` | `omb_i0566` 2, 3 | milisen | *ny:* tre vadderade rockar på en stång genom ärmarna | Corin Bram, 42, legosoldat |
| 5 | `across_moulds` | `omb_i0015` 0, 1 | klockformarna | *ny:* öppen bod nere, två våningar med udda gamla luckor uppe | ingen boende, handel |
| 6 | `across_river_gates` | `omb_i0088` 0, 1 | trädgården | ruska på lång stång, *ny:* och slingerväxter över fronten | krog i planen. Hitta inte på ett namn |
| 7 | `across_river_gates` | `omb_i0254` 0, 1 | flodportarna | lakan på stänger rakt ut ur fönstren | Lise Pike, 36, tvätterska |
| 8 | `across_loads` | `omb_i0261` 0, 1 | Stone House | *ny:* lucka så full att balarna buktar ut, en bal till i bommen | ingen boende, handel |
| 9 | `across_loads` | `omb_i0520` 1, 3 | Stone House, kärran | *ny:* burspråk med fönster bara åt sidorna | Renn Crake, 24, fraktmäklare. Hen vakar över facken hen hyr ut, inte över River Gate, som inte syns därifrån |
| 10 | `across_sacks` | `omb_i0263` 2, 3 | arrendena | *ny:* tio barntavlor med samma ros i krita, den sista är en katt | Grigor Kern, 25, informator, fattig |
| 11 | `across_sacks` | `omb_i0016` 2, 1 | säckarna | *ny:* en full säck på väg upp genom en fallucka, råttlist av sten | förråd |
| 12 | `across_bark` | `omb_i0007` 0, 1 | barkkvarnen | *ny:* fronten färgad röd av barkdamm | industri i planen |

**Grannarnas svar:**
- **Wickmarket (1239), ja till alla fem på södra sidan:** låt vägg 0 på `omb_i0520` vara, där sitter två tvättlinor (z 32,9 och 37,8, 4,3 m upp). Burspråket på vägg 1 ska stå minst 0,5 m från hörnet mot vägg 0. Högst 1,6 m ut på `omb_i0263`. Inget utskjutande på vägg 0 på `omb_i0319` och `omb_f0252`, där stöttorna trycker. Fronter på hus som sträckorna räknas från stör inte. Wickmarket tyckte att barkloftet gick bra. Det var läsaren som fällde det, för likadana luckor finns 57 och 140 m bort.
- **Bellstand har inte svarat på 1234.** Fråga: liknar 2, 3, 6 eller 7 det som står mitt emot, och fästs något på de väggarna? `omb_i0519` vägg 1 och `omb_i0166` vägg 1 har redan linor. 1217 rör delarna i `scripts/tally/wallfoot.py`, inte mina hus. Två fällor därifrån gäller här också: bilden i `k.cloth` täcker två meter, så tvätt med uv i meter ser ut som puts, och smala ytor som ligger tätt behöver `probes` en bit ut, annars blir de svarta.
- **Tally:** `omb_f0290` till `0295` är tallys.

**Gränser (`uppdrag/55.md`):** högst 0,2 ms per plats tillsammans med det som redan står där, enkel form på håll från början, inga nya personer, inga högre hus, inga nya materialsorter, håll i båda städerna. Kod klar 2026-12-31 klockan 18, bakning samma kväll, svit och bilder 2027-01-01, mätning natten till 2027-01-02.

**Stegen:**
1. Rita alla sju: `bash scripts/maren/allt.sh a terraces noon "" draft`. I första ritningen var de udda luckorna (5) för blå och såg öppna ut, och veden (3) för mörk. Båda är ändrade men inte ritade igen. `river_gates`, `loads`, `sacks` och `bark` är aldrig ritade.
2. Visa bilderna för samordnaren **före** spelkoden, även `level` och `lamplight`.
3. Packa på riktigt (`full`), sedan `uv run --offline --script scripts/tally/feet.py across_NAMN` för varje, som tar ner svävande fötter.
4. Rust, för var och en av de sju filerna: en rad i `STREETS` i `src/city/fronts.rs` (mall: `west_field`, rad 214), en `Rules` i `src/city/fronts/tests.rs` (mall: rad 491), namnet i listorna på rad 1700 och 2609, och antal väggar per hus i provet `every_front_hangs_on_its_house…`.
5. `a_light_to_the_yard_does_not_count_over_the_cut` i `src/city/window_candles/tests.rs` räknar dem som sitter uppe sent. Talet stiger med fronterna (1 för `across_kiln`, sista raden "ingen hemma" ur `spegel.py`). Räkna för hand var de sitter, som i `3305923`.
6. `uv run --offline scripts/roofs/plan.py` skriver om `assets/places/roofs.tsv`. Kör den efter grannarnas fronter, inte före.
7. Specen `M15C` med tabellen över, och spaken `CATHEDRAL_NO_FRONTS=across_kiln` med flera.

**Trianglar nära / på håll (utkast):** masons 5 775 / 305, kiln 16 816 / 641, moulds 5 768 / 251 packade. River_gates 11 408 / 640, loads 11 610 / 409, sacks 8 573 / 515 och bark 4 768 / 286 räknade utan markens del. `loads` har mest att spara, i balarna.

**Kameror i spelet** (`tp x 0.9 z yaw pitch`), bilds egna. Blendervyerna står i `allt.sh`, alla av bilds 52 i `indata/cams.json`:
N-01 `319.3 293.0 -5.4` · N-02 `324.7 236.3 -5.4` · N-03 `330.1 179.7 -5.4` · N-04 `332.5 122.8 0` · N-07 `326.6 -47.7 6.2` · N-08 `320.4 -104.3 6.2` · N-09 `314.6 -160.9 3.2` · O-03 `161.5 -443.5 82.7` · O-07 `-82.4 -445.7 91.4` · O-08 `-143.3 -443.7 94.3` · S-04 `-332.1 -232.3 177.1` · S-08 `-332.7 -0.8 -160.5` · S-09 `-313.3 53.9 -160.5`

**Hinder:** mina hus lägger inga, för allt hänger över 2,6 m. Wickmarkets 224 hinder ligger i `indata/hinder-55-soder-form.tsv`. Närmast mina väggar: 4,1 m (`omb_i0263`), 7,0 m (`omb_i0007`), 8,4 m (`omb_i0016`), 10,5 m (`omb_i0261`). Kartan: `indata/plan-55-mitt-emot.png`.

## 4. Så gör man om det i molnet

Blender 5.3.1 (Cycles på processorn, två trådar) och `uv`. Python: numpy, för marken även pillow, scipy och shapely. `git lfs pull` behövs, för `.bin`, `.png` och många `.ktx2` ligger i LFS.

```sh
uv run --no-project --with numpy --with pillow --with scipy --with shapely python scripts/maren/mark.py   # en gång, 6 s
uv run --no-project --with numpy python -B scripts/tally/fronts.py across_kiln      # trianglar och regelbrott, 1 s
uv run scripts/tally/ground.py across_kiln                                          # om hus eller väggar byts
bash scripts/maren/allt.sh a terraces noon "kiln" draft                             # packa och rita, omkring 1,5 min
uv run --no-project --with numpy python -B scripts/maren/spegel.py across_kiln      # Rustprovens regler på packen
```

**Inget i `scripts/maren` läser utanför repot.** Texturerna till ritaren (åtta PNG under 1 MB) ligger i `indata/tex`. `mark.py` och `spegel.py` är körda på sin nya plats, spegeln på `across_kiln` utan anmärkning i de sista raderna. `allt.sh` och `look.py` är flyttade men **inte körda därifrån**. `spegel.py` har bara gissade gränser för de sju nya filerna.

## 5. Fällor

1. En Blenderbild visar inte allt: gatsten når 5,5 till 9 m från gatans kant (`scripts/gator/mask.py`), och jorden ligger 3,5 cm under gatan.
2. Rita den klättrande staden först. Där faller marken upp till 0,9 m längs en vägg.
3. Sök i `scripts/tally` och `features/implemented/vertikalitet` innan du hittar på något. Sju av mina tolv första idéer fanns redan.
4. Slå upp vem som bor i huset (`assets/world/homes.json`, `lore/characters`). Inget hus lovar ett yrke som ingen där har.
5. Checka in `.bin` och `.ktx2` först vid leverans, för varje version laddas upp till LFS.
6. Fältsten blir gulare och mörkare i spelet än i Blender. Döm toner på bilder ur spelet.
7. Hus med front på två väggar heter `omb_i0358/3` för den andra väggen.
8. Ändrar två grenar samma tal i ett prov lika mycket säger git ingenting. Skriv talet i leveransen.
9. I `arm()` i `fronts.py` är `across` ett lokalt namn. Därför heter modulen `opposite`.

Senaste SHA på `vertical/t10-mittemot-55`: `19841097d29baa332f13ca8715f261bf1d7b4db6`
