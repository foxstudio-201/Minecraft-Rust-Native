from pathlib import Path
import math,collections,functools,json,hashlib
import numpy as np
from PIL import Image
from zipfile import ZipFile
from io import BytesIO
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-519dev-grouped-dry-vegetation-rebase-prestage');r=q.parent;o=r/'milestone-518dev-manual-bucket-extended-moody';n=r/'milestone-519dev-manual-bucket-extended-moody'
prior=r/'milestone-518dev-grouped-cactus-ice-rebase-prestage/extended-terrain-cpu-diagnostic/actual-mesh-atlas-ray-hits.jsonl';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
with ZipFile(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar') as z:
 hashes={}
 def get(name):
  raw=z.read('assets/minecraft/textures/'+name+'.png');hashes[name]=hashlib.sha256(raw).hexdigest().upper();return np.array(Image.open(BytesIO(raw)).convert('RGBA'))
 tint=np.array([145,189,89]);g=get('block/grass_block_side');a=get('block/grass_block_side_overlay');alpha=a[:,:,3:4]/255;a=a.copy();a[:,:,:3]=np.rint(a[:,:,:3].astype(float)*tint/255).astype(np.uint8);g[:,:,:3]=np.rint(a[:,:,:3]*alpha+g[:,:,:3]*(1-alpha)).astype(np.uint8)
 def tinted(name):
  a=get(name);a[:,:,:3]=np.rint(a[:,:,:3].astype(float)*tint/255).astype(np.uint8);return a
 pal={0:g,1:tinted('block/grass_block_top'),2:get('block/dirt'),3:get('block/stone'),8:get('block/oak_planks'),10:tinted('block/short_grass'),16:get('block/dandelion')};hot=get('gui/sprites/hud/hotbar')
cams={};mesh=collections.defaultdict(dict);oldrows=collections.defaultdict(set);verified=collections.Counter()
for line in prior.open():
 h=json.loads(line)
 if h['variant']!='new':continue
 s=h['scene']
 if h['kind']=='scene':cams[s]=h
 elif h['kind']=='hit':
  key=(h['layer'],tuple(tuple(v) for v in h['positions']),tuple(tuple(v) for v in h['vertexUV']));mesh[s][key]=h;oldrows[s].add(tuple(h['pixel']))
  if h['layer']!='padded':
   u,v=h['nominal'][0]['nearest'];tile=u//16
   if tile in pal:assert tuple(pal[tile][v,u%16])==tuple(h['nominal'][0]['rgba']);verified[tile]+=1
F=np.float32;MASK=(1<<64)-1
def hash64(s,x,z):
 x,z=int(x),int(z);v=(s ^ (x*0x94d049bb133111eb&MASK) ^ (z*0x9e3779b97f4a7c15&MASK))&MASK;v^=v>>30;v=v*0xbf58476d1ce4e5b9&MASK;v^=v>>27;v=v*0x94d049bb133111eb&MASK;return v^(v>>31)
def noise(s,x,z,scale):
 a,b=x//scale,z//scale;sm=lambda t:F(F(t*t)*F(F(3)-F(2)*t));u,v=sm(F(x%scale)/F(scale)),sm(F(z%scale)/F(scale));h=lambda x,z:F(hash64(s,x,z)>>40)/F(16777215)
 p=F(h(a,b)*F(1-u)+h(a+1,b)*u);q=F(h(a,b+1)*F(1-u)+h(a+1,b+1)*u);return F(p*F(1-v)+q*v)
@functools.lru_cache(None)
def altitude(x,z):return int(math.floor(float(F(F(F(15)+F(14)*noise(2641,x,z,38))+F(6)*noise(2641^91,x,z,13)+F(3)*noise(2641^189,x,z,5)))+.5))
@functools.lru_cache(None)
def tree(x,z):
 h=hash64(2641^0x773335,x,z)
 if h%4:return None
 px=x*8+2+((h>>8)%4);pz=z*8+2+((h>>12)%4);py=altitude(px,pz)
 return (px,py,pz,4+((h>>17)%3)) if py>=20 else None
@functools.lru_cache(None)
def generated(x,y,z):
 h=altitude(x,z)
 if y<=h:
  if h<20 and y>=h-2:return 'sand'
  return 'grass' if y==h else 'dirt' if y>=h-3 else 'stone'
 if y>h+12:return None
 for gx in range(x//8-1,x//8+2):
  for gz in range(z//8-1,z//8+2):
   t=tree(gx,gz)
   if t:
    tx,ty,tz,th=t;dx,dz=abs(x-tx),abs(z-tz);ly=y-(ty+th)
    if dx==dz==0 and ty<y<=ty+th:return 'log'
    if -2<=ly<=1 and dx<=2 and dz<=2 and (ly<1 or dx+dz<=2) and not(dx==dz==2 and ly==1):return 'leaf'
 return None
def edits(scene):
 if scene=='native-frame':return {}
 fn='isolated.xyo' if scene=='native-edited' else 'inventory-world.xyo';states={};res={}
 for s in (n/fn).read_text().splitlines():
  f=s.split()
  if not f:continue
  if f[0]=='state':states[int(f[1])]=json.loads(s.split(' ',2)[2])['name'].split(':',1)[1]
  if f[0]=='block':res[tuple(map(int,f[1:4]))]=states[int(f[4])]
 return res
def ray(cam,x,y):
 yaw,p=map(math.radians,[cam['yaw'],cam['pitch']]);f=np.array([math.sin(yaw)*math.cos(p),math.sin(p),-math.cos(yaw)*math.cos(p)]);rt=np.array([math.cos(yaw),0,math.sin(yaw)]);up=np.cross(rt,f);d=f+math.tan(math.radians(35))*((x+.5-640)/360*rt+(360-y-.5)/360*up);return np.array(cam['eye']),d,f
def trace(eye,ray,ed):
 cell=np.floor(eye).astype(int);step=np.sign(ray).astype(int);tt=(np.where(step>0,cell+1,cell)-eye)/ray;inc=1/abs(ray);skipped=[]
 for _ in range(330):
  k=int(np.argmin(tt));dep=tt[k]
  if dep>96:return
  cell[k]+=step[k];tt[k]+=inc[k];xyz=tuple(map(int,cell));b=ed.get(xyz,generated(*xyz))
  if b in ['short_grass','dandelion','oak_fence','leaf','log']:skipped.append((xyz,b));continue
  if b and b!='air':
   p=eye+ray*dep;f=('+' if step[k]<0 else '-')+'xyz'[k];v=p-cell;x,y,z=v;uv={'+x':(1-z,1-y),'-x':(z,1-y),'+y':(x,z),'-y':(x,1-z),'+z':(x,1-y),'-z':(1-x,1-y)}[f]
   tile=(1 if f=='+y' else 2 if f=='-y' else 0) if b in ('grass','grass_block') else {'dirt':2,'stone':3,'oak_planks':8}.get(b)
   shade=1 if f=='+y' else .5 if f=='-y' else .6 if f[-1]=='x' else .8
   return {'cell':xyz,'block':b,'face':f,'tile':tile,'uv':(np.array(uv)*.998*16+.016).tolist(),'light':[shade]*3,'tint':[1.]*3,'depth':float(dep),'skippedCutoutOrNonCubeCandidates':skipped}
def tri_hit(eye,dir,h):
 a,b,c=np.array(h['positions']);e=b-a;f=c-a;p=np.cross(dir,f);det=np.dot(e,p)
 if abs(det)<1e-12:return
 t=eye-a;u=np.dot(t,p)/det;q=np.cross(t,e);v=np.dot(dir,q)/det;dep=np.dot(f,q)/det
 if dep<=.05 or min(u,v,1-u-v)<-1e-7:return
 bar=np.array([1-u-v,u,v]);uv=bar@np.array(h['vertexUV']);tile=int(np.floor(np.mean(np.array(h['vertexUV'])[:,0])*213)) if h['layer']!='padded' else None
 return {'layer':h['layer'],'tile':tile,'uv':[float(uv[0]*3408-(tile or 0)*16),float(uv[1]*16)],'light':(bar@np.array(h['vertexLight'])).tolist(),'tint':(bar@np.array(h['vertexTint'])).tolist(),'depth':float(dep),'positions':h['positions'],'cells':h['cells'],'triangle':h['triangle'],'sourcePixel':h['pixel']}
def matches(h,pix,old,new,scene):
 tile=h['tile']
 if tile not in pal:return []
 u,v=h['uv'];cx,cy=math.floor(u),math.floor(v)
 if not(0<=cx<16 and 0<=cy<16):return []
 light=np.array(h['light']);tint=np.array(h['tint']);coords=[(cx,cy),(cx-1,cy),(cx+1,cy),(cx,cy-1),(cx,cy+1)];ns=[(x,y,pal[tile][y,x]) for x,y in coords if 0<=x<16 and 0<=y<16]
 pairs=[(a,b) for a in ns for b in ns if abs(a[0]-b[0])+abs(a[1]-b[1])==1 and a[2][3]>=128 and b[2][3]>=128]
 fog=max(0,min(1,(h['depth']-27)/21)) if scene=='native-warm-mountain' else 0
 make=lambda p:np.rint(p[:3]*light*tint*(1-fog)+np.array([.51,.73,.94])*255*fog).astype(int)
 hx=(pix[0]+.5)*427/1280-122;hy=(pix[1]+.5)/3-218;res=[]
 for a,b in pairs:
  ca,cb=make(a[2]),make(b[2]);kind=None;hp=None
  if np.array_equal(old,ca) and np.array_equal(new,cb):kind='exact_adjacent_lit_rgb'
  elif 0<=hx<182 and 0<=hy<22:
   hp=hot[int(hy),int(hx)];al=hp[3]/255;blend=lambda c:np.rint(c*(1-al)+hp[:3]*al).astype(int)
   if np.array_equal(old,blend(ca)) and np.array_equal(new,blend(cb)):kind='exact_adjacent_lit_hud_rgb'
  if kind:res.append({'kind':kind,'sourceOldXY':list(a[:2]),'sourceNewXY':list(b[:2]),'oldSourceRGBA':a[2].tolist(),'newSourceRGBA':b[2].tolist(),'sourceFogFactor':fog,'sourceHotbarRGBA':hp.tolist() if hp is not None else None})
 return res
scenes=['native-edited','native-frame','native-fence-plants-playable','native-flat-world','native-flat-reopened','native-models','native-shapes-close','native-shapes-fence','native-stairs-playable','native-warm-mountain'];rows=[];summary={};frames={}
flatcam={'eye':[.5,float(F(F(-59.999000549316406)+F(1.62))),.5],'yaw':0,'pitch':-25}
for scene in scenes:
 a0=o/(scene+'.bmp');b0=n/(scene+'.bmp');a,b=[np.array(Image.open(x).convert('RGB')) for x in (a0,b0)];c=collections.Counter();ed=edits(scene) if scene in scenes[:3] else None
 frames[scene]={'oldSha256':sha(a0),'newSha256':sha(b0),'changedPixels':int((a!=b).any(2).sum())}
 for y,x in np.argwhere((a!=b).any(2)):
  pix=(int(x),int(y));old,new=a[y,x],b[y,x];row={'scene':scene,'pixel':pix,'oldRGB':old.tolist(),'newRGB':new.tolist(),'priorRayExactPixel':pix in oldrows[scene]};found=None
  if 'native-flat-' in scene:
   e,d,f=ray(flatcam,*pix);dep=(-60-e[1])/d[1];pt=e+d*dep;uv=(pt[[0,2]]%1*.998+.001)*16
   h={'tile':1,'uv':uv.tolist(),'light':[1.]*3,'tint':[1.]*3,'depth':float(dep),'worldPoint':pt.tolist()};m=matches(h,pix,old,new,scene)
   if m:found=('exact_flat_'+m[0]['kind'],h,m)
   else:
    assert pix==(248,153);row['priorDistantFogWitness']={'worldPoint':pt.tolist(),'uv':uv.tolist(),'sourceOldRGB':[83,108,51],'sourceNewRGB':[78,102,48],'sourceOldTexel':[6,11],'sourceNewTexel':[7,11],'sourceFogFractionAnalytic':float((dep-27)/21),'scope':'Prior exact source pigment direction; actual fog uniform unmeasured'}
    found=('flat_distant_fog_source_pair_only',h,[])
  elif scene in cams:
   e,d,f=ray(cams[scene],*pix);hits=[h for t in mesh[scene].values() if (h:=tri_hit(e,d,t))]
   hits.sort(key=lambda h:h['depth']);row['priorTriangleCoverage']=len(hits)
   for h in hits:
    m=matches(h,pix,old,new,scene)
    if m:found=('prior_exact_triangle_'+m[0]['kind'],h,m);break
   if not found and ed is not None:
    h=trace(e,d,ed);row['legacyDda']=h
    if h and (m:=matches(h,pix,old,new,scene)):found=('legacy_generated_cube_'+m[0]['kind'],h,m)
   if not found:row['priorTriangleFirstHits']=hits[:4]
  # Exact local rendered pigment swaps separately recorded but never substitute source geometry causality.
  if not found:
   sl=np.s_[max(y-2,0):y+3,max(x-2,0):x+3];u=bool(((b[sl]==old).all(2)).any());v=bool(((a[sl]==new).all(2)).any());row['localExactBidirectionalRGB']=[u,v]
   label='unresolved_source_geometry_or_composition'
  else:
   label,h,m=found;row['sourceWitness']=h;row['sourceMatches']=m
  row['classification']=label;c[label]+=1;rows.append(row)
 summary[scene]=dict(c);print(scene,dict(c),flush=True)
report={'scope':'Read-only source projection/adjacent pigment audit. Prior q518 actual CPU mesh triangles reprojected with same analytic camera; new rays lacking prior triangles are not falsely marked exact. Legacy generator is an independent f32 source translation; DDA skips noncube/cutout geometry and reports skipped candidates; exact RGB is source-local compatibility, not actual GPU sampled-address proof. Flat source pairs and exact source hotbar alpha; distant fog unmeasured. No tolerance or game execution.','priorCpuRawSha256':sha(prior),'sourceTexturePngSha256':hashes,'priorSourcePaletteExactSamples':dict(verified),'oldAtlasTiles':213,'newAtlasTiles':216,'frames':frames,'summary':summary,'rows':rows}
out=q/'extended-q519-source-spatial-pigment-witness.json'
with out.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,indent=2);f.write('\n')
print('report',sha(out),len(rows))
