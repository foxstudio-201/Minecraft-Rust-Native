from pathlib import Path
import sys,json,math,hashlib,collections
import numpy as np
from PIL import Image
from zipfile import ZipFile
stage=Path(__file__).resolve().parent;q=stage.parent;o=q/'milestone-519dev-manual-bucket-extended-moody';n=q/'milestone-520dev-manual-bucket-extended-moody';p0=q/'milestone-518dev-manual-bucket-extended-moody';p1=q/'milestone-517dev-manual-bucket-extended-moody';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
def parse_test(path,kind,mode):
 row=next(l.split('\t') for l in path.read_text().splitlines() if l.startswith(f'T\t{kind}\t{mode}\t2641\t'))
 assert row[4]=='true';return {tuple(map(int,s.split(':')[0].split(','))):s.split(':')[1] for s in row[6:]}
f1=q/'milestone-103dev-ore-feature-reference/source-ore-feature.tsv';f2=q/'milestone-104dev-ore-placement-reference/source-ore-worldgen.tsv';f3=q/'milestone-105dev-ore-biomes-reference/source-ore-combined-no-biome.tsv'
def placed(path,offsets):
 out={}
 for kind,off,mode in offsets:
  for (x,y,z),name in parse_test(path,kind,mode).items():out[x+off,y+5,z]=name
 return out
vein=placed(f1,[(0,-4,0),(1,0,1),(2,4,0)]);placed2=placed(f2,[(0,-5,0),(1,0,1),(2,5,0)])
row=next(l.split('\t') for l in f3.read_text().splitlines() if l.startswith('T\t1\t2641\t'));assert row[3]=='true';combined={tuple(map(int,s.split(':')[0].split(','))):s.split(':')[1] for s in row[5:]}
slicez=max(range(-5,21),key=lambda z:(sum(p[2]==z for p in combined),z));sl=[p[1] for p in combined if p[2]==slicez];lo,hi=min(sl)-2,max(sl)+2
section={}
for x in range(-5,21):
 for y in range(lo,hi+1):
  p=(x,y,slicez);m=combined.get(p,'air' if not 0<=y<=80 or x>=8 and slicez<=8 else 'deepslate' if y<32 else 'stone')
  if m!='air':section[x,y-lo+1,slicez]=m
def eye(x,y,z):return [x,float(np.float32(y)+np.float32(1.62)),z]
synthetic={
 'native-ore-feature-cutaway':(eye(.5,2,9.5),0,-8,vein,False),'native-ore-worldgen-rng-cutaway':(eye(.5,2,9.5),0,-8,placed2,False),
 'native-ore-combined-section':(eye(7.5,(hi-lo)/2+1,slicez+max(hi-lo,24)*.9),0,0,section,False),
 'native-coal-ore':(eye(.5,1,3.5),0,0,{(-1,2,0):'coal_ore',(0,2,0):'coal_ore',(1,2,0):'deepslate_coal_ore'},False),
 'native-coal-ore-drops':(eye(.5,1,3.5),0,-25,{(-1,2,0):'coal_ore',(1,2,0):'deepslate_coal_ore'},True),
 'native-iron-ore-drops':(eye(.5,1,3.5),0,-25,{(-1,2,0):'iron_ore',(1,2,0):'deepslate_iron_ore'},True),
 'native-iron-pickaxe-durability':(eye(.5,1,3.5),0,0,{(-1,2,0):'iron_ore',(1,2,0):'deepslate_iron_ore'},True)}
def trace(pix,cam,yaw,pitch,get,limit=96):
 e=np.array(cam);yaw,pitch=map(math.radians,[yaw,pitch]);fwd=np.array([math.sin(yaw)*math.cos(pitch),math.sin(pitch),-math.cos(yaw)*math.cos(pitch)]);right=np.array([math.cos(yaw),0,math.sin(yaw)]);up=np.cross(right,fwd);x,y=pix;d=fwd+math.tan(math.radians(35))*((x+.5-640)/360*right+(360-y-.5)/360*up)
 cell=np.floor(e).astype(int);step=np.sign(d).astype(int);tt=(np.where(step>0,cell+1,cell)-e)/d;inc=1/abs(d)
 for j in range(450):
  k=int(np.argmin(tt));dep=float(tt[k]);cell[k]+=step[k];tt[k]+=inc[k]
  if dep>limit:break
  xyz=tuple(map(int,cell));mat=get(xyz)
  if mat is None:return {'status':'HOLD_original_source_chunk_missing','firstMissingCell':xyz,'chunk':[xyz[0]//16,xyz[2]//16],'viewDepth':dep}
  if mat not in ['air','water']:
   pt=e+d*dep;face=('+' if step[k]<0 else '-')+'xyz'[k];x,y,z=pt-cell;uv={'+x':(1-z,1-y),'-x':(z,1-y),'+y':(x,z),'-y':(x,1-z),'+z':(x,1-y),'-z':(1-x,1-y)}[face]
   return {'status':'source_cube_geometry_exact_fragment_unmeasured','sourceCell':xyz,'material':mat,'face':face,'worldPoint':pt.tolist(),'localUnrotatedUVTexels':(np.array(uv)*16).tolist(),'viewDepth':dep}
 return {'status':'HOLD_no_source_hit'}
def chunks(dir,prefix):
 out={}
 for p in dir.glob(prefix+'*.tsv'):
  k=tuple(map(int,p.stem.split('_')[1:]));d=p.read_text().splitlines();assert len(d)==16*16*384;out[k]=d
 return out
badpre=chunks(q/'milestone-111dev-badlands-extension-reference','pre_');badpost=chunks(q/'milestone-111dev-badlands-extension-reference','full_');snowpre=chunks(q/'milestone-112dev-iceberg-reference','pre_');snowpost=chunks(q/'milestone-112dev-iceberg-reference','full_');cave=chunks(q/'milestone-113dev-carver-reference/cave-tagged','carved_')
for d in ['cold-weather-source-oracle','cold-weather-source-oracle-final-extension']:
 badpre.update(chunks(stage/d/'badlands','pre_'));badpost.update(chunks(stage/d/'badlands','full_'));cave.update(chunks(stage/d/'cave','carved_'))
def source_get(ch,save=None):
 ores={}
 if save:
  for l in (n/save).read_text().splitlines():
   if l.startswith('source_ore '):
    _,x,y,z,b=l.split();ores[int(x),int(y),int(z)]=int(b)
 def get(p):
  x,y,z=p;k=(x//16,z//16)
  if k not in ch:return None
  if not -64<=y<320:return 'air'
  mat=ch[k][((x%16)*16+z%16)*384+y+64]
  return f'native_source_ore_{ores[p]}' if p in ores else mat
 return get
sourceScenes={
 'native-badlands-before':(eye(1417.5,104,2350.5),0,-17,source_get(badpre,'native-badlands-overworld.xyo')),
 'native-badlands-after':(eye(1417.5,104,2350.5),0,-17,source_get(badpost,'native-badlands-overworld.xyo')),
 'native-iceberg-before':(eye(-2941.5,93,6940.5),0,0,source_get(snowpre,'native-iceberg-overworld.xyo')),
 'native-iceberg-after':(eye(-2941.5,93,6940.5),0,0,source_get(snowpost,'native-iceberg-overworld.xyo')),
 'native-cave-after':(eye(126.5,-21,-174.5),-90,0,source_get(cave,'native-cave-overworld.xyo'))}
high=['native-blob-before','native-blob-after','native-deep-ore-before','native-deep-ore-after','native-live-copper-before','native-live-copper-after','native-live-iron-before','native-live-iron-after','native-live-coal-before','native-live-coal-after','native-natural-diamond-drop','native-ice-cave-ore','native-powder-bucket','native-powder-frozen','native-biome-old-plains-sky','native-biome-source-badlands-sky','native-clock-dawn','native-clock-day','native-clock-night','native-fog-off','native-fog-sky-only','native-source-overworld','native-source-postfluid','native-terrain-materials','native-cave-before','native-redstone-lit','native-redstone-reset','native-redstone-unlit','native-glowstone-broken','native-glowstone-reloaded','native-glowstone-replaced','native-canyon-after']
frames={};rows=[];counts=collections.Counter()
for scene in list(synthetic)+list(sourceScenes)+high:
 f=scene+'.bmp';a,b=[np.array(Image.open(d/f).convert('RGB')) for d in [o,n]];mask=(a!=b).any(2);hud=bool(mask[676,633]);mask[676,633]=False;ys,xs=np.where(mask);c=np.array(Image.open(p0/f).convert('RGB'));d=np.array(Image.open(p1/f).convert('RGB'))
 allold518=bool(np.array_equal(a[mask],c[mask]));allold517=bool(np.array_equal(a[mask],d[mask]));fmeta={'oldSha256':sha(o/f),'newSha256':sha(n/f),'nonCommonHUDChanges':int(mask.sum()),'commonHUDChanged':hud,'q518AllResidualOldExact':allold518,'q517AllResidualOldExact':allold517,'maxNonHudDelta':int(np.abs(a[mask].astype(int)-b[mask].astype(int)).max()) if mask.any() else 0}
 local=collections.Counter()
 for x,y in zip(xs,ys):
  pix=(int(x),int(y));w=None
  if scene in synthetic:
   cam,yaw,pitch,ed,drops=synthetic[scene];get=lambda p:ed.get(p,'stone' if -64<=p[1]<=0 else 'air');w=trace(pix,cam,yaw,pitch,get)
   if drops:w['entityDropOcclusionNotReconstructed']=True
  elif scene in sourceScenes:
   cam,yaw,pitch,get=sourceScenes[scene];w=trace(pix,cam,yaw,pitch,get)
  else:w={'status':'HOLD_no_existing_complete_actual_source_mesh_or_base_lattice'}
  k=w['status'];local[k]+=1;counts[k]+=1
  rows.append({'scene':scene,'pixel':pix,'oldRGB':a[y,x].tolist(),'newRGB':b[y,x].tolist(),'sourceGeometry':w})
 fmeta['sourceGeometryCounts']=dict(local);frames[scene]=fmeta;print(scene,local,flush=True)
savehash={}
for f in ['native-badlands-overworld.xyo','native-cave-overworld.xyo','native-iceberg-overworld.xyo','native-blob-overworld.xyo','native-deep-ore-overworld.xyo','native-diamond-mined.xyo','native-ice-cave-ore.xyo','native-powder-world.xyo','source-copper-overworld.xyo','source-iron-overworld.xyo','source-ordered-overworld.xyo','native-clock-world.xyo','native-postfluid-overworld.xyo','native-redstone-lit-world.xyo']:
 a,b=(o/f).read_bytes(),(n/f).read_bytes();same=a==b;marker=a.replace(b'generator overworld_source_dry_vegetation_v40',b'generator overworld_source_savanna_trees_v41',1)==b
 savehash[f]={'oldSha256':sha(o/f),'newSha256':sha(n/f),'byteExact':same,'onlyGeneratorMarker':marker}
out={'scope':'Read-only exact original Java ore fixture rows and actual source fixture construction/camera for synthetic source cutaway geometry, retained source raw lattice for certain historical terrain cameras. Actual GPU fragment filtering and item occlusion not measured. Other higher residuals explicitly HOLD missing source mesh or complete lattice. No new Native/Java/GPU.','status':'HOLD','sourceOracleHashes':{str(p):sha(p) for p in [f1,f2,f3]},'sourceFixtureHostCounts':{'featureOreCells':len(vein),'rngOreCells':len(placed2),'combinedSourceOreCells':len(combined),'combinedSlice':slicez,'combinedLoHi':[lo,hi],'combinedDisplayedCells':len(section)},'saves':savehash,'frames':frames,'counts':dict(counts),'rows':rows}
dest=stage/'q520-extended-higher-terrain-source-geometry-witness.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(out,f,separators=(',',':'));f.write('\n')
print(sha(dest),counts,flush=True)