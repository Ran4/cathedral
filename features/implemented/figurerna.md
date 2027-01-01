Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41 (det sista). Kvar: bilder av nacken, händerna och kjolarna i 59:s natt.

Läget 2026-12-29: Allt i F1–F4 finns i develop: huvuden, kroppar, händer som gör något och hundarna (37–39), och huvudbonader, hud, axlar, byst och olika snitt per person (40, `3dca8d0`). Håret på barhuvade, flätorna och lindebarnet kom i 42. Hårets släta frisyrer kom i 43. Hållningarna, fotställningarna, skorna, bredden och nackens böjning kom i 52. Nackens skarv och kjolens foder kom i 54 och är i develop. Båda är godkända efter bilder ur spelet, men nacken är inte sedd på nära håll. Körningen för det är `scripts/bild/indata/nacke-nara.tsv`, och den är inte körd än. Mjukare händer, kjolar som faller olika och böjda knän vid arbetet är byggda ovanpå 58 för bygge 59, och inte sedda i spelet. Det som medvetet lämnas, och det som ser sämst ut, står sist.

# Figurerna ska se ut som människor

Användaren 2026-12-23: "karaktärerna ser fula ut (gjordes med en gammal opusmodell typ, whatever de
är fula). Gör så de ser mycket snyggare ut, proper modellerade (kanske med blender?) t.ex. är huvuden
nu typ utdragna sfärer med påklistrade ansikten liksom."

Så var det (`src/smart_actors/body.rs`): huvudet var en äggform med ett målat porträtt projicerat framifrån,
kroppen var stela delar i leder, och händerna var klossar.

## Vad som skulle komma

- **F1 Huvudet** (i develop, så här blev den nedan): riktigt modellerat med näsa, ögonhålor, ögonlock, läppar, käke, öron och nacke. De 38
  porträtten i `assets/textures/npc` är bra och behålls, så att alla går att känna igen, men formen
  under dem följer varje ansikte. Hår, skägg och huvudbonader som egna former.
- **F2 Kroppen** (i develop, så här blev den nedan)**:** axlar, midja, knän och riktiga händer med fingrar. Kläder med fall, veck, skärp och
  fållar för varje klädslag. Barn, kvinnor, gamla och kraftiga ska ha egna proportioner.
- **F3 Folkmassan** (i develop, kom med F1 och F2)**:** samma figurer på håll med färre trianglar, utan synliga hopp.
- **F4 Rörelsen** (i 37, så här blev den nedan)**:** mjuka leder i stället för delar som går
  isär, blinkningar och en mun som rör sig när någon talar.

## Krav

- Allt som figurerna redan kan ska fungera: gester, saker i händerna, haltande, sittande, blickar,
  fyllan, lyktor, bördor, barn på axlar, sorgkläder.
- Modellerna görs med skript i Blender som ligger i repot. Inget laddas ner. Binära filer i LFS.
- Inte långsammare än i dag med 1 000 extra invånare.
- Inga ändringar i simuleringen, och sparningar påverkas inte.

## Så är F1 gjord

- `scripts/figures/trace_portraits.py` mäter de 38 målningarna (ögon, näsa, mun, öron, hårfäste, käklinje) och skriver
  `measures.json`. `field.py` gör formen av måtten, `surface.py` nätet, `hats.py` huvudbonaderna och
  `paint.py` bilden runt huvudet. `build_heads.py` kör alltihop i Blender och skriver `assets/figures/heads.bin` och
  `assets/textures/npc/heads/head_XX.ktx2`. Målningarna `face_XX.png` är fortfarande källan.
- Varje huvud finns barhuvat och under hatt, i tre detaljnivåer (byts vid 10 och 32 m). Alla under hatt har samma
  skalle ovanför brynen, så att samma hattar passar alla.
- Hår och skägg hör till huvudet. Hårfärgen är målningens egen och lottas inte längre.
- Ögonen är egna ytor. Filen har med hur lock och käke rör sig, och det använder F4.
- `src/smart_actors/body/heads.rs` läser filen och väljer detaljnivå.
- Efter första bygget rättades halsen på det yngsta barnet, Ilses mungipa, fläckarna på kinderna snett från sidan och
  huvud 19, som såg sjukt ut.
- Farten med 1 000 extra invånare är densamma som före (median 10,8 mot 10,9 ms).

## Så är F2 gjord

- **Ett skinnat nät per person** på dagens leder (`BodyRig`: samma entiteter, vila och kedja). Lederna är tomma och
  nätet hänger på dem. Huvudet, hatten och två händer är egna stela nät, så en person ritas av 4–5 nät i stället för
  18–21. Det är antalet nät som bromsar, inte posen.
- `scripts/figures/clothes.py` skär kläderna, `cloth_paint.py` målar dem, `hand.py` gör händerna och
  `build_bodies.py` kör alltihop i Blender och skriver `assets/figures/bodies.bin` och
  `assets/textures/npc/clothes/`. `src/smart_actors/body/figures.rs` läser filen, klär på och väljer detaljnivå.
- **Sju klasser gånger man och kvinna**, i tre detaljnivåer (byts vid 14 och 40 m). Män går i skärptuckad tunika,
  kvinnor i lång kjol till ankeln, präst och notabel i fotsid klädnad med kåpa, hantverk och arbete i förkläde och
  uppkavlade ärmar, fattiga med lappar och trasig fåll. Vecken är riktiga former; smuts, sömmar och slitage är målade.
- **En neutral grå bild per klädslag.** Färgen på rock, ben och hud är ett tal på nätet (`MeshTag`) som
  `assets/shaders/clothes.wgsl` slår upp, så materialen blir 14 och inte 146.
- **Axlarna är sänkta och rundade och armarna hänger lite böjda**, olika löst för olika personer
  (`PoseDeltas::at_ease`). Allt som tar över en arm börjar och slutar i den hållningen. Den som bär långt tar kortare
  steg.
- **Kvinnor med linne på huvudet bär duk**, i två varianter efter lorebilderna: knuten i nacken (Ilvanekapellet), eller
  löst svept under hakan med en ände över axeln och ner på ryggen (Wickmarket). Den svepta ligger kvar på axlarna när
  huvudet vrids. Prästinnor bär alltid den svepta, flickor alltid den knutna. Männen har kvar mössan.
- **Alla huvudbonader har en enkel form** för den som står mer än 14 m bort, och skuggan i vecken följer med som färg.
- De som sitter har en egen kropp där kjolen ligger över låren, och Cobb en där höger smalben saknas.
- **Tre kroppsformer** i samma kläder och med samma bilder. Barn under tolv har ingen midja, rock till knäet eller vaden och
  inget förkläde. De med de tre bredaste ansiktena (7, 14 och 18, Conny bland dem) är kraftiga: mage och bredare rygg i
  nätet, och 5 % bredare i lederna så att händerna hamnar där kläderna är. De över 55 är lite framåtböjda och svänger
  mindre med armarna, och de över 65 mer.
- **Färgerna är dämpade** sedan första bygget, för spelets ljus drar fram dem: tyget 40 % gråare, linne och läder mörkare.
- **Bönehänder** (`idle_arms::Prayer`): handflata mot handflata och böjt huvud, för dem som står i resursen `AtPrayer`. Den
  som vet vilka som ber fyller den.
- Sillen i händerna är 30 cm lång och silvergrå (`hands.rs`, `herring`).
- **Ingen del är vänd ut och in.** Spelet ritar bara framsidan av en triangel men Blender visar båda, så ärmarna var
  ihåliga i det första bygget fast bilderna såg rätt ut. Provet `no_part_of_a_body_or_a_hand_is_inside_out` räknar
  volymen på varje del, och det finns ett likadant för huvuden och hattar.
- **Högst åtta personer byter form i samma bildruta**, de närmaste först (`figures::pick_detail`). Efter en förflyttning
  tvärs över staden ska alla byta på en gång, och renderaren får titta om på var och en.

## Sakerna i händerna och hundarna

- **Allt som bärs delar en grå bild**, `assets/textures/npc/things.ktx2`, med tre band: vävt ylle, ådrat trä och resten.
  `scripts/figures/thing_paint.py` målar den. `models::painted` i `hands.rs` väljer band efter färgens namn och lägger
  färgen över.
- **Färgerna är tvättade** på ett ställe (`worn`): mindre än hälften av kulören är kvar, och inget är riktigt vitt.
- Filten är ett tjockt vikt tyg i vågor i stället för tre klossar. Veden är krokiga pinnar och kluvna vedträn.
- Hundarnas päls har hår i tovor, och deras färger är tvättade på samma sätt (`dogs/coat_surface.rs`, `appearance.rs`).
- **Inget är en ren skiva, kub eller boll längre** (`hands/models/wares.rs`). Mynt, ölkruka, mugg, skål, gryta, äpple, ljus,
  brev, blad och bok ritades som grundformer, och krukan var en gul skiva på 36 cm. Alla har fått en form i verkliga
  mått: skålen är 16 cm, muggen 8, mynten 2,7. Den som säljer öl håller fram samma kruka som stamgästerna dricker ur.
- **Sakerna ligger på handen.** Hammare, kniv, nyckel, flaska, börs, rep och sill gick rakt igenom den. Säckarna hänger i en
  sänkt arm, som hinken. Räcks en säck fram går den fortfarande igenom handen.

## Händerna vid arbetet

De som har en plats i verkstäderna och hallarna (`round/at_work.rs`, `folket_arbetar.md`) har händerna där, när kameran är
inom 40 m. Koden är `body/at_work.rs`.

- **Fem rörelser:** spaden och hammaren beskrivs nedan. De tre första är järnet i elden med båda händerna på stången, arbete vid bordet med skärjärn eller sax, och händer som
  stryker över tyget. Rundan säger vem som gör vad och hur långt fram bordet är. `cloth_of` säger var på bordet tyget
  ligger för var och en i hallarna, mätt på modellen. **Den måste mätas om när något läggs om på borden.** I 50 fick två bord
  i hall 4 mössor och hosor, och händerna blev hängande upp till 28 cm över dem. I den klättrande
  staden följer borden gatan medan golvet går i steg, så höjden skiljer upp till 5 cm mellan städerna. Verktygen är
  `bordkarta.py` och `hallhojd.py` i `~/tmp/cathedralbevy/underlag/evidence/figurer/verkstad`.
- **Den som har ett bart bord framför sig** har ett eget tyg på det (`brings_cloth`, `p006h` och `p006l` i hall 5).
- **Platta händer** (`holding` i `hand.py`) ligger på tyget och glaset. Provet mäter det nät som ritas, inte en konstant.
- **Blicken** är på arbetet. Den som blir tilltalad tittar upp först, och sedan släpper händerna.
- **Den som går därifrån** har armarna med sig. De räknas från platsen bara medan kroppen är vänd mot den.
- **Verktyget styr händerna.** Dess rörelse räknas först, och armarna räknas ut från det. Därför glider aldrig en hand på
  skaftet. Når någon inte fram lutar hen sig längre, så lärlingen på tolv och den längsta smeden klarar samma bord.
- **Verktygen är inga föremål** och har ingen skugga. De ligger kvar på bordet eller i glöden när någon talar med den som
  arbetar, och tas bort först när spelaren är 60 m bort. Det man annars bär är undanlagt så länge.
- **Spaden:** Ewart Fitch gräver med böjda knän, lyfter upp en jordklump och kastar den på högen. Noll Fitch lutar sig på
  sin. **Hammaren:** Sven slår fem slag på järnet som vänster hand håller. Sedan sjunker hammaren ned vid sidan, mellan Sven
  och ässjan, och järnet lyfts och synas. De lägger inte ifrån sig redskapen när man talar med dem, utan vänder sig med dem
  i händerna (`keeps_hold`).
- **Penseln:** Rohese Sparr har en liten ruta på vänster handflata och målar blad på den med fyra drag. Sedan ser hon upp mot den
  stora rutan på staffliet. Penseln hålls som en penna, med den nypande handen ur `body/itch`. Mellan passen ligger båda på
  Jonets bord.
- **Den som väntar** har händerna i varandra, lågt framför sig eller bakom ryggen.
- **En sluten hand** (`gripping` i `hand.py`) håller om skaften. Samma hand bär kniven och hammaren, med tummen uppåt
  (`body/fists.rs`). Handflatan var öppen nedtill i alla händer med böjda fingrar. Den är stängd nu.
- Spak: `CATHEDRAL_NO_WORK_POSES=1`.
- **Ljudet av hammaren** görs i koden (`src/soundscape/anvil.rs`) och hörs 26 m. Posen säger när slaget faller. Det går
  inte genom `catalog.toml`, för då hör alla i närheten det och någon svarar.
- Kvar: ärmlinningen som man ser igenom när en handled är böjd.

Förhandsbilder ritas mot platsens riktiga nät med
`~/tmp/cathedralbevy/underlag/evidence/figurer/verkstad/arbete3.py` och `pensel.py`.

## Bördorna till bygget

Sju personer bär något från Coswald's Yard till katedralens norra sida (`arenden_mellan_klockorna.md`). Rundan säger vem som
bär vad (`Round::loads`). Koden är `body/loads.rs` och modellerna `hands/models/loads.rs`.

- **Tre bördor:** två plankor på vänster axel med handen om ytterkanten, en säck på ryggen med halsen över axeln och båda
  händerna om den, och ett ok med två hinkar kalk och en hand på varje rep.
- **Bördan hänger i bröstet, och det gör armarna också.** Därför sitter händerna rätt på alla, vilken byggnad de än har, och
  ingenting räknas om medan de går.
- **Ryggen följer med:** under säcken lutar de sig 22 grader och lyfter blicken. På långt håll syns samma hållning.
- **Bördorna är inga föremål.** Det de äger och annars bär är undanlagt så länge. Händerna blir tomma emellan, så att armen inte
  hoppar från det ena till det andra.
- **De går de sista stegen med den** och ställer ned den när inget steg har hörts från dem på 0,8 sekunder. Simuleringen
  säger aldrig att någon har stannat.
- **Den som ställer ned något bockar sig,** och bördan går till marken bredvid eller bakom dem, aldrig genom dem och inte där
  någon annan står. Okets hinkar går först och stången sist, var för sig.
- **Den ligger kvar** tills spelaren är 150 m bort. Nästa planka läggs på den förra och nästa säck bredvid, upp till tre.
- **Säcken, hinkarna och stången har egna modeller för marken.** Plankorna är desamma.
- Spak: `CATHEDRAL_NO_LOADS=1`.

Förhandsbilder, också av hur bördorna tas upp och ställs ned, ritas ur Rust-källan med
`~/tmp/cathedralbevy/underlag/evidence/figurer/verkstad/barare2.py`.

## Hur folk står

Förut stod alla likadant: fötterna isär, raka ben och armbågarna rakt ut, som om de hade ont i magen. Till bygge 52:

- **Fem vilohållningar för armarna** (`body/idle_arms.rs`): händerna löst ihop lågt framför sig, höger tumme i bältet,
  armarna hängande, armarna i kors och en hand om den andra handleden. Vakterna håller dem helst bakom ryggen, och Tobin
  har sina i ärmarna. Var och en har två egna ur en lista på fyra för sitt klädslag och byter ungefär en gång i minuten.
  I bältet är det alltid höger hand, för börsen sitter till vänster.
- **En hand som sluter löst om något** (`clasping` i `hand.py`). Den övre handen ligger om den undre, om handleden eller mot
  överarmen, och händerna öppnar sig innan de släpper.
- **Fem sätt att stå** (`body/footing.rs`): tyngden på höger eller vänster ben, ett steg isär, fötterna ihop och brett. Benen
  räknas ut mot fötter som står still, så att höften rör sig över dem. Förut gled fötterna ett par centimeter med höften.
  Var och en har två egna och byter ett par gånger i minuten, en fot i taget. Det börjar en dryg sekund efter att de stannat.
- **Bara den som står still.** Den som går, arbetar, sitter, haltar, dansar, bär en börda eller lutar sig mot en vägg har benen
  som förut. Den som har något i händerna står med rak bål. Längre bort än 120 m står alla rakt.
- **Bålen vrids inte**, för blickarna räknas från roten.
- **Bredden skiljer** med −5 till +6 procent. De som har en arbetsplats är undantagna, för deras händer är inpassade vid borden.
- **Fyra sorters skor** (`SHOES` i `clothes.py`): snörda, stövlar till vaden, låga och spetsiga, med läder i egen färg.
- **Kåpan ligger still på ryggen** när armarna går framåt. Förut följde den armen in i tuniken. Bålen är 22 mm smalare där
  kåpan döljer den (`tucked` i `clothes.py`, `Vertex::tuck` i spelet), och låren där tunikan döljer dem.
- **Måtten är räknade** på alla klädslag, kroppar och fotställningar (`nobody_stands_with_a_hand_or_a_leg_through_the_cloth`).

## Nacken

Förut vreds huvudet stelt i sin led, och den som böjde sig över ett bord fick halsens avhuggna bakkant ut ur kragen. Den som
vilade mot en vägg hade huvudet löst 9 till 15 cm framför bröstet. Till bygge 52:

- **Huvudet följer med halsen** (`neck_gives` och `bend_neck` i `body.rs`). Halsens nederkant böjer sig hälften så mycket som
  huvudet kring en punkt nere i kragen: 40 mm framåt och 25 ner vid 35 grader. Bakåt går den bara en tredjedel
  av vägen, för där är kragen. Det gäller alla som nickar, ber, arbetar eller ser på någon.
- **En inre hals fyller kragen** (`neck` i `clothes.py`): nedtill sitter den fast i bröstet, upptill följer den huvudet. Sedan 54
  har den varje huvuds egen nackton (`FACE_NAPE_TONES`, färgslag 5 i `clothes.wgsl`) och är smalare upptill, så att skarven
  inte syns på nära håll.
- **Mot en vägg böjs huvudet** (`bow` i `wall_rest/pose.rs`) så mycket att hatt och hår går fria, 6 till 23 grader, i stället för att
  skjutas fram. Den som bär slöja får ändå 45 mm.
- **Fingret som kliar i nacken** följer med ner till kragen, och handen vid Nålen följer ansiktet.
- Räknat för alla klädslag och kroppar: kanten ligger 3 till 20 mm innanför kragen
  (`the_neck_stays_in_the_collar_when_the_head_bends`). Den som ser rakt upp och samtidigt vrider sig kan ha den 17 mm
  utanför, mot 27 förut.

## Kjolen underifrån

Den som såg någon nedifrån i en trappa såg rakt igenom kjolen, för fodret innanför fållen är 11 cm högt och där ovanför
ritar spelet inga insidor. Sedan 54 har fodret ett tak (`skirt` i `clothes.py`), på nära håll och mellanhåll. Bortom 40 m finns
varken foder eller tak.

## Till bords i The Hungry Ox

- **Handflatorna ligger nedåt på bordet.** Förut var de vända uppåt och svävade ett par centimeter över det. Armbågarna går
  ut över bordskanten, och kjorteln följer låren i stället för att hänga rakt ner genom bänken.
- **Det finns fyra sätt att sitta**, och vem som sitter hur följer personens eget tal.
- **Ingen har handen i en skål.** Gästerna vet var kärlen står (`body/seated/ware.rs`, skriven av
  `scripts/figures/ox_ware.py`) och lägger handen på närmaste fria plats, annars i knät. Dukas borden om i
  `scripts/hungry_ox/room.py` ska skriptet köras igen.
- **Filtar, knyten och annat stort ritas inte** medan man sitter vid ett bord. Det gäller också det man har i vänster hand när
  det inte finns någon plats för handen.
- **Ingen bär lykta inne i krogen.** Den hängde genom borden när någon gick förbi.

## Så är F4 gjord

- **Mjuka leder** kom med det skinnade nätet i F2.
- **Alla inom 10 m blinkar** var tredje till var femte sekund, ibland två gånger i rad. Trötta och fulla har tunga
  ögonlock, och den som ber blundar.
- **Den som säger något rör munnen** så länge repliken varar: fyra, fem ojämna stavelser i sekunden med andhämtningar.
  Rörelsen följer inte ljudet. Munnen öppnas högst halvvägs.
- **Bara den finaste formen av huvudet kan röra sig** (två morfmål i nätet, `heads::calm`). Längre bort kostar det
  inget. `src/smart_actors/body/faces.rs` räknar ut lock och käke.
- Rörliga ansikten ritas av egna skuggarprogram. Därför ligger ett ansikte under staden från start, så att startbilden
  hinner vänta in dem.
- Blicken utgår från pupillerna, 0,69 m över figurens mitt. Förut var den 9 cm för låg, så folk såg lite över den
  de tittade på.
- **Händer som gör något har egna former** (`BUSY` i `scripts/figures/hand.py`, `figures::busy_hand`): pekfingret som kliar,
  nypet om en lus, två fingrar mot ögonlocket och handen under ett lindebarn. De finns bara i den finaste formen.
- Den som täcker ögonen vid nålsögat har handflatan mot ansiktet och tummen uppåt. Förut var det handens baksida.
- Den som kommer in för att be för händerna raka vägen till bröstet, inte via sin vanliga ställning.

## Så är 40 gjord

- **Sex snitt per klädslag och kön** (tre för barn och kraftiga): kjolar från 0,86 till 1,30 av den modellerade längden, rockens
  egna ärmar eller skjortans, kåpa, krage, förkläde, läderbälte, rep eller skärp, pung, och ärmar, kjol eller kåpa i den
  andra färgen. Tabellen är `WORN` i `clothes.py`. Den följer med i `bodies.bin`, så att Python och Rust inte kan säga olika.
- **Fortfarande ett nät per person.** Filen har varje kropp med allting på, och `figures::tailor` syr snitten när spelet
  startar. Det blir 588 nät i minnet i stället för 210. Vakten är med flit nästan lika klädd.
- **Vem som bär vad följer av `palette_seed`** (`figures::draw`) och är detsamma i varje körning. Sven, Conny och Ilse har
  alltid det första av allt, och de som arbetar sittande har det första snittet.
- **Huvudbonaderna har väv, sömmar och egna färger.** De delar en bild, `assets/textures/npc/hats.ktx2`, som `hat_paint.py`
  målar i millimeter på varje hatt. Brättet är tjockt som filt. De går genom klädernas material, så att linne, ylle och filt
  får en färg per person. Tre nya: halmhatt, tygrulle med snibb och öppen slöja.
  Slöjan bärs inte över kåpa eller krage, för då försvinner dess ändar i tyget.
- **Männen tar av sig hatten i Lanthorns skepp** (`idle_arms::hear_prayers`) och får den tillbaka utanför. Huvudet har redan
  en barhuvad form, så inget nät tillkommer. Kvinnorna behåller sina dukar.
- **Bål och ärm hänger ihop.** Bålen har två ärmhål, och ärmens första varv är hålets kant med samma ledvikter. En skjorta
  kommer fram under rockens invikta kant. Kåpan får sina ledvikter av tyget närmast under, och överarmen är smalare
  där kåpan döljer den. Armarna sticker inte längre igenom i vila, bakom ryggen eller på magen, men 10 till 30 mm syntes
  fortfarande med korsade armar och upp till 50 mm när en arm sträcktes rakt fram. Det är rättat till 52, se *Hur folk står*.
- **Händer och armar är målade**: knogar, senor, ådror, naglar och handens linjer i en liten bild för alla händer,
  `skin.ktx2` (`skin_paint.py`). Hudens färg tas ur de målade huvudena och inte ur porträtten. Ett barn hade händer som var en tredjedel
  mörkare än ansiktet.
- **Barhuvade har hår i lockar** (`scripts/figures/hair.py`): omkring 300 lockar per huvud. De flesta ligger i håret som
  smala band utan höjd, och syns bara i ljuset, för de tar sin färg ur bilden just där de ligger. De andra växer ut över
  hårfästet och tar färgen från håret bakom sig. På kvinnorna och de bakåtkammade är även stråna i bilden målade längs kamningen,
  in mot knuten eller flätorna (`combed` i `paint.py`). Männen har rufsig lugg, page, bakåtkammat eller lockigt, och tre är tunnhåriga. Kvinnorna har knut eller en
  fläta runt huvudet, och flickorna två flätor. Under hattar är håret slätt som förut. Ett nära huvud får ha 8 600 trianglar mot 4 500 förut och
  ett på mellanavstånd 1 700 mot 1 200, för hälften av dem är hår. På långt håll är inget ändrat.
- **De fyra mödrarna bär den öppna slöjan** i kapellet, samma som andra kvinnor har på gatan, och håret ligger slätt under den.
  **Lindebarnet** är modellerat (`scripts/animals/child.py`): korsade lindor, mössa och ett sovande ansikte.
- **De gamlas hår är grått.** Målningarna är bruna överallt, och två hade hår i hudens färg och såg flintskalliga ut.
- **Bysten är lägre och bredare**, och tyget faller från den i stället för att krypa in under.
- Huvudets bild upprepas runt nacken. Förut smetades en remsa där ut.
- **Lindan och stolan är tvättade** som allt annat som bärs, och stolan lutar efter prästinnans kåpa.
- **Talen som lottar snitt och hattar är valda** så att Renna får kåpan under stolan, Tobin bara handleder under sina manschetter
  och Osanne en duk som lämnar nacken fri. Prov vaktar det.
- `CATHEDRAL_BODY_LINEUP=6` ställer upp sex led kläder framför västporten i stället för ett.

## Händerna, kjolarna och knäna till bygge 59

Rasmus bad 2027-01-01 om arbete dygnet runt, och de här tre stod överst på listan över det som såg sämst ut. De är byggda i
molnet ovanpå 58 och sedda i bilder ur spelets egna former, **inte i spelet**.

- **Handen är ett enda skinn** (`near_hand` i `hand.py`). Förut stack fyra rör och en tumme in i handflatan. Nu är fingrarna
  och handen ett sammanhängande nät: knogarna är mjuka, det finns hud mellan fingrarna och tummen växer ut ur tumvalken. Det
  gäller alla sju händer på nära håll, också de som håller, nyper, kliar och välsignar. En hand har 1 040 trianglar mot
  1 120 förut. Måtten, hållningarna och bilden är desamma, så inget som läggs i en hand har behövt flyttas. Bara
  tummen på den hand som sluter löst står ett par grader längre ut.
- **Kjolarna faller på sex sätt** (`FALLS` i `clothes.py`): som de är modellerade, i täta pipor, vida och fulla, i djupa rännor, smala
  eller hopdragna. Några kvinnor som arbetar har kjolen uppfäst vid ena höften. Varje snitt i `WORN` har sitt fall, och det
  första snittet faller som förut. Vakten och den som har styvt förkläde skiljer bara lite. Spelet lägger fallet när det syr
  snitten (`Fall` i `figures.rs`), så att inget nät och inget material tillkommer.
- **De som arbetar står med mjuka knän** (`stance` i `at_work.rs`). Varje hantverk har sin ställning: ett långt steg mot
  ässjan, smeden som går ned i knäna vid slaget, den som stryker tyg med ena foten fram. Höften följer arbetet över fötter som
  står still (`Way::plant` i `footing.rs`, samma räkning som för dem som väntar). Av dem som står i rad har hälften andra
  foten fram. Ingen sko och inget knä går in i bordet. Den som målar och den som lutar sig på spaden har tyngden på ett ben.
- **Verktyg:** `scripts/figures/look.py` ritar händer, kjolar och arbetande utan grafikkort. De som arbetar skrivs ned av
  spelets egen kod (`figures/sketch.rs`, provet `pictures_of_the_work`), så det man ser är det spelet ritar.

## Farten

- **Bara den som är nära har en namnskylt.** Förut hade alla 519 en dold skylt och tre dolda prickar på skärmen, och
  B-lagret 94 dolda skyltar till. Bevy räknade om dem alla i varje bildruta. Skylten görs nu tre meter innan den kan
  synas och tas bort vid 45 m, prickarna är en enda uppsättning, och B-lagrets skyltar finns bara medan det är på.
  Spaken `CATHEDRAL_ALL_LABELS=1` ger tillbaka alltihop för mätning. Vinsten är inte mätt än.
- Wickmarket kl. 12 med 1 000 extra invånare: medianen är oförändrad med F2 (8,57 mot 8,62 ms), och grafikkortet
  likaså (2,11 mot 2,10 ms).
- Den 95:e percentilen var 0,86 ms högre i en omgång där två varv såg störda ut, och lägre i de två lugna. Det avgörs
  av nattens mätning. Ett varv prövas med
  `~/tmp/cathedralbevy/underlag/evidence/figurer/verkstad/toppar.py`.
- F4 läser om de nära huvudena varje bildruta. Det är inte mätt.
- De ojämna bildrutor som finns kvar kommer mest från simuleringen, se `jamnare_bildrutor.md`.

## Medvetet lämnat

- **Munnen följer inte ljudet.** Den rör sig så länge repliken varar, i egen takt.
- **Skinnen på folk utom synhåll är kvar på.** Att ta av dem sparar högst en tiondels ms, och går ordningen mellan två
  system sönder ritas folk på varandras leder. Koden finns i `fa765b0`, borttagen i `dd162f2`.
- **Ingen enklare fjärrkropp utan leder** och ingen snävare låda runt dem som står stilla. Båda väntar på att en mätning
  visar att de behövs.
- **Filten skär någon centimeter in i kjolen** hos en del kvinnor, och en vid ärm sticker ut 15 till 22 mm genom den.
- **Vedbördan kan sväva ett par centimeter** över axeln.
- **Barnens blick är ett par centimeter för låg.**
- **Väven är för tät på små saker** som hinkens handtag.
- **Handflatan går en dryg centimeter in i kroppen** när någon kliar sig i armhålan, som den alltid har gjort.

## Det som ser sämst ut än

I den ordning jag skulle ta det, efter förhandsbilderna till 40:

1. **Alla är lika långa** så när som på barnen. Längden bestäms i simuleringen.

Händerna, kjolarna och benen på dem som arbetar stod också här och är gjorda till 59. Fotställningen, skorna och bredden kom
till 52.
