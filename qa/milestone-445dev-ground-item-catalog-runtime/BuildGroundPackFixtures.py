from pathlib import Path
from PIL import Image
import zipfile,json,io,sys,hashlib
q=Path(sys.argv[1]);assert q.name=='milestone-445dev-ground-item-catalog-runtime'
for name,upper in [('ground-lower-fixture.zip',False),('ground-upper-fixture.zip',True)]:
 im=Image.new('RGBA',(16,16),(255,0,255,255) if not upper else (0,0,0,0))
 if upper:
  for y in range(16):
   for x in range(8):im.putpixel((x,y),(28,225,159,255) if y<8 else (253,201,32,255))
 b=io.BytesIO();im.save(b,format='PNG')
 with zipfile.ZipFile(q/name,'x') as z:
  z.writestr('pack.mcmeta',json.dumps({'pack':{'description':'Isolated QA ground texture override','pack_format':97}}));z.writestr('assets/minecraft/textures/item/bone_meal.png',b.getvalue())
 print(name,hashlib.sha256(im.tobytes()).hexdigest())
