import csv,sys,zipfile,io
from pathlib import Path
import numpy as np
from PIL import Image
source=Path(sys.argv[1]);jar=Path(sys.argv[2]);out=Path(sys.argv[3]);
import hashlib
expected='39d023b21de2c7fa919c5b252433c8759a25dfda01c7607dbd383d2c21363b6f';assert hashlib.sha256(source.read_bytes()).hexdigest()==expected
rows={};names=['alex','ari','efe','kai','makena','noor','steve','sunny','zuri']
for line in (out/'native-portrait-source-cases.tsv').read_text().splitlines():
 a=line.split('\t');assert a[0]=='source' and a[7]=='0';case=int(a[1]);index=int(a[2]);assert case not in rows and 0<=index<18;rows[str(case)]={'case':case,'index':index,'slim':str(index<9).lower(),'pose':a[3],'age':float(a[4]),'x':int(a[5]),'y':int(a[6]),'w':147,'h':210}
assert len(rows)==5 and len({r['index'] for r in rows.values()})==1
src={};cur=None;quad=None;lights=None
for line in source.open():
 a=line.rstrip('\n').split('\t')
 if a[0]=='L': lights=[tuple(map(float,a[1:4])),tuple(map(float,a[4:7]))]
 elif a[0]=='M':
  cur=None
  if a[1] in rows:
   r=rows[a[1]];assert (a[2],float(a[3]),int(a[4]),int(a[5]),int(a[6]))==(r['slim'],r['age'],r['x'],r['y'],3);cur=src.setdefault(a[1],{'case':r,'quads':[]})
 elif cur is not None and a[0]=='P': assert a[2]==cur['case']['pose']
 elif cur is not None and a[0]=='Q':
  quad={'shade':float(a[8]),'normal':tuple(map(float,a[5:8])),'vertices':[]};cur['quads'].append(quad)
 elif cur is not None and a[0]=='V': quad['vertices'].append(list(map(float,a[6:11])))
assert len(src)==len(rows) and lights is not None
with zipfile.ZipFile(jar) as z:
 index=next(iter(rows.values()))['index'];skin_path=f'assets/minecraft/textures/entity/player/{"slim" if index<9 else "wide"}/{names[index%9]}.png';tex_data=z.read(skin_path);tex_actual=np.array(Image.open(io.BytesIO(tex_data)).convert('RGBA'));assert tex_actual.shape==(64,64,4)
report=[]
for k,c in src.items():
 r=c['case'];i=int(r['case']);w=int(r['w']);h=int(r['h']);rgba=np.zeros((h,w,4),np.uint8);depth=np.full((h,w),-np.inf);tex=tex_actual;edge=np.zeros((h,w),bool)
 for q in sorted(c['quads'],key=lambda q:(q['vertices'][0][2]+q['vertices'][2][2])*.5):
  v=np.array(q['vertices']);assert v.shape==(4,5)
  for tri in [(0,1,2),(0,2,3)]:
   tv=v[list(tri)];x0=max(0,int(np.floor(tv[:,0].min())));x1=min(w,int(np.ceil(tv[:,0].max())));y0=max(0,int(np.floor(tv[:,1].min())));y1=min(h,int(np.ceil(tv[:,1].max())))
   if x0>=x1 or y0>=y1: continue
   xx,yy=np.meshgrid(np.arange(x0,x1)+.5,np.arange(y0,y1)+.5);a,b,d=tv[:,:2];det=(b[1]-d[1])*(a[0]-d[0])+(d[0]-b[0])*(a[1]-d[1]);
   if abs(det)<1e-10:continue
   u=((b[1]-d[1])*(xx-d[0])+(d[0]-b[0])*(yy-d[1]))/det;vv=((d[1]-a[1])*(xx-d[0])+(a[0]-d[0])*(yy-d[1]))/det;t=1-u-vv;inside=(u>=-1e-7)&(vv>=-1e-7)&(t>=-1e-7)
   p=u[...,None]*tv[0,2:]+vv[...,None]*tv[1,2:]+t[...,None]*tv[2,2:];z=p[...,0];tx=np.floor(p[...,1]*64).astype(int)%64;ty=np.floor(p[...,2]*64).astype(int)%64;color=tex[ty,tx].copy();assert np.all((color[...,3]==0)|(color[...,3]==255));shade=q['shade'] if det<0 else min(1.,.4+.6*sum(max(0.,-np.dot(q['normal'],light)) for light in lights));color[...,:3]=np.clip(np.rint(color[...,:3]*shade),0,255).astype(np.uint8)
   dd=depth[y0:y1,x0:x1];draw=inside&(z>=dd)&(color[...,3]>=26);dd[draw]=z[draw];rgba[y0:y1,x0:x1][draw]=color[draw];
 act=np.fromfile(out/f'native-portrait-source-case-{i}.rgba',np.uint8).reshape(h,w,4)[::-1];actual_bmp=np.array(Image.open(out/f"native-portrait-source-case-{i}.bmp").convert("RGB"));assert actual_bmp.shape==(720,1280,3);crop=actual_bmp[135:345,453:600];assert np.array_equal(crop,act[...,:3]),f"Actual GUI composite mismatch {i}";err=np.abs(rgba.astype(int)-act.astype(int));stable=np.ones((h,w),bool)
 # Exclude a one-pixel source boundary for precision/edge sampling, but report whole image independently as well.
 for dx,dy in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)):
  stable&=np.all(np.roll(rgba,(dy,dx),(0,1))==rgba,axis=2)
 opaque=stable&(rgba[...,3]!=0);pix=err.max(axis=2);assert opaque.sum()>100
 Image.fromarray(rgba).save(out/f'source-derived-dynamic-portrait-{i}.png');Image.fromarray(act).save(out/f'native-dynamic-portrait-fbo-{i}.png')
 report.append((i,k,int(opaque.sum()),int((opaque&(pix<=2)).sum()),int(pix[opaque].max()),int(np.count_nonzero(rgba[...,3])),int(np.count_nonzero(act[...,3])),int(np.count_nonzero(rgba[...,3]!=act[...,3])),int(np.count_nonzero(pix>2)),int(pix.max())))
with (out/'source-dynamic-portrait-raster-comparison.tsv').open('w') as f:
 f.write('case\tsource_case\tinterior_opaque\twithin2\tinterior_max\tsource_opaque\tnative_opaque\talpha_mismatch\twhole_pixels_gt2\twhole_max\n');
 for r in sorted(report):f.write('\t'.join(map(str,r))+'\n');print(r)
# Native exact source poses are required; no tolerance relaxation on interiors. Boundary discrepancies reported separately.
assert all(r[2]==r[3] and r[4]<=2 and r[7] <= max(4,r[5]*.005) for r in report), 'Source-derived portrait raster mismatch; HOLD'

