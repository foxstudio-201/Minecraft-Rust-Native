from pathlib import Path
import math,collections,json,hashlib,sys
import numpy as np
from PIL import Image
from zipfile import ZipFile
from io import BytesIO
stage=Path(__file__).resolve().parent;qa=stage.parent;oldstage=qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage';src=(oldstage/'Audit-Q519ExtendedSourcePixels.py').read_text(encoding='utf8')
exec(src[:src.index("scenes=['native-edited'")],globals())
q=stage;n=qa/'milestone-520dev-manual-bucket-extended-moody';o=qa/'milestone-519dev-manual-bucket-extended-moody';raw2=oldstage/'extended-terrain-reused-cpu-witness/actual-mesh-atlas-ray-hits.jsonl'
doc=json.load((q/'q520-extended-legacy-source-pigment-witness.json').open());show=json.load((q/'q520-extended-showcase-source-geometry-witness-v2.json').open());done={(r['scene'],*r['pixel']) for r in show['rows'] if not r['classification'].startswith('HOLD')}
rawhits={}
for p in [prior,raw2]:
 g=collections.defaultdict(list)
 for l in p.open():
  h=json.loads(l)
  if h['variant']=='new' and h['kind']=='hit':g[(h['scene'],*h['pixel'])].append(h)
 rawhits.update(g)
jar=ZipFile(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar');textures={};pnghash={}
def texture(n):
 if n not in textures:
  b=jar.read('assets/minecraft/textures/block/'+n+'.png');pnghash[n]=hashlib.sha256(b).hexdigest().upper();textures[n]=np.asarray(Image.open(BytesIO(b)).convert('RGBA'))
 return textures[n]
leaf=texture('oak_leaves');ltint=np.array([119,171,47])/255
def parse_save(name):
 states={};out={}
 for s in (n/name).read_text().splitlines():
  f=s.split()
  if not f:continue
  if f[0]=='state':states[int(f[1])]=json.loads(s.split(' ',2)[2])
  elif f[0]=='block':out[tuple(map(int,f[1:4]))]=states[int(f[4])]
 return out
cubeed=parse_save('generic-cubes-world.xyo');assert sha(n/'generic-cubes-world.xyo')==sha(o/'generic-cubes-world.xyo')
floor={(x,45,z):{'name':'minecraft:stone','properties':{}} for x in range(-6,7) for z in range(-3,10)}
def geom(e,d,ed):
 cell=np.floor(e).astype(int);step=np.sign(d).astype(int);tt=(np.where(step>0,cell+1,cell)-e)/d;inc=1/abs(d);out=[]
 for i in range(330):
  k=int(np.argmin(tt));dep=float(tt[k]);cell[k]+=step[k];tt[k]+=inc[k]
  if dep>96:break
  xyz=tuple(map(int,cell));b=ed.get(xyz,generated(*xyz))
  if isinstance(b,dict):st=b;mat=st['name'].split(':')[-1]
  else:mat=b;st={'name':'minecraft:'+b,'properties':{}} if b else None
  if not mat or mat=='air':continue
  if mat in ['short_grass','dandelion','oak_fence']:continue
  pt=e+d*dep;face=('+' if step[k]<0 else '-')+'xyz'[k];u,v,w=pt-cell;uv={'+x':(1-w,1-v),'-x':(w,1-v),'+y':(u,w),'-y':(u,1-w),'+z':(u,1-v),'-z':(1-u,1-v)}[face]
  sh=F(1) if face=='+y' else F(127)/F(255) if face=='-y' else F(.6) if face[-1]=='x' else F(.8)
  h={'cell':xyz,'sourceMaterial':mat,'sourceState':st,'sourceFace':face,'sourceWorldPoint':pt.tolist(),'canonicalLocalUVTexels':(np.array(uv)*16).tolist(),'depth':dep,'shade':float(sh)}
  out.append(h)
  if mat not in ['leaf','oak_leaves']:break
  if len(out)>=4:break
 return out
def localpal(h):
 m=h['sourceMaterial'];f=h['sourceFace']
 if m in ['grass','grass_block']:return (pal[1] if f=='+y' else pal[2] if f=='-y' else pal[0]),np.ones(3),'grass_block'
 if m in ['leaf','oak_leaves']:return leaf,ltint,'oak_leaves'
 if m=='log':return texture('oak_log_top' if f[-1]=='y' else 'oak_log'),np.ones(3),'oak_log'
 if m in ['dirt','stone','sand','oak_planks','cobblestone','andesite','diorite','granite','deepslate','terracotta','mossy_cobblestone','gravel','glowstone','coal_ore','iron_ore','copper_ore','stone_bricks','bricks','acacia_planks','dark_oak_planks','mangrove_planks','cherry_planks','polished_granite','mossy_stone_bricks','cracked_stone_bricks']:
  name='deepslate_top' if m=='deepslate' and f[-1]=='y' else m
  return texture(name),np.ones(3),name
 return None,None,None
def exact_pair(h,old,new,scene,pix):
 a,tint,name=localpal(h)
 if a is None:return None
 u,v=h['canonicalLocalUVTexels'];cx,cy=int(u),int(v)
 if not(0<=cx<16 and 0<=cy<16):return None
 # Candidate source texels at the actual geometric footprint, no measured GPU address.
 coords=[(x,y,a[y,x]) for y in range(max(0,cy-1),min(16,cy+2)) for x in range(max(0,cx-1),min(16,cx+2))];f=float(np.clip((h['depth']-27)/21,0,1));fc=np.array([.51,.73,.94])*255
 if scene in ['native-models','native-shapes-close','native-shapes-fence','native-source-cubes']:fc=np.array([178.7,200.9,237.7])
 base=lambda z:z[:3]*tint*h['shade'];make=lambda z:np.rint(base(z)*(1-f)+fc*f).astype(int)
 for x,y,p in coords:
  for xx,yy,r in coords:
   if abs(x-xx)+abs(y-yy)!=1 or min(p[3],r[3])<128:continue
   if np.array_equal(make(p),old) and np.array_equal(make(r),new):return {'kind':'exact_legacy_cube_source_pigment','texture':name,'sourceOldRGBA':p.tolist(),'sourceNewRGBA':r.tolist(),'sourceOldXY':[x,y],'sourceNewXY':[xx,yy],'sourceTint':tint.tolist(),'sourceFogFraction':f}
   if f>0:
    lo=np.maximum((old-.5-base(p)*(1-f))/f,(new-.5-base(r)*(1-f))/f);hi=np.minimum((old+.5-base(p)*(1-f))/f,(new+.5-base(r)*(1-f))/f)
    if np.all(lo<=hi) and np.all(lo>=0) and np.all(hi<=255):return {'kind':'source_legacy_cube_exact_common_fog_interval_unmeasured','texture':name,'sourceOldRGBA':p.tolist(),'sourceNewRGBA':r.tolist(),'sourceOldXY':[x,y],'sourceNewXY':[xx,yy],'sourceTint':tint.tolist(),'sourceFogFraction':f,'fogLow':lo.tolist(),'fogHigh':hi.tolist()}
 return {'kind':'source_cube_geometry_and_texture_candidate_fragment_unmeasured','texture':name,'nearestRGBA':a[cy,cx].tolist(),'sourceLocalNeighborRGBA':[z.tolist() for _,_,z in coords],'sourceTint':tint.tolist(),'sourceFogFraction':f}
def rawfog(h,old,new,scene,pix):
 b=np.array(h['bary']);lt=(b@np.array(h['vertexLight']))*(b@np.array(h['vertexTint']));e,d,f=ray(cams[scene],*pix);depth=float(np.dot(np.array(h['point'])-e,f));f=float(np.clip((depth-27)/21,0,1))
 if f<=0:return
 c=np.array(h['nominal'][0]['near3x3']);base=c[:,:3]*lt
 for i in range(9):
  for j in range(9):
   if min(c[i,3],c[j,3])<128 or abs(i%3-j%3)+abs(i//3-j//3)!=1:continue
   lo=np.maximum((old-.5-base[i]*(1-f))/f,(new-.5-base[j]*(1-f))/f);hi=np.minimum((old+.5-base[i]*(1-f))/f,(new+.5-base[j]*(1-f))/f)
   if np.all(lo<=hi) and np.all(lo>=0) and np.all(hi<=255):return {'kind':'exact_prior_source_raw_common_fog_interval_unmeasured','sourceRank':h['rank'],'sourceOldRGBA':c[i].tolist(),'sourceNewRGBA':c[j].tolist(),'sourceUV':h['nominal'][0]['xy'],'sourceLightTint':lt.tolist(),'sourceFogFraction':f,'fogLow':lo.tolist(),'fogHigh':hi.tolist()}
out=[];counts=collections.Counter()
for row in doc['rows']:
 if not row['classification'].startswith('HOLD') or (row['scene'],*row['pixel']) in done:continue
 s=row['scene'];p=tuple(row['pixel']);a,b=np.array(row['oldRGB']),np.array(row['newRGB']);found=None;hits=[]
 if s in cams:
  for h in rawhits.get((s,*p),[]):
   if (m:=rawfog(h,a,b,s,p)):found=m;break
 if found is None and s in ['native-edited','native-frame','native-fence-plants-playable','native-models','native-shapes-close','native-shapes-fence','native-source-cubes']:
  cam=cams[s];e,d,f=ray(cam,*p);ed=edits(s) if s in ['native-edited','native-frame','native-fence-plants-playable'] else cubeed if s=='native-source-cubes' else floor
  hits=geom(e,d,ed)
  for h in hits:
   m=exact_pair(h,a,b,s,p)
   if m and m['kind']!='source_cube_geometry_and_texture_candidate_fragment_unmeasured':found={**m,'sourceGeometry':h};break
  if not found and hits:
   h=hits[0];m=exact_pair(h,a,b,s,p)
   if m:found={**m,'sourceGeometry':h}
 label=found['kind'] if found else 'HOLD_no_complete_source_geometry'
 if label=='source_cube_geometry_and_texture_candidate_fragment_unmeasured':label='HOLD_source_cube_geometry_known_fragment_unmeasured'
 counts[(s,label)]+=1;out.append({**row,'classification':label,'sourceWitness':found,'sourceFirstCubeCandidates':hits[:2]})
report={'scope':'Read-only saved/generator legacy source cube traversal; exact prior source ray sample reused where available. DDA leaf visibility and weighted source rotations/mip/filter may be unmeasured, hence geometry-only rows remain HOLD. No new execution.','priorReportSha256':sha(q/'q520-extended-legacy-source-pigment-witness.json'),'showcaseReportSha256':sha(q/'q520-extended-showcase-source-geometry-witness-v2.json'),'genericCubesSaveSha256':sha(n/'generic-cubes-world.xyo'),'originalTextureSha256':pnghash,'summary':[{'scene':k[0],'classification':k[1],'count':v} for k,v in counts.items()],'rows':out}
dest=q/'q520-extended-legacy-material-ray-supplement.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,separators=(',',':'));f.write('\n')
print(sha(dest),counts,flush=True)