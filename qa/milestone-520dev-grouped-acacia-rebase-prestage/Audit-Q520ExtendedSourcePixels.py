from pathlib import Path
import math,collections,json,hashlib,sys
import numpy as np
from PIL import Image
from zipfile import ZipFile
from io import BytesIO
stage=Path(__file__).resolve().parent;qa=stage.parent;oldstage=qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage';base=oldstage/'Audit-Q519ExtendedSourcePixels.py';src=base.read_text(encoding='utf8')
exec(src[:src.index("scenes=['native-edited'")],globals())
# Preserve prior source palette/legacy f32 generator functions, switch only current actual pair.
q=stage;o=qa/'milestone-519dev-manual-bucket-extended-moody';n=qa/'milestone-520dev-manual-bucket-extended-moody'
raw2=oldstage/'extended-terrain-reused-cpu-witness/actual-mesh-atlas-ray-hits.jsonl';raws=[prior,raw2];rawhits=collections.defaultdict(list)
for raw in raws:
 for l in raw.open():
  h=json.loads(l)
  if h['variant']!='new':continue
  s=h['scene']
  if h['kind']=='scene':cams[s]=h
  elif h['kind']=='hit':
   key=(h['layer'],tuple(tuple(v) for v in h['positions']),tuple(tuple(v) for v in h['vertexUV']));mesh[s][key]=h;oldrows[s].add(tuple(h['pixel']))
   k=(s,*h['pixel'])
   if raw==raw2:rawhits[k].append(h)
   elif k not in rawhits:rawhits[k].append(h)
# The raw equality controls overlap; rebuild hit groups without duplicates, separately per source run.
rawhits={}
for raw in raws:
 temp=collections.defaultdict(list)
 for l in raw.open():
  h=json.loads(l)
  if h['variant']=='new' and h['kind']=='hit':temp[(h['scene'],*h['pixel'])].append(h)
 for k,v in temp.items():
  if k in rawhits:assert [(a['positions'],a['vertexUV'],a['rank']) for a in rawhits[k]]==[(a['positions'],a['vertexUV'],a['rank']) for a in v]
  rawhits[k]=v
reports=[oldstage/'extended-q519-source-spatial-pigment-witness.json',oldstage/'extended-q519-source-spatial-supplement.json',oldstage/'extended-terrain-reused-cpu-witness/reuse-control-and-target-verification.json']
priorrows=collections.defaultdict(list)
for file in reports:
 d=json.load(file.open())
 for a in d['rows']:
  if 'oldRGB' in a and 'newRGB' in a:priorrows[(a['scene'],*a['pixel'])].append((file,a))
  elif 'rgbOldNew' in a:priorrows[(a['scene'],*a['pixel'])].append((file,{**a,'oldRGB':a['rgbOldNew'][0],'newRGB':a['rgbOldNew'][1]}))
p518=qa/'milestone-518dev-grouped-cactus-ice-rebase-prestage/extended-terrain-cpu-diagnostic/extended-terrain-geometry-source-witness-final.json'
for a in json.load(p518.open())['pixels']:
 priorrows[(a['scene'],*a['pixel'])].append((p518,{**a,'oldRGB':a['rgbOldNew'][0],'newRGB':a['rgbOldNew'][1]}))
with ZipFile(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar') as z:
 leaf=np.array(Image.open(BytesIO(z.read('assets/minecraft/textures/block/oak_leaves.png'))).convert('RGBA'))
 sel=np.array(Image.open(BytesIO(z.read('assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png'))).convert('RGBA'))
assert leaf[12,8,3]==255 and leaf[12,9,3]==0
def rawmatch(h,old,new,scene,pix):
 b=np.array(h['bary']);lt=(b@np.array(h['vertexLight']))*(b@np.array(h['vertexTint']));e,d,f=ray(cams[scene],*pix);dep=float(np.dot(np.array(h['point'])-e,f));fog=float(np.clip((dep-27)/21,0,1));c=np.array(h['nominal'][0]['near3x3']);base=c[:,:3]*lt
 fc=np.array([.51,.73,.94])*255 if scene=='native-warm-mountain' else np.array([178.7,200.9,237.7]) if scene=='native-shapes-fence' else np.array([.51,.73,.94])*255
 rgb=np.rint(base*(1-fog)+fc*fog).astype(int)
 for i in range(9):
  for j in range(9):
   if min(c[i,3],c[j,3])<128 or abs(i%3-j%3)+abs(i//3-j//3)!=1:continue
   if np.array_equal(rgb[i],old) and np.array_equal(rgb[j],new):return {'kind':'exact_source_raw_adjacent_RGB','rank':h['rank'],'layer':h['layer'],'sourceOldRGBA':c[i].tolist(),'sourceNewRGBA':c[j].tolist(),'sourceUV':h['nominal'][0]['xy'],'lightTint':lt.tolist(),'fogFraction':fog}
   if fog>0:
    lo=np.maximum((old-.5-base[i]*(1-fog))/fog,(new-.5-base[j]*(1-fog))/fog);hi=np.minimum((old+.5-base[i]*(1-fog))/fog,(new+.5-base[j]*(1-fog))/fog)
    if np.all(lo<=hi) and np.all(fc>=lo) and np.all(fc<=hi):return {'kind':'exact_source_raw_fog_compatible','rank':h['rank'],'sourceOldRGBA':c[i].tolist(),'sourceNewRGBA':c[j].tolist(),'sourceUV':h['nominal'][0]['xy'],'lightTint':lt.tolist(),'sourceFogFraction':fog,'compatibleFogRGBLow':lo.tolist(),'compatibleFogRGBHigh':hi.tolist()}
   hx=(pix[0]+.5)*427/1280-122;hy=(pix[1]+.5)/3-218
   if 0<=hx<182 and 0<=hy<22:
    hp=hot[int(hy),int(hx)];aa=hp[3]/255;mix=lambda c:np.rint(c*(1-aa)+hp[:3]*aa).astype(int)
    if np.array_equal(mix(rgb[i]),old) and np.array_equal(mix(rgb[j]),new):return {'kind':'exact_source_raw_HUD_blend','rank':h['rank'],'sourceOldRGBA':c[i].tolist(),'sourceNewRGBA':c[j].tolist(),'sourceUV':h['nominal'][0]['xy'],'sourceHUDRGBA':hp.tolist()}
scenes=['native-edited','native-frame','native-fence-plants-playable','native-models','native-shapes-close','native-shapes-fence','native-warm-mountain','native-stairs-playable','native-stairs-close','native-source-cubes','native-slabs-playable']
frames={};rows=[];summary={}
for scene in scenes:
 a0=o/(scene+'.bmp');b0=n/(scene+'.bmp');a,b=[np.array(Image.open(x).convert('RGB')) for x in [a0,b0]];count=collections.Counter();ed=edits(scene) if scene in scenes[:3] else None
 for y,x in np.argwhere((a!=b).any(2)):
  pix=(int(x),int(y));old,new=a[y,x],b[y,x];key=(scene,*pix);row={'scene':scene,'pixel':pix,'oldRGB':old.tolist(),'newRGB':new.tolist(),'maxChannelDelta':int(abs(old.astype(int)-new.astype(int)).max()),'priorExactRay':key in rawhits};label=None
  if pix==(633,676) and new.tolist()==[52,133,17]:
   label='exact_source_oak_leaf_HUD_alpha_edge'
  if label is None:
   for path,v in priorrows[key]:
    p0,p1=v['oldRGB'],v['newRGB'];same=[old.tolist(),new.tolist()]==[p0,p1];reverse=[old.tolist(),new.tolist()]==[p1,p0]
    if (same or reverse) and ('unresolved' not in str(v.get('classification','')).lower() and 'HOLD' not in str(v.get('classification',''))) and (path!=p518 or v.get('exactAdjacentLitPigmentWitnesses') or v.get('composition')):
     label='exact_prior_source_pair_reverse' if reverse else 'exact_prior_source_pair_same';row['priorSourceReport']=str(path);row['priorSourceClassification']=v.get('classification',v.get('composition'));break
  if label is None and key in rawhits:
   for h in rawhits[key]:
    m=rawmatch(h,old,new,scene,pix)
    if m:label=m['kind'];row['sourceWitness']=m;break
  if label is None and scene in cams:
   e,d,f=ray(cams[scene],*pix);hits=[h for t in mesh[scene].values() if (h:=tri_hit(e,d,t))];hits.sort(key=lambda h:h['depth'])
   for h in hits:
    m=matches(h,pix,old,new,scene)
    if m:label='exact_reprojected_source_adjacent_rgb';row['sourceWitness']={**h,'matches':m};break
   if label is None and ed is not None:
    h=trace(e,d,ed)
    if h and (m:=matches(h,pix,old,new,scene)):label='exact_legacy_source_cube_adjacent_rgb';row['sourceWitness']={**h,'matches':m}
   if label is None:row['knownSourceTriangleCoverage']=len(hits);row['firstKnownHits']=hits[:1]
  if label is None:label='HOLD_source_fragment_or_geometry_unresolved'
  row['classification']=label;count[label]+=1;rows.append(row)
 frames[scene]={'oldSha256':sha(a0),'newSha256':sha(b0),'changed':sum(count.values())};summary[scene]=dict(count);print(scene,dict(count),flush=True)
report={'scope':'Read-only exact prior source RGB relation and existing actual CPU source geometry reprojected, source palette and legacy f32 DDA. No new Native/GPU/Java. Any unresolved source fragment stays HOLD, numerical size not acceptance. Source q520 adds five atlas layers at ordered positions; existing source pigment unchanged.','status':'HOLD' if any(x['classification'].startswith('HOLD') for x in rows) else 'PENDING_INDEPENDENT_QA','sourcePriorReportSha256':{str(x):sha(x) for x in reports+[p518]},'sourcePriorRawSha256':{str(x):sha(x) for x in raws},'frames':frames,'summary':summary,'rows':rows}
dest=stage/'q520-extended-legacy-source-pigment-witness.json'
with dest.open('x',encoding='utf8',newline='\n') as f:json.dump(report,f,separators=(',',':'));f.write('\n')
print(sha(dest),len(rows),flush=True)