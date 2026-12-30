
F=lambda e,*p: strip(e,p)
# 1 Murarnas lagningsplats, kant 0
add(1,'hinder','skjul for bruk och verktyg',box(0,199,206,0,3.4))
add(1,'hinder','stottor',[box(0,180.4,180.8,0,3.9),box(0,183,183.4,0,3.9)])
add(1,'hinder','sorterad sten',[box(0,175,181,5.5,7.2),box(0,176,181,8.6,10)])
add(1,'hinder','lyftbock',[box(0,199.6,200,5.4,5.8),box(0,203,203.4,5.4,5.8),box(0,201,202,8.6,9.6)])
add(1,'hinder','halv strava med valvbage',box(0,176,178.4,0,2.1))
add(1,'mjuk','brackan lamnas bar',box(0,185,197,0.6,9))
add('l','hinder','virke och skjul',[box(0,143,150,0,3.6),box(0,151.5,157,1.5,3.2)])
add('l','hinder','.stangsel',F(0,(142,.5),(142,11),(150,11.3)))
# kant 1
add('l','hinder','trappa A',box(1,47,54.5,0,2.0))
add('l','over','.trappa upp',F(1,(54.5,1.4),(66.5,1.4)))
add('l','hinder','halmskjul och gard',[box(1,72,78,0,3.0)]+F(1,(70.5,.5),(70.5,12.5),(82,12.5),(82,10.5))+F(1,(82,8.8),(82,.5)))
add('l','mjuk','.taappa',box(1,71.5,81.5,3.6,11.6))
add('l','hinder','strava',box(1,93,95.4,0,2))
# 2 hjulmakaren
add(2,'hinder','hjulmakarens skjul',box(1,122,130,0,4))
add(2,'hinder','hjul pa rad',box(1,131.5,140,0,1.3))
add(2,'hinder','vagn pa bockar',box(1,124,128.4,7.6,9.6))
add(2,'hinder','plat for jarnringar',box(1,132.5,134.7,6.5,8.7))
add(2,'hinder','.racke',F(1,(120.5,.5),(120.5,12.5),(129.5,13.2)))
# 3 ugnen
add(3,'hinder','krukmakarnas ugn',box(1,164,168.6,3.2,7.8))
add(3,'hinder','torkskjul',box(1,170.5,180.5,0,3.6))
add(3,'hinder','skarvhog',box(1,156,162,0.4,3))
add(3,'hinder','lergrop med brador',box(1,172,175.5,9.2,11.6))
add(3,'hinder','ved och ris',box(1,177.5,181.5,8.8,10.2))
add(3,'hinder','.mur',F(1,(154.5,.5),(154.5,14.2),(161,14.6))+F(1,(171,15),(183,15.3),(183,.5)))
# 4 milisen
add('l','hinder','stor strava',box(1,204,206.4,0,2))
add('l','hinder','trappa B',box(1,229.5,237,0,2.0)); add('l','over','.trappa upp',F(1,(237,1.4),(248.5,1.4)))
add(4,'hinder','stang med spjut och tre tomma krokar',box(1,270.5,281.5,0,2.4))
add(4,'hinder','sex palar',[box(1,u,u+.35,d,d+.35) for u in (254,258,262) for d in (9.5,13)])
add(4,'hinder','lag bank av jord',box(1,282.4,284.2,3,13))
add(4,'hinder','.stock att sitta pa',box(1,268,273,17.4,17.9))
add(4,'mjuk','trampad plan',box(1,250,286,2.6,17))
# trappa C vid nattlagret
add('l','hinder','trappa C, sovplats under',box(1,392,399.5,0,2.0)); add('l','over','.trappa upp',F(1,(399.5,1.4),(411.5,1.4)))
# NO: eldskjulet i kartans matt
add('b','hinder','brandskjul med stegar',[np.array([(264,-425),(256,-424),(256.45,-420.6),(264.45,-421.6)])])
add('b','over','lina',[np.array([(252.8,-438.4),(250.5,-425.2),(250.6,-425.2)])])
# 5 formarna, kant 3
add(5,'hinder','krossade klockformar',[box(3,74,79,0.4,4),box(3,80,86,0.4,5.2),box(3,87,93,0.4,3.6),box(3,82,85.5,8.5,11)])
add(5,'hinder','vagn med lera',box(3,90,93.4,9.6,11.3))
add(5,'hinder','.mur',F(3,(72,.5),(72,16),(80,16.6))+F(3,(88,17),(96,17.2),(96,8)))
add('l','hinder','fahus och hage',[box(3,120,128.5,0,4)]+F(3,(119,.5),(119,13.5),(134,13.5),(134,.5)))
# gaturensarna
add('b','hinder','tre fack for gatans smuts',[box(3,150,162,0,.6),box(3,150,150.5,0,4.6),box(3,153.8,154.3,0,4.6),box(3,157.6,158.1,0,4.6),box(3,161.5,162,0,4.6)])
add('b','hinder','karra',box(3,164,167.6,5.6,7.4))
add('b','hinder','.stangsel',F(3,(148,.5),(148,14),(156,14.2))+F(3,(162,14.3),(171,14.5),(171,.5)))
# bagarnas ris
add('l','hinder','bagarnas ris',[box(3,254,262,0.4,1.9),box(3,263,269,0,3.2),box(3,270,277,0.4,1.9)])
add('l','hinder','strava',box(3,281,283.4,0,2))
# 6 tradgarden
for i,(a,b,q) in enumerate(((291,300.5,13.2),(301,311,13.6),(337.5,347,13.0),(347.5,357,12.4))):
    add(6,'hinder','.tappa',F(3,(a,.5),(a,q),(b-2.4,q))+F(3,(b-1,q),(b,q),(b,.5)))
    add(6,'mjuk','tappa %d'%(i+1),box(3,a+.5,b-.5,1.4,q-1))
add(6,'hinder','svinstia i tornets horn',[box(3,313,316.6,0,3)]+F(3,(311.5,8.5),(318.5,8.5)))
add(6,'hinder','tak mot muren',box(3,341,345,0,2.8))
# 7 portarna
add(7,'hinder','slussens gamla portar',[box(3,400,405.2,0,2.2),box(3,406.4,411.4,0,2.0)])
add(7,'hinder','lyfthjul',box(3,396,398.2,3,4))
add(7,'hinder','stolpar',[box(3,378,378.3,5,5.3),box(3,378,378.3,12,12.3),box(3,389,389.3,8.5,8.8),box(3,397,397.3,12,12.3)])
add(7,'over','.linor',F(3,(378.1,5.1),(389.1,8.6),(401,2))+F(3,(378.1,12.1),(389.1,8.6),(397.1,12.1)))
add(7,'hinder','kittel under tak',box(3,379,383.5,0,3))
add('l','hinder','strava',box(3,367,369.4,0,2))
