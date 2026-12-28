from pathlib import Path
from PIL import Image
import json,hashlib
base=Path(r"D:\dev\26.4.1 Rust\qa\milestone-163dev-beehive-oak-reference\hive-opaque-pack-diagnostic")
source=Path(r"D:\dev\26.4.1 Rust\qa\milestone-162dev-fallen-oak-reference\decorator-pack-diagnostic\upper\pack.mcmeta").read_text(encoding="utf-8")
for level in ("lower","upper"):
 d=base/level/"assets/minecraft/textures/block";d.mkdir(parents=True)
 (base/level/"pack.mcmeta").write_text(source,encoding="utf-8")
 im=Image.new("RGBA",(16,16),(255,0,255,255))
 if level=="upper":
  c=[(20,225,240,255),(230,90,10,255),(5,40,220,255),(250,240,40,255)]
  for y in range(16):
   for x in range(16):im.putpixel((x,y),c[(x>=8)+2*(y>=8)])
 f=d/"bee_nest_front.png";im.save(f);print(level,hashlib.sha256(im.tobytes()).hexdigest())