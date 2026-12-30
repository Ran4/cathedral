"""blad.py UT.jpg RUBRIK mapp/bild=text ... : ett blad av bilderna i ut, tva i bredd, med text under. mapp/bild-level ar den platta staden."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import sys
from PIL import Image, ImageDraw, ImageFont
out,title,*items=sys.argv[1:]
def font(n):
    for f in ('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf','/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf'):
        try: return ImageFont.truetype(f,n)
        except OSError: pass
    return ImageFont.load_default()
W=960; cells=[]
for it in items:
    p,text=it.split('=',1); im=Image.open(HERE+'/ut/'+(p if p.endswith(('-terraces','-level')) else p+'-terraces')+'-noon.png').convert('RGB'); im=im.resize((W,round(im.height*W/im.width)),Image.LANCZOS); cells.append((im,text))
h=max(c[0].height for c in cells)+44; rows=(len(cells)+1)//2; S=Image.new('RGB',(2*W+12,64+rows*(h+10)),(246,244,238)); d=ImageDraw.Draw(S); d.text((14,14),title,fill=(20,20,20),font=font(30))
for i,(im,text) in enumerate(cells):
    x,y=(i%2)*(W+12),64+(i//2)*(h+10); S.paste(im,(x,y)); d.text((x+10,y+im.height+8),text,fill=(30,30,30),font=font(22))
S.save(out,quality=90); print(out,S.size)
