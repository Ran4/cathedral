"""Bildbladet till forslaget: forslagsblad.py UT. En rad per plats, tva bilder var, med text. PIL, nagra sekunder."""
from rot import HERE, IN, ROOT, TEX, UT
import sys, os
from PIL import Image, ImageDraw, ImageFont
B=UT+'/bilder/'
R=[('1','Det gamla Stone House',(('wall_river','S-07'),('wall_river','gallret-nara'),('wall_loads','facket')),'Tullen håller varor där de förr höll folk. Ett av de sex facken är tomt men har tre namn'),
   ('2','Säckarna och arrendena',(('wall_sacks','sackarna'),('wall_sacks','under'),('wall_slips','linet-kant')),'Kornsäckar på tork tvärs över gatan, och sex täppor med en sak var'),
   ('3','Barkkvarnen',(('wall_bark','kvarnen'),('wall_bark','fran-soder'),('wall_bark','S-04')),'En sten som rullar i sitt spår, och bark under tak på meterhöga stenar'),
   ('4','Stöttorna över gränden',(('wall_shores','V-03'),('wall_shores','inunder'),('wall_shores','tavlan')),'Husen lutar sig mot muren. Avtalet sitter på varje bjälke, med Ede Netts röda ringar'),
   ('5','Renns torra rum',(('wall_boat','sida'),('wall_boat','under'),('wall_boat','S-02')),'En uppochnervänd båt på ben. Bara halva golvet är lagt, av brädor som andra har tappat'),
   ('6','Packsadlarna',(('wall_saddles','sadlarna'),('wall_saddles','kroken'),('wall_saddles','V-05')),'En krok för varje djur och en skåra för varje resa. Under en grimma är stången tom'),
   ('7','Handkärrans hus',(('wall_barrow','huset'),('wall_barrow','S-08'),('wall_barrow','bortifran')),'Grändens enda kärra bor bättre än folk')]
W,H,KANT,TXT=672,378,8,58
def typ(n):
    for p in ('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf','/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'):
        if os.path.exists(p): return ImageFont.truetype(p,n)
    return ImageFont.load_default()
A=Image.new('RGB',(3*W+4*KANT,len(R)*(H+TXT)+KANT),(24,24,26)); d=ImageDraw.Draw(A); saknas=[]
for i,(n,namn,vyer,rad) in enumerate(R):
    y=KANT+i*(H+TXT); d.text((KANT+4,y+4),n+'. '+namn,font=typ(24),fill=(240,236,226)); d.text((KANT+4,y+33),rad,font=typ(15),fill=(176,172,162))
    for j,(g,v) in enumerate(vyer):
        f=f'{B}{g}/{v}-terraces-noon.png'
        if not os.path.exists(f): saknas.append(f); continue
        A.paste(Image.open(f).convert('RGB').resize((W,H),1),(KANT+j*(W+KANT),y+TXT-4))
A.save(sys.argv[1],quality=88); print(A.size,'saknas',saknas)
