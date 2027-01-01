Status: 2027-01-02 · Historik. Arbetet är klart, se [vertikalitet.md](../vertikalitet.md). Så stod det 2026-12-19: Bildläsning och kontrollvyer för 22 platser. Delarna efter M4 beskriver fortsatt arbete och är ännu inte köade.

# Läs den egna platsen

Jämför hela referensen med angivna gångvyer i
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/kameror.tsv`. Varje stycke beskriver den
avbildade platsen, vad man faktiskt ser i M0, ingreppets gräns och vem
som ska pröva det från en annan sida. Öppna prov här är skilda från
slutgranskarens fyra reserverade promenader. När flera platser har samma
ägare ska varje steg kunna visas för sig.

Behåll dagens torra Ombreval. Översätt vattenspeglingar till belyst sten,
våta övergångar och väder där det passar. Namn och verksamhet avgör
vilka delar av målningen som passar. Kontrollera rutter, tider och sikt i
`/home/ran/src/rust/cathedralbevy/lore/places/01_spatial_index.md`,
`/home/ran/src/rust/cathedralbevy/lore/places/02_canonical_gazetteer.md` och
`/home/ran/src/rust/cathedralbevy/lore/places/04_routes_and_sightlines.md`. M2 tar gemensamma anrop,
ändringar av mark, ljussystem, sim, äldre sparningar och delade prov.
Föreslagna framtida modulnamn anger separata kod- och testytor, inte
krav på en ny mekanik per plats.

## M1B · Bellfoot Passage

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/bellfoot_passage/bellfoot_passage_001.png`

En tung diagonal rider över ett mörkt rum och ramar in en ljus gata.
P01 → P01_2 går redan från upplysta anslag ut på torget. Bakåt visar
P08 en stängd vägg, P02 en trappa på sidan. Behåll mörkret, tyngden och
lyktorna. Ge både mitten och utsidan verklig passage till tornplanet,
genom ett räcke med sikt över torget och vidare ned en annan väg.
Mät P03/P04 och P06/P07, med P11 under gångbanan. Annan granskare går
snett mot trappan och följer P12/P13. Gå om i regn på båda nivåerna.

## M3A · Gaunt Passage

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/gaunt_passage/gaunt_passage_001.png`

I bilden ligger den ljusa utgången bakom bjälkar, salt och en lastkärra.
I spelet är mittpartiet en hög smal himmelsspringa med vanliga fönster.
A06 har 1,32 m mellan väggarna. Den nuvarande östra svängen är i praktiken
stängd. Bygg om bottenplanet hos Gaunt mot Ferrant. Låt den täckta
lastfickan höja taket lokalt, med sliten gångsten och ett verkligt galler.
Pröva A04 → A04_2 och A05. Från vardera mynningen ska nästa vrå döljas
tills man svängt. Jämför A09/A07 mot A06 från väster och A15/A12_1 mot
A04 från öster. A02/A03 missar motivet. Dessa är olika blickpunkter.
Mät också en obruten väg runt båda hörnen, skydd och hörsel.

## M3B · Ilvane

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_ilvane_chapel/the_ilvane_chapel_001.png`

Stora igenmurade bågar ger mått åt den enda djupa lilla gluggen i
förebilden. I05 visar en ljus rektangel i mörk sten. I04 visar två
standardfönster och ett dörrfält där cellen borde stå i centrum.
Ersätt murfälten på kapell och cell. Låt den slutna porten framträda
före livet i gluggen. Läs skydd, hylla och den nötta ståplatsen nedåt,
bevara ljuskilen i I06 och utsikten förbi två väntande. Prova I04/I07
och krita i I08. Granska från I01 och I10 → I10_1. Följ vägen från
I11 till nod 559 även om slutbilden bara blir positionsbevis.

## M4A · Old Sluice

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_sluice/the_sluice_001.png`

Valv i flera djup, massivt krön, lyftspår och sidoljus avslutar staden.
S01 → S01_1 visar två plana svarta fält. S03 kommer åt deras tunna
kanter på 13,19 m tvärs fronten. Låt den djupa, torra och tillslutna
vattenvägen läsas i kontrast till den riktiga sidovägen runt porten.
Behåll 50 m front på kant 2 och bakdörr 730. Granska S02 snett och
S04 från den trånga sidan, där man går 33,73 m fram mot ljuset.
Testa skuggans djup, lyftspår, hörn, regn och att omvägen blir begriplig.

## M4B · Coswalds gård

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/coswalds_yard/coswalds_yard_001.png`

En skulpterad sten i förgrunden, lyftlinor, öppen arbetsvåning, gavel och
ställning bildar en stigande följd fram till tornet. Y01–Y03 visar levande
lyft och enstaka upplag på en påfallande bar gård. Bygg stora verkstadsrum
längs gårdskanterna med ett skyddat arbetsplan över öppet arbete nedtill.
Mät Y05 intill kranen och Y07 längs 31,99 m av Fabric Way. Y06 stannar
efter 4,98 m vid stenupplaget intill ståndet. Prova även den riktiga
vagnslänken. Granska Y04 från sidan och Y08 över 33,12 m ritgolv med
tornet bakom. Behåll arbetande kran, kapitäl, mätplats och framkomlig last.

## M6A · Needle → Cinder Row

### Needle

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_needle/the_needle_001.png`

En bärare måste vrida sig mot väggen. Mörka våningar släpper in en
ljusremsa. H11 → H11_2 och H13 omvänt ger detta på ungefär 19,5 m.
I N01 öppnar det sig till cirka 55 m väggavstånd medan markremsan är
1,20. Vid N04 kring nod 68 är tvärsnittet fortfarande cirka 37 m.
Äg `needle_lane` mellan de verkliga fasaderna och den fria signalpunkten.
Bygg fram en bruten, trängre gång med förskjutna huskroppar och korta
mötesfickor. Skydda utblicken mellan f0138 och f0140 från H12. Undvik
intrång vid Gradine. Prova N01 över 25,93 m, syn till signalen, möte och
omväg för kärra. Granska N02/N03 åt motsatt håll och vid sidoinfarten.

### Cinder Row · bevara öppningarna

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/cinder_row/cinder_row_001.png`

Varma arbetsöppningar, valv i sockeln, smala vägghyllor och tyngd ovanför
ramar in gatan. C02 har 9,40 m mellan husen men känns tätare än många
smalare gator. C04–C06 visar det värdefulla spelet mellan lucka, skylt
och verkstad. Äg `cinder_fronts` efter Needle där värdar möts. Behåll de
små öppna väggpartierna, pröva avvikande djup, bärande sidor, nött nedre
sten och varmt motljus över glasarbetet. Prova vägen med brett glas,
dörrkontakt och den korta kupolglimten i C01_2. C01_1 skyms. Granska
från C03 samt C08 i kvällsljus. Skydda röda rutans siktlinje.

## M6B · Tanners' Slip → Alder Moorings

### Tanners' Slip

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/tanners_slip/tanners_slip_001.png`

Reparerad mörk mur, skinn i höjd med handen och arbetsrum under sneda
övervåningar gör att gränden vrider sig. F01_1 och F02 kantas av en
lång bar vägg. Ge `tanners_slip` en tydlig lagad brandsida och en
annan sida där torkramar bär över ett indraget arbete. Låt gränden
smalna kring en verklig krok och öppna igen mot fraktvägen. Kontrollera
möten, vändning och hantering av last i båda riktningarna. Annan
granskare går in från F03 och ut längs den obrutna gånglinjen.

### Alder Moorings

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_alder_moorings/the_alder_moorings_001.png`

Ett mörkt stenvalv ramar in lastning under ett högt, repbundet träplan.
I J01/J02 syns breda, likartade magasinssidor och trädet. Låt
`moorings_yards` omfatta lastgård och de inre sidorna av
`named_moorings_1` till `named_moorings_4`. Bygg verklig övergång
mellan lågt förvalv, djup lastplats och ljus hög gång med synliga upplag.
Skydda pilen, saltvägen och torra marken. Avtala kant mot Eel, Green
och Ox. Lämna dessa fasader åt deras ägare. Pröva sikt över och under
last, rörelse vid dörr och vagn. Granska J03 och en ny blick tillbaka
från den ljusa gården.

## M7A · Tallage → Tally Bridge → Cut

### Tallage

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_tallage/the_tallage_001.png`

I bilden står vågbommen i ett tätt flöde av lass mellan en låg vågstuga
och valven. T01–T03 visar en riktig bom men den delar en öppen yta
med spridda färgade stånd. Ge `tallage_front` en lastficka, väntkant
och ett djupt mottagningsrum i sikt mot bron. Nedre upplag ska förklara
vad som vägs och var kön tar vägen. Lås `named_copp_shop`, disken,
tjänstedörren och alla trösklar. Håll Gaunts yttre dörr och saltvägen fria.
Prova T03 mot T01, vik av från vagnen och gå bägge vägarna till Lise.
T04–T07 är funktionskontroller. Granska från T02 och ut från gårdstrappan.

### Tally Bridge

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_tally_bridge/the_tally_bridge_001.png`

Två valv med djupa ljusa intradoser bär ett mörkare bebyggt plan.
Q01 → Q01_2 går 32,86 m genom en mycket mörk undersida. I Q02/Q03
dominerar den långa raka balken över Cut även där valv redan byggs.
Bearbeta `named_tally_bridge` och undersidan i `tally_span`. Låt
bärande valvringar, varierad undersida och en tydlig övre passage ge
olika genomblickar från vardera körlinjen. Samordna befintliga valv med
M2. Lämna 10 m vagnsbana, gångsidor och kopplingen till Toll House fria.
Pröva last under bron. Granska Q03 i motsatt riktning och ta en ny
skymningsvy där solen skär genom bågarna.

### Cut

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_cut/the_cut_001.png`

Höga magasin pressar ihop perspektivet över en bred, verksam gata.
I U01–U03 kan man redan läsa långaxeln. Mellan väggarna är det cirka
23,40 m, med 10 m mittbana. De lika gavlarna och torra remsorna fortsätter
länge. Låt `cut_frontages` ge skilda arbetsavsnitt med djupa skyddade
butiksfronter, last på olika höjd och mindre skuggiga sidogator. Skydda
hundrameterssikten, körspår, bollarder, lastgång och befintliga broar.
Undanta Sluices front, Gaunt, Green och Eels anslutningar. Prova U01
i rörelse och U04 från sidan. U05 stiger 0,408 m och U06 0,258 m vid
befintliga avbrott. Granska dessa, korsning med last, U02 i motsatt
riktning och en hel vandring längs stråket med omvägar till dörrarna.

## M7B · Skinners' Court

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/skinners_court/skinners_court_001.png`

Den mörka infarten ramar in en hög gård med tvätt, lyft, gång över
huvudet och en smal kyrkglimt. K01/K02 ger mycket bar mark intill
mälteriet. K04 visar den värdefulla torninramningen. Låt
`skinners_court` ta gårdskanterna och anslutningen till
`named_malt_house` efter Coswald. Bygg en asymmetrisk arbetsgård
med en smal tillfart, en hög sida och öppet arbete nedtill. Prova gång
från Malt Passage mot ljuset, var lasten kan stanna och vad som faktiskt
syns uppåt. Skydda den föreskrivna tornvyn så att hela västfronten
fortfarande dröjer. Granska K04 och en ny sidovinkel. K03 missar motivet.

## M8A · Draper's Reach

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_drapers_reach/the_drapers_reach_001.png`

Referensens upprepade takstolar gör ett långt rum med en upplyst slits
längs ena sidan. Tygerna ligger i rummets tjocka kant. D01_1 öppnar
över 35 m i tvärsnitt. I D02–D04 ser man skyltar och enstaka balkonger.
Låt `drapers_walk` forma en sammanhängande täckt väg längs de sex
`named_cloth_hall`-husens brutna front med olika verkstadsdjup, verkliga
bärlinjer, öppningar mot solen och en högre sträckning vid torkloftet.
Undanta Wickmarkets stånd och Coswalds gård. Bevara båda trappornas
vägar, synligt loftljus från gården, handel och fri textillast. Byt
utsikt mellan marknad och arbete i böjen. Pröva D01_1 och D04, granska
D03 från andra hållet och D06 i regn. D01 skyms delvis.

## M8B · Hungry Ox

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_hungry_ox/the_hungry_ox_001.png`

Öppet mot blått kvällsljus, mörka bärande bjälkar och en djup samlingsplats
kring elden. O04–O06 visar skylten och en yttervägg. O03 visar en annan
sida av verksamheten. Noderna 718 och 530 ligger omkring 29 m isär.
Låt `ox_threshold` omfatta husets entré, tröskel och synliga djup bakom
öppningen. Visa hur värme och mäktig trästomme omsluter rummet redan
från gatan. Utred riktig gemensam golvyta innan en passage öppnas.
Dagens spelbara rumsmodell omfattar inte värdshuset. Undvik en dörr
som lovar mer än går att nå. Behåll stopet, oxskylten, den verkliga
serveringen och #099. Ändra inga nya arbetspass eller personer. Granska
från O05 och ta en tidigare kvällsvy av O06. O07–O10 räcker bara för
att visa det besvärliga mörkret.

## M9A · Eel Bridge → Maren's Green → Saint Maren

### Eel Bridge · bevara öppningen

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_eel_bridge/the_eel_bridge_001.png`

En diagonal trappa går upp till en bebodd övergång. Genom den höga
undergången fortsätter gatan. E02_1/E03 ger redan en vacker ljus
inramning, fiskeplats och mittstöd. E04/E05 visar den långa slutna
sidan. Ge `eel_crossing` ett djupare, genombrutet övre parti på
`named_eel_bridge` och pröva en användbar sidotillfart tillsammans med
Green. Ordna verklig landning före en ny trappa. Lås fönsterbänk och
spöets rörelse i #091, passage, last och ljus åt båda håll. Granska
E06 över 28,46 m tillbaka och den första glimten mot kyrkogården.

### Maren's Green

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/marens_green/marens_green_001.png`

Rök från fisken leder in mellan marknadsfickor till en upphöjd övergång
och kyrkan ovanför. M02/M03 visar stånd som separata öar. Låt
`green_landing` binda ihop rökställningar, försäljningsskydd, lastkant
och Eels trappläge. En kärra ska kunna bryta sikten tills man rundar
hörnet. Lämna öppen väg till varje köp och låt beläggning och skuggor
skifta där tak tar slut. Bevara försäljare, ålrök och klockans riktning.
Granska M04/M05 mot överliggaren från kyrkogårdsstråket. M01 missar
marknaden.

### Saint Maren

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/saint_marens_church/saint_marens_church_001.png`

En låg blek kyrka och gravar framför en högre takstad. En enkel
dörröverliggare får betydelse i mötet med kyrkogårdsmuren. I R04 är
kyrkan stor och mörk med en hög klocka. R01/R03 visar den lilla
benhusdörren. Bearbeta `maren_close` på `named_saint_marens` och
`named_charnel_house`. Ge hörnet skala genom skilda murplan, nött
tröskel, gravkant och en lägre portik. Låt den övre byggnadsmassan
träda tillbaka. Skydda procession, Smallvoice, laglig trappa och
överliggarens läsbarhet vid mötet. Prova från bron och R03. Granska
R06 snett och återvänd efter skymning. R02 och R05 visar fel motiv.

## M9B · Bellstand · bevara den öppna klockan

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_bellstand/the_bellstand_001.png`

Högt klockrum över plattform och åhörare. Skuggiga sidovalv pekar tillbaka
mot det upplysta tornet. B01/B02 låter redan Scolds kant lysa i tornet.
B03 visar torgets glesare sidor och straffstocken. Avgränsa
`bell_square` till torgets ankomstsidor och den lägre publikkanten.
Bevara `named_bellstand_tower`, Bellfoot, #092, utropare och all befintlig
funktion. Ge anslaget, lyssnarna och den första sidoblicken verkligt
rumsligt stöd utan att ställa tornet mitt på torget. Prova P01 ut mot
torget och B03 tillbaka. Granska B04 från Crookneck med klockan först,
plattformen sist, samt B01 under klockans nio provlägen.

## M11 · En sammanhängande väg mellan kyrka och marknad

### 1 · Lanthorn utifrån

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_lanthorn/the_lanthorn_001.png`

Två höga sidor ramar in en hel ros. Portarnas djupa bågar har verkligt
stöd och ovanför dem syns nästa våning. I L01, L04, L06 och G03 dominerar
ett ljust rektangulärt block. Rosen skymtar avskuren genom en smal
öppning. Bygg om själva förhållandet mellan port, rosfönster, strävpelare,
sidotorn och ställning. Visa glasets hela form från minst en vardaglig
ankomst och ge en gående skäl att vrida blicken upp längs stöden. Behåll
statyerna, arbetsställningens läge, dörrpassage, ljusväg och den avtalade
torntoppen sedd från Coswald. Pröva L01 framåt, granska från L06 och
från ena sidan av processionen, även när människor skymmer markplanet.

### 2 · Lanthorns inre

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_lanthorn/the_lanthorn_002.png`

Höga fria fält mellan pelarna får ögat att mäta höjden mot arbetet
på sidan. L02/L03 har redan en vacker hel ros och ett fritt långhus med
orgel. L05 till L05_2 ger 25,13 m obruten väg in mot det blå golvet och
solfläckarna. Låt ribbor och spetsbågar faktiskt mötas högt över
pelarknippena. Ge sidoskeppens arbete djup med dagsljus bakom. Bevara
öppen mittgång, mörka ytor, utsikt ut, orgel och arbetsvägar. Granska
från andra sidan med blicken längs en pelarrad och tillbaka mot glaset.
Återprova hela första leveransen efter genomgående hål i fronten.

### 3 · Gradine · bevara processionen

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_gradine/the_gradine_001.png`

Långa breda steg, sidoplan och grupper på väg mellan nivåer gör entrén
högtidlig. G01 ligger bakom en säljares duk. I G02–G04 går det att läsa
den stora riktningen över en ganska bar stenyta. G05/G06 och gången
G07–G09 visar en annan skala längs flanken. Där tar M1B först hand om
stegen och bron. Behåll den öppna vägen, bärningen mot båda husen och
utsikten från kyrkan. Låt låga sidoterrasser, avsatser att stanna på,
slitna stegkanter och lagd sten förklara hur marknaden når upp till
fronten. Pröva övergångarna längs hela G07 (25,4 m) och tillbaka längs
G08 (27,3 m). Granska i G09, G10–G12 i sidoljus och från övre vilplanet.
Kontrollera hela följet i rörelse, möten, genvägar och skymningsljus.

### 4 · Wickmarket från dag till tändning

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_wickmarket/the_wickmarket_001.png`

Buntar av vax hänger nära ögat under ett mörkt tak. Marknadens hörn
öppnar sig på djupet under en grupp takfall med torn över. W01_1/W01_2,
W02 och W03 visar statyer, gavlar och enstaka tydliga fruktstånd med
mycket plan mark emellan. Pröva klungor med verkliga gavlar, inre
lagerdjup, lyftluckor, högre ljust tak och ett lågt hörn där man ser
ljusstöparen arbeta. Ge kundsida, rörelse bakom bordet och lastväg
skilda mått. Håll riktningen ut mot Gradine öppen. Prova pris, handel,
varor, människor under tak, regnväg och W12 ut och tillbaka över
avståndsgränsen. Granska W02 i sidled förbi ett öppet fack.

`/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_wickmarket/the_wickmarket_002.png`

I den andra bilden får regnet ljusen vid stånden att fortsätta ned på
stenen. W08–W11 har redan långa reflexer och mörka gestalter. W04_2
har några fönster och en lykta i nästan svart omgivning. Kontrollera
ljuskällans höjd och riktning där arbetet pågår, våt kant vid droppet,
skyddad torr gång och mörkare bortre sida. Ändra inte hela stadens
exponering för att rädda ett enda motiv. Låt granskaren följa W01, W08
och W04 med identiska vinklar samt W07 och W11 i sidled. Man ska kunna
peka ut samma hörn, försäljare, fria steg och utgång utan namn i båda
ljuslägena. Gör om mörka eller oladdade försök före bedömning.
