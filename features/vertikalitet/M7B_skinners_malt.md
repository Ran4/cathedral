Status: Köad 2026-12-19 · ⟨par 35⟩ · KARTA REDO på `990f84a`. Endast kartläggning. Inväntar M1A, gränsprov och klartecken via M2 före formbeslut, mark och spelkod.

# M7B · Genom Malt Passage till Skinners’ Court

**Första leverans.** Rita i denna spec en gångkarta från nod 548 genom
mälteriet till 473 och tillbaka. Jämför
`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/skinners_court/skinners_court_001.png`
med ordinarie vyer i `/tmp/cathedral-vertical-20261219-smRFIY/dev`. Den mörka infarten ramar in en hög,
arbetande gård med tvätt, lyft, passagesida högt upp och en smal kyrkglimt.
Mät var övergången till ljus, det synliga arbetet och gårdens höga sida
skulle märkas från normal ögonhöjd. Beskriv hur själva rummet kan ändras.

* Följ K01 från (91 / 120) via K02 och sidodörrarna. Ta tvärsnitt
  vid båda mynningarna samt mitt på gården. Ange hus, nollbaserad kant,
  intervall från första hörnet, XZ, golv, fri volym, skugga, ståplatser
  och lastens svep. Mät den verkliga vägen under `named_malt_house`
  separat från huskroppens Y 3,80–11,20. Var kan en kärra vända eller
  stanna vid lyftet? För lång last ska fortsatt kunna gå via Fabric Way.
* K03 missar motivet. Ge M2 en bättre ansats, en obruten promenad i båda
  riktningarna och en sidoblick med start, kroppshöjd, blick och gångtid
  för nya före-vyer. Håll K04 (133,6 / 111) och en ny sned vinkel åt
  oberoende granskning. Kartlägg hur mycket av tornet som skymtar vid två
  sidosteg och var hela västfronten fortfarande ska dröja.

**Ansvar.** Skilj fasta mått från kommande väggliv och tak. Stanna före
Coswalds gård, kran, loft och grundytor A–D. Skydda 22–294, 24/606,
trafik, service, tvätt och funktionerna på vägen dit. Ange närmaste
beröring med M4B och lämna gemensamma hörn till M2. Ägaren följer
upp till verifiering och får efter beslut egna modeller och lokala prov
i `/home/ran/src/rust/cathedralbevy/src/city/skinners_court.rs` med motsvarande undermapp.
Ändra inga värdmoduler, kartor eller kameror. Inkoppling efter M3–M6
med M2:s kontroll av gång, möten, last, sikt, regn, kollision, sparningar,
kvällsljus, öppningar, LOD och kostnad.

## Gångkarta · underlag för avstämning 2026-12-19

**Pröva den höga arbetsgården på logesidan först.** I modellen ryms
två trappfötter och en passage under svängen. Med gången och tvätten inom
gården återstår cirka 6,5 m sol före den nya skuggan vid högdag. Alternativet
på lastsidan döljer stenbandet från K05_3 under mälteriet. Båda behöver M1A:s
huskarta, gränsprov med M4B, M8 och M2, beslut om golv och markexport samt
omprov efter M3–M6. Inga ytor eller former är tilldelade.

**Vad som syns nu.** Jag läste originalet i
`/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/lore/inspiration_images/places/skinners_court/skinners_court_001.png`.
Under den svarta överliggaren går det att följa händerna vid skinnet till vänster
och karet till höger. Ett barn hinner mellan dem. Sedan ser man den lägre linan,
en trappa förbi en upphissad hink, en högre täckt gång och ett litet ljust takgap.
Låt samma följd bli synlig i rörelse genom Ombreval. Ljuset kan falla på
skinnets skurna kant, våt sten och tornmuren. Ingen rosstråle eller annan
bekräftelse av ryktet. Behåll klockans silhuett vid Bellstand, Gradines lopp,
Eel Bridges egen övergång och Cinder Rows små öppningar. Här får öppningen
i stället vara ett fack där man når vågen från ena sidan och ser arbetet från den andra.

**Bildunderlag 2026-12-20.** Bildkatalogen i den ursprungliga uppdragsbeskrivningen
är historisk. För K01–K03, D01_1 och Y08 finns återställda M0-bilder i
`/home/ran/tmp/cathedralbevy/underlag/evidence/v7b/bildbas`. Bildnamn och kontrollsummor finns i
`/home/ran/tmp/cathedralbevy/underlag/evidence/v7b/bildbas/register.tsv`. Sökvägarna i registret avser tiden före flytten.
M7B:s kopia saknar gångloggar och bilder för Y06, Y07 och D04. Uppgifterna
om dessa prov är äldre anteckningar.

| Återställd bild från M0, spelkod `d0678bf` | Iakttagelse i gångvy |
|---|---|
| K01 · `/home/ran/tmp/cathedralbevy/underlag/evidence/v7b/bildbas/K01.png` | 08:02:01, dag 2, 520 aktörer. Kropp 0,902 och öga 1,552 vid 91/120, −98°/+6°. Mörk skiva under den långa fönsterlösa väggen. Brunnen ger riktning genom den. Den som springer över marken har nästan inget att springa mellan. |
| K02 · `/home/ran/tmp/cathedralbevy/underlag/evidence/v7b/bildbas/K02.png` | 08:03, 120/132, 34°/+8°. Tornställningen till vänster om kupolen bakom de låga gavlarna är värdefull. Dörrar och en människa ger skala. Svårt att känna igen yrket på förgrunden. |
| K03 · `/home/ran/tmp/cathedralbevy/underlag/evidence/v7b/bildbas/K03.png` | 12:43, 148/112, 78°/+5°. `felmotiv`. Bjälkar upptar nästan övre halvan. Genom remsan under dem syns husraden. Strålen till krönets mitt skär fasad 3 vid s 17,812, Y 7,449 inne i huset. Byt till förloppet K05_3 → K05_4. |

Urvalets tre bildhashar stämmer. K02 och K03 har bara kamerakommando.
K04 och det nya sneda motprovet är helt lämnade till M7A. M2 får jämföra
oberoende siktmått före godkännande. Läsaruppdraget är avskilt.

### Plan och snitt i köbasen `990f84a`

Meter, X/Z, +X norr, +Z väster. Y är absolut. Kantsiffra från noll, s i meter
från kantens första hörn. Underlag är stadsplanen i
`/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/lore/places/ombreval_buildings.json`,
gångnät, bitkarta, avtryck, skydd, områden, hem och ärenden i
`/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/assets/world` samt hur staden byggs på denna revision.
Samtliga senare startnamn betecknar beställda prov. Tal för dem nedan är projektioner.

```text
                                 +X ↑                               +Z →
      Fabric Way 7 m      181,5/78,4    Coswalds gräns    180,1/116,2
              25             i0542       i0257     548 ↓↘ K05   brunn 578
                                        550        ↓   ↓
      165,41/82,76 ┌──── kant 1 ────────┼─────────┬────────┐      725
                   │                    ↓         ↓        │      logen
     lyft → 0 ·158 │  15 skyddslägen    ↓         ↓    159·2     K12 ↙
                   └──── kant 3 ────────┼─────────┴────────┘ 134,59/125,24
               i0465                    ↓ last    ↓       ↑ K06  K15 ←
       3744                    gård 1    ↓    skrap│ram    ↑        3166
                                    K09 ←         ↓   K02 ↙        ↙
      1001                         103/111 ↙     473 ──→ 7741…7746
                                  ↙   4520…4522 ↗    ↖ K24
                    2367   ↙             K01 91/120
              74/99,5       f0430 · f0429   2341       mot Gradine
```

* Gården är 38 × 34, vriden −7°, hörn 87,070/107,442 → 124,787/102,811 →
  128,930/136,558 → 91,213/141,189. Områdesboxen X 87–129, Z 103–142,
  Y −1…18 styr bl.a. platsbesked. Den avgränsar ingen byggrätt.
* **Spelaren.** 548 Malt Passage 170,125/118,125 → 170,190/120,125 (2,001)
  → kant 1 s 37,767 → kant 3 s 3,99 → 7,86 utanför huset →
  gårdskant 1 s 18,843 vid 127,083/121,514 → 473 vid 108,125/122,125.
  Andra benet 62,097 på yaw 91,846°. Omvänt −88,154° och sista sidosteget
  tillbaka till 548. De två benen är fria i markavtryck och bitkarta.
* **Bakad rutt.** Kortaste längd längs grafens länkar är 206,71 över 55 kanter
  via 548–549–550–551–25–26–27–473. Den går runt på Fabric Way. Behåll
  27–4522–473 med mellanliggande noder och 473–7741…7746–3166.
  En genväg för spelaren ger ingen ny länk eller automatisk åtkomst för invånarna.
* **Från K01.** K24 följer diagonalen 31,39 till K02. K07 fortsätter förbi
  114,41/123,71 och 108,77/115,35 mot 102,91/106,67. K08 går i stället mot
  brunnstaket via 106,84/122,23 och 121,10/124,23. Från 473 går det att välja
  sidodörrarna nedan. K09 går tvärs mellan arbetsplatserna mot i0465.

K05:s normal är (+0,0322 / +0,9995). Första träffarna nedan gäller mark och öga.
Kroppsmitt avser avtryck utvidgade med 0,352 per X- och Z-sida. Breda mått över
öppen mark intill taket säger lite om den ljusa öppningen när man redan står under det.

| Snitt genom X/Z | Första vägg mot −Z, kant · s · X/Z | Första vägg mot +Z, kant · s · X/Z | Väggar / kroppsmitt |
|---|---|---|---|
| In 162,118/120,385 | `omb_f0075` 0 · 0,240 · 160,375/66,310 | `named_masons_lodge` 0 · 28,110 · 162,565/134,261 | 67,99 / 67,25 |
| Ut 134,938/121,261 | `omb_i0465` 2 · 0,527 · 134,094/95,067 | logen 0 · 0,916 · 135,388/135,210 | 40,16 / 38,65 |
| 473 | `omb_f0074` 0 · 1,974 · 107,013/87,617 | `omb_i0208` 3 · 0,083 · 108,723/140,679 | 53,09 / 52,30. Gårdsytan tar 34,14. |

Gånggolv Y 0, gårdsyta ritad 0,012, jord −0,035, brunnsförkläde 0,06,
gavelsten 0,09. Kroppen är 0,70 × 1,80 × 0,70 med hud 0,002.
Takfot/nock utan nockbeslag är 9,90/14,02 på f0075, 9,90/14,10 på
f0074, i0208 och logen. Inga utkragningar där. i0465 når 13,05/17,19.
Där flyttar vägglivet ut 0,34 vid Y 3,15 och 0,68 vid 6,30.

### Hus, fästen och last

`named_malt_house` har hörnen 138,512/80,409 → 165,410/82,762 →
161,488/127,591 → 134,590/125,238. M2 behåller hela huset, valven vid
båda mynningarna med anslag och det gemensamma lyftet. Ingen dörr eller fönsteröppning är
planerad i skalet. Inga nya ingrepp i det eller stöd under det förutsätts.

```text
Y 15,40                    nock (+0,09 beslag)
  11,20           /  takfall, droppkant Y 11,029  \
  10,10     ┌───── övre remstycke i fasad 3 ─────┐
   6,95     │    korsvirke över sluten puts      │
   3,80     └───── skalets kollisionsundersida ───┘
   3,77            brädor, bjälkar ned till 3,625
   2,865                    lägsta lyktjärn
   1,552   öga →    27,194 under tak på K05       → ljus
   0,00    ────────────────────────────────────────────
```

* I längdriktningen går K11 **45,00** från 0 s 16,399 vid 154,849/81,838
  till 2 s 10,601 vid 150,927/126,667. Vardera gaveln 27,00. Mittstöden
  158/159 på 151,907/82,208 och 148,093/125,792 går Y 0–4,20.
  1,25 i fyrkant, indraget centrum 0,625. Synligt s 12,875–14,125.
  I samma mittsnitt tar de axelräta kollisionsboxarna s 12,820–14,180,
  med kropp s 12,467–14,533. På båda sidor finns valv s 0,050–12,885
  och 14,115–26,950, anfang 3,20, hjässa 3,40, impost ned till 3,02
  intill stödet och bräda 3,41. Skillnad mellan verklig kollisionshöjd och
  ritad fri höjd ska synas i lastprovet.
* 25 bjälkar med delning 45/26 och halvdjup 0,09. Lyktor vid 150,981/92,793,
  150/104 och 149,368/115,238. Ljuspunkter Y 2,77, räckvidd 11. Behåll
  dem och läs av tändning, varm undersida och kontakt mot marken i K14.
  K05 och den raka vagnen passerar vid sidan av järnen.

**Fasad 3 mot gården.** Från 134,590/125,238 löper s 0–45 i riktning
(+0,08716 / −0,99619), utåt (−0,99619 / −0,08716). Reglarna når 0,12 ut,
banden 0,13 vid Y 3,89, 6,95, 10,10 och 11,10 (±0,075), s 0,10–44,90.
Takutsprång 0,55, gavel 0,32. Snedsträva s 0,16–1,803 från Y 3,92 till 6,27.
Följande är undersökta **möjligheter för M2**, inga infästningsbeslut.

| s, fasad 3 | Mitt på vägg → bandets utsida X/Z | Prov eller skydd |
|---|---|---|
| 1,345–1,455 | 134,712/123,843 → 134,583/123,832 | Y 6,95 ovan strävan. Möjligt lätt sidofäste. Sämre mot logeblicken med lång lina. |
| 2,845–2,955 | 134,843/122,349 → 134,714/122,337 | Y 6,95 att pröva för tvätt. Y 10,10 finns men ger sämre sikt vid K12. Gången måste bära på egna ben. |
| 3,9–8,3 | från K05 vid 134,938/121,261 till förbi sidostegen | Behåll fri undersida, väggkant, bjälkändar och sikt ut. Inget hänge. |
| 8,465–8,575 och 9,715–9,825 | 135,333/116,750 och 135,442/115,505 i väggliv | Y 6,95 eller 10,10 träffar virke. Avstå i första provet på grund av blickar och last. |
| 11,54–15,70 och vidare mot 45 | vagnen möter 135,785/111,585 vid s 13,704 | Håll helt fritt framför lasten, regnskyddet, i0465 och gavel 0. |

**Gavel 0 är reserverad.** Från dess första hörn är balkens s 16,416
(154,866/81,840), bredd 0,18, Y 11,70 ±0,09, från 0,35 in till 1,44 ut.
Strävan går från Y 10,65 till 11,58. Block och rep vid 154,983/80,505,
1,34 ut. Reptopp 11,39, bygel 4,66 och hinkbotten 4,20, radie 0,157.
Nuvarande last är en stilla hink. Som motprov motsvarar ±0,60 i sidled
ungefär 5° på det fria repet. Skydda även detta svep inklusive hinken,
s 15,66–17,18 och 0,58–2,10 ut, Y 4,20–11,39, samt lodlinjen till marken
för tillfällig last. Ingen påstådd animation eller ny permanent uppställning.

* En tänkt handkärra 1,10 × 2,40 inklusive skalmar behöver vid mittvridning
  radie 1,32, med 0,30 spel 1,62. Vänd vid 155,18/78,25, 3,60 ut från
  gaveln, 3,55 till Fabric Ways vägkant och 4,18 till stöd 158. Rulla sedan
  rakt 2,26 in under blocket och backa ut. Gör plats för dragaren och låt
  gående använda andra valvhalvan. K11/K23 ska även provas när platsen är tom.
  På gården kan motsvarande korta vändning prövas vid 119,75/119,70,
  3,05 till närmaste arbetsyta och 2,05 till K05:s mitt. Vänta med K09-korsning
  tills kärran gått. Lång last ligger kvar på 7 m breda Fabric Way.
* **Befintligt hästekipage.** Dag 5 Lowmarket går `lantern_stone_gate`
  07:00 ut och 18:00 åter via 215/113 ↔ 103/111 ↔ 74/99,5.
  Rakdelen Z = 111 + (X − 103)/56 korsar 1 s 29,418 vid 162,846/112,069,
  3 s 13,704, gård 1 s 8,661 vid 125,842/111,408 och efter svängen gård 0
  vid 92,383/106,790. Tak 27,065, överlapp med skyddspolygon 27,09.
  Närmaste lykta 3,41 i sidled. Lämna fri genomfart utan vändning i passagen.
* Häst 2,12 och flak 5,55 bakom ledaren, bakände 7,10. Flak 2,00 × 3,10,
  hjulradie 0,52, nav ±1,10, ytterst ±1,232. `clant` går 0,96 vid sidan.
  Raka mittlinjer samt paralleller ±2 är fria i markdata X 181 till svängen
  och vidare mot 74. Vid 103/111 ändras kursen 20,61°. På ideal spårlinje
  med flakriktning mellan punkter ±1 m, samplad var 0,01 åt båda håll,
  når flakhörnet 1,13 från närmaste ben. Det rymligare gångprovet från
  `check_loft_lane` (halvbredd 1,60 över flak och 1,00 upp till 5,35 framför)
  når 1,85 respektive 2,47. Håll även utsidan av böjen fri. Kontrollera
  verklig häst, dragstång, medföljare, last, hovar och fyra hjul i trafik.

### Gränser, dörrar och skydd som ska fungera från båda håll

* **Lodge Well.** Lämna X 167,5–176,5, Z 116,2–123,8 fritt upp till minst
  Y 4,80 och håll båda ansatserna öppna även utanför reserven. Bevara kar
  1817, vindspel 43–44, tak, stolpar 45–48, kalk- och brandtråg 49–50 vid
  175,6/118,24 och 175,6/121,76 med lock. Allmän sida från gården via K06.
  På arbetssidan är springan mellan trågen 0,92, mellan locken 0,82.
  Bara Z 119,892–120,108 återstår för kroppsmitt mellan kollisionerna.
  Ingen cellrad går där. Från 179,625/120,125 följ ytterändarna via
  X 177,375 → 173,875 på Z 116,125 respektive 123,875 och sväng till
  580 respektive 579. Båda vägarna är fria med minst 0,133 kvar vid 47/48.
  Kontrollera också åtkomst längs utsidan X 176,875 och 581–580–579–7905–578.
* **Befintliga gränsfall för M2.** Direkt mot 473 från 548 når kroppen
  stolpe 45 efter 0,133. Stolpen upptar X 169,36–169,64 och Z 117,66–117,94.
  Länkarna 548–7877 och 548–7879 passerar gångbara celler men överlappar
  i beräknat kroppssvep med 0,012 respektive 0,013. Vid 578 är överlappet
  mot karets hörn cirka 0,027. Jämför verklig position och glidning i
  separata föreprov. Ingen rättning av brunnen inom M7B.
* **550 är angöring.** 165,125/105,125 ligger 1,665 utanför mälteriet och
  2,598 utanför skyddet. i0257:s hörn 165,611/104,892 ligger i plan
  2,129 från kant 1. Vid Y 3,15 respektive 6,30 krymper mellanrummet
  till 1,655 och 1,182, vid takets ytterhörn till cirka 0,55. Nod 550 står
  under andra utkragningen. Inga fästen här. Mät om med M1A.
* **Fri ansats.** Från 549 via 7884 återstår bara cirka 0,010 vid hörnet.
  Gå från 548 med yaw 0° till 170,125/111,625, diagonalt till 163,625/105,125
  (minst 1,03 från utvidgat hörn), sedan 1,50 i +X. Vid 550 återstår 0,134
  i +X. Vänd bort från hörnet.
  K10 mot −X går under huset vid X 163,453 och in i skyddet vid 162,522.
  Via 162,125/105,125 → 150/104 når raka ben alla 15 lägena i markdata.
* Skyddets hörn 136/95 → 163/97 → 162/114 → 135/112, kapacitet 15,
  spridning 6. På Z 96,625 ligger 11 lägen från X 136,625 till 156,625,
  på Z 98,625 fyra till X 142,625, steg 2. Båda vid X 136,625 ligger
  0,467 respektive 0,293 utanför väggen men under taksprånget. För
  `rs_malt_passage_48_68` ligger regnrutans mitt 137/97 cirka 0,061
  utanför vägglinjen. Jämför 137/99 innanför. Grovt regntak Y 12,85,
  visuell takyta, spelarens skyddsbesked och invånarnas lägen ska mätas var för sig.

| Hus, kant och befintligt dörrintervall s | Nod och X/Z | Bevara |
|---|---|---|
| `named_masons_lodge` 0 · 20,325–21,675 | 725 · 155,375/133,625 | 17 ståplatser längs 0 från X 135,875 till 173,875, även nio på 3 och hemvägarna. Minst 6,70 från hus till hus. Vid X 148,10 förbi 159 återstår 8,30 / 7,58 till väggen. |
| `omb_i0208` 3 · 9,388–10,738 | 3166 · 115,875/147,625 | 26,65 från 473. Fyra platser på 2, två och tre på 3. Även logens anslutning hit. |
| `omb_i0465` 0 · 4,093–5,443 | 3744 · 118,375/93,375 | Rak 30,52 från 473, fem platser på 1. Kant 2 ligger 2,97–5,69 från mälteriet, minst 2,55 och 2,13 vid övre liv, cirka 1,67 vid taket. |
| `omb_f0429` 2 · 3,085–4,435 | 2341 · 82,875/124,625 | Rak 25,37. Y 13,05/16,54, utkragning 0,34 och 0,68. |
| `omb_f0430` 1 · 5,767–7,117 | 2367 · 79,625/103,875 | Via 86/106,625. Rak väg från 473 går i huset. Y 13,05/17,25. De båda husen mot Gradine skyddar kyrkblicken. |
| `omb_i0257` 3 · 4,502–5,852 och `omb_i0542` 0 · 3,034–4,384 | 3257 · 174,875/105,875 och 3919 · 170,625/96,375 | Via 549–3259–3258 respektive 551–3921–3920. Även 992, 997, 1001, 3330 och 3855 runt gården. |

**Arbete på plats.** `/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/assets/world/rounds.json`
anger gården för `shoemaker` och som ena valet för `leather_worker`.
Ingen av de bakade ståplatserna ligger i gårdspolygonen. Låt 473 och
vägarna in bära vardagslivet även när ingen står vid bommen. Närmaste
befintliga ståplats till låga provdelar i A är 110,625/140,875 vid i0208,
5,71 från trappfoten. I B är det 133,375/138,875 vid logen, 8,11 från
flygeln. Ingen flytt av personer eller ståplatser förutsätts.

i0465 kant 3 löper 130,788/103,447 → 117,492/98,202. Bottenfönster vid
s 3,45–4,23, 6,43–7,21 och 10,04–10,82 på Y 2,05. Bevara även raderna
5,20, 8,35 och 11,50 med smygar, luckor och ljus. Ändfälten s 1–2,4 och
12,4–13,3 är utan planerat glas men ligger flera meter från gården. Inget fäste här.

### Vad öppnar sig när man går?

Mätmodell, ingen ny spelkörning. Skär linjer från Y 1,552 mot planhus med
övre utsprång, sadeltak, förenklade skorstenar, mälteriets undersida, syll,
bjälkar och stöd. Använd översta vägglivet som försiktig gräns. Räkna luckor
mot norra tornets räcke vid X 42,75, Y 53,90, Z 64…80 och stenband vid
X 41,10, Y 42,85, Z 66…78, varannan meter. Detta är fria målriktningar,
ingen uppmätt andel bildpunkter. Kontrollera verkliga trianglar inklusive
takbeslag, glas, tyg, ställning och folk hos M2. Här ingår inga reserverade vinklar.

| Position längs K05 från brunnen | Fria riktningar räcke / sten | Vad som kan läsas från marken i försöket på logesidan |
|---|---|---|
| X 159,40 → 146,84 | 0/9 · 0/7 | Låg sikt på änden av skrapbommen 125,80/116,19, Y 1,35. Vid andra stoppet 77,4°/−0,5°. Loftet döljs av bjälklaget. |
| X 138,69, Z 121,14 | 9/9 · 7/7 | K05_3 under huset. Tornet kring 62,9°/+25,9°, huden på ramens utsida vid 126,95/124,72, Y 7,85 kring 107,0°/+27,2°. Gavelspetsen återstår. |
| X 132,45, Z 121,34 | 9/9 · 7/7 | K05_4 ute. Bom 52,2°/−1,4°, fri arbetsplats 59,9°/0°, våg 73,3°/−2,5°. Gavelpunkt 122/129,25 på Y 13,36 kräver 127,1°/+42°. Överkanten kan falla utanför vanlig blick. |
| X 122,54 → 473 | 9/9 · 7/7 | Karet vid 116,38/118,75 kommer in vid 64,7°/−2,5°. Vid 473 når krönet 52,5°/+32,4°, nära bildens överkant. Vänd mot tygram, arbete och brunn. |
| Fortsätt förbi 473 på samma linje | X 103 ger 9/9 · 2/7. X 99 ger 6/9 · 0/7. X 98 ger 0/9 · 0/7. | f0430 tar tillbaka kyrkan. Vid K02 syns krönet inom yaw 48,6–56,1°. Behåll den återkomsten även efter husbyten. |

Från K01 ryms hela följden i samma vanliga blick. Bommen ligger kring
−83,8°/−0,3°, den höga ramens närsida −97,9°/+10,4°, takspetsen
−112,4°/+22,9° och första trappsteget −123,7°/−2,9°. Följ K24 när rummet
växer förbi synfältet. Från K02 döljer ramen bommen men karet ligger kvar
vid 15,3°/−1,2°. Pröva om en sidoförflyttning räcker för att hitta in i facket.

Två sidosteg à 0,75 mot −Z, X 139,20, yaw 90°/+8°. K20–22 är tre markstarter.
För obruten kontroll kan M2 även gå åt höger från första läget och spara utfallet.

| Z | Mittstråle över fasad 3, s / Y | Räcke / sten | Känslighet |
|---|---|---|---|
| 121,125 | 6,209 / 3,760 | 1/9 · 7/7 | Syll och undersida. Vid ΔX −0,02 respektive +0,02 blir det 4 respektive 0 mot räcket. |
| 120,375 | 6,899 / 3,727 | 6/9 · 7/7 | Bjälke i vägen nära kanten. Samma förskjutning ger 7 respektive 4. |
| 119,625 | 7,591 / 3,695 | 9/9 · 7/7 | Fri även med den lilla förskjutningen. |

Räkna om från sparad ögonposition även vid centimeterskillnad. Vid X 138,69
består alla nio över ±0,10 i X. Mot rosen, radie 7 kring 0/21,5/78,83 i XYZ,
är 0 av 149 prov med 1 m delning fria från K02 och 473 redan med gatuhusen.
Strålen till mitten går in i f0430 på Y 7,86 respektive 6,14. På höjd vid
125,95/125,40, öga 8,502, släpper husen igenom 1. Vid Z 125,05 är det
3, vid utbyggnad till Z 123,50 blir det 17. Förlängd gång till 132,70/123,40
ger 67. Med västfrontens sidomurar och överliggare i modellen blir alla 0.
Jämför verklig ros, port, båda flankerna och vyn längs räcket från varje
nytt steg. Håll kvar takens skydd och den fördröjda västfronten.

**Skugga.** Följ K05 var 0,25 mot ljusriktningen i K01 respektive K03.
På morgonen beräknas mälteriet skugga marken X 157–120. Gå ytterligare
cirka 15 m efter takslutet innan ljuset når fötterna. Vid högdag X 164,25–135,50
kommer sol och takkant nästan samtidigt. Prova detta särskilt på tyg, mörka
ansikten, markväta och på återvägen mot logen. Uppskattningarna avser direktljus.

**Mot Coswald och M8.** Närmaste avstånd från mälteriet till verklig
gårdspolygon är 15,92 vid hörn 1, från kant 3 som minst 42,88 och från
Skinners’ gård 53,27. Inget intrång, inga anspråk på grannarnas hus, stöd,
tak, kran, loft, A–D eller ritgolv. Behåll 22–294, 22–23–24–606, Y06:s
befintliga stopp som jämförelse, Y08 vid 251,3/124 mot brunnstaket och
svängen 197/91,3 → 181,5/81. Mot krönets Z 64–80 vid X 165 går strålarna
från 238/122 (öga 1,552) genom Z 100,32–106,30 på Y 21,12 och från
236,6/89,8 (öga 5,512) genom Z 80,27–86,18 på Y 23,38. Vid X 135,785
är Y 28,96 respektive 30,68. Behåll det skymda skaftet från gården och
krönets bortfall vid 193/88,4, återkomst vid 110/68,4 och 77,4/78.
Mot M8 skyddas 5 m vid 170/174, Tenterhook, vägen förbi logen, sikten
på arbete och skymningsljus samt vagnslinjerna 210,5/146 → 268/104,5
och 238,5/146,5 → 221,5/142,5.

**GRÄNS M8 · endast planering.** Gårdens logesida går 128,930/136,558 →
91,213/141,189. Logens kant 0 går 134,472/135,242 → 176,446/133,777.
Lämna även den fria ytan mellan dem öppen. Prova fri gång 473–725 på
−103,68°, längd 48,63. Fortsätt förbi logen mot 3166 och följ K15 från 130/147.
Pröva ljuset åt båda håll med öga 4,972 på vilplan, 8,502 på övre golv
och tak upp till 15,60 inne på gården. Varken anslutning eller form fastslagen.

* Raklinjerna från 58 vid 170,125/174,125 mot K15 och 725 skär logen.
  Fria markben går via 134,25/168 → 134,25/165,75 → 130/147 (K15)
  → 131,875/132,625 → 725, totalt 95,89. Mellan i0267:s hörn
  132,963/165,674 och logens kant 3 är minsta väggavstånd 2,57, taken
  ligger 1,64 isär i plan. På Z 165,75 över X är det 2,64 / 1,86. Håll
  gånganslutningen fri, pröva ny takform med M1A. Andra sidan från 58 via
  178,625/167,125 → 179,125/132,125 till 725 ger 69,81. Detta är två
  genvägar för spelaren runt logen. Grafens rutter är längre.
* Samordna D01_1, D04, Y08 och K01–02 med K12, K15–16 och K26–27.
  Från D01_1 vid 112,36/207,15 (07:44:39) tar i0289 den tänkta nocken,
  från D04 vid 96/216 tar i0272 den och från 58 tar logen den. Använd
  dem för vägen fram. Pröva öppningen vid K15 från 130/147 där övre
  arbetet kommer in vid 10,6°/+17,5°. D04 har bara kamerakommando.
  Ta med kropp vid lägesjämförelse. K14 jämför undersidan i skymning.

### Två möjliga rum, jämförda på samma promenader

Alla mått här är **räkneexempel**. Skisserna använder samma arbetsplatser,
kropp, tider och siktmål. Börja i så fall med bärande volymer, gång och ljus.
Lägg bara till delar som gör arbete eller riktning tydligare i rörelse.

**Arbetet från gränden.** En våt hud vilar med tyngd över en lutande skrapbom,
barken ligger kvar på stockens fot och en tvåhandsskrapa har lämnat en ljus bana.
Låt den råa kanten gå igen i snörningen på den uppspända huden mittemot. Låt
tvätten vara mjukare, blek och lägre i mitten. Från andra hållet leder karet,
den fria öppningen vid bommen och brunnens tak tillbaka till passagen.
Maltens säckar och mörka brädor hör till gaveln. Undvik en andra lyftanordning.

| Gemensam provyta X / Z | Vad som går att göra och var stödet landar |
|---|---|
| 122,60–125,80 / 114,50–116,90 | Våt beredning. Rygg till Z 115,00. Bänk Y 1,05 till X 123,10, bom X 125,10–125,80 till Z 116,19. Vid 124,10/115,60 är öppningen 2,00, kvar 1,296 för kroppsmitt. Fyra stolpar 0,24 vid X 122,75/125,65 och Z 114,66/115,90 bär taket X 122,45–125,95, Z 114,35–116,16, Y 2,70–3,00. |
| 122,90–125,80 / 118,65–119,35 | Torr våg Y 1,25. Bakom den en gång mellan vått och torrt, minst 1,75 / 1,046 mellan bänk och våg. Från 473 går det rakt genom till 550 på −73,39°, 59,48 m. Minst 0,16 till ny del utöver kropp. Korsa vagnsvägen med uppsikt. |
| 122,15–126,80 / 122,96–123,37 | Sträckram på fötter, höjd 1,85, bunt 1,40 från X 125,21. Vid X 124,50 tvärs K05 i midjehöjd är det 3,61 / 2,91 till vågen, i ögonhöjd 7,96 till verkstadens rygg. Vid X 125,35 i A är det 3,69 / 2,91 nedtill och 10,41 i ögonhöjd. |
| 115,45–116,85 / 115,96–118,75 | Lutkärl och sköljkar förskjutna, fria från K09 och vagnsstråket. Våt sten, spår av släp och grund ränna till uppsamling vid karet. Kontrollera fall och vattenkant mot verkligt golv. |
| 103,65–105,60 / 130,15–132,75 | Gemensam spis i vinkel med bord, kåpa på bakmur. Lämna gårdens mitt för den som springer, stannar vid 473 eller möter en arbetare. Ta bort spisgruppen först om den konkurrerar med yrket eller dörren. |

**Väg till arbetsbänken.** Lämna K05 vid 127/121,52. Gå till
127/117,25, sväng in bakom vågen till 124,10/117,52. Nå bommen från
124,10/116,50, vänd och ta andra vägen hem via 121,50/118 till 473.
Kvar efter kropp längs sista benet är 0,17 mot sköljkaret. Låt det gå att
se en hud från båda sidor, gå fram till redskapet och fortsätta utan att
kliva över last. Inget nytt jobb eller grepp antas.

**A · Hög, vinklad sida mot logen.** Den som går från 3166 ser första trappan
i profil. Från logen går det att ta den kortare yttre trappan eller gå under det
övre loppet. Möts på ett torrt plan med utblick genom ett djupt öppet fack,
fortsätt runt hörnet till torkningen eller gå ner på andra sidan.

```text
Y 15,60    tänkt högsta takkant över torkrummet, fall mot gårdens uppsamling
   9,52    undersida över trappan, överljus i indraget trä mellan bärstolpar
   6,95    övre svängplan → fri arbetssida över K08      luft    fasad 3
   6,57    däck, längsbalk 6,45, tvärbalk 6,35           ↘ ev. rep Y 6,95
   3,42    vilplan vid Z 134,20–136,10, vidare upp mot −Z
   0       fot 113,75/135,15 → +X       fot 128,21/135,15 → −X
```

* Första loppet X 113,75 → 119,51, Z 134,20–136,10. 19 steg à 0,18 med
  18 plansteg à 0,32. Yttre loppet X 128,21 → 123,45 på samma Z,
  18 à 0,19 med 17 à 0,28. Gemensamt plan X 119,51–123,45. Övre lopp
  X 121,35–123,45, Z 134,20 → 128,44. 19 stigningar om 3,53/19 med
  18 à 0,32. Minst 3,24 under övre loppet vid tjocklek 0,36 och minst
  2,57 ovan övre golv vid taket. Räkna om efter vangstycken och handledare.
* Första loppets tolv nedre plansteg på sockel till X 117,59, sex öppna
  under, 0,26 tjocka i prov. Lägsta fria kant 2,08. Fri höjd för hela kroppen
  på diagonalen K02–3166 blir 2,44 och från K15:s start mot 473 blir den
  2,26. K02–725 passerar under övre loppet med 4,18. Dagens raka genväg
  3166–997 bryts vid foten. Via K16_1 cirka 112,62/136,91 blir det 59,74
  mot 59,29, med 0,70 extra till ny del efter kropp. Kontrollera att
  omvägen läses från dörren åt båda håll.
* Svängplan X 121,35–126,95, Z 126,35–128,44, vidare på X 125,00–126,95,
  Z 124,35–126,35. K12 går 5,70 under svängen. K08 går 1,97 under
  ytteränden, mellan 125/124,78 och 126,95/125,05. I K05 går man tätt
  intill. Bärstolpar 0,22 vid X 121,20 och 123,61 på Z 133,10, vid
  121,78 / 123,61 / 125,75 på Z 136,04 samt vid 121,23/128,68 och
  125,75/131,25. Avväxla takhörnet ut till 127,08/129,39 med snedsträva
  Y 7,45–9,52. Från 125,75/131,25 stiger ett knä Y 4,67–6,40 fram till
  tvärbalken över Z 128,38.
* Två stolpar 0,20 vid 124,25/125,34 och 125,45/125,50 bär ytteränden.
  Från den senare ett knä Y 5,75–6,39 ut till X 126,48. Kvar efter kropp
  på K08 cirka 0,13 och på 473–725 cirka 0,12. Ett tidigare prov med båda
  på Z 126,25 skar 473–725. Kontrollera stensocklar, möte, sidosteg och
  hela svängen. I snittet mot lägsta ramen finns 1,87 mellan stöd och ram.
  Låt överhänget visa hur kortändarna hålls av sammanhängande bjälkar bakåt.
  Dra ner upplagen till sten på bärig mark. Inget tvärträ genom trappnos,
  gång eller tornspringa.
* Takvolym X 121,80–127,25, Z 129,25–136,10, Y 9,52–15,60. Låt öppna
  takstolar synas ända från trappan. Ljus genom springor vid de översta
  hudarna ger höjd åt ett sammanhängande torkrum. Avsluta nedtill med
  ett mörkt genomgående fack mot logen. Från vilplanet 122,40/135,15
  (öga 4,972) ligger logedörren vid −87,4°/−5,9°.
* Vid 122,40/127,60 på överplanet ligger ögat på 8,502. Mot bommen
  skär blicken räcket vid 122,77/126,35 på Y 7,72. Mot 473 vid 121,35/127,20
  på 7,99. Behåll genomblickar vid båda höjderna. Tornet kring 55°/+25°.
  Provräcke 1,30 högt, överkant 0,104, fotlist 0,09, stolpe 0,078 med
  högst 1,85 delning. Skydda även returen och låt överkanten kollidera.
  Vid 125,95/125,40 når man ramens insida och ser bom och våg mellan
  stolparna, cirka −38° och −50° ned. Vid Z 125,05 tar mittstolpen bommen.
* **Motfall i rörelse.** Ett bredare svängplan till X 120,04 och ett stöd
  vid 124,10/128,44 gav bara 1/9 mot räcket vid K15_1. Indraget ovan och
  flyttat mittstöd ger 9/9 och 7/7 från 129,15/132,63. Prova längs hela
  vägen även åt andra hållet. Av de fria riktningarna här ryms 7 och 5
  i just K15:s bild. Se även bortfallet mellan stoppen nedan.
* **Motfall vid ljusöppningen.** Ett försök med helt däck till mälteriet
  över Z 122,18–124,08 förde middagsskuggan till X 126,25 och krävde stöd
  utanför gården. Kort däck till X 126,95 och Z 124,35 ger sol på K05
  vid X 128,75–135,25 före räckets skugga. Närmast kant 1 ligger verkstadstaket
  0,25 och ytteränden med räcke 0,43 innanför. Ge plats för ränna och beslag.
* Bara vid godkänt sidofäste, pröva lina från 126,95/124,70 Y 7,65 till
  s 2,90 Y 6,95 (8,12 i plan). Full rad tar samtliga fyra fria stenriktningar
  i K12_1. Prova tyg endast 0,90–2,40 från gårdsänden. Med nedhäng
  0,25–0,45 och rörelsereserv ±1,60 i sida, 1,60 ned, blir undre provgräns
  cirka 5,44. Hela svepet som skugga skär solen vid X 128,75–130,75.
  Prova vind åt båda håll med stadens tvätt. Vid tvekan häng inom gården.

**B · Långt torkloft på lastsidan.** Skilj den torra sorteringen över vagnsvägen
från tvätten under en låg gårdsflygel X 122–126,25, Z 129,20–135 med öppet
skärmtak till Z 125,70, undersida 3,08. Låt kärran passera längs en hög sida
och visa yrket direkt från K17. Gå upp längs flaket, vänd och se ut mellan
takstolarna mot skinnens baksida. Gemensam trappfot, två markvägar runt huset.

* Lopp +X 115–120,76 på Z 106,34–108,28 till Y 3,42, plan till X 122,60.
  Tillbaka på Z 104,32–106,21 till Y 6,95 med samma stegföljd som A:s
  huvudlopp. Galleri X 109–115, Z 105–108,05 och ut över första loppet.
  Hög volym Y 9,52–15,60 vid X 109–115, sänk övrigt tak till 10,98.
  Stöd 0,28 på X 109,18 och Z 105,25/108, vid X 114,81 på Z 108,
  X 115,80 på Z 104,50 samt X 120,80 på Z 104,50/108. Undvik öppningen
  till 3744. En tidigare stödpunktsplacering lämnade endast 0,002 där.

| Samma fråga till båda skisserna | A · logesidan | B · lastsidan |
|---|---|---|
| Blir det ett högt rum från vanlig gång? | Från K01 läser man tvären och de båda benen. Vid X 125,35 och 125,45 sjunker den fria himmelsvinkeln från cirka 149° till 85°. Vid 473 åter 137°. | Lång arbetsfront från vagnen. 125° vid samma passage, 137° vid 473. Lägre motstånd mot ljuset från mälteriet men K02 hamnar i morgonskugga. |
| Var syns tornet? | K05_3 och _4 har 9/9 och 7/7. K20–22 behåller 1, 6, 9 och alla sju stenriktningarna. K08:s markblick mot brunnen består. | K05_3 ger 4/9 och 0/7, _4 ger 5/9 och 4/7. K20–22 ger 0, 3, 2 och ingen sten. Sänkning till 11,50 återger räcket men bara 4/7 sten i K22. |
| Går man förbi en mötande, kan man välja väg? | Två trappfötter, gemensamt övre lopp. K09 och K12 har 0,25 och 0,96 kvar på snävaste sidan efter kropp. Stanna vid karet för möte. | Samma gårdsmitt. En trappfot, 0,19 och 0,35 på samma två stråk. Flygeln skär de fria diagonalerna K02–725 och K02–550. |
| Är service och last fria? | 3,43 extra till nya hinder från gångsvepet 473–3744. Närmaste låga del 3,09 från vagnsmitt. | 0,53 extra efter flytt av stolpe, 2,93 från vagnsmitt. Högt arbete kan dessutom ta sikt från K17 och K18. |
| Hur mycket befintlig mark berörs? | Cirka 431 cellcentrum direkt, 1 096 med marginal, motsvarande 27 / 69 m². Tre lopp och fler knän och räcken. | Cirka 885 respektive 1 576, alltså 55 / 99 m². Två lopp men längre fasad mot trafik. |

Himmelsvinkel avser fri del av ett vertikalt tvärsnitt, prov med 1° delning
till 45 m höjdskillnad eller 180 m strållängd. Markestimatet räknar unionen av
låga provlådor på dagens 0,25-rutnät, därefter med 0,35 utvidgning i båda
axlar. Ingen befintlig graflänk skär dessa gångsvep. Verkliga steg, räcken,
utstick, luckor och material är ännu oprövade. Ingen av siffrorna är en bakning.

**Sikt mellan stoppen.** Längs nominella K05, K12 och K15 räknas här
bara riktningar inom skärmen vid 70° vertikalt, 16∶9, normal blick enligt
respektive rad, var 0,10 m. Räkna vad som försvinner av de redan fria
riktningarna mot räcke och sten. A innefattar provräcke på överplanet
och fyra förenklade knän. B saknar räcken i denna modell. Inget tyg eller folk.

| Gång | A | B |
|---|---|---|
| K05 genom taket | Inget bortfall av 5 050 fria provstrålar. | 927 bortfall. Vid 14 lägen försvinner båda banden helt. |
| K12 från logen | 373 av 4 276 faller bort. Vid 130,25/128,74 återstår 4 räcke och 2 sten. | 793 bortfall, 30 lägen utan något av banden. |
| K15 från M8 | 681 av 2 946 faller bort. Vid 128,88/127,93 bara 1 räcke av 5, ingen av 2 sten. | 1 048 bortfall, 99 lägen utan något av banden. |

Längre däck till Z 122,78 i A tog hela räcket på K12 efter 19,1–22,0 m.
Korta till 124,35 och jämför K26. På K12 och K15 finns då minst en fri
riktning kvar i varje tidigare öppet mätläge även på paralleller ±0,35.
Det är särskilt skört på K15. K27_1 kan gå från 8 räcke och 5 sten till
bara 1 av vardera. Vid verkligt bortfall pröva färre stöd med avväxling
eller korta högdelen igen. Sidolinjerna mäter sikt. Prova framkomlighet separat.

**Förenkla före spridning.** A har bäst utrymme för tornet och den samtidiga
gången under och över. Börja med den öppna svängen och den indragna bommen.
I ett djupare försök skymde arbetsplatsens tak på 3,18 skaftet. Dra tillbaka
det till Z 116,16. Sänk bänken från 1,63 till 1,05 så att bommen syns från
K01. Korta spisbordet från X 107,20 till 105,60 för första trappsteget i
samma blick. Utelämna dubbla skyltar, lös tunndekor, extra lykta och
hög kopia av gatans standardgalleri. Om B ändå prövas behöver den höga delen
flyttas ur siktfältet. Inga befintliga funktioner föreslås borttagna.

### Beställda föreprov och prövning med M2

Alla tabeller har registrets elva kolumner. Gångläge, startkropp 0,91, spara
efter varje steg. Prioritera före berört byte av hus, mark, ljus eller granne.
Ta om berörda rader på närmast föregående godkända integration.
23 starter och 59 gångben ger som mest 82 bilder, varav 62 i P1.
K07 och K08 upprepar öppna starter för att följa rörelsen. Räkna ingen vy två gånger.

| Oförändrat provunderlag hos M2 | P1 | P2 |
|---|---|---|
| `/home/ran/tmp/cathedralbevy/vertikalitet/M7B-fore.tsv` | K05–06 ljus och retur. K07–08 K02 med kropp och K01 framåt. K09 sidan. K10 skydd, K11 valv, K12 loge, K13 brunn. | K14 regn 0,45 i skymning, K15 från M8 och K16 från 3166. |
| `/home/ran/tmp/cathedralbevy/vertikalitet/M7B-last-sikt.tsv` | K17–19 lastlinje åt båda håll och snett ur böjen. K20–22 sidosteg. | K23 lyftets infästning från marken. |
| `/home/ran/tmp/cathedralbevy/vertikalitet/M7B-gard.tsv` | K24 från K01 till K02. | K25 mot trappans möjliga fot. |
| `/home/ran/tmp/cathedralbevy/vertikalitet/M7B-mellansteg.tsv` | | K26 mitt i K12 och K27 mitt i K15. Samordna med M8. |

**Obruten gång utöver tabellens W/S.** Bara första start får sättas. M2
provar även de två grenarna vid 548. Förslag till `hold-sim` i sekunder med
`sleep-sim 0.55` för stilla mätpunkt. Justera på uppmätt rörelse och börja om
från ursprunget vid miss. I den öppna Y07-serien gav 1,20/1,25/1,25 s verklig
förflyttning 10,20/10,93/10,86 m. Tabellens stopp utgår grovt från 8t + 0,8,
med stor osäkerhet vid korta steg, inbromsning och fall. Exakt 19 tickar
på plan mark följt av 66 utan inmatning ger ungefär 1,79 m enligt friktion
8 och acceleration 12 i 120 Hz. Avläs tickar och kropp vid varje trång sväng.

* High Wick från 548, 91,846°/+8°. A cirka 0,16 till K05, W
  1,25 / 1,47 / 0,92 / 0,68 / 1,14 / 1,69 mot 473. Omvänt från 473
  −88,154°/+6°, W enligt K06 till cirka X 167,45, fortsätt W cirka 0,24
  till brunnsfronten, A cirka 0,16 mot 548. Mät vridpunktens X mellan
  stolpens 169,992 och karets 170,351. Återställ ingen position mitt i.
* K13 från 548, 0°/+3°. W 0,72, W+A cirka 1,05, mät före D mot 550.
  Kontrollera sista 1,50 m utan att luta mot i0257. K10 verifierar omvänd
  ansats. K20–22 kräver separata exakta starter även om sidogången fungerar.
* Efter eventuellt geometribeslut, A från K25 yaw −90°. Efter W 0,48,
  sikta med W cirka 0,86 på 122,40/135,15, A 0,86 upp till 122,40/127,60,
  W 0,36 över, A 0,18 till 125,95/125,40. Omvänt D, S, D till vilplanet,
  sedan W cirka 0,80 ner mot andra foten. Från andra sidan
  129,50/135,15, yaw 90°/+16°, W cirka 0,80 till vilplanet. Mät kropp
  0,902 → 4,322 → 7,852 och tillbaka. Håll kvar vyerna under, över och
  bredvid med en mötande. K25_1 kan landa på steg redan kring X 114,69.
  Jämför då starten som bildpar och mät gångutfallet separat. Prova gammal
  sparning just där. Ompröva steget om man hamnar i sockeln.
* Motprov i B från 113,60/107,31, yaw −90°/+16°. W cirka 0,96 till
  121,68/107,31, A 0,17 mot 105,27, S 0,89 upp. Ta samma väg ner.
  Låt vilplanets kant stoppa rörelsen vid övertramp, pröva också ett
  kontrollerat stopp mitt på planet. Justera tiderna efter varje försök.

**Godkännande först efter följande kontroller.**

1. M1A och M2 mäter slutliga väggliv, `face_at`, öppningskanter, tak, skorsten,
   befintliga lyft, tvätt och ljus på samma revision. Låt saknat virke stoppa
   just anslutningen. M2 äger värdanrop, delade typer, regnytor och markexport.
   Verkliga steg, avsatser, arbetsgolv, fria undersidor och räcken med sammanfallande
   bild och kollision krävs. Följ M1B:s prov med en enda `PhysicalPosition`
   i `/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/src/city/walking_levels/tests/movement.rs`.
   Markboxen i det lokala provet slutar vid X 60, så använd stadens riktiga
   mark här. Prova 120 Hz, 8/12 m/s, 0,22 steghöjdsgräns,
   diagonaler, tvärstopp, hopp, kantfall och retur utan flyg. Ingen ny NPC-väg
   uppför antas. Inga dekortrappor på mark där folk fortfarande går.
2. Båda förslagen ändrar gångbandet Y 0,01–1,81. Begär separat provbakning
   för trappfötter, stöd, låga avskiljare, räcken och arbetsmöbler. M2 jämför
   union av ändrade celler och avtryck med orörd bas, reproducerbar andra
   bakning, alla segment, hemvägar och resmål. Köbasens 1 848 avtryck,
   10 169 noder, 10 215 länkar, 1 101 dörrar, 413 hem, 2 664 stågrupper,
   29 skydd och 159 skyddslägen är jämförelsetal. Undersök varje flyttat index,
   förlorad plats eller isolerad cell. `malt_passage_is_passable` täcker bara
   husets mitt och rutt till platsen. Ta även `no_bridge_pier_stands_outside_its_shell`,
   `graph_matches_bitset`, `roads_are_walkable_end_to_end`, `slow::no_walkable_cell_is_solid`,
   `every_named_place_is_reachable`, `every_door_is_reachable` och
   `the_door_you_see_is_the_door_you_walk_to`.
3. Prova `leather_worker` och `shoemaker` vid 473, boende, köande och häst
   samtidigt. Återspela dag 5 i 20 Hz ut och hem med hela staden utöver
   `road_cart_market_runs_reach_their_stands_with_wheels_on_the_road`.
   Kontrollera krita, grepp, varubyte, dörrhandtag, blick och eskort. Inget
   grepp genom ett golv trots närhet. Prova privata gamla och nya sparningar
   under, på och intill trappa, fundament och loft, både vid start och i spel.
   Format 8 och `geometry_fingerprint` räcker inte för att visa fri plats.
   Jämför `a_save_in_the_service_doorway_walks_on_identically` och
   `the_shipped_city_round_trips_through_a_save_slot_unchanged`.
4. Regn på båda nivåerna vid samma XZ, även i glipor och under nock, med
   `named_cover_probes_and_open_square_are_classified` och `the_shipped_highmarket_walks_in_under_real_rain_and_trades_again`.
   Granska markväta, lyssnarhöjd och alla 15 platser. Skydda `SkinnersCourtDay`,
   `malt_passage_navigation_point_hears_crow_shutter_shoe_cluck_then_silence`
   vid 02:40, Tobins lykta 05:00–05:25 på sex arbetsdagar och mörk på Bellday,
   `the_real_city_shares_one_pose_buffer_only_among_washing_tiles`
   och `the_yard_loses_the_shaft_and_fabric_way_hides_then_reveals_the_crown`.
5. Blind ordning med samma HUD-mask. Kan läsaren peka ut skinnberedning,
   välja en fri väg när någon arbetar, hitta brunnen och trappan från andra hållet
   och se vad det ger att gå upp? Spara även misslyckanden. Uteslut uppvärmning,
   oladdade motiv, dubbletter och stopp under 0,10 som gångbevis. Matcha XZ
   inom 0,75, Y 0,15, vinkel 0,1°, tio spelminuter och väta 0,10. Striktare
   ögonprov vid snäv sikt. M7A ger separat besked om de två skyddade vyerna.

**Tid och kostnad.** Kartläggning och bildplanering 2026-12-19
22:02–23:15 +01:00, cirka 73 minuter inklusive gränsavstämning. Inga
egna tjänstejobb, byggen, tester eller spelprov. Logga fortsatt aktiv tid
per etapp (volym och gång, mark, bildkritik, rättning och omprov) skilt från
kö, bygge, bakning, start och första dyra bild. Jämför samma bas och maskin via M2. Räkna triangel-,
material-, ljus-, skugg-, kollisions- och batchskillnad samt
`batched_city_keeps_render_entity_count_bounded` under 4 000. Återanvänd
trä, sten, kalk, tvättens gemensamma rörelse och befintliga ljus. Mät två
varv K01 och K02 stilla 15 s vardera samt K05, K06 och K24 i rörelse utan
bilder under mätningen. Utelämna första och sista sekunden, redovisa p50,
p95, p99, max och andel över 100 ms. Vid avvikelse upprepa båda versionerna.
Kontrollera även X/Z 128, växling mot verkliga rutgränser på 330–390 och
430–490 m, glas, tyg, takkant och skugga åt båda håll.

Endast M2 kör i ordinarie `cathedral-alibi-build` via
`/home/ran/src/rust/cathedralbevy/scripts/capped_verification/worker.py`
från `/home/ran/src/rust/cathedralbevy` med 40 %-tak, låst revision och
kontrollsummor före och efter. Följ
`/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/CLAUDE.md` och
`/home/ran/tmp/cathedralbevy/vertikalitet/m7b-skinners/features/vertikalitet/KORNING.md`.
Tjänstemiljö `DISPLAY=:0`, `WINIT_UNIX_BACKEND=x11`, `XDG_RUNTIME_DIR=/run/user/1000`
och `BEVY_ASSET_ROOT=$PWD`. Dolt, ljudlöst, isolerat privat hem och egna
sparningar, `CATHEDRAL_HEADLESS=1`,
`CATHEDRAL_FAKE_BACKEND=1`, `WINIT_X11_SCALE_FACTOR=1` och `CATHEDRAL_DRIVE`.
Ordinarie arbetsyteprov och därutöver endast filtret `--ignored slow::`.
