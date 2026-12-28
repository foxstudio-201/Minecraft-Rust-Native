import sys,hashlib,io
from pathlib import Path
import numpy as np
from PIL import Image
qa=Path(sys.argv[1]);root=Path(sys.argv[2]);source=qa/'visual-source-leaf-audit/source-dynamic-portrait-projected.tsv';src_pack=qa/'visual-source-leaf-audit/source-skin-pack-metadata.tsv';diagnostic=qa/'visual-source-leaf-audit/skin-pack-source-diagnostic';assert hashlib.sha256(source.read_bytes()).hexdigest()=='39d023b21de2c7fa919c5b252433c8759a25dfda01c7607dbd383d2c21363b6f';assert hashlib.sha256(src_pack.read_bytes()).hexdigest()=='5df937c5cd045117c156f9d02345d1421fe147d75780a982b25ac226f4622b72'
expected={a[1]:a for a in (l.split('\t') for l in src_pack.read_text().splitlines())};quads=[];cur=False;lights=None;quad=None
for line in source.open():
 a=line.rstrip('\n').split('\t')
 if a[0]=='L':lights=[np.array(list(map(float,a[1:4]))),np.array(list(map(float,a[4:7])))]
 elif a[0]=='M':cur=a[1]=='13';
 elif cur and a[0]=='Q':quad={'n':np.array(list(map(float,a[5:8]))),'v':[]};quads.append(quad)
 elif cur and a[0]=='V':quad['v'].append(list(map(float,a[6:11])))
assert len(quads)==72 and lights is not None
w,h=147,210;report=[]
for label,src_case,role in [('pack-upper','upper_png_no_meta','upper-image'),('pack-meta','top_meta_wins','upper-image'),('pack-overlay','same_pack_higher_overlay_metadata','overlay-image')]:
 d=root/label;a=expected[src_case];p=diagnostic/role/'assets/minecraft/textures/entity/player/wide/steve.png';raw=p.read_bytes();assert hashlib.sha256(raw).hexdigest()==a[3];tex=np.array(Image.open(io.BytesIO(raw)).convert('RGBA'));th,tw=tex.shape[:2];assert (tw,th)==(int(a[4]),int(a[5]));assert np.unique(tex.reshape(-1,4),axis=0).shape[0]==1,'Source fixture expected uniform, so either filter yields same sampled RGBA'
 gpu=(d/'native-portrait-skin-gpu-proof.txt').read_text();assert f'source_skin_index=15 width={tw} height={th} blur={a[6]} clamp={a[7]}' in gpu;assert f'source_png_sha256={a[3].upper()}' in gpu;assert f'exact_gpu_rgba_sha256={hashlib.sha256(tex.tobytes()).hexdigest().upper()}' in gpu
 rgba=np.zeros((h,w,4),np.uint8);depth=np.full((h,w),-np.inf);light=lambda n:min(1.,.4+.6*sum(max(0.,np.dot(n,l)) for l in lights))
 for q in sorted(quads,key=lambda q:(q['v'][0][2]+q['v'][2][2])*.5):
  v=np.array(q['v']);det0=(v[1,0]-v[0,0])*(v[2,1]-v[0,1])-(v[1,1]-v[0,1])*(v[2,0]-v[0,0]);shade=light(q['n'] if det0<0 else -q['n'])
  for tri in [(0,1,2),(0,2,3)]:
   tv=v[list(tri)];x0=max(0,int(np.floor(tv[:,0].min())));x1=min(w,int(np.ceil(tv[:,0].max())));y0=max(0,int(np.floor(tv[:,1].min())));y1=min(h,int(np.ceil(tv[:,1].max())))
   if x0>=x1 or y0>=y1:continue
   xx,yy=np.meshgrid(np.arange(x0,x1)+.5,np.arange(y0,y1)+.5);aa,b,c=tv[:,:2];det=(b[1]-c[1])*(aa[0]-c[0])+(c[0]-b[0])*(aa[1]-c[1]);
   if abs(det)<1e-10:continue
   u=((b[1]-c[1])*(xx-c[0])+(c[0]-b[0])*(yy-c[1]))/det;v0=((c[1]-aa[1])*(xx-c[0])+(aa[0]-c[0])*(yy-c[1]))/det;t=1-u-v0;inside=(u>=-1e-7)&(v0>=-1e-7)&(t>=-1e-7);pos=u[...,None]*tv[0,2:]+v0[...,None]*tv[1,2:]+t[...,None]*tv[2,2:];z=pos[...,0];col=np.broadcast_to(tex[0,0].astype(float),(*z.shape,4)).copy();col[...,:3]*=shade;dd=depth[y0:y1,x0:x1];dst=rgba[y0:y1,x0:x1];hit=inside&(z>=dd)&(col[...,3]>=25.5);alpha=col[...,3:4]/255.;color=np.concatenate((col[...,:3]*alpha+dst[...,:3]*(1-alpha),col[...,3:4]+dst[...,3:4]*(1-alpha)),axis=2);dst[hit]=np.clip(np.rint(color[hit]),0,255).astype(np.uint8);dd[hit]=z[hit]
 act=np.fromfile(d/'native-portrait-pack-inventory.rgba',np.uint8).reshape(h,w,4)[::-1];bmp=np.array(Image.open(d/'native-portrait-pack-inventory.bmp').convert('RGB'));assert np.array_equal(bmp[135:345,453:600],act[...,:3]);pix=np.abs(rgba.astype(int)-act.astype(int)).max(axis=2);stable=np.ones((h,w),bool)
 for dx,dy in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)):stable&=np.all(np.roll(rgba,(dy,dx),(0,1))==rgba,axis=2)
 sample=stable&(rgba[...,3]!=0);assert sample.sum()>100;partial=int(((act[...,3]>0)&(act[...,3]<255)).sum());assert (partial>0)==(role=='overlay-image');Image.fromarray(rgba).save(d/'source-derived-pack-portrait.png');Image.fromarray(act).save(d/'native-pack-portrait-fbo.png');res=(label,int(sample.sum()),int((sample&(pix<=2)).sum()),int(pix[sample].max()),int((pix>2).sum()),int(np.count_nonzero(rgba[...,3]!=act[...,3])),partial);report.append(res);print(res)
(root/'source-pack-portrait-raster-comparison.tsv').write_text('case\tinterior\twithin2\tinterior_max\twhole_pixels_gt2\talpha_mismatch\tactual_partial_alpha\n'+''.join('\t'.join(map(str,r))+'\n' for r in report));assert all(r[1]==r[2] and r[3]<=2 for r in report),'Source-derived pack portrait interior mismatch: HOLD'
