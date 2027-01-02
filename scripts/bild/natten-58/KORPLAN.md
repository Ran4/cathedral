# En natt för bygge 56, 57 och 58 på Rasmus dator

**Börja inte förrän 55:s egen natt är klar:** varje jobb för 55 slut, och dess bilder och mätning pushade. 55 behöver inte vara i develop. Det kan alltså bli samma natt. **Ersätter** `natten-56/KORPLAN.md` och `natten-57/KORPLAN.md`, som inte ska köras.

**Vad 58 är:** 55 och, ovanpå det:

- **56:** portarna på natten, gatan från The Cut till Wickmarket, dimma och regn i Målad kalk och Blyglas, ljus genom tunt tyg, katedralen grövre på håll
- **57:** 153 fronter på de sista släta gatorna i sexton nya filer, småfelen ur `TODO.md`, lyktorna i Tanners' Slip som släcks klockan 21
- **58:** Reed Postern som en port som går att öppna (`features/implemented/reed_postern.md`), och den platta stadens luckor i gångvägarna

58 har alltså 56 och 57 i sig. Ett bygge, en `prova.sh`, en mätning mot 55 och bilder av alla tre. De får gå in i develop tillsammans, som 58. Ska bara 56 eller 57 in har just det bygget inte fått någon egen `prova.sh`.

**Räknat i molnet 2026-12-31, av tråden för Reed Postern:** hela sviten grön (3 719 vardagsprov, 43 långsamma). Spelets 1 877 vardagsprov är körda efter att portens bågar tätades (`ae17abf1`). Resten är körda strax före (`f794035a`): bara formen, två skript, två provfiler och ett dokument skiljer. **Sparningar:** de från 55 går inte att ladda i någon av städerna. De från den platta staden i 57 går inte heller.

**Provat i molnet:** skripten med ett låtsasspel (bygget, hela ordningen, avbrott, släckt skärm, sen start, leveransen, ett grafikkort som inte svarar eller försvinner mitt i natten, och att mätningen pekar ut rätt bygge när ett ställe görs långsamt med flit), och varje kamera ritad ur 58:s riktiga former i båda städerna, utan ljus, dis och folk. Tre av tygets kameror är därför flyttade: två stod inne i ett hus, och en såg en duk som en front i 57 har ersatt. **Inte provat:** det riktiga spelet, tjänsten och tiderna. Tiderna är räknade ur körningarna av 55 på samma dator.

## Gäller hela natten

- Allt tungt går genom byggtjänsten. Kör aldrig spelet, `cargo` eller `natt.py` direkt.
- **Rör aldrig** Rasmus sparningar, `config.ron`, `.env` eller ospårade filer. Byt aldrig gren i huvudmappen. Radera inget, inte ens nattens egna mappar.
- Jobben vaktar själva: de väntar tills ingen har rört datorn på tio minuter och inget tungt går, och stänger spelet om någon kommer. Ett program som håller skärmen vaken räknas inte som en människa.
- **Vill någon ha datorn:** `touch scripts/bild/natten-58/STOPP`. Ta bort filen och skicka stegen igen under ett nytt namn för att fortsätta. Inget färdigt görs om.
- **Saknas något, eller svarar något inte som det står här:** skriv exakt vad, och stanna. Gå inte runt det.

`PLAN` nedan är den SHA du fick med uppdraget. Alla rader körs i din egen kopia av repot.

## Tider

| När | Vad | Tid |
|---|---|---:|
| 01:00 | 0. Hämta, kontrollera | 5 min |
| 01:05 | 1. `bygg`: 58. Bygget av 55 tas från dess egen natt | 10 min |
| 01:15 | 2. `prova` | 5 min |
| 01:20 | 3. `natten`: mätningen, fyra varv om 19 min | 1 h 15 min |
| 02:35 | bilder, del 1 (599 st): det som develop behöver | 48 min |
| 03:25 | varv 5–8, bara på ställen där fyra varv inte räckte | 0–75 min |
| | vilket bygge det kommer från, bara om något ställe är sämre än 55 | 0–65 min |
| | bilder, del 2 (183 st): tyget före och efter, stilarna i annat ljus, katedralen morgon och kväll, nacken | 32 min |
| | bilder, del 3 (34 st) och stilarnas fart: det som kan vänta | 25 min |
| | husens glesa väggar, fyra varv | 19 min |
| **04:45–07:05** | klart | |
| 08:25 | jobben stänger sig själva | |

**Räcker natten inte** stryker jobbet själv nerifrån, och räknar upp det sist (`HANN INTE`). Mätningen lämnar alltid plats för del 1. Blir datorn ledig före 05:55 hinns allt till och med del 1.

**Samma natt som resten av 55:** den är räknad till 04:50. Då är del 1 klar omkring 07:15, och resten tas en annan natt med `skicka.sh b natten`.

## Steg 0. Hämta och kontrollera

1. Är 55:s natt klar? Raderna ska inte skriva ut något. Skriver de `kvar` väntar ett jobb eller går: vänta tills det är slut, för bygget av 58 skulle störa mätningen, och grenbytet i punkt 3 tar bort skripten som jobben kör. Lämna sedan 55:s bilder och pusha dem innan du går vidare.
   ```sh
   git fetch origin develop claude/project-thread-unfvsd claude/project-thread-8vd5z6 claude/project-thread-1pt3pg
   H=/home/ran/src/rust/cathedralbevy
   for j in $H/features/implemented/2026-09-04_*/implementation/plan/evidence/m0_dev/owner/jobs/*n55-*.sh; do
     n=$(basename "$j" .sh); [ -e "$H/logs/capped_verification/claimed/$n/result.json" ] || echo "kvar: $n"
   done
   ```
2. Hämta bilderna och formerna. Bara det som saknas laddas ner, omkring 70 MB:
   ```sh
   git lfs fetch origin ae17abf12dc60c8240c923b4f171a95afd858481 07245f0a0ef1368ad4a5ccdedc726c8a86fef5c8 3b9ddc7910e78fe47c2b79a66151dfe13a161233
   ```
3. En egen gren för nattens bilder. Den slås aldrig ihop med något:
   ```sh
   git checkout -b claude/natten-58-bilder origin/develop
   git checkout PLAN -- scripts/bild
   git commit -m "Start the night of builds 56 to 58"
   git push -u origin claude/natten-58-bilder
   ```
4. Är datorn ledig? `bash scripts/bild/natten-58/skicka.sh a koll`, och läs utskriften efter en minut. Den ska säga `skärmens räknare: svarar`, `tjänstens tak: 1600000 100000` och `LEDIG`.
   - **`grafikkortet svarar inte`:** stanna och säg till. Spelet skulle rita på processorn, så inget steg startar förrän kortet svarar. Står det att drivrutinen har bytts måste datorn startas om, och det gör Rasmus.
   - **`INTE LEDIG` av något annat skäl:** gå vidare ändå, för jobben väntar själva. Skriv till samordnaren vad som är i vägen.
   - **`det går inte att se om någon sitter vid datorn`:** stanna och säg till.
   - **Jobbet startar inte alls:** `journalctl -u cathedral-alibi-build.service -n 5 -o cat`, och säg till.

## Steg 1–3. Skicka allt på en gång

```sh
bash scripts/bild/natten-58/skicka.sh a bygg prova natten
```

| Efter | Utskrift | Ska stå | Annars |
|---|---|---|---|
| 10 min | `n58-a-1-bygg` | `KLART 55`, `KLART 58`, `kod=0`. `55 … byggs om` är också bra, och tar 5 min till | Skicka felet. `pekare till LFS`: gör 0.2 igen, sedan stegen under namnet `b` |
| 15 min | `game-n58-a-2-prova` | `ROKPROV=grönt` | Skicka utskriften. Låt resten gå |
| 25 min | `measure-n58-a-3-natten` | `KLAR varv 1 58: … bildruta 5–9 ms` | Över 100 ms är skärmen troligen släckt. Jobbet tar bilderna och mäter sedan en gång till. Säg till |
| 40 min | samma | `SKREV …/siffror-fart.md. 0 rader med för få lugna fönster` | Fler än fem: något annat går på datorn, `ut/andra.tsv` säger vad |
| sedan varje timme | samma | `KLAR`, och `----` framför varje ny del | `FÖLL`: skicka raderna under. Jobbet går vidare med nästa körning |

`AVBRUTET: någon kom till datorn` är som det ska när någon sitter där. Ett mätvarv som bryts görs klart (`KLAR SEDAN FÖRUT`) om det började för mindre än en timme sedan, annars om från början. `NATT_FORTSATT=0000` före `skicka.sh` gör alltid om.

**`SLUTAR: grafikkortet svarar inte`, eller `SLUTAR: spelet ritar på llvmpipe`:** kortet försvann under natten, till exempel för att Ubuntu bytte drivrutin. Allt som redan är klart gäller. Säg till, och skicka inget förrän `nvidia-smi` svarar. Ta sedan om stegen som inte blev klara under namnet `b`.

Slutar `natten` med kod 75 av något annat skäl räckte tiden eller datorn inte till: skicka `natten` igen under namnet `b`, samma natt eller nästa. Den tar bara det som är kvar.

## Lämna efter hand

Efter de fyra första varven, efter del 1 och sist:

```sh
uv run --no-project --with pillow python scripts/bild/natten-58/leverera.py   # eller python3, om ffmpeg finns
git add scripts/bild/natten-58/ut && git commit -m "Pictures and numbers of build 58" && git push
```

Bilderna blir JPEG i `ut/bilder/<körning>/`, med körningens loggar bredvid, omkring 120 MB i allt. Originalen ligger kvar i `/home/ran/tmp/cathedralbevy/natt58`. Säg till samordnaren, med SHA: vad som blev klart, raderna `HANN INTE` och `FÖLL`, `Median av alla platser`, ställena som är `över`, och `du -sh /home/ran/tmp/cathedralbevy/natt58/*`. Döm inte bilderna, och radera inget.

## Vad som mäts, och hur det syns vilket bygge det kommer från

Release, 1920x1080, 1 000 extra invånare, den klättrande staden från klockan 12, vartannat varv baklänges. **Gränsen är 0,2 ms per ställe**, för hela bildrutan i 58 mot 55, på 37 ställen: 18 ur 56:s plan, 17 ur 57:s (ett i varje ny fil och en täckt bro) och 2 vid Reed Postern.

1. **Fyra varv.** Tabellen `siffror-fart.md` säger `under`, `över` eller `osäkert`, med felet inräknat. Kolumnen `Ur planen för` säger vems ställe det är.
2. **Är något osäkert** mäts just de ställena fyra varv till. Annars inte.
3. **Är något sämre än 55** byggs 56, och de sex värsta ställena mäts i sex varv med fem körningar. Annars inte. `siffror-vem.md` delar då skillnaden:

| Rad i tabellen | Vad som jämförs | Kommer av |
|---|---|---|
| allt | 58 mot 55 | |
| 56 | 56 mot 55 | bygge 56 |
| varav ljuset genom tyget | 58 mot 58 med `CATHEDRAL_NO_SHEER=1` | tyget i 56 |
| de nya fronterna | 58 mot 58 med `CATHEDRAL_NO_FRONTS=` de sexton filerna | gatorna i 57 |
| resten | det senare mot 56 | småfelen i 57 och Reed Postern. Ställets plats säger vilket |

**Starten** läses ur samma körningar: högst 0,1 s längre. **De glesa väggarna** (`CATHEDRAL_FAR_WALLS=1`, bortom 190 m) är aldrig mätta, och slås på om de ger minst 0,1 ms. **`stil-fart-*`** är de tre stilarna på sex ställen i två storlekar, utan gräns, och läses med `perf_places.py --passes`.

## Vad som ska synas

| Bilder | Ska synas | Fel är |
|---|---|---|
| **`reed-gatan`, `-ut`, `-ut-nara`** | valvet mot staden och den smala dörren mot floden. Öppen i `portar-dag-*`, stängd i `-nere-*` och `portar-natt-*`, halvvägs i `-halv-*`, i båda städerna | himmel eller mörka hål i stenen där valvbågarna börjar, eller en dörr som svävar |
| **`reed-gangen`, `-dorren`** | bågen rakt framifrån, tät hela vägen ner till sina första stenar (i `f794035a` var det hål där), hällarna med rännan efter hjulen, de tre linjerna efter floderna, vaktens lucka med galler. Bladet ligger mot väggen när det är öppet | att något sticker ut där man går, eller att det regnar i gången (`regn-klattrande`) |
| **`reed-byte-116`, `-124`, `-132`** | samma torn från floden. Tornet byter till sin enkla form vid 120 m och dörren vid 129 | att öppningen försvinner eller byter färg |
| **`fot-1` till `fot-4`** | till fots från gatan genom gången och ut, och hem igen | att `2` är innanför dörren, eller att `4` inte är på gatan |
| **`natt-1` till `natt-9`** | utifrån på natten: stängd med raden om att knacka, dörren på väg upp, öppen, gången till fots, dörren igen, och sist nej inifrån: "Nobody goes out before Dayspring." | att `6` är tagen utanför, eller att dörren står öppen i `8`. Loggen ska ha `[gates] the door of the Reed Postern opens` och `shuts` |
| **`reed-21-*`** | dörren går igen när klockan slår 21. Finns i `tyg-kvall-klattrande-fore`, i del 2 | att den inte rör sig, eller rycker |
| `wool-*`, `harne-*`, `stone-*`, `river-*`, `rop-*`, `wool-21-*` | portarna: tabellen i `../natten-56/KORPLAN.md` | samma |
| `nyckeln-*`, `tavlan` | samma tabell: tavlan rättvänd, nyckeln på sin krok | samma |
| `egna-klattrande`, `gata-*`, `folk-*`, `byte-*`, `rest-*`, `galleri-*`, `bron-*`, `lin` | de nya gatorna och småfelen: tabellerna i `../natten-57/KORPLAN.md`, och vad varje kamera visar i `../natten-57/kameror.tsv` | samma |
| `*-lyktor-fore` mot `-efter` | lyktorna i Tanners' Slip tio minuter före och efter klockan 21: släckta efteråt, men några fönster lyser | samma tabell |
| `cut-*`, `dorr-*`, `tvatt-*`, `stand*`, `wick*`, `segel-*`, `tally-*`, `lykta-*`, `fana-*` | ljuset genom tyget: `../natten-tyg/KORPLAN.md` | samma |
| `stil-*` | checklistan sist i `features/implemented/bildsprak_malad_kalk_och_blyglas.md`. Dimma och regn går att ta bort för sig (`2cc0897d`) | samma |
| `kyrkan-*-grov` mot `-fin` | samma bild: `scripts/afar/MATPLAN.md` | att krönen, rosen eller helgonen skiljer sig |
| `alltid-*` | de 18 ställena som i 55. Bara tyget och de nya fronterna ska ha ändrats | allt annat |
| `nacke-*` | ingen ljus kant där halsen går ner i kragen | samma |

I den platta staden kan folk stå på andra ställen än i 57, för 91 länkar i gångvägarna är nya.

**Det finns bara en gång:** `samma.tsv` säger var bilden finns när en rad saknar ett läge som den hade i den gamla planen.

## Det som är struket ur de två gamla planerna

- **En av två mätningar och ett av två byggen,** och 57 mot 56, som bara mäts om 58 är sämre än 55. `utan-tyg` och `utan-nya` likaså. `fin-kyrka` mäts inte: den skulle bara visa hur stor vinsten är, och `kyrkan-*` visar om det syns.
- **Mätställena** `himlen` (ser inget av det nya), `tavlan`, `bron-55`, `galleri-crookneck` och `lin` (`galleri-tavlan` och gatorna intill ser samma saker), och `portar` (natten med 55 har den).
- **Den platta staden:** `egna-platt`, `rest-platt` utom gallerierna, `regn-platt`, `gator-kvall-platt`, portarna på håll på natten, och tyget utom på eftermiddagen. Det är samma former på samma plan, och varje kamera är ritad i den platta staden också.
- **`gator-platt` åt ett håll i stället för två,** och den andra omgången av `alltid-dag-*`.

## Det här måste prövas för hand

Nattens körningar är ljudlösa.

- **Dörren i Reed Postern och gallren:** nyckelknippan, dörren och kedjan ska höras därifrån de är.
- **Sorlet i Hungry Ox,** (-232, -330): i hela rummet inne, ute från närmaste dörr eller burspråk, och utan hack när man går genom dörren.
- **Om det rycker** när katedralen byter form på vägen upp från Wickmarket, och ett byte av stil medan man går.
