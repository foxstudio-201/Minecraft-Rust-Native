from pathlib import Path
from PIL import Image,ImageDraw,ImageFilter
from collections import defaultdict
import hashlib,io,json,math,sys,zipfile
import numpy as np
out=Path(sys.argv[1]).resolve();qa=out.parent
src=qa/'milestone-444dev-original-all-catalog-ground-reference'
jar=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')
assert hashlib.sha1(jar.read_bytes()).hexdigest().upper()=='C51EE711A01FE08367403248F57AB6BE85B372AC'
def rows(p,sha=None):
 raw=p.read_bytes()
 if sha:assert hashlib.sha256(raw).hexdigest().lower()==sha.lower(),p
 return [x.split('\t') for x in raw.decode('utf-8').splitlines()]
cat={int(v[0]):v for v in rows(src/'catalog-source-ground-items.tsv','ff18415f1f2b5eba4c742a0899753f60a07a3debdb9127546e1cf91f52390487')}
rawq={};rawv=defaultdict(dict)
for generated,p,sha in [(False,qa/'milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv','6b81734016decf261e51152d128fb0dec70cf45a84ef541c4614ae25616fa33c'),(True,qa/'milestone-413dev-original-generated-catalog-reference/source-generated-held-geometry.tsv','3b354e8664ca6c364b8704384aa50865757edaa18f113bc04f8156a8d4512f38')]:
 names={v[4] for v in cat.values() if (v[2]=='generated')==generated}
 for v in rows(p,sha):
  if len(v)<2 or v[1] not in names:continue
  if v[0]=='Q':rawq[(generated,v[1],int(v[2]))]=(v[1] if generated else v[6].removeprefix('minecraft:'),0 if generated else int(v[7]))
  elif v[0]=='V':rawv[(generated,v[1],int(v[2]))][int(v[3])]=np.array([np.float32(x) for x in v[7:9]],dtype=np.float64)
poses=defaultdict(dict);spins={};lifts={}
for v in rows(src/'source-catalog-ground.tsv','083fbe655a80e6bdea6f307360d15ac9820f6ae72270d3b1be11dfbdc2ad9173'):
 if v[0] not in ('S','V') or float(v[2])!=10 or abs(float(v[3])-.3)>1e-6:continue
 if v[0]=='S':spins[int(v[1])]=float(v[5]);lifts[int(v[1])]=float(v[4]);continue
 poses[(int(v[1]),int(v[4]))][int(v[5])]=np.array([np.float32(x) for x in v[6:9]],dtype=np.float64)
shades={(int(v[1]),int(v[4])):float(v[8]) for v in rows(src/'source-catalog-ground-normal-light.tsv','2f96cafb9da9e365f11d6b2da3e33e7780c19e7011d1785de61ea9db5011daa8') if float(v[2])==10 and abs(float(v[3])-.3)<1e-6}
origins={}
for v in rows(src/'source-catalog-clusters.tsv','3ace69be7a557e7deb3f73a28af9a7464a7a6374bf789a5492e44ef01b802b69'):
 if v[0]=='M' and v[5:8]==['0','0','0']:origins[(int(v[1]),int(v[2]),int(v[3]),int(v[4]))]=np.array([float(x) for x in v[8:11]])
material={(v[0],int(v[1])):v[4]=='true' for v in rows(qa/'milestone-411dev-original-held-materials-reference/source-held-materials.tsv')}
selected_names={v[1] for v in cat.values()};tints={}
for v in rows(qa/'milestone-411dev-original-held-materials-reference/source-held-item-tints.tsv'):
 if v[0] not in selected_names or v[1]!='0':continue
 assert len(v[3])==8 and all(c in '0123456789abcdefABCDEF' for c in v[3]),('Unsupported current original item tint',v)
 tints[v[0]]=np.array([int(v[3][2:4],16),int(v[3][4:6],16),int(v[3][6:8],16)])/255.
W,H=1280,720;f=1/math.tan(math.radians(70)/2);texture_cache={}
def image(p):
 if p not in texture_cache:
  path='assets/minecraft/textures/'+p+'.png';im=Image.open(io.BytesIO(z.read(path))).convert('RGBA')
  if path+'.mcmeta' in z.namelist():
   m=json.loads(z.read(path+'.mcmeta')).get('animation')
   if m:
    w=m.get('width',im.width);h=m.get('height',w);frames=m.get('frames',[0]);fi=frames[0];fi=fi['index'] if isinstance(fi,dict) else fi;nx=im.width//w;im=im.crop(((fi%nx)*w,(fi//nx)*h,(fi%nx+1)*w,(fi//nx+1)*h))
  texture_cache[p]=np.array(im)
 return texture_cache[p]
def rx(a):
 c,s=math.cos(a),math.sin(a);return np.array([[1,0,0],[0,c,-s],[0,s,c]])
def ry(a):
 c,s=math.cos(a),math.sin(a);return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def render_triangle(target,depth,mask,p,uv,tex,rgb,translucent):
 if np.any(p[:,2]>=-.1):raise AssertionError('Unexpected clipped diagnostic item')
 xy=np.c_[(p[:,0]*(f*H/W)/-p[:,2]+1)*W/2,(1-p[:,1]*f/-p[:,2])*H/2];a,b,c=xy;area=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 if area>=-1e-10:return
 x0=max(0,int(np.floor(xy[:,0].min())));x1=min(W-1,int(np.ceil(xy[:,0].max())));y0=max(0,int(np.floor(xy[:,1].min())));y1=min(H-1,int(np.ceil(xy[:,1].max())))
 if x1<x0 or y1<y0:return
 X,Y=np.meshgrid(np.arange(x0,x1+1)+.5,np.arange(y0,y1+1)+.5);w0=((b[0]-X)*(c[1]-Y)-(b[1]-Y)*(c[0]-X))/area;w1=((c[0]-X)*(a[1]-Y)-(c[1]-Y)*(a[0]-X))/area;w2=1-w0-w1;inside=(w0>=-1e-8)&(w1>=-1e-8)&(w2>=-1e-8);weights=np.stack([w0,w1,w2],axis=-1)/(-p[:,2]);inv=weights.sum(axis=-1);weights/=np.where(inv==0,1,inv)[...,None];v=weights@uv;ix=np.clip(np.floor(v[...,0]*tex.shape[1]).astype(int),0,tex.shape[1]-1);iy=np.clip(np.floor(v[...,1]*tex.shape[0]).astype(int),0,tex.shape[0]-1);color=tex[iy,ix].astype(float);alpha=color[...,3]/255.;zz=depth[y0:y1+1,x0:x1+1];valid=inside&(alpha>=.1)&(inv>=zz-1e-10);dst=target[y0:y1+1,x0:x1+1];s=np.clip(color[...,:3]*rgb,0,255);blend=s*alpha[...,None]+dst*(1-alpha[...,None]) if translucent else s;dst[valid]=np.rint(blend[valid]).astype(np.uint8);zz[valid]=inv[valid];mask[y0:y1+1,x0:x1+1][valid]=True
results=[];contact=Image.new('RGB',(9*240,18*180),(32,32,32));draw=ImageDraw.Draw(contact)
with zipfile.ZipFile(jar) as z:
 for ordinal,row in enumerate(rows(out/'native-ground-catalog-runtime.tsv')):
  id,count,wear=map(int,row[:3]);v=cat[id];name=v[1];generated=v[2]=='generated';body=np.array([float(x) for x in row[5:8]]);eye=np.array([np.float32(x) for x in row[8:11]],dtype=np.float64);yaw,pitch=map(np.float32,row[11:13]);light=np.array([np.float32(x) for x in row[15:18]],dtype=np.float64);view=rx(math.radians(-pitch))@ry(math.radians(yaw));spin=spins[id];rotation=ry(spin)
  actual=np.array(Image.open(out/f'native-ground-item-{id}-source-pose.bmp').convert('RGB'));baseline=np.array(Image.open(out/f'native-ground-item-{id}-baseline.bmp').convert('RGB'));expected=baseline.copy();depth=np.zeros((H,W));mask=np.zeros((H,W),bool)
  offs=[origins[id,count,wear,k]-origins[id,1,wear,0] for k in range(5) if (id,count,wear,k) in origins];assert offs,(name,count,wear)
  faces=sorted(k[1] for k in poses if k[0]==id)
  # Source ordinary submit sorting: post-display transformed copy origins, then
  # combined source MeshData diagonal centroid (v0+v2)/2, far first, stable ties.
  relative=np.asarray(body-eye,dtype=np.float32);lift=lifts[id]
  def distance(v):
   x,y,z=np.asarray(v,dtype=np.float32);return np.float32(np.float32(x*x+y*y)+z*z)
  copy_origins=[np.asarray(rotation@np.asarray(origins[id,count,wear,k],dtype=np.float32),dtype=np.float32)+relative+np.array([0,lift,0],dtype=np.float32) for k in range(len(offs))]
  for translucent in [False,True]:
   copies=sorted(range(len(offs)),key=lambda k:-distance(copy_origins[k])) if translucent else range(len(offs));queue=[]
   for k in copies:
    offset=offs[k]
    for q in faces:
     trans=False if generated else material[name,q]
     if trans!=translucent:continue
     key=(generated,v[4],q);path,tint_index=rawq[key];uv=np.array([rawv[key][i] for i in range(4)]);pts=np.array([poses[id,q][i] for i in range(4)]);world=pts+(rotation@offset)+relative.astype(np.float64);center=np.asarray((np.asarray(world[0],dtype=np.float32)+np.asarray(world[2],dtype=np.float32))*.5,dtype=np.float32);pts=(view@world.T).T;tint=tints.get(name,np.ones(3)) if tint_index>=0 else np.ones(3);color=light*tint*shades[id,q];tex=image(path);queue.append((distance(center),pts,uv,tex,color))
   if translucent:queue.sort(key=lambda row:-row[0])
   for score,pts,uv,tex,color in queue:
    for tri in [[0,1,2],[0,2,3]]:render_triangle(expected,depth,mask,pts[tri],uv[tri],tex,color,translucent)
  changed=np.any(actual!=baseline,axis=2);inside=np.array(Image.fromarray(mask.astype('uint8')*255).filter(ImageFilter.MinFilter(3)))>0;expanded=np.array(Image.fromarray(mask.astype('uint8')*255).filter(ImageFilter.MaxFilter(5)))>0;err=np.max(abs(actual.astype(np.int16)-expected.astype(np.int16)),axis=2);n=int(inside.sum());good=int(((err<=2)&inside).sum());outside=int((changed&~expanded).sum());visible=int(changed.sum());assert n>40 and visible>40,(name,n,visible)
  ys,xs=np.where(mask);bbox=(max(0,int(xs.min())-8),max(0,int(ys.min())-8),min(W,int(xs.max())+9),min(H,int(ys.max())+9));x=(ordinal%9)*240;y=(ordinal//9)*180;im=Image.fromarray(actual).crop(bbox);im.thumbnail((220,144));contact.paste(im,(x+(240-im.width)//2,y+5));draw.text((x+4,y+151),f'{name} ({id})',fill='white');
  results.append((id,name,count,wear,n,good,int(err[inside].max()),outside,visible));print(results[-1],flush=True)
  if name in ('oak_stairs','oak_slab','oak_fence','short_grass','wooden_pickaxe','ice','magma_block','azalea','flowering_azalea','pale_moss_carpet'):
   Image.fromarray(expected).save(out/f'source-derived-ground-{id}.png')
assert len(results)==162 and len({r[0] for r in results})==162
contact.save(out/'native-ground-all162-actual-contact-sheet.png')
(out/'source-ground-catalog-pixel-comparison.tsv').write_text('id\tname\tcount\twear\tinterior\twithin2\tmax_error\toutside_projected_union\tactual_changed\n'+'\n'.join('\t'.join(map(str,r)) for r in results)+'\n',encoding='utf-8')
# Strict source-derived scoped visual diagnostic: preserve failures; do not alter source/baseline or hide mismatches.
failed=[r for r in results if r[5]/r[4]<.99 or r[7]>0]
assert not failed, f'{len(failed)} items require visual investigation (not full Java client pixel parity): {failed}'
print('162 actual source-derived ground image comparisons passed; original source pose/light/tint/texture/cluster, ordinary transparency only')
