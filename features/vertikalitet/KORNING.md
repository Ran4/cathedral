Status: 2026-12-19 · Körbar bildbas före första speländringen. Efterbilder, kritik och slutbedömning återstår.

# Från verklig promenad till jämförbart bildpar

Endast integratören skickar jobb från `/home/ran/src/rust/cathedralbevy` enligt `/home/ran/src/rust/cathedralbevy/CLAUDE.md` och
`/home/ran/src/rust/cathedralbevy/scripts/capped_verification/README.md`. Alla tester, Cargo och
även färdig spelbinär går via ordinarie `cathedral-alibi-build` med högst
40 % av en kärna. Kontrollera ledig revision, lås jobb, hjälpare och
indata med SHA-256, kontrollera även mellan stegen och efteråt. Nytt
jobbnamn varje gång. Inga ändringar på låsta underlag innan resultatet finns.

## Hitta rätt vy

`/home/ran/src/rust/cathedralbevy/features/vertikalitet/kameror.tsv` har en rad per **start**.
X, kropps-Y och Z i meter, yaw och pitch i grader. 0° ser mot −Z,
+90° mot −X, positiv pitch upp. +X norr, +Z väster. `mark` återgår
direkt från förflyttningens flygläge med `key Quote`. Kroppen sätts till
0,91, vilar normalt på 0,902 och ögat på 1,552. Vid övervåning och
tak gäller motsvarande golvhöjd plus dessa mått. Normalt synfält 70°
vertikalt, 1920 × 1080, ordinarie material, ljus, gränssnitt och trafik.
`steg_s` håller W i simulerade sekunder per del, negativa tal håller S.
Inget lägeshopp mellan suffixen _1, _2 och så vidare. Ett startläge på
ett tak eller avsats visar utsikt. Bara sammanhängande gång visar åtkomst.

| Serie | Bas och urval |
|---|---|
| day01 | Morgon, alla 22 platser, även vanliga H01–H06 och silhuett V01–V03. |
| noon01 | Hög dag, ljus i smala rum, P03/P04, kyrka och service. |
| narrow01 | H11–H13, P06–P08, G05–G09 och sneda siktprov. |
| focus01 | A12–A15, I10/I11, P11–P13, G13–G18, H15/H16, W12 och två höjdkontroller. |
| street01 | X01–X10 på tio vanliga gator, S03/S04 och Y06–Y08. |
| dusk01 | Lykttändning, regn 0,45, W08–W11 och flera återbesök. |
| night01 | Sen kväll i regn, främst kontroll av hur mycket som försvinner. |

Bilder och sidodata finns under `/tmp/cathedral-vertical-20261219-smRFIY/dev`, exempelvis
`/tmp/cathedral-vertical-20261219-smRFIY/dev/narrow01/logs/latest_session/screenshots/H11.png`.
Serien street01 finns i `/tmp/cathedral-vertical-20261219-smRFIY/dev/cathedral-vyer-street01-ZvBuyZHd`.
Där finns också faktisk körplan, logg, privat konfiguration och privata
sparpunkter. Spara alltid en ny körning vid omprov. Lämna andra körningar
och vanliga spelfiler orörda. Inga privata data, loggar eller bilder i Git.

## Tjänstejobb för efterbilder

Följande är innehåll **inne i** ett granskat och låst tjänstejobb efter
bygge med `cargo build --offline --locked --bin cathedralbevy`. Sätt
`revision` till godkänd full revision och `binary_sha` till kontrollsumman
från det bygget. `private` är en egen befintlig privat katalog under
`/tmp`. `before` är förekörningen. Vid ny bas utelämnas `--mot`.

```bash
v=/home/ran/src/rust/cathedralbevy/features/vertikalitet
before=/tmp/cathedral-vertical-20261219-smRFIY/dev/narrow01
CATHEDRAL_VIEW_ROOT="$private" bash "$v/privat.sh" "$revision" "$binary_sha" \
    narrow01 --mot "$before" --id H11 G05 G06
```

`/home/ran/src/rust/cathedralbevy/features/vertikalitet/privat.sh` skickar inga jobb. Det kräver
tjänstens cgroup och huvudrot, kontrollerar revision och binär före och
efter, skapar en ny privat katalog och skriver `VERTICAL_RUN`. Spelet
körs med `bwrap`, utan nät, med projektroten övertäckt, skrivskyddade
resurser, privat hem, logg, konfiguration och sparningar. Dold fönsteryta,
ingen ljudserver, TTS av, `CATHEDRAL_HEADLESS=1`, `CATHEDRAL_FAKE_BACKEND=1`,
`WINIT_X11_SCALE_FACTOR=1` och enbart `CATHEDRAL_DRIVE`. Låt det vänta
på aktörerna och två uppvärmningsbilder. Första bilden kan ta tiotals
sekunder. Kontrollera sedan hus, folk, ljus och de verkliga motiven.

Använd det vanliga unika jobbskriptet i
`/home/ran/src/rust/cathedralbevy/features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner/jobs` och skicka från huvudroten med projektets klient.
Frys även jämförelsens register och förebilder. Läs jobbets logg och
resultat, inklusive kvot 40000/100000 och burst 0.

```bash
uv --cache-dir /tmp/cathedral-uv-cache run --no-project --offline python -I -B \
  scripts/capped_verification/worker.py submit --run-name "$name" \
  --runner features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/evidence/m0_dev/owner/run_capped.py
```

## Urval och kontroll

I tjänstejobbet är `after` den nya privata katalogen från `VERTICAL_RUN`.
Verktyget `/home/ran/src/rust/cathedralbevy/features/vertikalitet/vyer.py` använder systemets Pillow
för bildkontroll. Utelämna `--id` för hela serien. Använd olika jobb för
att skapa underlag och för att sedan kontrollera det manuella urvalet.

```bash
view_tool() {
    uv --cache-dir "$private/uv" run --no-project --offline --no-python-downloads \
        --python /usr/bin/python3 python -I -B "$v/vyer.py" "$@"
}
view_tool plan narrow01 --id H11 G05 G06
view_tool urval narrow01 "$after" --id H11 G05 G06 > "$after/granskning.tsv"
# Efter visuell granskning och sparat urval i efterkatalogen
view_tool kontroll narrow01 "$after" --mot "$before" --id H11 G05 G06
```

Kopiera granskningsmallen till `urval.tsv` i den nya körningen. Behåll
filhashen. Sätt `ok` endast efter egen bildläsning. Märk t.ex. `skymd`,
`oladdad`, `felmotiv`, `mork`, `kontroll` eller `stopp` med orsak.
Underkänn även ett upprepat utsnitt där endast namn eller trafik skiljer.
En rörelse kan vara mätbar även om motivet är skymt.

Kontrollen läser körlogg, full revision, väder, dygnstakt, bildformat,
bildhash, manuellt beslut och tillgänglig position. Dubblettprovet gäller
exakt lika centrala utsnitt. Saknad eller ändrad bild kräver ny granskning.
`spara=0` ger endast kamerakommando. Vid `spara=1` läses en stilla sparpunkt
direkt efter bilden, högst 3 simsekunder senare, med fler än en aktör.
Jämför position inom 0,75 m, Y inom 0,15 m, vinkel inom 0,1° och samma
flygläge. Flagga rörelse under 0,10 m, mer än tio spelminuters skillnad
eller väta som skiljer mer än 0,10. `--mot` lägger vid delurval in väntan
från förra bildens simtid. Mät alltid verkligt utfall. Vid annan position,
t.ex. löst stopp, redovisa gångresultatet separat och ta ett nytt matchat
bildpar. Granska utifrån ljuset nära skymning även inom toleranserna.

Avslut 0 betyder att inga flaggor återstår, 1 att rapporten innehåller
flaggade rader, 2 att jämförelsen inte gick att utföra. Behåll även
negativa observationer. Fyra slutstråk har eget register utanför Git.
Endast slutgranskaren använder `survey01` med sitt separata `--register`.

## Omfång och jämförelsens gränser

M0, spelkod `d0678bf`, binär
`e09dfb1ec60ae1331b02a74c72de03d14f5a005a12c85708a0c298da7dc2bc5e`.
Sju vanliga serier med 193 startlägen. Ingen uppvärmning eller repris i
räkningen. De fyra separata slutsträckorna räknas heller inte här.

| Serie | Avlästa | Användbara bilder | Sparad kropp |
|---|---:|---:|---:|
| day01 | 89 | 77 | 40 |
| noon01 | 53 | 44 | 29 |
| narrow01 | 36 | 32 | 36 |
| focus01 | 48 | 39 | 48 |
| street01 | 58 | 55 | 58 |
| dusk01 | 24 | 17 | 24 |
| night01 | 12 | 0 | 3 |
| Totalt | 320 | 264 | 238 |

14 skymda, 9 felmotiv, 10 särskilda kontrollbilder, 18 för mörka,
5 stopp. En sparad kropp innebär inte att bilden är användbar. P02,
I01 och S02 har bara kamerakommando i M0. Komplettera dem med
en ny bild från samma start med `spara=1`. Utelämna P06_2
mot muren. Om trafik blockerar sikt eller ett stopp har lösts, upprepa
målpunkten separat och behåll det ursprungliga gångförloppet.
H11, G05 och G06 har dessutom upprepats som delmängd, fem bildpar.
Bildkritik ska skilja på samma vy, samma rörelse och samma ärende.

Vid oberoende granskning väljs jämförelsen i förväg. Slumpa A/B per
sträcka och behåll ordningen under hela gången. Maskera samma del av
gränssnittet på båda, ta bort stämplar och håll facit utanför
bildkatalogen. Granskaren antecknar styrka, försämring, tveksamhet och
vilket steg bedömningen gäller före avkodning. Bevara original i privat
bevisyta. Ta nya bilder efter korrigering.

## Kostnad och synliga byten

M0 `vertikalitet-20261219-09-bildtid` i
`/tmp/cathedral-vertical-20261219-smRFIY/dev/perf01` använder `CATHEDRAL_PERF=plain` i samma privata
morgonspel efter två uppvärmningsbilder. Behåll 40 %-taket.
Gör två varv i följd i nedanstående ordning med `tp` till kropps-Y 0,91,
`key Quote` och `sleep-sim 3` före varje mätning, `sleep-sim 2` efter.
Stå still i 15 s verklig tid eller håll W i angiven simtid, kör inga
bildtagningar under mätningen. Vinklar i grader. Lämna första och sista
sekunden utanför varje mätfönster. Använd tiderna i körloggen och
`perf_frames.jsonl`. Redovisa start och första dyra bilden separat.

| X / Z, yaw / pitch | Prov | M0 p50 ms båda varv | M0 p95 ms båda varv |
|---|---|---|---|
| 266 / −251,4, 80 / 4 | H01 still | 13,81 / 12,86 | 86,87 / 99,64 |
| 0 / 95, 180 / 2 | L07 gå 12,5 s | 13,67 / 12,29 | 88,88 / 86,34 |
| −21 / 276, 0 / 6 | W01 still | 83,84 / 11,51 | 109,44 / 86,27 |
| −213,5 / 199, 0 / 4 | U07 gå 11,2 s | 11,85 / 11,18 | 87,53 / 83,40 |

Räkna dessutom p99, max, antal och andel över 100 ms. W01 hade 31 av
201 följt av 0 av 369 över 100 ms i samma binär. Dra inga slutsatser
om små skillnader från ett enda varv under strypning. Vid försämring
upprepa båda versionerna. Isolera berörda material, trianglar, solider,
ljus, skuggor och batcher. Håll `batched_city_keeps_render_entity_count_bounded`
under 4 000 och redovisa även förändring inom gränsen.

* Följ W12 i ögonhöjd från (−21 / 332,50) och tillbaka mot samma stånd.
  Jämför stegen 1 och 7, 2 och 6, 3 och 5 efter positionskontroll. Skilj
  folk, flaggor och rörelse från plötsliga ändringar i tak, stöd eller skugga.
* Gå snett in och ut över synlighetsgränser för glas och rum, stånd
  (60–85 m) och kvarter. Mät mot respektive 128 m-rutas verkliga gräns
  vid detaljbyte 330–390 och 430–490 m. Håll kvar bärande silhuett.
  Pröva snabba vändningar på nära håll, samma blick från övre avsats
  och V01–V03 som komplement. Vid synligt hopp, fånga tätare prov runt
  exakt läge i båda riktningarna. En översiktsbild ensam testar inte bytet.
