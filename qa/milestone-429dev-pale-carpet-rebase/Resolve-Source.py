from pathlib import Path
from collections import Counter
import hashlib,json,re,sys,shutil
r=Path(sys.argv[1]);q=Path(sys.argv[2]);src=q/'native-run/src';old=r/'qa/milestone-424dev-moss-vegetation-rebase';ref=r/'qa/milestone-186dev-pale-moss-carpet-reference'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest().upper()
m=json.loads((old/'source-fixture-rebase.json').read_text(encoding='utf-8-sig'))
counts={}
for e in m['candidateMetadata']:
 prior=r/e['source'];new=Path(str(prior).replace('milestone-185dev-moss-vegetation-reference','milestone-186dev-pale-moss-carpet-reference'));assert sha(prior)==e['sha256']
 def rows(p):
  a=p.read_text(encoding='utf-8-sig').splitlines();a=[v for v in a if v and (not e['rowPrefix'] or v.startswith(e['rowPrefix']))]
  if e['dropLeadingOrdinal']:a=[v.split('\t',1)[1] for v in a]
  return a
 a,b=rows(prior),rows(new);assert len(a)==e['rowCount'];assert not (Counter(a)-Counter(b)),e['file']
 print(e['file'],len(a),'->',len(b),'source old subset exact')
 e['priorSubset']={'relative':str(prior.relative_to(r)),'sha256':sha(prior),'rowCount':len(a)};e['source']=str(new.relative_to(r));e['sha256']=sha(new);e['rowCount']=len(b);counts[e['file']]=len(b)
inputs=q/'merge-inputs'
for f in ('assets.rs','ice_block.rs','lightblocks.rs'):
 p=src/f; d=inputs/f; s=(d/'ours.rs').read_text(encoding='utf8'); t=(d/'theirs.rs').read_text(encoding='utf8')
 def replace_once(a,b):
  global s
  assert s.count(a)==1, (f,a[:100],s.count(a));s=s.replace(a,b)
 if f=='assets.rs':
  x=t.index('    for b in crate::pale_carpet::START'); y=t.index('    let mut models = BTreeMap::new();',x); a='    let mut models = BTreeMap::new();';replace_once(a,t[x:y]+a)
  x=t.index('#[test]\nfn source_pale_carpet_models');y=t.index('#[test]\nfn source_atlas_padding',x);a='#[test]\nfn source_atlas_padding';replace_once(a,t[x:y]+a)
 elif f=='ice_block.rs':
  replace_once('let dir = std::env::var("XYO_MOSS_VEGETATION_REFERENCE")','let dir = std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE")\n        .or_else(|_| std::env::var("XYO_MOSS_VEGETATION_REFERENCE"))')
  replace_once('27fcf99b727f36d0e95387092fd3f6825970caf7821a1430089a9e2577b0d3fd','9ee6f9feb08fe1d9e8c5dacacca128edfaae1da2dd9087d6489637d47d108b21')
  replace_once('SOURCE_ICE_PROFILE_ROWS: usize = 653','SOURCE_ICE_PROFILE_ROWS: usize = '+str(counts['ice-block-2641\\source-ice-block-profile.tsv']))
  s=s.replace('source_ice_profiles=653 native_support','source_ice_profiles='+str(counts['ice-block-2641\\source-ice-block-profile.tsv'])+' native_support')
 else:
  assert s.count('ed81dd8abb40999eba5b4b823a2ddaf99f627ca25bf7db1a993a54f9621f5862')==2
  s=s.replace('ed81dd8abb40999eba5b4b823a2ddaf99f627ca25bf7db1a993a54f9621f5862','15baee513c77634401b8379963da076a6b4a1f738b861986404aad1e4313de86')
  replace_once('2bf0ea77a281c6f907fc9e3f74274040494d71abc9df82e6e50fb9de7c798a22','83163379f6f3a79467d687fe1a90785b9684daec86f04d1afbd2871f4bdc1d27')
  replace_once('SOURCE_RUNTIME_LIGHT_ROWS: usize = 645','SOURCE_RUNTIME_LIGHT_ROWS: usize = '+str(counts['light-2641\\states.tsv']))
 p.write_text(s,encoding='utf8');print('Resolved preserving prior exact tests',f)
prof=q/'profiles';prof.mkdir();for_copy=['states.tsv','ao-states.tsv','fixture.bin','pairs.bin','source-weather-height-states.tsv'];[shutil.copy2(ref/'profiles'/f,prof/f) for f in for_copy];shutil.copy2(old/'profiles/source-negative-redstone-light.tsv',prof/'source-negative-redstone-light.tsv')
for e in m['envs']:
 if e['env'] in ('XYO_RUNTIME_LIGHT_PROFILES','XYO_WEATHER_HEIGHT_REFERENCE'):
  e['relative']=str(prof.relative_to(r))
  for f in e['files']:f['sha256']=sha(prof/f['file'])
m['envs'].append({'env':'XYO_PALE_MOSS_CARPET_REFERENCE','relative':str(ref.relative_to(r)),'files':[{'file':f,'sha256':sha(ref/f)} for f in ('source-pale-moss-carpet.tsv','source-pale-carpet-placement.tsv','source-pale-moss-topper.tsv')]})
m['candidateCwd']=str((q/'native-run').relative_to(r));m['candidateHashFile']=str((q/'private-rebase-build-hash.txt').relative_to(r));m['candidateTarget']='target\\pale-carpet-rebase-private';m['suite']='17.9 pale carpet exact source';(q/'source-fixture-rebase.json').write_text(json.dumps(m,indent=2),encoding='utf8')


