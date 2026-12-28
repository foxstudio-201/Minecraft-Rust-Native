from PIL import Image,ImageChops
from pathlib import Path
q=Path("qa/milestone-119dev-redstone-live-final")
for n in ("native-redstone-lit","native-redstone-unlit","native-redstone-reset"):
    Image.open(q/(n+".bmp")).convert("RGB").save(q/(n+".png"))
a=Image.open(q/"native-redstone-unlit.png")
b=Image.open(q/"native-redstone-lit.png")
c=Image.open(q/"native-redstone-reset.png")
for n,x,y in (("unlit_lit",a,b),("unlit_reset",a,c)):
    d=ImageChops.difference(x,y); print(n,sum(1 for p in d.getdata() if p!=(0,0,0)),d.getbbox())
for n in ("native-frame","native-source-overworld","native-deep-ore-after"):
    a=Image.open(q/(n+".bmp")).convert("RGB")
    b=Image.open(Path("qa/milestone-118dev-deep-ore-live-final")/(n+".bmp")).convert("RGB")
    d=ImageChops.difference(a,b);print(n,"previous_pixel_change",sum(1 for p in d.getdata() if p!=(0,0,0)))
