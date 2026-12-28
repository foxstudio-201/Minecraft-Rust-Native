"""Independent actual face UV orientation check for the four-cardinal hive fixture."""
import sys, math, zipfile, io, pathlib
import numpy as np
from PIL import Image
p=pathlib.Path(sys.argv[1]); jar=sys.argv[2]
focal=360/math.tan(math.radians(35)); width=focal/7.5
with zipfile.ZipFile(jar) as z:
    names=('bee_nest_front','bee_nest_front_honey','beehive_front','beehive_front_honey')
    tex=[np.asarray(Image.open(io.BytesIO(z.read('assets/minecraft/textures/block/'+t+'.png'))).convert('RGB'),dtype=np.float64) for t in names]
    print('direction\tmodel\tidentity\tbest_transform\tbest_other')
    for direction in ('north','south','west','east'):
        im=np.asarray(Image.open(p/f'native-hive-faces-{direction}.bmp').convert('RGB'),dtype=float)
        for i, ref in enumerate(tex):
            cx=640+(-4+i*3)*width; cy=360
            xs=np.floor(cx-width/2+(np.arange(16)+.5)*width/16).astype(int)
            ys=np.floor(cy-width/2+(np.arange(16)+.5)*width/16).astype(int)
            actual=im[ys[:,None],xs[None,:]]
            scores={}
            for flip in (False,True):
                for k in range(4):
                    a=np.rot90(np.fliplr(ref) if flip else ref,k)
                    x=a.reshape(-1,3); y=actual.reshape(-1,3)
                    x=x-x.mean(0); y=y-y.mean(0)
                    denom=np.sqrt((x*x).sum()*(y*y).sum())
                    scores[f'{"mirror" if flip else "normal"}{k*90}']=(x*y).sum()/denom
            ranked=sorted(scores.items(),key=lambda kv:kv[1],reverse=True)
            assert ranked[0][0]=='normal0' and ranked[0][1]>.98, (direction,names[i],ranked)
            print(f'{direction}\t{names[i]}\t{ranked[0][1]:.8f}\t{ranked[0][0]}\t{ranked[1][0]}:{ranked[1][1]:.8f}')