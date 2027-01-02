# En kort mätning av de överblivna skuggvyerna, på Rasmus dator

**Inte startad. Det är samordnaren som säger till,** och den körs samma natt som annat som ska mätas, för farten mäts högst en gång per natt. Den tar 30 minuter, och 5 till 10 för bygget före.

**Varför:** bygge 60 var 0,80 ms dyrare än 59 i mitten, på alla tretton ställen (`6fd3a9a1`, `../natten-60/ut/siffror-fart.md`). I koden är orsaken funnen: spelarens lykta brinner bakom öppningsbilden, och när den göms låter Bevy hennes sex skuggvyer vara kvar. Renderaren går sedan igenom allt som den gör för en bild en gång till för var och en av dem, i varje bildruta. `src/scene/spent.rs` tar bort dem, och `src/scene/spent/tests.rs` prövar det. I en liten scen på processorn försvann de sex vyerna, och bilderna var lika.

**Vad datorn redan har sagt:** lyktans skuggor kostar 0,53 ms av de 0,80 också när lyktan hänger vid bältet (`353166f1`, `../natten-60/ut/siffror-lykta.md`). Rättningen själv är inte mätt. Simuleringen tog 0,12 ms till i 60 (raden `[engine pump]` i loggarna från `fart`), och den delen finns inte kvar i develop: där är simuleringen snabbare än i 59. Kvar är omkring 0,1 till 0,15 ms, mest i `PostUpdate`. I molnet klockades folkets system, kartan, lyktan, sömnen och drömmen utan spelet, i 59, 60 och develop: inget nytt system är dyrt, men det är ett fyrtiotal små, tillsammans omkring 0,1 ms på en molnkärna med klockorna inräknade. Staden, lamporna, skärmens lappar och ritningen var inte med. Körningarna i `system` säger vad som är vad i det riktiga spelet.

## Vad som mäts

Samma som i natten för 60: release, 1920x1080, 1 000 extra invånare, mitt på dagen, den klättrande staden, fyra varv, vartannat baklänges. Sex av de tretton ställena: `wickmarket`, `cut-mitt`, `gradine`, `tornet`, `valv-stone` och `oxen-inne`.

| Körning | Vad |
|---|---|
| `med` | `b9a0d1c97c94803e0c205201f2ed9ef8ce62e022`: develop `88057a07`, rättningen, och lyktan som inte ritar skuggor i solen |
| `utan` | samma program med `CATHEDRAL_SPENT_VIEWS=1`, som låter vyerna vara kvar |
| `59` | `037416e1`. Bygget tas från 59:s natt om det är kvar |

`siffror-fart.md` svarar på tre frågor:

1. **Vad ger rättningen?** `med` mot `utan`. Väntat är omkring 0,5 ms mindre, överallt ungefär lika.
2. **Är något kvar mot 59?** `med` mot `59` säger vad develop kostar i allt, med gränsen 0,2 ms per ställe. Den bör vara under noll, för develop har också den snabbare simuleringen, som inte var med i 60.
3. **Var i bildrutan?** Tabellen sist, del för del. I 60 var det väntan på renderaren (+0,54) och `PostUpdate` (+0,26).

Överst står hur många vyer av lampor som gicks igenom. Det ska vara 0 i `med` och 6 i `utan`. Är det 6 i båda tog rättningen inte, och då säger resten inget.

## Vilka system som tar tiden

Sist körs 59, 60 (`900ee048`, bygget från 60:s natt om det är kvar) och `med` två gånger till med `CATHEDRAL_PERF=systems`, på `wickmarket` och `valv-stone`: sex körningar på en minut var. Då klockas varje system för sig. Klockorna kostar själva, så de här körningarna jämförs bara med varandra.

`siffror-system.md` har de trettio system som skiljer mest, 60 mot 59 och `med` mot 59, i µs på sin egen tråd. Står de i båda listorna finns de kvar i develop.

## Så körs det

```sh
git fetch origin claude/project-thread-jnva7a
git checkout -b claude/natten-vyer FETCH_HEAD
git lfs fetch origin b9a0d1c97c94803e0c205201f2ed9ef8ce62e022 900ee0489d738e261fef0e4efd405c768c1204c9 037416e1b952862208c0bf7366fad6ebf6679053
bash scripts/bild/natten-vyer/skicka.sh a
```

Vakten är densamma som i `../natten-60/KORPLAN.md`: inget går utanför 01:00 till 08:25, inte när någon sitter vid datorn, och en fil som heter `STOPP` i den här mappen stänger allt. Bryts det: samma kommando med `b`, så fortsätter det där det slutade.

Lämna sedan siffrorna på grenen:

```sh
mkdir -p scripts/bild/natten-vyer/ut
cp /home/ran/tmp/cathedralbevy/nattvyer/ut/siffror-*.md scripts/bild/natten-vyer/ut/
git add scripts/bild/natten-vyer/ut && git commit -m "What the spent shadow views cost" && git push -u origin claude/natten-vyer
```

Radera inget. Skriptet är provat i molnet med låtsat spel och nattens riktiga loggar från 59 och 60, inte på datorn.
