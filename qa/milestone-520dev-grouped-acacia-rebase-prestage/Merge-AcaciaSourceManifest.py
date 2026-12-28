from pathlib import Path
import hashlib,json,copy
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-520dev-grouped-acacia-rebase-prestage'
oldp=qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage'/'source-fixture-fluid-runtime.preview.json'
heldp=qa/'milestone-503dev-savanna-acacia-natural-prestage'/'source-fixture-acacia-direct-natural.grouped.preview.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
o,h=read(oldp),read(heldp);m=copy.deepcopy(o)
assert sha(oldp)=='1D0DF89A9A67FB4EF597100A27B21D7A815EFDBE739185507462D184F6EBA2C5'
rows=[]
allowed_env_changes={'XYO_WEATHER_HEIGHT_REFERENCE','XYO_GROUND_SHADOW_SUPPORT_DIR','XYO_RUNTIME_LIGHT_PROFILES'}
allowed_add={'XYO_ACACIA_PROFILE_REFERENCE','XYO_ACACIA_REFERENCE','XYO_ACACIA_LEAF_REFERENCE','XYO_ACACIA_SAPLING_REFERENCE','XYO_ACACIA_GROUND_SOURCE_DIR','XYO_ACACIA_HELD_SOURCE_DIR','XYO_ACACIA_OVERLAP_REFERENCE','XYO_SAVANNA_SELECTOR_REFERENCE','XYO_SAVANNA_WORLDGEN_REFERENCE'}
ems={e['env']:i for i,e in enumerate(m['envs'])}
for e in h['envs']:
 k=e['env']
 if k not in ems:
  assert k in allowed_add,k;m['envs'].append(copy.deepcopy(e));rows.append(('env-add',k))
 elif m['envs'][ems[k]]!=e:
  assert k in allowed_env_changes,k;m['envs'][ems[k]]=copy.deepcopy(e);rows.append(('env-replace',k))
assert sum(x[0]=='env-add' for x in rows)==9 and sum(x[0]=='env-replace' for x in rows)==3
direct={e['env']:e for e in m['directFixtures']}
for e in h['directFixtures']:
 if e['env'] not in direct:
  assert e['env'] in {'XYO_ACACIA_LEAF_COLOR_REFERENCE','XYO_LEAF_MIP_REFERENCE','XYO_GROUND_SHADOW_SUPPORT_REFERENCE'}
  m['directFixtures'].append(copy.deepcopy(e));rows.append(('direct-add',e['env']))
 else:assert direct[e['env']]==e
for env,name,hash_ in [
 ('XYO_SOURCE_ACACIA_SAPLING_FLUID_WASH','source-acacia-sapling-fluid-wash.tsv','AB03653719ED2D8F746F4159C9093B90C71D3F1F25158EE2D7810A11795570BC'),
 ('XYO_SOURCE_ACACIA_SAPLING_MANUAL_BUCKET','source-acacia-sapling-manual-bucket.tsv','E63FB746BE3BF70F7252119E571B77967918D7F10CC5A014717F028E32F5DF67')]:
 p=qa/'visual-source-leaf-audit'/name;assert sha(p)==hash_;m['directFixtures'].append(dict(env=env,relative=str(p.relative_to(r)),sha256=hash_));rows.append(('direct-add',env))
fluid=next(e for e in m['envs'] if e['env']=='XYO_SOURCE_FLUID_ORIGINAL_DIR')
for name,hsh in [('source-fluid-runtime-profile-1055.tsv','F1E3451358687E24D6236854D3DECD62A392614A0B218E36BB0F6BAF69F689DA'),('source-manual-bucket-profile-1055.tsv','7996E9540CB5DBE125A64BC137EFF81AE82E0488F5A9E6B7FA1EBD685C7F0098')]:
 assert sha(r/fluid['relative']/name)==hsh;assert name not in {e['file'] for e in fluid['files']};fluid['files'].append(dict(file=name,sha256=hsh));rows.append(('fluid-source-add',name))
meta={e['file'].replace('/','\\'):i for i,e in enumerate(m['candidateMetadata'])}
for e in h['candidateMetadata']:
 k=e['file'].replace('/','\\')
 assert k in meta
 old=m['candidateMetadata'][meta[k]]
 if old['sha256']!=e['sha256']:
  m['candidateMetadata'][meta[k]]=copy.deepcopy(e);rows.append(('metadata-replace',k))
for basename,hsh in [('source-fluid-runtime-profile','F1E3451358687E24D6236854D3DECD62A392614A0B218E36BB0F6BAF69F689DA'),('source-manual-bucket-profile','7996E9540CB5DBE125A64BC137EFF81AE82E0488F5A9E6B7FA1EBD685C7F0098')]:
 k='fluid-runtime-2641\\'+basename+'.tsv';e=m['candidateMetadata'][meta[k]];e['source']='qa\\visual-source-leaf-audit\\'+basename+'-1055.tsv';e['sha256']=hsh;rows.append(('metadata-replace',k))
assert len(m['candidateMetadata'])==24
assert len([x for x in rows if x[0]=='metadata-replace'])==11
m['candidateCwd']='qa\\milestone-520dev-grouped-acacia-rebase-prestage\\native-run'
m['candidateTarget']='target\\grouped-acacia-rebase-private'
m['candidateHashFile']='qa\\milestone-520dev-grouped-acacia-rebase-prestage\\private-rebase-build-hash.txt'
m['suite']='Grouped original acacia direct and Savanna/windswept natural v41, exact current1055 profile, inherited dry/cactus/ice/water source gates'
n=0
for e in m['envs']:
 for f in e['files']:assert sha(r/e['relative']/f['file'])==f['sha256'],(e['env'],f['file']);n+=1
for e in m['directFixtures']:assert sha(r/e['relative'])==e['sha256'];n+=1
for e in m['candidateMetadata']: assert sha(r/e['source'])==e['sha256'],e['file']
out=q/'source-fixture-fluid-runtime.preview.json'
out.write_text(json.dumps(m,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
(q/'source-manifest-acacia-exact-merge.json').write_text(json.dumps(dict(prior=sha(oldp),held=sha(heldp),current=sha(out),envCount=len(m['envs']),direct=len(m['directFixtures']),totalOriginal=n,metadata=len(m['candidateMetadata']),changes=rows),indent=2)+'\n',encoding='utf8')
print(n,len(m['envs']),len(m['directFixtures']),sha(out))