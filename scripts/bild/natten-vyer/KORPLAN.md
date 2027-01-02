# En kort mätning av de överblivna skuggvyerna, på Rasmus dator

**Inte startad. Det är samordnaren som säger till,** och den körs samma natt som annat som ska mätas, för farten mäts högst en gång per natt. Den tar 23 minuter, och 5 till 10 för bygget före.

**Varför:** bygge 60 var 0,80 ms dyrare än 59 i mitten, på alla tretton ställen (`6fd3a9a1`, `../natten-60/ut/siffror-fart.md`). I koden är orsaken funnen: spelarens lykta brinner bakom öppningsbilden, och när den göms låter Bevy hennes sex skuggvyer vara kvar. Renderaren går sedan igenom allt som den gör för en bild en gång till för var och en av dem, i varje bildruta. `src/scene/spent.rs` tar bort dem, och `src/scene/spent/tests.rs` prövar det. I en liten scen på processorn försvann de sex vyerna, och bilderna var lika. Hur många ms det ger i spelet vet vi inte förrän det här är kört.

## Vad som mäts

Samma som i natten för 60: release, 1920x1080, 1 000 extra invånare, mitt på dagen, den klättrande staden, fyra varv, vartannat baklänges. Sex av de tretton ställena: `wickmarket`, `cut-mitt`, `gradine`, `tornet`, `valv-stone` och `oxen-inne`.

| Körning | Vad |
|---|---|
| `med` | `f3bed2b6444623aaf731de693c13367b0cb2aa4b`: develop `88057a07` och rättningen |
| `utan` | samma program med `CATHEDRAL_SPENT_VIEWS=1`, som låter vyerna vara kvar |
| `59` | `037416e1`. Bygget tas från 59:s natt om det är kvar |

`siffror-fart.md` svarar på tre frågor:

1. **Vad ger rättningen?** `med` mot `utan`. Väntat är omkring 0,8 ms mindre, överallt ungefär lika.
2. **Är något kvar mot 59?** Ger rättningen hela 0,8 ms är inget kvar av det som 60 kostade. `med` mot `59` säger vad develop kostar i allt, med gränsen 0,2 ms per ställe. Den bör vara under noll, för develop har också den snabbare simuleringen, som inte var med i 60.
3. **Var i bildrutan?** Tabellen sist, del för del. I 60 var det väntan på renderaren (+0,54) och `PostUpdate` (+0,26).

Överst står hur många vyer av lampor som gicks igenom. Det ska vara 0 i `med` och 6 i `utan`. Är det 6 i båda tog rättningen inte, och då säger resten inget.

## Så körs det

```sh
git fetch origin claude/project-thread-jnva7a
git checkout -b claude/natten-vyer FETCH_HEAD
git lfs fetch origin f3bed2b6444623aaf731de693c13367b0cb2aa4b 037416e1b952862208c0bf7366fad6ebf6679053
bash scripts/bild/natten-vyer/skicka.sh a
```

Vakten är densamma som i `../natten-60/KORPLAN.md`: inget går utanför 01:00 till 08:25, inte när någon sitter vid datorn, och en fil som heter `STOPP` i den här mappen stänger allt. Bryts det: samma kommando med `b`, så fortsätter det där det slutade.

Lämna sedan `siffror-fart.md` och loggarna på grenen:

```sh
mkdir -p scripts/bild/natten-vyer/ut
cp /home/ran/tmp/cathedralbevy/nattvyer/ut/siffror-fart.md scripts/bild/natten-vyer/ut/
git add scripts/bild/natten-vyer/ut && git commit -m "What the spent shadow views cost" && git push -u origin claude/natten-vyer
```

Radera inget. Skriptet är provat i molnet med låtsat spel och nattens riktiga loggar från 59 och 60, inte på datorn.
