Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41 (det sista). Kvar: mätningen av 55 till 59 i 59:s natt. BC7, sist i filen, är bara en möjlighet.

Läget 2026-12-31: **Målet är nått på en ledig dator, i bygge 47.** Från start till spel tar det 7,1 s första gången och 6,3 därefter i bygge 53. Taken från 51 håller gränsen: 0,0 vid TK05 och 0,2 ± 0,14 ms vid TK07, gränsen är 0,3. Bygge 54 ritar omkring 0,25 ms långsammare än 52, av 7,3 (leverans 1266, justerat för att huvudtråden ibland låg på de små kärnorna). Kvar: Stone Gate kostar 0,34 ± 0,10 ms inne i valvet, och gränsen per port är 0,2.

# Farten tillbaka: 43 ritar omkring 2 ms långsammare än 38

Natten till 2026-12-25 mättes 36 till 43 på samma platser, 189 varv. En bildruta på Wickmarket klockan 12 med 1 000 extra
invånare har gått från 10,0 ms (38) till 12,6 (43). Målet är att komma tillbaka utan att något ser sämre ut.

**Allt mättes med en webbläsare på grafikkortet,** 15–20 % av en tråd, lika för alla byggen. Skillnaderna är flera gånger större än
spridningen, men gränserna döms först när en mätning gjorts utan den.

## Vad varje bygge kostar

| | 36 | 38 | 39 | 40 | 41 | 42 | 43 |
|---|---|---|---|---|---|---|---|
| Wickmarket (−17,4; 262), ms | 10,1 | 10,0 | 11,5 | 12,0 | 12,0 | 12,3 | 12,6 |
| The Cut (−166), ms | 9,5 | 9,7 | 11,1 | 11,3 | 11,3 | 11,8 | 12,2 |

* **39 är den största delen,** +1,2 till +1,5 ms överallt, också inne i katedralen där ingen gata syns. Allt kom med `39a`.
* 37 kostade 0,75 till 1,0 på fem av sju platser. 43 kostar 0,2 till 0,4 också där inget är ändrat.
* Den platta staden följer den klättrande. Tända lyktor kostar inget extra. De nya figurerna är snabbare än de gamla.
* Långhuset fullt av folk på Bellday kostar 2 ms mot en vanlig dag. Gränsen var 4.
* Starten: kall 4,7 → 6,6 s, varm 3,2 → 4,2 s, från 36 till 43.

## Var tiden går

* **Inte bildpunkterna:** skillnaden är lika stor i 640 × 360.
* **Inte skuggorna, mer än till en del:** 1,3 av 1,4 ms finns kvar på Wickmarket utan dem.
* **Inte huvudtråden:** utan folk är den lika snabb i 43 som i 34. Den väntar på renderaren.
* **Kvar är renderarens arbete på processorn.** Mest misstänkt: stadens egna materialsorter (`ExtendedMaterial` med egen
  `MaterialPlugin`, utan `#[bindless]`). De var 2 i 35, 4 i 36–38, 6 i 39–42 och 7 i 43. Bygge 41 lade inte till någon och kostade
  nästan inget. Det är ett samband, inte ett bevis: slussen blev inte dyrare i 37, och 40 kostade 0,3 utan ny sort.
* **Skuggorna är ändå den största enskilda posten:** 2 ms på Wickmarket, och omkring 5 av 14 ms inne i långhuset, där solens
  skuggor ritar staden utanför.

## Ordning

1. **Prov av orsaken: visad.** `CATHEDRAL_PLAIN_MATERIALS=1` lägger stadens vanliga material på gator, väggar, tak, hällar och gräs.
   Samma program, fyra varv av varje: Wickmarket 12,4 → 11,2 ms, The Cut 11,8 → 10,9, långhuset 14,3 → 13,0. Det mesta kostar för
   att materialen används, inte för att sorterna är registrerade.
2. **Rättningen, i develop (45):** en gemensam bindgrupp per sort och hälften så många material, samma utseende. Mätt i samma
   program med och utan: −0,75 ms på Wickmarket, −0,65 i The Cut, −0,81 i långhuset. Den gemensamma bindningen är hela
   vinsten. Kvar till stadens vanliga material: 0,45 till 0,8 ms.
3. **Långhuset, i develop (45):** solens och lampornas skuggor ritar inte det som ingen ser inifrån, −1,33 ms.
   **Skrivet till 46:** samma hörnlayout i alla nät, så att varje skugga behöver hälften så många satser.
4. **Regnet, i develop (46):** på Wickmarket 20,0 → 13,9 ms, 0,4 över torrt väder. Alla utan tak sökte en väg genom hela staden till
   alla skydd, om och om igen. Nu prövas bara de som ligger nära nog. En dimma som bara fanns i beställt regn är också borta.
   **Hörnlayouten, klädernas bindning och tangenterna, i develop (46):** 0,17–0,25 ms tillsammans, mycket mindre än väntat.
   **Hörnen på håll, skrivet till 47:** Wickmarket ritar 853 000 fler trianglar per pass än i 38, nästan alla från nya platser bortom
   120 m. Därefter fönsterkarmar, luckor, räcken, korsvirke och mark på håll, som är lika i 38.
5. **Starten, skriven till 50, inte mätt.** `[opening]` räknar först från den bildruta då staden redan är byggd. Hela väntan, kall, i den
   klättrande staden: 38 8,1 s, 46 10,2 och 47 11,8. Så här fördelas de 11,8: marken 1,6 s innan fönstret finns, husen, gatstenen och
   platserna 4,5, två långa bildrutor 2,7 och grafikkortets program 3,2. I 50 räknas marken på en egen tråd från första raden, gatstenen
   samtidigt med husen, bildernas mindre kopior samtidigt med varandra, och tolv trådar i stället för fyra bygger programmen
   (`CATHEDRAL_FOUR_BUILDERS=1` ger fyra). Raden `[start]` i loggen säger när varje steg blev klart.
   **Marken i den klättrande staden, skriven till 51, inte mätt.** Den räknas ut vid varje start, omkring 1,3 s. Tre saker tog det mesta av
   den tid som inte går på flera trådar: höjden i varje hörn mättes mot alla avsatser i närheten, varje hörn slogs upp en gång per
   triangel, och tabellerna räknades efter varandra. Marken ska bli densamma till sista biten: provet `slow::the_ground_has_sums` skriver
   ut summor som jämförs mellan två byggen. Håller marken ändå upp starten mer än 0,3 s (`ground` minus `card` i `[start]`) bakas den
   till en fil (929).
   **Mätt i 50, release** (`measure-n50e-release`): hela väntan 8,4 s kallt och 7,0 varmt. De två största stegen är bilder och nät till
   grafikkortet, 1,64 s, och grafikkortets program, 1,18 s varmt och 2,47 kallt.
   **Programmen och bilderna, skrivet till 52, inte mätt** (leverans 1029). Himlens ljus kommer till kameran omkring 0,55 s efter att
   materialen är klara, och då beställdes varje program i huvudbilden en gång till. Nu får ritaren veta det från första bildrutan
   (`CATHEDRAL_LATE_SKY=1` ger det gamla). Antalet program sist på `[start]`-raden var 196 och ska sjunka. Bilderna lämnas över till
   ritaren i stället för att kopieras (`CATHEDRAL_KEEP_PICTURES=1` ger det gamla). `[start]` har tre nya tider: `handed over`, när
   ritaren tar över, `pictures up` och `meshes up`, när bilderna och näten är skickade, var för sig. En rad
   `[opening] to the graphics card in one frame` säger hur många MB det var av varje.
6. Simuleringens toppar över 12 ms står i [jamnare_bildrutor.md](jamnare_bildrutor.md).

**Tills orsaken är känd: inga nya materialsorter.** En ny plats använder dem som finns.

## Läget 2026-12-25 13:51, mätt i samma jobb, fyra varv av varje

| Plats, ms | 38 | 45 | 46 |
|---|---|---|---|
| Wickmarket | 11,2 | 13,8 | 13,5 |
| Wickmarket i beställt regn | 17,2 | 20,0 | 13,9 |
| The Cut | 10,2 | 12,2 | 11,8 |
| Långhuset | 15,6 | 13,3 | 12,9 |

Med en webbläsare på grafikkortet. Jämför bara tal inom samma jobb. Långhuset är snabbare än i 38. The Cut har 1,6 ms kvar och
Wickmarket 2,3. Att bygga spelet utan mellanfiler ger ingen fart, det är prövat.

## Läget 2026-12-26 04:10, bygge 47, mätt i samma jobb

Hela bildrutan med 1 000 extra invånare, ingen webbläsare på grafikkortet. Median av de lugna sekunderna, ms:

| Plats | 38 | 46 | 47 |
|---|---|---|---|
| Wickmarket | 10,2 | 9,1 | 9,2 |
| Wickmarket i regn | 10,6 | 8,9 | 9,2 |
| The Cut | 9,0 | 8,6 | 8,9 |
| Långhuset | 10,7 | 9,9 | 9,5 |

I natt bestämde processorn farten. **Grafikkortets egen tid** på Wickmarket i regn, som störs mycket mindre: 38 2,98, 46 3,96 och 47 3,35 ms.
Regeln för hus på långt håll står för 0,57 av det. Hörnen där gick från 18,0 till 12,6 miljoner, mot 14,3 i 38.

* **Skillnader på 0,2 ms går inte att se i bildrutans tal.** Korta stötar tog omkring 15 % av tiden, orsaken är okänd.
* **Skuggpassen mäts inte för sig än.** Gator bygger det, så att två varv räcker.
* **Inte mätt:** samma sak på dagen med en webbläsare, som delar grafikkortet. Där låg 46 2,3 ms över 38 på Wickmarket.

## Trianglarna från Wickmarket, 2026-12-31, räknat och inte mätt

Gränsen från Wickmarket är 3 230 000 trianglar i sikte, och bygge 55 hade 3 228 386. Den är inte höjd. I stället är staden billigare att rita på håll:

| Vad | Förut | Nu | Från |
|---|---:|---:|---|
| Katedralens sten, spröjs och figurer | 528 683 | 235 722 | 250 m |
| Stenarna i Saint Maren's väggar | 84 844 | 18 252 | 120 m och mer |
| Ställningen runt norra tornet | 25 184 | 4 946 | 120 m och mer |
| **Allt i sikte från Wickmarket, provets tal** | **3 228 386** | **2 841 090** | |
| **Allt i sikte från The Cut, gränsen är 2 320 000** | **2 301 862** | **1 988 870** | |

* **Så gjordes det.** Katedralen huggs en gång till med samma verktyg, och det som skiljer mindre än 6 cm huggs inte. En sten som sticker ut mindre än
  6 cm ur en vägg blir bara sin framsida. Ställningen var undantagen för att namnet börjar på Lanthorn, och får nu samma regel som allt annat.
* **Jämfört i bild** i en egen enkel ritare, från sex platser strax bortom bytet, tre av dem också i lågt ljus: i snitt skiljer det högst 0,2 steg av 255, och
  0,2 % av bilden skiljer mer än 30. Rosen från Wickmarket, dubbelt förstorad, skiljer 0,9 i snitt. Inte sett i spelet.
* **Väntat i tid:** omkring 0,27 ms kortare bildruta på Wickmarket. **Det mesta är plats åt nya saker:** 389 000 trianglar till gränsen. Mätplanen är `scripts/afar/MATPLAN.md`, spaken `CATHEDRAL_FINE_EVERYWHERE=3`.
* **Provkört i molnet** ovanpå `3b9ddc79`: 3 663 vardagsprov och 43 långsamma gröna, 0 röda. Provet på Wickmarket har kvar sin gräns.
* **Priset:** kyrkans andra huggning är tre meshar och omkring 26 MB till på grafikkortet, och den görs på en egen tråd i starten. Staden har 3 927 meshar.
* **Räkna själv:** `scripts/afar/README.md`. Där syns vad varje sak kostar från en plats, så börja där när gränsen är nära igen.
* **Prövat och bortvalt:** en grövre regel för allt från 240 m. Den tog bort korsvirket på husen vid Maren's Green, och det syntes. Så försiktig att den
  inte syntes gav den bara 42 000 trianglar.
* **Rummet i Hungry Ox** räknas med i gränsen, omkring 83 000 trianglar, fast spelet gömmer det för den som inte ser in. Provet är strängare än spelet där.

**Taken vid Gradine och (−38; 108) behöver ingen rättning.** Fyra varv sa 0,5 ms, åtta varv sa 0,2 ± 0,14 och 0,0. Räknat ur formerna är de nya taken
29 439 och 19 703 trianglar fler i sikte och 174 499 och 114 076 fler i skuggkartorna, vilket är omkring 0,07 och 0,05 ms. Det stämmer med åtta varv och
inte med fyra.

## Möjligt senare: bilderna packade på grafikkortet (BC7)

Status: inte påbörjat. Beslutas när `pictures up` och `meshes up` är mätta i 52. **Är det bilderna som tar uppladdningens tid är det här
nästa steg, är det näten ger det nästan ingenting i starten.** Talen är räknade ur filerna 2026-12-29. Hela spelets minne på kortet är inte mätt;
läs det med `nvidia-smi --query-gpu=memory.used` i ett mätjobb, före och efter.

Alla bilder ligger okomprimerade på kortet i dag, 4 byte per bildpunkt. BC7 och BC5 är kortets egna format med 1 byte.

| Bilder | Filer | På kortet nu, MB | Packade, MB | Format |
|---|---:|---:|---:|---|
| Färger: sten, trä, golv, puts | 34 | 498 | 124 | BC7 |
| Folk, kläder och djur | 57 | 154 | 39 | BC7 |
| Reliefer | 20 | 144 | 36 | BC5, bara lutningen i två led |
| Hur våta golven är | 3 | 33 | 8 | BC7 |
| Glasmålningarna och rosfönstret | 3 | 17 | 17 | som nu |
| Gatans relief och väggarnas slitage | 2 | 22 | 22 | som nu |
| Stadens gatukarta, en stad i taget | 1 | 31 | 31 | som nu |
| **Summa** | **120** | **899** | **277** | |

Dessutom finns omkring 0,1 GB PNG-bilder. De kan packas på samma sätt om de först görs om till KTX2. På disken blir filerna högst lika stora
som på kortet, 277 MB mot 304 nu.

**Vad provet visade.** Varje fil är prövad på ett litet utsnitt, med en egen enkel packare som bara använder ett av formatets åtta lägen. Ett
färdigt verktyg ger lika bra eller bättre bilder.

* **Färgerna klarar det,** folk och kläder också. Vid full storlek är 99 % av bildpunkterna högst 5 steg fel av 255, och bredvid den gamla bilden
  syns ingen skillnad. Sämst av dem är gatstenen och Coswalds lera.
* **Glaset klarar det inte.** Blyspröjsen är smala och skarpa mot starka färger, och där blev felen upp till 215 av 255.
* **Relieferna klarar inte BC7.** Lutningen blir i snitt 1 till 4 grader fel, och mest i fogarna, där ljuset syns. De ska ha BC5, som packar två
  led var för sig. Bevy känner igen formatet och räknar ut det tredje ledet, och ingen av stadens egna skuggare läser dem.
* **Gatukartan, gatans relief och väggarnas slitage lämnas.** De har fyra tal i varje bildpunkt som inte hör ihop, och i de mindre kopiorna blev felen upp
  till 172 av 255. Gatornas kanter hade hamnat fel.

**Vad det kräver:**

1. **En packare.** Det finns inget verktyg på datorn, och inget laddas ner. Provets packare räknar rätt men skriver ingen fil. Alla bilder tar
   uppskattningsvis 6 till 7 minuter på en tråd.
2. **Originalen kvar.** Målarskripten skriver okomprimerat, och förhandsritarna läser filerna direkt. Antingen lär de sig formatet eller så sparas båda.
3. **Ett grafikkort som kan formatet.** Alla vanliga datorkort kan det. Ett kort som inte kan det visar ingen bild alls där.
4. **Omkring 200 MB nya filer i Git LFS,** en gång. Checka in dem först när bild sagt ja.

**Vad bild behöver se,** samma kameror före och efter, i full storlek:

* gatstenen och husens sten på två meters håll, torrt och vått, i lågt sidoljus
* saltväggen i Gaunt Passage och putsen, där mjuka övergångar kan få trappsteg
* murgrönan och löven på Ilvane, där kanten är genomskinlig: på håll blev felen upp till 81 av 255
* leran i Coswald's Yard, torr och våt, för att hur våt den är ligger i samma bild som färgen
* fyra ansikten och två dräkter på en meters håll

**Det fäller:** synliga rutor på fyra bildpunkter, färgtrappor i puts eller himmel, reliefer som ser kantiga ut i släpljus, eller mindre än 0,3 s
kortare start.

## Klart när

* Wickmarket och The Cut ligger högst 0,5 ms över 38 med 1 000 extra invånare, i båda städerna, mätt utan annan last.
* Långhuset tomt klockan 12 ligger högst 0,5 ms över 37.
* Kontaktkartorna före och efter ser likadana ut.

Siffrorna: `underlag/evidence/integr/plan/natt-2026-12-25/*.tsv`, sammanfattade i leverans 739.

## Så läses en mätning, från bygge 49

`python3 scripts/perf_places.py MAPP` läser alla varv i en mapp och delar upp dem efter `tp`. För varje plats står bildrutan,
grafikkortets tid i passen, skuggkartornas tid för sig och hörnen i båda. Förut hade loggen kortets tid bara för den sista
platsen, och skuggorna mättes inte alls.

`python3 scripts/perf_start.py MAPP` läser starten på samma sätt, kallt och varmt var för sig. **Talet som följs är `wait`: hela väntan från
processens start tills staden syns.** `opening` är bara slutet av den. `--steps` skriver när varje steg blev klart. 47 kallt: 11,8 s.

**En stöt på några sekunder stryks av sig själv.** Då blir allt i bildrutan lika mycket långsammare, omkring en tredjedel, fast
spelet inte gör mer. Troligen slåss trådarna om processorns sex stora kärnor. På en liten kärna tar arbete i minnet 1,5 gånger så lång tid, och två
trådar som delar en stor får knappt mer än halva var. Spelet mäter därför båda på huvudtråden. Sådana fönster räknas inte, och
inte heller de där klockan är låg, andra program tar mer än en och en halv kärna eller värmen stryper processorn. Sist skriver
läsaren hur många de var och vad som var fel. **Bind inte spelet till de stora kärnorna.** Det är prövat med last på datorn, och
då blev trådarna långsammare, för de fick dela.
