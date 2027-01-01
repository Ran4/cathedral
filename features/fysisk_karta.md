Status: beslutad 2027-01-01, byggs ovanpå bygge 59 (`037416e1`) på grenen `claude/project-thread-7ktlp3`, till bygge 60. Inget är byggt än.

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
3. **Vänsterklick** lägger fingret på en plats. Platsens namn står under kartan, och de närmaste inom fyra meter ser vart man pekar.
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
svaret gäller båda.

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

**Nära väggar** krymper kartan och händerna ihop mot ögat, så att de inte går in i muren, utan att det syns i bilden.

**Inte nu:** egna kryss, att ge bort eller köpa kartor, falska kartor, att någon annan drar upp sin egen karta, och att folk leder en dit.

## Var det bor

| Del | Fil |
|---|---|
| Vad fingret betyder, vem som ser, mötena | `crates/cathedral-sim/src/city_map.rs`, fältet `World.city_map` |
| Handlingarna, prompten | `actions.rs`, `assets/prompts/turn.j2`, `strings.toml` |
| Vägen till mötet | ett steg i `round.rs` direkt efter det daterade ärendet |
| Kartan, händerna, fingret, blicken ner | `src/map/`, en rad i `src/controller.rs` |
| Pergamentets bild, för båda städerna | `scripts/draw_hand_map.py` till `assets/textures/hand_map*.ktx2` |
| Prova i spelet | `map point <plats>`, `map lift` i `CATHEDRAL_DRIVE` |

Sparningar från 59 går inte att ladda i 60. Kvarnspelet och rummet att hyra ändrar formatet samtidigt, så det blir ett byte för alla tre.

## Steg

- **M0** Specen, raden i TODO. (pågår)
- **M1** Simuleringen: fingret, vem som ser det, prompten, `point_on_map`.
- **M2** Mötet: `agree_to_meet`, vägen dit, väntan, hälsningen, sparningen.
- **M3** Kartan i handen: pergamentet, händerna, blicken ner, fingret, mötesbrickorna.
- **M4** Den andres finger: armen mot kartan, ringen, namnet.
- **M5** Bilder och prov i spelet på datorn, med de andra i bygge 60.
