"""Independent local QA for exact front-face leaf PNG mask in actual GPU captures.
Run: python leaf-mask-review.py [capture_dir] [client.jar]
Only reads images and JAR, prints hashes and per-species mask discrepancies.
Fixture camera and positions pinned in all-species-run/src/main.rs leaf_visual_world_proof.
"""
from pathlib import Path
from PIL import Image, ImageChops
import math, hashlib, zipfile, io, sys
root = Path(r"D:\dev\26.4.1 Rust")
p = Path(sys.argv[1]) if len(sys.argv)>1 else root/"qa/milestone-176dev-leaf-all-species-focused"
jar = Path(sys.argv[2]) if len(sys.argv)>2 else Path(r"C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar")
with zipfile.ZipFile(jar) as z:
    ims = {name:Image.open(p/f"native-leaf-species-mask-{name}.bmp").convert("RGB")
           for name in ["close","distance","reopened"]}
    for name,i in ims.items():
        assert i.size==(1280,720), (name,i.size)
        print(name,"decoded RGB SHA256",hashlib.sha256(i.tobytes()).hexdigest())
    assert ImageChops.difference(ims["close"],ims["reopened"]).getbbox() is None, "reopened differs"
    f=360/math.tan(math.radians(35)) # actual viewport/FOV
    for name,i in ims.items():
        distance=23.5 if name=="distance" else 7.5 # camera z minus front face
        px_per_block=f/distance
        print(name,"screen pixels/source texel",px_per_block/16)
        for species,dx in [("oak",-3),("birch",-1),("spruce",1),("plank",3)]:
            observed=[]
            for v in range(16):
                for u in range(16):
                    x=640+(dx-.5+(u+.5)/16)*px_per_block
                    y=360+(-.5+(v+.5)/16)*px_per_block
                    # Dark foreground in THIS fixture, bright sky backdrop. Not a generic alpha extraction.
                    observed.append(max(i.getpixel((math.floor(x),math.floor(y))))<130)
            if species=="plank":
                assert all(observed), "plank negative control not opaque"
                print(species,"opaque",sum(observed),"of",len(observed))
                continue
            raw=Image.open(io.BytesIO(z.read(f"assets/minecraft/textures/block/{species}_leaves.png"))).convert("RGBA")
            expected=[pixel[3]>0 for pixel in raw.get_flattened_data()]
            fn=sum(e and not v for e,v in zip(expected,observed))
            fp=sum(not e and v for e,v in zip(expected,observed))
            print(species,"observed opaque",sum(observed),"expected",sum(expected),
                  "missing opaque",fn,"extra opaque",fp)
            if name!="distance": assert fn+fp==0, "mask or UV mismatch"
print("PASS close and reopened original alpha mask exact; distance diagnostic only (not source minification).")
