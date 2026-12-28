from pathlib import Path
import hashlib,json,copy
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-521dev-grouped-jungle-direct-rebase-prestage';oldp=qa/'milestone-520dev-grouped-acacia-rebase-prestage/source-fixture-fluid-runtime.preview.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
assert sha(oldp)=='8842B4E3410A90819356CE995D9B9E7D89FE6960188D559244B54E179BD52024'
m=json.loads(oldp.read_text(encoding='utf-8-sig'));changes=[]
def rel(p):return str(p.relative_to(r))
def entry(env,path,files):return dict(env=env,relative=rel(path),files=[dict(file=f,sha256=sha(path/f)) for f in files])
def addenv(env,path,files):
 assert env not in [e['env'] for e in m['envs']]
 m['envs'].append(entry(env,path,files));changes.append(('env-add',env))
def replaceenv(env,path,files):
 i=next(i for i,e in enumerate(m['envs']) if e['env']==env);old=copy.deepcopy(m['envs'][i]);old['env']=env+'_1055';assert old['env'] not in [e['env'] for e in m['envs']];m['envs'].append(old);m['envs'][i]=entry(env,path,files);changes.append(('env-current-replace-retain1055',env))
sp=q/'source-profiles';profiles=sp/'profiles'
replaceenv('XYO_RUNTIME_LIGHT_PROFILES',profiles,['states.tsv','ao-states.tsv','ao.bin','pairs.bin','fixture.bin','geometry.tsv'])
replaceenv('XYO_WEATHER_HEIGHT_REFERENCE',profiles,['source-weather-height-states.tsv'])
replaceenv('XYO_GROUND_SHADOW_SUPPORT_DIR',sp,['source-ground-shadow-support-1109.tsv'])
addenv('XYO_JUNGLE_COCOA_PROFILE_REFERENCE',sp,['source-decorator-support.tsv','source-ice-block-profile.tsv','source-ice-decor-shapes.tsv','source-lichen-tools.tsv','source-placement-support.tsv'])
for env,d,files in [
 ('XYO_JUNGLE_REFERENCE','milestone-283dev-jungle-tree-reference',['source-jungle-feature.tsv']),
 ('XYO_MEGA_JUNGLE_REFERENCE','milestone-288dev-mega-jungle-feature-reference',['source-mega-jungle-feature.tsv']),
 ('XYO_JUNGLE_LEAF_REFERENCE','milestone-289dev-jungle-leaf-reference',['source-jungle-leaf-lifecycle.tsv','source-jungle-leaf-loot.tsv','source-jungle-leaf-tool.tsv']),
 ('XYO_COCOA_REFERENCE','milestone-290dev-cocoa-lifecycle-reference',['source-cocoa-lifecycle.tsv']),
 ('XYO_COCOA_CAMERA_REFERENCE','milestone-291dev-cocoa-placement-camera-reference',['source-cocoa-placement-camera.tsv']),
 ('XYO_JUNGLE_SAPLING_REFERENCE','milestone-295dev-jungle-sapling-reference',['source-jungle-grower-selection.tsv','source-jungle-sapling-growth.tsv','source-jungle-sapling-meal-v3.tsv','source-jungle-sapling-random-light.tsv']),
 ('XYO_JUNGLE_SELECTOR_REFERENCE','milestone-296dev-jungle-selector-reference',['source-jungle-selectors.tsv']),
 ('XYO_JUNGLE_GROUND_SOURCE_DIR','visual-source-leaf-audit/jungle-cocoa-ground-increment',['catalog-source-ground-items.tsv','source-catalog-ground.tsv','source-catalog-ground-normal-light.tsv','source-catalog-clusters.tsv','source-catalog-inventory-limits.tsv','independent-jungle-cocoa-ground-held-source-compatibility.json']),
 ('XYO_JUNGLE_HELD_SOURCE_DIR','visual-source-leaf-audit/jungle-cocoa-held-increment',['catalog-source-held-items.tsv','source-inventory-held-items.tsv','source-inventory-held-item-normal.tsv'])]:
 if env=='XYO_JUNGLE_SELECTOR_REFERENCE' and not (qa/d/files[0]).exists():files=[f.name for f in (qa/d).glob('source-*.tsv')];assert len(files)==4,files
 addenv(env,qa/d,files)
a=qa/'visual-source-leaf-audit'
def direct(env,p):
 assert env not in [e['env'] for e in m['directFixtures']]
 m['directFixtures'].append(dict(env=env,relative=rel(p),sha256=sha(p)));changes.append(('direct-add',env))
def changedirect(env,p):
 i=next(i for i,e in enumerate(m['directFixtures']) if e['env']==env);old=copy.deepcopy(m['directFixtures'][i]);old['env']=env+'_HISTORICAL';m['directFixtures'].append(old);m['directFixtures'][i]=dict(env=env,relative=rel(p),sha256=sha(p));changes.append(('direct-current-replace-retain-historical',env))
for e,name in [('XYO_SOURCE_JUNGLE_COCOA_FLUID_WASH','source-jungle-cocoa-fluid-wash.tsv'),('XYO_SOURCE_JUNGLE_COCOA_MANUAL_BUCKET','source-jungle-cocoa-manual-bucket.tsv'),('XYO_JUNGLE_LEAF_COLOR_REFERENCE','source-jungle-leaf-colors.tsv'),('XYO_JUNGLE_COCOA_VISUAL_REFERENCE','source-jungle-cocoa-visual.tsv')]:direct(e,a/name)
changedirect('XYO_LEAF_MIP_REFERENCE',a/'source-leaf-mipmap-oracle-seven-species.tsv')
changedirect('XYO_GROUND_SHADOW_SUPPORT_REFERENCE',sp/'source-ground-shadow-support-1109.tsv')
direct('XYO_SOURCE_JUNGLE_UNION_COMPATIBILITY',sp/'jungle-1109-exact-profile-compatibility.json')
fluid=next(e for e in m['envs'] if e['env']=='XYO_SOURCE_FLUID_ORIGINAL_DIR')
for name in ['source-fluid-runtime-profile-1109.tsv','source-fluid-boundary-slice-1109.tsv','source-manual-bucket-profile-1109.tsv']:
 assert name not in [e['file'] for e in fluid['files']]
 fluid['files'].append(dict(file=name,sha256=sha(a/name)));changes.append(('fluid-source-add',name))
def replace_meta(e,new,count=None,prior=True):
 old=copy.deepcopy(e);e['source']=rel(new);e['sha256']=sha(new)
 if count is not None:
  assert old.get('rowCount') is not None
  e['rowCount']=count
  if prior:e['priorSubset']=dict(relative=old['source'],sha256=old['sha256'],rowCount=old['rowCount'])
 changes.append(('metadata-replace',e['file'],old['sha256'],e['sha256']))
for e in m['candidateMetadata']:
 k=e['file'].replace('/','\\');f=Path(k).name
 if k.startswith('fluid-runtime-2641\\'):
  name=f.replace('.tsv','-1109.tsv')
  replace_meta(e,a/name,1109 if e.get('rowCount') else None)
 elif k in ['light-2641\\states.tsv','light-2641\\ao-states.tsv','weather-2641\\source-weather-height-states.tsv']:replace_meta(e,profiles/f,1109)
 elif k in ['ice-decor-2641\\source-ice-decor-shapes.tsv','ice-decor-2641\\source-placement-support.tsv','lichen-2641\\source-lichen-tools.tsv','ice-block-2641\\source-ice-block-profile.tsv','source-decorator-support.tsv','shadow-2641\\source-ground-shadow-support.tsv']:
  counts={'source-lichen-tools.tsv':1861,'source-decorator-support.tsv':1381}
  replace_meta(e,sp/('source-ground-shadow-support-1109.tsv' if k.startswith('shadow-2641') else f),counts.get(f,1109))
assert len(m['candidateMetadata'])==24 and sum(x[0]=='metadata-replace' for x in changes)==12
m['candidateCwd']=rel(q/'native-run');m['candidateHashFile']=rel(q/'private-rebase-build-hash.txt');m['candidateTarget']='target\\grouped-jungle-direct-rebase-private';m['suite']='Grouped original direct Jungle sapling/tree and cocoa, source1109, no new natural generation; exact inherited canonical Acacia and water'
n=0
for e in m['envs']:
 for f in e['files']:assert sha(r/e['relative']/f['file'])==f['sha256'];n+=1
for e in m['directFixtures']:assert sha(r/e['relative'])==e['sha256'];n+=1
for e in m['candidateMetadata']:assert sha(r/e['source'])==e['sha256']
out=q/'source-fixture-fluid-runtime.preview.json';out.write_text(json.dumps(m,indent=2)+'\n')
(q/'source-manifest-jungle-exact-merge.json').write_text(json.dumps(dict(prior=sha(oldp),current=sha(out),totalOriginal=n,envCount=len(m['envs']),direct=len(m['directFixtures']),metadata=len(m['candidateMetadata']),changes=changes),indent=2)+'\n')
print(n,len(m['envs']),len(m['directFixtures']),sha(out))