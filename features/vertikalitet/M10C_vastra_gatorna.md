Status: 2026-12-31 · **byggt och provkört i molnet, ritat i Blender och ur stadens färdiga former. Inte sett i spelet, inte mätt.** Ligger ovanpå bygge 56
(`07245f0a`).

# M10C · Gatorna från västra muren till Wickmarket

M10B gav husen innanför Wool Gate sina fronter och sparade tre gator där få går: `wick_north`, `west_residential_1` och `west_residential_2`. Här får de vanliga
husfronter, och sex av husen en egen sak som hör ihop med den som bor där.

## Vad som saknades

Kontrollerat mot koden i 56, för listan i M10B var äldre än `west_field` (54).

| Gata | Före | Nu |
|---|---|---|
| `wick_north`, från muren till Wickmarkets norra sida | inga fronter | 17 hus, 18 väggar |
| `west_residential_1`, från Wickmarket söderut | inga fronter | 6 hus |
| `west_residential_2` | alla utom ett hus hade fått front med `west_field` | det sista, `omb_f0241`, två väggar |

Det blir 21 hus och 26 väggar, för tre av hörnhusen står i två av filerna.

**`omb_f0219` har ingen front.** I den klättrande staden ligger gatan 1,16 m över husets golv, så en front skulle hänga 0,54 m för lågt över den som går där.

## Hus, vem, vad

Personerna, deras hem och deras vanor är **lästa** (`assets/world/homes.json`, `lore/characters`). Sakerna är **påhittade**.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0220` | Gile Bram, kokar mat åt folk och har burit hinkar vid en brand. Han säger att en täckt eldstad är förnuft | **En ugn av sten utanför huset,** en trumma på konsoler med eget tak av hällar, och röret går upp mellan de två gavlarna. Bänkens märke bredvid |
| `omb_f0222` | Clemence Rud, vekmakare | **Översta våningen är öppen och full av vita vekar** på tork, på båda väggarna mot gatan. Vinden tar alla åt samma håll. Den sista stången är nästan tom |
| `omb_f0228` | Cobb, 14, vid spannramarna. Fadern Warin Bluehand färgar, modern är Rohese Skell | **En egen kammare av ribbor under gaveln,** med faderns blå tyg för öppningen och en repstege som är upprullad |
| `omb_f0224` | Jos Mere, handlar med mat och kör varor. Hans papper är kända för att vara snyggare än lasterna | **Ett prydligt paket med sigill i lyftbommen,** och nertill har en tunna glidit ut ur det. Bänkens märke bredvid |
| `omb_f0235` | Nan of Salorge, kock | **En blank kopparkittel** i lyftbommen |
| `omb_i0467` | Sibbe Rusk, handlar och ammar ett barn, och lyssnar efter det | **Ett hörrör,** en stor tratt vid barnets fönster med ett rör ner till disken |

De andra husen har vanliga fronter ur gatornas verktyg: bod, balkar, burspråk, luckor, varor i bommen. Ingen av dem lovar ett yrke som ingen där har. Ett krus hänger vid
`omb_f0218`, som står som krog i planen.

**Mot granskarens lista över samma idé två gånger** (`scripts/bild/granskning-55.md`): vekarna är det enda galleriet med vitt som hänger tätt, och tvätten i `river_west_lane`
och hos Lise Pike är breda lakan. Tunnan, balen och korgen i bommarna finns på andra gator också. De är bakgrund, och paketet och kitteln finns bara här.

## Hur det är gjort

* **Det egna:** `scripts/tally/westside.py`. **Husen:** `WICK`, `RESERVE` och `LOFTS` i `scripts/tally/streets.py`. **Marken:** `scripts/tally/ground/`.
* **Tre små tillägg i gemensamma filer:** `fronts.py` känner paketet och kitteln, `lane.py` känner vekarna, och `opposite.afar` ritar det som ett hus har lagt i `h.simple`.
  De 75 andra raderna i `streets.STREETS` ger samma former som förut (`prov/samma.py`).
* **Inga hinder.** Allt som sticker ut hänger minst 2,6 m över gatan eller ligger plant mot väggen, och det som en vagn kör under hänger 3,5 m upp. Räknat i båda städerna:
  minst 2,63 m och 3,76 m. Gångvägarna bakas inte om.
* **Ingen ny materialsort, ingen ny textur, inget högre hus, ingen ny person.**
* **Enkel form** från 92 m från mitten av varje bit, med ugnen, vekarna, kammaren, paketet, kitteln och hörröret.
* **Spak:** `CATHEDRAL_NO_FRONTS=wick_north,west_residential_1,west_residential_2`.
* **Packa om:** `blender --background --python scripts/tally/pack.py -- --fronts GATA`, och sedan `scripts/tally/feet.py GATA`.

## Räknat

| Fil | Nära | På håll |
|---|---:|---:|
| `wick_north` | 36 330 | 2 057 |
| `west_residential_1` | 14 082 | 723 |
| `west_residential_2` | 4 702 | 272 |

Hela staden, i spelets egna prov 2026-12-31, med gatorna och utan dem (spaken):

| | Utan | Med | Gräns |
|---|---:|---:|---:|
| Från Wickmarket, trianglar | 2 840 902 | 2 838 206 | 3 230 000 |
| Från The Cut, trianglar | 1 988 406 | 1 990 584 | 2 320 000 |
| Meshar | 3 934 | 3 982 | 5 000 |

Från Wickmarket blir det färre, för där syns fronterna i sin enkla form, och staden ritar inte längre fönsterkarmarna och timret som satt på väggarna bakom dem.
Dit man går nära kostar de däremot sina 36 000 och 14 000 trianglar.

**Prov i molnet:** spelets 1 855 vardagsprov och fem långsamma är gröna. Simuleringens egna prov är inte körda, för inget i den är ändrat.

**Krockar:** gatorna är ritade ur stadens färdiga former (`scripts/afar/look.py`), med markiser, tvättlinor, tunnor och tak. Inget av det går in i fronterna.

## Kameror

Höjden är över gatan, så raderna går i båda städerna. Morgonsolen når norra sidan av `wick_north` omkring 09:30.

| Vad | `tp` |
|---|---|
| Ugnen, `omb_f0220` | `tp 25.5 0.95 275.0 -119.6 22.2` |
| Vekarna, `omb_f0222` | `tp 97.0 0.95 271.5 59.4 20.8` |
| Cobbs kammare, `omb_f0228` | `tp 140.0 0.95 247.5 -59.0 16.0` |
| Paketet, `omb_f0224` | `tp 103.4 0.95 281.5 -42.2 14.7` |
| Kitteln, `omb_f0235` | `tp 102.5 0.95 304.5 -130.9 18.7` |
| Hörröret, `omb_i0467` | `tp 101.0 0.95 313.5 -150.0 12.7` |
| Gatan mot väster | `tp 112.0 0.95 259.8 105.3 3.6` |
| Från Wickmarket söderut | `tp 101.0 0.95 262.0 -169.6 3.5` |
| Loften, `omb_f0241` | `tp 194.5 0.95 254.0 120.1 14.6` |

## Kvar

1. Bilder ur spelet, dag, kväll och regn, i båda städerna.
2. Fartmätning: högst 0,2 ms per plats, med spaken ovan.
3. **När gatorna slås ihop med andra fronter:** kör `scripts/roofs/plan.py` en gång till (två minuter) i stället för att slå ihop raderna i `roofs.tsv` för hand. Här är 25 tak
   omräknade. Talen i `window_candles/tests.rs`, `gables` och `RULES` läggs ihop.
