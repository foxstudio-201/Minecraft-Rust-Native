import csv,sys,zipfile,io,collections
from pathlib import Path
import numpy as np
from PIL import Image
import hashlib
qa=Path(sys.argv[1]);jar=Path(sys.argv[2]);out=Path(sys.argv[3]);source_only='--source-only' in sys.argv[4:];scan=source_only
source=qa/'visual-source-leaf-audit/source-dynamic-held-portrait-projected-v2.tsv';geo=qa/'visual-source-leaf-audit/source-dynamic-held-item-geometry.tsv';assert hashlib.sha256(source.read_bytes()).hexdigest()=='c6eab4d382efd3919fe16446334b3e6056a7f59f93b8144978daf94c667fa16a';assert hashlib.sha256(geo.read_bytes()).hexdigest()=='8f2129082c27c0890a9de5e0555952ca4388c37f0a833a4cc437d47ecf07530d'
rows=[];names=['alex','ari','efe','kai','makena','noor','steve','sunny','zuri']
for l in (out/'native-portrait-held-cases.tsv').read_text().splitlines():
 a=l.split('\t');rows.append(dict(case=a[0],index=int(a[1]),slim=str(int(a[1])<9).lower(),pose=a[2],age=a[3],combo=int(a[4]),water=a[5],right=a[6],left=a[7],w='147',h='210'))
assert len(rows)==9 and len({r['index'] for r in rows})==1;case_map={int(r['case']):r for r in rows};assert len(case_map)==9;case_data={};current=None;quad=None;ci=None;L=None
for l in source.open():
 a=l.rstrip('\n').split('\t')
 if a[0]=='L': L=(np.array(list(map(float,a[1:4]))),np.array(list(map(float,a[4:7]))))
 elif a[0]=='M':
  ci=int(a[1]);current=None
  if ci in case_map:
   r=case_map[ci];assert (a[2],float(a[3]),int(a[4]),int(a[5]),int(a[6]))==(r['slim'],float(r['age']),50,43,3);current=case_data.setdefault(ci,{'model':[]})
 elif current is not None and a[0]=='P': assert a[2]==case_map[ci]['pose']
 elif current is not None and a[0]=='C': assert (int(a[2]),a[3])==(case_map[ci]['combo'],case_map[ci]['water'])
 elif current is not None and a[0]=='Q':quad={'normal':np.array(list(map(float,a[5:8]))),'v':[]};current['model'].append(quad)
 elif current is not None and a[0]=='V':quad['v'].append(list(map(float,a[6:11])))
assert len(case_data)==len(case_map) and L is not None
positions=collections.defaultdict(dict);normal={};items={};wanted_names=set();submits=set()
for l in geo.open():
 a=l.rstrip('\n').split('\t');ci=int(a[1]);id=int(a[2]);side=a[3];
 if ci not in case_map: continue
 assert id==int(case_map[ci][side.lower()]);key=(id,ci,side=='LEFT')
 if a[0]=='S':items[id]=(a[4],a[5]);wanted_names.add(a[5]);submits.add(key)
 elif a[0]=='V':
  face=int(a[4]);vertex=int(a[5]);xs=positions[key].setdefault(face,[]);assert len(xs)==vertex;xs.append(list(map(float,a[6:9])))
 elif a[0]=='N':normal[(id,ci,side=='LEFT',int(a[4]))]=float(a[8])
assert len(submits)==18 and len(positions)==18
raw={}
for path,generated,want in [(qa/'milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv',False,'6b81734016decf261e51152d128fb0dec70cf45a84ef541c4614ae25616fa33c'),(qa/'milestone-413dev-original-generated-catalog-reference/source-generated-held-geometry.tsv',True,'3b354e8664ca6c364b8704384aa50865757edaa18f113bc04f8156a8d4512f38')]:
 assert hashlib.sha256(path.read_bytes()).hexdigest()==want
 for l in path.open():
  a=l.rstrip('\n').split('\t')
  if len(a)<2 or a[1] not in wanted_names: continue
  if a[0]=='Q':raw[(a[1],int(a[2]))]={'tex':f'assets/minecraft/textures/{a[1]}.png' if generated else f'assets/minecraft/textures/{a[6].split(":")[1]}.png','uv':[]}
  elif a[0]=='V':raw[(a[1],int(a[2]))]['uv'].append(list(map(float,a[7:9])))
with zipfile.ZipFile(jar) as z:
 textures={q['tex']:np.array(Image.open(io.BytesIO(z.read(q['tex']))).convert('RGBA')) for q in raw.values()};index=rows[0]['index'];skin_path=f'assets/minecraft/textures/entity/player/{"slim" if index<9 else "wide"}/{names[index%9]}.png';skin=np.array(Image.open(io.BytesIO(z.read(skin_path))).convert('RGBA'))
light=lambda n:min(1.,.4+.6*sum(max(0.,np.dot(n,l)) for l in L));
# Source ordinary PIP: held opaque, entity translucent (source two-sided light), held translucent, all depth-write.
results=[]
for r in rows:
 i=int(r['case']);w=int(r['w']);h=int(r['h']);ci=i;data=case_data[ci];rgba=np.zeros((h,w,4),np.uint8);depth=np.full((h,w),-np.inf);skin_mask=np.zeros((h,w),bool);ice_front=np.zeros((h,w),bool);ice_behind=np.zeros((h,w),bool);ice_free=np.zeros((h,w),bool)
 def draw(v,tex,shade,is_skin=False,blend=False,is_ice=False):
  arr=np.array(v);det0=((arr[1,0]-arr[0,0])*(arr[2,1]-arr[0,1])-(arr[1,1]-arr[0,1])*(arr[2,0]-arr[0,0]));
  if not is_skin and det0>=0:return
  for tri in [(0,1,2),(0,2,3)]:
   tv=arr[list(tri)];x0=max(0,int(np.floor(tv[:,0].min())));x1=min(w,int(np.ceil(tv[:,0].max())));y0=max(0,int(np.floor(tv[:,1].min())));y1=min(h,int(np.ceil(tv[:,1].max())))
   if x0>=x1 or y0>=y1:continue
   xx,yy=np.meshgrid(np.arange(x0,x1)+.5,np.arange(y0,y1)+.5);a,b,d=tv[:,:2];det=(b[1]-d[1])*(a[0]-d[0])+(d[0]-b[0])*(a[1]-d[1]);
   if abs(det)<1e-10:continue
   u=((b[1]-d[1])*(xx-d[0])+(d[0]-b[0])*(yy-d[1]))/det;v0=((d[1]-a[1])*(xx-d[0])+(a[0]-d[0])*(yy-d[1]))/det;t=1-u-v0;inside=(u>=-1e-7)&(v0>=-1e-7)&(t>=-1e-7);p=u[...,None]*tv[0,2:]+v0[...,None]*tv[1,2:]+t[...,None]*tv[2,2:];z=p[...,0];th,tw=tex.shape[:2];tx=np.floor(p[...,1]*tw).astype(int);ty=np.floor(p[...,2]*th).astype(int)
   if is_skin:tx%=tw;ty%=th
   else:tx=np.clip(tx,0,tw-1);ty=np.clip(ty,0,th-1)
   col=tex[ty,tx].astype(np.float64);col[...,:3]*=shade;dd=depth[y0:y1,x0:x1];dst=rgba[y0:y1,x0:x1];eligible=inside&(col[...,3]>=25.5);hit=eligible&(z>=dd);sk=skin_mask[y0:y1,x0:x1]
   if is_ice:ice_front[y0:y1,x0:x1]|=hit&sk;ice_behind[y0:y1,x0:x1]|=eligible&(z<dd)&sk;ice_free[y0:y1,x0:x1]|=hit&~sk
   if is_skin:sk[hit]=True
   if blend:
    alpha=col[...,3:4]/255.;color=np.concatenate((col[...,:3]*alpha+dst[...,:3]*(1-alpha),col[...,3:4]+dst[...,3:4]*(1-alpha)),axis=2);dst[hit]=np.clip(np.rint(color[hit]),0,255).astype(np.uint8)
   else:dst[hit]=np.clip(np.rint(col[hit]),0,255).astype(np.uint8)
   dd[hit]=z[hit]
 itemfaces=[]
 for side,left in [('right',False),('left',True)]:
  id=int(r[side]);
  if not id:continue
  verts=positions[(id,ci,left)];assert verts
  for n,xyz in verts.items():
   q=raw[(items[id][1],n)];tex=textures[q['tex']];v=np.concatenate((xyz,q['uv']),axis=1);partial=np.any((tex[...,3]>0)&(tex[...,3]<255));itemfaces.append(((v[0,2]+v[2,2])*.5,v,tex,normal[(id,ci,left,n)],bool(partial),id==2147484071))
 for _,v,tex,s,b,is_ice in itemfaces:
  if not b:draw(v,tex,s)
 for q in sorted(data['model'],key=lambda q:(q['v'][0][2]+q['v'][2][2])*.5):
  v=np.array(q['v']);det=((v[1,0]-v[0,0])*(v[2,1]-v[0,1])-(v[1,1]-v[0,1])*(v[2,0]-v[0,0]));draw(v,skin,light(q['normal'] if det<0 else -q['normal']),True,True)
 for _,v,tex,s,b,is_ice in sorted(itemfaces,key=lambda q:q[0]):
  if b:draw(v,tex,s,False,True,is_ice)
 if source_only:
  if not scan:Image.fromarray(rgba).save(out/f'source-expected-held-portrait-{i}.png')
  res=(i,ci,int(ice_front.sum()),int(ice_behind.sum()),int(ice_free.sum()));results.append(res);print('source expected only',res);continue
 act=np.fromfile(out/f'native-portrait-held-case-{i}.rgba',np.uint8).reshape(h,w,4)[::-1];bmp=np.array(Image.open(out/f"native-portrait-held-case-{i}.bmp").convert("RGB"));assert np.array_equal(bmp[135:345,453:600],act[...,:3]),f"Actual held GUI composite mismatch {i}";pix=np.abs(rgba.astype(int)-act.astype(int)).max(axis=2);stable=np.ones((h,w),bool)
 for dx,dy in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)):stable&=np.all(np.roll(rgba,(dy,dx),(0,1))==rgba,axis=2)
 sample=stable&(rgba[...,3]!=0);assert sample.sum()>100
 Image.fromarray(rgba).save(out/f'source-derived-dynamic-held-portrait-{i}.png');Image.fromarray(act).save(out/f'native-dynamic-held-portrait-fbo-{i}.png');res=(i,ci,int(sample.sum()),int((sample&(pix<=2)).sum()),int(pix[sample].max()),int((pix>2).sum()),int(np.count_nonzero(rgba[...,3]!=act[...,3])),int(ice_front.sum()),int(ice_behind.sum()),int(ice_free.sum()));results.append(res);print(res)
if source_only:
 (out/'source-only-overlap-expected.tsv').write_text('case\tsource_case\tice_visible_over_skin\tice_rejected_behind_skin\tice_clear_background\n'+''.join('\t'.join(map(str,r))+'\n' for r in results));assert sum(r[2] for r in results)>0 and sum(r[3] for r in results)>0,'Missing source ice/skin controls; do not run GPU yet';sys.exit(0)
with (out/'source-dynamic-held-portrait-raster-comparison.tsv').open('w') as f:
 f.write('case\tsource_case\tinterior_opaque_or_partial\twithin2\tinterior_max\twhole_pixels_gt2\talpha_mismatch\tice_visible_over_skin\tice_rejected_behind_skin\tice_clear_background\n');f.writelines('\t'.join(map(str,row))+'\n' for row in results)
assert all(r[2]==r[3] for r in results),'Source-derived interior mismatch: HOLD';assert sum(r[7] for r in results)>0 and sum(r[8] for r in results)>0,'Missing source ice/skin causal controls: HOLD'

