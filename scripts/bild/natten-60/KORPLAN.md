# Natten för bygge 60 på Rasmus dator

**Börja inte förrän 59:s natt är klar** (`../natten-59/KORPLAN.md`): dess jobb slut, och bilderna och mätningen pushade. 59 behöver inte vara i develop. Fartmätning görs högst en gång per natt, så det blir nästa natt.

**Vad 60 är:** 59 och, ovanpå det:

- **Kvarnspelet** på stenen där The Cut lämnar The Tallage (`features/implemented/kvarnspelet.md`)
- **Kartan** som ett ark i handen att peka på (`features/implemented/fysisk_karta.md`)
- **En egen lykta** på Q (`features/implemented/egen_lykta.md`)
- **Spelmännen:** bandet på The Hungry Ox, Colm Sedges vevlira och fiolspelaren över Crookneck Lane med inspelade stråk (`features/implemented/spelman.md`)
- **Ett eget rum att hyra** på loftet över The Hungry Ox, med trappa, grannar, säng, kista och sömn (`features/implemented/eget_rum.md`)
- **Korpdrömmen,** som kommer första natten man sover där: riva tornet, stjäla till boet, flyga med flocken in i rosen (`features/implemented/korpdrommen.md`)

**I develop sedan 2027-01-01** (`e31abc24`) är allt i listan utom spelmännen. De väntar på Rasmus ja. Koden som mäts, `900ee048`, har dem med.

**Räknat och provat i molnet:** hela sviten är grön, 4 551 vardagsprov och 81 långsamma. Staden har 4 616 meshar (59: 4 560, taket är 5 000). Trianglar från Wickmarket 2 954 250 av 3 230 000, och 116 487 av dem är loftet, som är gömt därifrån i spelet men räknas i provet. The Cut 1 985 587 av 2 320 000, som i 59.

**Sparningar från 59 går inte att ladda i 60**, i någon av städerna: numret är 9 i stället för 8. Spelet säger det i en rad på skärmen.

**Skripten** är natten-59:s med byggena, mätningarna och bilderna bytta. Uppdelningen i `las.py` är provad med låtsade loggar: kända skillnader hamnade på rätt rad. Drömmens tabell också. **Inte provat:** det riktiga spelet, tjänsten och tiderna.

## Gäller hela natten

Samma som i `../natten-59/KORPLAN.md` under samma rubrik. Filen att lägga för att stoppa är `scripts/bild/natten-60/STOPP`. `PLAN` nedan är den SHA du fick med uppdraget.

## Tider

| Vad | Tid |
|---|---:|
| 0. Hämta, kontrollera | 5 min |
| 1. `bygg`: 60. Bygget av 59 tas från dess egen natt | 10 min |
| 2. `prova` | 5 min |
| 3. `natten`: 60 mot 59, fyra varv om 7 min | 29 min |
| lyktan och kartan, tre varv om 8 min | 25 min |
| korpdrömmen, tre varv om 3,5 min | 10 min |
| bilder, del 1: det som develop behöver | 37 min |
| varv 5–8, bara på ställen där fyra varv inte räckte | 0–29 min |
| bilder, del 2: den platta staden, stilarna, lyktan utan skuggor | 37 min |

Räcker natten inte stryker jobbet själv nerifrån och räknar upp det sist (`HANN INTE`).

## Steg 0. Hämta och kontrollera

1. Är 59:s natt klar? Raderna ska inte skriva ut något:
   ```sh
   git fetch origin develop claude/project-thread-jnva7a
   H=/home/ran/src/rust/cathedralbevy
   for j in $H/features/implemented/2026-09-04_*/implementation/plan/evidence/m0_dev/owner/jobs/*n59-*.sh; do
     n=$(basename "$j" .sh); [ -e "$H/logs/capped_verification/claimed/$n/result.json" ] || echo "kvar: $n"
   done
   ```
2. Hämta bilderna, formerna och ljuden. Bara det som saknas laddas ner:
   ```sh
   git lfs fetch origin 900ee0489d738e261fef0e4efd405c768c1204c9 037416e1b952862208c0bf7366fad6ebf6679053
   ```
3. En egen gren för nattens bilder. Den slås aldrig ihop med något:
   ```sh
   git checkout -b claude/natten-60-bilder origin/develop
   git checkout PLAN -- scripts/bild
   git commit -m "Start the night of build 60"
   git push -u origin claude/natten-60-bilder
   ```
4. Är datorn ledig? `bash scripts/bild/natten-60/skicka.sh a koll`, och läs utskriften efter en minut, som i punkt 4 i `../natten-59/KORPLAN.md`. Säger den `bara … GB ledigt på disken` (45 behövs): skriv till samordnaren. Radera inget.

## Steg 1–3. Skicka allt på en gång

```sh
bash scripts/bild/natten-60/skicka.sh a bygg prova natten
```

Utskrifterna heter `n60-a-1-bygg`, `game-n60-a-2-prova` och `measure-n60-a-3-natten`, och ska se ut som i tabellen i `../natten-59/KORPLAN.md`, med 60 för 59 och 59 för 55. Där står också vad som gäller när något bryts.

## Lämna efter hand

Efter del 1 och sist:

```sh
uv run --no-project --with pillow python scripts/bild/natten-60/leverera.py   # eller python3, om ffmpeg finns
git add scripts/bild/natten-60/ut && git commit -m "Pictures and numbers of build 60" && git push
```

Säg till samordnaren, med SHA: vad som blev klart, raderna `HANN INTE` och `FÖLL`, `Median av alla platser`, ställena som är `över`, de tre tabellerna i `siffror-lykta.md`, och den i `siffror-drommen.md`. Döm inte bilderna, och radera inget.

## Vad som mäts

Release, 1920x1080, 1 000 extra invånare, den klättrande staden, vartannat varv baklänges.

1. **60 mot 59 mitt på dagen,** på tretton ställen: åtta ur de gamla planerna och fem där något är nytt (brädet, vevliran, bandets rum, gränden utanför och kammarens fönster från The Cut). **Gränsen är 0,2 ms per ställe.** Där bandet och vevliran står är det dag, och bandet spelar inte då: det är rummet och noterna som laddas som syns. Starten läses ur samma körningar.
2. **Lyktan och kartan klockan tio på kvällen,** på sex ställen, det sista i kammaren: inget i handen, lyktan tänd, kartan uppe, och en gång till med `CATHEDRAL_LANTERN_SHADOWS=0`. `siffror-lykta.md` har tre tabeller: lyktan, varav dess skuggor, och kartan. **Släckt eller i bältet får den inte kosta något.** Tänd får den kosta mer än 0,2 ms, och Rasmus säger hur mycket. Kartan har den vanliga gränsen.
3. **Korpdrömmen mitt på dagen:** samma räcke högst upp på ställningen vaken, i drömmen, medan tornet rivs och under varvet med flocken. Räcket i drömmen får inte kosta mer än vaken. Det längsta fönstret säger om raset hackar.

## Vad som ska synas

Inget av det är sett i spelet. Kamerorna `bradet-*` är ur `features/implemented/kvarnspelet.md`. De andra är räknade efter var folk står och inte ritade.

| Bilder | Ska synas | Fel är |
|---|---|---|
| **`bradet-gatans-parti`, `-mitten`, `-sopat`, `-ringen`, `-lagd`** | gatans eget parti, handen över stenen, tomt bräde, ringen under handen vid D6 och en sten lagd | att ringen eller stenen ligger bredvid korsningen, eller att handen går genom gatan |
| `bradet-svarar-1` till `-3`, `bradet-svarat` | någon går till andra sidan, sätter sig på huk och lägger en svart sten | att den står i brädet eller i The Cut |
| **`bradet-lyft`, `-med-kartan`, `-efter-kartan`** | en lyft sten, sedan kartan och **ingen hand kvar på brädet**, sedan handen igen | två högerhänder, eller en sten i luften |
| **`karta-utan`, `-pa-vag`, `-uppe`, `-finger`** | blicken går ner, arket i båda händerna, fingret på The Tallage | att den man talar med inte syns över kanten, eller att namnen inte går att läsa |
| **`karta-svar`, `-rohese-svar`** | den andres arm pekar på arket | att armen går genom arket eller kroppen |
| `karta-kvall`, **`karta-morker`** | arket klockan halv åtta under lyktor, och i en mörk gränd | att arket lyser av sig självt |
| **`karta-lykta-hand`, `-nere`, `-igen`** | lyktan i handen, på marken när kartan är uppe, i handen igen | lyktan kvar i handen, eller försvunnen |
| **`lykta-utan`, `-slackt`, `-hand`, `-nere`** | gränden svart, lyktan släckt, tänd, på marken. Omkring tio meter ska lysas upp, med **skuggor som följer bågarna i lyktans ram** | hårda fyrkanter, prickar eller fladder i skuggan, en ljusfläck utan källa, skuggan av spelarens egen hand över allt |
| `lykta-gar-1` till `-6`, `-star` | lyktan svänger, och skuggorna med den | att den står still, eller slår runt |
| **`lykta-ansikte-1` till `-3`** | ansiktet syns på 1,6, 2,6 och 6 m | att det är vitt |
| `lykta-butiken` | rummet lyst, och inte blekt | vita väggar |
| **`lykta-bradet-hand`, `-nere`** | lyktan i vänster hand vid brädet, sedan **bredvid stenen** medan man lägger | lyktan på brädet |
| `lykta-dimma`, `-regn`, `-regn-nere` | ett sken runt lyktan | att hela bilden blir vit |
| `lykta-baltet`, `lykta-wickmarket` | lyktan vid bältet, och på torget | |
| `lykta-stil-*`, `karta-stil-*` | samma i Målad kalk och Blyglas | att ljuset eller arket försvinner |
| **`lyktan-utan-skuggor` mot `lyktan-klattrande`** | samma bilder utan lyktans skuggor: så ser man vad skuggorna ger för det de kostar | |
| **`band-rorelse-1` till `-6`** | alla fyra framför köksluckan, i två bilder i sekunden: stråken, trumpinnen, fingrarna och tamburinen har flyttat sig | någon som saknas, eller ett instrument genom kroppen |
| **`band-fiolen-*`, `-flojten-*`, `-gittern-*`, `-tamburinen-*`** | var och en framifrån och från sidan | händer som inte når instrumentet |
| `band-granden` | bandet genom fönstren | |
| **`vevliran-1` till `-6`, `-nara-*`, `dansar-*`** | Colm Sedge, veven i olika lägen, Tobin som dansar, och två eller tre som står och lyssnar | att de som lyssnar står i varandra |
| **`rum-trappan`, `-till-fots-1`, `-2`, `-korridoren`, `-roda-dorren`** | trappan med lyktan, två bilder på väg upp till fots, korridoren med grannarnas dörrar, den röda dörren runt hörnet | att kroppen fastnar i trappan, springor ut mot himlen, gaturegn inne |
| `rum-oppen-dorr`, **`rum-dag`, `-sangen`, `-kistan`, `-bordet`, `-linnet`, `-licensen`** | rummet i dagsljus: målad säng, kista, bord, fönster mot The Cut, Nans linne på pallen och tavlan vid dörren | svarta ytor, eller att de fyra på loftet saknar säng |
| **`rum-kvall`, `-lykta-hand`, `-lykta-nere`** | rummet en mörk kväll, med lyktan i handen och på golvet | vita väggar, eller ljus genom golvet ner i krogen |
| **`rum-pa-kudden`, `-morgon`, `-uppe`** | huvudet på kudden, rummet efter en natts sömn, och sedan på fötter | svart bild i `rum-morgon`: natten tog mer än 20 sekunder, skriv hur det ser ut i `rum-uppe` |
| **`rum-drommen`, `-rycker-till`** | drömmen som kommer av sig själv första natten, och rummet igen, fortfarande natt, efter Esc | att drömmen inte kommer, eller att man vaknar på golvet |
| **`drom-racket`, `-kilen`** | räcket högst upp, staden som målat glas över vit dimma, och kilen på nära håll. Näbben och vingspetsarna i kanten av bilden | gator och folk som syns, två solar, mätare eller text från den vakna staden |
| **`drom-ras-01` till `-14`** | toppen av det norra tornet lutar, lossnar och rasar, en bild var 1,5 sekund | stenar som svävar eller går genom väggen, ett hål rakt in i tornet |
| `drom-boet-1` till `-5` | det som glimmar, näbben om det, vägen hem och boet på ställningen | en sak som svävar bredvid näbben |
| **`drom-flocken-1`, `-2`, `drom-rosen-01` till `-14`** | korparna framför en, rosfönstret som växer, de som slår i före en, och fallet mot marken | att man flyger igenom glaset eller fastnar i det |
| `drom-vaken-esc`, `-vaken-slagen`, `drom-fonstret` | staden som vanligt efter drömmen, med folk, gator och rätt färger. Det enda lysande fönstret | att dimman, tystnaden eller de målade färgerna är kvar |
| `rum-fonstret-dag`, `-kvall`, `rum-krita` | fönstret utifrån, och hyran i krita på dörren | |
| `rum-gude`, `-lise`, `-rohese`, `-jonet` | de fyra som sover, klockan halv tre | att någon ligger bredvid sängen eller i väggen |
| `vevliran-kvall-*` | Colm vid The Bell and Ladle på kvällen, med en lykta nära | |

`frame`-bilder följer folk som rör sig, så någon kan visa en vägg eller en rygg. Det är inget fel i spelet.

## Det här måste prövas för hand

Nattens körningar är ljudlösa och har den låtsade språkmodellen.

- **Bandet på The Hungry Ox** efter klockan 18 (alla fyra är på plats och spelar omkring åtta minuter efter en start vid Lamplight): går de fyra ihop, hörs orden, och applåderar gästerna?
- **Musiken genom väggen och golvet,** från gränden och ovanifrån. Och att den sänks när någon talar.
- **Vevliran på Wickmarket** på dagen, och fiolspelaren över Crookneck Lane.
- **Be om en låt**, med riktig modell. Den ska börja inom tio sekunder.
- **Be någon på gatan förklara kvarnspelet,** och fråga vem som brukar spela.
- **Visa någon kartan:** pekar den andre rätt med riktig modell, och lovar den lagom ofta att komma?
- **Rummet:** gå trappan upp och ner till fots, hör det tredje steget, sorlet genom golvet och knackningen på dörren. De två sista är uträknade ljud som ingen har hört. Bandet ska höras dovt där uppe och klart där nere.
- **En hel natt:** P på kudden, välj klocka med hjulet. Är mörkret lagom långt, och går klockslagen jämnt?
- **Korpdrömmen:** flyg själv (raden i `features/implemented/korpdrommen.md`), alla tre vägarna. Går den att styra, förstår man vad man ska göra, hörs vinden, vingarna och raset, och är det rätt att vakna när man slår i marken?
- **Ställ saker:** håll fram något i rummet, ställ det på bordet och fönsterbrädan, vrid, ta upp. Träffar siktet?
- **Bertran och de skyldiga,** med riktig modell: prutar han lagom, och betalar de som man frågar?
- **Lyktan:** tänd den vid en eldkorg med Q, spring så att den slocknar, och be en vakt om eld. Hörs luckan och veken?
- **Tangenterna i följd,** utan att släppa: lyktan tänd, kartan upp, kartan ner, E på brädet, en annan överlägg (J) och tillbaka. Lyktan ska vara där man lämnade den, eller i handen.
