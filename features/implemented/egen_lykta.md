Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41. Kvar: se ljuset och skuggorna i spelet. Bilder och vad den kostar i 60:s natt.

# En egen lykta

Rasmus 2027-01-01: "17 låter bra, se till att det blir bra ljuseffekter bara! Lägg också till och börja jobba på den."

Förslaget hen sa ja till: när gatlyktorna släcks klockan nio blir det mörkt på riktigt. Du håller en lykta framför dig, ställer ner den när du behöver händerna och
ber någon om eld när den slocknat. Andra i staden bär redan lyktor, men inte du.

## Så spelar man det

1. **Q** tar fram lyktan. Den hänger i vänster hand, en hornlykta av samma sort som folk bär. Första gången är den släckt.
2. **Eld** får man på två sätt. Håll lyktan nära något som brinner, en eldkorg vid en port, en lykta i ett stånd, ljuset på en trappstolpe, så står det `Q  light the lantern`.
   Eller **be någon**: "Har du eld?" Den som själv har en lykta öppnar den och tänder din, om hen vill.
3. Tänd lyser den upp gränden runt en. Skuggorna av folk, pelare och kärror går över väggarna när man går, och svänger när lyktan svänger.
4. **Q** igen ställer ner den framför fötterna. Där står den och brinner, och kastar långa skuggor uppåt väggarna. Q bredvid den tar upp den.
5. **Håll Q** blåser ut den och hänger den i bältet.
6. **Spring inte med den.** Lågan trycks ner, flämtar, och efter fyra till fem sekunder slocknar den. Går man i tid repar den sig. I storm gör vinden samma sak i byarna, utom
   under tak. Man ser på ljuset att det är på väg att slockna, innan det gör det.
7. Kartan tar båda händerna. Tar man fram den med lyktan i handen ställs lyktan ner av sig själv vid fötterna, och pergamentet lyses av den. Lägger man undan kartan
   och står kvar tar man upp lyktan igen.

## Ljuset

Det är det viktigaste i hela saken, och därför görs det först.

| Det man ser | Hur |
|---|---|
| **Riktiga skuggor.** Allt runt en kastar skugga från lyktan, och skuggorna rör sig när man går | Ett punktljus med skuggkarta, sitter där veken är, en armlängd från ögat. Det är avståndet mellan ögat och ljuset som gör att skuggorna syns |
| **Lyktan svänger** i handen när man går, stannar och vänder sig, och ljuset med den | En riktig pendel, dämpad, som drivs av handens rörelse |
| **Lågan lever** utan att blinka: sakta vågor, små ryck, och ibland ett djupare andetag | Brus i tre takter. Färgen blir rödare när lågan är låg |
| **Hornrutorna glöder**, ljusast mitt för lågan, och lyktans stomme syns mot dem | Samma lykta som folkets, med finare rutor eftersom den är nära ögat |
| **Mörkt under lyktan och ovanför den.** Botten och taket skärmar av, och stolparna ger svaga strimmor som vandrar över väggarna | Stommen kastar skugga i sin egen skuggkarta |
| **Dis och regn lyser runt den** | En mjuk gloria, starkare ju tätare dimman är, och droppar som glimtar till nära lyktan |
| **Tänds och slocknar** mjukt: gnistan, den lilla blå lågan, och sedan växer ljuset över väggarna. Veken glöder en stund efter att den slocknat | En kurva på en och en halv sekund |
| **Nära en vägg** bländar den inte | Ögat vänjer sig: ljuset dras ner när närmaste vägg är nära, och lyktan dras in mot kroppen så att ljuset aldrig hamnar i väggen |
| **Den man talar med** har ett ansikte och ingen vit fläck | Ögat vänjer sig vid den närmaste som man ser på, närmare än omkring 2,4 m (`FACE_M` och `dazzle_of_a_face` i `src/lantern/rig.rs`). På 1,2 m är ljuset en fjärdedel. På 2,6 m är det helt |
| **Bakom en** är det inte kolsvart | Ett andra, svagt ljus utan skugga, sex och en halv procent, för det som studsar från väggarna |

Styrkan väljs så att man ser ungefär tio meter av en gränd, ansiktet på den man talar med, och att det bortom är mörkt. Den ska vara svagare än gatlyktorna tillsammans,
så att man ser skillnaden när de släcks. Båda städerna och alla tre stilarna på Ö.

**Priset.** Ett punktljus med skuggkarta ritar staden åt sex håll till. Det kostar bara när lyktan är tänd och i handen eller nära, och räckvidden är kort. Det mäts på
datorn den gemensamma natten. Spaken `CATHEDRAL_LANTERN_SHADOWS=0` tar bort skuggorna, så att det går att mäta och jämföra. Är det för dyrt: mindre skuggkarta först,
sedan skuggor bara från det som är inom sex meter.

## Det som är valt

**Vänster hand.** Högra handen öppnar dörrar, räcker fram saker och pekar. Handen är gjord av samma skript som kartans (`scripts/figures/map_hands.py`), med kartans
ärm och hud, så att spelaren har en enda sorts händer.

**Lyktan är inte en sak i väskan.** Den är ens egen, precis som kartan: man har den från början, kan inte ge bort den och inte bli av med den. Står den någonstans säger Q
var: `Your lantern stands by The Bellstand, 120 m off`. Har den stått ensam till nästa morgon har man den med sig igen när man tar fram den, släckt.

**Inga ljus att köpa.** Veken räcker. Den slocknar av att man springer, av stormbyar utan tak över, och av att man själv blåser ut den. Inget annat.

**Den lyser också för andra.** Den som har språkmodell och står inom fyra meter får veta att man håller en lykta, och om den brinner. Är den släckt och hen själv har eld får hen
handlingen `give_light`. Eld har den som är ute efter mörkrets inbrott (de bär lyktor då) och den som är i rummet på The Hungry Ox, där brasan brinner. Hen kan säga nej.
Prompten är annars byte för byte den gamla.

**På dagen** går det också att ha den framme. Den lyser inte upp något i solen, och ljuset är avstängt när det är ljust, så att det inte kostar.

**I drömmen** (`korpdrommen.md`) har man ingen lykta.

## Var det bor

| Del | Fil |
|---|---|
| Var lyktan är, om den brinner, vem som ser den, `give_light` | `crates/cathedral-sim/src/player_lantern.rs`, fältet `World.player_lantern` |
| Handlingen och prompten | `actions.rs`, `assets/prompts/turn.j2` |
| Q, vad som är eld, var den går att ställa, vinden, kartan | `src/lantern.rs` |
| Lågan och pendeln | `src/lantern/flame.rs` |
| Formerna, ljusets styrka och räckvidd, glorian | `src/lantern/rig.rs` |
| Det som ritas, och regnet i ljuset | `src/lantern/show.rs` |
| Handen | `scripts/figures/lantern_hand.py` till `assets/figures/lantern_hand.bin` |
| Prova i spelet | `lantern up`, `lantern lit`, `lantern down`, `lantern out`, `lantern away` i `CATHEDRAL_DRIVE` |

Sparningar från 59 går inte att ladda i 60. Kartan, rummet och kvarnspelet ändrar formatet samtidigt, så det blir ett byte för alla (`CHECKPOINT_VERSION` 9).

## Tillsammans med det andra i bygge 60

* **Kartan** (`fysisk_karta.md`): båda händerna. Lyktan läser att kartan är uppe och ställer ner sig själv. Händer, ärm och hud är kartans.
* **Rummet** (`eget_rum.md`): ett brinnande ljus i rummet är eld som alla andra, så man kan tända lyktan vid det innan man går ut.
* **Kvarnspelet** (`kvarnspelet.md`): handen som lyfter en sten tar lyktan också. Första gången man gör något på brädet med E ställs den bredvid, på den sida där det finns
  plats och aldrig på stenen, och står där och lyser. Den följer med när man har gått 1,3 m från den. Q tar upp den när som helst, utom medan man håller en sten.
  Att bara titta på brädet gör inget. Q ställer den inte heller på stenen.

## Steg

| Steg | Vad | Klart när |
|---|---|---|
| L1 ✓ | Ljuset i en provscen: gränd, folk, pelare, regn, dimma, nerställd | Bilder som håller. Klart: `/mnt/project-files/egen-lykta/`. De målade stilarna ska ses i spelet |
| L2 ✓ | I spelet: Q, handen, pendeln, ställa ner och ta upp, slockna, tända vid eldar | Proven gröna, båda städerna |
| L3 ✓ | Folk ser den och ger eld, sparningen | Ett samtal i den låtsade språkmodellen tänder lyktan |
| L4 ✓ | Hela sviten, och raden till natten på datorn: bilder och mätning med och utan skuggor | Grönt i molnet |

## Att se och mäta på datorn

En rad till den gemensamma natten för 60. Allt tas i staden som klättrar, med `CATHEDRAL_HEADLESS=1` och låtsad språkmodell, efter klockan nio på kvällen så att gatlyktorna är
släckta (`key KeyT; key KeyT; sleep-sim 38; key KeyT` från start ger 22:12).

| Nr | Vad | Skript efter starten | Frågan |
|---|---|---|---|
| 1 | Gränden norr om Saint Maren, utan och med | `tp -126.3 0.91 -306 -20 -10; shot utan; lantern lit; sleep 4; shot hand; lantern down; sleep 2; shot nere` | Lyser den upp omkring tio meter, och syns skuggorna? |
| 2 | Någon framför en | `lantern lit; frame Ilse 2.6; shot ansikte` | Syns ansiktet, utan att bli vitt? |
| 3 | På gående fot | `lantern lit; sleep 3; hold KeyW 4; shot gar; sleep 2; shot star` | Svänger den lagom? (Att den slocknar när man springer går bara att se för hand.) |
| 4 | Dimma och regn | `weather fog; sleep 6; shot dimma; weather rain 0.7; sleep 6; shot regn` | Glöder det runt lyktan utan att täcka bilden? |
| 5 | Inne i pantbankens butik | `tp -193.5 1.1 44.3 35; key Quote; lantern lit; sleep 4; shot inne` | Inte för ljust mellan fyra väggar? |
| 6 | Rad 1 i Målad kalk och i Blyglas | samma | Håller ljuset i alla tre? |

Mätningen: `CATHEDRAL_PERF=1`, på Wickmarket, i gränden i rad 1 och i butiken. På varje plats `tp …; sleep 15; lantern lit; sleep 15; lantern away`. En gång som det är och en gång
med `CATHEDRAL_LANTERN_SHADOWS=0`. `scripts/perf_places.py` visar platserna med `(lantern lit)` för sig. Gränsen är 0,2 ms per plats för nya saker, men lyktan får kosta mer när den
är tänd, och det är Rasmus som säger hur mycket. Släckt eller i bältet ska den inte kosta något.
