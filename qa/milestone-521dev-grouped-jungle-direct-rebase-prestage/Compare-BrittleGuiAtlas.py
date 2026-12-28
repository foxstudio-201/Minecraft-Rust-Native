"""Original Java GUI projection -> independent CPU RGBA atlas; actual screenshot premultiplied blend.
This is source-derived raster comparison, not an original full Java GPU frame.
"""
import argparse,hashlib,io,json,zipfile,re
from pathlib import Path
import numpy as np
from PIL import Image
P=argparse.ArgumentParser()
P.add_argument('--jar',required=True,type=Path);P.add_argument('--source',required=True,type=Path)
P.add_argument('--actual',required=True,type=Path);P.add_argument('--output',required=True,type=Path)
a=P.parse_args(); sha=lambda x:hashlib.sha256(x).hexdigest().upper()
raw=a.source.read_bytes();assert sha(raw)=='C8E6D3DF3D6994D0ABA4701211C09B729BA9786618A5200C52FBD862FC09C112'
assert hashlib.sha1(a.jar.read_bytes()).hexdigest().upper()=="C51EE711A01FE08367403248F57AB6BE85B372AC"
with zipfile.ZipFile(a.jar) as z: texbytes=z.read('assets/minecraft/textures/block/brittle_ice_0.png')
source_texture=Image.open(io.BytesIO(texbytes)).convert("RGBA")
assert sha(source_texture.tobytes())=="94B9199BB0B1F7BA640BB6B7846C8C82AE52CAEE18BE3BA50F99F1613B1D3FB5"
tex=np.array(source_texture,dtype=np.float64)/255
faces={}
for l in raw.decode().splitlines():
 r=l.split('\t')
 if r[0]=='Q':faces[int(r[2])]=[float(r[7]),[]]
 if r[0]=='V':faces[int(r[2])][1].append([float(x) for x in r[4:9]])
assert len(faces)==6 and all(len(v[1])==4 for v in faces.values())
actual_bytes=(a.actual/'native-brittle-gui-atlas.rgba').read_bytes()
size=int((len(actual_bytes)//4)**.5);assert size*size*4==len(actual_bytes) and size%16==0
actual=np.frombuffer(actual_bytes,dtype=np.uint8).reshape(size,size,4)[::-1].copy()
source=np.zeros((size,size,4),np.float64);depth=np.full((size,size),-np.inf)
stable=np.zeros((size,size),bool);edge=np.zeros_like(stable);s=size/16
Y,X=np.mgrid[0:size,0:size];Pxy=np.stack((X+.5,Y+.5),-1)
def cross(v,w):return v[...,0]*w[...,1]-v[...,1]*w[...,0]
def raster(v):
 p,q,r=v[:3,:2]*s;den=cross(q-p,r-p)
 if den>=0:return None # Original Java source vertices CCW after top-origin viewport transform; Native reverses baked order and uses GL CW
 b=cross(Pxy-p,r-p)/den;c=cross(q-p,Pxy-p)/den
 return np.stack((1-b-c,b,c),-1)
for _,(shade,verts) in sorted(faces.items(),key=lambda kv:(kv[1][1][0][2]+kv[1][1][2][2])*.5):
 v=np.array(verts);done=np.zeros((size,size),bool)
 for indices in [(0,1,2),(0,2,3)]:
  t=v[list(indices)];bc=raster(t)
  if bc is None:continue
  z=bc@t[:,2];uv=bc@t[:,3:5]
  ix=np.floor(uv[...,0]*tex.shape[1]).astype(int)%tex.shape[1]
  iy=np.floor(uv[...,1]*tex.shape[0]).astype(int)%tex.shape[0]
  col=tex[iy,ix].copy();col[...,:3]*=shade
  coverage=np.all(bc>=0,axis=-1);edge|=coverage&(np.min(bc,axis=-1)<.03)
  mask=coverage&~done&(z>=depth)&(col[...,3]>=.1);done|=coverage
  # Ordinary source atlas RGB SRC_ALPHA/ONE_MINUS_SRC_ALPHA; alpha ONE/ONE_MINUS_SRC_ALPHA.
  alpha=col[...,3:4];pcol=np.concatenate((col[...,:3]*alpha,alpha),axis=-1)
  source[mask]=np.rint(np.clip(pcol[mask]+source[mask]*(1-alpha[mask]),0,1)*255)/255
  depth[mask]=z[mask];stable|=mask
source=np.rint(source*255).astype(np.uint8)
err=np.max(np.abs(source.astype(int)-actual.astype(int)),axis=-1)
# Source stable interior excludes projected edge and nearest internal texel boundaries only via reported mask, never blanket image tolerance.
core=stable&~edge
before=np.array(Image.open(a.actual/'native-cracking-ice-gui-atlas-empty-slot.bmp').convert('RGB'),dtype=np.int16)
after=np.array(Image.open(a.actual/'native-cracking-ice-gui-atlas-actual-item.bmp').convert('RGB'),dtype=np.int16)
assert before.shape==after.shape
diff=np.any(before!=after,axis=-1);yy,xx=np.where(diff);assert len(xx)>0
# Exact physical left/top from actual source logical atlas anchor and viewport projection.
# Independent reviewer can also verify the normal HUD slot coordinates.
meta=(a.actual/'native-brittle-gui-atlas.txt').read_text()
m=re.search(r'atlas_top_left=(\d+),(\d+)',meta);assert m
x,y=map(int,m.groups());assert 0<=x<=before.shape[1]-size and 0<=y<=before.shape[0]-size
b=before[y:y+size,x:x+size];c=after[y:y+size,x:x+size]
expected=np.rint(actual[...,:3]+b*(1-actual[...,3:4]/255)).astype(int).clip(0,255)
e=np.abs(c-expected);best=(int(e.max()),int(np.count_nonzero(e>1)),x,y)
outside=diff.copy();outside[y:y+size,x:x+size]=False
assert not outside.any()
out={'scope':'Original Java projected CPU reference and actual Native RGBA atlas/GUI blend, no full Java raster claim','sourceProjectionSha256':sha(raw),'sourceTextureSha256':sha(texbytes),'actualRawSha256':sha(actual_bytes),'size':size,'corePixels':int(core.sum()),'coreWithin2':int((err[core]<=2).sum()),'coreMax':int(err[core].max()),'wholePixelsOver2':int((err>2).sum()),'wholeMax':int(err.max()),'actualPartialAlpha':int(((actual[...,3]>0)&(actual[...,3]<255)).sum()),'sourcePartialAlpha':int(((source[...,3]>0)&(source[...,3]<255)).sum()),'actualCompositeAnchor':[x,y],'actualCompositeMax':best[0],'actualCompositeChannelsOver1':best[1],'outsideSlotChanged':int(outside.sum())}
a.output.mkdir(parents=True,exist_ok=True)
Image.fromarray(source).save(a.output/'source-brittle-gui-atlas.png')
Image.fromarray(actual).save(a.output/'actual-brittle-gui-atlas.png')
(a.output/'comparison.json').write_text(json.dumps(out,indent=2))
print(json.dumps(out));assert out['actualPartialAlpha']>0 and out['sourcePartialAlpha']>0
assert best[0]<=1 and best[1]==0
assert core.sum()>0 and out['coreWithin2']/out['corePixels']>=.99,'Source GUI core discrepancy requires independent HOLD'