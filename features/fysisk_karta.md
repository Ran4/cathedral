Status: byggd 2027-01-01 ovanpå bygge 59 (`037416e1`) på grenen `claude/project-thread-7ktlp3`, till bygge 60. Provad och ritad i molnet, inte sedd i
spelet än: se "Provat" och "Att se i spelet" sist.

# En karta i handen att peka på

Rasmus 2027-01-01: "istället för att kartan bara blir en overlay så blir det liksom en fysisk karta ... när man trycker på kartknappen
så tittar man ner lite på den riktiga fysiska kartan som har liksom en 3D-objekt i handen ... Och sen kan man då peka på grejer liksom
och då kan man typ visa det för andra på något sätt."

Det ersätter skissboken. Kryss och egna anteckningar på kartan behövs inte, det räcker att peka.

## Så spelar man det

1. **M** tar fram kartan. Blicken sänks en bit, och i vänster hand ligger ett pergament med staden ritad i bläck, belyst av samma sol och
   samma lyktor som allt annat. Staden fortsätter bakom den, och den man talar med syns ovanför kanten. **M** eller **Esc** lägger undan den.
2. Musen flyttar högerhandens pekfinger över pergamentet. Hjulet lyfter kartan närmare ögat. Man kan gå, tala i mikrofonen och skriva
   med Enter som vanligt, och se sig om med höger musknapp nere.
3. Det som fingret är över står vid fingertoppen. **Vänsterklick** lägger fingret där: namnet blir guld, och de närmaste inom fyra meter ser vart man
   pekar. Längst ner står vem som ser det, och tangenterna.
4. Nu betyder "här" något. "Vad är det här för ställe?", "Är du härifrån?", "Ska vi ses här till Lamplight?"
5. Fråga "Var ligger Bellstand?", så **pekar den andre på din karta**: en ring och namnet syns där, armen sträcks fram, och platsen är
   din att hitta till. Den som inte vet säger det.
6. Kommer ni **överens om att mötas** går hen dit när klockan är slagen, väntar i två timmar och hälsar när du kommer. Mötet syns som en
   liten bricka på kartan, med namn och tid. Kommer du inte minns hen det.

## Det som är valt

**Vad folk ser.** Den som har språkmodell, står inom 4 m och på samma sida om väggen ser kartan, högst de tre närmaste. Fingret betyder den
närmaste namngivna platsen (inom 25 m) eller "i närheten av" den. Andras hem nämns inte, det är inte kartans sak att peka ut dem. Ser man
fingret på en plats lär man sig vägen dit, som när någon berättar den med `tell_way`.

**Ord före fingret.** Ett stumt finger väcker den man står vänd mot först efter fyra sekunder, så att ens egen fråga hinner före och
svaret gäller båda. Lyfter man fingret innan orden har kommit fram från mikrofonen vet de ändå vad "här" var, om det låg kvar i en halv sekund.

**Två nya handlingar för folk.** `point_on_map` med en plats de känner till, bara när någon håller en karta framför dem. `agree_to_meet`
med en plats och en tid, nu eller vid en av dagens klockor från Kindling till Lamplight. Den finns medan kartan är framme och en speltimme
efteråt. Prompten nämner dem bara då, och är annars byte för byte den gamla.

**Mötet.** Ett möte per person, och det skrivs över av ett nytt. Folk går i god tid, så att de är där vid klockslaget. Utegångsförbudet,
häkte, order, mat och vatten går före. Den som är fängslad, lämnar staden eller har ett annat ärende på den tiden kan inte lova. Mötet
ligger i sparningen.

**Kartan är inte en sak i väskan.** Alla har den från början, den kan inte ges bort eller tappas. Den gamla platta helskärmskartan försvinner.
Minikartan i hörnet är kvar och göms medan pergamentet är framme. Uppe på pergamentet syns du som en röd prick med riktning, och stadsdelarnas
prat som förut. Felsökningsläget B behåller klicket som flyttar en.

**Namnen på kartan.** Torg, kyrkor, portar och de största gatorna står skrivna. Norr är fortfarande nedåt, som på den gamla kartan och
minikartan: båda skulle annars säga emot varandra.

**Händerna.** Spelaren har inga händer i dag. Kartan får två, gjorda av samma skript som folkets (`scripts/figures/hand.py`): vänster
runt pergamentets kant, höger med pekfingret ute. De syns bara med kartan.

**Nära väggar.** Allt som hålls är draget ihop mot ögat till 0,46 av sin storlek, hela tiden och inte bara vid en vägg. Det ser likadant ut i bilden och
når aldrig längre fram än kroppen själv, så inget går in i muren.

**Den andres arm** ritas med kartan, från axeln på den som pekar till fingret, i hens egen hud och ärm. Under tiden är hens egen arm indragen i axeln,
annars hade hen haft tre. Ligger platsen till höger på kartan är det vänster arm, så att den inte går tvärs över.

**Kartan är inte en ruta över skärmen.** Muspekaren släpps aldrig, så man går, talar och byter stil (Ö) som vanligt. Siffrorna, hjulet och högerknappen är kartans
så länge den är uppe. Dagboken, väskan och inställningarna öppnas inte över den: Esc lägger undan kartan först.

**Inte nu:** egna kryss, att ge bort eller köpa kartor, falska kartor, att någon annan drar upp sin egen karta, och att folk leder en dit.

## Var det bor

| Del | Fil |
|---|---|
| Vad fingret betyder, vem som ser, mötena | `crates/cathedral-sim/src/city_map.rs`, fältet `World.city_map` |
| Handlingarna, prompten | `actions.rs`, `assets/prompts/turn.j2`, `strings.toml` |
| Vägen till mötet | ett steg i `round.rs` direkt efter det daterade ärendet |
| Formerna: pergamentet, händerna, armarna, ringen | `src/map/rig.rs`, `scripts/figures/map_hands.py` till `assets/figures/map_hands.bin` |
| Tangenterna, fingret, orden, den andres arm | `src/map/held.rs` |
| Blicken ner | `look_down_at_the_map` i `src/controller.rs` |
| Pergamentets bild, för båda städerna | `scripts/draw_hand_map.py` till `assets/textures/hand_map*.ktx2` |
| Prova i spelet | `map point <plats>`, `map lift` i `CATHEDRAL_DRIVE` |

Sparningar från 59 går inte att ladda i 60. Kvarnspelet och rummet att hyra ändrar formatet samtidigt, så det blir ett byte för alla tre.

## Steg

- **M0** Specen, raden i TODO. Klart.
- **M1** Simuleringen: fingret, vem som ser det, prompten, `point_on_map`. Klart.
- **M2** Mötet: `agree_to_meet`, vägen dit, väntan, hälsningen, sparningen. Klart.
- **M3** Kartan i handen: pergamentet, händerna, blicken ner, fingret, mötesbrickorna. Klart.
- **M4** Den andres finger: armen mot kartan, ringen, namnet. Klart.
- **M5** Bilder och prov i spelet på datorn, med de andra i bygge 60. Återstår.

## Provat

I molnet 2027-01-01, utan att starta spelet och bara med den låtsade modellen:

- Simuleringen och det bakom den: 2 360 vardagsprov gröna, 0 röda. De långsamma: 65 gröna, 0 röda.
- Spelet: 1 840 gröna och 56 röda. De röda läser stadens fronter, bilder och ljud, som inte var hämtade ur LFS: grenen rör inga av de filerna och inget under
  `src/city`, `src/weather` eller `src/scene`. Kör hela sviten med allt hämtat vid hopslagningen.
- Egna prov: alla platser med namn ligger på pergamentet, fingertoppen ligger på platsen, det man pekar på är i bilden från 4:3 till bredbild, inget som hålls når
  utanför kroppen, och hela vägen från frågan till att någon står på mötesplatsen, även efter en sparning.

Bilderna i `/mnt/project-files/fysisk-karta/` är ritade i molnet, på processorn. Kartan, händerna, armen, orden och kamerans inställningar är spelets egna, och Wickmarket
och Rohese Skell är spelets former. Ljuset är satt för hand, marken har en annan bild än i spelet och allt som glimmar, disar eller rör sig saknas.

## Att se i spelet

Skriptet står under `map point` i `.claude/rules/CATHEDRAL_DRIVE.md`.

1. Går blicken ner och upp mjukt med M, och är det lätt att se den man talar med över kanten?
2. Går namnen att läsa på håll, och i mörkret vid en gatlykta?
3. Går fingret lagom fort med musen? Det går lika långt över bilden som en muspekare skulle ha gått (`move_the_finger` i `src/map/held.rs`).
4. Ser armen som pekar tillbaka rimlig ut från sidan, och när den andre är mycket kortare eller längre?
5. Svarar den riktiga modellen med fingret när man frågar efter vägen, och lovar den lagom ofta att komma? Det är bara prövat med den låtsade.

## Tillsammans med det andra i bygge 60

- Med kartan uppe har man inga händer över. E gör inget på kvarnspelet, C ritar inte med krita, och U öppnar inte ett skåp: väskan skulle annars ha lagt sig över kartan. O öppnar
  dörrar som vanligt, så att man inte fastnar, och H frågar om lov.
- Den som har lovat att komma till ett möte blir inte kallad till kvarnspelet, och löftet går före stenen i `round.rs`.
- Lyktan ställer ner sig själv medan kartan är uppe (`egen_lykta.md`).

## Känt

- I den plana staden går vägen från katedralens västra sida till några platser en omväg, för att närmaste hörn i vägnätet ligger åt fel håll. Det gäller alla ärenden, inte bara mötena.
- Den som möter upp står kvar i högst två timmar. Är man på väg men sen vet hen inte det.
