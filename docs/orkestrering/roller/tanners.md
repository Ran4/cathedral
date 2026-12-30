# Rollen tanners · stadsmuren, stadsportarna, Draper's Reach, Tanners' Slip, Gaunt Passage och statyerna

2026-12-30 09:25 · **Allt mitt till bygge 54 är levererat. Inget nytt är påbörjat.** Kvar är att rätta om integrs svit eller bild hittar fel, och några vilande saker nedan.

## 1. Det här äger jag

| I repot | Vad |
|---|---|
| `scripts/wall/` | stadsmurens form: `wall_plan.py` (var muren står, med spelets regler), `wall_parts.py` (stenen), `wall_traits.py` (det egna draget på varje sida), `wall_build.py` (bitarna, nära och på håll), `wall_pack.py` (packaren) |
| `scripts/wall/indata/` | ritskript, prövare, kameralistor och strävpelarnas lägen |
| `assets/places/wall.bin`, `src/city/wall_stone.rs` | den packade muren, och koden som ritar den |
| `scripts/gates/` | River, Stone, Wool och Harne Gate: `parts.py` är verktygslådan, `afar.py` formen på håll, `packer.py` packaren |
| `assets/places/gates.bin`, `src/city/gates/works.rs` | de packade portarna, och koden som ritar dem |
| `scripts/drapers/`, `drapers.bin`, `src/city/drapers.rs` | sex klädeshallar och torkloftet. `drapers/pack.rs` läser också portarnas och murens filer |
| `scripts/tanners/`, `tanners.bin`, `src/city/tanners.rs` | Tanners' Slip |
| `scripts/gaunt/`, `gaunt.bin`, `src/city/gaunt.rs` | Gaunt Passage |
| `scripts/statyer/`, `statues.bin` | statyerna |
| `scripts/tally/`: `portway.py`, `warden.py` | mina gator i tallys verktyg: vägen från Harne Gate, och murarmästarens gata (`north_cross_2`) |

Specar: `features/vertikalitet/M13_stadsportarna.md`, `M14_stadsmuren.md`, `M8A_drapers_reach.md`, `M6B_tanners_alder.md`, `M3A_gaunt.md`.

## 2. Läget

- **Leveransen till 54:** `082c6deabc2bfa0773b699371d41eb4c08b9dce0` på `vertical/t10-murar-54`. Den är inte kompilerad, provkörd, sedd i spelet eller mätt av mig. Integr fortsätter med den på den gamla datorn.
- **Grenens spets:** `d1bf4ba4f2e3225972ae5f0feeddb3407fe0442a`. Den lägger bara till `scripts/wall/indata/`, som spelet inte läser.
- `wall.bin` sha256 `0fe39b3e…`, `gates.bin` `d2220f5c…`. Båda svarar mot skripten i grenen.

## 3. Kvar

1. **Fel ur sviten eller bilderna av 54.** Osäkrast är `batched_city_keeps_render_entity_count_bounded` (högst 4 000): muren lägger till omkring 460 nät.
2. **Bild dömer i spelet** efter `scripts/wall/indata/kameror-54-muren.tsv`. Det som fäller: himmel genom muren, kalk eller salt som lyser på natten, ett hopp mellan formerna, en lagning som ser klistrad ut.
3. **Lagningarnas ton.** Bild ville ha dem en tredjedel ljusare (leverans 1221). Filen rymmer inga färger över 4,0 och gråstenen ligger redan där, så enstaka ljusa stenar är inmurade i stället. Spelet har en annan bild av gråstenen än Blender: döm där först.
4. **Muren närmast valvet i Stone Gate** var för mörk på håll i 53 (1181). Jag tror att 54 löser det, men har inte sett det.
5. **Vilar:** porten vid Reed Postern har bara fått murens sten på tornet. Själva porten är inte ombyggd.
6. **Aldrig besvarat av orkestratorn:** ska lyktorna i Tanners' Slip släckas klockan 21 som de andra? Får huset `omb_f0371` bli Hamel Stotts kalkbod?

**Godkänt av orkestratorn (1214 med svar) och bild (1221), ändra inte utan att fråga:**
- tre spjutspetsar i muren vid milisens tavlor. De är bara form: inget att ta, ingen regel
- bröstvärnet uppe på gången stoppar ingen
- Reed Posterns torn har murens sten och inget eget
- inga bikupor på muren, för tally har bina

**Det som bygge 55 vilar på (murens fot, bellstand och wickmarket).** Längs muren räknas `u` i meter från hörnet i planen, och sidorna är numrerade 0 till 6 som i `wall_polygon_xz`:

| Vad | Var |
|---|---|
| Coswalds bräsch | sida 0, u 191 |
| päronträden, i fyra av wickmarkets sex täppor | sida 0, z 301 till 293, 277 till 269, 246 till 238 och 222 till 213 |
| milisens tavlor och spjuten | sida 1, u 262 |
| tak på stolpar över gången, 2,6 m mellan stolparna | hela sida 2 |
| den igenmurade bågen | sida 3, u 451,6 |
| gamla Stone House (`GAOL` 47, `WIDE` 15, `STOREY` 3,05, lovat att ligga fast) | sida 5, (−353,1; −44,7) till (−352,3; −29,7) |
| slät mur för wickmarkets stöttor | sida 6, x 143 till 184 |
| strävpelarna, 64 på insidan och 72 på utsidan | `scripts/wall/indata/muren-54-stravpelare.tsv` |

Murgången ligger 14,24 m över marken under muren. Det som stoppar en kropp går 48 cm utanför muren men precis i tornens yta.

## 4. Så gör man om det i molnet

Blender 5.3.1 (`blender` i PATH), `uv`, och Git LFS hämtat. Bilderna räknas på processorn, så grafikkort behövs inte. Kör från repots rot:

```sh
blender --background --threads 2 --python-exit-code 7 --python scripts/wall/wall_pack.py -- --rays 40   # 2–3 min
uv run --no-project --with numpy python scripts/wall/indata/prova_mur.py assets/places/wall.bin         # ska sluta med FEL 0
blender --background --threads 2 --python-exit-code 7 --python scripts/gates/packer.py                  # 1–2 min
uv run --no-project --with numpy python scripts/wall/indata/prova_portar.py assets/places/gates.bin river stone wool harne
scripts/wall/indata/rita.sh prov south_inner_wall -350,-38 "fangelset=-338,-31,68,13,64" 10 --wide 1200
scripts/wall/indata/rita-portar.sh stone prov "stad=323.5,95.5,-90,8,60" 10 --wide 1200
```

- **Bilderna** hamnar i `target/forhandsbilder/`. `rita.sh` målar själv de bilder av ek, sten, tegel och säck som behövs, första gången.
- **Prövat från den nya platsen:** båda prövarna, marken, kamerasökaren och målningen av sten och säck. **Inte prövat:** `rita.sh` och `rita-portar.sh` hela vägen till en bild, eftersom ritningar var stoppade när jag skrev det här.
- **`kamera.py SIDA U [ute]`** hittar fria platser att se muren från. Utan den hamnar kameran ofta inne i ett hus.
- **Sökvägar utanför repot:** inga i murens och portarnas skript. Folket i bilderna blir enkla stolpar, för deras former (33 MB) är inte med.
- **Drapers, Tanners, Gaunt och statyerna:** skripten ligger i repot, men jag har inte prövat dem utanför den gamla datorn.

## 5. Fällor

1. **Ett hörn bakom en utanpåliggande sten blir svart** och smetar ut över hela rutan. Ge `coursed` `clear=0.08`, eller `probes` en bit ut.
2. **Två ytor närmare varandra än 2 mm flimrar.** Filen avrundar till omkring 1 mm för en bit på 64 m.
3. **Rita formen för håll från samma kamera som den riktiga** och mät ljuset. Ögat lurade mig åt båda hållen.
4. **Staden hänger själv fönstren i porttornen,** 15 till 19 cm in. En slät vägg på håll döljer dem, så lämna hål.
5. **Muren är ihålig.** Där den slutar vid en port behövs en gavel.
6. **Det närmsta "Wall tower NN" måste heta så,** 24 stycken, med tornets mitt som plats. Två prov i `src/city/mod.rs` räknar dem.
7. **Höjderna räknas från murens linje,** inte från marken. I den klättrande staden lyfts varje fack för sig.
8. **`city.paving` tas alltid av gatorna** (`gator.rs`). Använd `tally::Stuff::flags` till egna hällar.
9. **Ändrar du `parts.py` eller `afar.py` påverkas både portarna och muren.** Packa om båda, eller visa att den ena är oförändrad.
10. **Sänk aldrig ett prov för att få grönt.** Taken 340 000 trianglar nära och 14 000 på håll är nästan fulla (337 365 och 13 546).
