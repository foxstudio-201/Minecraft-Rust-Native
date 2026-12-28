from pathlib import Path
from PIL import Image,ImageDraw,ImageFilter
from collections import defaultdict
import hashlib,io,json,math,sys,zipfile
import numpy as np
out=Path(sys.argv[1]).resolve();qa=out.parent
src=qa/'visual-source-leaf-audit'/'jungle-cocoa-ground-increment'
jar=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')
assert hashlib.sha1(jar.read_bytes()).hexdigest().upper()=='C51EE711A01FE08367403248F57AB6BE85B372AC'
def rows(p,sha=None):
 raw=p.read_bytes()
 if sha:assert hashlib.sha256(raw).hexdigest().lower()==sha.lower(),p
 return [x.split('\t') for x in raw.decode('utf-8').splitlines()]
cat={int(v[0]):v for v in rows(src/'catalog-source-ground-items.tsv','6BA2B78CBA74367F60FA516DE4993C5C2A14836C82B58E398E82F1C60E2047BB')}
rawq={};rawv=defaultdict(dict)
for generated,p,sha in [(False,qa/'milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv','6b81734016decf261e51152d128fb0dec70cf45a84ef541c4614ae25616fa33c'),(True,qa/'milestone-413dev-original-generated-catalog-reference/source-generated-held-geometry.tsv','3b354e8664ca6c364b8704384aa50865757edaa18f113bc04f8156a8d4512f38')]:
 names={v[4] for v in cat.values() if (v[2]=='generated')==generated}
 for v in rows(p,sha):
  if len(v)<2 or v[1] not in names:continue
  if generated and v[1]=="block/hanging_roots" and p.parent!=src:continue
  if v[0]=='Q':rawq[(generated,v[1],int(v[2]))]=(v[1] if generated else v[6].removeprefix('minecraft:'),0 if generated else int(v[7]))
  elif v[0]=='V':rawv[(generated,v[1],int(v[2]))][int(v[3])]=np.array([np.float32(x) for x in v[7:9]],dtype=np.float64)
poses=defaultdict(dict);spins={};lifts={}
for v in rows(src/'source-catalog-ground.tsv','D35E1F6512144B76EBECAA7802C138514080FFD6C64885F6FE7A9100F8234811'):
 if v[0] not in ('S','V') or float(v[2])!=10 or abs(float(v[3])-.3)>1e-6:continue
 if v[0]=='S':spins[int(v[1])]=float(v[5]);lifts[int(v[1])]=float(v[4]);continue
 poses[(int(v[1]),int(v[4]))][int(v[5])]=np.array([np.float32(x) for x in v[6:9]],dtype=np.float64)
shades={(int(v[1]),int(v[4])):float(v[8]) for v in rows(src/'source-catalog-ground-normal-light.tsv','C3CCF66F286F10265520267FCC4F947355D23E5EFA89DB92C39DFA10AB3C54FF') if float(v[2])==10 and abs(float(v[3])-.3)<1e-6}
origins={}
for v in rows(src/'source-catalog-clusters.tsv','0B7A560C5A6A98AABCFB097E36AB48AFFED0205C50B2BA5B77DDEFB26017E6CD'):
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
# New ordinary shadow proof: original source texture, whole support shape, fixed
# source ViewOffset scale, no alpha cutoff or depth write, before translucent quads.
def shadow_triangle(target,depth,shadow_mask,p,uv,tex,alpha,world,fog):
 p=p*np.float32(1-1/4096);assert np.all(p[:,2]<-.1)
 xy=np.c_[(p[:,0]*(f*H/W)/-p[:,2]+1)*W/2,(1-p[:,1]*f/-p[:,2])*H/2];a,b,c=xy;area=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 if area>=-1e-10:return
 x0=max(0,int(np.floor(xy[:,0].min())));x1=min(W-1,int(np.ceil(xy[:,0].max())));y0=max(0,int(np.floor(xy[:,1].min())));y1=min(H-1,int(np.ceil(xy[:,1].max())));
 if x1<x0 or y1<y0:return
 X,Y=np.meshgrid(np.arange(x0,x1+1)+.5,np.arange(y0,y1+1)+.5);w0=((b[0]-X)*(c[1]-Y)-(b[1]-Y)*(c[0]-X))/area;w1=((c[0]-X)*(a[1]-Y)-(c[1]-Y)*(a[0]-X))/area;w2=1-w0-w1;inside=(w0>=-1e-8)&(w1>=-1e-8)&(w2>=-1e-8);weights=np.stack([w0,w1,w2],axis=-1)/(-p[:,2]);inv=weights.sum(axis=-1);weights/=np.where(inv==0,1,inv)[...,None];v=weights@uv;ix=np.clip(np.floor(v[...,0]*tex.shape[1]).astype(int),0,tex.shape[1]-1);iy=np.clip(np.floor(v[...,1]*tex.shape[0]).astype(int),0,tex.shape[0]-1);a=tex[iy,ix,3].astype(float)/255.*alpha;zz=depth[y0:y1+1,x0:x1+1];sm=shadow_mask[y0:y1+1,x0:x1+1];valid=inside&(a>0)&(inv>=zz-1e-10)&~sm;dst=target[y0:y1+1,x0:x1+1];sphere=weights@np.linalg.norm(world,axis=1);cylinder=weights@np.maximum(np.linalg.norm(world[:,[0,2]],axis=1),np.abs(world[:,1]));ramp=lambda x,s,e:np.where(x<=s,0.,np.where(x>=e,1.,(x-s)/(e-s)));fv=np.maximum(ramp(sphere,fog[4],fog[5]),ramp(cylinder,fog[6],fog[7]));src=fv[...,None]*fog[None,None,:3]*fog[3]*255.;dst[valid]=np.rint(src[valid]*a[valid,None]+dst[valid]*(1-a[valid,None])).astype(np.uint8);sm[valid]=True

def expected_shadow_source_only(body,eye):
 # Native proof actual daytime clear sky, flat full stone support at y=110.
 # Original source source oracle independently matches all direct alpha/UV values.
 r=np.float32(.15);dist=np.sum((body-eye)**2);strength=np.float32((1-dist/256)*.75);res=[]
 if strength<=0:return res
 for z in range(math.floor(body[2]-float(r)),math.floor(body[2]+float(r))+1):
  for x in range(math.floor(body[0]-float(r)),math.floor(body[0]+float(r))+1):
   for y in range(math.floor(body[1]-float(min(np.float32(strength/np.float32(.5)-np.float32(1)),r))),math.floor(body[1])+1):
    if y!=111:continue
    rel=np.asarray([x,y,z]-body,dtype=np.float32);d=np.float32(body[1]-y);alpha=int(np.float32(np.clip(np.float32((strength-d*np.float32(.5))*np.float32(.5)),0,1))*np.float32(255));vx=[rel,rel+np.array([0,0,1],dtype=np.float32),rel+np.array([1,0,1],dtype=np.float32),rel+np.array([1,0,0],dtype=np.float32)];uv=[np.array([np.float32(-v[0]/np.float32(2)/r+np.float32(.5)),np.float32(-v[2]/np.float32(2)/r+np.float32(.5))]) for v in vx];res.append(((x,y,z),alpha,np.array(vx),np.array(uv)))
 return res
shadow_results=[]
results=[];contact=Image.new('RGB',(960,360),(32,32,32));draw=ImageDraw.Draw(contact)
with zipfile.ZipFile(jar) as z:
 for ordinal,row in enumerate(rows(out/'native-ground-catalog-runtime.tsv')):
  id,count,wear=map(int,row[:3]);v=cat[id];name=v[1];generated=v[2]=='generated';body=np.array([float(x) for x in row[5:8]]);eye=np.array([np.float32(x) for x in row[8:11]],dtype=np.float64);yaw,pitch=map(np.float32,row[11:13]);light=np.array([np.float32(x) for x in row[15:18]],dtype=np.float64);view=rx(math.radians(-pitch))@ry(math.radians(yaw));spin=spins[id];rotation=ry(spin)
  actual=np.array(Image.open(out/f'native-ground-item-{id}-source-pose.bmp').convert('RGB'));baseline=np.array(Image.open(out/f'native-ground-item-{id}-baseline.bmp').convert('RGB'));expected=baseline.copy();depth=np.zeros((H,W));mask=np.zeros((H,W),bool)
  offs=[origins[id,count,wear,k]-origins[id,1,wear,0] for k in range(5) if (id,count,wear,k) in origins];assert offs,(name,count,wear)
  faces=sorted(k[1] for k in poses if k[0]==id)
  shadow_path=out/f'native-ground-item-{id}-ordinary-shadow.tsv';shadow_expected=None;shadow_mask=np.zeros((H,W),bool);shadow_depth=None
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
    for tri in [[0,1,2],[0,2,3]]:
     render_triangle(expected,depth,mask,pts[tri],uv[tri],tex,color,translucent)
     if shadow_expected is not None:render_triangle(shadow_expected,shadow_depth,np.zeros((H,W),bool),pts[tri],uv[tri],tex,color,translucent)
   if not translucent and shadow_path.exists():
    assert row[14]=='15' and row[13]=='0','Source shadow proof requires explicit sky15 block0 fixture'
    # Actual source fog starts at zero; interpolate original source vertex distances and apply exact source fog formula.
    shadow_expected=expected.copy();shadow_depth=depth.copy();src_pieces=expected_shadow_source_only(body,eye)
    native=rows(shadow_path);fog=[v for v in native if v[0]=='F'];assert len(fog)==1;fog=np.array([np.float32(x) for x in fog[0][1:]],dtype=np.float64);p_rows=[v for v in native if v[0]=='P'];v_rows=[v for v in native if v[0]=='V'];assert len(p_rows)==len(src_pieces)>0 and len(v_rows)==4*len(src_pieces)
    st=image('misc/shadow');assert st.shape==(64,64,4) and not st[...,:3].any()
    for i,(cell,alpha,xyz,uv) in enumerate(src_pieces):
     assert tuple(map(int,p_rows[i][2:5]))==cell and int(p_rows[i][5])==alpha
     actual=np.array([[np.float32(x) for x in rr[1:]]for rr in v_rows[i*4:i*4+4]]);assert np.max(abs(actual[:,:3]-xyz))<=2e-6 and np.max(abs(actual[:,3:]-uv))<=2e-6
     world=xyz+relative;points=(view@world.T).T
     for tri in [[0,1,2],[0,2,3]]:shadow_triangle(shadow_expected,shadow_depth,shadow_mask,points[tri],uv[tri],st,alpha/255.,world[tri],fog)
  if shadow_expected is not None:
   actual_shadow=np.array(Image.open(out/f'native-ground-item-{id}-ordinary-shadow.bmp').convert('RGB'));actual_no=np.array(Image.open(out/f'native-ground-item-{id}-source-pose.bmp').convert('RGB'));inside=np.array(Image.fromarray(shadow_mask.astype('uint8')*255).filter(ImageFilter.MinFilter(3)))>0;expanded=np.array(Image.fromarray(shadow_mask.astype('uint8')*255).filter(ImageFilter.MaxFilter(5)))>0;n=int(inside.sum());delta=np.any(actual_shadow!=actual_no,axis=2);err=np.max(abs(actual_shadow.astype(np.int16)-shadow_expected.astype(np.int16)),axis=2);good=int((inside&(err<=2)).sum());outside=int((delta&~expanded).sum());overlap=int((inside&mask).sum());shadow_results.append((id,n,good,int(err[inside].max()),outside,overlap,int(delta.sum())));assert n>40 and delta.sum()>40,(id,n,delta.sum());Image.fromarray(shadow_expected).save(out/f'source-derived-ground-shadow-{id}.png')
   # `actual` below must stay the original no-shadow image.
   actual=actual_no
  changed=np.any(actual!=baseline,axis=2);inside=np.array(Image.fromarray(mask.astype('uint8')*255).filter(ImageFilter.MinFilter(3)))>0;expanded=np.array(Image.fromarray(mask.astype('uint8')*255).filter(ImageFilter.MaxFilter(5)))>0;err=np.max(abs(actual.astype(np.int16)-expected.astype(np.int16)),axis=2);n=int(inside.sum());good=int(((err<=2)&inside).sum());outside=int((changed&~expanded).sum());visible=int(changed.sum());assert n>40 and visible>40,(name,n,visible)
  ys,xs=np.where(mask);bbox=(max(0,int(xs.min())-8),max(0,int(ys.min())-8),min(W,int(xs.max())+9),min(H,int(ys.max())+9));x=(ordinal%4)*240;y=(ordinal//4)*180;im=Image.fromarray(actual).crop(bbox);im.thumbnail((220,144));contact.paste(im,(x+(240-im.width)//2,y+5));draw.text((x+4,y+151),f'{name} ({id})',fill='white');
  results.append((id,name,count,wear,n,good,int(err[inside].max()),outside,visible));print(results[-1],flush=True)
  if name in ('jungle_log','jungle_wood','stripped_jungle_log','stripped_jungle_wood','jungle_leaves','jungle_sapling','cocoa_beans'):
   Image.fromarray(expected).save(out/f'source-derived-ground-{id}.png')
assert len(results)==7 and {v[0] for v in results}=={65685,65914,65756,65720,65783,2147483740,2147484870}
contact.save(out/'native-ground-jungle-cocoa-actual-contact-sheet.png')
(out/'source-ground-catalog-pixel-comparison.tsv').write_text('id\tname\tcount\twear\tinterior\twithin2\tmax_error\toutside_projected_union\tactual_changed\n'+'\n'.join('\t'.join(map(str,r)) for r in results)+'\n',encoding='utf-8')
# Strict source-derived scoped visual diagnostic: preserve failures; do not alter source/baseline or hide mismatches.
failed=[r for r in results if r[5]/r[4]<.99 or r[7]>0]
assert not failed, f'{len(failed)} items require visual investigation (not full Java client pixel parity): {failed}'
print('7 actual Jungle/Cocoa source-derived ground image comparisons passed; original source pose/light/tint/texture/cluster, original five cuboids and two generated cutout items, ordinary source scope only')

assert len(shadow_results)==1 and shadow_results[0][0]==65685, shadow_results
(out/'source-ground-shadow-pixel-comparison.tsv').write_text('id\tinterior\twithin2\tmax_error\toutside_projected_union\tmodel_overlap\tactual_changed\n'+'\n'.join('\t'.join(map(str,r)) for r in shadow_results)+'\n',encoding='utf-8')
assert all(r[2]/r[1]>=.99 and r[4]==0 for r in shadow_results),shadow_results
print('Source-derived ordinary shadow comparisons (actual Jungle log):',shadow_results)

