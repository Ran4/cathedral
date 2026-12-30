Status: 2026-12-30 · I develop sedan 39. Vecket i gatstenen, trappans fogar och skarven vid Saint Maren är rättade i 51 och 52. Sett i spelet i båda städerna.
Terrassernas sten, den ljusare marken i skugga, stenarna som griper in i varandra vid gatans kant och de
starkare färgerna på vart femte hus finns i develop sedan 42 och är sedda i spelet.
Farten mäts natten till 2026-12-25.

# M12 · Gator och puts

Bilds genomgång (leverans 508) säger att två saker drar ned hela staden mer än någon enskild plats:

1. **Marken mellan gata och hus är bar brun jord.** I loren går stenen ända fram till väggarna,
   sliten och ojämn, med rännsten, skräp, halm och pölar.
2. **Putsen är för ren och för lika.** Samma ljusa beige på nästan varje hus. I loren är den
   mörkare, fläckig och lagad, och inget hus har samma ton som grannen.

Facit: `the_cut_001.png`, `cinder_row_001.png` och `the_tallage_001.png` under
`lore/inspiration_images/places`. Portar, bodar, skärmtak och skyltar är nästa steg, inte det här.

## Marken

Jorden, gatstenen, torgens hällar och The Cut ritas som förut av samma nät på samma höjder. Det nya
är ett gemensamt material (`assets/shaders/street_ground.wgsl`) som för varje bildpunkt frågar en
karta över staden vad som ligger där. En gata går då i ett med marken bredvid sig, och kanten på
hennes nät syns inte.

Kartan (`assets/city/streets_level.ktx2` och `streets_terraces.ktx2`, en bildpunkt per halvmeter)
görs av `scripts/gator/mask.py` ur planen, dörrarna och terrassernas murar:

| Var | Vad som ligger där |
|---|---|
| Gator och gränder, ut till husen längs dem | grov gatsten |
| Framför portar, längs bodar och krogar, runt torgen, The Cuts bankar | hällar |
| The Cut, hela vägen | stora hällar med lera i fogarna och fyra hjulspår |
| Där de två vagnarna går | två hjulspår i gatstenen, efter vagnarnas verkliga väg |
| Gångvägarna mellan husen, inne i kvarteren | gatsten, smalare än längs gatorna |
| Tanners' Slip, från vägg till vägg | nötta hällar i rader tvärs över, 0,5–1 m |
| Gårdar mer än 5,5–9 m från en gata, utanför stadsmuren | jord |
| Gatorna innanför stadsmuren | sten i mitten, jord på sidorna |

Där gatsten möter hällar är den högsta stenen av de två hel, så att de griper in i varandra upp till
en halv meter på var sida om nätets raka kant. Grundtonerna för gata, gård och torg står i shadern, och
gatans går över i gårdens tvärs över kanten.

Stenen är lagd i stycken på tio till tjugo meter, och i vartannat ligger bilden 58 grader vriden, för att den inte ska
upprepa sig längs gatan. Styckena möts också så, inom 30 cm (`stones_laid` och `off` i shadern). Till och med 51 gick en rak
lerfylld linje genom stenarna där, 5,8 km i gatorna i varje stad (leverans 1060). Greppet tonas ut mellan 12 och 35 cm mark per
bildpunkt, 10 till 25 m bort. I Tanners' Slip möts hällarna fortfarande i en rak fog där gränden svänger. Vyerna `pieces` och
`piecesnear` i `look.py` visar ett sådant ställe på River Cartway.

**The Cut** är lagd med stora hällar, två tredjedelar av ytan, och leran ligger i fogarna, i svackorna och längs
kantstenen. En brun hinna av det hjulen drar med sig ligger över mitten. Spåren är 24 till 34 cm breda, smalare
över en hård häll och bredare i fogarna, med lera i botten och uppkastad längs sidorna, och efter regn står
vattnet i dem. Vid de stora portarna är banken upptrampad till mörk jord 2,6 m ut, vid de andra portarna och
bodarna 1,5 m och i gränden norr om Z 105 en meter. Under lasterna på östra sidan ligger lite spill. Allt räknas ur platsen, så det finns ingen skarv mellan gatans bitar och inget nät eller någon höjd
är ändrad.

**Portarna och bodarna i öster**, 60 stycken på Crookneck Lane och två gator utan namn (`bellfounder_spur` och `maren_to_bell`), har upptrampad jord och
strö framför sig, 0,9 till 1,7 m ut. Mitt i gatan ligger gatstenen kvar. De står i `scripts/gator/doors.tsv`: läge, bredd och
riktning ut. **Flyttas en port: ändra raden och kör `mask.py`.** Jorden ligger åt samma håll över alla bitar av gatan, för
ingen har lagt den.

**De andra vagnsgatorna** har spår där vagnarna går, och de går ihop med landsvägarnas i de två portarna.
`mask.py` läser vagnarnas vägar ur `round/cart_road.rs` och gångnätet, och skriver dem i kartans andra lager med hur
slitna de är. De är tydligast i en snäv sväng, där hjulen skrapar, och svagast på ett torg, där de inte går i samma
spår. Däremellan kommer och går de. I gatstenen är de bara en svacka, och stenarna syns genom hela spåret.

**Under Stone Gates valv** är marken vit av kalkdamm från stenbrottens lass (`lime_at` i shadern). Mest ligger i hjulspåren, sedan i
fogarna och längs väggarna, och stenarnas ovansidor har bara en hinna. Mellan tornen ligger det från vägg till vägg. In mot staden
följer det vagnarna och är borta tolv meter innanför tornen, ut mot landet efter tretton och en halv. Landsvägen där ute är ett
eget nät som shadern inte ritar, så där ligger kalken i hörnens färger (`lime` i `src/city/rye/land.rs`). I regn blir gatan grå sörja
utan glans, men landsvägen bara mörkare. Rutan står i `LIME_GATE` och ett prov håller den mot tornen. Med `CATHEDRAL_NO_RUTS` är också kalken borta.
**Ändras vagnarnas väg eller nätet: kör `mask.py`.** Hjulens avstånd är detsamma som vagnens (`TRACK`), och ett prov
håller ihop dem.

**Öppna ytor** (odlingar, gårdar och golven under det som står där) ligger i `scripts/gator/plots.tsv`, en rad per yta: namn, ägare, stad, mark och hörn.
Kolumnerna står i `plots.py`. Stenen, rännstenen, pölarna och hjulspåren slutar vid dem. I kartan får de avståndet fyra meter till gatans
kant och till vagnarnas väg, och där ingen vagn kommer nära säger kanalen för slitaget i stället vad marken är: 0 är vanlig mark, en halv är mark
utan pölar och 1 är grävd jord. **Shadern och de två bilderna måste därför bytas tillsammans.** `mask.py --plots` kontrollerar raderna på någon
sekund, och provet `the_stone_ends_at_open_ground` jämför bilderna med filen.

Skuggaren läser det lagret bildpunkt för bildpunkt och räknar själv övergången. Kortets egen filtrering går i 256
steg, och här är en bildpunkt en halv meter, så spårens kanter blev ett rutnät. Spårens skärpa går efter hur mycket av
marken en bildpunkt tar *tvärs över* spåret. Ser man längs gatan är det mycket mindre än på längden.
`CATHEDRAL_NO_RUTS=1` tar bort spåren och den upptrampade jorden, bara för mätning. Hällarna ligger kvar.

**Tanners' Slip** är lagd från vägg till vägg med nötta hällar i grått och gulbrunt, i ojämna rader tvärs över
gränden, och raderna vrider sig i kröken. Där finns ingen rännsten, och pölar står det bara i regn: hudarna ska
hållas torra. Damm och barkspill ligger längs kanterna. Formen står i `mask.py` (`SLIP`), i kartans fjärde kanal. Den
hör ihop med husen i `src/city/tanners.rs` och ska inte in utan dem.

Gatans nät ligger 5,9 cm över den bara marken och 1,2 cm över en gård eller ett torg, och runt varje nät går en kant
10 cm ut och 9 cm ner i det som ligger under (`hem` i `src/city/terrain_trial/land.rs`). Stenarna följde förut med
ner över kanten och började om på andra sidan. Mitt i en gata såg det ut som ett veck, en smal rand där raderna
kröks (leverans 954, punkt 5). Därför ritas all mark, kanten också, som om den låg i gatans höjd: varje sten ligger där
blicken möter den höjden, och mönstret går rakt över. Bara det som växer och samlas vid foten av en vägg står kvar
vid väggen, annars gled det in under den när man gick bakåt. Djupen står i `src/city/gator.rs`. Kantens bild går dubbelt så fort som
platsen, och på skillnaden ser skuggaren hur långt ner på kanten den är. Ett prov håller talen lika.

Smuts och halm samlas längs väggar, i rännstenen vid gatans kant och i fickor, och gräs växer vid
väggfoten. Rännstenen vandrar och är igentrampad här och där. Pölar står i den och blir fler när det
regnar. På natten lyser vattnet lika mycket som marken runt det, med eget
sken i materialet (`glow`). Annars vore pölarna svarta hål. Lyfter man i stället skuggljuset på dem speglas det också, och
de blir vita som snö. Vått och natt följer bilds regler (leverans 500): materialet läser
samma värden som `weather/materials.rs` räknar fram för dagens gatsten och hällar.

Mark i skugga var det mörkaste i staden, 22 till 24 av 255 (leverans 665). På dagen ger marken därför
tillbaka dubbelt så mycket av skuggans ljus, och lite till där den är fuktig. Stenens egen färg sänks så
mycket att mark i solen är som förut. Golv inomhus ändras inte.

På natten gäller det bara jord och lera, hällarna i Tanners' Slip och The Cuts gamla hällar, som låg på 4 och 10 av 255 i månskugga
(leverans 706). Där ger marken tillbaka så mycket av skuggans ljus som om den vore av en bestämd ljushet
(`DARK_EARTH` och `DARK_SLABS` i `street_ground.wgsl`), vilken färg den än har. Färgen sänks inte, för då
skulle lyktorna lysa sämre på marken. Annan sten är som den var, så länge den är torr.

Blöt gatsten var svart på natten, 4 till 5 av 255 mot 12 när den är torr (leverans 999). Nattens skuggljus är lika
starkt i regn som under klar himmel, så hela skillnaden är att regnet tar en tredjedel av stenens färg, och mer där vattnet
står. Materialet säger till skuggaren hur mycket av färgen som är kvar (`GroundKind::mirrors`, sista talet), och i mörkret
ger blöt sten tillbaka så mycket att den blir lika ljus som torr, aldrig ljusare. Det är två delar: det spridda ljuset, och
det som torr sten speglar mer än blöt (`mirrored`, räknat som Bevy gör, torr minus nu). Ljuset ligger i `glow` och
inte i `lift_dark`, för det senare tas igen i speglingen, och då skulle lyktorna glänsa svagare i en blöt gata.
Trappornas steg har samma. Jord, lera, The Cut och Tanners' Slip rörs inte av det. `look.py --night` räknar natten som
spelet: 5 och 12 vid Wool Gate i båda.

## Putsen och timret

* **En ton per hus** ur husets id: gammal vit kalk, grädde, ockra, grå kalk, umbra, tegeldamm, sot
  och grön jord. Listan står i `src/city/gator.rs`. Ockra, tegel och grönt är de starka, på vart
  femte putsat hus. Ungefär var tredje hus är omskött: ljusare och nästan helt.
* **Väder på väggen** (`assets/shaders/walls.wgsl`): puts som släppt eller lagats, rinnmärken under
  fönster och takfot, stänk från gatan. Putsen släpper mest nedtill och där vatten rinner. Hur
  mycket beror på husets ålder, också ur dess id.
* **Timret** får träets ådring och fyra åldrar, från tjärat till silvergrått. I dag är det helt svart.
* **Taken** får sex toner, sot, mossa på de gamla och nylagda pannor här och där. Skiffern är
  gråare än förut.

## Husens sten

Bottenvåningarna, grunderna och de hus som är av gråsten har en egen bild, `wall_stone.ktx2`, målad av `paint.py`
(`rubble`). De hade fältstenens. Den är gjord för 3,5 m men låg på 7 m av en vägg, så stenarna blev tre fjärdedels meter långa och suddiga
på nära håll. Bilden visar dessutom samma stenar två gånger åt varje håll, så de vita bland dem kom igen var 3,5 m (leverans
954, punkt 9). Den nya har stenar på 17 till 48 cm i ojämna skift, var femte delad i två låga, och ingen som man känner
igen. Den är i snitt lika ljus som den gamla, så husens toner gäller som förut. Den är ett eget material i staden, `CityMaterials::rubble`,
som skiljer sig från fältstenen bara i bilden och dess skala (`RUBBLE` i `src/city/gator.rs`). **Det som byggs till ett vanligt
hus, i väggens plan eller intill den, ska vara av `rubble`** och ha 7 m per bild som väggen. Terrassernas murar har kvar fältstenen, som där ligger i sin rätta skala.
`CATHEDRAL_COARSE_STONE=1` tar tillbaka den gamla på husen, för att jämföra två bilder.

## Terrasserna

I staden som klättrar har murarna, trapporna och räckena samma väder som husen:

* **Krön och trappor** är huggen sten. Varje hörn vet hur långt det är till stenens kanter (`edges` i
  `src/city/gator.rs`), så fogarna är mörka, kanterna rundade och nötta, och stolparna murade i skift om
  drygt tre decimeter. Varje krönsten har sin egen ton, med rinnmärken på sidorna och lav på toppen.
* **I trappor** ligger smutsen där plansteget möter nästa steg. Det översta steget möter inget, så där ligger
  ingen. Nerifrån är det smutsen man skiljer stegen åt på. Kantstenar i gatan och stolparnas fötter är mörka av fötter.
* **Trapporna upp till kyrkan** är huggna och lagda som de andra, av en blekare sten (`CHURCH_STONE` i
  `src/city/street_ground/steps.rs`). De hade kyrkans egen väggbild, vars skift är mycket lägre än ett steg, och då såg trappan
  flätad ut (leverans 954, punkt 8). De mörknar nu i regn som de andra.
* **Murarna** får stänk och smuts efter höjden över gatan på sin egen sida.
* **Räckena** är grå ek som husens timmer.

## Gränser

Inga höjder, noder, dörrar, kollisioner eller personer ändras, och `navigation.json` rörs inte. Båda
städerna. Inga nya ritanrop per hus, och högst 0,3 ms mer per bildruta i hela staden.

## Farten

Natten till 2026-12-25 kostade 39 omkring 1,2 ms mer per bildruta än 38, och en spak visade att markens,
väggarnas och hällarnas egna material var orsaken (leveranser 739 och 742). Renderaren arbetar i varje
bildruta en gång för varje sats av nät, och två material utan `#[bindless]` hamnar aldrig i samma sats.
Två saker är ändrade, och ingen av dem ska synas:

* **En grupp per sort.** `Ground`, `Walls` och Ilvanes `Flags` är bindless: 26 grupper blir 3. Sorterna är
  `Over<E>` i `src/materials.rs`, ett skal runt `ExtendedMaterial`. Det vänder ordningen på två tabeller,
  för annars läcker Bevy 0.19 minne varje gång vädret ändrar ett sådant material. Titta där vid byte av Bevy.
* **Färre material.** Markens elva skiljer bara i tal, så talen ligger i en tabell i ett enda material och
  nätets `MeshTag` säger vilken rad som gäller. Väggar som är lika i allt delar material. 27 material blir 14.

`CATHEDRAL_OWN_GROUPS=1` och `CATHEDRAL_OWN_MATERIALS=1` tar tillbaka var sin del i samma program, bara
för mätning. `CATHEDRAL_PLAIN_MATERIALS=1` ger staden dess vanliga material och är golvet att jämföra med.
Mätt i 45 (leverans 754): 0,65–0,81 ms tillbaka, allt av den gemensamma gruppen. Kvar till golvet var
0,45–0,79 ms. Kortets tid var densamma i alla lägen, så det är inte skuggaren som kostar.

* **En hörnlayout.** En sats är en pipeline, ett block av nätminnet och, utom i skuggorna, en grupp.
  Pipelinen följer sorten och vad nätets hörn talar om, i varje vy, också i solens fyra skuggor och en
  lyktas sex. Marken i staden som klättrar hade två layouter (tre med golvet vid Old Sluice), väggarna två
  och stadens vanliga nät två. Nu talar mark och väggar alltid om läge, riktning, två bildlägen och färg,
  och de vanliga näten har alltid färg (`in_one_layout`, `painted`). Det som läggs till är vad
  skuggaren ändå antog. `CATHEDRAL_OWN_LAYOUTS=1` tar tillbaka det.

* **Kläderna i en grupp.** Figurernas sexton klädmaterial är lagda genom `Over<E>` som gatorna
  (`Dyed` i `src/smart_actors/body/figures.rs`). Var sin grupp var 16 till 17 satser i vart och ett av
  huvudpasset och förpasset, och nu är det två eller tre (leverans 768, räknat ur koden).
  `CATHEDRAL_OWN_CLOTHES=1` tar tillbaka det. Vinsten i 778 är osäker åt båda
  hållen, för folkets skuggor kan ha saknats i en del av varven (leverans 793).

* **Tangenter bara under reliefer.** Packfilerna i `assets/places` har tangenter i alla nät.
  `src/city/tangents.rs` tar bort dem där materialet inte har någon normalkarta, så att näten delar satser
  med stadens vanliga. En fälla: Bevys skuggare vänder normalen på baksidan av ett `double_sided` material
  bara när nätet saknar tangenter. Sådana material får därför en kopia med `double_sided: false`, som
  följer regnet. `CATHEDRAL_ALL_TANGENTS=1` tar tillbaka det.

De tre senaste är mätta tillsammans i 46 (leverans 778): satserna blev 54 i stället för 96 i förpasset och
huvudpasset, men det gav bara 0,17–0,25 ms. Kvar mot 38 var kortets arbete med hörnen, 8,85 miljoner mot
6,99 i vart och ett av de två passen på Wickmarket.

* **En enkel form på håll.** `src/city/afar.rs` går igenom staden en gång när allt är byggt. Varje nät på
  minst 400 trianglar i stadens vanliga material, och terrassernas räcken, får en form till utan det som är
  för litet för att synas. De byter över 20 m, och då är ingen del av nätet närmare än 120 m. Varje sak i
  nätet förenklas för sig, längs sina egna axlar: hörn inom 25 cm blir ett, som står kvar där det stod, och
  ytor smalare än 10 cm faller bort om de inte ligger sida vid sida som brädorna i en vägg. Det som är
  bredare än 3 m åt två håll rörs inte. Skuggorna följer med, för Bevy låter solens kartor gå efter kamerans
  avstånd. Husväggarna, taken, Lanthorn och glaset är som förut. Den som gör en egen enkel form för nära håll
  frågar `afar::near_and_far`. `CATHEDRAL_FINE_EVERYWHERE=1` tar tillbaka allt, och
  `=2` bara de två punkterna härefter. Det som tonar bort längre ut, som karmarna, virket och luckorna, byter
  efter rutans plats och inte efter sin mitt, för det gör prickarna i toningen. Först hoppades de rutorna över
  om husen stod i ena hörnet (leverans 808).
  **En fälla i Bevy 0.19:** det som har ett `VisibilityRange` kan tappa skuggan från solen en hel körning, för
  renderaren kan mäta avståndet från fel vy (`bevy_render/src/view/mod.rs`, `lod_view_world_position`; leverans
  793). Med den här regeln har nästan alla stora nät i staden ett sådant avstånd, inte bara folket. Den behöver
  därför rättningen av det felet i samma bygge.
* **Marken i större stycken.** Den är skuren i rutor på två meter också där den är plan. Bortom 120 m slås de
  ihop där marken flyttar sig högst 1,5 cm (`src/city/afar/thin.rs`). Mer går inte: jorden, gårdarna och
  gatorna ligger bara 4 till 6 cm över varandra. Hörnen längs kanten av varje nät står kvar, så att det inte
  blir någon springa mot gatan eller grannrutan. Bytet är skarpt.
* **Husens snickerier säger själva vad som är smått.** Det som ritas i `MeshData::finely` finns inte på håll:
  spröjsarna och de vågräta smygarna i ett fönster, allt utom framsidan av bräderna över och under det,
  sidorna på korsvirket, och allt utom utsidan av en fönsterlucka. Ett fönster går från 36 trianglar till 6
  utöver glaset. De två lodräta smygarna är kvar, för utan dem ser man från sidan in i det ihåliga huset. En
  lucka som öppnas vid ett gripande syns bara röra sig på nära håll.

De tre är byggda i 47 men inte mätta än. Provet `the_city_is_drawn_in_fewer_corners_from_where_it_was_measured`
räknar trianglarna där farten mäts och har ett tak för varje plats. Taket är kostnaden och inte hur stor del
regeln tar bort, för den delen krymper ju fler platser som redan är lätta på håll. Faller det: leta i raderna
`AFAR_ROW` efter det som är nytt, och ge det en enkel form.

Med `CATHEDRAL_PERF` skriver loggen var femte sekund en rad som börjar med `[sets]`: hur många satser
renderaren har där spelaren står, i förpasset, i huvudpasset och i skuggorna.

## Att se på det utan att bygga

`scripts/gator/look.py` ritar en gata med spelets två shaderfiler, utan fönster och grafikkort.

    uv run --script scripts/gator/paint.py --png KATALOG
    uv run --script scripts/gator/mask.py --png KATALOG
    LP_NUM_THREADS=2 uv run --script scripts/gator/look.py UT --tex KATALOG T08 T14

`paint.py --only wall_stone` målar bara husens sten. `look.py --coarse` ritar husen med den gamla, och `--shaders KATALOG`
tar skuggarna från en annan version, för att lägga två bilder bredvid varandra.

Den ritar staden som klättrar, eller den platta med `--city level`. Murar, krön, räcken, trappor, socklar
och mark räknar `scripts/gator/terraces.py` ut på samma sätt som spelets kod. Det tar tre minuter första
gången och sparas som `terraces.npz` bland bilderna. Ändras murarna, trapporna eller marken: ta bort den
filen, och kör `uv run --no-project --with numpy python scripts/gator/terraces.py`, som jämför med
tabellerna i `scripts/terrain`. Skuggans ljus är inställt efter en spelbild av gränden vid Ilvane.

## Prov

`src/city/gator/tests.rs`: grannar skiljer sig, regnet rinner under varje fönster utan att väggen
får hål, varje vägg i båda städerna vet sin höjd över gatan, varje huggen sten vet sina kanter, ådringen
följer virket, kartorna stämmer med gator, dörrar och hus, och materialen följer regn och natt. Husens sten är
fältstenen i allt utom bilden. `src/city/street_ground/steps/tests.rs`: varje trappa är av en enda sort sten, och bara kyrkans är blekare.
