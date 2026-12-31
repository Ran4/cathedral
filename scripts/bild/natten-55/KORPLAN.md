# Natten med bygge 55 på Rasmus dator

Natten till 2027-01-01, från 01:00 till senast 08:25. Planen är skriven för en tråd på datorn som följer den rad för rad. Den som skrev planen kan inte se datorn, och dömer bilderna och siffrorna i molnet efteråt.

**Provat:** skripten har gått i molnet med ett låtsasspel, genom det riktiga `spel.sh`: kontroll, bygge, prov, mätning, bilder, avbrott när musen rörs, STOPP, fortsättning och leverans. **Inte provat:** det riktiga bygget, det riktiga spelet, tjänstens kö och tiderna. Tiderna är räknade.

## Gäller hela natten

- Allt tungt går genom byggtjänsten. Kör aldrig spelet, `cargo` eller `natt.py` direkt. Undantaget är de rader nedan som du själv ska skriva i terminalen.
- **Rör aldrig** Rasmus sparningar, `config.ron`, `.env` eller ospårade filer. Byt aldrig gren i huvudmappen. Radera inget, inte ens nattens egna mappar.
- Jobben vaktar själva. De väntar tills ingen har rört mus eller tangentbord på tio minuter, inget annat spel går, andra program tar under fyra kärnor och grafikkortet är ledigt. Kommer någon stängs spelet inom en halv minut, och jobbet väntar på att det blir lugnt igen. Du behöver inte passa på det.
- **Vill Rasmus eller en annan session ha datorn:** `touch scripts/bild/natten-55/STOPP`. Då stängs det som går, och allt som väntar. Ta bort filen och skicka stegen igen under ett nytt namn för att fortsätta.
- Inget färdigt görs om. Ett steg som skickas igen fortsätter där det slutade.
- **Saknas något, eller svarar något inte som det står här:** skriv exakt vad, och stanna. Gå inte runt det.

`PLAN` nedan är den SHA du fick med uppdraget. Alla rader körs i din egen kopia av repot.

## Tider

| När | Steg | Tid |
|---|---|---:|
| 01:00 | 0. Hämta, kontrollera | 5 min |
| 01:05 | 1. Bygg 55 och 54 | 15 min |
| 01:20 | 2. `prova.sh` | 5 min |
| 01:25 | 3. Fartmätningen, fyra varv om 54 min | 3 h 40 min |
| 04:45 | 4. Bilder, rad 1–27 (531 st) | 1 h 25 min |
| 06:10 | 5. Stadsportarnas valv, åtta varv | 42 min |
| 06:50 | 6. Bilder, rad 28–33 (42 st) | 38 min |
| 07:30 | klart, 55 min till godo | |
| 08:25 | jobben stänger sig själva | |

**Räcker natten inte stryks det här, i ordning.** Jobben gör det själva, du väljer inget.

| Blir datorn ledig efter | stryks |
|---|---|
| 01:55 | 6. Diset på morgonen, eftermiddagen och kvällen i den platta staden |
| 02:35 | 5. Stadsportarnas valv (så många varv som hinns) |
| 02:55 | fjärde varvet i mätningen |
| 03:45 | tredje varvet |
| 04:35 | andra varvet |
| 05:25 | hela mätningen. Bygget, `prova.sh` och bilderna görs ändå |

Inget varv börjar efter 05:45, så att bilderna hinns. Är siffrorna osäkra med färre varv står det så i tabellen, och då mäts resten nästa natt.

## Steg 0. Hämta och kontrollera, 01:00

1. Hämta. Bara de filer som saknas laddas ner, omkring 65 MB:
   ```sh
   git fetch origin develop claude/project-thread-lpwqsx claude/project-thread-3ckfl1
   git lfs fetch origin 2d6f6d98 3b9ddc7910e78fe47c2b79a66151dfe13a161233
   ```
2. En egen gren för nattens bilder. Den slås aldrig ihop med något. Går den inte att pusha: säg till, men gå vidare, för allt ligger också kvar på datorn.
   ```sh
   git checkout -b claude/natten-55-bilder origin/develop
   git checkout PLAN -- scripts/bild
   git commit -m "Start the night of build 55"
   git push -u origin claude/natten-55-bilder
   ```
3. Är datorn ledig?
   ```sh
   bash scripts/bild/natten-55/skicka.sh a koll
   ```
   Läs utskriften efter en minut (skriptet säger var den ligger). Den ska säga `skärmens räknare: svarar`, `tjänstens tak: 1600000 100000` och `LEDIG`.
   - **`INTE LEDIG`:** gå vidare ändå, för jobben väntar själva. Skriv till samordnaren vad som är i vägen. Är det en annan session, till exempel i `gulbrun`: rör den inte.
   - **`det går inte att se om någon sitter vid datorn`:** stanna och säg till. Skicka inget mer.
   - **Jobbet startar inte alls:** `journalctl -u cathedral-alibi-build.service -n 5 -o cat`, och säg till. Kör det inte direkt i stället.
4. Medan bygget går, utan att starta något: Stone Gates 0,34 ms ur loggarna från natten då 53 mättes.
   ```sh
   mkdir -p scripts/bild/natten-55/ut
   python3 -I -B scripts/bild/natten-55/las.py stenporten \
     /home/ran/tmp/cathedralbevy/underlag/evidence/integr/bevis/measure-n53b-1-platser > scripts/bild/natten-55/ut/siffror-stenporten.md
   ```
   Finns inte mappen: `ls -d /home/ran/tmp/cathedralbevy/underlag/evidence/integr/bevis/measure*53*`, och ta den med `spel-53-1`, `spel-52-1` och `spel-utanportar-1` i. Frågan: skiljer `52 minus utanportar` lika mycket som `53 minus utanportar`? De två har samma gamla portar, så då är 0,34 inte portens kostnad. **Är svaret tydligt, lämna `portar` utanför steg 1–6.**

## Steg 1–6. Skicka allt på en gång, omkring 01:05

```sh
bash scripts/bild/natten-55/skicka.sh a bygg prova fart bilder portar bilder2
```

Tjänsten tar dem i rätt ordning: bygget, `prova.sh` när bygget är klart, mätningen helt ensam, sedan bilderna, portarna och resten av bilderna. Skicka inget annat till tjänsten under natten.

**Se efter vid de här tiderna** (`tail` på utskriften, räkna från när bygget började):

| Efter | Utskrift | Ska stå | Annars |
|---|---|---|---|
| 15 min | `n55-a-1-bygg` | `KLART 55`, `KLART 54`, `kod=0` | Skicka felet till samordnaren. `pekare till LFS`: gör 0.1 igen, sedan `skicka.sh b bygg prova fart bilder portar bilder2` |
| 20 min | `game-n55-a-2-prova` | `ROKPROV=grönt` | Skicka utskriften. Låt resten gå: siffror och bilder behövs ändå |
| 30 min | `measure-n55-a-3-fart` | `KLAR varv 1 55: … bildruta 7–9 ms` | Över 100 ms stannar jobbet själv: skärmen är troligen släckt. Säg till, ändra inga inställningar |
| 75 min | samma | `SKREV …/siffror-fart.md. 0 rader med för få lugna fönster` | Fler än tio rader: något annat går på datorn, och `ut/andra.tsv` säger vad. `LAS.PY FÖLL`: skicka felet, mätningen går vidare |
| sedan varje timme | den som går | `KLAR` | `FÖLL`: skicka de tolv raderna under. Jobbet går vidare med nästa körning av sig självt |

`AVBRUTET: någon kom till datorn` är som det ska när någon sitter där. Kommer det fler än tre gånger på en timme utan att någon gör det: säg till, för då är det räknaren som har fel.

Slutar ett jobb med kod 75 är det natten eller datorn som inte räckte till, inte ett fel. Skicka det steget igen under namnet `b` om det finns tid.

## Lämna efter hand

Efter varje klart varv, efter steg 4, och sist. Då finns det mesta i molnet även om natten avbryts.

```sh
uv run --no-project --with pillow python scripts/bild/natten-55/leverera.py   # eller python3, om ffmpeg finns
git add scripts/bild/natten-55/ut && git commit -m "Pictures and numbers of build 55" && git push
```

**Vad som hamnar var:**

| Vad | På datorn, `/home/ran/tmp/cathedralbevy/natt55/ut/` | På grenen, `scripts/bild/natten-55/ut/` |
|---|---|---|
| Bilder | `bilder/<körning>/logs/session_*/screenshots/*.png` | `bilder/<körning>/<namn>.jpg`, 1280 breda, omkring 85 MB i LFS |
| Mätningens siffror | `siffror-fart.md`, `siffror-portar.md` | samma, och `siffror-stenporten.md` |
| Mätningens loggar | `fart/spel-NAMN-VARV/`, `portar/…` | `matt-fart-N.tar.gz`, `matt-portar-N.tar.gz` |
| `prova.sh` | `prova.log` | samma |
| Vad andra program tog | `andra.tsv` | samma |

PNG-filerna stannar på datorn. Behövs en i full storlek ber granskaren om den.

## Senast 08:30

1. Kör leveransen en sista gång.
2. Säg till samordnaren, med SHA: vad som blev klart, vad som ströks, `FÖLL`-rader, och `Median av alla platser` ur `siffror-fart.md`. Döm inte bilderna, det görs i molnet.
3. Säg hur stora mapparna blev: `du -sh /home/ran/tmp/cathedralbevy/natt55/*`. Radera inget. Rasmus bestämmer när de kan gå.

## Vad som mäts

Ett varv är nio körningar i release, 1920x1080, med 1 000 extra invånare, i den klättrande staden från klockan 12. Vartannat varv går baklänges. Allt går i samma jobb, och inget annat i tjänsten samtidigt. Kamerorna (27) står i `matkameror.tsv`, raderna i `matning.tsv`.

| Körning | Vad den är | Ger |
|---|---|---|
| `55` | bygget som det är | |
| `54` | develop, `2d6f6d98` | hela bildrutan mot 54 |
| `utan-a`, `utan-b` | varannan sträcka vid murens fot borta | varje plats, gräns 0,2 ms |
| `utan-c` | de sju fronterna mitt emot borta | varje front, gräns 0,2 ms |
| `med-arenden`, `utan-arenden` | samma manus med tre kameror, den andra med `CATHEDRAL_NO_VISITS=1` | ärendena i The Cut, gräns 0,3 ms. `med-arenden` kom till efter de två första varven (2026-12-31), så ärendena mäts bara i varv 3 och 4 |
| `utan-fronter` | alla fronter borta, 816 meshar färre | vad 100 meshar kostar |
| `utan-mer` | lyktor, Maren's Green, garvarna, skinnarna, loftet och väster också borta, 984 färre | samma, en andra punkt |

- **Taket på meshar:** `siffror-fart.md` räknar ut bildrutan vid 4 000, 4 500 och 5 000 meshar från tre ställen. Det är räknat ur priset per mesh, inte mätt. Det som tas bort är också trianglar (1,3 och 1,7 miljoner), så priset gäller meshar av det slag vi bygger.
- **Inte mätta var för sig:** tio små sträckor mellan platserna. De finns med i hela bildrutan mot 54.
- Bara fönster där andra program tar under två kärnor räknas, och minst tre sådana per varv och kamera.
