Status: 2026-12-31 · **Klar i develop sedan 51:** fronter runt Gradine och varierade tak, sedda i spelet i båda städerna. Taken kostar 0,0 ms vid TK05 och 0,2 vid TK07, och gränsen är 0,3 (mätt om 2026-12-31).

# M1A · Hus som bildar olika gaturum

Texten från 2026-12-19 skrevs före terrasserna och fronterna och bad först om en inventering av alla vanliga hus. Den behövs
inte längre: räkningen nedan säger var arbetet gör nytta.

**Räknat 2026-12-26.** Staden har 1 043 vanliga hus med fyra hörn. 178 av dem har en front, på tio gator. Alla 1 043 får sitt
tak ur samma funktion, `add_building_roof` i `src/city/mod.rs`: ett rakt sadeltak med en skorsten, ibland två.

## 1 · Fronter där folk går, närmast katedralen först

Samma verktyg och samma regler som på de andra gatorna, se [M5A](M5A_ostra_husrader.md).

| Ordning | Gata | Passager per dag | Hus utan front | Vad som syns |
|---|---|---:|---:|---|
| 1 | `fabric_south_cross`, längs Gradines norra sida | 119 | 16 | husen bredvid torget: finare, med knoppar, spetsiga fönster och fanor |
| 2 | `fabric_way`, den övre delen vid katedralen | 80 | 11 | stenhuggarna och muraren. De första 55 metrarna från Stone Gate är [M10A](M10A_norra_portstrak.md) |
| 3 | The Cut, båda ändarna, den vid Chain Bridge först | 51 | 21 | |

**De släta långsidorna** där en front slutar tas med: några bjälkar till. Först den som syns från Chain Bridge (`T14`).

**Godkännande.** Förhandsbild av den första gatan till orkestratorn före koden. Därefter samma väg som de andra gatorna: räknade
regler, prov, bygge, bilder ur spelet i båda städerna, och högst 60 000 trianglar och 0,2 ms per gata.

### Skrivet 2026-12-27: husen runt Gradine, stora trappan och övre Fabric Way

Gren `vertical/t10-gradine`. **Räknat och ritat i Blender. Inte byggt, inte sett i spelet, farten inte mätt.**

| Fil i `assets/places` | Vad | Väggar | Trianglar nära | På håll |
|---|---|---:|---:|---:|
| `fabric_south_cross` | gatan längs torgets norra sida, tre meter lägre | 16 | 47 276 | 2 959 |
| `gradine` | sidorna som tre av husen har mot torget | 5 | 15 839 | 927 |
| `great_stair` | husen vid stora trappan, från Wickmarket upp till krönet | 8 | 14 829 | 729 |
| `fabric_way_upper` | Fabric Way ovanför tanners del | 10 | 27 701 | 1 554 |

**Det som är nytt mot de andra gatorna**

- **Finare hus runt torget** (`scripts/tally/chapter.py`): mörk ek, knoppar på gavlarna, spetsiga fönster, små snidade bågar under dem, burspråk med egen spira.
- **Fronter på flera väggar av samma hus.** `omb_f0059`, `f0421` och `f0423` har tre, för de syns från alla håll. Där väggen inte bär en front får den några bjälkar (`scripts/tally/sides.py`).
- **Putsen har stadens egen färg för huset** (`city_wash` i `fronts.py`), så att man känner igen det. De äldre gatorna har kvar sina kalkfärger.
- **Fyra fanor på torget** till vardags. På Bellday hänger det också stora fanor på stänger längs trappan, se [M1D](M1D_fanorna_vid_trappan.md).
- **Elva lyktor** och nio i bodarna, släckta klockan 21 som de andra. Boden under en lykta har mer och ljusare varor än de andra, och bröd, tyg, krus, ostar, tenn eller
  frukt efter vad huset säljer (`scripts/tally/stock.py`). Det gäller alla gator.

**Vem som bor där, och vad som syns**

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0418` | Jonet Kett, bencher | bänkens lilla fana |
| `omb_f0420` | Aubin Rasp, ljusstöpare | ljus i par |
| `omb_f0426` | Clemence Pike, bencher, de licensierade pilgrimsbäddarna | nyckel på skylten, priserna i krita vid dörren |
| `omb_f0428` | Conny säljer fisk | torkad fisk |
| `omb_f0429` | Jonet Pike i stenbrottet | en sten i lyftbommen |
| `omb_f0430` | Tobin Tarn bär hudar | våta hudar över en stång |
| `omb_f0421`, `omb_f0427` | handelshus, ingen bor där | pilgrimsmärken av tenn på mörkt tyg |
| `omb_f0059` | handelshus, ingen bor där | ljus åt dem som går upp till katedralen |
| `omb_f0073`, `omb_f0074` | Gile Fitch och Gude Marle, stenhuggare | mallar hos Gile, klubbor och mejslar hos Gude |
| `omb_f0080` | Bertran Brant, murare | vattenpass och lod |
| `omb_f0079` | Ewart Brant, vaxarbetare | vaxkakor på snören |
| `omb_f0081` | Ansel Dask, ugnsdräng | eldjärn |

**`omb_f0059` har två våningar i stället för fyra** (orkestratorn 2026-12-29), så att man ser rosfönstret från Wickmarket. Ingen bor där. Takfoten är nu 6,75 m
och nocken 10,20. Höjden står i `LOWERED` i `scripts/generate_top_down_map.py`, för annars kommer de fyra våningarna tillbaka nästa gång kartan görs. Näten, golven och
grannarna är orörda. Nocken skymmer fortfarande rosfönstrets nederkant.

Så mycket av det är fritt, räknat med strålar i Blender med dagens katedral och fronter i den klättrande staden:

| Plats på torget | Förut | Nu |
|---|---:|---:|
| mitten (−10,5; 243) | 24 % | 79 % |
| (−17,4; 248,4) | 0 % | 89 % |
| (−10; 262) | 52 % | 100 % |
| södra kanten (−24; 262) | 8 % | 100 % |
| nära trappan (−8; 232) | 62 % | 76 % |
| nära trappan (−11; 230) | 6 % | 12 % |

En våning till hade skymt mer än hälften från mitten.

Kupolen syns bara lite över västfronten från torget, vilka hus som än står där.

### Skrivet 2026-12-27: The Cut vid Chain Bridge

Filen `cut_to_chain_bridge`, sju hus: 18 556 trianglar nära och 1 324 på håll. Gren `vertical/t10-51-ihop-2`. **Inte byggt.** Här bor fyra
som arbetar med tyg, i var sitt hus, och det syns:

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0027` | Osanne Pike, väverska | tre långa stycken nytt tyg från en bom under gaveln |
| `omb_f0026` | Rohese Brant, sömmerska som väntar barn | två skjortor och en mycket liten på en stång |
| `omb_f0028` | Havise Vell, sömmerska i lära | en filt som ska torka före aftonringningen, och en sax på skylten |
| `omb_i0572` | Hamel Quern, 16 år, sömmare | hosor i par |
| `omb_f0029`, `omb_f0030`, `omb_i0326` | handelshus, magasin och verkstad, ingen bor där | våg på skylten, bal, korg och fat i bommarna |

Den släta långsidan på `omb_f0031` har fått bjälkar.

**Rättat på alla gator:** i den enkla formen på håll var gavlarna nästan svarta, och under branta tak såg man himlen. Båda felen satt i
`scripts/tally/far.py`.

### Skrivet 2026-12-27: The Cut vid Old Sluice

Filen `cut_to_old_sluice`, fjorton hus från torget vid Maren's Green till slussen: 30 922 trianglar nära och 1 815 på håll. Samma gren. **Inte byggt.**

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0051` | Gude, 66 år, säljer örter | knippen på tork: sju stora under gaveln, mellan fönstren, och en rad under utskjutet |
| `omb_f0053` | Sibbe Skell, 15 år, i lära hos sin mor Averil i rökeriet | ål uppträdd på kluven vass |
| `omb_f0023` | Renna Ashe, daglönare | inget yrke syns |
| `omb_f0021`, `f0050`, `f0054` | krogar, ingen bor där | stop eller fisk på skylten |
| `omb_f0022` | krog, ingen bor där | fat i bommen |
| de andra sju | magasin, verkstäder och handelshus | rep, korg, bal och fat i bommarna, en våg på skylten |

Därmed har alla vanliga hus längs The Cut en front. Kvar som de var är bara hus med egna namn, som Alder Moorings.

## 2 · Taken

Från Gradine, Bellstand och de stora trapporna ser man ner på taken. Där ska de sluta se ut som klossar: kvistar med lucka på
magasinen, tvärgavlar och fönsterkvistar på handelshusen, avvalmade gavlar, nockar som svackar lite och skorstenar i grupp.

**Krav (bild, 945):** ingen nock högre än i dag, inget tak som sticker ut genom grannens, regnet slutar vid de nya ytorna, och
den enklare formen på håll (`src/city/afar.rs`) har samma siluett. Först ett prov med tio till femton hus som syns från Gradines
kant, med samma vy före och efter.

## Det som utgår

Indragna bottenvåningar och flyttade fasader, eftersom näten är frysta. Högre hus, efter användarens beslut.
