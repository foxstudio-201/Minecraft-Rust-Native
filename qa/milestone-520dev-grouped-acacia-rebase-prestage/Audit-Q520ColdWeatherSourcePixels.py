"""Exact source cold weather artifact analysis; no native/Java/GPU execution."""
import math,collections,sys,json,hashlib
from pathlib import Path
import numpy as np
q=Path(__file__).resolve().parent;r=q.parent;o=r/'milestone-519dev-v40-weather-cold-smoke';n=r/'milestone-520dev-v41-weather-cold-smoke';qold=r/'milestone-519dev-grouped-dry-vegetation-rebase-prestage'
p=r/'milestone-518dev-grouped-cactus-ice-rebase-prestage/Audit-ColdWeatherSourcePixels.py';s=p.read_text(encoding='utf8');ns={'__file__':str(p),'focal':360/math.tan(math.radians(35))}
exec(s[:s.index('frames = {}')],ns);exec(s[s.index('# Inverse-project'):s.index('oceans = {')],ns)
digest=ns['digest'];pics=ns['pixels'];names=ns['names'];frames={};all_data={}
for k in names:
 a,ha=pics(o,k);b,hb=pics(n,k);m=np.any(a!=b,axis=2);mask=m.copy();mask[676,633]=0;ys,xs=np.where(mask);delta=b[mask].astype(int)-a[mask].astype(int)
 rows=[{'pixel':[int(x),int(y)],'oldRGB':a[y,x].tolist(),'newRGB':b[y,x].tolist(),'delta':(b[y,x].astype(int)-a[y,x].astype(int)).tolist()} for x,y in zip(xs,ys)]
 frames[k]={'oldSha256':ha,'newSha256':hb,'allChanged':int(m.sum()),'outsideCommonHudChanged':int(mask.sum()),'outsideCommonHudMaxChannelDelta':int(np.abs(delta).max()),'maskSha256':ns['mask_hash'](m),'hudOldRGB':a[676,633].tolist(),'hudNewRGB':b[676,633].tolist(),'nonCommonRows':rows}
 all_data[k]=(None,a,b,None)
ns['images']=all_data
oceans={}
for k in ['clear-ocean','rain','rain-no-columns']:
 v=ns['ocean'](k);assert v['changedWithoutCommonHUD']==68 and v['top']==62 and v['side']==6
 for x in v['pixels']:
  lo,hi=0.,1.
  for src,obs in zip(x['sourceDeltaRGB'][:2],x['observedDeltaRGB'][:2]):
   if src==0:
    if abs(obs)>1:lo,hi=1.,0.
   else:
    a,b=sorted([(obs-1)/src,(obs+1)/src]);lo=max(lo,a);hi=min(hi,b)
  assert lo<=hi,(k,x)
  x['exactCompatibleRGSharedScaleInterval']=[lo,hi]
  x['scope']='Two independently rounded channel values yield source difference interval (observed difference +/-1); ice red/green attenuate source chromatic pair. Actual layer blending and GPU sampled address unmeasured.'
 oceans[k]=v
assert len({tuple(x['pixel']) for x in oceans['clear-ocean']['pixels']})==68
assert all({tuple(x['pixel']) for x in oceans[k]['pixels']}=={tuple(x['pixel']) for x in oceans['clear-ocean']['pixels']} for k in oceans)
leaf=ns['leaf'];tint=[72,181,24];opaque=[int(math.floor(v*t/255+.5)) for v,t in zip(leaf[12,8,:3],tint)]
assert opaque==[52,133,17] and leaf[12,8,3]==255 and leaf[12,9,3]==0
u=( (1+(((676+.5)*240/720-229+.5*9.4)/3.3)+(633+.5)*427/1280/7-213/7)/2 *.998+.001)*16
xg=(633+.5)*427/1280;yg=(676+.5)*240/720;dx=(xg-213)/7;sm=1+(yg-229+.5*9.4)/3.3;uv=[(.001+.998*v)*16 for v in [(sm+dx)/2,(sm-dx)/2]]
assert int(uv[0])==9 and int(uv[1])==12 and all(f['hudNewRGB']==opaque for f in frames.values())
saves={}
for name in ['native-cave-overworld.xyo','native-weather-old-cave-mid.xyo','native-weather-world.xyo']:
 a=(o/name).read_bytes();b=(n/name).read_bytes()
 same=a==b
 if 'world.xyo'==name[-9:] and name=='native-weather-world.xyo':
  assert a.replace(b'generator overworld_source_dry_vegetation_v40',b'generator overworld_source_savanna_trees_v41',1)==b
  marker=True
 else:assert same;marker=False
 saves[name]={'oldSha256':digest(o/name),'newSha256':digest(n/name),'exactBytes':same,'onlyGeneratorMarkerDifference':marker}
proofs={}
for name in ['source-leaf-sampler-gpu-proof.txt','source-decorator-sampler-gpu-proof.txt','source-fog-shader-math-proof.txt','source-oit-gpu-proof.txt','native-weather-runtime-proof.txt','native-weather-old-save-proof.txt']:
 a,b=digest(o/name),digest(n/name)
 if name=='native-weather-runtime-proof.txt':
  aa,bb=(o/name).read_text(),(n/name).read_text()
  assert [l for l in aa.splitlines() if not l.startswith('rain_frame_us=')]==[l for l in bb.splitlines() if not l.startswith('rain_frame_us=')]
  proofs[name]={'oldSha256':a,'newSha256':b,'onlyTimingDifference':True}
 else:
  assert a==b;proofs[name]=a
source={}
for name in ['render.rs','fog_gl.rs','oit_gl.rs','fluid_texture.rs']:
 a,b=digest(qold/'native-run/src'/name),digest(q/'native-run/src'/name);assert a==b;source[name]=a
def fn(path,name):
 s=path.read_text();start=s.index('unsafe fn '+name+'(');end=s.find('\nunsafe fn ',start+12)
 return s[start:end]
# The exact weather proof function extends to next declaration; only equality used if unchanged.
a,b=fn(qold/'native-run/src/main.rs','weather_gpu_proof'),fn(q/'native-run/src/main.rs','weather_gpu_proof')
weather_equal=a==b
profiles={}
for name in ['states.tsv','ao-states.tsv']:
 a=qold/'installed-source-data-preview/light-2641'/name;b=q/'installed-source-data-preview/light-2641'/name
 norm=lambda p:collections.Counter(l.split('\t',1)[1] if name=='states.tsv' else l for l in p.read_text().splitlines())
 x,y=norm(a),norm(b);assert len(x)==1022 and len(y)==1055 and not x-y
 new_species=dict(collections.Counter(l.split('\t')[0].split('[')[0] for l in y-x));assert new_species=={'minecraft:acacia_leaves':28,'minecraft:acacia_log':3,'minecraft:acacia_sapling':2}
 profiles[name]={'oldSha256':digest(a),'newSha256':digest(b),'oldRowsPreserved':1022,'newSpeciesCounts':new_species}
# Quantify exact residuals outside proven ocean and HUD masks; previous captures remain stable at those coordinates.
residuals={}
for k in ['dry-badlands','snow','old-cave-dry','old-cave-no-columns']:
 rows=frames[k]['nonCommonRows'];assert all(sum(abs(x) for x in v['delta'])==1 for v in rows)
 for row in rows:
  x,y=row['pixel'];prior=[]
  for d in ['milestone-498dev-v39-weather-cold-smoke','milestone-518dev-v39-weather-cold-smoke','milestone-519dev-manual-bucket-extended-moody']:
   im,_=pics(r/d,k);assert im[y,x].tolist()==row['oldRGB'];prior.append(d)
  row['priorStableCaptures']=prior
 residuals[k]={'count':len(rows),'rows':rows,'status':'HOLD_DIRECT_FACE_MATERIAL_NOT_MEASURED','scope':'No exact front mesh/fragment witness for these specific rays; only one-unit one-channel change, source renderer/hash and GPU sampler proofs unchanged. Not accepted solely by numeric size.'}
historical=r/'milestone-518dev-grouped-cactus-ice-rebase-prestage/historical-cave-cpu-diagnostic/actual-mesh-atlas-ray-hits.jsonl'
h=json.loads(historical.open().readline())
model_tiles=dict(h['modelTiles']);materials={k:v for k,v in model_tiles.items() if k in ['cube/deepslate/axis=y','cube/deepslate_iron_ore','cube/terracotta','cube/red_sand','cube/packed_ice','cube/blue_ice','cube/ice','cube/snow_block']}
atlas={k:[{'oldTile':t,'newTile':t+1,'oldOrigin':[t%15*48+16,t//15*48+16],'newOrigin':[(t+1)%15*48+16,(t+1)//15*48+16]} for t in sorted(set(v))] for k,v in materials.items()}
report={'status':'HOLD_56_UNIQUE_NON_HUD_NON_OCEAN_SOURCE_FACE_UNRESOLVED','scope':'Read-only q519 accepted vs q520 actual cold capture, original local JAR and source. Source adjacent pigment/UV face proof for ocean and exact HUD source alpha edge. Non-ocean one-unit differences not silently accepted. No new native/Java/GPU.','oldCandidate':'q519 exact accepted','newCandidate':'5B6E3AD prefix from current candidate assignment','frames':frames,'oceanSourceRayWitness':oceans,'sourceHudOakLeaves':{'pixel':[633,676],'textureSha256':hashlib.sha256(ns['texture_data']['oak_leaves']).hexdigest().upper(),'sourceUV':uv,'nearestTransparentRGBA':leaf[12,9].tolist(),'adjacentOpaqueRGBA':leaf[12,8].tolist(),'sourceTint':tint,'exactNewRGB':opaque,'scope':'Actual q520 chooses adjacent opaque original leaf texel; q519 showed transparent background. Original geometry and source alpha unchanged.'},'saves':saves,'inheritedActualGpuProofsExactSha256':proofs,'unchangedSourceFileHashes':source,'weatherProofSourceFunctionEqual':weather_equal,'inheritedLightingProfiles':profiles,'atlas':{'oldTiles':216,'newTiles':221,'stripOldWH':[3456,16],'stripNewWH':[3536,16],'paddedBothWH':[1024,1024],'paddedCols':15,'stride':48,'sourceDiff':'acacia_sapling inserted at original tile19, shifts legacy later generic material placement by +1 before new acacia log/leaf additions; padded normalized content addresses move too. Validated same source texture bytes/edge clamped gutters, but actual interpolation address unmeasured.','derivedRelevantMaterialOrigins':atlas,'q518HistoricalAtlasRawSha256':digest(historical),'q519AssetsSourceSha256':digest(qold/'native-run/src/assets.rs'),'q520AssetsSourceSha256':digest(q/'native-run/src/assets.rs')},'residuals':residuals,'priorHistoricalCaveDerivativeNotApplicable':{'eye':h['eye'],'yaw':h['yaw'],'pitch':h['pitch'],'actualWeatherOldCaveSavedPlayer':[126.5,-21,-174.5,-90,0],'reason':'different cave camera and generated region; prior historical triangle mesh cannot certify these current rays'},'minimumFurtherEvidence':'Need separate actual source visibility CPU witness for these specific cave/badlands/snow camera rays if reviewer requires per-face exactness. Do not run absent new explicit approval.'}
dest=q/'q520-cold-weather-source-ray-pigment-audit.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,indent=2);f.write('\n')
print(digest(dest),{k:frames[k]['allChanged'] for k in names},weather_equal)