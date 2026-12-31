# Natten med bygge 56 på Rasmus dator

**Ska inte köras förrän 55 är klart:** dess bilder och mätning först, och 55 i develop. Natten till 2027-01-01 är vikt för resten av 55.

En plan i stället för sex. Den ersätter `scripts/bild/natten-tyg/KORPLAN.md`, `scripts/afar/MATPLAN.md`, körningarna i `korningar-bildsprak.tsv` och `nacke-nara.tsv`, listan "att titta på" i `features/portarna_pa_natten.md` och kamerorna i `M5C_cut_till_wickmarket.md`. Raderna är hämtade därifrån, och vad som ska synas i tygets, stilarnas och katedralens bilder står kvar i deras egna filer.

**Vad 56 är:** 55 och, ovanpå det, portarna på natten med den nya bakningen, gatan från The Cut till Wickmarket, dimma och regn i Målad kalk och Blyglas, ljus genom tunt tyg och katedralen grövre på håll.

**Räknat och provkört i molnet 2026-12-31, på `464a86e5`:** hela sviten grön (3 696 vardagsprov, 43 långsamma), sex dygn i simulatorn utan fel, gatstenen oförändrad. Inga hinder är ändrade sedan bakningen i `5072a334`. 3 934 meshar (55 har 3 924, taket är 5 000), och 2 841 348 trianglar från Wickmarket (55 har 3 228 386, taket är 3 230 000). **Sparningar från 55 går inte att ladda,** i någon av städerna.

**Provat i molnet:** mätningen, bilderna, tabellen och leveransen med ett låtsasspel och riktiga loggar från 55, och vakten mot en låtsasskärm. **Inte provat:** det riktiga spelet, tjänsten och tiderna, som är räknade. Skripten är de från natten med 55, med alla rättningar som gjordes på datorn 2026-12-31 (`ebc8bfc6`).

## Gäller hela natten

- Allt tungt går genom byggtjänsten. Kör aldrig spelet, `cargo` eller `natt.py` direkt.
- **Rör aldrig** Rasmus sparningar, `config.ron`, `.env` eller ospårade filer. Byt aldrig gren i huvudmappen. Radera inget, inte ens nattens egna mappar.
- Jobben vaktar själva: de väntar tills ingen har rört datorn på tio minuter och inget tungt går, och stänger spelet om någon kommer. Ett program som håller skärmen vaken räknas inte som en människa.
- **Vill någon ha datorn:** `touch scripts/bild/natten-56/STOPP`. Ta bort filen och skicka stegen igen under ett nytt namn för att fortsätta. Inget färdigt görs om.
- **Saknas något, eller svarar något inte som det står här:** skriv exakt vad, och stanna. Gå inte runt det.

`PLAN` nedan är den SHA du fick med uppdraget. Alla rader körs i din egen kopia av repot.

## Tider

| När | Steg | Tid |
|---|---|---:|
| 01:00 | 0. Hämta, kontrollera | 5 min |
| 01:05 | 1. Bygg 56 och 55 | 15 min |
| 01:20 | 2. `prova.sh` | 5 min |
| 01:25 | 3. Fartmätningen, åtta varv om 20 min | 2 h 41 min |
| 04:10 | 4. Bilder, rad 1–43 (482 st) | 1 h 54 min |
| 06:05 | 5. Bilder, rad 44–57 (114 st, tyget i regn, mulet och den platta staden) | 37 min |
| 06:40 | klart, 1 h 45 min till godo | |
| 08:25 | jobben stänger sig själva | |

**`portar`** (stadsportarnas valv, 42 min) tas sist, och bara om natten med 55 inte gav ett tydligt svar om Stone Gates 0,34 ms.

**Räcker natten inte** stryker jobben själva, i ordning: `portar`, steg 5, och sedan varv av mätningen. Inget varv börjar efter 06:05, så att steg 4 hinns. Blir datorn ledig före 02:50 hinns allt i steg 1–5.

## Steg 0. Hämta och kontrollera

1. Hämta. Bara det som saknas laddas ner:
   ```sh
   git fetch origin develop claude/project-thread-1pt3pg claude/project-thread-lpwqsx
   git lfs fetch origin 07245f0a0ef1368ad4a5ccdedc726c8a86fef5c8 3b9ddc7910e78fe47c2b79a66151dfe13a161233
   ```
2. En egen gren för nattens bilder. Den slås aldrig ihop med något:
   ```sh
   git checkout -b claude/natten-56-bilder origin/develop
   git checkout PLAN -- scripts/bild
   git commit -m "Start the night of build 56"
   git push -u origin claude/natten-56-bilder
   ```
3. Är datorn ledig? `bash scripts/bild/natten-56/skicka.sh a koll`, och läs utskriften efter en minut. Den ska säga `skärmens räknare: svarar`, `tjänstens tak: 1600000 100000` och `LEDIG`.
   - **`INTE LEDIG`:** gå vidare ändå, för jobben väntar själva. Skriv till samordnaren vad som är i vägen.
   - **`det går inte att se om någon sitter vid datorn`:** stanna och säg till.
   - **Jobbet startar inte alls:** `journalctl -u cathedral-alibi-build.service -n 5 -o cat`, och säg till.

## Steg 1–5. Skicka allt på en gång

```sh
bash scripts/bild/natten-56/skicka.sh a bygg prova fart bilder bilder2        # och portar sist, om det behövs
```

| Efter | Utskrift | Ska stå | Annars |
|---|---|---|---|
| 15 min | `n56-a-1-bygg` | `KLART 56`, `KLART 55`, `kod=0` | Skicka felet. `pekare till LFS`: gör 0.1 igen, sedan stegen under namnet `b` |
| 20 min | `game-n56-a-2-prova` | `ROKPROV=grönt` | Skicka utskriften. Låt resten gå |
| 30 min | `measure-n56-a-3-fart` | `KLAR varv 1 56: … bildruta 5–9 ms` | Över 100 ms stannar jobbet själv: skärmen är troligen släckt. Säg till |
| 50 min | samma | `SKREV …/siffror-fart.md. 0 rader med för få lugna fönster` | Fler än fem: något annat går på datorn, `ut/andra.tsv` säger vad |
| sedan varje timme | den som går | `KLAR` | `FÖLL`: skicka raderna under. Jobbet går vidare med nästa körning |

`AVBRUTET: någon kom till datorn` är som det ska när någon sitter där. Ett mätvarv som bryts görs klart (`KLAR SEDAN FÖRUT`) om det började för mindre än en timme sedan, annars om från början. `NATT_FORTSATT=0000` före `skicka.sh` gör alltid om. Slutar ett jobb med kod 75 räckte natten eller datorn inte till: skicka steget igen under namnet `b` om det finns tid.

## Lämna efter hand

Efter mätningen, efter steg 4 och sist:

```sh
uv run --no-project --with pillow python scripts/bild/natten-56/leverera.py   # eller python3, om ffmpeg finns
git add scripts/bild/natten-56/ut && git commit -m "Pictures and numbers of build 56" && git push
```

Bilderna blir JPEG i `ut/bilder/<körning>/`, med körningens loggar bredvid. Originalen ligger kvar i `/home/ran/tmp/cathedralbevy/natt56`. Säg till samordnaren, med SHA: vad som blev klart, vad som ströks, `FÖLL`-rader, `Median av alla platser`, och `du -sh /home/ran/tmp/cathedralbevy/natt56/*`. Döm inte bilderna, och radera inget.

## Vad som mäts

Ett varv är fem körningar i release, 1920x1080, med 1 000 extra invånare, i den klättrande staden från klockan 12. Vartannat varv går baklänges. Åtta varv, för fyra räckte inte för skillnader omkring 0,2 ms (taken i 54).

| Körning | Vad den är | Gräns |
|---|---|---|
| `56` mot `55` | hela bildrutan på 20 ställen: portarnas valv, Wickmarket, The Cut, tavlan, över staden, och de ställen där 55 kostade mest i sitt första varv | 0,2 ms per ställe |
| `56` mot `utan-tyg` | `CATHEDRAL_NO_SHEER=1` i samma program, på fem ställen. `under-cut` och `under-wick` är rakt under dukarna och är värst | 0,2 ms |
| `56` mot `fin-kyrka` | `CATHEDRAL_FINE_EVERYWHERE=3`: katedralen fint huggen på alla håll, som i 55. Väntat 0,24 ms snabbare på Wickmarket, i The Cut, `vaster` och `hojden`, och noll på `himlen` och `gradine` (`scripts/afar/MATPLAN.md`) | aldrig långsammare |
| `glesa-vaggar` mot `56` | `CATHEDRAL_FAR_WALLS=1`: husens väggar utan rinnmärken bortom 190 m. Är aldrig mätt | slås på om den ger minst 0,1 ms |
| starten | tiden tills staden syns, i varje körning. Tyget har egna program på grafikkortet, och kyrkan huggs två gånger | högst 0,1 s längre |
| `stil-fart-*` | de fyra raderna i steg 4: de tre stilarna på sex ställen i två storlekar. Läses med `perf_places.py --passes` | ingen, passet är aldrig mätt |

## Vad som ska synas

| Bilder | Ska synas | Fel är |
|---|---|---|
| `portar-natt-*` | gallret mot natthimlen, från gatan och utifrån. Två soldater innanför bladen i Stone Gate (`stone-soldaterna`) | att gallret försvinner i mörkret, eller att någon står i ett blad |
| `portar-rop-*` | `1` nere, med raden om att ropa. `2` halvvägs. `3` uppe. `4` till fots på gatan innanför. `5` och `6` på väg ner, `7` nere | att `4` är tagen utanför gallret, att det inte går upp, eller att det står kvar uppe |
| `portar-dag-klattrande` | valven öppna, gallren uppe. `harne-flimmer-0` till `-5` är sex steg om 15 cm | att de dubbla stängerna i Harne Gates spets byter mönster från steg till steg |
| `portar-dag-nere-*`, `portar-dag-halv-*` | gallret nere och halvvägs i dagsljus. `harne-gluggen`: fönsterkarmen går fri | galler genom karmen eller kragstenarna |
| `*-byte-nara` mot `*-byte-hall` | samma port på var sida om bytet till den enkla formen, uppe och nere | himmel i en springa ovanför bågen, eller ett galler som försvinner |
| `portar-kvall-klattrande` | gatan klockan 19:42, och fjorton bilder när klockan slår 21 (`wool-21-*`) | att gallret inte rör sig. Loggen ska ha `[gates] the grate of the Wool Gate goes down` |
| `gatan-dag-*`, `kvall-nyckeln-*`, `kvall-tavlan` | tavlan går att läsa rättvänd, nyckeln hänger på sin krok, järnen hos ugnen | spegelvänd text |
| `tyg-*` | tabellen i `scripts/bild/natten-tyg/KORPLAN.md` | samma |
| `stil-*` | checklistan sist i `features/bildsprak_malad_kalk_och_blyglas.md`. Dimma och regn är samordnarens val (`2cc0897d`) och går att ta bort för sig | samma |
| `kyrkan-*-grov` mot `-fin` | samma bild. Listan står i `scripts/afar/MATPLAN.md` | att krönen, rosen, blindbågarna eller helgonen skiljer sig |
| `nacke-nara` | ingen ljus kant eller springa där halsen går ner i kragen | samma |
| `alltid-dag-*` | de 18 ställena som i 55. Bara tyget ska ha ändrats | allt annat |

**Det här går inte att ta med:** Lantern Road-vagnen som kommer sent till Stone Gate (den blir aldrig sen av sig själv), ett byte av stil medan man går, ljudet av gallren, och om det syns ett ryck när katedralen byter form på vägen upp från Wickmarket. Prova dem för hand någon gång.
