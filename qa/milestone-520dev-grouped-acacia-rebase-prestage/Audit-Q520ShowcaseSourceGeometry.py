from pathlib import Path
import math,collections,json,hashlib,sys
import numpy as np
from PIL import Image
from zipfile import ZipFile
from io import BytesIO
stage=Path(__file__).resolve().parent;qa=stage.parent;oldstage=qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage';src=(oldstage/'Audit-Q519ExtendedSourcePixels.py').read_text(encoding='utf8')
exec(src[:src.index("scenes=['native-edited'")],globals());q=stage
doc=json.load((stage/'q520-extended-legacy-source-pigment-witness.json').open())
jar=ZipFile(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar');files={}
def jread(path):
 raw=jar.read('assets/minecraft/'+path+'.json');files[path]=hashlib.sha256(raw).hexdigest().upper();return json.loads(raw)
def model(id):
 name=id.split(':')[-1];d=jread('models/'+name);p=d.get('parent')
 if p:
  m=model(p);return {**m,**d,'textures':{**m.get('textures',{}),**d.get('textures',{})}}
 return d
F=np.float32
corners=np.array([[[1,0,0],[1,0,1],[1,1,1],[1,1,0]],[[0,0,1],[0,0,0],[0,1,0],[0,1,1]],[[0,1,0],[1,1,0],[1,1,1],[0,1,1]],[[0,0,1],[1,0,1],[1,0,0],[0,0,0]],[[1,0,1],[0,0,1],[0,1,1],[1,1,1]],[[0,0,0],[1,0,0],[1,1,0],[0,1,0]]],dtype=F)
dirs=np.array([[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]],dtype=F);faces=['east','west','up','down','south','north'];shade=[.6,.6,1.,.5,.8,.8]
def xy(f,p):
 x,y,z=p
 return np.array([(1-z,1-y),(z,1-y),(x,z),(x,1-z),(x,1-y),(1-x,1-y)][f],dtype=F)
def rot(p,axis,angle):
 a=F(F(angle)*F(math.pi/180));s,c=F(np.sin(a)),F(np.cos(a));x,y,z=p
 return np.array([(x,y*c-z*s,y*s+z*c),(x*c+z*s,y,-x*s+z*c),(x*c-y*s,x*s+y*c,z)][axis],dtype=F)
def around(p,o,axis,a,rescale=False):
 v=rot(p-o,axis,a)
 if rescale:
  factor=F(1)/max(abs(F(np.cos(F(F(a)*F(math.pi/180))))),F(.01))
  for i in range(3):
   if i!=axis:v[i]=F(v[i]*factor)
 return v+o
def state_dir(d,x,y):
 v=rot(rot(dirs[d],0,-x),1,-y);return int(np.argmax(dirs@v))
def variants(block,props):
 d=jread('blockstates/'+block)
 if 'variants' in d:
  for k,v in d['variants'].items():
   if all(props.get(t.split('=')[0])==t.split('=')[1] for t in k.split(',') if t):return [v[0] if isinstance(v,list) else v]
  raise ValueError(block)
 return [v['apply'] for v in d['multipart'] if 'when' not in v or all(props.get(k)==x for k,x in v['when'].items())]
def bake(name,at,v):
 x,y=v.get('x',0),v.get('y',0);m=model(v['model']);out=[]
 for el in m['elements']:
  f0=np.array(el['from'],dtype=F)/F(16);f1=np.array(el['to'],dtype=F)/F(16)
  for f,face in enumerate(faces):
   item=el['faces'].get(face)
   if not item:continue
   cull=item.get('cullface')
   if cull and state_dir(faces.index(cull),x,y)==3:continue
   p=f0+(f1-f0)*corners[f]
   if 'rotation' in el:
    ro=el['rotation'];p=np.array([around(v0,np.array(ro['origin'],dtype=F)/F(16),'xyz'.index(ro['axis']),ro['angle'],ro.get('rescale',False)) for v0 in p])
   p=np.array([around(around(v0,np.array([.5]*3,dtype=F),0,-x),np.array([.5]*3,dtype=F),1,-y) for v0 in p]);dest=state_dir(f,x,y)
   coords=np.array([xy(dest,v0) for v0 in p]) if v.get('uvlock') else np.array([xy(f,v0) for v0 in corners[f]])
   if v.get('uvlock'):
    mn,mx=coords.min(0),coords.max(0);coords=np.array([[(a[i]-mn[i])/(mx[i]-mn[i]) if mx[i]-mn[i]>1e-6 else 0 for i in range(2)] for a in coords],dtype=F)
   for _ in range(item.get('rotation',0)//90):coords=np.array([(v0[1],1-v0[0]) for v0 in coords],dtype=F)
   uv=np.array(item['uv'],dtype=F);coords=(uv[:2]+coords*(uv[2:]-uv[:2]))/F(16);coords=np.clip(coords,F(.001),F(.999))
   tex=item['texture']
   while tex.startswith('#'):tex=m['textures'][tex[1:]]
   tex=tex.split(':')[-1];tile={'block/oak_planks':8,'block/short_grass':10,'block/dandelion':16}[tex]
   destshade=state_dir(faces.index(el['shade_direction_override']),x,y) if 'shade_direction_override' in el else dest
   lv=1. if el.get('shade')==False else F(np.floor(F(shade[destshade])*F(255)))/F(255)
   p=p+np.array(at,dtype=F)
   for ix in [(0,1,2),(0,2,3)]:
    pp=p[list(ix)];uv0=coords[list(ix)];uvglob=np.c_[(F(tile)+uv0[:,0])/F(213),uv0[:,1]]
    out.append({'layer':'showcase:'+name,'positions':pp.tolist(),'vertexUV':uvglob.tolist(),'vertexLight':[[float(F(lv))]*3]*3,'vertexTint':[[1.]*3]*3,'cells':[{'xyz':list(at)}]*3,'triangle':len(out),'pixel':None,'tile':tile,'localVertexUV':uv0.tolist()})
 return out
examples=[('oak_slab/bottom',(-4,46,0)),('oak_slab/top',(-3,46,0)),('oak_stairs/east/bottom/straight',(-2,46,0)),('oak_stairs/north/bottom/straight',(-1,46,0)),('oak_stairs/west/top/outer_left',(0,46,0)),('short_grass',(1,46,0)),('dandelion',(2,46,0)),('oak_fence/0',(3,46,0)),('oak_fence/15',(4,46,0))]
baked=[]
for name,at in examples:
 a=name.split('/');block=a[0]
 props={'type':a[1],'waterlogged':'false'} if block=='oak_slab' else {'facing':a[1],'half':a[2],'shape':a[3],'waterlogged':'false'} if block=='oak_stairs' else {k:('true' if int(a[1])==15 else 'false') for k in ['north','east','south','west']} if block=='oak_fence' else {}
 for v in variants(block,props):baked+=bake(name,at,v)
# Validate independently reconstructed source triangles against prior actual source mesh positions, local UV and shade.
prior_hits=[h for sc in ['native-models','native-shapes-close','native-shapes-fence'] for h in mesh[sc].values() if h['layer'].startswith('showcase:')]
seen=0;unmatched=[]
for h in prior_hits:
 cand=[x for x in baked if x['layer']==h['layer'] and np.array_equal(x['positions'],h['positions'])]
 if not cand:unmatched.append((h['layer'],'positions'));continue
 if not any(np.max(np.abs(np.array(x['vertexUV'])-np.array(h['vertexUV'])))<1e-7 and np.array_equal(x['vertexLight'],h['vertexLight']) for x in cand):unmatched.append((h['layer'],'UV_or_shade'));continue
 seen+=1
print('source model validation',seen,len(prior_hits),collections.Counter(unmatched),flush=True)
# Do not claim reconstructed triangles if model validation failed for its source model.
badnames={x[0] for x in unmatched}
def stone_floor(cam,pix):
 e,d,f=ray(cam,*pix);dep=(46-e[1])/d[1]
 if dep<=0:return None
 pt=e+d*dep
 if not(-6<=pt[0]<7 and -3<=pt[2]<10):return None
 uv=(pt[[0,2]]%1)*16;delta=[]
 for x,y in [(pix[0]+1,pix[1]),(pix[0],pix[1]+1)]:
  ee,dd,_=ray(cam,x,y);t=(46-ee[1])/dd[1];p=ee+dd*t;delta.append((p[[0,2]]-pt[[0,2]])*16)
 ddx,ddy=delta;rho=max(np.linalg.norm(ddx),np.linalg.norm(ddy));lam=math.log2(rho)
 ss=np.sqrt(ddx*ddx+ddy*ddy);center=np.floor(uv+.5)-.5;smooth=center+np.clip((uv-center-.5)/np.maximum(ss,1e-30)+.5,0,1)
 levels=[pal[3].astype(float)]
 for k in range(4):
  prev=levels[-1];sz=len(prev)//2;levels.append(np.rint(prev.reshape(sz,2,sz,2,4).mean((1,3))))
 def sample(im,q):
  u,v=q-.5;ix,iy=math.floor(u),math.floor(v);fx,fy=u-ix,v-iy
  def p(x,y):return im[np.clip(y,0,len(im)-1),np.clip(x,0,len(im)-1)]
  return (p(ix,iy)*(1-fx)+p(ix+1,iy)*fx)*(1-fy)+(p(ix,iy+1)*(1-fx)+p(ix+1,iy+1)*fx)*fy
 a=sample(levels[0],uv);l=max(0,min(3,lam));i0=int(l);j=l-i0;b=sample(levels[i0],smooth/(2**i0))*(1-j)+sample(levels[i0+1],smooth/(2**(i0+1)))*j
 return {'cell':[int(math.floor(pt[0])),45,int(math.floor(pt[2]))],'sourceWorldPoint':pt.tolist(),'sourceUVTexel':uv.tolist(),'sourceSmoothUVTexel':smooth.tolist(),'lambdaAnalytic':lam,'nominalBaseBilinearRGB':a[:3].tolist(),'smoothTrilinearRGB':b[:3].tolist(),'candidateRoundedRGB':[np.rint(a[:3]).astype(int).tolist(),np.rint(b[:3]).astype(int).tolist()]}
out=[];counts=collections.Counter()
for row in doc['rows']:
 if not row['classification'].startswith('HOLD') or row['scene'] not in ['native-models','native-shapes-close','native-shapes-fence']:continue
 scene=row['scene'];pix=tuple(row['pixel']);old,new=np.array(row['oldRGB']),np.array(row['newRGB']);e,d,f=ray(cams[scene],*pix)
 hits=[h for t in baked if t['layer'] not in badnames and (h:=tri_hit(e,d,t))];hits.sort(key=lambda h:h['depth']);found=None
 for h in hits:
  if (m:=matches(h,pix,old,new,scene)):found={'kind':'exact_original_source_model_adjacent_rgb','modelHit':h,'matches':m};break
 if not found:
  floor=stone_floor(cams[scene],pix)
  if floor:
   for h in hits:
    if h['tile'] not in [10,16]:continue
    u,v=h['uv'];cx,cy=math.floor(u),math.floor(v)
    if not(0<=cx<16 and 0<=cy<16):continue
    n=[pal[h['tile']][yy,xx].tolist() for yy in range(max(0,cy-1),min(16,cy+2)) for xx in range(max(0,cx-1),min(16,cx+2))]
    if not (any(a[3]==0 for a in n) and any(a[3]==255 for a in n)):continue
    if min(abs(u-round(u)),abs(v-round(v)))>.01:continue
    for rgb in n:
     if rgb[3]==255 and ((rgb[:3]==old.tolist() and new.tolist() in floor['candidateRoundedRGB']) or (rgb[:3]==new.tolist() and old.tolist() in floor['candidateRoundedRGB'])):
      found={'kind':'exact_original_source_alpha_and_filtered_stone_integer_compatible','modelHit':h,'sourceRawNeighborRGBA':rgb,'stoneFloor':floor};break
    if found:break
 label=found['kind'] if found else 'HOLD_source_fragment_or_geometry_unresolved'
 counts[(scene,label)]+=1;out.append({'scene':scene,'pixel':pix,'oldRGB':old.tolist(),'newRGB':new.tolist(),'classification':label,'sourceWitness':found,'firstSourceModelHits':hits[:2] if not found else []})
report={'scope':'Original local source model JSON independently baked with exact source f32 rotation/UV lock and source showcase positions; only models verified against prior actual CPU triangles used. Exact source adjacent RGB and alpha/filtered stone compatibility; no measured GPU fragment claim.','priorReportSha256':sha(stage/'q520-extended-legacy-source-pigment-witness.json'),'sourceModelJsonHashes':files,'validatedPriorSourceTriangleHits':seen,'priorTriangleHits':len(prior_hits),'unmatchedSourceModelTriangles':unmatched,'bakedSourceTriangles':len(baked),'summary':[{'scene':k[0],'classification':k[1],'count':v} for k,v in counts.items()],'rows':out}
dest=stage/'q520-extended-showcase-source-geometry-witness-v2.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,separators=(',',':'));f.write('\n')
print(sha(dest),counts,flush=True)