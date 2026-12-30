from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys
from PIL import Image, ImageDraw, ImageFont
F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',22)
ut,wide=sys.argv[1],int(sys.argv[2]); rows=[a.split('|') for a in sys.argv[3:]]
ims=[]
for r in rows:
    line=[]
    for c in r:
        parts=c.split('='); path=parts[0]; text=parts[1] if len(parts)>1 else ''; im=Image.open(path).convert('RGB')
        if len(parts)>2: x0,y0,x1,y1=map(float,parts[2].split(',')); im=im.crop((int(x0*im.width),int(y0*im.height),int(x1*im.width),int(y1*im.height)))
        im=im.resize((wide,int(im.height*wide/im.width)),Image.LANCZOS); d=ImageDraw.Draw(im); w=d.textlength(text,font=F); d.rectangle((0,0,w+16,32),fill=(0,0,0)); d.text((8,3),text,fill=(255,255,255),font=F); line.append(im)
    ims.append(line)
W=max(sum(i.width+6 for i in l) for l in ims); H=sum(max(i.height for i in l)+6 for l in ims)
o=Image.new('RGB',(W,H),(20,20,20)); y=0
for l in ims:
    x=0
    for i in l: o.paste(i,(x,y)); x+=i.width+6
    y+=max(i.height for i in l)+6
o.save(ut,quality=88); print(o.size)
