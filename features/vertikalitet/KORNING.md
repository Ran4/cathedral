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
