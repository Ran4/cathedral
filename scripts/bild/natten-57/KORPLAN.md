# Natten med bygge 57 på Rasmus dator

**Ska inte köras: ersatt av [../natten-58/KORPLAN.md](../natten-58/KORPLAN.md),** som tar 56, 57 och 58 på samma natt. Tabellerna under "Vad som ska synas" gäller fortfarande.

**Ska inte köras förrän både 55 och 56 är i develop,** med sina egna bilder och mätningar (`scripts/bild/natten-55` och `natten-56`). Fäller 56 på något ska det rättas först, för 57 ligger ovanpå.

**Vad 57 är:** 56 och, ovanpå det:

- fronter på de sista släta gatorna i väster, söder, norr och öster: 153 fronter på 146 hus, i sexton nya filer
- de småfel ur `features/TODO.md` och `scripts/bild/granskning-55.md` som gick att rätta utan ny bakning
- lyktorna i Tanners' Slip släcks klockan 21

**Räknat och provkört i molnet 2026-12-31, på `c284e41d`:** hela sviten grön (3 702 vardagsprov, 43 långsamma). Hindren och gatstenen är oförändrade, så ingen ny bakning. Simuleringens sex nätter är inte körda om, för gångvägarna är de samma som i 56 och i dess kod har bara höjden på en trappas kant ändrats. 4 289 meshar (56 har 3 934, taket är 5 000), 2 838 686 trianglar från Wickmarket (56 har 2 841 348, taket är 3 230 000) och 1 987 242 från The Cut (taket är 2 320 000). Alla äldre gator ger samma former som i 56, utom de tio som har fått rättelser.

**Sparningar från 56 bör gå att ladda i 57:** det som en sparning jämförs med är oförändrat. Det är läst i koden, inte prövat.

**Provat i molnet:** skripten med ett låtsasspel, och varje ny kamera ritad ur den klättrande stadens riktiga former (`scripts/afar/look.py`), utan ljus, dis och folk. **Inte provat:** det riktiga spelet, tjänsten och tiderna, som är räknade. Skripten är de från natten med 56 (`20500287`). Har de ändrats på datorn under den natten: ta med ändringarna hit först.

## Gäller hela natten

- Allt tungt går genom byggtjänsten. Kör aldrig spelet, `cargo` eller `natt.py` direkt.
- **Rör aldrig** Rasmus sparningar, `config.ron`, `.env` eller ospårade filer. Byt aldrig gren i huvudmappen. Radera inget, inte ens nattens egna mappar.
- Jobben vaktar själva: de väntar tills ingen har rört datorn på tio minuter och inget tungt går, och stänger spelet om någon kommer. Ett program som håller skärmen vaken räknas inte som en människa.
- **Vill någon ha datorn:** `touch scripts/bild/natten-57/STOPP`. Ta bort filen och skicka stegen igen under ett nytt namn för att fortsätta. Inget färdigt görs om.
- **Saknas något, eller svarar något inte som det står här:** skriv exakt vad, och stanna. Gå inte runt det.

`PLAN` nedan är den SHA du fick med uppdraget. Alla rader körs i din egen kopia av repot.

## Tider

| När | Steg | Tid |
|---|---|---:|
| 01:00 | 0. Hämta, kontrollera | 5 min |
| 01:05 | 1. Bygg 57 och 56 | 15 min |
| 01:20 | 2. `prova.sh` | 5 min |
| 01:25 | 3. Fartmätningen, åtta varv om 20 min | 2 h 40 min |
| 04:05 | 4. Bilder, rad 1–12 (199 st, mest den klättrande staden) | 42 min |
| 04:50 | 5. Bilder, rad 13–17 (122 st, den platta staden) | 17 min |
| 05:10 | klart, 3 h 15 min till godo | |
| 08:25 | jobben stänger sig själva | |

**Räcker natten inte** stryker jobben själva, i ordning: steg 5, och sedan varv av mätningen. Inget varv börjar efter 06:05, så att steg 4 och 5 hinns. Blir datorn ledig före 03:25 hinns allt.

## Steg 0. Hämta och kontrollera

1. Är 55 och 56 inne? Båda raderna ska säga `inne`. Annars: stanna och säg till.
   ```sh
   git fetch origin develop claude/project-thread-unfvsd claude/project-thread-1pt3pg
   git merge-base --is-ancestor 3b9ddc7910e78fe47c2b79a66151dfe13a161233 origin/develop && echo 55 inne
   git merge-base --is-ancestor 07245f0a0ef1368ad4a5ccdedc726c8a86fef5c8 origin/develop && echo 56 inne
   ```
2. Hämta bilderna och formerna. Bara det som saknas laddas ner:
   ```sh
   git lfs fetch origin c284e41d65b6567bdee15b0f93cc4157d1b6866a 07245f0a0ef1368ad4a5ccdedc726c8a86fef5c8
   ```
3. En egen gren för nattens bilder. Den slås aldrig ihop med något:
   ```sh
   git checkout -b claude/natten-57-bilder origin/develop
   git checkout PLAN -- scripts/bild
   git commit -m "Start the night of build 57"
   git push -u origin claude/natten-57-bilder
   ```
4. Är datorn ledig? `bash scripts/bild/natten-57/skicka.sh a koll`, och läs utskriften efter en minut. Den ska säga `skärmens räknare: svarar`, `tjänstens tak: 1600000 100000` och `LEDIG`.
   - **`INTE LEDIG`:** gå vidare ändå, för jobben väntar själva. Skriv till samordnaren vad som är i vägen.
   - **`det går inte att se om någon sitter vid datorn`:** stanna och säg till.
   - **Jobbet startar inte alls:** `journalctl -u cathedral-alibi-build.service -n 5 -o cat`, och säg till.

## Steg 1–5. Skicka allt på en gång

```sh
bash scripts/bild/natten-57/skicka.sh a bygg prova fart bilder bilder2
```

| Efter | Utskrift | Ska stå | Annars |
|---|---|---|---|
| 15 min | `n57-a-1-bygg` | `KLART 57`, `KLART 56`, `kod=0` | Skicka felet. `pekare till LFS`: gör 0.2 igen, sedan stegen under namnet `b` |
| 20 min | `game-n57-a-2-prova` | `ROKPROV=grönt` | Skicka utskriften. Låt resten gå |
| 30 min | `measure-n57-a-3-fart` | `KLAR varv 1 57: … bildruta 5–9 ms` | Över 100 ms stannar jobbet själv: skärmen är troligen släckt. Säg till |
| 50 min | samma | `SKREV …/siffror-fart.md. 0 rader med för få lugna fönster` | Fler än fem: något annat går på datorn, `ut/andra.tsv` säger vad |
| sedan varje timme | den som går | `KLAR` | `FÖLL`: skicka raderna under. Jobbet går vidare med nästa körning |

`AVBRUTET: någon kom till datorn` är som det ska när någon sitter där. Ett mätvarv som bryts görs klart (`KLAR SEDAN FÖRUT`) om det började för mindre än en timme sedan, annars om från början. `NATT_FORTSATT=0000` före `skicka.sh` gör alltid om. Slutar ett jobb med kod 75 räckte natten eller datorn inte till: skicka steget igen under namnet `b` om det finns tid.

## Lämna efter hand

Efter mätningen, efter steg 4 och sist:

```sh
uv run --no-project --with pillow python scripts/bild/natten-57/leverera.py   # eller python3, om ffmpeg finns
git add scripts/bild/natten-57/ut && git commit -m "Pictures and numbers of build 57" && git push
```

Bilderna blir JPEG i `ut/bilder/<körning>/`, med körningens loggar bredvid. Originalen ligger kvar i `/home/ran/tmp/cathedralbevy/natt57`. Säg till samordnaren, med SHA: vad som blev klart, vad som ströks, `FÖLL`-rader, `Median av alla platser`, och `du -sh /home/ran/tmp/cathedralbevy/natt57/*`. Döm inte bilderna, och radera inget.

## Vad som mäts

Ett varv är tre körningar i release, 1920x1080, med 1 000 extra invånare, i den klättrande staden från klockan 12. Vartannat varv går baklänges. Åtta varv.

| Körning | Vad den är | Gräns |
|---|---|---|
| `57` mot `56` | hela bildrutan på 23 ställen: ett i varje ny gata, och Wickmarket, The Cut, tornet och de ställen där småfelen är rättade | 0,2 ms per ställe |
| `57` mot `utan-nya` | samma program utan de sexton nya filerna: `CATHEDRAL_NO_FRONTS=` med deras namn. Säger om en skillnad mot 56 kommer av fronterna eller av resten | 0,2 ms per ställe |
| starten | tiden tills staden syns, i varje körning. Sexton filer till läses in | högst 0,1 s längre |

**Faller en gata på gränsen:** spaken tar en fil i taget, så det går att mäta om bara den. Det är inget som behöver göras samma natt.

## Vad som ska synas

Varje kamera har en rad i [kameror.tsv](kameror.tsv) med vad den visar. Det som gäller flera:

| Bilder | Ska synas | Fel är |
|---|---|---|
| `egna-*` | den sak som bara det huset har, i 41 bilder. Den ska gå att känna igen från gatan utan att man vet vad den är | att den inte syns, svävar, eller går in i en markis, tvätt eller bom |
| `gator-*` | gatan åt båda håll. Vanliga hus med utskjut, bodar, luckor och varor | släta väggar, hål, glipor mellan front och tak, två hus i rad som är lika |
| `gator-kvall-klattrande`, `-platt` | klockan 19:42: ljus i fönstren, lyktorna hos lyktändaren och tennplåtarna hos linsslipargården | att en front täcker ett tänt fönster, eller att något lyser utan att vara tänt |
| `lyktor-21-klattrande` | de sju lyktorna i Tanners' Slip och vid garvarna. `-fore` är omkring 20:50 och `-efter` omkring 21:10: då är lyktorna släckta, och några fönster lyser ännu | en lykta som lyser efter 21, eller att alla fönster slocknar |
| `eftermiddag-klattrande` | klockan 15:28. Lapptäcket ska släppa igenom ljus | att det är svart mot himlen |
| `regn-*` | regnet slutar på fronternas tak och på Ilvanes tak | regn under ett tak, stänk som svävar ovanför takstenen, golv som ser ut som snö |
| `byte-klattrande` | samma gata på var sida om bytet till den enkla formen, parvis (`-nara`, `-bort`) | att ett hus byter färg, eller att det egna försvinner |
| `folk-klattrande` | samma gator med 1 000 extra invånare | huvuden i utskjut eller hängande saker, någon som står i en vägg |
| `rest-*` | rättelserna av småfelen, se nedan | samma fel som förut |
| `alltid-dag-*` | de 18 ställena som i 55 och 56. Bara de nya gatorna får ha ändrats | allt annat |

**Småfelen, i `rest-*`, och fyra av dem klockan 20:18 i `rest-skymning-klattrande`:**

| Bild | Var | Ska |
|---|---|---|
| `lin` | täpporna i söder, `wall_slips` | linet är gråblått i skymning och natt, inte klarblått |
| `strav-97` mot `strav-93` | flodportarna, `wall_river_gates` | tegelsträvan syns likadant i båda |
| `bron-55`, `bron-97`, `bron-103` | The Cut mot Chain Bridge, `omb_f0030` | luckorna och burspråket likadana på alla tre |
| `galleri-*` | de täckta broarna över gränderna, `src/city/spans/galleries.rs` | stolpar och puts, ingen utdragen bild |
| `ilvane-tak-*` | Ilvanes kapell och cellens hus, i regn | stänket ligger på skiffret |
| `sidotrappan-*` | sidotrappan vid övre stora trappan, vid (3,7; 162) | den slutar plant mot det stora stegets kant |
| `askan`, `riset`, `palarna` | `wall_rakers`, `wall_bakers`, `wall_muster` | askan och dyngan i klumpar med halm, inga kupoler. Risets ändar är kapade kvistar, inga svarta hål. Pålarnas färg är sliten |

## Det här måste Rasmus själv höra

Nattens körningar är ljudlösa. **Sorlet i Hungry Ox** ska prövas för hand någon gång, i ett vanligt spel med ljud. Krogen står vid (-232, -330), väster om The Cut:

- inne hörs sällskapet i hela rummet, starkast mitt i
- ute hörs det från den dörr eller det burspråk som är närmast
- det glider över när man går genom dörren, utan hack

De nya gatorna har inga nya ljud.
