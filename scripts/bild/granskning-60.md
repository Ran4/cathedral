# Domen över bygge 60

2027-01-02. Alla 210 bilder är sedda: 147 i `353166f1` (del 1) och 63 till i `37d3d2ac` (den platta staden och lyktan i de tre stilarna), i `scripts/bild/natten-60/ut/bilder` på `claude/project-thread-crqpga`. Resten av del 2 hann inte köras. Koden i bilderna är `900ee048`. Varje fel är jämfört med develop, `88057a07`, och med `2baec60d` på `claude/project-thread-buru3p`, som är det som väntar på att gå in. Jag har bara tittat, räknat och läst kod. Inget är rättat eller provat av mig.

**Domen: 60 ligger redan i develop och behöver inte backas, men fel 1 måste rättas först av allt.** Den som sover en natt i sitt rum får en skärm som aldrig blir fri igen. Inget av felen 1 till 8 och 14 är rättat, varken i develop eller i `2baec60d`.

**Nytt från de 63 sista bilderna:** fel 14 (hud i lyktsken i stilarna), 15 och 16. Fel 3 och 4 syns också i den platta staden, där brädet i fel 2 däremot är helt. Avståndet i fel 4 är rättat.

- **Lyktan och kartan är godkända**, utom att lyktan bränner ut ansikten på nära håll (fel 4).
- **Kvarnspelet** går inte att spela i den klättrande staden så som det ligger (fel 2), och själva spelet är inte visat i bild.
- **Korpdrömmen** är godkänd i den gamla formen. Den nya i develop finns inte i de här bilderna.
- **Farten:** 60 är 0,80 ms långsammare än 59 överallt, gränsen är 0,2. Orsaken är rättad i `f3bed2b6`, som är med i `2baec60d`. Lyktan själv kostar 0,56 ms i mitten, kartan 0,06.

## Ska rättas, de värsta först

### 1. Öppningsbilden ligger kvar efter varje natts sömn
- **Ser man:** "Dayspring rings. You slept 12 hours", och över allt ligger bilden "THE CATHEDRAL OF IMPOSSIBLE LIGHT, The city wakes". Den går aldrig bort. I loggen vaknar spelaren 07:52:52, och bilden ligger kvar när skriptet slutar 35 s senare.
- **Bilder:** `rummet-klattrande/rum-drommen`, `rum-rycker-till`, `rum-morgon`, `rum-uppe`, `rum-krita`. Alla fem är helt täckta.
- **Orsak, läst i koden:** `paint` i `src/opening.rs` körs bara medan bilden är uppe (`run_if(is_up)`). När natten är klar målar den bilden helt täckande en sista gång, och i nästa bildruta sätter `go_on` i `src/sleep.rs` (steget `Waking`) `Opening::Gone` direkt. Då körs `paint` aldrig mer, och bilden blir kvar tills man laddar eller startar om.
- **Varför provet inte såg det:** `the_morning_is_saved_and_told_on_the_pillow` frågar bara om `Opening` är `Gone`, inte om bilden är genomskinlig.
- **Förslag:** låt `paint` köra en gång till när bilden blir `Gone`, eller låt den tona bort som vid starten. Lägg till ett prov som läser bildens genomskinlighet efter en natt.
- **Gäller inte** drömmen som startas med `dream` i ett skript: den går inte genom sängen, och där vaknar man rätt.

### 2. Kvarnspelet: högra halvan av brädet ligger under gatan
- **Ser man:** linjerna slutar vid mitten, stenarna till höger är borta och av en röd bricka syns bara en flisa.
- **Bilder:** alla `bradet-klattrande/*`, och `lyktan-klattrande/lykta-bradet-hand`.
- **Orsak:** `src/city/morris.rs` lägger brädet vågrätt, men The Cut lutar 8 till 9 procent i den klättrande staden (räknat ur bilden). I den platta staden är det helt (`bradet-platt/*`), så det är lutningen som är felet.
- **Förslag:** luta brädet, stenarna och platsen för handen med gatan.
- **Samtidigt:** stenarna är för ljusa. De vita är kritvita och de röda glöder, så att de ser ut att lysa av sig själva på kvällen. I lyktans sken har de röda nästan samma färg som brädet (`lyktan-platt/lykta-bradet-hand`).

### 3. Instrumenten lyser blått i den varma krogen
- **Ser man:** fiolen, stråken, gitternen, trummans skinn och tamburinen är blå eller grå, medan folkets kläder är varma.
- **Bilder:** `bandet-klattrande/band-*` och `bandet-platt/band-*`, alla närbilder. Tydligast i `bandet-platt/band-fiolen-70` och `band-flojten-70`.
- **Orsak, läst i koden:** det man har i händerna läggs ut för sig ("Tool at the work" i `src/smart_actors/body/at_work.rs`), men krogens ljus ges bara till det som hör till kroppen (`light_those_within` i `firelight.rs`). Instrumenten har kvar himlens ljus.
- **Gäller troligen också** redskapen i det nya köket och brygghuset i `2baec60d`, för de läggs ut på samma sätt. Inte sett.
- **Förslag:** låt `light_those_within` ta med personens redskap.

### 4. Lyktan bränner ut ansikten och kläder på nära håll
- **Ser man:** på lite drygt en meter är Ilses ansikte och röda klänning gräddvita. 78 procent av bildpunkterna på henne har rött 250 eller mer av 255. På 2,5 m och längre bort är folk fina.
- **Rättat avstånd:** jag skrev först 2,6 m. Dit ställde skriptet kameran, men hon gick emot den. Räknat ur huvudets och bältets storlek är det 1,1 m i den klättrande staden och 1,2 m i den platta.
- **Bilder:** `lykta-ansikte-1` i `lyktan-klattrande` och `lyktan-platt` (fel). `lykta-ansikte-3` och `kartan-kvall-klattrande/karta-lykta-hand` (rätt).
- **Det beror inte på väggarna:** i den platta staden står hon mitt på torget och bränns ut lika mycket.
- **Orsak, läst i koden:** lyktan dämpas bara när en vägg är nära (`walls_about` i `src/lantern.rs`, `dazzle` i `src/lantern/rig.rs`), inte för människor.
- **Förslag:** räkna också med den närmaste personen framför spelaren. Det är det avstånd man pratar på.

### 5. En mörk platta står i spelarens rum, bredvid sängen
- **Ser man:** en slät, brun skiva från golvet till 2,4 m, som skymmer målningen med solen, spiselhyllan och glöden i muren. Den skär av sängens huvudända. På kvällen är den svart.
- **Bilder:** `rummet-klattrande/rum-dag`, `rum-kvall`, `rum-lykta-*`, `rum-oppen-dorr`, och hela vänstra sidan av `rum-sangen`.
- **Orsak, läst och räknad:** det vanliga huset har ett fönster i väggen mot gården, och bakom varje fönster målas ett litet rum, 1,5 m djupt (`add_window_room` i `src/city/mod.rs`). Fönstret har mitten 15,87 m längs huset, så det lilla rummet går från 14,92 till 16,82 m och slutar 26,5 m in. Där står plattan i bilden. `loft::wall_up` i `src/city/hungry_ox/loft.rs` tar bara bort fönstren mot The Cut.
- **I `2baec60d`:** `paints_over_a_room` tar bort sådana för de elva nya rummen, men spelarens rum finns inte i den listan, och det bruna rummet slutar 12 cm före. Felet är alltså kvar.
- **Förslag:** pröva loftets rum (`ROOMS` i `loft.rs`) med samma regel, och låt ett prov titta efter målade rum i dem alla.

### 6. De som sover lyser orange, och täcket är svart
- **Ser man:** klockan 03:37 glöder ansiktena på Gude, Lise och Rohese i mörkblå rum, och täcket över dem är helt svart.
- **Bilder:** `rummet-sovande/rum-gude`, `rum-lise`, `rum-rohese`.
- **Orsak, läst i koden:** alla inomhus i Oxen får krogrummets fasta eldsken i huden (`GLOW` i `firelight.rs`), också på loftet där det är släckt. Täcket (`abed.rs`) får bara 3 till 10 procent av himlens ljus och inget annat.
- **Förslag:** låt skenet följa ljusen i rummet, och ge täcket samma ljus som sängen.

### 7. Det man ställer i rummet är nästan svart på dagen
- **Ser man:** det rena linnet på pallen ser ut som en hög kol. I lyktans sken är det ljust.
- **Bilder:** `rum-dag`, `rum-linnet`, `rum-bordet`.
- **Orsak, läst i koden:** allt som ställs ut i rummet (`src/smart_actors/keepsakes.rs`) får 10 procent av himlens ljus (`SKY_WITHIN`) och inget av dagsljuset genom fönstret. Det gäller alltså också spelarens egna saker.

### 8. Man ser genom sängens kant när man ligger
- **Ser man:** från kudden syns golvet och mattan mellan täcket och sängkanten, och de målade oxarnas vita horn hänger i luften.
- **Bild:** `rummet-klattrande/rum-pa-kudden`. Så är det varje gång man lägger sig.
- **Orsak, läst i koden:** brädan framtill saknar baksida (`skip="bud"` i `box_bed`, `scripts/hungry_ox/loft.py`), och ek ritas bara från framsidan.
- **Förslag:** ta bort `b` ur `skip` och packa om loftet.

### 14. Nytt: hud i lyktsken blir brandorange i Målad kalk och Blyglas
- **Ser man:** ansiktet på den som lyktan lyser på ser ut som en glödande mask, och handen som håller lyktan blir röd. Kläderna bredvid är rätt. I Original är samma kvinna på samma plats naturlig.
- **Bilder:** `lyktan-stilar/lykta-stil-3-nere` är värst, sedan `lykta-stil-2-hand` och handen i `lykta-stil-3-wickmarket`. Jämför med `kartan-kvall-klattrande/karta-lykta-hand`.
- **Orsak, läst och räknad:** `pigment` i `assets/shaders/art_style.wgsl` har en färg, `madder`, som håller röda tak och tyger röda i marknadens ljus. Hud i varmt ljus räknas som helt röd (1,00 av 1). Då sjunker det gröna i ansiktet från 156 till 104 i kalk och från 150 till 97 i glas.
- **Förslag, inte prövat:** låt `madder` börja senare när hela ytan är varm och ljus, eller mät hur röd ytan är mot ljuset runt den. Pröva med samma ansikte i dagsljus, så att röda tak och tyger inte tappar färg.

## Smått

9. **Siktet säger fel namn.** `dansar-1` visar Tobin men säger "Ede Fenn", `band-flojten-10` visar pipblåsaren men säger "Renna Fenn". De står intill spelaren, utanför siktet. I `lyktan-platt/lykta-ansikte-2` säger det "Ilse" när hon redan har gått förbi. Rättat i `216957d3`, som är med i `2baec60d`.
10. **Pratrutan klipps av bildens överkant** när man tittar ner på kartan: början av raden är borta i `kartan-klattrande/karta-rohese-svar`.
11. **På kartan täcker de orange fläckarna för oro namnet "The Wickmarket"** på dagen, och de minsta namnen går knappt att läsa i 1920x1080.
12. **Skylten vid den röda dörren** är till hälften gömd bakom stolpen, och putsen bredvid har en ljus trekant (`rum-licensen`).
13. **Korpdrömmen:** två vita, runda former syns i katedralens port (`rosen-01` till `05`). Det är dimma inne i kyrkan.

15. **Nytt: kartans namn är bleka i de två stilarna på kvällen.** Pappret bakom "The Lanthorn" är 1,7 gånger ljusare än bokstäverna i Original, 1,5 i Blyglas och bara 1,2 i Målad kalk. De små namnen går nästan inte att läsa (`lyktan-stilar/karta-stil-2`, `karta-stil-3`). Samma `pigment` ljusar upp bläcket och gör det orange.
16. **Nytt: fel ord för ljuden på krogen.** Klockan 22:30 inne på The Hungry Ox står det "You heard a stallholder cry their wares across the square" och "coins counted onto a market board" (`bandet-platt/band-fiolen-70`, `band-rorelse-4`). Bertrans disk räknas som ett stånd på ett torg och ropar var 75:e sekund (`crates/cathedral-sim/src/round.rs`, `market_cry`).

## Smak, inget fel
- `dansar-2`: dansaren håller båda armarna rakt fram, som en sömngångare.
- Vevlirans rem syns knappt, så liran ser ut att hänga fritt.
- En gavel väster om torget är mycket röd i drömmen (`racket`, `ras-07`).

## Godkänt
- **Lyktan:** den svarta gränden blir varm och läsbar 2 till 4 m fram och svag vid 10 m. Dimma, regn, butiken och Wickmarket är rätt, inget blir vitt. Den svänger när man går, ställs ner när kartan är uppe och kommer tillbaka. Lika bra i den platta staden, och ljuset finns kvar i Målad kalk och Blyglas.
- **Kartan:** i båda händerna, med läsbara stora namn, och den lyser inte av sig själv på kvällen.
- **Spelmännen:** alla fyra rör sig, händerna når instrumenten, inget går genom kropparna. Vevliran spelas och lyssnarna står inte i varandra.
- **Rummet i övrigt:** korridoren, dörrarna, väggen med oxen, målningarna, licensen och kvällen med lykta. De som sover ligger rätt i sängarna.
- **Korpdrömmen, gamla formen:** glasstaden över dimman, tornet som går sönder utan hål i resten, sakerna i näbben, flocken, rosen, fallet och att staden är hel när man vaknar. Fyra drömmar i loggen, inga fel utom ljudfilerna som saknas i ett tyst spel.

## Korpdrömmen mot develop
Flykten, korpens kropp, vingar och näbb, flocken, tornet och bon är omgjorda i develop sedan bilderna togs (`fa21c96c`). Jag har inget fel i drömmen att lämna vidare. Vingarna som ser ut som mörka knivar här är den gamla korpen. Den nya måste fotograferas innan den kan dömas.

## Inte visat, så inte dömt
- **Kvarnspelet:** ett drag, en sopning, ringen, motståndarens svar, och lyktan ställd bredvid stenen. Varje drag blev nekat, i båda städerna. Felet är skriptets: `stone` ställer kroppen 52 cm från kantstenen, men pollaren (21 cm) och kroppen (35 cm) behöver 56. Kroppen knuffas undan drygt 4 cm, och siktet hamnar på fel sten. Det gäller alla punkter nära pollaren. Förslag: stå längre ut och titta mindre brant i `over_the_stone` (`src/city/morris.rs`), och pröva det mot pollaren.
- **Första nattens dröm från sängen.** Skriptet la sig 19:18, men drömmen kommer bara mellan 20:00 och 04:30. Det är fel i körplanen, inte i spelet.
- **Morgonen i rummet och kritan på dörren:** täckta av fel 1.
- **Trappan till fots** (skriptet går rakt in i väggen och vänder inte), **Jonet i sängen** och **ett ansikte på just 1,6 m** (kameran hamnade i en vägg, och i den platta staden hade hon gått).
- **Att någon pekar på kartan.** Den tilltalade hade gått.
- **Själva raset och boet** i drömmen. Kameran tittar bort.
- **Den platta staden:** kartan, rummet och korpdrömmen. De raderna hann inte köras.
