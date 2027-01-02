Status: 2027-01-02 · Historik. Arbetet är klart, se [vertikalitet.md](../vertikalitet.md). Så stod det 2026-12-20: M0 bildbas och genomförandeplan. Bellfoot verifierad i M1B på `82d1af7`. Gradine återstår. M5–M10 har kartlagts inför senare beslut. Huvuduppgiften och slutgranskningen är öppna.

# Vertikalitet i Ombreval

Utgångspunkt är `/home/ran/src/rust/cathedralbevy/features/vertikalitet.md` i sin helhet.
Målet är att en vanlig promenad ska ändra karaktär flera gånger. Man ska förstå
varför en gata krymper, vad som pågår i skuggan, hur man tar sig upp och vad
som finns bakom nästa tak. En ny silhuett ska också märkas när man står
intill huset. Låt det finnas enstaka stora öppningar som förtjänar sin bredd.

## Välj läsning efter uppgift

* **Platsägare** börjar med sin korta delspec och sin rubrik i
  `/home/ran/src/rust/cathedralbevy/features/vertikalitet/PLATSER.md`. Där finns alla 24 referenser,
  faktiska spelmotiv, förslag till ändringar och en annan granskares vy.
* **Hus och mellanrum** använder `/home/ran/src/rust/cathedralbevy/features/vertikalitet/KVARTER.md`.
  Den delen gäller även långt från de 22 namngivna platserna.
* **Anrop, låsta gränser och provordning** finns i
  `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M2_samordning.md`. Läs det egna avsnittet.
* **Bildpar och kostnad** beskrivs i `/home/ran/src/rust/cathedralbevy/features/vertikalitet/KORNING.md`.
  `/home/ran/src/rust/cathedralbevy/features/vertikalitet/kameror.tsv` innehåller vanliga utvecklingsvyer.
  Arbetskopiorna ligger under `/home/ran/tmp/cathedralbevy/vertikalitet`.
  Börja med `/home/ran/tmp/cathedralbevy/underlag/evidence/m2/rapporter/m0-aktiva-bilder.tsv`
  för återfunna M0-bilder och `/home/ran/tmp/cathedralbevy/underlag/evidence/m2/rapporter`
  för de nya omproven. Efter avbrottet saknas en del bilder och sparningar.
  Fyll bara de luckor som berör nästa ingrepp, på senast godkända bas.

## M0 · Vad som styr arbetet

Jämförelsen gäller spelkoden från `d0678bf` på develop. `bb7abe8` och
`f916bb0` samt `b612fdd` tillförde kö och specifikationer. Samma verifierade binär, stad
och resurser användes. Bilderna togs före ingrepp i spelet. Av 320
utvecklingsbilder är 264 användbara för motivjämförelse. Övriga visar
bland annat stopp, skymmande personer, service och otillräckligt nattljus.
Fyra ytterligare promenader med 16 bilder är undanhållna för slutgranskning.

* Från H11 går man genom en mörk, 3,20 m bred gränd rakt ut mot N01 där
  fasaderna står ungefär 55 m från varandra. Den smala stenen fortsätter.
  Att bara ändra husens höjd skulle lämna det stora hålet i gångrummet.
* P03/P04 fastnar på var sin sida om samma stolpe. P06/P07 går redan
  8,71 m upp och ned bredvid den. Först måste hela den synliga trappan
  fungera. I A15 återstår bara 0,409 m mellan murarna.
* L02 visar en stark ros inifrån, L01 en svårläst hög front. W08 visar
  regnljus på en stor plan mark. W04 är för mörk för att bedöma detaljer.
  Pröva bärning, rum och lokalt ljus var för sig med samma kamera.
* Skydda **Bellstands** öppna klocka, **Gradines** procession och fri sikt,
  **Eel Bridges** mörka genomgång med fiskespöet och **Cinder Rows** små
  verkliga öppningar. Återbesök alla fyra före och efter varje bred ändring.

### Befintligt som måste överleva

Den äldre satsningen i `/home/ran/src/rust/cathedralbevy/features/implemented/verticality.md` är
genomförd. Läs dess äldre mått som historik från före krympningen. I basen
loggar staden bland annat 22 gallerier, 7 arkader, 66 gårdstrappor, 16
balkonger, 52 markiser och 48 lyftanordningar. Följ deras bärning och
verkliga nåbarhet när husen byts. Vid Cut är M0–M3 i
`/home/ran/src/rust/cathedralbevy/features/the_cut_improvements/the_cut_kerb.md` redan gjorda.
Öppna förslag bredvid ingår inte automatiskt.

Nuvarande rörelse, väder och trafik är beskrivna i
`/home/ran/src/rust/cathedralbevy/features/implemented/movement/README.md`,
`/home/ran/src/rust/cathedralbevy/features/implemented/weather.md` och
`/home/ran/src/rust/cathedralbevy/features/implemented/ambient_residents.md`.
Bevara Tallages rumsnivåer, offentlig väg, serviceväg och den pågående
världens sparningar från M5–M11 i
`/home/ran/src/rust/cathedralbevy/features/implemented/2026-09-04_gpt-6_astra_xhigh_suggestions_for_things_to_make_the_game_more_fun_to_play/implementation/plan/README.md`.
Där kvarstår användarens egen spelprövning. De 58 valda vardagsscenerna i
`/home/ran/src/rust/cathedralbevy/features/implemented/2026_12_15_another_session_of_more_ambient_stuff.md`
är verifierade sedan 2026-12-19 18:35. Kranen, stenhuggeriet, ljusen,
klockan, försäljningen och skyddet under tak är beroenden i denna stad.

## Ansvar, ordning och omfattning

Varje ägare har sin delspec, sin egen modul med undermapp och lokala prov ända till verifierat resultat.
Orkestratören samordnar arbetskopior. M2 ensam för in anrop och kör jobb.
M5 har en separat köändring som ⟨par 32⟩ med
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/M5A_ostra_husrader.md` och
`/home/ran/src/rust/cathedralbevy/features/vertikalitet/M5B_sodra_gardar.md`. Ytterligare grupper kräver avstämning.

| Aktiv rad och ägare | Modul och kontroller | När arbetet kan mötas |
|---|---|---|
| ⟨par 29⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M1A_husformer.md` | `house_forms`, H01–H08, H11–H16, V01 | M1B reserverar först. M1A levererar även verkliga fästen på oförändrade hus. |
| ⟨par 29⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M1B_gangnivaer.md` | `walking_levels`, P och G05–G18 | Bellfoot först med samma mark. Gradine kräver M1A och ny bakning. |
| ⟨par 30⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M3A_gaunt.md` | `gaunt`, endast Gaunt och Ferrant, A | Separat konturprov på samma bas som Gradine. |
| ⟨par 30⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M3B_ilvane.md` | `ilvane`, kapell och cell, I | Egen prövning med oförändrad mark före gemensam bakning. |
| ⟨par 31⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M4A_sluice.md` | `sluice`, endast porthuskant 2, S | Kan utvecklas fristående. Eget tillfälle efter första inkopplingarna. |
| ⟨par 31⟩ `/home/ran/src/rust/cathedralbevy/features/vertikalitet/M4B_coswald.md` | `coswald`, egna gårdsbyggnader, Y | Eget tillfälle efter M4A. Ny mark hanteras i separat bakning. |

**Godkänd riktning, separata köbeslut.** Varje rad nedan omfattar två möjliga
arbetskopior med skilda modeller, koordinater, prov och kameror. Pilar inom
en kolumn avser separata prövbara leveranser hos samma ägare. Följ ordningen
för överlappande stråk. Gemensam gräns eller ny typ beslutas före arbete.
Den första kartan över påverkade hus ska även visa grannar och sikten från
nästa kvarter. Vid träff i den andra ägarens karta delas arbetet i tid.

| Förslag | A | B | Beroende och avlösning |
|---|---|---|---|
| M5 | Östra bostadsrader och gårdskrokar X01–X03, H01/H03/H05/H07/H15/H16 | Södra bakgator X04/X05, H04. H08 är motprov. | Kartlägg först. Välj form efter M1A:s volymval och M2:s första omprov. Två lokala försök före stadsbred spridning. |
| M6 | Needle → Cinder, N/C | Tanner's Slip → Alder, F/J | Efter M5. Rör inte Gradines fästen, Green, Ox eller broarna. |
| M7 | Tallage → Tally Bridge → övriga Cut, T/Q/U | Skinners' Court med Malt Passage, K | Efter Gaunt, Sluice och Coswald. Bevara reserverade avsnitt vid Green och Eel. |
| M8 | Draper's Reach, D | Hungry Ox, O | Efter Coswald och Alder. Skilj tyghallarna från Wickmarket och värdshuset från Sluice. |
| M9 | Eel Bridge → Maren's Green → Saint Maren, E/M/R | Bellstand och torgets infarter, B | När Cut och trappan är låsta. Broblick och kyrkgård kräver en sammanhållen ägare. |
| M10 | Norra portvägar och verkstadsbaksidor H06, X06–X08 | Västra handelsgårdar H02, X09/X10 | Efter de berörda platsgränserna. Mät även vad som lämnats tomt i övriga distrikt. |

**M11 i följd** sammanför Lanthorns yttre, dess långhus, Gradines framsida
och Wickmarkets båda ljuslägen. Fyra separata avläsningar, samma ansvar
för öppningarna längs axeln. **M12** fördelar om och rättar svaga
mellansträckor över hela staden, provar skarvar och kostnad och följer upp
oberoende granskning. Gör tidiga omprov under alla etapper, även M11:s axel.

Planera för mer än två hela dygn av aktiv utveckling. Riktvärden för
arbetsinsats inklusive bildkritik och rättningar är 22–34 h för M1–M2,
18–30 h för M3–M4, 18–30 h för vanliga kvarter, 32–52 h för övriga
platsstråk och 16–28 h för centralaxel och samlad slutgranskning. Byggkö,
uppvärmning och väntan räknas separat. För logg över faktiskt arbete per
etapp. Orkestratören avgör när helheten kan bedömas.

## Vad varje leverans ska visa

1. Välj ett platsproblem och rita måttsatt plan och sektion med stöd, kropp,
   öppningar, fri höjd och sikt. Ange vad som ska lämnas orört. Kontrollera
   i spelhöjd innan samma lösning sprids. Flytta eller ta bort sådant som
   konkurrerar med huvudformen.
2. Jämför samma start och flera steg, åt andra hållet, uppåt och nedåt.
   Redovisa ett svagt utfall också. Går det att utan ortnamn peka ut
   vägen, verksamheten, nästa ljus och var man kan passera? Om en ny
   volym bara syns ovanifrån ska dess påverkan på gatan omprövas.
3. En annan granskare väljer sned vinkel och normal gång från angränsande
   gata, granskar bildpar utan etikett på ordningen och försöker motbevisa
   framkomlighet och orientering. Ägaren dokumenterar fynd, rättelse och
   omprov på samma koordinater. M2 provar också tidigare leveranser.
4. Till sist jämför en oberoende granskare fyra reserverade, obrutna
   sträckor med basen. Beskriv i ordning trånga, skyddade och öppna partier,
   igenkänning utan HUD, blindhörn, upprepning, riktning och synliga hopp.
   Vid rättelse blir den sträckan ett öppet regressionsprov. Ta då en ny
   undanhållen väg på bägge revisionerna. Behåll huvuduppgiften aktiv till
   godkänd helhetsgranskning och normalt verifierad revision.
