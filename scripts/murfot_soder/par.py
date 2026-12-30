from rot import HERE, IN, ROOT, TEX, UT
import sys
from PIL import Image
ut,*filer=sys.argv[1:]; B=[Image.open(f).convert('RGB') for f in filer]; w,h=B[0].size; k=len(B)//2
A=Image.new('RGB',(k*(w//2+6),2*(h//2+6)),'white')
for i,b in enumerate(B): A.paste(b.resize((w//2,h//2),1),((i//2)*(w//2+6),(i%2)*(h//2+6)))
A.save(ut,quality=90)
